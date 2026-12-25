//! Keeps SIGPIPE from ending the game.
//!
//! Whoever writes to a connection that is gone gets this signal, unless each write asks not to, and it ends a program that has
//! made no arrangements. Rust programs ignore it from the start, but the game is Godot's program and we are only a library in
//! it. A plain `write` of Rust's asks; `write_vectored`, which TLS uses, cannot.

/// Blocks the signal for the thread that calls this: for each of ours that writes to connections, before it does. Linux gives
/// it to the thread that writes, so that is enough, and the engine's own threads stay as they are.
#[cfg(unix)]
pub fn block() {
    // SAFETY: `set` is made valid by `sigemptyset` before anything reads it, and nothing keeps a pointer to it.
    unsafe {
        let mut set: libc::sigset_t = std::mem::zeroed();
        libc::sigemptyset(&mut set);
        libc::sigaddset(&mut set, libc::SIGPIPE);
        libc::pthread_sigmask(libc::SIG_BLOCK, &set, std::ptr::null_mut());
    }
}

#[cfg(not(unix))]
pub fn block() {}

/// Whether there are threads of this name (cut off by Linux after 15 letters) and all of them block the signal.
#[cfg(target_os = "linux")]
#[doc(hidden)]
pub fn blocked_in(name: &str) -> bool {
    let of = |task: std::path::PathBuf| {
        if std::fs::read_to_string(task.join("comm")).ok()?.trim_end() != name { return None; }
        let status = std::fs::read_to_string(task.join("status")).ok()?;
        let mask = status.lines().find_map(|l| l.strip_prefix("SigBlk:"))?;
        Some(u64::from_str_radix(mask.trim(), 16).ok()? >> (libc::SIGPIPE - 1) & 1 == 1)
    };
    let all: Vec<bool> = std::fs::read_dir("/proc/self/task").unwrap().flatten().filter_map(|t| of(t.path())).collect();
    !all.is_empty() && all.iter().all(|b| *b)
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use std::io::{IoSlice, Write};
    use std::os::unix::process::ExitStatusExt;
    use std::time::{Duration, Instant};

    /// Every thread that serves guests.
    #[test]
    fn the_bays_threads_are_safe() {
        let bay = crate::start(Default::default()).unwrap();
        let end = Instant::now() + Duration::from_secs(10);
        while !super::blocked_in("dassie-net") { assert!(Instant::now() < end); std::thread::sleep(Duration::from_millis(10)); }
        bay.shutdown().unwrap();
    }

    /// In a program like Godot, which does nothing about the signal: it ends whoever has not blocked it, and only them.
    #[test]
    fn writing_to_nobody_ends_nothing() {
        if let Ok(how) = std::env::var("DASSIE_PIPE") {
            unsafe { libc::signal(libc::SIGPIPE, libc::SIG_DFL) };
            if how == "blocked" { super::block(); }
            let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
            let mut s = std::net::TcpStream::connect(l.local_addr().unwrap()).unwrap();
            drop(l.accept().unwrap());
            // The first may still go out; its answer is that nobody is there.
            let failed = (0..100).any(|_| { std::thread::sleep(Duration::from_millis(5)); s.write_vectored(&[IoSlice::new(b"a"), IoSlice::new(b"b")]).is_err() });
            assert!(failed);
            return;
        }
        let run = |how: &str| {
            std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "sigpipe::tests::writing_to_nobody_ends_nothing"]).env("DASSIE_PIPE", how).output().unwrap().status
        };
        assert_eq!(run("open").signal(), Some(libc::SIGPIPE), "the trap is there");
        assert!(run("blocked").success());
    }
}
