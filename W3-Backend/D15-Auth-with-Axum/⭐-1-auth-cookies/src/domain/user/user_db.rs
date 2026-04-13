use sqlx::PgPool;

use crate::domain::error::data_error::DataError;

pub struct User;

struct UserAuth {
    id: i32,
    password_hash: Vec<u8>,
}

impl User {
    pub async fn create(pool: &PgPool, email: &str, password: &str) -> Result<(), DataError> {
        let hashed_password = bcrypt::hash(password, bcrypt::DEFAULT_COST)?;

        let bytea_hash = hashed_password.as_bytes();

        sqlx::query!(
            r#"
                INSERT INTO users (email, password_hash) 
                VALUES ($1, $2)
            "#,
            email,
            bytea_hash
        )
        .execute(pool)
        .await
        .map_err(|err| match err {
            sqlx::Error::Database(err) => {
                if err.constraint() == Some("users_email_key") {
                    DataError::FailedQuery("This email address is already used".to_string())
                } else {
                    DataError::Internal(err.to_string())
                }
            }
            err => DataError::Query(err),
        })?;

        Ok(())
    }

    pub async fn authenticate(pool: &PgPool, email: &str, password: &str) -> Result<i32, DataError> {
        let user = sqlx::query_as!(
            UserAuth,
            r#"
                SELECT id, password_hash 
                FROM users 
                WHERE email = $1
            "#,
            email
        )
        .fetch_one(pool)
        .await
        .map_err(|err| match err {
            sqlx::Error::RowNotFound => DataError::FailedQuery("Invalid credentials".to_string()),
            err => DataError::Query(err),
        })?;

        let hashed_password = String::from_utf8(user.password_hash)?;

        let valid_password = bcrypt::verify(password, &hashed_password)?;

        if !valid_password {
            Err(DataError::FailedQuery("Invalid credentials".to_string()))
        } else {
            Ok(user.id)
        }
    }
}
