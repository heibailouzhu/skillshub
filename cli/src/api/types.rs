use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginResponse {
    pub token: String,
    pub user_id: String,
    pub username: String,
    pub is_admin: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegistrySkillMetadata {
    pub skill_id: String,
    pub slug: String,
    pub title: String,
    pub description: Option<String>,
    pub latest_version: String,
    pub bundle_hash: String,
    pub available_targets: Vec<String>,
    pub source_repository: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegistryBundleFile {
    pub path: String,
    pub content: String,
    pub encoding: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegistryBundle {
    pub slug: String,
    pub version: String,
    pub files: Vec<RegistryBundleFile>,
    pub bundle_hash: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PublishedSkill {
    pub id: String,
    pub slug: String,
    pub title: String,
    pub description: Option<String>,
    pub category: Option<String>,
    pub version: String,
}

/// `POST /api/skills/upload` returns the skill detail wrapper
/// (`{skill, favorite_count, versions, package}`), same shape as
/// `GET /api/skills/{id}` — not a flat skill object.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PublishResponse {
    pub skill: PublishedSkill,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorPayload {
    pub error: Option<String>,
    pub error_code: Option<String>,
}

/// Query parameters for `GET /api/skills` (public, no auth required).
#[derive(Debug, Clone, Default)]
pub struct SkillListQuery {
    pub search: Option<String>,
    pub category: Option<String>,
    pub sort_by: Option<String>,
    pub page: u64,
    pub page_size: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillListItem {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub slug: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub author_username: Option<String>,
    #[serde(default)]
    pub category: Option<String>,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub download_count: i64,
    /// Postgres numeric columns can serialize as a JSON string depending on
    /// the backend type, so accept both a number and a numeric string.
    #[serde(default, deserialize_with = "deserialize_f64_flexible")]
    pub rating_avg: f64,
    #[serde(default)]
    pub favorite_count: i64,
    #[serde(default)]
    pub created_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillListResponse {
    #[serde(default)]
    pub skills: Vec<SkillListItem>,
    #[serde(default)]
    pub total: i64,
    #[serde(default)]
    pub page: i64,
    #[serde(default)]
    pub page_size: i64,
}

fn deserialize_f64_flexible<'de, D>(deserializer: D) -> Result<f64, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = serde_json::Value::deserialize(deserializer)?;
    Ok(match value {
        serde_json::Value::Number(number) => number.as_f64().unwrap_or(0.0),
        serde_json::Value::String(text) => text.trim().parse::<f64>().unwrap_or(0.0),
        _ => 0.0,
    })
}
