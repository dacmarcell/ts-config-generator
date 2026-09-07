use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct LastChoice {
  pub template: Option<String>,
  pub extends: Option<String>,
}

fn config_path() -> Option<PathBuf> {
  let mut dir = dirs::config_dir()?;
  dir.push("ts-config-generator");
  fs::create_dir_all(&dir).ok()?;
  dir.push("config.json");
  Some(dir)
}

pub fn load_last_choice() -> LastChoice {
  config_path()
    .and_then(|path| fs::read_to_string(path).ok())
    .and_then(|content| serde_json::from_str(&content).ok())
    .unwrap_or_default()
}

pub fn save_last_choice(choice: &LastChoice) {
  if let Some(path) = config_path() {
    if let Ok(content) = serde_json::to_string_pretty(choice) {
      let _ = fs::write(path, content);
    }
  }
}
