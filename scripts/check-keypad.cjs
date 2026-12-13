// Run against the web demo with the same Chrome setup as check-themes.cjs.
const assert = require("node:assert/strict");
const puppeteer = require("puppeteer-core");

async function checkKeypad() {
  assert(process.env.CHROME, "Set CHROME to the local Chrome executable.");
  const browser = await puppeteer.launch({ executablePath: process.env.CHROME });
  try {
    const page = await browser.newPage();
    await page.setViewport({ width: 412, height: 834, hasTouch: true, isMobile: true });
    await page.emulateMediaFeatures([{ name: "prefers-reduced-motion", value: "reduce" }]);
    await page.goto("http://127.0.0.1:8133/");
    const tap = async (selector) => {
      const target = await page.waitForSelector(selector, { visible: true, timeout: 10000 });
      await target.tap();
    };
    await tap(".setup .demo");
    await tap(".tab-add");
    await tap(".sheet-tabs ::-p-aria(Search)");
    await page.type("input[type=search]", "banana");
    await tap(".food-result .result-main");
    await page.waitForSelector(".keypad .key-add");
    // An incomplete fraction temporarily has no nutrient rows. Tap where
    // the 2 was before entering the slash, just as a person would.
    const two = await page.$eval('.keypad [aria-label="2"]', key => {
      const r = key.getBoundingClientRect();
      return [r.x + r.width / 2, r.y + r.height / 2];
    });
    await tap('.keypad [aria-label="1"]');
    await tap('.keypad [aria-label="Fraction"]');
    await page.waitForSelector(".keypad .key-add:disabled");
    assert.equal(await page.evaluate(([x, y]) =>
      document.elementFromPoint(x, y).getAttribute("aria-label"), two), "2");
    await page.touchscreen.tap(...two);
    await page.waitForSelector(".keypad .key-add:enabled");
    assert.equal(await page.$eval(".qty-text", e => e.textContent), "1/2");
    await tap(".keypad .key-add");
    for (let i = 1; i < 10; i++) await tap(".food-result .serve-action");
    await tap(".sheet-tabs ::-p-aria(AI)");
    const last = ".plate-item:last-child .entry-open";
    await tap(last);
    await page.waitForSelector(".keypad .key-save");

    // A covered button can still have a bounding box. Check hit targets before
    // tapping anything, since automation may scroll an obscured key into view.
    for (const [width, height] of [[412, 834], [320, 568]]) {
      await page.setViewport({ width, height, hasTouch: true, isMobile: true });
      const gap = await page.$eval(".keypad-dock", dock =>
        dock.parentElement.getBoundingClientRect().bottom - dock.getBoundingClientRect().bottom
      );
      assert(Math.abs(gap) < 1, `Unexpected gap under keypad at ${width} × ${height}`);
      const covered = await page.$$eval(".detail-title, .keypad button", (elements) =>
        elements.filter((element) => {
          const r = element.getBoundingClientRect();
          return [0.1, 0.5, 0.9].some((y) =>
            !element.contains(document.elementFromPoint(r.left + r.width / 2, r.top + y * r.height))
          );
        }).map((element) => element.innerText)
      );
      assert.deepEqual(covered, [], `Covered controls at ${width} × ${height}`);
    }
    await tap(".unit-chips ::-p-aria(g)");
    await tap('.keypad [aria-label="5"]');
    await tap('.keypad [aria-label="0"]');
    await tap(".keypad .key-save");
    await page.waitForSelector(".plate-actions .primary");
    assert.match(await page.$eval(last, (item) => item.innerText), /50 g/);
    assert.equal(await page.$eval(".plate-actions .primary", (button) => button.innerText), "Log 10 items");
    console.log("All keys were reachable and the edited portion was saved.");
  } finally {
    await browser.close();
  }
}

checkKeypad().catch((error) => {
  console.error(error);
  process.exitCode = 1;
});
