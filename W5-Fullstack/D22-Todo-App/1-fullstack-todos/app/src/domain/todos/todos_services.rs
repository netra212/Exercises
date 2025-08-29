use leptos::prelude::*;
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

use crate::{domain::todos::pk::TodosPk, utils::types::unid::Unid};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "ssr", derive(sqlx::FromRow))]
pub struct TodoDto {
    pub unid: Unid<TodosPk>,
    pub name: String,
    pub created_at: OffsetDateTime,
    pub updated_at: OffsetDateTime,
}

/* ========================================================== */
/*                     ✨ FUNCTIONS ✨                        */
/* ========================================================== */

#[server(GetTodos)]
pub async fn get_todos() -> Result<Vec<TodoDto>, ServerFnError> {
    use crate::{common::app_state::use_app_state, domain::todos::todos_db::TodosDb};

    // TODO: Get app_state using use_app_state()?

    // TODO: Call TodosDb::get_all(&app_state.pool).await
    // TODO: Use .map_err(ServerFnError::new)? to handle errors

    // TODO: Return Ok(todos)
    todo!();
}

/* ========================================================== */
/*                     ✨ FUNCTIONS ✨                        */
/* ========================================================== */

#[server(AddTodo)]
pub async fn add_todo(name: String) -> Result<TodoDto, ServerFnError> {
    use crate::{common::app_state::use_app_state, domain::todos::todos_db::TodosDb};

    let _ = name; // Prevent unused variable warning

    // TODO: Get app_state using use_app_state()?

    // TODO: Call TodosDb::add(&app_state.pool, name).await
    // TODO: Use .map_err(ServerFnError::new)? to handle errors

    // TODO: Return Ok(todo)
    todo!();
}

#[server(DeleteTodo)]
pub async fn delete_todo(unid: Unid<TodosPk>) -> Result<Unid<TodosPk>, ServerFnError> {
    use crate::{common::app_state::use_app_state, domain::todos::todos_db::TodosDb};

    let _ = unid; // Prevent unused variable warning

    // TODO: Get app_state using use_app_state()?

    // TODO: Call TodosDb::delete(&app_state.pool, unid).await
    // TODO: Use .map_err(ServerFnError::new)? to handle errors

    // TODO: Return Ok(todo_unid)
    todo!();
}
