if(penpot.currentFile.id!=="e7ca6b81-c0d3-8029-8008-fd87488aab8f")throw Error("Wrong design file");
const p=penpot.currentFile.pages.find(s=>s.id==='b568ed3f-64cd-806f-8008-fd9fe6b662c9');if(!p||!p.name.includes('GlyphDotMatrix'))throw Error('Glyph page missing');if(penpot.currentPage.id!==p.id)await penpot.openPage(p);if(penpot.currentPage.id!==p.id)throw Error('Page changed');
if(penpot.currentPage.name!=="07 · GlyphDotMatrix") throw Error("Wrong page title");

const decode=(s)=>{const map="ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";s=s.replace(/=+$/,"");let buf=new Uint8Array(Math.floor(s.length*3/4));let lookup=new Uint8Array(128);for(let i=0;i<64;i++)lookup[map.charCodeAt(i)]=i;let pos=0;for(let i=0;i<s.length;i+=4){let v=(lookup[s.charCodeAt(i)]<<18)|(lookup[s.charCodeAt(i+1)]<<12)|((lookup[s.charCodeAt(i+2)]||0)<<6)|(lookup[s.charCodeAt(i+3)]||0);buf[pos++]=v>>16;if(pos<buf.length)buf[pos++]=v>>8;if(pos<buf.length)buf[pos++]=v}return buf};
const sheet={"key":"amber_05b_limiter_off","title":"Glyph R8 · Amber · 05b Limiter off","x":3990,"y":31720,"w":3840,"h":2160,"parts":11,"id":"270fe0da-cd70-80ca-8009-23bb08d548e4","skip":true};
const changes=[];
const bd=penpot.root.children.find(x=>x.id===sheet.id)
if(!bd || bd.name!==sheet.title || bd.x!==sheet.x || bd.y!==sheet.y || bd.children.length!==sheet.parts)throw Error("Board was changed externally")
const findChild=(q)=>bd.children.find(x=>x.name===q.name)
storage.glyph215??={}
const media=storage.glyph215
for(const q of changes){
 const el=findChild(q)
 if(!el || el.x!==bd.x+q.was.x || el.y!==bd.y+q.was.y || el.width!==q.was.w || el.height!==q.was.h)throw Error("Layer changed "+q.name)
 const oldImage=el.fills[0].fillImage.id
 if(oldImage!==q.was.image)throw Error("Source changed "+q.name)
 if(!media[q.hash])media[q.hash]=await penpot.uploadMediaData("Glyph · "+q.name,decode(q.b),"image/png")
 if(!media[q.hash])throw Error("Upload "+q.name)
}
if(penpot.currentPage.id!==p.id || penpot.currentFile.id!=="e7ca6b81-c0d3-8029-8008-fd87488aab8f")throw Error("Page changed")
for(const q of changes){
 const el=findChild(q)
 if(el.width!==q.w || el.height!==q.h)el.resize(q.w,q.h)
 el.x=bd.x+q.x
 el.y=bd.y+q.y
 el.fills=[{fillImage:media[q.hash],fillOpacity:1}]
}
return {id:bd.id,n:bd.children.length,name:bd.name,x:bd.x,y:bd.y,changed:changes.map(c=>c.name)}
