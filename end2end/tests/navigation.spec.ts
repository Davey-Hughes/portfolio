import { test, expect, type Page } from "@playwright/test";
import { openMenu } from "./helpers";

test.describe("Navigation", () => {
  test("should navigate to About page", async ({ page }) => {
    await page.goto("/", { waitUntil: "networkidle" });

    // Click on About link
    await page.click('nav a[href="/about"]');

    // Check URL changed
    await expect(page).toHaveURL("/about");

    // Check that about content is visible
    await expect(page.locator(".about-container")).toBeVisible();
  });

  test("should navigate to Contact page", async ({ page }) => {
    await page.goto("/", { waitUntil: "networkidle" });

    // Click on Contact link
    await page.click('nav a[href="/contact"]');

    // Check URL changed
    await expect(page).toHaveURL("/contact");

    // Check that contact info is visible
    await expect(page.locator(".contact-container")).toBeVisible();
  });

  test("should navigate back to home from About", async ({ page }) => {
    await page.goto("/about", { waitUntil: "networkidle" });

    // Click on home/brand link
    await page.click('nav a[href="/"]');

    // Check URL is back to home
    await expect(page).toHaveURL("/");
  });

  test("should maintain navigation across all pages", async ({ page }) => {
    const pages = ["/", "/about", "/contact"];

    for (const pagePath of pages) {
      await page.goto(pagePath, { waitUntil: "networkidle" });
      
      // Navigation should always be visible
      await expect(page.locator("nav.navbar")).toBeVisible();
      
      // Brand link should always be present
      await expect(page.locator(".nav-brand")).toBeVisible();
    }
  });
});

const menuButton = (page: Page) => page.locator(".nav-menu");
const navLinks = (page: Page) => page.locator(".nav-links");
const navLink = (page: Page, name: string) =>
  navLinks(page).getByRole("link", { name, exact: true });

/** The left edge of the nav link called `name`. */
const leftOf = async (page: Page, name: string) =>
  (await navLink(page, name).boundingBox())!.x;

test.describe("Nav links", () => {
  test("lists galleries, text pages, About and Contact in a row on a wide screen", async ({
    page,
  }) => {
    for (const width of [960, 1280]) {
      await page.setViewportSize({ width, height: 800 });
      await page.goto("/", { waitUntil: "networkidle" });

      await expect(navLinks(page).locator("a")).toHaveText([
        "nature",
        "Open Source",
        "talks",
        "About",
        "Contact",
      ]);
      await expect(menuButton(page)).toBeHidden();
      const tops = await navLinks(page)
        .locator("a")
        .evaluateAll((links) => links.map((a) => a.getBoundingClientRect().top));
      expect(new Set(tops).size, "the links are not in one row").toBe(1);
    }
  });

  test("keeps its links as the browser takes over each kind of page", async ({ page }) => {
    const problems: string[] = [];
    page.on("pageerror", (error) => problems.push(String(error)));
    page.on("console", (message) => {
      // The not-found page's own 404 is one of these.
      const expected = message.text().includes("the server responded with a status of 404");
      if (["warning", "error"].includes(message.type()) && !expected) {
        problems.push(message.text());
      }
    });
    const requests: string[] = [];
    page.on("request", (request) => {
      if (request.url().includes("/api/get_galleries")) requests.push(page.url());
    });

    for (const path of [
      "/",
      "/gallery/nature",
      "/gallery/home/laika",
      "/about",
      "/contact",
      "/talks",
      "/no-such-page",
    ]) {
      await page.goto(path, { waitUntil: "networkidle" });
      const links = await navLinks(page)
        .locator("a")
        .evaluateAll((all) => all.map((a) => [a.textContent, a.getAttribute("href")]));
      expect(links, path).toEqual([
        ["nature", "/gallery/nature"],
        ["Open Source", "/open-source"],
        ["talks", "/talks"],
        ["About", "/about"],
        ["Contact", "/contact"],
      ]);
    }
    expect(problems).toEqual([]);
    expect(requests).toEqual([]);

    // The router is at work: a link in the nav goes to its page without a reload.
    await page.evaluate(() => document.body.setAttribute("data-same-load", ""));
    await navLink(page, "nature").click();
    await expect(page).toHaveURL("/gallery/nature");
    await expect(page.locator("main h1")).toHaveText("NATURE");
    await expect(page.locator("body")).toHaveAttribute("data-same-load", "");
  });

  test("moves from one text page to another", async ({ page }) => {
    await page.goto("/open-source", { waitUntil: "networkidle" });
    await expect(page.locator("main h1")).toHaveText("Open Source");
    await expect(navLink(page, "Open Source")).toHaveAttribute("aria-current", "page");

    await navLink(page, "talks").click();

    await expect(page).toHaveURL("/talks");
    await expect(page.locator("main h1")).toHaveText("talks");
    await expect(navLink(page, "talks")).toHaveAttribute("aria-current", "page");
    await expect(navLink(page, "Open Source")).not.toHaveAttribute("aria-current");
  });
});

test.describe("Small-screen menu", () => {
  for (const width of [390, 959]) {
    test(`puts the links behind a button at ${width}px`, async ({ page }) => {
      await page.setViewportSize({ width, height: 844 });
      await page.goto("/contact", { waitUntil: "networkidle" });

      await expect(menuButton(page)).toBeVisible();
      await expect(navLinks(page)).toBeHidden();

      const bar = (await page.locator(".navbar").boundingBox())!;
      expect(bar.height).toBeLessThan(70);
      const content = (await page.locator("main > *").first().boundingBox())!;
      expect(content.y).toBeGreaterThanOrEqual(bar.y + bar.height);
    });

    test(`opens in two columns under the bar at ${width}px`, async ({ page }) => {
      await page.setViewportSize({ width, height: 844 });
      await page.goto("/contact", { waitUntil: "networkidle" });
      await openMenu(page);

      const bar = (await page.locator(".navbar").boundingBox())!;
      const panel = (await navLinks(page).boundingBox())!;
      expect(panel).toMatchObject({ x: 0, y: bar.y + bar.height, width });

      const pages = await leftOf(page, "Open Source");
      expect(await leftOf(page, "nature")).toBeLessThan(pages);
      for (const name of ["talks", "About", "Contact"]) {
        expect(await leftOf(page, name), name).toBe(pages);
      }
      // Both columns start at the top.
      expect((await navLink(page, "nature").boundingBox())!.y).toBe(
        (await navLink(page, "Open Source").boundingBox())!.y,
      );
    });
  }

  test("shows three lines while closed and an X while open", async ({ page }) => {
    await page.setViewportSize({ width: 390, height: 844 });
    await page.goto("/contact", { waitUntil: "networkidle" });
    const symbol = menuButton(page).locator("svg");
    const lines = symbol.locator(".nav-menu-lines");
    const x = symbol.locator(".nav-menu-x");
    const right = (box: { x: number; width: number }) => box.x + box.width;

    await expect(menuButton(page)).toHaveAccessibleName("Menu");
    await expect(lines).toBeVisible();
    await expect(x).toBeHidden();
    const button = (await menuButton(page).boundingBox())!;
    expect(button.width).toBeGreaterThanOrEqual(44);
    expect(button.height).toBeGreaterThanOrEqual(44);
    // As far from the right of the bar as the site's name is from the left.
    const margin = (await page.locator(".nav-brand").boundingBox())!.x;
    const closed = (await symbol.boundingBox())!;
    expect(right(closed)).toBe(390 - margin);

    await openMenu(page);
    await expect(menuButton(page)).toHaveAccessibleName("Menu");
    await expect(lines).toBeHidden();
    await expect(x).toBeVisible();
    expect(await symbol.boundingBox()).toEqual(closed);
  });

  test("shows keyboard focus on its button", async ({ page }) => {
    await page.setViewportSize({ width: 390, height: 844 });
    await page.goto("/contact", { waitUntil: "networkidle" });
    await page.locator(".nav-brand").focus();
    await page.keyboard.press("Tab");

    await expect(menuButton(page)).toBeFocused();
    await expect(menuButton(page)).toHaveCSS("outline-style", "solid");
    await expect(menuButton(page)).toHaveCSS("outline-width", "2px");
  });

  test("tells assistive technology whether it is open", async ({ page, browserName }) => {
    test.skip(browserName !== "chromium", "reads Chromium's accessibility tree");
    await page.setViewportSize({ width: 390, height: 844 });
    await page.goto("/contact", { waitUntil: "networkidle" });
    // The browser works this out from `popovertarget`, with no attribute to read.
    const cdp = await page.context().newCDPSession(page);
    const expanded = async () => {
      const { nodes } = await cdp.send("Accessibility.getFullAXTree");
      const button = nodes.find((n) => n.role?.value === "button" && n.name?.value === "Menu");
      return button?.properties?.find((p) => p.name === "expanded")?.value.value;
    };

    expect(await expanded()).toBe(false);
    await openMenu(page);
    expect(await expanded()).toBe(true);
  });

  test("closes on Escape, on its button and on a tap outside", async ({ page }) => {
    await page.setViewportSize({ width: 390, height: 844 });
    await page.goto("/contact", { waitUntil: "networkidle" });

    for (const close of [
      () => page.keyboard.press("Escape"),
      () => menuButton(page).click(),
      () => page.mouse.click(5, 800),
    ]) {
      await openMenu(page);
      await close();
      await expect(navLinks(page)).toBeHidden();
    }
  });

  test("closes when one of its links is followed, without a reload", async ({ page }) => {
    await page.setViewportSize({ width: 390, height: 844 });
    await page.goto("/contact", { waitUntil: "networkidle" });
    // Gone if the page is loaded again.
    await page.evaluate(() => document.body.setAttribute("data-same-load", ""));

    await openMenu(page);
    await navLink(page, "talks").click();

    await expect(page).toHaveURL("/talks");
    await expect(page.locator("main h1")).toHaveText("talks");
    await expect(navLinks(page)).toBeHidden();
    await expect(page.locator("body")).toHaveAttribute("data-same-load", "");
  });

  test("closes when the browser goes back or forward", async ({ page }) => {
    await page.setViewportSize({ width: 390, height: 844 });
    await page.goto("/open-source", { waitUntil: "networkidle" });
    await openMenu(page);
    await navLink(page, "talks").click();
    await expect(page.locator("main h1")).toHaveText("talks");

    await openMenu(page);
    await page.goBack();
    await expect(page).toHaveURL("/open-source");
    await expect(page.locator("main h1")).toHaveText("Open Source");
    await expect(navLinks(page)).toBeHidden();

    await openMenu(page);
    await page.goForward();
    await expect(page).toHaveURL("/talks");
    await expect(page.locator("main h1")).toHaveText("talks");
    await expect(navLinks(page)).toBeHidden();
  });

  test("becomes the usual row when the window grows with it open", async ({ page }) => {
    const row = () =>
      navLinks(page)
        .locator("a")
        .evaluateAll((links) =>
          links.map((a) => {
            const { x, y, width, height } = a.getBoundingClientRect();
            return [x, y, width, height].map(Math.round);
          }),
        );
    // Either side of the widths where the bar's own margins change.
    for (const width of [960, 1280, 1600]) {
      await page.setViewportSize({ width, height: 844 });
      await page.goto("/contact", { waitUntil: "networkidle" });
      const usual = await row();

      await page.setViewportSize({ width: 390, height: 844 });
      await openMenu(page);
      await page.setViewportSize({ width, height: 844 });

      expect(await row(), `${width}px`).toEqual(usual);
      await expect(menuButton(page)).toBeHidden();
    }

    await navLink(page, "About").click();
    await expect(page).toHaveURL("/about");
    await expect(navLinks(page)).toBeVisible();
    await page.locator(".nav-brand").click();
    await expect(page).toHaveURL("/");
  });
});
