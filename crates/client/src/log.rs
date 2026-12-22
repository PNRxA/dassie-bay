//! What the embedded server and the network thread report, forwarded to Godot's log. They run on threads
//! of their own, and Godot must only be called from the main one: lines wait here until `flush`.
use godot::global::{godot_error, godot_warn};
use std::io;
use std::sync::{Mutex, Once, PoisonError};
use tracing::{Level, Metadata};
use tracing_subscriber::fmt::MakeWriter;

static LINES: Mutex<Vec<(Level, String)>> = Mutex::new(Vec::new());
/// Something is very wrong when more than this waits; the first ones say what.
const MOST: usize = 500;

struct Lines;
struct Line(Level, Vec<u8>);

impl<'a> MakeWriter<'a> for Lines {
    type Writer = Line;
    fn make_writer(&'a self) -> Line { Line(Level::WARN, vec![]) }
    fn make_writer_for(&'a self, meta: &Metadata<'_>) -> Line { Line(*meta.level(), vec![]) }
}
impl io::Write for Line {
    fn write(&mut self, b: &[u8]) -> io::Result<usize> { self.1.extend_from_slice(b); Ok(b.len()) }
    fn flush(&mut self) -> io::Result<()> { Ok(()) }
}
impl Drop for Line {
    fn drop(&mut self) {
        let mut l = LINES.lock().unwrap_or_else(PoisonError::into_inner);
        if !self.1.is_empty() && l.len() < MOST { l.push((self.0, String::from_utf8_lossy(&self.1).trim_end().to_string())); }
    }
}

/// Listen for warnings and errors from now on.
pub fn start() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| { let _ = tracing_subscriber::fmt().with_max_level(Level::WARN).with_ansi(false).without_time().with_level(false).with_writer(Lines).try_init(); });
}
fn take() -> Vec<(Level, String)> { std::mem::take(&mut *LINES.lock().unwrap_or_else(PoisonError::into_inner)) }
/// Main thread only.
pub fn flush() { for (level, l) in take() { if level == Level::ERROR { godot_error!("{l}"); } else { godot_warn!("{l}"); } } }

#[cfg(test)]
mod tests {
    #[test]
    fn other_threads_are_heard() {
        super::start();
        std::thread::spawn(|| { tracing::error!("saving failed: {}", "disk full"); tracing::info!("chatter"); }).join().unwrap();
        let l = super::take();
        assert!(l.iter().any(|(v, t)| *v == tracing::Level::ERROR && t.contains("saving failed: disk full")), "{l:?}");
        assert!(!l.iter().any(|(_, t)| t.contains("chatter")));
    }
}
