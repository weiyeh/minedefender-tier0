//! Runner of the Phase 1 acceptance suite (BRIEF "Acceptance"; R29, R30,
//! R84): one `AcceptanceWorld` per scenario, every service in-process, all
//! sixteen feature files under `$S/features` (ten of increment 1, three of
//! increment 2: the R116 hosting layer with the `InProcessRuntime`, two of
//! increment 3: the payment stub and the private site per customer, one of increment 4: the
//! migration check and removal prompt). `cargo test -p md-acceptance`
//! runs it; every scenario must pass (`fail_on_skipped`: an unmatched step
//! is a failure, not a skip).

use cucumber::World as _;
use md_acceptance::AcceptanceWorld;

/// Register one step definition under all three keywords, so a sentence
/// reads the same whether a scenario introduces it with Given, When, Then
/// or an And continuing any of them (one definition per sentence, reused
/// across files).
macro_rules! any_step {
    ($re:tt => $(#[$meta:meta])* async fn $name:ident($($args:tt)*) -> $ret:ty $body:block) => {
        #[cucumber::given(regex = $re)]
        #[cucumber::when(regex = $re)]
        #[cucumber::then(regex = $re)]
        $(#[$meta])*
        async fn $name($($args)*) -> $ret $body
    };
}

mod steps;

#[tokio::main]
async fn main() {
    md_acceptance::log::install();
    if let Err(e) = md_acceptance::reset_tmp_dir() {
        eprintln!("cannot prepare {}: {e}", md_acceptance::acceptance_tmp_dir().display());
        std::process::exit(2);
    }
    AcceptanceWorld::cucumber()
        .before(|feature, _rule, _scenario, world| {
            Box::pin(async move {
                world.feature_tags = feature.tags.clone();
            })
        })
        // Every scenario runs a whole stack and the PQ crypto is CPU-bound
        // (debug builds); bounded concurrency keeps the short cadences the
        // features rely on (2 s token TTL, 2 s anchor interval) honest.
        // `--concurrency N` on the command line or MD_ACCEPTANCE_CONCURRENCY
        // override it.
        .max_concurrent_scenarios(Some(concurrency()))
        .fail_on_skipped()
        .run_and_exit(md_acceptance::features_dir())
        .await;
    // Each world removes its temp dir on a short delay (after its aborted
    // tasks unwound); give the last ones time before the runtime goes away.
    tokio::time::sleep(std::time::Duration::from_millis(800)).await;
}

/// `MD_ACCEPTANCE_CONCURRENCY` (default 8).
fn concurrency() -> usize {
    std::env::var("MD_ACCEPTANCE_CONCURRENCY").ok().and_then(|v| v.trim().parse().ok()).filter(|n| *n > 0).unwrap_or(8)
}
