// Android can enlarge text without changing the available width in CSS pixels.
const assert = require("node:assert/strict");
const webDemo = require("./web-demo.cjs");

webDemo([[320, 512, "dark"], [360, 640, "light"]], async ({ page, visible, tap, text, value, width, height }) => {
  const fits = async (selector, count, scale = 1.5) => {
    assert.equal(await page.$$eval(selector, buttons => buttons.length), count, selector);
    await page.$$eval(selector, (buttons, scale) => buttons.forEach(button => {
      // Scale the label independently of its container, matching Android font scale.
      const size = parseFloat(getComputedStyle(button).fontSize);
      button.style.fontSize = size * scale + "px";
    }), scale);
    await page.evaluate(() => document.fonts.ready);
    const issues = await page.$$eval(selector, buttons => buttons.flatMap(button => {
      const b = button.getBoundingClientRect();
      const owner = button.parentElement.getBoundingClientRect();
      const overflow = b.left < Math.max(0, owner.left) - 1 || b.right > Math.min(innerWidth, owner.right) + 1;
      const covered = !button.contains(document.elementFromPoint(b.x + b.width / 2, b.y + b.height / 2));
      const clipped = button.scrollWidth > button.clientWidth + 1 || button.scrollHeight > button.clientHeight + 1;
      return overflow || covered || clipped ? [button.innerText] : [];
    }));
    assert.deepEqual(issues, [], selector);
  };
  await tap('.tabbar [href="/log"]');
  await visible(".day-status-options button");
  await fits(".day-status-options button", 3);
  await fits(".tabbar .tab span", 4);
  await fits(".tabbar .tab, .tabbar .tab-add", 5, 1);
  await tap(".diary .date-trigger");
  await visible(".date-shortcuts");
  await page.$eval(".date-shortcuts", el => el.scrollIntoView({ block: "center", behavior: "instant" }));
  await fits(".date-shortcuts button", 3);
  await tap(".date-shortcuts button:last-child");
  await page.waitForSelector(".date-picker", { hidden: true });
  await fits(".diary .date-trigger, .diary .header-actions button", 4);
  await tap(".diary .header-actions .chip");
  await tap(".tab-add");
  await visible(".food-search input");
  await page.type(".food-search input", "banana");
  await tap(".food-result .result-main");
  await tap(".key-add");
  await tap(".sheet-tabs ::-p-aria(Quick Add)");
  await visible(".quick-form");
  await fits(".sheet-tabs button", 6);

  // Leave the keyboard's worth of room on screen with an incomplete plate.
  const name = '[placeholder="Quick add"]';
  const energy = '.quick-form input[aria-label^="Energy"]';
  await page.type(name, "Fruit salad");
  await page.setViewport({ width, height: 247, isMobile: true, hasTouch: true });
  await page.waitForSelector(".food-logger .sheet-total", { hidden: true });
  for (const field of [name, energy]) {
    await page.$eval(field, el => {
      el.focus();
      el.scrollIntoView({ block: "center", behavior: "instant" });
    });
    const fullyVisible = await page.$eval(field, el => {
      const r = el.getBoundingClientRect();
      return [r.top + 3, r.bottom - 3].every(y => document.elementFromPoint(r.x + r.width / 2, y) === el);
    });
    assert(fullyVisible, field);
  }
  await page.type(energy, "123");
  await page.setViewport({ width, height, isMobile: true, hasTouch: true });
  await visible(".plate");
  await visible(".food-logger .sheet-total");
  assert.match(await text(".plate"), /Banana/);
  assert.equal(await value(name), "Fruit salad");
  assert.equal(await value(energy), "123");
  assert.equal(await text(".plate-buttons .primary"), "Log all 2 items");
  console.log(width, "enlarged status and tab labels fit and Quick Add stayed usable with the keyboard open");
}).catch(error => {
  console.error(error);
  process.exitCode = 1;
});
