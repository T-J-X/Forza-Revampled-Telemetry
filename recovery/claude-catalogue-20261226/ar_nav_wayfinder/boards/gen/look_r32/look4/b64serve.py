# Serves the board's pictures to the Penpot plugin on this PC only: /name.b64 as base64 text, /name.json as is.
import base64, http.server, os, sys
R = 'D:/FH6/dashes/ar_nav_wayfinder/boards/R3.2/'
class _OK(dict):
    def __contains__(s, f): return f in {q for d in (R, R + 'bare/') for q in os.listdir(d)}
    def __getitem__(s, f): return next(d for d in (R, R + 'bare/') if f in os.listdir(d))
OK = _OK()
class H(http.server.BaseHTTPRequestHandler):
    def h(self, code, n=0):
        self.send_response(code); self.send_header('Access-Control-Allow-Origin', '*'); self.send_header('Access-Control-Allow-Private-Network', 'true')
        self.send_header('Access-Control-Allow-Headers', '*'); self.send_header('Content-Type', 'text/plain; charset=utf-8'); self.send_header('Content-Length', str(n)); self.end_headers()
    def do_OPTIONS(self): self.h(204)
    def do_GET(self):
        n = self.path.split('?')[0].strip('/'); f = n[:-4] if n.endswith('.b64') else n
        if f not in OK: return self.h(404)
        b = open(OK[f] + f, 'rb').read(); b = base64.b64encode(b) if n.endswith('.b64') else b
        self.h(200, len(b)); self.wfile.write(b)
    def do_POST(self):
        n = ''.join(c for c in self.path.strip('/') if c.isalnum() or c in '_-.'); b = self.rfile.read(int(self.headers['Content-Length']))
        open('C:/Users/Terry/AppData/Local/Temp/claude/s/776217762353/scratchpad/pp_' + n, 'wb').write(base64.b64decode(b)); self.h(200, 2); self.wfile.write(b'ok')
    def log_message(self, *a): pass
http.server.ThreadingHTTPServer(('127.0.0.1', 4977), H).serve_forever()
