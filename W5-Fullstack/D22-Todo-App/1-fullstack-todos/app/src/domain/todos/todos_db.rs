use sqlx::{PgPool, query_as};

use super::pk::TodosPk;
use super::todos_services::TodoDto;
use crate::utils::types::unid::Unid;

pub struct TodosDb {}

/* ========================================================== */
/*                     ✨ FUNCTIONS ✨                        */
/* ========================================================== */

impl TodosDb {
    pub async fn get_all(_pool: &PgPool) -> Result<Vec<TodoDto>, sqlx::Error> {
        // TODO: Implement get_all using query_as! macro
        // TODO: SELECT unid, name, created_at, updated_at FROM todos
        // TODO: Use .fetch_all(pool).await
        todo!();
    }

    pub async fn add(_pool: &PgPool, _name: String) -> Result<TodoDto, sqlx::Error> {
        // TODO: Implement add using query_as! macro
        // TODO: INSERT INTO todos (name) VALUES ($1)
        // TODO: RETURNING unid, name, created_at, updated_at
        // TODO: Use .fetch_one(pool).await
        todo!();
    }

    pub async fn delete(_pool: &PgPool, _unid: Unid<TodosPk>) -> Result<Unid<TodosPk>, sqlx::Error> {
        // TODO: Implement delete using sqlx::query! macro
        // TODO: DELETE FROM todos WHERE unid = $1
        // TODO: RETURNING unid
        // TODO: Use .fetch_one(pool).await?
        // TODO: Convert result.unid to Unid<TodosPk> using .into() and return Ok
        todo!();
    }
}
