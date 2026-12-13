const assert = require("node:assert/strict");
const webDemo = require("./web-demo.cjs");

// Only the test page sees this clock. Let actual browser timers fire.
const prepare = page => page.evaluateOnNewDocument(() => {
  const RealDate = Date;
  let time = +new RealDate(2026, 11, 13, 23, 57);
  window.setLocalTime = (day, hour, minute, second, ms) => {
    time = +new RealDate(2026, 11, day, hour, minute, second, ms);
  };
  window.Date = class extends RealDate {
    constructor(...args) { super(...(args.length ? args : [time])); }
    static now() { return time; }
  };
});

async function checkOvernight({ page, tap, visible, gone, text, value }) {
  const change = (day, hour, event) => page.evaluate((day, hour, event) => {
    window.setLocalTime(day, hour, 0, 0, 0);
    if (event === "visibilitychange") document.dispatchEvent(new Event(event));
    else if (event) window.dispatchEvent(new Event(event));
  }, day, hour, event);
  const selected = ".week-strip .selected .dom";
  const waitForDay = day => page.waitForFunction((selector, day) =>
    document.querySelector(selector)?.innerText === day, {}, selected, day);

  assert.equal(await text(".dial-date"), "Sun, 13 December");
  // Bring the midnight timer close, then cross the boundary with no
  // navigation, input or resume event to trigger another render.
  await page.evaluate(() => {
    window.setLocalTime(13, 23, 59, 59, 200);
    window.dispatchEvent(new Event("focus"));
  });
  await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))));
  await change(14, 0);
  await page.waitForFunction(() => document.querySelector(".dial-date")?.innerText === "Mon, 14 December");
  assert.equal(await text(".dial-context span:first-child b"), "0");
  await tap('.tabbar [href="/log"]');
  await waitForDay("14");

  // A gap left open for hours should use the time of the tap.
  await change(14, 10);
  await tap(".gap-add");
  await visible(".sheet-when select");
  assert.equal(await value(".sheet-when select"), "10");
  await tap(".sheet-tabs ::-p-aria(Quick Add)");
  const name = '.quick-form [placeholder="Quick add"]';
  await visible(name);
  await page.type(name, "Late snack");
  await change(15, 6, "openmacro-resume");
  await waitForDay("15");
  assert.match(await text(".sheet-when"), /14 Dec/);
  assert.equal(await value(".sheet-when select"), "10");
  assert.equal(await value(name), "Late snack");
  await page.type('.quick-form input[aria-label^="Energy"]', "140");
  await tap(".plate-actions .primary");
  await gone(".food-logger");
  await waitForDay("14");
  assert.match(await text(".timeline"), /Late snack/);
  await tap(".toast button:not(.toast-dismiss)");
  await gone(".toast button");
  assert.doesNotMatch(await text(".timeline"), /Late snack/);

  // A historical selection stays put when the current day changes.
  await tap('[aria-label="Previous week"]');
  await waitForDay("7");
  await change(16, 8, "visibilitychange");
  await waitForDay("7");
  await tap(".diary-water");
  await visible(".water-when");
  assert.match(await text(".water-when"), /7 Dec/);
  await page.keyboard.press("Escape");
  await gone(".water-dialog");
  await tap('.tabbar [href="/"]');
  await visible(".dial-date");
  assert.equal(await text(".dial-date"), "Wed, 16 December");

  await tap(".custom-water");
  await visible(".water-dialog input");
  await page.type(".water-dialog input", "600");
  await change(17, 1, "pageshow");
  await page.waitForFunction(() => document.querySelector(".dial-date")?.innerText === "Thu, 17 December");
  assert.match(await text(".water-when"), /16 Dec/);
  await tap(".water-dialog .primary");
  await gone(".water-dialog");
  assert.match(await text(".tone-water .tile-num"), /^0/);

  // Travel back a day, then return while editing an existing drink.
  await change(16, 20, "openmacro-resume");
  await page.waitForFunction(() => document.querySelector(".dial-date")?.innerText === "Wed, 16 December");
  await tap(".daily-summary");
  await tap('[aria-label="Edit Water"]');
  const field = ".sheet .field input";
  await visible(field);
  await page.$eval(field, el => el.select());
  await page.keyboard.type("650");
  await change(17, 1, "visibilitychange");
  await tap(".sheet button.primary.wide");
  await gone(".sheet");
  assert.equal(await text(selected), "16");
  assert.match(await text(".timeline"), /650 ml/);
  console.log("Midnight, app resume, current hour, browsed days, and open food and water entries passed.");
}

webDemo([[390, 844, "dark"]], checkOvernight, prepare).catch(error => {
  console.error(error);
  process.exitCode = 1;
});
