const assert = require("node:assert/strict");
const webDemo = require("./web-demo.cjs");

webDemo([[320, 568, "light"], [390, 844, "dark"]], async ({ page, tap, visible, gone, text, value, width }) => {
  const input = ".water-dialog input";
  const submit = ".water-dialog .primary";
  const total = ".tone-water .tile-num";
  const bottle = '[aria-label="Log 750 ml of water"]';
  const undo = ".toast button:not(.toast-dismiss)";

  await tap(".custom-water");
  await visible(input);
  if (width === 320) {
    await visible(".dialog-backdrop");
    assert(await page.$eval(".tab-add", el => {
      const r = el.getBoundingClientRect();
      return Boolean(document.elementFromPoint(r.x + r.width / 2, r.y + r.height / 2).closest(".dialog-backdrop"));
    }));
    await page.keyboard.down("Shift");
    await page.keyboard.press("Tab");
    await page.keyboard.up("Shift");
    assert(await page.$eval(".water-dialog", el => el.contains(document.activeElement)));
  }
  await page.type(input, "-50");
  await visible(".water-dialog .error");
  assert(await page.$eval(submit, el => el.disabled));
  await page.keyboard.press("Escape");
  await gone(".water-dialog");
  await gone(".dialog-fallback");
  assert.match(await text(total), /^0/);

  await tap(".custom-water");
  await visible(input);
  await page.type(input, "750");
  await page.keyboard.press("Enter");
  await gone(".water-dialog");
  await visible(bottle);
  assert.match(await text(total), /^750/);
  await tap(bottle);
  assert.match(await text(total), /^1,500/);
  await tap(undo);
  await gone(undo);
  assert.match(await text(total), /^750/);

  await tap('.tabbar [href="/log"]');
  await tap('[aria-label="Previous week"]');
  await tap(".week-strip .day-pill:last-child");
  const summary = await text(".day-summary");
  await tap(".diary-water");
  await visible(input);
  await tap(".water-dialog .water-buttons button:last-child");
  assert.equal(await value(input), "750");
  await tap(".water-dialog .water-buttons button:first-child");
  assert.equal(await value(input), "250");
  await page.select(".water-when select", "18");
  await tap(submit);
  await gone(".water-dialog");
  const entry = '[aria-label="Edit Water"]';
  await visible(entry);
  assert.match(await text(entry), /250 ml/);
  assert.equal(await page.$eval(entry, el => el.closest(".hour-row").querySelector(".hour-label").innerText), "6 PM");
  assert.equal(await text(".day-summary"), summary);
  await tap(undo);
  await gone(entry);
  assert.equal(await text(".day-summary"), summary);

  await tap('.tabbar [href="/"]');
  await visible(bottle);
  assert.match(await text(total), /^750/);
  console.log(width, "custom water, repeat, hour, prior day, undo and unchanged nutrition");
}, async page => {
  if (page.viewport().width === 320) {
    await page.evaluateOnNewDocument(() => {
      HTMLDialogElement.prototype.showModal = undefined;
      HTMLDialogElement.prototype.close = undefined;
    });
  }
}).catch(error => {
  console.error(error);
  process.exitCode = 1;
});
