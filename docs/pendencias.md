# Pendências

## Sidera Música
- [ ] Testar a conexão com PCs da rede (Samba/SSH) com um servidor de verdade.
- [ ] Conferir a bandeja e a lista de saídas de áudio dentro do Noctalia.
- [ ] A tela **Sobre** do app gráfico ainda diz “1.2.1”: o número está escrito direto em `src/renderer/app.js`, e a 1.3.0, a 1.3.1 e a 1.3.2 só mexeram no empacotamento (o pedido era não mexer no app gráfico).
- [ ] AppImage da 1.3.2: só o RPM foi gerado (o AppImage nos exemplos de instalação ainda é o da 1.3.1).
- [ ] Versão para Android (APK), adiada. Ideias já levantadas: músicas da memória do celular e do cartão SD; letras, playlists, favoritas e estatísticas; playlists passando entre PC e celular por arquivo M3U8.

## Sidera Música TUI
- [ ] Testar no **foot** e no **GNOME Console** (capa em Sixel): nenhum dos dois estava instalado no PC dos testes.
- [ ] Testar num **TTY de verdade** (Ctrl+Alt+F3). Só foi simulado com `TERM=linux` dentro do Kitty.
- [ ] Testar a conexão com PCs da rede (Samba/SSH) com um servidor de verdade (o mesmo item do app gráfico).
- [ ] Tocar **Opus**: o Symphonia ainda não decodifica Opus. Essas músicas aparecem na biblioteca, mas não tocam (o app pula para a próxima).
- [ ] Velocidade sem mudar o tom (hoje é como um toca-discos: mais rápido fica mais agudo).
- [ ] Binário estático (musl): não sai por causa da `libasound` dinâmica do `alsa-sys`.
- [ ] Conferir as teclas novas no Umbriel de verdade: os testes foram no Kitty com teclado ABNT2 numa tela virtual, e os atalhos do sistema foram conferidos só pelos arquivos de configuração.
- [ ] Conferir os layouts e o compacto no Kitty de verdade, com a fonte e o tema do dia a dia: os testes foram no Kitty 0.48 numa tela virtual, com músicas de teste.
- [ ] Letra em tamanho dobrado fora do Kitty: depende de o terminal ter o protocolo de texto do Kitty (OSC 66). Sem ele, a linha atual fica no tamanho normal.
- [ ] O nome do fluxo de áudio no mixer do sistema aparece como `cpal-pulseaudio-…` em vez de “Sidera Música”.
