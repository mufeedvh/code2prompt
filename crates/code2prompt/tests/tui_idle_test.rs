//! Regression test for https://github.com/mufeedvh/code2prompt/issues/352
//!
//! While the TUI is idle (no input), the main loop must block on events instead of
//! busy-polling: the process must not peg a CPU core, and it must still quit promptly
//! on Esc. The test runs the real binary under a pseudo-TTY and measures its CPU time
//! from /proc over a 2s idle window.

#![cfg(target_os = "linux")]

use std::fs;
use std::io::{Read, Write};
use std::os::fd::{FromRawFd, OwnedFd};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

/// Open a pseudo-TTY pair (master, slave) with a fixed window size.
fn open_pty() -> (OwnedFd, OwnedFd) {
    unsafe {
        let mut master: libc::c_int = -1;
        let mut slave: libc::c_int = -1;
        assert_eq!(
            libc::openpty(
                &mut master,
                &mut slave,
                std::ptr::null_mut(),
                std::ptr::null(),
                std::ptr::null()
            ),
            0
        );
        let ws = libc::winsize {
            ws_row: 40,
            ws_col: 120,
            ws_xpixel: 0,
            ws_ypixel: 0,
        };
        assert_eq!(libc::ioctl(slave, libc::TIOCSWINSZ, &ws), 0);
        (OwnedFd::from_raw_fd(master), OwnedFd::from_raw_fd(slave))
    }
}

/// utime + stime of the process, in clock ticks.
fn cpu_ticks(pid: u32) -> u64 {
    let stat = fs::read_to_string(format!("/proc/{pid}/stat")).expect("read /proc stat");
    // Skip "pid (comm)" — comm may contain spaces/parens.
    let rest = stat.rsplit_once(')').expect("comm field").1;
    let fields: Vec<&str> = rest.split_whitespace().collect();
    // rest starts at field 3 (state), so utime (field 14) is index 11 and stime index 12.
    let utime: u64 = fields[11].parse().expect("utime");
    let stime: u64 = fields[12].parse().expect("stime");
    utime + stime
}

struct KillOnDrop(Child);

impl Drop for KillOnDrop {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
fn idle_tui_does_not_busy_loop_and_quits_on_esc() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("main.rs"), "fn main() {}\n").unwrap();

    let (master, slave) = open_pty();
    let child = Command::new(env!("CARGO_BIN_EXE_code2prompt"))
        .arg("--tui")
        .arg(dir.path())
        .stdin(Stdio::from(slave.try_clone().unwrap()))
        .stdout(Stdio::from(slave))
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn code2prompt --tui");
    let mut child = KillOnDrop(child);
    let pid = child.0.id();

    // Drain the pty in the background so the child never blocks writing frames.
    let drain = std::fs::File::from(master.try_clone().unwrap());
    std::thread::spawn(move || {
        let mut drain = drain;
        let mut buf = [0u8; 65536];
        while let Ok(n) = drain.read(&mut buf) {
            if n == 0 {
                break;
            }
        }
    });

    // Let the TUI finish starting up and rendering the initial frame.
    std::thread::sleep(Duration::from_secs(2));

    // Measure CPU over a 2s idle window with no input at all.
    let t0 = cpu_ticks(pid);
    std::thread::sleep(Duration::from_secs(2));
    let t1 = cpu_ticks(pid);
    let hz = unsafe { libc::sysconf(libc::_SC_CLK_TCK) } as u64;
    let cpu_percent = (t1 - t0) as f64 * 100.0 / (hz * 2) as f64;
    assert!(
        cpu_percent < 25.0,
        "idle TUI consumed {cpu_percent:.1}% of a core over 2s (busy-loop regression, issue #352)"
    );

    // Esc must quit the process promptly.
    let mut master = std::fs::File::from(master);
    master.write_all(b"\x1b").expect("send Esc");
    let start = Instant::now();
    let exited = loop {
        if child.0.try_wait().expect("try_wait").is_some() {
            break true;
        }
        if start.elapsed() > Duration::from_secs(5) {
            break false;
        }
        std::thread::sleep(Duration::from_millis(50));
    };
    assert!(exited, "TUI did not exit within 5s after Esc");
}

#[test]
fn rapid_navigation_saves_a_tree_only_prompt_and_reloads_its_template() {
    let dir = tempfile::tempdir().unwrap();
    let vault = dir.path().join("vault");
    fs::create_dir(&vault).unwrap();
    fs::write(vault.join("notes.md"), "private text").unwrap();
    let (master, slave) = open_pty();
    let child = Command::new(env!("CARGO_BIN_EXE_code2prompt"))
        .arg("--tui")
        .arg(&vault)
        .current_dir(dir.path())
        .env("HOME", dir.path())
        .env("XDG_CONFIG_HOME", dir.path())
        .stdin(Stdio::from(slave.try_clone().unwrap()))
        .stdout(Stdio::from(slave))
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let _child = KillOnDrop(child);
    let mut reader = fs::File::from(master.try_clone().unwrap());
    let mut input = fs::File::from(master);
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut buf = [0; 8192];
        while let Ok(n) = reader.read(&mut buf) {
            if n == 0 || tx.send(buf[..n].to_vec()).is_err() {
                break;
            }
        }
    });
    let wait_for = |expected: &str| {
        let deadline = Instant::now() + Duration::from_secs(10);
        let mut bytes = Vec::new();
        while !String::from_utf8_lossy(&bytes).contains(expected) {
            bytes.extend(
                rx.recv_timeout(deadline.saturating_duration_since(Instant::now()))
                    .unwrap_or_else(|_| panic!("waiting for {expected}")),
            );
        }
    };
    wait_for("Selection");
    input.write_all(b"2jj \r").unwrap();
    wait_for("ready");
    input.write_all(b"s4C").unwrap();
    wait_for("Last generated prompt");
    let path = fs::read_dir(dir.path())
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .find(|p| p.extension().is_some_and(|e| e == "md"))
        .unwrap();
    let prompt = fs::read_to_string(path).unwrap();
    assert!(prompt.contains("notes.md"));
    assert!(!prompt.contains("private text"));
    input.write_all(b"2twpk").unwrap();
    wait_for("Custom Templates");
    let library = dir.path().join("code2prompt/templates");
    let saved = fs::read_dir(library)
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    assert_eq!(saved.extension().unwrap(), "hbs");
    assert!(
        fs::read_to_string(saved)
            .unwrap()
            .contains("{{source_tree}}")
    );
    input.write_all(b"\r").unwrap();
    wait_for("Loaded template");
}
