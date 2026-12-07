use crate::engine::PummelError;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use uuid::Uuid;

const IGNORED_DIRS: &[&str] = &[
    ".git",
    "target",
    "node_modules",
    ".venv",
    "venv",
    "dist",
    "build",
    "__pycache__",
];

const SCENARIO_EXTENSIONS: &[&str] = &["yaml", "yml", "toml", "json"];

/// Registered project workspace entry tracked by Pummel.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProjectEntry {
    pub id: String,
    pub name: String,
    pub root_path: String,
    pub created_at: String,
    pub last_opened_at: String,
}

/// Execution lifecycle status for a workspace session.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum SessionRunStatus {
    #[default]
    Idle,
    Running,
    Completed,
    Aborted,
    Failed,
}

/// Saved workspace session associating projects with an active scenario buffer.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WorkspaceSession {
    pub id: String,
    pub name: String,
    /// One or more registered project IDs attached to this session (supports multi-project sessions).
    pub project_ids: Vec<String>,
    pub active_scenario_path: Option<String>,
    pub active_yaml: String,
    pub run_status: SessionRunStatus,
    pub last_error: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

/// Scenario file discovered while scanning a registered project directory.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DiscoveredScenario {
    pub project_id: String,
    pub project_name: String,
    pub relative_path: String,
    pub absolute_path: String,
    pub format: String,
}

impl ProjectEntry {
    /// Creates a new `ProjectEntry` after verifying `root_path` exists and is a directory.
    ///
    /// # Errors
    ///
    /// Returns `PummelError::Validation` or `PummelError::Io` if the directory is invalid.
    pub fn from_directory<P: AsRef<Path>>(
        path: P,
        custom_name: Option<String>,
    ) -> Result<Self, PummelError> {
        let path_ref = path.as_ref();
        let canonical = path_ref.canonicalize().map_err(|e| PummelError::Io {
            source: e,
            context: format!(
                "Failed to resolve project directory '{}'",
                path_ref.display()
            ),
        })?;
        if !canonical.is_dir() {
            return Err(PummelError::Validation {
                field: "project.root_path".to_string(),
                reason: format!("Path '{}' is not a directory", canonical.display()),
            });
        }
        let name = custom_name
            .map(|n| n.trim().to_string())
            .filter(|n| !n.is_empty())
            .unwrap_or_else(|| {
                canonical
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("project")
                    .to_string()
            });
        let now = Utc::now().to_rfc3339();
        Ok(Self {
            id: format!("proj-{}", &Uuid::new_v4().to_string()[..8]),
            name,
            root_path: canonical.display().to_string(),
            created_at: now.clone(),
            last_opened_at: now,
        })
    }
}

impl WorkspaceSession {
    /// Creates a new workspace session attached to `project_ids`.
    #[must_use]
    pub fn new(name: String, project_ids: Vec<String>, initial_yaml: String) -> Self {
        let now = Utc::now().to_rfc3339();
        let mut unique_ids = Vec::new();
        let mut seen = HashSet::new();
        for pid in project_ids {
            if seen.insert(pid.clone()) {
                unique_ids.push(pid);
            }
        }
        Self {
            id: format!("sess-{}", &Uuid::new_v4().to_string()[..8]),
            name,
            project_ids: unique_ids,
            active_scenario_path: None,
            active_yaml: initial_yaml,
            run_status: SessionRunStatus::Idle,
            last_error: None,
            created_at: now.clone(),
            updated_at: now,
        }
    }

    /// Attaches an additional project root to this session (multi-project workspace).
    pub fn attach_project(&mut self, project_id: String) -> bool {
        if self.project_ids.contains(&project_id) {
            return false;
        }
        self.project_ids.push(project_id);
        self.updated_at = Utc::now().to_rfc3339();
        true
    }

    /// Detaches a project root from this session.
    pub fn detach_project(&mut self, project_id: &str) -> bool {
        let before = self.project_ids.len();
        self.project_ids.retain(|id| id != project_id);
        if self.project_ids.len() < before {
            self.updated_at = Utc::now().to_rfc3339();
            true
        } else {
            false
        }
    }

    /// Resolves canonical `PathBuf` roots for all projects attached to this session.
    #[must_use]
    pub fn resolved_roots(&self, all_projects: &[ProjectEntry]) -> Vec<PathBuf> {
        self.project_ids
            .iter()
            .filter_map(|pid| all_projects.iter().find(|p| p.id == *pid))
            .map(|p| PathBuf::from(&p.root_path))
            .collect()
    }
}

/// Auto-discovers `.yaml`, `.yml`, `.toml`, and `.json` scenario files within a project directory.
#[must_use]
pub fn discover_project_scenarios(
    project: &ProjectEntry,
    max_depth: usize,
    max_results: usize,
) -> Vec<DiscoveredScenario> {
    let root = PathBuf::from(&project.root_path);
    if !root.is_dir() {
        return Vec::new();
    }
    let mut results = Vec::new();
    walk_dir_bounded(
        project,
        &root,
        &root,
        0,
        max_depth,
        max_results,
        &mut results,
    );
    results.sort_by(|a, b| a.relative_path.cmp(&b.relative_path));
    results
}

fn walk_dir_bounded(
    project: &ProjectEntry,
    root: &Path,
    current: &Path,
    depth: usize,
    max_depth: usize,
    max_results: usize,
    out: &mut Vec<DiscoveredScenario>,
) {
    if depth > max_depth || out.len() >= max_results {
        return;
    }
    let Ok(entries) = std::fs::read_dir(current) else {
        return;
    };
    for entry in entries.flatten() {
        if out.len() >= max_results {
            break;
        }
        let path = entry.path();
        let file_name = entry.file_name();
        let name_str = file_name.to_string_lossy();
        if path.is_dir() {
            if IGNORED_DIRS.contains(&name_str.as_ref()) || name_str.starts_with('.') {
                continue;
            }
            walk_dir_bounded(project, root, &path, depth + 1, max_depth, max_results, out);
        } else if path.is_file()
            && let Some(ext) = path.extension().and_then(|e| e.to_str())
        {
            let ext_lower = ext.to_ascii_lowercase();
            if SCENARIO_EXTENSIONS.contains(&ext_lower.as_str()) {
                // Skip well-known non-scenario manifests
                if matches!(
                    name_str.as_ref(),
                    "Cargo.toml"
                        | "package.json"
                        | "package-lock.json"
                        | "tsconfig.json"
                        | "prek.toml"
                        | "pc.toml"
                        | "Taskfile.yml"
                ) {
                    continue;
                }
                let rel = path
                    .strip_prefix(root)
                    .unwrap_or(&path)
                    .display()
                    .to_string();
                out.push(DiscoveredScenario {
                    project_id: project.id.clone(),
                    project_name: project.name.clone(),
                    relative_path: rel,
                    absolute_path: path.display().to_string(),
                    format: ext_lower,
                });
            }
        }
    }
}

/// Discovers scenarios across all projects attached to a multi-project session.
#[must_use]
pub fn discover_session_scenarios(
    session: &WorkspaceSession,
    all_projects: &[ProjectEntry],
) -> Vec<DiscoveredScenario> {
    let mut out = Vec::new();
    for pid in &session.project_ids {
        if let Some(proj) = all_projects.iter().find(|p| p.id == *pid) {
            out.extend(discover_project_scenarios(proj, 3, 50));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_project_and_multiproject_session_discovery() {
        let dir_a = tempdir().unwrap();
        let dir_b = tempdir().unwrap();

        std::fs::write(dir_a.path().join("smoke.yaml"), "execution: []\n").unwrap();
        std::fs::write(dir_a.path().join("Cargo.toml"), "[package]\n").unwrap();
        std::fs::create_dir_all(dir_b.path().join("scenarios")).unwrap();
        std::fs::write(
            dir_b.path().join("scenarios").join("checkout.toml"),
            "[execution]\n",
        )
        .unwrap();

        let proj_a = ProjectEntry::from_directory(dir_a.path(), Some("Service A".into())).unwrap();
        let proj_b = ProjectEntry::from_directory(dir_b.path(), Some("Service B".into())).unwrap();
        let projects = vec![proj_a.clone(), proj_b.clone()];

        let mut session = WorkspaceSession::new(
            "Cross-Service Load".into(),
            vec![proj_a.id.clone()],
            String::new(),
        );
        assert!(session.attach_project(proj_b.id.clone()));
        assert!(!session.attach_project(proj_b.id.clone())); // deduplicated
        assert_eq!(session.resolved_roots(&projects).len(), 2);

        let discovered = discover_session_scenarios(&session, &projects);
        assert_eq!(discovered.len(), 2);
        assert!(discovered.iter().any(|d| d.relative_path == "smoke.yaml"));
        assert!(
            discovered
                .iter()
                .any(|d| d.relative_path.ends_with("checkout.toml"))
        );
    }
}
