import { test, expect } from "@playwright/test";
import { HomePage } from "./fixtures/home_page";

test.describe("Home Page", () => {
  test("should display the page title", async ({ page }) => {
    const homePage = new HomePage(page);
    await homePage.goto();

    await expect(homePage.pageTitle).toBeVisible();
    await expect(homePage.pageTitle).toHaveText("Component Demos");
  });

  test("should have navigation links", async ({ page }) => {
    const homePage = new HomePage(page);
    await homePage.goto();

    await expect(homePage.homeLink).toBeVisible();
    await expect(homePage.testLink).toBeVisible();
  });
});

test.describe("Badge Demo", () => {
  test("should display the badge component", async ({ page }) => {
    const homePage = new HomePage(page);
    await homePage.goto();

    await expect(homePage.badgeSection).toBeVisible();
    await expect(homePage.badge).toBeVisible();
    await expect(homePage.badge).toHaveText("Default");
  });
});

test.describe("Button Demo", () => {
  test("should display the button component", async ({ page }) => {
    const homePage = new HomePage(page);
    await homePage.goto();

    await expect(homePage.buttonSection).toBeVisible();
    await expect(homePage.button).toBeVisible();
    await expect(homePage.button).toHaveText("Button");
  });

  test("button should be clickable", async ({ page }) => {
    const homePage = new HomePage(page);
    await homePage.goto();

    await expect(homePage.button).toBeEnabled();
    await homePage.button.click();
  });
});

test.describe("Card Demo", () => {
  test("should display the card component", async ({ page }) => {
    const homePage = new HomePage(page);
    await homePage.goto();

    await expect(homePage.cardSection).toBeVisible();
    await expect(homePage.cardTitle).toBeVisible();
    await expect(homePage.cardTitle).toHaveText("Card Title");
  });

  test("should display card description", async ({ page }) => {
    const homePage = new HomePage(page);
    await homePage.goto();

    await expect(homePage.cardDescription).toBeVisible();
    await expect(homePage.cardDescription).toContainText(
      "Hello, this is a more detailed description"
    );
  });

  test("should have Cancel and Confirm buttons", async ({ page }) => {
    const homePage = new HomePage(page);
    await homePage.goto();

    await expect(homePage.cardCancelButton).toBeVisible();
    await expect(homePage.cardCancelButton).toHaveText("Cancel");

    await expect(homePage.cardConfirmButton).toBeVisible();
    await expect(homePage.cardConfirmButton).toHaveText("Confirm");
  });

  test("card buttons should be clickable", async ({ page }) => {
    const homePage = new HomePage(page);
    await homePage.goto();

    await expect(homePage.cardCancelButton).toBeEnabled();
    await expect(homePage.cardConfirmButton).toBeEnabled();

    await homePage.cardCancelButton.click();
    await homePage.cardConfirmButton.click();
  });
});
