// Run the local web preview on port 8133 with the setup from check-themes.cjs.
const assert = require("node:assert/strict");
const puppeteer = require("puppeteer-core");

async function checkCalendar() {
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
      await control.tap();
    };
    const text = selector => page.$eval(selector, el => el.innerText);
    const diary = ".diary .date-trigger";
    const logger = ".food-logger .date-trigger";
    const cursor = '.month-days [tabindex="0"]';
    const focus = selector => page.waitForFunction(s => document.activeElement.matches(s), {}, selector);

    for (const [width, height, theme] of [[320, 568, "light"], [390, 844, "dark"]]) {
      await page.setViewport({ width, height, hasTouch: true, isMobile: true });
      await page.goto("http://127.0.0.1:8133/");
      await tap(".setup .demo");
      await tap('.tabbar [href="/log"]');
      await page.waitForSelector(diary);
      await page.evaluate(theme => document.documentElement.dataset.theme = theme, theme);
      await page.waitForSelector("#__dx-toast:not([aria-hidden]) .success", { hidden: true });
      const start = await text(".day-figure b");
      await tap(diary);
      await focus(cursor);
      const month = await text(".month-nav");
      assert.equal(await page.$$eval(".month-days button", days => days.length), 42);
      const grid = await page.$$eval(".month-days button", days => days.map(day => {
        const { left, top } = day.getBoundingClientRect();
        return [Math.round(left), Math.round(top)];
      }));
      assert.equal(new Set(grid.map(([x]) => x)).size, 7);
      assert.equal(new Set(grid.map(([, y]) => y)).size, 6);
      assert.equal(grid[0][0], grid[7][0]);
      assert.match(await page.$eval(cursor, day => day.ariaLabel), /diary entry/);
      assert.deepEqual(await page.$$eval(".date-picker button", buttons => buttons.filter(button => {
        const r = button.getBoundingClientRect();
        return !button.contains(document.elementFromPoint(r.x + r.width / 2, r.y + r.height / 2));
      }).map(button => button.innerText)), []);
      await tap('[aria-label="Previous month"]');
      await page.waitForFunction(m => document.querySelector(".month-nav").innerText !== m, {}, month);
      await page.keyboard.press("Escape");
      await focus(diary);
      assert.equal(await text(".day-figure b"), start);
      await tap(diary);
      await focus(cursor);
      assert.equal(await text(".month-nav"), month);
      await page.keyboard.press("ArrowRight");
      await page.waitForFunction(() => document.activeElement.getAttribute("aria-pressed") === "false");
      await page.keyboard.press("Enter");
      await focus(diary);
      assert.equal(await text(diary), "Tomorrow");
      assert.equal(await text(".day-figure b"), "0");

      await tap(".tab-add");
      await page.waitForSelector(".search-box input");
      await page.type(".search-box input", "banana");
      await tap(".food-result .result-main");
      await page.waitForSelector(".impact");
      const dateLabel = selector => page.$eval(selector, el => el.ariaLabel.split(", ")[1]);
      assert.equal(await dateLabel(logger), await dateLabel(diary));
      assert.equal(await text(".food-logger .section-title"), "Share of daily targets");
      await tap(".keypad .key-add");
      await tap(logger);
      await focus(cursor);
      await tap(".date-shortcuts button:nth-child(2)");
      await focus(logger);
      assert.equal(await text(logger), "Today");
      assert.equal(await text(diary), "Tomorrow");
      assert.equal(await page.$eval(".search-box input", e => e.value), "banana");
      assert.match(await text(".plate"), /Banana/);
      assert.match(await text(".sheet-total"), /451/);
      await tap(".plate-actions .primary");
      await page.waitForSelector(".food-logger", { hidden: true });
      assert.equal(await text(diary), "Food log");
      assert.equal(await text(".day-figure b"), "451");
      assert.equal(await page.$$eval('[aria-label^="Edit Banana"]', rows => rows.length), 1);
      console.log(width, height, theme, "calendar, keyboard, cancel, draft and logged total passed");
    }
    assert.deepEqual(errors, []);
  } finally {
    await browser.close();
  }
}

checkCalendar().catch(error => {
  console.error(error);
  process.exitCode = 1;
});
