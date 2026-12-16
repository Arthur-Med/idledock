import React from "react";
import {
  Columns2,
  Grid2x2,
  Minimize2,
  PanelLeftClose,
  PanelLeftOpen,
  Rows2,
  Settings,
  Sparkles,
  Square,
  Volume2,
  VolumeX,
  Cpu,
} from "lucide-react";
import type { AppSettings, LayoutMode, MemoryStats } from "../types";

interface TopBarProps {
  settings: AppSettings;
  focusedGameName: string | null;
  backgroundEcoCount: number;
  memStats: MemoryStats | null;
  optimizing: boolean;
  lastSavedMb: number | null;
  onToggleSidebar: () => void;
  onChangeLayout: (mode: LayoutMode) => void;
  onChangeSplitRatio: (ratio: number) => void;
  onExitFocus: () => void;
  onToggleGlobalMute: () => void;
  onOptimizeNow: () => void;
  onOpenSettings: () => void;
}

const LAYOUTS: { mode: LayoutMode; label: string; icon: React.ReactNode; shortcut: string }[] = [
  { mode: "single", label: "1 Tela", icon: <Square className="w-3.5 h-3.5" />, shortcut: "Ctrl+1" },
  { mode: "split_h", label: "Dividir |", icon: <Columns2 className="w-3.5 h-3.5" />, shortcut: "Ctrl+2" },
  { mode: "split_v", label: "Dividir —", icon: <Rows2 className="w-3.5 h-3.5" />, shortcut: "Ctrl+3" },
  { mode: "grid4", label: "Grade 2×2", icon: <Grid2x2 className="w-3.5 h-3.5" />, shortcut: "Ctrl+4" },
];

export const TopBar: React.FC<TopBarProps> = ({
  settings,
  focusedGameName,
  backgroundEcoCount,
  memStats,
  optimizing,
  lastSavedMb,
  onToggleSidebar,
  onChangeLayout,
  onChangeSplitRatio,
  onExitFocus,
  onToggleGlobalMute,
  onOptimizeNow,
  onOpenSettings,
}) => {
  const totalMb = memStats ? Math.round(memStats.total_ram_mb) : 0;
  const ramColor =
    totalMb > 1200
      ? "text-rose-400 border-rose-500/30 bg-rose-500/10"
      : totalMb > 600
      ? "text-amber-300 border-amber-500/30 bg-amber-500/10"
      : "text-emerald-400 border-emerald-500/30 bg-emerald-500/10";

  const isSplit = !focusedGameName && (settings.layout_mode === "split_h" || settings.layout_mode === "split_v");

  return (
    <header className="h-12 shrink-0 bg-zinc-950 border-b border-zinc-800/90 px-3 flex items-center justify-between gap-3">
      {/* Left: Brand + Sidebar toggle */}
      <div className="flex items-center gap-2.5 min-w-0">
        <button
          onClick={onToggleSidebar}
          title={settings.sidebar_collapsed ? "Expandir barra lateral (Ctrl+B)" : "Recolher barra lateral (Ctrl+B)"}
          className="p-1.5 rounded-lg text-zinc-400 hover:text-zinc-100 hover:bg-zinc-800/80 transition-colors cursor-pointer"
        >
          {settings.sidebar_collapsed ? (
            <PanelLeftOpen className="w-4 h-4" />
          ) : (
            <PanelLeftClose className="w-4 h-4" />
          )}
        </button>

        <div className="flex items-center gap-2">
          <div className="w-6 h-6 rounded-md bg-gradient-to-br from-emerald-500 to-sky-500 flex items-center justify-center shadow-sm shadow-emerald-500/20">
            <Columns2 className="w-3.5 h-3.5 text-zinc-950 stroke-[2.5]" />
          </div>
          <span className="font-semibold text-sm tracking-tight text-zinc-100">
            Idle<span className="text-emerald-400">Dock</span>
          </span>
        </div>
      </div>

      {/* Center: Layout Modes + Focus Banner + Split Ratio */}
      <div className="flex items-center gap-2">
        {focusedGameName ? (
          <div className="flex items-center gap-2">
            <div className="flex items-center gap-2 px-3 py-1 rounded-lg bg-emerald-500/15 border border-emerald-500/40 text-xs">
              <span className="w-2 h-2 rounded-full bg-emerald-400 animate-pulse" />
              <span className="font-semibold text-emerald-300">
                Foco: {focusedGameName}
              </span>
              {backgroundEcoCount > 0 && (
                <span className="hidden sm:inline text-[11px] text-emerald-200/75">
                  · {backgroundEcoCount} em economia
                </span>
              )}
            </div>
            <button
              onClick={onExitFocus}
              title="Voltar para todas as janelas (Esc)"
              className="flex items-center gap-1.5 px-2.5 py-1 rounded-lg bg-zinc-800 hover:bg-zinc-700 border border-zinc-700 text-zinc-100 text-xs font-medium transition-colors cursor-pointer"
            >
              <Minimize2 className="w-3.5 h-3.5" />
              <span>Voltar ({settings.layout_mode === "grid4" ? "2×2" : settings.layout_mode === "single" ? "1 Tela" : "Dividido"})</span>
            </button>
          </div>
        ) : (
          <div className="flex items-center bg-zinc-900 border border-zinc-800 rounded-lg p-0.5">
            {LAYOUTS.map((item) => {
              const active = settings.layout_mode === item.mode;
              return (
                <button
                  key={item.mode}
                  onClick={() => onChangeLayout(item.mode)}
                  title={`${item.label} (${item.shortcut})`}
                  className={`flex items-center gap-1.5 px-2.5 py-1 rounded-md text-xs font-medium transition-all cursor-pointer ${
                    active
                      ? "bg-emerald-500/20 text-emerald-300 shadow-inner ring-1 ring-emerald-500/40"
                      : "text-zinc-400 hover:text-zinc-200 hover:bg-zinc-800/60"
                  }`}
                >
                  {item.icon}
                  <span className="hidden md:inline">{item.label}</span>
                </button>
              );
            })}
          </div>
        )}

        {isSplit && (
          <div className="hidden lg:flex items-center bg-zinc-900 border border-zinc-800 rounded-lg p-0.5 text-[11px]">
            {[
              { label: "35/65", value: 0.35 },
              { label: "50/50", value: 0.5 },
              { label: "65/35", value: 0.65 },
            ].map((preset) => {
              const active = Math.abs(settings.split_ratio - preset.value) < 0.03;
              return (
                <button
                  key={preset.label}
                  onClick={() => onChangeSplitRatio(preset.value)}
                  className={`px-2 py-1 rounded-md transition-colors cursor-pointer ${
                    active
                      ? "bg-zinc-700 text-zinc-100 font-medium"
                      : "text-zinc-500 hover:text-zinc-200"
                  }`}
                >
                  {preset.label}
                </button>
              );
            })}
          </div>
        )}
      </div>

      {/* Right: RAM telemetry + Optimize + Global Mute + Settings */}
      <div className="flex items-center gap-2">
        <button
          onClick={onOpenSettings}
          title="Ver detalhes de memória RAM e processos"
          className={`flex items-center gap-1.5 px-2.5 py-1 rounded-lg border text-xs font-mono transition-colors cursor-pointer ${ramColor}`}
        >
          <Cpu className="w-3.5 h-3.5" />
          <span>{memStats ? `${totalMb} MB` : "..."}</span>
          {memStats && (
            <span className="hidden xl:inline text-[10px] opacity-75">
              ({memStats.webview_process_count} proc)
            </span>
          )}
        </button>

        <button
          onClick={onOptimizeNow}
          disabled={optimizing}
          title="Forçar limpeza de RAM nos processos WebView2 (Ctrl+Shift+O)"
          className="flex items-center gap-1.5 px-2.5 py-1.5 rounded-lg bg-emerald-600/20 hover:bg-emerald-600/30 border border-emerald-500/30 text-emerald-300 text-xs font-medium transition-all disabled:opacity-50 cursor-pointer"
        >
          <Sparkles className={`w-3.5 h-3.5 ${optimizing ? "animate-spin" : ""}`} />
          <span className="hidden sm:inline">
            {lastSavedMb !== null && lastSavedMb > 0
              ? `-${Math.round(lastSavedMb)} MB!`
              : "Limpar RAM"}
          </span>
        </button>

        <button
          onClick={onToggleGlobalMute}
          title={settings.global_muted ? "Desmutar todos os jogos (Ctrl+M)" : "Mutar todos os jogos (Ctrl+M)"}
          className={`flex items-center gap-1.5 px-2.5 py-1.5 rounded-lg border text-xs font-medium transition-all cursor-pointer ${
            settings.global_muted
              ? "bg-rose-500/20 border-rose-500/40 text-rose-300"
              : "bg-zinc-900 border-zinc-800 text-zinc-300 hover:bg-zinc-800"
          }`}
        >
          {settings.global_muted ? (
            <VolumeX className="w-3.5 h-3.5" />
          ) : (
            <Volume2 className="w-3.5 h-3.5" />
          )}
          <span className="hidden md:inline">
            {settings.global_muted ? "Mutado" : "Som"}
          </span>
        </button>

        <button
          onClick={onOpenSettings}
          title="Configurações e Monitor de RAM"
          className="p-1.5 rounded-lg text-zinc-400 hover:text-zinc-100 hover:bg-zinc-800/80 border border-transparent hover:border-zinc-700 transition-colors cursor-pointer"
        >
          <Settings className="w-4 h-4" />
        </button>
      </div>
    </header>
  );
};
