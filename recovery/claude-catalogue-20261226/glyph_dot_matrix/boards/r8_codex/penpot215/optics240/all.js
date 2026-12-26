if(penpot.currentFile.id!=="e7ca6b81-c0d3-8029-8008-fd87488aab8f")throw Error("Wrong design file");
const p=penpot.currentFile.pages.find(s=>s.id==='b568ed3f-64cd-806f-8008-fd9fe6b662c9');if(!p||!p.name.includes('GlyphDotMatrix'))throw Error('Glyph page missing');if(penpot.currentPage.id!==p.id)await penpot.openPage(p);if(penpot.currentPage.id!==p.id)throw Error('Page changed');
if(penpot.currentPage.name!=="07 · GlyphDotMatrix") throw Error("Wrong page title");

const all = penpot.root.children.filter(b=>b.name.startsWith('Glyph R8 · ')||b.name==='Glyph references · R8 · Components and timing');
return all.map(b=>({id:b.id,name:b.name,x:b.x,y:b.y,w:b.width,h:b.height,clip:b.clipContent,parts:b.children.map(a=>[a.name,a.x-b.x,a.y-b.y,a.width,a.height,a.fills[0]?.fillImage?.id??null])}));
