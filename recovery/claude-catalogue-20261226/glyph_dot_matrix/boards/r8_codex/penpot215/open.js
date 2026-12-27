if(penpot.currentFile.id!=="e7ca6b81-c0d3-8029-8008-fd87488aab8f")throw Error("Wrong design file");
const p=penpot.currentFile.pages.find(s=>s.id==='b568ed3f-64cd-806f-8008-fd9fe6b662c9');if(!p||!p.name.includes('GlyphDotMatrix'))throw Error('Glyph page missing');if(penpot.currentPage.id!==p.id)await penpot.openPage(p);if(penpot.currentPage.id!==p.id)throw Error('Page changed');
if(penpot.currentPage.name!=="07 · GlyphDotMatrix") throw Error("Wrong page title");
return [penpot.currentFile.id,p.id,p.name,penpot.root.children.length,Math.max(0,...penpot.root.children.map(x=>x.y+x.height)),penpot.root.children.filter(x=>/Glyph R8/i.test(x.name)).map(x=>x.name)];
