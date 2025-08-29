use sqlx::PgPool;
use time::Duration;
use tower_sessions::{Expiry, SessionManagerLayer};
use tower_sessions_sqlx_store::PostgresStore;

const SESSION_EXPIRY: Duration = Duration::days(1);

pub struct Session;

impl Session {
    pub async fn init(pool: PgPool) -> SessionManagerLayer<PostgresStore> {
        let session_store = PostgresStore::new(pool);

        session_store
            .migrate()
            .await
            .expect("Failed to run session migration");

        SessionManagerLayer::new(session_store).with_expiry(Expiry::OnInactivity(SESSION_EXPIRY))
    }
}
