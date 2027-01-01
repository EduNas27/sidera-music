// Biblioteca: fontes (pastas, pendrives/HDs externos, PCs da rede), leitura em segundo plano,
// cache por caminho+data+tamanho e músicas repetidas aparecendo uma vez só.
use crate::config::Source;
use crate::tags::{self, Info};
use crate::{network, util};
use crossbeam_channel::{Receiver, Sender, bounded, unbounded};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, UNIX_EPOCH};

const CACHE_VERSION: u32 = 1;
const TIME_LIMIT: Duration = Duration::from_secs(8);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SourceType {
    Pasta,
    Removivel,
    Rede,
}
impl SourceType {
    fn priority(self) -> u8 {
        match self {
            SourceType::Pasta => 0,
            SourceType::Removivel => 1,
            SourceType::Rede => 2,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Track {
    pub id: u64,
    pub path: PathBuf,
    pub info: Info,
    pub source_id: String,
    pub source_type: SourceType,
    pub added: i64,
    pub copies: u32,
}
impl Track {
    pub fn key(&self) -> String {
        track_key(&self.info.artist, &self.info.title, &self.info.album)
    }
    pub fn album_key(&self) -> String {
        format!("{}|{}", util::norm(&self.info.album_artist), util::norm(&self.info.album))
    }
}

/// Chave de uma música (favoritas, estatísticas, playlists): artista|título|álbum normalizados.
pub fn track_key(artist: &str, title: &str, album: &str) -> String {
    format!("{}|{}|{}", util::norm(artist), util::norm(title), util::norm(album))
}

/// Situação de uma fonte na tela de Fontes.
#[derive(Clone, Debug)]
pub struct SourceStatus {
    pub id: String,
    pub name: String,
    pub kind: SourceType,
    pub path: Option<PathBuf>,
    pub available: bool,
    pub error: Option<String>,
    /// None = ainda contando
    pub total: Option<usize>,
    pub done: usize,
    pub scanning: bool,
    pub queued: bool,
}

pub enum ScanEvent {
    Sources(u64, Vec<SourceStatus>),
    Partial(u64, Vec<Track>),
    Done(u64, Vec<Track>),
}

// ---------- fontes ----------
pub fn removable_roots() -> Vec<PathBuf> {
    let u = util::username();
    vec![PathBuf::from(format!("/run/media/{}", u)), PathBuf::from(format!("/media/{}", u))]
}

pub fn removable_devices() -> Vec<(String, PathBuf)> {
    let mut out = vec![];
    for root in removable_roots() {
        let Ok(rd) = std::fs::read_dir(&root) else { continue };
        for e in rd.flatten() {
            if e.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                out.push((e.file_name().to_string_lossy().into_owned(), e.path()));
            }
        }
    }
    out.sort();
    out
}

/// Pastas de música padrão do usuário (XDG_MUSIC_DIR, ~/Músicas, ~/Música, ~/Music), as que existem.
pub fn music_candidates() -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = vec![];
    let mut add = |p: PathBuf| {
        if p.is_dir() && !out.contains(&p) {
            out.push(p);
        }
    };
    if let Ok(f) = std::fs::read_to_string(util::home().join(".config/user-dirs.dirs")) {
        for l in f.lines() {
            if let Some(v) = l.strip_prefix("XDG_MUSIC_DIR=") {
                let v = v.trim().trim_matches('"').replace("$HOME", &util::home().to_string_lossy());
                add(PathBuf::from(v));
            }
        }
    }
    for n in ["Músicas", "Música", "Music"] {
        add(util::home().join(n));
    }
    out
}

fn norm_dir(p: &Path) -> String {
    let p = std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    let mut s = p.to_string_lossy().into_owned();
    if !s.ends_with('/') {
        s.push('/');
    }
    s
}

pub enum AddResult {
    Ok { merged: Vec<String> },
    Covered(String),
    NotFound,
}

/// Adiciona uma pasta. Uma pasta já coberta por outra fonte não entra; fontes de dentro dela são juntadas.
pub fn add_folder(sources: &mut Vec<Source>, p: &Path) -> AddResult {
    if !p.is_dir() {
        return AddResult::NotFound;
    }
    let np = norm_dir(p);
    for s in sources.iter() {
        if let Source::Pasta { caminho, nome, .. } = s {
            if np.starts_with(&norm_dir(caminho)) {
                return AddResult::Covered(nome.clone());
            }
        }
    }
    let mut merged = vec![];
    sources.retain(|s| match s {
        Source::Pasta { caminho, nome, .. } if norm_dir(caminho).starts_with(&np) => {
            merged.push(nome.clone());
            false
        }
        _ => true,
    });
    let nome = p.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| p.display().to_string());
    sources.push(Source::Pasta { id: format!("dir:{}", util::short_hash(&p.to_string_lossy())), nome, caminho: p.to_path_buf() });
    AddResult::Ok { merged }
}

fn resolve_sources(sources: &[Source]) -> Vec<SourceStatus> {
    let mut out = vec![];
    for s in sources {
        match s {
            Source::Pasta { id, nome, caminho } => out.push(SourceStatus {
                id: id.clone(),
                name: nome.clone(),
                kind: SourceType::Pasta,
                available: caminho.is_dir(),
                error: if caminho.is_dir() { None } else { Some(t!("Pasta não encontrada").into()) },
                path: Some(caminho.clone()),
                total: None,
                done: 0,
                scanning: false,
                queued: false,
            }),
            Source::Rede { id, nome, protocolo, endereco, pasta, usuario, dominio } => {
                let r = network::resolve(protocolo, endereco, pasta, usuario, dominio, None);
                out.push(SourceStatus {
                    id: id.clone(),
                    name: nome.clone(),
                    kind: SourceType::Rede,
                    available: r.is_ok(),
                    error: r.as_ref().err().cloned(),
                    path: r.ok(),
                    total: None,
                    done: 0,
                    scanning: false,
                    queued: false,
                })
            }
        }
    }
    for (name, p) in removable_devices() {
        out.push(SourceStatus {
            id: format!("usb:{}", p.display()),
            name,
            kind: SourceType::Removivel,
            path: Some(p),
            available: true,
            error: None,
            total: None,
            done: 0,
            scanning: false,
            queued: false,
        });
    }
    out
}

// ---------- cache ----------
#[derive(Serialize, Deserialize)]
struct CacheEntry {
    mtime: i64,
    size: u64,
    info: Info,
}
#[derive(Serialize, Deserialize, Default)]
struct CacheFile {
    v: u32,
    items: HashMap<PathBuf, CacheEntry>,
}
fn cache_path() -> PathBuf {
    util::cache_dir().join("biblioteca.json")
}
fn load_cache() -> HashMap<PathBuf, CacheEntry> {
    std::fs::read(cache_path())
        .ok()
        .and_then(|b| serde_json::from_slice::<CacheFile>(&b).ok())
        .filter(|c| c.v == CACHE_VERSION)
        .map(|c| c.items)
        .unwrap_or_default()
}
fn save_cache(items: &HashMap<PathBuf, CacheEntry>) {
    #[derive(Serialize)]
    struct Out<'a> {
        v: u32,
        items: &'a HashMap<PathBuf, CacheEntry>,
    }
    if let Ok(b) = serde_json::to_vec(&Out { v: CACHE_VERSION, items }) {
        let _ = util::write_atomic(&cache_path(), &b);
    }
}

/// Tira um arquivo do cache (depois de editar as tags).
pub fn forget_cached(paths: &[PathBuf]) {
    let mut c = load_cache();
    for p in paths {
        c.remove(p);
    }
    save_cache(&c);
}

// ---------- leitura das tags com limite de tempo ----------
struct Reader {
    tx: Sender<PathBuf>,
    rx: Receiver<Info>,
}
impl Reader {
    fn new() -> Reader {
        let (tx, jrx) = unbounded::<PathBuf>();
        let (jtx, rx) = bounded::<Info>(1);
        std::thread::Builder::new()
            .name("leitor-tags".into())
            .spawn(move || {
                for p in jrx {
                    if jtx.send(tags::read(&p)).is_err() {
                        break;
                    }
                }
            })
            .ok();
        Reader { tx, rx }
    }
}
/// Um arquivo estranho não trava a leitura: depois de 8 s o leitor é abandonado e outro assume.
fn read_limited(reader: &mut Reader, p: &Path) -> Info {
    if reader.tx.send(p.to_path_buf()).is_ok() {
        if let Ok(i) = reader.rx.recv_timeout(TIME_LIMIT) {
            return i;
        }
    }
    *reader = Reader::new();
    let mut i = Info::default();
    i.title = p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    i.album = p.parent().and_then(|x| x.file_name()).map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    i.album_artist = crate::lingua::SEM_ARTISTA.into();
    i.artist = i.album_artist.clone();
    i.format = p.extension().map(|e| e.to_string_lossy().to_ascii_uppercase()).unwrap_or_default();
    i
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>, depth: u32, geracao: &AtomicU64, my: u64) {
    if depth > 12 || geracao.load(Ordering::Relaxed) != my {
        return;
    }
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    let mut entries: Vec<_> = rd.flatten().collect();
    entries.sort_by_key(|e| e.file_name());
    for e in entries {
        let name = e.file_name();
        if name.to_string_lossy().starts_with('.') {
            continue;
        }
        let Ok(ft) = e.file_type() else { continue };
        let p = e.path();
        if ft.is_dir() {
            walk(&p, out, depth + 1, geracao, my);
        } else if ft.is_file() && tags::is_audio(&p) {
            // só arquivo comum: FIFO, socket e afins ficam de fora
            out.push(p);
        } else if ft.is_symlink() {
            if let Ok(m) = std::fs::metadata(&p) {
                if m.is_file() && tags::is_audio(&p) {
                    out.push(p);
                } else if m.is_dir() {
                    walk(&p, out, depth + 1, geracao, my);
                }
            }
        }
    }
}

/// Músicas repetidas: uma só, preferindo a cópia local.
pub fn dedupe(tracks: Vec<Track>) -> Vec<Track> {
    let mut best: HashMap<String, usize> = HashMap::new();
    let mut out: Vec<Track> = Vec::with_capacity(tracks.len());
    for t in tracks {
        let k = format!(
            "{}|{}|{}|{}",
            util::norm(&t.info.artist),
            util::norm(&t.info.title),
            util::norm(&t.info.album),
            (t.info.duration / 5.0).round() as i64
        );
        match best.get(&k) {
            None => {
                best.insert(k, out.len());
                out.push(Track { copies: 1, ..t });
            }
            Some(&i) => {
                let cur = &mut out[i];
                let copies = cur.copies + 1;
                if t.source_type.priority() < cur.source_type.priority() {
                    *cur = Track { copies, ..t };
                } else {
                    cur.copies = copies;
                }
            }
        }
    }
    out
}

/// Leitor da biblioteca: cada leitura nova (remover, adicionar, atualizar) cancela a anterior.
pub struct Scanner {
    pub geracao: Arc<AtomicU64>,
    pub tx: Sender<ScanEvent>,
}

impl Scanner {
    pub fn start(&self, sources: Vec<Source>) -> u64 {
        let my = self.geracao.fetch_add(1, Ordering::SeqCst) + 1;
        let geracao = self.geracao.clone();
        let tx = self.tx.clone();
        std::thread::Builder::new()
            .name("biblioteca".into())
            .spawn(move || scan(sources, geracao, my, tx))
            .ok();
        my
    }
    /// Cancela a leitura em andamento (o que já foi lido continua na biblioteca e no cache).
    pub fn cancel(&self) {
        self.geracao.fetch_add(1, Ordering::SeqCst);
    }
}

fn scan(sources: Vec<Source>, geracao: Arc<AtomicU64>, my: u64, tx: Sender<ScanEvent>) {
    let live = || geracao.load(Ordering::SeqCst) == my;
    let mut info = resolve_sources(&sources);
    for s in info.iter_mut() {
        s.queued = s.available && s.path.is_some();
    }
    let _ = tx.send(ScanEvent::Sources(my, info.clone()));
    let mut cache = load_cache();
    let mut reader = Reader::new();
    let mut tracks: Vec<Track> = vec![];
    let mut seen: HashSet<PathBuf> = HashSet::new();
    let mut since_save = 0usize;
    for si in 0..info.len() {
        if !live() {
            return;
        }
        if !info[si].queued {
            continue;
        }
        info[si].queued = false;
        info[si].scanning = true;
        let _ = tx.send(ScanEvent::Sources(my, info.clone()));
        let root = info[si].path.clone().unwrap();
        let mut found = vec![];
        walk(&root, &mut found, 0, &geracao, my);
        found.retain(|f| seen.insert(f.clone()));
        info[si].total = Some(found.len());
        let _ = tx.send(ScanEvent::Sources(my, info.clone()));
        for (i, f) in found.iter().enumerate() {
            if !live() {
                if since_save > 0 {
                    save_cache(&cache);
                }
                return;
            }
            let Ok(meta) = std::fs::metadata(f) else { continue };
            if !meta.is_file() {
                continue;
            }
            let mtime = meta.modified().ok().and_then(|m| m.duration_since(UNIX_EPOCH).ok()).map(|d| d.as_millis() as i64).unwrap_or(0);
            let size = meta.len();
            let ti = match cache.get(f) {
                Some(c) if c.mtime == mtime && c.size == size => c.info.clone(),
                _ => {
                    let ti = read_limited(&mut reader, f);
                    cache.insert(f.clone(), CacheEntry { mtime, size, info: ti.clone() });
                    since_save += 1;
                    ti
                }
            };
            tracks.push(Track {
                id: util::fnv(f.to_string_lossy().as_bytes()),
                path: f.clone(),
                info: ti,
                source_id: info[si].id.clone(),
                source_type: info[si].kind,
                added: mtime / 1000,
                copies: 1,
            });
            if (i + 1) % 25 == 0 || i + 1 == found.len() {
                info[si].done = i + 1;
                let _ = tx.send(ScanEvent::Sources(my, info.clone()));
            }
            if (i + 1) % 400 == 0 {
                let _ = tx.send(ScanEvent::Partial(my, dedupe(tracks.clone())));
                if since_save > 0 {
                    save_cache(&cache);
                    since_save = 0;
                }
            }
        }
        info[si].scanning = false;
        info[si].done = found.len();
        let _ = tx.send(ScanEvent::Sources(my, info.clone()));
        let _ = tx.send(ScanEvent::Partial(my, dedupe(tracks.clone())));
    }
    if since_save > 0 || !cache_path().exists() {
        // não guarda no cache o que saiu da biblioteca há muito tempo: só o que foi visto agora
        cache.retain(|p, _| seen.contains(p) || !p.starts_with("/run/media") && !p.starts_with("/media"));
        save_cache(&cache);
    }
    if live() {
        let _ = tx.send(ScanEvent::Done(my, dedupe(tracks)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn t(path: &str, artist: &str, title: &str, album: &str, dur: f64, st: SourceType) -> Track {
        Track {
            id: util::fnv(path.as_bytes()),
            path: path.into(),
            info: Info { title: title.into(), artist: artist.into(), album: album.into(), duration: dur, ..Default::default() },
            source_id: "x".into(),
            source_type: st,
            added: 0,
            copies: 1,
        }
    }
    #[test]
    fn repetidas_aparecem_uma_vez_preferindo_a_local() {
        let v = vec![
            t("/rede/a.mp3", "Caetano Veloso", "Sozinho", "Prenda Minha", 200.0, SourceType::Rede),
            t("/usb/a.mp3", "caetano veloso", "Sozinho!", "Prenda minha", 201.0, SourceType::Removivel),
            t("/home/a.flac", "Caetano Veloso", "Sozinho", "Prenda Minha", 199.0, SourceType::Pasta),
            t("/home/b.flac", "Caetano Veloso", "Sozinho (ao vivo)", "Prenda Minha", 199.0, SourceType::Pasta),
        ];
        let d = dedupe(v);
        assert_eq!(d.len(), 2);
        let s = d.iter().find(|x| x.info.title == "Sozinho").unwrap();
        assert_eq!(s.path, PathBuf::from("/home/a.flac"));
        assert_eq!(s.copies, 3);
    }
    #[test]
    fn pasta_coberta_nao_entra_e_de_dentro_e_juntada() {
        let base = std::env::temp_dir().join(format!("sidera-teste-{}", std::process::id()));
        let inner = base.join("Rock");
        std::fs::create_dir_all(&inner).unwrap();
        let mut s = vec![];
        assert!(matches!(add_folder(&mut s, &inner), AddResult::Ok { .. }));
        assert!(matches!(add_folder(&mut s, &inner), AddResult::Covered(_)));
        match add_folder(&mut s, &base) {
            AddResult::Ok { merged } => assert_eq!(merged, vec!["Rock".to_string()]),
            _ => panic!(),
        }
        assert_eq!(s.len(), 1);
        assert!(matches!(add_folder(&mut s, &inner), AddResult::Covered(_)));
        std::fs::remove_dir_all(base).ok();
    }
}
