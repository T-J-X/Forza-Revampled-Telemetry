# body.py -> tools/asset-forge/src/recipes/tread_seismograph/scene.rs (look-dev parts left out)
import re, pathlib
WT=pathlib.Path(r'C:\Users\Terry\Documents\FOV and Dash digtal clusters\.claude\worktrees\dash-tread-seismograph-82d52e')
s=pathlib.Path('body.py').read_text(encoding='utf-8')
s=re.sub(r'(?m)^[ \t]*# <look-dev>\n(?:.*\n)*?[ \t]*# </look-dev>\n','',s)
assert 'look-dev' not in s and '"#' not in s and 'groups_exr' not in s
out='''//! The Blender scene of TreadSeismograph's hardware, as the recipe's own bpy text (a Rust string
//! constant, AGENTS.md rule 11). It runs after the hero library's materials
//! ([`crate::hero::bpy::HERO`] up to its scene) and reads the parameters [`super::params`] writes.

/// Four recorders in two rows, their pens, the rpm rail with its stylus and the limiter stop, lit
/// as one assembly in the dash's own perspective.
pub const SCENE: &str = r#"
'''+s.rstrip('\n')+'''
"#;
'''
d=WT/'tools/asset-forge/src/recipes/tread_seismograph'; d.mkdir(exist_ok=True)
(d/'scene.rs').write_text(out,encoding='utf-8',newline='\n'); print(len(out), out.count('\n'))
