//! SigmaOS Android Studio IDE Compatibility Layer
//!
//! Android Studio IDE compatibility for SigmaOS
//! Provides integrated development environment

#![forbid(unsafe_code)]

pub mod config;
pub mod console;
pub mod debugger;
pub mod editor;
pub mod plugin;
pub mod project;

pub use config::*;
pub use console::*;
pub use debugger::*;
pub use editor::*;
pub use plugin::*;
pub use project::*;

/// IDE compatibility layer
pub struct IDE {
    pub config: IDEConfig,
    pub editor: EditorManager,
    pub debugger: DebuggerManager,
    pub console: ConsoleManager,
}

impl IDE {
    /// Create new IDE instance
    pub fn new() -> anyhow::Result<Self> {
        let config = IDEConfig::load_default()?;
        let editor = EditorManager::new(config.clone())?;
        let debugger = DebuggerManager::new(config.clone())?;
        let console = ConsoleManager::new(config.clone())?;
        Ok(Self {
            config,
            editor,
            debugger,
            console,
        })
    }

    /// Initialize IDE
    pub async fn init(&mut self) -> anyhow::Result<()> {
        self.editor.init().await?;
        self.debugger.init().await?;
        self.console.init().await?;
        Ok(())
    }

    /// Shutdown IDE
    pub async fn shutdown(&mut self) -> anyhow::Result<()> {
        self.editor.shutdown().await?;
        self.debugger.shutdown().await?;
        self.console.shutdown().await?;
        Ok(())
    }
}
