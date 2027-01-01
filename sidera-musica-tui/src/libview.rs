// Árvores da Biblioteca: Artistas, Álbuns, Gêneros e Pastas.
use crate::library::{SourceStatus, Track};
use crate::util::norm;
use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum NodeKey {
    Artist(String),
    Album(String),
    Genre(String),
    Folder(PathBuf),
}
impl NodeKey {
    pub fn id(&self) -> String {
        match self {
            NodeKey::Artist(s) => format!("ar:{s}"),
            NodeKey::Album(s) => format!("al:{s}"),
            NodeKey::Genre(s) => format!("ge:{s}"),
            NodeKey::Folder(p) => format!("fo:{}", p.display()),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Node {
    pub key: NodeKey,
    pub label: String,
    pub sub: String,
    pub count: usize,
    pub children: Vec<Node>,
}

#[derive(Clone, Debug)]
pub struct Row {
    pub depth: usize,
    /// para as linhas-guia: em cada nível acima, se ainda há irmãos depois
    pub guides: Vec<bool>,
    pub last: bool,
    pub has_children: bool,
    pub expanded: bool,
    pub key: NodeKey,
    pub label: String,
    pub sub: String,
    pub count: usize,
}

pub const TABS: [&str; 4] = [n!("◉ Artistas"), n!("◎ Álbuns"), n!("♫ Gêneros"), n!("▤ Pastas")];

fn album_label(t: &Track) -> String {
    if t.info.album.is_empty() { t!("Sem álbum").into() } else { t.info.album.clone() }
}

fn albums_of<'a>(tracks: impl Iterator<Item = &'a Track>) -> Vec<Node> {
    let mut m: BTreeMap<String, (String, String, Option<i32>, usize)> = BTreeMap::new();
    for t in tracks {
        let e = m.entry(t.album_key()).or_insert((album_label(t), crate::lingua::artista(&t.info.album_artist).to_string(), t.info.year, 0));
        e.3 += 1;
        if e.2.is_none() {
            e.2 = t.info.year;
        }
    }
    let mut v: Vec<Node> = m
        .into_iter()
        .map(|(k, (label, artist, year, n))| Node {
            key: NodeKey::Album(k),
            label,
            sub: match year {
                Some(y) => format!("{artist} · {y}"),
                None => artist,
            },
            count: n,
            children: vec![],
        })
        .collect();
    v.sort_by(|a, b| norm(&a.label).cmp(&norm(&b.label)));
    v
}

pub fn build(tab: usize, tracks: &[Track], sources: &[SourceStatus]) -> Vec<Node> {
    match tab {
        0 => {
            let mut m: BTreeMap<String, (String, Vec<&Track>)> = BTreeMap::new();
            for t in tracks {
                m.entry(norm(&t.info.album_artist)).or_insert_with(|| (crate::lingua::artista(&t.info.album_artist).to_string(), vec![])).1.push(t);
            }
            m.into_iter()
                .map(|(k, (label, ts))| {
                    let mut children = albums_of(ts.iter().copied());
                    // álbuns do artista por ano
                    children.sort_by(|a, b| a.sub.rsplit(" · ").next().cmp(&b.sub.rsplit(" · ").next()).then(a.label.cmp(&b.label)));
                    for c in children.iter_mut() {
                        c.sub = c.sub.rsplit(" · ").next().filter(|s| s.len() == 4 && s.chars().all(|c| c.is_ascii_digit())).unwrap_or("").to_string();
                    }
                    Node { key: NodeKey::Artist(k), label, sub: String::new(), count: ts.len(), children }
                })
                .collect()
        }
        1 => albums_of(tracks.iter()),
        2 => {
            let mut m: BTreeMap<String, (String, Vec<&Track>)> = BTreeMap::new();
            for t in tracks {
                let g = t.info.genre.clone().unwrap_or_else(|| t!("Sem gênero").into());
                m.entry(norm(&g)).or_insert_with(|| (g, vec![])).1.push(t);
            }
            m.into_iter()
                .map(|(k, (label, ts))| Node { key: NodeKey::Genre(k), label, sub: String::new(), count: ts.len(), children: albums_of(ts.iter().copied()) })
                .collect()
        }
        _ => {
            let mut roots = vec![];
            for s in sources {
                let Some(root) = &s.path else { continue };
                let mut tree: BTreeMap<PathBuf, usize> = BTreeMap::new();
                for t in tracks.iter().filter(|t| t.source_id == s.id) {
                    let mut d = t.path.parent();
                    while let Some(dir) = d {
                        if !dir.starts_with(root) {
                            break;
                        }
                        *tree.entry(dir.to_path_buf()).or_default() += 1;
                        if dir == root.as_path() {
                            break;
                        }
                        d = dir.parent();
                    }
                }
                if tree.is_empty() {
                    continue;
                }
                roots.push(folder_node(root, &s.name, &tree));
            }
            roots
        }
    }
}

fn folder_node(dir: &Path, label: &str, tree: &BTreeMap<PathBuf, usize>) -> Node {
    let children = tree
        .keys()
        .filter(|p| p.parent() == Some(dir))
        .map(|p| folder_node(p, &p.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default(), tree))
        .collect();
    Node { key: NodeKey::Folder(dir.to_path_buf()), label: label.to_string(), sub: String::new(), count: tree.get(dir).copied().unwrap_or(0), children }
}

/// Linhas visíveis (com os abertos expandidos). Com filtro, mostra o que bate e já abre.
pub fn flatten(nodes: &[Node], expanded: &HashSet<String>, filter: &str) -> Vec<Row> {
    let f = norm(filter);
    let mut out = vec![];
    fn matches(n: &Node, f: &str) -> bool {
        f.is_empty() || norm(&n.label).contains(f) || n.children.iter().any(|c| matches(c, f))
    }
    fn walk(nodes: &[Node], depth: usize, guides: &mut Vec<bool>, expanded: &HashSet<String>, f: &str, out: &mut Vec<Row>) {
        let vis: Vec<&Node> = nodes.iter().filter(|n| matches(n, f)).collect();
        for (i, n) in vis.iter().enumerate() {
            let last = i + 1 == vis.len();
            let exp = !n.children.is_empty() && (expanded.contains(&n.key.id()) || (!f.is_empty() && !norm(&n.label).contains(f)));
            out.push(Row {
                depth,
                guides: guides.clone(),
                last,
                has_children: !n.children.is_empty(),
                expanded: exp,
                key: n.key.clone(),
                label: n.label.clone(),
                sub: n.sub.clone(),
                count: n.count,
            });
            if exp {
                guides.push(!last);
                let sub_f = if norm(&n.label).contains(f) { "" } else { f };
                walk(&n.children, depth + 1, guides, expanded, sub_f, out);
                guides.pop();
            }
        }
    }
    walk(nodes, 0, &mut vec![], expanded, &f, &mut out);
    out
}

/// Músicas de um item da árvore, na ordem certa.
pub fn tracks_of(key: &NodeKey, tracks: &[Track]) -> Vec<usize> {
    let mut v: Vec<usize> = tracks
        .iter()
        .enumerate()
        .filter(|(_, t)| match key {
            NodeKey::Artist(a) => norm(&t.info.album_artist) == *a,
            NodeKey::Album(k) => t.album_key() == *k,
            NodeKey::Genre(g) => norm(t.info.genre.as_deref().unwrap_or(t!("Sem gênero"))) == *g,
            NodeKey::Folder(p) => t.path.starts_with(p),
        })
        .map(|(i, _)| i)
        .collect();
    v.sort_by(|&a, &b| {
        let (x, y) = (&tracks[a], &tracks[b]);
        let by_path = matches!(key, NodeKey::Folder(_));
        if by_path {
            return x.path.cmp(&y.path);
        }
        x.info
            .year
            .unwrap_or(0)
            .cmp(&y.info.year.unwrap_or(0))
            .then(norm(&x.info.album).cmp(&norm(&y.info.album)))
            .then(x.info.disc.cmp(&y.info.disc))
            .then(x.info.track_no.cmp(&y.info.track_no))
            .then(x.path.cmp(&y.path))
    });
    v
}

pub fn kind_label(key: &NodeKey) -> &'static str {
    match key {
        NodeKey::Artist(_) => t!("ARTISTA"),
        NodeKey::Album(_) => t!("ÁLBUM"),
        NodeKey::Genre(_) => t!("GÊNERO"),
        NodeKey::Folder(_) => t!("PASTA"),
    }
}
