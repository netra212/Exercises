import { Locator, Page } from "@playwright/test";

export class HomePage {
  readonly page: Page;

  // Navigation
  readonly homeLink: Locator;
  readonly testLink: Locator;
  readonly themeToggle: Locator;

  // Page sections
  readonly pageTitle: Locator;
  readonly badgeSection: Locator;
  readonly buttonSection: Locator;
  readonly cardSection: Locator;

  // Demo components
  readonly badge: Locator;
  readonly button: Locator;
  readonly card: Locator;
  readonly cardTitle: Locator;
  readonly cardDescription: Locator;
  readonly cardCancelButton: Locator;
  readonly cardConfirmButton: Locator;

  constructor(page: Page) {
    this.page = page;

    // Navigation
    this.homeLink = page.getByRole("link", { name: "Home" });
    this.testLink = page.getByRole("link", { name: "Test" });
    this.themeToggle = page.locator("img").first();

    // Page sections
    this.pageTitle = page.getByRole("heading", { name: "Component Demos" });
    this.badgeSection = page.getByRole("heading", { name: "Badge" });
    this.buttonSection = page.getByRole("heading", { name: "Button", exact: true });
    this.cardSection = page.getByRole("heading", { name: "Card", exact: true });

    // Demo components
    this.badge = page.locator("text=Default").first();
    this.button = page.getByRole("button", { name: "Button" });
    this.card = page.getByRole("heading", { name: "Card Title" }).locator("..");
    this.cardTitle = page.getByRole("heading", { name: "Card Title" });
    this.cardDescription = page.getByText("Hello, this is a more detailed");
    this.cardCancelButton = page.getByRole("button", { name: "Cancel" });
    this.cardConfirmButton = page.getByRole("button", { name: "Confirm" });
  }

  async goto() {
    await this.page.goto("/");
  }

  async navigateToTest() {
    await this.testLink.click();
  }

  async toggleTheme() {
    await this.themeToggle.click();
  }
}
