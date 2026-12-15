use anyhow::{anyhow, Result};
use clap::Args;

use crate::api::types::SkillListQuery;
use crate::commands::list::fetch_and_print;

#[derive(Debug, Args)]
pub struct SearchCommand {
    /// Keyword matched against skill title, description and content
    pub keyword: String,
    /// Page number (starting at 1)
    #[arg(long, default_value_t = 1)]
    pub page: u64,
    /// Number of skills per page
    #[arg(long, default_value_t = 20)]
    pub page_size: u64,
    /// Only show skills in this category
    #[arg(long)]
    pub category: Option<String>,
}

impl SearchCommand {
    pub async fn run(self) -> Result<()> {
        let keyword = self.keyword.trim().to_string();
        if keyword.is_empty() {
            return Err(anyhow!("Keyword must not be empty"));
        }
        let query = SkillListQuery {
            search: Some(keyword.clone()),
            category: self.category,
            sort_by: None,
            page: self.page,
            page_size: self.page_size,
        };
        let empty_message = format!("未找到与 \"{keyword}\" 相关的技能。");
        fetch_and_print(query, &empty_message).await
    }
}
