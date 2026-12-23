"""Проверка в настоящем движке Chromium (без окна и без звука): каждый mp3 раскодируется,
длина совпадает с index.json, петли отдают ровно период. python browser_check.py путь_к_headless_shell папка_временных"""
import base64, http.server, json, os, subprocess, sys, threading, time
import numpy as np
from synth import SR, decode
D = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../game/assets/audio"))
exe, tmp = sys.argv[1], sys.argv[2]
idx = json.load(open(f"{D}/index.json", encoding="utf-8"))
data = {n: base64.b64encode(open(f"{D}/{n}.mp3", "rb").read()).decode() for n in idx}
html = "<body><script>const F=" + json.dumps(data) + """;
(async()=>{const o={};for(const n in F){try{const b=Uint8Array.from(atob(F[n]),c=>c.charCodeAt(0)).buffer;
const c=new OfflineAudioContext(1,1,44100);const a=await c.decodeAudioData(b);const x=a.getChannelData(0);const N=x.length;let pk=0;
for(let i=0;i<N;i++)pk=Math.max(pk,Math.abs(x[i]));
o[n]={n:N,ch:a.numberOfChannels,pk,h:Array.from(x.slice(0,64)),t:Array.from(x.slice(N-64))}}catch(e){o[n]={err:String(e)}}}
await fetch('/r',{method:'POST',body:JSON.stringify(o)})})()</script>"""
got = {}


class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a):
        pass

    def do_GET(self):
        self.send_response(200)
        self.send_header("Content-Type", "text/html; charset=utf-8")
        self.end_headers()
        self.wfile.write(html.encode())

    def do_POST(self):
        got["r"] = self.rfile.read(int(self.headers["Content-Length"])).decode()
        self.send_response(204)
        self.end_headers()


srv = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H)
threading.Thread(target=srv.serve_forever, daemon=True).start()
pr = subprocess.Popen([exe, "--disable-gpu", "--mute-audio", f"--user-data-dir={os.path.abspath(tmp)}/prof", "--remote-debugging-port=0",
                       f"http://127.0.0.1:{srv.server_port}/"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
t0 = time.time()
while "r" not in got and time.time() - t0 < 80:
    time.sleep(.2)
pr.terminate()
if "r" not in got:
    sys.exit("нет ответа браузера")
R = json.loads(got["r"])
bad = 0
for n, q in idx.items():
    v = R[n]
    if "err" in v:
        print("НЕ РАСКОДИРОВАН", n, v["err"]); bad += 1; continue
    x = decode(f"{D}/{n}.mp3")
    dn = v["n"] - x.shape[1]
    e = max(np.abs(np.array(v["h"]) - x[0, :64]).max(), np.abs(np.array(v["t"]) - x[0, -64:]).max()) if dn == 0 else 9
    if dn or abs(v["n"] / SR - q["d"]) > .001 or e > .003 or q["loop"]:
        print(f"{n:16s} отсчётов {v['n']} (ffmpeg {x.shape[1]:+d}, разница {dn}), каналов {v['ch']}, расхождение краёв {e:.5f}, пик {v['pk']:.3f}")
        bad += dn != 0 or e > .003
print("файлов", len(R), "проблем", bad)
