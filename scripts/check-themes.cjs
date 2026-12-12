// Check the rendered dashboard in a disposable web demo. See docs/SUPPORTER.md.
const assert = require("node:assert/strict");
const puppeteer = require("puppeteer-core");

function dashboardContrast() {
  // The controls below use opaque sRGB colours. Read the actual background
  // behind each label, since the selected day and tabs have separate fills.
  function luminance(rgb) {
    if (!/^rgb\(\d+, \d+, \d+\)$/.test(rgb)) throw Error("Expected opaque sRGB, got " + rgb);
    const [r, g, b] = rgb.match(/\d+/g).map((n) => {
      const c = Number(n) / 255;
      return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
    });
    return 0.2126 * r + 0.7152 * g + 0.0722 * b;
  }
  const pairs = [
    [".tab:not(.active) span", ".tabbar"],
    [".tab.active span", ".tab.active"],
    ['[aria-current="date"] .weekday', '[aria-current="date"]'],
    [".daily-macros small", "body"],
    ...["protein", "fat", "carbs"].map((key) => [".daily-macros ." + key + " span", "body"]),
  ];
  return pairs.map(([label, parent]) => {
    const element = document.querySelector(label);
    const text = luminance(getComputedStyle(element).color);
    const fill = luminance(getComputedStyle(element.closest(parent)).backgroundColor);
    return [label, (Math.max(text, fill) + 0.05) / (Math.min(text, fill) + 0.05)];
  });
}

async function checkThemes() {
  assert(process.env.CHROME, "Set CHROME to the local Chrome executable.");
  const browser = await puppeteer.launch({ executablePath: process.env.CHROME });
  try {
    const page = await browser.newPage();
    page.setDefaultTimeout(15000);
    await page.setViewport({ width: 390, height: 844 });
    await page.goto("http://127.0.0.1:8133/");
    await page.waitForSelector(".setup .demo");
    await page.click(".setup .demo");
    await page.waitForSelector('.weekly-column[aria-current="date"]');
    // Exercise the CSS cascade independent of the user's saved preferences.
    for (const system of ["dark", "light"]) {
      await page.emulateMediaFeatures([
        { name: "prefers-color-scheme", value: system },
        { name: "prefers-reduced-motion", value: "reduce" },
      ]);
      for (const palette of ["midnight", "sea-glass", "citrus"]) {
        for (const theme of ["dark", "light", "system"]) {
          await page.evaluate(async (palette, theme) => {
            const root = document.documentElement;
            Object.assign(root.dataset, { palette, theme });
            await new Promise((resolve) => requestAnimationFrame(() => requestAnimationFrame(resolve)));
          }, palette, theme);
          const variant = [palette, theme, "on", system].join(" ");
          const actual = await page.evaluate(() => getComputedStyle(document.documentElement).colorScheme);
          assert.equal(actual, theme === "system" ? system : theme, variant);
          for (const [label, ratio] of await page.evaluate(dashboardContrast)) {
            assert(ratio >= 4.5, `${variant} — ${label} has contrast ${ratio.toFixed(2)}`);
          }
        }
      }
    }
    console.log("Dashboard text passed for all three palettes and both system appearances.");
  } finally {
    await browser.close();
  }
}

checkThemes().catch((error) => {
  console.error(error);
  process.exitCode = 1;
});
