"""Увеличенная спектрограмма с линейной частотой: python zoom.py выход.png t0 t1 fmax имя..."""
import sys, os
from PIL import Image, ImageDraw
from synth import *
D = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../game/assets/audio"))
out, t0, t1, fm = sys.argv[1], float(sys.argv[2]), float(sys.argv[3]), float(sys.argv[4])
W, H = 760, 260
names = sys.argv[5:]
S = Image.new("RGB", (W * 2 + 8, (H + 4) * ((len(names) + 1) // 2)))
for k, n in enumerate(names):
    x = decode(f"{D}/{n}.mp3").mean(0)[N(t0):N(t1)]
    w = 1024 if fm > 3000 else 2048
    y = np.pad(x, w // 2)
    i = np.linspace(0, len(x) - 1, W).astype(int)
    G = np.abs(rfft(y[i[:, None] + np.arange(w)] * np.hanning(w), 4096, axis=1)) / (w / 4)
    b = np.linspace(0, fm / SR * 4096, H).astype(int)
    d = np.clip((20 * np.log10(G[:, b] + 1e-9) + 75) / 65, 0, 1).T[::-1]
    im = Image.fromarray((np.stack([d ** .8, d ** 1.8, d ** 4], -1) * 255).astype(np.uint8))
    ImageDraw.Draw(im).text((4, 2), n, fill=(120, 255, 160))
    S.paste(im, ((k % 2) * (W + 4), k // 2 * (H + 4)))
S.save(out)
