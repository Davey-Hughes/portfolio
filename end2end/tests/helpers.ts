import { expect, type Locator, type Page } from "@playwright/test";

/**
 * Every grid container the home/gallery view can render.
 *
 * Which one appears depends on the gallery's `use_mosaic` setting and the viewport:
 * `.photo-grid-home` when mosaic is off, and when it is on, `.photo-grid-mosaic` at
 * 1200px and wider and `.photo-grid-mobile` below that (all in `PhotoGrid`, src/app.rs).
 * With mosaic on, both are in the DOM at once, and CSS media queries decide which is
 * shown.
 */
export const PHOTO_GRID =
  ".photo-grid-home, .photo-grid-mosaic, .photo-grid-mobile";

/**
 * A photo detail page: `/gallery/<gallery>/<photo>`.
 *
 * See the route at src/app.rs:83-91 and the thumbnail hrefs at src/app.rs:283/378.
 * There is no `/photo/` route — the specs used to wait on one, so every navigation
 * assertion timed out. Three path segments are what separate a detail page from the
 * two-segment gallery index.
 */
export const PHOTO_DETAIL_URL = /\/gallery\/[^/]+\/[^/]+/;

/**
 * Wait for whichever grid container is visible at the current viewport, and return it.
 *
 * Deliberately NOT `page.waitForSelector(PHOTO_GRID)`. That resolves the union, keeps
 * the *first* match — the desktop mosaic — and then waits for that one element to
 * become visible, so it times out at any viewport where the desktop grid is hidden:
 *
 *     locator resolved to 2 elements. Proceeding with the first one:
 *       <div class="photo-grid-mosaic photo-grid-mosaic-desktop">
 *
 * Going through `expect(...).toBeVisible()` instead re-resolves the `visible` filter on
 * every poll, so it settles on whichever container the media queries actually show.
 */
export async function visibleGrid(page: Page, timeout = 10000): Promise<Locator> {
  const grid = page.locator(PHOTO_GRID).filter({ visible: true }).first();
  await expect(grid).toBeVisible({ timeout });
  return grid;
}

/**
 * The photo thumbnail links inside the currently visible grid.
 *
 * `.photo-hero-link` on its own is not safe: the mosaic and the list below 1200px are
 * both in the DOM, each containing its own copy of every photo. So a bare
 * `page.locator(".photo-hero-link").first()` can resolve to a link in a container the
 * media queries have hidden — which passes at the default desktop viewport and then
 * fails the moment a test narrows the window, because clicking or asserting visibility
 * on a hidden element times out. Scoping to the visible grid also stops `.count()` from
 * multiplying each photo by the number of layouts present.
 */
export async function visiblePhotoLinks(
  page: Page,
  timeout = 10000
): Promise<Locator> {
  const grid = await visibleGrid(page, timeout);
  return grid.locator(".photo-hero-link");
}

/** Open the small-screen menu, which holds the nav's links below 960px. */
export async function openMenu(page: Page): Promise<void> {
  await page.getByRole("button", { name: "Menu" }).click();
  await expect(page.locator(".nav-links")).toBeVisible();
}

/**
 * Hold every server-function response until the returned `release` is called.
 *
 * Lets a test look at a page change while the new page is still waiting for its
 * data, without guessing how long that wait lasts. Requests after the release go
 * straight through.
 */
export async function holdApi(page: Page): Promise<() => void> {
  let release!: () => void;
  const held = new Promise<void>((resolve) => (release = resolve));
  await page.route("**/api/**", async (route) => {
    await held;
    await route.continue();
  });
  return release;
}

/**
 * Hold every request under `/images/` (the photo files) until the returned `release`
 * is called, so a test can look at a page before its photos arrive.
 */
export async function holdPhotos(page: Page): Promise<() => void> {
  let release!: () => void;
  const held = new Promise<void>((resolve) => (release = resolve));
  await page.route(/\/images\//, async (route) => {
    await held;
    await route.continue();
  });
  return release;
}
