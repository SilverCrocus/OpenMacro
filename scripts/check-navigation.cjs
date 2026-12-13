// Run against the disposable web demo with the setup in docs/DEVELOPMENT.md.
const assert = require("node:assert/strict");
const puppeteer = require("puppeteer-core");

async function checkNavigation() {
  assert(process.env.CHROME, "Set CHROME to the local Chrome executable.");
  const browser = await puppeteer.launch({ executablePath: process.env.CHROME });
  try {
    const page = await browser.newPage();
    const errors = [];
    page.on("pageerror", error => errors.push(error.message));
    page.setDefaultTimeout(10000);
    await page.emulateMediaFeatures([{ name: "prefers-reduced-motion", value: "reduce" }]);
    const text = selector => page.$eval(selector, el => el.innerText);
    const path = () => page.evaluate(() => location.pathname);
    const top = () => page.evaluate(() => window.scrollY);
    const ready = () => page.evaluate(() =>
      new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)))
    );
    const centre = async selector => {
      const el = await page.waitForSelector(selector, { visible: true });
      await el.evaluate(element => element.scrollIntoView({ block: "center", behavior: "instant" }));
      await ready();
      return el;
    };
    const tap = async selector => {
      await (await centre(selector)).tap();
      await ready();
    };
    const visit = async (selector, destination) => {
      const el = await centre(selector);
      const origin = await path();
      const offset = await top();
      await el.tap();
      await page.waitForFunction(url => location.pathname === url, {}, destination);
      await ready();
      assert.equal(await top(), 0, destination);
      return async (back = ".insight-header .icon-btn") => {
        await tap(back);
        await page.waitForFunction(url => location.pathname === url, {}, origin);
        await page.waitForSelector(selector);
        await ready();
        assert.equal(await top(), offset, "Lost the position in " + origin);
      };
    };

    for (const [width, height, theme] of [[320, 568, "light"], [390, 844, "dark"]]) {
      await page.setViewport({ width, height, hasTouch: true, isMobile: true });
      await page.goto("http://127.0.0.1:8133/");
      await tap(".setup .demo");
      await page.evaluate(theme => document.documentElement.dataset.theme = theme, theme);

      for (const selector of [".daily-summary", "button.weekly-column:nth-child(4)"]) {
        const grid = await visit(selector, "/log");
        assert.equal(await text(".diary-return"), "Dashboard");
        await grid(".diary-return");
      }

      // Keyboard activation has no pointer location, but still carries the
      // page offset. Return from a shorter diary without losing the grid.
      const day = await centre("button.weekly-column:last-child");
      await day.focus();
      const offset = await top();
      assert(offset > 0);
      await page.keyboard.press("Enter");
      await page.waitForSelector(".diary-return");
      await tap(".diary-return");
      await page.waitForSelector(".weekly-grid");
      await ready();
      assert.equal(await top(), offset, "Return from a keyboard-opened day");

      const dashboard = await visit(".review-link", "/insight/week");
      const current = await text(".review-nav strong");
      await tap(".review-nav button:first-child");
      const week = await text(".review-nav strong");
      assert.notEqual(week, current);
      await tap(".review-metric:nth-child(2)");
      const wed = ".review-weekday:nth-child(3)";
      const date = await page.$eval(wed, el => el.ariaLabel.split(".")[0]);
      const review = await visit(wed, "/log");
      const selectedDay = await page.$eval(".day-pill.selected", el => el.ariaLabel.split(",")[0]);
      assert(date.endsWith(selectedDay));
      await review(".diary-return");
      assert.equal(await text(".review-nav strong"), week);
      assert.match(await text(".reading-caption"), /Protein/);
      const trend = await visit(".week-trend", "/insight/weight");
      await trend();
      assert.equal(await text(".review-nav strong"), week);
      assert.match(await text(".reading-caption"), /Protein/);
      await dashboard();

      for (const slug of ["macros", "energy-balance"]) {
        const home = await visit('a[href="/insight/' + slug + '"]', "/insight/" + slug);
        await tap('[aria-label="Previous period"]');
        const period = await text(".reading-caption");
        const chart = await visit(".chart-log", "/log");
        await chart(".diary-return");
        assert.equal(await text(".reading-caption"), period);
        for (const grouping of ["Weekly", "Monthly"]) {
          await page.select(".bucket-menu select", grouping);
          await page.waitForSelector(".chart-log", { hidden: true });
        }
        await page.select(".bucket-menu select", "Daily");
        await home();
      }

      await tap('.tabbar [href="/plan"]');
      const plan = await visit(".plan-progress", "/insight/weight");
      assert.equal(await text(".tabbar .active"), "Plan");
      await plan();
      await tap('.tabbar [href="/more"]');
      const more = await visit('a[href="/more/about"]', "/more/about");
      const about = await visit('a[href="/more/privacy"]', "/more/privacy");
      const privacy = await visit('a[href="/more/data"]', "/more/data");
      await privacy();
      await about();
      await more();

      await tap('.tabbar [href="/"]');
      await visit(".review-link", "/insight/week");
      assert.equal(await text(".review-nav strong"), current);
      await visit(wed, "/log");
      await tap('.tabbar [href="/plan"]');
      await tap('.tabbar [href="/log"]');
      await page.waitForSelector(".diary");
      assert.equal(await page.$(".diary-return"), null, "Stale link after switching tabs");
      await tap('.tabbar [href="/"]');
      await centre('a[href="/insight/weight"]');
      assert(await top() > 0);
      await tap('.tabbar [href="/"]');
      assert.equal(await top(), 0, "Tap the current tab to return to the top");
      console.log(width, height, theme, "returned to the original screen, selection and position");
    }
    assert.deepEqual(errors, []);
  } finally {
    await browser.close();
  }
}

checkNavigation().catch(error => {
  console.error(error);
  process.exitCode = 1;
});
