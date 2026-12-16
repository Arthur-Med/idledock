mod config;
mod eco_script;
mod memory;
mod vault;
mod webview_ctrl;

use config::{load_config, save_config, AppConfig, AppSettings, GameConfig, LayoutMode};
use memory::MemoryStats;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{
    AppHandle, Emitter, LogicalPosition, LogicalSize, Manager, State, WebviewBuilder, WebviewUrl,
    WindowBuilder, WindowEvent,
};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum GameRuntimeStatus {
    Unloaded,
    Active,
    Background,
    Suspended,
}

#[derive(Debug, Clone, Serialize)]
pub struct GameRuntimeInfo {
    pub id: String,
    pub status: GameRuntimeStatus,
    pub visible: bool,
    pub is_muted: bool,
    pub eco_mode: bool,
    pub low_memory_target: bool,
    pub blocked_requests: u64,
    pub last_pulse_ts: Option<u64>,
    pub has_saved_password: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct AppSnapshot {
    pub config: AppConfig,
    pub runtime: HashMap<String, GameRuntimeInfo>,
    pub focused_game_id: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct OptimizeResult {
    pub before_mb: f64,
    pub after_mb: f64,
    pub freed_mb: f64,
    pub trimmed_processes: usize,
    pub suspended_games: usize,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SlotRect {
    pub slot_index: usize,
    pub game_id: String,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

struct LiveGameMeta {
    status: GameRuntimeStatus,
    visible: bool,
    ad_block: Arc<AtomicBool>,
    block_media: Arc<AtomicBool>,
    blocked_requests: Arc<AtomicU64>,
    last_pulse_ts: Option<u64>,
    pulse_active_until: Option<Instant>,
}

struct InnerState {
    config: AppConfig,
    config_path: PathBuf,
    shared_profile_dir: PathBuf,
    live: HashMap<String, LiveGameMeta>,
    last_rects: HashMap<String, SlotRect>,
    focused_game_id: Option<String>,
    overlay_open: bool,
    exiting: bool,
}

struct AppState {
    inner: Mutex<InnerState>,
}

fn now_unix_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn game_webview_label(game_id: &str) -> String {
    let clean: String = game_id
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
        .collect();
    format!("game_{clean}")
}

/// Gera um identificador determinístico de 16 bytes para o perfil nomeado do WebView2.
/// WebViews com `profile_identifier` distintos no mesmo `data_directory` têm cookies,
/// localStorage e sessões 100% isolados compartilhando o MESMO processo browser/GPU (sem gastar RAM extra!).
fn profile_identifier_for_game(game_id: &str) -> [u8; 16] {
    let mut h1: u64 = 0xcbf29ce484222325;
    let mut h2: u64 = 0x84222325cbf29ce4;
    for &b in game_id.as_bytes() {
        h1 ^= b as u64;
        h1 = h1.wrapping_mul(0x100000001b3);
        h2 = h2.wrapping_mul(0x100000001b3);
        h2 ^= (b as u64).wrapping_add(0x9e);
    }
    let mut out = [0u8; 16];
    out[..8].copy_from_slice(&h1.to_le_bytes());
    out[8..].copy_from_slice(&h2.to_le_bytes());
    out
}

fn visible_slot_count(mode: &LayoutMode) -> usize {
    match mode {
        LayoutMode::Single => 1,
        LayoutMode::SplitH | LayoutMode::SplitV => 2,
        LayoutMode::Grid4 => 4,
    }
}

fn build_snapshot(inner: &InnerState) -> AppSnapshot {
    let mut runtime = HashMap::new();
    let global_muted = inner.config.settings.global_muted;
    let global_low_mem = inner.config.settings.low_memory_global;

    for game in &inner.config.games {
        let has_saved_password = !game.saved_password_enc.is_empty();
        if let Some(meta) = inner.live.get(&game.id) {
            runtime.insert(
                game.id.clone(),
                GameRuntimeInfo {
                    id: game.id.clone(),
                    status: meta.status,
                    visible: meta.visible,
                    is_muted: global_muted || game.muted,
                    eco_mode: game.eco_mode,
                    low_memory_target: global_low_mem
                        || game.eco_mode
                        || meta.status != GameRuntimeStatus::Active,
                    blocked_requests: meta.blocked_requests.load(Ordering::Relaxed),
                    last_pulse_ts: meta.last_pulse_ts,
                    has_saved_password,
                },
            );
        } else {
            runtime.insert(
                game.id.clone(),
                GameRuntimeInfo {
                    id: game.id.clone(),
                    status: GameRuntimeStatus::Unloaded,
                    visible: false,
                    is_muted: global_muted || game.muted,
                    eco_mode: game.eco_mode,
                    low_memory_target: global_low_mem || game.eco_mode,
                    blocked_requests: 0,
                    last_pulse_ts: None,
                    has_saved_password,
                },
            );
        }
    }

    // Nunca envia o blob criptografado de senha para o frontend (apenas `has_saved_password`)
    let mut sanitized_config = inner.config.clone();
    for g in &mut sanitized_config.games {
        g.saved_password_enc.clear();
    }

    AppSnapshot {
        config: sanitized_config,
        runtime,
        focused_game_id: inner.focused_game_id.clone(),
    }
}

fn emit_state_changed(app: &AppHandle, snapshot: &AppSnapshot) {
    let _ = app.emit_to("ui", "state-changed", snapshot);
}

fn persist_locked(inner: &InnerState) {
    let _ = save_config(&inner.config_path, &inner.config);
}

fn ensure_game_webview(
    app: &AppHandle,
    state: &AppState,
    game_id: &str,
    initial_rect: Option<&SlotRect>,
    show_now: bool,
) -> Result<(), String> {
    let label = game_webview_label(game_id);

    // Se já existe o WebView, apenas acorda/mostra se necessário
    if let Some(wv) = app.get_webview(&label) {
        let (was_suspended, overlay_open) = {
            let inner = state.inner.lock().map_err(|_| "State lock poisoned")?;
            let susp = inner
                .live
                .get(game_id)
                .map(|m| m.status == GameRuntimeStatus::Suspended)
                .unwrap_or(false);
            (susp, inner.overlay_open)
        };

        if was_suspended {
            webview_ctrl::resume_webview(&wv);
        }

        if let Some(r) = initial_rect {
            if r.width >= 20.0 && r.height >= 20.0 {
                let _ = wv.set_position(LogicalPosition::new(r.x, r.y));
                let _ = wv.set_size(LogicalSize::new(r.width, r.height));
            }
        }

        if show_now && !overlay_open {
            let _ = wv.show();
        }

        let mut inner = state.inner.lock().map_err(|_| "State lock poisoned")?;
        if let Some(meta) = inner.live.get_mut(game_id) {
            meta.pulse_active_until = None;
            if show_now {
                meta.status = GameRuntimeStatus::Active;
                meta.visible = !overlay_open;
            } else if was_suspended {
                meta.status = GameRuntimeStatus::Background;
                meta.visible = false;
            }
        }
        return Ok(());
    }

    // Precisamos criar o child WebView novo
    let (game, global_muted, global_low_mem, shared_dir, overlay_open) = {
        let inner = state.inner.lock().map_err(|_| "State lock poisoned")?;
        let game = inner
            .config
            .games
            .iter()
            .find(|g| g.id == game_id)
            .cloned()
            .ok_or_else(|| format!("Jogo não encontrado: {game_id}"))?;

        (
            game,
            inner.config.settings.global_muted,
            inner.config.settings.low_memory_global,
            inner.shared_profile_dir.clone(),
            inner.overlay_open,
        )
    };

    let parsed_url = url::Url::parse(&game.url)
        .map_err(|e| format!("URL inválida '{}': {e}", game.url))?;

    let main_window = app
        .get_window("main")
        .ok_or_else(|| "Janela principal não encontrada".to_string())?;

    let (x, y, w, h) = match initial_rect {
        Some(r) if r.width >= 20.0 && r.height >= 20.0 => (r.x, r.y, r.width, r.height),
        _ => (260.0, 90.0, 900.0, 620.0),
    };

    let mut init_js = eco_script::build_init_script(&game);
    if game.auto_fill_login && (!game.saved_email.is_empty() || !game.saved_password_enc.is_empty()) {
        let plain_pass = vault::decrypt_secret(&game.saved_password_enc).unwrap_or_default();
        let fill_js = eco_script::build_autofill_script(
            &game.saved_email,
            &plain_pass,
            game.auto_submit_login,
            false,
        );
        if !fill_js.is_empty() {
            init_js.push('\n');
            init_js.push_str(&fill_js);
        }
    }
    // Usa sempre `shared_dir` (1 único processo Browser/GPU compartilhado).
    // Quando `isolated_profile == true`, aplica `profile_identifier` (perfil nomeado nativo do WebView2):
    // cookies/localStorage/sessão ficam 100% isolados SEM gastar RAM de outro ambiente WebView2!
    let mut builder = WebviewBuilder::new(&label, WebviewUrl::External(parsed_url))
        .initialization_script(&init_js)
        .data_directory(shared_dir);
    if game.isolated_profile {
        builder = builder.profile_identifier(profile_identifier_for_game(&game.id));
    }

    let wv = main_window
        .add_child(builder, LogicalPosition::new(x, y), LogicalSize::new(w, h))
        .map_err(|e| format!("Falha ao criar WebView do jogo: {e}"))?;

    let ad_block_flag = Arc::new(AtomicBool::new(game.ad_block));
    let block_media_flag = Arc::new(AtomicBool::new(game.block_media));
    let blocked_counter = Arc::new(AtomicU64::new(0));

    webview_ctrl::enable_login_persistence(&wv);
    webview_ctrl::attach_network_blocker(
        &wv,
        ad_block_flag.clone(),
        block_media_flag.clone(),
        blocked_counter.clone(),
    );
    webview_ctrl::set_muted(&wv, global_muted || game.muted);
    webview_ctrl::set_low_memory_target(&wv, global_low_mem || game.eco_mode || !show_now);
    let _ = wv.set_zoom(game.zoom.clamp(0.5, 1.5));

    if !show_now || overlay_open {
        let _ = wv.hide();
    }

    let mut inner = state.inner.lock().map_err(|_| "State lock poisoned")?;
    inner.live.insert(
        game.id.clone(),
        LiveGameMeta {
            status: if show_now {
                GameRuntimeStatus::Active
            } else {
                GameRuntimeStatus::Background
            },
            visible: show_now && !overlay_open,
            ad_block: ad_block_flag,
            block_media: block_media_flag,
            blocked_requests: blocked_counter,
            last_pulse_ts: Some(now_unix_secs()),
            pulse_active_until: None,
        },
    );

    Ok(())
}

fn perform_optimize(app: &AppHandle, state: &AppState) -> OptimizeResult {
    let before = memory::get_memory_stats().total_ram_mb;

    let (running_ids, auto_hib_ids) = {
        let inner = match state.inner.lock() {
            Ok(g) => g,
            Err(_) => {
                return OptimizeResult {
                    before_mb: before,
                    after_mb: before,
                    freed_mb: 0.0,
                    trimmed_processes: 0,
                    suspended_games: 0,
                }
            }
        };

        let running: Vec<String> = inner.live.keys().cloned().collect();
        let auto_hib: Vec<String> = inner
            .live
            .iter()
            .filter(|(gid, meta)| {
                meta.status == GameRuntimeStatus::Background
                    && inner
                        .config
                        .games
                        .iter()
                        .find(|g| &g.id == *gid)
                        .map(|g| g.auto_hibernate_when_hidden)
                        .unwrap_or(false)
            })
            .map(|(gid, _)| gid.clone())
            .collect();
        (running, auto_hib)
    };

    for gid in &running_ids {
        let label = game_webview_label(gid);
        if let Some(wv) = app.get_webview(&label) {
            webview_ctrl::set_low_memory_target(&wv, true);
        }
    }

    let mut suspended_games = 0usize;
    for gid in &auto_hib_ids {
        let label = game_webview_label(gid);
        if let Some(wv) = app.get_webview(&label) {
            webview_ctrl::suspend_webview(&wv);
            suspended_games += 1;
        }
    }

    if suspended_games > 0 {
        if let Ok(mut inner) = state.inner.lock() {
            for gid in &auto_hib_ids {
                if let Some(meta) = inner.live.get_mut(gid) {
                    meta.status = GameRuntimeStatus::Suspended;
                    meta.visible = false;
                    meta.last_pulse_ts = Some(now_unix_secs());
                }
            }
        }
    }

    let trimmed_processes = memory::trim_all_working_sets();
    std::thread::sleep(Duration::from_millis(120));
    let after = memory::get_memory_stats().total_ram_mb;

    if let Ok(inner) = state.inner.lock() {
        let snap = build_snapshot(&inner);
        emit_state_changed(app, &snap);
    }

    OptimizeResult {
        before_mb: before,
        after_mb: after,
        freed_mb: (before - after).max(0.0),
        trimmed_processes,
        suspended_games,
    }
}

// ======================= TAURI COMMANDS =======================
// IMPORTANTE: Todos os comandos são `async fn` para rodar fora da main thread (event loop).
// No Windows/WebView2, chamar `add_child` ou `with_webview` em um comando síncrono causa deadlock!

#[tauri::command]
async fn get_snapshot(state: State<'_, AppState>) -> Result<AppSnapshot, String> {
    let inner = state.inner.lock().map_err(|_| "State lock poisoned")?;
    Ok(build_snapshot(&inner))
}

#[tauri::command]
async fn get_memory_stats() -> MemoryStats {
    memory::get_memory_stats()
}

#[tauri::command]
async fn optimize_memory(app: AppHandle, state: State<'_, AppState>) -> Result<OptimizeResult, String> {
    Ok(perform_optimize(&app, &state))
}

#[tauri::command]
async fn set_overlay_open(app: AppHandle, state: State<'_, AppState>, open: bool) -> Result<(), String> {
    let (to_hide, to_show) = {
        let mut inner = state.inner.lock().map_err(|_| "State lock poisoned")?;
        if inner.overlay_open == open {
            return Ok(());
        }
        inner.overlay_open = open;

        if open {
            let ids: Vec<String> = inner
                .live
                .iter()
                .filter(|(_, m)| m.status == GameRuntimeStatus::Active)
                .map(|(id, _)| id.clone())
                .collect();
            for id in &ids {
                if let Some(m) = inner.live.get_mut(id) {
                    m.visible = false;
                }
            }
            (ids, Vec::new())
        } else {
            let mut show_list = Vec::new();
            let active_ids: Vec<String> = inner
                .live
                .iter()
                .filter(|(_, m)| m.status == GameRuntimeStatus::Active)
                .map(|(id, _)| id.clone())
                .collect();
            for id in active_ids {
                if let Some(rect) = inner.last_rects.get(&id).cloned() {
                    if let Some(m) = inner.live.get_mut(&id) {
                        m.visible = true;
                    }
                    show_list.push((id, rect));
                }
            }
            (Vec::new(), show_list)
        }
    };

    for id in to_hide {
        if let Some(wv) = app.get_webview(&game_webview_label(&id)) {
            let _ = wv.hide();
        }
    }

    for (id, rect) in to_show {
        if let Some(wv) = app.get_webview(&game_webview_label(&id)) {
            if rect.width >= 20.0 && rect.height >= 20.0 {
                let _ = wv.set_position(LogicalPosition::new(rect.x, rect.y));
                let _ = wv.set_size(LogicalSize::new(rect.width, rect.height));
                let _ = wv.show();
            }
        }
    }

    Ok(())
}

#[tauri::command]
async fn sync_layout(
    app: AppHandle,
    state: State<'_, AppState>,
    rects: Vec<SlotRect>,
) -> Result<(), String> {
    let overlay_open = {
        let mut inner = state.inner.lock().map_err(|_| "State lock poisoned")?;
        inner.last_rects.clear();
        for r in &rects {
            inner.last_rects.insert(r.game_id.clone(), r.clone());
        }
        inner.overlay_open
    };

    if overlay_open {
        let ids: Vec<String> = {
            let inner = state.inner.lock().map_err(|_| "State lock poisoned")?;
            inner.live.keys().cloned().collect()
        };
        for id in ids {
            if let Some(wv) = app.get_webview(&game_webview_label(&id)) {
                let _ = wv.hide();
            }
        }
        return Ok(());
    }

    let visible_ids: HashSet<String> = rects.iter().map(|r| r.game_id.clone()).collect();
    let mut status_changed = false;

    // Posiciona e mostra os webviews visíveis (se já carregados e não suspensos)
    for r in &rects {
        if r.width < 20.0 || r.height < 20.0 {
            continue;
        }
        let status = {
            let inner = state.inner.lock().map_err(|_| "State lock poisoned")?;
            inner.live.get(&r.game_id).map(|m| m.status)
        };

        if let Some(st) = status {
            if st != GameRuntimeStatus::Suspended {
                if let Some(wv) = app.get_webview(&game_webview_label(&r.game_id)) {
                    let _ = wv.set_position(LogicalPosition::new(r.x, r.y));
                    let _ = wv.set_size(LogicalSize::new(r.width, r.height));
                    let _ = wv.show();

                    if let Ok(mut inner) = state.inner.lock() {
                        if let Some(m) = inner.live.get_mut(&r.game_id) {
                            if m.status != GameRuntimeStatus::Active || !m.visible {
                                status_changed = true;
                            }
                            m.status = GameRuntimeStatus::Active;
                            m.visible = true;
                        }
                    }
                }
            }
        }
    }

    // Oculta os demais jogos rodando que não estão em nenhum slot visível
    let hidden_candidates: Vec<(String, bool, bool)> = {
        let inner = state.inner.lock().map_err(|_| "State lock poisoned")?;
        inner
            .live
            .iter()
            .filter(|(gid, _)| !visible_ids.contains(*gid))
            .map(|(gid, m)| {
                let auto_hib = inner
                    .config
                    .games
                    .iter()
                    .find(|g| &g.id == gid)
                    .map(|g| g.auto_hibernate_when_hidden)
                    .unwrap_or(false);
                (gid.clone(), m.status == GameRuntimeStatus::Suspended, auto_hib)
            })
            .collect()
    };

    for (gid, already_susp, auto_hib) in hidden_candidates {
        if let Some(wv) = app.get_webview(&game_webview_label(&gid)) {
            let _ = wv.hide();
            if auto_hib && !already_susp {
                webview_ctrl::suspend_webview(&wv);
                if let Ok(mut inner) = state.inner.lock() {
                    if let Some(m) = inner.live.get_mut(&gid) {
                        m.status = GameRuntimeStatus::Suspended;
                        m.visible = false;
                        m.last_pulse_ts = Some(now_unix_secs());
                        status_changed = true;
                    }
                }
            } else if !already_susp {
                webview_ctrl::set_low_memory_target(&wv, true);
                if let Ok(mut inner) = state.inner.lock() {
                    if let Some(m) = inner.live.get_mut(&gid) {
                        if m.status != GameRuntimeStatus::Background || m.visible {
                            status_changed = true;
                        }
                        m.status = GameRuntimeStatus::Background;
                        m.visible = false;
                    }
                }
            }
        }
    }

    if status_changed {
        if let Ok(inner) = state.inner.lock() {
            let snap = build_snapshot(&inner);
            emit_state_changed(&app, &snap);
        }
    }

    Ok(())
}

#[tauri::command]
async fn open_game_in_slot(
    app: AppHandle,
    state: State<'_, AppState>,
    game_id: String,
    slot_index: usize,
    rect: Option<SlotRect>,
) -> Result<AppSnapshot, String> {
    if slot_index >= 4 {
        return Err("Slot inválido".into());
    }

    let previous_in_slot: Option<String>;
    {
        let mut inner = state.inner.lock().map_err(|_| "State lock poisoned")?;

        // Se o jogo já está em outro slot visível, limpa o slot anterior (evita duplicata)
        for s in inner.config.settings.slots.iter_mut() {
            if s.as_deref() == Some(game_id.as_str()) {
                *s = None;
            }
        }
        previous_in_slot = inner.config.settings.slots[slot_index].clone();
        inner.config.settings.slots[slot_index] = Some(game_id.clone());
        if let Some(r) = &rect {
            inner.last_rects.insert(game_id.clone(), r.clone());
        }
        persist_locked(&inner);
    }

    // Se havia outro jogo ocupando esse slot, move para 2º plano (ou hiberna se auto_hibernate)
    if let Some(prev_id) = previous_in_slot {
        if prev_id != game_id {
            let auto_hib = {
                let inner = state.inner.lock().map_err(|_| "State lock poisoned")?;
                inner
                    .config
                    .games
                    .iter()
                    .find(|g| g.id == prev_id)
                    .map(|g| g.auto_hibernate_when_hidden)
                    .unwrap_or(false)
            };
            if let Some(prev_wv) = app.get_webview(&game_webview_label(&prev_id)) {
                let _ = prev_wv.hide();
                if auto_hib {
                    webview_ctrl::suspend_webview(&prev_wv);
                } else {
                    webview_ctrl::set_low_memory_target(&prev_wv, true);
                }
                if let Ok(mut inner) = state.inner.lock() {
                    if let Some(m) = inner.live.get_mut(&prev_id) {
                        m.status = if auto_hib {
                            GameRuntimeStatus::Suspended
                        } else {
                            GameRuntimeStatus::Background
                        };
                        m.visible = false;
                        if auto_hib {
                            m.last_pulse_ts = Some(now_unix_secs());
                        }
                    }
                }
            }
        }
    }

    ensure_game_webview(&app, &state, &game_id, rect.as_ref(), true)?;

    let inner = state.inner.lock().map_err(|_| "State lock poisoned")?;
    Ok(build_snapshot(&inner))
}

#[tauri::command]
async fn hide_game_to_background(
    app: AppHandle,
    state: State<'_, AppState>,
    game_id: String,
) -> Result<AppSnapshot, String> {
    let auto_hib = {
        let mut inner = state.inner.lock().map_err(|_| "State lock poisoned")?;
        for s in inner.config.settings.slots.iter_mut() {
            if s.as_deref() == Some(game_id.as_str()) {
                *s = None;
            }
        }
        persist_locked(&inner);
        inner
            .config
            .games
            .iter()
            .find(|g| g.id == game_id)
            .map(|g| g.auto_hibernate_when_hidden)
            .unwrap_or(false)
    };

    if let Some(wv) = app.get_webview(&game_webview_label(&game_id)) {
        let _ = wv.hide();
        if auto_hib {
            webview_ctrl::suspend_webview(&wv);
        } else {
            webview_ctrl::set_low_memory_target(&wv, true);
        }
    }

    let mut inner = state.inner.lock().map_err(|_| "State lock poisoned")?;
    if inner.focused_game_id.as_deref() == Some(game_id.as_str()) {
        inner.focused_game_id = None;
    }
    if let Some(m) = inner.live.get_mut(&game_id) {
        m.visible = false;
        if m.status != GameRuntimeStatus::Suspended {
            m.status = if auto_hib {
                GameRuntimeStatus::Suspended
            } else {
                GameRuntimeStatus::Background
            };
        }
        if auto_hib {
            m.last_pulse_ts = Some(now_unix_secs());
        }
    }
    Ok(build_snapshot(&inner))
}

#[tauri::command]
async fn toggle_suspend_game(
    app: AppHandle,
    state: State<'_, AppState>,
    game_id: String,
) -> Result<AppSnapshot, String> {
    let (currently_suspended, is_in_visible_slot, rect, overlay_open) = {
        let inner = state.inner.lock().map_err(|_| "State lock poisoned")?;
        let susp = inner
            .live
            .get(&game_id)
            .map(|m| m.status == GameRuntimeStatus::Suspended)
            .unwrap_or(false);
        let vis_count = visible_slot_count(&inner.config.settings.layout_mode);
        let in_slot = inner.config.settings.slots[..vis_count]
            .iter()
            .any(|s| s.as_deref() == Some(game_id.as_str()));
        let rect = inner.last_rects.get(&game_id).cloned();
        (susp, in_slot, rect, inner.overlay_open)
    };

    if let Some(wv) = app.get_webview(&game_webview_label(&game_id)) {
        if currently_suspended {
            webview_ctrl::resume_webview(&wv);
            if is_in_visible_slot && !overlay_open {
                if let Some(r) = &rect {
                    if r.width >= 20.0 && r.height >= 20.0 {
                        let _ = wv.set_position(LogicalPosition::new(r.x, r.y));
                        let _ = wv.set_size(LogicalSize::new(r.width, r.height));
                    }
                }
                let _ = wv.show();
            }
            let mut inner = state.inner.lock().map_err(|_| "State lock poisoned")?;
            if let Some(m) = inner.live.get_mut(&game_id) {
                m.pulse_active_until = None;
                m.status = if is_in_visible_slot {
                    GameRuntimeStatus::Active
                } else {
                    GameRuntimeStatus::Background
                };
                m.visible = is_in_visible_slot && !overlay_open;
            }
        } else {
            webview_ctrl::set_low_memory_target(&wv, true);
            webview_ctrl::suspend_webview(&wv);
            let mut inner = state.inner.lock().map_err(|_| "State lock poisoned")?;
            if let Some(m) = inner.live.get_mut(&game_id) {
                m.status = GameRuntimeStatus::Suspended;
                m.visible = false;
                m.last_pulse_ts = Some(now_unix_secs());
                m.pulse_active_until = None;
            }
        }
    }

    let inner = state.inner.lock().map_err(|_| "State lock poisoned")?;
    Ok(build_snapshot(&inner))
}

#[tauri::command]
async fn unload_game(
    app: AppHandle,
    state: State<'_, AppState>,
    game_id: String,
) -> Result<AppSnapshot, String> {
    if let Some(wv) = app.get_webview(&game_webview_label(&game_id)) {
        let _ = wv.close();
    }

    let mut inner = state.inner.lock().map_err(|_| "State lock poisoned")?;
    inner.live.remove(&game_id);
    inner.last_rects.remove(&game_id);
    if inner.focused_game_id.as_deref() == Some(game_id.as_str()) {
        inner.focused_game_id = None;
    }
    for s in inner.config.settings.slots.iter_mut() {
        if s.as_deref() == Some(game_id.as_str()) {
            *s = None;
        }
    }
    persist_locked(&inner);
    Ok(build_snapshot(&inner))
}

#[tauri::command]
async fn toggle_mute_game(
    app: AppHandle,
    state: State<'_, AppState>,
    game_id: String,
) -> Result<AppSnapshot, String> {
    let effective_muted = {
        let mut inner = state.inner.lock().map_err(|_| "State lock poisoned")?;
        let global_muted = inner.config.settings.global_muted;
        let game = inner
            .config
            .games
            .iter_mut()
            .find(|g| g.id == game_id)
            .ok_or_else(|| "Jogo não encontrado".to_string())?;
        game.muted = !game.muted;
        let eff = global_muted || game.muted;
        persist_locked(&inner);
        eff
    };

    if let Some(wv) = app.get_webview(&game_webview_label(&game_id)) {
        webview_ctrl::set_muted(&wv, effective_muted);
    }

    let inner = state.inner.lock().map_err(|_| "State lock poisoned")?;
    Ok(build_snapshot(&inner))
}

#[tauri::command]
async fn toggle_global_mute(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<AppSnapshot, String> {
    let targets: Vec<(String, bool)> = {
        let mut inner = state.inner.lock().map_err(|_| "State lock poisoned")?;
        inner.config.settings.global_muted = !inner.config.settings.global_muted;
        let gm = inner.config.settings.global_muted;
        persist_locked(&inner);
        inner
            .config
            .games
            .iter()
            .map(|g| (g.id.clone(), gm || g.muted))
            .collect()
    };

    for (gid, muted) in targets {
        if let Some(wv) = app.get_webview(&game_webview_label(&gid)) {
            webview_ctrl::set_muted(&wv, muted);
        }
    }

    let inner = state.inner.lock().map_err(|_| "State lock poisoned")?;
    Ok(build_snapshot(&inner))
}

#[tauri::command]
async fn toggle_eco_game(
    app: AppHandle,
    state: State<'_, AppState>,
    game_id: String,
) -> Result<AppSnapshot, String> {
    let (updated_game, global_low_mem) = {
        let mut inner = state.inner.lock().map_err(|_| "State lock poisoned")?;
        let global_low = inner.config.settings.low_memory_global;
        let game = inner
            .config
            .games
            .iter_mut()
            .find(|g| g.id == game_id)
            .ok_or_else(|| "Jogo não encontrado".to_string())?;
        game.eco_mode = !game.eco_mode;
        let cloned = game.clone();
        persist_locked(&inner);
        (cloned, global_low)
    };

    if let Some(wv) = app.get_webview(&game_webview_label(&game_id)) {
        let _ = wv.eval(&eco_script::build_update_script(&updated_game));
        webview_ctrl::set_low_memory_target(&wv, global_low_mem || updated_game.eco_mode);
    }

    let inner = state.inner.lock().map_err(|_| "State lock poisoned")?;
    Ok(build_snapshot(&inner))
}

#[tauri::command]
async fn set_game_zoom(
    app: AppHandle,
    state: State<'_, AppState>,
    game_id: String,
    zoom: f64,
) -> Result<AppSnapshot, String> {
    let clamped = (zoom * 20.0).round() / 20.0;
    let clamped = clamped.clamp(0.5, 1.5);
    {
        let mut inner = state.inner.lock().map_err(|_| "State lock poisoned")?;
        if let Some(g) = inner.config.games.iter_mut().find(|g| g.id == game_id) {
            g.zoom = clamped;
            persist_locked(&inner);
        }
    }
    if let Some(wv) = app.get_webview(&game_webview_label(&game_id)) {
        let _ = wv.set_zoom(clamped);
    }
    let inner = state.inner.lock().map_err(|_| "State lock poisoned")?;
    Ok(build_snapshot(&inner))
}

#[tauri::command]
async fn reload_game(app: AppHandle, game_id: String) -> Result<(), String> {
    if let Some(wv) = app.get_webview(&game_webview_label(&game_id)) {
        webview_ctrl::reload_webview(&wv);
    }
    Ok(())
}

#[tauri::command]
async fn navigate_game_home(
    app: AppHandle,
    state: State<'_, AppState>,
    game_id: String,
) -> Result<(), String> {
    let url_str = {
        let inner = state.inner.lock().map_err(|_| "State lock poisoned")?;
        inner
            .config
            .games
            .iter()
            .find(|g| g.id == game_id)
            .map(|g| g.url.clone())
            .ok_or_else(|| "Jogo não encontrado".to_string())?
    };
    if let Some(wv) = app.get_webview(&game_webview_label(&game_id)) {
        if let Ok(parsed) = url::Url::parse(&url_str) {
            let _ = wv.navigate(parsed);
        }
    }
    Ok(())
}

#[tauri::command]
async fn swap_slots(
    state: State<'_, AppState>,
    slot_a: usize,
    slot_b: usize,
) -> Result<AppSnapshot, String> {
    if slot_a >= 4 || slot_b >= 4 {
        return Err("Slot inválido".into());
    }
    let mut inner = state.inner.lock().map_err(|_| "State lock poisoned")?;
    inner.config.settings.slots.swap(slot_a, slot_b);
    persist_locked(&inner);
    Ok(build_snapshot(&inner))
}

/// Restaura o estado Eco/Memória configurado em cada jogo (usado ao sair do Modo Foco).
fn restore_all_games_eco_state(app: &AppHandle, state: &AppState) {
    let items: Vec<(GameConfig, bool)> = {
        let Ok(inner) = state.inner.lock() else {
            return;
        };
        let gl = inner.config.settings.low_memory_global;
        inner
            .config
            .games
            .iter()
            .filter(|g| inner.live.contains_key(&g.id))
            .map(|g| (g.clone(), gl || g.eco_mode))
            .collect()
    };

    for (g, low_mem) in items {
        if let Some(wv) = app.get_webview(&game_webview_label(&g.id)) {
            webview_ctrl::set_low_memory_target(&wv, low_mem);
            let _ = wv.eval(&eco_script::build_update_script(&g));
        }
    }
}

#[tauri::command]
async fn enter_focus_mode(
    app: AppHandle,
    state: State<'_, AppState>,
    game_id: String,
    full_rect: Option<SlotRect>,
) -> Result<AppSnapshot, String> {
    // 1. Garante que o jogo focado esteja carregado e acordado
    ensure_game_webview(&app, &state, &game_id, full_rect.as_ref(), true)?;

    // 2. Atualiza estado e coleta dados do jogo focado + demais jogos ativos
    let (focused_game, other_games) = {
        let mut inner = state.inner.lock().map_err(|_| "State lock poisoned")?;
        inner.focused_game_id = Some(game_id.clone());
        if let Some(r) = &full_rect {
            inner.last_rects.insert(game_id.clone(), r.clone());
        }

        let focused = inner
            .config
            .games
            .iter()
            .find(|g| g.id == game_id)
            .cloned();

        let others: Vec<(String, bool, bool)> = inner
            .live
            .iter()
            .filter(|(gid, _)| gid.as_str() != game_id.as_str())
            .map(|(gid, meta)| {
                let auto_hib = inner
                    .config
                    .games
                    .iter()
                    .find(|g| &g.id == gid)
                    .map(|g| g.auto_hibernate_when_hidden)
                    .unwrap_or(false);
                (gid.clone(), meta.status == GameRuntimeStatus::Suspended, auto_hib)
            })
            .collect();

        (focused, others)
    };

    // 3. Jogo focado ganha fluidez total (60 FPS + animações + memória normal) enquanto está em tela cheia
    if let Some(wv) = app.get_webview(&game_webview_label(&game_id)) {
        let keep_alive = focused_game.as_ref().map(|g| g.keep_alive_spoof).unwrap_or(true);
        webview_ctrl::set_low_memory_target(&wv, false);
        let _ = wv.eval(&eco_script::build_custom_update_script(false, 60, false, keep_alive));
        if let Some(r) = &full_rect {
            if r.width >= 20.0 && r.height >= 20.0 {
                let _ = wv.set_position(LogicalPosition::new(r.x, r.y));
                let _ = wv.set_size(LogicalSize::new(r.width, r.height));
            }
        }
        let _ = wv.show();
    }

    // 4. Todas as outras janelas entram em Economia Máxima Segura em 2º plano:
    // ocultas, 2 FPS, animações pausadas, keep_alive=true (não desconecta do servidor!), MemoryTarget=LOW
    for (other_id, already_susp, auto_hib) in other_games {
        if let Some(wv) = app.get_webview(&game_webview_label(&other_id)) {
            let _ = wv.hide();
            webview_ctrl::set_low_memory_target(&wv, true);

            if auto_hib && !already_susp {
                webview_ctrl::suspend_webview(&wv);
                if let Ok(mut inner) = state.inner.lock() {
                    if let Some(m) = inner.live.get_mut(&other_id) {
                        m.status = GameRuntimeStatus::Suspended;
                        m.visible = false;
                        m.last_pulse_ts = Some(now_unix_secs());
                    }
                }
            } else if !already_susp {
                let _ = wv.eval(&eco_script::build_custom_update_script(true, 2, true, true));
                if let Ok(mut inner) = state.inner.lock() {
                    if let Some(m) = inner.live.get_mut(&other_id) {
                        m.status = GameRuntimeStatus::Background;
                        m.visible = false;
                    }
                }
            }
        }
    }

    // 5. Trim leve de working set em background para liberar RAM das janelas ocultas imediatamente
    std::thread::spawn(|| {
        std::thread::sleep(Duration::from_millis(250));
        let _ = memory::trim_all_working_sets();
    });

    let inner = state.inner.lock().map_err(|_| "State lock poisoned")?;
    Ok(build_snapshot(&inner))
}

#[tauri::command]
async fn exit_focus_mode(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<AppSnapshot, String> {
    {
        let mut inner = state.inner.lock().map_err(|_| "State lock poisoned")?;
        inner.focused_game_id = None;
    }

    restore_all_games_eco_state(&app, &state);

    let inner = state.inner.lock().map_err(|_| "State lock poisoned")?;
    Ok(build_snapshot(&inner))
}

#[tauri::command]
async fn fill_game_login(
    app: AppHandle,
    state: State<'_, AppState>,
    game_id: String,
    submit: bool,
) -> Result<(), String> {
    let (email, pass_enc) = {
        let inner = state.inner.lock().map_err(|_| "State lock poisoned")?;
        let game = inner
            .config
            .games
            .iter()
            .find(|g| g.id == game_id)
            .ok_or_else(|| "Jogo não encontrado".to_string())?;
        (game.saved_email.clone(), game.saved_password_enc.clone())
    };

    if email.is_empty() && pass_enc.is_empty() {
        return Err("Nenhum login salvo neste jogo. Clique no ícone de configurações do jogo para salvar o e-mail e a senha desta conta.".into());
    }

    let plain_pass = vault::decrypt_secret(&pass_enc)?;
    let js = eco_script::build_autofill_script(&email, &plain_pass, submit, true);

    if let Some(wv) = app.get_webview(&game_webview_label(&game_id)) {
        let _ = wv.eval(&js);
    }
    Ok(())
}

#[tauri::command]
async fn clear_game_session(
    app: AppHandle,
    state: State<'_, AppState>,
    game_id: String,
) -> Result<(), String> {
    let home_url = {
        let inner = state.inner.lock().map_err(|_| "State lock poisoned")?;
        inner
            .config
            .games
            .iter()
            .find(|g| g.id == game_id)
            .map(|g| g.url.clone())
            .ok_or_else(|| "Jogo não encontrado".to_string())?
    };

    if let Some(wv) = app.get_webview(&game_webview_label(&game_id)) {
        webview_ctrl::clear_profile_session(&wv);
        let _ = wv.eval("try { localStorage.clear(); sessionStorage.clear(); } catch(_) {}");
        std::thread::sleep(Duration::from_millis(200));
        if let Ok(parsed) = url::Url::parse(&home_url) {
            let _ = wv.navigate(parsed);
        }
    }
    Ok(())
}

#[tauri::command]
async fn save_game(
    app: AppHandle,
    state: State<'_, AppState>,
    mut game: GameConfig,
    new_password: Option<String>,
) -> Result<AppSnapshot, String> {
    // Se o usuário digitou uma senha nova (ou limpou com ""), criptografa via Windows DPAPI;
    // se `new_password == None`, preserva a senha criptografada já salva no config.
    let encrypted_override = match new_password {
        Some(pwd) => Some(vault::encrypt_secret(&pwd)?),
        None => None,
    };

    let (global_muted, global_low_mem, url_changed, profile_changed, was_live, prev_rect, was_visible) = {
        let mut inner = state.inner.lock().map_err(|_| "State lock poisoned")?;
        let gm = inner.config.settings.global_muted;
        let gl = inner.config.settings.low_memory_global;
        let mut url_changed = false;
        let mut profile_changed = false;

        if let Some(existing) = inner.config.games.iter_mut().find(|g| g.id == game.id) {
            if existing.url != game.url {
                url_changed = true;
            }
            if existing.isolated_profile != game.isolated_profile {
                profile_changed = true;
            }
            game.saved_password_enc = match encrypted_override {
                Some(enc) => enc,
                None => existing.saved_password_enc.clone(),
            };
            *existing = game.clone();
        } else {
            game.saved_password_enc = encrypted_override.unwrap_or_default();
            inner.config.games.push(game.clone());
        }

        let was_live = inner.live.contains_key(&game.id);
        let was_visible = inner
            .live
            .get(&game.id)
            .map(|m| m.status == GameRuntimeStatus::Active)
            .unwrap_or(false);
        let prev_rect = inner.last_rects.get(&game.id).cloned();

        if let Some(meta) = inner.live.get(&game.id) {
            meta.ad_block.store(game.ad_block, Ordering::Relaxed);
            meta.block_media.store(game.block_media, Ordering::Relaxed);
        }

        persist_locked(&inner);
        (gm, gl, url_changed, profile_changed, was_live, prev_rect, was_visible)
    };

    // Se o usuário ativou/desativou "Sessão isolada" em um jogo já aberto, recria o WebView no novo perfil automaticamente!
    if profile_changed && was_live {
        if let Some(wv) = app.get_webview(&game_webview_label(&game.id)) {
            let _ = wv.close();
        }
        if let Ok(mut inner) = state.inner.lock() {
            inner.live.remove(&game.id);
        }
        ensure_game_webview(&app, &state, &game.id, prev_rect.as_ref(), was_visible)?;
    } else if let Some(wv) = app.get_webview(&game_webview_label(&game.id)) {
        webview_ctrl::set_muted(&wv, global_muted || game.muted);
        webview_ctrl::set_low_memory_target(&wv, global_low_mem || game.eco_mode);
        let _ = wv.set_zoom(game.zoom.clamp(0.5, 1.5));
        let _ = wv.eval(&eco_script::build_update_script(&game));
        if url_changed {
            if let Ok(parsed) = url::Url::parse(&game.url) {
                let _ = wv.navigate(parsed);
            }
        }
    }

    let inner = state.inner.lock().map_err(|_| "State lock poisoned")?;
    Ok(build_snapshot(&inner))
}

#[tauri::command]
async fn delete_game(
    app: AppHandle,
    state: State<'_, AppState>,
    game_id: String,
) -> Result<AppSnapshot, String> {
    if let Some(wv) = app.get_webview(&game_webview_label(&game_id)) {
        let _ = wv.close();
    }
    let mut inner = state.inner.lock().map_err(|_| "State lock poisoned")?;
    inner.live.remove(&game_id);
    inner.last_rects.remove(&game_id);
    if inner.focused_game_id.as_deref() == Some(game_id.as_str()) {
        inner.focused_game_id = None;
    }
    inner.config.games.retain(|g| g.id != game_id);
    for s in inner.config.settings.slots.iter_mut() {
        if s.as_deref() == Some(game_id.as_str()) {
            *s = None;
        }
    }
    persist_locked(&inner);
    Ok(build_snapshot(&inner))
}

#[tauri::command]
async fn update_settings(
    app: AppHandle,
    state: State<'_, AppState>,
    settings: AppSettings,
) -> Result<AppSnapshot, String> {
    let (low_mem_targets, mute_targets, exited_focus) = {
        let mut inner = state.inner.lock().map_err(|_| "State lock poisoned")?;
        let layout_changed = inner.config.settings.layout_mode != settings.layout_mode;
        let exited_focus = layout_changed && inner.focused_game_id.is_some();
        if exited_focus {
            inner.focused_game_id = None;
        }
        inner.config.settings = settings;
        persist_locked(&inner);

        let gl = inner.config.settings.low_memory_global;
        let gm = inner.config.settings.global_muted;
        let focused = inner.focused_game_id.clone();

        let lm: Vec<(String, bool)> = inner
            .config
            .games
            .iter()
            .map(|g| {
                let is_focused = focused.as_deref() == Some(g.id.as_str());
                (g.id.clone(), !is_focused && (gl || g.eco_mode))
            })
            .collect();
        let mt: Vec<(String, bool)> = inner
            .config
            .games
            .iter()
            .map(|g| (g.id.clone(), gm || g.muted))
            .collect();
        (lm, mt, exited_focus)
    };

    if exited_focus {
        restore_all_games_eco_state(&app, &state);
    }

    for (gid, low) in low_mem_targets {
        if let Some(wv) = app.get_webview(&game_webview_label(&gid)) {
            webview_ctrl::set_low_memory_target(&wv, low);
        }
    }
    for (gid, muted) in mute_targets {
        if let Some(wv) = app.get_webview(&game_webview_label(&gid)) {
            webview_ctrl::set_muted(&wv, muted);
        }
    }

    let inner = state.inner.lock().map_err(|_| "State lock poisoned")?;
    Ok(build_snapshot(&inner))
}

// ======================= BACKGROUND HOUSEKEEPING =======================

fn spawn_housekeeping_thread(app: AppHandle) {
    std::thread::spawn(move || {
        let mut last_trim = Instant::now();

        loop {
            std::thread::sleep(Duration::from_secs(15));

            let state = app.state::<AppState>();

            // 1. Auto-Trim periódico
            let auto_trim_mins = {
                match state.inner.lock() {
                    Ok(inner) => inner.config.settings.auto_trim_minutes,
                    Err(_) => 0,
                }
            };
            if auto_trim_mins > 0
                && last_trim.elapsed() >= Duration::from_secs(auto_trim_mins as u64 * 60)
            {
                let _ = perform_optimize(&app, &state);
                last_trim = Instant::now();
            }

            // 2. Modo Pulso (acorda jogos hibernados periodicamente por 20s e suspende de volta)
            let now_unix = now_unix_secs();
            let now_inst = Instant::now();
            let mut to_wake = Vec::new();
            let mut to_resuspend = Vec::new();

            if let Ok(inner) = state.inner.lock() {
                for game in &inner.config.games {
                    if game.pulse_interval_mins == 0 {
                        continue;
                    }
                    if let Some(meta) = inner.live.get(&game.id) {
                        if let Some(until) = meta.pulse_active_until {
                            if now_inst >= until && meta.status == GameRuntimeStatus::Background {
                                to_resuspend.push(game.id.clone());
                            }
                        } else if meta.status == GameRuntimeStatus::Suspended {
                            let last = meta.last_pulse_ts.unwrap_or(0);
                            if now_unix.saturating_sub(last)
                                >= game.pulse_interval_mins as u64 * 60
                            {
                                to_wake.push(game.id.clone());
                            }
                        }
                    }
                }
            }

            let mut changed = false;
            for gid in to_wake {
                if let Some(wv) = app.get_webview(&game_webview_label(&gid)) {
                    let _ = wv.hide();
                    webview_ctrl::resume_webview(&wv);
                    if let Ok(mut inner) = state.inner.lock() {
                        if let Some(m) = inner.live.get_mut(&gid) {
                            m.status = GameRuntimeStatus::Background;
                            m.visible = false;
                            m.pulse_active_until = Some(Instant::now() + Duration::from_secs(20));
                            changed = true;
                        }
                    }
                }
            }

            for gid in to_resuspend {
                if let Some(wv) = app.get_webview(&game_webview_label(&gid)) {
                    webview_ctrl::suspend_webview(&wv);
                    if let Ok(mut inner) = state.inner.lock() {
                        if let Some(m) = inner.live.get_mut(&gid) {
                            m.status = GameRuntimeStatus::Suspended;
                            m.visible = false;
                            m.pulse_active_until = None;
                            m.last_pulse_ts = Some(now_unix_secs());
                            changed = true;
                        }
                    }
                }
            }

            if changed {
                if let Ok(inner) = state.inner.lock() {
                    let snap = build_snapshot(&inner);
                    emit_state_changed(&app, &snap);
                }
            }
        }
    });
}

// ======================= ENTRYPOINT =======================

pub fn run() {
    // Flags globais do WebView2 para reduzir consumo de RAM e evitar pausas indesejadas em modo Eco
    #[cfg(windows)]
    {
        if std::env::var("WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS").is_err() {
            std::env::set_var(
                "WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS",
                "--disable-features=BackForwardCache,Translate,MediaRouter,OptimizationHints,InterestFeedContentSuggestions,CalculateNativeWinOcclusion,SpareRendererForSitePerProcess,Prerender2,PreloadMediaEngagementData --disable-extensions --disable-background-networking --disable-sync --disable-component-update --disable-domain-reliability --no-first-run --js-flags=--optimize-for-size --disk-cache-size=67108864 --renderer-process-limit=6",
            );
        }
    }

    tauri::Builder::default()
        .setup(|app| {
            let handle = app.handle();

            let config_dir = app
                .path()
                .app_config_dir()
                .unwrap_or_else(|_| PathBuf::from("."));
            let data_dir = app
                .path()
                .app_data_dir()
                .unwrap_or_else(|_| PathBuf::from("."));

            let config_path = config_dir.join("config.json");
            let shared_profile_dir = data_dir.join("shared_profile");

            let _ = std::fs::create_dir_all(&shared_profile_dir);

            let mut loaded_cfg = load_config(&config_path);
            // Ao iniciar o app, todos os slots começam vazios (0 MB RAM até o usuário escolher quais jogos abrir)
            loaded_cfg.settings.slots = [None, None, None, None];

            app.manage(AppState {
                inner: Mutex::new(InnerState {
                    config: loaded_cfg,
                    config_path,
                    shared_profile_dir: shared_profile_dir.clone(),
                    live: HashMap::new(),
                    last_rects: HashMap::new(),
                    focused_game_id: None,
                    overlay_open: false,
                    exiting: false,
                }),
            });

            // Cria janela nativa pai + child WebView da interface ("ui") compartilhando o mesmo ambiente WebView2
            let initial_w = 1360.0;
            let initial_h = 840.0;

            let main_win = WindowBuilder::new(handle, "main")
                .title("IdleDock — Multi-Idle Manager")
                .inner_size(initial_w, initial_h)
                .min_inner_size(900.0, 560.0)
                .visible(true)
                .center()
                .build()?;

            let ui_builder = WebviewBuilder::new("ui", WebviewUrl::App("index.html".into()))
                .data_directory(shared_profile_dir)
                .auto_resize();

            let ui_wv = main_win.add_child(
                ui_builder,
                LogicalPosition::new(0.0, 0.0),
                LogicalSize::new(initial_w, initial_h),
            )?;
            webview_ctrl::set_low_memory_target(&ui_wv, true);
            let _ = main_win.show();

            // Intercepta o X da janela para minimizar para a bandeja se configurado
            let handle_for_close = handle.clone();
            let win_for_close = main_win.clone();
            main_win.on_window_event(move |event| {
                if let WindowEvent::CloseRequested { api, .. } = event {
                    let state = handle_for_close.state::<AppState>();
                    let should_hide = state
                        .inner
                        .lock()
                        .map(|i| !i.exiting && i.config.settings.minimize_to_tray)
                        .unwrap_or(false);
                    if should_hide {
                        api.prevent_close();
                        let _ = win_for_close.hide();
                    }
                }
            });

            // Bandeja do sistema (System Tray)
            let item_open = MenuItem::with_id(handle, "open", "Abrir IdleDock", true, None::<&str>)?;
            let item_opt =
                MenuItem::with_id(handle, "optimize", "Limpar RAM agora", true, None::<&str>)?;
            let item_mute = MenuItem::with_id(
                handle,
                "mute_all",
                "Alternar Mute Global",
                true,
                None::<&str>,
            )?;
            let sep = PredefinedMenuItem::separator(handle)?;
            let item_quit =
                MenuItem::with_id(handle, "quit", "Sair do IdleDock", true, None::<&str>)?;
            let menu = Menu::with_items(
                handle,
                &[&item_open, &item_opt, &item_mute, &sep, &item_quit],
            )?;

            let mut tray_builder = TrayIconBuilder::new()
                .menu(&menu)
                .tooltip("IdleDock — Multi-Idle Manager")
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "open" => {
                        if let Some(w) = app.get_window("main") {
                            let _ = w.show();
                            let _ = w.unminimize();
                            let _ = w.set_focus();
                        }
                    }
                    "optimize" => {
                        let app_handle = app.clone();
                        tauri::async_runtime::spawn(async move {
                            let st = app_handle.state::<AppState>();
                            let _ = perform_optimize(&app_handle, &st);
                        });
                    }
                    "mute_all" => {
                        let app_handle = app.clone();
                        tauri::async_runtime::spawn(async move {
                            let st = app_handle.state::<AppState>();
                            let targets: Vec<(String, bool)> = {
                                if let Ok(mut inner) = st.inner.lock() {
                                    inner.config.settings.global_muted =
                                        !inner.config.settings.global_muted;
                                    let gm = inner.config.settings.global_muted;
                                    persist_locked(&inner);
                                    inner
                                        .config
                                        .games
                                        .iter()
                                        .map(|g| (g.id.clone(), gm || g.muted))
                                        .collect()
                                } else {
                                    vec![]
                                }
                            };
                            for (gid, muted) in targets {
                                if let Some(wv) = app_handle.get_webview(&game_webview_label(&gid)) {
                                    webview_ctrl::set_muted(&wv, muted);
                                }
                            }
                            if let Ok(inner) = st.inner.lock() {
                                let snap = build_snapshot(&inner);
                                emit_state_changed(&app_handle, &snap);
                            };
                        });
                    }
                    "quit" => {
                        let st = app.state::<AppState>();
                        if let Ok(mut inner) = st.inner.lock() {
                            inner.exiting = true;
                        }
                        app.exit(0);
                    }
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        let app = tray.app_handle();
                        if let Some(w) = app.get_window("main") {
                            let _ = w.show();
                            let _ = w.unminimize();
                            let _ = w.set_focus();
                        }
                    }
                });

            if let Some(icon) = app.default_window_icon() {
                tray_builder = tray_builder.icon(icon.clone());
            }
            let _tray = tray_builder.build(app)?;

            spawn_housekeeping_thread(handle.clone());

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_snapshot,
            get_memory_stats,
            optimize_memory,
            set_overlay_open,
            sync_layout,
            open_game_in_slot,
            hide_game_to_background,
            toggle_suspend_game,
            unload_game,
            enter_focus_mode,
            exit_focus_mode,
            toggle_mute_game,
            toggle_global_mute,
            toggle_eco_game,
            set_game_zoom,
            reload_game,
            navigate_game_home,
            swap_slots,
            fill_game_login,
            clear_game_session,
            save_game,
            delete_game,
            update_settings,
        ])
        .run(tauri::generate_context!())
        .expect("erro ao iniciar IdleDock");
}
