import { test, expect, type Locator, type Page } from "@playwright/test";

// Relies on the pages/open-source.toml and pages/talks.toml that
// `cargo run --example gen_fixtures` writes next to the fixture config; see
// FIXTURE_OPEN_SOURCE and FIXTURE_TALKS in examples/gen_fixtures.rs. The
// screenshot tests also need README_ASSETS_DIR, which serves the card's image.
test.describe("Open Source Page", () => {
  test("renders both sections in order", async ({ page }) => {
    await page.goto("/open-source", { waitUntil: "networkidle" });

    await expect(page.locator(".cards-page h1")).toHaveText("Open Source");
    await expect(page.locator(".oss-intro")).toContainText(
      "Fixture intro for the end-to-end suite.",
    );
    await expect(page.locator(".oss-section h2")).toHaveText([
      "Projects",
      "Contributions",
    ]);
  });

  test("links a card name when it has a url", async ({ page }) => {
    await page.goto("/open-source", { waitUntil: "networkidle" });

    const link = page.locator(".oss-card h3 a", { hasText: "Fixture Project" });
    await expect(link).toHaveAttribute("href", "https://example.com/fixture-project");
    await expect(link).toHaveAttribute("target", "_blank");
    await expect(link).toHaveAttribute("rel", "noopener");
  });

  test("renders a card name as text when it has no url", async ({ page }) => {
    await page.goto("/open-source", { waitUntil: "networkidle" });

    const card = page.locator(".oss-card", { hasText: "Unlinked Upstream" });
    await expect(card.locator("h3")).toHaveText("Unlinked Upstream");
    await expect(card.locator("h3 a")).toHaveCount(0);
    await expect(card.locator(".oss-website")).toHaveCount(0);
  });

  test("links a card's website by its bare domain", async ({ page }) => {
    await page.goto("/open-source", { waitUntil: "networkidle" });

    const card = page.locator(".oss-card", { hasText: "Fixture Project" });
    const site = card.locator(".oss-website a");
    await expect(site).toHaveText("fixture-project.example");
    await expect(site).toHaveAttribute("href", "https://www.fixture-project.example/");
    await expect(site).toHaveAttribute("target", "_blank");
    await expect(site).toHaveAttribute("rel", "noopener");
    // The website sits beside the heading, not in it: the heading stays the name.
    await expect(card.locator("h3")).toHaveText("Fixture Project");
  });

  test("renders tags and highlights", async ({ page }) => {
    await page.goto("/open-source", { waitUntil: "networkidle" });

    const project = page.locator(".oss-card", { hasText: "Fixture Project" });
    await expect(project.locator(".oss-tags li")).toHaveText(["Rust", "Leptos"]);

    const highlight = page.locator(".oss-highlights a", {
      hasText: "#1 Fixture highlight",
    });
    await expect(highlight).toHaveAttribute(
      "href",
      "https://example.com/fixture-upstream/pull/1",
    );
  });

  test("renders a summary's Markdown", async ({ page }) => {
    const errors: string[] = [];
    page.on("console", (message) => {
      if (message.type() === "error") errors.push(message.text());
    });
    page.on("pageerror", (error) => errors.push(error.message));
    await page.goto("/open-source", { waitUntil: "networkidle" });

    const summary = page
      .locator(".oss-card", { hasText: "Markdown Upstream" })
      .locator(".oss-summary");
    const link = summary.locator("a");
    await expect(link).toHaveAttribute("href", "https://example.com/markdown-link");
    await expect(link).toHaveAttribute("target", "_blank");
    await expect(link).toHaveAttribute("rel", "noopener");
    await expect(summary.locator("br")).toHaveCount(1);
    await expect(summary.locator("li")).toHaveText(["First point", "Second point"]);

    // Bullets that show, inside the text column, with space between the list and
    // the line above it. The cards' own list turns bullets off for what is in it.
    const list = summary.locator("ul");
    expect(await list.evaluate((el) => getComputedStyle(el).listStyleType)).toBe("disc");
    const box = (await summary.boundingBox())!;
    const above = (await summary.locator("p").boundingBox())!;
    const item = (await summary.locator("li").first().boundingBox())!;
    const listBox = (await list.boundingBox())!;
    expect(item.x - box.x).toBeGreaterThan(10);
    expect(listBox.y - (above.y + above.height)).toBeGreaterThan(4);
    // The server's HTML hydrates as it is.
    expect(errors).toEqual([]);
  });

  test("/os permanently redirects to the page", async ({ page, request }) => {
    // The short link must be a real HTTP redirect, not a second copy of the page,
    // so the page keeps one canonical URL.
    const res = await request.get("/os", { maxRedirects: 0 });
    expect(res.status()).toBe(308);
    expect(res.headers()["location"]).toBe("/open-source");

    await page.goto("/os", { waitUntil: "networkidle" });
    await expect(page).toHaveURL("/open-source");
  });

  test("About has no link to the page", async ({ page }) => {
    await page.goto("/about", { waitUntil: "networkidle" });

    await expect(page.locator(".about-page h1")).toBeVisible();
    await expect(page.locator('main a[href="/open-source"]')).toHaveCount(0);
  });

  // Text pages share one route, so this is a change of its param, not of the page.
  test("a link from one text page to another shows the other page", async ({ page }) => {
    await page.goto("/open-source", { waitUntil: "networkidle" });
    // The marker only survives a client-side change; a full page load would show the
    // right page whether or not the change works.
    await page.evaluate(() => {
      (window as unknown as { stayed: boolean }).stayed = true;
      for (const slug of ["talks", "open-source"]) {
        const a = document.createElement("a");
        a.href = `/${slug}`;
        a.id = `to-${slug}`;
        a.textContent = slug;
        document.body.append(a);
      }
    });

    await page.click("#to-talks");
    await expect(page).toHaveURL("/talks");
    await expect(page.locator(".cards-page h1")).toHaveText("talks");
    await expect(page.locator(".oss-section h2")).toHaveText(["Talks"]);
    await expect(page.locator(".oss-card h3")).toHaveText(["Fixture Talk"]);
    await expect(page.locator(".oss-card h3")).toHaveId("fixture-talk");
    await expect(page.locator(".oss-intro")).toHaveCount(0);

    await page.click("#to-open-source");
    await expect(page.locator(".cards-page h1")).toHaveText("Open Source");
    await expect(page.locator(".oss-section h2")).toHaveText(["Projects", "Contributions"]);
    await expect(page.locator(".oss-image")).toHaveCount(2);
    await expect.poll(() => page.locator("main").getAttribute("aria-busy")).toBeNull();
    expect(await page.evaluate(() => (window as unknown as { stayed?: boolean }).stayed)).toBe(true);
  });

  test("keeps the 900px measure however narrow the content", async ({ page }) => {
    // .main-content is a column flexbox, so a child with auto margins shrinks to
    // its content unless told otherwise; short card summaries would then leave a
    // narrow column whose width moves with every edit. The fixture's long token
    // alone would push the column to full width, so strip everything but the
    // headings before measuring.
    await page.setViewportSize({ width: 1440, height: 900 });
    await page.goto("/open-source", { waitUntil: "networkidle" });
    await page.evaluate(() =>
      document
        .querySelectorAll(".oss-intro, .oss-card")
        .forEach((el) => el.remove()),
    );

    const box = await page.locator(".cards-page").boundingBox();
    expect(box?.width).toBe(900);
  });

  // The fixture's long unbroken token (intro, card name, tag, highlight) is what
  // gives this test teeth; see FIXTURE_OPEN_SOURCE.
  test("no horizontal scroll at phone width", async ({ page }) => {
    await page.setViewportSize({ width: 375, height: 667 });
    await page.goto("/open-source", { waitUntil: "networkidle" });
    await expect(page.locator(".oss-card").first()).toBeVisible();

    const overflows = await page.evaluate(
      () =>
        document.documentElement.scrollWidth >
        document.documentElement.clientWidth,
    );
    expect(overflows).toBe(false);
  });
});

test.describe("Open Source Page screenshots", () => {
  const SHOT = "/readme/fixture/shot.webp";
  const ALT = "The Fixture Project home page";
  const VIEW = "View the Fixture Project screenshot full screen";
  // A screenshot's address on the page: its path, then its file's version.
  const versioned = (path: string) => new RegExp(`^${path.replace(/\./g, "\\.")}\\?v=\\d+$`);

  const card = (page: Page) => page.locator(".oss-card", { hasText: "Fixture Project" });
  const plain = (page: Page) =>
    page.locator(".oss-card", { hasText: "Unlinked Upstream" });
  const button = (page: Page) => page.getByRole("button", { name: VIEW });
  // The path of the file the browser picked from a card's <picture>, not just the
  // fallback src; empty until it has picked.
  const shown = (l: Locator) =>
    l.evaluate((el: HTMLImageElement) => el.currentSrc && new URL(el.currentSrc).pathname);

  test("shows a screenshot only on the card that sets one", async ({ page }) => {
    await page.goto("/open-source", { waitUntil: "networkidle" });

    const img = card(page).locator(".oss-image img");
    await expect(img).toHaveAttribute("src", versioned(SHOT));
    await expect(img).toHaveAttribute("alt", ALT);
    await expect(img).toHaveAttribute("loading", "lazy");
    await expect(img).toHaveAttribute("decoding", "async");
    // The file is really served, not just referenced.
    await expect
      .poll(() => img.evaluate((el: HTMLImageElement) => el.naturalWidth))
      .toBe(8);
    await expect(card(page).getByRole("button", { name: VIEW })).toBeVisible();

    // Fixture Project and the inverted Fixture Upstream.
    await expect(page.locator(".oss-image")).toHaveCount(2);
    await expect(plain(page).locator("img, .oss-card-text")).toHaveCount(0);
  });

  test("takes a reload's screenshot from the browser's cache", async ({
    page,
    browserName,
  }) => {
    // Firefox's image cache answers the reload without a Resource Timing entry, so
    // there is nothing to read there.
    test.skip(browserName === "firefox", "no timing entry for a cached image");
    // Checked with the server on every load, a screenshot showed up a round trip
    // after the text it sits beside.
    await page.goto("/open-source", { waitUntil: "networkidle" });
    const img = card(page).locator(".oss-image img");
    const width = () => img.evaluate((el: HTMLImageElement) => el.complete && el.naturalWidth);
    await expect.poll(width).toBe(8);

    await page.reload({ waitUntil: "networkidle" });
    await expect.poll(width).toBe(8);
    // Bytes that came over the network for it: none from the cache, a 304's headers
    // from a check with the server.
    const transferred = await img.evaluate((el: HTMLImageElement) =>
      performance
        .getEntriesByName(el.currentSrc)
        .map((entry) => (entry as PerformanceResourceTiming).transferSize),
    );
    expect(transferred).toEqual([0]);
  });

  test("inverts an image_invert screenshot on its card only", async ({ page }) => {
    // Desktop: the card shows image_card (16 px wide), full screen image (32 px).
    await page.setViewportSize({ width: 1280, height: 900 });
    await page.goto("/open-source", { waitUntil: "networkidle" });
    const filter = (l: Locator) => l.evaluate((el) => getComputedStyle(el).filter);
    const loaded = (l: Locator, width: number) =>
      expect.poll(() => l.evaluate((el: HTMLImageElement) => el.naturalWidth)).toBe(width);
    // The [r, g, b] the page shows at `at` (fractions of the element's box), read
    // from a screenshot the browser decodes, so what is checked is what is seen.
    const pixel = async (l: Locator, at: [number, number]) => {
      const png = (await l.screenshot({ animations: "disabled" })).toString("base64");
      return page.evaluate(
        async ([b64, [fx, fy]]) => {
          const shot = new Image();
          shot.src = `data:image/png;base64,${b64}`;
          await shot.decode();
          const canvas = document.createElement("canvas");
          canvas.width = shot.width;
          canvas.height = shot.height;
          const ctx = canvas.getContext("2d")!;
          ctx.drawImage(shot, 0, 0);
          const x = Math.floor(shot.width * fx);
          const y = Math.floor(shot.height * fy);
          return Array.from(ctx.getImageData(x, y, 1, 1).data.slice(0, 3));
        },
        [png, at] as const,
      );
    };
    const art = page
      .locator(".oss-card", { hasText: "Fixture Upstream" })
      .locator(".oss-image img");
    // The image is lazy, so it may not load until it is near the viewport.
    await art.scrollIntoViewIfNeeded();
    await loaded(art, 16); // art-card.webp, through image_card

    expect(await filter(card(page).locator(".oss-image img"))).toBe("none");
    expect(await filter(art)).toBe("invert(1) hue-rotate(180deg)");
    // fixture art: white in the middle, transparent around it. The white comes out
    // black on the white page, and the transparent edge stays page white.
    expect(Math.max(...(await pixel(art, [0.5, 0.5])))).toBeLessThan(40);
    expect(Math.min(...(await pixel(art, [0.1, 0.1])))).toBeGreaterThan(215);

    // Full screen the art shows as it is: white, on the viewer's dark overlay.
    await page
      .getByRole("button", { name: "View the Fixture Upstream screenshot full screen" })
      .click();
    const full = page.locator(".fullscreen-image");
    await loaded(full, 32); // art.webp, the image itself
    expect(await filter(full)).toBe("none");
    expect(Math.min(...(await pixel(full, [0.5, 0.5])))).toBeGreaterThan(215);
  });

  test("shows image_card on the desktop card and opens image full screen", async ({
    page,
  }) => {
    await page.setViewportSize({ width: 1280, height: 900 });
    await page.goto("/open-source", { waitUntil: "networkidle" });
    const art = page
      .locator(".oss-card", { hasText: "Fixture Upstream" })
      .locator(".oss-image img");
    const full = page.locator(".fullscreen-image");

    await art.scrollIntoViewIfNeeded();
    await expect(
      page.locator(".oss-card", { hasText: "Fixture Upstream" }).locator("source"),
    ).toHaveAttribute("srcset", versioned("/readme/fixture/art-card.webp"));
    await expect.poll(() => shown(art)).toBe("/readme/fixture/art-card.webp");
    await page
      .getByRole("button", { name: "View the Fixture Upstream screenshot full screen" })
      .click();
    await expect(full).toHaveAttribute("src", versioned("/readme/fixture/art.webp"));
    await page.keyboard.press("Escape");
    await expect(page.locator(".fullscreen-overlay")).toHaveCount(0);

    // Fixture Project sets no image_card: the card and full screen show the same file.
    const shot = card(page).locator(".oss-image img");
    await expect.poll(() => shown(shot)).toBe(SHOT);
    await expect(card(page).locator("source")).toHaveCount(0);
    await button(page).click();
    await expect(full).toHaveAttribute("src", versioned(SHOT));
  });

  test("shows image on the full-width card at phone width", async ({ page }) => {
    await page.setViewportSize({ width: 375, height: 667 });
    await page.goto("/open-source", { waitUntil: "networkidle" });
    const art = page
      .locator(".oss-card", { hasText: "Fixture Upstream" })
      .locator(".oss-image img");

    // image_card is made for the desktop slot; the full-width phone card at 2x or 3x
    // density needs more pixels than that.
    await art.scrollIntoViewIfNeeded();
    await expect.poll(() => shown(art)).toBe("/readme/fixture/art.webp");
  });

  test("sets the screenshot right of the text on desktop", async ({ page }) => {
    await page.setViewportSize({ width: 1280, height: 900 });
    await page.goto("/open-source", { waitUntil: "networkidle" });

    const img = (await card(page).locator(".oss-image img").boundingBox())!;
    const text = (await card(page).locator(".oss-card-text").boundingBox())!;
    const box = (await card(page).boundingBox())!;
    const plainHead = (await plain(page).locator(".oss-card-head").boundingBox())!;

    expect(img.width).toBeCloseTo(340, 0);
    expect(img.height).toBeCloseTo(212, 0);
    expect(img.x - (text.x + text.width)).toBeCloseTo(28, 0);
    // This card's text is shorter than its screenshot, so both start at the top.
    expect(img.y).toBeCloseTo(box.y + 20, 0);
    expect(text.y).toBeCloseTo(box.y + 20, 0);
    // The text keeps the left edge of cards without an image.
    expect(text.x).toBeCloseTo(plainHead.x, 0);
  });

  test("centers the screenshot on text taller than it", async ({ page }) => {
    await page.setViewportSize({ width: 1280, height: 900 });
    await page.goto("/open-source", { waitUntil: "networkidle" });
    const upstream = page.locator(".oss-card", { hasText: "Fixture Upstream" });

    const img = (await upstream.locator(".oss-image img").boundingBox())!;
    const text = (await upstream.locator(".oss-card-text").boundingBox())!;
    // The fixture's summary is long enough to run past the screenshot.
    expect(text.height).toBeGreaterThan(img.height + 40);
    expect(img.y + img.height / 2).toBeCloseTo(text.y + text.height / 2, 0);
  });

  test("stacks the screenshot under the tags at phone width", async ({ page }) => {
    await page.setViewportSize({ width: 375, height: 667 });
    await page.goto("/open-source", { waitUntil: "networkidle" });

    const img = (await card(page).locator(".oss-image img").boundingBox())!;
    const tags = (await card(page).locator(".oss-tags").boundingBox())!;
    const box = (await card(page).boundingBox())!;

    expect(img.width).toBeCloseTo(box.width, 0);
    expect(img.height).toBeCloseTo(img.width * 0.625, 0);
    expect(img.y - (tags.y + tags.height)).toBeCloseTo(14, 0);
    // Only the card's own padding under the image: the closed viewer adds no row.
    expect(box.y + box.height - (img.y + img.height)).toBeCloseTo(20, 0);
  });

  test("opens full screen and closes back to the same place", async ({ page }) => {
    await page.setViewportSize({ width: 1280, height: 360 });
    await page.goto("/open-source", { waitUntil: "networkidle" });

    await button(page).evaluate((el) => el.scrollIntoView({ block: "center" }));
    const before = await page.evaluate(() => window.scrollY);
    expect(before).toBeGreaterThan(0);

    await button(page).click();
    const overlay = page.locator(".fullscreen-overlay");
    await expect(overlay).toBeVisible();
    const image = page.locator(".fullscreen-image");
    await expect(image).toHaveAttribute("src", versioned(SHOT));
    await expect(image).toHaveAttribute("alt", ALT);
    // No size is known for a screenshot, so it gets the default 10× zoom.
    await expect(page.locator(".zoom-label").last()).toHaveText("10×");
    // A one-finger drag must not scroll the page under the overlay.
    expect(await overlay.evaluate((el) => getComputedStyle(el).touchAction)).toBe(
      "none",
    );

    // The controls fade 1 s after the pointer last moved over the image.
    await image.hover();
    await page.locator(".fullscreen-close").click();
    await expect(overlay).toHaveCount(0);

    expect(await page.evaluate(() => window.scrollY)).toBe(before);
    await expect(button(page)).toBeInViewport();
    await expect(button(page)).toBeFocused();
  });

  test("keeps keyboard focus in the viewer and hands it back on close", async ({
    page,
  }) => {
    await page.goto("/open-source", { waitUntil: "networkidle" });

    await button(page).focus();
    await page.keyboard.press("Enter");
    const dialog = page.getByRole("dialog", { name: ALT });
    await expect(dialog).toBeVisible();
    await expect(dialog).toHaveAttribute("aria-modal", "true");

    const close = dialog.getByRole("button", { name: "Close" });
    const slider = dialog.getByRole("slider", { name: "Zoom" });
    await expect(close).toBeFocused();
    await page.keyboard.press("Tab");
    await expect(slider).toBeFocused();
    await page.keyboard.press("Tab");
    await expect(close).toBeFocused();
    await page.keyboard.press("Shift+Tab");
    await expect(slider).toBeFocused();

    await page.keyboard.press("Escape");
    await expect(dialog).toHaveCount(0);
    await expect(button(page)).toBeFocused();
  });

  test("marks the zoom slider when the keyboard is on it", async ({ page }) => {
    await page.goto("/open-source", { waitUntil: "networkidle" });
    // Hold the controls up: this is about the mark, not the fade.
    await page.addStyleTag({ content: ".fullscreen-controls.hidden { opacity: 1 !important; }" });

    await button(page).focus();
    await page.keyboard.press("Enter");
    const pill = page.locator(".zoom-slider-container");
    await expect(page.getByRole("button", { name: "Close" })).toBeFocused();
    const before = await pill.screenshot({ animations: "disabled" });

    await page.keyboard.press("Tab");
    await expect(page.getByRole("slider", { name: "Zoom" })).toBeFocused();
    const after = await pill.screenshot({ animations: "disabled" });

    expect(after.equals(before)).toBe(false);
  });

  test("keeps the slider's halo from bulging out of the pill on phones", async ({ page }) => {
    await page.setViewportSize({ width: 375, height: 667 });
    await page.goto("/open-source", { waitUntil: "networkidle" });
    // Hold the controls up: this is about the mark, not the fade.
    await page.addStyleTag({ content: ".fullscreen-controls.hidden { opacity: 1 !important; }" });
    await button(page).focus();
    await page.keyboard.press("Enter");
    await expect(page.getByRole("button", { name: "Close" })).toBeFocused();

    // The pill is short on phones. Three rows above it and three below, starting
    // a pixel clear of its edge, must not change when the halo appears.
    const pill = (await page.locator(".zoom-slider-container").boundingBox())!;
    const strips = [pill.y - 5, pill.y + pill.height + 2].map((y) => ({
      x: pill.x,
      y,
      width: pill.width,
      height: 3,
    }));
    // The pill itself too, so the test fails if the halo is gone altogether.
    const shoot = () =>
      Promise.all(
        [pill, ...strips].map((clip) => page.screenshot({ clip, animations: "disabled" })),
      );
    const before = await shoot();

    await page.keyboard.press("Tab");
    await expect(page.getByRole("slider", { name: "Zoom" })).toBeFocused();
    const after = await shoot();

    // [the pill, the strip above, the strip below]
    expect(after.map((shot, i) => shot.equals(before[i]))).toEqual([false, true, true]);
  });

  test("keeps the keyboard-focused control visible when the controls fade", async ({
    page,
  }) => {
    await page.goto("/open-source", { waitUntil: "networkidle" });

    await button(page).focus();
    await page.keyboard.press("Enter");
    const close = page.getByRole("button", { name: "Close" });
    const controls = page.locator(".fullscreen-controls");
    await expect(close).toBeFocused();

    // The controls fade 1 s after opening; the slider's pill goes, the ✕ stays.
    await expect(controls).toHaveClass(/hidden/);
    await expect(controls).toHaveCSS("opacity", "0");
    await expect(close).toHaveCSS("opacity", "1");

    await page.keyboard.press("Tab");
    await expect(close).toHaveCSS("opacity", "0");
    await expect(controls).toHaveCSS("opacity", "1");
  });

  test("leaves Back and Forward keys to the browser while the viewer is open", async ({
    page,
  }) => {
    await page.goto("/open-source", { waitUntil: "networkidle" });

    await button(page).focus();
    await page.keyboard.press("Enter");
    await expect(page.getByRole("button", { name: "Close" })).toBeFocused();

    // Synthetic events, so a Back that gets through doesn't really go back.
    const prevented = await page.evaluate(() =>
      [
        { key: "ArrowLeft" },
        { key: "ArrowLeft", altKey: true },
        { key: "ArrowRight", altKey: true },
        { key: "ArrowLeft", metaKey: true },
        { key: "ArrowDown", altKey: true },
      ].map((init) => {
        const event = new KeyboardEvent("keydown", { ...init, bubbles: true, cancelable: true });
        document.activeElement!.dispatchEvent(event);
        return event.defaultPrevented;
      }),
    );
    // Alt or ⌘ with Left/Right is Back/Forward. Plain arrows and Alt+Down scroll
    // the page behind, so the viewer keeps them.
    expect(prevented).toEqual([true, false, false, false, true]);
  });

  test("keys don't scroll the page behind the viewer", async ({ page }) => {
    await page.setViewportSize({ width: 1280, height: 360 });
    await page.goto("/open-source", { waitUntil: "networkidle" });

    await button(page).evaluate((el) => el.scrollIntoView({ block: "center" }));
    const before = await page.evaluate(() => window.scrollY);
    expect(before).toBeGreaterThan(0);

    await button(page).focus();
    await page.keyboard.press("Enter");
    await expect(page.locator(".fullscreen-overlay")).toBeVisible();

    // Whatever has focus in the viewer: the ✕ first, then the slider, which keeps
    // its own arrow, Page and Home/End keys, but not Space, and not with Ctrl.
    const scrollKeys = ["PageUp", "Home", "ArrowUp", "PageDown", "End", "ArrowDown"];
    for (const key of scrollKeys) await page.keyboard.press(key);
    // One direction only: a pair could scroll away and back if it got through.
    await page.keyboard.press("Alt+ArrowDown");
    await page.keyboard.press("Tab");
    await page.keyboard.press("Space");
    await page.keyboard.press("Control+Home");
    await page.keyboard.press("Control+End");
    await page.keyboard.press("Control+ArrowDown");
    // Keyboard scrolling can be animated; give it time to show up.
    await page.waitForTimeout(300);
    expect(await page.evaluate(() => window.scrollY)).toBe(before);

    await page.keyboard.press("ArrowRight");
    await expect(page.locator(".zoom-slider")).not.toHaveValue("1");
  });

  test("opens from the keyboard, closes on Escape, and reopens unzoomed", async ({
    page,
  }) => {
    await page.goto("/open-source", { waitUntil: "networkidle" });

    await button(page).focus();
    await page.keyboard.press("Enter");
    const overlay = page.locator(".fullscreen-overlay");
    await expect(overlay).toBeVisible();

    await page.locator(".zoom-slider").fill("3");
    await expect(page.locator(".fullscreen-image")).toHaveAttribute(
      "style",
      /scale\(3\)/,
    );

    await page.keyboard.press("Escape");
    await expect(overlay).toHaveCount(0);

    await button(page).click();
    await expect(page.locator(".zoom-slider")).toHaveValue("1");
  });

  test("keeps the viewer's zoom labels on one line at tablet width", async ({ page }) => {
    // The page's `overflow-wrap: anywhere` must not reach the viewer: at tablet
    // portrait widths the zoom pill is squeezed, and "10×" would break in two.
    await page.setViewportSize({ width: 820, height: 1180 });
    await page.goto("/open-source", { waitUntil: "networkidle" });

    await button(page).click();
    await expect(page.locator(".fullscreen-overlay")).toBeVisible();

    const lines = await page.locator(".zoom-label").evaluateAll((labels) =>
      labels.map((label) => {
        const range = document.createRange();
        range.selectNodeContents(label);
        return range.getClientRects().length;
      }),
    );
    expect(lines).toEqual([1, 1]);
  });
});

test.describe("Open Source Page heading links", () => {
  // Twice the pixels, so the ink checks below can tell half a pixel.
  test.use({ deviceScaleFactor: 2 });

  // Stands in for the browser's clipboard, which a headless browser may refuse to
  // write without a permission prompt: records what the page copies. "missing" takes
  // the clipboard away, as on a page served over plain http; "refusing" turns every
  // write down, as a browser does without permission.
  const fakeClipboard = (page: Page, kind: "working" | "missing" | "refusing" = "working") =>
    page.addInitScript((kind) => {
      const copied: string[] = [];
      (window as unknown as { copied: string[] }).copied = copied;
      Object.defineProperty(navigator, "clipboard", {
        configurable: true,
        value:
          kind === "missing"
            ? undefined
            : {
                writeText: (text: string) => {
                  if (kind === "refusing") return Promise.reject(new DOMException("No", "NotAllowedError"));
                  copied.push(text);
                  return Promise.resolve();
                },
              },
      });
    }, kind);
  const copied = (page: Page) =>
    page.evaluate(() => (window as unknown as { copied: string[] }).copied);
  const cardLink = (page: Page, name: string) =>
    page.getByRole("link", { name: `Copy link to the ${name} card` });
  const sectionLink = (page: Page, name: string) =>
    page.getByRole("link", { name: `Copy link to the ${name} section` });
  const heading = (page: Page, name: string) =>
    page.getByRole("heading", { name, exact: true });
  const opacity = (l: Locator) => l.evaluate((el) => getComputedStyle(el).opacity);
  // The middle of what is drawn (anything darker than a light grey) in a box of the
  // page, in page pixels from the top: where an icon or letters look to be, which
  // their boxes don't tell.
  const inkMiddle = async (page: Page, clip: { x: number; y: number; width: number; height: number }) => {
    const png = (await page.screenshot({ clip })).toString("base64");
    return page.evaluate(
      async ([b64, y]) => {
        const shot = new Image();
        shot.src = `data:image/png;base64,${b64}`;
        await shot.decode();
        const canvas = document.createElement("canvas");
        canvas.width = shot.width;
        canvas.height = shot.height;
        const ctx = canvas.getContext("2d")!;
        ctx.drawImage(shot, 0, 0);
        const { data } = ctx.getImageData(0, 0, shot.width, shot.height);
        const inked = [...Array(shot.height).keys()].filter((row) =>
          [...Array(shot.width).keys()].some((col) => data[(row * shot.width + col) * 4] < 200),
        );
        const middle = (inked[0] + inked[inked.length - 1] + 1) / 2;
        return y + middle / devicePixelRatio;
      },
      [png, clip.y] as const,
    );
  };
  // Where the fixed nav bar ends: what a heading must sit below to be seen.
  const navBottom = async (page: Page) =>
    (await page.locator(".navbar").boundingBox())!.y +
    (await page.locator(".navbar").boundingBox())!.height;

  test("each heading has an id its link points at", async ({ page }) => {
    await page.goto("/open-source", { waitUntil: "networkidle" });

    expect(
      await page.locator(".oss-section h2").evaluateAll((els) => els.map((el) => el.id)),
    ).toEqual(["projects", "contributions"]);
    await expect(heading(page, "Fixture Upstream")).toHaveId("fixture-upstream");
    await expect(cardLink(page, "Fixture Upstream")).toHaveAttribute(
      "href",
      "#fixture-upstream",
    );
    await expect(sectionLink(page, "Projects")).toHaveAttribute("href", "#projects");
  });

  test("shows a card's link icon left of its name on hover", async ({ page }) => {
    await page.setViewportSize({ width: 1280, height: 900 });
    await page.goto("/open-source", { waitUntil: "networkidle" });
    const link = cardLink(page, "Unlinked Upstream");
    const name = heading(page, "Unlinked Upstream");

    expect(await opacity(link)).toBe("0");
    await name.hover();
    await expect.poll(() => opacity(link)).toBe("1");

    const icon = (await link.boundingBox())!;
    const text = (await name.boundingBox())!;
    expect(icon.x + icon.width).toBeLessThanOrEqual(text.x);
    expect(text.x - (icon.x + icon.width)).toBeLessThan(12);
    // Level with the capitals: the U of Unlinked.
    const svg = (await link.locator(".icon-link").boundingBox())!;
    const iconMiddle = await inkMiddle(page, { ...svg, y: text.y, height: text.height });
    const capital = await inkMiddle(page, { ...text, width: 8 });
    expect(Math.abs(iconMiddle - capital)).toBeLessThanOrEqual(0.75);
    // In the page's side margin: the name keeps the left edge it had.
    const card = (await page.locator(".oss-card", { has: name }).boundingBox())!;
    expect(text.x).toBeCloseTo(card.x, 0);
  });

  test("shows a section's link icon left of its centered heading", async ({ page }) => {
    await page.setViewportSize({ width: 1280, height: 900 });
    await page.goto("/open-source", { waitUntil: "networkidle" });
    const link = sectionLink(page, "Contributions");
    const name = heading(page, "Contributions");

    await name.hover();
    await expect.poll(() => opacity(link)).toBe("1");
    const icon = (await link.boundingBox())!;
    const text = (await name.boundingBox())!;
    const pageBox = (await page.locator(".cards-page").boundingBox())!;
    expect(icon.x + icon.width).toBeLessThanOrEqual(text.x);
    expect(text.x - (icon.x + icon.width)).toBeLessThan(12);
    // Level with the heading's letters, all capitals. Centred on the line instead,
    // the icon sat up to 2px low.
    const svg = (await link.locator(".icon-link").boundingBox())!;
    const iconMiddle = await inkMiddle(page, { ...svg, y: text.y, height: text.height });
    const capitals = await inkMiddle(page, text);
    expect(Math.abs(iconMiddle - capitals)).toBeLessThanOrEqual(0.75);
    // The heading stays centered on the page.
    expect(text.x + text.width / 2).toBeCloseTo(pageBox.x + pageBox.width / 2, -1);
  });

  test("shows the link icon on keyboard focus", async ({ page }) => {
    await page.setViewportSize({ width: 1280, height: 900 });
    await page.goto("/open-source", { waitUntil: "networkidle" });
    const link = cardLink(page, "Unlinked Upstream");

    await page.keyboard.press("Tab");
    await link.focus();
    await expect.poll(() => opacity(link)).toBe("1");
  });

  test("copies the heading's address without leaving the place", async ({ page }) => {
    await fakeClipboard(page);
    await page.setViewportSize({ width: 1280, height: 900 });
    await page.goto("/open-source", { waitUntil: "networkidle" });
    const name = heading(page, "Unlinked Upstream");
    const link = cardLink(page, "Unlinked Upstream");

    await name.scrollIntoViewIfNeeded();
    const before = await page.evaluate(() => window.scrollY);
    await name.hover();
    await link.click();

    await expect.poll(() => copied(page)).toEqual([
      new URL("/open-source#unlinked-upstream", page.url()).href,
    ]);
    // A copy, not a jump: the address bar and the scroll position stay put.
    await expect(page).toHaveURL(/\/open-source$/);
    expect(await page.evaluate(() => window.scrollY)).toBe(before);
    // The icon confirms the copy, and so does a status for screen readers, then the
    // icon goes back to a link.
    await expect(link).toHaveClass(/\bcopied\b/);
    // Rendered text: the words are always there, hidden while there is no copy.
    const status = link.getByRole("status");
    await expect(status).toHaveText("Link copied", { useInnerText: true });
    await expect(link).not.toHaveClass(/\bcopied\b/, { timeout: 5000 });
    await expect(status).toHaveText("", { useInnerText: true });
  });

  test("keeps the check mark 2 s after the last of two clicks", async ({ page }) => {
    await fakeClipboard(page);
    await page.setViewportSize({ width: 1280, height: 900 });
    await page.goto("/open-source", { waitUntil: "networkidle" });
    const link = cardLink(page, "Unlinked Upstream");

    await heading(page, "Unlinked Upstream").hover();
    await link.click();
    await page.waitForTimeout(1500);
    await link.click();
    // Past the first click's 2 s, well inside the second's.
    await page.waitForTimeout(1000);
    await expect(link).toHaveClass(/\bcopied\b/, { timeout: 1 });
    await expect(link).not.toHaveClass(/\bcopied\b/, { timeout: 5000 });
  });

  test("follows the link when the browser refuses the copy", async ({ page }) => {
    await fakeClipboard(page, "refusing");
    await page.setViewportSize({ width: 1280, height: 900 });
    await page.goto("/open-source", { waitUntil: "networkidle" });
    const name = heading(page, "Markdown Upstream");
    const link = cardLink(page, "Markdown Upstream");

    await name.hover();
    await link.click();

    // The address bar then holds the address to copy by hand.
    await expect(page).toHaveURL(/\/open-source#markdown-upstream$/);
    await expect(name).toBeInViewport();
    await expect(link).not.toHaveClass(/\bcopied\b/);
  });

  test("the focus ring around a link icon stays off its heading", async ({ page }) => {
    await page.setViewportSize({ width: 1280, height: 900 });
    await page.goto("/open-source", { waitUntil: "networkidle" });
    // A key press first, so that focus from here on shows its ring.
    await page.keyboard.press("Tab");
    for (const [link, name] of [
      [cardLink(page, "Unlinked Upstream"), "Unlinked Upstream"],
      [sectionLink(page, "Contributions"), "Contributions"],
    ] as const) {
      // Mid-screen: under the nav bar, its see-through white would fade both shots.
      await heading(page, name).evaluate((el) => el.scrollIntoView({ block: "center" }));
      const text = (await heading(page, name).boundingBox())!;
      // The start of the heading, beside the icon.
      const clip = { x: text.x, y: text.y, width: 10, height: text.height };
      const before = await page.screenshot({ clip });
      await link.evaluate((el: HTMLElement) => el.focus({ preventScroll: true }));
      await expect.poll(() => opacity(link)).toBe("1");
      // There is a ring, round the icon,
      expect(
        await link.locator(".icon-link").evaluate((el) => getComputedStyle(el).outlineStyle),
      ).toBe("solid");
      // and it leaves the heading as it was.
      expect((await page.screenshot({ clip })).equals(before)).toBe(true);
    }
  });

  test("keyboard focus going back up leaves the link icon below the nav bar", async ({
    page,
  }) => {
    await page.setViewportSize({ width: 1280, height: 500 });
    await page.goto("/open-source", { waitUntil: "networkidle" });
    const link = cardLink(page, "Fixture Project");
    // The next stop after the icon: the card's name, which links out.
    const name = heading(page, "Fixture Project").getByRole("link");

    // The icon's row just under the nav bar: on screen, so the browser would see no
    // need to scroll to it, but hidden.
    const top = await link.evaluate((el) => el.getBoundingClientRect().top + window.scrollY);
    await page.evaluate((y) => window.scrollTo(0, y), top - 20);
    await name.evaluate((el: HTMLElement) => el.focus({ preventScroll: true }));
    expect((await link.boundingBox())!.y).toBeLessThan(await navBottom(page));
    await page.keyboard.press("Shift+Tab");

    await expect(link).toBeFocused();
    await expect(link).toBeInViewport();
    expect((await link.boundingBox())!.y).toBeGreaterThanOrEqual(await navBottom(page));
  });

  test("follows the link when the browser has no clipboard", async ({ page }) => {
    await fakeClipboard(page, "missing");
    await page.setViewportSize({ width: 1280, height: 900 });
    await page.goto("/open-source", { waitUntil: "networkidle" });
    const name = heading(page, "Markdown Upstream");

    await name.hover();
    await cardLink(page, "Markdown Upstream").click();

    await expect(page).toHaveURL(/\/open-source#markdown-upstream$/);
    await expect(name).toBeInViewport();
    expect((await name.boundingBox())!.y).toBeGreaterThanOrEqual(await navBottom(page));
  });

  // Headings with enough page under them to come up to the top: one near the end
  // stops lower, where the page runs out.
  for (const [width, height] of [
    [1280, 600],
    [375, 667],
  ]) {
    test(`an address with a heading's anchor opens at it, below the nav bar (${width}px)`, async ({
      page,
    }) => {
      await page.setViewportSize({ width, height });
      for (const [anchor, name] of [
        ["fixture-upstream", "Fixture Upstream"],
        ["contributions", "Contributions"],
      ]) {
        // From elsewhere, so each is a fresh load rather than a jump within the page.
        await page.goto("about:blank");
        await page.goto(`/open-source#${anchor}`, { waitUntil: "networkidle" });
        const target = heading(page, name);
        await expect(target).toBeInViewport();
        const top = (await target.boundingBox())!.y;
        expect(top).toBeGreaterThanOrEqual(await navBottom(page));
        // Just below it, not somewhere further down the screen.
        expect(top - (await navBottom(page))).toBeLessThan(60);
      }
    });
  }

  test("shows no link icons at phone width", async ({ page }) => {
    await page.setViewportSize({ width: 375, height: 667 });
    await page.goto("/open-source", { waitUntil: "networkidle" });

    await heading(page, "Fixture Project").hover();
    await expect(cardLink(page, "Fixture Project")).toBeHidden();
    await expect(sectionLink(page, "Projects")).toBeHidden();
    // The anchors still work there.
    await expect(heading(page, "Fixture Project")).toHaveId("fixture-project");
  });
});
