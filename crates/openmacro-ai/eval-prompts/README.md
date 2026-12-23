# Photo prompt experiments

These prompts belong to the [provider comparison](../../../docs/AI_PHOTO_EVAL.md#portion-prompts). They are inputs to [`food-photo-eval`](../src/bin/food-photo-eval.rs). The app’s [default prompt](../src/lib.rs) is separate.

| File | Experiment |
| --- | --- |
| [`scale.txt`](scale.txt) | Infer scale from the plate and cutlery, then estimate each food’s area and height. |
| [`anchors.txt`](anchors.txt) | Use typical serving weights as reference points. |
| [`scale-anchors.txt`](scale-anchors.txt) | Combine those two strategies. |
| [`review.txt`](review.txt) | Ask the model to check an earlier result. |

From the repository root, follow the [evaluation setup](../../../docs/AI_PHOTO_EVAL.md#rerunning). Add `--prompt crates/openmacro-ai/eval-prompts/scale.txt` to a `run` command. For the review prompt, supply `--review` with the earlier run’s filename stem. The tool replaces `{earlier}` with the saved answer for that photo.

Model calls can incur charges. Use public test images and keep credentials and saved answers outside Git. None of the weight prompts improved the default result in that study. The [follow-up on measured portions](../../../docs/AI_PHOTO_EVAL.md#can-a-local-model-improve-portions) tested a different approach.
