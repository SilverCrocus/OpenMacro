// Run against the disposable web demo with the setup in docs/DEVELOPMENT.md.
const assert = require("node:assert/strict");
const puppeteer = require("puppeteer-core");

async function checkPlate() {
  assert(process.env.CHROME, "Set CHROME to the local Chrome executable.");
  const browser = await puppeteer.launch({ executablePath: process.env.CHROME });
  try {
    const page = await browser.newPage();
    const errors = [];
    page.on("pageerror", error => errors.push(error.message));
    page.setDefaultTimeout(10000);
    await page.emulateMediaFeatures([{ name: "prefers-reduced-motion", value: "reduce" }]);
    const tap = async selector => {
      const el = await page.waitForSelector(selector, { visible: true });
      await el.evaluate(e => e.scrollIntoView({ block: "center", behavior: "instant" }));
      await el.tap();
    };
    const text = selector => page.$eval(selector, el => el.innerText);
    const value = selector => page.$eval(selector, el => el.value);
    const gone = selector => page.waitForSelector(selector, { hidden: true });
    const quick = ".sheet-tabs ::-p-aria(Quick Add)";
    const close = ".food-logger .sheet-header .icon-btn";
    const seven = '.hour-add[aria-label="Add food at 7 AM"]';
    const search = ".food-search input";
    const energy = '.quick-form input[aria-label^="Energy"]';
    const time = ".sheet-when select";
    const keep = async () => {
      await tap(close);
      await tap(".draft-keep");
      await gone(".food-logger");
    };

    for (const [width, height, theme] of [[320, 568, "light"], [390, 844, "dark"]]) {
      await page.setViewport({ width, height, hasTouch: true, isMobile: true });
      await page.goto("http://127.0.0.1:8133/");
      await tap(".setup .demo");
      await tap('.tabbar [href="/log"]');
      await page.waitForSelector(".diary");
      await page.evaluate(theme => document.documentElement.dataset.theme = theme, theme);
      const original = await text(".timeline");
      await tap(".tab-add");
      await page.waitForSelector(search);
      await page.select(time, "15");
      await page.type(search, "banana");
      await tap(".food-result .result-main");
      await tap(".key-add");
      await tap(quick);
      await page.waitForSelector(energy);
      await page.type('[placeholder="Quick add"]', "Afternoon snack");
      await page.type(energy, "87.");
      await tap(close);
      await page.waitForFunction(() => document.activeElement.matches(".draft-choice"));
      await page.keyboard.press("Escape");
      await gone(".draft-choice");
      await keep();
      assert.equal(await text(".timeline"), original);
      assert.equal(await text(".tab-add-badge"), "1");

      await tap(".tab-add");
      await page.waitForSelector(energy);
      assert.equal(await value(energy), "87.");
      assert.equal(await value(time), "15");
      assert.equal(await value('[placeholder="Quick add"]'), "Afternoon snack");
      await tap(".sheet-tabs ::-p-aria(Search)");
      await page.waitForSelector(search);
      assert.equal(await value(search), "banana");
      await keep();

      // Cancelling the choice must leave the destination and the draft intact.
      await tap(seven);
      await tap(".draft-choice .icon-btn");
      await gone(".food-logger");
      await tap(seven);
      await tap(".draft-original");
      await gone(".draft-choice");
      assert.equal(await value(time), "15");
      assert.equal(await value(search), "banana");
      await keep();
      await tap(seven);
      await tap(".draft-move");
      await gone(".draft-choice");
      assert.equal(await value(time), "7");
      await tap(quick);
      await page.waitForSelector(energy);
      assert.equal(await value(energy), "87.");
      await tap(".plate-actions .primary");
      await gone(".food-logger");
      await gone(".tab-add-badge");
      assert.match(await text(".timeline"), /Afternoon snack/);
      await tap(".toast button:not(.toast-dismiss)");
      await gone(".toast button");
      assert.equal(await text(".timeline"), original);

      // A form with no staged items can also be paused and discarded.
      await tap(".tab-add");
      await page.waitForSelector(search);
      assert.equal(await value(search), "");
      await tap(quick);
      await page.waitForSelector(energy);
      assert.equal(await value(energy), "");
      await page.type(energy, "12.");
      await keep();
      await page.waitForSelector(".paused-dot");
      await tap(".tab-add");
      await page.waitForSelector(energy);
      assert.equal(await value(energy), "12.");
      await tap(close);
      await tap(".draft-discard");
      await gone(".food-logger");
      await gone(".tab-add-badge");
      assert.equal(await text(".timeline"), original);
      console.log(width, height, theme, "kept, moved and discarded drafts");
    }
    assert.deepEqual(errors, []);
  } finally {
    await browser.close();
  }
}

checkPlate().catch(error => {
  console.error(error);
  process.exitCode = 1;
});
