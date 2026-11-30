# Prompts tried in the photo eval

Each file is a whole photo prompt, tried in place of `PROMPT` in
`src/lib.rs` with `food-photo-eval run ... --prompt <file>`. They differ
from it only in how to estimate weights:

- `scale.txt`: work out the scale from the plate and cutlery's usual
  sizes, then judge each food's area and height.
- `anchors.txt`: typical weights as served of common foods.
- `scale-anchors.txt`: both.
- `review.txt`: check another model's answer, which `run --review <run>`
  puts in place of `{earlier}`.

None of the weight prompts did better than the app's prompt; the results
are in
[docs/AI_PHOTO_EVAL.md](../../../docs/AI_PHOTO_EVAL.md#portion-prompts).
