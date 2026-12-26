"""Hands the board files to the Penpot plugin: text as it is, pictures as base64. 127.0.0.1 only."""
import base64, http.server, json, os, sys
import xml.etree.ElementTree as ET
ROOT = 'D:/FH6/dashes/mclaren_slim_display/boards/v4/penpot/'


def tidy(b):
    """One name per top-level element: a group used to count once for each thing inside it."""
    d = json.loads(b)
    for l in d['layers']:
        if l['kind'] != 'svg' or l.get('tidy'):
            continue
        kids = [k for k in ET.fromstring(l['svg']) if not k.tag.endswith('defs')][1:]
        out, i = [], 0
        for k in kids:
            n = sum(1 for _ in k.iter())
            out.append(l['names'][i] if i < len(l['names']) else 'mark'); i += n
        l['names'] = out
    return json.dumps(d, ensure_ascii=False).encode('utf-8')


class H(http.server.BaseHTTPRequestHandler):
    def _cors(self, code, n):
        self.send_response(code)
        self.send_header('Access-Control-Allow-Origin', '*'); self.send_header('Access-Control-Allow-Headers', '*')
        self.send_header('Access-Control-Allow-Private-Network', 'true'); self.send_header('Content-Type', 'text/plain; charset=utf-8')
        self.send_header('Content-Length', str(n)); self.end_headers()

    def do_OPTIONS(self):
        self._cors(204, 0)

    def do_GET(self):
        p = os.path.normpath(os.path.join(ROOT, self.path.split('?')[0].lstrip('/')))
        if not p.startswith(os.path.normpath(ROOT)) or not os.path.isfile(p):
            return self._cors(404, 0)
        b = open(p, 'rb').read()
        if p.endswith('.png'):
            b = base64.b64encode(b)
        elif p.endswith('.json'):
            b = tidy(b)
        self._cors(200, len(b)); self.wfile.write(b)

    def do_POST(self):
        n = int(self.headers.get('Content-Length', 0)); b = self.rfile.read(n)
        p = os.path.normpath(os.path.join(ROOT, 'export', os.path.basename(self.path)))
        os.makedirs(os.path.dirname(p), exist_ok=True)
        open(p, 'wb').write(base64.b64decode(b)); self._cors(200, 2); self.wfile.write(b'ok')

    def log_message(self, *a):
        pass


http.server.ThreadingHTTPServer(('127.0.0.1', 8973), H).serve_forever()
