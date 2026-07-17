//! Deserialization types for the Atlassian Statuspage webhook payload.
//!
//! These structs intentionally mirror the full incoming JSON shape so it is
//! documented in the `/webhook/claude` OpenAPI schema (`ToSchema`). The handler
//! only reads a subset of the fields; the rest are deserialized purely to
//! document the payload, hence the `#[allow(dead_code)]` on the structs that
//! carry unread fields. Removing a field is safe (serde ignores unknown keys),
//! but keep it in sync with the payload if you do.

use serde::Deserialize;
use utoipa::ToSchema;

#[allow(dead_code)] // fields document the payload shape; only some are read
#[derive(Debug, Deserialize, ToSchema)]
pub struct WebhookPayload {
    pub meta: Option<Meta>,
    pub page: Option<Page>,
    pub incident: Option<Incident>,
    pub component: Option<Component>,
    pub component_update: Option<ComponentUpdate>,
}

#[allow(dead_code)] // fields document the payload shape; only some are read
#[derive(Debug, Deserialize, ToSchema)]
pub struct Meta {
    pub unsubscribe: Option<String>,
    pub documentation: Option<String>,
}

#[allow(dead_code)] // fields document the payload shape; only some are read
#[derive(Debug, Deserialize, ToSchema)]
pub struct Page {
    pub id: String,
    pub status_indicator: Option<String>,
    pub status_description: Option<String>,
}

#[allow(dead_code)] // fields document the payload shape; only some are read
#[derive(Debug, Deserialize, ToSchema)]
pub struct Incident {
    pub id: String,
    pub name: String,
    /// One of: investigating, identified, monitoring, resolved
    pub status: String,
    /// One of: critical, major, minor, maintenance
    pub impact: Option<String>,
    pub shortlink: Option<String>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
    pub resolved_at: Option<String>,
    pub body: Option<String>,
    pub incident_updates: Option<Vec<IncidentUpdate>>,
}

#[allow(dead_code)] // fields document the payload shape; only some are read
#[derive(Debug, Deserialize, ToSchema)]
pub struct IncidentUpdate {
    pub id: String,
    pub status: String,
    pub body: Option<String>,
    pub created_at: Option<String>,
}

#[allow(dead_code)] // fields document the payload shape; only some are read
#[derive(Debug, Deserialize, ToSchema)]
pub struct Component {
    pub id: String,
    pub name: String,
    /// One of: operational, degraded_performance, partial_outage, major_outage, under_maintenance
    pub status: String,
}

/// Same Statuspage payload family as the structs above; both fields are read by
/// the handler, so no `#[allow(dead_code)]` is needed here.
#[derive(Debug, Deserialize, ToSchema)]
pub struct ComponentUpdate {
    pub old_status: Option<String>,
    pub new_status: Option<String>,
}

impl Incident {
    pub fn latest_update_body(&self) -> Option<&str> {
        self.incident_updates
            .as_ref()
            .and_then(|updates| updates.first())
            .and_then(|u| u.body.as_deref())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_incident_payload() {
        let json = r#"{
            "incident": {
                "id": "abc",
                "name": "API errors",
                "status": "investigating",
                "impact": "major",
                "shortlink": "https://stspg.io/x",
                "created_at": "2026-07-09T10:00:00Z",
                "incident_updates": [
                    {"id": "u2", "status": "investigating", "body": "Newest", "created_at": "2026-07-09T11:00:00Z"},
                    {"id": "u1", "status": "investigating", "body": "Older", "created_at": "2026-07-09T10:00:00Z"}
                ]
            }
        }"#;
        let payload: WebhookPayload = serde_json::from_str(json).unwrap();
        let incident = payload.incident.expect("incident present");
        assert_eq!(incident.name, "API errors");
        assert_eq!(incident.status, "investigating");
        assert_eq!(incident.impact.as_deref(), Some("major"));
        assert!(payload.component.is_none());
    }

    #[test]
    fn parses_component_payload() {
        let json = r#"{
            "component": {"id": "c1", "name": "Console", "status": "major_outage"},
            "component_update": {"old_status": "operational", "new_status": "major_outage"}
        }"#;
        let payload: WebhookPayload = serde_json::from_str(json).unwrap();
        let component = payload.component.expect("component present");
        assert_eq!(component.name, "Console");
        assert_eq!(component.status, "major_outage");
        let update = payload.component_update.expect("update present");
        assert_eq!(update.old_status.as_deref(), Some("operational"));
        assert_eq!(update.new_status.as_deref(), Some("major_outage"));
    }

    #[test]
    fn empty_payload_parses_with_all_none() {
        let payload: WebhookPayload = serde_json::from_str("{}").unwrap();
        assert!(payload.incident.is_none());
        assert!(payload.component.is_none());
        assert!(payload.component_update.is_none());
    }

    #[test]
    fn latest_update_body_returns_first_update() {
        let incident: Incident = serde_json::from_str(
            r#"{
                "id": "i", "name": "n", "status": "investigating",
                "incident_updates": [
                    {"id": "u2", "status": "identified", "body": "First in list"},
                    {"id": "u1", "status": "investigating", "body": "Second"}
                ]
            }"#,
        )
        .unwrap();
        assert_eq!(incident.latest_update_body(), Some("First in list"));
    }

    #[test]
    fn latest_update_body_none_when_no_updates() {
        let incident: Incident =
            serde_json::from_str(r#"{"id": "i", "name": "n", "status": "resolved"}"#).unwrap();
        assert_eq!(incident.latest_update_body(), None);
    }

    #[test]
    fn latest_update_body_none_when_updates_empty() {
        let incident: Incident = serde_json::from_str(
            r#"{"id": "i", "name": "n", "status": "resolved", "incident_updates": []}"#,
        )
        .unwrap();
        assert_eq!(incident.latest_update_body(), None);
    }
}
