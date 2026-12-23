# Earlier OpenMacro tour

The [42-second narrated tour](../../docs/media/openmacro-tour.mp4) shows an earlier interface and food catalogue. The [current demo](../nearby/README.md) records the web preview. For the submitted mobile editions use the [store screenshot guide](../../docs/STORE_LISTING.md#screenshots-in-order). This archive uses [HyperFrames](https://hyperframes.heygen.com) with GSAP.

| File | What it is |
|---|---|
| `index.html` | The composition: six scenes over the app's screenshots |
| `voiceover.txt` | The narration, one paragraph per scene |
| `make_voiceover.py` | Makes `assets/voiceover.mp3` with ElevenLabs (voice: Eric), then times the scenes and animations to it |
| `assets/` | Screenshots, the icon, the voiceover and the Inter font (SIL OFL) |
| `thumbnail.png` | A thumbnail with a play button, for sharing the video |

## Making it again

Use Node.js 22 or later and FFmpeg. From the repository root, run these commands in the tour directory. The [package scripts](package.json) use the pinned HyperFrames version.

```bash
cd promo/tour
npm run dev
# After stopping the preview
npm run check
npm run render -- --quality high --output renders/openmacro-tour.mp4
```

The existing [narration](voiceover.txt) and audio are included. Only regenerate them if the script changes. Running `python3 make_voiceover.py` sends the text to ElevenLabs, can incur charges and updates the audio, timing and scene cues. It reads `ELEVENLABS_API_KEY` from the environment or `~/.openmacro-eval/keys.env`. Keep credentials outside Git.

To make a smaller copy with normalised audio, stay in `promo/tour`. Write to a temporary folder and review it before replacing the archived media.

```bash
out=$(mktemp -d)
ffmpeg -i renders/openmacro-tour.mp4 -c:v libx264 -preset slow -crf 24 -pix_fmt yuv420p \
  -movflags +faststart -af loudnorm=I=-16:TP=-1.5:LRA=11 -c:a aac -b:a 128k \
  "$out/openmacro-tour.mp4"
```

New screenshots go in `assets/`, with the same names, at 720 pixels wide.

The [archived loop](../../docs/images/tour-preview.gif) shows the previous logging scene.

```bash
ffmpeg -ss 11.8 -t 11.9 -i renders/openmacro-tour.mp4 -vf "fps=10,scale=720:-1:flags=lanczos,split[a][b];[a]palettegen=max_colors=64:stats_mode=full[p];[b][p]paletteuse=dither=bayer:bayer_scale=5:diff_mode=rectangle" "$out/tour-preview.gif"
```
