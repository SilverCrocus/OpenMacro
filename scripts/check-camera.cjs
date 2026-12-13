// Run against the web demo with the same Chrome setup as check-themes.cjs.
const assert = require("node:assert/strict");
const puppeteer = require("puppeteer-core");

async function checkCamera() {
  assert(process.env.CHROME, "Set CHROME to the local Chrome executable.");
  const browser = await puppeteer.launch({
    executablePath: process.env.CHROME,
    args: ["--use-fake-device-for-media-stream", "--use-fake-ui-for-media-stream"],
  });
  try {
    const page = await browser.newPage();
    const errors = [];
    page.on("pageerror", error => errors.push(error.message));
    page.setDefaultTimeout(10000);
    const base = "http://127.0.0.1:8133/";
    const size = (width, height) => page.setViewport({ width, height, hasTouch: true, isMobile: true });
    await size(390, 844);
    await page.emulateMediaFeatures([{ name: "prefers-reduced-motion", value: "reduce" }]);
    // Hold the request locally so the photo can be checked during analysis.
    await page.setRequestInterception(true);
    page.on("request", (request) => {
      if (request.url() === base + "chat/completions") return;
      if (request.url().startsWith(base)) return request.continue();
      return request.abort();
    });
    await page.goto(base);
    const tap = async (selector) => {
      const control = await page.waitForSelector(selector, { visible: true });
      // Keep settings actions clear of the fixed tab bar.
      await control.evaluate((e) => e.scrollIntoView({ block: "center", behavior: "instant" }));
      await control.tap();
    };
    await tap(".setup .demo");
    await tap('.tabbar [href="/more"]');
    await tap('[href="/more/ai"]');
    await page.waitForSelector(".ai-config select");
    await page.select(".ai-config select", "custom");
    await page.type(".ai-config input[type=url]", base);
    await page.type(".ai-config input[type=text]", "demo");
    await tap(".ai-config .primary:enabled");
    await page.waitForSelector(".ai-config ::-p-text(AI logging is on)");
    await tap('.tabbar [href="/"]');
    await tap(".tab-add");
    await tap(".sheet-tabs ::-p-aria(AI)");

    const checkFrame = async (tag) => {
      const { width, height } = page.viewport();
      const media = await page.waitForSelector(`.cam ${tag}.cam-media`, { visible: true });
      assert.deepEqual(await media.boundingBox(), { x: 0, y: 0, width, height });
      assert.equal(await media.evaluate((e) => getComputedStyle(e).maskImage), "none");
      assert.equal(await page.$(".cam .macro-dial, .cam .cam-ring-svg, .cam .cam-hole"), null);
    };
    await page.waitForSelector(".cam-shutter:enabled");
    await checkFrame("video");
    const describe = '.cam [aria-label="Describe the meal"]';
    await tap(describe);
    await page.waitForSelector(".cam-sheet textarea", { visible: true });
    await page.keyboard.press("Escape");
    await page.waitForSelector(".cam-sheet", { hidden: true });
    assert(await page.evaluate(s => document.activeElement.matches(s), describe));
    await checkFrame("video");
    await size(320, 568);
    await checkFrame("video");
    await tap(".cam-modes ::-p-aria(Barcode)");
    await page.waitForSelector(".cam-frame", { visible: true });
    await tap(".cam-modes ::-p-aria(Meal)");
    await checkFrame("video");
    const request = page.waitForRequest(base + "chat/completions");
    await tap(".cam-shutter");
    const photo = await request;
    await checkFrame("img");
    const item = { name: "Banana", grams: 100, kcal: 89, protein_g: 1, fat_g: 0, carbs_g: 23 };
    const content = JSON.stringify({ meal: "Snack", items: [item] });
    await photo.respond({ body: JSON.stringify({ choices: [{ message: { content } }] }) });
    await page.waitForSelector(".cam .cam-ring-svg", { visible: true });
    await page.waitForSelector(".cam ::-p-aria(Log meal)", { visible: true });
    await tap('.cam [aria-label="Retake"]');
    await page.waitForSelector(".cam-shutter:enabled");
    await checkFrame("video");
    console.log("Meal capture and retake filled the screen. Barcode mode kept its guide.");

    // Cancelling a retake returns to the original estimate.
    const plate = () => page.$eval(".plate", el => el.innerText);
    await tap('.cam [aria-label="Close camera"]');
    assert.match(await plate(), /Banana/);
    await tap(".sheet-tabs ::-p-aria(Quick Add)");
    const name = '[placeholder="Quick add"]';
    await page.waitForSelector(name);
    await page.type(name, "Pear crumble");
    await page.type('.quick-form input[aria-label^="Energy"]', "113");
    await tap(".sheet-tabs ::-p-aria(AI)");
    const retake = '.cam [aria-label="Retake"]';
    const capture = async (button, items, result) => {
      const next = page.waitForRequest(base + "chat/completions");
      await tap(button);
      const body = JSON.stringify({ meal: "Snack", items });
      const sent = await next;
      await sent.respond({ body: JSON.stringify({ choices: [{ message: { content: body } }] }) });
      const camera = items.length ? ".cam .cam-ring-svg" : ".cam .cam-card[role=alert]";
      await page.waitForSelector(result || camera, { visible: true });
      return sent.postData();
    };
    const shutter = ".cam-shutter:enabled";
    await tap(retake);
    await capture(shutter, []);
    assert.match(await plate(), /Banana/);
    await capture(".cam .cam-card .primary", [{ ...item, name: "Apple" }]);
    assert.doesNotMatch(await plate(), /Banana/);
    assert.match(await plate(), /Apple/);
    // Another food appends. A retake only replaces that last answer, even
    // with the same food name on both photos and an unfinished Quick Add.
    await tap('.cam [aria-label="Add another food"]');
    await capture(shutter, [{ ...item, name: "Apple" }]);
    await page.waitForSelector(".cam ::-p-aria(Review 2 items)");
    await tap(retake);
    await capture(shutter, [{ ...item, name: "Mango" }]);
    assert.match(await plate(), /Apple/);
    assert.match(await plate(), /Mango/);
    assert.equal(await page.$(".cam ::-p-aria(Log meal)"), null);
    await tap(".cam ::-p-aria(Review 2 items)");
    await page.waitForSelector(".ai-note textarea");
    await page.type(".ai-note textarea", "Use papaya instead of mango");
    await capture(".plate-buttons ::-p-aria(Update)", [], ".food-logger .error[role=alert]");
    assert.match(await plate(), /Mango/);
    const retry = await capture(".food-logger ::-p-aria(Try again)", [{ ...item, name: "Papaya" }], ".ai-found");
    assert.match(retry, /Use papaya instead of mango/);
    assert.match(await plate(), /Apple/);
    assert.match(await plate(), /Papaya/);
    assert.doesNotMatch(await plate(), /Mango/);
    await tap(".review-quick");
    await page.waitForSelector(name);
    assert.equal(await page.$eval(name, el => el.value), "Pear crumble");
    assert.equal(await page.$eval(".plate-actions .primary", el => el.innerText), "Log all 3 items");
    assert.deepEqual(errors, []);
    console.log("Camera results and Quick Add stayed together until review.");
  } finally {
    await browser.close();
  }
}

checkCamera().catch((error) => {
  console.error(error);
  process.exitCode = 1;
});
