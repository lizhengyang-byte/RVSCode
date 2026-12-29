#!/usr/bin/env python3
"""COV-1/COV-2 覆盖率统计器：底册 vs 实现台账，输出可复算数字。
用法: python3 tools/api_coverage.py reports/m0/inventory_api.csv repo/impl/api_status.csv reports/m0/cov_report.md
实现台账列: kind,name,parent,status（status ∈ implemented / tested / not_implemented）
"""
import csv, sys, os, datetime
inv, ledger, out = sys.argv[1], sys.argv[2], sys.argv[3]
rows = list(csv.DictReader(open(inv, encoding='utf-8')))
status = {}
if os.path.exists(ledger):
    for r in csv.DictReader(open(ledger, encoding='utf-8')):
        status[(r['kind'], r['name'], r['parent'])] = r['status']
total = len(rows)
impl = sum(1 for r in rows if status.get((r['kind'], r['name'], r['parent'])) in ('implemented', 'tested'))
tested = sum(1 for r in rows if status.get((r['kind'], r['name'], r['parent'])) == 'tested')
by_kind = {}
for r in rows:
    k = r['kind']; by_kind.setdefault(k, [0, 0])
    by_kind[k][0] += 1
    if status.get((r['kind'], r['name'], r['parent'])) in ('implemented', 'tested'):
        by_kind[k][1] += 1
lines = ['# COV-1 / COV-2 覆盖率报告', '', f'生成时间：{datetime.datetime.now().isoformat(timespec="seconds")}', '',
         f'- 底册符号总数：**{total}**', f'- 已实现：{impl}（{impl/total*100:.2f}%）', f'- 已测试：{tested}',
         f'- 门槛：100%', f'- 判定：**{"通过" if impl == total and total > 0 else "不通过"}**', '',
         '| kind | 总数 | 已实现 | 覆盖率 |', '|---|---|---|---|']
for k, (t, i) in sorted(by_kind.items()):
    lines.append(f'| {k} | {t} | {i} | {i/t*100:.1f}% |')
open(out, 'w', encoding='utf-8').write('\n'.join(lines) + '\n')
print('\n'.join(lines))
