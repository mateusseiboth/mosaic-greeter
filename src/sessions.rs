//! Discovery of login sessions (`.desktop` files) and local users, plus the
//! small state file that remembers the last choice.

use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct Session {
    /// File stem, e.g. `phosh` — stable id used in the state file.
    pub id: String,
    pub name: String,
    pub exec: String,
    pub desktop_names: Option<String>,
}

#[derive(Debug, Clone)]
pub struct User {
    pub login: String,
    pub display: String,
}

const SESSION_DIRS: &[&str] = &[
    "/usr/share/wayland-sessions",
    "/usr/local/share/wayland-sessions",
];

pub fn discover_sessions() -> Vec<Session> {
    let mut dirs: Vec<PathBuf> = SESSION_DIRS.iter().map(PathBuf::from).collect();
    // Extra dir for development on a desktop machine.
    if let Ok(extra) = std::env::var("MOSAIC_SESSION_DIRS") {
        dirs.splice(0..0, extra.split(':').map(PathBuf::from));
    }

    let mut out: Vec<Session> = Vec::new();
    for dir in dirs {
        let Ok(entries) = fs::read_dir(&dir) else { continue };
        let mut paths: Vec<PathBuf> = entries
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|e| e == "desktop"))
            .collect();
        paths.sort();
        for path in paths {
            if let Some(s) = parse_session(&path)
                && !out.iter().any(|o| o.id == s.id)
            {
                out.push(s);
            }
        }
    }
    out
}

fn parse_session(path: &Path) -> Option<Session> {
    let text = fs::read_to_string(path).ok()?;
    let mut in_entry = false;
    let (mut name, mut exec, mut desktop_names) = (None, None, None);
    let mut hidden = false;

    for line in text.lines().map(str::trim) {
        if line.starts_with('[') {
            in_entry = line == "[Desktop Entry]";
            continue;
        }
        if !in_entry {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else { continue };
        match key.trim() {
            "Name" => name = Some(value.trim().to_string()),
            "Exec" => exec = Some(value.trim().to_string()),
            "DesktopNames" => desktop_names = Some(value.trim().trim_end_matches(';').to_string()),
            "Hidden" | "NoDisplay" => hidden |= value.trim() == "true",
            _ => {}
        }
    }
    if hidden {
        return None;
    }
    Some(Session {
        id: path.file_stem()?.to_string_lossy().into_owned(),
        name: name?,
        exec: strip_field_codes(&exec?),
        desktop_names,
    })
}

/// Remove `%f`, `%U`… placeholders, which mean nothing for a session.
fn strip_field_codes(exec: &str) -> String {
    exec.split_whitespace()
        .filter(|tok| !(tok.len() == 2 && tok.starts_with('%')))
        .collect::<Vec<_>>()
        .join(" ")
}

impl Session {
    /// Command and environment handed to greetd's `start_session`.
    ///
    /// The Exec line goes as plain words: with `source_profile` greetd joins
    /// the command with spaces and runs it through `sh -c` itself, so wrapping
    /// it in another `sh -c` would lose everything after the first word.
    pub fn command(&self) -> (Vec<String>, Vec<String>) {
        let cmd: Vec<String> = self.exec.split_whitespace().map(String::from).collect();
        let mut env = vec![
            "XDG_SESSION_TYPE=wayland".to_string(),
            format!("XDG_SESSION_DESKTOP={}", self.id),
        ];
        if let Some(d) = &self.desktop_names {
            env.push(format!("XDG_CURRENT_DESKTOP={d}"));
        }
        (cmd, env)
    }
}

/// Human users from /etc/passwd (uid 1000..60000 with a real shell).
pub fn discover_users() -> Vec<User> {
    let text = fs::read_to_string("/etc/passwd").unwrap_or_default();
    let mut users: Vec<User> = text
        .lines()
        .filter_map(|line| {
            let f: Vec<&str> = line.split(':').collect();
            if f.len() < 7 {
                return None;
            }
            let uid: u32 = f[2].parse().ok()?;
            let shell = f[6];
            if !(1000..60000).contains(&uid) || shell.ends_with("nologin") || shell.ends_with("false") {
                return None;
            }
            let gecos = f[4].split(',').next().unwrap_or("").trim();
            Some(User {
                login: f[0].to_string(),
                display: if gecos.is_empty() { f[0].to_string() } else { gecos.to_string() },
            })
        })
        .collect();
    // Development fallback: on a machine where /etc/passwd lists nobody, show $USER.
    if users.is_empty()
        && let Ok(u) = std::env::var("USER")
    {
        users.push(User { login: u.clone(), display: u });
    }
    users
}

// ---------------------------------------------------------------------------
// Remembered choice: two lines, `user=<login>` and `session=<id>`.

#[derive(Debug, Default)]
pub struct LastChoice {
    pub user: Option<String>,
    pub session: Option<String>,
}

fn state_candidates() -> Vec<PathBuf> {
    let mut v = Vec::new();
    if let Ok(p) = std::env::var("MOSAIC_GREETER_STATE") {
        v.push(PathBuf::from(p));
    }
    v.push(PathBuf::from("/var/cache/mosaic-greeter/state"));
    if let Ok(home) = std::env::var("HOME") {
        v.push(PathBuf::from(home).join(".cache/mosaic-greeter/state"));
    }
    v
}

pub fn load_last() -> LastChoice {
    for path in state_candidates() {
        if let Ok(text) = fs::read_to_string(&path) {
            let mut c = LastChoice::default();
            for line in text.lines() {
                match line.split_once('=') {
                    Some(("user", v)) => c.user = Some(v.to_string()),
                    Some(("session", v)) => c.session = Some(v.to_string()),
                    _ => {}
                }
            }
            return c;
        }
    }
    LastChoice::default()
}

pub fn save_last(user: &str, session: &str) {
    let body = format!("user={user}\nsession={session}\n");
    for path in state_candidates() {
        if let Some(dir) = path.parent() {
            let _ = fs::create_dir_all(dir);
        }
        if fs::write(&path, &body).is_ok() {
            return;
        }
    }
    eprintln!("mosaic-greeter: could not save last session choice");
}
