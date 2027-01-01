// Utilidades pequenas usadas no app todo.
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

pub fn home() -> PathBuf {
    std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("/"))
}

/// Nos testes tudo vai para uma pasta temporária, nunca para os dados de verdade.
#[cfg(test)]
fn xdg(var: &str, _fallback: &[&str]) -> PathBuf {
    std::env::temp_dir().join(format!("sidera-tui-teste-{}", std::process::id())).join(var)
}
#[cfg(not(test))]
fn xdg(var: &str, fallback: &[&str]) -> PathBuf {
    match std::env::var_os(var) {
        Some(v) if !v.is_empty() => PathBuf::from(v),
        _ => fallback.iter().fold(home(), |p, s| p.join(s)),
    }
}

pub const APP: &str = "sidera-musica-tui";

pub fn config_dir() -> PathBuf {
    xdg("XDG_CONFIG_HOME", &[".config"]).join(APP)
}
pub fn data_dir() -> PathBuf {
    xdg("XDG_DATA_HOME", &[".local", "share"]).join(APP)
}
pub fn cache_dir() -> PathBuf {
    xdg("XDG_CACHE_HOME", &[".cache"]).join(APP)
}
pub fn covers_dir() -> PathBuf {
    cache_dir().join("capas")
}
pub fn runtime_dir() -> PathBuf {
    std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir)
}

/// Hash FNV-1a de 64 bits: estável entre execuções (serve para nomes de arquivo e ids).
pub fn fnv(s: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in s {
        h ^= *b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}
pub fn short_hash(s: &str) -> String {
    format!("{:016x}", fnv(s.as_bytes()))
}

/// Normaliza para comparar nomes: minúsculas, sem acento, só letras e números.
pub fn norm(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut space = false;
    for c in s.chars().flat_map(|c| c.to_lowercase()) {
        let c = strip_accent(c);
        if c.is_ascii_alphanumeric() {
            if space && !out.is_empty() {
                out.push(' ');
            }
            space = false;
            out.push(c);
        } else {
            space = true;
        }
    }
    out
}

pub fn strip_accent(c: char) -> char {
    match c {
        'á' | 'à' | 'â' | 'ã' | 'ä' | 'å' => 'a',
        'Á' | 'À' | 'Â' | 'Ã' | 'Ä' | 'Å' => 'A',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'É' | 'È' | 'Ê' | 'Ë' => 'E',
        'í' | 'ì' | 'î' | 'ï' => 'i',
        'Í' | 'Ì' | 'Î' | 'Ï' => 'I',
        'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
        'Ó' | 'Ò' | 'Ô' | 'Õ' | 'Ö' => 'O',
        'ú' | 'ù' | 'û' | 'ü' => 'u',
        'Ú' | 'Ù' | 'Û' | 'Ü' => 'U',
        'ç' => 'c',
        'Ç' => 'C',
        'ñ' => 'n',
        'Ñ' => 'N',
        _ => c,
    }
}

pub fn now_secs() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
}
pub fn now_ms() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0)
}

/// Data local (AAAA-MM-DD) de um instante em segundos.
pub fn local_day(ts: i64) -> String {
    let t = ts as libc::time_t;
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    unsafe { libc::localtime_r(&t, &mut tm) };
    format!("{:04}-{:02}-{:02}", tm.tm_year + 1900, tm.tm_mon + 1, tm.tm_mday)
}
pub fn local_hm() -> String {
    let t = now_secs() as libc::time_t;
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    unsafe { libc::localtime_r(&t, &mut tm) };
    format!("{:02}:{:02}", tm.tm_hour, tm.tm_min)
}

/// 3:07, 1:02:03
/// Taxa em kHz, com o separador da língua: 48000 → "48", 44100 → "44,1".
pub fn fmt_khz(hz: u32) -> String {
    format!("{:.1}", hz as f32 / 1000.0).replace(".0", "").replace('.', crate::lingua::decimal())
}

/// 1.0 → "1", 1.25 → "1,25"
pub fn fmt_speed(v: f32) -> String {
    format!("{v:.2}").trim_end_matches('0').trim_end_matches('.').replace('.', crate::lingua::decimal())
}

pub fn fmt_dur(secs: f64) -> String {
    if !secs.is_finite() || secs < 0.0 {
        return "–:––".into();
    }
    let s = secs.round() as u64;
    if s >= 3600 {
        format!("{}:{:02}:{:02}", s / 3600, (s / 60) % 60, s % 60)
    } else {
        format!("{}:{:02}", s / 60, s % 60)
    }
}
/// "2 h 15 min", "12 min"
pub fn fmt_long(secs: f64) -> String {
    let m = (secs / 60.0).round() as u64;
    if m >= 60 {
        format!("{} h {} min", m / 60, m % 60)
    } else {
        format!("{} min", m)
    }
}
/// 4219 → "4.219"
pub fn fmt_int(n: usize) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push_str(crate::lingua::milhar());
        }
        out.push(c);
    }
    out
}
pub fn plural(n: usize, um: &str, varios: &str) -> String {
    format!("{} {}", fmt_int(n), if n == 1 { um } else { varios })
}

pub fn has_cmd(c: &str) -> bool {
    std::env::var_os("PATH")
        .map(|p| std::env::split_paths(&p).any(|d| is_exec(&d.join(c))))
        .unwrap_or(false)
}
fn is_exec(p: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    p.metadata().map(|m| m.is_file() && m.permissions().mode() & 0o111 != 0).unwrap_or(false)
}

/// Grava um arquivo inteiro ou não grava (arquivo temporário + rename).
pub fn write_atomic(path: &Path, data: &[u8]) -> std::io::Result<()> {
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d)?;
    }
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, data)?;
    std::fs::rename(tmp, path)
}

pub fn file_url(p: &Path) -> String {
    let mut s = String::from("file://");
    for b in p.to_string_lossy().bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'/' | b'-' | b'_' | b'.' | b'~' => s.push(b as char),
            _ => s.push_str(&format!("%{:02X}", b)),
        }
    }
    s
}

pub fn url_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            if let Some(v) = std::str::from_utf8(&b[i + 1..i + 3]).ok().and_then(|h| u8::from_str_radix(h, 16).ok()) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Expande "~" no começo de um caminho digitado.
pub fn expand_tilde(s: &str) -> PathBuf {
    if s == "~" {
        home()
    } else if let Some(r) = s.strip_prefix("~/") {
        home().join(r)
    } else {
        PathBuf::from(s)
    }
}

/// Mostra um caminho com "~" no lugar da pasta pessoal.
pub fn tilde(p: &Path) -> String {
    let h = home();
    match p.strip_prefix(&h) {
        Ok(r) if r.as_os_str().is_empty() => "~".into(),
        Ok(r) => format!("~/{}", r.display()),
        Err(_) => p.display().to_string(),
    }
}

pub fn username() -> String {
    std::env::var("USER").ok().filter(|s| !s.is_empty()).unwrap_or_else(|| {
        let uid = unsafe { libc::getuid() };
        let pw = unsafe { libc::getpwuid(uid) };
        if pw.is_null() {
            return "user".into();
        }
        unsafe { std::ffi::CStr::from_ptr((*pw).pw_name) }.to_string_lossy().into_owned()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn normaliza() {
        assert_eq!(norm("  Música Boa!! (ao vivo) "), "musica boa ao vivo");
        assert_eq!(norm("AC/DC"), "ac dc");
    }
    #[test]
    fn formata() {
        assert_eq!(fmt_dur(187.0), "3:07");
        assert_eq!(fmt_dur(3723.0), "1:02:03");
        assert_eq!(fmt_int(4219), "4.219");
        assert_eq!(fmt_int(125), "125");
    }
    #[test]
    fn url() {
        let p = Path::new("/home/a/Músicas/x y.mp3");
        let u = file_url(p);
        assert!(u.starts_with("file:///home/a/M%C3%BAsicas/x%20y.mp3"));
        assert_eq!(url_decode(&u[7..]), "/home/a/Músicas/x y.mp3");
    }
}
