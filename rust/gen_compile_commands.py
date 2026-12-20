#!/usr/bin/env python3
"""Generate doomgeneric/doomgeneric/compile_commands.json for Makefile.headless (no bear needed)."""
import json, os, re, subprocess, sys
root = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "doomgeneric", "doomgeneric"))
out = subprocess.run(["make", "-f", "Makefile.headless", "-Bn", "V=1"], cwd=root, capture_output=True, text=True, check=True).stdout
cmds = []
for line in out.splitlines():
    m = re.search(r"-c (\S+\.c) -o", line)
    if m:
        cmds.append({"directory": root, "command": line.strip(), "file": m.group(1)})
json.dump(cmds, open(os.path.join(root, "compile_commands.json"), "w"), indent=1)
print(len(cmds), "entries")
