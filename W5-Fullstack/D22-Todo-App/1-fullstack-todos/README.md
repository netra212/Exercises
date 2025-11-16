+++
title = "Fullstack Todos"
description = "Build a complete fullstack todo application with Leptos SSR and PostgreSQL"
+++

# Fullstack Todos

Build a complete todo application integrating frontend and backend with server functions, database operations, and reactive UI.

## Objectives

Implement the server functions and complete the todo application:

### Server Functions (`app/src/domain/todos/todos_services.rs`)
Complete the TODOs in these server functions:
- **`get_todos`** - Fetch all todos from database
- **`add_todo`** - Create a new todo with name
- **`delete_todo`** - Delete todo by unid

### Database Layer (`app/src/domain/todos/todos_db.rs`)
Implement database operations with SQLx `query_as!` macro

### UI Components
Complete TODOs in:
- `todos_list.rs` - Display todos with delete buttons
- `todos_form_add.rs` - Form for adding new todos
- `todos_delete_button.rs` - Delete button with server action

## Quick Start

```bash
# Install dependencies
pnpm i

# Run the app
cargo leptos watch
```

## Key Concepts

- Server functions with `#[server]` macro
- Resource pattern for reactive data fetching
- ServerMultiAction for CRUD operations
- SQLx database queries
- Toast notifications for feedback