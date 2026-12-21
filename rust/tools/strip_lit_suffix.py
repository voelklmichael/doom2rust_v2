#!/usr/bin/env python3
"""Strip redundant integer literal suffixes (`35_i32` -> `35`; only i32 since that is the inference default) left by clippy unnecessary_cast; compiler checks inference."""
import re,glob
pat=re.compile(r'(?<![\w.])(\d+)_i32\b')
for f in glob.glob('**/*.rs',recursive=True):
    s=open(f).read();n=pat.sub(r'\1',s)
    if n!=s: open(f,'w').write(n)
