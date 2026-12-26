# Ten everyday programs, in Lychee and in Rust

Small programs of the kind that people ask an AI model for: read a table, count words, sum up a log. Both sides are written plainly, as one would write them the first time, with the same data and in the same order. Neither is tuned.

| Name | What it does |
|---|---|
| `word_freq` | the frequency of words in a text of 200,000 words |
| `csv_json` | 50,000 lines of CSV joined with 5,000 customers in JSON |
| `log_hours` | a log of 50,000 lines summed by hour |
| `replace_files` | a text replaced in 100 files |
| `tree` | a tree of structs made, walked and changed |
| `dates` | 100,000 dates parsed and grouped by month |
| `matrix` | two matrices of 200 × 200 floats multiplied, as lists of lists |
| `dedupe` | 100,000 people without those whose name and year are there already |
| `tokens` | a small tokenizer over 20,000 lines |
| `report` | a report of 20,000 lines with aligned columns |

```
python docs/bench/ten_programs/run.py
```

builds both, checks that the answers are the same, and prints the times. There are none here yet: they are taken on a machine that does nothing else, and go to [MEASUREMENTS.md](https://github.com/martindevbr/lychee/blob/main/docs/MEASUREMENTS.md), losses included.

What to know when you read them:

- The Rust side uses `serde` and `serde_json` for JSON, as nearly every Rust program does, and nothing else besides the standard library. Its maps are the `HashMap` of the standard library, whose hash is chosen to be safe rather than fast; another one would be quicker.
- Lychee checks every whole number for overflow and stops. Rust in a release build does not. Both check every index.
- `replace_files` measures the system and its virus scanner more than the language.
- The programs were also used to find what the compiler of Lychee does slowly, so later versions of it have been improved with them in view.
