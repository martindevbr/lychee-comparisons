"""Runs the ten problems in Lychee and in Python and compares them.

For each problem: both programs must print the same text, and so must the one in typed/, which is
the Python program with types; `lychee test` must pass on the Lychee file, and the test_* functions
of the Python files must pass. Then it counts the tokens of the sources (o200k_base, as
docs/tokens/count.py does) and times the Lychee and the untyped Python program: median of 5 runs of
the whole process, pinned to one core as docs/bench/measure.py does, the two languages taking turns.

Usage: python run.py [--tokens] [path to lychee]     (default: target/release/lychee next to this repo)
--tokens checks and counts, and times nothing: for a machine that is busy.
"""
import importlib.util
import os
import pathlib
import statistics
import subprocess
import sys
import tempfile
import time

import tiktoken

RUNS = 5
here = pathlib.Path(__file__).resolve().parent
exe_suffix = ".exe" if os.name == "nt" else ""
args = [a for a in sys.argv[1:] if a != "--tokens"]
only_tokens = "--tokens" in sys.argv
lychee = args[0] if args else str(here / ".." / ".." / "target" / "release" / ("lychee" + exe_suffix))
enc = tiktoken.get_encoding("o200k_base")


def tokens(path):
    return len(enc.encode(path.read_text(encoding="utf-8")))


def timed(cmd):
    """Milliseconds for one run of the whole process, on one core."""
    start = time.perf_counter()
    p = subprocess.Popen(cmd, stdout=subprocess.DEVNULL)
    if os.name == "nt":
        import ctypes
        ctypes.windll.kernel32.SetProcessAffinityMask(int(p._handle), 4)
        ctypes.windll.kernel32.SetPriorityClass(int(p._handle), 0x80)
    else:
        os.sched_setaffinity(p.pid, {2})
    p.wait()
    return (time.perf_counter() - start) * 1000


def output(cmd):
    r = subprocess.run(cmd, capture_output=True, text=True)
    if r.returncode != 0:
        sys.exit(f"{' '.join(map(str, cmd))} failed:\n{r.stdout}{r.stderr}")
    return r.stdout


def python_tests(path):
    spec = importlib.util.spec_from_file_location(path.stem, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    names = [n for n in dir(module) if n.startswith("test_")]
    for n in names:
        getattr(module, n)()
    return len(names)


def main():
    rows = []
    with tempfile.TemporaryDirectory() as tmp:
        for lych in sorted(here.glob("[0-9][0-9]_*.lych")):
            py = lych.with_suffix(".py")
            typed = here / "typed" / py.name
            exe = os.path.join(tmp, lych.stem + exe_suffix)
            output([lychee, "build", str(lych), "-o", exe])
            # These first runs also warm the file cache before the timed ones.
            texts = [output([exe]), output([sys.executable, str(py)]), output([sys.executable, str(typed)])]
            if texts[0] != texts[1] or texts[0] != texts[2]:
                sys.exit(f"{lych.stem}: the programs print different text")
            tests = output([lychee, "test", str(lych)]).strip()
            if ", 0 failed" not in tests:
                sys.exit(f"{lych.stem}: {tests}")
            python_tests(py)
            python_tests(typed)
            t_lych, t_py = [], []
            for _ in range(0 if only_tokens else RUNS):
                t_lych.append(timed([exe]))
                t_py.append(timed([sys.executable, str(py)]))
            times = (0, 0) if only_tokens else (statistics.median(t_lych), statistics.median(t_py))
            rows.append((lych.stem, tokens(lych), tokens(py), tokens(typed), *times))
            print(f"{lych.stem}: same output, {tests}", file=sys.stderr)
    rows.append(("total", *(sum(r[i] for r in rows) for i in range(1, 6))))
    print("| Problem | Lychee tokens | Python tokens | Python with types | Lychee ms | Python ms |")
    print("|---|---:|---:|---:|---:|---:|")
    for name, tl, tp, tt, ml, mp in rows:
        ms = "| |" if only_tokens else f"{ml:.0f} | {mp:.0f} |"
        print(f"| {name} | {tl} | {tp} | {tt} | {ms}")


if __name__ == "__main__":
    main()
