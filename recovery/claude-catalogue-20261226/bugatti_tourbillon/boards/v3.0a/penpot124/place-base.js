const p=penpot.currentFile.pages.find(s=>s.id==='1f56c9c2-6544-80e9-8009-07e252a738b7');if(!p||!p.name.includes('BugattiTourbillon'))throw Error('Tourbillon page missing');if(penpot.currentPage.id!==p.id)await penpot.openPage(p);if(penpot.currentPage.id!==p.id)throw Error('Page changed');
const sheet=/**PLACEMENT**/;
const pics=/**PICTURES**/;
const decode=(s)=>{const map="ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";s=s.replace(/=+$/,"");let buf=new Uint8Array(Math.floor(s.length*3/4));let lookup=new Uint8Array(128);for(let i=0;i<64;i++)lookup[map.charCodeAt(i)]=i;let pos=0;for(let i=0;i<s.length;i+=4){let v=(lookup[s.charCodeAt(i)]<<18)|(lookup[s.charCodeAt(i+1)]<<12)|((lookup[s.charCodeAt(i+2)]||0)<<6)|(lookup[s.charCodeAt(i+3)]||0);buf[pos++]=v>>16;if(pos<buf.length)buf[pos++]=v>>8;if(pos<buf.length)buf[pos++]=v}return buf};
const all=penpot.root.children;
let bd=all.find(s=>s.name===sheet.title);
if(bd&&(bd.x!==sheet.x||bd.y!==sheet.y||bd.width!==1440||bd.height!==560))throw Error('Position differs');
if(!bd && all.some(s=>s.x<sheet.x+1440&&s.y<sheet.y+560&&s.x+s.width>sheet.x&&s.y+s.height>sheet.y))throw Error('Canvas conflict');
storage.tourbillon124??={};
const media=storage.tourbillon124;
for(const pic of pics){
 if(media[pic.hash] || bd?.children.some(s=>s.name===pic.name))continue;
 media[pic.hash]=await penpot.uploadMediaData('Tourbillon · '+pic.name,decode(pic.b),'image/png');
 if(!media[pic.hash])throw Error('Media '+pic.name)
}
if(penpot.currentPage.id!==p.id)throw Error('Page changed');
if(!bd){bd=penpot.createBoard();bd.name=sheet.title;bd.resize(1440,560);bd.x=sheet.x;bd.y=sheet.y;bd.clipContent=true;bd.fills=[{fillColor:'#000000',fillOpacity:1}];}
for(const pic of pics){
 if(bd.children.some(s=>s.name===pic.name))continue;
 const el=penpot.createRectangle();el.name=pic.name;el.resize(pic.w,pic.h);el.x=sheet.x+pic.x;el.y=sheet.y+pic.y;el.fills=[{fillImage:media[pic.hash],fillOpacity:1}];el.strokes=[];bd.appendChild(el)
}
return {id:bd.id,n:bd.children.length,name:bd.name,x:bd.x,y:bd.y};
