// Run against the disposable web build with the same setup as check-themes.cjs.
const assert = require("node:assert/strict");
const puppeteer = require("puppeteer-core");

// Simulate the WebView moving ahead of the Rust renderer. The next
// keystrokes are already in the editor when the previous render lands.
async function checkInput(page, selector, first, latest) {
  const field = await page.waitForSelector(selector, { visible: true });
  const actual = await field.evaluate(async (el, first, latest) => {
    el.value = first;
    el.dispatchEvent(new Event("input", { bubbles: true }));
    el.value = latest;
    await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
    const value = el.value;
    el.dispatchEvent(new Event("input", { bubbles: true }));
    return value;
  }, first, latest);
  assert.equal(actual, latest, selector);
}

async function checkTyping() {
  assert(process.env.CHROME, "Set CHROME to the local Chrome executable.");
  const browser = await puppeteer.launch({ executablePath: process.env.CHROME });
  try {
    const page = await browser.newPage();
    const errors = [];
    page.on("pageerror", error => errors.push(error.message));
    page.setDefaultTimeout(10000);
    await page.setViewport({ width: 390, height: 844, hasTouch: true, isMobile: true });
    await page.emulateMediaFeatures([{ name: "prefers-reduced-motion", value: "reduce" }]);
    const tap = async selector => {
      const el = await page.waitForSelector(selector, { visible: true });
      await el.evaluate(el => el.scrollIntoView({ block: "center", behavior: "instant" }));
      await el.tap();
    };
    const value = selector => page.$eval(selector, el => el.value);
    const input = (selector, first, latest) => checkInput(page, selector, first, latest);
    const next = ".setup-controls .primary";
    await page.goto("http://127.0.0.1:8133/");
    await tap(next);
    await tap("::-p-aria(Male)");
    await input("#setup-age", "3", "32");
    await input("#setup-height", "17", "176");
    await input("#setup-weight", "72", "72.5");
    await tap("::-p-aria(in / lb)");
    assert.equal(await value("#setup-weight"), "159.84");
    await tap("::-p-aria(cm / kg)");
    assert.equal(await value("#setup-weight"), "72.5");
    await tap(next);
    await tap(".setup-activity button:nth-child(3)");
    await tap(next);
    await tap(".setup-aim button:first-child");
    await input("#setup-target", "6", "69.5");
    await tap(next);
    await tap(".setup-alternate");

    await tap(".tab-add");
    const search = ".food-filter input";
    await input(search, "strawber", "strawberry yoghurt");
    await tap(".filter-clear");
    assert.equal(await value(search), "");
    assert(await page.$eval(search, el => document.activeElement === el));
    await tap(".starter-search button");
    assert((await value(search)).length > 0);
    await tap(".sheet-tabs ::-p-aria(Quick Add)");
    const name = '.quick-form [placeholder="Quick add"]';
    const energy = '.quick-form input[aria-label^="Energy"]';
    const protein = '.quick-form input[aria-label^="Protein"]';
    await input(name, "Pear", "Pear crumble");
    await input(energy, "24", "248.5");
    await input(protein, "1", "16.75");
    await tap(".plate-buttons button:first-child");
    for (const field of [name, energy, protein]) assert.equal(await value(field), "");
    await tap(".plate-buttons .primary");
    await page.waitForSelector(".food-logger", { hidden: true });
    await tap('.tabbar [href="/log"]');
    await tap('[aria-label="Edit Pear crumble"]');
    await input(".sheet .field input", "Pear", "Pear pie");
    await input('.sheet input[aria-label^="Energy"]', "25", "266");
    await tap(".sheet button.primary.wide");
    await page.waitForSelector('[aria-label="Edit Pear pie"]');
    assert.equal(await page.$eval(".day-figure b", el => el.innerText), "266");

    await tap('.tabbar [href="/"]');
    const weight = ".weigh-value input";
    await page.waitForSelector(".weigh-card");
    if (!await page.$(weight)) await tap(".weigh-saved button");
    await input(weight, "7", "72.5");
    await tap(".weigh-controls button:last-child");
    assert.equal(await value(weight), "72.6");
    await tap(".weigh-controls button:first-child");
    assert.equal(await value(weight), "72.5");
    await tap(".weigh-form button.primary");
    await page.waitForSelector(".weigh-saved");
    await tap('a[href="/insight/body"]');
    await input(".field-grid input", "8", "82.4");
    await tap("button.primary.wide");
    assert.equal(await value(".field-grid input"), "");
    assert.deepEqual(errors, []);
    console.log("Kept fast input, converted units, cleared search and forms, and saved exact edits.");
  } finally {
    await browser.close();
  }
}

checkTyping().catch(error => {
  console.error(error);
  process.exitCode = 1;
});
