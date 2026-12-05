#!/usr/bin/env python3
"""Check crates.io versions and checksums in Studio's two locked consumers.

This makes one sparse-index request per crate name and requires Python 3.11+.
It does not audit advisories or non-crates.io sources.
"""
import concurrent.futures, json, time, tomllib, urllib.request
from collections import defaultdict
from pathlib import Path
root=Path(__file__).resolve().parents[1]
files=['src-tauri/Cargo.lock','validation/model-client-consumer/Cargo.lock']
packages=defaultdict(list)
for file in files:
    count=0
    for p in tomllib.loads((root / file).read_text())['package']:
        if p.get('source')=='registry+https://github.com/rust-lang/crates.io-index':
            packages[p['name']].append((file,p['version'],p.get('checksum')))
            count+=1
    if count==0:
        raise SystemExit(f'No crates.io entries found in {file}')
def check(item):
    name, locked=item; n=name.lower()
    path=('1/'+n if len(n)==1 else '2/'+n if len(n)==2 else '3/'+n[0]+'/'+n if len(n)==3 else n[:2]+'/'+n[2:4]+'/'+n)
    error=None
    for attempt in range(3):
        try:
            req=urllib.request.Request('https://index.crates.io/'+path,headers={'User-Agent':'aruvi-lockfile-check/1.0'})
            with urllib.request.urlopen(req,timeout=25) as response:
                content=response.read(16*1024*1024+1)
            if len(content)>16*1024*1024: raise ValueError('index entry too large')
            rows={x['vers']:x for x in map(json.loads,content.splitlines()) if x.get('name')==name}
            results=[]
            for file,version,checksum in locked:
                row=rows.get(version)
                if not row or not isinstance(row.get('yanked'),bool) or row.get('cksum')!=checksum:
                    results.append((file,name,version,'missing-or-checksum-mismatch'))
                elif row['yanked']: results.append((file,name,version,'yanked'))
            return results
        except Exception as exc:
            error=type(exc).__name__; time.sleep((attempt+1)*0.3)
    return [(file,name,version,'fetch-failed:'+error) for file,version,_ in locked]
with concurrent.futures.ThreadPoolExecutor(max_workers=6) as pool:
    results=[result for group in pool.map(check,packages.items()) for result in group]
print('registry package names checked:',len(packages))
print('locked registry entries checked:',sum(map(len,packages.values())))
for row in sorted(results): print(*row,sep=' | ')
print('issues:',len(results))
if results: raise SystemExit(1)
