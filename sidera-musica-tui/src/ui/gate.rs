// Tela de aviso de compatibilidade, antes de abrir o player.
use super::widgets::*;
use crate::app::App;
use crate::theme;
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::Modifier;

pub fn draw(app: &mut App, f: &mut Frame) {
    let p = app.palette;
    let a = f.area();
    let lines = app.report.lines();
    let h = (lines.len() as u16 * 2 + 16).min(a.height.saturating_sub(2));
    let w = 92.min(a.width.saturating_sub(4));
    let r = Rect { x: a.x + (a.width - w) / 2, y: a.y + (a.height - h) / 2, width: w, height: h };
    let inner = panel(f.buffer_mut(), r, &p, None, true, true);
    let buf = f.buffer_mut();
    let mut y = inner.y;
    put_grad(buf, inner.x, y, inner.width, "✦ SIDERA  música", |t| p.grad3(t), true);
    y += 2;
    put(buf, inner.x, y, inner.width, t!("Este terminal não tem tudo o que o visual completo usa."), fg(theme::TEXT).add_modifier(Modifier::BOLD));
    y += 1;
    put(buf, inner.x, y, inner.width, t!("O player funciona assim mesmo; veja o que muda:"), fg(theme::MUTED));
    y += 2;
    for (what, state, ok, change) in lines {
        if y + 1 >= inner.bottom().saturating_sub(4) {
            break;
        }
        let mark = if ok { "✓" } else { "✗" };
        put(buf, inner.x, y, 2, mark, fg(if ok { p.accent.mix(theme::WHITE, 0.3) } else { theme::PINK }));
        let ww = put(buf, inner.x + 2, y, 36, crate::lingua::t(&what), fg(theme::TEXT));
        put(buf, inner.x + 2 + ww.max(34) + 1, y, inner.width.saturating_sub(40), &state, fg(theme::MUTED));
        y += 1;
        if !change.is_empty() {
            put(buf, inner.x + 4, y, inner.width - 4, &format!("→ {change}"), fg(theme::DIM));
            y += 1;
        }
    }
    let inst = app.report.installable();
    let by = inner.bottom().saturating_sub(3);
    if !inst.is_empty() {
        let pk = app.report.pkg;
        let txt = match pk {
            Some(pm) => {
                let pkgs: Vec<&str> = inst.iter().flat_map(|d| pm.packages(*d).iter().copied()).collect();
                tf!("[A] instala com {}: {}", pm.name(), pkgs.join(" "))
            }
            None => t!("[A] baixa a fonte de símbolos para ~/.local/share/fonts (sem sudo)").into(),
        };
        put(buf, inner.x, by - 1, inner.width, &txt, fg(theme::MUTED));
    }
    let mut x = inner.x;
    let yb = by + 1;
    if !inst.is_empty() {
        x += keycap(buf, x, yb, "A", &p);
        x += put(buf, x + 1, yb, 34, t!("instalar o que falta"), fg(theme::TEXT)) + 4;
    }
    x += keycap(buf, x, yb, "C", &p);
    x += put(buf, x + 1, yb, 30, t!("continuar assim"), fg(theme::TEXT)) + 4;
    x += keycap(buf, x, yb, "S", &p);
    put(buf, x + 1, yb, 12, t!("sair"), fg(theme::TEXT));
    let note = t!("A escolha fica lembrada; a situação aparece também em F9 › Sobre.");
    if yb + 1 < r.bottom() {
        put(buf, inner.x, yb + 1, inner.width, note, fg(theme::DIM));
    }
}
