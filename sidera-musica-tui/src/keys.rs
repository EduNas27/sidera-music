// Teclas: funções do app, mapa padrão (só a parte de baixo do teclado ABNT2, mais as F e algumas
// antigas como extra) e troca de teclas em F9.
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Action {
    Cima,
    Baixo,
    Fechar,
    Abrir,
    Inicio,
    Fim,
    PaginaCima,
    PaginaBaixo,
    Tocar,
    TocarPausar,
    DoInicio,
    Continuar,
    Parar,
    Proxima,
    Anterior,
    Voltar10,
    Avancar10,
    Voltar60,
    Avancar60,
    VolumeMais,
    VolumeMenos,
    Mudo,
    VelocidadeMais,
    VelocidadeMenos,
    VelocidadeNormal,
    Favoritar,
    SoFavoritas,
    PorNaFila,
    TocarASeguir,
    LimparFila,
    SalvarFila,
    Desfazer,
    IrParaAtual,
    AbrirAlbum,
    FiltrarBiblioteca,
    AbaSeguinte,
    AbaAnterior,
    Sair,
    Visualizador,
    VisualizadorLigado,
    CorDaCapa,
    Letra,
    EscolherLetra,
    EditarTags,
    AtualizarBiblioteca,
    SubirItem,
    DescerItem,
    Remover,
    AdicionarPlaylist,
    NovaPlaylist,
    ImportarPlaylist,
    ExportarPlaylist,
    Aleatorio,
    Repetir,
    Paleta,
    Timer,
    Fila,
    Biblioteca,
    TocandoAgora,
    Busca,
    Playlists,
    Estatisticas,
    Equalizador,
    Configuracoes,
    Ajuda,
    TelaAnterior,
    TelaSeguinte,
    MiniPlayer,
    ProximoLayout,
    PainelFila,
}

/// Tipo da função: dá a cor no desenho do teclado e o grupo em F9 › Teclas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tipo {
    Reproducao,
    Navegacao,
    Lista,
    Tela,
}
impl Tipo {
    pub const TODOS: [Tipo; 4] = [Tipo::Reproducao, Tipo::Navegacao, Tipo::Lista, Tipo::Tela];
    pub fn nome(self) -> &'static str {
        match self {
            Tipo::Reproducao => t!("Reprodução"),
            Tipo::Navegacao => t!("Navegação"),
            Tipo::Lista => t!("Fila e playlists"),
            Tipo::Tela => t!("Telas e extras"),
        }
    }
}

struct Def {
    a: Action,
    nome: &'static str,
    /// nome de até 6 letras, para o desenho do teclado
    curto: &'static str,
    tipo: Tipo,
    /// a primeira é a principal (sempre na parte de baixo do teclado)
    teclas: &'static [&'static str],
}
const fn d(a: Action, nome: &'static str, curto: &'static str, tipo: Tipo, teclas: &'static [&'static str]) -> Def {
    Def { a, nome, curto, tipo, teclas }
}

use Action::*;
use Tipo::{Lista, Navegacao, Reproducao, Tela};

const DEFS: &[Def] = &[
    d(TocarPausar, n!("Tocar / pausar"), n!("tocar"), Reproducao, &["Space"]),
    d(Anterior, n!("Música anterior"), n!("anter."), Reproducao, &["z"]),
    d(DoInicio, n!("Tocar do início"), n!("início"), Reproducao, &["x"]),
    d(Continuar, n!("Pausar / continuar"), n!("pausar"), Reproducao, &["c"]),
    d(Parar, n!("Parar"), n!("parar"), Reproducao, &["v"]),
    d(Proxima, n!("Próxima música"), n!("próx."), Reproducao, &["b"]),
    d(Voltar10, n!("Voltar 10 s"), "−10 s", Reproducao, &[",", "shift+Left"]),
    d(Avancar10, n!("Avançar 10 s"), "+10 s", Reproducao, &[".", "shift+Right"]),
    d(Voltar60, n!("Voltar 1 minuto"), n!("−1 min"), Reproducao, &["<"]),
    d(Avancar60, n!("Avançar 1 minuto"), n!("+1 min"), Reproducao, &[">"]),
    d(Mudo, n!("Mudo"), n!("mudo"), Reproducao, &["m"]),
    d(VolumeMais, n!("Aumentar o volume"), n!("vol +"), Reproducao, &["ctrl+Up", "+", "="]),
    d(VolumeMenos, n!("Diminuir o volume"), n!("vol −"), Reproducao, &["ctrl+Down", "-"]),
    d(VelocidadeMenos, n!("Diminuir a velocidade"), n!("vel −"), Reproducao, &["ctrl+,"]),
    d(VelocidadeMais, n!("Aumentar a velocidade"), n!("vel +"), Reproducao, &["ctrl+."]),
    d(VelocidadeNormal, n!("Velocidade normal (1×)"), n!("vel 1×"), Reproducao, &["ctrl+;"]),
    d(Aleatorio, n!("Aleatório"), n!("aleat."), Reproducao, &["s"]),
    d(Repetir, n!("Repetir (desligado, tudo, esta música)"), n!("repet."), Reproducao, &["S"]),
    d(Timer, n!("Timer para dormir"), n!("timer"), Reproducao, &["alt+z"]),
    d(Cima, n!("Subir na lista"), n!("subir"), Navegacao, &["k", "Up"]),
    d(Baixo, n!("Descer na lista"), n!("descer"), Navegacao, &["j", "Down"]),
    d(Fechar, n!("Fechar / voltar"), n!("fechar"), Navegacao, &["h", "Left"]),
    d(Abrir, n!("Abrir"), n!("abrir"), Navegacao, &["l", "Right"]),
    d(Tocar, n!("Tocar ou abrir o item"), n!("abrir"), Navegacao, &["Enter"]),
    d(Inicio, n!("Ir ao início da lista"), n!("início"), Navegacao, &["g g", "Home"]),
    d(Fim, n!("Ir ao fim da lista"), n!("fim"), Navegacao, &["G", "End"]),
    d(PaginaCima, n!("Subir uma página"), n!("pág ↑"), Navegacao, &["shift+Up", "PageUp"]),
    d(PaginaBaixo, n!("Descer uma página"), n!("pág ↓"), Navegacao, &["shift+Down", "PageDown"]),
    d(IrParaAtual, n!("Ir para a música que está tocando"), n!("atual"), Navegacao, &["n"]),
    d(AbaSeguinte, n!("Próxima aba interna"), n!("aba"), Navegacao, &[";", "Tab"]),
    d(AbaAnterior, n!("Aba interna anterior"), n!("aba"), Navegacao, &[":", "BackTab"]),
    d(AbrirAlbum, n!("Abrir o álbum da música atual"), n!("álbum"), Navegacao, &["ctrl+a"]),
    d(FiltrarBiblioteca, n!("Filtrar a biblioteca"), n!("filtro"), Navegacao, &["ctrl+f"]),
    d(PorNaFila, n!("Pôr na fila"), n!("fila +"), Lista, &["a"]),
    d(TocarASeguir, n!("Tocar a seguir"), n!("seguir"), Lista, &["A"]),
    d(Remover, n!("Tirar da fila ou da playlist / excluir"), n!("tirar"), Lista, &["d", "Delete"]),
    d(LimparFila, n!("Limpar a fila"), n!("limpar"), Lista, &["D"]),
    d(Desfazer, n!("Desfazer a última remoção ou limpeza"), n!("desfaz"), Lista, &["ctrl+z"]),
    d(SalvarFila, n!("Salvar a fila como playlist"), n!("salvar"), Lista, &["ctrl+s"]),
    d(DescerItem, n!("Mover o item para baixo"), n!("mover↓"), Lista, &["J"]),
    d(SubirItem, n!("Mover o item para cima"), n!("mover↑"), Lista, &["K"]),
    d(AdicionarPlaylist, n!("Adicionar a uma playlist"), n!("playl."), Lista, &["L", "P"]),
    d(NovaPlaylist, n!("Nova playlist"), n!("nova"), Lista, &["ctrl+n", "p"]),
    d(ImportarPlaylist, n!("Importar playlist (M3U8)"), n!("import"), Lista, &["ctrl+b"]),
    d(ExportarPlaylist, n!("Exportar playlist (M3U8)"), n!("export"), Lista, &["ctrl+x"]),
    d(Favoritar, n!("Favoritar / desfavoritar (♥)"), n!("favor."), Lista, &["f"]),
    d(SoFavoritas, n!("Mostrar só as favoritas"), n!("só ♥"), Lista, &["F"]),
    d(Paleta, n!("Paleta de comandos"), n!("paleta"), Tela, &["alt+Space"]),
    d(Letra, n!("Mostrar / esconder a letra"), n!("letra"), Tela, &["ç", "Ç"]),
    d(EscolherLetra, n!("Escolher o arquivo da letra"), n!("letra"), Tela, &["ctrl+k"]),
    d(EditarTags, n!("Editar as informações (música, álbum, playlist)"), n!("editar"), Tela, &["ctrl+g", "e"]),
    d(AtualizarBiblioteca, n!("Atualizar a biblioteca"), n!("atual."), Tela, &["ctrl+l"]),
    d(CorDaCapa, n!("Cor de destaque da capa"), n!("cor"), Tela, &["C", "i"]),
    d(Visualizador, n!("Estilo do visualizador (barras / ondas)"), n!("visual"), Tela, &["V"]),
    d(VisualizadorLigado, n!("Ligar / desligar o visualizador"), n!("visual"), Tela, &["alt+v"]),
    d(MiniPlayer, n!("Modo compacto"), n!("comp."), Tela, &["alt+m", "F10"]),
    d(ProximoLayout, n!("Próximo layout de Tocando agora"), n!("layout"), Tela, &["M"]),
    d(PainelFila, n!("Mostrar fila e playlists (liga / desliga)"), n!("fila"), Tela, &["\\"]),
    d(TelaAnterior, n!("Tela anterior"), n!("tela ←"), Tela, &["alt+Left", "ctrl+Left"]),
    d(TelaSeguinte, n!("Próxima tela"), n!("tela →"), Tela, &["alt+Right", "ctrl+Right"]),
    d(Fila, n!("Tela: Fila"), n!("fila"), Tela, &["alt+f", "F2", "2"]),
    d(Biblioteca, n!("Tela: Biblioteca"), n!("bibl."), Tela, &["alt+b", "F3", "3"]),
    d(TocandoAgora, n!("Tela: Tocando agora"), n!("agora"), Tela, &["alt+a", "F4", "4"]),
    d(Busca, n!("Tela: Busca"), n!("buscar"), Tela, &["/", "F5", "5"]),
    d(Playlists, n!("Tela: Playlists"), n!("playl."), Tela, &["alt+l", "F6", "6"]),
    d(Estatisticas, n!("Tela: Estatísticas"), n!("estat."), Tela, &["alt+h", "F7", "7"]),
    d(Equalizador, n!("Tela: Equalizador"), n!("eq"), Tela, &["alt+g", "F8", "8"]),
    d(Configuracoes, n!("Tela: Configurações"), n!("config"), Tela, &["alt+c", "F9", "9"]),
    d(Ajuda, n!("Tela: Ajuda"), n!("ajuda"), Tela, &["?", "F1", "1"]),
    d(Sair, n!("Sair"), n!("sair"), Tela, &["ctrl+c", "q"]),
];

/// Todas as funções, na ordem da tabela.
pub fn all() -> impl Iterator<Item = Action> {
    DEFS.iter().map(|x| x.a)
}

impl Action {
    fn def(self) -> &'static Def {
        DEFS.iter().find(|x| x.a == self).expect("função sem definição")
    }
    pub fn nome(self) -> &'static str {
        crate::lingua::t(self.def().nome)
    }
    /// o nome em português, para a paleta achar nas duas línguas
    pub fn nome_pt(self) -> &'static str {
        self.def().nome
    }
    pub fn curto(self) -> &'static str {
        crate::lingua::t(self.def().curto)
    }
    pub fn tipo(self) -> Tipo {
        self.def().tipo
    }
    pub fn padrao(self) -> &'static [&'static str] {
        self.def().teclas
    }
}

/// Linha da tela F9 › Teclas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Linha {
    Restaurar,
    Titulo(Tipo),
    Funcao(Action),
}
pub fn linhas() -> Vec<Linha> {
    let mut v = vec![Linha::Restaurar];
    for t in Tipo::TODOS {
        v.push(Linha::Titulo(t));
        v.extend(all().filter(|a| a.tipo() == t).map(Linha::Funcao));
    }
    v
}

/// Com qual tecla de apoio uma tecla é usada (para agrupar a ajuda).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Apoio {
    Nenhum,
    Shift,
    Ctrl,
    Alt,
}
pub fn apoio(key: &str) -> Apoio {
    if key.starts_with("ctrl+") {
        Apoio::Ctrl
    } else if key.starts_with("alt+") {
        Apoio::Alt
    } else if key.starts_with("shift+") || shifted(key).is_some() {
        Apoio::Shift
    } else {
        Apoio::Nenhum
    }
}

/// "S" → "s", ":" → ";" (a tecla que se aperta junto com o Shift no ABNT2).
fn shifted(key: &str) -> Option<String> {
    let mut it = key.chars();
    let (Some(c), None) = (it.next(), it.next()) else { return None };
    match c {
        '<' => Some(",".into()),
        '>' => Some(".".into()),
        ':' => Some(";".into()),
        '?' => Some("/".into()),
        '|' => Some("\\".into()),
        '^' => Some("~".into()),
        c if c.is_uppercase() => Some(c.to_lowercase().collect()),
        _ => None,
    }
}

/// A tecla está na parte de baixo do teclado ABNT2 (linha do Caps, linha do Shift, linha do Espaço
/// e setas)?
#[cfg(test)]
pub fn na_base(key: &str) -> bool {
    key.split(' ').all(|part| {
        let base = match part.rfind('+') {
            Some(i) if i + 1 < part.len() => &part[i + 1..],
            _ => part,
        };
        let base = shifted(base).unwrap_or_else(|| base.to_string());
        const BASE: &[&str] = &[
            "a", "s", "d", "f", "g", "h", "j", "k", "l", "ç", "~", "Enter", "\\", "z", "x", "c", "v", "b", "n", "m", ",", ".", ";",
            "/", "Space", "Left", "Right", "Up", "Down",
        ];
        BASE.contains(&base.as_str())
    })
}

/// Texto canônico de uma tecla: "k", "G", "ctrl+x", "Enter", "F5"...
pub fn key_name(k: &KeyEvent) -> Option<String> {
    let mut prefix = String::new();
    if k.modifiers.contains(KeyModifiers::CONTROL) {
        prefix.push_str("ctrl+");
    }
    if k.modifiers.contains(KeyModifiers::ALT) {
        prefix.push_str("alt+");
    }
    // Shift só conta nas teclas que não são letras (nas letras ele já muda o caractere)
    if k.modifiers.contains(KeyModifiers::SHIFT) && !matches!(k.code, KeyCode::Char(_) | KeyCode::BackTab) {
        prefix.push_str("shift+");
    }
    let base = match k.code {
        KeyCode::Char(' ') => "Space".to_string(),
        KeyCode::Char(c) => {
            if !prefix.is_empty() {
                c.to_lowercase().to_string()
            } else {
                c.to_string()
            }
        }
        KeyCode::Enter => "Enter".into(),
        KeyCode::Tab => "Tab".into(),
        KeyCode::BackTab => "BackTab".into(),
        KeyCode::Backspace => "Backspace".into(),
        KeyCode::Delete => "Delete".into(),
        KeyCode::Insert => "Insert".into(),
        KeyCode::Esc => "Esc".into(),
        KeyCode::Up => "Up".into(),
        KeyCode::Down => "Down".into(),
        KeyCode::Left => "Left".into(),
        KeyCode::Right => "Right".into(),
        KeyCode::Home => "Home".into(),
        KeyCode::End => "End".into(),
        KeyCode::PageUp => "PageUp".into(),
        KeyCode::PageDown => "PageDown".into(),
        KeyCode::F(n) => format!("F{n}"),
        _ => return None,
    };
    Some(prefix + &base)
}

/// Como a tecla aparece na tela (ajuda, rodapé, F9): "Z", "Shift+S", "Ctrl+↑", "?".
pub fn pretty(name: &str) -> String {
    name.split(' ')
        .map(|part| {
            let (pre, base) = match part.rfind('+') {
                Some(i) if i + 1 < part.len() => (&part[..=i], &part[i + 1..]),
                _ => ("", part),
            };
            let pre = pre.replace("ctrl+", "Ctrl+").replace("alt+", "Alt+").replace("shift+", "Shift+");
            let b = match base {
                "Up" => "↑".to_string(),
                "Down" => "↓".into(),
                "Left" => "←".into(),
                "Right" => "→".into(),
                "Space" => t!("Espaço").into(),
                "BackTab" => "Shift+Tab".into(),
                "Delete" => "Del".into(),
                "Backspace" => "⌫".into(),
                "-" => "−".into(),
                "?" => "?".into(),
                other => match shifted(other) {
                    Some(s) if pre.is_empty() => format!("Shift+{}", s.to_uppercase()),
                    _ if other.chars().count() == 1 => other.to_uppercase(),
                    _ => other.to_string(),
                },
            };
            format!("{pre}{b}")
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[derive(Clone, Debug)]
pub struct KeyMap {
    /// tecla → ação (inclui sequências como "g g")
    map: BTreeMap<String, Action>,
    pub bindings: BTreeMap<Action, Vec<String>>,
}

impl KeyMap {
    /// Monta o mapa: primeiro o que está salvo na configuração, depois os padrões das funções que
    /// não estão lá. Uma tecla nunca fica em duas funções.
    pub fn new(saved: &BTreeMap<Action, Vec<String>>) -> Self {
        let mut used = std::collections::HashSet::new();
        let mut bindings: BTreeMap<Action, Vec<String>> = BTreeMap::new();
        for a in all() {
            if let Some(v) = saved.get(&a) {
                let v = v.iter().filter(|k| !k.is_empty() && used.insert(k.to_string())).cloned().collect();
                bindings.insert(a, v);
            }
        }
        for a in all() {
            if !saved.contains_key(&a) {
                let v = a.padrao().iter().map(|s| s.to_string()).filter(|k| used.insert(k.clone())).collect();
                bindings.insert(a, v);
            }
        }
        let mut km = KeyMap { map: BTreeMap::new(), bindings };
        km.rebuild();
        km
    }
    fn rebuild(&mut self) {
        self.map.clear();
        for (a, keys) in &self.bindings {
            for k in keys {
                self.map.entry(k.clone()).or_insert(*a);
            }
        }
    }
    pub fn action(&self, key: &str) -> Option<Action> {
        self.map.get(key).copied()
    }
    /// Alguma sequência começa com esta tecla? (para "g g")
    pub fn is_prefix(&self, key: &str) -> bool {
        self.sequence(key).is_some()
    }
    /// A função de uma sequência que começa com esta tecla ("g" → "g g").
    pub fn sequence(&self, key: &str) -> Option<Action> {
        let p = format!("{key} ");
        self.map.iter().find(|(k, _)| k.starts_with(&p)).map(|(_, a)| *a)
    }
    pub fn keys_of(&self, a: Action) -> &[String] {
        self.bindings.get(&a).map(|v| v.as_slice()).unwrap_or(&[])
    }
    pub fn label(&self, a: Action) -> String {
        self.keys_of(a).first().map(|k| pretty(k)).unwrap_or_else(|| "—".into())
    }
    /// A primeira tecla sem Shift/Ctrl/Alt (no console elas não chegam ao app).
    pub fn label_simple(&self, a: Action) -> String {
        let keys = self.keys_of(a);
        keys.iter()
            .find(|k| !k.contains("shift+") && !k.contains("ctrl+") && !k.contains("alt+"))
            .or(keys.first())
            .map(|k| pretty(k))
            .unwrap_or_else(|| "—".into())
    }
    /// Como está escrito na tecla ("?" em vez de "Shift+/"), para lugares com pouco espaço.
    pub fn label_curta(&self, a: Action) -> String {
        self.keys_of(a).first().filter(|k| k.chars().count() == 1 && !k.chars().all(char::is_alphabetic)).cloned().unwrap_or_else(|| self.label(a))
    }
    pub fn all_labels(&self, a: Action) -> String {
        let v: Vec<String> = self.keys_of(a).iter().map(|k| pretty(k)).collect();
        if v.is_empty() { "—".into() } else { v.join("  ") }
    }
    /// Outra função que já usa esta tecla (sozinha ou como começo de uma sequência).
    pub fn conflict(&self, a: Action, key: &str) -> Option<Action> {
        self.action(key).or_else(|| self.sequence(key)).filter(|b| *b != a)
    }
    /// Troca a tecla principal de uma função. A tecla sai de qualquer outra que a usava.
    pub fn assign(&mut self, a: Action, key: &str) {
        let seq = format!("{key} ");
        for (b, keys) in self.bindings.iter_mut() {
            if *b != a {
                keys.retain(|k| k != key && !k.starts_with(&seq));
            }
        }
        let v = self.bindings.entry(a).or_default();
        v.retain(|k| k != key);
        if v.is_empty() {
            v.push(key.to_string());
        } else {
            v[0] = key.to_string();
        }
        self.rebuild();
    }
    /// Dá a tecla a `a` e a tecla antiga de `a` à função que usava a nova.
    pub fn swap(&mut self, a: Action, key: &str) {
        let other = self.conflict(a, key);
        let old = self.keys_of(a).first().cloned();
        self.assign(a, key);
        if let (Some(b), Some(old)) = (other, old) {
            self.bindings.entry(b).or_default().insert(0, old);
            self.rebuild();
        }
    }
    pub fn reset(&mut self, a: Action) {
        let def: Vec<String> = a.padrao().iter().map(|s| s.to_string()).collect();
        for k in &def {
            for (b, keys) in self.bindings.iter_mut() {
                if *b != a {
                    keys.retain(|x| x != k);
                }
            }
        }
        self.bindings.insert(a, def);
        self.rebuild();
    }
    pub fn reset_all(&mut self) {
        *self = KeyMap::new(&BTreeMap::new());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::{KeyEventKind, KeyEventState};

    fn ev(code: KeyCode, m: KeyModifiers) -> KeyEvent {
        KeyEvent { code, modifiers: m, kind: KeyEventKind::Press, state: KeyEventState::NONE }
    }
    fn padrao() -> KeyMap {
        KeyMap::new(&BTreeMap::new())
    }

    #[test]
    fn cada_funcao_tem_tecla_na_parte_de_baixo() {
        for a in all() {
            let k = a.padrao();
            assert!(!k.is_empty(), "{a:?} sem tecla");
            assert!(na_base(k[0]), "{a:?}: a tecla principal ({}) não está na parte de baixo", k[0]);
        }
        for fora in ["q", "p", "e", "1", "Tab", "Esc", "F5", "Backspace", "+", "ctrl+q", "Home"] {
            assert!(!na_base(fora), "{fora}");
        }
    }

    #[test]
    fn nenhuma_tecla_em_duas_funcoes() {
        let mut vistas = std::collections::HashMap::new();
        for a in all() {
            for k in a.padrao() {
                if let Some(b) = vistas.insert(*k, a) {
                    panic!("tecla {k} em {a:?} e {b:?}");
                }
            }
        }
        // nenhuma tecla sozinha é também o começo de uma sequência
        let km = padrao();
        for k in vistas.keys() {
            assert!(!km.is_prefix(k), "{k} trava a sequência");
        }
    }

    #[test]
    fn toda_tecla_f_tem_equivalente_embaixo() {
        let km = padrao();
        for n in 1..=10 {
            let a = km.action(&format!("F{n}")).unwrap_or_else(|| panic!("F{n} sem função"));
            assert!(a.padrao().iter().any(|k| na_base(k)), "F{n}");
        }
    }

    #[test]
    fn mapa_aprovado() {
        let km = padrao();
        for (k, a) in [
            ("Space", TocarPausar), ("z", Anterior), ("x", DoInicio), ("c", Continuar), ("v", Parar), ("b", Proxima),
            (",", Voltar10), (".", Avancar10), ("m", Mudo), ("s", Aleatorio), ("ç", Letra), ("a", PorNaFila), ("d", Remover),
            ("f", Favoritar), ("h", Fechar), ("j", Baixo), ("k", Cima), ("l", Abrir), ("Left", Fechar), ("Down", Baixo),
            ("Up", Cima), ("Right", Abrir), ("g g", Inicio), ("Enter", Tocar), ("n", IrParaAtual), (";", AbaSeguinte), ("/", Busca),
            ("<", Voltar60), (">", Avancar60), ("S", Repetir), ("A", TocarASeguir), ("D", LimparFila), ("F", SoFavoritas),
            ("G", Fim), ("J", DescerItem), ("K", SubirItem), ("L", AdicionarPlaylist), ("C", CorDaCapa), ("V", Visualizador),
            ("shift+Up", PaginaCima), ("shift+Down", PaginaBaixo), (":", AbaAnterior), ("?", Ajuda),
            ("ctrl+Up", VolumeMais), ("ctrl+Down", VolumeMenos), ("ctrl+,", VelocidadeMenos), ("ctrl+.", VelocidadeMais),
            ("ctrl+;", VelocidadeNormal), ("ctrl+z", Desfazer), ("ctrl+s", SalvarFila), ("ctrl+a", AbrirAlbum), ("ctrl+g", EditarTags),
            ("ctrl+l", AtualizarBiblioteca), ("ctrl+c", Sair),
            // Ctrl+Espaço é o launcher do Umbriel: a paleta ficou em Alt+Espaço
            ("alt+Space", Paleta),
            ("alt+f", Fila), ("alt+b", Biblioteca), ("alt+a", TocandoAgora), ("alt+l", Playlists), ("alt+h", Estatisticas),
            ("alt+g", Equalizador), ("alt+c", Configuracoes), ("alt+Left", TelaAnterior), ("alt+Right", TelaSeguinte),
            ("alt+v", VisualizadorLigado), ("alt+m", MiniPlayer), ("alt+z", Timer),
            ("M", ProximoLayout), ("\\", PainelFila),
        ] {
            assert_eq!(km.action(k), Some(a), "{k}");
        }
        assert_eq!(km.action("ctrl+Space"), None);
        assert!(km.is_prefix("g"));
    }

    #[test]
    fn nomes_das_teclas() {
        let n = |c, m| key_name(&ev(c, m)).unwrap();
        assert_eq!(n(KeyCode::Char('G'), KeyModifiers::SHIFT), "G");
        assert_eq!(n(KeyCode::Char('x'), KeyModifiers::CONTROL), "ctrl+x");
        assert_eq!(n(KeyCode::Char(','), KeyModifiers::CONTROL), "ctrl+,");
        assert_eq!(n(KeyCode::Char(' '), KeyModifiers::ALT), "alt+Space");
        assert_eq!(n(KeyCode::Char(' '), KeyModifiers::NONE), "Space");
        assert_eq!(n(KeyCode::Up, KeyModifiers::SHIFT), "shift+Up");
        assert_eq!(n(KeyCode::BackTab, KeyModifiers::SHIFT), "BackTab");
        assert_eq!(pretty("ctrl+Left"), "Ctrl+←");
        assert_eq!(pretty("g g"), "G G");
        assert_eq!(pretty("z"), "Z");
        assert_eq!(pretty("S"), "Shift+S");
        assert_eq!(pretty("M"), "Shift+M");
        assert_eq!(pretty("\\"), "\\");
        assert_eq!(pretty("<"), "Shift+,");
        assert_eq!(pretty("ctrl+;"), "Ctrl+;");
        assert_eq!(pretty("+"), "+");
        assert_eq!(apoio("<"), Apoio::Shift);
        assert_eq!(apoio("alt+f"), Apoio::Alt);
        assert_eq!(apoio("ç"), Apoio::Nenhum);
    }

    #[test]
    fn trocar_tecla_tira_da_outra_funcao() {
        let mut km = padrao();
        assert_eq!(km.conflict(Proxima, "k"), Some(Cima));
        assert_eq!(km.conflict(Proxima, "b"), None);
        km.assign(Proxima, "k");
        assert_eq!(km.action("k"), Some(Proxima));
        assert_eq!(km.keys_of(Cima), &["Up".to_string()]);
        // salvar e carregar de novo dá o mesmo mapa
        let km2 = KeyMap::new(&km.bindings);
        assert_eq!(km2.bindings, km.bindings);
        assert_eq!(km2.action("b"), None);
        km.reset(Cima);
        assert_eq!(km.action("k"), Some(Cima));
        km.reset_all();
        assert_eq!(km.bindings, padrao().bindings);
    }

    #[test]
    fn trocar_as_duas_de_lugar() {
        let mut km = padrao();
        km.swap(Mudo, "z");
        assert_eq!(km.action("z"), Some(Mudo));
        assert_eq!(km.action("m"), Some(Anterior));
        // "g" sozinha é o começo de "g g"
        let mut km = padrao();
        assert_eq!(km.conflict(Mudo, "g"), Some(Inicio));
        km.swap(Mudo, "g");
        assert_eq!(km.action("g"), Some(Mudo));
        assert_eq!(km.action("m"), Some(Inicio));
        assert!(!km.is_prefix("g"));
    }

    #[test]
    fn tecla_salva_ganha_do_padrao() {
        let mut s = BTreeMap::new();
        s.insert(Sair, vec!["b".to_string()]);
        let km = KeyMap::new(&s);
        assert_eq!(km.action("b"), Some(Sair));
        assert!(km.keys_of(Proxima).is_empty());
    }

    #[test]
    fn tela_de_teclas_mostra_todas() {
        let l = linhas();
        for a in all() {
            assert_eq!(l.iter().filter(|x| **x == Linha::Funcao(a)).count(), 1, "{a:?}");
        }
        for a in all() {
            assert!(a.curto().chars().count() <= 6, "{a:?}");
        }
    }
}
