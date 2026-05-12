use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::{json, Value};
use sqlx::PgPool;
use tower::ServiceExt;
use W3_D12_axum_sqlx_todos_sqlx_postgres::app_state::AppState;
use W3_D12_axum_sqlx_todos_sqlx_postgres::domain::book::book::Book;
use W3_D12_axum_sqlx_todos_sqlx_postgres::domain::book::routes::books_routes;

// #[sqlx::test] injects a fresh, isolated Postgres database for each test.
// Migrations run automatically. The database is dropped when the test ends.
// Your local dev database is never touched.
fn create_test_app(pool: PgPool) -> Router {
    let app_state = AppState { pool };

    Router::new()
        .merge(books_routes())
        .with_state(app_state)
}

async fn send_request(app: Router, request: Request<Body>) -> (StatusCode, String) {
    let response = app.oneshot(request).await.expect("Failed to send request");
    let status = response.status();
    let body = response.into_body().collect().await.expect("Failed to collect body").to_bytes();
    let body_str = String::from_utf8(body.to_vec()).expect("Failed to parse body as UTF-8");
    (status, body_str)
}

/* ========================================================== */
/*                      ✨ GET /books ✨                      */
/* ========================================================== */

#[sqlx::test(migrations = "./migrations")]
async fn test_get_all_books(pool: PgPool) {
    let app = create_test_app(pool);

    let request = Request::builder()
        .uri("/books")
        .body(Body::empty())
        .expect("Failed to build request");

    let (status, body) = send_request(app, request).await;

    assert_eq!(status, StatusCode::OK);
    let books: Vec<Book> = serde_json::from_str(&body).expect("Failed to parse books");
    // Should have at least the 3 seed books from migration
    assert!(books.len() >= 3);
}

/* ========================================================== */
/*                    ✨ GET /books/:id ✨                    */
/* ========================================================== */

#[sqlx::test(migrations = "./migrations")]
async fn test_get_book_by_id_success(pool: PgPool) {
    let app = create_test_app(pool);

    // First create a book to ensure we have a valid ID
    let create_request = Request::builder()
        .method("POST")
        .uri("/books")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "title": "Get By ID Test",
                "author": "Test Author",
                "year": 2024
            })
            .to_string(),
        ))
        .expect("Failed to build request");

    let (_, create_body) = send_request(app.clone(), create_request).await;
    let created_book: Book = serde_json::from_str(&create_body).expect("Failed to parse book");

    // Now get that specific book by ID
    let request = Request::builder()
        .uri(&format!("/books/{}", created_book.id))
        .body(Body::empty())
        .expect("Failed to build request");

    let (status, body) = send_request(app, request).await;

    assert_eq!(status, StatusCode::OK);
    let book: Book = serde_json::from_str(&body).expect("Failed to parse book");
    assert_eq!(book.id, created_book.id);
    assert_eq!(book.title, "Get By ID Test");
}

#[sqlx::test(migrations = "./migrations")]
async fn test_get_book_by_id_not_found(pool: PgPool) {
    let app = create_test_app(pool);

    let request = Request::builder()
        .uri("/books/999999")
        .body(Body::empty())
        .expect("Failed to build request");

    let (status, body) = send_request(app, request).await;

    assert_eq!(status, StatusCode::NOT_FOUND);
    let error: Value = serde_json::from_str(&body).expect("Failed to parse error");
    assert!(error["error"].as_str().expect("Error field missing").contains("not found"));
}

/* ========================================================== */
/*                     ✨ POST /books ✨                      */
/* ========================================================== */

#[sqlx::test(migrations = "./migrations")]
async fn test_create_book_success(pool: PgPool) {
    let app = create_test_app(pool);

    let request = Request::builder()
        .method("POST")
        .uri("/books")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "title": "Test Book",
                "author": "Test Author",
                "year": 2024
            })
            .to_string(),
        ))
        .expect("Failed to build request");

    let (status, body) = send_request(app, request).await;

    assert_eq!(status, StatusCode::CREATED);
    let book: Book = serde_json::from_str(&body).expect("Failed to parse book");
    assert_eq!(book.title, "Test Book");
    assert_eq!(book.author, "Test Author");
    assert_eq!(book.year, 2024);
}

/* ========================================================== */
/*                   ✨ PATCH /books/:id ✨                   */
/* ========================================================== */

#[sqlx::test(migrations = "./migrations")]
async fn test_update_book_success(pool: PgPool) {
    let app = create_test_app(pool);

    // First create a book
    let create_request = Request::builder()
        .method("POST")
        .uri("/books")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "title": "Original Title",
                "author": "Original Author",
                "year": 2020
            })
            .to_string(),
        ))
        .expect("Failed to build request");

    let (_, body) = send_request(app.clone(), create_request).await;
    let created_book: Book = serde_json::from_str(&body).expect("Failed to parse book");

    // Now update it
    let update_request = Request::builder()
        .method("PATCH")
        .uri(&format!("/books/{}", created_book.id))
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "title": "Updated Title",
                "year": 2023
            })
            .to_string(),
        ))
        .expect("Failed to build request");

    let (status, body) = send_request(app, update_request).await;

    assert_eq!(status, StatusCode::OK);
    let updated_book: Book = serde_json::from_str(&body).expect("Failed to parse book");
    assert_eq!(updated_book.id, created_book.id);
    assert_eq!(updated_book.title, "Updated Title");
    assert_eq!(updated_book.author, "Original Author"); // Should remain unchanged
    assert_eq!(updated_book.year, 2023);
}

#[sqlx::test(migrations = "./migrations")]
async fn test_update_book_not_found(pool: PgPool) {
    let app = create_test_app(pool);

    let request = Request::builder()
        .method("PATCH")
        .uri("/books/999999")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "title": "Updated Title"
            })
            .to_string(),
        ))
        .expect("Failed to build request");

    let (status, body) = send_request(app, request).await;

    assert_eq!(status, StatusCode::NOT_FOUND);
    let error: Value = serde_json::from_str(&body).expect("Failed to parse error");
    assert!(error["error"].as_str().expect("Error field missing").contains("not found"));
}

/* ========================================================== */
/*                  ✨ DELETE /books/:id ✨                   */
/* ========================================================== */

#[sqlx::test(migrations = "./migrations")]
async fn test_delete_book_success(pool: PgPool) {
    let app = create_test_app(pool);

    // First create a book
    let create_request = Request::builder()
        .method("POST")
        .uri("/books")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "title": "To Be Deleted",
                "author": "Delete Author",
                "year": 2020
            })
            .to_string(),
        ))
        .expect("Failed to build request");

    let (_, body) = send_request(app.clone(), create_request).await;
    let created_book: Book = serde_json::from_str(&body).expect("Failed to parse book");

    // Now delete it
    let delete_request = Request::builder()
        .method("DELETE")
        .uri(&format!("/books/{}", created_book.id))
        .body(Body::empty())
        .expect("Failed to build request");

    let (status, body) = send_request(app.clone(), delete_request).await;

    assert_eq!(status, StatusCode::OK);
    let result: Value = serde_json::from_str(&body).expect("Failed to parse result");
    assert_eq!(result["id"].as_i64().expect("ID field missing"), created_book.id as i64);

    // Verify it's actually deleted
    let get_request = Request::builder()
        .uri(&format!("/books/{}", created_book.id))
        .body(Body::empty())
        .expect("Failed to build request");

    let (status, _) = send_request(app, get_request).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrations = "./migrations")]
async fn test_delete_book_not_found(pool: PgPool) {
    let app = create_test_app(pool);

    let request = Request::builder()
        .method("DELETE")
        .uri("/books/999999")
        .body(Body::empty())
        .expect("Failed to build request");

    let (status, body) = send_request(app, request).await;

    assert_eq!(status, StatusCode::NOT_FOUND);
    let error: Value = serde_json::from_str(&body).expect("Failed to parse error");
    assert!(error["error"].as_str().expect("Error field missing").contains("not found"));
}

/* ========================================================== */
/*              ✨ INTEGRATION FLOW TESTS ✨                 */
/* ========================================================== */

#[sqlx::test(migrations = "./migrations")]
async fn test_full_crud_flow(pool: PgPool) {
    let app = create_test_app(pool);

    // 1. CREATE a new book
    let create_request = Request::builder()
        .method("POST")
        .uri("/books")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "title": "CRUD Test Book",
                "author": "CRUD Test Author",
                "year": 2024
            })
            .to_string(),
        ))
        .expect("Failed to build request");

    let (create_status, create_body) = send_request(app.clone(), create_request).await;
    assert_eq!(create_status, StatusCode::CREATED);
    let created_book: Book = serde_json::from_str(&create_body).expect("Failed to parse book");
    assert_eq!(created_book.title, "CRUD Test Book");

    // 2. READ the created book
    let read_request = Request::builder()
        .uri(&format!("/books/{}", created_book.id))
        .body(Body::empty())
        .expect("Failed to build request");

    let (read_status, read_body) = send_request(app.clone(), read_request).await;
    assert_eq!(read_status, StatusCode::OK);
    let read_book: Book = serde_json::from_str(&read_body).expect("Failed to parse book");
    assert_eq!(read_book.id, created_book.id);
    assert_eq!(read_book.title, "CRUD Test Book");

    // 3. UPDATE the book
    let update_request = Request::builder()
        .method("PATCH")
        .uri(&format!("/books/{}", created_book.id))
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "title": "CRUD Updated Book"
            })
            .to_string(),
        ))
        .expect("Failed to build request");

    let (update_status, update_body) = send_request(app.clone(), update_request).await;
    assert_eq!(update_status, StatusCode::OK);
    let updated_book: Book = serde_json::from_str(&update_body).expect("Failed to parse book");
    assert_eq!(updated_book.title, "CRUD Updated Book");
    assert_eq!(updated_book.author, "CRUD Test Author"); // Should remain unchanged

    // 4. DELETE the book
    let delete_request = Request::builder()
        .method("DELETE")
        .uri(&format!("/books/{}", created_book.id))
        .body(Body::empty())
        .expect("Failed to build request");

    let (delete_status, _) = send_request(app.clone(), delete_request).await;
    assert_eq!(delete_status, StatusCode::OK);

    // 5. VERIFY it's deleted
    let verify_request = Request::builder()
        .uri(&format!("/books/{}", created_book.id))
        .body(Body::empty())
        .expect("Failed to build request");

    let (verify_status, _) = send_request(app, verify_request).await;
    assert_eq!(verify_status, StatusCode::NOT_FOUND);
}
