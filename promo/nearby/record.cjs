// Run against a local, disposable web demo. Write the output to a review
// directory so a failed or changed take never replaces checked-in media.
const puppeteer = require("puppeteer-core");
const assert = require("node:assert/strict");
const path = require("node:path");
const fs = require("node:fs");
const { execFileSync } = require("node:child_process");
const { setTimeout: wait } = require("node:timers/promises");
const origin = "http://127.0.0.1:8133";
const out = process.argv[2];
const assets = path.resolve(__dirname, "../../crates/openmacro-app/assets");
const resources = new Map([
  ["/walkthrough", ["text/html", path.join(__dirname, "walkthrough.html")]],
  ["/font.woff2", ["font/woff2", path.join(assets, "fonts/inter-variable.woff2")]],
  ...["roast-chicken", "peri-chicken"].map((name) => [
    "/" + name + ".svg",
    ["image/svg+xml", path.join(assets, "icons/foods", name + ".svg")],
  ]),
]);

async function capture() {
  assert(out && process.env.CHROME, "Set CHROME and supply a new output directory.");
  fs.mkdirSync(out);
  const browser = await puppeteer.launch({
    headless: true,
    executablePath: process.env.CHROME,
    args: ["--disable-background-networking", "--enable-unsafe-swiftshader"],
  });
  try {
    const p = await browser.newPage();
    const errors = [];
    p.setDefaultTimeout(9500);
    p.on("pageerror", (e) => errors.push(e.message));
    await p.setViewport({ width: 1280, height: 864, deviceScaleFactor: 1 });
    await p.emulateTimezone("Australia/Sydney");
    await p.emulateMediaFeatures([{ name: "prefers-color-scheme", value: "dark" }]);
    // Only the capture browser uses a fixed dinner date. Timers still run.
    await p.evaluateOnNewDocument(() => {
      const NativeDate = Date;
      const offset = new NativeDate("2026-12-12T19:00:00+11:00").getTime() - NativeDate.now();
      window.Date = class extends NativeDate {
        constructor(...args) {
          super(...(args.length ? args : [NativeDate.now() + offset]));
        }
        static now() {
          return NativeDate.now() + offset;
        }
      };
    });
    await p.setRequestInterception(true);
    p.on("request", (request) => {
      const url = new URL(request.url());
      if (url.protocol === "data:" || url.protocol === "blob:") return request.continue();
      if (url.origin !== origin) return request.abort();
      const file = resources.get(url.pathname);
      if (!file) return request.continue();
      return request.respond({ status: 200, contentType: file[0], body: fs.readFileSync(file[1]) });
    });
    await p.goto(origin + "/walkthrough");
    const app = p.frames().find((frame) => frame.url() === origin + "/");
    // The iframe is scaled to fit the frame. Resolve coordinates in
    // the recording canvas before sending a real pointer event.
    const centre = async (selector) => {
      const box = await p.$eval("iframe", (el) => el.getBoundingClientRect().toJSON());
      const element = await app.waitForSelector(selector, { visible: true });
      const [x, y] = await element.evaluate((el) => {
        const rect = el.getBoundingClientRect();
        return [(rect.left + rect.width / 2) / innerWidth, (rect.top + rect.height / 2) / innerHeight];
      });
      assert(x > 0 && y > 0 && x < 1 && y < 1, selector + " is off screen");
      return [box.left + x * box.width, box.top + y * box.height];
    };
    const prepare = async (selector) => {
      const el = await app.waitForSelector(selector, { visible: true });
      await el.evaluate((e) => e.click());
    };
    await prepare(".demo");
    await prepare(".nearby-link");
    await app.waitForSelector(".sample-area button");
    await wait(500);
    await prepare(".sample-area button");
    await app.waitForSelector(".near-log");
    await wait(420);
    await prepare(".sheet-header > .icon-btn");
    await app.waitForSelector(".sheet", { hidden: true });
    await p.evaluate(async () => {
      await document.fonts.ready;
      await Promise.all([...document.images].map((image) => image.decode()));
    });
    await wait(900);
    const read = async (selector) => app.$eval(selector, (el) => el.innerText.trim());
    assert.equal(await read(".dial-figure"), "1,548");

    // Record the real web view, retaining the compositor's timing between
    // frames. Only the surrounding captions and tap indicator are overlaid.
    const client = await p.createCDPSession();
    const frames = [];
    client.on("Page.screencastFrame", ({ data, metadata, sessionId }) => {
      const name = frames.length + ".jpg";
      fs.writeFileSync(path.join(out, name), Buffer.from(data, "base64"));
      frames.push([name, metadata.timestamp]);
      client.send("Page.screencastFrameAck", { sessionId }).catch(() => {});
    });
    const hold = async (n, duration) => {
      await wait(650);
      await p.screenshot({ path: path.join(out, "step-" + n + ".png") });
      await wait(duration - 650);
    };
    const tap = async (selector, next) => {
      const [x, y] = await centre(selector);
      await p.evaluate(
        ({ x, y }) => {
          const point = document.querySelector("#pointer");
          point.style.left = x - 34.5 + "px";
          point.style.top = y - 34.5 + "px";
          point.animate(
            [
              { transform: "scale(.75)", opacity: 0 },
              { transform: "scale(.48)", opacity: 1, offset: 0.44 },
              { transform: "scale(1.24)", opacity: 0 },
            ],
            { duration: 650, easing: "ease-in-out" },
          );
        },
        { x, y },
      );
      await wait(275);
      await p.mouse.click(x, y, { delay: 70 });
      await p.evaluate((index) => {
        document.querySelectorAll("section").forEach((item, i) => (item.hidden = i !== index));
        document
          .querySelectorAll("footer span")
          .forEach((span, i) => span.classList.toggle("active", i <= index));
      }, next);
    };
    await client.send("Page.startScreencast", {
      format: "jpeg",
      quality: 98,
      maxWidth: 1280,
      maxHeight: 864,
      everyNthFrame: 1,
    });
    await hold(1, 1980);
    await tap(".nearby-link", 1);
    await app.waitForSelector(".near-balance");
    assert.match(await read(".near-balance"), /955/);
    await hold(2, 2390);
    await tap(".near-nav button", 2);
    await app.waitForSelector(".pair-after");
    const pair = await read(".near-compare");
    for (const word of ["Half Chicken", "PERi", "593", "715", "84", "108", "955", "833", "10", "15"]) {
      assert(pair.includes(word), "Unexpected comparison, check " + word);
    }
    await hold(3, 3340);
    await tap(".pair-actions .near-log", 3);
    await app.waitForSelector(".toast");
    assert.match(await read(".toast"), /Half Chicken/);
    await hold(4, 2400);
    assert.equal(await read(".dial-figure"), "955");
    await client.send("Page.stopScreencast");
    assert.deepEqual(errors, []);
    assert(frames.length > 20);
    const last = frames.at(-1);
    const end = Date.now() / 1000;
    const seconds = end - frames[0][1];
    assert(seconds > 8 && seconds < 20, "Check the browser recording speed.");
    const list = frames.map(([file, t], i) => {
      const dt = (frames[i + 1]?.[1] ?? end) - t;
      return "file " + file + "\noption framerate 1000\nduration " + Math.max(0.001, dt).toFixed(4);
    });
    fs.writeFileSync(
      path.join(out, "frames.txt"),
      list.join("\n") + "\nfile " + last[0] + "\noption framerate 1000\n",
    );
    console.log("Recorded", frames.length, "frames in", seconds.toFixed(2), "seconds");
    return seconds;
  } finally {
    await browser.close();
  }
}

function render(seconds) {
  const encode = (args) =>
    execFileSync("ffmpeg", ["-hide_banner", "-loglevel", "error", ...args], {
      cwd: out,
      stdio: "inherit",
    });
  encode([
    "-f",
    "concat",
    "-safe",
    "0",
    "-i",
    "frames.txt",
    "-vf",
    "fps=30,trim=duration=" + seconds.toFixed(4) + ",format=yuv420p",
    "-c:v",
    "libx264",
    "-preset",
    "slow",
    "-crf",
    "17",
    "-movflags",
    "+faststart",
    "nearby-demo.mp4",
  ]);
  encode([
    "-i",
    "nearby-demo.mp4",
    "-filter_complex",
    "fps=10,scale=800:-2:flags=lanczos,split[a][b];[a]palettegen=stats_mode=full:max_colors=192[pal];[b][pal]paletteuse=dither=bayer:bayer_scale=4:diff_mode=rectangle",
    "-loop",
    "0",
    "nearby-demo.gif",
  ]);
}
capture()
  .then(render)
  .catch((e) => {
    console.error(e);
    process.exitCode = 1;
  });
