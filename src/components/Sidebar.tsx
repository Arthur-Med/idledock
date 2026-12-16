import React from "react";
import {
  KeyRound,
  Leaf,
  Maximize2,
  Minimize2,
  Moon,
  Play,
  Plus,
  Power,
  SlidersHorizontal,
  Volume2,
  VolumeX,
  EyeOff,
} from "lucide-react";
import type { GameConfig, GameRuntimeInfo } from "../types";

interface SidebarProps {
  collapsed: boolean;
  games: GameConfig[];
  runtime: Record<string, GameRuntimeInfo>;
  slots: (string | null)[];
  visibleSlotCount: number;
  selectedSlot: number;
  focusedGameId: string | null;
  globalMuted: boolean;
  onAddGame: () => void;
  onEditGame: (game: GameConfig) => void;
  onOpenGameInSlot: (gameId: string) => void;
  onToggleFocus: (gameId: string) => void;
  onHideGameToBackground: (gameId: string) => void;
  onToggleMute: (gameId: string) => void;
  onToggleEco: (gameId: string) => void;
  onToggleSuspend: (gameId: string) => void;
  onUnloadGame: (gameId: string) => void;
}

function extractDomain(url: string): string {
  try {
    return new URL(url).hostname.replace(/^www\./, "");
  } catch {
    return url;
  }
}

export const Sidebar: React.FC<SidebarProps> = ({
  collapsed,
  games,
  runtime,
  slots,
  visibleSlotCount,
  selectedSlot,
  focusedGameId,
  globalMuted,
  onAddGame,
  onEditGame,
  onOpenGameInSlot,
  onToggleFocus,
  onHideGameToBackground,
  onToggleMute,
  onToggleEco,
  onToggleSuspend,
  onUnloadGame,
}) => {
  const activeCount = Object.values(runtime).filter((r) => r.status === "active").length;
  const bgCount = Object.values(runtime).filter((r) => r.status === "background").length;
  const suspCount = Object.values(runtime).filter((r) => r.status === "suspended").length;

  const getSlotIndex = (gameId: string) => {
    for (let i = 0; i < visibleSlotCount; i++) {
      if (slots[i] === gameId) return i;
    }
    return -1;
  };

  if (collapsed) {
    return (
      <aside className="w-16 shrink-0 bg-zinc-950 border-r border-zinc-800/90 flex flex-col items-center py-2.5 gap-2 overflow-y-auto">
        <button
          onClick={onAddGame}
          title="Adicionar novo jogo"
          className="w-10 h-10 rounded-xl bg-emerald-600/20 hover:bg-emerald-600/35 border border-emerald-500/40 text-emerald-300 flex items-center justify-center transition-colors cursor-pointer"
        >
          <Plus className="w-4 h-4" />
        </button>

        <div className="w-8 h-px bg-zinc-800 my-0.5" />

        {games.map((game) => {
          const rt = runtime[game.id];
          const status = rt?.status ?? "unloaded";
          const slotIdx = getSlotIndex(game.id);

          return (
            <button
              key={game.id}
              onClick={() => onOpenGameInSlot(game.id)}
              title={`${game.name} — ${
                status === "active"
                  ? `Na Tela ${slotIdx + 1}`
                  : status === "background"
                  ? "Rodando em 2º plano"
                  : status === "suspended"
                  ? "Hibernado (~0 MB)"
                  : "Desligado (0 MB)"
              }`}
              className={`relative w-10 h-10 rounded-xl flex items-center justify-center text-xs font-bold transition-all cursor-pointer border ${
                slotIdx >= 0
                  ? "bg-zinc-800 border-emerald-500/60 text-white shadow-md"
                  : status === "background"
                  ? "bg-zinc-900 border-sky-500/40 text-zinc-200"
                  : status === "suspended"
                  ? "bg-zinc-900 border-purple-500/40 text-zinc-400"
                  : "bg-zinc-900/60 border-zinc-800 text-zinc-400 hover:border-zinc-700 hover:text-zinc-200"
              }`}
            >
              <span
                className="w-2.5 h-2.5 rounded-full absolute top-1 right-1"
                style={{
                  backgroundColor:
                    status === "active"
                      ? "#10b981"
                      : status === "background"
                      ? "#38bdf8"
                      : status === "suspended"
                      ? "#a855f7"
                      : "#3f3f46",
                }}
              />
              <span style={{ color: game.color }}>
                {game.name.slice(0, 2).toUpperCase()}
              </span>
              {focusedGameId === game.id ? (
                <span className="absolute -bottom-1 -right-1 text-[8px] bg-emerald-400 text-zinc-950 font-bold rounded px-1 leading-tight">
                  FOCO
                </span>
              ) : (
                slotIdx >= 0 && (
                  <span className="absolute -bottom-1 -right-1 text-[9px] bg-emerald-500 text-zinc-950 font-bold rounded px-1 leading-tight">
                    T{slotIdx + 1}
                  </span>
                )
              )}
            </button>
          );
        })}
      </aside>
    );
  }

  return (
    <aside className="w-64 shrink-0 bg-zinc-950 border-r border-zinc-800/90 flex flex-col min-h-0">
      {/* Header */}
      <div className="px-3 py-2.5 border-b border-zinc-800/70 flex items-center justify-between">
        <div>
          <h2 className="text-xs font-semibold uppercase tracking-wider text-zinc-400">
            Meus Idles ({games.length})
          </h2>
          <p className="text-[11px] text-zinc-500">
            Clique abre no Slot {selectedSlot + 1}
          </p>
        </div>
        <button
          onClick={onAddGame}
          className="flex items-center gap-1 px-2.5 py-1.5 rounded-lg bg-emerald-600 hover:bg-emerald-500 text-zinc-950 text-xs font-semibold transition-colors cursor-pointer"
        >
          <Plus className="w-3.5 h-3.5 stroke-[2.5]" />
          Novo
        </button>
      </div>

      {/* Game list */}
      <div className="flex-1 overflow-y-auto p-2 space-y-1.5">
        {games.map((game) => {
          const rt = runtime[game.id];
          const status = rt?.status ?? "unloaded";
          const slotIdx = getSlotIndex(game.id);
          const isMuted = globalMuted || (rt ? rt.is_muted : game.muted);
          const isRunning = status !== "unloaded";

          return (
            <div
              key={game.id}
              className={`group rounded-xl border p-2.5 transition-all ${
                slotIdx >= 0
                  ? "bg-zinc-900/95 border-emerald-500/40 shadow-sm"
                  : status === "background"
                  ? "bg-zinc-900/70 border-sky-500/30"
                  : status === "suspended"
                  ? "bg-zinc-900/50 border-purple-500/30"
                  : "bg-zinc-900/30 border-zinc-800/70 hover:border-zinc-700"
              }`}
            >
              {/* Top row: click to open/focus */}
              <div className="flex items-start justify-between gap-2">
                <button
                  onClick={() => onOpenGameInSlot(game.id)}
                  className="flex items-center gap-2 min-w-0 flex-1 text-left cursor-pointer"
                >
                  <div
                    className="w-2.5 h-2.5 rounded-full shrink-0 mt-0.5 ring-2 ring-zinc-950"
                    style={{ backgroundColor: game.color }}
                  />
                  <div className="min-w-0 flex-1">
                    <div className="flex items-center gap-1.5">
                      <span className="text-xs font-semibold text-zinc-100 truncate">
                        {game.name}
                      </span>
                      {game.isolated_profile && (
                        <span title="Sessão isolada (multi-conta)" className="text-amber-400 shrink-0">
                          <KeyRound className="w-3 h-3" />
                        </span>
                      )}
                      {focusedGameId === game.id ? (
                        <span className="text-[10px] px-1.5 py-0.2 rounded bg-emerald-500 text-zinc-950 font-mono font-bold shrink-0">
                          FOCO
                        </span>
                      ) : (
                        slotIdx >= 0 && (
                          <span className="text-[10px] px-1.5 py-0.2 rounded bg-emerald-500/20 text-emerald-300 font-mono font-semibold shrink-0">
                            T{slotIdx + 1}
                          </span>
                        )
                      )}
                    </div>
                    <div className="flex items-center gap-1.5 text-[10px] text-zinc-500 truncate">
                      <span className="truncate">
                        {game.saved_email ? game.saved_email : extractDomain(game.url)}
                      </span>
                    </div>
                  </div>
                </button>

                <button
                  onClick={() => onEditGame(game)}
                  title="Configurar jogo"
                  className="p-1 rounded-md text-zinc-500 hover:text-zinc-200 hover:bg-zinc-800 transition-colors cursor-pointer"
                >
                  <SlidersHorizontal className="w-3.5 h-3.5" />
                </button>
              </div>

              {/* Status badge + Quick controls */}
              <div className="mt-2 pt-2 border-t border-zinc-800/60 flex items-center justify-between gap-1">
                <span
                  className={`text-[10px] font-medium px-1.5 py-0.5 rounded-md ${
                    status === "active"
                      ? "bg-emerald-500/15 text-emerald-300"
                      : status === "background"
                      ? "bg-sky-500/15 text-sky-300"
                      : status === "suspended"
                      ? "bg-purple-500/15 text-purple-300"
                      : "bg-zinc-800/80 text-zinc-500"
                  }`}
                >
                  {status === "active"
                    ? game.eco_mode
                      ? `Ativo · ${game.eco_fps}fps`
                      : "Ativo"
                    : status === "background"
                    ? "2º Plano"
                    : status === "suspended"
                    ? "Hibernado"
                    : "Desligado"}
                </span>

                <div className="flex items-center gap-0.5">
                  {/* Focus / Fullscreen */}
                  <button
                    onClick={() => onToggleFocus(game.id)}
                    title={
                      focusedGameId === game.id
                        ? "Sair da tela cheia"
                        : "Expandir este jogo em tela cheia (outras janelas em economia)"
                    }
                    className={`p-1 rounded-md transition-colors cursor-pointer ${
                      focusedGameId === game.id
                        ? "text-emerald-950 bg-emerald-400 hover:bg-emerald-300"
                        : "text-zinc-400 hover:text-emerald-300 hover:bg-emerald-500/10"
                    }`}
                  >
                    {focusedGameId === game.id ? (
                      <Minimize2 className="w-3.5 h-3.5" />
                    ) : (
                      <Maximize2 className="w-3.5 h-3.5" />
                    )}
                  </button>

                  {/* Mute */}
                  <button
                    onClick={() => onToggleMute(game.id)}
                    title={isMuted ? "Ativar som" : "Mutar jogo"}
                    className={`p-1 rounded-md transition-colors cursor-pointer ${
                      isMuted
                        ? "text-rose-400 bg-rose-500/10 hover:bg-rose-500/20"
                        : "text-zinc-400 hover:text-zinc-200 hover:bg-zinc-800"
                    }`}
                  >
                    {isMuted ? <VolumeX className="w-3.5 h-3.5" /> : <Volume2 className="w-3.5 h-3.5" />}
                  </button>

                  {/* Eco */}
                  <button
                    onClick={() => onToggleEco(game.id)}
                    title={
                      game.eco_mode
                        ? `Modo Eco ON (${game.eco_fps} FPS) — clique para desativar`
                        : "Ativar Modo Eco (menos RAM/CPU)"
                    }
                    className={`p-1 rounded-md transition-colors cursor-pointer ${
                      game.eco_mode
                        ? "text-emerald-400 bg-emerald-500/10 hover:bg-emerald-500/20"
                        : "text-zinc-500 hover:text-zinc-200 hover:bg-zinc-800"
                    }`}
                  >
                    <Leaf className="w-3.5 h-3.5" />
                  </button>

                  {/* Hide to background (only if visible) */}
                  {slotIdx >= 0 && (
                    <button
                      onClick={() => onHideGameToBackground(game.id)}
                      title="Ocultar tela (continua farmando em 2º plano)"
                      className="p-1 rounded-md text-zinc-400 hover:text-sky-300 hover:bg-sky-500/10 transition-colors cursor-pointer"
                    >
                      <EyeOff className="w-3.5 h-3.5" />
                    </button>
                  )}

                  {/* Suspend / Wake */}
                  {isRunning && (
                    <button
                      onClick={() => onToggleSuspend(game.id)}
                      title={
                        status === "suspended"
                          ? "Acordar jogo"
                          : "Hibernar processo (~0% CPU e baixa RAM)"
                      }
                      className={`p-1 rounded-md transition-colors cursor-pointer ${
                        status === "suspended"
                          ? "text-purple-300 bg-purple-500/20 hover:bg-purple-500/30"
                          : "text-zinc-400 hover:text-purple-300 hover:bg-purple-500/10"
                      }`}
                    >
                      {status === "suspended" ? (
                        <Play className="w-3.5 h-3.5" />
                      ) : (
                        <Moon className="w-3.5 h-3.5" />
                      )}
                    </button>
                  )}

                  {/* Unload / Power off */}
                  {isRunning && (
                    <button
                      onClick={() => onUnloadGame(game.id)}
                      title="Fechar processo do jogo (libera 100% da RAM, mantém save)"
                      className="p-1 rounded-md text-zinc-500 hover:text-rose-400 hover:bg-rose-500/10 transition-colors cursor-pointer"
                    >
                      <Power className="w-3.5 h-3.5" />
                    </button>
                  )}
                </div>
              </div>
            </div>
          );
        })}

        {games.length === 0 && (
          <div className="text-center py-8 px-4 text-zinc-500 text-xs">
            Nenhum jogo cadastrado ainda. Clique em <strong>+ Novo</strong> para adicionar seu primeiro idle!
          </div>
        )}
      </div>

      {/* Footer status summary */}
      <div className="p-2.5 border-t border-zinc-800/80 bg-zinc-900/40 text-[11px] flex items-center justify-between text-zinc-400">
        <span className="flex items-center gap-1">
          <span className="w-2 h-2 rounded-full bg-emerald-400" />
          {activeCount} tela
        </span>
        <span className="flex items-center gap-1">
          <span className="w-2 h-2 rounded-full bg-sky-400" />
          {bgCount} 2º plano
        </span>
        <span className="flex items-center gap-1">
          <span className="w-2 h-2 rounded-full bg-purple-400" />
          {suspCount} hibern.
        </span>
      </div>
    </aside>
  );
};
