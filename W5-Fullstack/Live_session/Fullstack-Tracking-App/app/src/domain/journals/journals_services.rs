use leptos::prelude::*;
use serde::{Deserialize, Serialize};
use time::{Date, OffsetDateTime};
use validator::Validate;

use crate::utils::types::unid::Unid;

use super::pk::{JournalTagsPk, JournalsPk};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MonthlyJournalStatsDto {
    pub month: String,
    pub avg_mood: f64,
    pub entry_count: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "ssr", derive(sqlx::FromRow))]
pub struct JournalDto {
    pub unid: Unid<JournalsPk>,
    pub entry_date: Date,
    pub content: String,
    pub mood: i32,
    pub prompt: Option<String>,
    pub attachment_url: Option<String>,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "ssr", derive(sqlx::FromRow))]
pub struct JournalTagDto {
    pub unid: Unid<JournalTagsPk>,
    pub journal_unid: Unid<JournalsPk>,
    pub tag: String,
    pub created_at: OffsetDateTime,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct JournalWithTagsDto {
    pub journal: JournalDto,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, Validate)]
pub struct JournalForm {
    #[validate(length(min = 1, message = "Content cannot be empty."))]
    pub content: String,
    #[validate(range(min = 0, max = 10, message = "Mood must be between 0 and 10."))]
    pub mood: i32,
    pub prompt: String,
    pub attachment_url: String,
    pub tags: String, // Comma-separated tags
}

/* ========================================================== */
/*                     ✨ FUNCTIONS ✨                        */
/* ========================================================== */

#[server(GetJournals)]
pub async fn get_journals() -> Result<Vec<JournalWithTagsDto>, ServerFnError> {
    use crate::{common::app_state::use_app_state, domain::journals::journals_db::JournalsDb};

    let app_state = use_app_state()?;

    let journals = JournalsDb::get_all_with_tags(&app_state.pool)
        .await
        .map_err(ServerFnError::new)?;

    Ok(journals)
}

#[server(GetJournalByDate)]
pub async fn get_journal_by_date(date: Date) -> Result<Option<JournalWithTagsDto>, ServerFnError> {
    use crate::{common::app_state::use_app_state, domain::journals::journals_db::JournalsDb};

    let app_state = use_app_state()?;

    let journal = JournalsDb::get_by_date_with_tags(&app_state.pool, date)
        .await
        .map_err(ServerFnError::new)?;

    Ok(journal)
}

/* ========================================================== */
/*                     ✨ FUNCTIONS ✨                        */
/* ========================================================== */

#[server(AddJournal)]
pub async fn add_journal(input: JournalForm) -> Result<JournalWithTagsDto, ServerFnError> {
    use crate::{common::app_state::use_app_state, domain::journals::journals_db::JournalsDb};

    // Validate on backend
    input
        .validate()
        .map_err(|err| ServerFnError::new(format!("Validation error: {err}")))?;

    let app_state = use_app_state()?;

    let prompt = if input.prompt.is_empty() {
        None
    } else {
        Some(input.prompt)
    };

    let attachment_url = if input.attachment_url.is_empty() {
        None
    } else {
        Some(input.attachment_url)
    };

    // Parse tags from comma-separated string
    let tags: Vec<String> = input
        .tags
        .split(',')
        .map(|s| s.trim().to_lowercase())
        .filter(|s| !s.is_empty())
        .collect();

    let journal = JournalsDb::add_with_tags(
        &app_state.pool,
        input.content,
        input.mood,
        prompt,
        attachment_url,
        tags.clone(),
    )
    .await
    .map_err(ServerFnError::new)?;

    Ok(JournalWithTagsDto { journal, tags })
}

#[server(DeleteJournal)]
pub async fn delete_journal(unid: Unid<JournalsPk>) -> Result<Unid<JournalsPk>, ServerFnError> {
    use crate::{common::app_state::use_app_state, domain::journals::journals_db::JournalsDb};

    let app_state = use_app_state()?;

    let journal_unid = JournalsDb::delete(&app_state.pool, unid)
        .await
        .map_err(ServerFnError::new)?;

    Ok(journal_unid)
}

#[server(GetMonthlyJournalStats)]
pub async fn get_monthly_journal_stats(year: i32) -> Result<Vec<MonthlyJournalStatsDto>, ServerFnError> {
    use crate::{common::app_state::use_app_state, domain::journals::journals_db::JournalsDb};

    let app_state = use_app_state()?;

    let stats = JournalsDb::get_monthly_stats(&app_state.pool, year)
        .await
        .map_err(ServerFnError::new)?;

    Ok(stats)
}
