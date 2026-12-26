# Lychee comparisons

[Lychee](https://github.com/martindevbr/lychee) is measured here against other languages. This is the only place of the project with code in C, Rust, Go, Java, JavaScript and Python: the Lychee repository itself holds Lychee alone.

| Folder | What is compared |
|---|---|
| [docs/bench](docs/bench) | speed: numbers, text, memory, threads, HTTP, HTTPS, databases, matrices |
| [docs/bench/ten_programs](docs/bench/ten_programs) | ten everyday programs, written plainly in Lychee and in Rust |
| [docs/tokens](docs/tokens) | how many tokens the same program takes in each language |
| [docs/problems](docs/problems) | ten math and logic problems in Lychee and Python |
| [docs/trials](docs/trials) | whole programs written by AI models in Lychee and in Python |
| [docs/charts](docs/charts) | the program that draws the charts from the measured numbers |

The results, **losses included**, are published in [MEASUREMENTS.md](https://github.com/martindevbr/lychee/blob/main/docs/MEASUREMENTS.md).

## Run them

The folders stand as in a checkout of Lychee, so that every program finds the compiler and `SPEC.md`:

```
git clone https://github.com/martindevbr/lychee
git clone https://github.com/martindevbr/lychee-comparisons
cp -r lychee-comparisons/docs lychee/
```

Put the compiler at `lychee/target/release/lychee` (`lychee.exe` on Windows; from a [release](https://github.com/martindevbr/lychee/releases) or built), then for example:

```
cd lychee
python docs/bench/compare.py
python docs/tokens/count.py
```

You also need the compilers you want to compare with. The programs in docs/trials run AI models and **cost money**; nothing starts them by itself.

A faster or fairer version of a program in any of the languages is welcome: open a pull request with the numbers before and after, and the machine they were taken on.

MIT license.
