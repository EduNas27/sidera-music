// Teclado e mouse.
use crate::app::*;
use crate::audio::Cmd;
use crate::audio::dsp::PRESETS;
use crate::config::{CorModo, Layout, Rg, Visual};
use crate::keys::{self, Action, Linha};
use crate::libview::NodeKey;
use crate::playlists::{self, Item};
use crate::queue::Desfeito;
use crate::sleep;
use crate::util;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use std::path::PathBuf;

pub const SETTINGS: [&str; 9] = [
    n!("Fontes de música"),
    n!("Aparência"),
    n!("Visualizador e capa"),
    n!("Passagem entre músicas"),
    n!("ReplayGain"),
    n!("Velocidade"),
    n!("Saída de áudio"),
    n!("Teclas"),
    n!("Sobre"),
];

fn move_sel(sel: &mut usize, len: usize, d: isize) {
    if len == 0 {
        *sel = 0;
        return;
    }
    let v = *sel as isize + d;
    *sel = v.clamp(0, len as isize - 1) as usize;
}

/// Anda só pelas posições visíveis (filtro de favoritas).
fn move_visible(sel: &mut usize, vis: &[usize], d: isize) {
    let mut at = vis.iter().position(|i| *i >= *sel).unwrap_or(vis.len().saturating_sub(1));
    // a seleção estava num item escondido: descer já para no próximo visível
    let d = if d > 0 && vis.get(at).is_some_and(|i| *i > *sel) { d - 1 } else { d };
    move_sel(&mut at, vis.len(), d);
    *sel = vis.get(at).copied().unwrap_or(0);
}

/// Cancela uma janela sem sair da parte de baixo do teclado: H ou ← (além de Esc).
fn cancels(k: &KeyEvent) -> bool {
    matches!(k.code, KeyCode::Esc | KeyCode::Left | KeyCode::Char('h') | KeyCode::Char('H'))
}

/// Edição simples de uma linha de texto. Ctrl+H apaga uma letra, Ctrl+W uma palavra, Ctrl+X tudo.
fn edit_text(v: &mut String, k: &KeyEvent) -> bool {
    match k.code {
        KeyCode::Char(c) if !k.modifiers.intersects(KeyModifiers::CONTROL | KeyModifiers::ALT) => {
            v.push(c);
            true
        }
        KeyCode::Char('u' | 'x') if k.modifiers.contains(KeyModifiers::CONTROL) => {
            v.clear();
            true
        }
        KeyCode::Char('w') if k.modifiers.contains(KeyModifiers::CONTROL) => {
            let t = v.trim_end().len();
            v.truncate(t);
            while v.chars().last().map(|c| !c.is_whitespace() && c != '/').unwrap_or(false) {
                v.pop();
            }
            true
        }
        KeyCode::Char('h') if k.modifiers.contains(KeyModifiers::CONTROL) => {
            v.pop();
            true
        }
        KeyCode::Backspace => {
            v.pop();
            true
        }
        _ => false,
    }
}

/// Completa o caminho de uma pasta com Tab.
fn complete_dir(v: &mut String) {
    let p = util::expand_tilde(v);
    let (dir, prefix) = if v.ends_with('/') {
        (p.clone(), String::new())
    } else {
        (p.parent().map(|x| x.to_path_buf()).unwrap_or_else(|| PathBuf::from("/")), p.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default())
    };
    let Ok(rd) = std::fs::read_dir(&dir) else { return };
    let mut opts: Vec<String> = rd
        .flatten()
        .filter(|e| e.path().is_dir())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.starts_with(&prefix) && (!n.starts_with('.') || prefix.starts_with('.')))
        .collect();
    opts.sort();
    if opts.is_empty() {
        return;
    }
    let mut common = opts[0].clone();
    for o in &opts[1..] {
        while !o.starts_with(&common) {
            common.pop();
        }
    }
    let base = if v.ends_with('/') { v.clone() } else { v[..v.len() - prefix.len()].to_string() };
    *v = format!("{base}{common}{}", if opts.len() == 1 { "/" } else { "" });
}

impl App {
    pub fn on_key(&mut self, k: KeyEvent) {
        if self.gate == Some(Gate::Compat) && !self.mini_auto {
            return self.key_gate(k);
        }
        if self.modal.is_some() {
            return self.key_modal(k);
        }
        // campo de busca ativo (F5) ou filtro da biblioteca
        let modified_arrow = matches!(k.code, KeyCode::Left | KeyCode::Right | KeyCode::Up | KeyCode::Down)
            && k.modifiers.intersects(KeyModifiers::CONTROL | KeyModifiers::ALT | KeyModifiers::SHIFT);
        if self.screen == Screen::Busca && self.search_edit && !modified_arrow {
            match k.code {
                KeyCode::Esc | KeyCode::Down | KeyCode::Enter | KeyCode::Tab => {
                    self.search_edit = false;
                    return;
                }
                _ => {
                    if edit_text(&mut self.search, &k) {
                        self.run_search();
                        return;
                    }
                    // as F e as combinações com Ctrl e Alt continuam valendo
                    let command = matches!(k.code, KeyCode::F(_)) || k.modifiers.intersects(KeyModifiers::CONTROL | KeyModifiers::ALT);
                    if !command {
                        return;
                    }
                }
            }
        }
        let Some(name) = keys::key_name(&k) else { return };
        if k.code == KeyCode::Esc {
            self.pending_g = false;
            return self.escape();
        }
        let action = if self.pending_g {
            self.pending_g = false;
            self.keys.action(&format!("g {name}")).or_else(|| self.keys.action(&name))
        } else if self.keys.is_prefix(&name) && self.keys.action(&name).is_none() {
            self.pending_g = true;
            return;
        } else {
            self.keys.action(&name)
        };
        // mini player: as setas viram tempo e volume, e só valem as ações do player
        if self.mini || self.mini_auto {
            use Action::*;
            let a = match action {
                Some(Cima) => Some(VolumeMais),
                Some(Baixo) => Some(VolumeMenos),
                Some(Fechar) => Some(Voltar10),
                Some(Abrir) => Some(Avancar10),
                Some(Tocar) => Some(TocarPausar),
                other => other,
            };
            if let Some(a) = a {
                let ok = !precisa_da_lista(a);
                if ok {
                    if a == Favoritar {
                        if let Some(t) = self.now.clone() {
                            self.toggle_fav(&t);
                        }
                    } else {
                        self.act(a);
                    }
                }
            }
            return;
        }
        // teclas próprias de cada tela (não trocáveis, mostradas no rodapé)
        if action.is_none() && self.local_key(&k) {
            return;
        }
        if let Some(a) = action {
            self.act(a);
        }
    }

    fn escape(&mut self) {
        if self.mini && !self.mini_auto {
            self.mini = false;
            self.mini_sozinho = false;
            return;
        }
        match self.screen {
            Screen::Biblioteca if self.lib_focus == Focus::Right => self.lib_focus = Focus::Left,
            Screen::Biblioteca if !self.lib_filter.is_empty() => {
                self.lib_filter.clear();
                self.dirty_lib = true;
            }
            Screen::Playlists if self.pl_focus == Focus::Right => self.pl_focus = Focus::Left,
            Screen::Config if self.set_focus == Focus::Right => self.set_focus = Focus::Left,
            _ => {}
        }
    }

    fn key_gate(&mut self, k: KeyEvent) {
        match k.code {
            KeyCode::Char('i') | KeyCode::Char('I') | KeyCode::Char('a') | KeyCode::Char('A') => {
                let deps = self.report.installable();
                if deps.is_empty() {
                    self.gate = None;
                } else {
                    self.request_install(deps);
                }
            }
            KeyCode::Char('c') | KeyCode::Char('C') | KeyCode::Enter => {
                self.cfg.compat_lembrar = self.report.signature();
                self.save_cfg();
                self.gate = None;
            }
            KeyCode::Char('s') | KeyCode::Char('S') | KeyCode::Esc | KeyCode::Char('q') => self.quit = true,
            _ => {}
        }
    }

    pub fn act(&mut self, a: Action) {
        use Action::*;
        if matches!(a, Fila | Biblioteca | TocandoAgora | Busca | Playlists | Estatisticas | Equalizador | Configuracoes | Ajuda | TelaAnterior | TelaSeguinte) {
            self.mini = false;
            self.mini_sozinho = false;
            if self.mini_auto {
                self.toast(t!("Aumente a janela para ver as telas (pelo menos 60×20)"));
                return;
            }
        }
        match a {
            MiniPlayer => {
                if self.mini_auto {
                    self.toast(t!("A janela está pequena: o modo compacto fica até ela crescer"));
                } else {
                    self.mini = !self.mini;
                    self.mini_sozinho = false;
                }
            }
            Fila => self.screen = Screen::Fila,
            Biblioteca => self.screen = Screen::Biblioteca,
            TocandoAgora => self.screen = Screen::Tocando,
            Busca => {
                self.screen = Screen::Busca;
                self.search_edit = true;
            }
            Playlists => self.screen = Screen::Playlists,
            Estatisticas => self.screen = Screen::Estatisticas,
            Equalizador => self.screen = Screen::Equalizador,
            Configuracoes => {
                self.screen = Screen::Config;
                self.player.send(Cmd::ListDevices);
            }
            Ajuda => self.screen = Screen::Ajuda,
            TelaAnterior | TelaSeguinte => {
                // mesma ordem da barra de cima (F2 … F9, F1), dando a volta
                let n = crate::app::SCREENS.len();
                let i = crate::app::SCREENS.iter().position(|s| s.0 == self.screen).unwrap_or(0);
                let j = if a == TelaSeguinte { (i + 1) % n } else { (i + n - 1) % n };
                let target = match crate::app::SCREENS[j].0 {
                    Screen::Fila => Fila,
                    Screen::Biblioteca => Biblioteca,
                    Screen::Tocando => TocandoAgora,
                    Screen::Busca => Busca,
                    Screen::Playlists => Playlists,
                    Screen::Estatisticas => Estatisticas,
                    Screen::Equalizador => Equalizador,
                    Screen::Config => Configuracoes,
                    Screen::Ajuda => Ajuda,
                };
                self.act(target);
                if target == Busca {
                    // passando pelas telas: não prende o teclado no campo de busca (/ ou Enter para digitar)
                    self.search_edit = false;
                }
            }
            TocarPausar => self.toggle_play(),
            Proxima => self.next(),
            Anterior => self.prev(),
            Voltar10 => self.seek_by(-10.0),
            Avancar10 => self.seek_by(10.0),
            VolumeMais => self.set_volume(self.cfg.volume + 0.05),
            VolumeMenos => self.set_volume(self.cfg.volume - 0.05),
            Voltar60 => self.seek_by(-60.0),
            Avancar60 => self.seek_by(60.0),
            DoInicio => self.restart(),
            Continuar => {
                if self.player.shared.playing.load(std::sync::atomic::Ordering::Relaxed) {
                    self.toggle_play();
                } else {
                    self.toast(tf!("Nada em pausa · {} toca", self.keys.label(TocarPausar)));
                }
            }
            Parar => self.stop(),
            Mudo => self.toggle_mute(),
            VelocidadeMais => self.step_speed(true),
            VelocidadeMenos => self.step_speed(false),
            VelocidadeNormal => self.set_speed(1.0),
            Aleatorio => self.toggle_shuffle(),
            Repetir => self.cycle_repeat(),
            Timer => {
                if self.dormir.is_some() {
                    self.cancel_timer();
                } else {
                    self.modal = Some(Modal::Timer { sel: 1 });
                }
            }
            Paleta => {
                self.modal = Some(Modal::Palette { query: String::new(), rows: self.palette_rows(""), sel: 0, scroll: 0 });
            }
            Letra => {
                // de outra tela: abre Tocando agora já com a letra
                let fora = self.screen != Screen::Tocando || self.mini;
                if fora {
                    self.act(TocandoAgora);
                }
                if !fora || (!self.mini_auto && !self.layout_com_letra()) {
                    self.alterna_letra();
                }
            }
            ProximoLayout => {
                if self.screen != Screen::Tocando || self.mini {
                    // de outra tela, primeiro mostra o layout atual
                    self.act(TocandoAgora);
                } else {
                    self.set_layout(self.layout.passo(1));
                }
            }
            PainelFila => {
                if self.screen == Screen::Tocando && !self.mini && self.layout == Layout::Centralizado {
                    self.cfg.painel_fila = !self.cfg.painel_fila;
                } else {
                    self.act(TocandoAgora);
                    if self.mini_auto {
                        return;
                    }
                    self.set_layout(Layout::Centralizado);
                    self.cfg.painel_fila = true;
                }
                self.save_cfg();
            }
            EscolherLetra => match self.now.clone() {
                Some(t) => {
                    let dir = t.path.parent().map(util::tilde).unwrap_or_else(|| "~".into());
                    self.modal = Some(Modal::Prompt {
                        title: tf!("Letra de “{}”", t.info.title),
                        hint: t!("Caminho do arquivo .lrc ou .txt (→ completa pastas)").into(),
                        value: format!("{dir}/"),
                        purpose: Purpose::ChooseLyrics(t.path),
                    });
                }
                None => self.toast(t!("Toque a música antes de escolher a letra")),
            },
            Desfazer => self.undo_last(),
            SalvarFila if self.screen == Screen::Equalizador && !self.mini => self.modal = Some(self.preset_prompt()),
            SalvarFila => {
                let items: Vec<Item> = self.queue.items.iter().filter_map(|id| self.track(*id)).map(Item::from_track).collect();
                if items.is_empty() {
                    self.toast(t!("A fila está vazia: nada para salvar"));
                } else {
                    let title = tf!("Salvar a fila como playlist ({})", util::plural(items.len(), t!("música"), t!("músicas")));
                    self.modal = Some(Modal::Prompt { title, hint: t!("Nome da playlist").into(), value: String::new(), purpose: Purpose::NewPlaylist(items) });
                }
            }
            LimparFila if self.screen == Screen::Equalizador && !self.mini => self.delete_preset(),
            LimparFila => {
                if self.queue.items.is_empty() {
                    self.toast(t!("A fila já está vazia"));
                } else {
                    let resto = if self.is_playing() { t!("A música que está tocando continua.") } else { "" };
                    self.modal = Some(Modal::Confirm {
                        title: t!("Limpar a fila").into(),
                        text: vec![tf!("Tirar {} da fila? {}", util::plural(self.queue.items.len(), t!("música"), t!("músicas")), resto), tf!("{} desfaz.", self.keys.label(Desfazer))],
                        yes: t!("Limpar").into(),
                        action: Confirmed::ClearQueue,
                        sel: 0,
                    });
                }
            }
            SoFavoritas => self.toggle_so_favoritas(),
            IrParaAtual => self.go_to_current(),
            AbrirAlbum => match self.now.as_ref().map(|t| t.album_key()) {
                Some(k) => {
                    if self.so_favoritas {
                        self.toggle_so_favoritas();
                    }
                    self.act(Biblioteca);
                    if self.screen == Screen::Biblioteca {
                        self.reveal(NodeKey::Album(k));
                        self.select_current();
                    }
                }
                None => self.toast(t!("Nada tocando")),
            },
            AtualizarBiblioteca => {
                self.rescan();
                self.toast(t!("Atualizando a biblioteca…"));
            }
            VisualizadorLigado => {
                self.cfg.visualizador_ligado = !self.cfg.visualizador_ligado;
                self.toast(if self.cfg.visualizador_ligado { t!("Visualizador ligado") } else { t!("Visualizador desligado") });
                self.save_cfg();
            }
            NovaPlaylist => {
                self.modal = Some(Modal::Prompt { title: t!("Nova playlist").into(), hint: t!("Nome da playlist").into(), value: String::new(), purpose: Purpose::NewPlaylist(vec![]) });
            }
            ImportarPlaylist => {
                let start = crate::library::music_candidates().first().map(|p| util::tilde(p)).unwrap_or_else(|| "~".into());
                self.modal = Some(Modal::Prompt { title: t!("Importar playlist M3U/M3U8").into(), hint: t!("Caminho do arquivo .m3u8 ou .m3u (→ completa pastas)").into(), value: format!("{start}/"), purpose: Purpose::ImportM3u });
            }
            ExportarPlaylist => {
                if self.screen != Screen::Playlists {
                    self.toast(t!("Escolha a playlist na tela Playlists para exportar"));
                    return;
                }
                let name = self.pl_name(self.pl_sel);
                let dir = crate::library::music_candidates().first().map(|p| util::tilde(p)).unwrap_or_else(|| "~".into());
                let safe: String = name.chars().map(|c| if "/\\:*?\"<>|".contains(c) { ' ' } else { c }).collect();
                self.modal = Some(Modal::Prompt { title: t!("Exportar playlist").into(), hint: t!("Salvar como (.m3u8)").into(), value: format!("{dir}/{}.m3u8", safe.trim()), purpose: Purpose::ExportM3u(self.pl_sel) });
            }
            Visualizador => {
                self.cfg.visualizador = if self.cfg.visualizador == Visual::Barras { Visual::Ondas } else { Visual::Barras };
                self.toast(if self.cfg.visualizador == Visual::Barras { t!("Visualizador em barras") } else { t!("Visualizador em ondas") });
                self.save_cfg();
            }
            CorDaCapa => {
                self.cfg.cor = if self.cfg.cor == CorModo::Capa { CorModo::Sidera } else { CorModo::Capa };
                self.update_palette();
                self.toast(if self.cfg.cor == CorModo::Capa { t!("Cor de destaque: da capa") } else { t!("Cor de destaque: do Sidera") });
                self.save_cfg();
            }
            Sair => {
                if self.is_playing() {
                    self.modal = Some(Modal::Confirm {
                        title: t!("Sair do Sidera Música").into(),
                        text: vec![t!("Uma música está tocando. Sair mesmo assim?").into()],
                        yes: t!("Sair").into(),
                        action: Confirmed::Quit,
                        sel: 0,
                    });
                } else {
                    self.quit = true;
                }
            }
            FiltrarBiblioteca => {
                self.act(Biblioteca);
                if self.screen == Screen::Biblioteca && !self.mini_auto {
                    self.modal = Some(Modal::Prompt { title: t!("Filtrar a biblioteca").into(), hint: t!("Digite parte do nome; cancelar limpa o filtro").into(), value: self.lib_filter.clone(), purpose: Purpose::LibFilter });
                }
            }
            Favoritar => {
                if let Some(t) = self.selected_track_for_fav() {
                    self.toggle_fav(&t);
                }
            }
            _ => self.screen_action(a),
        }
    }

    fn selected_track_for_fav(&self) -> Option<crate::library::Track> {
        let from_sel = match self.screen {
            Screen::Biblioteca if self.lib_focus == Focus::Right => self.lib_list.get(self.list_sel).copied(),
            Screen::Fila => self.queue.items.get(self.q_sel).and_then(|id| self.by_id.get(id).copied()),
            Screen::Busca => match self.search_rows.get(self.search_sel) {
                Some(SearchRow::Song(i)) => Some(*i),
                _ => None,
            },
            Screen::Playlists if self.pl_focus == Focus::Right => self.pl_tracks(self.pl_sel).get(self.pl_item_sel).and_then(|x| x.0),
            _ => None,
        };
        from_sel.map(|i| self.tracks[i].clone()).or_else(|| self.now.clone())
    }

    /// Músicas que a ação vale na tela atual (item selecionado; na árvore, tudo do item).
    fn selection(&self) -> Vec<usize> {
        match self.screen {
            Screen::Biblioteca => {
                if self.lib_focus == Focus::Right {
                    self.lib_list.get(self.list_sel).map(|&i| vec![i]).unwrap_or_default()
                } else {
                    self.lib_rows.get(self.lib_sel).map(|r| self.tracks_of(&r.key)).unwrap_or_default()
                }
            }
            Screen::Busca => match self.search_rows.get(self.search_sel) {
                Some(SearchRow::Song(i)) => vec![*i],
                Some(SearchRow::Album(k, ..)) | Some(SearchRow::Artist(k, ..)) => self.tracks_of(k),
                _ => vec![],
            },
            Screen::Playlists => {
                let t = self.pl_tracks(self.pl_sel);
                if self.pl_focus == Focus::Right {
                    t.get(self.pl_item_sel).and_then(|x| x.0).map(|i| vec![i]).unwrap_or_default()
                } else {
                    t.into_iter().filter_map(|x| x.0).collect()
                }
            }
            Screen::Fila => self.queue.items.get(self.q_sel).and_then(|id| self.by_id.get(id)).map(|&i| vec![i]).unwrap_or_default(),
            Screen::Tocando => self.current_index().map(|i| vec![i]).unwrap_or_default(),
            _ => vec![],
        }
    }

    /// N: seleciona a música que está tocando na lista da tela atual.
    fn go_to_current(&mut self) {
        let Some(id) = self.now.as_ref().map(|t| t.id) else {
            self.toast(t!("Nada tocando"));
            return;
        };
        let ti = self.by_id.get(&id).copied();
        let found = match self.screen {
            Screen::Fila => match self.queue.pos {
                Some(p) => {
                    self.q_sel = p;
                    true
                }
                None => false,
            },
            Screen::Playlists => match self.pl_tracks(self.pl_sel).iter().position(|x| x.0.is_some() && x.0 == ti) {
                Some(i) => {
                    self.pl_item_sel = i;
                    self.pl_focus = Focus::Right;
                    true
                }
                None => false,
            },
            Screen::Busca => match self.search_rows.iter().position(|r| matches!(r, SearchRow::Song(i) if Some(*i) == ti)) {
                Some(i) => {
                    self.search_sel = i;
                    self.search_edit = false;
                    true
                }
                None => false,
            },
            Screen::Biblioteca => {
                if !self.select_current() {
                    // não está na lista aberta: abre o álbum dela
                    if let Some(k) = self.now.as_ref().map(|t| t.album_key()) {
                        self.reveal(NodeKey::Album(k));
                    }
                    self.select_current()
                } else {
                    true
                }
            }
            Screen::Tocando => {
                if let Some(l) = self.letra.as_mut() {
                    l.sel = None;
                }
                true
            }
            _ => {
                self.toast(t!("Esta tela não tem lista de músicas"));
                return;
            }
        };
        if !found {
            self.toast(t!("A música que está tocando não está nesta lista"));
        }
    }
    /// Seleciona a música atual na lista da direita da Biblioteca, se ela estiver lá.
    fn select_current(&mut self) -> bool {
        let ti = self.current_index();
        match self.lib_list.iter().position(|i| Some(*i) == ti) {
            Some(i) => {
                self.lib_focus = Focus::Right;
                self.list_sel = i;
                true
            }
            None => false,
        }
    }

    fn screen_action(&mut self, a: Action) {
        use Action::*;
        match a {
            // no equalizador, a "página" é 3 dB
            PaginaCima | PaginaBaixo if self.screen == Screen::Equalizador => {
                self.eq_adjust(self.eq_sel, if a == PaginaCima { 3.0 } else { -3.0 });
            }
            PaginaCima | PaginaBaixo => {
                let step = if a == PaginaCima { Cima } else { Baixo };
                for _ in 0..self.report.rows.saturating_sub(12).clamp(5, 60) {
                    self.screen_action(step);
                    if self.search_edit {
                        // o topo da busca é o campo de texto: a página para no primeiro resultado
                        self.search_edit = false;
                        break;
                    }
                }
            }
            PorNaFila | TocarASeguir => {
                let ids: Vec<u64> = self.selection().iter().map(|&i| self.tracks[i].id).collect();
                if self.screen == Screen::Fila && a == TocarASeguir {
                    // na fila: move o item para logo depois da atual
                    let i = self.q_sel;
                    if let (Some(p), true) = (self.queue.pos, i < self.queue.items.len()) {
                        if i != p {
                            let id = self.queue.items.remove(i);
                            let p2 = if i < p { p - 1 } else { p };
                            self.queue.pos = Some(p2);
                            self.queue.items.insert(p2 + 1, id);
                            self.q_sel = p2 + 1;
                            self.send_next();
                            self.toast(t!("Toca a seguir"));
                        }
                    }
                    return;
                }
                self.enqueue(ids, a == TocarASeguir);
            }
            AdicionarPlaylist => {
                let items: Vec<Item> = self.selection().iter().map(|&i| Item::from_track(&self.tracks[i])).collect();
                if !items.is_empty() {
                    self.modal = Some(Modal::PickPlaylist { items, sel: 0 });
                }
            }
            EditarTags if self.screen == Screen::Playlists && self.pl_focus == Focus::Left => match self.pl_sel.checked_sub(AUTO_PLAYLISTS.len()) {
                Some(u) if u < self.store.playlists.len() => {
                    let name = self.store.playlists[u].name.clone();
                    self.modal = Some(Modal::Prompt { title: t!("Renomear playlist").into(), hint: t!("Novo nome").into(), value: name, purpose: Purpose::RenamePlaylist(u) });
                }
                _ => self.toast(t!("As playlists automáticas não podem ser renomeadas")),
            },
            EditarTags => {
                let album = match self.screen {
                    Screen::Biblioteca => self.lib_focus == Focus::Left,
                    Screen::Busca => matches!(self.search_rows.get(self.search_sel), Some(SearchRow::Album(..))),
                    _ => false,
                };
                let sel = self.selection();
                if album && self.screen == Screen::Biblioteca {
                    // só faz sentido editar "o álbum" quando o item é um álbum
                    if !matches!(self.lib_rows.get(self.lib_sel).map(|r| &r.key), Some(NodeKey::Album(_))) {
                        self.toast(t!("Escolha um álbum (ou uma música) para editar"));
                        return;
                    }
                }
                self.tag_editor(sel, album);
            }
            _ => match self.screen {
                Screen::Biblioteca => self.lib_action(a),
                Screen::Fila => self.queue_action(a),
                Screen::Busca => self.search_action(a),
                Screen::Playlists => self.pl_action(a),
                Screen::Equalizador => self.eq_action(a),
                Screen::Estatisticas if a == Remover => {
                    self.modal = Some(Modal::Confirm {
                        title: t!("Apagar histórico").into(),
                        text: vec![t!("Apagar todas as estatísticas e o histórico?").into(), t!("As favoritas e as playlists continuam.").into()],
                        yes: t!("Apagar").into(),
                        action: Confirmed::ClearStats,
                        sel: 1,
                    });
                }
                Screen::Config => self.set_action(a),
                Screen::Ajuda => match a {
                    Cima => self.help_scroll = self.help_scroll.saturating_sub(1),
                    Baixo => self.help_scroll += 1,
                    Inicio => self.help_scroll = 0,
                    _ => {}
                },
                Screen::Tocando => self.now_action(a),
                Screen::Estatisticas => {}
            },
        }
    }

    /// Tocando agora: com a letra aberta, ↑↓ andam nas linhas e Enter pula para o trecho.
    fn now_action(&mut self, a: Action) {
        use Action::*;
        if self.painel_aberto() {
            return self.painel_action(a);
        }
        if !self.letra_aberta() {
            if a == Tocar {
                self.toggle_play();
            }
            return;
        }
        let atual = self.letra_linha();
        let Some(l) = self.letra.as_mut() else { return };
        let track = self.now.as_ref().map(|t| t.path.clone()).unwrap_or_default();
        let Some((letra, origem)) = &l.letra else {
            if a == Tocar && !l.carregando {
                self.act(EscolherLetra);
            }
            return;
        };
        let n = letra.linhas.len();
        let mut i = atual.unwrap_or(0);
        match a {
            Cima => move_sel(&mut i, n, -1),
            Baixo => move_sel(&mut i, n, if atual.is_some() { 1 } else { 0 }),
            Inicio => i = 0,
            Fim => i = n - 1,
            Tocar => {
                let t = letra.linhas[i.min(n - 1)].0;
                match t {
                    Some(t) => {
                        l.sel = None;
                        self.seek_to(t);
                    }
                    None => self.toggle_play(),
                }
                return;
            }
            Remover => {
                if *origem == crate::lyrics::Origem::App {
                    self.modal = Some(Modal::Confirm {
                        title: t!("Remover a letra").into(),
                        text: vec![t!("Remover a letra escolhida no app para esta música? O arquivo de onde ela veio não é apagado.").into()],
                        yes: t!("Remover").into(),
                        action: Confirmed::RemoveLyrics(track),
                        sel: 0,
                    });
                } else {
                    self.toast(t!("Esta letra vem do arquivo da música, não do app"));
                }
                return;
            }
            _ => return,
        }
        l.sel = Some((i, std::time::Instant::now()));
    }

    /// Painel Fila / Playlists do layout Centralizado.
    fn painel_action(&mut self, a: Action) {
        use Action::*;
        let pls = self.painel_playlists();
        match (self.painel_aba, a) {
            (_, AbaSeguinte | AbaAnterior) => self.painel_aba = if self.painel_aba == Aba::Fila { Aba::Playlists } else { Aba::Fila },
            // sem fila não há item: Enter toca/pausa como nos outros layouts
            (Aba::Fila, Tocar) if self.queue.items.is_empty() => self.toggle_play(),
            // → não toca: aqui as setas para os lados não fazem nada
            (Aba::Fila, Abrir) => {}
            (Aba::Fila, _) => self.queue_action(a),
            (Aba::Playlists, Cima) => move_sel(&mut self.painel_sel, pls.len(), -1),
            (Aba::Playlists, Baixo) => move_sel(&mut self.painel_sel, pls.len(), 1),
            (Aba::Playlists, Inicio) => self.painel_sel = 0,
            (Aba::Playlists, Fim) => self.painel_sel = pls.len() - 1,
            (Aba::Playlists, Tocar) => self.play_playlist(pls[self.painel_sel.min(pls.len() - 1)], 0),
            _ => {}
        }
    }

    fn lib_action(&mut self, a: Action) {
        use Action::*;
        self.ensure_lib_rows();
        match (self.lib_focus, a) {
            (_, AbaSeguinte) => self.set_lib_tab(self.lib_tab + 1),
            (_, AbaAnterior) => self.set_lib_tab(self.lib_tab + 3),
            (Focus::Left, Cima) | (Focus::Left, Baixo) | (Focus::Left, Inicio) | (Focus::Left, Fim) => {
                let len = self.lib_rows.len();
                match a {
                    Cima => move_sel(&mut self.lib_sel, len, -1),
                    Baixo => move_sel(&mut self.lib_sel, len, 1),
                    Inicio => self.lib_sel = 0,
                    _ => self.lib_sel = len.saturating_sub(1),
                }
                self.open_lib_row();
            }
            (Focus::Left, Abrir) => {
                if let Some(r) = self.lib_rows.get(self.lib_sel) {
                    if r.has_children && !r.expanded {
                        self.lib_expanded.insert(r.key.id());
                        self.dirty_lib = true;
                    } else {
                        self.open_lib_row();
                        self.lib_focus = Focus::Right;
                    }
                }
            }
            (Focus::Left, Fechar) => {
                if let Some(r) = self.lib_rows.get(self.lib_sel).cloned() {
                    if r.expanded {
                        self.lib_expanded.remove(&r.key.id());
                        self.dirty_lib = true;
                    } else if r.depth > 0 {
                        // volta para o pai
                        if let Some(p) = (0..self.lib_sel).rev().find(|&i| self.lib_rows[i].depth < r.depth) {
                            self.lib_sel = p;
                            self.open_lib_row();
                        }
                    }
                }
            }
            (Focus::Left, Tocar) => {
                self.open_lib_row();
                let l = self.lib_list.clone();
                self.play_indices(&l, 0);
            }
            (Focus::Right, Cima) => move_sel(&mut self.list_sel, self.lib_list.len(), -1),
            (Focus::Right, Baixo) => move_sel(&mut self.list_sel, self.lib_list.len(), 1),
            (Focus::Right, Inicio) => self.list_sel = 0,
            (Focus::Right, Fim) => self.list_sel = self.lib_list.len().saturating_sub(1),
            (Focus::Right, Fechar) => self.lib_focus = Focus::Left,
            (Focus::Right, Tocar) | (Focus::Right, Abrir) => {
                let l = self.lib_list.clone();
                self.play_indices(&l, self.list_sel);
            }
            _ => {}
        }
    }

    fn queue_action(&mut self, a: Action) {
        use Action::*;
        let len = self.queue.items.len();
        match a {
            Cima | Baixo => {
                let vis = self.queue_visible();
                move_visible(&mut self.q_sel, &vis, if a == Cima { -1 } else { 1 });
            }
            Inicio => self.q_sel = self.queue_visible().first().copied().unwrap_or(0),
            Fim => self.q_sel = self.queue_visible().last().copied().unwrap_or(0),
            SubirItem | DescerItem if self.so_favoritas => self.toast(t!("Mostre todas as músicas para mudar a ordem")),
            Tocar | Abrir => {
                if self.q_sel < len {
                    self.queue.pos = Some(self.q_sel);
                    self.load_current(true);
                }
            }
            SubirItem | DescerItem => {
                let to = if a == SubirItem { self.q_sel.checked_sub(1) } else { Some(self.q_sel + 1).filter(|&x| x < len) };
                if let Some(to) = to {
                    self.move_queue(self.q_sel, to);
                }
            }
            Remover => self.remove_from_queue(self.q_sel),
            _ => {}
        }
    }

    pub fn move_queue(&mut self, from: usize, to: usize) {
        if from == to || from >= self.queue.items.len() || to >= self.queue.items.len() {
            return;
        }
        let id = self.queue.items.remove(from);
        self.queue.items.insert(to, id);
        if let Some(p) = self.queue.pos {
            self.queue.pos = Some(if p == from {
                to
            } else if from < p && to >= p {
                p - 1
            } else if from > p && to <= p {
                p + 1
            } else {
                p
            });
        }
        self.q_sel = to;
        self.send_next();
    }

    fn search_action(&mut self, a: Action) {
        use Action::*;
        let len = self.search_rows.len();
        let skip = |s: &App, i: usize| matches!(s.search_rows.get(i), Some(SearchRow::Header(_)));
        match a {
            Cima => {
                if self.search_sel == 0 || (1..=self.search_sel).all(|i| skip(self, self.search_sel - i)) {
                    self.search_edit = true;
                } else {
                    move_sel(&mut self.search_sel, len, -1);
                    if skip(self, self.search_sel) {
                        move_sel(&mut self.search_sel, len, -1);
                    }
                }
            }
            Baixo => {
                move_sel(&mut self.search_sel, len, 1);
                if skip(self, self.search_sel) {
                    move_sel(&mut self.search_sel, len, 1);
                }
            }
            Inicio => self.search_edit = true,
            Fim => self.search_sel = len.saturating_sub(1),
            Tocar | Abrir => match self.search_rows.get(self.search_sel).cloned() {
                Some(SearchRow::Song(_)) => {
                    let songs: Vec<usize> = self.search_rows.iter().filter_map(|r| if let SearchRow::Song(i) = r { Some(*i) } else { None }).collect();
                    let start = self.search_rows[..self.search_sel].iter().filter(|r| matches!(r, SearchRow::Song(_))).count();
                    self.play_indices(&songs, start);
                }
                Some(SearchRow::Album(k, ..)) | Some(SearchRow::Artist(k, ..)) => self.reveal(k),
                // sem resultados: Enter vai para o campo de busca
                None => self.search_edit = true,
                _ => {}
            },
            _ => {}
        }
    }

    fn pl_action(&mut self, a: Action) {
        use Action::*;
        let n = self.pl_count();
        let user = self.pl_sel.checked_sub(AUTO_PLAYLISTS.len());
        match (self.pl_focus, a) {
            (Focus::Left, Cima) => {
                move_sel(&mut self.pl_sel, n, -1);
                self.pl_item_sel = 0;
            }
            (Focus::Left, Baixo) => {
                move_sel(&mut self.pl_sel, n, 1);
                self.pl_item_sel = 0;
            }
            (Focus::Left, Inicio) => self.pl_sel = 0,
            (Focus::Left, Fim) => self.pl_sel = n.saturating_sub(1),
            (Focus::Left, Abrir) => self.pl_focus = Focus::Right,
            (Focus::Left, Tocar) => {
                self.play_playlist(self.pl_sel, 0);
            }
            (Focus::Left, SubirItem) | (Focus::Left, DescerItem) => {
                if let Some(u) = user {
                    let to = if a == SubirItem { u.checked_sub(1) } else { Some(u + 1).filter(|&x| x < self.store.playlists.len()) };
                    if let Some(to) = to {
                        self.store.playlists.swap(u, to);
                        self.pl_sel = to + AUTO_PLAYLISTS.len();
                        self.save_playlists();
                    }
                }
            }
            (Focus::Left, Remover) => {
                if let Some(u) = user {
                    let name = self.store.playlists[u].name.clone();
                    self.modal = Some(Modal::Confirm {
                        title: t!("Excluir playlist").into(),
                        text: vec![tf!("Excluir a playlist “{}”? As músicas continuam na biblioteca.", name)],
                        yes: t!("Excluir").into(),
                        action: Confirmed::DeletePlaylist(u),
                        sel: 0,
                    });
                } else {
                    self.toast(t!("As playlists automáticas não podem ser excluídas"));
                }
            }
            (Focus::Right, Fechar) => self.pl_focus = Focus::Left,
            (Focus::Right, Cima) | (Focus::Right, Baixo) => {
                let vis = self.pl_visible(&self.pl_tracks(self.pl_sel));
                move_visible(&mut self.pl_item_sel, &vis, if a == Cima { -1 } else { 1 });
            }
            (Focus::Right, Inicio) => self.pl_item_sel = self.pl_visible(&self.pl_tracks(self.pl_sel)).first().copied().unwrap_or(0),
            (Focus::Right, Fim) => self.pl_item_sel = self.pl_visible(&self.pl_tracks(self.pl_sel)).last().copied().unwrap_or(0),
            (Focus::Right, SubirItem) | (Focus::Right, DescerItem) if self.so_favoritas => self.toast(t!("Mostre todas as músicas para mudar a ordem")),
            (Focus::Right, Tocar) | (Focus::Right, Abrir) => {
                let t = self.pl_tracks(self.pl_sel);
                let start = t[..self.pl_item_sel.min(t.len())].iter().filter(|x| x.0.is_some()).count();
                self.play_playlist(self.pl_sel, start);
            }
            (Focus::Right, SubirItem) | (Focus::Right, DescerItem) => {
                if let Some(u) = user {
                    let len = self.store.playlists[u].items.len();
                    let i = self.pl_item_sel;
                    let to = if a == SubirItem { i.checked_sub(1) } else { Some(i + 1).filter(|&x| x < len) };
                    if let Some(to) = to {
                        self.store.playlists[u].items.swap(i, to);
                        self.pl_item_sel = to;
                        self.save_playlists();
                    }
                }
            }
            (Focus::Right, Remover) => {
                if let Some(u) = user {
                    if self.pl_item_sel < self.store.playlists[u].items.len() {
                        let item = self.store.playlists[u].items.remove(self.pl_item_sel);
                        self.toast(tf!("“{}” saiu da playlist · {} desfaz", item.title, self.keys.label(Desfazer)));
                        self.undo.push(Desfeito::PlaylistItem { playlist: self.store.playlists[u].id.clone(), i: self.pl_item_sel, item });
                        move_sel(&mut self.pl_item_sel, self.store.playlists[u].items.len(), 0);
                        self.save_playlists();
                    }
                } else if self.pl_sel == 0 {
                    if let Some(i) = self.pl_tracks(0).get(self.pl_item_sel).and_then(|x| x.0) {
                        let t = self.tracks[i].clone();
                        self.toggle_fav(&t);
                    }
                }
            }
            _ => {}
        }
    }

    fn eq_action(&mut self, a: Action) {
        use Action::*;
        match a {
            Fechar => move_sel(&mut self.eq_sel, 11, -1),
            Abrir => move_sel(&mut self.eq_sel, 11, 1),
            Cima | Baixo => {
                let d = if a == Cima { 1.0 } else { -1.0 };
                self.eq_adjust(self.eq_sel, d);
            }
            Inicio => self.eq_sel = 0,
            Fim => self.eq_sel = 10,
            Tocar => self.eq_toggle(),
            Remover => self.eq_set(self.eq_sel, 0.0),
            AbaSeguinte => self.eq_cycle(1),
            AbaAnterior => self.eq_cycle(-1),
            _ => {}
        }
    }

    fn delete_preset(&mut self) {
        let n = self.cfg.eq.predefinicao.clone();
        if self.cfg.eq_salvas.contains_key(&n) {
            self.modal = Some(Modal::Confirm { title: t!("Excluir predefinição").into(), text: vec![tf!("Excluir “{}”?", n)], yes: t!("Excluir").into(), action: Confirmed::DeleteEqPreset(n), sel: 0 });
        } else {
            self.toast(t!("Só as predefinições salvas por você podem ser excluídas"));
        }
    }
    fn preset_prompt(&self) -> Modal {
        Modal::Prompt { title: t!("Salvar predefinição").into(), hint: t!("Nome da predefinição").into(), value: String::new(), purpose: Purpose::EqSaveAs }
    }

    pub fn eq_toggle(&mut self) {
        self.cfg.eq.ligado = !self.cfg.eq.ligado;
        self.toast(if self.cfg.eq.ligado { t!("Equalizador ligado") } else { t!("Equalizador desligado") });
        self.apply_eq();
    }

    pub fn eq_set(&mut self, band: usize, v: f32) {
        let v = v.round().clamp(-12.0, 12.0);
        if band == 0 {
            self.cfg.eq.pre = v;
        } else {
            self.cfg.eq.ganhos[band - 1] = v;
            self.cfg.eq.predefinicao = n!("Personalizado").into();
        }
        self.cfg.eq.ligado = true;
        self.apply_eq();
    }
    fn eq_adjust(&mut self, band: usize, d: f32) {
        let cur = if band == 0 { self.cfg.eq.pre } else { self.cfg.eq.ganhos[band - 1] };
        self.eq_set(band, cur + d);
    }
    pub fn apply_eq(&mut self) {
        let e = &self.cfg.eq;
        self.player.send(Cmd::Eq { on: e.ligado, gains: e.ganhos, pre: e.pre });
        self.save_cfg();
    }
    pub fn presets(&self) -> Vec<(String, [f32; 10], bool)> {
        let mut v: Vec<(String, [f32; 10], bool)> = PRESETS.iter().map(|(n, g)| (n.to_string(), *g, false)).collect();
        v.extend(self.cfg.eq_salvas.iter().map(|(n, g)| (n.clone(), *g, true)));
        v
    }
    pub fn eq_cycle(&mut self, d: isize) {
        let p = self.presets();
        let cur = p.iter().position(|x| x.0 == self.cfg.eq.predefinicao).map(|x| x as isize).unwrap_or(-1);
        let n = ((cur + d).rem_euclid(p.len() as isize)) as usize;
        self.cfg.eq.predefinicao = p[n].0.clone();
        self.cfg.eq.ganhos = p[n].1;
        self.cfg.eq.ligado = true;
        self.apply_eq();
    }

    // ---------- Configurações ----------
    pub fn set_rows(&self) -> usize {
        match self.set_section {
            0 => self.sources.len().max(self.cfg.fontes.len()) + 3,
            1 => 7,
            2 => 7,
            3 => 13,
            4 => 3,
            5 => 8,
            6 => self.devices.len() + 1,
            7 => keys::linhas().len(),
            _ => 2,
        }
    }

    /// Fontes na ordem mostrada em F9 (as salvas + pendrives detectados).
    pub fn source_rows(&self) -> Vec<(String, String, bool)> {
        let mut v: Vec<(String, String, bool)> = self.cfg.fontes.iter().map(|s| (s.id().to_string(), s.nome().to_string(), true)).collect();
        for s in &self.sources {
            if !v.iter().any(|x| x.0 == s.id) {
                v.push((s.id.clone(), s.name.clone(), false));
            }
        }
        v
    }

    fn set_action(&mut self, a: Action) {
        use Action::*;
        if self.set_focus == Focus::Left {
            match a {
                Cima => move_sel(&mut self.set_section, SETTINGS.len(), -1),
                Baixo => move_sel(&mut self.set_section, SETTINGS.len(), 1),
                AbaSeguinte => self.set_section = (self.set_section + 1) % SETTINGS.len(),
                AbaAnterior => self.set_section = (self.set_section + SETTINGS.len() - 1) % SETTINGS.len(),
                Inicio => self.set_section = 0,
                Fim => self.set_section = SETTINGS.len() - 1,
                Abrir | Tocar => {
                    self.set_focus = Focus::Right;
                    self.set_sel = 0;
                    if self.set_section == 6 {
                        self.player.send(Cmd::ListDevices);
                    }
                }
                _ => {}
            }
            self.set_scroll = 0;
            return;
        }
        let n = self.set_rows();
        // em Teclas, os títulos dos grupos não são selecionáveis
        let titulo = |i: usize| self.set_section == 7 && matches!(keys::linhas().get(i), Some(Linha::Titulo(_)));
        match a {
            Cima | Baixo => {
                let d = if a == Cima { -1 } else { 1 };
                let mut i = self.set_sel;
                move_sel(&mut i, n, d);
                if titulo(i) {
                    move_sel(&mut i, n, d);
                }
                self.set_sel = i;
            }
            AbaSeguinte | AbaAnterior => {
                let k = SETTINGS.len();
                self.set_section = (self.set_section + if a == AbaSeguinte { 1 } else { k - 1 }) % k;
                self.set_sel = 0;
                self.set_scroll = 0;
            }
            Inicio => self.set_sel = 0,
            Fim => self.set_sel = n.saturating_sub(1),
            Fechar if !matches!(self.set_section, 3 | 5) => self.set_focus = Focus::Left,
            Fechar => self.set_change(-1),
            Abrir => self.set_change(1),
            Tocar => self.set_change(0),
            Remover => {
                if self.set_section == 0 {
                    let rows = self.source_rows();
                    if let Some((id, name, saved)) = rows.get(self.set_sel) {
                        if *saved {
                            self.modal = Some(Modal::Confirm {
                                title: t!("Remover fonte").into(),
                                text: vec![tf!("Tirar “{}” da biblioteca? Os arquivos não são apagados.", name)],
                                yes: t!("Remover").into(),
                                action: Confirmed::RemoveSource(id.clone()),
                                sel: 0,
                            });
                        } else {
                            self.toast(t!("Pendrives e HDs externos saem sozinhos ao desconectar"));
                        }
                    }
                } else if self.set_section == 7 {
                    if let Some(Linha::Funcao(act)) = keys::linhas().get(self.set_sel).copied() {
                        self.keys.reset(act);
                        self.save_cfg();
                        self.toast(tf!("{}: tecla padrão", act.nome()));
                    }
                }
            }
            _ => {}
        }
    }

    /// Muda o item selecionado em F9 (d: −1 esquerda, +1 direita, 0 Enter).
    pub fn set_change(&mut self, d: i32) {
        let i = self.set_sel;
        match self.set_section {
            0 => {
                let rows = self.source_rows();
                if i < rows.len() {
                    let (id, name, saved) = rows[i].clone();
                    if d == 0 && saved {
                        self.modal = Some(Modal::Prompt { title: t!("Renomear fonte").into(), hint: t!("Novo nome").into(), value: name, purpose: Purpose::RenameSource(id) });
                    }
                } else {
                    match i - rows.len() {
                        0 => {
                            let start = util::tilde(&util::home());
                            self.modal = Some(Modal::Prompt { title: t!("Adicionar pasta ou HD").into(), hint: t!("Caminho da pasta (Tab completa)").into(), value: format!("{start}/"), purpose: Purpose::AddFolder });
                        }
                        1 => self.network_form(),
                        _ if self.scanning => self.cancel_scan(),
                        _ => {
                            self.rescan();
                            self.toast(t!("Atualizando a biblioteca…"));
                        }
                    }
                }
            }
            1 => {
                match i {
                    0 => {
                        let modes = [CorModo::Sidera, CorModo::Propria, CorModo::Capa];
                        let cur = modes.iter().position(|m| *m == self.cfg.cor).unwrap_or(0) as i32;
                        let step = if d == 0 { 1 } else { d };
                        self.cfg.cor = modes[(cur + step).rem_euclid(3) as usize];
                    }
                    1 => {
                        self.modal = Some(Modal::Prompt { title: t!("Cor própria").into(), hint: t!("Cor em hexadecimal, como #5B8CFF").into(), value: self.cfg.cor_propria.clone(), purpose: Purpose::CustomColor });
                        return;
                    }
                    2 => {
                        self.cfg.cor = if self.cfg.cor == CorModo::Capa { CorModo::Sidera } else { CorModo::Capa };
                    }
                    3 => self.cfg.layout_padrao = self.cfg.layout_padrao.passo(if d == 0 { 1 } else { d as isize }),
                    4 => self.cfg.layout_lembrar = !self.cfg.layout_lembrar,
                    5 => self.cfg.painel_fila = !self.cfg.painel_fila,
                    _ => {
                        let v = crate::lingua::opcoes();
                        let cur = v.iter().position(|x| x.0 == self.cfg.idioma).unwrap_or(0) as i32;
                        self.cfg.idioma = v[(cur + if d == 0 { 1 } else { d }).rem_euclid(v.len() as i32) as usize].0.clone();
                        crate::lingua::usar(&self.cfg.idioma);
                        // os nomes montados uma vez só ("Sem álbum", resultados da busca) entram na língua nova
                        self.lib_trees = [None, None, None, None];
                        self.dirty_lib = true;
                        if !self.search.is_empty() {
                            self.run_search();
                        }
                    }
                }
                self.update_palette();
                self.save_cfg();
            }
            2 => {
                match i {
                    0 => self.cfg.visualizador = Visual::Barras,
                    1 => self.cfg.visualizador = Visual::Ondas,
                    2 => self.cfg.capa = crate::config::Capa::Automatica,
                    3 => self.cfg.capa = crate::config::Capa::MeioBlocos,
                    4 => self.cfg.capa = crate::config::Capa::Desligada,
                    5 => self.cfg.visualizador_ligado = !self.cfg.visualizador_ligado,
                    _ => self.cfg.letra = !self.cfg.letra,
                }
                self.save_cfg();
            }
            3 => {
                self.cfg.crossfade = if d == 0 { i as u8 } else { (self.cfg.crossfade as i32 + d).clamp(0, 12) as u8 };
                self.set_sel = self.cfg.crossfade as usize;
                self.player.send(Cmd::Crossfade(self.cfg.crossfade));
                self.save_cfg();
            }
            4 => {
                self.cfg.replaygain = [Rg::Desligado, Rg::Musica, Rg::Album][i.min(2)];
                self.save_cfg();
                self.apply_audio_settings();
            }
            5 => {
                const V: [f32; 8] = [0.5, 0.75, 0.9, 1.0, 1.1, 1.25, 1.5, 2.0];
                let v = if d == 0 {
                    V[i.min(7)]
                } else {
                    ((self.cfg.velocidade * 20.0).round() / 20.0 + d as f32 * 0.05).clamp(0.5, 2.0)
                };
                self.cfg.velocidade = v;
                self.player.send(Cmd::Speed(v));
                self.save_cfg();
            }
            6 => {
                let name = if i == 0 { String::new() } else { self.devices.get(i - 1).cloned().unwrap_or_default() };
                self.cfg.saida = name.clone();
                self.player.send(Cmd::Device(name));
                self.save_cfg();
            }
            7 => match keys::linhas().get(i) {
                Some(Linha::Restaurar) => {
                    self.keys.reset_all();
                    self.save_cfg();
                    self.toast(t!("Todas as teclas voltaram ao padrão"));
                }
                Some(Linha::Funcao(a)) if d == 0 => self.modal = Some(Modal::KeyCapture(*a)),
                _ => {}
            },
            _ => {
                if i == 0 {
                    let deps = self.report.installable();
                    if deps.is_empty() {
                        self.toast(t!("Nada para instalar: o terminal está completo"));
                    } else {
                        self.request_install(deps);
                    }
                } else {
                    self.gate = Some(Gate::Compat);
                }
            }
        }
    }

    /// Teclas antigas que continuam valendo como extra (todas têm outra na parte de baixo).
    fn local_key(&mut self, k: &KeyEvent) -> bool {
        let KeyCode::Char(c) = k.code else { return false };
        if k.modifiers.intersects(KeyModifiers::CONTROL | KeyModifiers::ALT) {
            return false;
        }
        match (self.screen, c) {
            (Screen::Playlists, 'r') => self.act(Action::EditarTags),
            (Screen::Playlists, 'o') => self.act(Action::ImportarPlaylist),
            (Screen::Equalizador, 'o') => self.eq_toggle(),
            (Screen::Equalizador, '[') => self.eq_cycle(-1),
            (Screen::Equalizador, ']') => self.eq_cycle(1),
            (Screen::Equalizador, '0') => self.eq_set(self.eq_sel, 0.0),
            _ => return false,
        }
        true
    }

    // ---------- paleta de comandos ----------
    /// Funções (pelo nome em português) e, com texto, músicas, álbuns e artistas.
    pub fn palette_rows(&self, query: &str) -> Vec<PaletteRow> {
        let q = util::norm(query);
        let mut rows: Vec<PaletteRow> = palette_actions(&q).into_iter().map(PaletteRow::Funcao).collect();
        rows.extend(palette_layouts(&q).into_iter().map(PaletteRow::Layout));
        if q.len() < 2 {
            return rows;
        }
        let hit = |s: &str| {
            let n = util::norm(s);
            q.split(' ').all(|w| n.contains(w))
        };
        let mut albums = vec![];
        let mut artists = vec![];
        let mut seen = std::collections::HashSet::new();
        for t in &self.tracks {
            let k = NodeKey::Artist(util::norm(&t.info.album_artist));
            if artists.len() < 5 && hit(&t.info.album_artist) && seen.insert(k.id()) {
                artists.push(PaletteRow::Artista(k, t.info.album_artist.clone()));
            }
            let k = NodeKey::Album(t.album_key());
            if albums.len() < 8 && hit(&format!("{} {}", t.info.album, t.info.album_artist)) && seen.insert(k.id()) {
                albums.push(PaletteRow::Album(k, t.info.album.clone(), t.info.album_artist.clone()));
            }
        }
        let songs = (0..self.tracks.len()).filter(|&i| {
            let t = &self.tracks[i].info;
            hit(&format!("{} {} {}", t.title, t.artist, t.album))
        });
        rows.extend(songs.take(30).map(PaletteRow::Musica));
        rows.extend(albums);
        rows.extend(artists);
        rows
    }
    fn palette_run(&mut self, row: PaletteRow) {
        match row {
            PaletteRow::Funcao(a) => {
                if (self.mini || self.mini_auto) && precisa_da_lista(a) {
                    self.toast(tf!("“{}” precisa de uma lista na tela · {} sai do modo compacto", a.nome(), self.keys.label(Action::MiniPlayer)));
                } else {
                    self.act(a);
                }
            }
            PaletteRow::Layout(l) => {
                self.act(Action::TocandoAgora);
                if !self.mini_auto {
                    self.set_layout(l);
                }
            }
            PaletteRow::Musica(i) if i < self.tracks.len() => self.play_indices(&[i], 0),
            PaletteRow::Album(k, ..) | PaletteRow::Artista(k, _) => {
                let v = crate::libview::tracks_of(&k, &self.tracks);
                self.play_indices(&v, 0);
            }
            _ => {}
        }
    }

    // ---------- janelas (modais) ----------
    fn key_modal(&mut self, k: KeyEvent) {
        let Some(m) = self.modal.take() else { return };
        let keep = |s: &mut App, m: Modal| s.modal = Some(m);
        match m {
            Modal::Message { .. } => {
                if !cancels(&k) && !matches!(k.code, KeyCode::Enter | KeyCode::Char(' ') | KeyCode::Char('q')) {
                    keep(self, m);
                }
            }
            Modal::Confirm { title, text, yes, action, mut sel } => match k.code {
                _ if cancels(&k) => {}
                KeyCode::Right | KeyCode::Up | KeyCode::Down | KeyCode::Tab | KeyCode::Char('l' | 'j' | 'k') => {
                    sel = 1 - sel;
                    keep(self, Modal::Confirm { title, text, yes, action, sel });
                }
                KeyCode::Enter => {
                    if sel == 0 {
                        self.confirmed(action);
                    }
                }
                KeyCode::Char('s') | KeyCode::Char('S') | KeyCode::Char('y') => self.confirmed(action),
                KeyCode::Char('n') | KeyCode::Char('N') => {}
                _ => keep(self, Modal::Confirm { title, text, yes, action, sel }),
            },
            Modal::Prompt { title, hint, mut value, purpose } => match k.code {
                KeyCode::Esc | KeyCode::Left => {
                    if matches!(purpose, Purpose::LibFilter) {
                        self.lib_filter.clear();
                        self.dirty_lib = true;
                    }
                }
                KeyCode::Enter => self.prompt_done(purpose, value),
                KeyCode::Tab | KeyCode::Right => {
                    if matches!(purpose, Purpose::AddFolder | Purpose::ImportM3u | Purpose::ExportM3u(_) | Purpose::ChooseLyrics(_)) {
                        complete_dir(&mut value);
                    }
                    keep(self, Modal::Prompt { title, hint, value, purpose });
                }
                _ => {
                    edit_text(&mut value, &k);
                    if matches!(purpose, Purpose::LibFilter) {
                        self.lib_filter = value.clone();
                        self.dirty_lib = true;
                        self.lib_sel = 0;
                    }
                    keep(self, Modal::Prompt { title, hint, value, purpose });
                }
            },
            Modal::Form { title, mut fields, mut sel, purpose, note } => {
                // depois dos campos vem o botão Cancelar (← num campo de texto vai para ele)
                let cancel = fields.len();
                let n = cancel + 1;
                match k.code {
                    KeyCode::Esc => return,
                    KeyCode::Enter | KeyCode::Left if sel == cancel => return,
                    KeyCode::Left if matches!(fields[sel].kind, FieldKind::Text | FieldKind::Password) => sel = cancel,
                    KeyCode::Up | KeyCode::BackTab => sel = (sel + n - 1) % n,
                    KeyCode::Down | KeyCode::Tab => sel = (sel + 1) % n,
                    KeyCode::Enter if k.modifiers.contains(KeyModifiers::CONTROL) || sel + 1 == cancel => {
                        return self.form_done(purpose, fields);
                    }
                    KeyCode::Enter => sel = (sel + 1) % n,
                    KeyCode::Char('s') if k.modifiers.contains(KeyModifiers::CONTROL) => return self.form_done(purpose, fields),
                    _ if sel == cancel => {}
                    _ => {
                        let f = &mut fields[sel];
                        match &f.kind {
                            FieldKind::Toggle => {
                                if matches!(k.code, KeyCode::Char(' ') | KeyCode::Left | KeyCode::Right) {
                                    f.value = if f.value == "sim" { "não".into() } else { "sim".into() };
                                }
                            }
                            FieldKind::Choice(opts) => {
                                if matches!(k.code, KeyCode::Char(' ') | KeyCode::Left | KeyCode::Right) {
                                    let i = opts.iter().position(|o| *o == f.value).unwrap_or(0);
                                    f.value = opts[(i + 1) % opts.len()].to_string();
                                }
                            }
                            _ => {
                                edit_text(&mut f.value, &k);
                            }
                        }
                    }
                }
                keep(self, Modal::Form { title, fields, sel, purpose, note });
            }
            Modal::PickPlaylist { items, mut sel } => {
                let n = self.store.playlists.len() + 1;
                match k.code {
                    _ if cancels(&k) => return,
                    KeyCode::Up | KeyCode::Char('k') => sel = (sel + n - 1) % n,
                    KeyCode::Down | KeyCode::Char('j') => sel = (sel + 1) % n,
                    KeyCode::Enter => {
                        if sel == 0 {
                            self.modal = Some(Modal::Prompt { title: t!("Nova playlist").into(), hint: t!("Nome da playlist").into(), value: String::new(), purpose: Purpose::NewPlaylist(items) });
                        } else {
                            self.add_to_playlist(sel - 1, items);
                        }
                        return;
                    }
                    _ => {}
                }
                keep(self, Modal::PickPlaylist { items, sel });
            }
            Modal::FirstRun { mut cands, mut sel } => {
                let n = cands.len() + 3;
                match k.code {
                    KeyCode::Up | KeyCode::Char('k') => sel = (sel + n - 1) % n,
                    KeyCode::Down | KeyCode::Char('j') | KeyCode::Tab => sel = (sel + 1) % n,
                    KeyCode::Char(' ') if sel < cands.len() => cands[sel].1 = !cands[sel].1,
                    KeyCode::Char('o') => {
                        self.first_run_done(cands);
                        let start = util::tilde(&util::home());
                        self.modal = Some(Modal::Prompt { title: t!("Escolher outra pasta").into(), hint: t!("Caminho da pasta (Tab completa)").into(), value: format!("{start}/"), purpose: Purpose::AddFolder });
                        return;
                    }
                    KeyCode::Char('p') => {
                        self.first_run_done(vec![]);
                        return;
                    }
                    _ if cancels(&k) || (k.code == KeyCode::Enter && sel == cands.len() + 2) => {
                        self.first_run_done(vec![]);
                        return;
                    }
                    KeyCode::Enter => {
                        if sel <= cands.len() {
                            self.first_run_done(cands);
                            return;
                        } else {
                            self.first_run_done(cands);
                            let start = util::tilde(&util::home());
                            self.modal = Some(Modal::Prompt { title: t!("Escolher outra pasta").into(), hint: t!("Caminho da pasta (Tab completa)").into(), value: format!("{start}/"), purpose: Purpose::AddFolder });
                            return;
                        }
                    }
                    _ => {}
                }
                keep(self, Modal::FirstRun { cands, sel });
            }
            Modal::KeyCapture(a) => {
                if k.code == KeyCode::Esc {
                    return;
                }
                match keys::key_name(&k) {
                    Some(key) => {
                        let conflict = self.keys.conflict(a, &key);
                        keep(self, Modal::KeyConfirm { action: a, key, conflict, sel: 0 });
                    }
                    None => keep(self, m),
                }
            }
            Modal::KeyConfirm { action, key, conflict, mut sel } => {
                let n = if conflict.is_some() { 3 } else { 2 };
                match k.code {
                    _ if cancels(&k) => return,
                    KeyCode::Up | KeyCode::Char('k') => sel = (sel + n - 1) % n,
                    KeyCode::Down | KeyCode::Right | KeyCode::Tab | KeyCode::Char('j' | 'l') => sel = (sel + 1) % n,
                    KeyCode::Enter => return self.key_confirmed(action, &key, conflict, sel),
                    _ => {}
                }
                keep(self, Modal::KeyConfirm { action, key, conflict, sel });
            }
            Modal::Timer { mut sel } => {
                let n = sleep::OPCOES.len();
                match k.code {
                    _ if cancels(&k) => return,
                    KeyCode::Up | KeyCode::Char('k') => sel = (sel + n - 1) % n,
                    KeyCode::Down | KeyCode::Tab | KeyCode::Char('j') => sel = (sel + 1) % n,
                    KeyCode::Enter => return self.set_timer(sel),
                    _ => {}
                }
                keep(self, Modal::Timer { sel });
            }
            Modal::Palette { mut query, mut rows, mut sel, scroll } => {
                let again = keys::key_name(&k).and_then(|n| self.keys.action(&n)) == Some(Action::Paleta);
                match k.code {
                    KeyCode::Esc | KeyCode::Left => return,
                    _ if again => return,
                    KeyCode::Up => move_sel(&mut sel, rows.len(), -1),
                    KeyCode::Down | KeyCode::Tab => move_sel(&mut sel, rows.len(), 1),
                    KeyCode::Enter => {
                        if let Some(r) = rows.get(sel).cloned() {
                            self.palette_run(r);
                            return;
                        }
                    }
                    _ => {
                        if edit_text(&mut query, &k) {
                            rows = self.palette_rows(&query);
                            sel = 0;
                        }
                    }
                }
                keep(self, Modal::Palette { query, rows, sel, scroll });
            }
        }
    }

    /// Resposta da confirmação de tecla: 0 troca (ou troca as duas de lugar), 1 usa só aqui.
    fn key_confirmed(&mut self, a: Action, key: &str, conflict: Option<Action>, sel: usize) {
        match (conflict, sel) {
            (Some(b), 0) => {
                self.keys.swap(a, key);
                self.toast(format!("{}: {} · {}: {}", a.nome(), self.keys.label(a), b.nome(), self.keys.label(b)));
            }
            (None, 0) | (Some(_), 1) => {
                self.keys.assign(a, key);
                self.toast(format!("{}: {}", a.nome(), self.keys.label(a)));
            }
            _ => return,
        }
        self.save_cfg();
    }

    pub fn first_run_done(&mut self, cands: Vec<(PathBuf, bool)>) {
        for (p, on) in cands {
            if on {
                let _ = crate::library::add_folder(&mut self.cfg.fontes, &p);
            }
        }
        self.cfg.primeira_abertura_feita = true;
        self.save_cfg();
        self.rescan();
    }

    pub fn confirmed(&mut self, a: Confirmed) {
        match a {
            Confirmed::Quit => self.quit = true,
            Confirmed::DeletePlaylist(u) => {
                if u < self.store.playlists.len() {
                    let p = self.store.playlists.remove(u);
                    self.undo.push(Desfeito::PlaylistExcluida { i: u, playlist: p.clone() });
                    self.save_playlists();
                    self.pl_sel = self.pl_sel.min(self.pl_count().saturating_sub(1));
                    self.toast(tf!("Playlist “{}” excluída", p.name));
                }
            }
            Confirmed::ClearStats => {
                self.stats = Default::default();
                self.stats.save();
                self.toast(t!("Histórico apagado"));
            }
            Confirmed::RemoveSource(id) => {
                self.cfg.fontes.retain(|s| s.id() != id);
                self.save_cfg();
                self.rescan();
                self.set_sel = self.set_sel.saturating_sub(1);
            }
            Confirmed::Install(d) => self.request_install(d),
            Confirmed::ClearQueue => self.clear_queue(),
            Confirmed::RemoveLyrics(p) => {
                let _ = std::fs::remove_file(crate::lyrics::escolhida(&p));
                self.load_lyrics();
                self.toast(t!("Letra removida"));
            }
            Confirmed::DeleteEqPreset(n) => {
                self.cfg.eq_salvas.remove(&n);
                self.cfg.eq.predefinicao = n!("Personalizado").into();
                self.save_cfg();
            }
        }
    }

    fn prompt_done(&mut self, p: Purpose, v: String) {
        let v2 = v.trim().to_string();
        match p {
            Purpose::LibFilter => {
                self.lib_filter = v2;
                self.dirty_lib = true;
            }
            Purpose::NewPlaylist(items) => {
                if !v2.is_empty() {
                    self.new_playlist(v2, items);
                }
            }
            Purpose::ChooseLyrics(track) => match crate::lyrics::choose(&track, &util::expand_tilde(&v2)) {
                Ok(()) => {
                    self.cfg.letra = true;
                    self.save_cfg();
                    self.load_lyrics();
                    self.toast(t!("Letra guardada para esta música"));
                }
                Err(e) => self.toast(tf!("Não deu para usar a letra: {}", e)),
            },
            Purpose::RenamePlaylist(u) => {
                if let (Some(pl), false) = (self.store.playlists.get_mut(u), v2.is_empty()) {
                    pl.name = v2;
                    self.save_playlists();
                }
            }
            Purpose::AddFolder => {
                if !v2.is_empty() {
                    let p = util::expand_tilde(v2.trim_end_matches('/'));
                    let p = if p.as_os_str().is_empty() { PathBuf::from("/") } else { p };
                    self.add_folder(p);
                }
            }
            Purpose::RenameSource(id) => {
                if !v2.is_empty() {
                    if let Some(s) = self.cfg.fontes.iter_mut().find(|s| s.id() == id) {
                        s.set_nome(v2);
                    }
                    self.save_cfg();
                    self.rescan();
                }
            }
            Purpose::CustomColor => match crate::theme::Rgb::hex(&v2) {
                Some(c) => {
                    self.cfg.cor_propria = c.to_hex();
                    self.cfg.cor = CorModo::Propria;
                    self.update_palette();
                    self.save_cfg();
                }
                None => self.toast(t!("Cor inválida: use o formato #5B8CFF")),
            },
            Purpose::EqSaveAs => {
                if !v2.is_empty() {
                    self.cfg.eq_salvas.insert(v2.clone(), self.cfg.eq.ganhos);
                    self.cfg.eq.predefinicao = v2;
                    self.save_cfg();
                    self.toast(t!("Predefinição salva"));
                }
            }
            Purpose::ImportM3u => {
                let path = util::expand_tilde(&v2);
                match std::fs::read(&path) {
                    Ok(b) => {
                        let (name, items) = playlists::parse_m3u(&String::from_utf8_lossy(&b), &path);
                        let found = items.iter().filter(|i| self.resolver.find(i).is_some()).count();
                        let total = items.len();
                        self.new_playlist(name.clone(), items);
                        self.pl_sel = self.pl_count() - 1;
                        self.modal = Some(Modal::Message {
                            title: t!("Playlist importada").into(),
                            lines: vec![
                                tf!("“{}”: {} de {} achadas na biblioteca.", name, found, util::plural(total, t!("música"), t!("músicas"))),
                                if found < total { t!("As que faltam ficam marcadas e aparecem sozinhas quando entrarem na biblioteca.").into() } else { String::new() },
                            ],
                        });
                    }
                    Err(e) => self.toast(tf!("Não deu para abrir: {}", e)),
                }
            }
            Purpose::ExportM3u(idx) => {
                let mut path = util::expand_tilde(&v2);
                if path.extension().is_none() {
                    path.set_extension("m3u8");
                }
                let items: Vec<Item> = self
                    .pl_tracks(idx)
                    .into_iter()
                    .filter_map(|(i, it)| it.or_else(|| i.map(|i| Item::from_track(&self.tracks[i]))))
                    .collect();
                let txt = playlists::export_m3u(&self.pl_name(idx), &items);
                match std::fs::write(&path, txt) {
                    Ok(_) => self.toast(tf!("Exportada para {}", util::tilde(&path))),
                    Err(e) => self.toast(tf!("Não deu para salvar: {}", e)),
                }
            }
        }
    }

    fn form_done(&mut self, p: FormPurpose, fields: Vec<Field>) {
        match p {
            FormPurpose::Tags(paths) => self.save_tags(paths, &fields),
            FormPurpose::Network => self.add_network(&fields),
        }
    }

    // ---------- mouse ----------
    pub fn on_mouse(&mut self, m: MouseEvent) {
        let hit = self
            .hits
            .iter()
            .rev()
            .find(|(r, _)| m.column >= r.x && m.column < r.x + r.width && m.row >= r.y && m.row < r.y + r.height)
            .cloned();
        match m.kind {
            MouseEventKind::Down(MouseButton::Left) => {
                if let Some((r, h)) = hit {
                    if matches!(h, Hit::Seek | Hit::Volume | Hit::EqBand(_)) {
                        self.drag = Some(h.clone());
                    }
                    self.click(r, h, m.column, m.row);
                }
            }
            MouseEventKind::Drag(MouseButton::Left) => {
                if let Some(h) = self.drag.clone() {
                    if let Some((r, _)) = self.hits.iter().find(|(_, x)| *x == h).cloned() {
                        self.click(r, h, m.column, m.row);
                    }
                }
            }
            MouseEventKind::Up(_) => self.drag = None,
            MouseEventKind::ScrollUp | MouseEventKind::ScrollDown => {
                let d = if matches!(m.kind, MouseEventKind::ScrollUp) { Action::Cima } else { Action::Baixo };
                if (self.mini || self.mini_auto) && self.modal.is_none() {
                    self.set_volume(self.cfg.volume + if d == Action::Cima { 0.05 } else { -0.05 });
                    return;
                }
                if let Some((_, h)) = &hit {
                    match h {
                        Hit::LibRow(_) => self.lib_focus = Focus::Left,
                        Hit::ListRow(_) => self.lib_focus = Focus::Right,
                        Hit::PlRow(_) => self.pl_focus = Focus::Left,
                        Hit::PlItemRow(_) => self.pl_focus = Focus::Right,
                        Hit::SetSection(_) => self.set_focus = Focus::Left,
                        Hit::SetRow(_) => self.set_focus = Focus::Right,
                        Hit::Volume => {
                            self.set_volume(self.cfg.volume + if d == Action::Cima { 0.05 } else { -0.05 });
                            return;
                        }
                        _ => {}
                    }
                }
                match self.modal.as_mut() {
                    Some(Modal::Palette { rows, sel, .. }) => {
                        let n = rows.len();
                        move_sel(sel, n, if d == Action::Cima { -3 } else { 3 });
                        return;
                    }
                    Some(_) => return,
                    None => {}
                }
                for _ in 0..3 {
                    self.screen_action(d);
                }
            }
            _ => {}
        }
    }

    fn click(&mut self, r: ratatui::layout::Rect, h: Hit, col: u16, row: u16) {
        let frac = |r: ratatui::layout::Rect| ((col.saturating_sub(r.x)) as f64 / (r.width.max(2) - 1) as f64).clamp(0.0, 1.0);
        match h {
            Hit::Tab(s) => {
                self.screen = s;
                if s == Screen::Busca {
                    self.search_edit = true;
                }
            }
            Hit::LibTab(t) => self.set_lib_tab(t),
            Hit::LibRow(i) => {
                let again = self.lib_sel == i && self.lib_focus == Focus::Left;
                self.lib_focus = Focus::Left;
                self.lib_sel = i;
                self.open_lib_row();
                if again {
                    if let Some(r) = self.lib_rows.get(i) {
                        let id = r.key.id();
                        if r.has_children {
                            if !self.lib_expanded.remove(&id) {
                                self.lib_expanded.insert(id);
                            }
                            self.dirty_lib = true;
                        }
                    }
                }
            }
            Hit::ListRow(i) => {
                let again = self.list_sel == i && self.lib_focus == Focus::Right;
                self.lib_focus = Focus::Right;
                self.list_sel = i;
                if again {
                    let l = self.lib_list.clone();
                    self.play_indices(&l, i);
                }
            }
            Hit::QueueRow(i) => {
                if self.q_sel == i {
                    self.queue.pos = Some(i);
                    self.load_current(true);
                }
                self.q_sel = i;
            }
            Hit::SearchRow(i) => {
                self.search_edit = false;
                if self.search_sel == i {
                    self.search_action(Action::Tocar);
                }
                self.search_sel = i;
            }
            Hit::PlRow(i) => {
                self.pl_focus = Focus::Left;
                if self.pl_sel != i {
                    self.pl_item_sel = 0;
                }
                self.pl_sel = i;
            }
            Hit::PlItemRow(i) => {
                let again = self.pl_item_sel == i && self.pl_focus == Focus::Right;
                self.pl_focus = Focus::Right;
                self.pl_item_sel = i;
                if again {
                    self.pl_action(Action::Tocar);
                }
            }
            Hit::SetSection(i) => {
                self.set_section = i;
                self.set_focus = Focus::Left;
                self.set_sel = 0;
                if i == 6 {
                    self.player.send(Cmd::ListDevices);
                }
            }
            Hit::SetRow(i) => {
                self.set_focus = Focus::Right;
                self.set_sel = i;
                self.set_change(0);
            }
            Hit::UpNext(i) => {
                if let Some(p) = self.queue.pos {
                    if p + 1 + i < self.queue.items.len() {
                        self.queue.pos = Some(p + 1 + i);
                        self.load_current(true);
                    }
                }
            }
            Hit::Seek => {
                let d = self.duration();
                if d > 0.0 {
                    self.seek_to(frac(r) * d);
                }
            }
            Hit::Volume => self.set_volume(frac(r) as f32),
            Hit::LyricLine(i) => {
                let t = self.letra.as_ref().and_then(|l| l.letra.as_ref()).and_then(|l| l.0.linhas.get(i)).and_then(|l| l.0);
                if let Some(t) = t {
                    self.seek_to(t);
                }
            }
            Hit::EqBand(b) => {
                self.eq_sel = b;
                // de cima (+12) a baixo (−12)
                let t = (row.saturating_sub(r.y)) as f32 / (r.height.max(2) - 1) as f32;
                self.eq_set(b, 12.0 - t * 24.0);
            }
            Hit::Btn(b) => match b {
                Btn::Shuffle => self.toggle_shuffle(),
                Btn::Prev => self.prev(),
                Btn::Back10 => self.seek_by(-10.0),
                Btn::PlayPause => self.toggle_play(),
                Btn::Fwd10 => self.seek_by(10.0),
                Btn::Next => self.next(),
                Btn::Repeat => self.cycle_repeat(),
                Btn::Fav => {
                    if let Some(t) = self.now.clone() {
                        self.toggle_fav(&t);
                    }
                }
                Btn::PlayAll | Btn::ShuffleAll => {
                    let l = self.lib_list.clone();
                    if b == Btn::ShuffleAll && !self.cfg.aleatorio {
                        self.cfg.aleatorio = true;
                        let _ = self.mpris.tx.send(crate::mpris::Update::Shuffle(true));
                        self.save_cfg();
                    }
                    let start = if b == Btn::ShuffleAll { (util::now_ms() as usize) % l.len().max(1) } else { 0 };
                    self.play_indices(&l, start);
                }
                Btn::AddPlaylist => {
                    let items: Vec<Item> = self.lib_list.iter().map(|&i| Item::from_track(&self.tracks[i])).collect();
                    if !items.is_empty() {
                        self.modal = Some(Modal::PickPlaylist { items, sel: 0 });
                    }
                }
                Btn::EqToggle => self.eq_toggle(),
                Btn::EqPrevPreset => self.eq_cycle(-1),
                Btn::EqNextPreset => self.eq_cycle(1),
                Btn::EqSave => self.modal = Some(self.preset_prompt()),
            },
            Hit::Layout(l) => self.set_layout(l),
            Hit::PainelAba(a) => self.painel_aba = a,
            Hit::PainelPl(i) => self.painel_sel = i,
            Hit::Ouvir(i) => {
                self.painel_sel = i;
                if let Some(&pl) = self.painel_playlists().get(i) {
                    self.play_playlist(pl, 0);
                }
            }
            Hit::ModalRow(i) => self.modal_click(i, false),
            Hit::ModalBtn(i) => self.modal_click(i, true),
        }
    }

    fn modal_click(&mut self, i: usize, button: bool) {
        let Some(m) = self.modal.take() else { return };
        match m {
            Modal::Confirm { action, .. } => {
                if i == 0 {
                    self.confirmed(action);
                }
            }
            Modal::Message { .. } => {}
            Modal::KeyConfirm { action, key, conflict, .. } => self.key_confirmed(action, &key, conflict, i),
            Modal::Timer { .. } => self.set_timer(i),
            Modal::Palette { rows, .. } => {
                if let Some(r) = rows.get(i).cloned() {
                    self.palette_run(r);
                }
            }
            Modal::PickPlaylist { items, .. } => {
                if i == 0 {
                    self.modal = Some(Modal::Prompt { title: t!("Nova playlist").into(), hint: t!("Nome da playlist").into(), value: String::new(), purpose: Purpose::NewPlaylist(items) });
                } else {
                    self.add_to_playlist(i - 1, items);
                }
            }
            Modal::FirstRun { mut cands, sel } => {
                if !button && i < cands.len() {
                    cands[i].1 = !cands[i].1;
                    self.modal = Some(Modal::FirstRun { cands, sel: i });
                } else {
                    match i {
                        0 => self.first_run_done(cands),
                        1 => {
                            self.first_run_done(cands);
                            let start = util::tilde(&util::home());
                            self.modal = Some(Modal::Prompt { title: t!("Escolher outra pasta").into(), hint: t!("Caminho da pasta (Tab completa)").into(), value: format!("{start}/"), purpose: Purpose::AddFolder });
                        }
                        _ => self.first_run_done(vec![]),
                    }
                    let _ = sel;
                }
            }
            Modal::Form { title, fields, purpose, note, .. } => {
                if button {
                    if i == 0 {
                        self.form_done(purpose, fields);
                    }
                } else {
                    self.modal = Some(Modal::Form { title, fields, sel: i, purpose, note });
                }
            }
            Modal::Prompt { title, hint, value, purpose } => {
                if button && i == 0 {
                    self.prompt_done(purpose, value);
                } else if !button {
                    self.modal = Some(Modal::Prompt { title, hint, value, purpose });
                }
            }
            other => self.modal = Some(other),
        }
    }
}

/// Funções que agem no item selecionado de uma lista (não valem no modo compacto).
fn precisa_da_lista(a: Action) -> bool {
    use Action::*;
    matches!(
        a,
        Cima | Baixo | Fechar | Abrir | Tocar | Inicio | Fim | PaginaCima | PaginaBaixo | IrParaAtual | AbaSeguinte | AbaAnterior | PorNaFila
            | TocarASeguir | Remover | SubirItem | DescerItem | AdicionarPlaylist | EditarTags | ExportarPlaylist
    )
}

/// Funções que batem com o texto (já normalizado); as que começam por ele vêm antes.
fn palette_actions(q: &str) -> Vec<Action> {
    let mut v: Vec<Action> = keys::all()
        .filter(|a| *a != Action::Paleta)
        .filter(|a| {
            let n = util::norm(&format!("{} {}", a.nome(), a.nome_pt()));
            q.split(' ').all(|w| n.contains(w))
        })
        .collect();
    if !q.is_empty() {
        v.sort_by_key(|a| !util::norm(a.nome()).starts_with(q));
    }
    v
}

/// "Layout: Clássico", "Layout: Palco"… que batem com o texto.
fn palette_layouts(q: &str) -> Vec<Layout> {
    let bate = |l: &Layout| {
        let n = util::norm(&format!("{} layout", tf!("Layout: {}", l.nome())));
        q.split(' ').all(|w| n.contains(w))
    };
    Layout::TODOS.into_iter().filter(bate).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn k(c: KeyCode, m: KeyModifiers) -> KeyEvent {
        KeyEvent::new(c, m)
    }

    #[test]
    fn paleta_acha_pelo_nome_sem_acento() {
        assert_eq!(palette_actions("").len(), keys::all().count() - 1);
        assert_eq!(palette_actions("mudo"), vec![Action::Mudo]);
        assert_eq!(palette_actions("equaliz"), vec![Action::Equalizador]);
        assert!(palette_actions("musica").contains(&Action::Proxima));
        assert_eq!(palette_actions("limpar")[0], Action::LimparFila);
        assert!(palette_actions("xyz").is_empty());
    }

    fn tecla(app: &mut App, c: char) {
        app.on_key(k(KeyCode::Char(c), KeyModifiers::NONE));
    }

    #[test]
    fn shift_m_passa_pelos_cinco_layouts() {
        let (mut app, _c) = App::teste();
        assert_eq!(app.layout, Layout::Classico);
        // de outra tela, só abre Tocando agora
        tecla(&mut app, 'M');
        assert_eq!((app.screen, app.layout), (Screen::Tocando, Layout::Classico));
        for l in [Layout::Centralizado, Layout::Letra, Layout::Palco, Layout::Zen, Layout::Classico] {
            tecla(&mut app, 'M');
            assert_eq!(app.layout, l);
            assert_eq!(app.cfg.layout_inicial(), l); // o último é lembrado
        }
        // Ç vai para o layout Letra e volta para onde estava
        app.set_layout(Layout::Palco);
        tecla(&mut app, 'ç');
        assert_eq!(app.layout, Layout::Letra);
        tecla(&mut app, 'ç');
        assert_eq!(app.layout, Layout::Palco);
        // no Zen as teclas continuam valendo
        app.set_layout(Layout::Zen);
        tecla(&mut app, 'm');
        assert!(app.mudo);
    }

    #[test]
    fn paleta_tem_os_layouts_e_o_painel() {
        let (mut app, _c) = App::teste();
        assert_eq!(app.palette_rows("layout palco")[0], PaletteRow::Layout(Layout::Palco));
        assert_eq!(app.palette_rows("mostrar fila e playlists")[0], PaletteRow::Funcao(Action::PainelFila));
        assert_eq!(app.palette_rows("").iter().filter(|r| matches!(r, PaletteRow::Layout(_))).count(), 5);
        app.palette_run(PaletteRow::Layout(Layout::Palco));
        assert_eq!((app.screen, app.layout), (Screen::Tocando, Layout::Palco));
        // o painel é do Centralizado: a tecla leva até ele, aberto
        app.cfg.painel_fila = false;
        tecla(&mut app, '\\');
        assert!(app.painel_aberto());
        assert_eq!(app.layout, Layout::Centralizado);
        tecla(&mut app, '\\');
        assert!(!app.painel_aberto());
    }

    #[test]
    fn ouvir_troca_a_fila_pela_playlist() {
        let (mut app, cmds) = App::teste();
        app.play_indices(&[0, 1, 2, 3], 0);
        assert_eq!(app.fila_de(), None);
        let itens = [4, 2].iter().map(|&i| Item::from_track(&app.tracks[i])).collect();
        app.store.add("Noite".into(), itens);
        app.act(Action::TocandoAgora);
        app.set_layout(Layout::Centralizado);
        while cmds.try_recv().is_ok() {}
        tecla(&mut app, ';');
        assert_eq!(app.painel_aba, Aba::Playlists);
        app.on_key(k(KeyCode::Enter, KeyModifiers::NONE)); // a primeira é a do usuário
        let ids = [app.tracks[4].id, app.tracks[2].id];
        assert_eq!(app.queue.items, ids);
        assert_eq!(app.queue.pos, Some(0));
        assert_eq!(app.now.as_ref().map(|t| t.id), Some(ids[0]));
        assert_eq!(app.fila_de().as_deref(), Some("Noite"));
        assert!(cmds.try_iter().any(|c| matches!(c, Cmd::Load { play: true, .. })));
        // playlist vazia não apaga a fila; pelo clique é a mesma coisa
        app.click(Default::default(), Hit::Ouvir(1), 0, 0); // Favoritas
        assert_eq!(app.queue.items, ids);
        // tocar outra coisa desfaz a ligação com a playlist
        app.play_indices(&[1], 0);
        assert_eq!(app.fila_de(), None);
    }

    #[test]
    fn texto_nao_engole_atalhos() {
        let mut v = "abc de".to_string();
        assert!(!edit_text(&mut v, &k(KeyCode::Char('f'), KeyModifiers::ALT)));
        assert!(!edit_text(&mut v, &k(KeyCode::Char('l'), KeyModifiers::CONTROL)));
        assert!(edit_text(&mut v, &k(KeyCode::Char('h'), KeyModifiers::CONTROL)));
        assert_eq!(v, "abc d");
        assert!(edit_text(&mut v, &k(KeyCode::Char('x'), KeyModifiers::CONTROL)));
        assert_eq!(v, "");
    }

    #[test]
    fn anda_so_no_que_aparece() {
        let vis = [1, 4, 6];
        let mut s = 1;
        move_visible(&mut s, &vis, 1);
        assert_eq!(s, 4);
        move_visible(&mut s, &vis, 5);
        assert_eq!(s, 6);
        s = 2; // escondida
        move_visible(&mut s, &vis, 1);
        assert_eq!(s, 4);
        move_visible(&mut s, &[], 1);
        assert_eq!(s, 0);
    }

    #[test]
    fn janelas_cancelam_com_h_ou_seta() {
        for c in [KeyCode::Esc, KeyCode::Left, KeyCode::Char('h')] {
            assert!(cancels(&k(c, KeyModifiers::NONE)));
        }
        assert!(!cancels(&k(KeyCode::Enter, KeyModifiers::NONE)));
    }
}
