"""Planted bugs: change the port one line at a time and see whether the
differential tests notice (CLAUDE.md, "Verification").

Usage: python3 re/tools/mutate.py MUTANTS.py [--sweep] [--test TEST [FILTER]]
  MUTANTS.py defines MUTANTS = [(name, file, old, new), ...]: `old` must
  occur exactly once in `file` (relative to the repository); it is
  replaced by `new` for one run, then the file is put back (and touched,
  so cargo does not keep the mutant).
  Default test: diff_sammy_frames, its scenarios only (--sweep: also the
  levels standing); --test runs another test target, FILTER its tests.
Prints per mutant CAUGHT (with the first difference), missed, BUILD (the
mutant does not compile - neither caught nor missed) or PATTERN (`old` not
found once). The tests stop at their first difference (SAMMY_FIRST_FAIL).
"""
import os
import runpy
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))


def main():
    args = sys.argv[1:]
    if not args:
        sys.exit(__doc__)
    mutants = runpy.run_path(args[0])["MUTANTS"]
    test, filters = "diff_sammy_frames", ["sammy_scenarios"]
    if "--sweep" in args:
        filters = []
    if "--test" in args:
        k = args.index("--test")
        test, filters = args[k + 1], args[k + 2:k + 3]
    command = ["cargo", "test", "-q", "-p", "quagmire-original", "--test", test, *filters]
    env = dict(os.environ, SAMMY_FIRST_FAIL="1")
    caught = 0
    for name, file, old, new in mutants:
        path = os.path.join(ROOT, file)
        original = open(path).read()
        if original.count(old) != 1:
            print(f"{name}: PATTERN (found {original.count(old)} times)", flush=True)
            continue
        open(path, "w").write(original.replace(old, new))
        try:
            run = subprocess.run(command, cwd=ROOT, env=env, capture_output=True, text=True)
        finally:
            open(path, "w").write(original)
            os.utime(path)
        out = run.stdout + run.stderr
        if "could not compile" in out:
            print(f"{name}: BUILD", flush=True)
        elif run.returncode:
            caught += 1
            first = next((line for line in out.splitlines() if " frame " in line), "")
            print(f"{name}: CAUGHT {first[:90]}", flush=True)
        else:
            print(f"{name}: missed", flush=True)
    print(f"{caught} of {len(mutants)} caught")


if __name__ == "__main__":
    main()
