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
                        Some(SourceType::Removivel) => t!("pendrive/HD externo"),
                        Some(SourceType::Rede) => t!("PC da rede"),
                        _ => {
                            if id.starts_with("net:") { t!("PC da rede") } else { t!("pasta") }
                        }
                    };
                    let status = match st {
                        None => "…".to_string(),
                        Some(s) if !s.available => s.error.clone().unwrap_or_else(|| t!("indisponível").into()),
                        Some(s) if s.queued => t!("Na fila").into(),
                        Some(s) if s.scanning => match s.total {
                            Some(t) => tf!("Analisando {} de {}", util::fmt_int(s.done), util::fmt_int(t)),
                            None => t!("Procurando músicas…").into(),
                        },
                        Some(s) if s.total.is_none() => t!("não lida (leitura cancelada)").into(),
                        Some(s) if s.done < s.total.unwrap_or(0) => tf!("parou em {} de {}", util::fmt_int(s.done), util::fmt_int(s.total.unwrap_or(0))),
                        Some(s) => util::plural(s.total.unwrap_or(0), t!("música"), t!("músicas")),
                    };
                    let path = st.and_then(|s| s.path.as_ref()).map(|p| util::tilde(p)).unwrap_or_default();
                    let mut r = row(format!("{name}  ·  {kind}{}", if path.is_empty() { String::new() } else { format!("  ·  {path}") }), status, None);
                    r.dim = !saved;
                    r
                })
                .collect();
            v.push(row(t!("＋ Adicionar pasta ou HD"), "", None));
            v.push(row(t!("＋ Adicionar PC da rede (Samba ou SSH)"), "", None));
            if app.scanning {
                v.push(row(t!("■ Cancelar a leitura"), t!("lendo… (o que já foi lido fica)"), None));
            } else {
                v.push(row(t!("↻ Atualizar a biblioteca"), "", None));
            }
            notes.push(tf!("Enter renomeia · {} remove (os arquivos não são apagados).", app.keys.label(Action::Remover)));
            notes.push(t!("Pendrives e HDs externos aparecem sozinhos e somem ao desconectar.").into());
            notes.push(t!("Músicas repetidas aparecem uma vez só, preferindo a cópia local.").into());
            v
        }
        1 => {
            let m = app.cfg.cor;
            let name = match m {
                CorModo::Sidera => if theme::noctalia_accent().is_some() { t!("Seguir o Sidera (cores do Noctalia)") } else { t!("Seguir o Sidera (azul Sidera)") },
                CorModo::Propria => t!("Cor própria"),
                CorModo::Capa => t!("Cor da capa"),
            };
            notes.push(tf!("A cor da capa também liga e desliga com {}.", app.keys.label(Action::CorDaCapa)));
            notes.push(tf!("{} troca o layout de Tocando agora · {} mostra o painel.", app.keys.label(Action::ProximoLayout), app.keys.label(Action::PainelFila)));
            if app.cfg.layout_lembrar {
                notes.push(t!("O layout padrão só vale com “Lembrar o último layout” desligado.").into());
            }
            vec![
                row(t!("Cores"), name, None),
                row(t!("Cor própria"), app.cfg.cor_propria.clone(), Some(m == CorModo::Propria)),
                row(t!("Cor de destaque da capa"), "", Some(m == CorModo::Capa)),
                row(t!("Layout padrão ao abrir"), app.cfg.layout_padrao.nome(), None),
                row(t!("Lembrar o último layout"), tf!("agora: {}", app.layout.nome()), Some(app.cfg.layout_lembrar)),
                row(t!("Painel Fila / Playlists aberto"), t!("no layout Centralizado"), Some(app.cfg.painel_fila)),
                row(t!("Idioma"), crate::lingua::opcoes().into_iter().find(|x| x.0 == app.cfg.idioma).map(|x| x.1).unwrap_or_default(), None),
            ]
        }
        2 => {
            notes.push(tf!("{} troca o estilo · {} liga e desliga · {} mostra a letra.", app.keys.label(Action::Visualizador), app.keys.label(Action::VisualizadorLigado), app.keys.label(Action::Letra)));
            notes.push(tf!("Imagem neste terminal: {}.", covers_note(app)));
            vec![
                row(t!("Visualizador em barras"), "", Some(app.cfg.visualizador == Visual::Barras)),
                row(t!("Visualizador em ondas"), "", Some(app.cfg.visualizador == Visual::Ondas)),
                row(t!("Capa: automática"), t!("imagem quando o terminal suporta"), Some(app.cfg.capa == Capa::Automatica)),
                row(t!("Capa: meio-blocos"), t!("funciona em qualquer terminal"), Some(app.cfg.capa == Capa::MeioBlocos)),
                row(t!("Capa: sem imagem"), "", Some(app.cfg.capa == Capa::Desligada)),
                row(t!("Visualizador ligado"), "", Some(app.cfg.visualizador_ligado)),
                row(t!("Letra em Tocando agora"), t!("no lugar de “A seguir”"), Some(app.cfg.letra)),
            ]
        }
        3 => {
            let mut v = vec![row(t!("Sem pausa (gapless)"), "", Some(app.cfg.crossfade == 0))];
            for s in 1..=12 {
                v.push(row(tf!("Crossfade de {} s", s), "", Some(app.cfg.crossfade == s)));
            }
            notes.push(t!("← → ajustam de 1 em 1 segundo.").into());
            v
        }
        4 => {
            notes.push(t!("Iguala o volume pelas tags dos arquivos, sem deixar estourar.").into());
            vec![
                row(t!("Desligado"), "", Some(app.cfg.replaygain == Rg::Desligado)),
                row(t!("Por música"), "", Some(app.cfg.replaygain == Rg::Musica)),
                row(t!("Por álbum"), "", Some(app.cfg.replaygain == Rg::Album)),
            ]
        }
        5 => {
            let v = [0.5f32, 0.75, 0.9, 1.0, 1.1, 1.25, 1.5, 2.0];
            notes.push(tf!("Agora: {}×  · ← → ajustam de 0,05 em 0,05 (0,5× a 2×).", format!("{:.2}", app.cfg.velocidade).replace('.', crate::lingua::decimal())));
            notes.push(t!("A velocidade muda também o tom (como um toca-discos).").into());
            v.iter().map(|x| row(format!("{}×", format!("{x}").replace('.', crate::lingua::decimal())), "", Some((app.cfg.velocidade - x).abs() < 0.001))).collect()
        }
        6 => {
            let mut v = vec![row(t!("Padrão do sistema"), if app.cfg.saida.is_empty() && !app.output.is_empty() { app.output.clone() } else { String::new() }, Some(app.cfg.saida.is_empty()))];
            for d in &app.devices {
                v.push(row(d.clone(), "", Some(app.cfg.saida == *d)));
            }
            if let Some(e) = &app.output_error {
                notes.push(tf!("Erro na saída: {}", e));
            }
            v
        }
        7 => {
            let v = keys::linhas()
                .into_iter()
                .map(|l| match l {
                    Linha::Restaurar => row(t!("↺ Restaurar padrões"), t!("todas as teclas"), None),
                    Linha::Titulo(t) => {
                        let mut r = row(spaced(&t.nome().to_uppercase()), "", None);
                        r.dim = true;
                        r
                    }
                    Linha::Funcao(a) => row(a.nome(), app.keys.all_labels(a), None),
                })
                .collect();
            notes.push(tf!("Enter troca a tecla principal · {} volta ao padrão.", app.keys.label(Action::Remover)));
            v
        }
        _ => {
            let mut v = vec![row(t!("Instalar o que falta"), if app.report.installable().is_empty() { t!("nada a instalar") } else { "" }, None), row(t!("Ver a tela de compatibilidade"), "", None)];
            for (what, state, ok, change) in app.report.lines() {
                let mut r = row(format!("{} {}", if ok { "✓" } else { "✗" }, crate::lingua::t(&what)), state, None);
                r.dim = true;
                v.push(r);
                if !change.is_empty() {
                    let mut r2 = row(format!("    {change}"), "", None);
                    r2.dim = true;
                    v.push(r2);
                }
            }
            notes.push(tf!("Sidera Música TUI {} · capa: {}", env!("CARGO_PKG_VERSION"), app.report.image.nome()));
            notes.push(tf!("Config: {}", util::tilde(&crate::config::path())));
            notes.push(tf!("Dados: {}  ·  Cache: {}", util::tilde(&util::data_dir()), util::tilde(&util::cache_dir())));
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
    let inner = panel(f.buffer_mut(), lr, &p, Some(t!("Configurações")), true, app.set_focus == Focus::Left);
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
        put(buf, line.x + 1, y, line.width, crate::lingua::t(s), if i == app.set_section { fg(theme::WHITE).add_modifier(Modifier::BOLD) } else { fg(theme::TEXT) });
        app.hits.push((line, Hit::SetSection(i)));
    }
    let rr = Rect { x: lr.right() + 1, y: b.y, width: b.right().saturating_sub(lr.right() + 1), height: b.height };
    let inner = panel(f.buffer_mut(), rr, &p, None, false, app.set_focus == Focus::Right);
    let buf = f.buffer_mut();
    put(buf, inner.x, inner.y, inner.width, &format!("{}  ✧", spaced(&crate::lingua::t(SETTINGS[app.set_section]).to_uppercase())), fg(theme::MUTED));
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
    let inner = panel(f.buffer_mut(), b, &p, Some(t!("Ajuda · todas as teclas")), true, true);
    // (tecla, texto, extras); sem tecla e com texto = título do grupo
    type L = (String, String, String);
    let title = |t: &str| (String::new(), t.to_string(), String::new());
    let mut groups: Vec<Vec<L>> = vec![];
    for (ap, nome) in [(keys::Apoio::Nenhum, t!("SEM MODIFICADOR")), (keys::Apoio::Shift, t!("COM SHIFT")), (keys::Apoio::Ctrl, t!("COM CTRL")), (keys::Apoio::Alt, t!("COM ALT"))] {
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
        title(t!("NO EQUALIZADOR")),
        row("← →".into(), t!("Escolher a banda")),
        row("↑ ↓".into(), t!("Mudar 1 dB")),
        row(l(Action::PaginaCima), t!("Mudar 3 dB (e com ↓)")),
        row(l(Action::Tocar), t!("Ligar / desligar")),
        row(l(Action::AbaSeguinte), t!("Próxima predefinição")),
        row(l(Action::Remover), t!("Zerar a banda")),
        row(l(Action::SalvarFila), t!("Salvar como predefinição nova")),
        row(l(Action::LimparFila), t!("Excluir a predefinição salva")),
    ]);
    groups.push(vec![
        title(t!("EM JANELAS E LISTAS DE ESCOLHA")),
        row("Enter".into(), t!("Confirmar")),
        row("H  ←".into(), t!("Cancelar (com texto, só ←)")),
        row(t!("Ctrl+H").into(), t!("Apagar uma letra (Ctrl+X apaga tudo)")),
        row("→".into(), t!("Completar o nome de uma pasta")),
    ]);
    groups.push(vec![
        title(t!("TOCANDO AGORA · CENTRALIZADO")),
        row(l(Action::PainelFila), t!("Abrir / fechar o painel")),
        row(l(Action::AbaSeguinte), t!("Trocar entre Fila e Playlists")),
        row("↑ ↓".into(), t!("Escolher a música ou a playlist")),
        row(l(Action::Tocar), t!("Tocar a música / ▶ ouvir a playlist")),
    ]);
    groups.push(vec![
        title(t!("COM A LETRA ABERTA")),
        row("↑ ↓".into(), t!("Escolher uma linha")),
        row(l(Action::Tocar), t!("Pular para o trecho")),
        row(l(Action::Remover), t!("Remover a letra escolhida no app")),
    ]);
    groups.push(vec![
        title(t!("MOUSE")),
        row(t!("clique").into(), t!("Abas, itens, botões, tempo, volume, letra, layout")),
        row(t!("2 cliques").into(), t!("Tocar o item")),
        row(t!("rodinha").into(), t!("Rolar as listas")),
        row("F9".into(), t!("Trocar qualquer tecla em Teclas")),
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
