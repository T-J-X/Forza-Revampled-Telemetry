# serve.py <dir>: GET files from <dir>, POST base64 to <dir>/in_<name>; 127.0.0.1:8765 only, for the Penpot plugin
import base64, http.server, os, sys, mimetypes
D = sys.argv[1]
class H(http.server.BaseHTTPRequestHandler):
    def _h(self, c, t='text/plain'):
        self.send_response(c); self.send_header('Access-Control-Allow-Origin', '*'); self.send_header('Access-Control-Allow-Methods', 'GET, POST, OPTIONS'); self.send_header('Access-Control-Allow-Headers', '*'); self.send_header('Access-Control-Allow-Private-Network', 'true'); self.send_header('Content-Type', t); self.end_headers()
    def do_OPTIONS(self): self._h(204)
    def do_GET(self):
        p = os.path.join(D, os.path.basename(self.path.split('?')[0]))
        if not os.path.isfile(p): return self._h(404)
        self._h(200, mimetypes.guess_type(p)[0] or 'application/octet-stream'); self.wfile.write(open(p, 'rb').read())
    def do_POST(self):
        n = int(self.headers.get('Content-Length', 0)); open(os.path.join(D, 'in_' + os.path.basename(self.path.strip('/'))), 'wb').write(base64.b64decode(self.rfile.read(n))); self._h(200); self.wfile.write(b'ok')
    def log_message(self, *a): pass
http.server.ThreadingHTTPServer(('127.0.0.1', 8765), H).serve_forever()
