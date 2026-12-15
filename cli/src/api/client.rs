use std::path::Path;

use anyhow::{anyhow, Result};
use reqwest::multipart::{Form, Part};
use reqwest::{Client, Response};
use tokio::fs;

use crate::api::types::{ErrorPayload, LoginRequest, LoginResponse, PublishResponse, PublishedSkill, RegistryBundle, RegistrySkillMetadata, SkillListQuery, SkillListResponse};
use crate::auth::require_token;
use crate::config::normalize_repository;

pub struct SkillShubClient {
    base_url: String,
    http: Client,
}

impl SkillShubClient {
    pub fn new(repository: &str) -> Result<Self> {
        Ok(Self {
            base_url: normalize_repository(repository)?,
            http: Client::builder().build()?,
        })
    }

    async fn error_detail(response: Response) -> String {
        let status = response.status();
        match response.json::<ErrorPayload>().await {
            Ok(payload) => match (payload.error_code, payload.error) {
                (Some(code), Some(error)) => format!("{code}: {error}"),
                (Some(code), None) => code,
                (None, Some(error)) => error,
                _ => format!("{} {}", status.as_u16(), status.canonical_reason().unwrap_or("Request failed")),
            },
            Err(_) => format!("{} {}", status.as_u16(), status.canonical_reason().unwrap_or("Request failed")),
        }
    }

    async fn get_json<T: serde::de::DeserializeOwned>(&self, path: &str) -> Result<T> {
        let url = format!("{}{}", self.base_url, path);
        let response = self.http.get(&url).send().await?;
        if !response.status().is_success() {
            return Err(anyhow!("Request failed for {url}: {}", Self::error_detail(response).await));
        }
        Ok(response.json::<T>().await?)
    }

    pub async fn login(&self, username: &str, password: &str) -> Result<LoginResponse> {
        let url = format!("{}/api/auth/login", self.base_url);
        let response = self
            .http
            .post(&url)
            .json(&LoginRequest {
                username: username.to_string(),
                password: password.to_string(),
            })
            .send()
            .await?;
        if !response.status().is_success() {
            return Err(anyhow!("Login failed: {}", Self::error_detail(response).await));
        }
        Ok(response.json().await?)
    }

    pub async fn list_skills(&self, query: &SkillListQuery) -> Result<SkillListResponse> {
        self.get_json(&list_skills_path(query)).await
    }

    pub async fn get_skill(&self, slug: &str) -> Result<RegistrySkillMetadata> {
        self.get_json(&format!("/api/registry/skills/{}", urlencoding::encode(slug))).await
    }

    pub async fn get_bundle(&self, slug: &str, version: &str) -> Result<RegistryBundle> {
        self.get_json(&format!(
            "/api/registry/skills/{}/versions/{}/bundle",
            urlencoding::encode(slug),
            urlencoding::encode(version)
        ))
        .await
    }

    pub async fn download_archive(&self, skill_id: &str) -> Result<Vec<u8>> {
        let url = format!("{}/api/skills/{}/archive", self.base_url, urlencoding::encode(skill_id));
        let response = self.http.get(&url).send().await?;
        if !response.status().is_success() {
            return Err(anyhow!("Archive download failed: {}", Self::error_detail(response).await));
        }
        Ok(response.bytes().await?.to_vec())
    }

    pub async fn publish_skill(
        &self,
        archive_path: &Path,
        slug: Option<&str>,
        title: &str,
        description: Option<&str>,
        category: Option<&str>,
        version: Option<&str>,
        tags: &[String],
    ) -> Result<PublishedSkill> {
        let token = require_token().await?;
        let url = format!("{}/api/skills/upload", self.base_url);
        let archive_bytes = fs::read(archive_path).await?;
        let file_name = archive_path
            .file_name()
            .and_then(|value| value.to_str())
            .unwrap_or("skill.zip")
            .to_string();

        let mut form = Form::new().text("title", title.to_string());
        if let Some(slug) = slug {
            form = form.text("slug", slug.to_string());
        }
        if let Some(description) = description {
            form = form.text("description", description.to_string());
        }
        if let Some(category) = category {
            form = form.text("category", category.to_string());
        }
        if let Some(version) = version {
            form = form.text("version", version.to_string());
        }
        if !tags.is_empty() {
            form = form.text("tags", tags.join(","));
        }
        form = form.part(
            "archive",
            Part::bytes(archive_bytes)
                .file_name(file_name)
                .mime_str("application/zip")?,
        );

        let response = self
            .http
            .post(&url)
            .bearer_auth(token)
            .multipart(form)
            .send()
            .await?;
        if !response.status().is_success() {
            return Err(anyhow!("Publish failed: {}", Self::error_detail(response).await));
        }
        let body: PublishResponse = response.json().await?;
        Ok(body.skill)
    }
}

/// Build the `GET /api/skills?...` path, skipping empty optional filters.
fn list_skills_path(query: &SkillListQuery) -> String {
    let mut pairs: Vec<String> = Vec::new();
    let mut push = |key: &str, value: &str| {
        let value = value.trim();
        if !value.is_empty() {
            pairs.push(format!("{key}={}", urlencoding::encode(value)));
        }
    };
    if let Some(search) = &query.search {
        push("search", search);
    }
    if let Some(category) = &query.category {
        push("category", category);
    }
    if let Some(sort_by) = &query.sort_by {
        push("sort_by", sort_by);
    }
    pairs.push(format!("page={}", query.page.max(1)));
    pairs.push(format!("page_size={}", query.page_size.max(1)));
    format!("/api/skills?{}", pairs.join("&"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn list_skills_path_encodes_filters() {
        let query = SkillListQuery {
            search: Some("代码 审查".to_string()),
            category: Some("dev tools".to_string()),
            sort_by: Some("download_count".to_string()),
            page: 2,
            page_size: 10,
        };
        let path = list_skills_path(&query);
        assert!(path.starts_with("/api/skills?"), "{path}");
        assert!(path.contains("search=%E4%BB%A3%E7%A0%81%20%E5%AE%A1%E6%9F%A5"), "{path}");
        assert!(path.contains("category=dev%20tools"), "{path}");
        assert!(path.contains("sort_by=download_count"), "{path}");
        assert!(path.contains("page=2"), "{path}");
        assert!(path.contains("page_size=10"), "{path}");
    }

    #[test]
    fn list_skills_path_omits_empty_filters_and_clamps_page() {
        let query = SkillListQuery {
            search: Some("   ".to_string()),
            category: None,
            sort_by: None,
            page: 0,
            page_size: 0,
        };
        assert_eq!(list_skills_path(&query), "/api/skills?page=1&page_size=1");
    }

    #[test]
    fn publish_response_unwraps_skill_detail() {
        // Shape returned by POST /api/skills/upload (SkillDetailResponse).
        let body = r#"{
            "skill": {
                "id": "d2da79d5-af2e-4afa-86fa-fe5c78717209",
                "slug": "hello-skill",
                "title": "hello-skill",
                "description": "A minimal example skill",
                "category": null,
                "version": "1.0.0"
            },
            "favorite_count": 0,
            "versions": [],
            "package": null
        }"#;
        let parsed: PublishResponse = serde_json::from_str(body).unwrap();
        assert_eq!(parsed.skill.slug, "hello-skill");
        assert_eq!(parsed.skill.version, "1.0.0");
    }
}
