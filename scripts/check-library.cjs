// Run against the disposable web demo with the same setup as check-themes.cjs.
const assert = require("node:assert/strict");
const puppeteer = require("puppeteer-core");

async function checkLibrary() {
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
    const text = selector => page.$eval(selector, el => el.innerText);
    const focus = selector => page.$eval(selector, el => document.activeElement === el);
    const gone = selector => page.waitForSelector(selector, { hidden: true });
    const library = ".sheet-tabs ::-p-aria(Library)";
    const filter = '[aria-label="Filter your foods"]';
    const remove = '.library-items [aria-label="Delete Pear and oat slice"]';
    const dialog = ".library-delete[open]";
    const cancel = ".library-delete button:first-child";

    await page.goto("http://127.0.0.1:8133/");
    await tap(".setup .demo");
    await tap('.tabbar [href="/log"]');
    await tap(".tab-add");
    await tap(library);
    await tap("::-p-aria(New food)");
    await page.waitForSelector(".detail-title");
    await page.type(".food-logger .field input", "Pear and oat slice");
    await tap("::-p-aria(Per 100 g)");
    await page.type(".energy-row input", "418.4");
    await tap(".form-actions button:first-child");
    await tap(".library-items .result-main");
    await tap('[aria-label="Add to favorites"]');
    await tap(".key-add");
    await tap(".plate-actions .primary");
    await gone(".food-logger");
    await page.waitForSelector('[aria-label="Edit Pear and oat slice"]');
    const logged = await text(".day-summary");

    await tap(".tab-add");
    await tap(library);
    await page.waitForSelector(filter);
    await page.type(filter, "oat");
    for (const action of ["escape", "cancel", "confirm"]) {
      if (action === "cancel") {
        // Also exercise the fallback used on older WebKit builds.
        await page.evaluate(() => {
          HTMLDialogElement.prototype.showModal = undefined;
          HTMLDialogElement.prototype.close = undefined;
        });
      }
      await tap(remove);
      await page.waitForSelector(dialog);
      assert.match(await text(dialog), /Pear and oat slice/);
      assert.match(await text(dialog), /Library and Favorites/);
      assert(await focus(cancel));
      if (action === "escape") await page.keyboard.press("Escape");
      else await tap(action === "cancel" ? cancel : ".delete-confirm");
      await gone(".library-delete");
      await gone(".dialog-fallback");
      assert.equal(await page.$eval(filter, el => el.value), "oat");
      if (action !== "confirm") assert(await focus(remove));
    }
    await gone(".food-logger .food-result");
    await tap(".food-logger .sheet-header .icon-btn");
    await gone(".food-logger");
    assert.equal(await text(".day-summary"), logged);
    assert.match(await text(".timeline"), /Pear and oat slice/);

    // Deleting a saved recipe must also leave its current plate untouched.
    await page.setViewport({ width: 320, height: 568, hasTouch: true, isMobile: true });
    await page.evaluate(() => document.documentElement.dataset.theme = "light");
    await tap(".tab-add");
    await tap(".sheet-tabs ::-p-aria(Search)");
    await page.waitForSelector(".food-search input");
    await page.type(".food-search input", "banana");
    await tap(".food-result .result-main");
    await tap(".key-add");
    await tap(".food-result .serve-action");
    await tap("::-p-aria(Save as recipe)");
    await page.waitForSelector(".form-actions");
    await page.type(".sheet-body .field input", "Breakfast bowl");
    await tap(".form-actions .primary");
    await gone(".form-actions");
    await tap(library);
    const editRecipe = '.library-items [aria-label="Edit Breakfast bowl"]';
    await page.waitForSelector(editRecipe + ":disabled");
    await tap(".food-logger .sheet-header .icon-btn");
    await tap(".draft-discard");
    await gone(".food-logger");

    // A recipe update must never suggest its ingredients will be eaten.
    await tap(".tab-add");
    await tap(library);
    await tap(editRecipe);
    await page.waitForSelector(".recipe-heading");
    assert.equal(await text(".recipe-heading strong"), "Breakfast bowl");
    assert.match(await text(".plate"), /Ingredients/);
    assert.equal(await page.$(".food-logger .sheet-when, .food-logger .sheet-total"), null);
    await tap(".plate-item .entry-open");
    await page.waitForSelector(".keypad .key-save");
    assert.equal(await page.$(".food-logger .impact"), null);
    await tap(".keypad .key-save");
    await gone(".keypad");
    assert.equal(await text(".plate-actions .primary"), "Update recipe");
    await tap(".plate-actions .primary");
    await tap(".form-actions .primary");
    await gone(".food-logger");
    assert.equal(await text(".day-summary"), logged);

    await tap(".tab-add");
    await tap(library);
    await tap(".library-items .result-main");
    await tap(".key-add");
    await page.waitForSelector(".plate");
    await page.waitForSelector(".food-logger .sheet-when select");
    await page.waitForSelector(".food-logger .sheet-total");
    const plate = await text(".plate");
    assert.match(plate, /Breakfast bowl/);
    const recipe = '.library-items [aria-label="Delete Breakfast bowl"]';
    await tap(recipe);
    await page.waitForSelector(dialog);
    assert.match(await text(dialog), /Delete recipe/);
    assert.doesNotMatch(await text(dialog), /Favorites/);
    await tap(".delete-confirm");
    await gone(recipe);
    assert.equal(await text(".plate"), plate);
    assert.deepEqual(errors, []);
    console.log("Cancelled and confirmed Library deletions. Diary and plate stayed intact.");
  } finally {
    await browser.close();
  }
}

checkLibrary().catch(error => {
  console.error(error);
  process.exitCode = 1;
});
