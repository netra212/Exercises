+++
title = "Axum SQLx — Stored Procedures"
description = "Call PostgreSQL stored procedures from Rust using SQLx query_as!"
+++


## Background & Objectives

> ⚠️ **Self-study exercise** — no video for this one. Read the migration file and the hints carefully.

### What are stored procedures?

Stored procedures are SQL logic that lives inside the database rather than in your application code. Three main use cases:

1. **Reusable complex logic** — a query with multiple JOINs, aggregations, or conditions you want to call from several places without duplicating it (e.g. `get_author_stats`)
2. **Performance** — the procedure is compiled and optimised on the DB side once. For heavy computations on large datasets, it's faster than pulling data into Rust and processing it there
3. **Atomicity** — a stored procedure can perform multiple operations (insert + update + audit log) in a single transaction, with no network round-trips between each step

In practice today, many teams prefer keeping logic in application code (easier to version, test, and debug). Stored procedures are most common in **enterprise / legacy / DBA-driven** contexts — which is exactly why it's useful to know how to call them from SQLx.

---

Learn how to define PostgreSQL stored procedures in a SQLx migration, then call them from Rust using `query_as!`.

This exercise uses the same `authors` + `blogs` schema as Day 13. Two stored procedures are already created in `migrations/20240322000002_create_stored_procedures.sql` — your job is to call them from Rust.

## Specs

Complete the TODOs in `src/domain/stats/stats.rs`:

- `get_author_stats` — call the `get_author_stats(p_author_id)` stored procedure
- `search_blogs` — call the `search_blogs(p_query)` stored procedure

### Run the Program

```bash
./reset_db.sh   # create DB + run all 3 migrations
cargo run
```

### Test Endpoints

```bash
# Author stats (author id 1)
GET http://127.0.0.1:8000/stats/author/1

# Search blogs by keyword
GET http://127.0.0.1:8000/stats/search?q=rust
```

Or use `requests.http`.

## Key Concepts

- **Stored procedures** defined in SQL migrations (`CREATE OR REPLACE FUNCTION`)
- **Calling stored procedures** from SQLx: `SELECT * FROM function_name($1)`
- **`query_as!` macro**: maps procedure output columns to a Rust struct via `#[derive(FromRow)]`
- **`RETURNS TABLE`**: how PostgreSQL stored procedures return result sets
- **`fetch_optional` vs `fetch_all`**: single optional row vs multiple rows
