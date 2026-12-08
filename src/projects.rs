//! Multi-project load-test workspace and tenant switcher storage.
//!
//! Persists projects, per-project scenarios, and per-project run histories in
//! `~/.local/share/pummel/projects.json` (overridable via `PUMMEL_PROJECTS_PATH`
//! or explicit path in tests).

use crate::engine::PummelError;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::RwLock;
use uuid::Uuid;

/// Current schema version for `projects.json`.
pub const PROJECTS_SCHEMA_VERSION: u32 = 1;

/// Maximum number of run history records retained per project workspace.
const MAX_RUNS_PER_PROJECT: usize = 500;

/// Default starter scenario YAML seeded into the initial `default` workspace.
pub const DEFAULT_STARTER_YAML: &str = "\
execution:
  - concurrency: 5
    ramp-up: 5s
    hold-for: 15s
    scenario: smoke_health
scenarios:
  smoke_health:
    requests:
      - http://127.0.0.1:8090/api/v1/health
";

/// Execution status for a recorded load-test run.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum RunOutcome {
    Running,
    #[default]
    Completed,
    Failed,
    Aborted,
}

/// A named load-test scenario belonging to a project workspace.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProjectScenario {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    pub yaml: String,
    pub created_at: String,
    pub updated_at: String,
}

/// Historical summary of a single load-test execution within a project.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ProjectRunRecord {
    pub id: String,
    pub scenario_id: Option<String>,
    pub scenario_name: String,
    #[serde(default)]
    pub status: RunOutcome,
    pub started_at: String,
    pub duration_sec: u64,
    pub total_requests: u64,
    pub total_failures: u64,
    pub avg_ms: f64,
    pub p95_ms: f64,
    pub p99_ms: f64,
    #[serde(default)]
    pub notes: String,
}

/// Input payload used to record a new run in a project's history.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct NewRunRecord {
    pub scenario_id: Option<String>,
    pub scenario_name: String,
    #[serde(default)]
    pub status: RunOutcome,
    pub duration_sec: u64,
    pub total_requests: u64,
    pub total_failures: u64,
    pub avg_ms: f64,
    pub p95_ms: f64,
    pub p99_ms: f64,
    #[serde(default)]
    pub notes: String,
}

/// A tenant/project workspace grouping scenarios and run history under a unique slug.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ProjectWorkspace {
    pub slug: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub root_path: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub scenarios: Vec<ProjectScenario>,
    #[serde(default)]
    pub runs: Vec<ProjectRunRecord>,
    pub created_at: String,
    pub updated_at: String,
}

/// Root JSON document persisted to `projects.json`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ProjectsDocument {
    pub version: u32,
    pub active_slug: String,
    pub projects: Vec<ProjectWorkspace>,
}

/// Request payload for creating a new project workspace.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CreateProjectInput {
    pub name: String,
    pub slug: Option<String>,
    #[serde(default)]
    pub description: String,
    pub root_path: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
}

/// Request payload for updating an existing project workspace.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UpdateProjectInput {
    pub name: Option<String>,
    pub description: Option<String>,
    pub root_path: Option<Option<String>>,
    pub tags: Option<Vec<String>>,
}

/// Request payload for creating or updating a scenario within a project.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UpsertScenarioInput {
    pub id: Option<String>,
    pub name: String,
    #[serde(default)]
    pub description: String,
    pub yaml: String,
}

/// Snapshot returned when listing projects alongside the currently active slug.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ProjectsListView {
    pub active_slug: String,
    pub projects: Vec<ProjectWorkspace>,
}

/// Thread-safe JSON-backed multi-project workspace store.
pub struct ProjectStore {
    path: PathBuf,
    doc: RwLock<ProjectsDocument>,
}

/// Converts an arbitrary project name into a canonical lowercase URL-safe slug.
#[must_use]
pub fn slugify(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut prev_dash = false;
    for ch in input.trim().chars() {
        let lower = ch.to_ascii_lowercase();
        if lower.is_ascii_alphanumeric() {
            out.push(lower);
            prev_dash = false;
        } else if !prev_dash && !out.is_empty() {
            out.push('-');
            prev_dash = true;
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    if out.is_empty() {
        "project".to_string()
    } else {
        out
    }
}

/// Resolves the default `projects.json` storage path.
///
/// Precedence:
/// 1. `PUMMEL_PROJECTS_PATH` environment variable (if set and non-empty).
/// 2. `$XDG_DATA_HOME/pummel/projects.json`.
/// 3. `$HOME/.local/share/pummel/projects.json`.
/// 4. `.pummel/projects.json`.
#[must_use]
pub fn default_projects_path() -> PathBuf {
    if let Ok(override_path) = std::env::var("PUMMEL_PROJECTS_PATH")
        && !override_path.trim().is_empty()
    {
        return PathBuf::from(override_path);
    }
    if let Ok(xdg) = std::env::var("XDG_DATA_HOME")
        && !xdg.trim().is_empty()
    {
        return PathBuf::from(xdg).join("pummel").join("projects.json");
    }
    if let Ok(home) = std::env::var("HOME")
        && !home.trim().is_empty()
    {
        return PathBuf::from(home)
            .join(".local")
            .join("share")
            .join("pummel")
            .join("projects.json");
    }
    PathBuf::from(".pummel").join("projects.json")
}

fn default_seed_document() -> ProjectsDocument {
    let now = Utc::now().to_rfc3339();
    let starter = ProjectScenario {
        id: "scen-starter".to_string(),
        name: "Smoke Health Check".to_string(),
        description: "Starter smoke scenario targeting the local Pummel health endpoint."
            .to_string(),
        yaml: DEFAULT_STARTER_YAML.to_string(),
        created_at: now.clone(),
        updated_at: now.clone(),
    };
    let default_proj = ProjectWorkspace {
        slug: "default".to_string(),
        name: "Default Workspace".to_string(),
        description: "Primary local load-testing workspace.".to_string(),
        root_path: None,
        tags: vec!["local".to_string()],
        scenarios: vec![starter],
        runs: Vec::new(),
        created_at: now.clone(),
        updated_at: now,
    };
    ProjectsDocument {
        version: PROJECTS_SCHEMA_VERSION,
        active_slug: default_proj.slug.clone(),
        projects: vec![default_proj],
    }
}

fn normalize_tags(tags: Vec<String>) -> Vec<String> {
    let mut cleaned = Vec::new();
    for tag in tags {
        let trimmed = tag.trim().to_string();
        if !trimmed.is_empty() && !cleaned.contains(&trimmed) {
            cleaned.push(trimmed);
        }
    }
    cleaned
}

impl ProjectStore {
    /// Opens an existing `projects.json` or initializes a new file with the default workspace.
    ///
    /// # Errors
    ///
    /// Returns `PummelError::Io` or `PummelError::Serde` if reading, parsing, or writing fails.
    pub fn open<P: AsRef<Path>>(path: P) -> Result<Self, PummelError> {
        let path_buf = path.as_ref().to_path_buf();
        let doc = if path_buf.exists() {
            let raw = std::fs::read_to_string(&path_buf).map_err(|e| PummelError::Io {
                source: e,
                context: format!("Failed to read projects store '{}'", path_buf.display()),
            })?;
            let mut parsed: ProjectsDocument =
                serde_json::from_str(&raw).map_err(|e| PummelError::Serde {
                    message: e.to_string(),
                    file_path: Some(path_buf.display().to_string()),
                    source: Some(Box::new(e)),
                })?;
            if parsed.projects.is_empty() {
                parsed = default_seed_document();
            } else if !parsed.projects.iter().any(|p| p.slug == parsed.active_slug) {
                parsed.active_slug = parsed.projects[0].slug.clone();
            }
            parsed
        } else {
            let seeded = default_seed_document();
            write_document(&path_buf, &seeded)?;
            seeded
        };

        Ok(Self {
            path: path_buf,
            doc: RwLock::new(doc),
        })
    }

    /// Returns the filesystem path backing this store.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Lists all projects and returns the active project slug.
    #[must_use]
    pub fn list(&self) -> ProjectsListView {
        let guard = self
            .doc
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        ProjectsListView {
            active_slug: guard.active_slug.clone(),
            projects: guard.projects.clone(),
        }
    }

    /// Returns the currently active project workspace.
    #[must_use]
    pub fn active(&self) -> ProjectWorkspace {
        let guard = self
            .doc
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        guard
            .projects
            .iter()
            .find(|p| p.slug == guard.active_slug)
            .cloned()
            .unwrap_or_else(|| guard.projects[0].clone())
    }

    /// Retrieves a single project workspace by slug.
    #[must_use]
    pub fn get(&self, slug: &str) -> Option<ProjectWorkspace> {
        let guard = self
            .doc
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        guard.projects.iter().find(|p| p.slug == slug).cloned()
    }

    /// Switches the active tenant/workspace to `slug` and persists the selection.
    ///
    /// # Errors
    ///
    /// Returns `PummelError::Validation` if `slug` does not exist, or `PummelError::Io` on save failure.
    pub fn select(&self, slug: &str) -> Result<ProjectWorkspace, PummelError> {
        let mut guard = self
            .doc
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let project = guard
            .projects
            .iter()
            .find(|p| p.slug == slug)
            .cloned()
            .ok_or_else(|| PummelError::Validation {
                field: "project.slug".to_string(),
                reason: format!("Project '{slug}' not found"),
            })?;
        guard.active_slug = slug.to_string();
        write_document(&self.path, &guard)?;
        Ok(project)
    }

    /// Creates a new project workspace and persists it to disk.
    ///
    /// # Errors
    ///
    /// Returns `PummelError::Validation` if name is empty or slug already exists.
    pub fn create(&self, input: CreateProjectInput) -> Result<ProjectWorkspace, PummelError> {
        let name = input.name.trim().to_string();
        if name.is_empty() {
            return Err(PummelError::Validation {
                field: "project.name".to_string(),
                reason: "Project name cannot be empty".to_string(),
            });
        }
        let slug = match input.slug {
            Some(ref raw) if !raw.trim().is_empty() => slugify(raw),
            _ => slugify(&name),
        };
        let mut guard = self
            .doc
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if guard.projects.iter().any(|p| p.slug == slug) {
            return Err(PummelError::Validation {
                field: "project.slug".to_string(),
                reason: format!("Project with slug '{slug}' already exists"),
            });
        }
        let now = Utc::now().to_rfc3339();
        let workspace = ProjectWorkspace {
            slug,
            name,
            description: input.description.trim().to_string(),
            root_path: input
                .root_path
                .map(|r| r.trim().to_string())
                .filter(|r| !r.is_empty()),
            tags: normalize_tags(input.tags),
            scenarios: Vec::new(),
            runs: Vec::new(),
            created_at: now.clone(),
            updated_at: now,
        };
        guard.projects.push(workspace.clone());
        write_document(&self.path, &guard)?;
        Ok(workspace)
    }

    /// Updates metadata for an existing project workspace.
    ///
    /// # Errors
    ///
    /// Returns `PummelError::Validation` if the project does not exist or name is blank.
    pub fn update(
        &self,
        slug: &str,
        input: UpdateProjectInput,
    ) -> Result<ProjectWorkspace, PummelError> {
        let mut guard = self
            .doc
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let project = guard
            .projects
            .iter_mut()
            .find(|p| p.slug == slug)
            .ok_or_else(|| PummelError::Validation {
                field: "project.slug".to_string(),
                reason: format!("Project '{slug}' not found"),
            })?;

        if let Some(new_name) = input.name {
            let trimmed = new_name.trim().to_string();
            if trimmed.is_empty() {
                return Err(PummelError::Validation {
                    field: "project.name".to_string(),
                    reason: "Project name cannot be empty".to_string(),
                });
            }
            project.name = trimmed;
        }
        if let Some(desc) = input.description {
            project.description = desc.trim().to_string();
        }
        if let Some(root_opt) = input.root_path {
            project.root_path = root_opt
                .map(|r| r.trim().to_string())
                .filter(|r| !r.is_empty());
        }
        if let Some(tags) = input.tags {
            project.tags = normalize_tags(tags);
        }
        project.updated_at = Utc::now().to_rfc3339();
        let updated = project.clone();
        write_document(&self.path, &guard)?;
        Ok(updated)
    }

    /// Deletes a project workspace by slug. Refuses to delete the final remaining project.
    ///
    /// # Errors
    ///
    /// Returns `PummelError::Validation` if not found or if it is the last project.
    pub fn delete(&self, slug: &str) -> Result<(), PummelError> {
        let mut guard = self
            .doc
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if !guard.projects.iter().any(|p| p.slug == slug) {
            return Err(PummelError::Validation {
                field: "project.slug".to_string(),
                reason: format!("Project '{slug}' not found"),
            });
        }
        if guard.projects.len() <= 1 {
            return Err(PummelError::Validation {
                field: "project.slug".to_string(),
                reason: "Cannot delete the last remaining project workspace".to_string(),
            });
        }
        guard.projects.retain(|p| p.slug != slug);
        if guard.active_slug == slug {
            guard.active_slug = guard.projects[0].slug.clone();
        }
        write_document(&self.path, &guard)?;
        Ok(())
    }

    /// Lists all scenarios stored under `slug`.
    ///
    /// # Errors
    ///
    /// Returns `PummelError::Validation` if `slug` does not exist.
    pub fn list_scenarios(&self, slug: &str) -> Result<Vec<ProjectScenario>, PummelError> {
        let guard = self
            .doc
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        guard
            .projects
            .iter()
            .find(|p| p.slug == slug)
            .map(|p| p.scenarios.clone())
            .ok_or_else(|| PummelError::Validation {
                field: "project.slug".to_string(),
                reason: format!("Project '{slug}' not found"),
            })
    }

    /// Creates or updates a scenario within project `slug`.
    ///
    /// # Errors
    ///
    /// Returns `PummelError::Validation` if project does not exist or name/yaml is empty.
    pub fn upsert_scenario(
        &self,
        slug: &str,
        input: UpsertScenarioInput,
    ) -> Result<ProjectScenario, PummelError> {
        let name = input.name.trim().to_string();
        if name.is_empty() {
            return Err(PummelError::Validation {
                field: "scenario.name".to_string(),
                reason: "Scenario name cannot be empty".to_string(),
            });
        }
        if input.yaml.trim().is_empty() {
            return Err(PummelError::Validation {
                field: "scenario.yaml".to_string(),
                reason: "Scenario YAML cannot be empty".to_string(),
            });
        }

        let mut guard = self
            .doc
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let project = guard
            .projects
            .iter_mut()
            .find(|p| p.slug == slug)
            .ok_or_else(|| PummelError::Validation {
                field: "project.slug".to_string(),
                reason: format!("Project '{slug}' not found"),
            })?;

        let now = Utc::now().to_rfc3339();
        let saved = if let Some(existing_id) = input.id.filter(|id| !id.trim().is_empty())
            && let Some(existing) = project.scenarios.iter_mut().find(|s| s.id == existing_id)
        {
            existing.name = name;
            existing.description = input.description.trim().to_string();
            existing.yaml = input.yaml;
            existing.updated_at = now.clone();
            existing.clone()
        } else {
            let created = ProjectScenario {
                id: format!("scen-{}", &Uuid::new_v4().to_string()[..8]),
                name,
                description: input.description.trim().to_string(),
                yaml: input.yaml,
                created_at: now.clone(),
                updated_at: now.clone(),
            };
            project.scenarios.push(created.clone());
            created
        };

        project.updated_at = now;
        write_document(&self.path, &guard)?;
        Ok(saved)
    }

    /// Deletes a scenario from project `slug`.
    ///
    /// # Errors
    ///
    /// Returns `PummelError::Validation` if project or scenario does not exist.
    pub fn delete_scenario(&self, slug: &str, scenario_id: &str) -> Result<(), PummelError> {
        let mut guard = self
            .doc
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let project = guard
            .projects
            .iter_mut()
            .find(|p| p.slug == slug)
            .ok_or_else(|| PummelError::Validation {
                field: "project.slug".to_string(),
                reason: format!("Project '{slug}' not found"),
            })?;

        let before = project.scenarios.len();
        project.scenarios.retain(|s| s.id != scenario_id);
        if project.scenarios.len() == before {
            return Err(PummelError::Validation {
                field: "scenario.id".to_string(),
                reason: format!("Scenario '{scenario_id}' not found in project '{slug}'"),
            });
        }
        project.updated_at = Utc::now().to_rfc3339();
        write_document(&self.path, &guard)?;
        Ok(())
    }

    /// Lists recorded run histories for project `slug` (newest first).
    ///
    /// # Errors
    ///
    /// Returns `PummelError::Validation` if `slug` does not exist.
    pub fn list_runs(&self, slug: &str) -> Result<Vec<ProjectRunRecord>, PummelError> {
        let guard = self
            .doc
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        guard
            .projects
            .iter()
            .find(|p| p.slug == slug)
            .map(|p| p.runs.clone())
            .ok_or_else(|| PummelError::Validation {
                field: "project.slug".to_string(),
                reason: format!("Project '{slug}' not found"),
            })
    }

    /// Prepends a new run history record to project `slug` and persists it.
    ///
    /// # Errors
    ///
    /// Returns `PummelError::Validation` if `slug` does not exist or `scenario_name` is empty.
    pub fn record_run(
        &self,
        slug: &str,
        input: NewRunRecord,
    ) -> Result<ProjectRunRecord, PummelError> {
        let scenario_name = input.scenario_name.trim().to_string();
        if scenario_name.is_empty() {
            return Err(PummelError::Validation {
                field: "run.scenario_name".to_string(),
                reason: "Run scenario_name cannot be empty".to_string(),
            });
        }
        let mut guard = self
            .doc
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let project = guard
            .projects
            .iter_mut()
            .find(|p| p.slug == slug)
            .ok_or_else(|| PummelError::Validation {
                field: "project.slug".to_string(),
                reason: format!("Project '{slug}' not found"),
            })?;

        let now = Utc::now().to_rfc3339();
        let record = ProjectRunRecord {
            id: format!("run-{}", &Uuid::new_v4().to_string()[..8]),
            scenario_id: input.scenario_id,
            scenario_name,
            status: input.status,
            started_at: now.clone(),
            duration_sec: input.duration_sec,
            total_requests: input.total_requests,
            total_failures: input.total_failures,
            avg_ms: input.avg_ms,
            p95_ms: input.p95_ms,
            p99_ms: input.p99_ms,
            notes: input.notes.trim().to_string(),
        };
        project.runs.insert(0, record.clone());
        if project.runs.len() > MAX_RUNS_PER_PROJECT {
            project.runs.truncate(MAX_RUNS_PER_PROJECT);
        }
        project.updated_at = now;
        write_document(&self.path, &guard)?;
        Ok(record)
    }

    /// Deletes a run history record from project `slug`.
    ///
    /// # Errors
    ///
    /// Returns `PummelError::Validation` if project or run does not exist.
    pub fn delete_run(&self, slug: &str, run_id: &str) -> Result<(), PummelError> {
        let mut guard = self
            .doc
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let project = guard
            .projects
            .iter_mut()
            .find(|p| p.slug == slug)
            .ok_or_else(|| PummelError::Validation {
                field: "project.slug".to_string(),
                reason: format!("Project '{slug}' not found"),
            })?;
        let before = project.runs.len();
        project.runs.retain(|r| r.id != run_id);
        if project.runs.len() == before {
            return Err(PummelError::Validation {
                field: "run.id".to_string(),
                reason: format!("Run '{run_id}' not found in project '{slug}'"),
            });
        }
        project.updated_at = Utc::now().to_rfc3339();
        write_document(&self.path, &guard)?;
        Ok(())
    }
}

fn write_document(path: &Path, doc: &ProjectsDocument) -> Result<(), PummelError> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent).map_err(|e| PummelError::Io {
            source: e,
            context: format!("Failed to create projects directory '{}'", parent.display()),
        })?;
    }
    let payload = serde_json::to_string_pretty(doc).map_err(|e| PummelError::Serde {
        message: e.to_string(),
        file_path: Some(path.display().to_string()),
        source: Some(Box::new(e)),
    })?;
    let tmp_path = path.with_extension(format!("json.tmp.{}", Uuid::new_v4()));
    std::fs::write(&tmp_path, payload).map_err(|e| PummelError::Io {
        source: e,
        context: format!(
            "Failed to write temp projects store '{}'",
            tmp_path.display()
        ),
    })?;
    std::fs::rename(&tmp_path, path).map_err(|e| PummelError::Io {
        source: e,
        context: format!(
            "Failed to persist projects store '{}' -> '{}'",
            tmp_path.display(),
            path.display()
        ),
    })?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_slugify_normalizes_inputs() {
        assert_eq!(slugify("Payments API v2"), "payments-api-v2");
        assert_eq!(slugify("  Core___Gateway!!  "), "core-gateway");
        assert_eq!(slugify("---"), "project");
        assert_eq!(slugify(""), "project");
        assert_eq!(slugify("Acme-ZA 2026"), "acme-za-2026");
    }

    #[test]
    fn test_open_seeds_default_workspace_and_reloads() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("nested").join("projects.json");
        let store = ProjectStore::open(&path).unwrap();
        assert_eq!(store.path(), path.as_path());
        assert!(path.exists());

        let view = store.list();
        assert_eq!(view.active_slug, "default");
        assert_eq!(view.projects.len(), 1);
        assert_eq!(view.projects[0].scenarios.len(), 1);
        assert_eq!(store.active().slug, "default");

        let reloaded = ProjectStore::open(&path).unwrap();
        assert_eq!(reloaded.list(), view);
    }

    #[test]
    fn test_open_recovers_invalid_active_slug_and_empty_projects() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("projects.json");

        // 1. Empty projects list gets re-seeded
        let empty_doc = ProjectsDocument {
            version: PROJECTS_SCHEMA_VERSION,
            active_slug: "missing".to_string(),
            projects: Vec::new(),
        };
        std::fs::write(&path, serde_json::to_string(&empty_doc).unwrap()).unwrap();
        let store = ProjectStore::open(&path).unwrap();
        assert_eq!(store.active().slug, "default");

        // 2. Stale active_slug falls back to first project
        let stale_doc = ProjectsDocument {
            version: PROJECTS_SCHEMA_VERSION,
            active_slug: "nonexistent".to_string(),
            projects: vec![ProjectWorkspace {
                slug: "alpha".to_string(),
                name: "Alpha".to_string(),
                description: String::new(),
                root_path: None,
                tags: Vec::new(),
                scenarios: Vec::new(),
                runs: Vec::new(),
                created_at: Utc::now().to_rfc3339(),
                updated_at: Utc::now().to_rfc3339(),
            }],
        };
        std::fs::write(&path, serde_json::to_string(&stale_doc).unwrap()).unwrap();
        let store2 = ProjectStore::open(&path).unwrap();
        assert_eq!(store2.active().slug, "alpha");

        // 3. Corrupt JSON returns Serde error
        std::fs::write(&path, "{not-valid-json").unwrap();
        let err = ProjectStore::open(&path).err().unwrap();
        assert!(matches!(err, PummelError::Serde { .. }));
    }

    #[test]
    fn test_project_crud_and_tenant_switching() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("projects.json");
        let store = ProjectStore::open(&path).unwrap();

        // Validation errors on create
        assert!(
            store
                .create(CreateProjectInput {
                    name: "   ".to_string(),
                    ..Default::default()
                })
                .is_err()
        );

        let created = store
            .create(CreateProjectInput {
                name: "Payments Gateway".to_string(),
                slug: None,
                description: "  Checkout load tests  ".to_string(),
                root_path: Some(" /srv/payments ".to_string()),
                tags: vec![
                    "fintech".to_string(),
                    "fintech".to_string(),
                    " ".to_string(),
                ],
            })
            .unwrap();
        assert_eq!(created.slug, "payments-gateway");
        assert_eq!(created.description, "Checkout load tests");
        assert_eq!(created.root_path.as_deref(), Some("/srv/payments"));
        assert_eq!(created.tags, vec!["fintech".to_string()]);

        // Duplicate slug rejected
        assert!(
            store
                .create(CreateProjectInput {
                    name: "Payments Gateway".to_string(),
                    slug: Some("payments-gateway".to_string()),
                    ..Default::default()
                })
                .is_err()
        );

        // Select tenant
        let selected = store.select("payments-gateway").unwrap();
        assert_eq!(selected.slug, "payments-gateway");
        assert_eq!(store.active().slug, "payments-gateway");
        assert!(store.select("does-not-exist").is_err());

        // Get & update
        assert!(store.get("payments-gateway").is_some());
        assert!(store.get("missing").is_none());

        let updated = store
            .update(
                "payments-gateway",
                UpdateProjectInput {
                    name: Some("Payments Core".to_string()),
                    description: Some("Updated desc".to_string()),
                    root_path: Some(None),
                    tags: Some(vec!["core".to_string(), "za".to_string()]),
                },
            )
            .unwrap();
        assert_eq!(updated.name, "Payments Core");
        assert_eq!(updated.description, "Updated desc");
        assert_eq!(updated.root_path, None);
        assert_eq!(updated.tags, vec!["core", "za"]);

        // Blank name update rejected, unknown slug update rejected
        assert!(
            store
                .update(
                    "payments-gateway",
                    UpdateProjectInput {
                        name: Some("   ".to_string()),
                        ..Default::default()
                    },
                )
                .is_err()
        );
        assert!(
            store
                .update("missing", UpdateProjectInput::default())
                .is_err()
        );

        // Delete active project falls back to remaining project
        store.delete("payments-gateway").unwrap();
        assert_eq!(store.active().slug, "default");

        // Deleting missing or last project fails
        assert!(store.delete("missing").is_err());
        assert!(store.delete("default").is_err());
    }

    #[test]
    fn test_scenarios_and_runs_per_project() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("projects.json");
        let store = ProjectStore::open(&path).unwrap();

        let p2 = store
            .create(CreateProjectInput {
                name: "Auth Service".to_string(),
                slug: Some("auth-svc".to_string()),
                ..Default::default()
            })
            .unwrap();
        assert_eq!(p2.slug, "auth-svc");

        // Validation errors
        assert!(store.list_scenarios("missing").is_err());
        assert!(
            store
                .upsert_scenario(
                    "auth-svc",
                    UpsertScenarioInput {
                        id: None,
                        name: "  ".to_string(),
                        description: String::new(),
                        yaml: "execution: []".to_string(),
                    },
                )
                .is_err()
        );
        assert!(
            store
                .upsert_scenario(
                    "auth-svc",
                    UpsertScenarioInput {
                        id: None,
                        name: "Login".to_string(),
                        description: String::new(),
                        yaml: "   ".to_string(),
                    },
                )
                .is_err()
        );
        assert!(
            store
                .upsert_scenario(
                    "missing",
                    UpsertScenarioInput {
                        id: None,
                        name: "Login".to_string(),
                        description: String::new(),
                        yaml: "execution: []".to_string(),
                    },
                )
                .is_err()
        );

        // Create then update scenario
        let created_scen = store
            .upsert_scenario(
                "auth-svc",
                UpsertScenarioInput {
                    id: None,
                    name: "Login Burst".to_string(),
                    description: "100 VUs login".to_string(),
                    yaml: DEFAULT_STARTER_YAML.to_string(),
                },
            )
            .unwrap();
        assert!(created_scen.id.starts_with("scen-"));
        assert_eq!(store.list_scenarios("auth-svc").unwrap().len(), 1);
        // Default workspace remains isolated
        assert_eq!(store.list_scenarios("default").unwrap().len(), 1);
        assert_eq!(
            store.list_scenarios("default").unwrap()[0].id,
            "scen-starter"
        );

        let updated_scen = store
            .upsert_scenario(
                "auth-svc",
                UpsertScenarioInput {
                    id: Some(created_scen.id.clone()),
                    name: "Login Burst v2".to_string(),
                    description: "200 VUs login".to_string(),
                    yaml: DEFAULT_STARTER_YAML.to_string(),
                },
            )
            .unwrap();
        assert_eq!(updated_scen.id, created_scen.id);
        assert_eq!(updated_scen.name, "Login Burst v2");

        // Record runs & verify newest-first ordering
        assert!(store.list_runs("missing").is_err());
        assert!(
            store
                .record_run(
                    "auth-svc",
                    NewRunRecord {
                        scenario_name: " ".to_string(),
                        ..Default::default()
                    },
                )
                .is_err()
        );
        assert!(
            store
                .record_run(
                    "missing",
                    NewRunRecord {
                        scenario_name: "Login".to_string(),
                        ..Default::default()
                    },
                )
                .is_err()
        );

        let r1 = store
            .record_run(
                "auth-svc",
                NewRunRecord {
                    scenario_id: Some(created_scen.id.clone()),
                    scenario_name: "Login Burst v2".to_string(),
                    status: RunOutcome::Completed,
                    duration_sec: 15,
                    total_requests: 1200,
                    total_failures: 3,
                    avg_ms: 42.5,
                    p95_ms: 110.2,
                    p99_ms: 185.0,
                    notes: "Baseline run".to_string(),
                },
            )
            .unwrap();
        let r2 = store
            .record_run(
                "auth-svc",
                NewRunRecord {
                    scenario_id: Some(created_scen.id.clone()),
                    scenario_name: "Login Burst v2".to_string(),
                    status: RunOutcome::Failed,
                    duration_sec: 5,
                    total_requests: 100,
                    total_failures: 50,
                    avg_ms: 300.0,
                    p95_ms: 500.0,
                    p99_ms: 800.0,
                    notes: "Spike test".to_string(),
                },
            )
            .unwrap();

        let runs = store.list_runs("auth-svc").unwrap();
        assert_eq!(runs.len(), 2);
        assert_eq!(runs[0].id, r2.id);
        assert_eq!(runs[1].id, r1.id);

        // Delete run and scenario
        assert!(store.delete_run("missing", &r1.id).is_err());
        assert!(store.delete_run("auth-svc", "run-missing").is_err());
        store.delete_run("auth-svc", &r1.id).unwrap();
        assert_eq!(store.list_runs("auth-svc").unwrap().len(), 1);

        assert!(store.delete_scenario("missing", &created_scen.id).is_err());
        assert!(store.delete_scenario("auth-svc", "scen-missing").is_err());
        store.delete_scenario("auth-svc", &created_scen.id).unwrap();
        assert!(store.list_scenarios("auth-svc").unwrap().is_empty());
    }

    #[test]
    fn test_default_projects_path_returns_projects_json() {
        let path = default_projects_path();
        assert!(path.to_string_lossy().ends_with("projects.json"));
    }
}
