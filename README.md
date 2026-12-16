# IdleDock

Aplicativo desktop leve (**Tauri v2 + Rust + WebView2 + React**) criado para rodar múltiplos jogos *idle* de navegador simultaneamente economizando memória RAM.

## Recursos do MVP

- **Layouts flexíveis & Split-screen**:
  - **1 Tela** (`Ctrl+1`)
  - **Dividir no meio — Lado a lado** (`Ctrl+2`) com barra divisória arrastável e presets (`35/65`, `50/50`, `65/35`)
  - **Dividir no meio — Cima / Baixo** (`Ctrl+3`) com divisória arrastável
  - **Grade 2×2** (`Ctrl+4`) para acompanhar até 4 jogos ao mesmo tempo
  - Botão **Trocar de lado**, **Zoom por jogo (50%–150%)**, **Reload** e **URL inicial**
- **Economia real de RAM e CPU**:
  - **Ambiente WebView2 compartilhado**: todos os jogos (exceto os marcados com *Sessão Isolada*) compartilham um único processo Browser/GPU/Rede do WebView2.
  - **Flags Chromium de baixa memória**: desativa `BackForwardCache` e recursos supérfluos, otimiza heap V8 (`--optimize-for-size`) e limita cache de disco.
  - **API nativa `MemoryUsageTargetLevel = LOW`** do WebView2.
  - **Modo Eco por jogo**: limita `requestAnimationFrame` (1–30 FPS), pausa animações CSS e mantém `document.hidden = false` (Keep-Alive) para os idles não pararem de farmar em 2º plano.
  - **Hibernação nativa (`TrySuspend` / `Resume`)**: congela o processo do jogo (~0% CPU e baixa RAM) preservando o estado da página, com suporte opcional a **Modo Pulso** (acorda 20s a cada X minutos e volta a hibernar).
  - **Desligar processo (0 MB)**: fecha o WebView do jogo liberando 100% da RAM mantendo login/saves no disco.
  - **Bloqueio de anúncios e trackers** na camada nativa de rede do WebView2 (+ bloqueio opcional de vídeos/streams).
  - **Monitor de RAM em tempo real + Limpar RAM**: acompanha processos `msedgewebview2.exe` filhos do IdleDock e executa limpeza de Working Set (manual ou automática periódica).
- **Áudio**:
  - Mute nativo individual por jogo (`ICoreWebView2_8::SetIsMuted`) e **Mutar Tudo** (`Ctrl+M`).
- **System Tray**:
  - Minimiza para a bandeja do Windows mantendo seus jogos farmando em 2º plano.

## Como rodar

### Modo desenvolvimento (hot-reload)
```powershell
npm run tauri dev
```

### Gerar executável / instalador otimizado (Release)
```powershell
npm run tauri build
```
O executável ficará em `src-tauri/target/release/idledock.exe` e os instaladores em `src-tauri/target/release/bundle/`.
