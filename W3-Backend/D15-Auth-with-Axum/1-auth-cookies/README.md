+++
title = "Axum Authentication with Cookies"
description = "User authentication system using cookies and sessions"
+++


## Background & Objectives

Implement user authentication using cookies and session management in Axum. This exercise teaches secure authentication patterns and middleware implementation.

## Specs

Complete the TODOs in:

- **`src/domain/auth/auth.rs`** - Implement signup, login, logout handlers
- **`src/domain/user/user_db.rs`** - Implement User::create and User::authenticate with bcrypt
- **`src/domain/auth/auth_middlewares.rs`** - Implement authenticate and required_authentication middleware

Use tower_sessions for session management and bcrypt for password hashing.

### Run the Program

```bash
cargo run
```

### Test the Program

```bash
cargo test
```

## Key Concepts

- Cookie-based authentication and session management
- Password hashing and security best practices