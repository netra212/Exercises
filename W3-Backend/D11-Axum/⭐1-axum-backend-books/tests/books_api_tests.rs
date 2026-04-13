use axum::Router;
use axum::body::Body;
use axum::error_handling::HandleErrorLayer;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::{json, Value};
use std::time::Duration;
use tower::ServiceBuilder;
use tower::ServiceExt;
use W3_D11_02_axum_backend_books::domain::book::book::Book;
use W3_D11_02_axum_backend_books::domain::book::routes::books_routes;
use W3_D11_02_axum_backend_books::utils::db::DbArcRwLock;
use W3_D11_02_axum_backend_books::utils::handle_timeout_error::handle_timeout_error;

fn create_test_app() -> Router {
    let db = DbArcRwLock::default();

    Router::new()
        .merge(books_routes())
        .layer(
            ServiceBuilder::new()
                .layer(HandleErrorLayer::new(handle_timeout_error))
                .timeout(Duration::from_secs(10))
                .into_inner(),
        )
        .with_state(db)
}

async fn send_request(app: Router, request: Request<Body>) -> (StatusCode, String) {
    let response = app.oneshot(request).await.unwrap();
    let status = response.status();
    let body = response.into_body().collect().await.unwrap().to_bytes();
    let body_str = String::from_utf8(body.to_vec()).unwrap();
    (status, body_str)
}

/* ========================================================== */
/*                      ✨ GET /books ✨                      */
/* ========================================================== */

#[tokio::test]
async fn test_get_all_books_empty() {
    let app = create_test_app();

    let request = Request::builder()
        .uri("/books")
        .body(Body::empty())
        .unwrap();

    let (status, body) = send_request(app, request).await;

    assert_eq!(status, StatusCode::OK);
    let books: Vec<Book> = serde_json::from_str(&body).unwrap();
    assert_eq!(books.len(), 0);
}

/* ========================================================== */
/*                    ✨ GET /books/:id ✨                    */
/* ========================================================== */

#[tokio::test]
async fn test_get_book_by_id_not_found() {
    let app = create_test_app();

    let request = Request::builder()
        .uri("/books/999")
        .body(Body::empty())
        .unwrap();

    let (status, body) = send_request(app, request).await;

    assert_eq!(status, StatusCode::NOT_FOUND);
    let error: Value = serde_json::from_str(&body).unwrap();
    assert!(error["error"].as_str().unwrap().contains("not found"));
}

/* ========================================================== */
/*                     ✨ POST /books ✨                      */
/* ========================================================== */

#[tokio::test]
async fn test_create_book_success() {
    let app = create_test_app();

    let request = Request::builder()
        .method("POST")
        .uri("/books")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "title": "The Great Gatsby",
                "author": "F. Scott Fitzgerald",
                "year": 1925
            })
            .to_string(),
        ))
        .unwrap();

    let (status, body) = send_request(app, request).await;

    assert_eq!(status, StatusCode::CREATED);
    let book: Book = serde_json::from_str(&body).unwrap();
    assert_eq!(book.id, 1);
    assert_eq!(book.title, "The Great Gatsby");
    assert_eq!(book.author, "F. Scott Fitzgerald");
    assert_eq!(book.year, 1925);
}

/* ========================================================== */
/*                   ✨ PATCH /books/:id ✨                   */
/* ========================================================== */

#[tokio::test]
async fn test_update_book_not_found() {
    let app = create_test_app();

    let request = Request::builder()
        .method("PATCH")
        .uri("/books/999")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "title": "Updated Title"
            })
            .to_string(),
        ))
        .unwrap();

    let (status, body) = send_request(app, request).await;

    assert_eq!(status, StatusCode::NOT_FOUND);
    let error: Value = serde_json::from_str(&body).unwrap();
    assert!(error["error"].as_str().unwrap().contains("not found"));
}

/* ========================================================== */
/*                  ✨ DELETE /books/:id ✨                   */
/* ========================================================== */

#[tokio::test]
async fn test_delete_book_not_found() {
    let app = create_test_app();

    let request = Request::builder()
        .method("DELETE")
        .uri("/books/999")
        .body(Body::empty())
        .unwrap();

    let (status, body) = send_request(app, request).await;

    assert_eq!(status, StatusCode::NOT_FOUND);
    let error: Value = serde_json::from_str(&body).unwrap();
    assert!(error["error"].as_str().unwrap().contains("not found"));
}

/* ========================================================== */
/*              ✨ INTEGRATION FLOW TESTS ✨                 */
/* ========================================================== */

#[tokio::test]
async fn test_create_and_read_flow() {
    // CREATE
    let app = create_test_app();
    let create_request = Request::builder()
        .method("POST")
        .uri("/books")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "title": "1984",
                "author": "George Orwell",
                "year": 1949
            })
            .to_string(),
        ))
        .unwrap();

    let response = app.oneshot(create_request).await.unwrap();
    assert_eq!(response.status(), StatusCode::CREATED);
    let body = response.into_body().collect().await.unwrap().to_bytes();
    let created_book: Book = serde_json::from_slice(&body).unwrap();
    assert_eq!(created_book.id, 1);
    assert_eq!(created_book.title, "1984");
    assert_eq!(created_book.author, "George Orwell");
    assert_eq!(created_book.year, 1949);
}

#[tokio::test]
async fn test_create_and_update_flow() {
    // CREATE then UPDATE
    let app = create_test_app();

    // First create a book
    let create_request = Request::builder()
        .method("POST")
        .uri("/books")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "title": "Original Title",
                "author": "Original Author",
                "year": 2000
            })
            .to_string(),
        ))
        .unwrap();
    app.clone().oneshot(create_request).await.unwrap();

    // Then update it
    let update_request = Request::builder()
        .method("PATCH")
        .uri("/books/1")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "title": "Updated Title",
                "year": 2023
            })
            .to_string(),
        ))
        .unwrap();
    let (status, body) = send_request(app, update_request).await;
    assert_eq!(status, StatusCode::OK);
    let updated_book: Book = serde_json::from_str(&body).unwrap();
    assert_eq!(updated_book.title, "Updated Title");
    assert_eq!(updated_book.author, "Original Author");
    assert_eq!(updated_book.year, 2023);
}

#[tokio::test]
async fn test_create_and_delete_flow() {
    // DELETE
    let app = create_test_app();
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
        .unwrap();
    app.clone().oneshot(create_request).await.unwrap();

    let delete_request = Request::builder()
        .method("DELETE")
        .uri("/books/1")
        .body(Body::empty())
        .unwrap();
    let (status, _body) = send_request(app, delete_request).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn test_get_all_books_with_multiple_books() {
    let app = create_test_app();

    // Create first book
    let create_request1 = Request::builder()
        .method("POST")
        .uri("/books")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "title": "Book One",
                "author": "Author One",
                "year": 2020
            })
            .to_string(),
        ))
        .unwrap();
    let response1 = app.clone().oneshot(create_request1).await.unwrap();
    assert_eq!(response1.status(), StatusCode::CREATED);

    // Create second book
    let create_request2 = Request::builder()
        .method("POST")
        .uri("/books")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "title": "Book Two",
                "author": "Author Two",
                "year": 2021
            })
            .to_string(),
        ))
        .unwrap();
    let response2 = app.clone().oneshot(create_request2).await.unwrap();
    assert_eq!(response2.status(), StatusCode::CREATED);

    // Get all books - should show both books
    let get_request = Request::builder()
        .uri("/books")
        .body(Body::empty())
        .unwrap();
    let (status, body) = send_request(app, get_request).await;
    assert_eq!(status, StatusCode::OK);
    let books: Vec<Book> = serde_json::from_str(&body).unwrap();
    assert_eq!(books.len(), 2);
    assert_eq!(books[0].title, "Book One");
    assert_eq!(books[1].title, "Book Two");
}
