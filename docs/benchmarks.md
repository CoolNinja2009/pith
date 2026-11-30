# Numbers

i5-9300H laptop, CPU only, 4 threads, `standard` model. Latency and accuracy come from `typing_bench` replaying 12 samples in 9 languages (English email, chat and Slack, German, Spanish, Hindi, Japanese, Chinese, lists, numbers and URLs, edits, a long document). Memory comes from `e2e`.

| | |
|---|---|
| Model work per keystroke while typing | median 83 ms, p90 169 ms, plus the 120 ms pause detection |
| First suggestion in a field you just opened | 40-150 ms: Pith reads the field and loads the model when you click into it, not on your first keystroke |
| Keystrokes saved if every right suggestion is accepted | 34% |
| Shown suggestions whose first word is wrong | 21% |
| RAM with the model loaded | ~600 MB |
| RAM idle | ~30 MB before the first suggestion, ~50 MB after the model unloads |
| Binary | one 7.4 MB exe, no webview, no installer, no runtime DLLs |

Per sample (`standard`, offline replay; "saved" assumes every right suggestion is accepted, "wrong" is the share of shown suggestions whose first word is not the next word typed):

| Sample | Saved | Wrong | p50 | p90 |
|---|---|---|---|---|
| English work email | 31% | 10% | 82 ms | 122 ms |
| English casual chat | 34% | 11% | 62 ms | 100 ms |
| English Slack | 26% | 21% | 73 ms | 125 ms |
| English bullet lists | 31% | 24% | 75 ms | 120 ms |
| English with numbers and URLs | 30% | 31% | 112 ms | 296 ms |
| English with corrections | 54% | 13% | 81 ms | 167 ms |
| English long document | 35% | 18% | 80 ms | 155 ms |
| German | 41% | 32% | 89 ms | 147 ms |
| Spanish | 43% | 19% | 80 ms | 143 ms |
| Hindi | 25% | 38% | 164 ms | 373 ms |
| Japanese | 17% | 20% | 106 ms | 208 ms |
| Chinese | 9% | 14% | 90 ms | 152 ms |

Wrong suggestions cannot reach zero: the model predicts, and a model that is never wrong never speaks. Pith stays quiet unless it is likely right, the way Gmail Smart Compose and other shipped autocomplete do. Suggestions → Fewer in Settings trades more silence for fewer wrong words; More does the opposite.

How Pith decides to speak:
- **The next word** (after a space, or right after a word you finished) is shown only when the model is confident in it (`min_first_word_logprob`). Most guesses there are wrong, so Pith stays quiet unless it is sure.
- **The rest of a word you are typing** is shown when the model is confident in it among the words that start with your letters (`min_word_end_logprob`). After one or two letters many words fit, so Pith waits for more.
- **Your letters are matched the way the model reads text.** The part of the word you typed is split into the model's usual pieces and the next piece must cover the rest of it, so the model never has to spell your word letter by letter (which made it guess odd endings like "that" -> "thats").
- **Stopping early.** A suggestion ends at the first later token the model is unsure of (`min_continue_logprob`), so it stops before it starts guessing.
- **Ignored suggestions.** Each suggestion you type past without taking makes the next one in that app need a little more confidence, up to three steps; taking one resets it. After 12 in a row Pith pauses in that app until you resume it from the tray.
- **When you ask.** The force-trigger key always shows the model's best guess, since you asked for one.
- **Too little text.** Nothing is suggested until there are 12 characters of text to go on (`min_context_chars`).
- **Scripts without spaces.** Chinese, Japanese, Thai, Lao, Khmer and Myanmar always need a confident first word.

## Per model

| `model` | File | Download | RAM loaded | Median / p90 per keystroke | Keystrokes saved | Wrong | Notes |
|---|---|---|---|---|---|---|---|
| `small` | SmolLM2-360M Q4_K_M | 271 MB | ~370 MB | 59 / 129 ms | 30% | 29% | English-focused, loads in about 0.2 s |
| `standard` | Qwen3-0.6B-Base Q4_K_M | 397 MB | ~590 MB | 83 / 169 ms | 34% | 21% | multilingual, the common choice |
| `large` | Qwen3-1.7B-Base Q4_K_M | 1107 MB | ~1270 MB | 221 / 472 ms | 39% | 24% | multilingual, saves the most typing, about 2.7 times slower; not more accurate than standard |

Measured with `typing_bench warm=true` on the same laptop (4 threads, 8 logical cores, 16 GB; 1,400 to 1,500 keystrokes over 12 samples). RAM is the peak private memory of the process while loaded. Latency depends on your CPU, so read the milliseconds as relative.

Pith recommends a model from the memory and logical cores it finds: `large` with at least 13.2 GB of RAM and 12 cores, `standard` with at least 5.6 GB and 4 cores, `small` otherwise. Until you choose one in Settings, Pith uses the recommendation.
