// Estado do app: biblioteca, fila, tocador, playlists, estatísticas e o que cada tela mostra.
use crate::audio::{self, Cmd, NextTrack, Player};
use crate::compat::{Dep, Report};
use crate::config::{Config, CorModo, Layout, Repetir, Source};
use crate::keys::{Action, KeyMap};
use crate::library::{self, ScanEvent, Scanner, SourceStatus, Track};
use crate::libview::{self, Node, NodeKey, Row};
use crate::lyrics::{Letra, Origem};
use crate::mpris::{self, Meta, Mpris, Update};
use crate::playlists::{self, Item, Resolver, Store};
use crate::queue::{Desfeito, Historico, Queue};
use crate::sleep::{self, Dormir};
use crate::stats::{Listen, Stats};
use crate::theme::{self, Palette, Render, Rgb};
use crate::util;
use crossbeam_channel::{Receiver, Sender, unbounded};
use ratatui::layout::Rect;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Fila,
    Biblioteca,
    Tocando,
    Busca,
    Playlists,
    Estatisticas,
    Equalizador,
    Config,
    Ajuda,
}
pub const SCREENS: [(Screen, &str, &str, &str); 9] = [
    (Screen::Fila, "F2", n!("Fila"), n!("Fila")),
    (Screen::Biblioteca, "F3", n!("Biblioteca"), n!("Biblioteca")),
    (Screen::Tocando, "F4", n!("Tocando agora"), n!("Tocando")),
    (Screen::Busca, "F5", n!("Busca"), n!("Busca")),
    (Screen::Playlists, "F6", n!("Playlists"), n!("Playlists")),
    (Screen::Estatisticas, "F7", n!("Estatísticas"), n!("Estat.")),
    (Screen::Equalizador, "F8", n!("Equalizador"), "EQ"),
    (Screen::Config, "F9", n!("Configurações"), n!("Config.")),
    (Screen::Ajuda, "F1", n!("Ajuda"), n!("Ajuda")),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Focus {
    Left,
    Right,
}

/// Áreas clicáveis do quadro atual.
#[derive(Clone, Debug, PartialEq)]
pub enum Hit {
    Tab(Screen),
    LibTab(usize),
    LibRow(usize),
    ListRow(usize),
    QueueRow(usize),
    SearchRow(usize),
    PlRow(usize),
    PlItemRow(usize),
    SetSection(usize),
    SetRow(usize),
    UpNext(usize),
    Seek,
    Volume,
    EqBand(usize),
    LyricLine(usize),
    Btn(Btn),
    ModalRow(usize),
    ModalBtn(usize),
    /// nome do layout no rodapé de Tocando agora
    Layout(Layout),
    /// painel Fila / Playlists: aba, linha de playlist e botão "▶ ouvir"
    PainelAba(Aba),
    PainelPl(usize),
    Ouvir(usize),
}
/// Abas do painel do layout Centralizado.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Aba {
    Fila,
    Playlists,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Btn {
    Shuffle,
    Prev,
    Back10,
    PlayPause,
    Fwd10,
    Next,
    Repeat,
    Fav,
    PlayAll,
    ShuffleAll,
    AddPlaylist,
    EqToggle,
    EqPrevPreset,
    EqNextPreset,
    EqSave,
}

#[derive(Clone, Debug)]
pub enum Purpose {
    NewPlaylist(Vec<Item>),
    RenamePlaylist(usize),
    ImportM3u,
    ExportM3u(usize),
    AddFolder,
    RenameSource(String),
    CustomColor,
    EqSaveAs,
    LibFilter,
    /// letra (.lrc ou .txt) para esta música
    ChooseLyrics(PathBuf),
}

#[derive(Clone, Debug)]
pub enum Confirmed {
    Quit,
    DeletePlaylist(usize),
    ClearStats,
    RemoveSource(String),
    Install(Vec<Dep>),
    DeleteEqPreset(String),
    ClearQueue,
    RemoveLyrics(PathBuf),
}

#[derive(Clone, Debug)]
pub enum FieldKind {
    Text,
    Password,
    Toggle,
    Choice(Vec<&'static str>),
}
#[derive(Clone, Debug)]
pub struct Field {
    pub label: &'static str,
    pub value: String,
    pub kind: FieldKind,
    /// valor inicial (para saber o que mudou no editor de tags)
    pub orig: String,
}
#[derive(Clone, Debug)]
pub enum FormPurpose {
    Tags(Vec<PathBuf>),
    Network,
}

pub enum Modal {
    Confirm { title: String, text: Vec<String>, yes: String, action: Confirmed, sel: usize },
    Prompt { title: String, hint: String, value: String, purpose: Purpose },
    Form { title: String, fields: Vec<Field>, sel: usize, purpose: FormPurpose, note: String },
    PickPlaylist { items: Vec<Item>, sel: usize },
    Message { title: String, lines: Vec<String> },
    FirstRun { cands: Vec<(PathBuf, bool)>, sel: usize },
    KeyCapture(Action),
    /// tecla nova escolhida: confirmar (e o que fazer se outra função já a usa)
    KeyConfirm { action: Action, key: String, conflict: Option<Action>, sel: usize },
    Palette { query: String, rows: Vec<PaletteRow>, sel: usize, scroll: usize },
    Timer { sel: usize },
}

#[derive(Clone, Debug, PartialEq)]
pub enum PaletteRow {
    Funcao(Action),
    Layout(Layout),
    Musica(usize),
    Album(NodeKey, String, String),
    Artista(NodeKey, String),
}

/// Letra da música atual.
pub struct LetraAtual {
    pub track: u64,
    pub carregando: bool,
    pub letra: Option<(Letra, Origem)>,
    /// linha escolhida com ↑↓ e quando (depois de um tempo volta a seguir a música)
    pub sel: Option<(usize, Instant)>,
}

pub enum Job {
    NetworkAdded(Result<Source, String>, Option<(String, String)>),
    Tags(Vec<PathBuf>, Vec<String>),
    Letra(u64, Option<(Letra, Origem)>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gate {
    /// tela de aviso de compatibilidade antes do player
    Compat,
}

pub struct App {
    pub cfg: Config,
    pub keys: KeyMap,
    pub player: Player,
    pub mpris: Mpris,
    pub scanner: Scanner,
    pub scan_rx: Receiver<ScanEvent>,
    pub scan_gen: u64,
    pub scanning: bool,
    pub tracks: Vec<Track>,
    pub by_id: HashMap<u64, usize>,
    pub resolver: Resolver,
    pub sources: Vec<SourceStatus>,
    pub favorites: BTreeSet<String>,
    pub store: Store,
    pub stats: Stats,
    pub queue: Queue,
    pub undo: Historico,
    pub mudo: bool,
    pub dormir: Option<Dormir>,
    /// volume do último minuto do timer (1 = normal)
    fade: f32,
    pub letra: Option<LetraAtual>,
    pub so_favoritas: bool,
    pub now: Option<Track>,
    pub listen: Option<Listen>,
    pub last_pos: f64,
    pub screen: Screen,
    pub quit: bool,
    pub modal: Option<Modal>,
    pub gate: Option<Gate>,
    pub report: Report,
    pub render: Render,
    pub palette: Palette,
    pub cover_colors: HashMap<PathBuf, Option<Rgb>>,
    pub toast: Option<(String, Instant)>,
    pub hits: Vec<(Rect, Hit)>,
    pub drag: Option<Hit>,
    pub pending_g: bool,
    pub install_request: Option<Vec<Dep>>,
    pub jobs_tx: Sender<Job>,
    pub jobs_rx: Receiver<Job>,
    pub devices: Vec<String>,
    pub output: String,
    pub output_error: Option<String>,
    removable: Vec<PathBuf>,
    last_check: Instant,
    last_mpris_pos: Instant,
    last_status: (bool, bool),
    pub viz: audio::viz::Viz,
    // Biblioteca
    pub lib_tab: usize,
    pub lib_trees: [Option<Vec<Node>>; 4],
    pub lib_rows: Vec<Row>,
    pub lib_sel: usize,
    pub lib_scroll: usize,
    pub lib_expanded: HashSet<String>,
    pub lib_filter: String,
    pub lib_focus: Focus,
    pub lib_open: Option<NodeKey>,
    pub lib_list: Vec<usize>,
    pub list_sel: usize,
    pub list_scroll: usize,
    // Fila
    pub q_sel: usize,
    pub q_scroll: usize,
    // Busca
    pub search: String,
    pub search_edit: bool,
    pub search_rows: Vec<SearchRow>,
    pub search_sel: usize,
    pub search_scroll: usize,
    // Playlists
    pub pl_sel: usize,
    pub pl_scroll: usize,
    pub pl_focus: Focus,
    pub pl_item_sel: usize,
    pub pl_item_scroll: usize,
    // Equalizador
    pub eq_sel: usize,
    // Configurações
    pub set_section: usize,
    pub set_sel: usize,
    pub set_focus: Focus,
    pub set_scroll: usize,
    // Ajuda
    pub help_scroll: usize,
    /// modo compacto ligado (Alt+M, ou sozinho abaixo de 100×30)
    pub mini: bool,
    /// a janela estava abaixo de 100×30 no último quadro?
    pequena: bool,
    /// o modo compacto entrou sozinho (sai sozinho quando a janela cresce)
    pub mini_sozinho: bool,
    /// janela pequena demais para as telas: mini player automático
    pub mini_auto: bool,
    pub dirty_lib: bool,
    // Tocando agora
    pub layout: Layout,
    /// de onde a tecla Ç veio, para voltar
    layout_antes: Layout,
    pub painel_aba: Aba,
    /// playlist selecionada no painel (posição em `painel_playlists`)
    pub painel_sel: usize,
    pub painel_scroll: usize,
    /// posição da fila que o painel já mostrou (para acompanhar a música)
    pub painel_pos: Option<usize>,
    /// quantas músicas há em cada playlist automática (contar a cada quadro pesaria)
    contagem: Option<(Instant, usize, [usize; AUTO_PLAYLISTS.len()])>,
    /// o terminal desenha letras em tamanho dobrado (protocolo de texto do Kitty)
    pub texto_grande: bool,
}

#[derive(Clone, Debug)]
pub enum SearchRow {
    Header(String),
    Song(usize),
    Album(NodeKey, String, String),
    Artist(NodeKey, String, usize),
}

pub const AUTO_PLAYLISTS: [(&str, &str); 5] = [
    (n!("Favoritas"), n!("As músicas com ♥")),
    (n!("Mais tocadas"), n!("As 50 que você mais ouviu")),
    (n!("Tocadas recentemente"), n!("O que você ouviu por último")),
    (n!("Nunca tocadas"), n!("Para descobrir a própria coleção")),
    (n!("Adicionadas recentemente"), n!("As 50 mais novas na biblioteca")),
];

impl App {
    pub fn new(report: Report) -> App {
        let cfg = Config::load();
        let player = Player::start(cfg.saida.clone());
        let mut app = App::com(cfg, report, player, mpris::start());
        app.apply_audio_settings();
        app.player.send(Cmd::ListDevices);
        app.update_palette();
        let sig = app.report.signature();
        if !sig.is_empty() && app.cfg.compat_lembrar != sig {
            app.gate = Some(Gate::Compat);
        }
        if !app.cfg.primeira_abertura_feita {
            let cands = library::music_candidates();
            app.modal = Some(Modal::FirstRun { cands: cands.into_iter().map(|p| (p, true)).collect(), sel: 0 });
        } else {
            app.rescan();
        }
        let _ = app.mpris.tx.send(Update::Volume(app.cfg.volume));
        let _ = app.mpris.tx.send(Update::Shuffle(app.cfg.aleatorio));
        let _ = app.mpris.tx.send(Update::Loop(loop_name(app.cfg.repetir)));
        app
    }

    /// Monta o estado, sem ligar nada.
    fn com(cfg: Config, report: Report, player: Player, mpris: Mpris) -> App {
        let keys = KeyMap::new(&cfg.teclas);
        let layout = cfg.layout_inicial();
        let (stx, srx) = unbounded();
        let (jtx, jrx) = unbounded();
        let render = report.render();
        App {
            keys,
            player,
            mpris,
            scanner: Scanner { geracao: Arc::new(AtomicU64::new(0)), tx: stx },
            scan_rx: srx,
            scan_gen: 0,
            scanning: false,
            tracks: vec![],
            by_id: HashMap::new(),
            resolver: Resolver::new(&[]),
            sources: vec![],
            favorites: playlists::load_favorites(),
            store: playlists::load_json("playlists"),
            stats: Stats::load(),
            queue: Queue::default(),
            undo: Historico::default(),
            mudo: false,
            dormir: None,
            fade: 1.0,
            letra: None,
            so_favoritas: false,
            now: None,
            listen: None,
            last_pos: 0.0,
            screen: Screen::Biblioteca,
            quit: false,
            modal: None,
            gate: None,
            render,
            report,
            palette: Palette::default(),
            cover_colors: HashMap::new(),
            toast: None,
            hits: vec![],
            drag: None,
            pending_g: false,
            install_request: None,
            jobs_tx: jtx,
            jobs_rx: jrx,
            devices: vec![],
            output: String::new(),
            output_error: None,
            removable: library::removable_devices().into_iter().map(|d| d.1).collect(),
            last_check: Instant::now(),
            last_mpris_pos: Instant::now(),
            last_status: (false, false),
            viz: audio::viz::Viz::new(),
            lib_tab: 0,
            lib_trees: [None, None, None, None],
            lib_rows: vec![],
            lib_sel: 0,
            lib_scroll: 0,
            lib_expanded: HashSet::new(),
            lib_filter: String::new(),
            lib_focus: Focus::Left,
            lib_open: None,
            lib_list: vec![],
            list_sel: 0,
            list_scroll: 0,
            q_sel: 0,
            q_scroll: 0,
            search: String::new(),
            search_edit: false,
            search_rows: vec![],
            search_sel: 0,
            search_scroll: 0,
            pl_sel: 0,
            pl_scroll: 0,
            pl_focus: Focus::Left,
            pl_item_sel: 0,
            pl_item_scroll: 0,
            eq_sel: 0,
            set_section: 0,
            set_sel: 0,
            set_focus: Focus::Left,
            set_scroll: 0,
            help_scroll: 0,
            mini: false,
            pequena: false,
            mini_sozinho: false,
            mini_auto: false,
            dirty_lib: true,
            layout,
            layout_antes: if layout == Layout::Letra { Layout::Classico } else { layout },
            painel_aba: Aba::Fila,
            painel_sel: 0,
            painel_scroll: 0,
            painel_pos: None,
            contagem: None,
            texto_grande: false,
            cfg,
        }
    }

    // ---------- Tocando agora: layouts e painel ----------
    /// Troca o layout e guarda como o último usado.
    pub fn set_layout(&mut self, l: Layout) {
        if self.layout == l {
            return;
        }
        if l == Layout::Letra {
            self.layout_antes = self.layout;
        }
        self.layout = l;
        self.cfg.layout_ultimo = Some(l);
        self.save_cfg();
    }
    /// Tecla Ç: no Clássico a letra entra no lugar de "A seguir"; nos outros, vai e volta do layout Letra.
    pub fn alterna_letra(&mut self) {
        match self.layout {
            Layout::Classico => {
                self.cfg.letra = !self.cfg.letra;
                self.save_cfg();
            }
            Layout::Letra => self.set_layout(self.layout_antes),
            _ => self.set_layout(Layout::Letra),
        }
    }
    /// O painel Fila / Playlists está na tela (e as setas andam nele)?
    pub fn painel_aberto(&self) -> bool {
        self.screen == Screen::Tocando && self.layout == Layout::Centralizado && self.cfg.painel_fila
    }
    /// Playlists do painel: primeiro as do usuário, depois as automáticas.
    pub fn painel_playlists(&self) -> Vec<usize> {
        (AUTO_PLAYLISTS.len()..self.pl_count()).chain(0..AUTO_PLAYLISTS.len()).collect()
    }
    /// Quantas músicas a playlist tem. As automáticas são recontadas a cada 2 s.
    pub fn pl_len(&mut self, idx: usize) -> usize {
        if let Some(u) = idx.checked_sub(AUTO_PLAYLISTS.len()) {
            return self.store.playlists.get(u).map(|p| p.items.len()).unwrap_or(0);
        }
        let marca = self.tracks.len() * 31 + self.favorites.len();
        if !self.contagem.is_some_and(|(t, m, _)| m == marca && t.elapsed() < Duration::from_secs(2)) {
            let n = std::array::from_fn(|i| self.pl_tracks(i).len());
            self.contagem = Some((Instant::now(), marca, n));
        }
        self.contagem.map(|c| c.2[idx]).unwrap_or(0)
    }
    fn pl_id(&self, idx: usize) -> Option<String> {
        match idx.checked_sub(AUTO_PLAYLISTS.len()) {
            None => Some(format!("auto:{idx}")),
            Some(u) => self.store.playlists.get(u).map(|p| p.id.clone()),
        }
    }
    /// Nome da playlist de onde a fila veio.
    pub fn fila_de(&self) -> Option<String> {
        let id = self.queue.origem.as_deref()?;
        (0..self.pl_count()).find(|&i| self.pl_id(i).as_deref() == Some(id)).map(|i| self.pl_name(i))
    }
    /// Troca a fila pela playlist e toca a partir de uma música dela.
    pub fn play_playlist(&mut self, idx: usize, start: usize) {
        let t: Vec<usize> = self.pl_tracks(idx).into_iter().filter_map(|x| x.0).collect();
        if t.is_empty() {
            self.toast(tf!("“{}” não tem músicas para tocar", self.pl_name(idx)));
            return;
        }
        self.play_indices(&t, start);
        self.queue.origem = self.pl_id(idx);
        self.q_sel = self.queue.pos.unwrap_or(0);
        self.painel_pos = self.queue.pos;
    }

    pub fn toast(&mut self, s: impl Into<String>) {
        self.toast = Some((s.into(), Instant::now()));
    }

    pub fn save_cfg(&mut self) {
        self.cfg.teclas = self.keys.bindings.clone();
        self.cfg.save();
    }

    pub fn apply_audio_settings(&mut self) {
        let c = &self.cfg;
        self.player.send(Cmd::Volume(self.volume_real()));
        self.player.send(Cmd::Speed(c.velocidade));
        self.player.send(Cmd::Crossfade(c.crossfade));
        self.player.send(Cmd::Eq { on: c.eq.ligado, gains: c.eq.ganhos, pre: c.eq.pre });
        if let Some(t) = &self.now {
            let g = audio::dsp::replay_gain(t.info.rg.as_ref(), c.replaygain);
            self.player.send(Cmd::Gain(g));
        }
        self.send_next();
    }

    pub fn update_palette(&mut self) {
        let base = theme::noctalia_accent().unwrap_or(theme::BLUE);
        let accent = match self.cfg.cor {
            CorModo::Sidera => base,
            CorModo::Propria => Rgb::hex(&self.cfg.cor_propria).unwrap_or(base),
            CorModo::Capa => {
                let cover = self.now.as_ref().and_then(|t| t.info.cover.clone());
                match cover {
                    Some(p) => {
                        let c = *self.cover_colors.entry(p.clone()).or_insert_with(|| theme::cover_accent(&p));
                        c.unwrap_or(base)
                    }
                    None => base,
                }
            }
        };
        self.palette = Palette::from_accent(accent);
    }

    // ---------- biblioteca ----------
    /// Para a leitura: a biblioteca fica com o que já foi lido.
    pub fn cancel_scan(&mut self) {
        if !self.scanning {
            return;
        }
        self.scanner.cancel();
        self.scanning = false;
        for s in self.sources.iter_mut() {
            s.scanning = false;
            s.queued = false;
        }
        self.toast(t!("Leitura cancelada · a biblioteca fica com o que já foi lido"));
    }

    pub fn rescan(&mut self) {
        self.scan_gen = self.scanner.start(self.cfg.fontes.clone());
        self.scanning = true;
    }

    fn set_tracks(&mut self, tracks: Vec<Track>) {
        self.tracks = tracks;
        self.tracks.sort_by(|a, b| {
            util::norm(&a.info.album_artist)
                .cmp(&util::norm(&b.info.album_artist))
                .then(util::norm(&a.info.album).cmp(&util::norm(&b.info.album)))
                .then(a.info.disc.cmp(&b.info.disc))
                .then(a.info.track_no.cmp(&b.info.track_no))
        });
        self.by_id = self.tracks.iter().enumerate().map(|(i, t)| (t.id, i)).collect();
        self.resolver = Resolver::new(&self.tracks);
        self.lib_trees = [None, None, None, None];
        self.dirty_lib = true;
        if let Some(k) = self.lib_open.clone() {
            self.lib_list = self.tracks_of(&k);
            self.list_sel = self.list_sel.min(self.lib_list.len().saturating_sub(1));
        }
        if !self.search.is_empty() {
            self.run_search();
        }
    }

    pub fn ensure_lib_rows(&mut self) {
        if self.lib_trees[self.lib_tab].is_none() {
            let nodes = if self.so_favoritas {
                let v: Vec<Track> = self.tracks.iter().filter(|t| self.favorites.contains(&t.key())).cloned().collect();
                libview::build(self.lib_tab, &v, &self.sources)
            } else {
                libview::build(self.lib_tab, &self.tracks, &self.sources)
            };
            self.lib_trees[self.lib_tab] = Some(nodes);
            self.dirty_lib = true;
        }
        if self.dirty_lib {
            let nodes = self.lib_trees[self.lib_tab].as_ref().unwrap();
            self.lib_rows = libview::flatten(nodes, &self.lib_expanded, &self.lib_filter);
            self.dirty_lib = false;
            if self.lib_sel >= self.lib_rows.len() {
                self.lib_sel = self.lib_rows.len().saturating_sub(1);
            }
            if self.lib_open.is_none() && !self.lib_rows.is_empty() {
                self.open_lib_row();
            }
        }
    }

    /// Músicas de um item da biblioteca (só as favoritas, se o filtro estiver ligado).
    pub fn tracks_of(&self, k: &NodeKey) -> Vec<usize> {
        let mut v = libview::tracks_of(k, &self.tracks);
        v.retain(|&i| self.passa(i));
        v
    }
    /// A música aparece com o filtro de favoritas?
    pub fn passa(&self, i: usize) -> bool {
        !self.so_favoritas || self.favorites.contains(&self.tracks[i].key())
    }
    /// Posições da fila que aparecem.
    pub fn queue_visible(&self) -> Vec<usize> {
        (0..self.queue.items.len()).filter(|&i| !self.so_favoritas || self.by_id.get(&self.queue.items[i]).is_some_and(|&t| self.passa(t))).collect()
    }
    /// Posições da playlist aberta que aparecem.
    pub fn pl_visible(&self, items: &[(Option<usize>, Option<Item>)]) -> Vec<usize> {
        (0..items.len()).filter(|&i| !self.so_favoritas || items[i].0.is_some_and(|t| self.passa(t))).collect()
    }
    pub fn toggle_so_favoritas(&mut self) {
        self.so_favoritas = !self.so_favoritas;
        self.refresh_favs();
        if let Some(&i) = self.queue_visible().iter().find(|&&i| i >= self.q_sel) {
            self.q_sel = i;
        }
        self.pl_item_sel = 0;
        self.toast(if self.so_favoritas { t!("Mostrando só as favoritas ♥") } else { t!("Mostrando todas as músicas") });
    }
    /// Refaz as listas que dependem das favoritas.
    fn refresh_favs(&mut self) {
        self.lib_trees = [None, None, None, None];
        self.dirty_lib = true;
        if let Some(k) = self.lib_open.clone() {
            self.lib_list = self.tracks_of(&k);
            self.list_sel = self.list_sel.min(self.lib_list.len().saturating_sub(1));
            if self.lib_list.is_empty() {
                self.lib_open = None;
                self.lib_focus = Focus::Left;
            }
        }
        if !self.search.is_empty() {
            let sel = self.search_sel;
            self.run_search();
            if matches!(self.search_rows.get(sel), Some(r) if !matches!(r, SearchRow::Header(_))) {
                self.search_sel = sel;
            }
        }
    }

    pub fn open_lib_row(&mut self) {
        if let Some(r) = self.lib_rows.get(self.lib_sel) {
            let k = r.key.clone();
            if self.lib_open.as_ref() != Some(&k) {
                self.lib_list = self.tracks_of(&k);
                self.lib_open = Some(k);
                self.list_sel = 0;
                self.list_scroll = 0;
            }
        }
    }

    pub fn set_lib_tab(&mut self, t: usize) {
        self.lib_tab = t % 4;
        self.lib_sel = 0;
        self.lib_scroll = 0;
        self.lib_open = None;
        self.dirty_lib = true;
        self.lib_focus = Focus::Left;
    }

    /// Mostra um item (álbum ou artista) na Biblioteca.
    pub fn reveal(&mut self, key: NodeKey) {
        let tab = match key {
            NodeKey::Artist(_) => 0,
            NodeKey::Album(_) => 1,
            NodeKey::Genre(_) => 2,
            NodeKey::Folder(_) => 3,
        };
        self.set_lib_tab(tab);
        self.lib_filter.clear();
        self.screen = Screen::Biblioteca;
        self.ensure_lib_rows();
        if let Some(i) = self.lib_rows.iter().position(|r| r.key == key) {
            self.lib_sel = i;
        }
        self.lib_open = None;
        self.open_lib_row();
        self.lib_focus = Focus::Right;
    }

    // ---------- busca ----------
    pub fn run_search(&mut self) {
        let q = util::norm(&self.search);
        self.search_rows.clear();
        self.search_sel = 0;
        self.search_scroll = 0;
        if q.is_empty() {
            return;
        }
        let words: Vec<&str> = q.split(' ').collect();
        let hit = |s: &str| {
            let n = util::norm(s);
            words.iter().all(|w| n.contains(w))
        };
        let songs: Vec<usize> = (0..self.tracks.len())
            .filter(|&i| {
                let t = &self.tracks[i];
                self.passa(i) && hit(&format!("{} {} {}", t.info.title, t.info.artist, t.info.album))
            })
            .take(200)
            .collect();
        let mut albums: Vec<(String, String, String)> = vec![];
        let mut seen = HashSet::new();
        let mut artists: Vec<(String, String, usize)> = vec![];
        let mut aseen: HashMap<String, usize> = HashMap::new();
        for (i, t) in self.tracks.iter().enumerate() {
            if !self.passa(i) {
                continue;
            }
            if hit(&format!("{} {}", t.info.album, t.info.album_artist)) && seen.insert(t.album_key()) && albums.len() < 30 {
                albums.push((t.album_key(), t.info.album.clone(), t.info.album_artist.clone()));
            }
            if hit(&t.info.album_artist) {
                let k = util::norm(&t.info.album_artist);
                match aseen.get(&k) {
                    Some(&i) => artists[i].2 += 1,
                    None => {
                        if artists.len() < 30 {
                            aseen.insert(k.clone(), artists.len());
                            artists.push((k, t.info.album_artist.clone(), 1));
                        }
                    }
                }
            }
        }
        if !songs.is_empty() {
            self.search_rows.push(SearchRow::Header(tf!("♫ Músicas · {}", songs.len())));
            self.search_rows.extend(songs.into_iter().map(SearchRow::Song));
        }
        if !albums.is_empty() {
            self.search_rows.push(SearchRow::Header(tf!("◎ Álbuns · {}", albums.len())));
            self.search_rows.extend(albums.into_iter().map(|(k, a, b)| SearchRow::Album(NodeKey::Album(k), a, b)));
        }
        if !artists.is_empty() {
            self.search_rows.push(SearchRow::Header(tf!("◉ Artistas · {}", artists.len())));
            self.search_rows.extend(artists.into_iter().map(|(k, a, n)| SearchRow::Artist(NodeKey::Artist(k), a, n)));
        }
        self.search_sel = self.search_rows.iter().position(|r| !matches!(r, SearchRow::Header(_))).unwrap_or(0);
    }

    // ---------- playlists ----------
    pub fn pl_count(&self) -> usize {
        AUTO_PLAYLISTS.len() + self.store.playlists.len()
    }
    /// Índices (na biblioteca) das músicas de uma playlist; None = item que não está na biblioteca.
    pub fn pl_tracks(&self, idx: usize) -> Vec<(Option<usize>, Option<Item>)> {
        let lib = |v: Vec<usize>| v.into_iter().map(|i| (Some(i), None)).collect();
        match idx {
            0 => lib((0..self.tracks.len()).filter(|&i| self.favorites.contains(&self.tracks[i].key())).collect()),
            1 => {
                let mut v: Vec<(usize, u32)> = (0..self.tracks.len())
                    .filter_map(|i| self.stats.plays.get(&self.tracks[i].key()).filter(|p| p.count > 0).map(|p| (i, p.count)))
                    .collect();
                v.sort_by(|a, b| b.1.cmp(&a.1));
                lib(v.into_iter().take(50).map(|x| x.0).collect())
            }
            2 => {
                let mut seen = HashSet::new();
                let mut out = vec![];
                for h in self.stats.history.iter().rev() {
                    if !seen.insert(h.k.clone()) {
                        continue;
                    }
                    if let Some(i) = self.resolver.by_key(&h.k) {
                        out.push(i);
                    }
                    if out.len() >= 50 {
                        break;
                    }
                }
                lib(out)
            }
            3 => {
                let mut v: Vec<usize> = (0..self.tracks.len()).filter(|&i| self.stats.plays.get(&self.tracks[i].key()).map(|p| p.count == 0).unwrap_or(true)).collect();
                v.sort_by(|&a, &b| self.tracks[b].added.cmp(&self.tracks[a].added));
                v.truncate(200);
                lib(v)
            }
            4 => {
                let mut v: Vec<usize> = (0..self.tracks.len()).collect();
                v.sort_by(|&a, &b| self.tracks[b].added.cmp(&self.tracks[a].added));
                v.truncate(50);
                lib(v)
            }
            i => match self.store.playlists.get(i - AUTO_PLAYLISTS.len()) {
                Some(p) => p.items.iter().map(|it| (self.resolver.find(it), Some(it.clone()))).collect(),
                None => vec![],
            },
        }
    }
    pub fn pl_name(&self, idx: usize) -> String {
        if idx < AUTO_PLAYLISTS.len() {
            crate::lingua::t(AUTO_PLAYLISTS[idx].0).to_string()
        } else {
            self.store.playlists.get(idx - AUTO_PLAYLISTS.len()).map(|p| p.name.clone()).unwrap_or_default()
        }
    }
    pub fn save_playlists(&self) {
        playlists::save_json("playlists", &self.store);
    }
    pub fn add_to_playlist(&mut self, pi: usize, items: Vec<Item>) {
        if let Some(p) = self.store.playlists.get_mut(pi) {
            let n = items.len();
            p.items.extend(items);
            let name = p.name.clone();
            self.save_playlists();
            self.toast(tf!("{} em “{}”", util::plural(n, t!("música adicionada"), t!("músicas adicionadas")), name));
        }
    }
    pub fn new_playlist(&mut self, name: String, items: Vec<Item>) {
        let n = items.len();
        self.store.add(name.clone(), items);
        self.save_playlists();
        self.toast(if n > 0 { tf!("Playlist “{}” criada com {}", name, util::plural(n, t!("música"), t!("músicas"))) } else { tf!("Playlist “{}” criada", name) });
    }

    // ---------- tocador ----------
    pub fn track(&self, id: u64) -> Option<&Track> {
        self.by_id.get(&id).map(|&i| &self.tracks[i])
    }

    pub fn toggle_fav(&mut self, t: &Track) {
        let k = t.key();
        if !self.favorites.remove(&k) {
            self.favorites.insert(k);
            self.toast(tf!("♥ “{}” nas favoritas", t.info.title));
        } else {
            self.toast(tf!("“{}” saiu das favoritas", t.info.title));
        }
        playlists::save_favorites(&self.favorites);
        if self.so_favoritas {
            self.refresh_favs();
        }
    }

    /// Toca uma lista a partir de um item. Com o aleatório ligado, o item escolhido vem primeiro.
    pub fn play_list(&mut self, ids: Vec<u64>, start: usize) {
        if ids.is_empty() {
            return;
        }
        let start = start.min(ids.len() - 1);
        self.queue.original = None;
        self.queue.origem = None;
        if self.cfg.aleatorio {
            let first = ids[start];
            let mut rest: Vec<u64> = ids.iter().copied().enumerate().filter(|(i, _)| *i != start).map(|x| x.1).collect();
            shuffle(&mut rest);
            self.queue.original = Some(ids.clone());
            self.queue.items = std::iter::once(first).chain(rest).collect();
            self.queue.pos = Some(0);
        } else {
            self.queue.items = ids;
            self.queue.pos = Some(start);
        }
        self.load_current(true);
    }

    pub fn play_indices(&mut self, idx: &[usize], start: usize) {
        let ids = idx.iter().map(|&i| self.tracks[i].id).collect();
        self.play_list(ids, start);
    }

    fn finish_listen(&mut self) {
        if let Some(mut l) = self.listen.take() {
            if l.secs >= 1.0 {
                self.stats.finish(&mut l, util::now_secs());
                self.stats.save();
            }
        }
    }

    fn begin(&mut self, t: Track) {
        self.finish_listen();
        self.listen = Some(Listen { key: t.key(), artist: t.info.artist.clone(), title: t.info.title.clone(), dur: t.info.duration, secs: 0.0, saved: 0.0, counted: false });
        self.last_pos = 0.0;
        let _ = self.mpris.tx.send(Update::Meta(Some(Meta {
            id: t.id,
            title: t.info.title.clone(),
            artist: t.info.artist.clone(),
            album: t.info.album.clone(),
            album_artist: t.info.album_artist.clone(),
            length: t.info.duration,
            art: t.info.cover.clone(),
            track_no: t.info.track_no,
            url: util::file_url(&t.path),
        })));
        self.now = Some(t);
        self.load_lyrics();
        if self.cfg.cor == CorModo::Capa {
            self.update_palette();
        }
    }

    pub fn load_current(&mut self, play: bool) {
        let Some(pos) = self.queue.pos else { return };
        let Some(&id) = self.queue.items.get(pos) else { return };
        let Some(t) = self.track(id).cloned() else {
            // saiu da biblioteca (pendrive desconectado): pula
            self.queue.items.remove(pos);
            if self.queue.items.is_empty() {
                self.queue.pos = None;
                return;
            }
            self.queue.pos = Some(pos.min(self.queue.items.len() - 1));
            return self.load_current(play);
        };
        let gain = audio::dsp::replay_gain(t.info.rg.as_ref(), self.cfg.replaygain);
        self.player.send(Cmd::Load { track: NextTrack { path: t.path.clone(), gain, dur: t.info.duration }, start: 0.0, play });
        self.begin(t);
        self.send_next();
    }

    /// Índice da próxima na fila (para a passagem automática).
    fn next_pos(&self, natural: bool) -> Option<usize> {
        let pos = self.queue.pos?;
        if natural && self.cfg.repetir == Repetir::Uma {
            return Some(pos);
        }
        if pos + 1 < self.queue.items.len() {
            Some(pos + 1)
        } else if self.cfg.repetir != Repetir::Nao && !self.queue.items.is_empty() {
            Some(0)
        } else {
            None
        }
    }

    pub fn send_next(&mut self) {
        // timer "no fim desta música": não emenda a próxima
        let parar = self.dormir == Some(Dormir::FimDaMusica);
        let n = self.next_pos(true).filter(|_| !parar).and_then(|p| self.queue.items.get(p).copied()).and_then(|id| self.track(id)).map(|t| NextTrack {
            path: t.path.clone(),
            gain: audio::dsp::replay_gain(t.info.rg.as_ref(), self.cfg.replaygain),
            dur: t.info.duration,
        });
        self.player.send(Cmd::SetNext(n));
    }

    pub fn next(&mut self) {
        match self.next_pos(false) {
            Some(p) => {
                self.queue.pos = Some(p);
                self.load_current(true);
            }
            None => self.toast(t!("Fim da fila")),
        }
    }
    pub fn prev(&mut self) {
        if self.player.shared.pos() > 3.0 {
            self.seek_to(0.0);
            return;
        }
        if let Some(p) = self.queue.pos {
            let np = if p > 0 {
                p - 1
            } else if self.cfg.repetir == Repetir::Todas {
                self.queue.items.len().saturating_sub(1)
            } else {
                0
            };
            self.queue.pos = Some(np);
            self.load_current(true);
        }
    }
    pub fn toggle_play(&mut self) {
        let sh = &self.player.shared;
        if !sh.playing.load(Ordering::Relaxed) {
            if self.queue.pos.is_some() {
                self.load_current(true);
            } else if !self.tracks.is_empty() {
                let all: Vec<usize> = match self.screen {
                    Screen::Biblioteca if !self.lib_list.is_empty() => self.lib_list.clone(),
                    _ => (0..self.tracks.len()).collect(),
                };
                self.play_indices(&all, 0);
            }
        } else if sh.paused.load(Ordering::Relaxed) {
            self.player.send(Cmd::Play);
        } else {
            self.player.send(Cmd::Pause);
        }
    }
    pub fn seek_to(&mut self, t: f64) {
        let d = self.duration();
        let t = if d > 0.0 { t.clamp(0.0, d - 0.5) } else { t.max(0.0) };
        self.player.send(Cmd::Seek(t));
        self.last_pos = t;
        let _ = self.mpris.tx.send(Update::Seeked(t));
    }
    pub fn seek_by(&mut self, d: f64) {
        let p = self.player.shared.pos();
        self.seek_to(p + d);
    }
    pub fn duration(&self) -> f64 {
        let d = self.player.shared.dur();
        if d > 0.0 { d } else { self.now.as_ref().map(|t| t.info.duration).unwrap_or(0.0) }
    }
    pub fn set_volume(&mut self, v: f32) {
        self.cfg.volume = (v * 100.0).round().clamp(0.0, 100.0) / 100.0;
        self.mudo = false;
        self.player.send(Cmd::Volume(self.volume_real()));
        let _ = self.mpris.tx.send(Update::Volume(self.cfg.volume));
        self.save_cfg();
    }
    /// O volume que sai de verdade (com o mudo e o último minuto do timer).
    fn volume_real(&self) -> f32 {
        if self.mudo { 0.0 } else { self.cfg.volume * self.fade }
    }
    pub fn toggle_mute(&mut self) {
        self.mudo = !self.mudo;
        self.player.send(Cmd::Volume(self.volume_real()));
        let _ = self.mpris.tx.send(Update::Volume(if self.mudo { 0.0 } else { self.cfg.volume }));
        self.toast(if self.mudo { t!("Mudo") } else { t!("Som ligado") });
    }
    pub fn stop(&mut self) {
        self.finish_listen();
        self.player.send(Cmd::Stop);
        self.last_pos = 0.0;
    }
    /// Volta ao começo e toca (também se estava parada ou em pausa).
    pub fn restart(&mut self) {
        if self.player.shared.playing.load(Ordering::Relaxed) {
            self.seek_to(0.0);
            self.player.send(Cmd::Play);
        } else {
            self.toggle_play();
        }
    }
    pub fn set_speed(&mut self, v: f32) {
        self.cfg.velocidade = v;
        self.player.send(Cmd::Speed(v));
        self.toast(tf!("Velocidade {}×", util::fmt_speed(v)));
        self.save_cfg();
    }
    /// Passos 0,5 · 0,75 · 1 · 1,25 · 1,5 · 2.
    pub fn step_speed(&mut self, up: bool) {
        self.set_speed(speed_step(self.cfg.velocidade, up));
    }

    // ---------- timer para dormir ----------
    pub fn set_timer(&mut self, op: usize) {
        let (nome, min) = sleep::OPCOES[op.min(sleep::OPCOES.len() - 1)];
        if min.is_none() && !self.player.shared.playing.load(Ordering::Relaxed) {
            self.toast(t!("Nada tocando: escolha um tempo em minutos"));
            return;
        }
        self.dormir = Some(Dormir::novo(min, Instant::now()));
        self.send_next();
        self.toast(tf!("☾ Para a música: {}", crate::lingua::t(nome).to_lowercase()));
    }
    pub fn cancel_timer(&mut self) {
        self.dormir = None;
        self.set_fade(1.0);
        self.send_next();
        self.toast(t!("Timer cancelado"));
    }
    /// Segundos que faltam para o timer parar a música.
    pub fn timer_left(&self) -> Option<f64> {
        let resto = (self.duration() - self.player.shared.pos()) / self.cfg.velocidade as f64;
        self.dormir.map(|d| d.falta(Instant::now(), resto))
    }
    fn set_fade(&mut self, f: f32) {
        if (f - self.fade).abs() > 0.004 || (f != self.fade && (f == 0.0 || f == 1.0)) {
            self.fade = f;
            self.player.send(Cmd::Volume(self.volume_real()));
        }
    }
    /// Hora de dormir: pausa e devolve o volume normal.
    fn sleep_now(&mut self) {
        self.dormir = None;
        self.player.send(Cmd::Pause);
        self.set_fade(1.0);
        self.send_next();
        self.toast(t!("☾ Timer: a música parou. Boa noite!"));
    }

    // ---------- letra ----------
    pub fn load_lyrics(&mut self) {
        let Some(t) = &self.now else { return };
        let (id, path) = (t.id, t.path.clone());
        if self.letra.as_ref().map(|l| l.track) != Some(id) {
            self.letra = Some(LetraAtual { track: id, carregando: true, letra: None, sel: None });
        }
        let tx = self.jobs_tx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(Job::Letra(id, crate::lyrics::read(&path)));
        });
    }
    /// A letra está na tela (e as setas andam nela)?
    pub fn letra_aberta(&self) -> bool {
        self.screen == Screen::Tocando && self.layout_com_letra() && self.now.is_some()
    }
    /// O layout atual mostra a letra?
    pub fn layout_com_letra(&self) -> bool {
        self.layout == Layout::Letra || (self.layout == Layout::Classico && self.cfg.letra)
    }
    /// Linha em destaque: a escolhida com ↑↓ ou, sem escolha, a que está sendo cantada.
    pub fn letra_linha(&self) -> Option<usize> {
        let l = self.letra.as_ref()?;
        l.sel.map(|s| s.0).or_else(|| l.letra.as_ref()?.0.atual(self.player.shared.pos()))
    }

    // ---------- desfazer ----------
    pub fn undo_last(&mut self) {
        match self.undo.undo(&mut self.queue, &mut self.store) {
            Some((msg, playlists)) => {
                if playlists {
                    self.save_playlists();
                }
                self.send_next();
                self.toast(msg);
            }
            None => self.toast(t!("Nada para desfazer")),
        }
    }
    pub fn remove_from_queue(&mut self, i: usize) {
        let Some(&id) = self.queue.items.get(i) else { return };
        let nome = self.track(id).map(|t| t.info.title.clone()).unwrap_or_else(|| t!("A música").into());
        let Some((_, atual)) = self.queue.remove(i) else { return };
        self.undo.push(Desfeito::FilaItem { i, id, nome: nome.clone() });
        if atual {
            if self.queue.pos.is_none() {
                self.player.send(Cmd::Stop);
            } else if self.player.shared.playing.load(Ordering::Relaxed) {
                self.load_current(self.is_playing());
            }
        }
        self.q_sel = i.min(self.queue.items.len().saturating_sub(1));
        self.send_next();
        self.toast(tf!("“{}” saiu da fila · {} desfaz", nome, self.keys.label(Action::Desfazer)));
    }
    pub fn clear_queue(&mut self) {
        let antes = self.queue.clear();
        self.undo.push(Desfeito::FilaLimpa(antes));
        self.q_sel = 0;
        self.send_next();
        self.toast(tf!("Fila limpa · {} desfaz", self.keys.label(Action::Desfazer)));
    }

    /// Modo compacto sozinho abaixo de 100×30 (e a volta quando a janela cresce).
    pub fn fit_window(&mut self, w: u16, h: u16) {
        self.mini_auto = w < 60 || h < 20;
        let pequena = w < 100 || h < 30;
        if pequena != self.pequena {
            self.pequena = pequena;
            if pequena && !self.mini {
                self.mini = true;
                self.mini_sozinho = true;
            } else if !pequena && self.mini_sozinho {
                self.mini = false;
                self.mini_sozinho = false;
            }
        }
    }

    pub fn toggle_shuffle(&mut self) {
        self.cfg.aleatorio = !self.cfg.aleatorio;
        let cur = self.queue.pos.and_then(|p| self.queue.items.get(p).copied());
        if self.cfg.aleatorio {
            if let Some(p) = self.queue.pos {
                self.queue.original = Some(self.queue.items.clone());
                let mut rest: Vec<u64> = self.queue.items.split_off(p + 1);
                shuffle(&mut rest);
                self.queue.items.extend(rest);
            }
        } else if let Some(orig) = self.queue.original.take() {
            self.queue.items = orig;
            self.queue.pos = cur.and_then(|c| self.queue.items.iter().position(|&x| x == c));
        }
        self.toast(if self.cfg.aleatorio { t!("Aleatório ligado") } else { t!("Aleatório desligado") });
        let _ = self.mpris.tx.send(Update::Shuffle(self.cfg.aleatorio));
        self.save_cfg();
        self.send_next();
    }
    pub fn cycle_repeat(&mut self) {
        self.cfg.repetir = match self.cfg.repetir {
            Repetir::Nao => Repetir::Todas,
            Repetir::Todas => Repetir::Uma,
            Repetir::Uma => Repetir::Nao,
        };
        self.toast(match self.cfg.repetir {
            Repetir::Nao => t!("Repetir: desligado"),
            Repetir::Todas => t!("Repetir: a fila toda"),
            Repetir::Uma => t!("Repetir: esta música"),
        });
        let _ = self.mpris.tx.send(Update::Loop(loop_name(self.cfg.repetir)));
        self.save_cfg();
        self.send_next();
    }
    pub fn enqueue(&mut self, ids: Vec<u64>, next: bool) {
        if ids.is_empty() {
            return;
        }
        let n = ids.len();
        if self.queue.pos.is_none() {
            self.queue.items = ids;
            self.queue.pos = Some(0);
            self.queue.origem = None;
            self.load_current(true);
            return;
        }
        if next {
            let p = self.queue.pos.map(|p| p + 1).unwrap_or(0).min(self.queue.items.len());
            for (i, id) in ids.into_iter().enumerate() {
                self.queue.items.insert(p + i, id);
            }
            self.toast(tf!("{} a seguir", util::plural(n, t!("música toca"), t!("músicas tocam"))));
        } else {
            self.queue.items.extend(ids);
            self.toast(tf!("{} na fila", util::plural(n, t!("música"), t!("músicas"))));
        }
        self.send_next();
    }

    pub fn is_playing(&self) -> bool {
        self.player.shared.playing.load(Ordering::Relaxed) && !self.player.shared.paused.load(Ordering::Relaxed)
    }

    pub fn current_index(&self) -> Option<usize> {
        self.now.as_ref().and_then(|t| self.by_id.get(&t.id).copied())
    }

    // ---------- a cada quadro ----------
    pub fn tick(&mut self) {
        // leitura da biblioteca
        while let Ok(ev) = self.scan_rx.try_recv() {
            match ev {
                ScanEvent::Sources(g, s) if g == self.scan_gen => {
                    let changed = self.sources.len() != s.len() || self.sources.iter().zip(&s).any(|(a, b)| a.id != b.id || a.path != b.path);
                    self.sources = s;
                    if changed {
                        self.lib_trees[3] = None;
                    }
                }
                ScanEvent::Partial(g, t) if g == self.scan_gen => self.set_tracks(t),
                ScanEvent::Done(g, t) if g == self.scan_gen => {
                    self.set_tracks(t);
                    self.scanning = false;
                    self.send_next();
                }
                _ => {}
            }
        }
        // áudio
        while let Ok(ev) = self.player.rx.try_recv() {
            match ev {
                audio::Event::Advanced(path) => {
                    if let Some(np) = self.next_pos(true) {
                        self.queue.pos = Some(np);
                    }
                    // a próxima já estava pronta quando o timer foi ligado
                    if self.dormir == Some(Dormir::FimDaMusica) {
                        self.sleep_now();
                    }
                    let t = self.queue.pos.and_then(|p| self.queue.items.get(p).copied()).and_then(|id| self.track(id).cloned());
                    match t {
                        Some(t) if t.path == path => self.begin(t),
                        _ => {
                            if let Some(t) = self.tracks.iter().find(|t| t.path == path).cloned() {
                                self.begin(t);
                            }
                        }
                    }
                    self.send_next();
                }
                audio::Event::Ended => {
                    self.finish_listen();
                    let dormir = self.dormir == Some(Dormir::FimDaMusica);
                    if dormir {
                        self.sleep_now();
                    }
                    match self.next_pos(true).filter(|_| !dormir) {
                        Some(p) => {
                            self.queue.pos = Some(p);
                            self.load_current(true);
                        }
                        None => {
                            let _ = self.mpris.tx.send(Update::Status { playing: false, paused: false });
                        }
                    }
                }
                audio::Event::Error(path, e) => {
                    let name = path.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
                    self.toast(tf!("Não deu para tocar “{}”: {}", name, e));
                    let is_cur = self.now.as_ref().map(|t| t.path == path).unwrap_or(false);
                    if is_cur && self.queue.pos.map(|p| p + 1 < self.queue.items.len()).unwrap_or(false) {
                        self.next();
                    }
                }
                audio::Event::Devices(d) => self.devices = d,
                audio::Event::Output { name, rate } => {
                    self.output = format!("{} · {} kHz", name, util::fmt_khz(rate));
                    self.output_error = None;
                }
                audio::Event::OutputError(e) => self.output_error = Some(e),
            }
        }
        // MPRIS
        while let Ok(c) = self.mpris.rx.try_recv() {
            match c {
                mpris::Command::PlayPause => self.toggle_play(),
                mpris::Command::Play => {
                    if !self.is_playing() {
                        self.toggle_play()
                    }
                }
                mpris::Command::Pause => self.player.send(Cmd::Pause),
                mpris::Command::Stop => self.player.send(Cmd::Pause),
                mpris::Command::Next => self.next(),
                mpris::Command::Previous => self.prev(),
                mpris::Command::Seek(d) => self.seek_by(d),
                mpris::Command::SetPosition(p) => self.seek_to(p),
                mpris::Command::Volume(v) => self.set_volume(v),
                mpris::Command::Shuffle(s) => {
                    if s != self.cfg.aleatorio {
                        self.toggle_shuffle()
                    }
                }
                mpris::Command::Loop(l) => {
                    self.cfg.repetir = match l.as_str() {
                        "uma" => Repetir::Uma,
                        "todas" => Repetir::Todas,
                        _ => Repetir::Nao,
                    };
                    self.save_cfg();
                    self.send_next();
                }
                mpris::Command::Quit => self.quit = true,
            }
        }
        // tarefas em segundo plano
        while let Ok(j) = self.jobs_rx.try_recv() {
            match j {
                Job::NetworkAdded(Ok(src), remember) => {
                    if let Some((uri, pw)) = remember {
                        if !crate::network::secret_set(&uri, &pw) {
                            self.toast(t!("A senha não foi guardada (chaveiro indisponível)"));
                        }
                    }
                    let n = src.nome().to_string();
                    self.cfg.fontes.push(src);
                    self.save_cfg();
                    self.rescan();
                    self.toast(tf!("“{}” conectado", n));
                }
                Job::NetworkAdded(Err(e), _) => {
                    self.modal = Some(Modal::Message { title: t!("Não foi possível conectar").into(), lines: vec![e] });
                }
                Job::Letra(id, l) => {
                    if let Some(a) = self.letra.as_mut().filter(|a| a.track == id) {
                        a.carregando = false;
                        a.letra = l;
                        a.sel = None;
                    }
                }
                Job::Tags(paths, errors) => {
                    library::forget_cached(&paths);
                    self.rescan();
                    if errors.is_empty() {
                        self.toast(tf!("Tags gravadas em {}", util::plural(paths.len(), t!("arquivo"), t!("arquivos"))));
                    } else {
                        self.modal = Some(Modal::Message { title: t!("Algumas tags não foram gravadas").into(), lines: errors });
                    }
                }
            }
        }
        // tempo ouvido (estatísticas)
        let sh = &self.player.shared;
        let pos = sh.pos();
        if self.is_playing() {
            if let Some(l) = self.listen.as_mut() {
                let dt = pos - self.last_pos;
                if dt > 0.0 && dt < 2.0 {
                    l.secs += dt;
                }
                // conta assim que passar do limite e guarda o tempo a cada 15 s
                if (!l.counted && crate::stats::counts(l.secs, l.dur)) || l.secs - l.saved >= 15.0 {
                    self.stats.finish(l, util::now_secs());
                    self.stats.save();
                }
            }
        }
        self.last_pos = pos;
        // a letra volta a seguir a música um tempo depois da última seta
        if let Some(l) = self.letra.as_mut() {
            let segue = l.letra.as_ref().is_some_and(|x| x.0.sincronizada);
            if segue && l.sel.is_some_and(|s| s.1.elapsed() > Duration::from_secs(6)) {
                l.sel = None;
            }
        }
        // MPRIS: estado e posição
        let st = (sh.playing.load(Ordering::Relaxed), sh.paused.load(Ordering::Relaxed));
        if st != self.last_status {
            self.last_status = st;
            let _ = self.mpris.tx.send(Update::Status { playing: st.0, paused: st.1 });
        }
        if self.last_mpris_pos.elapsed() > Duration::from_millis(500) {
            self.last_mpris_pos = Instant::now();
            let _ = self.mpris.tx.send(Update::Position(pos));
        }
        // timer para dormir
        if let Some(d) = self.dormir {
            if d.acabou(Instant::now()) {
                self.sleep_now();
            } else if d != Dormir::FimDaMusica || self.is_playing() {
                let f = sleep::volume(self.timer_left().unwrap_or(f64::MAX));
                self.set_fade(f);
            }
        }
        // pendrives e HDs externos: entram e saem sozinhos
        if self.last_check.elapsed() > Duration::from_secs(3) {
            self.last_check = Instant::now();
            let now: Vec<PathBuf> = library::removable_devices().into_iter().map(|d| d.1).collect();
            if now != self.removable {
                let added = now.iter().filter(|p| !self.removable.contains(p)).count();
                self.removable = now;
                self.rescan();
                self.toast(if added > 0 { t!("Dispositivo conectado: lendo as músicas") } else { t!("Dispositivo removido") });
            }
        }
        if let Some((_, t)) = &self.toast {
            if t.elapsed() > Duration::from_secs(4) {
                self.toast = None;
            }
        }
    }

    pub fn on_exit(&mut self) {
        self.finish_listen();
        self.save_cfg();
    }

    // ---------- fontes ----------
    pub fn add_folder(&mut self, p: PathBuf) {
        match library::add_folder(&mut self.cfg.fontes, &p) {
            library::AddResult::Ok { merged } => {
                self.save_cfg();
                self.rescan();
                if merged.is_empty() {
                    self.toast(tf!("“{}” adicionada", util::tilde(&p)));
                } else {
                    self.toast(tf!("“{}” adicionada (juntou: {})", util::tilde(&p), merged.join(", ")));
                }
            }
            library::AddResult::Covered(n) => self.toast(tf!("Essa pasta já faz parte da fonte “{}”", n)),
            library::AddResult::NotFound => self.toast(t!("Pasta não encontrada")),
        }
    }

    pub fn add_network(&mut self, fields: &[Field]) {
        let get = |l: &str| fields.iter().find(|f| f.label == l).map(|f| f.value.trim().to_string()).unwrap_or_default();
        let proto = if get("Protocolo").starts_with("SSH") { "ssh" } else { "smb" }.to_string();
        let host = get("Endereço");
        if host.is_empty() {
            self.toast(t!("Falta o endereço do PC"));
            return;
        }
        let folder = get("Pasta");
        let user = get("Usuário");
        let domain = get("Domínio");
        let pw = get("Senha");
        let remember = get("Lembrar a senha") == "sim";
        let name = {
            let n = get("Nome");
            if n.is_empty() { host.clone() } else { n }
        };
        if remember && !pw.is_empty() && !util::has_cmd("secret-tool") {
            self.modal = Some(Modal::Confirm {
                title: t!("Lembrar senhas").into(),
                text: vec![
                    t!("Para guardar a senha no chaveiro é preciso o libsecret (secret-tool).").into(),
                    t!("Instalar agora? (o sudo pede a sua senha no terminal)").into(),
                ],
                yes: t!("Instalar").into(),
                action: Confirmed::Install(vec![Dep::Chaveiro]),
                sel: 0,
            });
            return;
        }
        let id = format!("net:{}", util::short_hash(&format!("{proto}|{host}|{folder}|{user}")));
        let src = Source::Rede { id, nome: name.clone(), protocolo: proto.clone(), endereco: host.clone(), pasta: folder.clone(), usuario: user.clone(), dominio: domain.clone() };
        let tx = self.jobs_tx.clone();
        self.toast(tf!("Conectando a “{}”…", name));
        std::thread::spawn(move || {
            let r = crate::network::resolve(&proto, &host, &folder, &user, &domain, Some(&pw));
            let remember = if remember && !pw.is_empty() { Some((crate::network::uri(&proto, &host, &folder, &user), pw)) } else { None };
            let _ = tx.send(Job::NetworkAdded(r.map(|_| src), remember));
        });
    }

    pub fn network_form(&mut self) {
        if !util::has_cmd("gio") {
            self.modal = Some(Modal::Confirm {
                title: t!("PCs da rede").into(),
                text: vec![
                    t!("Para tocar músicas de outros PCs (Samba ou SSH) é preciso o GVFS com Samba.").into(),
                    t!("Instalar agora? (o sudo pede a sua senha no terminal)").into(),
                ],
                yes: t!("Instalar").into(),
                action: Confirmed::Install(vec![Dep::Rede]),
                sel: 0,
            });
            return;
        }
        let f = |label, kind| Field { label, value: String::new(), kind, orig: String::new() };
        let mut fields = vec![
            Field { label: n!("Protocolo"), value: n!("Samba (pasta compartilhada)").into(), kind: FieldKind::Choice(vec![n!("Samba (pasta compartilhada)"), n!("SSH (SFTP)")]), orig: String::new() },
            f(n!("Endereço"), FieldKind::Text),
            f(n!("Pasta"), FieldKind::Text),
            f(n!("Usuário"), FieldKind::Text),
            f(n!("Domínio"), FieldKind::Text),
            f(n!("Senha"), FieldKind::Password),
            Field { label: n!("Lembrar a senha"), value: "sim".into(), kind: FieldKind::Toggle, orig: String::new() },
            f(n!("Nome"), FieldKind::Text),
        ];
        fields[3].value = util::username();
        self.modal = Some(Modal::Form {
            title: t!("Adicionar PC da rede").into(),
            fields,
            sel: 1,
            purpose: FormPurpose::Network,
            note: t!("A senha vai para o chaveiro do sistema, nunca para o arquivo de configuração.").into(),
        });
    }

    // ---------- tags ----------
    pub fn tag_editor(&mut self, idx: Vec<usize>, album: bool) {
        if idx.is_empty() {
            return;
        }
        let t = &self.tracks[idx[0]];
        let same = |f: &dyn Fn(&Track) -> String| {
            let v = f(t);
            if idx.iter().all(|&i| f(&self.tracks[i]) == v) { v } else { String::new() }
        };
        let mk = |label: &'static str, v: String| Field { label, orig: v.clone(), value: v, kind: FieldKind::Text };
        let mut fields = vec![];
        if !album {
            fields.push(mk(n!("Título"), t.info.title.clone()));
            fields.push(mk(n!("Artista"), t.info.artist.clone()));
        } else {
            fields.push(mk(n!("Artista"), same(&|t| t.info.artist.clone())));
        }
        fields.push(mk(n!("Artista do álbum"), same(&|t| t.info.album_artist.clone())));
        fields.push(mk(n!("Álbum"), same(&|t| t.info.album.clone())));
        fields.push(mk(n!("Gênero"), same(&|t| t.info.genre.clone().unwrap_or_default())));
        fields.push(mk(n!("Compositor"), same(&|t| t.info.composer.clone().unwrap_or_default())));
        fields.push(mk(n!("Ano"), same(&|t| t.info.year.map(|y| y.to_string()).unwrap_or_default())));
        if !album {
            fields.push(mk(n!("Faixa"), if t.info.track_no > 0 { t.info.track_no.to_string() } else { String::new() }));
        }
        fields.push(mk(n!("Capa (caminho da imagem)"), String::new()));
        let paths: Vec<PathBuf> = idx.iter().map(|&i| self.tracks[i].path.clone()).collect();
        let title = if album { tf!("Editar álbum · {}", util::plural(paths.len(), t!("música"), t!("músicas"))) } else { t!("Editar música").to_string() };
        self.modal = Some(Modal::Form {
            title,
            fields,
            sel: 0,
            purpose: FormPurpose::Tags(paths),
            note: t!("Grava direto no arquivo. Campos que você não mudar ficam como estão.").into(),
        });
    }

    pub fn save_tags(&mut self, paths: Vec<PathBuf>, fields: &[Field]) {
        let changed = |l: &str| fields.iter().find(|f| f.label == l && f.value != f.orig).map(|f| f.value.clone());
        let e = crate::tags::Edit {
            title: changed("Título"),
            artist: changed("Artista"),
            album_artist: changed("Artista do álbum"),
            album: changed("Álbum"),
            genre: changed("Gênero"),
            composer: changed("Compositor"),
            year: changed("Ano"),
            track_no: changed("Faixa"),
            cover: changed("Capa (caminho da imagem)").filter(|s| !s.trim().is_empty()).map(|s| util::expand_tilde(s.trim())),
        };
        let tx = self.jobs_tx.clone();
        self.toast(t!("Gravando as tags…"));
        std::thread::spawn(move || {
            let mut errors = vec![];
            for p in &paths {
                if let Err(x) = crate::tags::write(p, &e) {
                    errors.push(format!("{}: {x}", p.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default()));
                }
            }
            let _ = tx.send(Job::Tags(paths, errors));
        });
    }

    pub fn request_install(&mut self, deps: Vec<Dep>) {
        self.install_request = Some(deps);
    }

    pub fn after_install(&mut self, report: Report) {
        self.render = report.render();
        self.report = report;
    }
}

/// Próximo passo da velocidade (0,5 a 2).
pub fn speed_step(v: f32, up: bool) -> f32 {
    const P: [f32; 6] = [0.5, 0.75, 1.0, 1.25, 1.5, 2.0];
    if up { P.into_iter().find(|p| *p > v + 0.001).unwrap_or(2.0) } else { P.into_iter().rev().find(|p| *p < v - 0.001).unwrap_or(0.5) }
}

pub fn loop_name(r: Repetir) -> &'static str {
    match r {
        Repetir::Nao => "nao",
        Repetir::Todas => "todas",
        Repetir::Uma => "uma",
    }
}

/// Embaralha (xorshift com semente do relógio; não precisa ser criptográfico).
pub fn shuffle<T>(v: &mut [T]) {
    let mut s = (util::now_ms() as u64) ^ 0x9E3779B97F4A7C15;
    for i in (1..v.len()).rev() {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        let j = (s % (i as u64 + 1)) as usize;
        v.swap(i, j);
    }
}

#[cfg(test)]
impl App {
    /// App com 6 músicas, sem som, sem MPRIS e sem ler nem gravar os dados de verdade.
    pub fn teste() -> (App, Receiver<Cmd>) {
        let report = Report {
            term: "xterm-kitty".into(),
            tty: false,
            truecolor: true,
            utf8: true,
            image: crate::compat::Image::Kitty,
            keyboard: true,
            missing_symbols: Some(vec![]),
            cols: 140,
            rows: 40,
            has_fclist: true,
            has_gio: true,
            has_secret: true,
            audio_devices: vec![],
            pkg: None,
        };
        let (player, cmds) = Player::mudo();
        let mpris = Mpris { tx: unbounded().0, rx: unbounded().1 };
        let mut app = App::com(Config::default(), report, player, mpris);
        app.store = Store::default();
        app.stats = Stats::default();
        app.favorites = BTreeSet::new();
        let t = |i: u64| Track {
            id: i,
            path: format!("/m/{i}.mp3").into(),
            info: crate::tags::Info {
                title: format!("Música {i} com um título bem comprido para não caber na tela estreita"),
                artist: "Artista".into(),
                album: "Álbum".into(),
                duration: 200.0,
                format: "MP3".into(),
                ..Default::default()
            },
            source_id: String::new(),
            source_type: crate::library::SourceType::Pasta,
            added: 0,
            copies: 1,
        };
        app.set_tracks((1..=6).map(t).collect());
        (app, cmds)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn passos_da_velocidade() {
        assert_eq!(speed_step(1.0, true), 1.25);
        assert_eq!(speed_step(1.0, false), 0.75);
        assert_eq!(speed_step(1.1, true), 1.25); // valor intermediário escolhido em F9
        assert_eq!(speed_step(2.0, true), 2.0);
        assert_eq!(speed_step(0.5, false), 0.5);
    }
}
