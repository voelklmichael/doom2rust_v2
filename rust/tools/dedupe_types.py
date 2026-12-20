#!/usr/bin/env python3
"""Deduplicate c2rust-copied type items into rust/doom/src/types.rs.

Deterministic and re-runnable (on already-deduplicated sources it is a no-op).
Moves top-level `pub type|struct|union|enum|const` items (with their attributes)
and extern-block opaque types (`pub type X;`) into types.rs when every copy of
a name is identical after whitespace normalisation. Names whose copies differ
(conflicts, e.g. C2RustUnnamed*) stay local, as does anything that references
such a name. Files that use a moved name get `use crate::types::*;`.
Usage: python3 rust/tools/dedupe_types.py   (from anywhere)
"""
import re, sys, pathlib, hashlib

SRC = pathlib.Path(__file__).resolve().parent.parent / "doom" / "src"
ITEM = re.compile(r'pub (type|struct|union|enum|const) ([A-Za-z_]\w*)')
EXT = re.compile(r'^    pub type ([A-Za-z_]\w*);$')
IDENT = re.compile(r'[A-Za-z_]\w*')
USE = "use crate::types::*;\n"

def parse(lines):
    """Return (items, extern_types). item = (start, end, kind, name, text_lines)."""
    items, ext, i, n, attrs = [], [], 0, len(lines), []
    while i < n:
        l = lines[i]
        if l.startswith('#['):
            attrs.append(i); i += 1; continue
        m = ITEM.match(l)
        if m:
            depth, j = 0, i
            while True:
                s = lines[j]
                depth += sum(s.count(c) for c in '([{') - sum(s.count(c) for c in ')]}')
                if depth == 0 and (s.rstrip().endswith(';') or s == '}'):
                    break
                j += 1
            start = attrs[0] if attrs else i
            items.append((start, j, m.group(1), m.group(2), lines[start:j + 1]))
            attrs, i = [], j + 1
            continue
        e = EXT.match(l)
        if e: ext.append((i, e.group(1)))
        attrs = []
        i += 1
    return items, ext

def norm(text):
    return ' '.join(''.join(text).split())

ANON = re.compile(r'^C2RustUnnamed(_\d+)?$')
ANON_TOK = re.compile(r'\bC2RustUnnamed(?:_\d+)?\b')
CONST_TY = re.compile(r'^pub const \w+: (C2RustUnnamed(?:_\d+)?) ')

def enum_shape(items, it):
    """(group, shape) for a type alias plus the consts typed by it, else None."""
    name = it[3]
    group = []
    for c in items:
        mm = c[2] == 'const' and CONST_TY2.match(c[4][0])
        if mm and mm.group(1) == name: group.append(c)
    if not group: return None
    pat = re.compile(r'\b' + re.escape(name) + r'\b')
    shape = '\n'.join([pat.sub('@', norm(it[4]))] + sorted(pat.sub('@', norm(c[4])) for c in group))
    return group, shape

CONST_TY2 = re.compile(r'^pub const \w+: (\w+) ')

def canonicalize(files, data):
    """Rename per-file numbered C2RustUnnamed[_N] to content-derived names.

    Name = C2RustUnnamed_<first enum constant> (or an 8-hex content hash for
    structs/unions); on a clash between differing contents a hash is appended.
    """
    parsed = {f: parse(data[f]) for f in files}
    named = {}      # enum shape -> name of a named typedef'd enum with identical constants
    for f in files:
        items = parsed[f][0]
        for it in items:
            if it[2] == 'type' and not ANON.match(it[3]):
                g = enum_shape(items, it)
                if g and g[1] not in named: named[g[1]] = it[3]
    registry = {}   # name -> key
    keymap = {}     # key -> name
    renames = {f: {} for f in files}
    while True:
        progress, pending = False, False
        for f in files:
            items = parsed[f][0]
            defs = {i[3]: i for i in items if i[2] != 'const' and ANON.match(i[3])}
            for nme, it in defs.items():
                if nme in renames[f]: continue
                group = []
                for c in items:
                    mm = c[2] == 'const' and CONST_TY.match(c[4][0])
                    if mm and mm.group(1) == nme: group.append(c)
                texts = [norm(it[4])] + sorted(norm(c[4]) for c in group)
                refs = set()
                for t in texts: refs |= set(ANON_TOK.findall(t))
                refs.discard(nme)
                if any(r not in renames[f] for r in refs):
                    pending = True; continue
                def sub(t):
                    return ANON_TOK.sub(lambda m: renames[f].get(m.group(0), '@') if m.group(0) != nme else '@', t)
                key = '\n'.join(sub(t) for t in texts)
                shape = enum_shape(items, it)
                if shape and shape[1] in named:
                    # identical constants as a named enum typedef: alias to it
                    renames[f][nme] = named[shape[1]]; progress = True
                    continue
                if key not in keymap:
                    if group:
                        base = 'C2RustUnnamed_' + norm(group[0][4]).split()[2].rstrip(':')
                    else:
                        base = 'C2RustUnnamed_' + hashlib.sha1(key.encode()).hexdigest()[:8]
                    cand = base
                    if cand in registry:
                        cand = base + '_' + hashlib.sha1(key.encode()).hexdigest()[:8]
                    registry[cand] = key; keymap[key] = cand
                renames[f][nme] = keymap[key]; progress = True
        if not pending: break
        if not progress:
            print("warning: unresolved anonymous types", file=sys.stderr); break
    for f in files:
        if renames[f]:
            m = renames[f]
            data[f] = ANON_TOK.sub(lambda x: m.get(x.group(0), x.group(0)), '\n'.join(data[f])).split('\n')
    return sum(len(r) for r in renames.values())

def main():
    files = sorted(SRC.glob('*.rs'))
    tpath = SRC / 'types.rs'
    files = ([tpath] if tpath.exists() else []) + [f for f in files if f.name != 'types.rs']
    data = {f: f.read_text().split('\n') for f in files}
    nren = canonicalize(files, data)
    print(f"renamed {nren} per-file anonymous C2RustUnnamed items")
    parsed = {f: parse(data[f]) for f in files}
    # existing types.rs content participates as one more copy (idempotence)
    groups, order = {}, []
    for f in files:
        for it in parsed[f][0]:
            key = it[3]
            if key not in groups: groups[key] = []; order.append(key)
            groups[key].append((f, it))
    conflicts = {k for k, v in groups.items() if len({norm(i[4]) for _, i in v}) > 1}
    ext_names = []
    for f in files:
        for _, nme in parsed[f][1]:
            if nme not in ext_names: ext_names.append(nme)
    movable = set(order) - conflicts
    # an opaque extern type that is a full struct elsewhere: use the struct
    ext_names = [x for x in ext_names if x not in set(order)]
    # closure: drop items referencing a conflicting name
    changed = True
    while changed:
        changed = False
        for k in sorted(movable):
            body = norm(groups[k][0][1][4])
            refs = set(IDENT.findall(body)) - {k}
            if refs & (conflicts | (set(groups) - movable)):
                movable.discard(k); changed = True
    blocked = set(groups) - movable
    for k in sorted(blocked):
        why = "conflict (differing copies)" if k in conflicts else "depends on a conflicting item"
        print(f"kept local: {k}: {why}; in {len(groups[k])} file(s)")
    before = sum(len(parsed[f][0]) for f in files)
    out = []
    for k in order:
        if k in movable:
            out.append('\n'.join(groups[k][0][1][4]))
    moved_names = set(k for k in order if k in movable) | set(ext_names)
    const_names = {k for k in movable if groups[k][0][1][2] == 'const'}
    ext_block = ''
    if ext_names:
        ext_block = 'extern "C" {\n' + ''.join(f'    pub type {x};\n' for x in ext_names) + '}\n'
    tpath.write_text(ext_block + '\n'.join(out) + '\n')
    total_before = sum(len(v) for v in data.values())
    for f in files:
        if f == tpath: continue
        lines = data[f]
        kill = set()
        for it in parsed[f][0]:
            if it[3] in movable: kill.update(range(it[0], it[1] + 1))
        for idx, _ in parsed[f][1]: kill.add(idx)
        new = [l for i, l in enumerate(lines) if i not in kill]
        if kill:
            text = '\n'.join(new)
            used = set(IDENT.findall(text)) & moved_names
            if used:
                # lowercase consts must not be glob-imported into files that
                # bind a local of the same name (E0530): import explicitly then
                bound = {n for n in used if n in const_names and
                         re.search(r'\b(let|mut)\s+(mut\s+)?' + re.escape(n) + r'\b', text)}
                if bound:
                    names = sorted(used - bound)
                    stmt = "use crate::types::{\n" + ''.join(f"    {n},\n" for n in names) + "};"
                    new_use = stmt.split('\n')
                else:
                    new_use = [USE.strip()]
                pos = 0
                while pos < len(new) and new[pos].startswith('use '): pos += 1
                new[pos:pos] = new_use
            f.write_text('\n'.join(new))
    after = sum(len(f.read_text().split('\n')) for f in set(files + [tpath]))
    print(f"pub items before: {before}; unique names: {len(groups)}; moved: {len(movable)}; "
          f"kept-local names: {len(blocked)}; extern types: {len(ext_names)}")
    print(f"lines before: {total_before}; after (incl. types.rs): {after}")

main()
