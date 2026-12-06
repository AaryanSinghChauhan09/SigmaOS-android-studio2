//! Project model: project metadata, source roots, build targets.

use crate::config::IDEConfig;
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// A project open in the IDE.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    pub name: String,
    pub root: PathBuf,
    pub targets: Vec<BuildTarget>,
}

/// A build target within a project.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct BuildTarget {
    pub name: String,
    pub kind: TargetKind,
}

/// Kind of build target.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum TargetKind {
    Binary,
    Library,
    Test,
}

/// Registry of open projects.
pub struct ProjectManager {
    projects: Vec<Project>,
    active: Option<usize>,
}

impl ProjectManager {
    pub fn new(_config: IDEConfig) -> Result<Self> {
        Ok(Self {
            projects: Vec::new(),
            active: None,
        })
    }

    pub async fn init(&mut self) -> Result<()> {
        Ok(())
    }

    pub async fn shutdown(&mut self) -> Result<()> {
        Ok(())
    }

    /// Open a project rooted at `root`.
    pub fn open(&mut self, name: impl Into<String>, root: impl Into<PathBuf>) -> Result<()> {
        let root = root.into();
        if self.projects.iter().any(|p| p.root == root) {
            anyhow::bail!("project already open: {}", root.display());
        }
        self.projects.push(Project {
            name: name.into(),
            root,
            targets: Vec::new(),
        });
        self.active = Some(self.projects.len() - 1);
        Ok(())
    }

    /// Close project at index.
    pub fn close(&mut self, index: usize) -> Result<()> {
        if index >= self.projects.len() {
            anyhow::bail!("no project at index {index}");
        }
        self.projects.remove(index);
        self.active = if self.projects.is_empty() {
            None
        } else {
            Some(0)
        };
        Ok(())
    }

    /// Add a build target to the active project.
    pub fn add_target(&mut self, target: BuildTarget) -> Result<()> {
        let p = self.active_project_mut()?;
        if p.targets.iter().any(|t| t.name == target.name) {
            anyhow::bail!("target already exists: {}", target.name);
        }
        p.targets.push(target);
        Ok(())
    }

    pub fn active(&self) -> Option<&Project> {
        self.active.and_then(|i| self.projects.get(i))
    }

    pub fn all(&self) -> &[Project] {
        &self.projects
    }

    pub fn len(&self) -> usize {
        self.projects.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    fn active_project_mut(&mut self) -> Result<&mut Project> {
        let i = self
            .active
            .ok_or_else(|| anyhow::anyhow!("no active project"))?;
        self.projects
            .get_mut(i)
            .ok_or_else(|| anyhow::anyhow!("no active project"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pm() -> ProjectManager {
        ProjectManager::new(IDEConfig::default()).unwrap()
    }

    #[tokio::test]
    async fn test_open_and_targets_aaa() {
        // Arrange
        let mut pm = pm();
        // Act
        pm.open("demo", "/tmp/demo").unwrap();
        pm.add_target(BuildTarget {
            name: "app".into(),
            kind: TargetKind::Binary,
        })
        .unwrap();
        // Assert
        let p = pm.active().unwrap();
        assert_eq!(p.name, "demo");
        assert_eq!(p.targets.len(), 1);
    }

    #[tokio::test]
    async fn test_duplicate_project_and_target_rejected_aaa() {
        // Arrange
        let mut pm = pm();
        pm.open("demo", "/tmp/demo").unwrap();
        pm.add_target(BuildTarget {
            name: "app".into(),
            kind: TargetKind::Binary,
        })
        .unwrap();
        // Act & Assert
        assert!(pm.open("again", "/tmp/demo").is_err());
        assert!(pm
            .add_target(BuildTarget {
                name: "app".into(),
                kind: TargetKind::Test
            })
            .is_err());
    }

    #[tokio::test]
    async fn test_close_project_aaa() {
        // Arrange
        let mut pm = pm();
        pm.open("a", "/tmp/a").unwrap();
        pm.open("b", "/tmp/b").unwrap();
        // Act
        pm.close(0).unwrap();
        // Assert
        assert_eq!(pm.len(), 1);
        assert_eq!(pm.all()[0].name, "b");
        assert!(pm.close(5).is_err());
    }
}
