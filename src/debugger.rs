//! Debug session management: breakpoints and program state.

use crate::config::IDEConfig;
use anyhow::Result;
use std::collections::BTreeSet;
use std::path::PathBuf;

/// Execution state of the debugged program.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DebugState {
    Inactive,
    Running,
    Paused,
    Terminated,
}

/// A debug session for one target.
pub struct DebugSession {
    pub target: PathBuf,
    pub state: DebugState,
    breakpoints: BTreeSet<u64>, // (file_hash << 32) | line — simplified key
}

/// Manages debug sessions (one active at a time).
pub struct DebuggerManager {
    session: Option<DebugSession>,
}

impl DebuggerManager {
    pub fn new(_config: IDEConfig) -> Result<Self> {
        Ok(Self { session: None })
    }

    pub async fn init(&mut self) -> Result<()> {
        Ok(())
    }

    pub async fn shutdown(&mut self) -> Result<()> {
        self.stop()?;
        Ok(())
    }

    /// Start debugging `target`.
    pub fn start(&mut self, target: impl Into<PathBuf>) -> Result<()> {
        if self.session.as_ref().map(|s| s.state) == Some(DebugState::Running) {
            anyhow::bail!("debug session already running");
        }
        self.session = Some(DebugSession {
            target: target.into(),
            state: DebugState::Running,
            breakpoints: BTreeSet::new(),
        });
        Ok(())
    }

    /// Pause the running session.
    pub fn pause(&mut self) -> Result<()> {
        let s = self.session_mut()?;
        if s.state != DebugState::Running {
            anyhow::bail!("session not running");
        }
        s.state = DebugState::Paused;
        Ok(())
    }

    /// Resume a paused session.
    pub fn resume(&mut self) -> Result<()> {
        let s = self.session_mut()?;
        if s.state != DebugState::Paused {
            anyhow::bail!("session not paused");
        }
        s.state = DebugState::Running;
        Ok(())
    }

    /// Stop and clear the session.
    pub fn stop(&mut self) -> Result<()> {
        self.session = None;
        Ok(())
    }

    /// Toggle a breakpoint on a line of the target file.
    /// `line` is 1-based.
    pub fn toggle_breakpoint(&mut self, path: &std::path::Path, line: u32) -> Result<bool> {
        let s = self.session_mut()?;
        let key = breakpoint_key(path, line);
        Ok(if s.breakpoints.remove(&key) {
            false
        } else {
            s.breakpoints.insert(key);
            true
        })
    }

    /// Number of breakpoints in the active session.
    pub fn breakpoint_count(&self) -> usize {
        self.session
            .as_ref()
            .map(|s| s.breakpoints.len())
            .unwrap_or(0)
    }

    pub fn state(&self) -> Option<DebugState> {
        self.session.as_ref().map(|s| s.state)
    }

    fn session_mut(&mut self) -> Result<&mut DebugSession> {
        self.session
            .as_mut()
            .ok_or_else(|| anyhow::anyhow!("no active debug session"))
    }
}

fn breakpoint_key(path: &std::path::Path, line: u32) -> u64 {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    let mut h = DefaultHasher::new();
    path.hash(&mut h);
    let file = (h.finish() as u32) as u64;
    (file << 32) | line as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dbg() -> DebuggerManager {
        DebuggerManager::new(IDEConfig::default()).unwrap()
    }

    #[tokio::test]
    async fn test_session_lifecycle_aaa() {
        // Arrange
        let mut d = dbg();
        // Act & Assert
        assert!(d.pause().is_err()); // no session
        d.start("/tmp/app").unwrap();
        assert_eq!(d.state(), Some(DebugState::Running));
        d.pause().unwrap();
        assert_eq!(d.state(), Some(DebugState::Paused));
        d.resume().unwrap();
        assert_eq!(d.state(), Some(DebugState::Running));
        d.stop().unwrap();
        assert_eq!(d.state(), None);
    }

    #[tokio::test]
    async fn test_double_start_rejected_aaa() {
        // Arrange
        let mut d = dbg();
        d.start("/tmp/a").unwrap();
        // Act & Assert
        assert!(d.start("/tmp/b").is_err());
    }

    #[tokio::test]
    async fn test_breakpoints_toggle_aaa() {
        // Arrange
        let mut d = dbg();
        d.start("/tmp/app").unwrap();
        let p = std::path::Path::new("/tmp/app/main.rs");
        // Act & Assert
        assert!(d.toggle_breakpoint(p, 10).unwrap()); // set
        assert!(!d.toggle_breakpoint(p, 10).unwrap()); // cleared
        d.toggle_breakpoint(p, 10).unwrap();
        d.toggle_breakpoint(p, 20).unwrap();
        assert_eq!(d.breakpoint_count(), 2);
    }
}
