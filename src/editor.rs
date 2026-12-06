//! Editor management: open buffers, syntax-aware line ops, dirty tracking.

use crate::config::IDEConfig;
use anyhow::Result;
use std::collections::HashMap;
use std::path::PathBuf;

/// A single open editor buffer.
#[derive(Debug, Clone)]
pub struct Buffer {
    pub path: PathBuf,
    pub content: String,
    pub dirty: bool,
}

impl Buffer {
    fn load(path: PathBuf) -> Result<Self> {
        let content = if path.exists() {
            std::fs::read_to_string(&path)?
        } else {
            String::new()
        };
        Ok(Self {
            path,
            content,
            dirty: false,
        })
    }
}

/// Manages open editor buffers.
pub struct EditorManager {
    buffers: HashMap<PathBuf, Buffer>,
    active: Option<PathBuf>,
}

impl EditorManager {
    pub fn new(_config: IDEConfig) -> Result<Self> {
        Ok(Self {
            buffers: HashMap::new(),
            active: None,
        })
    }

    pub async fn init(&mut self) -> Result<()> {
        Ok(())
    }

    pub async fn shutdown(&mut self) -> Result<()> {
        // Save dirty buffers before shutdown.
        for buf in self.buffers.values() {
            if buf.dirty {
                if let Some(parent) = buf.path.parent() {
                    std::fs::create_dir_all(parent)?;
                }
                std::fs::write(&buf.path, &buf.content)?;
            }
        }
        Ok(())
    }

    /// Open a file (or create an empty buffer for a new path).
    pub fn open(&mut self, path: impl Into<PathBuf>) -> Result<()> {
        let path = path.into();
        self.buffers.entry(path.clone()).or_insert_with(|| Buffer {
            path: path.clone(),
            content: String::new(),
            dirty: false,
        });
        // Load from disk if buffer is empty and file exists.
        if let Some(buf) = self.buffers.get_mut(&path) {
            if !buf.dirty && buf.content.is_empty() && path.exists() {
                buf.content = std::fs::read_to_string(&path)?;
            }
        }
        self.active = Some(path);
        Ok(())
    }

    /// Set content of the active buffer and mark dirty.
    pub fn set_content(&mut self, content: &str) -> Result<()> {
        let path = self.active_path()?.to_path_buf();
        let buf = self.buffers.get_mut(&path).unwrap();
        buf.content = content.to_string();
        buf.dirty = true;
        Ok(())
    }

    /// Save the active buffer to disk.
    pub fn save(&mut self) -> Result<()> {
        let path = self.active_path()?.to_path_buf();
        let buf = self.buffers.get_mut(&path).unwrap();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&path, &buf.content)?;
        buf.dirty = false;
        Ok(())
    }

    /// Close a buffer, discarding unsaved changes.
    pub fn close(&mut self, path: &PathBuf) -> Result<()> {
        if !self.buffers.contains_key(path) {
            anyhow::bail!("no such buffer: {}", path.display());
        }
        self.buffers.remove(path);
        if self.active.as_ref() == Some(path) {
            self.active = self.buffers.keys().next().cloned();
        }
        Ok(())
    }

    pub fn active_path(&self) -> Result<&PathBuf> {
        self.active
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("no active buffer"))
    }

    pub fn content(&self) -> Result<&str> {
        let path = self.active_path()?;
        Ok(&self.buffers.get(path).unwrap().content)
    }

    pub fn is_dirty(&self) -> bool {
        self.active
            .as_ref()
            .and_then(|p| self.buffers.get(p))
            .map(|b| b.dirty)
            .unwrap_or(false)
    }

    /// Count of open buffers.
    pub fn len(&self) -> usize {
        self.buffers.len()
    }

    pub fn is_empty(&self) -> bool {
        self.buffers.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn editor() -> EditorManager {
        EditorManager::new(IDEConfig::default()).unwrap()
    }

    fn tmpfile(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("sigmaos-ed-{}-{}", name, std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d.join("f.txt")
    }

    #[tokio::test]
    async fn test_open_edit_save_cycle_aaa() {
        // Arrange
        let mut e = editor();
        let f = tmpfile("cycle");
        std::fs::write(&f, "hello\n").unwrap();
        // Act
        e.open(&f).unwrap();
        assert_eq!(e.content().unwrap(), "hello\n");
        e.set_content("world\n").unwrap();
        assert!(e.is_dirty());
        e.save().unwrap();
        // Assert
        assert!(!e.is_dirty());
        assert_eq!(std::fs::read_to_string(&f).unwrap(), "world\n");
    }

    #[tokio::test]
    async fn test_new_buffer_and_close_aaa() {
        // Arrange
        let mut e = editor();
        let f = tmpfile("new");
        // Act
        e.open(&f).unwrap();
        e.set_content("fresh").unwrap();
        // Assert
        assert_eq!(e.len(), 1);
        e.close(&f).unwrap();
        assert!(e.is_empty());
        assert!(e.save().is_err()); // nothing active
    }

    #[tokio::test]
    async fn test_shutdown_saves_dirty_aaa() {
        // Arrange
        let mut e = editor();
        let f = tmpfile("shutdown");
        e.open(&f).unwrap();
        e.set_content("persisted").unwrap();
        // Act
        e.shutdown().await.unwrap();
        // Assert
        assert_eq!(std::fs::read_to_string(&f).unwrap(), "persisted");
    }
}
