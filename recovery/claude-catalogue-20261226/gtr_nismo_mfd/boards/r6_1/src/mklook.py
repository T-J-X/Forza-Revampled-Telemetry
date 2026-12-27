"""Write the look test: look.py (forge prelude + the recipe's PART) and look_a.json from twin.py. Run again after any change."""
import json, os, sys, shutil
import twin
W='C:/Users/Terry/Documents/FOV and Dash digtal clusters/.claude/worktrees/dash-gtr-nismo-mfd-df812a/tools/asset-forge/src/recipes/mod.rs'
D='D:/FH6/dashes/gtr_nismo_mfd/renders/2026-12-22_look-hardware'; os.makedirs(D+'/a',exist_ok=True)
def raw(path,head): s=open(path,encoding='utf-8').read().replace('\r\n','\n'); b=s.index(head)+len(head); return s[b:s.index('"#;',b)]
src=raw(W,'pub const PRELUDE: &str = r#"')+'\n'+open('recipe/part.py',encoding='utf-8').read()+'\n'
compile(src,'look.py','exec'); open(D+'/look.py','w',encoding='utf-8',newline='\n').write(src)
s=twin.scene(D+'/a',scale=2,samples=64,keys=[1]); json.dump(s,open(D+'/look_a.json','w'),indent=0); shutil.copy('D:/FH6/orchestrators/tools/look.cmd',D+'/look.cmd')
print('renders',sum(len(p['renders'])+sum(g for _,g in p['renders'])+1 for p in s['plates']),'bytes',len(src))
