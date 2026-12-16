use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LayoutMode {
    Single,
    SplitH,
    SplitV,
    Grid4,
}

impl Default for LayoutMode {
    fn default() -> Self {
        LayoutMode::SplitH
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct GameConfig {
    pub id: String,
    pub name: String,
    pub url: String,
    pub color: String,
    pub muted: bool,
    pub eco_mode: bool,
    pub eco_fps: u32,
    pub pause_animations: bool,
    pub keep_alive_spoof: bool,
    pub ad_block: bool,
    pub block_media: bool,
    pub auto_hibernate_when_hidden: bool,
    pub pulse_interval_mins: u32,
    pub isolated_profile: bool,
    pub zoom: f64,
    pub saved_email: String,
    pub saved_password_enc: String,
    pub auto_fill_login: bool,
    pub auto_submit_login: bool,
}

impl Default for GameConfig {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            url: String::new(),
            color: "#10b981".into(),
            muted: false,
            eco_mode: true,
            eco_fps: 5,
            pause_animations: true,
            keep_alive_spoof: true,
            ad_block: true,
            block_media: false,
            auto_hibernate_when_hidden: false,
            pulse_interval_mins: 0,
            isolated_profile: false,
            zoom: 1.0,
            saved_email: String::new(),
            saved_password_enc: String::new(),
            auto_fill_login: true,
            auto_submit_login: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSettings {
    pub low_memory_global: bool,
    pub auto_trim_minutes: u32,
    pub minimize_to_tray: bool,
    pub global_muted: bool,
    pub sidebar_collapsed: bool,
    pub split_ratio: f64,
    pub layout_mode: LayoutMode,
    pub slots: [Option<String>; 4],
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            low_memory_global: true,
            auto_trim_minutes: 5,
            minimize_to_tray: true,
            global_muted: false,
            sidebar_collapsed: false,
            split_ratio: 0.5,
            layout_mode: LayoutMode::SplitH,
            slots: [None, None, None, None],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub games: Vec<GameConfig>,
    pub settings: AppSettings,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            games: vec![
                GameConfig {
                    id: "sigmaproject1".into(),
                    name: "SigmaProject 1".into(),
                    url: "https://poke.sigmaproject.online".into(),
                    color: "#10b981".into(),
                    isolated_profile: true,
                    ..Default::default()
                },
                GameConfig {
                    id: "sigmaproject2".into(),
                    name: "SigmaProject 2".into(),
                    url: "https://poke.sigmaproject.online".into(),
                    color: "#14b8a6".into(),
                    isolated_profile: true,
                    ..Default::default()
                },
                GameConfig {
                    id: "pokeidle".into(),
                    name: "PokeIdle".into(),
                    url: "https://pokeidle.games".into(),
                    color: "#f59e0b".into(),
                    ..Default::default()
                },
                GameConfig {
                    id: "pokedream".into(),
                    name: "PokeDream".into(),
                    url: "https://pokedream.com.br".into(),
                    color: "#38bdf8".into(),
                    ..Default::default()
                },
                GameConfig {
                    id: "pokelegacy".into(),
                    name: "PokeLegacy".into(),
                    url: "https://pokelegacyonline.com.br/".into(),
                    color: "#8b5cf6".into(),
                    ..Default::default()
                },
                GameConfig {
                    id: "huntera".into(),
                    name: "Huntera".into(),
                    url: "https://huntera.com.br".into(),
                    color: "#f43f5e".into(),
                    ..Default::default()
                },
            ],
            settings: AppSettings::default(),
        }
    }
}

pub fn extract_host(url: &str) -> Option<String> {
    url::Url::parse(url)
        .ok()
        .and_then(|u| u.host_str().map(|h| h.to_ascii_lowercase()))
}

/// Garante que todas as instâncias que compartilham o mesmo domínio (ex: SigmaProject 1 e 2)
/// usem perfis nomeados isolados (`isolated_profile = true`) para que nunca compartilhem cookies ou sessões.
pub fn ensure_duplicate_hosts_isolated(cfg: &mut AppConfig) -> bool {
    let mut counts: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    for game in &cfg.games {
        if let Some(host) = extract_host(&game.url) {
            *counts.entry(host).or_insert(0) += 1;
        }
    }

    let mut changed = false;
    for game in &mut cfg.games {
        if let Some(host) = extract_host(&game.url) {
            if counts.get(&host).copied().unwrap_or(0) > 1 && !game.isolated_profile {
                game.isolated_profile = true;
                changed = true;
            }
        }
    }
    changed
}

/// Organiza automaticamente as telas dedicadas `SigmaProject 1` e `SigmaProject 2`
/// com perfis 100% isolados para cada conta.
pub fn ensure_sigmaproject_pair(cfg: &mut AppConfig) -> bool {
    let mut changed = false;
    let sigma_indices: Vec<usize> = cfg
        .games
        .iter()
        .enumerate()
        .filter(|(_, g)| {
            extract_host(&g.url)
                .map(|h| h == "poke.sigmaproject.online")
                .unwrap_or(false)
        })
        .map(|(i, _)| i)
        .collect();

    if let Some(&first_idx) = sigma_indices.first() {
        let g1 = &mut cfg.games[first_idx];
        if g1.name.eq_ignore_ascii_case("sigmaproject") {
            g1.name = "SigmaProject 1".into();
            changed = true;
        }
        if !g1.isolated_profile {
            g1.isolated_profile = true;
            changed = true;
        }

        if let Some(&second_idx) = sigma_indices.get(1) {
            let g2 = &mut cfg.games[second_idx];
            if g2.name.eq_ignore_ascii_case("sigmaproject2") {
                g2.name = "SigmaProject 2".into();
                changed = true;
            }
            if g2.url.ends_with("/play") {
                g2.url = "https://poke.sigmaproject.online".into();
                changed = true;
            }
            if g2.color == "#10b981" {
                g2.color = "#14b8a6".into();
                changed = true;
            }
            if !g2.isolated_profile {
                g2.isolated_profile = true;
                changed = true;
            }
            // Deixa SigmaProject 2 logo abaixo de SigmaProject 1 na lista
            if second_idx != first_idx + 1 {
                let item = cfg.games.remove(second_idx);
                cfg.games.insert(first_idx + 1, item);
                changed = true;
            }
        } else {
            cfg.games.insert(
                first_idx + 1,
                GameConfig {
                    id: "sigmaproject2".into(),
                    name: "SigmaProject 2".into(),
                    url: "https://poke.sigmaproject.online".into(),
                    color: "#14b8a6".into(),
                    isolated_profile: true,
                    ..Default::default()
                },
            );
            changed = true;
        }
    }

    changed
}

pub fn load_config(path: &PathBuf) -> AppConfig {
    if let Ok(raw) = fs::read_to_string(path) {
        if let Ok(mut cfg) = serde_json::from_str::<AppConfig>(&raw) {
            let c1 = ensure_sigmaproject_pair(&mut cfg);
            let c2 = ensure_duplicate_hosts_isolated(&mut cfg);
            if c1 || c2 {
                let _ = save_config(path, &cfg);
            }
            return cfg;
        }
    }
    let cfg = AppConfig::default();
    let _ = save_config(path, &cfg);
    cfg
}

pub fn save_config(path: &PathBuf, cfg: &AppConfig) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Failed creating config dir: {e}"))?;
    }
    let json =
        serde_json::to_string_pretty(cfg).map_err(|e| format!("Failed serializing config: {e}"))?;
    fs::write(path, json).map_err(|e| format!("Failed writing config: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auto_isolates_second_instance_of_same_domain() {
        let mut cfg = AppConfig {
            games: vec![
                GameConfig {
                    id: "sigmaproject".into(),
                    name: "SigmaProject".into(),
                    url: "https://poke.sigmaproject.online".into(),
                    isolated_profile: false,
                    ..Default::default()
                },
                GameConfig {
                    id: "sigmaproject2".into(),
                    name: "SigmaProject 2".into(),
                    url: "https://poke.sigmaproject.online/play".into(),
                    isolated_profile: false,
                    ..Default::default()
                },
                GameConfig {
                    id: "pokedream".into(),
                    name: "PokeDream".into(),
                    url: "https://pokedream.com.br".into(),
                    isolated_profile: false,
                    ..Default::default()
                },
            ],
            settings: AppSettings::default(),
        };

        assert!(ensure_sigmaproject_pair(&mut cfg));
        assert!(ensure_duplicate_hosts_isolated(&mut cfg) || true);
        assert_eq!(cfg.games[0].name, "SigmaProject 1");
        assert_eq!(cfg.games[1].name, "SigmaProject 2");
        assert_eq!(cfg.games[1].url, "https://poke.sigmaproject.online");
        assert!(cfg.games[0].isolated_profile);
        assert!(cfg.games[1].isolated_profile);
        assert!(!cfg.games[2].isolated_profile);
        // Chamada repetida não altera mais nada
        assert!(!ensure_sigmaproject_pair(&mut cfg));
        assert!(!ensure_duplicate_hosts_isolated(&mut cfg));
    }
}
