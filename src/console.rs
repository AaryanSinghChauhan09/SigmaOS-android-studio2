//! Console/output pane: captures lines emitted by the IDE and tools.

use crate::config::IDEConfig;
use anyhow::Result;
use std::collections::VecDeque;

/// Maximum retained console lines (ring buffer).
const MAX_LINES: usize = 10_000;

/// A captured console line with severity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConsoleLine {
    pub level: LogLevel,
    pub text: String,
}

/// Severity of a console line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogLevel {
    Info,
    Warn,
    Error,
}

/// Captures IDE/tool output for display.
pub struct ConsoleManager {
    lines: VecDeque<ConsoleLine>,
    error_count: u64,
}

impl ConsoleManager {
    pub fn new(_config: IDEConfig) -> Result<Self> {
        Ok(Self {
            lines: VecDeque::with_capacity(1024),
            error_count: 0,
        })
    }

    pub async fn init(&mut self) -> Result<()> {
        Ok(())
    }

    pub async fn shutdown(&mut self) -> Result<()> {
        Ok(())
    }

    /// Append a line, evicting oldest when over capacity.
    pub fn push(&mut self, level: LogLevel, text: impl Into<String>) {
        if level == LogLevel::Error {
            self.error_count += 1;
        }
        if self.lines.len() >= MAX_LINES {
            self.lines.pop_front();
        }
        self.lines.push_back(ConsoleLine {
            level,
            text: text.into(),
        });
    }

    /// Convenience: info line.
    pub fn info(&mut self, text: impl Into<String>) {
        self.push(LogLevel::Info, text);
    }

    /// Convenience: warning line.
    pub fn warn(&mut self, text: impl Into<String>) {
        self.push(LogLevel::Warn, text);
    }

    /// Convenience: error line.
    pub fn error(&mut self, text: impl Into<String>) {
        self.push(LogLevel::Error, text);
    }

    /// All captured lines.
    pub fn lines(&self) -> &VecDeque<ConsoleLine> {
        &self.lines
    }

    /// Lines matching a substring, in order.
    pub fn filter(&self, needle: &str) -> Vec<&ConsoleLine> {
        self.lines
            .iter()
            .filter(|l| l.text.contains(needle))
            .collect()
    }

    pub fn len(&self) -> usize {
        self.lines.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn error_count(&self) -> u64 {
        self.error_count
    }

    pub fn clear(&mut self) {
        self.lines.clear();
        self.error_count = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn con() -> ConsoleManager {
        ConsoleManager::new(IDEConfig::default()).unwrap()
    }

    #[test]
    fn test_push_and_filter_aaa() {
        // Arrange
        let mut c = con();
        // Act
        c.info("build started");
        c.warn("deprecated api");
        c.error("compile failed");
        // Assert
        assert_eq!(c.len(), 3);
        assert_eq!(c.error_count(), 1);
        assert_eq!(c.filter("failed").len(), 1);
        assert_eq!(c.filter("started")[0].level, LogLevel::Info);
    }

    #[test]
    fn test_ring_buffer_eviction_aaa() {
        // Arrange
        let mut c = con();
        // Act: push MAX_LINES + 5
        for i in 0..(MAX_LINES + 5) {
            c.info(format!("line {i}"));
        }
        // Assert: oldest evicted, count capped
        assert_eq!(c.len(), MAX_LINES);
        assert!(c.filter("line 0\n").is_empty());
        assert!(c.filter(&format!("line {}", MAX_LINES + 4)).len() == 1);
    }

    #[test]
    fn test_clear_resets_aaa() {
        // Arrange
        let mut c = con();
        c.error("boom");
        // Act
        c.clear();
        // Assert
        assert_eq!(c.len(), 0);
        assert_eq!(c.error_count(), 0);
    }
}
