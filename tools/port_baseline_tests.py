#!/usr/bin/env python3
"""从基线 microsoft/vscode 的测试文件自动抽取用例向量，供 Rust 端差分回归。

用法:
  python3 tools/port_baseline_tests.py <vscode-src> <out.tsv> parser
  python3 tools/port_baseline_tests.py <vscode-src> <out.tsv> scanner

parser : 解析 src/vs/platform/contextkey/test/common/parser.test.ts 的 test() 块，
         输出列 kind,input_b64,expected_b64；kind=ok 期望序列化串相等，kind=err 期望解析报错。
scanner: 解析同目录 scanner.test.ts 的 scan(input) 断言，输出列 input_b64,expected_b64；
         期望串格式为 token 以 \\x1e 连接，每个 token 为 type\\x1foffset\\x1flexeme。
"""
import sys, re, os, base64, json


def js_unescape_single(s: str) -> str:
    out, i = [], 0
    while i < len(s):
        c = s[i]
        if c == '\\' and i + 1 < len(s):
            n = s[i + 1]
            if n == 'u' and re.match(r'[0-9a-fA-F]{4}', s[i + 2:i + 6]):
                out.append(chr(int(s[i + 2:i + 6], 16)))
                i += 6
                continue
            out.append({'n': '\n', 't': '\t', 'r': '\r', '\\': '\\', "'": "'", '"': '"'}.get(n, n))
            i += 2
        else:
            out.append(c)
            i += 1
    return ''.join(out)


def read_quoted(src, i, quote):
    i += 1
    buf = []
    while i < len(src):
        c = src[i]
        if c == '\\':
            buf.append(src[i:i + 2])
            i += 2
            continue
        if c == quote:
            return ''.join(buf), i + 1
        buf.append(c)
        i += 1
    raise ValueError('unterminated')


def read_input(body):
    im = re.search(r"const input\s*=\s*", body)
    if not im:
        return None
    j = im.end()
    if body[j:j+10] == 'JSON.parse':
        k = body.find('(', j) + 1
        while k < len(body) and body[k] in ' \n\t':
            k += 1
        q = body[k]
        if q in ("'", '"'):
            raw, _ = read_quoted(body, k, q)
            return json.loads(js_unescape_single(raw))
        return None
    q = body[j]
    if q == '`':
        raw, _ = read_quoted(body, j, '`')
        return js_unescape_single(raw)
    if q == "'":
        raw, _ = read_quoted(body, j, "'")
        return js_unescape_single(raw)
    return None


def iter_tests(src):
    for m in re.finditer(r"test\(\s*(['\"`])(.*?)\1\s*,", src):
        start = m.end()
        nxt = src.find('test(', start)
        body = src[start: nxt if nxt != -1 else len(src)]
        yield m.group(2), body


def parse_parser_tests(src):
    cases = []
    for name, body in iter_tests(src):
        inp = read_input(body)
        if inp is None:
            continue
        idx = body.find('parseToStr(input),')
        if idx == -1:
            continue
        k = idx + len('parseToStr(input),')
        while k < len(body) and body[k] in ' \n\t':
            k += 1
        q = body[k]
        if q == '`':
            exp_raw, _ = read_quoted(body, k, '`')
        elif q == "'":
            exp_raw, _ = read_quoted(body, k, "'")
        else:
            continue
        cases.append((name, inp, js_unescape_single(exp_raw)))
    return cases


def find_matching_bracket(src, start):
    """从 src[start] == '[' 起找到匹配的 ']'，忽略字符串（' " `）内的括号与转义。"""
    depth = 0
    i = start
    quote = None
    while i < len(src):
        c = src[i]
        if quote:
            if c == '\\':
                i += 2
                continue
            if c == quote:
                quote = None
        else:
            if c in ("'", '"', '`'):
                quote = c
            elif c == '[':
                depth += 1
            elif c == ']':
                depth -= 1
                if depth == 0:
                    return i
        i += 1
    return len(src) - 1


def parse_scanner_tests(src):
    cases = []
    for name, body in iter_tests(src):
        inp = read_input(body)
        if inp is None:
            continue
        am = re.search(r"assert\.deepStrictEqual\(scan\(input\),", body)
        if not am:
            continue
        k = am.end()
        while k < len(body) and body[k] in ' (\n\t':
            k += 1
        if k >= len(body) or body[k] != '[':
            continue
        end = find_matching_bracket(body, k)
        arr_text = body[k:end + 1]
        parts = []
        for om in re.finditer(r"\{([^{}]*)\}", arr_text):
            obj = om.group(1)
            tm = re.search(r"type:\s*(?:'([^']*)'|`([^`]*)`)", obj)
            if not tm:
                continue
            ttype = tm.group(1) if tm.group(1) is not None else tm.group(2)
            offm = re.search(r"offset:\s*(\d+)", obj)
            off = int(offm.group(1)) if offm else 0
            lm = re.search(r"lexeme:\s*(?:'((?:\\.|[^'])*)'|`((?:\\.|[^`])*)`)", obj)
            lex = ''
            if lm:
                raw = lm.group(1) if lm.group(1) is not None else lm.group(2)
                lex = js_unescape_single(raw)
            parts.append(f"{ttype}\x1f{off}\x1f{lex}")
        cases.append((inp, '\x1e'.join(parts)))
    return cases


def main():
    src_root, out = sys.argv[1], sys.argv[2]
    mode = sys.argv[3] if len(sys.argv) > 3 else 'parser'
    b64 = lambda s: base64.b64encode(s.encode('utf-8')).decode('ascii')
    if mode == 'parser':
        p = os.path.join(src_root, 'src/vs/platform/contextkey/test/common/parser.test.ts')
        cases = parse_parser_tests(open(p, encoding='utf-8').read())
        with open(out, 'w', encoding='utf-8') as f:
            f.write('kind\tinput_b64\texpected_b64\n')
            for name, inp, exp in cases:
                is_err = exp.startswith('Lexing errors:') or exp.startswith('Parsing errors:')
                f.write(f"{'err' if is_err else 'ok'}\t{b64(inp)}\t{b64(exp)}\n")
        ok = sum(1 for c in cases if not (c[2].startswith('Lexing errors:') or c[2].startswith('Parsing errors:')))
        print(f'extracted {len(cases)} parser vectors -> {out} (ok={ok} err={len(cases)-ok})')
    elif mode == 'scanner':
        p = os.path.join(src_root, 'src/vs/platform/contextkey/test/common/scanner.test.ts')
        cases = parse_scanner_tests(open(p, encoding='utf-8').read())
        with open(out, 'w', encoding='utf-8') as f:
            f.write('input_b64\texpected_b64\n')
            for inp, exp in cases:
                f.write(f'{b64(inp)}\t{b64(exp)}\n')
        print(f'extracted {len(cases)} scanner vectors -> {out}')
    else:
        raise SystemExit('mode must be parser|scanner')


if __name__ == '__main__':
    main()
