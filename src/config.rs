use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub mode: String,
    pub timer_duration: u64,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            mode: "passage".to_string(),
            timer_duration: 30,
        }
    }
}

impl Config {
    fn path() -> PathBuf {
        let home = std::env::var("HOME")
            .or_else(|_| std::env::var("USERPROFILE"))
            .unwrap_or_else(|_| ".".to_string());
        let dir = PathBuf::from(home).join(".config").join("cli-typing");
        if !dir.exists() {
            let _ = fs::create_dir_all(&dir);
        }
        dir.join("config.json")
    }

    pub fn load() -> Self {
        let path = Self::path();
        if path.exists()
            && let Ok(content) = fs::read_to_string(&path)
            && let Ok(config) = serde_json::from_str(&content)
        {
            return config;
        }
        let config = Config::default();
        config.save();
        config
    }

    pub fn save(&self) {
        let path = Self::path();
        if let Ok(content) = serde_json::to_string_pretty(self) {
            let _ = fs::write(path, content);
        }
    }
}
