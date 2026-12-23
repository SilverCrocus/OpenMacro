# AI photo logging and portion estimates

The [GitHub APK](../README.md#github-apk) lets people choose a provider. The [store builds](SUPPORTER.md) use a hosted service and let people enter a measured weight. Check suggested foods and portions before logging in either edition.

## What the tests cover

- **November 2026.** The [provider comparison](#results) below covers 456 overhead photos. Prices, model names and latency describe that experiment. They are separate from subscription pricing and current model availability.
- **December 2026.** A [portion study](#can-a-local-model-improve-portions) tested the effect of changing the estimated weight on a subset of the same dishes. The follow-up used different methods. Compare methods within a study.
- Both used [Nutrition5k](https://github.com/google-research-datasets/Nutrition5k) cafeteria meals with weighed ingredients. The results cannot predict an individual meal, home cooking or an Australian restaurant portion.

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
    with nutrients taken from the match, or the model's own estimate when
    no food is close enough (see [Matching](#matching-foods-to-the-database)).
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

The whole comparison cost about $16.

## Results

All 456 photos:

| Model | Calories off (model) | Median error | CCC | Calories off (database) | Weight: median error | Time | Per 1,000 photos | Per user per month |
|---|---|---|---|---|---|---|---|---|
| **Gemini 4 Carbon** | 75 kcal | 24% | 0.83 | 76 kcal | 19% | 14.6 s | $9.28 | $0.84 |
| Gemini 3.8 Flash, low thinking | 81 kcal | 26% | 0.81 | 82 kcal | 20% | 5.2 s | $2.08 | $0.19 |
| Gemini 3.1 Flash Lite (app default) | 87 kcal | 27% | 0.79 | 88 kcal | 21% | 4.4 s | $0.72 | $0.06 |
| Claude Sonnet 5.5, low effort | 91 kcal | 28% | 0.77 | 91 kcal | 25% | 3.9 s | $4.23 | $0.38 |
| Claude Sonnet 5.5 | 91 kcal | 28% | 0.77 | 92 kcal | 26% | 3.6 s | $4.60 | $0.41 |
| Claude Haiku 5.5 | 102 kcal | 32% | 0.77 | 105 kcal | 36% | 5.8 s | $0.49 | $0.04 |
| Claude Haiku 5.5, high effort | 105 kcal | 34% | 0.75 | 108 kcal | 35% | 5.9 s | $0.58 | $0.05 |
| Claude Haiku 5.5, low effort | 113 kcal | 34% | 0.74 | 117 kcal | 35% | 3.7 s | $0.30 | $0.03 |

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
| Gemini 4 Carbon | 80 kcal | 82 kcal | 14.6 s | $0.88 |
| Gemini 4 Hydrogen | 83 kcal | 85 kcal | 9.9 s | $0.87 |
| Gemini 3.8 Flash, low thinking | 85 kcal | 85 kcal | 5.4 s | $0.19 |
| Gemini 4 Argon, low thinking | 86 kcal | 88 kcal | 9.5 s | $0.54 |
| Gemini 3.1 Flash Lite | 94 kcal | 96 kcal | 5.0 s | $0.07 |

Gemini 4 Neon wasn't tested: it costs more per token than Claude
Sonnet 5.5, the most we would pay for a model.

### Matching foods to the database

The database column above uses the matcher as improved in November 2026.
The October matcher took the first search result of the most specific
search, and often picked a food in the wrong state or a different food:
"apple" matched dried apple, "white rice" uncooked rice, "steak" steak
sauce and "chia seed pudding" chia seeds. The new matcher, in
`crates/openmacro-ai/src/matching.rs`:

- scores every result of every search by how far its name is from the
  model's: a food word it lacks counts heavily, a cooking word little;
- counts words that make it a different food ("dried", "uncooked",
  "sauce", "breaded"), raw food for a cooked one, and branded and
  restaurant foods against it;
- leaves the item with the model's own estimate when the closest food is
  too far, or when its energy for the item's weight is more than 1.5
  times the model's estimate, or less than two thirds of it.

The matching can be measured without a model: `food-photo-eval matching`
matches each dish's *true* ingredient names, with their measured weights,
and compares the calories with the measured ones.

| | October matcher | New matcher |
|---|---|---|
| True ingredients, tune half | 64 kcal off, CCC 0.88 | 32 kcal off, CCC 0.96 |
| True ingredients, holdout half | 56 kcal off, CCC 0.90 | 32 kcal off, CCC 0.95 |

The rules were worked out on the tune half. On the holdout half, the
models' foods matched to the database were as accurate as the models' own
estimates (within 2 kcal) where the October matcher had added up to
23 kcal. From 50% (Claude Sonnet) to 80% (Gemini 4 Carbon) of the items
matched a database food.

| Holdout half, calories off | Model's estimate | October matcher | New matcher |
|---|---|---|---|
| Gemini 4 Carbon | 73 kcal | 71 kcal | 73 kcal |
| Gemini 3.8 Flash | 78 kcal | 99 kcal | 79 kcal |
| Gemini 3.1 Flash Lite | 85 kcal | 94 kcal | 85 kcal |
| Claude Sonnet 5.5 | 90 kcal | 107 kcal | 90 kcal |
| Claude Haiku 5.5 | 97 kcal | 120 kcal | 99 kcal |

A tighter energy check (1.25 times) brought the database within a
kilocalorie of the models but matched about a sixth fewer items; no
setting made it more accurate than the models' own estimates.

### Portion prompts

Weights are the biggest source of error, so we tried three prompts that
change only how the app's prompt asks for weights (they are in
`crates/openmacro-ai/eval-prompts`):

- **scale:** work out the scale first from the usual sizes of plates,
  bowls and cutlery (a dinner plate is about 26 cm across), then judge
  how much of the plate each food covers and how high it is piled.
- **anchors:** typical weights as served, such as about 170 g for a cup
  of cooked rice and 150 g for a cooked chicken breast.
- **scale-anchors:** both.

On the tune half, compared photo by photo with the app's prompt
(negative means more accurate):

| Prompt | Gemini 3.1 Flash Lite | Claude Haiku 5.5 |
|---|---|---|
| scale | +3.0 ± 6.0 kcal | −0.8 ± 7.4 kcal |
| anchors | +0.5 ± 6.4 kcal | +2.2 ± 6.7 kcal |
| scale-anchors | +3.1 ± 6.6 kcal | −1.4 ± 6.6 kcal |

None helped. The scale prompt brought Haiku's overestimate of weight down
from 17% to 13%, but not its calorie error. As no prompt was better,
Gemini 4 Carbon wasn't tried with them, and the holdout half was left
for a future candidate.

**Asking several times** and taking the median, using these saved
answers, didn't help much either: 2 kcal better for Flash Lite (median
of 2 answers, ±4) and 4 kcal for Haiku (median of 4, ±4), at two to four
times the cost. The median of Gemini 4 Carbon, Gemini 3.8 Flash and Flash
Lite was 4 kcal *less* accurate than Carbon alone.

### A quick answer, then a second opinion

Could the app answer as quickly as Gemini 3.1 Flash Lite and then, in the
background, replace the answer with Gemini 4 Carbon's? We tried two ways
of asking Carbon on the tune half:

- **Fresh:** the same prompt and photo, sent at the same time as Flash
  Lite's request.
- **Reviewing:** the photo with Flash Lite's answer, asking Carbon to
  correct it (`eval-prompts/review.txt`, `run --review`). This can only
  start once Flash Lite has answered.

| Tune half | Flash Lite | Carbon, fresh | Carbon reviewing |
|---|---|---|---|
| Calories off | 89 kcal | 77 kcal | 80 kcal |
| Against Flash Lite, photo by photo | | −11 ± 9 kcal | −9 ± 7 kcal |
| Plate visibly changes (by over 50 kcal and 15%) | | 36% of photos | 25% |
| Same number of foods as Flash Lite | | 59% | 65% |
| Cost per 1,000 photos | $0.72 | $9.30 | $11.00 |
| Time for one request on its own | 2.8 s (2.2 to 4.2) | 15 s (9 to 39) | 14 s (8 to 20), after Flash Lite's |

Reviewing was about as accurate as asking fresh (+3 ± 5 kcal) and
changed the plate less often, but it cost more and its answer came
later. Carbon's advantage is largest for big meals: where Flash Lite
estimated over 450 kcal (14% of photos, over both halves), Carbon was
36 ± 29 kcal closer; under 250 kcal, 8 ± 4 kcal closer.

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
- **Database matching no longer costs accuracy.** With the new matcher,
  a model's foods matched to the database are within a few kilocalories
  of its own estimates, and from half (Claude Sonnet) to four fifths
  (Gemini 4 Carbon) of its items get a real database food, with its
  vitamins and minerals. It doesn't make
  calories more accurate: the matching is now right, but the weights
  still come from the model.
- **Portions are still the main source of error.** Every model is 19% or
  more off on weight for the median dish. Prompts about scale and typical
  weights didn't help, and nor did asking several times: a model misjudges
  the same plates each time (see [Portion prompts](#portion-prompts)).
  What the person adds, such as "about 200 g of rice", is the way to
  better weights.
- **Cost is small for every model.** At three photos a day, Gemini 3.1
  Flash Lite costs about 6 cents a month and Gemini 4 Carbon about
  84 cents.

## Recommendation

The following recommendations describe the November experiment with user-selected providers. The database matcher and the proposed provider choices are research options. For the actual submission flow see [Hosted AI and Plus](ARCHITECTURE.md#hosted-ai-and-plus).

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
- **Use a database food for an item when the matcher finds one,** for its
  vitamins and minerals, and the model's own estimate otherwise.
- **For a second opinion, ask Gemini 4 Carbon fresh, alongside Flash
  Lite** (the app's *Second opinion* setting does this), and replace Flash Lite's answer with Carbon's rather than
  averaging them (a median of the two was less accurate than Carbon
  alone). Asking only for meals Flash Lite puts over 250 kcal would keep
  about two thirds of the gain for half the cost.
- **Let the user adjust weights** before logging, and invite them to add
  amounts they know, such as "about 200 g of rice": no prompt change or
  repeated asking improved the models' own weights.

## Can a local model improve portions?

A December follow-up tested an editable estimate from OpenAI Terra, a local weight model and a measured-weight correction. We used 2,482 overhead training meals and compared the methods on 224 evaluation dishes. The local comparison kept the food names and nutrient density from the remote answer. It weighted estimated grams 75% locally and 25% remotely, rejecting suggestions outside half to twice the estimated starting weight.

| Same 224 meals | Mean absolute error in kcal | Errors above 200 kcal |
| --- | ---: | ---: |
| Direct editable estimate | 89.00 | 27 |
| Remote food names with local portions and a nutrient lookup | 103.50 | 36 |
| Editable estimate with the optional local weight comparison | 58.97 | 8 |
| Editable estimate rescaled to the known total weight | 50.55 | 8 |

The last row simulates a correct scale reading. It still has error because the ingredients and relative quantities can be wrong.

**Camera angle mattered.** On 187 meals with additional camera views, we held the remote overhead answer fixed and changed only the local model’s input. Mean absolute error was 92.98 kcal for the original answer and 59.93 kcal for the overhead adjustment. The two side views raised it to 115.47 and 110.41 kcal.

The comparison rule was developed after inspecting the results. It needs independent testing. The submitted store builds leave out the experimental model weights and offer [manual total weight entry](SUPPORTER.md#try-a-meal-photo). These figures are exploratory, with no accuracy guarantee for the app.

## Rerunning

The [evaluation tool](../crates/openmacro-ai/src/bin/food-photo-eval.rs) in this checkout covers the provider experiment. The December training and conversion pipeline is separate. Build the tool without using a key or making inference calls.

```bash
cargo check --locked -p openmacro-ai --features eval --bin food-photo-eval
```

The examples below run from the repository root. `fetch` downloads public data. `models` contacts a provider and `run` submits photos and can incur charges. Use a restricted test credential outside Git, confirm available model identifiers and set a small `--limit` before testing. Never substitute customer data. Prepare [`foods.db`](FOOD_DATA.md#building-foodsdb) before using `report` or `matching`.

```bash
cargo run --locked --release -p openmacro-ai --features eval --bin food-photo-eval -- fetch data/nutrition5k
cargo run --locked --release -p openmacro-ai --features eval --bin food-photo-eval -- models --keys ~/.openmacro-eval/keys.env --filter flash
cargo run --locked --release -p openmacro-ai --features eval --bin food-photo-eval -- run data/nutrition5k --keys ~/.openmacro-eval/keys.env --split tune --limit 1 --model openrouter:google/gemini-3.1-flash-lite
cargo run --locked --release -p openmacro-ai --features eval --bin food-photo-eval -- run data/nutrition5k --keys ~/.openmacro-eval/keys.env --split tune --limit 1 --model anthropic:claude-haiku-5-5@low+freeform
cargo run --locked --release -p openmacro-ai --features eval --bin food-photo-eval -- report data/nutrition5k --foods crates/openmacro-app/assets/foods.db --price anthropic:claude-haiku-5-5+freeform=0.10,0.50
cargo run --locked --release -p openmacro-ai --features eval --bin food-photo-eval -- matching data/nutrition5k --foods crates/openmacro-app/assets/foods.db --split tune --disagree openrouter:google/gemini-4-carbon
```

- A model is `provider:model`, then optionally `@effort` and `+freeform`.
- `--split tune|holdout` and `--limit n` pick the photos for both `run`
  and `report`.
- `--price spec=input,output` gives dollars per million tokens, for
  providers that don't report what a request cost (Anthropic).
- `matching` needs no API key. It writes the ingredients that add the
  most error to `matching.md`, and with `--disagree` lists a model's
  items where the database and the model disagree most.

Answers are saved in `data/nutrition5k/runs`, so a rerun only asks about
new photos, and the report can be redone (for example after improving the
matching) at no cost.
