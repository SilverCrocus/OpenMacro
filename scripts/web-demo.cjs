// A clean example diary in a disposable Chromium profile for each layout.
// See docs/DEVELOPMENT.md for the local web server and puppeteer-core setup.
const assert = require("node:assert/strict");
const puppeteer = require("puppeteer-core");

module.exports = async function webDemo(layouts, run, prepare) {
  assert(process.env.CHROME, "Set CHROME to the local Chrome executable.");
  const browser = await puppeteer.launch({ executablePath: process.env.CHROME });
  try {
    for (const [width, height, theme] of layouts) {
      const page = await browser.newPage();
      const errors = [];
      page.on("pageerror", error => errors.push(error.message));
      page.setDefaultTimeout(10000);
      await page.setViewport({ width, height, hasTouch: true, isMobile: true });
      await page.emulateMediaFeatures([{ name: "prefers-reduced-motion", value: "reduce" }]);
      const visible = selector => page.waitForSelector(selector, { visible: true });
      const gone = selector => page.waitForSelector(selector, { hidden: true });
      const text = selector => page.$eval(selector, el => el.innerText);
      const value = selector => page.$eval(selector, el => el.value);
      const tap = async selector => {
        const control = await visible(selector);
        await control.evaluate(el => {
          const rect = el.getBoundingClientRect();
          if (!el.contains(document.elementFromPoint(rect.x + rect.width / 2, rect.y + rect.height / 2))) {
            el.scrollIntoView({ block: "center", behavior: "instant" });
          }
        });
        await control.tap();
      };
      if (prepare) await prepare(page);
      await page.goto("http://127.0.0.1:8133/");
      await tap(".setup .demo");
      await visible(".tabbar");
      await page.evaluate(theme => document.documentElement.dataset.theme = theme, theme);
      await run({ page, tap, visible, gone, text, value, width, height, theme });
      assert.deepEqual(errors, []);
      await page.close();
    }
  } finally {
    await browser.close();
  }
};
