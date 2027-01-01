# Sidera Música TUI — código

![Layout Centralizado, com a fila e as playlists](../assets/capturas/tui-layout-centralizado.png)

| Letra | Palco | Equalizador |
|---|---|---|
| ![Letra sincronizada](../assets/capturas/tui-layout-letra.png) | ![Visualizador](../assets/capturas/tui-layout-palco.png) | ![Equalizador de 10 bandas](../assets/capturas/tui-equalizador.png) |

O Sidera Música no terminal, em Rust, com um binário só. O que ele faz e como usar está em [docs/sidera-musica-tui.md](../docs/sidera-musica-tui.md).

## Compilar

```
# Fedora
sudo dnf install rust cargo alsa-lib-devel
# Arch
sudo pacman -S rust alsa-lib

cargo build --release          # → target/release/sidera-musica-tui
cargo test                     # testes (M3U, metadados, repetidas, estatísticas, ReplayGain, teclas, desfazer, timer, letras…)
./target/release/sidera-musica-tui --diagnostico
```

Não há outra dependência do sistema: o áudio sai pelo PulseAudio/PipeWire (protocolo nativo, em Rust) ou pelo ALSA. A imagem da capa usa os protocolos do Kitty, Sixel ou iTerm2, e meio-blocos nos outros terminais.

### Pacotes

```
# RPM só da versão de terminal (precisa do cargo-generate-rpm: cargo install cargo-generate-rpm)
cargo build --release && cargo generate-rpm
# → target/generate-rpm/sidera-musica-tui-1.3.1-1.x86_64.rpm

# Junto com o app gráfico (Sidera Música 1.4.0): na raiz do repositório
npm run dist:rpm      # compila a TUI, põe o binário em resources/ e cria o link /usr/bin/sidera-musica-tui
```

**Binário estático (musl):** não sai, porque o `alsa-sys` precisa da `libasound` dinâmica. O binário normal depende só de `glibc`, `libasound` e `libgcc_s`.

## Organização

| Arquivo | O quê |
|---|---|
| `main.rs` | argumentos (`--diagnostico`, `--versao`, `--ajuda`), um app só (`flock`), laço principal e instalação de dependências |
| `app.rs` | estado do app: fila, tocar, fontes, leitura, playlists, estatísticas, janelas |
| `input.rs` | teclado e mouse de cada tela e das janelas |
| `keys.rs` | tabela única de ações (nome, tipo e teclas), conflitos e troca de teclas |
| `queue.rs` | a fila e o histórico do desfazer |
| `lyrics.rs` | letras: `.lrc` (várias marcas, `[offset:]`), `.txt` e embutidas |
| `sleep.rs` | timer para dormir |
| `lingua.rs` | as línguas: `t!("…")`, `tf!("… {} …", x)` e `n!("…")` marcam os textos; o português é a chave |
| `config.rs` | `~/.config/sidera-musica-tui/config.toml` |
| `library.rs` | fontes (pastas, pendrives, rede), leitura em segundo plano com cache e músicas repetidas |
| `libview.rs` | árvore da biblioteca (Artistas, Álbuns, Gêneros, Pastas) |
| `tags.rs` | leitura e gravação de tags e capas (lofty) |
| `network.rs` | PCs da rede com `gio mount` e senhas no chaveiro (`secret-tool`) |
| `playlists.rs` | playlists, favoritas, importar e exportar M3U8 |
| `stats.rs` | estatísticas (30 s ou metade da música) |
| `mpris.rs` | MPRIS com capa (`mpris:artUrl`) |
| `compat.rs` | testes do terminal, tela de aviso e instalação (`dnf`/`pacman`/`zypper`/`apt`) |
| `theme.rs` | cores do Sidera, Noctalia e capa; 256 e 16 cores; símbolos substitutos |
| `audio/mod.rs` | motor: Symphonia → velocidade → ReplayGain → crossfade/gapless → equalizador → cpal |
| `audio/dsp.rs` | equalizador de 10 bandas (biquads) e predefinições |
| `audio/viz.rs` | FFT do visualizador (rustfft) |
| `ui/` | as telas (`now` com os 5 layouts, `lyrics`, `mini` em pé e deitado, `library`, `lists`, `stats`, `eq`, `settings`, `modal`, `gate`), as peças do player (`player`), o desenho do teclado (`keyboard`) e os desenhos comuns (`widgets`) |

## Outras línguas

Cada língua é um arquivo em `idiomas/` (`en.json`, `es.json`, `fr.json`, `de.json`, `it.json`, `zh.json`, `ja.json`, `ru.json`): a chave é a frase em português e o valor é a tradução. O `build.rs` põe todos no programa.

- Texto novo na tela: `t!("Salvar")`; com valores, `tf!("Tocando {}", nome)` (na tradução, `{0}` e `{1}` mudam a ordem). `n!("…")` só marca o texto que também é nome interno; quem mostra chama `lingua::t`.
- Língua nova: um JSON a mais, com `_nome` (como aparece na escolha), `_decimal` e `_milhar`.
- `cargo test dicionarios_completos` diz o que falta; `SIDERA_CHAVES=arquivo` grava a lista de frases. `SIDERA_TELAS=pasta cargo test todas_as_telas` grava cada tela em texto, em cada língua.
- Não se traduzem nomes de músicas, artistas, álbuns, gêneros e playlists.

## Bibliotecas

ratatui + crossterm (tela), ratatui-image + image (capas), symphonia + cpal (áudio), rustfft (visualizador), lofty (tags), mpris-server (MPRIS), serde + toml + serde_json (dados).

## Teste rápido sem mexer nos seus dados

```
XDG_CONFIG_HOME=/tmp/t/config XDG_DATA_HOME=/tmp/t/data XDG_CACHE_HOME=/tmp/t/cache ./target/release/sidera-musica-tui
```
