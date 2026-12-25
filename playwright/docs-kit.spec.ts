import fs from "node:fs";
import path from "node:path";
import { expect, test, type Page } from "@playwright/test";
import AxeBuilder from "@axe-core/playwright";

async function waitForShellReady(page: Page) {
  await page.goto("./");
  await expect(page.locator(".dx-app-shell")).toBeVisible();
  await page.waitForFunction(() => {
    const links = Array.from(
      document.querySelectorAll<HTMLLinkElement>('link[rel="stylesheet"]')
    ).filter((l) => {
      try {
        return new URL(l.href, location.href).origin === location.origin;
      } catch {
        return false;
      }
    });
    const shell = document.querySelector(".dx-app-shell");
    return (
      links.length > 0 &&
      links.every((l) => Boolean(l.sheet)) &&
      shell !== null &&
      getComputedStyle(shell).backgroundColor !== "rgba(0, 0, 0, 0)"
    );
  });
}

async function enterDocsMode(page: Page) {
  await page.getByRole("button", { name: "Read the Docs →" }).click();
  await expect(page.locator(".dx-app-shell")).toHaveAttribute("data-layout", "docs");
  await expect(page.locator(".dx-docs-sidebar")).toBeVisible();
}

test.describe("dx-docs-kit Landing, Branding, Core UX, Isolation & Mobile Suite", () => {
  test("landing page aligns navbar with boxed hero/footer and expands navbar to full width in Docs mode", async ({
    page,
  }) => {
    await page.setViewportSize({ width: 1920, height: 1080 });
    await waitForShellReady(page);

    const shell = page.locator(".dx-app-shell");
    await expect(shell).toHaveAttribute("data-layout", "landing");
    await expect(page).toHaveTitle(/dx-docs-kit/);

    // Landing navbar inner container matches hero & footer container edges
    const landingAlign = await page.evaluate(() => {
      const nav = document.querySelector(".dx-navbar-inner")!.getBoundingClientRect();
      const body = document.querySelector(".kit-landing-inner")!.getBoundingClientRect();
      return {
        leftDiff: Math.abs(Math.round(nav.left - body.left)),
        rightDiff: Math.abs(Math.round(nav.right - body.right)),
        navWidth: Math.round(nav.width),
      };
    });
    expect(landingAlign.leftDiff).toBeLessThanOrEqual(1);
    expect(landingAlign.rightDiff).toBeLessThanOrEqual(1);
    expect(landingAlign.navWidth).toBeLessThanOrEqual(1520);

    // Dismissible announcement bar
    const ann = page.locator(".kit-announcement");
    await expect(ann).toBeVisible();
    await page.getByRole("button", { name: "Dismiss announcement" }).click();
    await expect(ann).toBeHidden();

    // Landing sections: hero, single-line PreviewWindow chrome, equal-height paired buttons
    await expect(page.locator(".kit-landing-hero")).toBeVisible();
    const heroChromeBox = await page
      .locator(".kit-landing-hero-preview .kit-window-chrome")
      .boundingBox();
    expect(heroChromeBox).not.toBeNull();
    expect(heroChromeBox!.height).toBeLessThanOrEqual(56);

    const decBox = await page.getByRole("button", { name: "- Decrement" }).boundingBox();
    const incBox = await page.getByRole("button", { name: "+ Increment" }).boundingBox();
    expect(decBox).not.toBeNull();
    expect(incBox).not.toBeNull();
    expect(Math.round(decBox!.height)).toBe(Math.round(incBox!.height));

    await expect(page.locator(".kit-metrics-strip .kit-metric-cell")).toHaveCount(4);
    await expect(page.locator(".kit-bento-grid .kit-feature-card")).toHaveCount(6);
    await expect(page.locator(".kit-built-card")).toHaveCount(4);
    await expect(page.locator(".kit-footer")).toBeVisible();

    // Enter 3-column Docs mode and verify navbar expands to full width
    await enterDocsMode(page);
    await expect(page).toHaveTitle("Overview — dx-docs-kit");
    await expect(page.locator(".kit-topic-bar")).toHaveCount(0);
    await expect(page.locator(".dx-right-panel .kit-toc-list")).toBeVisible();
    await expect(page.locator(".dx-right-panel .kit-rail-promo")).toBeVisible();

    const docsNavWidth = await page.evaluate(() =>
      Math.round(document.querySelector(".dx-navbar-inner")!.getBoundingClientRect().width)
    );
    expect(docsNavWidth).toBe(1920);

    // Showcase page: search bar sits on the left of category tabs with comfortable size
    await page.locator(".dx-navbar-nav button", { hasText: "Showcase" }).click();
    const searchBox = await page.locator(".kit-showcase-search").boundingBox();
    const tabsBox = await page.locator(".kit-showcase-tabs").boundingBox();
    expect(searchBox).not.toBeNull();
    expect(tabsBox).not.toBeNull();
    expect(searchBox!.x).toBeLessThan(tabsBox!.x);
    expect(searchBox!.width).toBeGreaterThanOrEqual(300);
    expect(searchBox!.height).toBeGreaterThanOrEqual(34);

    // Filter + clear button works cleanly
    const showcaseSearch = page.locator(".kit-showcase-search");
    await showcaseSearch.fill("GPUI");
    await expect(page.locator(".kit-showcase-card")).toHaveCount(1);
    await page.locator(".kit-showcase-search-clear").click();
    await expect(showcaseSearch).toHaveValue("");

    // Open full API Reference page from top nav
    await page.locator(".dx-navbar-nav button", { hasText: "Reference" }).click();
    await expect(page).toHaveTitle("API Reference — dx-docs-kit");
    await expect(page.getByRole("heading", { name: "API & Design System Reference" })).toBeVisible();
  });

  test("desktop docs layout has consistent tight side gaps in both normal and collapsed sidebar modes", async ({
    page,
  }) => {
    await page.setViewportSize({ width: 1920, height: 1080 });
    await waitForShellReady(page);
    await enterDocsMode(page);

    const measureGaps = () =>
      page.evaluate(() => {
        const main = document.querySelector(".kit-main")!.getBoundingClientRect();
        const inner = document.querySelector(".kit-main-inner")!.getBoundingClientRect();
        const shell = document.querySelector(".dx-app-shell")!;
        const cs = getComputedStyle(shell);
        return {
          leftGap: Math.round(inner.left - main.left),
          rightGap: Math.round(main.right - inner.right),
          overflow: document.documentElement.scrollWidth - window.innerWidth,
          overscroll: getComputedStyle(document.documentElement).overscrollBehavior,
          radiusMd: cs.getPropertyValue("--kit-radius-md").trim(),
          radiusLg: cs.getPropertyValue("--kit-radius-lg").trim(),
        };
      });

    const normal = await measureGaps();
    expect(normal.overflow).toBeLessThanOrEqual(0);
    expect(normal.overscroll).toBe("none");
    expect(normal.radiusMd).toBe("8px");
    expect(normal.radiusLg).toBe("12px");
    expect(normal.leftGap).toBeLessThanOrEqual(40);
    expect(normal.rightGap).toBeLessThanOrEqual(40);

    // Collapse sidebar and verify side gaps stay identical (no giant empty void)
    await page.locator(".dx-sidebar-compact-btn").click();
    await expect(page.locator(".dx-docs-layout")).toHaveClass(/dx-docs-layout-compact/);
    const compact = await measureGaps();
    expect(compact.leftGap).toBe(normal.leftGap);
    expect(compact.rightGap).toBe(normal.rightGap);
    await page.locator(".dx-sidebar-compact-btn").click();

    // Collapse and re-expand a parent sidebar group
    const firstGroupBtn = page.locator(".dx-sidebar-cat-btn").first();
    await expect(firstGroupBtn).toHaveAttribute("aria-expanded", "true");
    await firstGroupBtn.click();
    await expect(firstGroupBtn).toHaveAttribute("aria-expanded", "false");
    await firstGroupBtn.click();
    await expect(firstGroupBtn).toHaveAttribute("aria-expanded", "true");

    // Sidebar filter + clear button
    const filter = page.locator(".dx-sidebar-filter").first();
    await filter.fill("Isolation");
    await expect(page.locator(".dx-docs-sidebar-link", { hasText: "CSS Isolation" })).toBeVisible();
    await page.locator(".dx-sidebar-filter-clear").first().click();
    await expect(filter).toHaveValue("");
  });

  test("desktop Version and Language comboboxes support live search + Enter selection with zero stuck hover state", async ({
    page,
  }) => {
    await page.setViewportSize({ width: 1440, height: 900 });
    await waitForShellReady(page);

    // Searchable Version combobox
    const verTrigger = page.getByTestId("desktop-version-trigger");
    await verTrigger.click();
    const verInput = page.getByRole("combobox", { name: "Search versions" });
    await expect(verInput).toBeVisible();
    await verInput.fill("0.1");
    await verInput.press("Enter");
    await expect(verTrigger).toContainText("v0.1.0");

    // Re-open and verify v0.2.0 does NOT appear hovered/focused when v0.1.0 is selected
    await verTrigger.click();
    await expect(page.locator("#dx-version-listbox .dx-version-option-focused")).toHaveCount(0);
    await page.keyboard.press("Escape");

    // Searchable Language combobox (switch to Urdu RTL)
    const locTrigger = page.getByTestId("desktop-locale-trigger");
    await locTrigger.click();
    const locInput = page.getByRole("combobox", { name: "Search languages" });
    await expect(locInput).toBeVisible();
    await locInput.fill("ur");
    await locInput.press("Enter");

    const shell = page.locator(".dx-app-shell");
    await expect(shell).toHaveAttribute("dir", "rtl");
    await expect(shell).toHaveAttribute("lang", "ur");
  });

  test("PreviewWindow fullscreen expands truly edge-to-edge with zero outer gap", async ({
    page,
  }) => {
    await page.setViewportSize({ width: 1280, height: 800 });
    await waitForShellReady(page);

    const frame = page.locator(".kit-window-frame").first();
    await frame.getByRole("button", { name: "Expand" }).click();
    await expect(frame).toHaveClass(/kit-window-frame--fullscreen/);

    const box = await frame.boundingBox();
    expect(box).not.toBeNull();
    expect(box!.x).toBe(0);
    expect(box!.y).toBe(0);
    expect(box!.width).toBe(1280);
    expect(box!.height).toBe(800);

    await frame.getByRole("button", { name: "Exit" }).click();
    await expect(frame).not.toHaveClass(/kit-window-frame--fullscreen/);
  });

  test("theme and accent persist across reload and sync html/body root canvas", async ({
    page,
  }) => {
    await waitForShellReady(page);

    const shell = page.locator(".dx-app-shell");
    await expect(shell).toHaveAttribute("data-theme", "dark");

    await page.getByTestId("toggle-theme").click();
    await expect(shell).toHaveAttribute("data-theme", "light");

    const rootBg = await page.evaluate(() => ({
      htmlBg: getComputedStyle(document.documentElement).backgroundColor,
      bodyBg: getComputedStyle(document.body).backgroundColor,
    }));
    expect(rootBg.htmlBg).toBe("rgb(255, 255, 255)");
    expect(rootBg.bodyBg).toBe("rgb(255, 255, 255)");

    await page.getByRole("button", { name: "Emerald accent" }).click();
    await expect(shell).toHaveAttribute("data-accent", "emerald");

    await page.reload();
    await expect(shell).toHaveAttribute("data-theme", "light");
    await expect(shell).toHaveAttribute("data-accent", "emerald");
  });

  test("Cmd+K / Ctrl+K palette has clean borderless focus and supports arrow-key + Enter navigation", async ({
    page,
  }) => {
    await waitForShellReady(page);

    await page.keyboard.press("Control+k");
    const dialog = page.locator(".kit-cmd-dialog");
    await expect(dialog).toBeVisible();

    const input = dialog.locator(".kit-cmd-input");
    const outlineStyle = await input.evaluate((el) => getComputedStyle(el).outlineStyle);
    expect(outlineStyle).toBe("none");

    await input.fill("Isolation");
    await input.press("Enter");

    await expect(dialog).toBeHidden();
    await expect(page.getByRole("heading", { name: "Zero-Conflict CSS Isolation" })).toBeVisible();
  });

  test("copy button works and triggers copied feedback state", async ({ page }) => {
    await waitForShellReady(page);

    const copyBtn = page.locator(".dx-hero-command .kit-copy-icon-btn");
    await copyBtn.click();
    await expect(copyBtn).toHaveAttribute("data-copied", "true");
  });

  test("CSS isolation keeps unlayered demo bullets and custom button styles intact", async ({
    page,
  }) => {
    await waitForShellReady(page);
    await enterDocsMode(page);

    await page.locator(".dx-docs-sidebar-link", { hasText: "CSS Isolation" }).click();
    const demoCard = page.locator("[data-dx-demo-boundary] .hostile-demo-card");
    await expect(demoCard).toBeVisible();

    const styles = await demoCard.evaluate((el) => {
      const ul = el.querySelector("ul")!;
      const btn = el.querySelector(".hostile-btn")!;
      return {
        listStyleType: getComputedStyle(ul).listStyleType,
        btnBg: getComputedStyle(btn).backgroundColor,
      };
    });

    expect(styles.listStyleType).toBe("disc");
    expect(styles.btnBg).toBe("rgb(245, 158, 11)");
  });

  test("mobile (390x844): zero overflow, bottom-sheet search, and searchable Version/Language sub-sheets", async ({
    page,
  }) => {
    await page.setViewportSize({ width: 390, height: 844 });
    await waitForShellReady(page);

    const overflow = await page.evaluate(
      () => document.documentElement.scrollWidth - window.innerWidth
    );
    expect(overflow).toBeLessThanOrEqual(0);

    // Search opens as a bottom-anchored native sheet
    await page.locator(".dx-mobile-bottom-nav button", { hasText: "Search" }).click();
    const cmdDialog = page.locator(".kit-cmd-dialog");
    await expect(cmdDialog).toBeVisible();
    await expect(cmdDialog.locator(".kit-cmd-handle")).toBeVisible();
    const box = await cmdDialog.boundingBox();
    expect(box).not.toBeNull();
    expect(box!.y + box!.height).toBeGreaterThanOrEqual(830);
    await page.keyboard.press("Escape");
    await expect(cmdDialog).toBeHidden();

    // Theme sheet -> searchable drill-down Version sub-sheet
    await page.locator(".dx-mobile-bottom-nav button", { hasText: "Theme" }).click();
    await page.getByTestId("mobile-version-row").click();
    await expect(page.locator(".dx-sheet-title")).toHaveText("Select Version");
    const verSearch = page.getByRole("combobox", { name: "Search versions" });
    await expect(verSearch).toBeVisible();
    await verSearch.fill("0.1");
    await verSearch.press("Enter");
    await expect(page.getByTestId("mobile-version-row")).toContainText("v0.1.0");

    // Drill-down searchable Language sub-sheet -> switch to Urdu (RTL)
    await page.getByTestId("mobile-locale-row").click();
    await expect(page.locator(".dx-sheet-title")).toHaveText("Select Language");
    const langSearch = page.getByRole("combobox", { name: "Search languages" });
    await expect(langSearch).toBeVisible();
    await langSearch.fill("ur");
    await langSearch.press("Enter");

    const shell = page.locator(".dx-app-shell");
    await expect(shell).toHaveAttribute("dir", "rtl");
    await expect(shell).toHaveAttribute("lang", "ur");
  });

  test("WCAG 2.1 AA accessibility passes on Landing and Docs in dark and light themes", async ({
    page,
  }) => {
    await page.setViewportSize({ width: 1280, height: 900 });
    await waitForShellReady(page);

    const landingDark = await new AxeBuilder({ page })
      .withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa"])
      .analyze();
    expect(landingDark.violations).toEqual([]);

    await enterDocsMode(page);
    const docsDark = await new AxeBuilder({ page })
      .withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa"])
      .analyze();
    expect(docsDark.violations).toEqual([]);

    await page.getByTestId("toggle-theme").click();
    await expect(page.locator(".dx-app-shell")).toHaveAttribute("data-theme", "light");
    // Wait for 140ms theme color transitions to settle before Axe samples contrast
    await page.evaluate(() =>
      Promise.all(document.getAnimations().map((anim) => anim.finished.catch(() => {})))
    );

    const docsLight = await new AxeBuilder({ page })
      .withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa"])
      .analyze();
    expect(docsLight.violations).toEqual([]);
  });

  test("capture fresh README screenshots into dist-pages/screenshots when enabled", async ({
    page,
  }) => {
    test.skip(!process.env.CAPTURE_SCREENSHOTS, "Only runs when CAPTURE_SCREENSHOTS=1");

    const outDir = path.resolve(process.cwd(), "../dist-pages/screenshots");
    fs.mkdirSync(outDir, { recursive: true });

    // 1. Landing Page (Dark)
    await page.setViewportSize({ width: 1440, height: 900 });
    await waitForShellReady(page);
    await page.screenshot({ path: path.join(outDir, "landing-dark.png") });

    // 2. 3-Column Docs (Dark)
    await enterDocsMode(page);
    await page.screenshot({ path: path.join(outDir, "docs-dark.png") });

    // 3. 3-Column Docs (Light)
    await page.getByTestId("toggle-theme").click();
    await expect(page.locator(".dx-app-shell")).toHaveAttribute("data-theme", "light");
    await page.evaluate(() =>
      Promise.all(document.getAnimations().map((anim) => anim.finished.catch(() => {})))
    );
    await page.screenshot({ path: path.join(outDir, "docs-light.png") });

    // 4. Mobile Bottom Sheet (Dark)
    await page.getByTestId("toggle-theme").click();
    await page.setViewportSize({ width: 390, height: 844 });
    await page.locator(".dx-mobile-bottom-nav button", { hasText: "Theme" }).click();
    await expect(page.locator(".dx-bottom-sheet")).toBeVisible();
    await page.screenshot({ path: path.join(outDir, "mobile-sheet.png") });
  });
});
