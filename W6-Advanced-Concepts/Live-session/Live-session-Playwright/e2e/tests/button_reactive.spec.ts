import { test, expect } from "@playwright/test";

test.describe("Button Reactive Demo", () => {
  test.beforeEach(async ({ page }) => {
    await page.goto("/test");
    // Wait for WASM hydration to complete
    await page.waitForLoadState("networkidle");
  });

  test("should display the section heading", async ({ page }) => {
    const heading = page.getByRole("heading", { name: "Button Reactive" });
    await expect(heading).toBeVisible();
  });

  test("should display initial count of 0", async ({ page }) => {
    const button = page.getByRole("button", { name: /Click Me: 0/ });
    await expect(button).toBeVisible();
  });

  test("should increment count on click", async ({ page }) => {
    const button = page.getByRole("button", { name: /Click Me:/ });

    await expect(button).toHaveText("Click Me: 0");

    await button.click();
    await expect(button).toHaveText("Click Me: 1");

    await button.click();
    await expect(button).toHaveText("Click Me: 2");

    await button.click();
    await expect(button).toHaveText("Click Me: 3");
  });

  test("should handle rapid clicks", async ({ page }) => {
    const button = page.getByRole("button", { name: /Click Me:/ });

    // Click 10 times rapidly
    for (let i = 0; i < 10; i++) {
      await button.click();
    }

    await expect(button).toHaveText("Click Me: 10");
  });
});
