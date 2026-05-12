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
        // TODO: Query all todos ordered by created_at and return them
        todo!();
    }

    pub async fn add(_pool: &PgPool, _name: String) -> Result<TodoDto, sqlx::Error> {
        // TODO: Insert a new todo with the given name and return it
        todo!();
    }

    pub async fn delete(_pool: &PgPool, _unid: Unid<TodosPk>) -> Result<Unid<TodosPk>, sqlx::Error> {
        // TODO: Delete the todo by unid and return the deleted unid
        todo!();
    }
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// get_all:
//   - Look up: query_as! macro, fetch_all
//
// add:
//   - Think about how to get the inserted row back immediately
//   - Look up: INSERT ... RETURNING, fetch_one
//
// delete:
//   - Use query! (not query_as!) since you only need the unid back
//   - You'll need to convert the raw result into Unid<TodosPk>
//   - Look up: DELETE ... RETURNING, .into()
