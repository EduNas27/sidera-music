// Compatibilidade do terminal (cores, UTF-8, imagem, símbolos, tamanho, console) e dependências.
use crate::theme::{ColorDepth, Render};
use crate::util;
use std::collections::HashSet;
use std::process::Command;

/// Símbolos que o visual usa e que nem toda fonte tem.
pub const SYMBOLS: &[char] = &['✦', '✧', '◉', '◎', '▁', '▂', '▃', '▅', '▇', '⏮', '⏸', '⏭', '♥', '◖', '◗', '⇄', '↻', '♫', '▤', '◆', '①', '☾'];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Image {
    Kitty,
    Sixel,
    Iterm2,
    Blocos,
    Nenhuma,
}
impl Image {
    pub fn nome(self) -> &'static str {
        match self {
            Image::Kitty => t!("protocolo do Kitty"),
            Image::Sixel => "Sixel",
            Image::Iterm2 => t!("protocolo do iTerm2"),
            Image::Blocos => t!("meio-blocos coloridos"),
            Image::Nenhuma => t!("sem capa"),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Report {
    pub term: String,
    pub tty: bool,
    pub truecolor: bool,
    pub utf8: bool,
    pub image: Image,
    /// teclado avançado (protocolo do Kitty)
    pub keyboard: bool,
    /// None = não deu para checar (sem fc-list)
    pub missing_symbols: Option<Vec<char>>,
    pub cols: u16,
    pub rows: u16,
    pub has_fclist: bool,
    pub has_gio: bool,
    pub has_secret: bool,
    pub audio_devices: Vec<String>,
    pub pkg: Option<Pkg>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pkg {
    Dnf,
    Pacman,
    Zypper,
    Apt,
}
impl Pkg {
    pub fn detect() -> Option<Pkg> {
        [("dnf", Pkg::Dnf), ("pacman", Pkg::Pacman), ("zypper", Pkg::Zypper), ("apt-get", Pkg::Apt)]
            .into_iter()
            .find(|(c, _)| util::has_cmd(c))
            .map(|(_, p)| p)
    }
    pub fn name(self) -> &'static str {
        match self {
            Pkg::Dnf => "dnf",
            Pkg::Pacman => "pacman",
            Pkg::Zypper => "zypper",
            Pkg::Apt => "apt",
        }
    }
    /// Pacotes de cada dependência neste gerenciador.
    pub fn packages(self, d: Dep) -> &'static [&'static str] {
        use Dep::*;
        use Pkg::*;
        match (self, d) {
            (Dnf, Fonte) => &["google-noto-sans-symbols2-fonts", "google-noto-sans-symbols-fonts"],
            (Pacman, Fonte) => &["noto-fonts"],
            (Zypper, Fonte) => &["google-noto-sans-symbols2-fonts", "google-noto-sans-symbols-fonts"],
            (Apt, Fonte) => &["fonts-noto-core"],
            (_, Fontconfig) => &["fontconfig"],
            (Dnf, Rede) => &["gvfs", "gvfs-smb", "gvfs-fuse"],
            (Pacman, Rede) => &["gvfs", "gvfs-smb"],
            (Zypper, Rede) => &["gvfs", "gvfs-backend-samba"],
            (Apt, Rede) => &["gvfs-backends", "gvfs-fuse"],
            (Dnf, Chaveiro) => &["libsecret"],
            (Pacman, Chaveiro) => &["libsecret"],
            (Zypper, Chaveiro) => &["secret-tool"],
            (Apt, Chaveiro) => &["libsecret-tools"],
        }
    }
    pub fn command(self, pkgs: &[&str]) -> Vec<String> {
        let mut v: Vec<String> = match self {
            Pkg::Dnf => vec!["sudo", "dnf", "install", "-y"],
            Pkg::Pacman => vec!["sudo", "pacman", "-S", "--needed", "--noconfirm"],
            Pkg::Zypper => vec!["sudo", "zypper", "--non-interactive", "install"],
            Pkg::Apt => vec!["sudo", "apt-get", "install", "-y"],
        }
        .into_iter()
        .map(String::from)
        .collect();
        v.extend(pkgs.iter().map(|s| s.to_string()));
        v
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dep {
    Fonte,
    Fontconfig,
    Rede,
    Chaveiro,
}
impl Dep {
    pub fn nome(self) -> &'static str {
        match self {
            Dep::Fonte => t!("fonte com os símbolos (Noto Sans Symbols 2)"),
            Dep::Fontconfig => t!("fontconfig (fc-list), para checar os símbolos"),
            Dep::Rede => t!("GVFS com Samba, para PCs da rede"),
            Dep::Chaveiro => t!("libsecret (secret-tool), para lembrar senhas"),
        }
    }
}

pub fn env_utf8() -> bool {
    for k in ["LC_ALL", "LC_CTYPE", "LANG"] {
        if let Ok(v) = std::env::var(k) {
            if !v.is_empty() {
                let v = v.to_ascii_lowercase();
                return v.contains("utf-8") || v.contains("utf8");
            }
        }
    }
    false
}

pub fn env_truecolor() -> bool {
    let ct = std::env::var("COLORTERM").unwrap_or_default().to_ascii_lowercase();
    if ct == "truecolor" || ct == "24bit" {
        return true;
    }
    let t = std::env::var("TERM").unwrap_or_default();
    t.ends_with("-direct")
}

/// Quais símbolos nenhuma fonte instalada cobre (fc-list ':charset=XXXX').
pub fn missing_symbols() -> Option<Vec<char>> {
    if !util::has_cmd("fc-list") {
        return None;
    }
    let mut out = vec![];
    for &c in SYMBOLS {
        let q = format!(":charset={:x}", c as u32);
        let ok = Command::new("fc-list")
            .args([q.as_str(), "family"])
            .output()
            .map(|o| !String::from_utf8_lossy(&o.stdout).trim().is_empty())
            .unwrap_or(true);
        if !ok {
            out.push(c);
        }
    }
    Some(out)
}

impl Report {
    pub fn gather(image: Image, keyboard: bool, cols: u16, rows: u16, with_devices: bool) -> Report {
        let term = std::env::var("TERM").unwrap_or_default();
        let tty = term == "linux";
        Report {
            tty,
            truecolor: !tty && env_truecolor(),
            utf8: env_utf8(),
            image: if tty { Image::Nenhuma } else { image },
            keyboard: keyboard && !tty,
            missing_symbols: if tty { Some(vec![]) } else { missing_symbols() },
            cols,
            rows,
            has_fclist: util::has_cmd("fc-list"),
            has_gio: util::has_cmd("gio"),
            has_secret: util::has_cmd("secret-tool"),
            audio_devices: if with_devices { crate::audio::list_devices() } else { vec![] },
            pkg: Pkg::detect(),
            term,
        }
    }

    pub fn render(&self) -> Render {
        Render {
            depth: if self.tty {
                ColorDepth::C16
            } else if self.truecolor {
                ColorDepth::True
            } else {
                ColorDepth::C256
            },
            ascii: self.tty || !self.utf8,
            utf8: self.utf8,
            missing: self.missing_symbols.clone().unwrap_or_default().into_iter().collect::<HashSet<_>>(),
        }
    }

    /// Linhas do diagnóstico: (o quê, situação, ok?, o que muda).
    pub fn lines(&self) -> Vec<(String, String, bool, String)> {
        let mut v = vec![];
        v.push((
            n!("Cores completas (24 bits)").into(),
            if self.tty { t!("console sem interface").into() } else if self.truecolor { t!("sim (COLORTERM)").into() } else { t!("não detectadas").into() },
            self.truecolor,
            if self.tty { t!("Usa as 16 cores do console.").into() } else if self.truecolor { String::new() } else { t!("Usa a paleta de 256 cores: os degradês ficam em degraus.").into() },
        ));
        v.push((
            "UTF-8".into(),
            if self.utf8 { t!("sim").into() } else { t!("não (LANG/LC_ALL)").into() },
            self.utf8,
            if self.utf8 { String::new() } else { t!("Os símbolos viram ASCII (* + o < >).").into() },
        ));
        v.push((
            n!("Imagem da capa").into(),
            self.image.nome().into(),
            matches!(self.image, Image::Kitty | Image::Sixel | Image::Iterm2),
            match self.image {
                Image::Blocos => t!("A capa aparece em meio-blocos coloridos (menos nítida).").into(),
                Image::Nenhuma => t!("Sem capa no console.").into(),
                _ => String::new(),
            },
        ));
        let (sim, ok, muda) = match &self.missing_symbols {
            None => (t!("não deu para checar (falta o fc-list)").to_string(), false, t!("Instale o fontconfig para checar.").to_string()),
            Some(m) if m.is_empty() => (t!("todos cobertos").into(), true, String::new()),
            Some(m) => (
                tf!("faltam {}", m.iter().map(|c| c.to_string()).collect::<Vec<_>>().join(" ")),
                false,
                t!("Esses símbolos usam substitutos até a fonte ser instalada.").into(),
            ),
        };
        v.push((n!("Símbolos (✦ ◉ ▁▂▃ ⏮ ⏸ ⏭ ♥ ◖ ◗)").into(), sim, ok, muda));
        v.push((
            n!("Teclado avançado (Ctrl + , . ;)").into(),
            if self.keyboard { t!("sim (protocolo do Kitty)").into() } else { t!("não").into() },
            self.keyboard,
            if self.keyboard {
                String::new()
            } else if self.tty {
                t!("Não chegam: Ctrl + , . ; e Ctrl, Shift ou Alt com as setas. Use Alt+Espaço (paleta), as F e + − no volume.").into()
            } else {
                t!("Não chegam: Ctrl + , . ; (velocidade). Use Alt+Espaço (paleta) ou F9 › Velocidade.").into()
            },
        ));
        let size_ok = self.cols >= 100 && self.rows >= 30;
        v.push((
            n!("Tamanho").into(),
            format!("{}×{}", self.cols, self.rows),
            size_ok,
            if self.cols < 60 || self.rows < 20 {
                t!("Abaixo de 60×20: só o modo compacto (as telas pedem pelo menos 60×20).").into()
            } else if !size_ok {
                t!("Abaixo de 100×30: abre no modo compacto (Alt+M mostra as telas).").into()
            } else {
                String::new()
            },
        ));
        v.push((
            n!("Console sem interface (TTY)").into(),
            if self.tty { tf!("sim (TERM={})", self.term) } else { tf!("não (TERM={})", self.term) },
            !self.tty,
            if self.tty { t!("Modo simples: 16 cores, ASCII e sem capa.").into() } else { String::new() },
        ));
        v
    }

    /// O que dá para instalar agora (obrigatório para o visual completo).
    pub fn installable(&self) -> Vec<Dep> {
        let mut v = vec![];
        if self.tty {
            return v;
        }
        if !self.has_fclist {
            v.push(Dep::Fontconfig);
        }
        if self.missing_symbols.as_ref().map(|m| !m.is_empty()).unwrap_or(false) {
            v.push(Dep::Fonte);
        }
        v
    }

    /// Algo que mereça a tela de aviso antes de abrir o player?
    pub fn problems(&self) -> Vec<String> {
        self.lines().into_iter().filter(|l| !l.2 && !l.3.is_empty()).map(|l| l.0).collect()
    }
    /// Identifica o conjunto de faltas (para lembrar a escolha "continuar assim").
    pub fn signature(&self) -> String {
        let mut p = self.problems();
        p.retain(|x| x != "Tamanho" && !x.starts_with("Teclado avançado"));
        p.join(";")
    }
}

/// Baixa a fonte de símbolos para ~/.local/share/fonts (sem sudo), quando não há pacote.
pub fn download_font() -> Result<String, String> {
    let dir = util::home().join(".local/share/fonts");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let dest = dir.join("NotoSansSymbols2-Regular.ttf");
    let url = "https://github.com/notofonts/symbols/raw/main/fonts/NotoSansSymbols2/full/ttf/NotoSansSymbols2-Regular.ttf";
    let ok = if util::has_cmd("curl") {
        Command::new("curl").args(["-fsSL", "-o"]).arg(&dest).arg(url).status().map(|s| s.success()).unwrap_or(false)
    } else if util::has_cmd("wget") {
        Command::new("wget").args(["-q", "-O"]).arg(&dest).arg(url).status().map(|s| s.success()).unwrap_or(false)
    } else {
        return Err(t!("Sem curl nem wget para baixar a fonte.").into());
    };
    if !ok {
        let _ = std::fs::remove_file(&dest);
        return Err(t!("Não foi possível baixar a fonte.").into());
    }
    let _ = Command::new("fc-cache").arg("-f").arg(&dir).status();
    Ok(tf!("Fonte salva em {}", util::tilde(&dest)))
}

/// Instala as dependências pedidas. Roda no terminal "de verdade" (fora da tela do app):
/// o usuário digita a senha do sudo ali mesmo; o app nunca guarda nem digita senha.
pub fn install(deps: &[Dep]) -> Vec<String> {
    let mut log = vec![];
    let pkg = Pkg::detect();
    let mut pkgs: Vec<&str> = vec![];
    let mut font_by_download = false;
    for d in deps {
        match pkg {
            Some(p) => pkgs.extend(p.packages(*d)),
            None if *d == Dep::Fonte => font_by_download = true,
            None => log.push(tf!("Sem gerenciador de pacotes conhecido para instalar: {}", d.nome())),
        }
    }
    if let Some(p) = pkg {
        if !pkgs.is_empty() {
            let cmd = p.command(&pkgs);
            println!("{}", t!("\n  ✦ Sidera Música — instalando o que falta\n"));
            println!("{}", tf!("  Comando: {}\n", cmd.join(" ")));
            println!("{}", t!("  O sudo vai pedir a sua senha aqui no terminal.\n"));
            let ok = Command::new(&cmd[0]).args(&cmd[1..]).status().map(|s| s.success()).unwrap_or(false);
            if ok {
                log.push(tf!("Instalado: {}", pkgs.join(", ")));
            } else {
                log.push(tf!("A instalação não terminou ({}).", pkgs.join(", ")));
                if deps.contains(&Dep::Fonte) {
                    font_by_download = true;
                }
            }
        }
    }
    if font_by_download {
        match download_font() {
            Ok(m) => log.push(m),
            Err(e) => log.push(e),
        }
    }
    if deps.contains(&Dep::Fonte) && util::has_cmd("fc-cache") {
        let _ = Command::new("fc-cache").arg("-f").status();
    }
    log
}

/// `sidera-musica-tui --diagnostico`
pub fn print_diagnostic(r: &Report) -> i32 {
    let utf = r.utf8 && !r.tty;
    let (ok, bad, star) = if utf { ("✓", "✗", "✦") } else { ("ok", "!!", "*") };
    println!("{}", tf!("{} Sidera Música TUI {} — diagnóstico do terminal\n", star, env!("CARGO_PKG_VERSION")));
    let mut problems = 0;
    for (what, state, good, change) in r.lines() {
        let mark = if good { ok } else { bad };
        if !good && !change.is_empty() {
            problems += 1;
        }
        println!("  {mark} {}: {state}", crate::lingua::t(&what));
        if !change.is_empty() {
            println!("      → {change}");
        }
    }
    println!();
    println!("{}", tf!("  Saídas de áudio: {}", if r.audio_devices.is_empty() { t!("nenhuma encontrada").into() } else { r.audio_devices.join(", ") }));
    println!("{}", tf!("  PCs da rede (gio/GVFS): {}", if r.has_gio { t!("disponível") } else { t!("não instalado (só é preciso para PCs da rede)") }));
    println!("{}", tf!("  Chaveiro (secret-tool): {}", if r.has_secret { t!("disponível") } else { t!("não instalado (só é preciso para lembrar senhas)") }));
    println!("{}", tf!("  Gerenciador de pacotes: {}", r.pkg.map(|p| p.name()).unwrap_or(t!("não encontrado"))));
    let inst = r.installable();
    if !inst.is_empty() {
        println!();
        println!("{}", tf!("  Dá para instalar: {}", inst.iter().map(|d| d.nome()).collect::<Vec<_>>().join("; ")));
        if let Some(p) = r.pkg {
            let pk: Vec<&str> = inst.iter().flat_map(|d| p.packages(*d).iter().copied()).collect();
            println!("{}", tf!("  Comando: {}", p.command(&pk).join(" ")));
        }
        println!("{}", t!("  (abra o app e escolha [A] na tela de aviso, ou use F9 › Sobre)"));
    }
    println!();
    if problems == 0 {
        println!("{}", t!("  Tudo certo para o visual completo."));
    } else {
        println!("{}", tf!("  {} item(ns) com limitação.", problems));
    }
    if problems == 0 { 0 } else { 1 }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn comandos_por_distro() {
        assert_eq!(Pkg::Dnf.command(Pkg::Dnf.packages(Dep::Fonte)).join(" "), "sudo dnf install -y google-noto-sans-symbols2-fonts google-noto-sans-symbols-fonts");
        assert_eq!(Pkg::Pacman.command(Pkg::Pacman.packages(Dep::Rede)).join(" "), "sudo pacman -S --needed --noconfirm gvfs gvfs-smb");
        assert!(Pkg::Apt.packages(Dep::Chaveiro).contains(&"libsecret-tools"));
    }
}
