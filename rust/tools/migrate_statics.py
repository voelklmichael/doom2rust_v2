#!/usr/bin/env python3
"""Move one module's top-level `static mut` globals into GameState.

Usage: python3 rust/tools/migrate_statics.py <module> [--dry]   (from anywhere)

For module `m` (rust/doom/src/m.rs) every column-0 `[pub] static mut NAME: T = init;`
(attributes `#[no_mangle]` are dropped; function-local statics and `extern`
declarations are ignored) becomes a field of `pub struct <MCamel>State` appended
to m.rs, with a `const fn new()` using the original initialisers. game.rs gets a
field `m: <MCamel>State` in `GameState`, and every reference to NAME in m.rs and
in every file importing it becomes `GAME.m.NAME` (the dead `use` item is removed,
`use crate::src::game::GAME;` added). Re-running on a migrated module is a no-op.

A static is refused (left as a plain static, reported) when, in a file where it
is in scope: a binding/param/field/struct-literal key of the same name exists
(`let NAME`, `NAME:`, `|NAME|`, `for NAME`, ...), it is interpolated in a format
string (`{NAME}`), it is imported `as` an alias, an `extern` or function-local
declaration of the same name exists, it is referenced from the initialiser of
another static (not const-evaluable), or its own initialiser mentions a static.
Extra refusals can be listed in rust/tools/migrate_statics_skip.txt ("module NAME").
"""
import re, sys, pathlib

TOOLS = pathlib.Path(__file__).resolve().parent
SRC = TOOLS.parent / "doom" / "src"
LIB = TOOLS.parent / "doom" / "lib.rs"
GAME = SRC / "game.rs"
SKIPF = TOOLS / "migrate_statics_skip.txt"

TOK = re.compile(r'''
   (?P<lc>//[^\n]*) | (?P<bc>/\*.*?\*/) |
   (?P<str>b?"(?:\\.|[^"\\])*") |
   (?P<chr>b?'(?:\\.|[^'\\])') | (?P<life>'[A-Za-z_]\w*) |
   (?P<id>[A-Za-z_]\w*) | (?P<num>\d[\w.]*) |
   (?P<op>::|->|=>|==|!=|<=|>=|&&|\|\||<<|>>|\S)
''', re.S | re.X)

def lex(text):
    for m in TOK.finditer(text):
        k = m.lastgroup
        if k in ('lc', 'bc'): continue
        yield (k, m.group(), m.start(), m.end())

def camel(m):
    return ''.join(p.capitalize() for p in m.split('_'))

def read_skip():
    s = set()
    if SKIPF.exists():
        for l in SKIPF.read_text().split('\n'):
            l = l.split('#')[0].split()
            if len(l) == 2: s.add(tuple(l))
    return s

USE_RE = re.compile(r'^use crate::src::(\w+)::(\{[^}]*\}|\w+(?: as \w+)?|\*);\n', re.M)

def find_static_defs(text):
    """Column-0 static mut definitions: (name, vis, type, init, start, end, attrs)."""
    defs = []
    for m in re.finditer(r'^((?:#\[[^\n]*\]\n)*)(pub(?:\([a-z]+\))? )?static mut (\w+): ', text, re.M):
        attrs = m.group(1)
        # find the terminating ';' at bracket depth 0 starting after the name
        i = m.end(); depth = 0
        toks = None
        sub = text[i:]
        eq = None; end = None
        for t in lex(sub):
            k, s, a, b = t
            if k in ('op',):
                if s in '([{': depth += 1
                elif s in ')]}': depth -= 1
                elif s == '=' and depth == 0 and eq is None: eq = a
                elif s == ';' and depth == 0: end = b; break
        if eq is None or end is None: continue
        ty = sub[:eq].strip()
        init = sub[eq + 1:end - 1].strip()
        endpos = i + end
        if text[endpos:endpos + 1] == '\n': endpos += 1
        # swallow one following blank line? keep file tight: no
        defs.append(dict(name=m.group(3), vis=m.group(2) or '', ty=ty, init=init,
                         start=m.start(), end=endpos, attrs=attrs.strip()))
    return defs

def extern_decls(text):
    """name -> (start, end) of single-line static declarations inside `extern "C" { }` blocks."""
    res = {}
    for blk in re.finditer(r'^( *)extern "C" \{\n.*?^\1\}\n', text, re.M | re.S):
        for m in re.finditer(r'^%s    (?:pub )?static (?:mut )?(\w+): [^\n]*;\n' % blk.group(1), blk.group(), re.M):
            res[m.group(1)] = (blk.start() + m.start(), blk.start() + m.end())
    return res

def static_init_spans(text):
    """Spans (start,end) of every top-level static initialiser (all statics)."""
    spans = []
    for m in re.finditer(r'^(?:pub(?:\([a-z]+\))? )?static (?:mut )?\w+: ', text, re.M):
        depth = 0; eq = None
        for k, s, a, b in lex(text[m.end():]):
            if k == 'op':
                if s in '([{': depth += 1
                elif s in ')]}': depth -= 1
                elif s == '=' and depth == 0 and eq is None: eq = a
                elif s == ';' and depth == 0:
                    if eq is not None: spans.append((m.end() + eq, m.end() + b))
                    break
    return spans

def main():
    args = [a for a in sys.argv[1:] if not a.startswith('--')]
    dry = '--dry' in sys.argv
    if len(args) != 1: sys.exit(__doc__)
    mod = args[0]
    mpath = SRC / (mod + '.rs')
    files = {p: p.read_text() for p in sorted(SRC.glob('*.rs'))}
    if mpath not in files: sys.exit('no such module ' + mod)
    skip = read_skip()
    mtext = files[mpath]
    defs = find_static_defs(mtext)
    names = [d['name'] for d in defs]
    all_static = set()
    for t in files.values():
        all_static |= {d['name'] for d in find_static_defs(t)}
    refused = {}
    def refuse(n, why): refused.setdefault(n, why)

    for d in defs:
        if (mod, d['name']) in skip: refuse(d['name'], 'listed in skip file')
        if d['attrs'] and d['attrs'] != '#[no_mangle]': refuse(d['name'], 'attribute ' + d['attrs'])
        it = list(lex(d['init']))
        if any(k == 'num' and ('.' in s_ or s_.endswith(('f32', 'f64'))) and not s_.startswith('0x') for k, s_, a, b in it) \
           and any(k == 'op' and s_ in ('*', '/', '+', '-') for k, s_, a, b in it):
            refuse(d['name'], 'floating-point arithmetic in initialiser (not const-evaluable)')
        for j, (k, s, a, b) in enumerate(it):
            if k != 'id' or s not in all_static: continue
            if j and it[j - 1][1] in ('.', '::'): continue
            if j + 1 < len(it) and it[j + 1][1] == ':': continue   # struct literal key
            refuse(d['name'], 'initialiser references static ' + s)

    # which files see which names
    scope = {}   # path -> set(names)
    uses = {}    # path -> list of (m.start, m.end, items)
    for p, t in files.items():
        sc = set()
        ul = []
        for m in USE_RE.finditer(t):
            if m.group(1) != mod: continue
            body = m.group(2)
            if body == '*': sc |= set(names); ul.append((m.start(), m.end(), None)); continue
            items = [x.strip() for x in body.strip('{}').split(',') if x.strip()]
            ul.append((m.start(), m.end(), items))
            for it in items:
                if ' as ' in it:
                    if it.split(' as ')[0].strip() in names: refuse(it.split(' as ')[0].strip(), 'imported with alias in ' + p.name)
                elif it in names: sc.add(it)
        if p == mpath: sc |= set(names)
        for n, (a, b) in extern_decls(t).items():
            if n in names and p != mpath: sc.add(n)
        # fully qualified paths
        for n in names:
            if re.search(r'crate::src::%s::%s\b' % (mod, n), t): sc.add(n)
        if sc: scope[p] = sc; uses[p] = ul

    edits = {p: [] for p in files}
    extdel = []
    needs_game = set()
    for p, sc in scope.items():
        t = files[p]
        toks = list(lex(t))
        use_spans = [(m.start(), m.end()) for m in USE_RE.finditer(t)] + \
                    [(m.start(), m.end()) for m in re.finditer(r'^use [^;]*;\n', t, re.M)]
        def in_use(pos): return any(a <= pos < b for a, b in use_spans)
        inits = static_init_spans(t)
        defspans = [(d['start'], d['end']) for d in defs] if p == mpath else []
        if p != mpath: defspans += list(extern_decls(t).values())
        # indented declarations / format-string interpolation
        for n in sc:
            ed = extern_decls(t).get(n)
            for m_ in re.finditer(r'^\s+(?:pub )?static (?:mut )?%s:' % n, t, re.M):
                if not (ed and p != mpath and ed[0] <= m_.start() < ed[1]):
                    refuse(n, 'local/unparsed extern declaration in ' + p.name)
            if ed and p != mpath: extdel.append((p, n, ed))
            for k, s, a, b in toks:
                if k == 'str' and re.search(r'\{%s[}:]' % n, s): refuse(n, 'format interpolation in ' + p.name)
        inner = []   # innermost open bracket (text) before each token
        stack = []
        for k, s, a, b in toks:
            inner.append(stack[-1] if stack else '')
            if k == 'op' and s in '([{': stack.append(s)
            elif k == 'op' and s in ')]}' and stack: stack.pop()
        for i, (k, s, a, b) in enumerate(toks):
            if k != 'id' or s not in sc: continue
            prev = toks[i - 1] if i else None
            if in_use(a): continue
            if any(x <= a < y for x, y in defspans) and prev and prev[1] == 'mut' and toks[i - 2][1] == 'static': continue
            nxt = toks[i + 1] if i + 1 < len(toks) else None
            if prev and prev[1] == '.' : continue
            if prev and prev[1] == '::':
                # qualified path crate::src::mod::NAME ?
                if i >= 6 and [x[1] for x in toks[i - 6:i]] == ['crate', '::', 'src', '::', mod, '::']:
                    edits[p].append((toks[i - 6][2], b, 'GAME.%s.%s' % (mod, s))); needs_game.add(p)
                    if any(x <= a < y for x, y in inits): refuse(s, 'used in static initialiser in ' + p.name)
                continue
            if nxt and nxt[1] == ':' and inner[i] == '{' and prev and prev[1] in ('{', ',', 'pub'): continue   # struct field key
            if nxt and nxt[1] == ':' : refuse(s, 'binding/field `%s:` in %s' % (s, p.name)); continue
            if nxt and nxt[1] == '@': refuse(s, 'pattern binding in ' + p.name); continue
            if prev and prev[1] in ('mut', 'const') and i >= 2 and toks[i - 2][1] in ('&', 'raw', '&&'): prev = None
            if prev and prev[1] in ('let', 'mut', 'ref', 'for', 'fn', 'struct', 'enum', 'const', 'static', 'type', 'union', 'mod', 'as'):
                if not (prev[1] == 'as'): refuse(s, 'binding `%s %s` in %s' % (prev[1], s, p.name)); continue
            if prev and prev[1] == '|' and nxt and nxt[1] in ('|', ','): refuse(s, 'closure param in ' + p.name); continue
            if nxt and nxt[1] == '!' : continue   # macro named NAME
            if any(x <= a < y for x, y in inits): refuse(s, 'used in static initialiser in ' + p.name)
            edits[p].append((a, b, 'GAME.%s.%s' % (mod, s))); needs_game.add(p)

    moved = [d for d in defs if d['name'] not in refused]
    moved_names = {d['name'] for d in moved}
    # filter edits of refused names
    for p in edits:
        edits[p] = [e for e in edits[p] if e[2].rsplit('.', 1)[1] not in refused]

    if moved:
        for p, n, ed in extdel:
            if n in moved_names: edits[p].append((ed[0], ed[1], ''))
        # definitions removed
        for d in moved: edits[mpath].append((d['start'], d['end'], ''))
        # use items
        for p, ul in uses.items():
            for a, b, items in ul:
                if items is None: continue
                keep = [x for x in items if x not in moved_names]
                if len(keep) == len(items): continue
                new = '' if not keep else 'use crate::src::%s::{%s};\n' % (mod, ', '.join(keep))
                edits[p].append((a, b, new))
        # state struct
        cm = camel(mod) + 'State'
        ex = re.search(r'pub struct %s \{\n(.*?)\}\nimpl %s \{\n    pub const fn new\(\) -> Self \{\n        Self \{\n(.*?)        \}\n    \}\n\}\n' % (cm, cm), mtext, re.S)
        if ex:
            blk = 'pub struct %s {\n%s' % (cm, ex.group(1)) + ''.join('    pub %s: %s,\n' % (d['name'], d['ty']) for d in moved)
            blk += '}\nimpl %s {\n    pub const fn new() -> Self {\n        Self {\n%s' % (cm, ex.group(2))
            blk += ''.join('            %s: %s,\n' % (d['name'], d['init']) for d in moved) + '        }\n    }\n}\n'
            edits[mpath].append((ex.start(), ex.end(), blk))
            s = None
        else:
          s = '\npub struct %s {\n' % cm
        if s is not None:
            for d in moved: s += '    pub %s: %s,\n' % (d['name'], d['ty'])
            s += '}\nimpl %s {\n    pub const fn new() -> Self {\n        Self {\n' % cm
            for d in moved: s += '            %s: %s,\n' % (d['name'], d['init'])
            s += '        }\n    }\n}\n'
            if not mtext.endswith('\n'): s = '\n' + s
            edits[mpath].append((len(mtext), len(mtext), s))
        needs_game.add(mpath) if any(e[2].startswith('GAME.') for e in edits[mpath]) else None
        out = {}
        for p, es in edits.items():
            if not es: continue
            t = files[p]
            for a, b, r in sorted(es, key=lambda e: (e[0], e[1]), reverse=True):
                t = t[:a] + r + t[b:]
            t = re.sub(r'^( *)extern "C" \{\n\1\}\n', '', t, flags=re.M) if p != mpath else t
            if p in needs_game and 'use crate::src::game::GAME;' not in t:
                ms = list(re.finditer(r'^use [^;]*;\n', t, re.M))
                line = 'use crate::src::game::GAME;\n'
                if ms: t = t[:ms[-1].end()] + line + t[ms[-1].end():]
                else: t = line + t
            out[p] = t
        # game.rs
        fields = []
        if GAME.exists():
            fields = re.findall(r'pub (\w+): (\w+),', GAME.read_text())
        if mod not in [f[0] for f in fields]: fields.append((mod, cm))
        g = '// Temporary global holding all former module-level `static mut`s, one field per module.\n'
        g += '// Generated by rust/tools/migrate_statics.py; step 2 threads `&mut GameState` instead.\n'
        for f, c in fields: g += 'use crate::src::%s::%s;\n' % (f, c)
        g += '\npub struct GameState {\n' + ''.join('    pub %s: %s,\n' % f for f in fields) + '}\n'
        g += 'impl GameState {\n    pub const fn new() -> Self {\n        Self {\n'
        g += ''.join('            %s: %s::new(),\n' % (f, c) for f, c in fields)
        g += '        }\n    }\n}\n\npub static mut GAME: GameState = GameState::new();\n'
        out[GAME] = g
        lib = LIB.read_text()
        if 'pub mod game;' not in lib:
            lib = lib.replace('    pub mod g_game;\n', '    pub mod g_game;\n    pub mod game;\n', 1)
            out[LIB] = lib
        if not dry:
            for p, t in out.items(): p.write_text(t)
    print('module %s: moved %d, left %d' % (mod, len(moved), len(defs) - len(moved)))
    for d in moved: print('  moved  ', d['name'])
    for n, w in refused.items(): print('  REFUSED', n, '-', w)

main()
