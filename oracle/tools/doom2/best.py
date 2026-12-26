#!/usr/bin/env python3
"""best.py IMPDIR LEVELKEY: path of the fastest accepted recording (without .json)"""
import glob,json,sys
f=min(glob.glob(f'{sys.argv[1]}/{sys.argv[2]}/[0-9]*.json'),key=lambda f:(json.load(open(f))['owed'],json.load(open(f))['next']))
print(f[:-5], json.load(open(f))['next'])
