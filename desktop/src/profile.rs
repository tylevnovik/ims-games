//! Small per-user settings, always separate from the source data.
use anyhow::Result;
use gpui_liquid_glass::{Mode, Motion, Settings, Surface};
use serde::{Deserialize, Serialize};
use std::{collections::HashSet, env, fs, path::PathBuf};

#[derive(Default, Debug, Copy, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum Lang {
    #[default]
    Zh,
    En,
}

impl Lang {
    pub const fn t(self, zh: &'static str, en: &'static str) -> &'static str {
        match self {
            Self::Zh => zh,
            Self::En => en,
        }
    }
    pub fn switch(&mut self) {
        *self = match self {
            Self::Zh => Self::En,
            Self::En => Self::Zh,
        };
    }
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Profile {
    pub lang: Lang,
    pub mode: Mode,
    pub surface: Surface,
    pub motion: Motion,
    pub saved: HashSet<String>,
    pub compare: Vec<String>,
    pub collapsed: bool,
}

impl Profile {
    pub fn settings(&self) -> Settings {
        Settings {
            mode: self.mode,
            surface: self.surface,
            motion: self.motion,
        }
    }

    pub fn path() -> Option<PathBuf> {
        env::var_os("LOCALAPPDATA")
            .map(|root| PathBuf::from(root).join("IMS Games").join("profile.json"))
    }

    pub fn read(path: &std::path::Path) -> Result<Self> {
        if !path.try_exists()? {
            return Ok(Self::default());
        }
        let mut profile: Self = serde_json::from_slice(&fs::read(path)?)?;
        let mut seen = HashSet::new();
        profile.compare.retain(|id| seen.insert(id.clone()));
        profile.compare.truncate(3);
        Ok(profile)
    }

    pub fn save(&self, path: &std::path::Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
        fs::write(&tmp, serde_json::to_vec_pretty(self)?)?;
        fs::rename(tmp, path)?;
        Ok(())
    }

    pub fn toggle_saved(&mut self, id: &str) -> bool {
        if self.saved.remove(id) {
            false
        } else {
            self.saved.insert(id.to_owned());
            true
        }
    }

    /// None signals a full comparison. Never silently evict a selection.
    pub fn toggle_compare(&mut self, id: &str) -> Option<bool> {
        if let Some(i) = self.compare.iter().position(|x| x == id) {
            self.compare.remove(i);
            Some(false)
        } else if self.compare.len() < 3 {
            self.compare.push(id.to_owned());
            Some(true)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn compare_rejects_overflow_and_round_trips() {
        let mut p = Profile::default();
        for id in ["x", "y", "z"] {
            assert_eq!(p.toggle_compare(id), Some(true));
        }
        assert_eq!(p.toggle_compare("new"), None);
        p.toggle_saved("y");
        p.lang.switch();
        let path = std::env::temp_dir().join(format!(
            "ims-native-{}-{}.json",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        p.save(&path).unwrap();
        p.save(&path).unwrap();
        let mut p = Profile::read(&path).unwrap();
        std::fs::remove_file(path).unwrap();
        assert_eq!(p.lang, Lang::En);
        assert_eq!(p.compare, ["x", "y", "z"]);
        assert_eq!(p.toggle_compare("y"), Some(false));
        assert!(p.saved.contains("y"));
    }
}
