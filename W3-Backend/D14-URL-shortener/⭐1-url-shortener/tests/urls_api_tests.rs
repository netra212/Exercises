use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::{json, Value};
use sqlx::PgPool;
use tower::ServiceExt;
use W3_D14_01_axum_url_shortener::app_state::AppState;
use W3_D14_01_axum_url_shortener::domain::url::dtos::{CreateUrlResponse, UrlStats};
use W3_D14_01_axum_url_shortener::domain::url::routes::url_routes;

// #[sqlx::test] injects a fresh, isolated Postgres database for each test.
// Migrations run automatically. The database is dropped when the test ends.
// Your local dev database is never touched.
fn create_test_app(pool: PgPool) -> Router {
    let app_state = AppState { pool };

    Router::new()
        .merge(url_routes())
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
/*                   ✨ POST /shorten ✨                     */
/* ========================================================== */

#[sqlx::test(migrations = "./migrations")]
async fn test_create_short_url_success(pool: PgPool) {
    let app = create_test_app(pool);

    let request = Request::builder()
        .method("POST")
        .uri("/shorten")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "original_url": "https://www.example.com"
            })
            .to_string(),
        ))
        .expect("Failed to build request");

    let (status, body) = send_request(app, request).await;

    assert_eq!(status, StatusCode::CREATED);
    let response: CreateUrlResponse = serde_json::from_str(&body).expect("Failed to parse response");
    assert_eq!(response.original_url, "https://www.example.com");
    assert_eq!(response.short_code.len(), 6);
    assert!(response.short_url.contains(&response.short_code));
}

#[sqlx::test(migrations = "./migrations")]
async fn test_create_short_url_invalid_url(pool: PgPool) {
    let app = create_test_app(pool);

    let request = Request::builder()
        .method("POST")
        .uri("/shorten")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "original_url": "not-a-valid-url"
            })
            .to_string(),
        ))
        .expect("Failed to build request");

    let (status, body) = send_request(app, request).await;

    assert_eq!(status, StatusCode::BAD_REQUEST);
    let error: Value = serde_json::from_str(&body).expect("Failed to parse error");
    assert!(error["error"].as_str().expect("Error field missing").contains("Invalid URL"));
}

/* ========================================================== */
/*                ✨ GET /{short_code} ✨                    */
/* ========================================================== */

#[sqlx::test(migrations = "./migrations")]
async fn test_redirect_to_url_success(pool: PgPool) {
    let app = create_test_app(pool);

    // First create a short URL
    let create_request = Request::builder()
        .method("POST")
        .uri("/shorten")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "original_url": "https://www.google.com"
            })
            .to_string(),
        ))
        .expect("Failed to build request");

    let (_, create_body) = send_request(app.clone(), create_request).await;
    let created: CreateUrlResponse = serde_json::from_str(&create_body).expect("Failed to parse response");

    // Now redirect using the short code
    let redirect_request = Request::builder()
        .uri(&format!("/{}", created.short_code))
        .body(Body::empty())
        .expect("Failed to build request");

    let (status, _) = send_request(app, redirect_request).await;

    assert_eq!(status, StatusCode::PERMANENT_REDIRECT);
}

#[sqlx::test(migrations = "./migrations")]
async fn test_redirect_to_url_not_found(pool: PgPool) {
    let app = create_test_app(pool);

    let request = Request::builder()
        .uri("/nonexistent")
        .body(Body::empty())
        .expect("Failed to build request");

    let (status, body) = send_request(app, request).await;

    assert_eq!(status, StatusCode::NOT_FOUND);
    let error: Value = serde_json::from_str(&body).expect("Failed to parse error");
    assert!(error["error"].as_str().expect("Error field missing").contains("not found"));
}

#[sqlx::test(migrations = "./migrations")]
async fn test_redirect_increments_click_count(pool: PgPool) {
    let app = create_test_app(pool);

    // Create a short URL
    let create_request = Request::builder()
        .method("POST")
        .uri("/shorten")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "original_url": "https://www.rust-lang.org"
            })
            .to_string(),
        ))
        .expect("Failed to build request");

    let (_, create_body) = send_request(app.clone(), create_request).await;
    let created: CreateUrlResponse = serde_json::from_str(&create_body).expect("Failed to parse response");

    // Check initial stats (click_count should be 0)
    let stats_request_1 = Request::builder()
        .uri(&format!("/stats/{}", created.short_code))
        .body(Body::empty())
        .expect("Failed to build request");

    let (_, stats_body_1) = send_request(app.clone(), stats_request_1).await;
    let stats_1: UrlStats = serde_json::from_str(&stats_body_1).expect("Failed to parse stats");
    assert_eq!(stats_1.click_count, 0);

    // Redirect once
    let redirect_request_1 = Request::builder()
        .uri(&format!("/{}", created.short_code))
        .body(Body::empty())
        .expect("Failed to build request");

    send_request(app.clone(), redirect_request_1).await;

    // Check stats again (click_count should be 1)
    let stats_request_2 = Request::builder()
        .uri(&format!("/stats/{}", created.short_code))
        .body(Body::empty())
        .expect("Failed to build request");

    let (_, stats_body_2) = send_request(app.clone(), stats_request_2).await;
    let stats_2: UrlStats = serde_json::from_str(&stats_body_2).expect("Failed to parse stats");
    assert_eq!(stats_2.click_count, 1);

    // Redirect again
    let redirect_request_2 = Request::builder()
        .uri(&format!("/{}", created.short_code))
        .body(Body::empty())
        .expect("Failed to build request");

    send_request(app.clone(), redirect_request_2).await;

    // Check stats final time (click_count should be 2)
    let stats_request_3 = Request::builder()
        .uri(&format!("/stats/{}", created.short_code))
        .body(Body::empty())
        .expect("Failed to build request");

    let (_, stats_body_3) = send_request(app, stats_request_3).await;
    let stats_3: UrlStats = serde_json::from_str(&stats_body_3).expect("Failed to parse stats");
    assert_eq!(stats_3.click_count, 2);
}

/* ========================================================== */
/*              ✨ GET /stats/{short_code} ✨                */
/* ========================================================== */

#[sqlx::test(migrations = "./migrations")]
async fn test_get_url_stats_success(pool: PgPool) {
    let app = create_test_app(pool);

    // First create a short URL
    let create_request = Request::builder()
        .method("POST")
        .uri("/shorten")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "original_url": "https://www.github.com"
            })
            .to_string(),
        ))
        .expect("Failed to build request");

    let (_, create_body) = send_request(app.clone(), create_request).await;
    let created: CreateUrlResponse = serde_json::from_str(&create_body).expect("Failed to parse response");

    // Now get stats
    let stats_request = Request::builder()
        .uri(&format!("/stats/{}", created.short_code))
        .body(Body::empty())
        .expect("Failed to build request");

    let (status, body) = send_request(app, stats_request).await;

    assert_eq!(status, StatusCode::OK);
    let stats: UrlStats = serde_json::from_str(&body).expect("Failed to parse stats");
    assert_eq!(stats.short_code, created.short_code);
    assert_eq!(stats.original_url, "https://www.github.com");
    assert_eq!(stats.click_count, 0);
}

#[sqlx::test(migrations = "./migrations")]
async fn test_get_url_stats_not_found(pool: PgPool) {
    let app = create_test_app(pool);

    let request = Request::builder()
        .uri("/stats/nonexistent")
        .body(Body::empty())
        .expect("Failed to build request");

    let (status, body) = send_request(app, request).await;

    assert_eq!(status, StatusCode::NOT_FOUND);
    let error: Value = serde_json::from_str(&body).expect("Failed to parse error");
    assert!(error["error"].as_str().expect("Error field missing").contains("not found"));
}

/* ========================================================== */
/*            ✨ INTEGRATION FLOW TESTS ✨                   */
/* ========================================================== */

#[sqlx::test(migrations = "./migrations")]
async fn test_full_url_shortener_flow(pool: PgPool) {
    let app = create_test_app(pool);

    // 1. CREATE a short URL
    let create_request = Request::builder()
        .method("POST")
        .uri("/shorten")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "original_url": "https://www.example-flow-test.com/very/long/path"
            })
            .to_string(),
        ))
        .expect("Failed to build request");

    let (create_status, create_body) = send_request(app.clone(), create_request).await;
    assert_eq!(create_status, StatusCode::CREATED);
    let created: CreateUrlResponse = serde_json::from_str(&create_body).expect("Failed to parse response");
    assert_eq!(created.original_url, "https://www.example-flow-test.com/very/long/path");

    // 2. GET initial stats (click_count = 0)
    let stats_request_1 = Request::builder()
        .uri(&format!("/stats/{}", created.short_code))
        .body(Body::empty())
        .expect("Failed to build request");

    let (stats_status_1, stats_body_1) = send_request(app.clone(), stats_request_1).await;
    assert_eq!(stats_status_1, StatusCode::OK);
    let stats_1: UrlStats = serde_json::from_str(&stats_body_1).expect("Failed to parse stats");
    assert_eq!(stats_1.click_count, 0);

    // 3. REDIRECT to original URL (this increments click_count)
    let redirect_request = Request::builder()
        .uri(&format!("/{}", created.short_code))
        .body(Body::empty())
        .expect("Failed to build request");

    let (redirect_status, _) = send_request(app.clone(), redirect_request).await;
    assert_eq!(redirect_status, StatusCode::PERMANENT_REDIRECT);

    // 4. GET updated stats (click_count = 1)
    let stats_request_2 = Request::builder()
        .uri(&format!("/stats/{}", created.short_code))
        .body(Body::empty())
        .expect("Failed to build request");

    let (stats_status_2, stats_body_2) = send_request(app, stats_request_2).await;
    assert_eq!(stats_status_2, StatusCode::OK);
    let stats_2: UrlStats = serde_json::from_str(&stats_body_2).expect("Failed to parse stats");
    assert_eq!(stats_2.click_count, 1);
    assert_eq!(stats_2.original_url, "https://www.example-flow-test.com/very/long/path");
}
