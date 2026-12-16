import React from "react";
import {
  ArrowLeftRight,
  EyeOff,
  Home,
  KeyRound,
  Leaf,
  Maximize2,
  Minimize2,
  Moon,
  Play,
  Plus,
  RefreshCw,
  ShieldCheck,
  Volume2,
  VolumeX,
  X,
  ZoomIn,
  ZoomOut,
} from "lucide-react";
import type { GameConfig, GameRuntimeInfo } from "../types";

interface SlotPaneProps {
  slotIndex: number;
  selected: boolean;
  canSwap: boolean;
  isFocused: boolean;
  backgroundEcoCount: number;
  game: GameConfig | null;
  runtimeInfo: GameRuntimeInfo | null;
  globalMuted: boolean;
  allGames: GameConfig[];
  allRuntime: Record<string, GameRuntimeInfo>;
  isDraggingDivider: boolean;
  viewportRef: (el: HTMLDivElement | null) => void;
  onSelectSlot: () => void;
  onOpenGameHere: (gameId: string) => void;
  onAddNewGame: () => void;
  onSwapSlot: () => void;
  onToggleFocus: (gameId: string) => void;
  onFillLogin: (gameId: string) => void;
  onEditGame: (game: GameConfig) => void;
  onReload: (gameId: string) => void;
  onGoHome: (gameId: string) => void;
  onChangeZoom: (gameId: string, nextZoom: number) => void;
  onToggleMute: (gameId: string) => void;
  onToggleEco: (gameId: string) => void;
  onToggleSuspend: (gameId: string) => void;
  onHideToBackground: (gameId: string) => void;
  onUnload: (gameId: string) => void;
}

export const SlotPane: React.FC<SlotPaneProps> = ({
  slotIndex,
  selected,
  canSwap,
  isFocused,
  backgroundEcoCount,
  game,
  runtimeInfo,
  globalMuted,
  allGames,
  allRuntime,
  isDraggingDivider,
  viewportRef,
  onSelectSlot,
  onOpenGameHere,
  onAddNewGame,
  onSwapSlot,
  onToggleFocus,
  onFillLogin,
  onEditGame,
  onReload,
  onGoHome,
  onChangeZoom,
  onToggleMute,
  onToggleEco,
  onToggleSuspend,
  onHideToBackground,
  onUnload,
}) => {
  const status = runtimeInfo?.status ?? "unloaded";
  const isMuted = game ? globalMuted || (runtimeInfo ? runtimeInfo.is_muted : game.muted) : false;
  const blockedCount = runtimeInfo?.blocked_requests ?? 0;

  return (
    <div
      className={`flex flex-col min-w-0 min-h-0 h-full w-full rounded-xl overflow-hidden border transition-colors bg-zinc-950 ${
        isFocused
          ? "border-emerald-500/70 shadow-lg shadow-emerald-500/5"
          : selected
          ? "border-emerald-500/50"
          : "border-zinc-800/90"
      }`}
    >
      {/* Pane Header (36px) */}
      <div
        onClick={onSelectSlot}
        className={`h-9 shrink-0 px-2.5 flex items-center justify-between gap-2 border-b cursor-pointer ${
          isFocused
            ? "bg-emerald-950/30 border-emerald-500/30"
            : selected
            ? "bg-zinc-900 border-zinc-800"
            : "bg-zinc-900/70 border-zinc-800/70"
        }`}
      >
        <div className="flex items-center gap-2 min-w-0">
          <span
            className={`text-[10px] font-mono font-bold px-1.5 py-0.5 rounded shrink-0 ${
              isFocused || selected
                ? "bg-emerald-500 text-zinc-950"
                : "bg-zinc-800 text-zinc-400"
            }`}
          >
            {isFocused ? "FOCO" : `T${slotIndex + 1}`}
          </span>

          {game ? (
            <>
              <span
                className="w-2 h-2 rounded-full shrink-0"
                style={{ backgroundColor: game.color }}
              />
              <span className="text-xs font-semibold text-zinc-100 truncate">
                {game.name}
              </span>
              {game.isolated_profile && (
                <span
                  title="Sessão isolada (multi-conta sem conflito de login)"
                  className="inline-flex items-center gap-0.5 text-[10px] px-1.5 py-0.5 rounded bg-amber-500/15 text-amber-300 border border-amber-500/25 shrink-0"
                >
                  <KeyRound className="w-2.5 h-2.5" />
                  <span className="hidden xl:inline">Isolada</span>
                </span>
              )}
              {isFocused && backgroundEcoCount > 0 && (
                <span className="hidden md:inline-flex items-center gap-1 text-[10px] px-1.5 py-0.5 rounded bg-sky-500/15 text-sky-300 border border-sky-500/25 shrink-0">
                  {backgroundEcoCount} em economia (2 fps)
                </span>
              )}
              {blockedCount > 0 && (
                <span
                  title={`${blockedCount} anúncios/trackers bloqueados`}
                  className="hidden xl:inline-flex items-center gap-1 text-[10px] px-1.5 py-0.5 rounded bg-zinc-800 text-emerald-400 font-mono shrink-0"
                >
                  <ShieldCheck className="w-3 h-3" />
                  {blockedCount}
                </span>
              )}
            </>
          ) : (
            <span className="text-xs text-zinc-500 truncate">
              Tela vazia — escolha um jogo
            </span>
          )}
        </div>

        {/* Pane Controls */}
        <div
          className="flex items-center gap-0.5 shrink-0"
          onClick={(e) => e.stopPropagation()}
        >
          {game && (
            <button
              onClick={() => onToggleFocus(game.id)}
              title={
                isFocused
                  ? "Sair da tela cheia e voltar para as outras telas (Esc)"
                  : "Tela cheia neste jogo (deixa todas as outras janelas em economia de energia)"
              }
              className={`flex items-center gap-1 px-1.5 py-0.5 rounded text-[10px] font-semibold transition-colors cursor-pointer mr-0.5 ${
                isFocused
                  ? "bg-emerald-500 text-zinc-950 hover:bg-emerald-400"
                  : "bg-emerald-500/15 text-emerald-300 border border-emerald-500/30 hover:bg-emerald-500/25"
              }`}
            >
              {isFocused ? (
                <>
                  <Minimize2 className="w-3 h-3" />
                  <span>Voltar</span>
                </>
              ) : (
                <>
                  <Maximize2 className="w-3 h-3" />
                  <span className="hidden lg:inline">Tela Cheia</span>
                </>
              )}
            </button>
          )}

          {canSwap && !isFocused && (
            <button
              onClick={onSwapSlot}
              title="Trocar de posição com a outra tela"
              className="p-1 rounded text-zinc-400 hover:text-zinc-100 hover:bg-zinc-800 transition-colors cursor-pointer"
            >
              <ArrowLeftRight className="w-3.5 h-3.5" />
            </button>
          )}

          {game && (
            <>
              <button
                onClick={() =>
                  game.saved_email || runtimeInfo?.has_saved_password
                    ? onFillLogin(game.id)
                    : onEditGame(game)
                }
                title={
                  game.saved_email || runtimeInfo?.has_saved_password
                    ? `Preencher e entrar com o login salvo (${game.saved_email || "conta salva"})`
                    : "Configurar e salvar login específico desta conta"
                }
                className={`p-1 rounded transition-colors cursor-pointer ${
                  game.saved_email || runtimeInfo?.has_saved_password
                    ? "text-amber-300 bg-amber-500/15 hover:bg-amber-500/25"
                    : "text-zinc-500 hover:text-amber-300 hover:bg-zinc-800"
                }`}
              >
                <KeyRound className="w-3.5 h-3.5" />
              </button>

              <button
                onClick={() => onReload(game.id)}
                title="Recarregar jogo"
                className="p-1 rounded text-zinc-400 hover:text-zinc-100 hover:bg-zinc-800 transition-colors cursor-pointer"
              >
                <RefreshCw className="w-3.5 h-3.5" />
              </button>

              <button
                onClick={() => onGoHome(game.id)}
                title="Voltar para a URL inicial do jogo"
                className="p-1 rounded text-zinc-400 hover:text-zinc-100 hover:bg-zinc-800 transition-colors cursor-pointer"
              >
                <Home className="w-3.5 h-3.5" />
              </button>

              <div className="hidden sm:flex items-center bg-zinc-950/70 border border-zinc-800 rounded px-0.5 mx-0.5">
                <button
                  onClick={() => onChangeZoom(game.id, game.zoom - 0.1)}
                  title="Diminuir zoom"
                  className="p-0.5 text-zinc-400 hover:text-zinc-100 cursor-pointer"
                >
                  <ZoomOut className="w-3 h-3" />
                </button>
                <span className="text-[10px] font-mono text-zinc-400 px-1 min-w-[34px] text-center">
                  {Math.round(game.zoom * 100)}%
                </span>
                <button
                  onClick={() => onChangeZoom(game.id, game.zoom + 0.1)}
                  title="Aumentar zoom"
                  className="p-0.5 text-zinc-400 hover:text-zinc-100 cursor-pointer"
                >
                  <ZoomIn className="w-3 h-3" />
                </button>
              </div>

              <button
                onClick={() => onToggleMute(game.id)}
                title={isMuted ? "Ativar som deste jogo" : "Mutar este jogo"}
                className={`p-1 rounded transition-colors cursor-pointer ${
                  isMuted
                    ? "text-rose-400 bg-rose-500/15 hover:bg-rose-500/25"
                    : "text-zinc-400 hover:text-zinc-100 hover:bg-zinc-800"
                }`}
              >
                {isMuted ? (
                  <VolumeX className="w-3.5 h-3.5" />
                ) : (
                  <Volume2 className="w-3.5 h-3.5" />
                )}
              </button>

              <button
                onClick={() => onToggleEco(game.id)}
                title={
                  game.eco_mode
                    ? `Modo Eco ON (${game.eco_fps} FPS)`
                    : "Ativar Modo Eco"
                }
                className={`flex items-center gap-1 px-1.5 py-0.5 rounded text-[10px] font-medium transition-colors cursor-pointer ${
                  game.eco_mode
                    ? "text-emerald-300 bg-emerald-500/15 hover:bg-emerald-500/25"
                    : "text-zinc-500 hover:text-zinc-200 hover:bg-zinc-800"
                }`}
              >
                <Leaf className="w-3 h-3" />
                <span className="hidden md:inline">
                  {game.eco_mode ? `${game.eco_fps}fps` : "Eco"}
                </span>
              </button>

              <button
                onClick={() => onToggleSuspend(game.id)}
                title={
                  status === "suspended"
                    ? "Acordar jogo"
                    : "Hibernar processo (~0% CPU / baixa RAM)"
                }
                className={`p-1 rounded transition-colors cursor-pointer ${
                  status === "suspended"
                    ? "text-purple-300 bg-purple-500/20"
                    : "text-zinc-400 hover:text-purple-300 hover:bg-purple-500/15"
                }`}
              >
                {status === "suspended" ? (
                  <Play className="w-3.5 h-3.5" />
                ) : (
                  <Moon className="w-3.5 h-3.5" />
                )}
              </button>

              <button
                onClick={() => onHideToBackground(game.id)}
                title="Minimizar para 2º plano (continua farmando sem ocupar esta tela)"
                className="p-1 rounded text-zinc-400 hover:text-sky-300 hover:bg-sky-500/15 transition-colors cursor-pointer"
              >
                <EyeOff className="w-3.5 h-3.5" />
              </button>

              <button
                onClick={() => onUnload(game.id)}
                title="Fechar jogo e liberar 100% da RAM (mantém seu login/save)"
                className="p-1 rounded text-zinc-400 hover:text-rose-400 hover:bg-rose-500/15 transition-colors cursor-pointer"
              >
                <X className="w-3.5 h-3.5" />
              </button>
            </>
          )}
        </div>
      </div>

      {/* Viewport container: native WebView2 child maps pixel-for-pixel onto this box */}
      <div
        ref={viewportRef}
        onClick={onSelectSlot}
        className="flex-1 relative min-h-0 min-w-0 bg-zinc-950 overflow-hidden"
      >
        {isDraggingDivider && game && status !== "suspended" ? (
          <div className="absolute inset-0 flex flex-col items-center justify-center bg-zinc-900/80 border-2 border-dashed border-emerald-500/40 m-2 rounded-xl">
            <span
              className="w-3 h-3 rounded-full mb-2"
              style={{ backgroundColor: game.color }}
            />
            <span className="text-sm font-semibold text-zinc-200">{game.name}</span>
            <span className="text-xs text-zinc-400 mt-1">Redimensionando divisão...</span>
          </div>
        ) : !game ? (
          <div className="h-full w-full overflow-y-auto flex flex-col items-center justify-center p-5">
            <div className="max-w-md w-full space-y-3">
              <div className="text-center">
                <div className="text-xs font-semibold uppercase tracking-wider text-zinc-500">
                  Tela {slotIndex + 1} disponível
                </div>
                <p className="text-xs text-zinc-500 mt-0.5">
                  Escolha um jogo abaixo para abrir nesta tela (0 MB até abrir)
                </p>
              </div>

              <div className="grid grid-cols-1 sm:grid-cols-2 gap-2">
                {allGames.map((g) => {
                  const st = allRuntime[g.id]?.status ?? "unloaded";
                  return (
                    <button
                      key={g.id}
                      onClick={(e) => {
                        e.stopPropagation();
                        onOpenGameHere(g.id);
                      }}
                      className="flex items-center gap-2.5 p-2.5 rounded-xl bg-zinc-900/80 hover:bg-zinc-800/90 border border-zinc-800 hover:border-emerald-500/40 text-left transition-all cursor-pointer"
                    >
                      <span
                        className="w-2.5 h-2.5 rounded-full shrink-0"
                        style={{ backgroundColor: g.color }}
                      />
                      <div className="min-w-0 flex-1">
                        <div className="text-xs font-semibold text-zinc-100 truncate">
                          {g.name}
                        </div>
                        <div className="text-[10px] text-zinc-500">
                          {st === "active"
                            ? "Em outra tela"
                            : st === "background"
                            ? "Rodando em 2º plano"
                            : st === "suspended"
                            ? "Hibernado"
                            : "Desligado (0 MB)"}
                        </div>
                      </div>
                    </button>
                  );
                })}

                <button
                  onClick={(e) => {
                    e.stopPropagation();
                    onAddNewGame();
                  }}
                  className="flex items-center justify-center gap-1.5 p-2.5 rounded-xl border border-dashed border-zinc-700 hover:border-emerald-500/50 text-zinc-400 hover:text-emerald-300 text-xs font-medium transition-colors cursor-pointer"
                >
                  <Plus className="w-3.5 h-3.5" />
                  Adicionar outro jogo
                </button>
              </div>
            </div>
          </div>
        ) : status === "suspended" ? (
          <div className="h-full w-full flex flex-col items-center justify-center p-6 text-center bg-zinc-950">
            <div className="w-12 h-12 rounded-2xl bg-purple-500/15 border border-purple-500/30 flex items-center justify-center mb-3">
              <Moon className="w-6 h-6 text-purple-400" />
            </div>
            <h4 className="text-sm font-semibold text-zinc-100">
              {game.name} está hibernado
            </h4>
            <p className="text-xs text-zinc-500 max-w-xs mt-1">
              O processo WebView2 está suspenso consumindo ~0% de CPU e memória mínima. Seu estado da página permanece preservado.
            </p>
            <button
              onClick={(e) => {
                e.stopPropagation();
                onToggleSuspend(game.id);
              }}
              className="mt-4 flex items-center gap-1.5 px-4 py-2 rounded-lg bg-purple-600 hover:bg-purple-500 text-white text-xs font-semibold transition-colors cursor-pointer"
            >
              <Play className="w-3.5 h-3.5" />
              Acordar Jogo
            </button>
          </div>
        ) : (
          <div className="h-full w-full flex flex-col items-center justify-center text-zinc-600 text-xs gap-2">
            <div
              className="w-2.5 h-2.5 rounded-full animate-pulse"
              style={{ backgroundColor: game.color }}
            />
            <span>Carregando {game.name}...</span>
          </div>
        )}
      </div>
    </div>
  );
};
