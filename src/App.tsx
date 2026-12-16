import React, { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { TopBar } from "./components/TopBar";
import { Sidebar } from "./components/Sidebar";
import { SlotPane } from "./components/SlotPane";
import { GameModal } from "./components/GameModal";
import { SettingsModal } from "./components/SettingsModal";
import type {
  AppSettings,
  AppSnapshot,
  GameConfig,
  LayoutMode,
  MemoryStats,
  OptimizeResult,
  SlotRect,
} from "./types";

function getVisibleSlotCount(mode: LayoutMode): number {
  switch (mode) {
    case "single":
      return 1;
    case "split_h":
    case "split_v":
      return 2;
    case "grid4":
      return 4;
  }
}

export default function App() {
  const [snapshot, setSnapshot] = useState<AppSnapshot | null>(null);
  const [memStats, setMemStats] = useState<MemoryStats | null>(null);
  const [selectedSlot, setSelectedSlot] = useState<number>(0);

  const [gameModalState, setGameModalState] = useState<{
    open: boolean;
    editing: GameConfig | null;
  }>({ open: false, editing: null });
  const [settingsOpen, setSettingsOpen] = useState(false);

  const [optimizing, setOptimizing] = useState(false);
  const [lastOptimize, setLastOptimize] = useState<OptimizeResult | null>(null);
  const [lastSavedBanner, setLastSavedBanner] = useState<number | null>(null);
  const [errorMsg, setErrorMsg] = useState<string | null>(null);

  const showError = useCallback((err: unknown) => {
    const msg = typeof err === "string" ? err : String(err);
    console.error("[IdleDock]", err);
    setErrorMsg(msg);
    window.setTimeout(() => setErrorMsg((cur) => (cur === msg ? null : cur)), 5000);
  }, []);

  const [isDraggingDivider, setIsDraggingDivider] = useState(false);
  const [dragRatio, setDragRatio] = useState<number | null>(null);

  const stageRef = useRef<HTMLDivElement | null>(null);
  const slotRefs = useRef<(HTMLDivElement | null)[]>([null, null, null, null]);
  const focusViewportRef = useRef<HTMLDivElement | null>(null);
  const syncRafRef = useRef<number | null>(null);

  const anyOverlayOpen = gameModalState.open || settingsOpen || isDraggingDivider;

  // Initial load + listen to backend events (Tray / Pulse Wake / Auto-Trim)
  useEffect(() => {
    invoke<AppSnapshot>("get_snapshot").then(setSnapshot).catch(console.error);
    invoke<MemoryStats>("get_memory_stats").then(setMemStats).catch(console.error);

    let unlisten: (() => void) | null = null;
    listen<AppSnapshot>("state-changed", (event) => {
      setSnapshot(event.payload);
    }).then((fn) => {
      unlisten = fn;
    });

    const memTimer = window.setInterval(() => {
      invoke<MemoryStats>("get_memory_stats").then(setMemStats).catch(() => {});
    }, 2500);

    return () => {
      window.clearInterval(memTimer);
      if (unlisten) unlisten();
    };
  }, []);

  // Keep native child WebViews hidden whenever an HTML modal or split-drag is active
  useEffect(() => {
    invoke("set_overlay_open", { open: anyOverlayOpen }).catch(console.error);
  }, [anyOverlayOpen]);

  const settings = snapshot?.config.settings;
  const games = snapshot?.config.games ?? [];
  const runtime = snapshot?.runtime ?? {};
  const focusedGameId = snapshot?.focused_game_id ?? null;

  const backgroundEcoCount = useMemo(() => {
    if (!focusedGameId) return 0;
    return Object.values(runtime).filter(
      (r) => r.id !== focusedGameId && (r.status === "background" || r.status === "suspended")
    ).length;
  }, [focusedGameId, runtime]);

  const visibleCount = settings ? getVisibleSlotCount(settings.layout_mode) : 2;
  const effectiveRatio = dragRatio ?? settings?.split_ratio ?? 0.5;

  // Keep selectedSlot within visible range
  useEffect(() => {
    if (selectedSlot >= visibleCount) {
      setSelectedSlot(0);
    }
  }, [visibleCount, selectedSlot]);

  // Measure DOM slot viewports and sync exact logical rects to Rust native WebViews
  const scheduleLayoutSync = useCallback(() => {
    if (syncRafRef.current !== null) {
      window.cancelAnimationFrame(syncRafRef.current);
    }
    syncRafRef.current = window.requestAnimationFrame(() => {
      syncRafRef.current = null;
      if (!snapshot) return;

      const rects: SlotRect[] = [];

      if (snapshot.focused_game_id) {
        const el = focusViewportRef.current;
        const st = snapshot.runtime[snapshot.focused_game_id]?.status;
        if (el && st && st !== "unloaded" && st !== "suspended") {
          const r = el.getBoundingClientRect();
          if (r.width >= 20 && r.height >= 20) {
            rects.push({
              slot_index: 0,
              game_id: snapshot.focused_game_id,
              x: Math.round(r.left),
              y: Math.round(r.top),
              width: Math.round(r.width),
              height: Math.round(r.height),
            });
          }
        }
      } else {
        const count = getVisibleSlotCount(snapshot.config.settings.layout_mode);
        for (let i = 0; i < count; i++) {
          const gameId = snapshot.config.settings.slots[i];
          const el = slotRefs.current[i];
          if (!gameId || !el) continue;
          const st = snapshot.runtime[gameId]?.status;
          if (!st || st === "unloaded" || st === "suspended") continue;

          const r = el.getBoundingClientRect();
          if (r.width >= 20 && r.height >= 20) {
            rects.push({
              slot_index: i,
              game_id: gameId,
              x: Math.round(r.left),
              y: Math.round(r.top),
              width: Math.round(r.width),
              height: Math.round(r.height),
            });
          }
        }
      }

      invoke("sync_layout", { rects }).catch(console.error);
    });
  }, [snapshot]);

  useEffect(() => {
    if (!anyOverlayOpen) {
      scheduleLayoutSync();
    }
  }, [snapshot, anyOverlayOpen, effectiveRatio, scheduleLayoutSync]);

  // ResizeObserver on stage + window resize
  useEffect(() => {
    const el = stageRef.current;
    if (!el) return;
    const ro = new ResizeObserver(() => {
      scheduleLayoutSync();
    });
    ro.observe(el);
    window.addEventListener("resize", scheduleLayoutSync);
    return () => {
      ro.disconnect();
      window.removeEventListener("resize", scheduleLayoutSync);
    };
  }, [scheduleLayoutSync]);

  const updateSettings = useCallback(
    async (patch: Partial<AppSettings>) => {
      if (!snapshot) return;
      const next: AppSettings = { ...snapshot.config.settings, ...patch };
      const snap = await invoke<AppSnapshot>("update_settings", { settings: next });
      setSnapshot(snap);
    },
    [snapshot]
  );

  const handleOptimizeNow = useCallback(async () => {
    if (optimizing) return;
    setOptimizing(true);
    try {
      const res = await invoke<OptimizeResult>("optimize_memory");
      setLastOptimize(res);
      setLastSavedBanner(res.freed_mb);
      const stats = await invoke<MemoryStats>("get_memory_stats");
      setMemStats(stats);
      window.setTimeout(() => setLastSavedBanner(null), 3500);
    } catch (e) {
      console.error(e);
    } finally {
      setOptimizing(false);
    }
  }, [optimizing]);

  const handleToggleGlobalMute = useCallback(async () => {
    const snap = await invoke<AppSnapshot>("toggle_global_mute");
    setSnapshot(snap);
  }, []);

  const handleExitFocus = useCallback(async () => {
    try {
      const snap = await invoke<AppSnapshot>("exit_focus_mode");
      setSnapshot(snap);
    } catch (e) {
      showError(e);
    }
  }, [showError]);

  const handleToggleFocus = useCallback(
    async (gameId: string) => {
      if (focusedGameId === gameId) {
        await handleExitFocus();
        return;
      }
      let fullRect: SlotRect | null = null;
      const stageEl = stageRef.current;
      if (stageEl) {
        const r = stageEl.getBoundingClientRect();
        // padding p-2 (8px cada lado) + header da pane (36px) + borda (2px)
        const x = Math.round(r.left + 9);
        const y = Math.round(r.top + 9 + 36);
        const width = Math.round(r.width - 18);
        const height = Math.round(r.height - 18 - 36);
        if (width >= 40 && height >= 40) {
          fullRect = { slot_index: 0, game_id: gameId, x, y, width, height };
        }
      }
      try {
        const snap = await invoke<AppSnapshot>("enter_focus_mode", {
          gameId,
          fullRect,
        });
        setSnapshot(snap);
      } catch (e) {
        showError(e);
      }
    },
    [focusedGameId, handleExitFocus, showError]
  );

  // Keyboard shortcuts
  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape" && focusedGameId && !gameModalState.open && !settingsOpen) {
        e.preventDefault();
        handleExitFocus();
        return;
      }
      if (!e.ctrlKey || !snapshot) return;
      const key = e.key.toLowerCase();
      if (key === "1") {
        e.preventDefault();
        updateSettings({ layout_mode: "single" });
      } else if (key === "2") {
        e.preventDefault();
        updateSettings({ layout_mode: "split_h" });
      } else if (key === "3") {
        e.preventDefault();
        updateSettings({ layout_mode: "split_v" });
      } else if (key === "4") {
        e.preventDefault();
        updateSettings({ layout_mode: "grid4" });
      } else if (key === "m") {
        e.preventDefault();
        handleToggleGlobalMute();
      } else if (key === "b") {
        e.preventDefault();
        updateSettings({ sidebar_collapsed: !snapshot.config.settings.sidebar_collapsed });
      } else if (e.shiftKey && key === "o") {
        e.preventDefault();
        handleOptimizeNow();
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [
    snapshot,
    focusedGameId,
    gameModalState.open,
    settingsOpen,
    handleExitFocus,
    updateSettings,
    handleToggleGlobalMute,
    handleOptimizeNow,
  ]);

  // Helper to get exact rect of a slot right now
  const measureSlotRect = (slotIndex: number, gameId: string): SlotRect | null => {
    const el = slotRefs.current[slotIndex];
    if (!el) return null;
    const r = el.getBoundingClientRect();
    if (r.width < 20 || r.height < 20) return null;
    return {
      slot_index: slotIndex,
      game_id: gameId,
      x: Math.round(r.left),
      y: Math.round(r.top),
      width: Math.round(r.width),
      height: Math.round(r.height),
    };
  };

  // Opens game in explicit slot
  const openGameInSpecificSlot = async (gameId: string, slotIdx: number) => {
    const rect = measureSlotRect(slotIdx, gameId);
    try {
      const snap = await invoke<AppSnapshot>("open_game_in_slot", {
        gameId,
        slotIndex: slotIdx,
        rect,
      });
      setSnapshot(snap);
      setSelectedSlot(slotIdx);
    } catch (e) {
      showError(e);
    }
  };

  // Smart click from Sidebar:
  // - If already visible in a slot, selects that slot (and wakes it if suspended)
  // - Otherwise prefers selectedSlot if empty, else first empty visible slot, else selectedSlot
  const handleSidebarOpenGame = async (gameId: string) => {
    if (!snapshot) return;

    // Se já estamos no Modo Foco (tela cheia), clicar em outro jogo na barra lateral troca o foco direto para ele!
    if (focusedGameId) {
      if (focusedGameId !== gameId) {
        await handleToggleFocus(gameId);
      }
      return;
    }

    const slots = snapshot.config.settings.slots;
    const existingIdx = slots.slice(0, visibleCount).findIndex((s) => s === gameId);
    if (existingIdx >= 0) {
      setSelectedSlot(existingIdx);
      if (snapshot.runtime[gameId]?.status === "suspended") {
        const snap = await invoke<AppSnapshot>("toggle_suspend_game", { gameId });
        setSnapshot(snap);
      }
      return;
    }

    let targetSlot = selectedSlot;
    if (slots[targetSlot] !== null) {
      const firstEmpty = slots.slice(0, visibleCount).findIndex((s) => s === null);
      if (firstEmpty >= 0) {
        targetSlot = firstEmpty;
      }
    }
    await openGameInSpecificSlot(gameId, targetSlot);
  };

  const handleHideToBackground = async (gameId: string) => {
    const snap = await invoke<AppSnapshot>("hide_game_to_background", { gameId });
    setSnapshot(snap);
  };

  const handleToggleMute = async (gameId: string) => {
    const snap = await invoke<AppSnapshot>("toggle_mute_game", { gameId });
    setSnapshot(snap);
  };

  const handleToggleEco = async (gameId: string) => {
    const snap = await invoke<AppSnapshot>("toggle_eco_game", { gameId });
    setSnapshot(snap);
  };

  const handleToggleSuspend = async (gameId: string) => {
    const snap = await invoke<AppSnapshot>("toggle_suspend_game", { gameId });
    setSnapshot(snap);
  };

  const handleUnload = async (gameId: string) => {
    const snap = await invoke<AppSnapshot>("unload_game", { gameId });
    setSnapshot(snap);
  };

  const handleChangeZoom = async (gameId: string, nextZoom: number) => {
    const snap = await invoke<AppSnapshot>("set_game_zoom", {
      gameId,
      zoom: Math.max(0.5, Math.min(1.5, nextZoom)),
    });
    setSnapshot(snap);
  };

  const handleReload = async (gameId: string) => {
    await invoke("reload_game", { gameId });
  };

  const handleGoHome = async (gameId: string) => {
    await invoke("navigate_game_home", { gameId });
  };

  const handleSwapSlot = async (slotIndex: number) => {
    const other = slotIndex === 0 ? 1 : 0;
    const snap = await invoke<AppSnapshot>("swap_slots", {
      slotA: slotIndex,
      slotB: other,
    });
    setSnapshot(snap);
  };

  const handleSaveGame = async (game: GameConfig, newPassword: string | null) => {
    try {
      const snap = await invoke<AppSnapshot>("save_game", { game, newPassword });
      setSnapshot(snap);
      setGameModalState({ open: false, editing: null });
    } catch (e) {
      showError(e);
    }
  };

  const handleFillLogin = async (gameId: string) => {
    try {
      await invoke("fill_game_login", { gameId, submit: true });
    } catch (e) {
      showError(e);
    }
  };

  const handleClearSession = async (gameId: string) => {
    try {
      await invoke("clear_game_session", { gameId });
    } catch (e) {
      showError(e);
    }
  };

  const handleDeleteGame = async (gameId: string) => {
    const snap = await invoke<AppSnapshot>("delete_game", { gameId });
    setSnapshot(snap);
    setGameModalState({ open: false, editing: null });
  };

  // Smooth Split Divider Dragging
  const startDividerDrag = (orientation: "h" | "v") => (e: React.MouseEvent) => {
    e.preventDefault();
    const stageEl = stageRef.current;
    if (!stageEl) return;

    setIsDraggingDivider(true);
    let latestRatio = effectiveRatio;

    const onMove = (ev: MouseEvent) => {
      const box = stageEl.getBoundingClientRect();
      const raw =
        orientation === "h"
          ? (ev.clientX - box.left) / box.width
          : (ev.clientY - box.top) / box.height;
      latestRatio = Math.max(0.25, Math.min(0.75, Math.round(raw * 100) / 100));
      setDragRatio(latestRatio);
    };

    const onUp = () => {
      window.removeEventListener("mousemove", onMove);
      window.removeEventListener("mouseup", onUp);
      setIsDraggingDivider(false);
      setDragRatio(null);
      updateSettings({ split_ratio: latestRatio });
    };

    window.addEventListener("mousemove", onMove);
    window.addEventListener("mouseup", onUp);
  };

  const gamesById = useMemo(() => {
    const map: Record<string, GameConfig> = {};
    for (const g of games) map[g.id] = g;
    return map;
  }, [games]);

  if (!snapshot || !settings) {
    return (
      <div className="h-screen w-screen bg-zinc-950 flex items-center justify-center text-zinc-500 text-sm">
        Iniciando IdleDock...
      </div>
    );
  }

  const focusedGame = focusedGameId ? gamesById[focusedGameId] ?? null : null;

  const renderSlot = (slotIndex: number) => {
    const gameId = settings.slots[slotIndex] ?? null;
    const game = gameId ? gamesById[gameId] ?? null : null;
    const rt = gameId ? runtime[gameId] ?? null : null;
    const canSwap =
      settings.layout_mode === "split_h" || settings.layout_mode === "split_v";

    return (
      <SlotPane
        key={slotIndex}
        slotIndex={slotIndex}
        selected={selectedSlot === slotIndex}
        canSwap={canSwap}
        isFocused={false}
        backgroundEcoCount={0}
        game={game}
        runtimeInfo={rt}
        globalMuted={settings.global_muted}
        allGames={games}
        allRuntime={runtime}
        isDraggingDivider={isDraggingDivider}
        viewportRef={(el) => {
          slotRefs.current[slotIndex] = el;
        }}
        onSelectSlot={() => setSelectedSlot(slotIndex)}
        onOpenGameHere={(gid) => openGameInSpecificSlot(gid, slotIndex)}
        onAddNewGame={() => setGameModalState({ open: true, editing: null })}
        onSwapSlot={() => handleSwapSlot(slotIndex)}
        onToggleFocus={handleToggleFocus}
        onFillLogin={handleFillLogin}
        onEditGame={(g) => setGameModalState({ open: true, editing: g })}
        onReload={handleReload}
        onGoHome={handleGoHome}
        onChangeZoom={handleChangeZoom}
        onToggleMute={handleToggleMute}
        onToggleEco={handleToggleEco}
        onToggleSuspend={handleToggleSuspend}
        onHideToBackground={handleHideToBackground}
        onUnload={handleUnload}
      />
    );
  };

  const pctA = `${(effectiveRatio * 100).toFixed(1)}%`;
  const pctB = `${((1 - effectiveRatio) * 100).toFixed(1)}%`;

  return (
    <div className="h-screen w-screen flex flex-col bg-zinc-950 text-zinc-100 overflow-hidden">
      <TopBar
        settings={settings}
        focusedGameName={focusedGame?.name ?? null}
        backgroundEcoCount={backgroundEcoCount}
        memStats={memStats}
        optimizing={optimizing}
        lastSavedMb={lastSavedBanner}
        onToggleSidebar={() =>
          updateSettings({ sidebar_collapsed: !settings.sidebar_collapsed })
        }
        onChangeLayout={(mode) => updateSettings({ layout_mode: mode })}
        onChangeSplitRatio={(ratio) => updateSettings({ split_ratio: ratio })}
        onExitFocus={handleExitFocus}
        onToggleGlobalMute={handleToggleGlobalMute}
        onOptimizeNow={handleOptimizeNow}
        onOpenSettings={() => setSettingsOpen(true)}
      />

      {errorMsg && (
        <div className="shrink-0 bg-rose-500/15 border-b border-rose-500/30 px-4 py-1.5 flex items-center justify-between text-xs text-rose-200">
          <span>{errorMsg}</span>
          <button
            onClick={() => setErrorMsg(null)}
            className="text-rose-300 hover:text-white ml-4 cursor-pointer"
          >
            Fechar
          </button>
        </div>
      )}

      <div className="flex-1 flex min-h-0 min-w-0">
        <Sidebar
          collapsed={settings.sidebar_collapsed}
          games={games}
          runtime={runtime}
          slots={settings.slots}
          visibleSlotCount={visibleCount}
          selectedSlot={selectedSlot}
          focusedGameId={focusedGameId}
          globalMuted={settings.global_muted}
          onAddGame={() => setGameModalState({ open: true, editing: null })}
          onEditGame={(g) => setGameModalState({ open: true, editing: g })}
          onOpenGameInSlot={handleSidebarOpenGame}
          onToggleFocus={handleToggleFocus}
          onHideGameToBackground={handleHideToBackground}
          onToggleMute={handleToggleMute}
          onToggleEco={handleToggleEco}
          onToggleSuspend={handleToggleSuspend}
          onUnloadGame={handleUnload}
        />

        {/* Main Viewport Stage */}
        <main
          ref={stageRef}
          className="flex-1 min-w-0 min-h-0 p-2 bg-zinc-950 overflow-hidden"
        >
          {focusedGame ? (
            <div className="h-full w-full">
              <SlotPane
                slotIndex={0}
                selected={true}
                canSwap={false}
                isFocused={true}
                backgroundEcoCount={backgroundEcoCount}
                game={focusedGame}
                runtimeInfo={runtime[focusedGame.id] ?? null}
                globalMuted={settings.global_muted}
                allGames={games}
                allRuntime={runtime}
                isDraggingDivider={false}
                viewportRef={(el) => {
                  focusViewportRef.current = el;
                }}
                onSelectSlot={() => {}}
                onOpenGameHere={(gid) => handleToggleFocus(gid)}
                onAddNewGame={() => setGameModalState({ open: true, editing: null })}
                onSwapSlot={() => {}}
                onToggleFocus={handleToggleFocus}
                onFillLogin={handleFillLogin}
                onEditGame={(g) => setGameModalState({ open: true, editing: g })}
                onReload={handleReload}
                onGoHome={handleGoHome}
                onChangeZoom={handleChangeZoom}
                onToggleMute={handleToggleMute}
                onToggleEco={handleToggleEco}
                onToggleSuspend={handleToggleSuspend}
                onHideToBackground={handleHideToBackground}
                onUnload={handleUnload}
              />
            </div>
          ) : (
            <>
              {settings.layout_mode === "single" && (
                <div className="h-full w-full">{renderSlot(0)}</div>
              )}

              {settings.layout_mode === "split_h" && (
                <div className="h-full w-full flex flex-row min-w-0 min-h-0">
                  <div style={{ width: pctA }} className="h-full min-w-0 min-h-0">
                    {renderSlot(0)}
                  </div>
                  <div
                    onMouseDown={startDividerDrag("h")}
                    title="Arraste para ajustar a divisão"
                    className="w-2 shrink-0 cursor-col-resize flex items-center justify-center group"
                  >
                    <div className="w-1 h-12 rounded-full bg-zinc-800 group-hover:bg-emerald-500 transition-colors" />
                  </div>
                  <div style={{ width: pctB }} className="h-full min-w-0 min-h-0">
                    {renderSlot(1)}
                  </div>
                </div>
              )}

              {settings.layout_mode === "split_v" && (
                <div className="h-full w-full flex flex-col min-w-0 min-h-0">
                  <div style={{ height: pctA }} className="w-full min-w-0 min-h-0">
                    {renderSlot(0)}
                  </div>
                  <div
                    onMouseDown={startDividerDrag("v")}
                    title="Arraste para ajustar a divisão"
                    className="h-2 shrink-0 cursor-row-resize flex items-center justify-center group"
                  >
                    <div className="h-1 w-12 rounded-full bg-zinc-800 group-hover:bg-emerald-500 transition-colors" />
                  </div>
                  <div style={{ height: pctB }} className="w-full min-w-0 min-h-0">
                    {renderSlot(1)}
                  </div>
                </div>
              )}

              {settings.layout_mode === "grid4" && (
                <div className="h-full w-full grid grid-cols-2 grid-rows-2 gap-2 min-w-0 min-h-0">
                  {renderSlot(0)}
                  {renderSlot(1)}
                  {renderSlot(2)}
                  {renderSlot(3)}
                </div>
              )}
            </>
          )}
        </main>
      </div>

      {/* Modals (native WebViews auto-hidden while open, games keep farming uninterrupted!) */}
      {gameModalState.open && (
        <GameModal
          initial={gameModalState.editing}
          hasSavedPassword={
            gameModalState.editing
              ? Boolean(runtime[gameModalState.editing.id]?.has_saved_password)
              : false
          }
          existingGames={games}
          onSave={handleSaveGame}
          onClearSession={handleClearSession}
          onDelete={handleDeleteGame}
          onClose={() => setGameModalState({ open: false, editing: null })}
        />
      )}

      {settingsOpen && (
        <SettingsModal
          settings={settings}
          memStats={memStats}
          optimizing={optimizing}
          lastOptimize={lastOptimize}
          onUpdateSettings={updateSettings}
          onOptimizeNow={handleOptimizeNow}
          onClose={() => setSettingsOpen(false)}
        />
      )}
    </div>
  );
}
