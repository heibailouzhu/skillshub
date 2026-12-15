use anyhow::{anyhow, Result};
use clap::Args;

use crate::api::client::SkillShubClient;
use crate::api::types::{SkillListItem, SkillListQuery, SkillListResponse};
use crate::config::load_config;

/// Sort fields accepted by the backend list endpoint.
pub const SORT_FIELDS: [&str; 6] = [
    "created_at",
    "download_count",
    "rating_avg",
    "favorite_count",
    "title",
    "category",
];

const MAX_TITLE_CHARS: usize = 40;

#[derive(Debug, Args)]
pub struct ListCommand {
    /// Page number (starting at 1)
    #[arg(long, default_value_t = 1)]
    pub page: u64,
    /// Number of skills per page
    #[arg(long, default_value_t = 20)]
    pub page_size: u64,
    /// Only show skills in this category
    #[arg(long)]
    pub category: Option<String>,
    /// Sort field: created_at, download_count, rating_avg, favorite_count, title, category
    #[arg(long)]
    pub sort: Option<String>,
}

impl ListCommand {
    pub async fn run(self) -> Result<()> {
        let sort_by = validate_sort(self.sort.as_deref())?;
        let query = SkillListQuery {
            search: None,
            category: self.category,
            sort_by,
            page: self.page,
            page_size: self.page_size,
        };
        fetch_and_print(query, "暂无技能。发布第一个技能：skhub publish <zip> --title \"My Skill\"").await
    }
}

/// Shared by `list` and `search`: query the public list endpoint and print.
pub async fn fetch_and_print(query: SkillListQuery, empty_message: &str) -> Result<()> {
    let config = load_config().await?;
    let repository = config
        .active_repository
        .unwrap_or_else(|| crate::config::DEFAULT_REPOSITORY.to_string());
    let client = SkillShubClient::new(&repository)?;
    let response = client.list_skills(&query).await?;
    println!("{}", render_skill_list(&response, empty_message));
    Ok(())
}

pub fn validate_sort(sort: Option<&str>) -> Result<Option<String>> {
    match sort.map(str::trim).filter(|value| !value.is_empty()) {
        None => Ok(None),
        Some(value) if SORT_FIELDS.contains(&value) => Ok(Some(value.to_string())),
        Some(value) => Err(anyhow!(
            "Unknown sort field \"{value}\". Expected one of: {}",
            SORT_FIELDS.join(", ")
        )),
    }
}

/// Render one page of skills: one line per skill plus a summary line.
/// Returns `empty_message` when there is nothing to show.
pub fn render_skill_list(response: &SkillListResponse, empty_message: &str) -> String {
    if response.skills.is_empty() {
        return empty_message.to_string();
    }
    let mut lines: Vec<String> = response.skills.iter().map(format_skill_row).collect();
    let mut summary = format!("共 {} 个，第 {} 页", response.total, response.page.max(1));
    if response.page_size > 0 && response.page * response.page_size < response.total {
        summary.push_str(&format!("（下一页：--page {}）", response.page + 1));
    }
    lines.push(summary);
    lines.join("\n")
}

fn format_skill_row(skill: &SkillListItem) -> String {
    format!(
        "{}  {}  [{}]  {}  downloads {}  rating {}",
        skill.slug,
        truncate_chars(&skill.title, MAX_TITLE_CHARS),
        skill.category.as_deref().filter(|v| !v.trim().is_empty()).unwrap_or("-"),
        format_version(&skill.version),
        skill.download_count,
        format_rating(skill.rating_avg),
    )
}

/// Truncate by character count (never splits a multi-byte character).
pub fn truncate_chars(text: &str, max_chars: usize) -> String {
    if max_chars == 0 {
        return String::new();
    }
    if text.chars().count() <= max_chars {
        return text.to_string();
    }
    let mut truncated: String = text.chars().take(max_chars - 1).collect();
    truncated.push('…');
    truncated
}

fn format_version(version: &str) -> String {
    let version = version.trim();
    if version.is_empty() {
        "-".to_string()
    } else if version.starts_with('v') || version.starts_with('V') {
        version.to_string()
    } else {
        format!("v{version}")
    }
}

fn format_rating(rating_avg: f64) -> String {
    if rating_avg > 0.0 {
        format!("{rating_avg:.1}")
    } else {
        "-".to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_skill() -> SkillListItem {
        SkillListItem {
            id: "00000000-0000-0000-0000-000000000001".to_string(),
            slug: "hello-skill".to_string(),
            title: "Hello Skill".to_string(),
            description: None,
            author_username: Some("alice".to_string()),
            category: Some("dev".to_string()),
            version: "1.0.0".to_string(),
            download_count: 42,
            rating_avg: 4.5,
            favorite_count: 3,
            created_at: None,
        }
    }

    #[test]
    fn truncate_chars_counts_characters_not_bytes() {
        assert_eq!(truncate_chars("短标题", 40), "短标题");
        assert_eq!(truncate_chars("代码审查助手工具集", 4), "代码审…");
        assert_eq!(truncate_chars("abcdef", 6), "abcdef");
        assert_eq!(truncate_chars("abcdef", 0), "");
    }

    #[test]
    fn render_skill_list_shows_rows_and_summary() {
        let response = SkillListResponse {
            skills: vec![sample_skill()],
            total: 42,
            page: 1,
            page_size: 20,
        };
        let rendered = render_skill_list(&response, "empty");
        assert!(rendered.contains("hello-skill"), "{rendered}");
        assert!(rendered.contains("Hello Skill"), "{rendered}");
        assert!(rendered.contains("[dev]"), "{rendered}");
        assert!(rendered.contains("v1.0.0"), "{rendered}");
        assert!(rendered.contains("downloads 42"), "{rendered}");
        assert!(rendered.contains("rating 4.5"), "{rendered}");
        assert!(rendered.contains("共 42 个，第 1 页"), "{rendered}");
        assert!(rendered.contains("--page 2"), "{rendered}");
    }

    #[test]
    fn render_skill_list_empty_uses_friendly_message() {
        let response = SkillListResponse {
            skills: vec![],
            total: 0,
            page: 1,
            page_size: 20,
        };
        assert_eq!(render_skill_list(&response, "暂无技能。"), "暂无技能。");
    }

    #[test]
    fn row_handles_missing_category_version_and_rating() {
        let mut skill = sample_skill();
        skill.category = None;
        skill.version = String::new();
        skill.rating_avg = 0.0;
        let row = format_skill_row(&skill);
        assert!(row.contains("[-]"), "{row}");
        assert!(row.contains("rating -"), "{row}");
    }

    #[test]
    fn validate_sort_accepts_known_fields_and_rejects_unknown() {
        assert_eq!(validate_sort(None).unwrap(), None);
        assert_eq!(
            validate_sort(Some("download_count")).unwrap().as_deref(),
            Some("download_count")
        );
        assert!(validate_sort(Some("bogus")).is_err());
    }

    #[test]
    fn rating_avg_accepts_number_and_numeric_string() {
        let from_number: SkillListResponse = serde_json::from_str(
            r#"{"skills":[{"slug":"a","title":"A","version":"1.0.0","rating_avg":4.5}],"total":1,"page":1,"page_size":20}"#,
        )
        .unwrap();
        assert_eq!(from_number.skills[0].rating_avg, 4.5);

        let from_string: SkillListResponse = serde_json::from_str(
            r#"{"skills":[{"slug":"a","title":"A","version":"1.0.0","rating_avg":"3.25"}],"total":1,"page":1,"page_size":20}"#,
        )
        .unwrap();
        assert_eq!(from_string.skills[0].rating_avg, 3.25);
    }
}
