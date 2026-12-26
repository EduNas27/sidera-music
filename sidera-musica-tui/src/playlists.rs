// Playlists, favoritas e M3U/M3U8 (caminho + #EXTINF artista - título + #EXTALB).
use crate::library::{Track, track_key};
use crate::util;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};

/// Um item guarda caminho e metadados: se o arquivo mudar de lugar, ainda é achado.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Item {
    pub path: PathBuf,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub duration: f64,
}
impl Item {
    pub fn from_track(t: &Track) -> Item {
        Item {
            path: t.path.clone(),
            title: t.info.title.clone(),
            artist: t.info.artist.clone(),
            album: t.info.album.clone(),
            duration: t.info.duration,
        }
    }
    pub fn key(&self) -> String {
        track_key(&self.artist, &self.title, &self.album)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Playlist {
    pub id: String,
    pub name: String,
    pub items: Vec<Item>,
}

#[derive(Default, Serialize, Deserialize)]
pub struct Store {
    pub playlists: Vec<Playlist>,
}
impl Store {
    /// Cria uma playlist no fim da lista e devolve o id dela.
    pub fn add(&mut self, name: String, items: Vec<Item>) -> String {
        let mut n = util::now_ms();
        while self.playlists.iter().any(|p| p.id == format!("pl{n}")) {
            n += 1;
        }
        let id = format!("pl{n}");
        self.playlists.push(Playlist { id: id.clone(), name, items });
        id
    }
}

fn file(name: &str) -> PathBuf {
    util::data_dir().join(format!("{name}.json"))
}
pub fn load_json<T: for<'a> Deserialize<'a> + Default>(name: &str) -> T {
    std::fs::read(file(name)).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}
pub fn save_json<T: Serialize>(name: &str, v: &T) {
    if let Ok(b) = serde_json::to_vec_pretty(v) {
        let _ = util::write_atomic(&file(name), &b);
    }
}

pub fn load_favorites() -> BTreeSet<String> {
    load_json::<Vec<String>>("favoritas").into_iter().collect()
}
pub fn save_favorites(f: &BTreeSet<String>) {
    save_json("favoritas", &f.iter().collect::<Vec<_>>());
}

/// Índice para achar músicas da biblioteca pelo caminho ou pelos metadados.
pub struct Resolver {
    by_path: HashMap<PathBuf, usize>,
    by_key: HashMap<String, usize>,
    by_artist_title: HashMap<String, usize>,
}
impl Resolver {
    pub fn new(tracks: &[Track]) -> Resolver {
        let mut r = Resolver { by_path: HashMap::new(), by_key: HashMap::new(), by_artist_title: HashMap::new() };
        for (i, t) in tracks.iter().enumerate() {
            r.by_path.insert(t.path.clone(), i);
            r.by_key.entry(t.key()).or_insert(i);
            r.by_artist_title
                .entry(format!("{}|{}", util::norm(&t.info.artist), util::norm(&t.info.title)))
                .or_insert(i);
        }
        r
    }
    /// Primeiro pelo caminho; se o arquivo mudou de lugar, por artista+título+álbum; por fim artista+título.
    pub fn find(&self, it: &Item) -> Option<usize> {
        if let Some(i) = self.by_path.get(&it.path) {
            return Some(*i);
        }
        if !it.title.is_empty() {
            if let Some(i) = self.by_key.get(&it.key()) {
                return Some(*i);
            }
            if !it.artist.is_empty() {
                return self.by_artist_title.get(&format!("{}|{}", util::norm(&it.artist), util::norm(&it.title))).copied();
            }
        }
        None
    }
    pub fn by_key(&self, k: &str) -> Option<usize> {
        self.by_key.get(k).copied()
    }
}

// ---------- M3U ----------
pub fn export_m3u(name: &str, items: &[Item]) -> String {
    let clean = |s: &str| s.replace(['\r', '\n'], " ");
    let mut out = vec!["#EXTM3U".to_string(), format!("#PLAYLIST:{}", clean(name))];
    for t in items {
        let d = if t.duration > 0.0 { t.duration.round() as i64 } else { -1 };
        out.push(format!("#EXTINF:{d},{} - {}", clean(&t.artist), clean(&t.title)));
        if !t.album.is_empty() {
            out.push(format!("#EXTALB:{}", clean(&t.album)));
        }
        out.push(t.path.to_string_lossy().into_owned());
    }
    out.join("\n") + "\n"
}

/// Lê uma M3U/M3U8. `file` serve para resolver caminhos relativos e dar o nome padrão.
pub fn parse_m3u(text: &str, file: &Path) -> (String, Vec<Item>) {
    let mut name = file
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default()
        .trim_end_matches(".m3u8")
        .trim_end_matches(".M3U8")
        .trim_end_matches(".m3u")
        .trim_end_matches(".M3U")
        .to_string();
    let base = file.parent().map(|p| p.to_path_buf()).unwrap_or_default();
    let mut items = vec![];
    let mut info: Option<(f64, String)> = None;
    let mut album: Option<String> = None;
    for raw in text.trim_start_matches('\u{feff}').lines() {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        if let Some(n) = line.strip_prefix("#PLAYLIST:") {
            if !n.trim().is_empty() {
                name = n.trim().to_string();
            }
            continue;
        }
        if let Some(rest) = line.strip_prefix("#EXTINF:") {
            info = rest.split_once(',').map(|(d, label)| {
                let d: f64 = d.split_whitespace().next().unwrap_or("").parse().unwrap_or(0.0);
                (d.max(0.0), label.trim().to_string())
            });
            continue;
        }
        if let Some(a) = line.strip_prefix("#EXTALB:") {
            album = Some(a.trim().to_string());
            continue;
        }
        if line.starts_with('#') {
            continue;
        }
        let mut p = line.to_string();
        if let Some(r) = p.strip_prefix("file://") {
            p = util::url_decode(r);
        }
        let p = p.replace('\\', "/");
        let mut path = PathBuf::from(&p);
        if !path.is_absolute() {
            path = base.join(path);
        }
        let (mut artist, mut title) = (String::new(), String::new());
        if let Some((_, label)) = &info {
            match label.split_once(" - ") {
                Some((a, t)) => {
                    artist = a.trim().into();
                    title = t.trim().into();
                }
                None => title = label.clone(),
            }
        }
        if title.is_empty() {
            title = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        }
        items.push(Item {
            path,
            title,
            artist,
            album: album.take().unwrap_or_default(),
            duration: info.take().map(|i| i.0).unwrap_or(0.0),
        });
    }
    (name, items)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::SourceType;
    use crate::tags::Info;

    fn track(path: &str, artist: &str, title: &str, album: &str) -> Track {
        Track {
            id: 0,
            path: path.into(),
            info: Info { title: title.into(), artist: artist.into(), album: album.into(), duration: 200.0, ..Default::default() },
            source_id: String::new(),
            source_type: SourceType::Pasta,
            added: 0,
            copies: 1,
        }
    }

    #[test]
    fn le_m3u8_com_extinf_e_extalb() {
        let txt = "\u{feff}#EXTM3U\n#PLAYLIST:Viagem\n#EXTINF:215,Djavan - Flor de Lis\n#EXTALB:A Voz, o Violão\n/m/djavan/01.flac\n\n#EXTINF:-1,Sem Artista\nrelativa/02.mp3\nfile:///m/x%20y.ogg\n";
        let (name, items) = parse_m3u(txt, Path::new("/pl/minha.m3u8"));
        assert_eq!(name, "Viagem");
        assert_eq!(items.len(), 3);
        assert_eq!(items[0].artist, "Djavan");
        assert_eq!(items[0].title, "Flor de Lis");
        assert_eq!(items[0].album, "A Voz, o Violão");
        assert_eq!(items[0].duration, 215.0);
        assert_eq!(items[1].path, PathBuf::from("/pl/relativa/02.mp3"));
        assert_eq!(items[1].title, "Sem Artista");
        assert_eq!(items[1].album, "");
        assert_eq!(items[2].path, PathBuf::from("/m/x y.ogg"));
        assert_eq!(items[2].title, "x y");
    }

    #[test]
    fn exporta_e_le_de_volta() {
        let it = vec![Item { path: "/m/a.flac".into(), title: "Título".into(), artist: "Artista".into(), album: "Álbum".into(), duration: 61.4 }];
        let txt = export_m3u("Minha", &it);
        assert!(txt.contains("#EXTINF:61,Artista - Título"));
        assert!(txt.contains("#EXTALB:Álbum"));
        let (n, back) = parse_m3u(&txt, Path::new("/x/y.m3u8"));
        assert_eq!(n, "Minha");
        assert_eq!(back[0].path, it[0].path);
        assert_eq!(back[0].album, "Álbum");
    }

    #[test]
    fn acha_pelo_caminho_ou_pelos_metadados() {
        let lib = vec![
            track("/novo/lugar/flor.flac", "Djavan", "Flor de Lis", "A Voz, o Violão"),
            track("/m/outra.mp3", "Elis Regina", "Como Nossos Pais", "Falso Brilhante"),
        ];
        let r = Resolver::new(&lib);
        // mesmo caminho
        let a = Item { path: "/m/outra.mp3".into(), title: "x".into(), artist: "y".into(), album: String::new(), duration: 0.0 };
        assert_eq!(r.find(&a), Some(1));
        // arquivo mudou de lugar: acha por artista/título/álbum, sem ligar para acento e caixa
        let b = Item { path: "/antigo/flor.flac".into(), title: "flor de lis".into(), artist: "DJAVAN".into(), album: "A voz o violao".into(), duration: 0.0 };
        assert_eq!(r.find(&b), Some(0));
        // sem álbum na playlist: artista + título
        let c = Item { path: "/x.mp3".into(), title: "Como nossos pais".into(), artist: "Elis Regina".into(), album: String::new(), duration: 0.0 };
        assert_eq!(r.find(&c), Some(1));
        let d = Item { path: "/x.mp3".into(), title: "Inexistente".into(), artist: "Ninguém".into(), album: String::new(), duration: 0.0 };
        assert_eq!(r.find(&d), None);
    }
}
