use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::Router;
use http_body_util::BodyExt;
use serde_json::{json, Value};
use sqlx::PgPool;
use tower::ServiceExt;
use W3_D12_axum_sqlx_todos_sqlx_postgres::app_state::AppState;
use W3_D12_axum_sqlx_todos_sqlx_postgres::domain::actor::actor::Actor;
use W3_D12_axum_sqlx_todos_sqlx_postgres::domain::actor::routes::actors_routes;
use W3_D12_axum_sqlx_todos_sqlx_postgres::domain::movie::movie::Movie;
use W3_D12_axum_sqlx_todos_sqlx_postgres::domain::movie::routes::movies_routes;

// #[sqlx::test] injects a fresh, isolated Postgres database for each test.
// Migrations run automatically. The database is dropped when the test ends.
// Your local dev database is never touched.
fn create_test_app(pool: PgPool) -> Router {
    let app_state = AppState { pool };

    Router::new()
        .merge(movies_routes())
        .merge(actors_routes())
        .with_state(app_state)
}

async fn send_request(app: Router, request: Request<Body>) -> (StatusCode, String) {
    let response = app.oneshot(request).await.expect("Failed to send request");
    let status = response.status();
    let body = response
        .into_body()
        .collect()
        .await
        .expect("Failed to collect body")
        .to_bytes();
    let body_str = String::from_utf8(body.to_vec()).expect("Failed to parse body as UTF-8");
    (status, body_str)
}

/* ========================================================== */
/*                     ✨ GET /movies ✨                      */
/* ========================================================== */

#[sqlx::test(migrations = "./migrations")]
async fn test_get_all_movies(pool: PgPool) {
    let app = create_test_app(pool);

    let request = Request::builder()
        .uri("/movies")
        .body(Body::empty())
        .expect("Failed to build request");

    let (status, body) = send_request(app, request).await;

    assert_eq!(status, StatusCode::OK);
    let movies: Vec<Movie> = serde_json::from_str(&body).expect("Failed to parse movies");
    // Should have at least the 8 seed movies from migration
    assert!(movies.len() >= 8);
}

/* ========================================================== */
/*                   ✨ GET /movies/:id ✨                    */
/* ========================================================== */

#[sqlx::test(migrations = "./migrations")]
async fn test_get_movie_by_id_success(pool: PgPool) {
    let app = create_test_app(pool);

    // First create a movie to ensure we have a valid ID
    let create_request = Request::builder()
        .method("POST")
        .uri("/movies")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "title": "Get By ID Test Movie",
                "release_year": 2024,
                "director": "Test Director"
            })
            .to_string(),
        ))
        .expect("Failed to build request");

    let (_, create_body) = send_request(app.clone(), create_request).await;
    let created_movie: Movie = serde_json::from_str(&create_body).expect("Failed to parse movie");

    // Now get that specific movie by ID
    let request = Request::builder()
        .uri(&format!("/movies/{}", created_movie.id))
        .body(Body::empty())
        .expect("Failed to build request");

    let (status, body) = send_request(app, request).await;

    assert_eq!(status, StatusCode::OK);
    let movie: Movie = serde_json::from_str(&body).expect("Failed to parse movie");
    assert_eq!(movie.id, created_movie.id);
    assert_eq!(movie.title, "Get By ID Test Movie");
}

#[sqlx::test(migrations = "./migrations")]
async fn test_get_movie_by_id_not_found(pool: PgPool) {
    let app = create_test_app(pool);

    let request = Request::builder()
        .uri("/movies/999999")
        .body(Body::empty())
        .expect("Failed to build request");

    let (status, body) = send_request(app, request).await;

    assert_eq!(status, StatusCode::NOT_FOUND);
    let error: Value = serde_json::from_str(&body).expect("Failed to parse error");
    assert!(error["error"]
        .as_str()
        .expect("Error field missing")
        .contains("not found"));
}

/* ========================================================== */
/*                    ✨ POST /movies ✨                      */
/* ========================================================== */

#[sqlx::test(migrations = "./migrations")]
async fn test_create_movie_success(pool: PgPool) {
    let app = create_test_app(pool);

    let request = Request::builder()
        .method("POST")
        .uri("/movies")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "title": "Test Movie",
                "release_year": 2024,
                "director": "Test Director",
                "genre_id": 1
            })
            .to_string(),
        ))
        .expect("Failed to build request");

    let (status, body) = send_request(app, request).await;

    assert_eq!(status, StatusCode::CREATED);
    let movie: Movie = serde_json::from_str(&body).expect("Failed to parse movie");
    assert_eq!(movie.title, "Test Movie");
    assert_eq!(movie.release_year, Some(2024));
    assert_eq!(movie.director, Some("Test Director".to_string()));
    assert_eq!(movie.genre_id, Some(1));
}

#[sqlx::test(migrations = "./migrations")]
async fn test_create_movie_minimal(pool: PgPool) {
    let app = create_test_app(pool);

    let request = Request::builder()
        .method("POST")
        .uri("/movies")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "title": "Minimal Movie"
            })
            .to_string(),
        ))
        .expect("Failed to build request");

    let (status, body) = send_request(app, request).await;

    assert_eq!(status, StatusCode::CREATED);
    let movie: Movie = serde_json::from_str(&body).expect("Failed to parse movie");
    assert_eq!(movie.title, "Minimal Movie");
    assert_eq!(movie.release_year, None);
    assert_eq!(movie.director, None);
    assert_eq!(movie.genre_id, None);
}

/* ========================================================== */
/*                  ✨ PATCH /movies/:id ✨                   */
/* ========================================================== */

#[sqlx::test(migrations = "./migrations")]
async fn test_update_movie_success(pool: PgPool) {
    let app = create_test_app(pool);

    // First create a movie
    let create_request = Request::builder()
        .method("POST")
        .uri("/movies")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "title": "Original Movie Title",
                "release_year": 2020,
                "director": "Original Director"
            })
            .to_string(),
        ))
        .expect("Failed to build request");

    let (_, body) = send_request(app.clone(), create_request).await;
    let created_movie: Movie = serde_json::from_str(&body).expect("Failed to parse movie");

    // Now update it
    let update_request = Request::builder()
        .method("PATCH")
        .uri(&format!("/movies/{}", created_movie.id))
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "title": "Updated Movie Title",
                "release_year": 2023
            })
            .to_string(),
        ))
        .expect("Failed to build request");

    let (status, body) = send_request(app, update_request).await;

    assert_eq!(status, StatusCode::OK);
    let updated_movie: Movie = serde_json::from_str(&body).expect("Failed to parse movie");
    assert_eq!(updated_movie.id, created_movie.id);
    assert_eq!(updated_movie.title, "Updated Movie Title");
    assert_eq!(updated_movie.director, Some("Original Director".to_string())); // Should remain unchanged
    assert_eq!(updated_movie.release_year, Some(2023));
}

#[sqlx::test(migrations = "./migrations")]
async fn test_update_movie_not_found(pool: PgPool) {
    let app = create_test_app(pool);

    let request = Request::builder()
        .method("PATCH")
        .uri("/movies/999999")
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
    assert!(error["error"]
        .as_str()
        .expect("Error field missing")
        .contains("not found"));
}

/* ========================================================== */
/*                 ✨ DELETE /movies/:id ✨                   */
/* ========================================================== */

#[sqlx::test(migrations = "./migrations")]
async fn test_delete_movie_success(pool: PgPool) {
    let app = create_test_app(pool);

    // First create a movie
    let create_request = Request::builder()
        .method("POST")
        .uri("/movies")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "title": "To Be Deleted Movie",
                "release_year": 2020,
                "director": "Delete Director"
            })
            .to_string(),
        ))
        .expect("Failed to build request");

    let (_, body) = send_request(app.clone(), create_request).await;
    let created_movie: Movie = serde_json::from_str(&body).expect("Failed to parse movie");

    // Now delete it
    let delete_request = Request::builder()
        .method("DELETE")
        .uri(&format!("/movies/{}", created_movie.id))
        .body(Body::empty())
        .expect("Failed to build request");

    let (status, body) = send_request(app.clone(), delete_request).await;

    assert_eq!(status, StatusCode::OK);
    let result: Value = serde_json::from_str(&body).expect("Failed to parse result");
    assert_eq!(
        result["id"].as_i64().expect("ID field missing"),
        created_movie.id as i64
    );

    // Verify it's actually deleted
    let get_request = Request::builder()
        .uri(&format!("/movies/{}", created_movie.id))
        .body(Body::empty())
        .expect("Failed to build request");

    let (status, _) = send_request(app, get_request).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrations = "./migrations")]
async fn test_delete_movie_not_found(pool: PgPool) {
    let app = create_test_app(pool);

    let request = Request::builder()
        .method("DELETE")
        .uri("/movies/999999")
        .body(Body::empty())
        .expect("Failed to build request");

    let (status, body) = send_request(app, request).await;

    assert_eq!(status, StatusCode::NOT_FOUND);
    let error: Value = serde_json::from_str(&body).expect("Failed to parse error");
    assert!(error["error"]
        .as_str()
        .expect("Error field missing")
        .contains("not found"));
}

/* ========================================================== */
/*              ✨ GET /movies/:id/actors ✨                  */
/* ========================================================== */

#[sqlx::test(migrations = "./migrations")]
async fn test_get_movie_actors(pool: PgPool) {
    let app = create_test_app(pool);

    // Create a movie
    let create_movie_request = Request::builder()
        .method("POST")
        .uri("/movies")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "title": "Movie With Actors",
                "release_year": 2024
            })
            .to_string(),
        ))
        .expect("Failed to build request");

    let (_, body) = send_request(app.clone(), create_movie_request).await;
    let movie: Movie = serde_json::from_str(&body).expect("Failed to parse movie");

    // Get actors for this movie (should be empty initially)
    let request = Request::builder()
        .uri(&format!("/movies/{}/actors", movie.id))
        .body(Body::empty())
        .expect("Failed to build request");

    let (status, body) = send_request(app, request).await;

    assert_eq!(status, StatusCode::OK);
    let actors: Vec<Actor> = serde_json::from_str(&body).expect("Failed to parse actors");
    assert!(actors.is_empty());
}

#[sqlx::test(migrations = "./migrations")]
async fn test_get_movie_actors_not_found(pool: PgPool) {
    let app = create_test_app(pool);

    let request = Request::builder()
        .uri("/movies/999999/actors")
        .body(Body::empty())
        .expect("Failed to build request");

    let (status, body) = send_request(app, request).await;

    assert_eq!(status, StatusCode::NOT_FOUND);
    let error: Value = serde_json::from_str(&body).expect("Failed to parse error");
    assert!(error["error"]
        .as_str()
        .expect("Error field missing")
        .contains("not found"));
}

/* ========================================================== */
/*             ✨ POST /movies/:id/actors ✨                  */
/* ========================================================== */

#[sqlx::test(migrations = "./migrations")]
async fn test_add_actor_to_movie_success(pool: PgPool) {
    let app = create_test_app(pool);

    // Create a movie
    let create_movie_request = Request::builder()
        .method("POST")
        .uri("/movies")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "title": "Movie For Actor Test",
                "release_year": 2024
            })
            .to_string(),
        ))
        .expect("Failed to build request");

    let (_, body) = send_request(app.clone(), create_movie_request).await;
    let movie: Movie = serde_json::from_str(&body).expect("Failed to parse movie");

    // Create an actor
    let create_actor_request = Request::builder()
        .method("POST")
        .uri("/actors")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "name": "Test Actor For Movie",
                "birth_year": 1990
            })
            .to_string(),
        ))
        .expect("Failed to build request");

    let (_, body) = send_request(app.clone(), create_actor_request).await;
    let actor: Actor = serde_json::from_str(&body).expect("Failed to parse actor");

    // Add actor to movie
    let add_actor_request = Request::builder()
        .method("POST")
        .uri(&format!("/movies/{}/actors", movie.id))
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "actor_id": actor.id
            })
            .to_string(),
        ))
        .expect("Failed to build request");

    let (status, body) = send_request(app.clone(), add_actor_request).await;

    assert_eq!(status, StatusCode::CREATED);
    let result: Value = serde_json::from_str(&body).expect("Failed to parse result");
    assert_eq!(
        result["movie_id"].as_i64().expect("movie_id field missing"),
        movie.id as i64
    );
    assert_eq!(
        result["actor_id"].as_i64().expect("actor_id field missing"),
        actor.id as i64
    );

    // Verify actor is now in movie's actors list
    let get_actors_request = Request::builder()
        .uri(&format!("/movies/{}/actors", movie.id))
        .body(Body::empty())
        .expect("Failed to build request");

    let (status, body) = send_request(app, get_actors_request).await;

    assert_eq!(status, StatusCode::OK);
    let actors: Vec<Actor> = serde_json::from_str(&body).expect("Failed to parse actors");
    assert_eq!(actors.len(), 1);
    assert_eq!(actors[0].id, actor.id);
}

#[sqlx::test(migrations = "./migrations")]
async fn test_add_actor_to_movie_movie_not_found(pool: PgPool) {
    let app = create_test_app(pool);

    let request = Request::builder()
        .method("POST")
        .uri("/movies/999999/actors")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "actor_id": 1
            })
            .to_string(),
        ))
        .expect("Failed to build request");

    let (status, body) = send_request(app, request).await;

    assert_eq!(status, StatusCode::NOT_FOUND);
    let error: Value = serde_json::from_str(&body).expect("Failed to parse error");
    assert!(error["error"]
        .as_str()
        .expect("Error field missing")
        .contains("not found"));
}

/* ========================================================== */
/*       ✨ DELETE /movies/:id/actors/:actor_id ✨            */
/* ========================================================== */

#[sqlx::test(migrations = "./migrations")]
async fn test_remove_actor_from_movie_success(pool: PgPool) {
    let app = create_test_app(pool);

    // Create a movie
    let create_movie_request = Request::builder()
        .method("POST")
        .uri("/movies")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "title": "Movie For Remove Actor Test",
                "release_year": 2024
            })
            .to_string(),
        ))
        .expect("Failed to build request");

    let (_, body) = send_request(app.clone(), create_movie_request).await;
    let movie: Movie = serde_json::from_str(&body).expect("Failed to parse movie");

    // Create an actor
    let create_actor_request = Request::builder()
        .method("POST")
        .uri("/actors")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "name": "Actor To Be Removed",
                "birth_year": 1985
            })
            .to_string(),
        ))
        .expect("Failed to build request");

    let (_, body) = send_request(app.clone(), create_actor_request).await;
    let actor: Actor = serde_json::from_str(&body).expect("Failed to parse actor");

    // Add actor to movie
    let add_actor_request = Request::builder()
        .method("POST")
        .uri(&format!("/movies/{}/actors", movie.id))
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "actor_id": actor.id
            })
            .to_string(),
        ))
        .expect("Failed to build request");

    send_request(app.clone(), add_actor_request).await;

    // Remove actor from movie
    let remove_actor_request = Request::builder()
        .method("DELETE")
        .uri(&format!("/movies/{}/actors/{}", movie.id, actor.id))
        .body(Body::empty())
        .expect("Failed to build request");

    let (status, body) = send_request(app.clone(), remove_actor_request).await;

    assert_eq!(status, StatusCode::OK);
    let result: Value = serde_json::from_str(&body).expect("Failed to parse result");
    assert_eq!(
        result["movie_id"].as_i64().expect("movie_id field missing"),
        movie.id as i64
    );
    assert_eq!(
        result["actor_id"].as_i64().expect("actor_id field missing"),
        actor.id as i64
    );

    // Verify actor is no longer in movie's actors list
    let get_actors_request = Request::builder()
        .uri(&format!("/movies/{}/actors", movie.id))
        .body(Body::empty())
        .expect("Failed to build request");

    let (status, body) = send_request(app, get_actors_request).await;

    assert_eq!(status, StatusCode::OK);
    let actors: Vec<Actor> = serde_json::from_str(&body).expect("Failed to parse actors");
    assert!(actors.is_empty());
}

#[sqlx::test(migrations = "./migrations")]
async fn test_remove_actor_from_movie_not_in_movie(pool: PgPool) {
    let app = create_test_app(pool);

    // Create a movie
    let create_movie_request = Request::builder()
        .method("POST")
        .uri("/movies")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "title": "Movie Without Actor",
                "release_year": 2024
            })
            .to_string(),
        ))
        .expect("Failed to build request");

    let (_, body) = send_request(app.clone(), create_movie_request).await;
    let movie: Movie = serde_json::from_str(&body).expect("Failed to parse movie");

    // Try to remove an actor that's not in the movie
    let request = Request::builder()
        .method("DELETE")
        .uri(&format!("/movies/{}/actors/999999", movie.id))
        .body(Body::empty())
        .expect("Failed to build request");

    let (status, body) = send_request(app, request).await;

    assert_eq!(status, StatusCode::NOT_FOUND);
    let error: Value = serde_json::from_str(&body).expect("Failed to parse error");
    assert!(error["error"]
        .as_str()
        .expect("Error field missing")
        .contains("not in movie"));
}

/* ========================================================== */
/*              ✨ INTEGRATION FLOW TESTS ✨                  */
/* ========================================================== */

#[sqlx::test(migrations = "./migrations")]
async fn test_full_crud_flow(pool: PgPool) {
    let app = create_test_app(pool);

    // 1. CREATE a new movie
    let create_request = Request::builder()
        .method("POST")
        .uri("/movies")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "title": "CRUD Test Movie",
                "release_year": 2024,
                "director": "CRUD Test Director"
            })
            .to_string(),
        ))
        .expect("Failed to build request");

    let (create_status, create_body) = send_request(app.clone(), create_request).await;
    assert_eq!(create_status, StatusCode::CREATED);
    let created_movie: Movie = serde_json::from_str(&create_body).expect("Failed to parse movie");
    assert_eq!(created_movie.title, "CRUD Test Movie");

    // 2. READ the created movie
    let read_request = Request::builder()
        .uri(&format!("/movies/{}", created_movie.id))
        .body(Body::empty())
        .expect("Failed to build request");

    let (read_status, read_body) = send_request(app.clone(), read_request).await;
    assert_eq!(read_status, StatusCode::OK);
    let read_movie: Movie = serde_json::from_str(&read_body).expect("Failed to parse movie");
    assert_eq!(read_movie.id, created_movie.id);
    assert_eq!(read_movie.title, "CRUD Test Movie");

    // 3. UPDATE the movie
    let update_request = Request::builder()
        .method("PATCH")
        .uri(&format!("/movies/{}", created_movie.id))
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "title": "CRUD Updated Movie"
            })
            .to_string(),
        ))
        .expect("Failed to build request");

    let (update_status, update_body) = send_request(app.clone(), update_request).await;
    assert_eq!(update_status, StatusCode::OK);
    let updated_movie: Movie = serde_json::from_str(&update_body).expect("Failed to parse movie");
    assert_eq!(updated_movie.title, "CRUD Updated Movie");
    assert_eq!(
        updated_movie.director,
        Some("CRUD Test Director".to_string())
    ); // Should remain unchanged

    // 4. DELETE the movie
    let delete_request = Request::builder()
        .method("DELETE")
        .uri(&format!("/movies/{}", created_movie.id))
        .body(Body::empty())
        .expect("Failed to build request");

    let (delete_status, _) = send_request(app.clone(), delete_request).await;
    assert_eq!(delete_status, StatusCode::OK);

    // 5. VERIFY it's deleted
    let verify_request = Request::builder()
        .uri(&format!("/movies/{}", created_movie.id))
        .body(Body::empty())
        .expect("Failed to build request");

    let (verify_status, _) = send_request(app, verify_request).await;
    assert_eq!(verify_status, StatusCode::NOT_FOUND);
}

#[sqlx::test(migrations = "./migrations")]
async fn test_movie_with_actors_flow(pool: PgPool) {
    let app = create_test_app(pool);

    // 1. CREATE a movie
    let create_movie_request = Request::builder()
        .method("POST")
        .uri("/movies")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "title": "Movie With Multiple Actors",
                "release_year": 2024
            })
            .to_string(),
        ))
        .expect("Failed to build request");

    let (_, body) = send_request(app.clone(), create_movie_request).await;
    let movie: Movie = serde_json::from_str(&body).expect("Failed to parse movie");

    // 2. CREATE two actors
    let create_actor1_request = Request::builder()
        .method("POST")
        .uri("/actors")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "name": "Actor One",
                "birth_year": 1980
            })
            .to_string(),
        ))
        .expect("Failed to build request");

    let (_, body) = send_request(app.clone(), create_actor1_request).await;
    let actor1: Actor = serde_json::from_str(&body).expect("Failed to parse actor");

    let create_actor2_request = Request::builder()
        .method("POST")
        .uri("/actors")
        .header("content-type", "application/json")
        .body(Body::from(
            json!({
                "name": "Actor Two",
                "birth_year": 1990
            })
            .to_string(),
        ))
        .expect("Failed to build request");

    let (_, body) = send_request(app.clone(), create_actor2_request).await;
    let actor2: Actor = serde_json::from_str(&body).expect("Failed to parse actor");

    // 3. ADD both actors to the movie
    let add_actor1_request = Request::builder()
        .method("POST")
        .uri(&format!("/movies/{}/actors", movie.id))
        .header("content-type", "application/json")
        .body(Body::from(json!({"actor_id": actor1.id}).to_string()))
        .expect("Failed to build request");

    send_request(app.clone(), add_actor1_request).await;

    let add_actor2_request = Request::builder()
        .method("POST")
        .uri(&format!("/movies/{}/actors", movie.id))
        .header("content-type", "application/json")
        .body(Body::from(json!({"actor_id": actor2.id}).to_string()))
        .expect("Failed to build request");

    send_request(app.clone(), add_actor2_request).await;

    // 4. VERIFY both actors are in the movie
    let get_actors_request = Request::builder()
        .uri(&format!("/movies/{}/actors", movie.id))
        .body(Body::empty())
        .expect("Failed to build request");

    let (status, body) = send_request(app.clone(), get_actors_request).await;

    assert_eq!(status, StatusCode::OK);
    let actors: Vec<Actor> = serde_json::from_str(&body).expect("Failed to parse actors");
    assert_eq!(actors.len(), 2);

    // 5. REMOVE one actor
    let remove_actor_request = Request::builder()
        .method("DELETE")
        .uri(&format!("/movies/{}/actors/{}", movie.id, actor1.id))
        .body(Body::empty())
        .expect("Failed to build request");

    let (status, _) = send_request(app.clone(), remove_actor_request).await;
    assert_eq!(status, StatusCode::OK);

    // 6. VERIFY only one actor remains
    let get_actors_request = Request::builder()
        .uri(&format!("/movies/{}/actors", movie.id))
        .body(Body::empty())
        .expect("Failed to build request");

    let (status, body) = send_request(app, get_actors_request).await;

    assert_eq!(status, StatusCode::OK);
    let actors: Vec<Actor> = serde_json::from_str(&body).expect("Failed to parse actors");
    assert_eq!(actors.len(), 1);
    assert_eq!(actors[0].id, actor2.id);
}
