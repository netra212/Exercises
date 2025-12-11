use sqlx::{PgPool, query_as};
use time::Date;

use super::journals_services::{JournalDto, JournalTagDto, JournalWithTagsDto, MonthlyJournalStatsDto};
use super::pk::JournalsPk;
use crate::utils::types::unid::Unid;

#[derive(sqlx::FromRow)]
struct MonthlyStatsRow {
    month: Option<String>,
    avg_mood: Option<f64>,
    entry_count: Option<i64>,
}

pub struct JournalsDb {}

/* ========================================================== */
/*                     ✨ FUNCTIONS ✨                        */
/* ========================================================== */

impl JournalsDb {
    pub async fn get_all(pool: &PgPool) -> Result<Vec<JournalDto>, sqlx::Error> {
        query_as!(
            JournalDto,
            r#"
                SELECT
                    unid,
                    entry_date,
                    content,
                    mood,
                    prompt,
                    attachment_url,
                    created_at,
                    updated_at
                FROM app_schema.journals
                ORDER BY entry_date DESC
            "#
        )
        .fetch_all(pool)
        .await
    }

    pub async fn get_all_with_tags(
        pool: &PgPool,
    ) -> Result<Vec<JournalWithTagsDto>, sqlx::Error> {
        let journals = Self::get_all(pool).await?;
        let mut result = Vec::with_capacity(journals.len());

        for journal in journals {
            let tags = Self::get_tags_for_journal(pool, journal.unid).await?;
            result.push(JournalWithTagsDto {
                journal,
                tags: tags.into_iter().map(|t| t.tag).collect(),
            });
        }

        Ok(result)
    }

    pub async fn get_by_date(pool: &PgPool, date: Date) -> Result<Option<JournalDto>, sqlx::Error> {
        query_as!(
            JournalDto,
            r#"
                SELECT
                    unid,
                    entry_date,
                    content,
                    mood,
                    prompt,
                    attachment_url,
                    created_at,
                    updated_at
                FROM app_schema.journals
                WHERE entry_date = $1
            "#,
            date
        )
        .fetch_optional(pool)
        .await
    }

    pub async fn get_by_date_with_tags(
        pool: &PgPool,
        date: Date,
    ) -> Result<Option<JournalWithTagsDto>, sqlx::Error> {
        let journal = Self::get_by_date(pool, date).await?;

        match journal {
            Some(journal) => {
                let tags = Self::get_tags_for_journal(pool, journal.unid).await?;
                Ok(Some(JournalWithTagsDto {
                    journal,
                    tags: tags.into_iter().map(|t| t.tag).collect(),
                }))
            }
            None => Ok(None),
        }
    }

    pub async fn get_tags_for_journal(
        pool: &PgPool,
        journal_unid: Unid<JournalsPk>,
    ) -> Result<Vec<JournalTagDto>, sqlx::Error> {
        query_as!(
            JournalTagDto,
            r#"
                SELECT
                    unid,
                    journal_unid,
                    tag,
                    created_at
                FROM app_schema.journal_tags
                WHERE journal_unid = $1
                ORDER BY tag
            "#,
            journal_unid.as_ref()
        )
        .fetch_all(pool)
        .await
    }

    pub async fn add(
        pool: &PgPool,
        content: String,
        mood: i32,
        prompt: Option<String>,
        attachment_url: Option<String>,
    ) -> Result<JournalDto, sqlx::Error> {
        query_as!(
            JournalDto,
            r#"
                INSERT INTO app_schema.journals (content, mood, prompt, attachment_url)
                VALUES ($1, $2, $3, $4)
                RETURNING unid, entry_date, content, mood, prompt, attachment_url, created_at, updated_at
            "#,
            content,
            mood,
            prompt,
            attachment_url
        )
        .fetch_one(pool)
        .await
    }

    pub async fn add_with_tags(
        pool: &PgPool,
        content: String,
        mood: i32,
        prompt: Option<String>,
        attachment_url: Option<String>,
        tags: Vec<String>,
    ) -> Result<JournalDto, sqlx::Error> {
        let journal = Self::add(pool, content, mood, prompt, attachment_url).await?;

        for tag in tags {
            Self::add_tag(pool, journal.unid, tag).await?;
        }

        Ok(journal)
    }

    pub async fn add_tag(
        pool: &PgPool,
        journal_unid: Unid<JournalsPk>,
        tag: String,
    ) -> Result<JournalTagDto, sqlx::Error> {
        query_as!(
            JournalTagDto,
            r#"
                INSERT INTO app_schema.journal_tags (journal_unid, tag)
                VALUES ($1, $2)
                RETURNING unid, journal_unid, tag, created_at
            "#,
            journal_unid.as_ref(),
            tag
        )
        .fetch_one(pool)
        .await
    }

    pub async fn delete(pool: &PgPool, unid: Unid<JournalsPk>) -> Result<Unid<JournalsPk>, sqlx::Error> {
        // Tags are deleted automatically via ON DELETE CASCADE
        let result = sqlx::query!(
            r#"
                DELETE FROM app_schema.journals
                WHERE unid = $1
                RETURNING unid
            "#,
            unid.as_ref()
        )
        .fetch_one(pool)
        .await?;

        Ok(result.unid.into())
    }

    pub async fn get_monthly_stats(pool: &PgPool, year: i32) -> Result<Vec<MonthlyJournalStatsDto>, sqlx::Error> {
        let rows = query_as!(
            MonthlyStatsRow,
            r#"
                SELECT
                    TO_CHAR(entry_date, 'Mon') AS month,
                    ROUND(AVG(mood)::numeric, 1)::float8 AS avg_mood,
                    COUNT(*) AS entry_count
                FROM app_schema.journals
                WHERE EXTRACT(YEAR FROM entry_date) = $1
                GROUP BY EXTRACT(MONTH FROM entry_date), TO_CHAR(entry_date, 'Mon')
                ORDER BY EXTRACT(MONTH FROM entry_date)
            "#,
            year as f64
        )
        .fetch_all(pool)
        .await?;

        let stats = rows
            .into_iter()
            .map(|row| MonthlyJournalStatsDto {
                month: row.month.unwrap_or_default(),
                avg_mood: row.avg_mood.unwrap_or(0.0),
                entry_count: row.entry_count.unwrap_or(0),
            })
            .collect();

        Ok(stats)
    }
}
