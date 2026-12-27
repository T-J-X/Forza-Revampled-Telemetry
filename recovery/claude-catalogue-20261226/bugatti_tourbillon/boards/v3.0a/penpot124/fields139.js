const p=penpot.currentFile.pages.find(s=>s.id==='1f56c9c2-6544-80e9-8009-07e252a738b7');if(!p||!p.name.includes('BugattiTourbillon'))throw Error('Tourbillon page missing');if(penpot.currentPage.id!==p.id)await penpot.openPage(p);if(penpot.currentPage.id!==p.id)throw Error('Page changed');

const all = penpot.root.children.filter(b=>b.name.startsWith('Tourbillon 3.0a · '));
return all.map(b=>({id:b.id,name:b.name,x:b.x,y:b.y,w:b.width,h:b.height,clip:b.clipContent,parts:b.children.map(a=>[a.name,a.x-b.x,a.y-b.y,a.width,a.height,a.fills[0]?.fillImage?.id??null])}));
