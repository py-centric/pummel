use crate::engine::PummelError;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::time::Duration;
use uuid::Uuid;

/// Supported external notification and incident webhook providers.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum WebhookProvider {
    Slack,
    PagerDuty,
    Discord,
    Generic,
}

/// Event kinds emitted to configured webhooks during test execution.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum WebhookEventKind {
    SlaBreach,
    AnomalyDetected,
    RunCompleted,
    RunAborted,
}

/// Configured webhook subscription endpoint and event filter.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WebhookIntegration {
    pub id: String,
    pub name: String,
    pub provider: WebhookProvider,
    pub url: String,
    pub enabled: bool,
    pub events: Vec<WebhookEventKind>,
}

/// Structured event payload dispatched to matching webhook subscriptions.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WebhookEventPayload {
    pub kind: WebhookEventKind,
    pub title: String,
    pub message: String,
    pub severity: String,
    pub scenario: String,
}

/// Recorded delivery attempt outcome for a dispatched webhook event.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WebhookDeliveryRecord {
    pub id: String,
    pub webhook_id: String,
    pub webhook_name: String,
    pub provider: WebhookProvider,
    pub event: WebhookEventKind,
    pub status_code: Option<u16>,
    pub delivered: bool,
    pub error: Option<String>,
    pub timestamp: String,
}

/// Validates a webhook URL (must use `http://` or `https://` with a non-empty host).
///
/// # Errors
///
/// Returns `PummelError::Validation` if the URL scheme or host is invalid.
pub fn validate_webhook_url(url: &str) -> Result<(), PummelError> {
    let trimmed = url.trim();
    if !(trimmed.starts_with("https://") || trimmed.starts_with("http://")) {
        return Err(PummelError::Validation {
            field: "webhook.url".to_string(),
            reason: "Webhook URL must start with https:// or http://".to_string(),
        });
    }
    let rest = trimmed
        .strip_prefix("https://")
        .or_else(|| trimmed.strip_prefix("http://"))
        .unwrap_or("");
    let host = rest.split('/').next().unwrap_or("").trim();
    if host.is_empty() || host.contains(char::is_whitespace) {
        return Err(PummelError::Validation {
            field: "webhook.url".to_string(),
            reason: "Webhook URL must contain a valid hostname".to_string(),
        });
    }
    Ok(())
}

/// Formats provider-specific JSON payload for Slack, PagerDuty, Discord, or generic webhooks.
#[must_use]
pub fn format_webhook_payload(
    provider: WebhookProvider,
    event: &WebhookEventPayload,
) -> serde_json::Value {
    match provider {
        WebhookProvider::Slack => serde_json::json!({
            "text": format!("[PUMMEL {}] {} - {}", event.severity.to_uppercase(), event.title, event.message),
            "blocks": [{
                "type": "section",
                "text": {
                    "type": "mrkdwn",
                    "text": format!("*{}* (`{}`)\n{}", event.title, event.scenario, event.message)
                }
            }]
        }),
        WebhookProvider::Discord => serde_json::json!({
            "content": format!("**[PUMMEL {}]** `{}` - {}: {}", event.severity.to_uppercase(), event.scenario, event.title, event.message)
        }),
        WebhookProvider::PagerDuty => serde_json::json!({
            "event_action": "trigger",
            "payload": {
                "summary": format!("[Pummel] {}: {}", event.title, event.message),
                "severity": event.severity,
                "source": format!("pummel/{}", event.scenario),
            }
        }),
        WebhookProvider::Generic => serde_json::json!({
            "source": "pummel",
            "event": event.kind,
            "severity": event.severity,
            "scenario": event.scenario,
            "title": event.title,
            "message": event.message,
            "timestamp": Utc::now().to_rfc3339(),
        }),
    }
}

/// Dispatches an event to a single webhook endpoint over HTTP and returns a delivery record.
pub async fn dispatch_webhook(
    client: &reqwest::Client,
    webhook: &WebhookIntegration,
    event: &WebhookEventPayload,
) -> WebhookDeliveryRecord {
    let timestamp = Utc::now().to_rfc3339();
    let id = format!("dlv-{}", &Uuid::new_v4().to_string()[..8]);

    if let Err(err) = validate_webhook_url(&webhook.url) {
        return WebhookDeliveryRecord {
            id,
            webhook_id: webhook.id.clone(),
            webhook_name: webhook.name.clone(),
            provider: webhook.provider,
            event: event.kind,
            status_code: None,
            delivered: false,
            error: Some(err.to_string()),
            timestamp,
        };
    }

    let payload = format_webhook_payload(webhook.provider, event);
    match client
        .post(&webhook.url)
        .timeout(Duration::from_secs(5))
        .json(&payload)
        .send()
        .await
    {
        Ok(resp) => {
            let status = resp.status().as_u16();
            let ok = resp.status().is_success();
            WebhookDeliveryRecord {
                id,
                webhook_id: webhook.id.clone(),
                webhook_name: webhook.name.clone(),
                provider: webhook.provider,
                event: event.kind,
                status_code: Some(status),
                delivered: ok,
                error: (!ok).then(|| format!("HTTP {status}")),
                timestamp,
            }
        }
        Err(e) => WebhookDeliveryRecord {
            id,
            webhook_id: webhook.id.clone(),
            webhook_name: webhook.name.clone(),
            provider: webhook.provider,
            event: event.kind,
            status_code: None,
            delivered: false,
            error: Some(e.to_string()),
            timestamp,
        },
    }
}

/// Selects enabled webhooks subscribed to `kind`.
#[must_use]
pub fn select_matching_webhooks(
    webhooks: &[WebhookIntegration],
    kind: WebhookEventKind,
) -> Vec<&WebhookIntegration> {
    webhooks
        .iter()
        .filter(|w| w.enabled && w.events.contains(&kind))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_webhook_url() {
        assert!(validate_webhook_url("https://hooks.slack.com/services/T/B/X").is_ok());
        assert!(validate_webhook_url("http://127.0.0.1:9999/hook").is_ok());
        assert!(validate_webhook_url("ftp://example.com/hook").is_err());
        assert!(validate_webhook_url("https://").is_err());
    }

    #[test]
    fn test_format_payloads() {
        let ev = WebhookEventPayload {
            kind: WebhookEventKind::SlaBreach,
            title: "p95 Latency Breach".into(),
            message: "p95 reached 620ms".into(),
            severity: "critical".into(),
            scenario: "checkout".into(),
        };
        let slack = format_webhook_payload(WebhookProvider::Slack, &ev);
        assert!(
            slack["text"]
                .as_str()
                .unwrap()
                .contains("p95 Latency Breach")
        );

        let pd = format_webhook_payload(WebhookProvider::PagerDuty, &ev);
        assert_eq!(pd["event_action"], "trigger");
    }
}
