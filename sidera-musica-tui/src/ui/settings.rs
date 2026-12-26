// F9 Configurações e F1 Ajuda.
use super::widgets::*;
use super::{scroll_to, sel_bar};
use crate::app::{App, Focus, Hit};
use crate::config::{Capa, CorModo, Rg, Visual};
use crate::input::SETTINGS;
use crate::keys::{self, Action, Linha};
use crate::library::SourceType;
use crate::theme;
use crate::util;
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::Modifier;

struct Row {
    text: String,
    right: String,
    on: Option<bool>,
    dim: bool,
}
fn row(text: impl Into<String>, right: impl Into<String>, on: Option<bool>) -> Row {
    Row { text: text.into(), right: right.into(), on, dim: false }
}

fn rows(app: &App) -> (Vec<Row>, Vec<String>) {
    let mut notes = vec![];
    let v: Vec<Row> = match app.set_section {
        0 => {
            let mut v: Vec<Row> = app
                .source_rows()
                .into_iter()
                .map(|(id, name, saved)| {
                    let st = app.sources.iter().find(|s| s.id == id);
                    let kind = match st.map(|s| s.kind) {
                        Some(SourceType::Removivel) => "pendrive/HD externo",
                        Some(SourceType::Rede) => "PC da rede",
                        _ => {
                            if id.starts_with("net:") { "PC da rede" } else { "pasta" }
                        }
                    };
                    let status = match st {
                        None => "…".to_string(),
                        Some(s) if !s.available => s.error.clone().unwrap_or_else(|| "indisponível".into()),
                        Some(s) if s.queued => "Na fila".into(),
                        Some(s) if s.scanning => match s.total {
                            Some(t) => format!("Analisando {} de {}", util::fmt_int(s.done), util::fmt_int(t)),
                            None => "Procurando músicas…".into(),
                        },
                        Some(s) if s.total.is_none() => "não lida (leitura cancelada)".into(),
                        Some(s) if s.done < s.total.unwrap_or(0) => format!("parou em {} de {}", util::fmt_int(s.done), util::fmt_int(s.total.unwrap_or(0))),
                        Some(s) => util::plural(s.total.unwrap_or(0), "música", "músicas"),
                    };
                    let path = st.and_then(|s| s.path.as_ref()).map(|p| util::tilde(p)).unwrap_or_default();
                    let mut r = row(format!("{name}  ·  {kind}{}", if path.is_empty() { String::new() } else { format!("  ·  {path}") }), status, None);
                    r.dim = !saved;
                    r
                })
                .collect();
            v.push(row("＋ Adicionar pasta ou HD", "", None));
            v.push(row("＋ Adicionar PC da rede (Samba ou SSH)", "", None));
            if app.scanning {
                v.push(row("■ Cancelar a leitura", "lendo… (o que já foi lido fica)", None));
            } else {
                v.push(row("↻ Atualizar a biblioteca", "", None));
            }
            notes.push(format!("Enter renomeia · {} remove (os arquivos não são apagados).", app.keys.label(Action::Remover)));
            notes.push("Pendrives e HDs externos aparecem sozinhos e somem ao desconectar.".into());
            notes.push("Músicas repetidas aparecem uma vez só, preferindo a cópia local.".into());
            v
        }
        1 => {
            let m = app.cfg.cor;
            let name = match m {
                CorModo::Sidera => if theme::noctalia_accent().is_some() { "Seguir o Sidera (cores do Noctalia)" } else { "Seguir o Sidera (azul Sidera)" },
                CorModo::Propria => "Cor própria",
                CorModo::Capa => "Cor da capa",
            };
            notes.push(format!("A cor da capa também liga e desliga com {}.", app.keys.label(Action::CorDaCapa)));
            notes.push(format!("{} troca o layout de Tocando agora · {} mostra o painel.", app.keys.label(Action::ProximoLayout), app.keys.label(Action::PainelFila)));
            if app.cfg.layout_lembrar {
                notes.push("O layout padrão só vale com “Lembrar o último layout” desligado.".into());
            }
            vec![
                row("Cores", name, None),
                row("Cor própria", app.cfg.cor_propria.clone(), Some(m == CorModo::Propria)),
                row("Cor de destaque da capa", "", Some(m == CorModo::Capa)),
                row("Layout padrão ao abrir", app.cfg.layout_padrao.nome(), None),
                row("Lembrar o último layout", format!("agora: {}", app.layout.nome()), Some(app.cfg.layout_lembrar)),
                row("Painel Fila / Playlists aberto", "no layout Centralizado", Some(app.cfg.painel_fila)),
            ]
        }
        2 => {
            notes.push(format!("{} troca o estilo · {} liga e desliga · {} mostra a letra.", app.keys.label(Action::Visualizador), app.keys.label(Action::VisualizadorLigado), app.keys.label(Action::Letra)));
            notes.push(format!("Imagem neste terminal: {}.", covers_note(app)));
            vec![
                row("Visualizador em barras", "", Some(app.cfg.visualizador == Visual::Barras)),
                row("Visualizador em ondas", "", Some(app.cfg.visualizador == Visual::Ondas)),
                row("Capa: automática", "imagem quando o terminal suporta", Some(app.cfg.capa == Capa::Automatica)),
                row("Capa: meio-blocos", "funciona em qualquer terminal", Some(app.cfg.capa == Capa::MeioBlocos)),
                row("Capa: sem imagem", "", Some(app.cfg.capa == Capa::Desligada)),
                row("Visualizador ligado", "", Some(app.cfg.visualizador_ligado)),
                row("Letra em Tocando agora", "no lugar de “A seguir”", Some(app.cfg.letra)),
            ]
        }
        3 => {
            let mut v = vec![row("Sem pausa (gapless)", "", Some(app.cfg.crossfade == 0))];
            for s in 1..=12 {
                v.push(row(format!("Crossfade de {s} s"), "", Some(app.cfg.crossfade == s)));
            }
            notes.push("← → ajustam de 1 em 1 segundo.".into());
            v
        }
        4 => {
            notes.push("Iguala o volume pelas tags dos arquivos, sem deixar estourar.".into());
            vec![
                row("Desligado", "", Some(app.cfg.replaygain == Rg::Desligado)),
                row("Por música", "", Some(app.cfg.replaygain == Rg::Musica)),
                row("Por álbum", "", Some(app.cfg.replaygain == Rg::Album)),
            ]
        }
        5 => {
            let v = [0.5f32, 0.75, 0.9, 1.0, 1.1, 1.25, 1.5, 2.0];
            notes.push(format!("Agora: {}×  · ← → ajustam de 0,05 em 0,05 (0,5× a 2×).", format!("{:.2}", app.cfg.velocidade).replace('.', ",")));
            notes.push("A velocidade muda também o tom (como um toca-discos).".into());
            v.iter().map(|x| row(format!("{}×", format!("{x}").replace('.', ",")), "", Some((app.cfg.velocidade - x).abs() < 0.001))).collect()
        }
        6 => {
            let mut v = vec![row("Padrão do sistema", if app.cfg.saida.is_empty() && !app.output.is_empty() { app.output.clone() } else { String::new() }, Some(app.cfg.saida.is_empty()))];
            for d in &app.devices {
                v.push(row(d.clone(), "", Some(app.cfg.saida == *d)));
            }
            if let Some(e) = &app.output_error {
                notes.push(format!("Erro na saída: {e}"));
            }
            v
        }
        7 => {
            let v = keys::linhas()
                .into_iter()
                .map(|l| match l {
                    Linha::Restaurar => row("↺ Restaurar padrões", "todas as teclas", None),
                    Linha::Titulo(t) => {
                        let mut r = row(spaced(&t.nome().to_uppercase()), "", None);
                        r.dim = true;
                        r
                    }
                    Linha::Funcao(a) => row(a.nome(), app.keys.all_labels(a), None),
                })
                .collect();
            notes.push(format!("Enter troca a tecla principal · {} volta ao padrão.", app.keys.label(Action::Remover)));
            v
        }
        _ => {
            let mut v = vec![row("Instalar o que falta", if app.report.installable().is_empty() { "nada a instalar" } else { "" }, None), row("Ver a tela de compatibilidade", "", None)];
            for (what, state, ok, change) in app.report.lines() {
                let mut r = row(format!("{} {what}", if ok { "✓" } else { "✗" }), state, None);
                r.dim = true;
                v.push(r);
                if !change.is_empty() {
                    let mut r2 = row(format!("    {change}"), "", None);
                    r2.dim = true;
                    v.push(r2);
                }
            }
            notes.push(format!("Sidera Música TUI {} · capa: {}", env!("CARGO_PKG_VERSION"), app.report.image.nome()));
            notes.push(format!("Config: {}", util::tilde(&crate::config::path())));
            notes.push(format!("Dados: {}  ·  Cache: {}", util::tilde(&util::data_dir()), util::tilde(&util::cache_dir())));
            v
        }
    };
    (v, notes)
}

pub fn draw(app: &mut App, f: &mut Frame, r: Rect) {
    let p = app.palette;
    let b = Rect { x: r.x + 1, y: r.y, width: r.width.saturating_sub(2), height: r.height };
    let lw = 28.min(b.width / 3);
    let lr = Rect { width: lw, ..b };
    let inner = panel(f.buffer_mut(), lr, &p, Some("Configurações"), true, app.set_focus == Focus::Left);
    let buf = f.buffer_mut();
    for (i, s) in SETTINGS.iter().enumerate() {
        let y = inner.y + i as u16 * 2;
        if y >= inner.bottom() {
            break;
        }
        let line = Rect { x: inner.x, y, width: inner.width, height: 1 };
        if i == app.set_section {
            sel_bar(buf, line, &p, app.set_focus == Focus::Left);
        }
        put(buf, line.x + 1, y, line.width, s, if i == app.set_section { fg(theme::WHITE).add_modifier(Modifier::BOLD) } else { fg(theme::TEXT) });
        app.hits.push((line, Hit::SetSection(i)));
    }
    let rr = Rect { x: lr.right() + 1, y: b.y, width: b.right().saturating_sub(lr.right() + 1), height: b.height };
    let inner = panel(f.buffer_mut(), rr, &p, None, false, app.set_focus == Focus::Right);
    let buf = f.buffer_mut();
    put(buf, inner.x, inner.y, inner.width, &format!("{}  ✧", spaced(&SETTINGS[app.set_section].to_uppercase())), fg(theme::MUTED));
    let (list, notes) = rows(app);
    let lr2 = Rect { x: inner.x, y: inner.y + 2, width: inner.width, height: inner.height.saturating_sub(3 + notes.len() as u16) };
    let h = lr2.height as usize;
    scroll_to(app.set_sel, &mut app.set_scroll, h);
    for (vi, i) in (app.set_scroll..list.len()).take(h).enumerate() {
        let y = lr2.y + vi as u16;
        let line = Rect { x: lr2.x, y, width: lr2.width, height: 1 };
        let it = &list[i];
        if i == app.set_sel && app.set_focus == Focus::Right {
            sel_bar(buf, line, &p, true);
        }
        let mut x = line.x + 1;
        if let Some(on) = it.on {
            x += put(buf, x, y, 2, if on { "◉ " } else { "○ " }, fg(if on { p.accent.mix(theme::WHITE, 0.3) } else { theme::DIM }));
        }
        let rw = width(&it.right);
        put(buf, x, y, line.right().saturating_sub(x + rw + 2), &it.text, fg(if it.dim { theme::MUTED } else { theme::TEXT }));
        if rw > 0 {
            let st = if app.set_section == 7 { fg(p.accent.mix(theme::WHITE, 0.2)).add_modifier(Modifier::BOLD) } else { fg(theme::MUTED) };
            put(buf, line.right() - rw.min(line.width / 2), y, line.width / 2, &it.right, st);
        }
        if !it.dim || app.set_section == 0 {
            app.hits.push((line, Hit::SetRow(i)));
        }
    }
    for (i, n) in notes.iter().enumerate() {
        put(buf, inner.x, inner.bottom() - notes.len() as u16 + i as u16, inner.width, n, fg(theme::DIM));
    }
}

pub fn help(app: &mut App, f: &mut Frame, r: Rect) {
    let p = app.palette;
    let b = Rect { x: r.x + 1, y: r.y, width: r.width.saturating_sub(2), height: r.height };
    let inner = panel(f.buffer_mut(), b, &p, Some("Ajuda · todas as teclas"), true, true);
    // (tecla, texto, extras); sem tecla e com texto = título do grupo
    type L = (String, String, String);
    let title = |t: &str| (String::new(), t.to_string(), String::new());
    let mut groups: Vec<Vec<L>> = vec![];
    for (ap, nome) in [(keys::Apoio::Nenhum, "SEM MODIFICADOR"), (keys::Apoio::Shift, "COM SHIFT"), (keys::Apoio::Ctrl, "COM CTRL"), (keys::Apoio::Alt, "COM ALT")] {
        let mut g = vec![title(nome)];
        for a in keys::all() {
            let ks = app.keys.keys_of(a);
            match ks.first() {
                Some(k) if keys::apoio(k) == ap => {
                    let extra = ks[1..].iter().map(|k| keys::pretty(k)).collect::<Vec<_>>().join("  ");
                    g.push((keys::pretty(k), a.nome().to_string(), extra));
                }
                None if ap == keys::Apoio::Nenhum => g.push(("—".into(), a.nome().to_string(), String::new())),
                _ => {}
            }
        }
        groups.push(g);
    }
    let l = |a: Action| app.keys.label(a);
    let row = |k: String, d: &str| (k, d.to_string(), String::new());
    groups.push(vec![
        title("NO EQUALIZADOR"),
        row("← →".into(), "Escolher a banda"),
        row("↑ ↓".into(), "Mudar 1 dB"),
        row(l(Action::PaginaCima), "Mudar 3 dB (e com ↓)"),
        row(l(Action::Tocar), "Ligar / desligar"),
        row(l(Action::AbaSeguinte), "Próxima predefinição"),
        row(l(Action::Remover), "Zerar a banda"),
        row(l(Action::SalvarFila), "Salvar como predefinição nova"),
        row(l(Action::LimparFila), "Excluir a predefinição salva"),
    ]);
    groups.push(vec![
        title("EM JANELAS E LISTAS DE ESCOLHA"),
        row("Enter".into(), "Confirmar"),
        row("H  ←".into(), "Cancelar (com texto, só ←)"),
        row("Ctrl+H".into(), "Apagar uma letra (Ctrl+X apaga tudo)"),
        row("→".into(), "Completar o nome de uma pasta"),
    ]);
    groups.push(vec![
        title("TOCANDO AGORA · CENTRALIZADO"),
        row(l(Action::PainelFila), "Abrir / fechar o painel"),
        row(l(Action::AbaSeguinte), "Trocar entre Fila e Playlists"),
        row("↑ ↓".into(), "Escolher a música ou a playlist"),
        row(l(Action::Tocar), "Tocar a música / ▶ ouvir a playlist"),
    ]);
    groups.push(vec![
        title("COM A LETRA ABERTA"),
        row("↑ ↓".into(), "Escolher uma linha"),
        row(l(Action::Tocar), "Pular para o trecho"),
        row(l(Action::Remover), "Remover a letra escolhida no app"),
    ]);
    groups.push(vec![
        title("MOUSE"),
        row("clique".into(), "Abas, itens, botões, tempo, volume, letra, layout"),
        row("2 cliques".into(), "Tocar o item"),
        row("rodinha".into(), "Rolar as listas"),
        row("F9".into(), "Trocar qualquer tecla em Teclas"),
    ]);
    // colunas: cada grupo fica inteiro, seguindo na coluna mais curta
    let cols = if inner.width >= 150 { 3 } else if inner.width >= 92 { 2 } else { 1 };
    let mut columns: Vec<Vec<L>> = vec![vec![]; cols];
    for g in groups {
        let c = (0..cols).min_by_key(|&c| columns[c].len()).unwrap_or(0);
        if !columns[c].is_empty() {
            columns[c].push((String::new(), String::new(), String::new()));
        }
        columns[c].extend(g);
    }
    let kb = super::keyboard::height(inner.width) as usize + 1;
    let total = kb + columns.iter().map(|c| c.len()).max().unwrap_or(0);
    let h = inner.height as usize;
    app.help_scroll = app.help_scroll.min(total.saturating_sub(h));
    let top = app.help_scroll;
    let buf = f.buffer_mut();
    super::keyboard::draw(app, buf, inner, top);
    let cw = inner.width / cols as u16;
    for (c, lines) in columns.iter().enumerate() {
        let x = inner.x + cw * c as u16;
        for (i, (k, d, extra)) in lines.iter().enumerate() {
            let at = kb + i;
            if at < top || at - top >= h {
                continue;
            }
            let y = inner.y + (at - top) as u16;
            if k.is_empty() {
                put_grad(buf, x, y, cw.saturating_sub(2), d, |t| p.grad3(0.1 + t * 0.7), true);
                continue;
            }
            keycap(buf, x, y, k, &p);
            let w = put(buf, x + 13, y, cw.saturating_sub(15), d, fg(theme::TEXT));
            if !extra.is_empty() && cw > w + 19 {
                put(buf, x + 15 + w, y, cw - w - 17, extra, fg(theme::DIM));
            }
        }
    }
}

/// Como a capa aparece neste terminal (para a nota de F9).
fn covers_note(app: &App) -> &'static str {
    app.report.image.nome()
}
