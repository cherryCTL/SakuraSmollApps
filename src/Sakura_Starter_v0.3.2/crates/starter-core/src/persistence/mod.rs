//! Persistence: the app's paths and the atomic settings store.
//!
//! One shared save path for both frontends (Blueprint §21.6): a `shared`
//! setting saved in one frontend is exactly what the other one reads next.
//! Every write is atomic (temp file + rename) with owner-only permissions,
//! so a crash never leaves a half-written settings file behind.
//!
//! A product built on the Starter adds ITS persistence loaders beside these
//! (in this module or a sibling), never a second settings store.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

use crate::model::Settings;

/// The app's canonical directories and files.
#[derive(Clone, Debug)]
pub struct AppPaths {
    /// Owner-only settings (`settings.toml`).
    pub config_dir: PathBuf,
    /// Runtime state the app may recreate (logs).
    pub data_dir: PathBuf,
    /// Recreatable derived data.
    pub cache_dir: PathBuf,
    pub settings_file: PathBuf,
    pub log_file: PathBuf,
}

impl AppPaths {
    pub fn discover() -> Self {
        let root = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
        let data_root = dirs::data_dir().unwrap_or_else(|| root.clone());
        let cache_root = dirs::cache_dir().unwrap_or_else(|| root.clone());
        // The family suite root: sibling Sakura apps share one SakuraSuit
        // parent, each in its own sub-folder keyed by the AppID law
        // (`crate::APP_DIR_KEY` — the product slug with '-'→'_'), so no
        // sibling ever reads or writes this product's settings.
        let config_dir = root.join("SakuraSuit").join(crate::APP_DIR_KEY);
        let data_dir = data_root.join("SakuraSuit").join(crate::APP_DIR_KEY);
        let cache_dir = cache_root.join("SakuraSuit").join(crate::APP_DIR_KEY);
        Self {
            settings_file: config_dir.join("settings.toml"),
            log_file: data_dir.join("starter.log"),
            config_dir,
            data_dir,
            cache_dir,
        }
    }

    /// Self-cleaning wrapper scripts for terminal-backed tasks (the shared
    /// terminal-run adapter's work area).
    pub fn terminal_tasks_dir(&self) -> PathBuf {
        self.config_dir.join("terminal-tasks")
    }

    pub fn ensure(&self) -> Result<()> {
        fs::create_dir_all(&self.config_dir)
            .with_context(|| format!("creating {}", self.config_dir.display()))?;
        fs::create_dir_all(&self.data_dir)
            .with_context(|| format!("creating {}", self.data_dir.display()))?;
        fs::create_dir_all(&self.cache_dir)
            .with_context(|| format!("creating {}", self.cache_dir.display()))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&self.config_dir, fs::Permissions::from_mode(0o700))?;
            fs::set_permissions(&self.data_dir, fs::Permissions::from_mode(0o700))?;
            fs::set_permissions(&self.cache_dir, fs::Permissions::from_mode(0o700))?;
        }
        Ok(())
    }

    pub fn load_settings(&self) -> Result<Settings> {
        if self.settings_file.exists() {
            let raw = fs::read_to_string(&self.settings_file)?;
            let mut settings: Settings = toml::from_str(&raw).context("parsing settings.toml")?;
            settings.validate();
            return Ok(settings);
        }
        // First run on this machine: honour the system locale (a Persian
        // system starts in Persian with the bundled Persian font).
        Ok(Settings::default_for_system())
    }

    pub fn save_settings(&self, settings: &Settings) -> Result<()> {
        self.ensure()?;
        let mut safe = settings.clone();
        safe.validate();
        let text = toml::to_string_pretty(&safe)?;
        atomic_write(&self.settings_file, text.as_bytes(), Some(0o600))
    }
}

/// Atomically replace `path` with `data`: write to a sibling temp file,
/// fsync, then rename over the target. `mode` applies on unix (owner-only
/// for settings, executable for wrappers).
pub fn atomic_write(path: &Path, data: &[u8], mode: Option<u32>) -> Result<()> {
    let parent = path
        .parent()
        .with_context(|| format!("{} has no parent directory", path.display()))?;
    fs::create_dir_all(parent)
        .with_context(|| format!("creating {}", parent.display()))?;
    let temp = parent.join(format!(
        ".{}.tmp-{}",
        path.file_name()
            .map(|name| name.to_string_lossy().to_string())
            .unwrap_or_else(|| "file".into()),
        std::process::id()
    ));
    {
        let mut file = fs::File::create(&temp)
            .with_context(|| format!("creating {}", temp.display()))?;
        file.write_all(data)?;
        file.sync_all()?;
    }
    #[cfg(unix)]
    if let Some(mode) = mode {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&temp, fs::Permissions::from_mode(mode))?;
    }
    fs::rename(&temp, path).with_context(|| format!("moving {} into place", path.display()))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn test_paths(dir: &tempfile::TempDir) -> AppPaths {
        AppPaths {
            config_dir: dir.path().join("config"),
            data_dir: dir.path().join("data"),
            cache_dir: dir.path().join("cache"),
            settings_file: dir.path().join("config").join("settings.toml"),
            log_file: dir.path().join("data").join("starter.log"),
        }
    }

    #[test]
    fn settings_are_written_and_read() {
        let dir = tempfile::tempdir().unwrap();
        let paths = test_paths(&dir);
        let mut settings = Settings::default();
        settings.theme = "solar-fury".into();
        paths.save_settings(&settings).unwrap();
        assert!(paths.settings_file.exists());
        let reloaded = paths.load_settings().unwrap();
        assert_eq!(reloaded.theme, "solar-fury");
        // The file is owner-only.
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = fs::metadata(&paths.settings_file).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o600);
        }
    }

    #[test]
    fn a_missing_settings_file_answers_system_defaults() {
        let dir = tempfile::tempdir().unwrap();
        let paths = test_paths(&dir);
        let settings = paths.load_settings().unwrap();
        assert!(matches!(settings.language.as_str(), "en" | "fa"));
        assert!(!paths.settings_file.exists());
    }

    #[test]
    fn unknown_future_keys_survive_the_round_trip() {
        let dir = tempfile::tempdir().unwrap();
        let paths = test_paths(&dir);
        let mut settings = Settings::default();
        settings
            .extra
            .insert("future_key".into(), toml::Value::Integer(7));
        paths.save_settings(&settings).unwrap();
        let reloaded = paths.load_settings().unwrap();
        assert_eq!(
            reloaded.extra.get("future_key"),
            Some(&toml::Value::Integer(7))
        );
    }

}
