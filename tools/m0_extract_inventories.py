#!/usr/bin/env python3
"""M0 清单抽取：从冻结的 Code-OSS 基线生成三张底册（API / 命令 / 贡献点）。
用法: python3 tools/m0_extract_inventories.py <vscode-src> <outdir>
"""
import csv, hashlib, json, os, re, sys, datetime

SRC = sys.argv[1]
OUT = sys.argv[2]
os.makedirs(OUT, exist_ok=True)

def sha256(p):
    h = hashlib.sha256()
    with open(p, 'rb') as f:
        for b in iter(lambda: f.read(1 << 20), b''):
            h.update(b)
    return h.hexdigest()

# ---------------- 1. API 清单 ----------------
dts = os.path.join(SRC, 'src/vscode-dts/vscode.d.ts')
api_rows = []
cur_ns = ''
member_rows = 0
events = 0
with open(dts, encoding='utf-8') as f:
    lines = f.readlines()
for i, raw in enumerate(lines, 1):
    line = raw.rstrip('\n')
    m = re.match(r'^\texport (namespace|class|interface|enum|const|function|abstract class)\s+([A-Za-z0-9_]+)', line)
    if m:
        kind = m.group(1).replace('abstract ', '')
        name = m.group(2)
        if kind == 'namespace':
            cur_ns = name
        api_rows.append(dict(kind=kind, name=name, parent='' if kind == 'namespace' else 'vscode', line=i))
        continue
    if cur_ns:
        m2 = re.match(r'^\t\texport (function|class|interface|enum|const)\s+([A-Za-z0-9_]+)', line)
        if m2:
            api_rows.append(dict(kind=m2.group(1), name=m2.group(2), parent=cur_ns, line=i))
            continue
    # 成员：二级缩进（接口/类/命名空间内）
    mm = re.match(r'^\t\t(?:readonly\s+)?([A-Za-z_][A-Za-z0-9_]*)\??[:(<]', line)
    if mm and not line.lstrip().startswith(('*', '//', 'export')):
        member_rows += 1
        if re.match(r'^(onDid|onWill)[A-Z]', mm.group(1)):
            events += 1

with open(os.path.join(OUT, 'inventory_api.csv'), 'w', newline='', encoding='utf-8') as f:
    w = csv.DictWriter(f, fieldnames=['kind', 'name', 'parent', 'line'])
    w.writeheader(); w.writerows(api_rows)

# ---------------- 2. 命令清单（初抽，需复核） ----------------
cmd = set()
pat_a = re.compile(r"registerCommand2?\(\s*['\"]([A-Za-z0-9_.\-]+)['\"]")
pat_b = re.compile(r"CommandsRegistry\.registerCommand\(\{[^}]{0,200}?id:\s*['\"]([A-Za-z0-9_.\-]+)['\"]", re.S)
pat_c = re.compile(r"super\(\{[^}]{0,300}?\bid:\s*['\"]([A-Za-z0-9_.\-]+)['\"]", re.S)
ts_files = []
for root, _, files in os.walk(os.path.join(SRC, 'src/vs')):
    for fn in files:
        if fn.endswith('.ts') and not fn.endswith('.test.ts'):
            ts_files.append(os.path.join(root, fn))
for p in ts_files:
    try:
        t = open(p, encoding='utf-8', errors='ignore').read()
    except Exception:
        continue
    for rgx in (pat_a, pat_b, pat_c):
        for m in rgx.finditer(t):
            cmd.add(m.group(1))
cmds = sorted(cmd)
with open(os.path.join(OUT, 'inventory_commands.csv'), 'w', newline='', encoding='utf-8') as f:
    w = csv.writer(f); w.writerow(['command_id']); [w.writerow([c]) for c in cmds]

# ---------------- 3. 贡献点清单 ----------------
reg = open(os.path.join(SRC, 'src/vs/workbench/services/extensions/common/extensionsRegistry.ts'), encoding='utf-8').read()
base_keys = []
m = re.search(r"contributes:\s*\{", reg)
if m:
    seg = reg[m.end(): m.end() + 12000]
    for km in re.finditer(r"^\t\t\t'?([A-Za-z0-9_]+)'?:\s*\{", seg, re.M):
        base_keys.append(km.group(1))
base_keys = sorted(set(base_keys))
eps = set()
ep_re = re.compile(r"extensionPoint:\s*'([^']+)'")
for p in ts_files:
    t = open(p, encoding='utf-8', errors='ignore').read()
    for m in ep_re.finditer(t):
        eps.add(m.group(1))
all_keys = sorted(set(base_keys) | eps)
with open(os.path.join(OUT, 'inventory_contributes.csv'), 'w', newline='', encoding='utf-8') as f:
    w = csv.writer(f); w.writerow(['key', 'source'])
    for k in all_keys:
        w.writerow([k, 'base' if k in base_keys else 'extensionPoint'])

# ---------------- 4. 基线摘要 ----------------
ts_lines = 0
for p in ts_files:
    with open(p, 'rb') as f:
        ts_lines += f.read().count(b'\n')
summary = dict(
    baseline_commit=os.popen(f'cd {SRC} && git rev-parse HEAD').read().strip(),
    baseline_date=os.popen(f'cd {SRC} && git log -1 --format=%ci').read().strip(),
    dts_sha256=sha256(dts), dts_lines=len(lines),
    api_symbols=len(api_rows), api_members=member_rows, api_events=events,
    command_ids_extracted=len(cmds), contributes_keys=len(all_keys),
    contributes_base=len(base_keys), contributes_extension_points=len(eps),
    src_vs_ts_files=len(ts_files), src_vs_ts_lines=ts_lines,
    generated_at=datetime.datetime.now().isoformat(timespec='seconds'),
)
json.dump(summary, open(os.path.join(OUT, 'baseline_summary.json'), 'w'), ensure_ascii=False, indent=2)
print(json.dumps(summary, ensure_ascii=False, indent=2))
