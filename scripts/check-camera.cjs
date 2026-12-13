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
    await tap('.cam [aria-label="Retake"]');
    await page.waitForSelector(".cam-shutter:enabled");
    await checkFrame("video");
    console.log("Meal capture and retake filled the screen. Barcode mode kept its guide.");
  } finally {
    await browser.close();
  }
}

checkCamera().catch((error) => {
  console.error(error);
  process.exitCode = 1;
});
