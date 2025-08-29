use serde::Serialize;

use crate::domain::xxx_todos::todo::Todo;

#[derive(Serialize)]
pub struct TodosData {
    pub is_authenticated: bool,
    pub todos: Vec<Todo>,
}
