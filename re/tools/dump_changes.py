"""Filter a frame dump (stdin) to the lines where the robot's state
changes, plus the line before each change. Usage: ... | python3 dump_changes.py"""
import sys

prev, prev_line = None, None
for line in sys.stdin:
    f = line.split()
    st = f[4].split(".")[0] if len(f) > 4 else None
    if st != prev:
        if prev_line:
            print("   ", prev_line.rstrip())
        print(line.rstrip())
        prev_line = None
    else:
        prev_line = line
    prev = st
if prev_line:
    print("   ", prev_line.rstrip())
