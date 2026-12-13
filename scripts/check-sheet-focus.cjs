// Exercise forward and reverse keyboard navigation in the web demo.
const assert = require("node:assert/strict");
const webDemo = require("./web-demo.cjs");

webDemo([[320, 568, "light"], [390, 844, "dark"]], async ({ page, visible, gone, value, width }) => {
  const press = key => page.keyboard.press(key);
  const focused = selector => page.waitForFunction(
    s => document.activeElement.matches(s), {}, selector
  );
  const enter = async selector => {
    await visible(selector);
    await page.focus(selector);
    await press("Enter");
  };
  const previous = async () => {
    await page.keyboard.down("Shift");
    await press("Tab");
    await page.keyboard.up("Shift");
  };
  const close = ".food-logger .sheet-header .icon-btn";
  const add = ".tab-add";
  const search = ".food-filter input";

  await enter(add);
  await focused(close);
  await previous();
  assert(await page.evaluate(() => !!document.activeElement.closest(".food-logger")));
  await press("Tab");
  await focused(close);
  await press("Tab");
  await focused(".food-logger .date-trigger");
  await press("Enter");
  await focused('.month-days [tabindex="0"]');
  await press("Escape");
  await focused(".food-logger .date-trigger");

  await enter(".repeat-heading button");
  await focused(".meal-list .icon-btn");
  const card = ".meal-list .repeat-main";
  await enter(card);
  await focused(".meal-review .icon-btn");
  await previous();
  await focused(".meal-review .log-meal");
  await press("Tab");
  await focused(".meal-review .icon-btn");
  await press("Escape");
  await focused(card);
  assert(await page.evaluate(s => document.activeElement === document.querySelector(s), card));
  await press("Escape");
  await focused(".repeat-heading button");

  await page.type(search, "oats");
  await press("Escape");
  await page.waitForFunction(s => document.querySelector(s)?.value === "", {}, search);
  await page.type(search, "banana");
  await enter(".food-result .result-main");
  await enter(".key-add");
  await visible(".plate");
  await enter(close);
  await focused(".draft-choice");
  await previous();
  await focused(".draft-edit");
  await press("Tab");
  await focused(".draft-choice .icon-btn");
  await press("Escape");
  await focused(close);
  await press("Escape");
  await gone(".food-logger");
  await focused(add);
  await visible(".tab-add-badge");
  await press("Enter");
  await focused(close);
  assert.equal(await value(search), "banana");
  await enter(close);
  await enter(".draft-discard");
  await focused(add);
  await gone(".tab-add-badge");
  await press("Tab");
  await focused('.tabbar [href="/plan"]');
  console.log(width, "keyboard focus, nested Escape, paused draft and return passed");
}).catch(error => {
  console.error(error);
  process.exitCode = 1;
});
