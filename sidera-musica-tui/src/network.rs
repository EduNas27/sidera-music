// PCs da rede (Samba ou SSH) montados pelo GVFS (gio mount). Senhas só no chaveiro (secret-tool).
use crate::util;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

pub fn uri(proto: &str, host: &str, folder: &str, user: &str) -> String {
    let host = host.trim();
    let host = host.split("://").last().unwrap_or(host).trim_end_matches('/');
    let folder = folder.trim().trim_start_matches('/');
    if proto == "ssh" {
        let u = if user.is_empty() { String::new() } else { format!("{user}@") };
        format!("sftp://{u}{host}/{folder}")
    } else {
        format!("smb://{host}/{folder}")
    }
}

/// Roda um comando com tempo limite, mandando `input` para a entrada.
fn run(cmd: &str, args: &[&str], input: Option<&str>, limit: Duration) -> Option<(bool, String, String)> {
    let mut child = Command::new(cmd)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .ok()?;
    if let Some(mut si) = child.stdin.take() {
        if let Some(i) = input {
            let _ = si.write_all(i.as_bytes());
        }
    }
    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if start.elapsed() > limit => {
                let _ = child.kill();
                break;
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(50)),
            Err(_) => return None,
        }
    }
    let out = child.wait_with_output().ok()?;
    Some((
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    ))
}

pub fn secret_get(uri: &str) -> Option<String> {
    if !util::has_cmd("secret-tool") {
        return None;
    }
    let (ok, out, _) = run("secret-tool", &["lookup", "app", "sidera-musica-tui", "uri", uri], None, Duration::from_secs(10))?;
    if ok && !out.is_empty() { Some(out) } else { None }
}

pub fn secret_set(uri: &str, password: &str) -> bool {
    if !util::has_cmd("secret-tool") {
        return false;
    }
    let label = format!("Sidera Música TUI: {uri}");
    run(
        "secret-tool",
        &["store", "--label", &label, "app", "sidera-musica-tui", "uri", uri],
        Some(password),
        Duration::from_secs(20),
    )
    .map(|r| r.0)
    .unwrap_or(false)
}

fn local_path(uri: &str) -> Option<PathBuf> {
    let (_, out, _) = run("gio", &["info", uri], None, Duration::from_secs(10))?;
    for l in out.lines() {
        if let Some(p) = l.strip_prefix("local path:") {
            let p = PathBuf::from(p.trim());
            if p.exists() {
                return Some(p);
            }
        }
    }
    None
}

/// Monta (se preciso) e devolve a pasta local da fonte de rede.
pub fn resolve(proto: &str, host: &str, folder: &str, user: &str, domain: &str, password: Option<&str>) -> Result<PathBuf, String> {
    if !util::has_cmd("gio") {
        return Err(t!("O GVFS (comando gio) não está instalado.").into());
    }
    let u = uri(proto, host, folder, user);
    if let Some(p) = local_path(&u) {
        return Ok(p);
    }
    let mount_root = if proto == "ssh" {
        // sftp://user@host/
        let rest = &u["sftp://".len()..];
        format!("sftp://{}/", rest.split('/').next().unwrap_or(""))
    } else {
        let rest = &u["smb://".len()..];
        let mut it = rest.splitn(3, '/');
        format!("smb://{}/{}", it.next().unwrap_or(""), it.next().unwrap_or(""))
    };
    let saved = if password.is_none() { secret_get(&u) } else { None };
    let pw = password.map(|s| s.to_string()).or(saved).unwrap_or_default();
    let user = if user.is_empty() { util::username() } else { user.to_string() };
    let domain = if domain.is_empty() { "WORKGROUP" } else { domain };
    let answers = if proto == "ssh" { format!("{pw}\n") } else { format!("{user}\n{domain}\n{pw}\n") };
    let r = run("gio", &["mount", &mount_root], Some(&answers), Duration::from_secs(40));
    if let Some(p) = local_path(&u) {
        return Ok(p);
    }
    let msg = r
        .map(|(_, o, e)| if e.trim().is_empty() { o } else { e })
        .unwrap_or_default()
        .trim()
        .lines()
        .last()
        .unwrap_or("")
        .to_string();
    Err(if msg.is_empty() { t!("Não foi possível conectar.").into() } else { msg })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn uris() {
        assert_eq!(uri("smb", "smb://pc-sala/", "/Musicas", ""), "smb://pc-sala/Musicas");
        assert_eq!(uri("ssh", "192.168.0.9", "home/edu/Music", "edu"), "sftp://edu@192.168.0.9/home/edu/Music");
    }
}
