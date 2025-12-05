+++
title = "Fetch SSR"
description = "Exercise for SSR data fetching with Leptos Resources"
+++

## Background & Objectives

Learn to fetch data on the server using Leptos Resources and Server Functions. This exercise teaches SSR data fetching, async handling with Suspense/Transition, and API integration.

## Specs

Complete the TODOs in `app/src/domain/post/post_services.rs`:
- **`PostDto`** - Add missing fields (title, body, user_id) with proper derives
- **`get_posts`** - Implement the server function to fetch posts from JSONPlaceholder API

Study the reference implementations in `page_resource.rs` to see how Resources work with Suspense and Transition.

### Run the Program

```bash
cargo leptos watch
```

### Test the Program

```bash
cargo test
```

## Key Concepts

- Server Functions with `#[server]`
- Resources for async data fetching
- Suspense vs Transition for loading states