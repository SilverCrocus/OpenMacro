// Run against the disposable web demo with the same setup as check-themes.cjs.
const assert = require("node:assert/strict");
const puppeteer = require("puppeteer-core");

async function checkSearch() {
  assert(process.env.CHROME, "Set CHROME to the local Chrome executable.");
  const browser = await puppeteer.launch({ executablePath: process.env.CHROME });
  try {
    const page = await browser.newPage();
    const errors = [];
    page.on("pageerror", error => errors.push(error.message));
    page.setDefaultTimeout(10000);
    await page.emulateMediaFeatures([{ name: "prefers-reduced-motion", value: "reduce" }]);
    const tap = async selector => {
      const control = await page.waitForSelector(selector, { visible: true });
      await control.evaluate(el => el.scrollIntoView({ block: "center", behavior: "instant" }));
      await control.tap();
    };
    const text = selector => page.$eval(selector, el => el.innerText);
    const value = selector => page.$eval(selector, el => el.value);
    const search = ".food-search input[type=search]";
    const energy = '.quick-form input[aria-label^="Energy"]';
    const name = '.quick-form [placeholder="Quick add"]';
    const log = ".plate-actions .primary";
    const query = "Pear crumble";

    for (const [width, height, theme] of [[320, 568, "light"], [390, 844, "dark"]]) {
      await page.setViewport({ width, height, hasTouch: true, isMobile: true });
      await page.goto("http://127.0.0.1:8133/");
      await tap(".setup .demo");
      await tap('.tabbar [href="/log"]');
      await page.waitForSelector(".diary");
      const original = await text(".day-summary");
      await page.evaluate(theme => document.documentElement.dataset.theme = theme, theme);
      await tap(".tab-add");
      await page.waitForSelector(search);
      await page.type(search, query);
      await page.keyboard.press("Enter");
      await page.waitForFunction(() => document.activeElement.tagName !== "INPUT");
      await tap(".miss-quick");
      await page.waitForSelector(name);
      assert.equal(await value(name), query);
      await page.type(energy, "135");
      await tap(".quick-tools .link-btn:first-child");
      await page.waitForSelector(search);
      assert.equal(await value(search), query);
      assert.match(await text(".miss-quick"), /Resume/);

      // Return from the form with and without saving. Use the saved name
      // and the label's kJ unit even when the diary is displayed in kcal.
      await tap(".miss-create");
      await page.waitForSelector(".detail-title");
      assert.equal(await value(".food-logger .field input"), query);
      await tap(".sheet-body .link-btn");
      await page.waitForSelector(search);
      assert.equal(await value(search), query);
      await tap(".miss-create");
      await page.waitForSelector(".detail-title");
      await tap(".food-logger .field input");
      await page.keyboard.press("End");
      await page.keyboard.type(" bar");
      await tap("::-p-aria(Per 100 g)");
      await page.type(".energy-row input", "418.4");
      await tap(".form-actions button:first-child");
      await page.waitForSelector(".food-result");
      assert.equal(await value(search), query + " bar");
      await tap(".food-result .result-main");
      await tap(".key-add");
      await tap(".sheet-tabs ::-p-aria(Quick Add)");
      await page.waitForSelector(energy);
      assert.equal(await value(name), query);
      assert.equal(await value(energy), "135");
      assert.match(await text(".plate-impact"), /\+235/);
      assert.equal(await text(log), "Log all 2 items");

      // Incomplete input must never silently log just the existing item.
      await page.type(energy, "x");
      await page.waitForSelector(".plate-actions .primary:disabled");
      await tap(".quick-tools button:last-child");
      assert.equal(await value(energy), "");
      assert.equal(await value(name), "");
      assert.equal(await text(log), "Log 1 item");
      await page.type('.quick-form input[aria-label^="Protein"]', "10");
      await page.waitForSelector(".plate-actions .primary:enabled");
      assert.match(await text(".plate-impact"), /\+140/);
      await tap(log);
      await page.waitForSelector(".food-logger", { hidden: true });
      assert.match(await text(".timeline"), /Pear crumble bar/);
      assert.match(await text(".timeline"), /Quick add/);
      assert.notEqual(await text(".day-summary"), original);
      await tap(".toast button:not(.toast-dismiss)");
      await page.waitForSelector(".toast button", { hidden: true });
      assert.equal(await text(".day-summary"), original);
      console.log(width, height, theme, "created a food, kept Quick Add and undid both entries");
    }
    assert.deepEqual(errors, []);
  } finally {
    await browser.close();
  }
}

checkSearch().catch(error => {
  console.error(error);
  process.exitCode = 1;
});
