+++
title = "Fetch CSR"
description = "Solution for CSR data fetching with Leptos"
+++

## Solution

This is the solution for the CSR data fetching exercise.

### Key Implementation

- `src/domain/cat/fetch_cats.rs` - Client-side fetch with reqwasm
- `src/domain/cat/page_fetch.rs` - LocalResource with Suspense
- `src/domain/cat/page_fetch_error_boundary.rs` - Error handling with ErrorBoundary

### Run the Program

```bash
trunk serve --open
```

### Test the Program

```bash
cargo test
```