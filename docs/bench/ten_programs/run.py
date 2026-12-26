"""Builds the ten programs in Lychee and in Rust, checks that the answers are the same, and prints the times.

    python docs/bench/ten_programs/run.py                       all ten, 7 rounds
    python docs/bench/ten_programs/run.py --rounds 15 dates tree

Run it from the root of a checkout of Lychee that these folders were copied into. The compiler is
target/release/lychee, or what LYCHEE names; CARGO names another cargo. cargo fetches serde and serde_json the first
time; --offline builds with what it already has.

The two take turns, and each goes first in every other round. A time is the best that a program printed in a round; the
table has the median and the best of the rounds. Say how busy the machine was when you quote one.
"""
import argparse
import os
import pathlib
import statistics
import subprocess
import sys

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[2]
EXE = ".exe" if os.name == "nt" else ""


def build(offline):
    out = HERE / "target"
    out.mkdir(exist_ok=True)
    lychee = os.environ.get("LYCHEE", str(ROOT / "target" / "release" / ("lychee" + EXE)))
    ours = out / ("ten_programs_lychee" + EXE)
    subprocess.run([lychee, "build", str(HERE / "ten_programs.lych"), "-o", str(ours)], check=True, stdout=subprocess.DEVNULL)
    command = [os.environ.get("CARGO", "cargo"), "build", "--release", "--quiet", "--locked"]
    env = dict(os.environ, CARGO_TARGET_DIR=str(out))
    subprocess.run(command + (["--offline"] if offline else []), check=True, cwd=HERE, env=env)
    return {"Lychee": ours, "Rust": out / "release" / ("ten_programs" + EXE)}


def main():
    a = argparse.ArgumentParser()
    a.add_argument("--rounds", type=int, default=7)
    a.add_argument("--offline", action="store_true")
    a.add_argument("names", nargs="*")
    a = a.parse_args()
    programs = build(a.offline)
    times, answers = {}, {}
    for k in range(a.rounds):
        order = list(programs)
        if k % 2:
            order.reverse()
        for lang in order:
            got = subprocess.run([str(programs[lang])] + a.names, check=True, capture_output=True, text=True).stdout
            for line in got.splitlines():
                name, ms, answer = line.split()
                times.setdefault(name, {}).setdefault(lang, []).append(float(ms))
                answers.setdefault(name, set()).add(answer)
    if not times:
        sys.exit("no program of that name")
    print(f"{'ms':14} {'Lychee':>9} {'(best)':>9} {'Rust':>9} {'(best)':>9} {'ratio':>6}")
    for name, t in times.items():
        l, r = (statistics.median(t[x]) for x in ("Lychee", "Rust"))
        print(f"{name:14} {l:9.2f} {min(t['Lychee']):9.2f} {r:9.2f} {min(t['Rust']):9.2f} {l / r:6.2f}")
    different = [n for n, x in answers.items() if len(x) != 1]
    if different:
        sys.exit(f"different answers: {', '.join(different)}")


main()
