<p align="center">
  <img src="assets/readme/banner.svg" alt="Sidera Música — um produto EduNasc" width="100%">
</p>

<h3 align="center">✦ O player azul-noite que mora no seu desktop ✦</h3>

<p align="center">
  <img src="https://img.shields.io/badge/Fedora-45-4F8CFF?style=for-the-badge&labelColor=0A0E1A&logo=fedora&logoColor=8FB8FF" alt="Fedora 45">
  <img src="https://img.shields.io/badge/AppImage-qualquer%20distro-6C7CFF?style=for-the-badge&labelColor=0A0E1A" alt="AppImage">
  <img src="https://img.shields.io/badge/Electron-app-8FB8FF?style=for-the-badge&labelColor=0A0E1A&logo=electron&logoColor=8FB8FF" alt="Electron">
  <img src="https://img.shields.io/badge/MPRIS-pr%C3%B3prio-8FB8FF?style=for-the-badge&labelColor=0A0E1A" alt="MPRIS próprio">
  <img src="https://img.shields.io/badge/Wayland-nativo-4F8CFF?style=for-the-badge&labelColor=0A0E1A&logo=wayland&logoColor=8FB8FF" alt="Wayland">
  <img src="https://img.shields.io/badge/licen%C3%A7a-MIT-DCE6FF?style=for-the-badge&labelColor=0A0E1A" alt="MIT">
</p>

<p align="center">
  <a href="#-comece-em-3-comandos"><b>Instalar</b></a> ·
  <a href="#documentação"><b>Documentação</b></a> ·
  <a href="#atalhos-principais"><b>Atalhos</b></a> ·
  <a href="#como-restaurar"><b>Restaurar</b></a> ·
  <a href="#identidade-visual"><b>Marca</b></a>
</p>

<p align="center"><img src="assets/readme/divisoria.svg" width="100%" alt=""></p>

# ✦ Sidera Música

**Sidera Música** é o player de música do [Sidera](https://github.com/EduNas27/sidera): um app para
Linux — azul-noite, minimalista e entregue com **só arquivos locais** — feito para o shell
[Noctalia](https://github.com/noctalia-dev/noctalia) e o compositor Wayland
[Umbriel](https://github.com/noctalia-dev/umbriel). Biblioteca por álbuns, artistas, gêneros,
compositores e pastas, tela **Tocando agora** com a capa no centro, letras sincronizadas, equalizador
de 10 bandas, playlists M3U/M3U8, estatísticas de escuta, bandeja do sistema e um **MPRIS próprio**
que leva a capa e os controles para o painel de mídia do Noctalia.

> [!TIP]
> Tudo fica no seu computador: **sem conta, sem internet e sem atualização automática**. O app lê
> as suas pastas, guarda o que já leu e só grava nos arquivos quando **você** edita as tags.

| Tocando agora | Biblioteca |
|---|---|
| ![Tocando agora](capturas/tocando-agora.png) | ![Biblioteca](capturas/biblioteca.png) |
| **Playlists** | **Estatísticas** |
| ![Playlists](capturas/playlists.png) | ![Estatísticas](capturas/estatisticas.png) |

### ✦ Em números

| 10 | 10 | 0,5×–2× | 1 janela |
|:---:|:---:|:---:|:---:|
| bandas no equalizador | predefinições (e as suas) | de velocidade | só uma instância, mesmo na bandeja |

### ✦ Comece em 3 comandos

```sh
sudo dnf install ./Sidera-Musica-1.4.1-x86_64.rpm
# abra pelo launcher: Ctrl+Espaço → "Sidera Música"
# na tela "Bem-vindo ao Sidera Música", marque a sua pasta de músicas
```

O RPM da aba [Releases](https://github.com/EduNas27/sidera-music/releases) instala o app em
`/opt/Sidera Música` e cria o atalho **Sidera Música** no launcher; o `dnf` baixa sozinho o que
faltar (GTK, NSS etc.). Outras distros: use o AppImage.

Depois, é só abrir e escolher a pasta. Detalhes por distro em [Instalação](#instalação).

## Sumário

- [Documentação](#documentação)
- [No terminal: Sidera Música TUI](#no-terminal-sidera-música-tui)
- [Instalação](#instalação)
- [Atalhos principais](#atalhos-principais)
- [App Sidera Música](#app-sidera-música)
- [Como restaurar](#como-restaurar)
- [Estrutura](#estrutura)
- [Histórico](#histórico)
- [Identidade visual](#identidade-visual)
- [Licença e créditos](#licença-e-créditos)
- [Painel de mídia, bandeja e notificações](#painel-de-mídia-bandeja-e-notificações)

## Documentação

<table>
<tr>
<td width="96" align="center"><img src="assets/branding/sidera-musica-icone.png" width="56" alt=""></td>
<td>

**[Sidera Música — guia de uso](#app-sidera-música)** · v1.3.1<br>
Instalação por RPM ou AppImage, primeira abertura e fontes, **Tocando agora** (letras, fila, mini
player), biblioteca, playlists M3U/M3U8, estatísticas, equalizador, crossfade, ReplayGain, bandeja e
integração com o painel de mídia do Noctalia, mais como restaurar e resolver problemas comuns.

</td>
</tr>
</table>

O Sidera Música faz parte do [Sidera](https://github.com/EduNas27/sidera), mas funciona sozinho: não
precisa do restante do tema para tocar.

| Guia | Para quê |
|---|---|
| [Instalação](#instalação) | RPM para Fedora, AppImage para qualquer distro, o que o app detecta na hora |
| [App Sidera Música](#app-sidera-música) | Cada tela, a primeira abertura, a leitura da biblioteca, letras, playlists e som |
| [Sidera Música TUI](docs/sidera-musica-tui.md) | A versão de terminal (`sidera-musica-tui`): teclas, letra, paleta de comandos, timer e modo compacto |
| [Como restaurar](#como-restaurar) | Voltar uma versão, recomeçar as fontes e resolver problemas comuns |
| [Releases](https://github.com/EduNas27/sidera-music/releases) | RPM e AppImage de cada versão |

<p align="center"><img src="assets/readme/divisoria.svg" width="100%" alt=""></p>

## No terminal: Sidera Música TUI

O mesmo player dentro do terminal, com biblioteca, fila, playlists, equalizador, letra sincronizada e
visualizador. Vem no RPM do app e abre com `sidera-musica-tui`; há também um RPM só dele. O melhor
terminal para ele é o Kitty, que mostra a capa como imagem.

![Layout Centralizado, com a fila e as playlists](assets/capturas/tui-layout-centralizado.png)

| Letra | Palco |
|---|---|
| ![Layout Letra](assets/capturas/tui-layout-letra.png) | ![Layout Palco](assets/capturas/tui-layout-palco.png) |

**[Manual](docs/manual-sidera-musica-tui.md)**, passo a passo ([PDF](docs/Sidera%20M%C3%BAsica%20%E2%80%94%20Manual%20da%20vers%C3%A3o%20de%20terminal.pdf)) · **[Guia](docs/sidera-musica-tui.md)**, com todas as teclas

## Instalação

Requisitos: uma sessão Wayland (o app abre direto nela). Com o Noctalia, o painel de mídia mostra a
capa e os controles pelo MPRIS. O RPM puxa as dependências sozinho e o AppImage é um arquivo só.

### Fedora

Baixe o RPM na aba [Releases](https://github.com/EduNas27/sidera-music/releases) e instale:

```sh
sudo dnf install ./Sidera-Musica-1.4.1-x86_64.rpm
```

Testado no Fedora 45. O pacote instala em `/opt/Sidera Música`, cria o atalho no launcher e traz as
dependências. Instalar um RPM mais novo por cima **atualiza** o app. Para remover:
`sudo dnf remove sidera-musica`.

### AppImage (qualquer distro)

```sh
chmod +x Sidera-Musica-*.AppImage
./Sidera-Musica-*.AppImage
```

Se o AppImage não abrir no Fedora, falta a biblioteca do FUSE 2 (o Fedora novo vem só com o FUSE 3):

```sh
sudo dnf install fuse-libs
```

### Arch Linux (e derivados)

Use o AppImage. O mesmo projeto também pode gerar pacote para o `pacman`
(veja [Estrutura](#estrutura)), mas ele ainda não é publicado.

### Atualizar e desinstalar

- **Antes de atualizar**, feche o app que estiver na bandeja: botão direito no ícone → *Sair*.
- **Atualizar:** instale o RPM novo com o mesmo comando.
- **Voltar uma versão:** `sudo dnf downgrade ./Sidera-Musica-<versão>-x86_64.rpm`.
- **Desinstalar:** `sudo dnf remove sidera-musica` (RPM) ou apague o AppImage.

### O que é detectado na hora

- **Pastas de músicas**, pelo idioma da instalação: `~/Músicas`, `~/Música` ou `~/Music`.
- **Noctalia**: se detectado, a notificação ao trocar de música vem desligada (o Noctalia já mostra
  a música); dá para ligar em *Configurações → Janela*.
- **D-Bus**: com ele o MPRIS manda título, artista, álbum, duração e capa; sem ele o app abre
  normalmente, só sem a integração.
- **Outro Sidera Música aberto**: o app abre **uma vez só**; abrir de novo pelo launcher traz de
  volta a janela da bandeja.
- **Pendrives e HDs externos**: entram sozinhos como fontes ao plugar.

## Atalhos principais

Os **atalhos de teclado são personalizáveis**: *Configurações → Atalhos* → **Alterar**, aperte a nova
combinação (`Esc` cancela) ou **Remover**. O painel de mídia do Noctalia também controla o app, pelo MPRIS.

| Tecla | Ação |
|---|---|
| `Espaço` | Tocar / pausar |
| `Ctrl+→` | Próxima música |
| `Ctrl+←` | Música anterior |
| `→` | Avançar 10 s |
| `←` | Voltar 10 s |
| `↑` / `↓` | Aumentar / diminuir o volume |
| `Ctrl+F` | Pesquisar |
| `Ctrl+P` | Abrir **Tocando agora** |

A lista tem mais ações (como **Mostrar letra**); todas aparecem em *Configurações → Atalhos*.

| Controle | Ação |
|---|---|
| Painel de mídia do Noctalia | Tocar/pausar, próxima, anterior, posição, volume, aleatório e repetir |
| Clique numa linha da letra | Pula para aquele trecho da música |
| Clique numa música da fila | Pula direto para ela |
| Arrastar na fila ou na playlist | Reordena |
| Botão direito no ícone da bandeja | Menu da bandeja; *Sair* fecha de vez |
| Fechar a janela | A música continua tocando na bandeja |
| Abrir de novo pelo launcher | Traz de volta a janela que já existe |

## App Sidera Música

O **app Sidera Música** (launcher: "Sidera Música") é uma janela Electron, com Wayland nativo, tema
**escuro** por padrão e tema **claro** opcional. O ícone é o mesmo símbolo do botão do Sidera na
barra: a estrela de quatro pontas com o furo no meio e as duas estrelinhas.

<p align="center"><img src="assets/branding/sidera-musica-icone.png" width="72" alt="Ícone do Sidera Música"></p>

O menu lateral tem **Minhas músicas**, **Recente**, **Tocando agora**, **Playlists**, **Estatísticas**,
**Fontes de música** e **Configurações e temas**, com a busca (**Pesquisar**) no topo.

| Tela | O que tem |
|---|---|
| Minhas músicas | Abas Álbuns, Artistas, Músicas, Gêneros, Compositores e Pastas, com ordenação (por exemplo, Adicionados recentemente). |
| Recente | O que foi tocado ou adicionado há pouco. |
| Tocando agora | Capa no centro sobre fundo desfocado, controles completos, Letra, Visualizador, Velocidade, Mini, Tela cheia e Fila. |
| Playlists | **Nova playlist** e **Importar M3U**; as suas playlists e as automáticas (Favoritas, Mais tocadas, Tocadas recentemente, Nunca tocadas, Adicionadas recentemente). |
| Estatísticas | Tempo ouvido, vezes que músicas tocaram, músicas diferentes, favoritas, últimos 14 dias, mais tocadas e artistas mais ouvidos. |
| Fontes de música | Pastas lidas pelo app, com o andamento de cada uma; adicionar, atualizar e remover. |
| Configurações e temas | Abas Aparência, Som, Janela, Atalhos e Sobre; tudo é salvo na hora. |

**Primeira abertura.** Aparece **Bem-vindo ao Sidera Música**, com as pastas de músicas que existirem
e a primeira já marcada. Dá para desmarcar, escolher outra pasta ou clicar em **Agora não**. Toda
fonte pode ser removida depois, inclusive a pasta Músicas; uma pasta dentro de outra já adicionada
vira parte dela.

**Leitura da biblioteca.** A biblioteca vai se preenchendo durante a leitura, e cada fonte mostra o
próprio andamento (“Analisando 2.050 de 3.002”, “Na fila”). A leitura dá no máximo **8 segundos por
arquivo**: se não der para ler as informações, o arquivo entra com o nome dele e a leitura continua.
Remover, adicionar ou atualizar uma fonte cancela a leitura em andamento e começa outra. Na primeira
vez, uma biblioteca grande leva alguns minutos; da segunda em diante é quase instantâneo, porque o
app guarda o que já leu. Formatos: **MP3, FLAC, OGG, Opus, M4A e WAV**.

**Tocando agora.** As barras de tempo, volume e equalizador ficam preenchidas até a bolinha e vazias
depois dela. Nessa tela a barra de baixo some, para não repetir os controles. Os botões do canto são
só ícone, e o nome aparece ao parar o mouse em cima:

| Botão | O que faz |
|---|---|
| Letra | Abre a letra ao lado da capa. |
| Visualizador | Barras ou ondas, à sua escolha. |
| Velocidade | De 0,5× a 2×. |
| Mini | Mini player (capa + controles). |
| Tela cheia | Tocando agora em tela cheia. |
| Fila | Painel lateral. |

![Tocando agora em tela cheia](capturas/tocando-agora-tela-cheia.png)

Em **Tela cheia**, a capa ocupa a tela toda sobre o fundo desfocado, sem a barra lateral; o botão de
reduzir, no canto, volta ao normal.

**Letras.** O app procura, nesta ordem: a letra que você escolheu no app, um `.lrc` ou `.txt` com o
mesmo nome da música na mesma pasta, e a letra embutida no arquivo. Uma letra `.lrc` destaca a linha
atual e acompanha a música. Sem letra, aparece **Escolher arquivo de letra**: o app guarda a escolhida
numa pasta própria e não mexe na sua pasta de músicas.

**Playlists.** Ao exportar, cada música vai com o caminho e também com artista, título e álbum. Ao
importar, o app procura cada música pelo caminho e, se o arquivo mudou de lugar, pelos metadados. As
automáticas são Favoritas, Mais tocadas, Tocadas recentemente, Nunca tocadas e Adicionadas recentemente.

**Editar informações.** Título, artista, álbum, gênero, ano, faixa e capa, de uma música ou do álbum
inteiro, gravados direto no arquivo.

**Som.** Equalizador de 10 bandas com 10 predefinições (e as suas), passagem entre músicas sem pausa
ou com crossfade, ReplayGain pelas tags, velocidade de 0,5× a 2×, escolha da saída de áudio e
visualizador em barras ou ondas.

**Estatísticas.** Quatro cartões (minutos de música ouvida, vezes que músicas tocaram, músicas
diferentes e favoritas), o gráfico dos **últimos 14 dias**, as **músicas mais tocadas** e os **artistas
mais ouvidos**. Tudo fica só neste computador, e **Apagar histórico** limpa tudo.

### Configurações

*Configurações e temas* tem cinco abas (**Aparência**, **Som**, **Janela**, **Atalhos** e **Sobre**) e
**tudo é salvo na hora**.

**Idioma** (aba Aparência): o mesmo do Sidera, português, inglês, espanhol, francês, alemão, italiano, chinês simplificado, japonês ou russo; vale quando o app abre de novo. Nomes de músicas, artistas, álbuns e playlists não são traduzidos. Os textos ficam em `src/idiomas/`: uma língua nova é um JSON a mais. A versão de terminal tem a mesma escolha em **F9 › Aparência › Idioma** e troca na hora; os textos dela ficam em `sidera-musica-tui/idiomas/`.

| Aparência | Som |
|---|---|
| ![Configurações: Aparência](capturas/config-aparencia.png) | ![Configurações: Som](capturas/config-som.png) |
| **Janela** | **Atalhos** |
| ![Configurações: Janela](capturas/config-janela.png) | ![Configurações: Atalhos](capturas/config-atalhos.png) |

- **Aparência:** tema **Escuro**, **Claro** ou **Seguir o sistema**; cores **Seguir o Sidera** (usa as
  cores do Noctalia quando ele existir e o azul Sidera quando não) ou **Cor própria**; opção de puxar a
  cor de destaque da capa do álbum; tamanho das capas (**Pequenas**, **Médias** ou **Grandes**).
- **Som:** equalizador com chave **Ligado**, predefinições, **Salvar como predefinição** e pré-amplificador
  mais 10 bandas (31 Hz a 16 kHz); passagem entre músicas **Sem pausa** ou **Crossfade**; mais abaixo,
  ReplayGain, velocidade e saída de áudio.
- **Janela:** ao fechar a janela, **Continuar tocando na bandeja** ou **Fechar o app** (com a bandeja
  ligada, para sair de vez use o menu da bandeja → *Sair*); notificação ao trocar de música **Ligada**
  ou **Desligada** (vem desligada quando o Noctalia é detectado).
- **Atalhos:** uma linha por ação, com **Alterar** e **Remover**.

## Como restaurar

- **Instalei uma versão e algo piorou:** volte uma versão com
  `sudo dnf downgrade ./Sidera-Musica-<versão>-x86_64.rpm` (os RPMs antigos ficam na aba Releases).
- **Quero começar do zero:** remova as fontes em *Fontes* e adicione de novo. O app relê tudo e volta a
  guardar o que leu.
- **Editei tags e me arrependi:** a edição grava direto no arquivo; use o backup dos seus arquivos.
- **O AppImage não abre:** `sudo dnf install fuse-libs`.
- **Dois ícones do Sidera na bandeja, ou o painel mostra a música errada:** havia dois apps abertos.
  Feche os dois (botão direito → *Sair*) e abra de novo; a partir da 1.2.1 o app abre uma vez só.
- **“Nenhuma fonte ainda” enquanto lê:** corrigido na 1.0.2; as fontes aparecem assim que o app abre.
- **Leitura parada num número fixo e o Remover não responde:** corrigido na 1.0.3 (limite de 8 s por
  arquivo; remover cancela a leitura).
- **A capa não aparece no painel de mídia:** confira se há um só app aberto e se o sistema tem D-Bus;
  se continuar, abra uma *issue*.
- **A primeira leitura está lenta:** normal em bibliotecas grandes; da segunda vez o app usa o que já
  leu.

## Estrutura

| Pasta | Conteúdo |
|---|---|
| `src/main.js` | Processo principal: janela, bandeja, instância única |
| `src/mpris.js` | MPRIS próprio (título, artista, álbum, duração, capa e comandos) |
| `src/preload.js` | Ponte entre o processo principal e a interface |
| `src/renderer/` | Interface (`index.html`, `style.css`, `app.js`) e o motor de áudio (`engine.js`) |
| `src/renderer/fonts/` | Outfit (300, 400, 500, 600) embutida no app |
| `scripts/afterPack.js` | Passo depois do empacotamento |
| `sidera-musica-tui/` | A versão de terminal, em Rust ([README do código](sidera-musica-tui/README.md)) |
| `docs/` | Manual e guia da versão de terminal, pendências |
| `build/linux/` | Atalho e scripts do RPM para a versão de terminal |
| `build/` e `src/icon.png` | Ícone do app |
| `assets/branding/` | Ícone do Sidera Música e logo da EduNasc |
| `assets/readme/` | Banner (SVG e PNG), divisória e paleta deste README |
| `capturas/` | Prints usados neste README |

O equalizador e o visualizador usam o Web Audio do próprio Chromium, que funciona com arquivos locais.

### Desenvolvimento

Requisitos: Node.js (testado com 22) e npm. Para os pacotes, também Rust e `alsa-lib-devel`, porque a versão
de terminal vai junto.

```sh
git clone https://github.com/EduNas27/sidera-music.git ~/sidera-music
cd ~/sidera-music
npm install
npx electron .          # roda direto, sem empacotar
npm run dist:rpm        # compila a versão de terminal e gera o RPM em dist/
npm run dist            # o mesmo, em AppImage
```

## Histórico

Só por versão; o detalhe de cada mudança está no `git log`. Para voltar uma versão:
`sudo dnf downgrade ./Sidera-Musica-<versão>-x86_64.rpm`.

| Versão | Mudança | Onde na interface | Como desfazer |
|---|---|---|---|
| 1.4.1 | Licenças de todos os projetos usados, com os textos, no repositório e dentro dos pacotes (versão de terminal 1.3.1). |
| 1.4.0 | O app e a versão de terminal (1.3.0) em nove línguas: português, inglês, espanhol, francês, alemão, italiano, chinês simplificado, japonês e russo. A tela Sobre mostra a versão certa | Configurações → Aparência → Idioma; no terminal, F9 › Aparência › Idioma | Voltar para a 1.3.2 |
| 1.3.2 | Traz o **Sidera Música TUI 1.2.0**: cinco layouts em Tocando agora (Clássico, Centralizado, Letra, Palco e Zen), painel Fila / Playlists e modo compacto em pé ou deitado; [manual](docs/manual-sidera-musica-tui.md). O app gráfico não mudou | `sidera-musica-tui`, tecla Shift+M | Voltar para a 1.3.1 |
| 1.3.1 | Traz o **Sidera Música TUI 1.1.0**: tudo pela parte de baixo do teclado, paleta de comandos, letra sincronizada, timer para dormir e desfazer. O app gráfico não mudou | Comando `sidera-musica-tui` | Voltar para a 1.3.0 |
| 1.3.0 | Vem junto o **Sidera Música TUI**, a versão de terminal, com comando e atalho próprios | Comando `sidera-musica-tui` | Voltar para a 1.2.1 |
| 1.2.1 | O app abre **uma vez só**: abrir de novo pelo launcher traz a janela da bandeja, e o painel de mídia deixa de mostrar a música errada | Bandeja e painel de mídia | Voltar para a 1.2.0 |
| 1.2.0 | Motor de áudio novo (equalizador de 10 bandas, crossfade, ReplayGain, velocidade, saída de áudio, visualizador), playlists M3U/M3U8, favoritas, automáticas, estatísticas, abas Gêneros, Compositores e Pastas, edição de tags, atalhos personalizáveis, tema claro, bandeja, notificação opcional e barras preenchidas até a bolinha | Configurações, Playlists, Estatísticas, Biblioteca | Voltar para a 1.1.0 |
| 1.1.0 | **Tocando agora** novo (capa centralizada, controles completos, Letra/Mini/Fila), letras `.lrc` sincronizadas e **MPRIS próprio** com a capa | Tocando agora | Voltar para a 1.0.3 |
| 1.0.3 | Tela de boas-vindas na primeira abertura, Remover funcionando, limite de 8 s por arquivo e fim das fontes duplicadas | Fontes | Voltar para a 1.0.2 |
| 1.0.2 | Fontes aparecem durante a leitura com o andamento de cada uma, leitura mais rápida e novo símbolo | Fontes | Voltar para a 1.0.1 |
| 1.0.1 | Lançador que abre direto no Wayland e pacote RPM | — | Voltar para a 1.0.0 |
| 1.0.0 | Primeira versão (AppImage) | — | Apagar o AppImage |

## Identidade visual

<p align="center"><img src="assets/readme/paleta.svg" width="100%" alt="Paleta Sidera"></p>

| Cor | Hex | Uso |
|---|---|---|
| Noite | `#0A0E1A` | Fundo principal |
| Superfície | `#121829` | Cartões, painéis, barra |
| Azul Sidera | `#4F8CFF` | Acento, bordas com foco, seleção |
| Azul estrela | `#8FB8FF` | Títulos, ícones, destaques |
| Índigo | `#6C7CFF` | Detalhes secundários |
| Névoa | `#DCE6FF` | Texto claro |
| Contorno | `#2A3550` | Linhas e bordas |
| Rosa (opcional) | `#E46A9A` | Acento da paleta Rosa |

Fontes: **Outfit** (interface e títulos) e **JetBrains Mono** (rótulos técnicos e o wordmark do
banner). O ícone do app e o logo da EduNasc ficam em [`assets/branding/`](assets/branding/); as
imagens deste README ficam em [`assets/readme/`](assets/readme/).

## Licença e créditos

O Sidera Música (código, scripts e imagens deste repositório) é distribuído sob a
[licença MIT](LICENSE).

A marca (ícone do Sidera Música e logo da EduNasc) fica em [`assets/branding/`](assets/branding/).

O Sidera Música vem sem garantia e usa projetos de terceiros, que têm as próprias licenças. A lista completa, com os
textos, está em [LICENCAS-DE-TERCEIROS.md](LICENCAS-DE-TERCEIROS.md). Os principais:

| Projeto | Licença |
|---|---|
| [Electron](https://www.electronjs.org/) e electron-builder | MIT |
| [Noctalia](https://github.com/noctalia-dev/noctalia) (shell, integração por MPRIS; não vai no pacote) | Apache-2.0, MIT e outras |
| [Outfit](https://fonts.google.com/specimen/Outfit) (fonte, embutida no app) | SIL Open Font License 1.1 |
| [JetBrains Mono](https://www.jetbrains.com/lp/mono/) (fonte técnica) | SIL Open Font License 1.1 |

<p align="center"><img src="assets/readme/divisoria.svg" width="100%" alt=""></p>

<p align="center">
  <img src="assets/branding/sidera-musica-icone.png" width="56" alt="✦"><br>
  <i>“Solidão entre as estrelas. Dentro de mim mesmo me perdi e, dentro de mim mesmo, hei de me encontrar.”</i><br>
  <sub>— EduNasc</sub>
</p>

<p align="center">
  <sub>Sidera Música é um produto</sub><br>
  <img src="assets/branding/edunasc-logo-completo-fundo-escuro.png" alt="EduNasc" width="200">
</p>

## Painel de mídia, bandeja e notificações

- **Painel de mídia**: o app tem um **MPRIS próprio**, no lugar do controle embutido do Electron
  (que não manda a capa). O painel recebe título, artista, álbum, duração e **capa**, e aceita
  tocar/pausar, próxima, anterior, posição, volume, aleatório e repetir.
- **Bandeja**: fechar a janela deixa a música tocando. O app abre **uma vez só**; abrir de novo pelo
  launcher traz de volta a janela que já existe.
- **Notificação ao trocar de música**: vem desligada quando o Noctalia é detectado; ligue em
  *Configurações → Janela*.

Ainda por confirmar em mais máquinas: o ícone da bandeja dentro do Noctalia e a lista de saídas de
áudio. A versão Android (APK) está adiada.
