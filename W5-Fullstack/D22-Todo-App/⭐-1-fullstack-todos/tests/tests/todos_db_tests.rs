mod helper;

use std::sync::LazyLock;

use app::domain::todos::pk::TodosPk;
use app::domain::todos::todos_db::TodosDb;
use app::utils::types::unid::Unid;
use helper::tracing::TRACING;
use sqlx::PgPool;

/* ========================================================== */
/*                     ✨ GET ALL ✨                          */
/* ========================================================== */

#[sqlx::test(migrations = "../migrations")]
async fn test_get_all_todos_with_seed_data(pool: PgPool) -> sqlx::Result<()> {
    LazyLock::force(&TRACING);

    let todos = TodosDb::get_all(&pool).await?;

    // Migration seeds 5 todos
    assert_eq!(todos.len(), 5);
    assert!(todos.iter().any(|t| t.name == "Laptop Computer"));
    assert!(todos.iter().any(|t| t.name == "Coffee Mug"));
    assert!(todos.iter().any(|t| t.name == "Smartphone"));
    assert!(todos.iter().any(|t| t.name == "Houseplant"));
    assert!(todos.iter().any(|t| t.name == "Notebook"));

    Ok(())
}

/* ========================================================== */
/*                       ✨ ADD ✨                            */
/* ========================================================== */

#[sqlx::test(migrations = "../migrations")]
async fn test_add_todo_success(pool: PgPool) -> sqlx::Result<()> {
    LazyLock::force(&TRACING);

    let name = "New Test Todo".to_string();
    let todo = TodosDb::add(&pool, name.clone()).await?;

    assert_eq!(todo.name, name);
    assert!(!todo.unid.is_nil());

    // Verify it was actually added
    let todos = TodosDb::get_all(&pool).await?;
    assert_eq!(todos.len(), 6); // 5 seed + 1 new

    Ok(())
}

#[sqlx::test(migrations = "../migrations")]
async fn test_add_multiple_todos(pool: PgPool) -> sqlx::Result<()> {
    LazyLock::force(&TRACING);

    let todo1 = TodosDb::add(&pool, "First Todo".to_string()).await?;
    let todo2 = TodosDb::add(&pool, "Second Todo".to_string()).await?;
    let todo3 = TodosDb::add(&pool, "Third Todo".to_string()).await?;

    assert_ne!(todo1.unid, todo2.unid);
    assert_ne!(todo2.unid, todo3.unid);
    assert_ne!(todo1.unid, todo3.unid);

    let todos = TodosDb::get_all(&pool).await?;
    assert_eq!(todos.len(), 8); // 5 seed + 3 new

    Ok(())
}

/* ========================================================== */
/*                     ✨ DELETE ✨                           */
/* ========================================================== */

#[sqlx::test(migrations = "../migrations")]
async fn test_delete_todo_success(pool: PgPool) -> sqlx::Result<()> {
    LazyLock::force(&TRACING);

    // First add a todo
    let todo = TodosDb::add(&pool, "Todo to Delete".to_string()).await?;
    let todos_before = TodosDb::get_all(&pool).await?;
    assert_eq!(todos_before.len(), 6);

    // Delete it
    let deleted_unid = TodosDb::delete(&pool, todo.unid).await?;
    assert_eq!(deleted_unid, todo.unid);

    // Verify it was deleted
    let todos_after = TodosDb::get_all(&pool).await?;
    assert_eq!(todos_after.len(), 5);
    assert!(!todos_after.iter().any(|t| t.unid == todo.unid));

    Ok(())
}

#[sqlx::test(migrations = "../migrations")]
async fn test_delete_todo_not_found(pool: PgPool) -> sqlx::Result<()> {
    LazyLock::force(&TRACING);

    let fake_unid: Unid<TodosPk> = Unid::new();
    let result = TodosDb::delete(&pool, fake_unid).await;

    assert!(result.is_err());

    Ok(())
}

/* ========================================================== */
/*              ✨ INTEGRATION FLOW TESTS ✨                  */
/* ========================================================== */

#[sqlx::test(migrations = "../migrations")]
async fn test_full_crud_flow(pool: PgPool) -> sqlx::Result<()> {
    LazyLock::force(&TRACING);

    // 1. Get initial count
    let initial_todos = TodosDb::get_all(&pool).await?;
    let initial_count = initial_todos.len();

    // 2. Add a new todo
    let new_todo = TodosDb::add(&pool, "CRUD Test Todo".to_string()).await?;
    assert_eq!(new_todo.name, "CRUD Test Todo");

    // 3. Verify it exists
    let todos_after_add = TodosDb::get_all(&pool).await?;
    assert_eq!(todos_after_add.len(), initial_count + 1);
    assert!(todos_after_add.iter().any(|t| t.unid == new_todo.unid));

    // 4. Delete the todo
    let deleted_unid = TodosDb::delete(&pool, new_todo.unid).await?;
    assert_eq!(deleted_unid, new_todo.unid);

    // 5. Verify it's gone
    let todos_after_delete = TodosDb::get_all(&pool).await?;
    assert_eq!(todos_after_delete.len(), initial_count);
    assert!(!todos_after_delete.iter().any(|t| t.unid == new_todo.unid));

    Ok(())
}

#[sqlx::test(migrations = "../migrations")]
async fn test_todo_timestamps(pool: PgPool) -> sqlx::Result<()> {
    LazyLock::force(&TRACING);

    let todo = TodosDb::add(&pool, "Timestamp Test".to_string()).await?;

    // created_at and updated_at should be set
    assert!(todo.created_at <= todo.updated_at);

    Ok(())
}
