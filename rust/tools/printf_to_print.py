#!/usr/bin/env python3
"""Rewrite C printf/fprintf(stderr,..) calls with literal formats to print!/eprint!.
usage: printf_to_print.py file.rs..."""
import re, sys
LIT = re.compile(r'^b"((?:[^"\\]|\\.)*)\\0"\s+as\s+\*const\s+u8\s+as\s+\*const\s+::core::ffi::c_char(?:\s+as\s+\*mut\s+::core::ffi::c_char)?$', re.S)
SPEC = re.compile(r'%([-+ #0]*)(\d+)?(?:\.(\d+))?(hh|h|ll|l|z|j|t)?([diuxXscpf%])')

def split_args(s):
    out, depth, cur, i, instr = [], 0, '', 0, False
    while i < len(s):
        c = s[i]
        if instr:
            cur += c
            if c == '\\': cur += s[i+1]; i += 1
            elif c == '"': instr = False
        elif c == '"': instr = True; cur += c
        elif c in '([{': depth += 1; cur += c
        elif c in ')]}': depth -= 1; cur += c
        elif c == ',' and depth == 0: out.append(cur.strip()); cur = ''
        else: cur += c
        i += 1
    if cur.strip(): out.append(cur.strip())
    return out

def convert(fmt, args):
    out, pos, ai, newargs = '', 0, 0, []
    for m in SPEC.finditer(fmt):
        lit = fmt[pos:m.start()]
        out += lit.replace('{', '{{').replace('}', '}}')
        pos = m.end()
        flags, width, prec, ln, conv = m.groups()
        if conv == '%': out += '%'; continue
        if ai >= len(args): raise ValueError('too few args')
        a = args[ai]; ai += 1
        spec = ''
        if conv == 's':
            if '-' in flags: spec += '<'
            elif width: spec += '>'
        if '0' in flags and conv != 's' and '-' not in flags: spec += '0'
        if '-' in flags and conv != 's': spec += '<'
        if width: spec += width
        if prec and conv in 'diuxX': spec = spec.replace('0','',1) if spec.startswith('0') else spec; spec = '0' + prec
        elif prec: spec += '.' + prec
        if conv in 'di': t = ''; e = a
        elif conv == 'u': t = ''; e = f'({a}) as u32' if not ln else f'({a}) as u64'
        elif conv == 'x': t = 'x'; e = a
        elif conv == 'X': t = 'X'; e = a
        elif conv == 'c': t = ''; e = f'(({a}) as u8 as char)'
        elif conv == 'p': t = 'p'; e = a
        elif conv == 's':
            t = ''
            e = f'::std::ffi::CStr::from_ptr({a}).to_string_lossy()'
        else: raise ValueError('unsupported ' + conv)
        out += '{' + (':' + spec + t if spec or t else '') + '}'
        newargs.append(e)
    if ai != len(args): raise ValueError('arg mismatch')
    out += fmt[pos:].replace('{', '{{').replace('}', '}}')
    return out, newargs

def process(src):
    n = 0
    res, i = '', 0
    pat = re.compile(r'(?<![A-Za-z0-9_])(f?printf|M_snprintf|snprintf|I_Error)\(')
    while True:
        m = pat.search(src, i)
        if not m: res += src[i:]; break
        # find matching paren
        j, depth, instr = m.end(), 1, False
        while depth:
            c = src[j]
            if instr:
                if c == '\\': j += 1
                elif c == '"': instr = False
            elif c == '"': instr = True
            elif c == '(': depth += 1
            elif c == ')': depth -= 1
            j += 1
        body = src[m.end():j-1]
        rest = src[j:j+1]
        snp = m.group(1) in ('M_snprintf', 'snprintf')
        ierr = m.group(1) == 'I_Error'
        # skip extern decls (body starts with '__')
        args = split_args(body)
        macro = 'print'
        ok = (rest == ';' or snp or ierr) and args and not args[0].startswith('__')
        if ierr:
            ok = ok and len(args) >= 2 and not args[0].startswith('mut ')
            if ok: ge = args[0]; args = args[1:]
        if snp:
            ok = ok and len(args) >= 3
            if ok: bufa, lena = args[0], args[1]; args = args[2:]
        if ok and m.group(1) == 'fprintf':
            if args[0] == 'stderr': macro = 'eprint'; args = args[1:]
            else: ok = False
        if ok:
            lm = LIT.match(re.sub(r'\s+', ' ', args[0]).strip())
            if not lm: ok = False
        if ok:
            try:
                fmt, na = convert(lm.group(1), args[1:])
            except ValueError as e:
                ok = False
        if not ok:
            res += src[i:j]; i = j; continue
        # literal %s args that are b"..\0" literals could remain as CStr::from_ptr on a literal; fine
        if ierr:
            res += src[i:m.start()] + f'I_Error({ge}, &::std::format!("{fmt}"' + ''.join(', ' + a for a in na) + '))'
            i = j; n += 1; continue
        if snp:
            res += src[i:m.start()] + f'crate::src::m_misc::M_snprintf_str({bufa}, {lena}, &::std::format!("{fmt}"' + ''.join(', ' + a for a in na) + '))'
            i = j; n += 1; continue
        call = f'::std::{macro}!("{fmt}"' + ''.join(', ' + a for a in na) + ')'
        res += src[i:m.start()] + call
        i = j; n += 1
    return res, n

def drop_decls(src):
    for name in ('printf', 'fprintf', 'snprintf'):
        if re.search(r'(?<![A-Za-z0-9_])' + name + r'\(', re.sub(r'\n\s*fn ' + name + r'\([^;]*;', '', src)): continue
        src = re.sub(r'\n\s*fn ' + name + r'\([^;]*;', '', src)
    return src

for f in sys.argv[1:]:
    s = open(f).read()
    r, n = process(s)
    r = drop_decls(r)
    if r != s:
        open(f, 'w').write(r)
    print(f, n)
