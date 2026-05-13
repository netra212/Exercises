use sqlx::PgPool;

use crate::domain::error::data_error::DataError;

pub struct User;

struct UserAuth {
    id: i32,
    password_hash: Vec<u8>,
}

impl User {
    pub async fn create(_pool: &PgPool, _email: &str, _password: &str) -> Result<(), DataError> {
        // TODO: Hash the password, insert the user into the DB, handle duplicate email error
        todo!()
    }

    pub async fn authenticate(_pool: &PgPool, _email: &str, _password: &str) -> Result<i32, DataError> {
        // TODO: Fetch user by email, verify the password hash, return user id or credential error
        todo!()
    }
}

// ============================================================
// 💡 HINTS (read only if stuck)
// ============================================================
//
// create:
//   - Hash the password before storing it (never store plain text)
//   - On insert failure, check if it's a unique constraint violation for the email column
//   - Look up: bcrypt::hash, DEFAULT_COST, sqlx DatabaseError, constraint name
//
// authenticate:
//   - Fetch the user row by email; treat RowNotFound as invalid credentials (don't reveal which field failed)
//   - The stored hash is Vec<u8> — convert to &str before verifying
//   - Look up: bcrypt::verify, String::from_utf8, DataError variants
