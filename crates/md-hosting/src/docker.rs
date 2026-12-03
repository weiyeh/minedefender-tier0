//! [`DockerRuntime`]: the [`ContainerRuntime`] over the Docker daemon's unix
//! socket with `bollard` 0.21 (BRIEF2 §4; A-3: Docker Compose stands in for
//! the LXC host, C24).
//!
//! One customer = one named volume (`md-customer-<id>-data`, mounted at
//! `/data`) + one container (`md-customer-<id>`) on the compose network
//! (`MD_NETWORK`), with the proxy port published on the host (A-14) and the
//! management port reachable only inside the network (R85). Status comes
//! from `inspect`: `State.Status` and `State.Health.Status` (the image's
//! `HEALTHCHECK` polls `/healthz`, `docker/Dockerfile`).
//!
//! The daemon is not reachable in the build sandbox: this module compiles
//! and its pure mappings ([`create_body`], [`volume_request`],
//! [`map_state`]) are unit-tested; the calls themselves are unverified here.
//!
//! R24: nothing in this module reads a container's data or identity; it
//! creates, inspects, stops and removes.

use crate::runtime::{
    BoxFuture, ContainerRuntime, ContainerSpec, ContainerStatus, RuntimeError, RuntimeHandle,
    CONTAINER_MGMT_PORT,
};
use bollard::errors::Error as DockerError;
use bollard::models::{
    ContainerCreateBody, ContainerState, ContainerStateStatusEnum, HealthStatusEnum, HostConfig,
    PortBinding, PortMap, RestartPolicy, RestartPolicyNameEnum, VolumeCreateRequest,
};
use bollard::query_parameters::{
    CreateContainerOptionsBuilder, InspectContainerOptions, ListVolumesOptionsBuilder,
    RemoveContainerOptionsBuilder, RemoveVolumeOptionsBuilder, StartContainerOptions,
    StopContainerOptionsBuilder,
};
use bollard::{Docker, API_DEFAULT_VERSION};
use std::collections::HashMap;

/// Label on every container and volume this controller creates.
pub const MANAGED_LABEL: &str = "minedefender.managed-by";
/// Value of [`MANAGED_LABEL`].
pub const MANAGED_BY: &str = "md-hosting";
/// Label naming the owning container on its volume (how
/// `stop_and_remove` finds the volume from the handle alone).
pub const CONTAINER_LABEL: &str = "minedefender.container";
/// Seconds the daemon waits for the box to exit on `stop` before killing it.
pub const STOP_TIMEOUT_SECS: i32 = 10;
/// Request timeout handed to bollard (seconds).
pub const DOCKER_TIMEOUT_SECS: u64 = 120;

/// The Docker-backed runtime.
pub struct DockerRuntime {
    docker: Docker,
}

impl std::fmt::Debug for DockerRuntime {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("DockerRuntime")
    }
}

/// `http://<container_name>:8080`: the management API as the hosting
/// container reaches it over the compose network (BRIEF2 §4).
pub fn mgmt_base_url(container_name: &str) -> String {
    format!("http://{container_name}:{CONTAINER_MGMT_PORT}")
}

fn daemon(e: DockerError) -> RuntimeError {
    RuntimeError::Runtime(e.to_string())
}

/// True when the daemon answered with exactly `code`.
fn is_status(e: &DockerError, code: u16) -> bool {
    matches!(e, DockerError::DockerResponseServerError { status_code, .. } if *status_code == code)
}

fn labels(container_name: &str) -> HashMap<String, String> {
    HashMap::from([
        (MANAGED_LABEL.to_owned(), MANAGED_BY.to_owned()),
        (CONTAINER_LABEL.to_owned(), container_name.to_owned()),
    ])
}

/// The volume create request for `spec`: named, labelled with the owning
/// container (idempotent at the daemon: creating an existing name returns it).
pub fn volume_request(spec: &ContainerSpec) -> VolumeCreateRequest {
    VolumeCreateRequest {
        name: Some(spec.volume_name.clone()),
        labels: Some(labels(&spec.name)),
        ..Default::default()
    }
}

/// The container create body for `spec`: image, `K=V` env, exposed ports,
/// labels, and a `HostConfig` with the volume bind, the port bindings
/// (`0.0.0.0:<host_port>` → `<container_port>/tcp`), `network_mode` =
/// the compose network and `restart: unless-stopped`.
pub fn create_body(spec: &ContainerSpec) -> Result<ContainerCreateBody, RuntimeError> {
    if spec.name.is_empty() {
        return Err(RuntimeError::Spec("container name is empty".into()));
    }
    if spec.image.is_empty() {
        return Err(RuntimeError::Spec("image is empty".into()));
    }
    if spec.volume_name.is_empty() || spec.volume_mount.is_empty() {
        return Err(RuntimeError::Spec("volume name or mount is empty".into()));
    }
    let env: Vec<String> = spec.env.iter().map(|(k, v)| format!("{k}={v}")).collect();
    let mut exposed_ports: Vec<String> = Vec::new();
    let mut port_bindings: PortMap = HashMap::new();
    for (host_port, container_port) in &spec.published {
        let key = format!("{container_port}/tcp");
        if !exposed_ports.contains(&key) {
            exposed_ports.push(key.clone());
        }
        let list = port_bindings.entry(key).or_insert_with(|| Some(Vec::new()));
        if let Some(list) = list {
            list.push(PortBinding {
                host_ip: Some("0.0.0.0".to_owned()),
                host_port: Some(host_port.to_string()),
            });
        }
    }
    Ok(ContainerCreateBody {
        image: Some(spec.image.clone()),
        env: Some(env),
        exposed_ports: Some(exposed_ports),
        labels: Some(labels(&spec.name)),
        host_config: Some(HostConfig {
            binds: Some(vec![format!("{}:{}", spec.volume_name, spec.volume_mount)]),
            port_bindings: Some(port_bindings),
            network_mode: Some(spec.network.clone()),
            memory: spec.memory_bytes.and_then(|m| i64::try_from(m).ok()),
            nano_cpus: spec.nano_cpus.and_then(|c| i64::try_from(c).ok()),
            restart_policy: Some(RestartPolicy {
                name: Some(RestartPolicyNameEnum::UNLESS_STOPPED),
                maximum_retry_count: None,
            }),
            ..Default::default()
        }),
        ..Default::default()
    })
}

/// Map `inspect`'s `State` onto a [`ContainerStatus`]:
/// `running` + `Health.Status == healthy` → `Healthy`; `running` otherwise
/// (`starting`, `unhealthy`, or no healthcheck) → `Running`; `created` /
/// `restarting` / unknown → `Creating`; `paused` / `exited` / `dead` /
/// `removing` / `stopping` → `Stopped`.
pub fn map_state(state: Option<&ContainerState>) -> ContainerStatus {
    let Some(s) = state else {
        return ContainerStatus::Creating;
    };
    match s.status.as_ref() {
        Some(ContainerStateStatusEnum::RUNNING) => {
            match s.health.as_ref().and_then(|h| h.status.as_ref()) {
                Some(HealthStatusEnum::HEALTHY) => ContainerStatus::Healthy,
                _ => ContainerStatus::Running,
            }
        }
        Some(ContainerStateStatusEnum::PAUSED)
        | Some(ContainerStateStatusEnum::EXITED)
        | Some(ContainerStateStatusEnum::DEAD)
        | Some(ContainerStateStatusEnum::REMOVING)
        | Some(ContainerStateStatusEnum::STOPPING) => ContainerStatus::Stopped,
        Some(ContainerStateStatusEnum::CREATED)
        | Some(ContainerStateStatusEnum::RESTARTING)
        | Some(ContainerStateStatusEnum::EMPTY)
        | None => ContainerStatus::Creating,
    }
}

impl DockerRuntime {
    /// Connect to the daemon at `socket_path` (`MD_DOCKER_SOCKET`, e.g.
    /// `/var/run/docker.sock`). Fails when the socket does not exist.
    pub fn connect(socket_path: &str) -> Result<Self, RuntimeError> {
        let docker =
            Docker::connect_with_unix(socket_path, DOCKER_TIMEOUT_SECS, API_DEFAULT_VERSION)
                .map_err(daemon)?;
        Ok(Self { docker })
    }

    /// Wrap an already connected client.
    pub fn from_client(docker: Docker) -> Self {
        Self { docker }
    }
}

impl ContainerRuntime for DockerRuntime {
    /// `create_volume` → `create_container` (named) → `start_container`.
    /// The handle id is the container name (Docker accepts names wherever
    /// it accepts ids) and `mgmt_base_url` is `http://<name>:8080`.
    fn create_and_start(
        &self,
        spec: ContainerSpec,
    ) -> BoxFuture<'_, Result<RuntimeHandle, RuntimeError>> {
        Box::pin(async move {
            let body = create_body(&spec)?;
            self.docker
                .create_volume(volume_request(&spec))
                .await
                .map_err(daemon)?;
            let options = CreateContainerOptionsBuilder::new()
                .name(&spec.name)
                .build();
            self.docker
                .create_container(Some(options), body)
                .await
                .map_err(daemon)?;
            self.docker
                .start_container(&spec.name, None::<StartContainerOptions>)
                .await
                .map_err(daemon)?;
            tracing::info!(container = %spec.name, volume = %spec.volume_name, "container started");
            Ok(RuntimeHandle {
                id: spec.name.clone(),
                mgmt_base_url: format!("http://{}:{}", spec.name, spec.api_port()),
            })
        })
    }

    /// `inspect_container` → [`map_state`]; a 404 is `Missing`.
    fn status(
        &self,
        handle: RuntimeHandle,
    ) -> BoxFuture<'_, Result<ContainerStatus, RuntimeError>> {
        Box::pin(async move {
            match self
                .docker
                .inspect_container(&handle.id, None::<InspectContainerOptions>)
                .await
            {
                Ok(resp) => Ok(map_state(resp.state.as_ref())),
                Err(e) if is_status(&e, 404) => Ok(ContainerStatus::Missing),
                Err(e) => Err(daemon(e)),
            }
        })
    }

    /// `stop_container` (304 already stopped and 404 gone are fine) →
    /// `remove_container` (force; 404 fine) → with `remove_volume`, every
    /// volume labelled `minedefender.container=<id>` is removed (force; 404
    /// fine). R5: the hosted copy is gone after a purge.
    fn stop_and_remove(
        &self,
        handle: RuntimeHandle,
        remove_volume: bool,
    ) -> BoxFuture<'_, Result<(), RuntimeError>> {
        Box::pin(async move {
            let stop = StopContainerOptionsBuilder::new()
                .t(STOP_TIMEOUT_SECS)
                .build();
            match self.docker.stop_container(&handle.id, Some(stop)).await {
                Ok(()) => {}
                Err(e) if is_status(&e, 304) || is_status(&e, 404) => {}
                Err(e) => return Err(daemon(e)),
            }
            let remove = RemoveContainerOptionsBuilder::new().force(true).build();
            match self.docker.remove_container(&handle.id, Some(remove)).await {
                Ok(()) => {}
                Err(e) if is_status(&e, 404) => {}
                Err(e) => return Err(daemon(e)),
            }
            tracing::info!(container = %handle.id, "container removed");
            if remove_volume {
                let mut filters: HashMap<String, Vec<String>> = HashMap::new();
                filters.insert(
                    "label".to_owned(),
                    vec![format!("{CONTAINER_LABEL}={}", handle.id)],
                );
                let list = self
                    .docker
                    .list_volumes(Some(
                        ListVolumesOptionsBuilder::new().filters(&filters).build(),
                    ))
                    .await
                    .map_err(daemon)?;
                for v in list.volumes.unwrap_or_default() {
                    let opts = RemoveVolumeOptionsBuilder::new().force(true).build();
                    match self.docker.remove_volume(&v.name, Some(opts)).await {
                        Ok(()) => tracing::info!(volume = %v.name, "volume removed"),
                        Err(e) if is_status(&e, 404) => {}
                        Err(e) => return Err(daemon(e)),
                    }
                }
            }
            Ok(())
        })
    }
}
