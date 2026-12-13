// Shortcuts in other tabs must not close the sheet over unfinished Quick Add details.
const assert = require("node:assert/strict");
const webDemo = require("./web-demo.cjs");

webDemo([[320, 568, "light"], [390, 844, "dark"]], async ({ page, tap, visible, gone, text, value, width }) => {
  const search = ".food-search input";
  const name = '[placeholder="Quick add"]';
  const energy = '.quick-form input[aria-label^="Energy"]';
  const review = ".plate-buttons .review-quick";
  const primary = ".plate-buttons .primary";
  const start = async () => {
    await tap(".tab-add");
    await tap(".sheet-tabs ::-p-aria(Quick Add)");
    await visible(name);
    await page.type(name, "Apricot yoghurt");
    await tap(".sheet-tabs ::-p-aria(Search)");
    await visible(search);
    assert.equal(await text(primary), "Review Quick Add");
  };
  const discard = async () => {
    await tap(".food-logger .sheet-header .icon-btn");
    await tap(".draft-discard");
    await gone(".food-logger");
  };

  await tap('.tabbar [href="/log"]');
  await visible(".timeline");
  const original = await text(".timeline");
  await start();
  assert.equal(await text(".repeat-action"), "Add");
  await tap(".repeat-main");
  await visible(".stage-meal");
  assert.equal(await page.$(".log-meal"), null);
  await tap(".stage-meal");
  await visible(".plate");
  await tap(review);
  await visible(name);
  assert.equal(await value(name), "Apricot yoghurt");
  await visible(primary + ":disabled");
  await visible(".quick-incomplete");
  await discard();

  await start();
  await tap(".sheet-tabs ::-p-aria(Eat out)");
  await tap(".chain-list .result-main");
  await visible(".meal-confirm button");
  assert.match(await text(".meal-confirm button"), /^Add to plate/);
  await tap(".meal-confirm button");
  await visible(".plate");
  await tap(review);
  await visible(name);
  assert.equal(await value(name), "Apricot yoghurt");
  await tap(".quick-tools button:last-child");
  assert.equal(await text(primary), "Log 1 item");
  await discard();
  assert.equal(await text(".timeline"), original);

  await start();
  await tap(review);
  await visible(energy);
  await page.type(energy, "123");
  await tap(".sheet-tabs ::-p-aria(Search)");
  await visible(search);
  await page.type(search, "banana");
  await visible(".food-result .serve-action");
  assert.equal(await text(".food-result .serve-action"), "Add");
  await tap(".food-result .serve-action");
  await visible(".plate");
  await tap(".food-result .result-main");
  await visible(".key-add");
  assert.equal(await page.$(".key-log"), null);
  await tap(".key-add");
  await tap(".sheet-tabs ::-p-aria(Library)");
  await tap(review);
  await visible(name);
  assert.equal(await value(name), "Apricot yoghurt");
  assert.equal(await value(energy), "123");
  assert.equal(await text(primary), "Log all 3 items");
  await tap(primary);
  await gone(".food-logger");
  assert.match(await text(".timeline"), /Apricot yoghurt/);
  await tap(".toast button:not(.toast-dismiss)");
  await gone(".toast button");
  assert.equal(await text(".timeline"), original);
  console.log(width, "kept Quick Add through Repeat, Eat out, Search, portions and Library");
}).catch(error => {
  console.error(error);
  process.exitCode = 1;
});
