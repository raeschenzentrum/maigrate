"""Speicher der GPU als JSON, für die Kopfleiste von mAIgrate.

Ollama meldet auf AMD-GPUs mit gemeinsamem Speicher (z. B. Strix Halo) zu wenig Speicher für
das geladene Modell. Der echte Wert steht nur im Kernel unter /sys/class/drm. Dieser Dienst
liest ihn und gibt ihn unter http://<server>:11435/ aus. Er liest nur, ohne Abhängigkeiten.

Start auf dem LLM-Server als Docker-Container, /sys nur lesend eingebunden:

    docker run -d --name gpu-speicher --restart unless-stopped -p 11435:11435 \
      -v /sys:/host/sys:ro -v /root/gpu_speicher.py:/gpu_speicher.py:ro \
      python:3-alpine python /gpu_speicher.py

Ohne Docker geht auch `python3 gpu_speicher.py /sys`.
"""

import glob
import json
import os
import sys
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

# ---------------------------------------------------------------- DEF
PORT = 11435
SYS = sys.argv[1] if len(sys.argv) > 1 else "/host/sys"  # eingebundenes /sys
# ---------------------------------------------------------------- Ende DEF


def zahl(pfad):
    try:
        with open(pfad) as f:
            return int(f.read().strip())
    except (OSError, ValueError):
        return None


def karten():
    out = []
    for d in sorted(glob.glob(os.path.join(SYS, "class/drm/card[0-9]*/device"))):
        werte = {k: zahl(os.path.join(d, f"mem_info_{k}")) for k in ("vram_used", "vram_total", "gtt_used", "gtt_total")}
        if werte["vram_total"] is None:
            continue
        out.append({
            "karte": d.split("/")[-2],
            "vram_belegt": werte["vram_used"],
            "vram_gesamt": werte["vram_total"],
            "gtt_belegt": werte["gtt_used"],
            "gtt_gesamt": werte["gtt_total"],
        })
    return out


class Antwort(BaseHTTPRequestHandler):
    def do_GET(self):
        body = json.dumps({"karten": karten()}).encode()
        self.send_response(200)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def log_message(self, *args):
        pass


if __name__ == "__main__":
    print(f"GPU-Speicher aus {SYS} auf Port {PORT}", flush=True)
    ThreadingHTTPServer(("0.0.0.0", PORT), Antwort).serve_forever()
