# AI photo logging: model comparison

Which vision model should OpenMacro use to log food from a photo? We
measured models on real photos rather than relying on published
benchmarks, which lag a model generation behind.

## Method

- **Photos:** every overhead photo in the test split of Google's
  [Nutrition5k](https://github.com/google-research-datasets/Nutrition5k)
  dataset (CC BY 4.0) of a dish with at least 30 kcal: 456 dishes. Every
  dish was weighed and its nutrients computed from its weighed
  ingredients. Dishes range from 30 to 1,051 kcal (median 250 kcal,
  184 g).
- **Two halves:** the dishes are in a fixed random order, and each is in
  one of two halves, *tune* (232) and *holdout* (224). Prompt and setting
  changes are tried on the tune half and judged once on the holdout half,
  so a score isn't flattered by changes fitted to the photos it is
  measured on. Any first n dishes of a half are a fair sample.
- **Prompt:** the one in `crates/openmacro-ai` that the app uses. The
  model lists each food with its weight in grams and its own estimate of
  calories and macros.
- **Two ways to get calories:**
  - **Model:** the model's own estimate.
  - **Database:** each food matched by name to OpenMacro's food database,
    with nutrients taken from the match.
- **Calls:** November 2026. Gemini through OpenRouter, with the reply's
  JSON schema enforced. Claude through Anthropic's own API, free-form:
  with the schema enforced, Claude Sonnet 5.5 answered with placeholder
  items (`"name": "x", "grams": 0`) for 2 of 5 photos, as Claude Haiku
  did through OpenRouter in October.
- **Measures:**
  - Average calories off per dish, and the median percentage error.
  - CCC, the concordance correlation coefficient: 1 means perfect
    agreement, and it is lowered by both scatter and bias.
  - Paired differences: every model answered the same photos, so two
    models are compared photo by photo, which is much more precise than
    comparing their averages.
  - Weight error, time per photo, the cost per 1,000 photos, and the cost
    per user per month at three photos a day. Gemini costs are what
    OpenRouter billed; Claude costs are tokens at Anthropic's list price.

The whole comparison cost about $12.

## Results

All 456 photos:

| Model | Calories off (model) | Median error | CCC | Calories off (database) | Weight: median error | Time | Per 1,000 photos | Per user per month |
|---|---|---|---|---|---|---|---|---|
| **Gemini 4 Carbon** | 75 kcal | 24% | 0.83 | 77 kcal | 19% | 14.6 s | $9.28 | $0.84 |
| Gemini 3.8 Flash, low thinking | 81 kcal | 26% | 0.81 | 104 kcal | 20% | 5.2 s | $2.08 | $0.19 |
| Gemini 3.1 Flash Lite (app default) | 87 kcal | 27% | 0.79 | 104 kcal | 21% | 4.4 s | $0.72 | $0.06 |
| Claude Sonnet 5.5, low effort | 91 kcal | 28% | 0.77 | 117 kcal | 25% | 3.9 s | $4.23 | $0.38 |
| Claude Sonnet 5.5 | 91 kcal | 28% | 0.77 | 117 kcal | 26% | 3.6 s | $4.60 | $0.41 |
| Claude Haiku 5.5 | 102 kcal | 32% | 0.77 | 131 kcal | 36% | 5.8 s | $0.49 | $0.04 |
| Claude Haiku 5.5, high effort | 105 kcal | 34% | 0.75 | 134 kcal | 35% | 5.9 s | $0.58 | $0.05 |
| Claude Haiku 5.5, low effort | 113 kcal | 34% | 0.74 | 134 kcal | 35% | 3.7 s | $0.30 | $0.03 |

- Every model answered all 456 photos. Claude Sonnet 5.5 at low effort
  wrote broken JSON for 6 of them, and answered them properly when
  asked again.
- The order is the same on each half. On the holdout half: Carbon
  73 kcal, 3.8 Flash 78, Flash Lite 85, Sonnet 90 (low effort 86), Haiku
  97.
- Times were measured with 8 to 10 requests at once, so a single request
  from the app is usually quicker: Flash Lite took 2.4 s in October.

**Paired differences** in calories off per photo, with 95% intervals
(negative means more accurate):

| Comparison | Difference |
|---|---|
| Gemini 4 Carbon vs Gemini 3.1 Flash Lite | −12 ± 6 kcal |
| Gemini 3.8 Flash vs Gemini 3.1 Flash Lite | −6 ± 5 kcal |
| Gemini 4 Carbon vs Gemini 3.8 Flash | −6 ± 5 kcal |
| Claude Sonnet 5.5 vs Gemini 3.1 Flash Lite | +4 ± 6 kcal |
| Claude Sonnet 5.5 vs Claude Haiku 5.5 | −11 ± 7 kcal |
| Claude Haiku 5.5 vs Gemini 3.1 Flash Lite | +15 ± 8 kcal |
| Claude Haiku 5.5, high vs default effort | +3 ± 5 kcal |
| Claude Sonnet 5.5, low vs default effort | −1 ± 3 kcal |

**Gemini 4 screen:** the newer Gemini 4 models on the first 100 photos of
the tune half, with the Gemini 3 models for comparison (the margin on
100 photos is roughly ±9 kcal). Only Carbon went on to all 456.

| Model | Calories off (model) | Calories off (database) | Time | Per user per month |
|---|---|---|---|---|
| Gemini 4 Carbon | 80 kcal | 85 kcal | 14.6 s | $0.88 |
| Gemini 4 Hydrogen | 83 kcal | 100 kcal | 9.9 s | $0.87 |
| Gemini 3.8 Flash, low thinking | 85 kcal | 121 kcal | 5.4 s | $0.19 |
| Gemini 4 Argon, low thinking | 86 kcal | 105 kcal | 9.5 s | $0.54 |
| Gemini 3.1 Flash Lite | 94 kcal | 120 kcal | 5.0 s | $0.07 |

Gemini 4 Neon wasn't tested: it costs more per token than Claude
Sonnet 5.5, the most we would pay for a model.

### Earlier comparison (October 2026)

100 evenly spaced photos from the same test split, every model through
OpenRouter. Claude Haiku is free-form here as well.

| Model | Calories off (model) | Median error | CCC | Calories off (database) | Weight: median error | Time | Per 1,000 photos |
|---|---|---|---|---|---|---|---|
| Gemini 3.8 Flash, low thinking | 88 kcal | 27% | 0.80 | 116 kcal | 21% | 5.1 s | $2.08 |
| **Gemini 3.1 Flash Lite** | 88 kcal | 28% | 0.80 | 104 kcal | 23% | 2.4 s | $0.67 |
| Gemini 3.1 Flash Lite, free-form | 93 kcal | 26% | 0.78 | 97 kcal | 18% | 2.4 s | $0.57 |
| Gemini 3.5 Flash Lite | 98 kcal | 30% | 0.75 | 104 kcal | 22% | 2.3 s | $0.93 |
| Gemma 4 26B (open weights), free-form | 98 kcal | 29% | 0.75 | 117 kcal | 22% | 4.7 s | $0.08 |
| Qwen 3.8 Flash, low thinking, free-form | 103 kcal | 36% | 0.72 | 111 kcal | 30% | 19.6 s | $0.60 |
| Claude Haiku 5.5, free-form | 109 kcal | 29% | 0.75 | 126 kcal | 37% | 5.0 s | $0.45 |
| GPT-6 Luna, low thinking | 109 kcal | 33% | 0.74 | 121 kcal | 28% | 6.7 s | $0.25 |

Gemma answered 99 of 100 photos and Qwen 99; every other model answered
all 100.

**Baseline:** on those 100 photos we also matched each dish's *true*
ingredient names and weights to the database. That gave 65 kcal off
(median 13%, CCC 0.88). This is the error the matching alone adds,
mostly from terse names: for example, "eggs" matched a frozen egg
mixture.

## Findings

- **Gemini 4 Carbon is the most accurate,** 12 kcal a photo better than
  Gemini 3.1 Flash Lite. But it takes about three times as long and
  costs about 13 times as much.
- **Gemini 3.8 Flash is a small but real step up** from Flash Lite, at
  three times the price.
- **Claude Sonnet 5.5 is no more accurate than Gemini 3.1 Flash Lite,**
  at about seven times the price. It beats Claude Haiku 5.5, which
  overestimates: 11% too many calories and 18% too much weight.
- **More effort doesn't help Claude.** Haiku was no better at high effort
  and worse at low; Sonnet was the same at low effort, but sometimes
  wrote broken JSON there.
- **A correction factor isn't worth building in.** A factor learned on
  the tune half and tried on the holdout half helped only Haiku (×0.90,
  97 → 88 kcal). It didn't help Flash Lite (85 → 88) or Carbon (73 → 73),
  even though Carbon underestimates by 13%: their errors are scatter,
  not a steady bias. It might also not carry over from Nutrition5k's
  cafeteria plates to people's own meals.
- **The model's own calorie estimate still beats database matching** for
  every model except Gemini 4 Carbon, whose food names match the database
  almost as well (77 against 75 kcal). Database nutrients only help when
  the match is right.
- **Portions are still the main source of error.** Every model is 19% or
  more off on weight for the median dish.
- **Cost is small for every model.** At three photos a day, Gemini 3.1
  Flash Lite costs about 6 cents a month and Gemini 4 Carbon about
  84 cents.

## Recommendation

- **Gemini 4 Carbon is our lead model.** It is the most accurate, and its
  food names match the database best. Use it where accuracy matters
  most, such as a paid tier, and as the model to beat in future
  comparisons.
- **Keep Gemini 3.1 Flash Lite as the app's default** for now. It answers
  in a third of the time at a tenth of the price, which suits a free
  key, and is 12 kcal a photo less accurate.
- **Offer Gemini 3.8 Flash** as the middle ground: a little more accurate
  than Flash Lite at three times the price.
- **With an Anthropic key, Claude Haiku 5.5 is the cheap choice** and
  Claude Sonnet 5.5 the more accurate one.
- **Send Claude free-form JSON,** and treat an answer of only placeholder
  items as a failure to retry, not a photo without food.
- **Keep the model a setting,** because new models arrive every few months.
- **Use the model's own nutrients** for each item unless a database match
  is clearly the same food.
- **Let the user adjust weights** before logging.

## Rerunning

```bash
cargo run --release -p openmacro-ai --features eval --bin food-photo-eval -- fetch data/nutrition5k
cargo run --release -p openmacro-ai --features eval --bin food-photo-eval -- models --keys ~/.openmacro-eval/keys.env --filter flash
cargo run --release -p openmacro-ai --features eval --bin food-photo-eval -- run data/nutrition5k --keys ~/.openmacro-eval/keys.env --model openrouter:google/gemini-3.1-flash-lite
cargo run --release -p openmacro-ai --features eval --bin food-photo-eval -- run data/nutrition5k --keys ~/.openmacro-eval/keys.env --split tune --limit 100 --model anthropic:claude-haiku-5-5@low+freeform
cargo run --release -p openmacro-ai --features eval --bin food-photo-eval -- report data/nutrition5k --foods crates/openmacro-app/assets/foods.db --price anthropic:claude-haiku-5-5+freeform=0.10,0.50
```

- A model is `provider:model`, then optionally `@effort` and `+freeform`.
- `--split tune|holdout` and `--limit n` pick the photos for both `run`
  and `report`.
- `--price spec=input,output` gives dollars per million tokens, for
  providers that don't report what a request cost (Anthropic).

Answers are saved in `data/nutrition5k/runs`, so a rerun only asks about
new photos, and the report can be redone (for example after improving the
matching) at no cost.
