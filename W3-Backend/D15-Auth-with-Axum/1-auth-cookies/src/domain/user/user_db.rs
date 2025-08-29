use sqlx::PgPool;

use crate::domain::error::data_error::DataError;

pub struct User;

struct UserAuth {
    id: i32,
    password_hash: Vec<u8>,
}

impl User {
    pub async fn create(_pool: &PgPool, _email: &str, _password: &str) -> Result<(), DataError> {
        // TODO: Hash the password using bcrypt::hash() with DEFAULT_COST
        // TODO: Convert hashed password string to bytes
        // TODO: Insert user into database with email and password_hash
        // TODO: Handle constraint violation for duplicate email (users_email_key)
        // TODO: Return appropriate DataError for different error cases
        todo!()
    }

    pub async fn authenticate(_pool: &PgPool, _email: &str, _password: &str) -> Result<i32, DataError> {
        // TODO: Query user by email to get id and password_hash
        // TODO: Handle RowNotFound error as "Invalid credentials"
        // TODO: Convert password_hash bytes to String
        // TODO: Verify password using bcrypt::verify()
        // TODO: Return user.id on success, or error on invalid password
        todo!()
    }
}
