// Study the actual variable Saira outlines with the same parser used by the renderer.
use std::{env,fs,fmt::Write};
use ttf_parser::{Face,OutlineBuilder,Tag};
#[derive(Default)]
struct Glyph(String);
impl OutlineBuilder for Glyph {
 fn move_to(&mut self,x:f32,y:f32){write!(self.0,"M{x},{y}").unwrap()}
 fn line_to(&mut self,x:f32,y:f32){write!(self.0,"L{x},{y}").unwrap()}
 fn quad_to(&mut self,u:f32,v:f32,x:f32,y:f32){write!(self.0,"Q{u},{v} {x},{y}").unwrap()}
 fn curve_to(&mut self,a:f32,b:f32,c:f32,d:f32,x:f32,y:f32){write!(self.0,"C{a},{b} {c},{d} {x},{y}").unwrap()}
 fn close(&mut self){self.0.push('Z')}
}
fn main(){
 let fonts=std::path::PathBuf::from(env::args().nth(1).unwrap());
 for (label,weight,file) in [("Saira",600,"saira/Saira[wdth,wght].ttf"),("Saira",700,"saira/Saira[wdth,wght].ttf"),("Saira",800,"saira/Saira[wdth,wght].ttf"),("Condensed",800,"saira-condensed/SairaCondensed-ExtraBold.ttf")] {
   let data=fs::read(fonts.join(file)).unwrap();
   let mut face=Face::parse(&data,0).unwrap();
   if label=="Saira" {
      assert!(face.set_variation(Tag::from_bytes(b"wght"),weight as f32).is_some());
   }
   for glyph in "0123456789NRMPHKmkph/i".chars(){
      let id=face.glyph_index(glyph).unwrap(); let mut path=Glyph::default();
      let rect=face.outline_glyph(id,&mut path).unwrap();
      println!("{label}\t{weight}\t{glyph}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",face.units_per_em(),face.capital_height().unwrap(),face.glyph_hor_advance(id).unwrap(),rect.x_min,rect.y_min,rect.x_max,rect.y_max,path.0);
   }
 }
}
