use serde::Deserialize;
use utoipa::ToSchema;

#[allow(dead_code)]
#[derive(Debug, Deserialize, ToSchema)]
pub struct WebhookPayload {
    pub meta: Option<Meta>,
    pub page: Option<Page>,
    pub incident: Option<Incident>,
    pub component: Option<Component>,
    pub component_update: Option<ComponentUpdate>,
}

#[allow(dead_code)]
#[derive(Debug, Deserialize, ToSchema)]
pub struct Meta {
    pub unsubscribe: Option<String>,
    pub documentation: Option<String>,
}

#[allow(dead_code)]
#[derive(Debug, Deserialize, ToSchema)]
pub struct Page {
    pub id: String,
    pub status_indicator: Option<String>,
    pub status_description: Option<String>,
}

#[allow(dead_code)]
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

#[allow(dead_code)]
#[derive(Debug, Deserialize, ToSchema)]
pub struct IncidentUpdate {
    pub id: String,
    pub status: String,
    pub body: Option<String>,
    pub created_at: Option<String>,
}

#[allow(dead_code)]
#[derive(Debug, Deserialize, ToSchema)]
pub struct Component {
    pub id: String,
    pub name: String,
    /// One of: operational, degraded_performance, partial_outage, major_outage, under_maintenance
    pub status: String,
}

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
