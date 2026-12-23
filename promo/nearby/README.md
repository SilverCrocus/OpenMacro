# Compare dinner in Melbourne

This demo shows the [free comparison flow](../../docs/EAT_OUT_NEAR_ME.md#current-experience) on the public repository’s web preview. It does not require a location permission, AI account or subscription. The [short recording](../../docs/media/nearby-demo.mp4) and [silent loop](../../docs/images/nearby-demo.gif) use the running web app. A new browser profile opens the example diary and chooses **Explore Melbourne** before the recording starts. The camera then follows three presses, **Near me → Compare → Log**. The surrounding captions and pointer are part of the recording.

## Record locally

Use a local Node installation with Puppeteer Core, a Chrome executable, and FFmpeg with libx264 and GIF support. The checked-in take used Node 24 and Puppeteer Core 25.19.0. Start the web preview from the repository root.

```sh
dx serve --package openmacro-app --platform web --port 8133 --addr 127.0.0.1 --open false
```

Wait for **Build completed successfully**. An early HTTP response can still be a build screen. In a second terminal at the repository root, point `CHROME` to the browser executable and give the script a new output directory. You can keep the recording dependencies outside the repo.

```sh
work=$(mktemp -d)
npm install --prefix "$work" puppeteer-core@25.19.0
CHROME="/path/to/chrome" NODE_PATH="$work/node_modules" node promo/nearby/record.cjs "$work/take"
```

If you already installed [the browser test dependencies](../../docs/DEVELOPMENT.md#browser-checks), reuse `CHROME` and `NODE_PATH` and choose a fresh output directory. The example diary selector belongs to the web preview. Use a [synthetic JSON backup](../../docs/STORE_LISTING.md#repeat-the-shoot) for native screenshots.

The demo uses the browser’s local clock set to dinner on 12 December 2026 in Melbourne. The script intercepts only the capture browser's requests, loads artwork from this checkout, blocks external HTTP requests and sends three mouse clicks to the app. It never opens the map, requests location or uses an AI service. The recording includes the real time the app spends animating the changes.

Check the four stills, both films and the captions against the diary. The example starts with 1,548 kcal and 93 g protein left. After the 593 kcal chicken, both Compare and Dashboard should show 955 kcal left. The script checks the example figures before encoding. If the diary or menu changes, review the captions and checks before updating the files. Keep frames and temporary dependencies outside the repository.

## Social preview

Open [the store graphic](../store/feature.html#social) locally with the `#social` fragment. Capture the 1280 × 640 viewport at 1× after Inter and the images load for [the repository preview](../../docs/images/social-preview.png). Without the fragment the page retains the 1024 × 500 Play artwork. A repository owner can upload the social preview in GitHub settings.

The [previous narrated tour](../tour/README.md) documents an older version.
