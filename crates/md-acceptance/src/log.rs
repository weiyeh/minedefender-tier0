//! The captured log: every in-process service writes its `tracing` output
//! into one buffer so a scenario can assert that a secret carried through
//! the proxy never reached a log line (R4, R21). Installed once by the
//! runner before the first scenario; shared by all of them (a stricter
//! check than per-box: nothing in the whole process may log the secret).

use std::sync::{Arc, Mutex, OnceLock};

static LOG: OnceLock<Arc<Mutex<Vec<u8>>>> = OnceLock::new();

#[derive(Clone)]
struct LogWriter(Arc<Mutex<Vec<u8>>>);

impl std::io::Write for LogWriter {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl<'a> tracing_subscriber::fmt::MakeWriter<'a> for LogWriter {
    type Writer = LogWriter;

    fn make_writer(&'a self) -> Self::Writer {
        self.clone()
    }
}

fn buffer() -> &'static Arc<Mutex<Vec<u8>>> {
    LOG.get_or_init(|| {
        let buf = Arc::new(Mutex::new(Vec::new()));
        // DEBUG is the most verbose level any service crate logs at (none
        // uses `trace!`); hyper/h2 trace lines would only cost CPU.
        let _ = tracing_subscriber::fmt()
            .with_max_level(tracing::Level::DEBUG)
            .with_writer(LogWriter(buf.clone()))
            .with_ansi(false)
            .try_init();
        buf
    })
}

/// Install the capturing subscriber (idempotent).
pub fn install() {
    let _ = buffer();
}

/// Everything logged so far, lossily decoded.
pub fn captured() -> String {
    String::from_utf8_lossy(&buffer().lock().unwrap_or_else(|e| e.into_inner())).into_owned()
}

/// True when `needle` was logged by anything in the process.
pub fn contains(needle: &str) -> bool {
    crate::bytes_contain(&buffer().lock().unwrap_or_else(|e| e.into_inner()), needle.as_bytes())
}
