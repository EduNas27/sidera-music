// Fila de reprodução e o desfazer (fila e playlists). Sem tela nem áudio, para poder testar.
use crate::playlists::{Item, Playlist, Store};
use std::collections::VecDeque;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Queue {
    pub items: Vec<u64>,
    pub pos: Option<usize>,
    /// ordem original (para voltar quando o aleatório é desligado)
    pub original: Option<Vec<u64>>,
    /// playlist de onde a fila veio ("auto:0" ou o id da playlist)
    pub origem: Option<String>,
}

impl Queue {
    /// Tira um item. Se era o que estava tocando, a posição passa para o seguinte.
    /// Devolve (id, era o atual).
    pub fn remove(&mut self, i: usize) -> Option<(u64, bool)> {
        if i >= self.items.len() {
            return None;
        }
        let id = self.items.remove(i);
        let atual = self.pos == Some(i);
        if let Some(p) = self.pos {
            self.pos = if self.items.is_empty() {
                None
            } else if i < p {
                Some(p - 1)
            } else {
                Some(p.min(self.items.len() - 1))
            };
        }
        Some((id, atual))
    }
    pub fn insert(&mut self, i: usize, id: u64) {
        let i = i.min(self.items.len());
        self.items.insert(i, id);
        if let Some(p) = self.pos {
            if i <= p {
                self.pos = Some(p + 1);
            }
        } else if self.items.len() == 1 {
            self.pos = Some(0);
        }
    }
    /// Esvazia a fila; a música que está tocando fica.
    pub fn clear(&mut self) -> Queue {
        let antes = self.clone();
        self.items = self.pos.and_then(|p| antes.items.get(p).copied()).into_iter().collect();
        self.pos = if self.items.is_empty() { None } else { Some(0) };
        self.original = None;
        self.origem = None;
        antes
    }
    /// Volta a fila de antes da limpeza; o que entrou depois vai para o fim.
    pub fn restore(&mut self, antes: Queue) {
        let ficou = antes.pos.and_then(|p| antes.items.get(p).copied());
        let atual = self.pos;
        let mut novos = std::mem::take(&mut self.items);
        // onde estava a música que ficou tocando depois da limpeza
        let base = ficou.and_then(|id| novos.iter().position(|&x| x == id));
        if let Some(b) = base {
            novos.remove(b);
        }
        let n = antes.items.len();
        self.pos = match (atual, base) {
            (None, _) => None,
            (Some(a), Some(b)) if a == b => antes.pos,
            (Some(a), Some(b)) => Some(n + a - usize::from(a > b)),
            (Some(a), None) => Some(n + a),
        };
        self.items = antes.items;
        self.items.extend(novos);
        self.original = antes.original;
        self.origem = antes.origem;
    }
}

/// O que dá para desfazer.
#[derive(Clone, Debug)]
pub enum Desfeito {
    FilaItem { i: usize, id: u64, nome: String },
    FilaLimpa(Queue),
    PlaylistItem { playlist: String, i: usize, item: Item },
    PlaylistExcluida { i: usize, playlist: Playlist },
}

pub const LIMITE: usize = 20;

/// As últimas remoções, da mais antiga para a mais nova.
#[derive(Default)]
pub struct Historico(VecDeque<Desfeito>);

impl Historico {
    pub fn push(&mut self, d: Desfeito) {
        if self.0.len() >= LIMITE {
            self.0.pop_front();
        }
        self.0.push_back(d);
    }
    /// Desfaz a última. Devolve a mensagem para mostrar e se mexeu nas playlists.
    pub fn undo(&mut self, fila: &mut Queue, store: &mut Store) -> Option<(String, bool)> {
        while let Some(d) = self.0.pop_back() {
            match d {
                Desfeito::FilaItem { i, id, nome } => {
                    fila.insert(i, id);
                    return Some((format!("“{nome}” voltou para a fila"), false));
                }
                Desfeito::FilaLimpa(q) => {
                    let n = q.items.len();
                    fila.restore(q);
                    return Some((format!("A fila voltou ({})", crate::util::plural(n, "música", "músicas")), false));
                }
                Desfeito::PlaylistItem { playlist, i, item } => {
                    // a playlist pode ter sido excluída depois: tenta a remoção anterior
                    if let Some(p) = store.playlists.iter_mut().find(|p| p.id == playlist) {
                        let msg = format!("“{}” voltou para “{}”", item.title, p.name);
                        p.items.insert(i.min(p.items.len()), item);
                        return Some((msg, true));
                    }
                }
                Desfeito::PlaylistExcluida { i, playlist } => {
                    let msg = format!("A playlist “{}” voltou", playlist.name);
                    store.playlists.insert(i.min(store.playlists.len()), playlist);
                    return Some((msg, true));
                }
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fila(items: &[u64], pos: usize) -> Queue {
        Queue { items: items.to_vec(), pos: Some(pos), ..Default::default() }
    }
    fn item(t: &str) -> Item {
        Item { path: format!("/m/{t}.mp3").into(), title: t.into(), artist: "A".into(), album: "B".into(), duration: 1.0 }
    }

    #[test]
    fn tirar_da_fila_e_desfazer() {
        for i in [0, 2] {
            let mut q = fila(&[1, 2, 3], 1);
            let antes = q.clone();
            let (id, atual) = q.remove(i).unwrap();
            assert!(!atual);
            assert_eq!(q.items[q.pos.unwrap()], 2); // continua na mesma música
            let mut h = Historico::default();
            h.push(Desfeito::FilaItem { i, id, nome: "x".into() });
            assert!(!h.undo(&mut q, &mut Store::default()).unwrap().1);
            assert_eq!(q, antes);
            assert!(h.undo(&mut q, &mut Store::default()).is_none());
        }
        let mut q = fila(&[1], 0);
        assert_eq!(q.remove(0), Some((1, true)));
        assert_eq!(q.pos, None);
        assert_eq!(q.remove(5), None);
    }

    #[test]
    fn limpar_a_fila_e_desfazer() {
        let mut q = fila(&[1, 2, 3, 4], 2);
        q.original = Some(vec![4, 3, 2, 1]);
        let original = q.clone();
        let antes = q.clear();
        assert_eq!((q.items.clone(), q.pos), (vec![3], Some(0))); // a que toca fica
        q.restore(antes);
        assert_eq!(q, original);

        // entrou música nova e ela está tocando: vai para o fim e continua sendo a atual
        let antes = q.clear();
        q.items.push(9);
        q.pos = Some(1);
        q.restore(antes);
        assert_eq!(q.items, vec![1, 2, 3, 4, 9]);
        assert_eq!(q.items[q.pos.unwrap()], 9);

        // outra lista foi tocada no lugar
        let mut q = fila(&[1, 2], 0);
        let antes = q.clear();
        q = fila(&[7, 8], 1);
        q.restore(antes);
        assert_eq!(q.items, vec![1, 2, 7, 8]);
        assert_eq!(q.items[q.pos.unwrap()], 8);
    }

    #[test]
    fn desfazer_nas_playlists() {
        let mut st = Store::default();
        let id = st.add("Minha".into(), vec![item("a"), item("b"), item("c")]);
        let mut h = Historico::default();
        let it = st.playlists[0].items.remove(1);
        h.push(Desfeito::PlaylistItem { playlist: id, i: 1, item: it });
        let p = st.playlists.remove(0);
        h.push(Desfeito::PlaylistExcluida { i: 0, playlist: p });
        let mut q = Queue::default();
        assert!(h.undo(&mut q, &mut st).unwrap().1);
        assert_eq!(st.playlists[0].items.len(), 2);
        assert!(h.undo(&mut q, &mut st).unwrap().1);
        assert_eq!(st.playlists[0].items[1].title, "b");
    }

    #[test]
    fn guarda_so_as_ultimas_20() {
        let mut h = Historico::default();
        for i in 0..25 {
            h.push(Desfeito::FilaItem { i: 0, id: i, nome: String::new() });
        }
        let mut q = Queue::default();
        let mut n = 0;
        while h.undo(&mut q, &mut Store::default()).is_some() {
            n += 1;
        }
        assert_eq!(n, LIMITE);
        assert_eq!(q.items.iter().min(), Some(&5)); // as 5 mais antigas saíram
    }

    #[test]
    fn salvar_a_fila_como_playlist() {
        let mut st = Store::default();
        let a = st.add("Fila de hoje".into(), vec![item("a"), item("b")]);
        let b = st.add("Outra".into(), vec![]);
        assert_ne!(a, b);
        // grava e lê de volta igual
        let s = serde_json::to_string(&st).unwrap();
        let lido: Store = serde_json::from_str(&s).unwrap();
        assert_eq!(lido.playlists[0].name, "Fila de hoje");
        assert_eq!(lido.playlists[0].items, vec![item("a"), item("b")]);
    }
}
