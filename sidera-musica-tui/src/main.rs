// Sidera Música TUI — versão de terminal do player do Sidera (um produto EduNasc).
#[macro_use]
mod lingua;
mod app;
mod audio;
mod compat;
mod config;
mod input;
mod keys;
mod libview;
mod library;
mod lyrics;
mod mpris;
mod network;
mod playlists;
mod queue;
mod sleep;
mod stats;
mod tags;
mod theme;
mod ui;
mod util;

use crossterm::event::{
    self, DisableMouseCapture, EnableMouseCapture, Event, KeyEventKind, KeyboardEnhancementFlags, PopKeyboardEnhancementFlags,
    PushKeyboardEnhancementFlags,
};
use crossterm::execute;
use crossterm::terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode, supports_keyboard_enhancement};
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;
use ratatui_image::picker::{Picker, ProtocolType};
use std::io::{Write, stdout};
use std::os::fd::AsRawFd;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

const AJUDA: &str = n!("Sidera Música TUI — o player de música do Sidera no terminal

Uso:
  sidera-musica-tui                abre o player
  sidera-musica-tui --diagnostico  confere o terminal (cores, UTF-8, capa, símbolos, tamanho)
  sidera-musica-tui --versao       mostra a versão
  sidera-musica-tui --ajuda        esta ajuda

Dentro do app, ? (ou F1) mostra todas as teclas e Alt+Espaço abre a paleta de comandos.");

fn term_size() -> (u16, u16) {
    crossterm::terminal::size().unwrap_or((80, 24))
}

fn image_kind(p: &Option<Picker>) -> compat::Image {
    match p.as_ref().map(|p| p.protocol_type()) {
        Some(ProtocolType::Kitty) => compat::Image::Kitty,
        Some(ProtocolType::Sixel) => compat::Image::Sixel,
        Some(ProtocolType::Iterm2) => compat::Image::Iterm2,
        Some(ProtocolType::Halfblocks) => compat::Image::Blocos,
        None => compat::Image::Nenhuma,
    }
}

/// Descobre o protocolo de imagem do terminal (Kitty → Sixel → iTerm2 → meio-blocos).
fn detect_picker() -> Option<Picker> {
    if std::env::var("TERM").map(|t| t == "linux").unwrap_or(false) {
        return None;
    }
    let _ = enable_raw_mode();
    let p = Picker::from_query_stdio().ok().unwrap_or_else(Picker::halfblocks);
    let _ = disable_raw_mode();
    Some(p)
}

/// Um app só: outro terminal com o player aberto ganha o aviso e sai.
fn single_instance() -> Option<std::fs::File> {
    let path = util::runtime_dir().join("sidera-musica-tui.lock");
    let f = std::fs::OpenOptions::new().create(true).truncate(false).write(true).open(&path).ok()?;
    let r = unsafe { libc::flock(f.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) };
    if r != 0 {
        return None;
    }
    Some(f)
}

/// O terminal tem o teclado avançado (protocolo do Kitty)? Sem ele, Ctrl + , . ; não chegam.
static TECLADO: AtomicBool = AtomicBool::new(false);

fn detect_keyboard() -> bool {
    let ok = std::env::var("TERM").map(|t| t != "linux").unwrap_or(true) && supports_keyboard_enhancement().unwrap_or(false);
    TECLADO.store(ok, Ordering::Relaxed);
    ok
}

fn restore() {
    if TECLADO.load(Ordering::Relaxed) {
        let _ = execute!(stdout(), PopKeyboardEnhancementFlags);
    }
    let _ = disable_raw_mode();
    let _ = execute!(stdout(), DisableMouseCapture, LeaveAlternateScreen, crossterm::cursor::Show);
}

fn setup() -> std::io::Result<Terminal<CrosstermBackend<std::io::Stdout>>> {
    enable_raw_mode()?;
    execute!(stdout(), EnterAlternateScreen, EnableMouseCapture, crossterm::cursor::Hide)?;
    if TECLADO.load(Ordering::Relaxed) {
        execute!(stdout(), PushKeyboardEnhancementFlags(KeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES))?;
    }
    Terminal::new(CrosstermBackend::new(stdout()))
}

/// O terminal desenha texto em tamanho dobrado (OSC 66, Kitty 0.40 ou mais novo)? Escreve um espaço
/// dobrado e vê se o cursor andou duas colunas. Só pergunta a quem tem o teclado avançado.
fn detect_texto_grande() -> bool {
    if !TECLADO.load(Ordering::Relaxed) {
        return false;
    }
    let _ = execute!(stdout(), crossterm::cursor::MoveTo(0, 0), crossterm::style::Print("\x1b]66;s=2; \x1b\\"));
    let ok = crossterm::cursor::position().map(|p| p.0 == 2).unwrap_or(false);
    let _ = execute!(stdout(), crossterm::terminal::Clear(crossterm::terminal::ClearType::All));
    ok
}

fn main() {
    lingua::usar(&config::Config::idioma_salvo());
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| matches!(a.as_str(), "--ajuda" | "--help" | "-h")) {
        println!("{}", lingua::t(AJUDA));
        return;
    }
    if args.iter().any(|a| matches!(a.as_str(), "--versao" | "--version" | "-V")) {
        println!("{}", format!("sidera-musica-tui {}", env!("CARGO_PKG_VERSION")));
        return;
    }
    if args.iter().any(|a| matches!(a.as_str(), "--diagnostico" | "--diagnóstico")) {
        let picker = detect_picker();
        let kb = detect_keyboard();
        let (c, r) = term_size();
        let rep = compat::Report::gather(image_kind(&picker), kb, c, r, true);
        std::process::exit(compat::print_diagnostic(&rep));
    }
    if let Some(a) = args.first() {
        eprintln!("{}", tf!("Opção desconhecida: {}\n\n{}", a, lingua::t(AJUDA)));
        std::process::exit(2);
    }
    let Some(_lock) = single_instance() else {
        println!("{}", t!("✦ O Sidera Música TUI já está aberto em outro terminal."));
        println!("{}", t!("  Use aquele terminal, o painel do sistema ou o playerctl para controlá-lo."));
        return;
    };
    let _ = std::fs::create_dir_all(util::config_dir());
    let _ = std::fs::create_dir_all(util::covers_dir());

    // terminal: protocolo de imagem e o que ele suporta
    let picker = detect_picker();
    let kb = detect_keyboard();
    let (c, r) = term_size();
    let report = compat::Report::gather(image_kind(&picker), kb, c, r, false);
    let mut covers = ui::Covers::new(if report.tty { None } else { picker.clone() });

    let prev = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        restore();
        prev(info);
    }));

    let mut terminal = match setup() {
        Ok(t) => t,
        Err(e) => {
            restore();
            eprintln!("{}", tf!("Não foi possível abrir o terminal: {}", e));
            std::process::exit(1);
        }
    };
    let grande = detect_texto_grande();
    let mut app = app::App::new(report);
    app.texto_grande = grande;

    loop {
        app.tick();
        if app.quit {
            break;
        }
        if let Some(deps) = app.install_request.take() {
            // sai da tela do app: o sudo pede a senha no próprio terminal
            restore();
            let log = compat::install(&deps);
            println!();
            for l in &log {
                println!("  • {l}");
            }
            print!("{}", t!("\n  Pressione Enter para voltar ao Sidera Música… "));
            let _ = stdout().flush();
            let mut s = String::new();
            let _ = std::io::stdin().read_line(&mut s);
            terminal = match setup() {
                Ok(t) => t,
                Err(_) => break,
            };
            let _ = terminal.clear();
            let (c, r) = term_size();
            let rep = compat::Report::gather(image_kind(&picker), kb, c, r, false);
            let still = rep.installable();
            app.after_install(rep);
            if still.is_empty() && app.gate.is_some() {
                app.gate = None;
            }
            app.toast(log.join(" · "));
        }
        if terminal.draw(|f| ui::draw(&mut app, &mut covers, f)).is_err() {
            break;
        }
        let timeout = if app.is_playing() || app.toast.is_some() { Duration::from_millis(33) } else { Duration::from_millis(200) };
        if event::poll(timeout).unwrap_or(false) {
            // junta os eventos que chegaram juntos (rolagem rápida, digitação)
            loop {
                match event::read() {
                    Ok(Event::Key(k)) if k.kind != KeyEventKind::Release => app.on_key(k),
                    Ok(Event::Mouse(m)) => app.on_mouse(m),
                    Ok(Event::Resize(c, r)) => {
                        app.report.cols = c;
                        app.report.rows = r;
                    }
                    _ => {}
                }
                if app.quit || !event::poll(Duration::ZERO).unwrap_or(false) {
                    break;
                }
            }
        }
    }
    app.on_exit();
    restore();
}
