"""A small web server on this PC that stands in for a real one, with the mistakes that real ones make.
Usage: server.py <folder with files> [<port>] [<certificate.pem>]. An emulated Amiga reaches this PC as 10.0.2.2.
/<file>, /moved/<file> (a redirect), /chunked/<file>, /cut/<file> (stops half way), /slow/<file>, /hang/<file>, /loop, others 404."""
import http.server, os, ssl, sys, time
folder, port = os.path.abspath(sys.argv[1]), int((sys.argv[2:] or [8089])[0])

class Answer(http.server.BaseHTTPRequestHandler):
    protocol_version = 'HTTP/1.1'
    def do_GET(self):
        how, _, name = self.path.strip('/').rpartition('/')
        f = os.path.join(folder, os.path.basename(name))
        if name == 'loop' or how == 'moved':
            self.send_response(302); self.send_header('Location', '/loop' if name == 'loop' else '/' + name); self.send_header('Content-Length', '0'); self.end_headers(); return
        if how == 'hang': time.sleep(60); return
        if not os.path.isfile(f): self.send_error(404); return
        data = open(f, 'rb').read()
        self.send_response(200)
        self.send_header(*(('Transfer-Encoding', 'chunked') if how == 'chunked' else ('Content-Length', str(len(data)))))
        self.end_headers()
        if how == 'chunked':
            for i in range(0, len(data), 5000): p = data[i:i + 5000]; self.wfile.write(b'%x\r\n' % len(p) + p + b'\r\n')
            self.wfile.write(b'0\r\n\r\n')
        elif how == 'cut': self.wfile.write(data[:len(data) // 2]); self.close_connection = True
        elif how == 'slow':
            for i in range(0, len(data), max(1, len(data) // 20)): self.wfile.write(data[i:i + max(1, len(data) // 20)]); self.wfile.flush(); time.sleep(1)
        else: self.wfile.write(data)

if __name__ == '__main__':
    s = http.server.ThreadingHTTPServer(('127.0.0.1', port), Answer)
    if sys.argv[3:]:
        c = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER); c.load_cert_chain(sys.argv[3]); s.socket = c.wrap_socket(s.socket, server_side=True)
    print('ready', flush=True); s.serve_forever()
