from pathlib import Path
import json,re,collections
base=Path(__file__).parent
proof=base.parents[2]/'proof250'
logs=sorted(proof.glob('*-print.txt'))+sorted(proof.glob('*-rpm.txt'))+sorted((proof/'glance').glob('*.txt'))
totals=collections.defaultdict(list)
rows=[]
for log in logs:
    data=log.read_text(encoding='utf-8-sig')
    lines=[x for x in data.splitlines() if x.startswith('zone ')]
    assert lines,log
    for line in lines:
        label,actual,need,result=re.fullmatch(r'zone ([^ ]+) at .*contrast ([\d.]+):1, needs ([\d.]+):1: (yes|no)',line).groups()
        assert result=='yes' and float(actual)>=float(need),(log,line)
        totals[label,need].append(float(actual))
    rows.append(str(log.relative_to(proof))+'\n'+'\n'.join(lines))
assert len(logs)==56,len(logs)
assert sum(map(len,totals.values()))==365
print('56 logs, 365 measured zones')
for (label,need),vals in sorted(totals.items()):
    print(label,len(vals), min(vals),'target',need)
(base/'zones.txt').write_text('\n\n'.join(rows)+'\n',encoding='utf-8')
print('40 CVD outputs' if len(list((proof/'cvd').rglob('*.png')))==40 else 'CHECK CVD')
all=json.loads((base.parent/'export-check.json').read_text())
assert len(all)==28 and all[0]['n']==10
assert all and sum(row['mismatch'] for row in all)==0
print(len(all),'boards',sum(row['n'] for row in all),'layers',sum(row['mismatch'] for row in all),'mismatches')
for row in all:
    assert (proof/(row['key']+'.png')).exists()
    print(row['key']+'.png',row['id'],row['n'],row['mismatch'])
