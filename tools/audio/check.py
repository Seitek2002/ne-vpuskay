"""Измерения готовых mp3: уровни, постоянная составляющая, октавные полосы, атака, шов петель.
python check.py [маска ...]"""
import fnmatch, json, os, sys
from synth import *

D = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../game/assets/audio"))
idx = json.load(open(f"{D}/index.json", encoding="utf-8"))
m = sys.argv[1:]
OCT = [31, 63, 125, 250, 500, 1000, 2000, 4000, 8000, 16000]
print(f"{'имя':18s}{'с':>6s}{'LUFSi':>7s}{'mom':>7s}{'пик':>6s}{'DC':>8s}{'атака':>6s} | " + "".join(f"{o:>6d}" for o in OCT) + " | шов")
for n, q in idx.items():
    if m and not any(fnmatch.fnmatch(n, a) for a in m):
        continue
    x = decode(f"{D}/{n}.mp3")
    X = np.abs(rfft(x.mean(0))) ** 2
    f = rfftfreq(x.shape[1], 1 / SR)
    tot = X.sum()
    b = [10 * np.log10(X[(f > o / 1.414) & (f <= o * 1.414)].sum() / tot + 1e-12) for o in OCT]
    e = ndimage.uniform_filter1d(np.abs(x).max(0), 200)
    at = np.argmax(e > e.max() * .7) / SR * 1000
    s = ""
    if q["loop"]:
        d1 = np.abs(np.diff(np.concatenate([x[:, -400:], x[:, :400]], axis=1), axis=1)).max(0)  # разности вокруг стыка
        d2 = np.abs(np.diff(x, axis=1)).max(0)
        L = 10 * np.log10(np.mean(x[:, -2205:] ** 2) + 1e-12) - 10 * np.log10(np.mean(x[:, :2205] ** 2) + 1e-12)
        s = f"стык {d1[399]:.4f} соседи {d1.max():.4f} p99 {np.percentile(d2, 99):.4f}; громк. {L:+.1f} дБ"
    print(f"{n:18s}{x.shape[1] / SR:6.2f}{loud(x):7.1f}{loud(x, 'mom'):7.1f}{20 * np.log10(peak(x)):6.1f}{x.mean():8.5f}{at:6.0f} | " + "".join(f"{v:6.0f}" for v in b) + " | " + s)
