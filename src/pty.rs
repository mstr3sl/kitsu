//! Own one controlling terminal per shell. Shell I/O never blocks the window loop.
use crate::{Event, Proxy};
use std::{
    env,
    fs::File,
    io::{self, Read, Write},
    os::unix::{
        io::{AsRawFd, FromRawFd},
        process::CommandExt,
    },
    path::{Path, PathBuf},
    process::{Command, Stdio},
    ptr,
    sync::{Arc, Condvar, Mutex, mpsc},
    thread,
};

#[derive(Default)]
struct Flow {
    pending: Mutex<usize>,
    ready: Condvar,
}
impl Flow {
    fn reserve(&self, bytes: usize) -> bool {
        let mut n = self.pending.lock().unwrap();
        while *n >= 256 * 1024 && *n != usize::MAX {
            n = self.ready.wait(n).unwrap();
        }
        if *n == usize::MAX {
            return false;
        }
        *n += bytes;
        true
    }
    fn ack(&self, bytes: usize) {
        let mut n = self.pending.lock().unwrap();
        if *n != usize::MAX {
            *n = n.saturating_sub(bytes);
            self.ready.notify_one();
        }
    }
    fn cancel(&self) {
        *self.pending.lock().unwrap() = usize::MAX;
        self.ready.notify_all()
    }
}

pub struct Session {
    pid: i32,
    master: File,
    tx: mpsc::Sender<Vec<u8>>,
    flow: Arc<Flow>,
}

fn size(cols: u16, rows: u16) -> libc::winsize {
    libc::winsize {
        ws_col: cols.clamp(2, 4096),
        ws_row: rows.clamp(1, 2048),
        ws_xpixel: 0,
        ws_ypixel: 0,
    }
}

fn pair(cols: u16, rows: u16) -> io::Result<(File, File)> {
    let (mut m, mut s) = (-1, -1);
    // SAFETY: openpty initializes both descriptors on success. Each is owned once.
    unsafe {
        if libc::openpty(
            &mut m,
            &mut s,
            ptr::null_mut(),
            ptr::null_mut(),
            &mut size(cols, rows),
        ) == -1
        {
            return Err(io::Error::last_os_error());
        }
        let files = (File::from_raw_fd(m), File::from_raw_fd(s));
        for fd in [m, s] {
            if libc::fcntl(fd, libc::F_SETFD, libc::FD_CLOEXEC) < 0 {
                return Err(io::Error::last_os_error());
            }
        }
        Ok(files)
    }
}

fn shell(slave: File, cwd: &Path, prefs: &Path, custom: bool) -> io::Result<std::process::Child> {
    let mut cmd = Command::new("/bin/zsh");
    cmd.args(["-l", "-i"])
        .current_dir(cwd)
        .stdin(Stdio::from(slave.try_clone()?))
        .stdout(Stdio::from(slave.try_clone()?))
        .stderr(Stdio::from(slave))
        .env("TERM", "xterm-256color")
        .env("COLORTERM", "truecolor")
        .env("TERM_PROGRAM", "Kitsu")
        .env("TERM_PROGRAM_VERSION", env!("CARGO_PKG_VERSION"))
        .env("SHELL", "/bin/zsh")
        .env_remove("TERM_SESSION_ID")
        .env_remove("COLUMNS")
        .env_remove("LINES")
        .env_remove("KITSU_ZDOTDIR");
    if env::var_os("LANG").is_none() {
        cmd.env("LANG", "en_US.UTF-8");
    }
    if custom {
        let mut zdot = env::current_exe()?
            .parent()
            .unwrap()
            .join("../Resources/zsh");
        if !zdot.join(".zshenv").is_file() {
            zdot = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("shell");
        }
        if let Some(dir) = env::var_os("ZDOTDIR") {
            cmd.env("KITSU_ZDOTDIR", dir);
        }
        cmd.env("ZDOTDIR", zdot).env("KITSU_PREFS", prefs);
    }
    #[cfg(test)]
    cmd.env("KITSU_ZDOTDIR", cwd).env("HOME", cwd);
    // SAFETY: run only async-signal-safe setup in the forked child. Standard streams
    // have already been mapped onto the slave when pre_exec runs.
    unsafe {
        cmd.pre_exec(|| {
            if libc::setsid() == -1 || libc::ioctl(0, libc::TIOCSCTTY.into(), 0) == -1 {
                return Err(io::Error::last_os_error());
            }
            let mut mask: libc::sigset_t = 0;
            libc::sigemptyset(&mut mask);
            if libc::sigprocmask(libc::SIG_SETMASK, &mask, ptr::null_mut()) != 0 {
                return Err(io::Error::last_os_error());
            }
            for sig in [
                libc::SIGPIPE,
                libc::SIGINT,
                libc::SIGQUIT,
                libc::SIGHUP,
                libc::SIGTSTP,
                libc::SIGTTIN,
                libc::SIGTTOU,
                libc::SIGCHLD,
            ] {
                libc::signal(sig, libc::SIG_DFL);
            }
            Ok(())
        });
    }
    cmd.spawn()
}

impl Session {
    pub fn start(
        id: u32,
        cols: u16,
        rows: u16,
        cwd: &Path,
        prefs: &Path,
        custom: bool,
        proxy: Proxy,
    ) -> io::Result<Self> {
        let (master, slave) = pair(cols, rows)?;
        let mut reader = master.try_clone()?;
        let mut writer = master.try_clone()?;
        let mut child = shell(slave, cwd, prefs, custom)?;
        let pid = child.id() as i32;
        let (tx, rx) = mpsc::channel::<Vec<u8>>();
        let flow = Arc::new(Flow::default());
        let inflight = flow.clone();
        let feedback = proxy.clone();
        thread::spawn(move || {
            let mut buf = [0u8; 32768];
            loop {
                match reader.read(&mut buf) {
                    Ok(0) => break,
                    Ok(n) => {
                        if !inflight.reserve(n)
                            || feedback
                                .send_event(Event::Output(id, buf[..n].to_vec()))
                                .is_err()
                        {
                            break;
                        }
                    }
                    Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                    Err(_) => break,
                }
            }
        });
        thread::spawn(move || {
            for bytes in rx {
                if writer.write_all(&bytes).is_err() {
                    break;
                }
            }
        });
        thread::spawn(move || {
            let status = child.wait().ok().and_then(|s| s.code()).unwrap_or(1);
            let _ = proxy.send_event(Event::Exited(id, status));
        });
        Ok(Self {
            pid,
            master,
            tx,
            flow,
        })
    }
    pub fn write(&self, data: Vec<u8>) {
        let _ = self.tx.send(data);
    }
    pub fn ack(&self, n: usize) {
        self.flow.ack(n)
    }
    pub fn resize(&self, cols: u16, rows: u16) {
        // SAFETY: valid master and winsize for the duration of the call.
        unsafe {
            libc::ioctl(self.master.as_raw_fd(), libc::TIOCSWINSZ, &size(cols, rows));
        }
    }
    fn foreground(&self) -> i32 {
        // SAFETY: self owns the open terminal.
        unsafe { libc::tcgetpgrp(self.master.as_raw_fd()) }
    }
    pub fn busy(&self) -> bool {
        let fg = self.foreground();
        fg > 0 && fg != self.pid
    }
    pub fn directory(&self) -> Option<PathBuf> {
        use std::os::unix::ffi::OsStrExt;
        // SAFETY: the Darwin API fills this exact, zero-initialized POD structure.
        unsafe {
            let mut info: libc::proc_vnodepathinfo = std::mem::zeroed();
            let len = std::mem::size_of_val(&info) as i32;
            if libc::proc_pidinfo(
                self.pid,
                libc::PROC_PIDVNODEPATHINFO,
                0,
                ptr::from_mut(&mut info).cast(),
                len,
            ) != len
            {
                return None;
            }
            let bytes = info.pvi_cdir.vip_path.as_flattened();
            let end = bytes.iter().position(|b| *b == 0)?;
            let bytes = std::slice::from_raw_parts(bytes.as_ptr().cast::<u8>(), end);
            Some(PathBuf::from(std::ffi::OsStr::from_bytes(bytes)))
        }
    }
    pub fn reaped(&mut self) {
        self.pid = 0;
    }
}
impl Drop for Session {
    fn drop(&mut self) {
        self.flow.cancel();
        if self.pid > 0 {
            let fg = self.foreground();
            // SAFETY: signal the session's foreground group and its owning shell.
            unsafe {
                if fg > 0 && fg != self.pid {
                    libc::kill(-fg, libc::SIGHUP);
                }
                if fg > 0 {
                    libc::kill(self.pid, libc::SIGHUP);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read_until(master: &mut File, needle: &str) -> String {
        let until = std::time::Instant::now() + std::time::Duration::from_secs(4);
        let mut data = vec![];
        let mut bytes = [0; 4096];
        while std::time::Instant::now() < until {
            let mut fd = libc::pollfd {
                fd: master.as_raw_fd(),
                events: libc::POLLIN,
                revents: 0,
            };
            if unsafe { libc::poll(&mut fd, 1, 3000) } <= 0 {
                break;
            }
            match master.read(&mut bytes) {
                Ok(0) | Err(_) => break,
                Ok(n) => data.extend_from_slice(&bytes[..n]),
            }
            let text = String::from_utf8_lossy(&data);
            if text.contains(needle) {
                return text.into_owned();
            }
        }
        panic!("Missing {needle:?} in {:?}", String::from_utf8_lossy(&data))
    }
    #[test]
    fn real_tty_round_trip() {
        let temp = env::temp_dir().join(format!("kitsu-test-{}", std::process::id()));
        std::fs::create_dir(&temp).unwrap();
        assert!(
            Command::new("/usr/bin/git")
                .args(["init", "-q", "-b", "kitsu-test-branch"])
                .current_dir(&temp)
                .status()
                .unwrap()
                .success()
        );
        let (mut master, slave) = pair(107, 28).unwrap();
        let mut child = shell(slave, &temp, Path::new("/dev/null"), true).unwrap();
        let welcome = read_until(&mut master, "❯");
        assert!(
            welcome.contains("kitsu-test-branch")
                && welcome.contains('\u{e830}')
                && welcome.contains('\u{e831}')
                && welcome.contains('\u{e832}'),
            "{welcome:?}"
        );
        master
            .write_all(b"print -r -- KITSU-$TERM; stty size\n")
            .unwrap();
        let out = read_until(&mut master, "28 107");
        assert!(out.contains("KITSU-xterm-256color"));
        let (tx, _rx) = mpsc::channel();
        let mut session = Session {
            pid: child.id() as i32,
            master: master.try_clone().unwrap(),
            tx,
            flow: Arc::default(),
        };
        assert_eq!(session.directory().unwrap(), temp.canonicalize().unwrap());
        session.resize(81, 21);
        master
            .write_all(b"stty size; /bin/sh -c 'echo READY-$$; exec /bin/sleep 10'\n")
            .unwrap();
        let after = read_until(&mut master, "21 81");
        if !after.split_once("21 81").unwrap().1.contains("READY-") {
            read_until(&mut master, "READY-");
        }
        for _ in 0..100 {
            if session.busy() {
                break;
            }
            thread::sleep(std::time::Duration::from_millis(10));
        }
        assert!(session.busy());
        master.write_all(b"\x03").unwrap();
        let resume = read_until(&mut master, "❯");
        assert!(resume.contains("130"), "{resume:?}");
        assert!(!session.busy());
        master
            .write_all(b"print -r -- SHELL-$TERM; exit 0\r")
            .unwrap();
        read_until(&mut master, "SHELL-xterm-256color");
        for _ in 0..100 {
            if child.try_wait().unwrap().is_some() {
                break;
            }
            thread::sleep(std::time::Duration::from_millis(10));
        }
        assert!(child.try_wait().unwrap().is_some_and(|s| s.success()));
        session.reaped();
        std::fs::remove_dir_all(temp).unwrap();
    }

    #[test]
    fn output_can_be_cancelled_with_unread_bytes() {
        let flow = Flow::default();
        assert!(flow.reserve(256 * 1024));
        flow.ack(256 * 1024);
        assert!(flow.reserve(4096));
        flow.cancel();
        flow.ack(4096);
        assert!(!flow.reserve(1));
    }
}
