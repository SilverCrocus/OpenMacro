// A single trip across the chart, diary, food logger, calendar and back.
const assert = require("node:assert/strict");
const webDemo = require("./web-demo.cjs");

webDemo([[320, 568, "light"], [390, 844, "dark"]], async ({ page, tap, visible, gone, text, value, width }) => {
  const diary = ".diary .date-trigger";
  const when = ".food-logger .date-trigger";
  const time = ".sheet-when select";
  const energy = '.quick-form input[aria-label^="Energy"]';
  const date = selector => page.$eval(selector, el => el.ariaLabel.split(", ")[1]);
  const openCalendar = async () => {
    await tap(when);
    await visible('.month-days button[tabindex="0"]');
  };

  await tap('a[href="/insight/macros"]');
  await tap(".macro-chips button:nth-child(2)");
  await tap('[aria-label="Previous period"]');
  const reading = await text(".reading-caption");
  const protein = await text(".reading-value");
  await tap(".chart-log");
  await visible(diary);
  const originalDate = await date(diary);
  const originalTotal = await text(".day-figure b");

  await tap(".tab-add");
  await visible(".food-search input");
  assert.equal(await date(when), originalDate);
  await page.select(time, "15");
  await page.type(".food-search input", "banana");
  await tap(".food-result .result-main");
  await tap(".key-add");
  await tap(".sheet-tabs ::-p-aria(Quick Add)");
  await visible(energy);
  await page.type('[placeholder="Quick add"]', "Pear crumble");
  await page.type(energy, "135");
  await page.type('.quick-form input[aria-label^="Protein"]', "5");
  await openCalendar();
  await tap(".date-shortcuts button:last-child");
  await gone(".date-picker");
  const tomorrow = await date(when);
  assert.notEqual(tomorrow, originalDate);
  await tap(".food-logger .sheet-header .icon-btn");
  await tap(".draft-keep");
  await gone(".food-logger");
  assert.equal(await text(".day-figure b"), originalTotal);

  await tap(".tab-add");
  await visible(energy);
  assert.equal(await date(when), tomorrow);
  assert.equal(await value(energy), "135");
  assert.equal(await value(time), "15");
  assert.match(await text(".plate"), /Banana/);
  await openCalendar();
  const originalDay = `.month-days button[aria-label^="${originalDate}"]`;
  if (!await page.$(originalDay)) await tap('[aria-label="Previous month"]');
  await tap(originalDay);
  await gone(".date-picker");
  assert.equal(await date(when), originalDate);
  await tap(".plate-actions .primary");
  await gone(".food-logger");
  assert.equal(await date(diary), originalDate);
  assert.match(await text(".timeline"), /Pear crumble/);

  await tap(".diary-return");
  await visible(".chart-log");
  assert.equal(await text(".reading-caption"), reading);
  assert.notEqual(await text(".reading-value"), protein);
  await tap(".toast button:not(.toast-dismiss)");
  await gone(".toast");
  assert.equal(await text(".reading-value"), protein);
  await tap(".chart-log");
  await visible(diary);
  assert.equal(await date(diary), originalDate);
  assert.equal(await text(".day-figure b"), originalTotal);
  assert.doesNotMatch(await text(".timeline"), /Pear crumble/);
  console.log(width, "returned to the chart and undid a resumed meal on the original day");
}).catch(error => {
  console.error(error);
  process.exitCode = 1;
});
