import { test, expect } from "@playwright/test";

const TEST_PAGE = "/test";

/* ========================================================== */
/*                     ✨ FUNCTIONS ✨                        */
/* ========================================================== */

test.describe("Checkbox Demo", () => {
  test.beforeEach(async ({ page }) => {
    await page.goto(TEST_PAGE);
    // Wait for WASM hydration to complete
    await page.waitForLoadState("networkidle");
  });

  test("should display the section heading", async ({ page }) => {
    const heading = page.getByRole("heading", { name: "Checkbox" });
    await expect(heading).toBeVisible();
  });

  test("Item 1 should be checked by default", async ({ page }) => {
    const checkbox = page.locator("#item1");
    await expect(checkbox).toBeVisible();
    await expect(checkbox).toHaveAttribute("aria-checked", "true");
  });

  test("Item 2 should be unchecked by default", async ({ page }) => {
    const checkbox = page.locator("#item2");
    await expect(checkbox).toBeVisible();
    await expect(checkbox).toHaveAttribute("aria-checked", "false");
  });

  test("should toggle Item 1 from checked to unchecked", async ({ page }) => {
    const checkbox = page.locator("#item1");

    await expect(checkbox).toHaveAttribute("aria-checked", "true");
    await checkbox.click();
    await expect(checkbox).toHaveAttribute("aria-checked", "false");
  });

  test("should toggle Item 2 from unchecked to checked", async ({ page }) => {
    const checkbox = page.locator("#item2");

    await expect(checkbox).toHaveAttribute("aria-checked", "false");
    await checkbox.click();
    await expect(checkbox).toHaveAttribute("aria-checked", "true");
  });

  test("should toggle checkbox multiple times", async ({ page }) => {
    const checkbox = page.locator("#item2");

    await expect(checkbox).toHaveAttribute("aria-checked", "false");

    await checkbox.click();
    await expect(checkbox).toHaveAttribute("aria-checked", "true");

    await checkbox.click();
    await expect(checkbox).toHaveAttribute("aria-checked", "false");

    await checkbox.click();
    await expect(checkbox).toHaveAttribute("aria-checked", "true");
  });

  test("disabled checkboxes should not be clickable", async ({ page }) => {
    const disabledChecked = page.locator("#disabled1");
    const disabledUnchecked = page.locator("#disabled2");

    // Verify they are disabled
    await expect(disabledChecked).toBeDisabled();
    await expect(disabledUnchecked).toBeDisabled();

    // Verify their states
    await expect(disabledChecked).toHaveAttribute("aria-checked", "true");
    await expect(disabledUnchecked).toHaveAttribute("aria-checked", "false");
  });
});
