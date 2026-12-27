// R8 instrument board. Reuse the R7 masks, state conventions and live layout.
// Run locally beside the reference copy. No game or source tree writes.
import { readFileSync, writeFileSync, mkdirSync, existsSync } from 'node:fs'
import { join } from 'node:path'
const [out,logoPath] = process.argv.slice(2)
if (!out || !logoPath || existsSync(out)) throw Error('supply a new proof directory')
mkdirSync(out, {recursive:true})
const badge = readFileSync(logoPath).toString('base64')
const embedLogo = process.argv.includes('--embed')
const f2 = (n) => (+n).toFixed(2);
const G = {
  '0': ['01110', '10001', '10001', '10001', '10001', '10001', '01110'],
  '1': ['00100', '01100', '10100', '00100', '00100', '00100', '11111'],
  '2': ['01110', '10001', '00001', '00010', '00100', '01000', '11111'],
  '3': ['01110', '10001', '00001', '00110', '00001', '10001', '01110'],
  '4': ['00010', '00110', '01010', '10010', '11111', '00010', '00010'],
  '5': ['11111', '10000', '11110', '00001', '00001', '00001', '11110'],
  '6': ['00110', '01000', '10000', '11110', '10001', '10001', '01110'],
  '7': ['11111', '00001', '00010', '00100', '01000', '01000', '01000'],
  '8': ['01110', '10001', '10001', '01110', '10001', '10001', '01110'],
  '9': ['01110', '10001', '10001', '01111', '00001', '00010', '01100'],
  'N': ['10001', '11001', '10101', '10011', '10001', '10001', '10001'],
  'R': ['11110', '10001', '10001', '11110', '10100', '10010', '10001'],
  'F': ['11111','10000','10000','11110','10000','10000','10000'],
  'A': ['01110', '10001', '10001', '11111', '10001', '10001', '10001'],
  'W': ['10001', '10001', '10001', '10101', '10101', '10101', '01010'],
  'D': ['11100', '10010', '10001', '10001', '10001', '10010', '11100'],
  'P': ['11110', '10001', '10001', '11110', '10000', '10000', '10000'],
  'I': ['01110', '00100', '00100', '00100', '00100', '00100', '01110'],
  ' ': ['00000', '00000', '00000', '00000', '00000', '00000', '00000'],
};
const txt = (x, y, size, str, o = {}) => `<text x="${f2(x)}" y="${f2(y)}" font-family="Titillium Web" font-weight="${o.w || 600}" font-size="${size}" fill="${o.fill || '#747579'}" text-anchor="${o.anchor || 'middle'}"${o.ls ? ` letter-spacing="${o.ls}"` : ''}>${str}</text>`;


const C = { yellow:'#fac524', amber:'#ffaa00', red:'#ff2a14', ember:'#bf704a', brake:'#ff8734' }
let idle=800, max=8000, limit=7800, shift=7000
const rect=(x,y,w,h,fill,r=0,attr='')=>'<rect x="'+f2(x)+'" y="'+f2(y)+'" width="'+f2(w)+'" height="'+f2(h)+'" rx="'+r+'" fill="'+fill+'" '+attr+'/>'
const dot=(x,y,r,c,attr='')=>'<circle cx="'+f2(x)+'" cy="'+f2(y)+'" r="'+f2(r)+'" fill="'+c+'" '+attr+'/>'
const stroke=(d,c,w=1,o=1)=>'<path d="'+d+'" stroke="'+c+'" stroke-width="'+w+'" stroke-opacity="'+o+'" stroke-linecap="round" fill="none"/>'
const line=(x,y,u,v,c,w=1,o=1)=>stroke('M'+x+' '+y+'L'+u+' '+v,c,w,o)
const paint=n=>'url(#'+n+')'
const grad=(id,stops,xy='x1="0%" x2="0%" y1="0%" y2="100%"',type='linearGradient')=>'<'+type+' id="'+id+'" '+xy+'>'+stops.map(([n,c,a=1])=>'<stop offset="'+n+'" stop-color="'+c+'" stop-opacity="'+a+'"/>').join('')+'</'+type+'>'
const rad=(id,c,opacity=1)=>grad(id,[[0,c,opacity],[0.39,c,opacity*.62],[.7,c,opacity*.2],[1,c,0]],'','radialGradient')
const ref=(x,y,w,h,id)=>'<ellipse cx="'+x+'" cy="'+y+'" rx="'+w+'" ry="'+h+'" fill="'+paint(id)+'"/>'
const centres=[2081.5,2176.5,2271.5,2366.5]
const pitchX=12,pitchY=14,dieEdge=11.6
for(let k=0;k<centres.length;k++){
 if(k && centres[k]-centres[k-1]-4*pitchX-dieEdge<35)throw Error('less than 35 px between digits')
 if(centres[k]-2*pitchX-dieEdge/2<2051 || centres[k]+2*pitchX+dieEdge/2>2397)throw Error('die outside ceramic')
}
if(centres[0]+centres.at(-1)!==4448||1738+3*pitchY!==1780)throw Error('field centre')
const defs='<defs>'+
  grad('bezel',[[0,'#686b70'],[.035,'#404247'],[.19,'#25272b'],[.52,'#191b1e'],[.94,'#2b2e32'],[1,'#50545b']])+
  grad('inset',[[0,'#020203'],[.72,'#0f1013'],[1,'#4b4d52']])+
  grad('module',[[0,'#24262b'],[.42,'#191b1f'],[1,'#15171a']])+
  grad('rim',[[0,'#494650'],[.08,'#211c27'],[.52,'#130f17'],[.96,'#211d29'],[1,'#57515d']])+
  grad('floor',[[0,'#2d2733'],[.25,'#362d3c'],[.66,'#312938'],[1,'#29222f']],'x1="0" y1="0" x2="1" y2="0.9"')+
  grad('silicon',[[0,'#434c66'],[.2,'#5b6478'],[.53,'#465671'],[1,'#656c7d']],'x1="0" y1="0" x2="0.75" y2="1"')+
  grad('pad',[[0,'#745228'],[.20,'#968362'],[.40,'#a68e68'],[.52,'#8d775e'],[.83,'#7e6954'],[1,'#614624']],'x1=".15" y1="0" x2="1" y2=".1"')+
  grad('wire',[[0,'#654013'],[.26,'#977441'],[.48,'#b69464'],[.78,'#976f46'],[1,'#6d5436']],'x1="0" y1="0" x2="1" y2="0"')+
  grad('window',[[0,'#cad7e2',0],[.21,'#cad7e2',.026],[.23,'#f9fcff',.105],[.36,'#e8eff7',.042],[.48,'#f1f8ff',0],[1,'#eef7ff',0]],'x1="0" y1="0" x2="0.78" y2="1"')+
  grad('junction',[[0,'#ffad13'],[.22,'#ffeb4c'],[.33,'#fffa69'],[.52,'#fffa74'],[.66,'#fff861'],[.78,'#ffed4c'],[1,'#ffa107']])+
  grad('junctionAmber',[[0,'#ffa108'],[.21,'#ffd714'],[.33,'#ffee25'],[.52,'#fff52c'],[.66,'#ffee23'],[.79,'#ffd409'],[1,'#ffa207']])+
  grad('rowlight',[[0,'#ffbb33',0],[.21,'#ffcd51',.27],[.50,'#ffdf77',.91],[.79,'#ffcd51',.27],[1,'#ffbb33',0]])+
  grad('cell',[[0,'#101527'],[.44,'#1b2540'],[1,'#2c3049']])+
  grad('darkL',[[0,'#3e3e43'],[.28,'#2b2c30'],[.68,'#1c1d20'],[1,'#111216']])+
  grad('liveLens',[[0,'#d3b340',.46],[.48,'#d5ae49',.04],[.9,'#301305',.19],[1,'#351707',.32]])+
  grad('hotL',[[0,'#fffddb',.50],[.48,'#fbf6cf',.03],[.9,'#301305',.19],[1,'#351707',.32]])+
  grad('glass',[[0,'#ffcd4a',.06],[.4,'#1f1a1f',.035],[1,'#111118',.12]])+
  rad('flash','#fffcf0',.78)+rad('corona',C.yellow,.55)+rad('diffuse',C.amber,.49)+rad('red',C.red,.5)+
  '<pattern id="rows" width="3" height="3" patternUnits="userSpaceOnUse"><path d="M0 .4H3" stroke="#060507" stroke-opacity=".09" stroke-width=".6"/></pattern>'+
  '<pattern id="grain" width="9" height="11" patternUnits="userSpaceOnUse"><path stroke="#fff" stroke-opacity=".04" d="M0 2h1m3 1h1m-1 6h1M6 7h2M2 5h1"/></pattern>'+
  '<clipPath id="gear-window">'+rect(1820,1608,200,272,'white',3)+'</clipPath><clipPath id="package">'+rect(2050,1713,348,134,'white',3)+'</clipPath>'+
  '</defs>'
function pigment(c,k){
 const encode=x=>Math.round(255*(x<=.0031308?12.92*x:1.055*Math.pow(x,1/2.4)-.055))
 return '#'+[1,3,5].map(i=>{let a=parseInt(c.slice(i,i+2),16)/255;return encode((a<=.04045?a/12.92:((a+.055)/1.055)**2.4)*k).toString(16).padStart(2,'0')}).join('')
}
function gear(st) {
 let frame=rect(1812,1600,216,288,paint('bezel'),6)+rect(1814,1602,212,284,paint('inset'),5)+rect(1818,1606,204,276,'#0c0c0e',4)+rect(1820,1608,200,272,'#090a0c',3)
 let inner=rect(1842,1636,156,216,'#020204',2)+rect(1845,1639,150,210,paint('module'),1)+rect(1845,1639,150,210,paint('grain'),1)
 let halo='',light='',off=''
 for(let y=0;y<7;y++)for(let x=0;x<5;x++) {
  let a=1860+x*30,b=1654+y*30
  if(G[st.gear][y][x]==='1'){
   halo+=dot(a,b,27,paint(st.ink===C.amber?'diffuse':'corona'))
   light+=dot(a,b,12,st.ink)+dot(a,b,11.8,paint('flash'))+dot(a,b,7.05,'#fff5c2','opacity=".74"')
  } else off+=dot(a,b,12,'#393b40')
 }
 let lid=rect(1820,1608,200,272,paint('rows'))+rect(1820,1608,200,272,paint('window'))
 let edge=st.cue && st.rpm>=shift?rect(1819.5,1607.5,201,273,'none',4,'stroke="'+C.red+'" stroke-width="3"'):''
 return {bezel:frame+inner+off,gearHalo:halo,gear:light,gearLid:lid,shiftRim:edge}
}
function speedPackage(st) {
 const X=centres, code=st.speed===null?'    ':String(st.speed).padStart(4,' ')
 let body=rect(2036,1700,376,160,paint('rim'),6)+rect(2038,1702,372,156,'#0c0a0f',4)+rect(2044,1708,360,144,'#121015',3)+rect(2049,1712,350,136,paint('inset'),3)+rect(2051,1715,346,130,paint('floor'),2)+rect(2051,1715,346,130,paint('grain'),2)
 let routing='', chips='',wire='',glass=''
 const glow=[],dies=[],off=[]
 for(let i=0;i<4;i++){
  const cx=X[i], digit=G[code[i]]
  for(let c=0;c<5;c++){
   const x=cx+(c-2)*pitchX, jx=x+(i%2?1:-1)*1.5
   routing+=rect(jx-3.15,1718.4,6.3,9.5,paint('pad'),.7)+rect(jx-3.15,1832.1,6.3,9.5,paint('pad'),.7)
   wire+=line(x,1728,x,1832,'#9f8456',.4,.36)
   for(let r=0;r<7;r++){
    const y=1738+r*pitchY, on=digit[r][c]==='1'
    if(c===0) routing+=rect(cx-29,y-4.5,58,9,'#624733',1)+line(cx-28,y-4.2,cx+28,y-4.2,'#9b7d51',.68,.63)
    if(on){
     glow.push(ref(x,y,12.0,11.8,st.ink===C.amber?'diffuse':'corona'))
     if(c<4&&digit[r][c+1]==='1')glow.push(rect(x,y-5.1,12,10.2,paint('rowlight')))
     const hot=paint(st.ink===C.amber?'junctionAmber':'junction'),pad=st.ink===C.amber?'#d78a0d':'#cb950a'
     dies.push(rect(x-dieEdge/2,y-dieEdge/2,dieEdge,dieEdge,st.ink,1.1)+rect(x-5.1,y-5.35,10.2,10.7,hot,.95)+rect(x-1.6,y-1.6,3.2,3.2,pad,.6)+line(x-.55,y+1.3,x+1.4,y+1.3,'#ffed9f',.40,.50))
    } else {
     off.push(rect(x-5.15,y-5.15,10.3,10.3,paint('cell'),.58)+rect(x-1.6,y-1.6,3.2,3.2,'#6b5842',.3))
    }
    if(r<6) wire+=stroke('M'+x+' '+(y+1.35)+'q1.3 5.9 0 11.3','#a18756',.54,on?.52:.59)
   }
  }
 }
 for(let x of [2129,2319]){
  chips+=rect(x-10.4,1748,21.6,66,'#211d26',.7)+rect(x-9.7,1747.7,19.4,64.6,paint('silicon'),.8)
  for(let i=0;i<12;i++){
   let y=1751.8+5*i
   chips+=rect(x-6.3,y,12.6,3.8,i%3===0?'#525459':'#585963',.3)+line(x-4.3,y+.4,x+4.7,y+.4,'#a79c8b',.4,.62)+rect(x-2,y+1,3,1.8,'#6a625e')
  }
  for(let d of [-1,1])for(let j=0;j<7;j++){
   const Y=1738+14*j, y=1753.7+8.8*j,b=x+d*8.35,e=x+d*17.5
   chips+=rect(b-1.15,y-1,2.3,2,'#9c865e',.18)
   wire+=stroke('M'+b+' '+y+'Q'+(x+15.4*d)+' '+(y-1)+' '+e+' '+Y,paint('wire'),.92)
  }
  for(let d of [-1,1])for(let j=0;j<5;j++){
   const sx=x-6+3*j,ex=x+(j-2)*6.6,ey=1780+56*d
   routing+=rect(ex-2.1,ey-3.7,4.2,7.4,paint('pad'),.35)
   wire+=stroke('M'+sx+' '+(1780+d*31)+'Q'+sx+' '+(1780+d*40)+' '+ex+' '+ey,'#b08c51',.78,.84)
  }
 }
 glass=rect(2050,1713,348,134,paint('window'),2)+line(2053,1713.5,2393,1713.5,'#757b83',.78,.74)+line(2051,1846,2396,1846,'#81777c',.6,.62)
 return {ceramic:body,gold:'<g opacity=".98">'+routing+'</g>',drivers:chips,unlit:off.join(''),wires:'<g opacity=".89">'+wire+'</g>',rowLight:'<g clip-path="url(#package)">'+glow.join('')+'</g>',digits:dies.join(''),lid:glass,unit:txt(2224,1898,34,st.unit||'mph',{fill:'#727373',w:900,ls:2})}
}
// Print cut to the space on each enclosure. Scale about the baseline anchor.
const plateText=(x,y,size,width,s,o={})=>'<g transform="translate('+x+' '+y+') scale('+width+' 1)">'+txt(0,0,size,s,{w:900,fill:'#737373',ls:.72,...o})+'</g>'
function bar(st){
 let housing=rect(1330,1922,1180,70,paint('bezel'),3)+rect(1332,1924,1176,66,'#121214',2)+rect(1330,1994,1180,22,'#141416',2)
 let off='',lights='',cue='',legends='',brake=''
 const col=v=>Math.max(0,Math.min(64,Math.round((v-idle)/(max-idle)*64)))
 const count=st.speed===null?0:Math.max(1,col(st.rpm)),red=st.cue?col(shift):65,armed=st.cue&&st.rpm>=shift
 for(let k=0;k<64;k++){
  let x=1346+18*k
  if(k%8===0&&k>0)housing+=line(x-9,1925,x-9,1990,'#060609',2)
  for(let y of [1942,1960,1978]){
   let hit=st.rpm>=limit&&k>=62&&y===1960, redLit=armed&&k>=red
   if(hit) {
    cue+=st.on?dot(x,y,10,paint('flash'))+dot(x,y,7,'#fff9eb')+dot(x,y,5,'#ffffff'):dot(x,y,7,'#a74c27')+dot(x,y,4.3,'#af7754')
   } else if(redLit||k<count){
    const c=redLit?C.red:st.ink
    const power=redLit||k>=count-2?1:(st.peak!=null&&k>col(st.peak)?.35:.55)
    // Use the same hue all the way to the edge. The white reflection and
    // the lens core also stay below the live-reading limit until shift.
    const base=st.ink===C.amber?.5001:.6079
    const drive=armed?power:Math.min(power,.46/base)
    lights+=dot(x,y,7,pigment(c,drive))+dot(x,y,7,paint(armed?'hotL':'liveLens'))+dot(x-1.3,y-3.4,1.95,armed?'#ffffe2':'#d0ad45','opacity=".37"')
    if(power===1)lights+=dot(x,y,4.2,armed?(redLit?'#ff8060':'#ffefbd'):'#d6b44a')
   } else off+=dot(x,y,7,k>=red?'#461414':paint('darkL'))
  }
  brake+=dot(x,2005,7,k<Math.round(64*st.brake)?C.brake:paint('darkL'))
 }
 legends+=plateText(1318,2016,32,.94,'BRK',{anchor:'end'})+plateText(1318,2058,28,.80,'×1000 rpm',{anchor:'end'})
 for(let n=1;n<=8;n++)legends+=txt(Math.min(2491,1346+18*col(n*1000)),2064,46,String(n),{w:900,fill:st.cue&&n*1000>=shift?'#ba5148':'#737373'})
 return {barHousing:housing,offCells:off,rpm:lights,brake,limiter:cue,legends}
}
function learn(st) {
 const v=st.review
 const lit=st.ink===C.amber ? .5001 : .6079
 const ink=l=>pigment(st.ink,l/lit)
 let bars='',keys='',turbo=''
 const warm='#9f6d29'
 const pt=(n,h,r,c,attrs='')=>dot(1250+n*8,1824-h*8,r,c,attrs)
 for(let i=0;i<64;i++){
   const [height,tq]=v?.curve[i]||[0,0]
   if(!height){bars+=pt(i,0,1.4,'#3f3f3f');continue}
   for(let j=0;j<height;j++)bars+=pt(i,j,3,ink(j===height-1 ? .16 : .28))
   if(tq>0)bars+=pt(i,tq,2.6,'none','stroke="'+warm+'" stroke-width="1.4"')
 }
 if(v?.peak>=0){
  let h=v.curve[v.peak][0]
  for(let k=-1;k<=1;k++)if(v.peak+k>=0&&v.peak+k<64)bars+=pt(v.peak+k,h+(k===0?2:1),3,ink(.16))
  if(v.hot>=0)for(let a=0;a<2;a++)for(let b=0;b<2;b++)bars+=pt(Math.min(63,v.hot+a),v.row+b,3.2,ink(.45))
 }
 if(st.boostSeen){
   turbo+=plateText(1223,1681,32,.69,'BST')
   for(let k=0;k<9;k++)turbo+=dot(1224,1832-16.5*k,5,k<Math.round(st.boost*9)?ink(lit*.8):'#35343a')
 }
 keys+=dot(1256,1863,5.7,ink(.16))+plateText(1274,1875,33,.92,'POWER',{anchor:'start'})
 keys+=dot(1395,1863,5.4,'none','stroke="'+warm+'" stroke-width="2.4"')+plateText(1413,1875,33,.91,'TORQUE',{anchor:'start'})
 keys+=plateText(1793,1875,29,.81,v?.filled?'LEARNED CURVE':'AWAITING FIRST RUN',{anchor:'end'})
 return {curve:bars,dynoKey:keys,boost:turbo}
}
function sides(st){
 let logo=!embedLogo?'':'<image x="2445" y="1597" width="166" height="76" preserveAspectRatio="xMidYMid meet" xlink:href="data:image/png;base64,'+badge+'" opacity=".55"/>'
 let drive=plateText(2432,1712,32,1,'DRIVE',{anchor:'start'})

 for(let c=0;c<3;c++)for(let j=0;j<7;j++)for(let a=0;a<5;a++){
  const on=G[st.drive[c]][j][a]==='1'
  const xx=2432.225+c*66+11*a,yy=1724.25+12*j
  drive+=rect(xx,yy,10.55,11.5,on&&st.speed!==null?pigment(st.ink,(st.fresh ? .40 : .17)/(st.ink===C.amber ? .5001 : .6079)):'#0a0a0d',.8)
  if(on&&st.speed!==null)drive+=rect(xx+.2,yy+.25,10.15,11,paint('hotL'),1,'opacity=".45"')
 }
 return {...learn(st),badge:logo,drive}
}
const sequence=[
 ['01_rest','N',0,800,0,0],
 ['02_mid_cruise','4',118,4300,.32,0],
 ['03_build_up','3',99,5610,.58,0],
 ['03b_last_before','5',201,6999,.78,0],
 ['04_shift','5',201,7000,.78,0],
 ['05_limiter','5',214,7850,.78,0,true],
 ['05b_limiter_off','5',214,7850,.78,0,false],
 ['06_drift','3',96,6400,0,.7],
 ['07_eighth','8',188,4990,.3,0],
 ['08_no_cue','4',118,7300,.3,0],
 ['09_unlit',' ',null,800,0,0]
]
// Four pixels move as one group. This leaves 12 px clear of the gear
// mould and 16 px to DRIVE. Keep every die and pad in local coordinates.
const speedLayers = new Set(['ceramic','gold','drivers','unlit','wires','rowLight','digits','lid','unit'])
function wrap(parts) {
 return '<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="3840" height="2160" viewBox="0 0 3840 2160">'+defs+'<rect width="3840" height="2160" fill="#000"/>'+Object.entries(parts).map(([k,v])=>'<g id="layer_'+k+'"'+(speedLayers.has(k)?' transform="translate(4 0)"':'')+'>'+v+'</g>').join('')+'</svg>'
}
const ledger=[]
for(let tint of ['yellow','amber']) for(let [name,gearVal,speed,rpm,boost,brake,on] of sequence) {
 const st={ink:C[tint],gear:gearVal,speed,rpm,boost,brake,on,cue:!name.includes('no_cue'),boostSeen:boost>0,drive:'AWD',fresh:name==='01_rest',unit:name==='07_eighth'?'km/h':'mph'}
 const layers={...gear(st),...speedPackage(st),...bar(st),...sides(st)}
 const file=tint+'_'+name
 writeFileSync(join(out,file+'.svg'),wrap(layers))
 ledger.push({file,...st,layers:Object.keys(layers)})
}
const seqPath=join(out,'..','sequence.ndjson')
const rv=JSON.parse('['+readFileSync(seqPath,'utf8').trim().split(/\r?\n/).join(',')+']')
if(rv.length!==60 || rv[41].filled!==51)throw Error('review data')
idle=900;max=8700;limit=8656.5;shift=8439
for(const i of [0,18,22,44,45,59]){
 const v=rv[i],st={ink:C.yellow,gear:v.gear===11?'N':String(v.gear),speed:Math.round(v.mph),rpm:v.rpm,boost:Math.min(1,Math.max(0,v.boostPsi/22)),boostSeen:rv.slice(0,i+1).some(x=>x.boostPsi>.5),brake:0,on:false,cue:true,drive:'FWD',fresh:true,unit:'mph',review:v}
 const file='review_'+String(i).padStart(2,'0'),layers={...gear(st),...speedPackage(st),...bar(st),...sides(st)}
 writeFileSync(join(out,file+'.svg'),wrap(layers))
 ledger.push({file,...st,layers:Object.keys(layers)})
}
writeFileSync(join(out,'states.json'),JSON.stringify(ledger,null,2)+'\n')
