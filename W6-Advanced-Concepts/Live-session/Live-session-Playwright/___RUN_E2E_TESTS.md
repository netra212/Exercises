# E2E Tests with Playwright

## Prerequisites

1. Start the Leptos server:
```bash
cargo leptos watch
```

2. Install dependencies (first time only):
```bash
cd e2e
pnpm install
npx playwright install chromium
```

## Running Tests

```bash
cd e2e

# Headless (CI mode)
pnpm test

# With browser visible
pnpm test:headed

# Interactive UI mode
pnpm test:ui
```

## Run Specific Test File

```bash
cd e2e

# Run only button reactive tests
npx playwright test button_reactive.spec.ts

# Run only demos tests
npx playwright test demos.spec.ts
```

## With cargo-leptos

```bash
cargo leptos end-to-end
```
