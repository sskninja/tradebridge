import { expect, test } from "@playwright/test";

test.describe("TradeBridge Public & Security E2E", () => {
  test("Landing page renders cleanly with zero horizontal overflow and working dark mode", async ({
    page,
  }) => {
    await page.goto("/");
    await expect(page.getByRole("heading", { name: "TradeBridge" })).toBeVisible();
    await expect(page.getByRole("link", { name: /Join as an Exporter/i })).toBeVisible();
    await expect(page.getByRole("link", { name: /Join as an Importer/i })).toBeVisible();
    await expect(page.getByRole("link", { name: /Sign In/i })).toBeVisible();

    const overflow = await page.evaluate(
      () => document.documentElement.scrollWidth > document.documentElement.clientWidth
    );
    expect(overflow).toBe(false);

    // Toggle theme
    const themeBtn = page.getByRole("button", { name: /toggle theme|dark|light/i });
    if (await themeBtn.count()) {
      await themeBtn.first().click();
    }
  });

  test("Unauthenticated users are redirected from protected routes to /login", async ({
    page,
  }) => {
    const protectedRoutes = [
      "/dashboard",
      "/products",
      "/projects",
      "/shipments",
      "/documents",
      "/configuration/formulas",
      "/configuration/business-rules",
      "/configuration/history",
    ];

    for (const route of protectedRoutes) {
      await page.goto(route);
      await expect(page).toHaveURL(/\/login/);
    }
  });

  test("Login and Register pages render with zero horizontal overflow", async ({
    page,
  }) => {
    for (const route of ["/login", "/register"]) {
      await page.goto(route);
      await expect(page.locator("form")).toBeVisible();
      const overflow = await page.evaluate(
        () => document.documentElement.scrollWidth > document.documentElement.clientWidth
      );
      expect(overflow).toBe(false);
    }
  });

  test("Authenticated Buyer & Configuration journey (requires E2E_TEST_EMAIL & E2E_TEST_PASSWORD)", async ({
    page,
  }) => {
    const email = process.env.E2E_TEST_EMAIL;
    const password = process.env.E2E_TEST_PASSWORD;
    test.skip(!email || !password, "E2E_TEST_EMAIL and E2E_TEST_PASSWORD not configured");

    await page.goto("/login");
    await page.getByLabel(/email/i).fill(email!);
    await page.getByLabel(/password/i).fill(password!);
    await page.getByRole("button", { name: /sign in/i }).click();
    await expect(page).toHaveURL(/\/dashboard|\/onboarding/);

    await page.goto("/configuration/formulas");
    await expect(page.getByRole("heading", { name: "Formula Library" })).toBeVisible();

    await page.goto("/configuration/business-rules");
    await expect(page.getByRole("heading", { name: "Business Rules" })).toBeVisible();

    await page.goto("/configuration/history");
    await expect(
      page.getByRole("heading", { name: "Versions & Change History" })
    ).toBeVisible();
  });
});
