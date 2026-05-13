+++
title = "Fetch SSR"
description = "Solution for SSR data fetching with Leptos Resources"
+++

## Solution

This is the solution for the SSR data fetching exercise.

### Key Implementation

- `app/src/domain/post/post_services.rs` - Server function with reqwest
- `app/src/domain/post/page_resource.rs` - Resources with Suspense/Transition

### Run the Program

```bash
cargo leptos watch
```

### Test the Program

```bash
cargo test
```