#!/usr/bin/env python3
"""Thread `g: &mut GameState` through functions instead of using the global GAME.

Usage: thread_state.py [--order] [--report] <module>...
  For every top-level fn in the given modules (file stems in rust/doom/src) that
  mentions `GAME`, or calls a function that takes (or, in this run, will take) `g`,
  add a first parameter `g: &mut GameState`, rewrite `GAME` to `g` in the body and
  rewrite call sites crate-wide: `g` if the caller has `g`, else `&mut GAME`.
  Skipped (reported): functions whose name is used as a value (address taken),
  variadic fns, fns whose name clashes crate-wide, fns already using a `g` ident.
  --order prints a bottom-up (callees first) module order.
Re-runnable; already converted functions are recognised by their signature.
"""
import re, sys, pathlib, collections

SRC = pathlib.Path(__file__).resolve().parent.parent / "doom" / "src"
PTRCALL = re.compile(r'\.expect\("non-null function pointer"\)\s*\(')
FNDEF = re.compile(r'^(?:pub )?(?:unsafe )?(?:extern "C" )?fn (\w+)\s*\(', re.M)
PARAM = "g: &mut GameState"


def lex_skip(s, i):
    """If s[i] starts a comment/string/char literal return index after it, else None."""
    c = s[i]
    if c == '/' and s.startswith('//', i):
        j = s.find('\n', i)
        return len(s) if j < 0 else j
    if c == '/' and s.startswith('/*', i):
        depth, j = 1, i + 2
        while depth and j < len(s):
            if s.startswith('/*', j): depth += 1; j += 2
            elif s.startswith('*/', j): depth -= 1; j += 2
            else: j += 1
        return j
    if c == 'r' and re.match(r'r#*"', s[i:i + 8]) and (i == 0 or not (s[i-1].isalnum() or s[i-1] == '_')):
        m = re.match(r'r(#*)"', s[i:])
        end = '"' + m.group(1)
        j = s.find(end, i + m.end())
        return j + len(end)
    if c == '"':
        j = i + 1
        while s[j] != '"':
            j += 2 if s[j] == '\\' else 1
        return j + 1
    if c == "'":
        m = re.match(r"'(?:\\(?:x[0-9a-fA-F]{2}|u\{[0-9a-fA-F]+\}|.)|[^\\'])'", s[i:i + 14])
        if m: return i + m.end()
    return None


def match_close(s, i):
    """s[i] is an opening ( [ {; return index of matching closer."""
    depth, j = 0, i
    while j < len(s):
        k = lex_skip(s, j)
        if k is not None: j = k; continue
        c = s[j]
        if c in '([{': depth += 1
        elif c in ')]}':
            depth -= 1
            if depth == 0: return j
        j += 1
    raise ValueError("unbalanced")


class Fn:
    pass


def load():
    files = {p.stem: p.read_text() for p in sorted(SRC.glob("*.rs"))}
    fns = collections.defaultdict(list)
    for mod, s in files.items():
        for m in FNDEF.finditer(s):
            f = Fn()
            f.mod, f.name = mod, m.group(1)
            f.popen = m.end() - 1
            f.pclose = match_close(s, f.popen)
            # body: first '{' after pclose that is at depth 0 (return types have no braces)
            b = s.index('{', f.pclose)
            f.bopen, f.bclose = b, match_close(s, b)
            f.params = s[f.popen + 1:f.pclose]
            f.has_g = f.params.lstrip().startswith(PARAM)
            f.variadic = '...' in f.params
            fns[f.name].append(f)
    return files, fns


def calls_in(s, lo, hi, names):
    """yield (name, start_of_name, index_after_paren) for calls to `names` in s[lo:hi]."""
    pat = re.compile(r'\b(' + '|'.join(map(re.escape, names)) + r')\s*\(') if names else None
    if not pat: return
    j = lo
    for m in pat.finditer(s, lo, hi):
        yield m


def main():
    args = sys.argv[1:]
    order = '--order' in args
    mods = [a for a in args if not a.startswith('--')]
    FP = '--fnptr' in args
    EXCL = {'main_0', 'run_static_initializers'}
    forced = set()
    files, fns = load()
    allfns = [f for l in fns.values() for f in l]
    byname = {n: l[0] for n, l in fns.items() if len(l) == 1}
    names = set(byname)

    # module call graph for --order
    # name -> fn containing position
    def owner_of(mod):
        lst = sorted((f for f in allfns if f.mod == mod), key=lambda f: f.bopen)
        return lst

    if order:
        deps = collections.defaultdict(set)
        for f in allfns:
            s = files[f.mod]
            body = s[f.bopen:f.bclose]
            for m in re.finditer(r'\b(\w+)\s*\(', body):
                t = byname.get(m.group(1))
                if t and t.mod != f.mod: deps[f.mod].add(t.mod)
        # Tarjan SCC
        idx, low, st, on, out, n = {}, {}, [], set(), [], [0]
        def sc(v):
            idx[v] = low[v] = n[0]; n[0] += 1; st.append(v); on.add(v)
            for w in sorted(deps[v]):
                if w not in idx: sc(w); low[v] = min(low[v], low[w])
                elif w in on: low[v] = min(low[v], idx[w])
            if low[v] == idx[v]:
                comp = []
                while True:
                    w = st.pop(); on.discard(w); comp.append(w)
                    if w == v: break
                out.append(sorted(comp))
        sys.setrecursionlimit(10000)
        for v in sorted(files): 
            if v not in idx: sc(v)
        for c in out: print(' '.join(c))
        return

    # address-taken detection (on a copy with comments/strings/use-statements blanked)
    def clean(s):
        out, i = [], 0
        while i < len(s):
            k = lex_skip(s, i)
            if k is not None:
                out.append(re.sub(r'[^\n]', ' ', s[i:k])); i = k
            else:
                out.append(s[i]); i += 1
        c = ''.join(out)
        return re.sub(r'^(?:pub )?use [^;]*;', lambda m: re.sub(r'[^\n]', ' ', m.group(0)), c, flags=re.M)
    taken = set()
    for mod, s in files.items():
        cs = clean(s)
        for m in re.finditer(r'\b(\w+)\b', cs):
            nm = m.group(1)
            if nm not in names: continue
            before = cs[max(0, m.start() - 4):m.start()]
            after = cs[m.end():m.end() + 40].lstrip()
            if before.endswith('fn ') or after.startswith('('): continue
            if before.endswith('.'): continue
            taken.add(nm)

    skipped = {}
    cand = {}  # name -> Fn (to convert in this run)
    have = {n for n, f in byname.items() if f.has_g}
    for n, f in byname.items():
        if f.mod not in mods or f.has_g: continue
        body = files[f.mod][f.bopen:f.bclose + 1]
        if n in taken:
            if FP and n not in EXCL: forced.add(n)
            else: skipped[n] = "address taken"; continue
        pass
        if re.search(r'\bg\b', f.params + body) and 'GAME' not in body.replace('GAME', '', 0) and False: pass
        cand[n] = f
    # fixpoint
    conv = {}
    changed = True
    while changed:
        changed = False
        for n, f in cand.items():
            if n in conv: continue
            body = files[f.mod][f.bopen:f.bclose + 1]
            need = re.search(r'\bGAME\b', body) is not None or n in forced or (FP and PTRCALL.search(body) is not None)
            if not need:
                tgt = have | set(conv)
                need = any(True for _ in calls_in(files[f.mod], f.bopen, f.bclose, tgt))
            if need:
                if re.search(r'(?<![\w.])g\b(?!\s*:\s*&mut GameState)', f.params + body.replace('GAME', '')):
                    skipped[n] = "ident `g` already used"; cand[n] = None
                    continue
                conv[n] = f; changed = True
        cand = {k: v for k, v in cand.items() if v is not None}
    for n in list(skipped):
        pass
    convset = set(conv)
    newhave = have | convset

    # edits per module: list of (pos, endpos, text)
    edits = collections.defaultdict(list)
    allg_owner = {}  # (mod) -> list of (bopen,bclose,has_g_after)
    for f in allfns:
        if len(fns[f.name]) != 1 and f.name in fns and False: pass
    for mod in files:
        s = files[mod]
        own = sorted((f for f in allfns if f.mod == mod), key=lambda f: f.bopen)
        def has_g_at(pos):
            for f in own:
                if f.bopen <= pos <= f.bclose:
                    return f.name in newhave and len(fns[f.name]) == 1 or f.has_g, f
            return False, None
        # signature edits + GAME rewrites
        for n, f in conv.items():
            if f.mod != mod: continue
            inner = s[f.popen + 1:f.pclose]
            edits[mod].append((f.popen + 1, f.popen + 1, PARAM + ("" if not inner.strip() else ", ")))
            body = s[f.bopen:f.bclose + 1]
            # rewrite GAME tokens (outside strings/comments is assumed: GAME is an ident)
            for m in re.finditer(r'&mut GAME\b|\bGAME\b', body):
                tok = m.group(0)
                edits[mod].append((f.bopen + m.start(), f.bopen + m.end(), 'g'))
        # extern-block declarations of converted functions
        for m in re.finditer(r'^[ \t]+(?:pub )?fn (\w+)\s*\(', s, re.M):
            if m.group(1) in convset:
                close = match_close(s, m.end() - 1)
                inner = s[m.end():close]
                edits[mod].append((m.end(), m.end(), PARAM + ("" if not inner.strip() else ", ")))
        # call sites of functions converted in this run
        for m in calls_in(s, 0, len(s), convset):
            if m.start() > 0 and s[m.start() - 1] == '.': continue
            if re.search(r'\bfn\s+$', s[max(0, m.start() - 8):m.start()]): continue
            ownf = None
            for f in own:
                if f.bopen <= m.start() <= f.bclose: ownf = f; break
            arg = 'g' if ownf is not None and (ownf.name in conv or ownf.has_g) else '&mut GAME'
            close = match_close(s, m.end() - 1)
            inner = s[m.end():close]
            if re.search(r'\bg\b|\bGAME\b', inner) or (newhave and re.search(r'\b(?:' + '|'.join(map(re.escape, newhave)) + r')\s*\(', inner)):  # other args touch the state: avoid E0499/E0503
                arg = 'g.alias()' if arg == 'g' else 'GAME.alias()'
            edits[mod].append((m.end(), m.end(), arg + ("" if not inner.strip() else ", ")))
    if FP:
        for mod in files:
            s = files[mod]
            own = sorted((f for f in allfns if f.mod == mod), key=lambda f: f.bopen)
            # pointer types: add &mut GameState as first param
            for m in re.finditer(r'unsafe extern "C" fn\(', s):
                if s[m.start() - 1] == '[': continue
                close = match_close(s, m.end() - 1)
                inner = s[m.end():close]
                edits[mod].append((m.end(), m.end(), "&mut GameState" + ("" if not inner.strip() else ", ")))
            # calls through pointers
            for m in PTRCALL.finditer(s):
                close = match_close(s, m.end() - 1)
                inner = s[m.end():close]
                ownf = None
                for f in own:
                    if f.bopen <= m.start() <= f.bclose: ownf = f; break
                arg = 'g' if ownf is not None and (ownf.name in conv or ownf.has_g) else '&mut GAME'
                if re.search(r'\bg\b|\bGAME\b', inner) or (newhave and re.search(r'\b(?:' + '|'.join(map(re.escape, newhave)) + r')\s*\(', inner)):
                    arg = 'g.alias()' if arg == 'g' else 'GAME.alias()'
                edits[mod].append((m.end(), m.end(), arg + ("" if not inner.strip() else ", ")))
    # apply
    for mod, es in edits.items():
        s = files[mod]
        es.sort(key=lambda e: (e[0], e[1]), reverse=True)
        for a, b, t in es:
            s = s[:a] + t + s[b:]
        files[mod] = s
    # imports
    for mod, s in files.items():
        if mod not in edits: continue
        body = re.sub(r'^use [^\n]*\n', '', s, flags=re.M)
        needs = []
        if re.search(r'\bGAME\b', body): needs.append('GAME')
        if re.search(r'\bGameState\b', body): needs.append('GameState')
        if needs and mod != 'game':
            imp = 'use crate::src::game::{%s};\n' % ', '.join(needs)
            if len(needs) == 1 and needs[0] == 'GAME': imp = 'use crate::src::game::GAME;\n'
            m = re.search(r'^use crate::src::game::[^\n]*\n', s, re.M)
            if m: s = s[:m.start()] + imp + s[m.end():]
            else:
                m = re.search(r'^use crate::types::\*;\n', s, re.M) or re.search(r'^use ::libc;\n', s, re.M)
                pos = m.end() if m else 0
                s = s[:pos] + imp + s[pos:]
        else:
            s = re.sub(r'^use crate::src::game::[^\n]*\n', '', s, flags=re.M)
        files[mod] = s
        (SRC / (mod + ".rs")).write_text(s)
    print("converted %d functions: %s" % (len(conv), ' '.join(sorted(conv))))
    for n, why in sorted(skipped.items()):
        print("SKIPPED %s (%s)" % (n, why))


main()
