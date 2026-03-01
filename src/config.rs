use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub trigger_key: String,

    pub slow_phase_duration_chars: usize,
    pub slow_phase_min_delay_ms: u64,
    pub slow_phase_max_delay_ms: u64,

    pub medium_phase_duration_chars: usize,
    pub medium_phase_min_delay_ms: u64,
    pub medium_phase_max_delay_ms: u64,

    pub fast_phase_min_delay_ms: u64,
    pub fast_phase_max_delay_ms: u64,

    pub newline_delay_ms: u64,
    pub special_char_delay_ms: u64,

    pub enable_formatting: bool,
    pub prettier_enabled: bool,
    pub black_enabled: bool,
    pub rustfmt_enabled: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            trigger_key: "v".to_string(),

            slow_phase_duration_chars: 50,
            slow_phase_min_delay_ms: 80,
            slow_phase_max_delay_ms: 150,

            medium_phase_duration_chars: 150,
            medium_phase_min_delay_ms: 40,
            medium_phase_max_delay_ms: 80,

            fast_phase_min_delay_ms: 20,
            fast_phase_max_delay_ms: 45,

            newline_delay_ms: 100,
            special_char_delay_ms: 50,

            enable_formatting: true,
            prettier_enabled: true,
            black_enabled: true,
            rustfmt_enabled: true,
        }
    }
}

impl Config {
    pub fn load() -> Result<Self> {
        let config_path = "config.toml";

        if Path::new(config_path).exists() {
            let content = fs::read_to_string(config_path)?;
            let config: Config = toml::from_str(&content)?;
            Ok(config)
        } else {
            let config = Config::default();
            config.save()?;
            Ok(config)
        }
    }

    pub fn save(&self) -> Result<()> {
        let content = toml::to_string_pretty(self)?;
        fs::write("config.toml", content)?;
        Ok(())
    }

    pub fn display_info(&self) {
        println!("Configuration loaded:");
        println!("  Trigger: Ctrl+Shift+{}", self.trigger_key.to_uppercase());
        println!(
            "  Formatting: {}",
            if self.enable_formatting {
                "Enabled"
            } else {
                "Disabled"
            }
        );
        println!("  Typing speed: Slow -> Medium -> Fast with variance");
        println!();
    }
}
