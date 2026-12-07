use crate::engine::PummelError;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::time::Duration;

/// Supported CI/CD pipeline providers integrated with Pummel.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum CiProvider {
    Github,
    Gitlab,
}

/// Summary metadata for a single CI/CD workflow or pipeline run.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PipelineRunSummary {
    pub id: String,
    pub name: String,
    pub branch: String,
    pub status: String,
    pub conclusion: Option<String>,
    pub url: String,
    pub updated_at: String,
}

/// Aggregated CI/CD pipeline status report fetched from a provider.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PipelineStatusReport {
    pub provider: CiProvider,
    pub repository: String,
    pub default_branch: String,
    pub fetched_at: String,
    pub runs: Vec<PipelineRunSummary>,
}

/// Validates and normalizes a repository slug (`owner/repo`).
#[must_use]
pub fn sanitize_repository_slug(raw: &str) -> Option<String> {
    let trimmed = raw.trim().trim_matches('/');
    let parts: Vec<&str> = trimmed.split('/').collect();
    if parts.len() < 2 || parts.iter().any(|p| p.is_empty()) {
        return None;
    }
    let valid = parts.iter().all(|part| {
        part.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
            && *part != "."
            && *part != ".."
    });
    valid.then(|| trimmed.to_string())
}

/// Validates a GitLab origin URL (defaults to `https://gitlab.com`).
#[must_use]
pub fn sanitize_gitlab_origin(raw: Option<&str>) -> String {
    let Some(candidate) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return "https://gitlab.com".to_string();
    };
    if candidate.starts_with("https://") && !candidate.contains(char::is_whitespace) {
        candidate.trim_end_matches('/').to_string()
    } else {
        "https://gitlab.com".to_string()
    }
}

/// Queries GitHub Actions or GitLab Pipelines API for recent workflow runs.
///
/// # Errors
///
/// Returns `PummelError::Validation` for invalid slugs or `PummelError::Network` on API errors.
pub async fn fetch_pipeline_status(
    client: &reqwest::Client,
    provider: CiProvider,
    raw_repo: &str,
    branch_filter: Option<&str>,
    gitlab_host: Option<&str>,
) -> Result<PipelineStatusReport, PummelError> {
    let repo = sanitize_repository_slug(raw_repo).ok_or_else(|| PummelError::Validation {
        field: "repo".to_string(),
        reason: "Invalid repository format; expected owner/repo".to_string(),
    })?;
    let fetched_at = Utc::now().to_rfc3339();

    match provider {
        CiProvider::Github => {
            let mut url = format!("https://api.github.com/repos/{repo}/actions/runs?per_page=8");
            if let Some(branch) = branch_filter.map(str::trim).filter(|b| !b.is_empty()) {
                url.push_str(&format!("&branch={branch}"));
            }
            let mut req = client
                .get(&url)
                .timeout(Duration::from_secs(8))
                .header("Accept", "application/vnd.github+json")
                .header("User-Agent", "pummel-control-plane");
            if let Ok(token) = std::env::var("GITHUB_TOKEN")
                && !token.is_empty()
            {
                req = req.bearer_auth(token);
            }
            let resp = req.send().await.map_err(|e| PummelError::Network {
                host: "api.github.com".to_string(),
                operation: "fetch GitHub Actions runs".to_string(),
                details: e.to_string(),
            })?;
            if !resp.status().is_success() {
                return Err(PummelError::Network {
                    host: "api.github.com".to_string(),
                    operation: "fetch GitHub Actions runs".to_string(),
                    details: format!("HTTP {}", resp.status()),
                });
            }
            let body: serde_json::Value = resp.json().await.map_err(|e| PummelError::Network {
                host: "api.github.com".to_string(),
                operation: "parse GitHub response".to_string(),
                details: e.to_string(),
            })?;
            let runs = body["workflow_runs"]
                .as_array()
                .map(|arr| {
                    arr.iter()
                        .map(|r| PipelineRunSummary {
                            id: r["id"].to_string(),
                            name: r["name"].as_str().unwrap_or("workflow").to_string(),
                            branch: r["head_branch"].as_str().unwrap_or("main").to_string(),
                            status: r["status"].as_str().unwrap_or("unknown").to_string(),
                            conclusion: r["conclusion"].as_str().map(ToString::to_string),
                            url: r["html_url"].as_str().unwrap_or("").to_string(),
                            updated_at: r["updated_at"].as_str().unwrap_or("").to_string(),
                        })
                        .collect()
                })
                .unwrap_or_default();
            Ok(PipelineStatusReport {
                provider,
                repository: repo,
                default_branch: "main".to_string(),
                fetched_at,
                runs,
            })
        }
        CiProvider::Gitlab => {
            let origin = sanitize_gitlab_origin(gitlab_host);
            let encoded = repo.replace('/', "%2F");
            let mut url = format!("{origin}/api/v4/projects/{encoded}/pipelines?per_page=8");
            if let Some(branch) = branch_filter.map(str::trim).filter(|b| !b.is_empty()) {
                url.push_str(&format!("&ref={branch}"));
            }
            let mut req = client
                .get(&url)
                .timeout(Duration::from_secs(8))
                .header("Accept", "application/json")
                .header("User-Agent", "pummel-control-plane");
            if let Ok(token) = std::env::var("GITLAB_TOKEN")
                && !token.is_empty()
            {
                req = req.header("PRIVATE-TOKEN", token);
            }
            let resp = req.send().await.map_err(|e| PummelError::Network {
                host: origin.clone(),
                operation: "fetch GitLab pipelines".to_string(),
                details: e.to_string(),
            })?;
            if !resp.status().is_success() {
                return Err(PummelError::Network {
                    host: origin,
                    operation: "fetch GitLab pipelines".to_string(),
                    details: format!("HTTP {}", resp.status()),
                });
            }
            let arr: Vec<serde_json::Value> =
                resp.json().await.map_err(|e| PummelError::Network {
                    host: origin,
                    operation: "parse GitLab response".to_string(),
                    details: e.to_string(),
                })?;
            let runs = arr
                .iter()
                .map(|r| PipelineRunSummary {
                    id: r["id"].to_string(),
                    name: format!("Pipeline #{}", r["id"]),
                    branch: r["ref"].as_str().unwrap_or("main").to_string(),
                    status: r["status"].as_str().unwrap_or("unknown").to_string(),
                    conclusion: r["status"].as_str().map(ToString::to_string),
                    url: r["web_url"].as_str().unwrap_or("").to_string(),
                    updated_at: r["updated_at"].as_str().unwrap_or("").to_string(),
                })
                .collect();
            Ok(PipelineStatusReport {
                provider,
                repository: repo,
                default_branch: "main".to_string(),
                fetched_at,
                runs,
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sanitize_repository_slug() {
        assert_eq!(
            sanitize_repository_slug("py-centric/pummel"),
            Some("py-centric/pummel".to_string())
        );
        assert_eq!(sanitize_repository_slug("../etc/passwd"), None);
        assert_eq!(sanitize_repository_slug("singleword"), None);
    }

    #[test]
    fn test_sanitize_gitlab_origin() {
        assert_eq!(sanitize_gitlab_origin(None), "https://gitlab.com");
        assert_eq!(
            sanitize_gitlab_origin(Some("https://git.internal.corp/")),
            "https://git.internal.corp"
        );
        assert_eq!(
            sanitize_gitlab_origin(Some("http://insecure.local")),
            "https://gitlab.com"
        );
    }
}
