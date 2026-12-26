# Manual do Sidera Música TUI 1.2.0

Como usar o player no dia a dia, passo a passo. A lista completa de teclas, a compatibilidade com terminais e os detalhes técnicos estão no [guia](sidera-musica-tui.md).

**Neste manual:** [Instalar](#1-instalar-e-abrir) · [Primeira vez](#2-primeira-vez) · [O essencial](#3-o-essencial) · [Achar e tocar](#4-achar-e-tocar-músicas) · [Layouts](#5-escolher-o-layout) · [Modo compacto](#6-modo-compacto) · [Fila](#7-fila) · [Playlists](#8-playlists-e-favoritas) · [Letra](#9-letra) · [Som](#10-som) · [Timer](#11-timer-para-dormir) · [Deixar do seu jeito](#12-deixar-do-seu-jeito) · [Problemas](#13-se-algo-der-errado)

## 1. Instalar e abrir

Na pasta onde está o pacote:

```
sudo dnf install ./sidera-musica-tui-1.2.0-1.x86_64.rpm
```

Se você usa o app gráfico, instale no lugar dele o `Sidera-Musica-1.3.2-x86_64.rpm`, que já traz a versão de terminal.

| Comando | O que faz |
|---|---|
| `sidera-musica-tui` | abre o player |
| `sidera-musica-tui --versao` | mostra a versão |
| `sidera-musica-tui --diagnostico` | confere o que o seu terminal consegue mostrar |
| `sidera-musica-tui --ajuda` | mostra as opções |

Para abrir com um nome curto, ponha um alias no `~/.zshrc`:

```
alias sm='sidera-musica-tui'
```

Só um player abre por vez. O melhor terminal para ele é o **Kitty**, que mostra a capa como imagem e a letra em tamanho grande.

## 2. Primeira vez

1. O app oferece as pastas de música que encontrar (`~/Músicas`, `~/Música` e `~/Music`). Aceite, escolha outra pasta ou pule.
2. A leitura roda em segundo plano, e você já pode usar o app enquanto isso.
3. Aperte **Alt+B** para abrir a Biblioteca, escolha algo com as setas e aperte **Enter**.

Para adicionar outra pasta ou um PC da rede depois, vá em **F9 › Fontes de música**. Pendrives e HDs externos aparecem sozinhos.

## 3. O essencial

Com estas teclas você já usa quase tudo:

| Tecla | O que faz |
|---|---|
| **Espaço** | toca / pausa |
| **Z** · **B** | música anterior · próxima |
| **,** · **.** | volta · avança 10 segundos |
| **Ctrl+↑** · **Ctrl+↓** | volume |
| **M** | mudo |
| **↑ ↓** e **Enter** | escolhe e abre ou toca |
| **Shift+M** | troca o layout de Tocando agora |
| **Alt+M** | modo compacto |
| **Alt+Espaço** | paleta de comandos: acha qualquer função, música ou playlist pelo nome |
| **?** | ajuda com todas as teclas |
| **Ctrl+C** | sai |

Esqueceu uma tecla? Aperte **Alt+Espaço**, digite um pedaço do que você quer e aperte **Enter**. O mouse também funciona em abas, botões, listas, barra de tempo e volume.

**Trocar de tela:**

| Tecla | Tela | Tecla | Tela |
|---|---|---|---|
| **Alt+F** | Fila | **Alt+L** | Playlists |
| **Alt+B** | Biblioteca | **Alt+H** | Estatísticas |
| **Alt+A** | Tocando agora | **Alt+G** | Equalizador |
| **/** | Busca | **Alt+C** | Configurações |

As teclas **F1** a **F9** também funcionam, como mostra o alto da tela.

## 4. Achar e tocar músicas

- **Biblioteca (Alt+B):** **;** troca entre Artistas, Álbuns, Gêneros e Pastas. **→** abre um item, **←** fecha e **Enter** toca. **Ctrl+F** filtra a lista.
- **Busca (/):** digite, aperte **Enter** para ir aos resultados e **Enter** de novo para tocar.
- **Sem interromper o que toca:** **A** põe a música no fim da fila, e **Shift+A** a deixa como a próxima.
- **Corrigir nome, artista ou capa:** **Ctrl+G** abre o editor. Ele grava no próprio arquivo de música.

## 5. Escolher o layout

Aperte **Alt+A** para abrir Tocando agora e **Shift+M** para passar de um layout ao outro. Você também pode clicar no nome dele no rodapé ou procurar "layout" na paleta. O app lembra o último que você usou.

### Clássico: tudo à vista

Capa e visualizador à esquerda; informações, controles e as próximas músicas à direita. **Ç** troca a lista "A seguir" pela letra.

![Layout Clássico](../assets/capturas/tui-layout-classico.png)

### Centralizado: com a fila e as playlists ao lado

![Layout Centralizado](../assets/capturas/tui-layout-centralizado.png)

Para ouvir uma playlist sem sair daqui:

1. Aperte **;** para ir à aba **Playlists**.
2. Escolha com **↑ ↓**.
3. Aperte **Enter**, ou clique em **▶ ouvir**.

A playlist **substitui a fila atual** e começa a tocar. O nome dela aparece no alto do painel. Na aba **Fila**, **Enter** toca a música escolhida.

**\\** esconde o painel e deixa a capa no meio da tela; **\\** de novo o traz de volta. Em qualquer outra tela, **\\** abre direto este layout com o painel.

### Letra: para cantar junto

A linha atual fica grande, e as outras se apagam até as bordas. **J K** escolhem uma linha, **Enter** pula para ela e **N** volta a seguir a música.

![Layout Letra](../assets/capturas/tui-layout-letra.png)

### Palco: o visualizador na tela toda

**Shift+V** troca entre barras e ondas. Se nada se mexer, veja se o visualizador está ligado (**Alt+V**).

![Layout Palco](../assets/capturas/tui-layout-palco.png)

### Zen: só a capa e o céu

Sem abas nem botões, mas todas as teclas continuam valendo. **Shift+M** sai dele e vai para o Clássico.

![Layout Zen](../assets/capturas/tui-layout-zen.png)

## 6. Modo compacto

**Alt+M** deixa só o player na janela, e **Alt+M** de novo volta às telas. Ele se arruma sozinho: **em pé** numa janela alta e estreita, **deitado** numa janela larga.

<p align="center"><img src="../assets/capturas/tui-compacto-em-pe.png" width="320" alt="Compacto em pé"></p>
<p align="center"><img src="../assets/capturas/tui-compacto-deitado.png" width="600" alt="Compacto deitado"></p>

Nele, as setas mudam de função: **← →** mexem no tempo e **↑ ↓** no volume.

Numa janela menor que 100×30 (colunas × linhas), o compacto abre sozinho e some quando ela cresce. Se foi você que ligou com **Alt+M**, ele fica até você desligar. Abaixo de 60×20 só existe o compacto: aumente a janela para ver as telas.

## 7. Fila

Abra com **Alt+F**.

| Tecla | O que faz |
|---|---|
| **Enter** | toca a música escolhida |
| **Shift+K** · **Shift+J** | sobe · desce a música na fila |
| **D** | tira da fila |
| **Shift+D** | limpa a fila, sem parar a música atual |
| **Ctrl+Z** | desfaz a última remoção ou limpeza |
| **Ctrl+S** | salva a fila como playlist |
| **S** · **Shift+S** | aleatório · repetir (não, tudo, esta música) |

O **Ctrl+Z** também recupera playlists excluídas. Ele guarda até 20 passos, enquanto o app estiver aberto.

## 8. Playlists e favoritas

- **Criar:** **Ctrl+N** na tela Playlists (**Alt+L**).
- **Adicionar uma música:** escolha a música e aperte **Shift+L**.
- **Renomear ou excluir:** **Ctrl+G** ou **D** com a playlist escolhida.
- **Favoritar:** **F** põe ou tira o ♥. **Shift+F** mostra só as favoritas.
- **Trazer ou levar para outro app:** **Ctrl+B** importa e **Ctrl+X** exporta em M3U8. É assim que as playlists passam entre a TUI e o app gráfico, que guardam os dados separados.

Cinco playlists se montam sozinhas: Favoritas, Mais tocadas, Tocadas recentemente, Nunca tocadas e Adicionadas recentemente.

## 9. Letra

**Ç** mostra e esconde a letra. No Clássico, ela entra no lugar de "A seguir"; nos outros, o app vai para o layout Letra e volta.

O app não baixa letras da internet. Para uma música ter letra, use um destes jeitos:

- deixe um arquivo `.lrc` ou `.txt` com o mesmo nome da música, na mesma pasta;
- aperte **Ctrl+K** e escolha o arquivo;
- use músicas que já tragam a letra gravada.

Só arquivos com tempos, como os `.lrc`, acompanham a música. Um `.txt` comum aparece parado.

## 10. Som

- **Equalizador (Alt+G):** **Enter** liga, **;** passa pelas predefinições, **← →** escolhem a banda e **↑ ↓** ajustam. **Ctrl+S** salva a sua.
- **Velocidade:** **Ctrl+,** diminui, **Ctrl+.** aumenta e **Ctrl+;** volta ao normal. O tom muda junto.
- **Em F9 (Alt+C):** passagem entre músicas (sem pausa ou com crossfade), ReplayGain para igualar os volumes e a saída de áudio.

## 11. Timer para dormir

1. Aperte **Alt+Z**.
2. Escolha 15, 30, 45, 60 ou 90 minutos, ou o fim da música atual.

O tempo que falta aparece no alto, e no último minuto o volume baixa aos poucos. **Alt+Z** de novo cancela.

## 12. Deixar do seu jeito

Tudo fica em **F9** (ou **Alt+C**). **;** passa de uma seção para a outra.

| Quero… | Onde |
|---|---|
| abrir sempre no mesmo layout | **Aparência**: desligue "Lembrar o último layout" e escolha o "Layout padrão ao abrir" |
| começar com o painel fechado | **Aparência**: "Painel Fila / Playlists aberto" |
| mudar a cor | **Aparência**: seguir o Sidera, cor própria ou cor da capa (**Shift+C**) |
| barras, ondas ou nada | **Visualizador e capa** |
| trocar uma tecla | **Teclas**: se ela já tiver dono, o app avisa e deixa trocar as duas de lugar |
| voltar as teclas ao padrão | **Teclas**: **D** volta uma, "Restaurar padrões" volta todas |

## 13. Se algo der errado

| O que acontece | O que fazer |
|---|---|
| A versão nova não abre, ou não há layouts | Confira com `sidera-musica-tui --versao`. Deve ser 1.2.0; se não for, instale o pacote novo e abra o player de novo. |
| Ele avisa que o player já está aberto | Feche o que está no outro terminal com **Ctrl+C**. |
| Só aparece o modo compacto | A janela está pequena. Aumente-a, ou aperte **Alt+M** se ela tiver pelo menos 60×20. |
| Símbolos aparecem como quadradinhos | Rode `--diagnostico` e instale as fontes que ele indicar. |
| A capa sai quadriculada | O terminal não mostra imagens. Use o Kitty. |
| A linha da letra não fica grande | Precisa do Kitty 0.40 ou mais novo. |
| **Ctrl+,** **Ctrl+.** ou **Ctrl+;** não funcionam | O terminal não envia essas teclas. Use **F9 › Velocidade**. |
| Uma música Opus é pulada | O app ainda não toca Opus. |
| Uma música nova não aparece | **Ctrl+L** atualiza a biblioteca. |

O que ainda falta fazer está nas [pendências](pendencias.md#sidera-música-tui).
