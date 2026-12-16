import React from "react";
import { Cpu, Keyboard, Sparkles, X, HardDrive } from "lucide-react";
import type { AppSettings, MemoryStats, OptimizeResult } from "../types";

interface SettingsModalProps {
  settings: AppSettings;
  memStats: MemoryStats | null;
  optimizing: boolean;
  lastOptimize: OptimizeResult | null;
  onUpdateSettings: (patch: Partial<AppSettings>) => void;
  onOptimizeNow: () => void;
  onClose: () => void;
}

export const SettingsModal: React.FC<SettingsModalProps> = ({
  settings,
  memStats,
  optimizing,
  lastOptimize,
  onUpdateSettings,
  onOptimizeNow,
  onClose,
}) => {
  return (
    <div className="fixed inset-0 z-50 bg-black/75 backdrop-blur-sm flex items-center justify-center p-4">
      <div className="w-full max-w-2xl bg-zinc-900 border border-zinc-800 rounded-2xl shadow-2xl overflow-hidden flex flex-col max-h-[90vh]">
        {/* Header */}
        <div className="px-5 py-3.5 border-b border-zinc-800 flex items-center justify-between">
          <div className="flex items-center gap-2">
            <Cpu className="w-4 h-4 text-emerald-400" />
            <h3 className="text-sm font-semibold text-zinc-100">
              Monitor de RAM & Configurações Globais
            </h3>
          </div>
          <button
            onClick={onClose}
            className="p-1 rounded-lg text-zinc-400 hover:text-zinc-100 hover:bg-zinc-800 cursor-pointer"
          >
            <X className="w-4 h-4" />
          </button>
        </div>

        <div className="overflow-y-auto p-5 space-y-5">
          {/* RAM Cards */}
          <div className="grid grid-cols-2 sm:grid-cols-4 gap-3">
            <div className="rounded-xl bg-zinc-950 border border-zinc-800 p-3">
              <div className="text-[11px] text-zinc-500">Total IdleDock</div>
              <div className="text-lg font-bold font-mono text-emerald-400 mt-0.5">
                {memStats ? `${Math.round(memStats.total_ram_mb)} MB` : "--"}
              </div>
            </div>
            <div className="rounded-xl bg-zinc-950 border border-zinc-800 p-3">
              <div className="text-[11px] text-zinc-500">Interface (Shell)</div>
              <div className="text-lg font-bold font-mono text-zinc-200 mt-0.5">
                {memStats ? `${Math.round(memStats.app_ram_mb)} MB` : "--"}
              </div>
            </div>
            <div className="rounded-xl bg-zinc-950 border border-zinc-800 p-3">
              <div className="text-[11px] text-zinc-500">Jogos (WebView2)</div>
              <div className="text-lg font-bold font-mono text-sky-400 mt-0.5">
                {memStats ? `${Math.round(memStats.webview_ram_mb)} MB` : "--"}
              </div>
            </div>
            <div className="rounded-xl bg-zinc-950 border border-zinc-800 p-3">
              <div className="text-[11px] text-zinc-500">RAM do PC</div>
              <div className="text-lg font-bold font-mono text-zinc-200 mt-0.5">
                {memStats ? `${memStats.system_load_percent}%` : "--"}
              </div>
              {memStats && (
                <div className="text-[10px] text-zinc-500 font-mono">
                  {(memStats.system_used_mb / 1024).toFixed(1)} / {(memStats.system_total_mb / 1024).toFixed(1)} GB
                </div>
              )}
            </div>
          </div>

          {/* Optimize Action */}
          <div className="rounded-xl bg-emerald-500/10 border border-emerald-500/25 p-3.5 flex flex-wrap items-center justify-between gap-3">
            <div className="text-xs">
              <div className="font-semibold text-emerald-300">Otimizador de Memória WebView2</div>
              <div className="text-zinc-400 mt-0.5">
                Aplica <code>MemoryUsageTargetLevel = LOW</code> e executa limpeza de Working Set nos processos WebView2 ativos.
              </div>
              {lastOptimize && (
                <div className="text-emerald-300 font-mono text-[11px] mt-1">
                  Última limpeza: {Math.round(lastOptimize.before_mb)} MB → {Math.round(lastOptimize.after_mb)} MB (liberou {Math.max(0, Math.round(lastOptimize.freed_mb))} MB em {lastOptimize.trimmed_processes} processos)
                </div>
              )}
            </div>
            <button
              onClick={onOptimizeNow}
              disabled={optimizing}
              className="flex items-center gap-1.5 px-3.5 py-2 rounded-lg bg-emerald-600 hover:bg-emerald-500 text-zinc-950 text-xs font-semibold transition-colors disabled:opacity-50 cursor-pointer"
            >
              <Sparkles className={`w-3.5 h-3.5 ${optimizing ? "animate-spin" : ""}`} />
              Otimizar Agora
            </button>
          </div>

          {/* Global Settings */}
          <div className="rounded-xl bg-zinc-950/80 border border-zinc-800 p-4 space-y-3 text-xs">
            <div className="font-semibold text-zinc-200">Políticas Globais</div>

            <label className="flex items-center justify-between gap-3 cursor-pointer">
              <div>
                <div className="text-zinc-200 font-medium">Forçar Modo Baixa Memória (WebView2 LOW)</div>
                <div className="text-zinc-500">Instruí o motor Chromium a coletar lixo (GC) agressivamente em todos os jogos</div>
              </div>
              <input
                type="checkbox"
                checked={settings.low_memory_global}
                onChange={(e) => onUpdateSettings({ low_memory_global: e.target.checked })}
                className="accent-emerald-500 w-4 h-4"
              />
            </label>

            <label className="flex items-center justify-between gap-3 cursor-pointer pt-2 border-t border-zinc-800/70">
              <div>
                <div className="text-zinc-200 font-medium">Minimizar para a bandeja ao fechar (System Tray)</div>
                <div className="text-zinc-500">Mantém seus jogos farmando em segundo plano perto do relógio do Windows</div>
              </div>
              <input
                type="checkbox"
                checked={settings.minimize_to_tray}
                onChange={(e) => onUpdateSettings({ minimize_to_tray: e.target.checked })}
                className="accent-emerald-500 w-4 h-4"
              />
            </label>

            <div className="flex items-center justify-between gap-3 pt-2 border-t border-zinc-800/70">
              <div>
                <div className="text-zinc-200 font-medium">Limpeza automática de RAM</div>
                <div className="text-zinc-500">Reduz o acúmulo de memória em sessões longas de horas</div>
              </div>
              <select
                value={settings.auto_trim_minutes}
                onChange={(e) => onUpdateSettings({ auto_trim_minutes: Number(e.target.value) })}
                className="px-2.5 py-1.5 rounded-lg bg-zinc-900 border border-zinc-800 text-zinc-200"
              >
                <option value={0}>Desligado</option>
                <option value={3}>A cada 3 min</option>
                <option value={5}>A cada 5 min</option>
                <option value={10}>A cada 10 min</option>
                <option value={15}>A cada 15 min</option>
              </select>
            </div>
          </div>

          {/* Process table */}
          {memStats && memStats.processes.length > 0 && (
            <div className="rounded-xl bg-zinc-950/80 border border-zinc-800 overflow-hidden">
              <div className="px-4 py-2.5 border-b border-zinc-800 flex items-center gap-2 text-xs font-semibold text-zinc-300">
                <HardDrive className="w-3.5 h-3.5 text-sky-400" />
                Processos do IdleDock ({memStats.processes.length})
              </div>
              <div className="max-h-40 overflow-y-auto">
                <table className="w-full text-xs text-left font-mono">
                  <thead className="bg-zinc-900/90 text-zinc-500 text-[11px]">
                    <tr>
                      <th className="px-4 py-1.5">PID</th>
                      <th className="px-4 py-1.5">Processo</th>
                      <th className="px-4 py-1.5 text-right">RAM Real</th>
                      <th className="px-4 py-1.5 text-right">Commit</th>
                    </tr>
                  </thead>
                  <tbody className="divide-y divide-zinc-800/60">
                    {memStats.processes.map((p) => (
                      <tr key={p.pid} className="hover:bg-zinc-900/50">
                        <td className="px-4 py-1.5 text-zinc-500">{p.pid}</td>
                        <td className="px-4 py-1.5 text-zinc-300">{p.name}</td>
                        <td className="px-4 py-1.5 text-right text-emerald-400">
                          {p.working_set_mb.toFixed(1)} MB
                        </td>
                        <td className="px-4 py-1.5 text-right text-zinc-400">
                          {p.private_mb.toFixed(1)} MB
                        </td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            </div>
          )}

          {/* Shortcuts */}
          <div className="rounded-xl bg-zinc-950/60 border border-zinc-800/80 p-3.5 text-xs">
            <div className="flex items-center gap-2 font-semibold text-zinc-300 mb-2">
              <Keyboard className="w-3.5 h-3.5 text-zinc-400" />
              Atalhos Rápidos
            </div>
            <div className="grid grid-cols-2 sm:grid-cols-3 gap-2 text-zinc-400">
              <div><kbd className="px-1.5 py-0.5 rounded bg-zinc-800 text-zinc-200 font-mono text-[10px]">Ctrl+1..4</kbd> Trocar layout</div>
              <div><kbd className="px-1.5 py-0.5 rounded bg-zinc-800 text-zinc-200 font-mono text-[10px]">Ctrl+M</kbd> Mutar tudo</div>
              <div><kbd className="px-1.5 py-0.5 rounded bg-zinc-800 text-zinc-200 font-mono text-[10px]">Ctrl+Shift+O</kbd> Limpar RAM</div>
              <div><kbd className="px-1.5 py-0.5 rounded bg-zinc-800 text-zinc-200 font-mono text-[10px]">Ctrl+B</kbd> Barra lateral</div>
              <div><kbd className="px-1.5 py-0.5 rounded bg-zinc-800 text-zinc-200 font-mono text-[10px]">Esc</kbd> Sair do Modo Foco</div>
            </div>
          </div>
        </div>
      </div>
    </div>
  );
};
