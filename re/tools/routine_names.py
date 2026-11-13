"""Names for Quagmire's routines, for ouro-tools/re/routine_map.py
--names: every `segN:0xOFF` in the doc comment right above a function of
the port's sources gives "N:0xOFF<TAB>crate/file.rs fn"; addresses no
function names get the start of the first NOTES.md line that mentions them.

Usage: python3 -I re/tools/routine_names.py > re/work/routine_names.tsv
(run in the repository's root)
"""
import glob
import re

ADDR = re.compile(r"seg(\d+):0x([0-9a-f]+)")
names = {}
for path in sorted(glob.glob("crates/*/src/**/*.rs", recursive=True)):
    lines = open(path).read().split("\n")
    for i, line in enumerate(lines):
        m = re.search(r"\bfn ([a-z_0-9]+)", line)
        if not m or line.strip().startswith("//"):
            continue
        j = i - 1
        doc = []
        while j >= 0 and (lines[j].strip().startswith(("///", "#[")) or lines[j].strip() == ""):
            if lines[j].strip().startswith("///"):
                doc.insert(0, lines[j])
            if lines[j].strip() == "" and doc:
                break
            j -= 1
        short = path.split("crates/")[1].replace("/src/", "/")
        for seg, off in ADDR.findall(" ".join(doc)):
            key = f"{seg}:{int(off, 16):#x}"
            names.setdefault(key, f"{short} {m.group(1)}")
for line in open("NOTES.md"):
    for seg, off in ADDR.findall(line):
        key = f"{seg}:{int(off, 16):#x}"
        if key not in names:
            text = re.sub(r"[|*`]", "", line).strip()
            names[key] = "NOTES: " + text[:70]
for k in sorted(names, key=lambda k: (int(k.split(":")[0]), int(k.split(":")[1], 16))):
    print(f"{k}\t{names[k]}")
