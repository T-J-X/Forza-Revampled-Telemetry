const id0='30cd9ce6-ec0a-8053-8009-07f2fc103565';const pg=penpot.currentFile.pages.find(p=>p.id===id0);if(!pg||!pg.name.includes('SynthwaveOutrun'))throw Error('Page missing');if(penpot.currentPage.id!==id0)await penpot.openPage(pg);if(penpot.currentPage.id!==id0)throw Error('Wrong page');
const boards=penpot.root.children, prefix="22 Dec · Synthwave R4 · ";const first=boards.find(b=>b.name===prefix+'cockpit_shift');
const a=boards.filter(b=>b.name.startsWith(prefix+"compact_"));
if(a.length!==8)throw Error("Unexpected boards");
return a.map(b=>{let f=b.children.find(s=>s.name==="Top slat · limiter");if(!f)throw Error(b.name);f.y=b.y+102;return [b.name,f.y-b.y]});