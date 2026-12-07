//! Plugin registry: discover, enable, and disable IDE plugins.

use crate::config::IDEConfig;
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Metadata for a discovered plugin.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PluginInfo {
    pub id: String,
    pub name: String,
    pub version: String,
    pub enabled: bool,
}

/// Scans a plugin directory for `*.plugin.json` manifests.
pub struct PluginManager {
    plugins_dir: PathBuf,
    plugins: Vec<PluginInfo>,
}

impl PluginManager {
    pub fn new(config: IDEConfig) -> Result<Self> {
        Ok(Self {
            plugins_dir: PathBuf::from(&config.data_dir).join("plugins"),
            plugins: Vec::new(),
        })
    }

    pub async fn init(&mut self) -> Result<()> {
        self.rescan()?;
        Ok(())
    }

    pub async fn shutdown(&mut self) -> Result<()> {
        Ok(())
    }

    /// (Re)scan the plugins directory for manifests.
    pub fn rescan(&mut self) -> Result<()> {
        self.plugins.clear();
        if !self.plugins_dir.exists() {
            return Ok(());
        }
        for entry in std::fs::read_dir(&self.plugins_dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.extension().map(|e| e == "json").unwrap_or(false) {
                if let Ok(content) = std::fs::read_to_string(&path) {
                    if let Ok(info) = serde_json::from_str::<PluginInfo>(&content) {
                        self.plugins.push(info);
                    }
                }
            }
        }
        Ok(())
    }

    /// Enable a plugin by id.
    pub fn enable(&mut self, id: &str) -> Result<()> {
        self.set_enabled(id, true)
    }

    /// Disable a plugin by id.
    pub fn disable(&mut self, id: &str) -> Result<()> {
        self.set_enabled(id, false)
    }

    fn set_enabled(&mut self, id: &str, enabled: bool) -> Result<()> {
        let p = self
            .plugins
            .iter_mut()
            .find(|p| p.id == id)
            .ok_or_else(|| anyhow::anyhow!("unknown plugin: {id}"))?;
        p.enabled = enabled;
        Ok(())
    }

    pub fn get(&self, id: &str) -> Option<&PluginInfo> {
        self.plugins.iter().find(|p| p.id == id)
    }

    /// Enabled plugins only.
    pub fn enabled(&self) -> Vec<&PluginInfo> {
        self.plugins.iter().filter(|p| p.enabled).collect()
    }

    pub fn all(&self) -> &[PluginInfo] {
        &self.plugins
    }

    pub fn len(&self) -> usize {
        self.plugins.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn mgr_with(dir: PathBuf) -> PluginManager {
        let m = PluginManager::new(IDEConfig {
            config_dir: "/tmp".into(),
            data_dir: dir.display().to_string(),
            cache_dir: "/tmp".into(),
            log_dir: "/tmp".into(),
        })
        .unwrap();
        m
    }

    fn write_plugin(dir: &Path, id: &str) {
        std::fs::create_dir_all(dir.join("plugins")).unwrap();
        let p = PluginInfo {
            id: id.into(),
            name: id.into(),
            version: "1.0.0".into(),
            enabled: true,
        };
        std::fs::write(
            dir.join("plugins").join(format!("{id}.plugin.json")),
            serde_json::to_string(&p).unwrap(),
        )
        .unwrap();
    }

    #[tokio::test]
    async fn test_rescan_and_toggle_aaa() {
        // Arrange
        let dir = std::env::temp_dir().join(format!("sigmaos-plug-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        write_plugin(&dir, "rust-analyzer");
        let mut m = mgr_with(dir.clone());
        // Act
        m.init().await.unwrap();
        // Assert
        assert_eq!(m.len(), 1);
        m.disable("rust-analyzer").unwrap();
        assert!(m.enabled().is_empty());
        assert!(m.disable("ghost").is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
