/* ========================================================== */
/*           🦀 DATABASE OPERATIONS 🦀                        */
/* ========================================================== */

use crate::error::{DbError, UserError};
use crate::user::User;

pub struct Database {
    pub users: Vec<User>,
}

impl Database {
    pub fn new() -> Self {
        Self { users: Vec::new() }
    }

    // === RESULT<OPTION<T>> PATTERN ===

    // TODO 1: Implement find_user() method
    // Find a user in the database by their id
    // This demonstrates the Result<Option<T>> pattern
    // The method can succeed with Some(user), succeed with None, or fail with an error
    // Look up Result<Option<T>> pattern in Rust documentation
    pub fn find_user(&self, _id: u32) -> Result<Option<User>, DbError> {
        Ok(None)
    }

    // === CONVERTING OPTION TO RESULT ===

    // TODO 2: Implement get_user() method
    // Get a user by id, treating "not found" as an error instead of None
    // Convert between Result<Option<T>> and Result<T, E>
    // Use the find_user method and transform its return type
    // Look up Option to Result conversion in Rust documentation
    pub fn get_user(&self, _id: u32) -> Result<User, UserError> {
        Err(UserError::NotFound)
    }

    // === MUTATIONS WITH ERROR HANDLING ===

    // TODO 3: Implement add_user() method
    // Add a user to the database after validating the data
    // Prevent duplicate ids and validate email format
    // Look up Vec iteration and validation patterns in Rust documentation
    pub fn add_user(&mut self, _user: User) -> Result<(), UserError> {
        Ok(())
    }

    // TODO 4: Implement delete_user() method
    // Remove and return a user from the database by their id
    // Look up finding and removing elements from Vec in Rust documentation
    pub fn delete_user(&mut self, _id: u32) -> Result<User, UserError> {
        Err(UserError::NotFound)
    }

    // === BATCH OPERATIONS WITH RESULT ===

    // TODO 5: Implement get_users_or_error() method
    // Retrieve multiple users by their ids
    // All users must exist or the entire operation fails (fail-fast)
    // Look up combining multiple Results in Rust documentation
    pub fn get_users_or_error(&self, _ids: &[u32]) -> Result<Vec<User>, UserError> {
        Err(UserError::NotFound)
    }
}
