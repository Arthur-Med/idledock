export type LayoutMode = "single" | "split_h" | "split_v" | "grid4";

export type GameRuntimeStatus = "unloaded" | "active" | "background" | "suspended";

export interface GameConfig {
  id: string;
  name: string;
  url: string;
  color: string;
  muted: boolean;
  eco_mode: boolean;
  eco_fps: number;
  pause_animations: boolean;
  keep_alive_spoof: boolean;
  ad_block: boolean;
  block_media: boolean;
  auto_hibernate_when_hidden: boolean;
  pulse_interval_mins: number;
  isolated_profile: boolean;
  zoom: number;
  saved_email: string;
  saved_password_enc: string;
  auto_fill_login: boolean;
  auto_submit_login: boolean;
}

export interface AppSettings {
  low_memory_global: boolean;
  auto_trim_minutes: number;
  minimize_to_tray: boolean;
  global_muted: boolean;
  sidebar_collapsed: boolean;
  split_ratio: number;
  layout_mode: LayoutMode;
  slots: (string | null)[];
}

export interface AppConfig {
  games: GameConfig[];
  settings: AppSettings;
}

export interface GameRuntimeInfo {
  id: string;
  status: GameRuntimeStatus;
  visible: boolean;
  is_muted: boolean;
  eco_mode: boolean;
  low_memory_target: boolean;
  blocked_requests: number;
  last_pulse_ts: number | null;
  has_saved_password: boolean;
}

export interface AppSnapshot {
  config: AppConfig;
  runtime: Record<string, GameRuntimeInfo>;
  focused_game_id: string | null;
}

export interface ProcessMemInfo {
  pid: number;
  name: string;
  working_set_mb: number;
  private_mb: number;
}

export interface MemoryStats {
  app_ram_mb: number;
  webview_ram_mb: number;
  total_ram_mb: number;
  webview_process_count: number;
  system_used_mb: number;
  system_total_mb: number;
  system_load_percent: number;
  processes: ProcessMemInfo[];
}

export interface OptimizeResult {
  before_mb: number;
  after_mb: number;
  freed_mb: number;
  trimmed_processes: number;
  suspended_games: number;
}

export interface SlotRect {
  slot_index: number;
  game_id: string;
  x: number;
  y: number;
  width: number;
  height: number;
}
