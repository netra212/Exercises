+++
title = "install tailwind"
description = "Exercise for install tailwind"
+++

## Quick Start


### 1. Installation

```bash
pnpm i
```


### 2. Run the App


Run first `npx @tailwindcss/cli -i ./input.css -o ./output.css --watch`.

In a new terminal, run `trunk serve --open` to run this example.

## Task

Follow the TODO comments in `tests/tailwind_tests.rs` to implement the helper functions that return the correct Tailwind CSS class strings.

## Tests

Run tests with:
```bash
wasm-pack test --node
```