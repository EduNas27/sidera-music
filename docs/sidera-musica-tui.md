# Sidera Música TUI

O **Sidera Música** dentro do terminal. Ele usa a mesma ideia e o mesmo visual do app gráfico: fundo do espaço com estrelas, azul e violeta, e bordas arredondadas em degradê. Tudo se controla pela **parte de baixo do teclado**: a fileira do Z cuida da música, **Alt + letra** troca de tela e **Alt+Espaço** abre a paleta de comandos. As teclas de função continuam funcionando. Tem letra sincronizada, timer para dormir, desfazer e um **modo compacto**. Tudo está em português.

Para aprender a usar passo a passo, veja o [manual](manual-sidera-musica-tui.md). Esta página é a referência completa.

```
sidera-musica-tui                 abre o player
sidera-musica-tui --diagnostico   confere o terminal (inclusive o teclado avançado) e diz o que falta
sidera-musica-tui --versao
sidera-musica-tui --ajuda
```

<p align="center"><img src="../assets/capturas/tui-tocando.png" width="720" alt="Tocando agora"></p>

## Telas

| Tecla | Tela | O que tem |
|---|---|---|
| **Alt+F** ou F2 | Fila | Toda a fila, com a música atual marcada. **Shift+K/J** (ou arrastar com o mouse) mudam a ordem, **D** tira, **Ctrl+Z** desfaz, **Shift+D** limpa e **Ctrl+S** salva como playlist. |
| **Alt+B** ou F3 | Biblioteca | Filtro (**Ctrl+F**), só favoritas (**Shift+F**), abas (**;**) **Artistas, Álbuns, Gêneros e Pastas**, árvore com guias `├─` e, à direita, os detalhes (capa, botões tocar/aleatório/playlist e as músicas). Embaixo fica a música que toca. |
| **Alt+A** ou F4 | Tocando agora | Capa (imagem de verdade ou meio-blocos), visualizador com reflexo (**Shift+V** troca entre barras e ondas, **Alt+V** desliga), título, chips (formato, taxa, faixa, favorita), barra de tempo, controles `⇄ ⏮ −10 ⏸ +10 ⏭ ↻`, volume `▁▂▃▄▅▆▇█`, equalizador, velocidade e **A SEGUIR** com ② ③… ou a **letra** (**Ç**). Tem [5 layouts](#layouts-de-tocando-agora) (**Shift+M**). |
| **/** ou F5 | Busca | Procura em títulos, artistas, álbuns, gêneros e compositores, com os resultados agrupados. |
| **Alt+L** ou F6 | Playlists | Nova (**Ctrl+N**), renomear (**Ctrl+G**), excluir (**D**), reordenar (**Shift+K/J**), importar (**Ctrl+B**) e exportar (**Ctrl+X**) M3U8, além das automáticas: Favoritas, Mais tocadas, Tocadas recentemente, Nunca tocadas e Adicionadas recentemente. |
| **Alt+H** ou F7 | Estatísticas | Tempo ouvido, vezes tocadas, músicas diferentes, gráfico dos últimos 14 dias, músicas mais tocadas e artistas mais ouvidos. Uma música conta depois de 30 s (ou da metade dela, se for curta). **D** apaga o histórico. |
| **Alt+G** ou F8 | Equalizador | 10 bandas + pré-amplificação (−12 a +12 dB), predefinições iguais às do app gráfico (**;**), salvar as suas (**Ctrl+S**), ligar/desligar (**Enter**), zerar a banda (**D**) e excluir uma predefinição sua (**Shift+D**). Dá para clicar e arrastar as barras. |
| **Alt+C** ou F9 | Configurações | Fontes de música, aparência (cores, layout padrão, lembrar o último layout, painel Fila/Playlists), visualizador e capa (automática, meio-blocos ou sem imagem), passagem entre músicas, ReplayGain, velocidade, saída de áudio, teclas e Sobre (com o diagnóstico). |
| **?** ou F1 | Ajuda | O desenho do teclado e todas as teclas, inclusive as que você trocou. |

**Ctrl+G** (ou E) abre o editor de tags e capa da música selecionada (ou da que está tocando). Ele grava direto no arquivo, e os campos que você não mudar ficam como estão.

## Layouts de Tocando agora

**Shift+M** passa para o próximo layout, nesta ordem. O rodapé mostra os cinco com o atual em destaque, e dá para clicar neles. A paleta também tem “Layout: Clássico”, “Layout: Centralizado” etc. Todos acompanham o tamanho da janela.

O app abre no último layout usado. Em **F9 › Aparência** dá para desligar isso e escolher um layout padrão.

### 1. Clássico

Capa à esquerda com o visualizador colado embaixo. À direita ficam o título, as etiquetas, o painel de tempo e controles e **A SEGUIR** (ou a letra, com **Ç**).

<p align="center"><img src="../assets/capturas/tui-layout-classico.png" width="720" alt="Layout Clássico"></p>

### 2. Centralizado

Capa grande no meio, com visualizador, título, tempo, controles e volume. À direita fica o painel **Fila / Playlists**:

- **\\** mostra ou esconde o painel (sem ele, a coluna vai para o meio da tela);
- **;** troca entre as abas **Fila** e **Playlists**;
- em cima aparece de onde a fila veio (“tocando da playlist *Madrugada*”);
- embaixo da fila ficam as suas playlists e as automáticas, com a quantidade de músicas e o botão **▶ ouvir**, que troca a fila pela playlist e começa a tocar. Clique nele ou use **Enter** na aba Playlists.

<p align="center"><img src="../assets/capturas/tui-layout-centralizado.png" width="720" alt="Layout Centralizado com o painel Fila / Playlists"></p>

### 3. Letra

A letra em destaque, com a linha atual maior e em degradê; as outras se apagam até as bordas. **J K** escolhem uma linha e **Enter** pula para ela. As fontes são as mesmas da [letra](#letra).

O tamanho dobrado usa o protocolo de texto do **Kitty 0.40 ou mais novo**. Nos outros terminais, e enquanto há um aviso ou uma janela aberta, a linha atual fica em negrito e degradê, no tamanho normal.

<p align="center"><img src="../assets/capturas/tui-layout-letra.png" width="720" alt="Layout Letra"></p>

### 4. Palco

O visualizador ocupa quase a tela toda, com reflexo, e uma barra embaixo tem capa, título, tempo, controles e volume. **Shift+V** troca entre barras e ondas.

<p align="center"><img src="../assets/capturas/tui-layout-palco.png" width="720" alt="Layout Palco"></p>

### 5. Zen

Só o céu, a capa, o nome da música e uma linha fina de tempo, sem abas nem rodapé. Todas as teclas continuam funcionando.

<p align="center"><img src="../assets/capturas/tui-layout-zen.png" width="720" alt="Layout Zen"></p>

## Teclas

As mãos ficam na **metade de baixo do teclado** (ABNT2): Espaço, a fileira do Z, a fileira do A, as setas, Enter, Shift, Ctrl e Alt. Nada obriga a usar Esc, as teclas F, os números ou a fileira do Q. As teclas da versão 1.0 que não entraram em conflito continuam valendo como extra.

Todas podem ser trocadas em **F9 › Teclas** (Alt+C). Se a tecla nova já tiver dono, o app avisa e deixa **trocar as duas de lugar**, usar só na função nova ou cancelar. **D** volta uma tecla ao padrão, e **Restaurar padrões** volta todas.

<p align="center"><img src="../assets/capturas/tui-ajuda.png" width="720" alt="Ajuda com o desenho do teclado"></p>

A ajuda (**?**) desenha o teclado com a função de cada tecla e uma cor por tipo: reprodução, navegação, fila e playlists, telas. O rodapé mostra as teclas que valem na tela aberta. Os dois acompanham as suas trocas.

### Reprodução

| Tecla | O que faz | Também (teclas antigas) |
|---|---|---|
| **Espaço** | Tocar / pausar |  |
| **Z** | Música anterior |  |
| **X** | Tocar do início |  |
| **C** | Pausar / continuar |  |
| **V** | Parar |  |
| **B** | Próxima música |  |
| **,** | Voltar 10 s | Shift+← |
| **.** | Avançar 10 s | Shift+→ |
| **Shift+,** | Voltar 1 minuto |  |
| **Shift+.** | Avançar 1 minuto |  |
| **M** | Mudo |  |
| **Ctrl+↑** | Aumentar o volume | + · = |
| **Ctrl+↓** | Diminuir o volume | − |
| **Ctrl+,** | Diminuir a velocidade |  |
| **Ctrl+.** | Aumentar a velocidade |  |
| **Ctrl+;** | Velocidade normal (1×) |  |
| **S** | Aleatório |  |
| **Shift+S** | Repetir (desligado, tudo, esta música) |  |
| **Alt+Z** | Timer para dormir |  |

### Navegação

| Tecla | O que faz | Também (teclas antigas) |
|---|---|---|
| **K** | Subir na lista | ↑ |
| **J** | Descer na lista | ↓ |
| **H** | Fechar / voltar | ← |
| **L** | Abrir | → |
| **Enter** | Tocar ou abrir o item |  |
| **G G** | Ir ao início da lista | Home |
| **Shift+G** | Ir ao fim da lista | End |
| **Shift+↑** | Subir uma página | Page Up |
| **Shift+↓** | Descer uma página | Page Down |
| **N** | Ir para a música que está tocando |  |
| **;** | Próxima aba interna | Tab |
| **Shift+;** | Aba interna anterior | Shift+Tab |
| **Ctrl+A** | Abrir o álbum da música atual |  |
| **Ctrl+F** | Filtrar a biblioteca |  |

### Fila, playlists e favoritas

| Tecla | O que faz | Também (teclas antigas) |
|---|---|---|
| **A** | Pôr na fila |  |
| **Shift+A** | Tocar a seguir |  |
| **D** | Tirar da fila ou da playlist / excluir | Delete |
| **Shift+D** | Limpar a fila |  |
| **Ctrl+Z** | Desfazer a última remoção ou limpeza |  |
| **Ctrl+S** | Salvar a fila como playlist |  |
| **Shift+J** | Mover o item para baixo |  |
| **Shift+K** | Mover o item para cima |  |
| **Shift+L** | Adicionar a uma playlist | Shift+P |
| **Ctrl+N** | Nova playlist | P |
| **Ctrl+B** | Importar playlist (M3U8) |  |
| **Ctrl+X** | Exportar playlist (M3U8) |  |
| **F** | Favoritar / desfavoritar (♥) |  |
| **Shift+F** | Mostrar só as favoritas |  |

### Telas e extras

| Tecla | O que faz | Também (teclas antigas) |
|---|---|---|
| **Alt+Espaço** | Paleta de comandos |  |
| **Ç** | Mostrar / esconder a letra | Shift+Ç |
| **Ctrl+K** | Escolher o arquivo da letra |  |
| **Ctrl+G** | Editar as informações (música, álbum, playlist) | E |
| **Ctrl+L** | Atualizar a biblioteca |  |
| **Shift+C** | Cor de destaque da capa | I |
| **Shift+V** | Estilo do visualizador (barras / ondas) |  |
| **Alt+V** | Ligar / desligar o visualizador |  |
| **Shift+M** | Próximo layout de Tocando agora |  |
| **\\** | Mostrar fila e playlists (liga / desliga) |  |
| **Alt+M** | Modo compacto | F10 |
| **Alt+←** | Tela anterior | Ctrl+← |
| **Alt+→** | Próxima tela | Ctrl+→ |
| **Alt+F** | Tela: Fila | F2 · 2 |
| **Alt+B** | Tela: Biblioteca | F3 · 3 |
| **Alt+A** | Tela: Tocando agora | F4 · 4 |
| **/** | Tela: Busca | F5 · 5 |
| **Alt+L** | Tela: Playlists | F6 · 6 |
| **Alt+H** | Tela: Estatísticas | F7 · 7 |
| **Alt+G** | Tela: Equalizador | F8 · 8 |
| **Alt+C** | Tela: Configurações | F9 · 9 |
| **? (Shift+/)** | Tela: Ajuda | F1 · 1 |
| **Ctrl+C** | Sair | Q |

### Dentro de cada tela

| Onde | Tecla | O que faz |
|---|---|---|
| Janelas e perguntas | **H** ou **←** | cancela (o Esc também). Num formulário, ← leva ao botão Cancelar |
| Campos de texto | **Ctrl+H** / **Ctrl+X** | apaga uma letra / limpa tudo |
| Busca | **/** | volta ao campo; **Enter** vai para os resultados |
| Letra | **J K** · **Enter** · **N** · **D** | escolhe a linha · pula para o trecho · volta a seguir a música · remove a letra guardada no app |
| Tocando agora, Centralizado | **\\** · **;** · **↑ ↓** · **Enter** | abre/fecha o painel · troca de aba · escolhe · toca a música ou ouve a playlist |
| Equalizador | **Enter** · **;** | liga/desliga · próxima predefinição (Shift+; volta) |
| Equalizador | **← →** · **↑ ↓** · **Shift+↑ ↓** | escolhe a banda · 1 dB · 3 dB |
| Equalizador | **D** · **Ctrl+S** · **Shift+D** | zera a banda · salva a predefinição · exclui uma sua |
| Estatísticas | **D** | apaga o histórico (pergunta antes) |
| Modo compacto | **← →** · **↑ ↓** · **Enter** | tempo · volume · tocar/pausar |

### O que mudou por conflito

| Pedido | Ficou | Por quê |
|---|---|---|
| Paleta em Ctrl+Espaço | **Alt+Espaço** | Ctrl+Espaço abre o launcher do Umbriel |

As outras teclas não batem com os atalhos do Umbriel, do Noctalia nem do Kitty. Algumas teclas da 1.0 mudaram de função: **N/M** (agora ir à música atual / mudo), **C/V** (pausar / parar), **Z/X** (anterior / do início), **B** (próxima), **Shift+N**, **Shift+M** (agora o próximo layout), **O**, **R**, **[ ]** e **0**. O que elas faziam está nas tabelas acima. Trocas feitas por você na 1.0 continuam no arquivo de configuração.

### Teclado avançado

**Ctrl+,** **Ctrl+.** e **Ctrl+;** só existem em terminais com o protocolo de teclado do Kitty, que o app liga sozinho. Nos outros (xterm, por exemplo), elas não chegam: use a paleta ou **F9 › Velocidade**. O `--diagnostico` diz se o seu terminal tem. No console sem interface (TTY), Shift, Ctrl e Alt com as setas também não chegam.

**Mouse:** clique nas abas, nos botões, nas linhas (duplo clique toca), numa linha da letra, no nome de um layout, em **▶ ouvir**, na barra de tempo, no volume e nas bandas do equalizador (dá para arrastar). A rodinha rola as listas.

## Paleta de comandos

**Alt+Espaço** abre uma busca com todas as funções, telas, playlists, músicas e álbuns. As funções incluem os cinco layouts e “Mostrar fila e playlists”. Digite um pedaço do nome (sem se preocupar com acentos) e aperte **Enter**. Cada função mostra a tecla dela ao lado.

<p align="center"><img src="../assets/capturas/tui-paleta.png" width="720" alt="Paleta de comandos"></p>

## Letra

**Ç** mostra a letra em **Tocando agora**, no lugar de “A seguir” no layout Clássico; nos outros, ele leva ao layout Letra e volta. Se ela tiver tempos, a linha atual fica acesa e rola sozinha; **Enter** (ou um clique) pula para o trecho.

O app procura nesta ordem:

1. o arquivo que você escolheu (**Ctrl+K**, ou Enter quando a música não tem letra), copiado para `~/.local/share/sidera-musica-tui/letras/`;
2. um `.lrc` ou `.txt` com o mesmo nome da música, na mesma pasta;
3. a letra gravada dentro do arquivo de música.

Funcionam linhas com várias marcas de tempo (`[00:10.00][01:20.00]refrão`) e `[offset:]`. Nada é baixado da internet.

<p align="center"><img src="../assets/capturas/tui-letra.png" width="720" alt="Letra sincronizada"></p>

## Timer para dormir

**Alt+Z** para a música em 15, 30, 45, 60 ou 90 minutos, ou no fim da música atual. O tempo que falta aparece no alto (☾), e no último minuto o volume baixa aos poucos; depois ele volta ao que era. **Alt+Z** de novo cancela.

## Desfazer

**Ctrl+Z** traz de volta o que saiu da fila ou de uma playlist, uma playlist excluída ou a fila limpa, no mesmo lugar (até 20 passos, enquanto o app estiver aberto). **Shift+D** limpa a fila sem parar a música que toca, e **Ctrl+S** salva a fila como playlist.

## Modo compacto

Só o player, sem as telas. Ele escolhe a arrumação pelo formato da janela (uma célula do terminal tem mais ou menos o dobro de altura que de largura), e a capa acompanha o tamanho:

- **Em pé**, quando a janela é mais alta que larga (por exemplo, dividida ao lado de outra): tudo empilhado e centralizado. A capa ocupa cerca de 60% da largura, sem passar de 45% da altura. Embaixo dela vêm o visualizador com reflexo, o título, as etiquetas, o tempo, os controles e o volume. As teclas principais ficam fora da moldura e quebram a linha se precisar.
- **Deitado**, quando é mais larga que alta: capa à esquerda e informações à direita, no meio da altura. Em janelas bem baixas fica só o essencial.

Ele entra e sai assim:

- **Alt+M** (ou F10) liga e desliga. Ligado assim, ele só sai com **Alt+M**.
- Numa janela menor que **100×30** ele abre sozinho e some quando ela cresce; **Alt+M** mostra as telas mesmo assim.
- Abaixo de **60×20** só existe o modo compacto (até 30×5). Dá para deixar um terminal pequeno num canto da tela só com ele.

<p align="center"><img src="../assets/capturas/tui-compacto-em-pe.png" width="360" alt="Modo compacto em pé"></p>
<p align="center"><img src="../assets/capturas/tui-compacto-deitado.png" width="640" alt="Modo compacto deitado"></p>

## Fontes de música

Funcionam como no app gráfico (`main.js`):

- **Na primeira abertura**, o app oferece `~/Músicas`, `~/Música` e `~/Music` (as que existirem). Você também pode escolher outra pasta ou pular.
- **Pastas:** adicionar, renomear e remover (os arquivos nunca são apagados). Uma pasta que já está dentro de outra é recusada, e se você adicionar uma pasta que contém outras já cadastradas, elas são juntadas.
- **Pendrives e HDs externos** aparecem sozinhos (`/run/media/$USER` e `/media/$USER`) e somem ao desconectar.
- **PCs da rede** (Samba ou SSH) usam `gio mount`. A senha fica no chaveiro do sistema (`secret-tool`), nunca em arquivo. Se faltar o `gio` ou o `secret-tool`, o app oferece instalar na primeira vez que você precisar.
- **Músicas repetidas** (mesmo artista, título, álbum e duração) aparecem uma vez só, preferindo a cópia local.
- **A leitura roda em segundo plano** e mostra o andamento de cada fonte (“Analisando 125 de 4.219”, “Na fila”). Ela tem um limite de 8 s por arquivo e ignora o que não for arquivo comum. Ela pode ser cancelada em **F9 › Fontes › ■ Cancelar a leitura**: o que já foi lido fica na biblioteca e no cache.
- **Cache** por caminho, data de modificação e tamanho: abrir de novo é instantâneo, e só o que mudou é lido outra vez.

Formatos: MP3, FLAC, OGG Vorbis, M4A/AAC/ALAC, WAV, AIFF e outros que o Symphonia lê. **Opus ainda não toca** (veja as pendências).

## Som

- Motor próprio: Symphonia (decodificação) + cpal (saída pelo PulseAudio/PipeWire ou ALSA).
- **Equalizador de 10 bandas** (biquads, 31 Hz a 16 kHz) com pré-amplificação.
- **ReplayGain** por música ou por álbum, lido das tags, sem deixar estourar.
- **Sem pausa (gapless)** ou **crossfade** de 1 a 12 s.
- **Velocidade** de 0,5× a 2× (muda também o tom, como um toca-discos).
- **Saída de áudio:** escolha a placa em **F9 › Saída de áudio**.
- **MPRIS** com capa (`mpris:artUrl`): o painel do Noctalia, o `playerctl` e as teclas de mídia controlam o player.
- **Um app só:** abrir de novo em outro terminal mostra um aviso e não cria um segundo player.

## Cores

- **Seguir o Sidera:** usa as cores do Noctalia (`~/.config/noctalia/colors.json`) se elas existirem, ou o azul Sidera.
- **Cor própria:** qualquer cor em hexadecimal.
- **Cor da capa:** o destaque acompanha a capa da música (também liga e desliga com **Shift+C**).

Funciona com ou sem o Noctalia.

## Idioma

Em **F9 › Aparência › Idioma**: **O mesmo do Sidera** (padrão), Português, English, Español, Français, Deutsch, Italiano, 简体中文, 日本語 ou Русский. Troca na hora. Sem o Sidera instalado, “O mesmo do Sidera” é português. Nomes de músicas, artistas, álbuns e playlists não são traduzidos.

## Compatibilidade

Ao abrir (e com `--diagnostico`), o app confere:

| Item | Se faltar |
|---|---|
| Cores completas (24 bits: `COLORTERM=truecolor`) | usa a paleta de 256 cores (os degradês ficam em degraus) |
| UTF-8 | troca os símbolos por ASCII |
| Imagem da capa (Kitty, Sixel ou iTerm2) | capa em meio-blocos coloridos |
| Símbolos (✦ ◉ ▁▂▃ ⏮ ⏸ ⏭ ♥ ◖ ◗ ☾), conferidos com `fc-list` | usa substitutos e oferece instalar as fontes Noto Sans Symbols |
| Teclado avançado (protocolo do Kitty) | Ctrl+, Ctrl+. e Ctrl+; não chegam: use a paleta ou F9 › Velocidade |
| Tamanho | abaixo de 100×30 abre no modo compacto (Alt+M mostra as telas); abaixo de 60×20 só existe o modo compacto; abaixo de 30×5 pede para aumentar a janela |
| Console sem interface (TTY) | 16 cores, símbolos em ASCII e sem capa |

Se algo faltar, uma tela de aviso oferece **[A] instalar**, **[C] continuar** ou **[S] sair**. A escolha fica lembrada até o terminal mudar, e o mesmo quadro aparece em **F9 › Sobre**.

**Instalar** detecta o gerenciador de pacotes (`dnf`, `pacman`, `zypper` ou `apt`) e roda o comando com `sudo` no próprio terminal. Você digita a senha, e ela nunca é guardada. Se o pacote da fonte não existir, a fonte é baixada para `~/.local/share/fonts` e o `fc-cache` é rodado.

**Internet:** o app não acessa a internet para nada, a não ser baixar e instalar o que falta (quando você pede).

Em que terminais foi testado (dezembro de 2026):

| Terminal | Resultado |
|---|---|
| Kitty | completo: 24 bits, capa como imagem (protocolo do Kitty), teclado avançado, mouse; todas as teclas das tabelas conferidas |
| xterm | 256 cores, capa em meio-blocos, sem Ctrl+, Ctrl+. Ctrl+; (o resto das teclas funciona) |
| Kitty com `COLORTERM` vazio | 256 cores, aviso na tela de compatibilidade |
| Kitty com fontes sem os símbolos | substitutos e oferta de instalar a fonte |
| TTY (simulado com `TERM=linux`) | 16 cores, símbolos em ASCII (as letras com acento continuam) e sem capa |
| foot / GNOME Console (Sixel) | ⚠ não testado: nenhum dos dois está instalado neste PC |

## Onde ficam os dados

| O quê | Onde |
|---|---|
| Configurações (fontes, cores, som, equalizador, teclas) | `~/.config/sidera-musica-tui/config.toml` |
| Playlists, favoritas e estatísticas | `~/.local/share/sidera-musica-tui/` |
| Letras escolhidas no app | `~/.local/share/sidera-musica-tui/letras/` |
| Cache da biblioteca e capas | `~/.cache/sidera-musica-tui/` |

Se o `config.toml` tiver um erro (editado à mão), o app volta aos padrões e guarda o seu arquivo como `config.toml.com-erro`.

Os dados são separados dos do app gráfico, então um não mexe no outro. As playlists passam de um para o outro por arquivo M3U8.

## Instalar

```
# Junto com o Sidera Música 1.4.0 (RPM): já vem o comando sidera-musica-tui e o atalho “Sidera Música (terminal)”
sudo dnf install ./Sidera-Musica-1.4.0-x86_64.rpm

# Só a versão de terminal
sudo dnf install ./sidera-musica-tui-1.3.0-1.x86_64.rpm
```

Dependências: `alsa-lib` e `fontconfig`. Recomendados: `google-noto-sans-symbols2-fonts` e `google-noto-sans-symbols-fonts` (símbolos), `gvfs-smb` (PCs da rede) e `libsecret` (senhas).

Para compilar, veja o [README do código](../sidera-musica-tui/README.md).

## Capturas

| | |
|---|---|
| ![Tocando agora](../assets/capturas/tui-tocando.png) | ![Ondas](../assets/capturas/tui-tocando-ondas.png) |
| ![Biblioteca](../assets/capturas/tui-biblioteca.png) | ![Fila](../assets/capturas/tui-fila.png) |
| ![Busca](../assets/capturas/tui-busca.png) | ![Playlists](../assets/capturas/tui-playlists.png) |
| ![Estatísticas](../assets/capturas/tui-estatisticas.png) | ![Equalizador](../assets/capturas/tui-equalizador.png) |
| ![Configurações](../assets/capturas/tui-configuracoes.png) | ![Ajuda](../assets/capturas/tui-ajuda.png) |
| ![Editor de tags](../assets/capturas/tui-editor-tags.png) | ![Capa em meio-blocos](../assets/capturas/tui-meio-blocos.png) |
| ![TTY (simulado)](../assets/capturas/tui-tty.png) | ![Aviso de compatibilidade](../assets/capturas/tui-compatibilidade.png) |
| ![Escolha da capa](../assets/capturas/tui-configuracoes-capa.png) | ![Leitura cancelada](../assets/capturas/tui-cancelar-leitura.png) |
| ![Layout Centralizado](../assets/capturas/tui-layout-centralizado.png) | ![Layout Letra](../assets/capturas/tui-layout-letra.png) |
| ![Layout Palco](../assets/capturas/tui-layout-palco.png) | ![Layout Zen](../assets/capturas/tui-layout-zen.png) |
| ![Modo compacto deitado](../assets/capturas/tui-compacto-deitado.png) | ![Modo compacto numa janela pequena](../assets/capturas/tui-mini-automatico.png) |
| ![Paleta de comandos](../assets/capturas/tui-paleta.png) | ![Letra](../assets/capturas/tui-letra.png) |
| ![Timer para dormir](../assets/capturas/tui-timer.png) | ![Troca de teclas com conflito](../assets/capturas/tui-teclas.png) |

## Versões

- **1.3.0** (vem junto com o Sidera Música 1.4.0) — inglês, espanhol, francês, alemão, italiano, chinês simplificado, japonês e russo, com escolha em F9 › Aparência › Idioma; a paleta de comandos acha as funções pelo nome em português e na língua escolhida.
- **1.2.0** — cinco layouts em Tocando agora (vem junto com o Sidera Música 1.3.2):
  - Clássico, Centralizado, Letra, Palco e Zen, com **Shift+M**, no rodapé e na paleta; o app lembra o último;
  - painel Fila / Playlists no Centralizado (**\\**), com “▶ ouvir” e o nome da playlist que está tocando;
  - letra com a linha atual em tamanho dobrado (Kitty 0.40 ou mais novo);
  - modo compacto em pé ou deitado, conforme o formato da janela, com a capa acompanhando o tamanho;
  - F9 › Cores virou F9 › Aparência, com as opções de layout;
  - capas pequenas crescem até o tamanho do quadro, e o reflexo das ondas mostra a onda inteira.
- **1.1.0** — tudo pela parte de baixo do teclado (vem junto com o Sidera Música 1.3.1):
  - mapa de teclas novo, com Alt + letra para as telas; as teclas antigas sem conflito continuam como extra;
  - paleta de comandos (Alt+Espaço), letra sincronizada (Ç), timer para dormir (Alt+Z), mudo (M), só favoritas (Shift+F);
  - desfazer (Ctrl+Z), limpar a fila (Shift+D) e salvar a fila como playlist (Ctrl+S);
  - modo compacto automático abaixo de 100×30;
  - F9 › Teclas agrupada, com aviso de conflito, troca das duas teclas e “Restaurar padrões”; ajuda com o desenho do teclado e rodapé por tela;
  - teclado avançado do Kitty, também no `--diagnostico`;
  - correções: um `config.toml` com erro não é mais perdido, e a fila marca só a linha que toca quando a música se repete.
- **1.0.0** — primeira versão (vem junto com o Sidera Música 1.3.0).

## Pendências

Veja [pendencias.md](pendencias.md#sidera-música-tui).
