# Assemble cell.rs from its Rust halves and the four scripts, exactly as they are tested.
def raw(name, doc, path):
    t = open(path, encoding='utf-8').read().rstrip('\n') + '\n'
    assert '"#' not in t and t.isascii()
    return '\n%s\nconst %s: &str = r#"%s"#;\n' % (doc, name, t)
head = open('cell_head.rs', encoding='utf-8').read(); tail = open('cell_tail.rs', encoding='utf-8').read()
body = raw('GROW', '/// The tree: fibres, twigs, branchlets, roots and buds, all from one seed (standard Python only).', 'grow.py')
body += raw('BODY', "/// The body's outline, shared by the skin and the scene.", 'body.py')
body += raw('MESH', '/// The glass: a distance field of melted round cones, hollow in the body, as two quad meshes.', 'mesh.py')
body += raw('SCENE', '/// The Blender scene and its seven passes. It follows [`BODY`].', 'scene.py')
open('cell.rs', 'w', encoding='utf-8', newline='\n').write(head + body + tail)
