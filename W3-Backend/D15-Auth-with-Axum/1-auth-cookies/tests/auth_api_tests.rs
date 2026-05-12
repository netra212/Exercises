use axum::{Router, middleware};
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use http_body_util::BodyExt;
use serde_json::json;
use sqlx::PgPool;
use tower::ServiceExt;
use w3_d15_axum_auth::app_state::AppState;
use w3_d15_axum_auth::common::api_response::ApiResponse;
use w3_d15_axum_auth::domain::auth::dto::AuthResponse;
use w3_d15_axum_auth::domain::auth::routes::auth_routes;
use w3_d15_axum_auth::domain::auth::auth_middlewares::{authenticate, required_authentication};
use w3_d15_axum_auth::domain::xxx_books::data::BooksData;
use w3_d15_axum_auth::domain::xxx_books::routes::books_routes;
use w3_d15_axum_auth::domain::xxx_todos::data::TodosData;
use w3_d15_axum_auth::domain::xxx_todos::routes::todos_routes;
use w3_d15_axum_auth::session::Session;

// #[sqlx::test] injects a fresh, isolated Postgres database for each test.
// Migrations run automatically. The database is dropped when the test ends.
// Your local dev database is never touched.
async fn create_test_app(pool: PgPool) -> Router {
    let app_state = AppState { pool: pool.clone() };
    let session_layer = Session::init(pool).await;

    let protected_routes = Router::new()
        .merge(todos_routes())
        .merge(books_routes())
        .route_layer(middleware::from_fn(required_authentication));

    Router::new()
        .merge(auth_routes())
        .merge(protected_routes)
        .layer(middleware::from_fn(authenticate))
        .with_state(app_state)
        .layer(session_layer)
}

async fn send_request(app: Router, request: Request<Body>) -> (StatusCode, String, Vec<String>) {
    let response = app.oneshot(request).await.expect("Failed to send request");
    let status = response.status();

    // Extract cookies from Set-Cookie headers
    let cookies: Vec<String> = response
        .headers()
        .get_all(header::SET_COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .map(|s| s.to_string())
        .collect();

    let body = response.into_body().collect().await.expect("Failed to collect body").to_bytes();
    let body_str = String::from_utf8(body.to_vec()).expect("Failed to parse body as UTF-8");

    (status, body_str, cookies)
}

/* ========================================================== */
/*                  ✨ POST /signup ✨                       */
/* ========================================================== */

#[sqlx::test(migrations = "./migrations")]
async fn test_signup_success(pool: PgPool) {
    let app = create_test_app(pool).await;

    let email = format!("test_{}@example.com", uuid::Uuid::new_v4());

    let request = Request::builder()
        .method("POST")
        .uri("/signup")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "email": email,
                "password": "password123"
            })
            .to_string(),
        ))
        .expect("Failed to build request");

    let (status, body, _) = send_request(app, request).await;

    assert_eq!(status, StatusCode::CREATED);
    let response: AuthResponse = serde_json::from_str(&body).expect("Failed to parse response");
    assert!(response.success);
    assert!(!response.is_authenticated);
    assert!(response.errors.is_none());
}

#[sqlx::test(migrations = "./migrations")]
async fn test_signup_invalid_email(pool: PgPool) {
    let app = create_test_app(pool).await;

    let request = Request::builder()
        .method("POST")
        .uri("/signup")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "email": "not-an-email",
                "password": "password123"
            })
            .to_string(),
        ))
        .expect("Failed to build request");

    let (status, body, _) = send_request(app, request).await;

    assert_eq!(status, StatusCode::BAD_REQUEST);
    let response: AuthResponse = serde_json::from_str(&body).expect("Failed to parse response");
    assert!(!response.success);
    assert!(response.errors.is_some());
}

#[sqlx::test(migrations = "./migrations")]
async fn test_signup_short_password(pool: PgPool) {
    let app = create_test_app(pool).await;

    let request = Request::builder()
        .method("POST")
        .uri("/signup")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "email": "test@example.com",
                "password": "short"
            })
            .to_string(),
        ))
        .expect("Failed to build request");

    let (status, body, _) = send_request(app, request).await;

    assert_eq!(status, StatusCode::BAD_REQUEST);
    let response: AuthResponse = serde_json::from_str(&body).expect("Failed to parse response");
    assert!(!response.success);
    assert!(response.errors.is_some());
}

#[sqlx::test(migrations = "./migrations")]
async fn test_signup_duplicate_email(pool: PgPool) {
    let app = create_test_app(pool).await;

    let email = format!("duplicate_{}@example.com", uuid::Uuid::new_v4());

    // First signup - should succeed
    let request1 = Request::builder()
        .method("POST")
        .uri("/signup")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "email": email,
                "password": "password123"
            })
            .to_string(),
        ))
        .expect("Failed to build request");

    let (status1, _, _) = send_request(app.clone(), request1).await;
    assert_eq!(status1, StatusCode::CREATED);

    // Second signup with same email - should fail
    let request2 = Request::builder()
        .method("POST")
        .uri("/signup")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "email": email,
                "password": "password123"
            })
            .to_string(),
        ))
        .expect("Failed to build request");

    let (status2, body2, _) = send_request(app, request2).await;
    assert_eq!(status2, StatusCode::BAD_REQUEST);
    let response: AuthResponse = serde_json::from_str(&body2).expect("Failed to parse response");
    assert!(!response.success);
    assert!(response.errors.is_some());
}

/* ========================================================== */
/*                   ✨ GET /login ✨                        */
/* ========================================================== */

#[sqlx::test(migrations = "./migrations")]
async fn test_get_login_form(pool: PgPool) {
    let app = create_test_app(pool).await;

    let request = Request::builder()
        .uri("/login")
        .body(Body::empty())
        .expect("Failed to build request");

    let (status, body, _) = send_request(app, request).await;

    assert_eq!(status, StatusCode::OK);
    let response: AuthResponse = serde_json::from_str(&body).expect("Failed to parse response");
    assert!(response.success);
    assert!(!response.is_authenticated);
}

/* ========================================================== */
/*                  ✨ POST /login ✨                        */
/* ========================================================== */

#[sqlx::test(migrations = "./migrations")]
async fn test_login_success(pool: PgPool) {
    let app = create_test_app(pool).await;

    let email = format!("login_test_{}@example.com", uuid::Uuid::new_v4());

    // First create a user
    let signup_request = Request::builder()
        .method("POST")
        .uri("/signup")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "email": email,
                "password": "password123"
            })
            .to_string(),
        ))
        .expect("Failed to build request");

    send_request(app.clone(), signup_request).await;

    // Now login
    let login_request = Request::builder()
        .method("POST")
        .uri("/login")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "email": email,
                "password": "password123"
            })
            .to_string(),
        ))
        .expect("Failed to build request");

    let (status, body, cookies) = send_request(app, login_request).await;

    assert_eq!(status, StatusCode::OK);
    let response: AuthResponse = serde_json::from_str(&body).expect("Failed to parse response");
    assert!(response.success);
    assert!(response.is_authenticated);
    assert!(response.errors.is_none());
    assert!(!cookies.is_empty(), "Session cookie should be set");
}

#[sqlx::test(migrations = "./migrations")]
async fn test_login_wrong_password(pool: PgPool) {
    let app = create_test_app(pool).await;

    let email = format!("wrong_pass_{}@example.com", uuid::Uuid::new_v4());

    // First create a user
    let signup_request = Request::builder()
        .method("POST")
        .uri("/signup")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "email": email,
                "password": "password123"
            })
            .to_string(),
        ))
        .expect("Failed to build request");

    send_request(app.clone(), signup_request).await;

    // Try to login with wrong password
    let login_request = Request::builder()
        .method("POST")
        .uri("/login")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "email": email,
                "password": "wrongpassword"
            })
            .to_string(),
        ))
        .expect("Failed to build request");

    let (status, body, _) = send_request(app, login_request).await;

    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let response: AuthResponse = serde_json::from_str(&body).expect("Failed to parse response");
    assert!(!response.success);
    assert!(!response.is_authenticated);
    assert!(response.errors.is_some());
}

#[sqlx::test(migrations = "./migrations")]
async fn test_login_nonexistent_user(pool: PgPool) {
    let app = create_test_app(pool).await;

    let request = Request::builder()
        .method("POST")
        .uri("/login")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "email": "nonexistent@example.com",
                "password": "password123"
            })
            .to_string(),
        ))
        .expect("Failed to build request");

    let (status, body, _) = send_request(app, request).await;

    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let response: AuthResponse = serde_json::from_str(&body).expect("Failed to parse response");
    assert!(!response.success);
    assert!(!response.is_authenticated);
}

/* ========================================================== */
/*                  ✨ POST /logout ✨                       */
/* ========================================================== */

#[sqlx::test(migrations = "./migrations")]
async fn test_logout_success(pool: PgPool) {
    let app = create_test_app(pool).await;

    let email = format!("logout_test_{}@example.com", uuid::Uuid::new_v4());

    // Create and login user
    let signup_request = Request::builder()
        .method("POST")
        .uri("/signup")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "email": email,
                "password": "password123"
            })
            .to_string(),
        ))
        .expect("Failed to build request");

    send_request(app.clone(), signup_request).await;

    let login_request = Request::builder()
        .method("POST")
        .uri("/login")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "email": email,
                "password": "password123"
            })
            .to_string(),
        ))
        .expect("Failed to build request");

    let (_, _, cookies) = send_request(app.clone(), login_request).await;

    // Now logout with the session cookie
    let logout_request = Request::builder()
        .method("POST")
        .uri("/logout")
        .header("cookie", cookies.join("; "))
        .body(Body::empty())
        .expect("Failed to build request");

    let (status, body, _) = send_request(app, logout_request).await;

    assert_eq!(status, StatusCode::OK);
    let response: AuthResponse = serde_json::from_str(&body).expect("Failed to parse response");
    assert!(response.success);
    assert!(!response.is_authenticated);
}

/* ========================================================== */
/*            ✨ Protected Endpoints - Todos ✨              */
/* ========================================================== */

#[sqlx::test(migrations = "./migrations")]
async fn test_get_todos_without_auth(pool: PgPool) {
    let app = create_test_app(pool).await;

    let request = Request::builder()
        .uri("/todos")
        .body(Body::empty())
        .expect("Failed to build request");

    let (status, _, _) = send_request(app, request).await;

    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[sqlx::test(migrations = "./migrations")]
async fn test_get_todos_with_auth(pool: PgPool) {
    let app = create_test_app(pool).await;

    let email = format!("todos_auth_{}@example.com", uuid::Uuid::new_v4());

    // Create and login user
    let signup_request = Request::builder()
        .method("POST")
        .uri("/signup")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "email": email,
                "password": "password123"
            })
            .to_string(),
        ))
        .expect("Failed to build request");

    send_request(app.clone(), signup_request).await;

    let login_request = Request::builder()
        .method("POST")
        .uri("/login")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "email": email,
                "password": "password123"
            })
            .to_string(),
        ))
        .expect("Failed to build request");

    let (_, _, cookies) = send_request(app.clone(), login_request).await;

    // Now access protected endpoint with session cookie
    let todos_request = Request::builder()
        .uri("/todos")
        .header("cookie", cookies.join("; "))
        .body(Body::empty())
        .expect("Failed to build request");

    let (status, body, _) = send_request(app, todos_request).await;

    assert_eq!(status, StatusCode::OK);
    let response: ApiResponse<TodosData> = serde_json::from_str(&body).expect("Failed to parse response");
    assert!(response.success);
    assert!(response.data.is_some());
    let data = response.data.expect("Data should exist");
    assert!(data.is_authenticated);
}

/* ========================================================== */
/*            ✨ Protected Endpoints - Books ✨              */
/* ========================================================== */

#[sqlx::test(migrations = "./migrations")]
async fn test_get_books_without_auth(pool: PgPool) {
    let app = create_test_app(pool).await;

    let request = Request::builder()
        .uri("/books")
        .body(Body::empty())
        .expect("Failed to build request");

    let (status, _, _) = send_request(app, request).await;

    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[sqlx::test(migrations = "./migrations")]
async fn test_get_books_with_auth(pool: PgPool) {
    let app = create_test_app(pool).await;

    let email = format!("books_auth_{}@example.com", uuid::Uuid::new_v4());

    // Create and login user
    let signup_request = Request::builder()
        .method("POST")
        .uri("/signup")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "email": email,
                "password": "password123"
            })
            .to_string(),
        ))
        .expect("Failed to build request");

    send_request(app.clone(), signup_request).await;

    let login_request = Request::builder()
        .method("POST")
        .uri("/login")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "email": email,
                "password": "password123"
            })
            .to_string(),
        ))
        .expect("Failed to build request");

    let (_, _, cookies) = send_request(app.clone(), login_request).await;

    // Now access protected endpoint with session cookie
    let books_request = Request::builder()
        .uri("/books")
        .header("cookie", cookies.join("; "))
        .body(Body::empty())
        .expect("Failed to build request");

    let (status, body, _) = send_request(app, books_request).await;

    assert_eq!(status, StatusCode::OK);
    let response: ApiResponse<BooksData> = serde_json::from_str(&body).expect("Failed to parse response");
    assert!(response.success);
    assert!(response.data.is_some());
    let data = response.data.expect("Data should exist");
    assert!(data.is_authenticated);
}

/* ========================================================== */
/*            ✨ INTEGRATION FLOW TESTS ✨                   */
/* ========================================================== */

#[sqlx::test(migrations = "./migrations")]
async fn test_full_auth_flow(pool: PgPool) {
    let app = create_test_app(pool).await;

    let email = format!("full_flow_{}@example.com", uuid::Uuid::new_v4());

    // 1. SIGNUP - Create a new user
    let signup_request = Request::builder()
        .method("POST")
        .uri("/signup")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "email": email,
                "password": "password123"
            })
            .to_string(),
        ))
        .expect("Failed to build request");

    let (signup_status, signup_body, _) = send_request(app.clone(), signup_request).await;
    assert_eq!(signup_status, StatusCode::CREATED);
    let signup_response: AuthResponse = serde_json::from_str(&signup_body).expect("Failed to parse response");
    assert!(signup_response.success);

    // 2. LOGIN - Authenticate the user
    let login_request = Request::builder()
        .method("POST")
        .uri("/login")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "email": email,
                "password": "password123"
            })
            .to_string(),
        ))
        .expect("Failed to build request");

    let (login_status, login_body, cookies) = send_request(app.clone(), login_request).await;
    assert_eq!(login_status, StatusCode::OK);
    let login_response: AuthResponse = serde_json::from_str(&login_body).expect("Failed to parse response");
    assert!(login_response.is_authenticated);
    assert!(!cookies.is_empty());

    // 3. ACCESS PROTECTED RESOURCE - Get todos with auth
    let todos_request = Request::builder()
        .uri("/todos")
        .header("cookie", cookies.join("; "))
        .body(Body::empty())
        .expect("Failed to build request");

    let (todos_status, todos_body, _) = send_request(app.clone(), todos_request).await;
    assert_eq!(todos_status, StatusCode::OK);
    let todos_response: ApiResponse<TodosData> = serde_json::from_str(&todos_body).expect("Failed to parse response");
    assert!(todos_response.success);

    // 4. LOGOUT - End the session
    let logout_request = Request::builder()
        .method("POST")
        .uri("/logout")
        .header("cookie", cookies.join("; "))
        .body(Body::empty())
        .expect("Failed to build request");

    let (logout_status, logout_body, _) = send_request(app.clone(), logout_request).await;
    assert_eq!(logout_status, StatusCode::OK);
    let logout_response: AuthResponse = serde_json::from_str(&logout_body).expect("Failed to parse response");
    assert!(logout_response.success);
    assert!(!logout_response.is_authenticated);

    // 5. VERIFY LOGOUT - Try to access protected resource after logout (should fail)
    let todos_after_logout_request = Request::builder()
        .uri("/todos")
        .header("cookie", cookies.join("; "))
        .body(Body::empty())
        .expect("Failed to build request");

    let (todos_after_logout_status, _, _) = send_request(app, todos_after_logout_request).await;
    assert_eq!(todos_after_logout_status, StatusCode::UNAUTHORIZED);
}
