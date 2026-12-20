#!/usr/bin/env python3
"""Replace cross-module `extern "C"` declarations with real `use` imports.

Deterministic and re-runnable (on already-converted sources it is a no-op).
Collects every top-level `#[no_mangle] pub [unsafe extern "C"] fn` and
`pub static mut` definition in rust/doom/src/*.rs. For each item declared in an
`extern "C" { .. }` block of another module whose name is defined in exactly one
module, with an identical signature / type (whitespace and parameter names
normalised), the declaration is removed and `use crate::src::<mod>::{..};` is
added. Extern blocks left empty are removed. Everything else (libc, names not
defined in the crate, defined more than once, signature mismatches) is left
alone and listed in the report. Defining items lacking `pub` are made `pub`.
Names in SKIP (file, name) are left as extern: local name clashes found by the
compiler (E0255/E0530) that need no import.
Usage: python3 rust/tools/dedupe_externs.py   (from anywhere)
"""
import re, sys, pathlib, collections

SRC = pathlib.Path(__file__).resolve().parent.parent / "doom" / "src"
SKIP = set()  # (module, name) pairs; filled by SKIP_FILE below
SKIP_FILE = pathlib.Path(__file__).with_name("dedupe_externs_skip.txt")
if SKIP_FILE.exists():
    for l in SKIP_FILE.read_text().split('\n'):
        l = l.split('#')[0].split()
        if len(l) == 2: SKIP.add(tuple(l))

DEF_FN = re.compile(r'^(pub )?unsafe extern "C" fn ([A-Za-z_]\w*)\(')
DEF_ST = re.compile(r'^(pub )?static mut ([A-Za-z_]\w*): (.*?)(?: = .*)?;?$')
EXT_FN = re.compile(r'^    (?:pub )?fn ([A-Za-z_]\w*)\(')
EXT_ST = re.compile(r'^    (?:pub )?static (?:mut )?([A-Za-z_]\w*): ')

ALIASES = {}
_types = SRC.parent / 'src' / 'types.rs'
if _types.exists():
    for _m in re.finditer(r'^pub type (\w+) = ([\w:]+);$', _types.read_text(), re.M):
        ALIASES[_m.group(1)] = _m.group(2)

def norm(s):
    s = ' '.join(s.split())
    # resolve plain type aliases from types.rs (fixed_t = c_int, ...)
    return re.sub(r'\b[A-Za-z_]\w*\b(?!::)(?<!::)', lambda m: ALIASES.get(m.group(0), m.group(0)), s) if ALIASES else s

def split_top(s):
    out, depth, cur = [], 0, ''
    for c in s:
        if c in '([<{': depth += 1
        elif c in ')]>}' and not (c == '>' and cur.endswith('-')): depth -= 1
        if c == ',' and depth == 0: out.append(cur); cur = ''
        else: cur += c
    if cur.strip(): out.append(cur)
    return out

def fn_sig(text):
    """Normalised (param types, return type) from `fn name(params) -> ret`."""
    text = norm(text)
    i = text.index('(')
    depth, j = 0, i
    while True:
        if text[j] == '(': depth += 1
        elif text[j] == ')':
            depth -= 1
            if depth == 0: break
        j += 1
    params = []
    for p in split_top(text[i + 1:j]):
        p = p.strip()
        if p == '...': params.append(p); continue
        # arrow `->` contains '>' ; the name/type colon is the first ':' not '::'
        m = re.match(r'(?:mut )?(?:[A-Za-z_]\w*): (.*)$', p)
        params.append(norm(m.group(1)) if m else p)
    rest = text[j + 1:].strip().rstrip('{};').strip()
    ret = rest[2:].strip() if rest.startswith('->') else ''
    if ret in ('()', ''): ret = ''
    return (tuple(params), ret)

def collect_stmt(lines, i, ends):
    """Join lines from i until a line ending with one of `ends`; return (text, last)."""
    j = i
    while not lines[j].rstrip().endswith(ends): j += 1
    return ' '.join(lines[i:j + 1]), j

def parse_defs(lines):
    defs = {}
    for i, l in enumerate(lines):
        m = DEF_FN.match(l)
        if m and i > 0 and lines[i - 1].startswith('#[no_mangle]'):
            text, _ = collect_stmt(lines, i, ('{', ';', '}'))
            defs[m.group(2)] = ('fn', fn_sig(text), i, bool(m.group(1)))
            continue
        m = DEF_ST.match(l)
        if m and i > 0 and lines[i - 1].startswith('#[no_mangle]'):
            text, _ = collect_stmt(lines, i, (';',))
            mm = re.match(r'^(?:pub )?static mut [A-Za-z_]\w*: (.*?)(?: = .*)?;$', norm(text))
            # type: up to ' = ' at depth 0
            t = norm(text)
            t = t[t.index(':') + 1:].strip()
            d, k = 0, 0
            while k < len(t):
                if t[k] in '([<{': d += 1
                elif t[k] in ')]>}' and not (t[k] == '>' and t[k - 1] == '-'): d -= 1
                elif d == 0 and t.startswith(' = ', k) or d == 0 and t[k] == ';': break
                k += 1
            defs[m.group(2)] = ('static', norm(t[:k]), i, bool(m.group(1)))
    return defs

def parse_blocks(lines):
    """Yield (start, end, items) per top-level `extern "C" {` block.
    item = (start, end, kind, name, sig)."""
    blocks, i = [], 0
    while i < len(lines):
        if lines[i] == 'extern "C" {':
            j = i + 1
            while lines[j] != '}': j += 1
            items, k = [], i + 1
            while k < j:
                l = lines[k]
                m = EXT_FN.match(l) or EXT_ST.match(l)
                if m:
                    e = k
                    while not lines[e].rstrip().endswith(';'): e += 1
                    text = ' '.join(lines[k:e + 1])
                    if EXT_FN.match(l):
                        items.append((k, e, 'fn', m.group(1), fn_sig(text)))
                    else:
                        t = norm(text); t = t[t.index(':') + 1:].strip().rstrip(';').strip()
                        items.append((k, e, 'static', m.group(1), norm(t)))
                    k = e + 1
                else:
                    k += 1
            blocks.append((i, j, items))
            i = j
        i += 1
    return blocks

def main():
    files = sorted(SRC.glob('*.rs'))
    texts = {f.stem: f.read_text().split('\n') for f in files}
    defs = collections.defaultdict(dict)  # name -> {module: def}
    for mod, lines in texts.items():
        for n, d in parse_defs(lines).items(): defs[n][mod] = d
    before_int = before_lib = after_int = after_lib = 0
    left, mism, converted = [], [], 0
    for mod, lines in texts.items():
        blocks = parse_blocks(lines)
        remove, imports, pubfix = set(), collections.defaultdict(list), []
        for (bs, be, items) in blocks:
            for (s, e, kind, name, sig) in items:
                other = {m: d for m, d in defs.get(name, {}).items() if m != mod}
                if not other:
                    before_lib += 1; continue
                before_int += 1
                if len(defs[name]) != 1:
                    left.append((mod, name, 'defined in %d modules: %s' % (len(defs[name]), ','.join(sorted(defs[name]))))); continue
                (dm, d), = other.items()
                if d[0] != kind or d[1] != sig:
                    mism.append((mod, name, dm, sig, d[1])); continue
                if (mod, name) in SKIP:
                    left.append((mod, name, 'name clash (SKIP)')); continue
                remove.update(range(s, e + 1))
                imports[dm].append(name)
                if not d[3]: pubfix.append((dm, d[2]))
        # statistics for what remains
        for (bs, be, items) in blocks:
            for (s, e, kind, name, sig) in items:
                if s in remove: continue
                if any(m != mod for m in defs.get(name, {})): after_int += 1
                else: after_lib += 1
        converted += sum(len(v) for v in imports.values())
        for dm, i in pubfix:
            tl = texts[dm]
            if not tl[i].startswith('pub '): tl[i] = 'pub ' + tl[i]
        if not remove: continue
        # drop empty extern blocks
        for (bs, be, items) in blocks:
            body = [k for k in range(bs + 1, be) if k not in remove and lines[k].strip()]
            if not body: remove.update(range(bs, be + 1))
        use = ''.join('use crate::src::%s::{%s};\n' % (m, ', '.join(sorted(set(ns)))) for m, ns in sorted(imports.items()))
        new = []
        for k, l in enumerate(lines):
            if k not in remove: new.append(l)
        # insert after the leading `use crate::types::*;` (or at top)
        pos = 0
        for k, l in enumerate(new):
            if l.startswith('use crate::types::*;'): pos = k + 1; break
        new[pos:pos] = use.rstrip('\n').split('\n')
        texts[mod] = new
    for f in files:
        out = '\n'.join(texts[f.stem])
        if out != f.read_text(): f.write_text(out)
    print('converted extern decls to imports: %d' % converted)
    print('extern items before: crate-internal %d, libc/undefined %d' % (before_int, before_lib))
    print('extern items after:  crate-internal %d, libc/undefined %d' % (after_int, after_lib))
    for mod, n, why in left: print('left alone: %s::%s (%s)' % (mod, n, why))
    for mod, n, dm, a, b in mism:
        print('left alone: %s::%s signature differs from %s::%s: %s vs %s' % (mod, n, dm, n, a, b))

if __name__ == '__main__': main()
