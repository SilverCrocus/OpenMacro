// Run against the disposable web demo with the same setup as check-themes.cjs.
const assert = require("node:assert/strict");
const puppeteer = require("puppeteer-core");

async function checkDiary() {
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
    const undo = async () => {
      const control = await page.waitForSelector(".toast button:not(.toast-dismiss)", { visible: true });
      assert.equal(await control.evaluate(el => {
        const rect = el.getBoundingClientRect();
        return el.contains(document.elementFromPoint(rect.x + rect.width / 2, rect.y + rect.height / 2));
      }), true, "Undo must be tappable without scrolling");
      await control.tap();
      await page.waitForSelector(".toast button", { hidden: true });
    };

    for (const [width, height, theme] of [[320, 568, "light"], [390, 844, "dark"]]) {
      await page.setViewport({ width, height, hasTouch: true, isMobile: true });
      await page.goto("http://127.0.0.1:8133/");
      await tap(".setup .demo");
      await tap('.tabbar [href="/log"]');
      await page.waitForSelector(".diary");
      await page.evaluate(theme => document.documentElement.dataset.theme = theme, theme);
      const original = await text(".timeline");
      const summary = await text(".day-summary");
      const oats = '[aria-label="Edit Oats, rolled, dry"]';
      await tap('[aria-label="Delete Oats, rolled, dry"]');
      await page.waitForSelector(oats, { hidden: true });
      assert.notEqual(await text(".day-summary"), summary);
      assert.match(await text(".toast"), /Deleted Oats/);
      await undo();
      assert.equal(await text(".timeline"), original);
      assert.equal(await text(".day-summary"), summary);

      await tap(oats);
      await page.waitForSelector(".key-save");
      await page.select('.sheet select[aria-label="Time"]', "16");
      await tap('.keypad [aria-label="2"]');
      await tap(".key-save");
      await page.waitForSelector('.hour-add[aria-label="Add food at 4 PM"]');
      assert.notEqual(await text(".day-summary"), summary);
      assert.match(await text(".toast"), /Updated Oats/);
      await undo();
      assert.equal(await text(".timeline"), original);
      assert.equal(await text(".day-summary"), summary);

      // A newer deletion must replace the old Undo, even on an identical food.
      await tap('[aria-label="Delete Oats, rolled, dry"]');
      await tap('[aria-label="Delete Greek yogurt, plain, nonfat"]');
      await undo();
      assert.match(await text(".timeline"), /Greek yogurt/);
      assert.doesNotMatch(await text(".timeline"), /Oats/);
      console.log(width, height, theme, "restored the original portion, order, hour and totals");
    }
    assert.deepEqual(errors, []);
  } finally {
    await browser.close();
  }
}

checkDiary().catch(error => {
  console.error(error);
  process.exitCode = 1;
});
