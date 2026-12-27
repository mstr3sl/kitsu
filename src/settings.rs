use serde_json::{Value, json};
use std::{
    fs, io,
    path::{Path, PathBuf},
    process::Command,
};

pub struct Storage {
    pub home: PathBuf,
    dir: PathBuf,
}
impl Storage {
    pub fn new() -> Self {
        let home = std::env::home_dir().expect("home directory");
        let dir = home.join("Library/Application Support/Kitsu");
        Self { home, dir }
    }
    pub fn prompt(&self) -> PathBuf {
        self.dir.join("prompt.txt")
    }
    pub fn load(&self) -> Value {
        let read = |s: &str| fs::read_to_string(self.dir.join(s)).unwrap_or_default();
        let prefs: Value = serde_json::from_str(&read("preferences.json")).unwrap_or(json!({}));
        json!({"prefs":prefs,"home":self.home,"wall":read("wall.txt"),"logo":read("logo.txt"),
            "os":run("/usr/bin/sw_vers",&["-productVersion"]),
            "chip":run("/usr/sbin/sysctl",&["-n","machdep.cpu.brand_string"]),
            "ram":run("/usr/sbin/sysctl",&["-n","hw.memsize"]).parse::<u64>().unwrap_or_default()/(1<<30),
            "shell":run("/bin/zsh",&["--version"]).split_whitespace().take(2).collect::<Vec<_>>().join(" "),
            "host":run("/bin/hostname",&["-s"]),"version":env!("CARGO_PKG_VERSION")})
    }
    pub fn save(&self, prefs: &Value) -> io::Result<()> {
        let data = serde_json::to_vec_pretty(prefs)?;
        write(&self.dir.join("preferences.json"), &data)?;
        write(&self.prompt(), flags(prefs).as_bytes())
    }
    pub fn image(&self, kind: &str, data: &str) -> io::Result<()> {
        let dest = self.dir.join(if kind == "wall" {
            "wall.txt"
        } else {
            "logo.txt"
        });
        if data.is_empty() {
            if dest.exists() {
                fs::remove_file(&dest)?
            }
            return Ok(());
        }
        if data.len() > 20_000_000
            || !(data.starts_with("data:image/png;base64,")
                || data.starts_with("data:image/jpeg;base64,"))
        {
            return Err(io::Error::other("Please choose a smaller image."));
        }
        write(&dest, data.as_bytes())
    }
}
fn flags(v: &Value) -> String {
    let mark = v["icon"]
        .as_str()
        .filter(|s| ["mac", "user", "none", "bolt"].contains(s))
        .unwrap_or("fox");
    let layout = if v["layout"] == "single" {
        "single"
    } else {
        "two"
    };
    let flag = |key: &str| if v[key] == false { "off" } else { "on" };
    let path = if v["shortPath"] == true {
        "short"
    } else {
        "full"
    };
    format!("{mark} {layout} {} {path} {}\n", flag("git"), flag("host"))
}
fn write(path: &Path, data: &[u8]) -> io::Result<()> {
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;
    fs::create_dir_all(path.parent().unwrap())?;
    let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&tmp)?;
    let result = file.write_all(data).and_then(|_| fs::rename(&tmp, path));
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result
}
fn run(exe: &str, args: &[&str]) -> String {
    Command::new(exe)
        .args(args)
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preferences_are_only_flags() {
        assert_eq!(
            flags(&json!({"icon":"test\ncommand","layout":"single","git":false,"shortPath":true})),
            "fox single off short on\n"
        );
    }
}
