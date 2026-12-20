use crate::core::{Journal, Original, Pin, Recovery, Result, Settings};
use serde::{Serialize, de::DeserializeOwned};
use std::{
    fs::{self, File},
    io::{self, Write},
    path::{Path, PathBuf},
    time::Duration,
};

pub struct Store(pub PathBuf);

fn error(e: impl std::fmt::Display) -> String {
    format!("Cannot save or load window settings: {e}")
}

fn read<T: DeserializeOwned>(path: &Path) -> Result<Option<T>> {
    match fs::read(path) {
        Ok(bytes) => serde_json::from_slice(&bytes).map(Some).map_err(error),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(error(e)),
    }
}

fn write(path: &Path, value: impl Serialize) -> Result<()> {
    let tmp = path.with_extension("tmp");
    let mut file = File::create(&tmp).map_err(error)?;
    file.write_all(&serde_json::to_vec_pretty(&value).map_err(error)?)
        .map_err(error)?;
    file.sync_all().map_err(error)?;
    drop(file);
    for attempt in 1.. {
        match fs::rename(&tmp, path) {
            Ok(()) => return Ok(()),
            Err(e) if attempt <= 5 && matches!(e.raw_os_error(), Some(5 | 32 | 33)) => {
                std::thread::sleep(Duration::from_millis(25 * attempt));
            }
            Err(e) => return Err(error(e)),
        }
    }
    unreachable!()
}

impl Store {
    pub fn load(&self) -> Result<Vec<Recovery>> {
        Ok(read(&self.0.join("restore.json"))?.unwrap_or_default())
    }
    pub fn settings(&self) -> Result<Settings> {
        let path = self.0.join("settings.json");
        let settings: Settings = match read(&path)? {
            Some(existing) => existing,
            None => {
                let defaults = Settings::default();
                write(&path, &defaults)?;
                defaults
            }
        };
        settings.validate()?;
        Ok(settings)
    }
    pub fn save_settings(&self, settings: &Settings) -> Result<()> {
        settings.validate()?;
        write(&self.0.join("settings.json"), settings)
    }
}
impl Journal for Store {
    fn save(&self, entries: &[&Original]) -> Result<()> {
        write(&self.0.join("restore.json"), entries)
    }
    fn save_pins(&self, pins: &[Pin]) -> Result<()> {
        if pins.iter().all(|pin| pin.placement.is_none()) {
            return self.save(&pins.iter().map(|p| &p.saved).collect::<Vec<_>>());
        }
        let entries: Vec<_> = pins
            .iter()
            .map(|p| Recovery {
                saved: p.saved.clone(),
                placement: p.placement,
            })
            .collect();
        write(&self.0.join("restore.json"), entries)
    }
    fn save_settings(&self, settings: &Settings) -> Result<()> {
        Store::save_settings(self, settings)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(label: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "pingleam-store-{label}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn settings_and_journal_roundtrip_atomically() {
        let dir = temp_dir("roundtrip");
        let store = Store(dir.clone());

        let defaults = store.settings().unwrap();
        assert_eq!(defaults.default_opacity, 80);
        assert!(dir.join("settings.json").exists());
        assert!(!dir.join("settings.tmp").exists());

        let loaded = store.settings().unwrap();
        assert_eq!(loaded.hotkeys.unpin_all, defaults.hotkeys.unpin_all);

        let entry = Original {
            hwnd: 42,
            pid: 1234,
            exe: "C:\\Windows\\System32\\notepad.exe".into(),
            class_name: "Notepad".into(),
            original_ex_style: 0x0000_0110,
            was_topmost: false,
            original_alpha: Some(200),
            color_key: 0,
            layer_flags: 2,
        };
        store.save(&[&entry]).unwrap();
        assert!(!dir.join("restore.tmp").exists());
        assert_eq!(store.load().unwrap(), vec![Recovery::from(entry)]);

        store.save(&[]).unwrap();
        assert!(store.load().unwrap().is_empty());

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn live_app_consent_defaults_empty_and_roundtrips_without_losing_rules() {
        let dir = temp_dir("live-consent");
        let store = Store(dir.clone());
        let mut legacy = serde_json::to_value(Settings::default()).unwrap();
        legacy.as_object_mut().unwrap().remove("liveApps");
        fs::write(
            dir.join("settings.json"),
            serde_json::to_vec(&legacy).unwrap(),
        )
        .unwrap();
        let mut settings = store.settings().unwrap();
        assert!(settings.live_apps.is_empty());
        assert!(!settings.allows_live_restart(r"C:\Apps\ChatGPT.exe"));
        settings.live_apps.push(r"C:\Apps\ChatGPT.exe".into());
        settings.upsert_rule(crate::core::RememberRule {
            exe: r"C:\Apps\ChatGPT.exe".into(),
            opacity: 73,
            click_through: true,
            off_record: true,
            chromium: true,
            aumid: None,
        });
        settings.hotkeys.pin = "Ctrl+Alt+P".into();
        store.save_settings(&settings).unwrap();
        let loaded = store.settings().unwrap();
        assert_eq!(loaded.live_apps, settings.live_apps);
        assert!(loaded.allows_live_restart(" c:/apps/CHATGPT.exe "));
        assert!(!loaded.allows_live_restart(r"C:\Other\ChatGPT.exe"));
        assert!(!loaded.allows_live_restart("ChatGPT.exe"));
        assert!(!loaded.allows_live_restart(""));
        assert_eq!(loaded.hotkeys.pin, settings.hotkeys.pin);
        assert_eq!(loaded.remembered, settings.remembered);
        assert!(!dir.join("settings.tmp").exists());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn settings_loads_legacy_file_without_remembered_and_persists_rules() {
        use crate::core::RememberRule;

        let dir = temp_dir("remember-rules");
        let store = Store(dir.clone());

        // Write an old settings.json with no "remembered" field.
        let mut legacy = serde_json::to_value(Settings::default()).unwrap();
        legacy.as_object_mut().unwrap().remove("remembered");
        fs::write(
            dir.join("settings.json"),
            serde_json::to_vec_pretty(&legacy).unwrap(),
        )
        .unwrap();

        let mut loaded = store.settings().unwrap();
        assert!(loaded.remembered.is_empty());

        let rule = RememberRule {
            exe: r"C:\Windows\System32\notepad.exe".into(),
            opacity: 65,
            click_through: true,
            off_record: false,
            chromium: false,
            aumid: None,
        };
        assert!(loaded.upsert_rule(rule.clone()));
        store.save_settings(&loaded).unwrap();
        assert!(!dir.join("settings.tmp").exists());

        let reloaded = store.settings().unwrap();
        assert_eq!(reloaded.remembered, vec![rule]);

        fs::remove_dir_all(&dir).unwrap();
    }
}
