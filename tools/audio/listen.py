"""«Уши» вместо ушей: то, чего не видно по уровню и клиппингу.
python listen.py [--dir папка] [маска ...]
  ноут   - на сколько дБ падает громкость на динамиках ноутбука/телефона (срез ниже 220 Гц); хуже -8 - звук там пропадёт
  верх   - энергия 2-8 кГц относительно всего, дБ (у настоящего крика около -4…-9)
  линия  - доля самой сильной узкой полосы (1/6 октавы); больше .5 - слышен свист/синус, а не голос
  шерох  - глубина модуляции 30-150 Гц в полосе 700-6000 Гц (то, что делает крик страшным)
  движ   - разброс кратковременной громкости за время звука, дБ
"""
import fnmatch, json, os, sys
sys.dont_write_bytecode = True
from synth import *  # noqa: E402

D = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../game/assets/audio"))


def small(x):
    """Маленький динамик: срез ниже 220 Гц, 24 дБ/окт."""
    return hp(hp(x, 220, .54), 220, 1.31)


def metrics(x):
    x = np.atleast_2d(x)
    m = x.mean(0)
    L = loud(x, "mom")
    s = loud(small(x), "mom") - L
    X = np.abs(rfft(m)) ** 2
    f = rfftfreq(len(m), 1 / SR)
    tot = X[f > 100].sum() + 1e-20
    top = 10 * np.log10(X[(f > 2000) & (f < 8000)].sum() / tot + 1e-12)
    # самая сильная узкая полоса внутри окон 0.1 с, в среднем по громким кадрам
    w = N(.1)
    k = max(1, (len(m) - w) // (w // 2) + 1)
    dom, e = [], []
    edges = 150 * 2 ** (np.arange(0, 37) / 6)
    for i in range(k):
        q = m[i * w // 2:i * w // 2 + w]
        if len(q) < w:
            q = np.pad(q, (0, w - len(q)))
        S = np.abs(rfft(q * np.hanning(w))) ** 2
        c = np.concatenate([[0], np.cumsum(S)])
        b = np.diff(c[(edges / SR * w).astype(int)])
        dom.append(b.max() / (S.sum() + 1e-20)); e.append(S.sum())
    dom = np.average(dom, weights=np.array(e) + 1e-20)
    v = hp(lp(m, 6000), 700)
    en = sg.resample_poly(np.abs(sg.hilbert(v)), 1, 40)
    a = en - ndimage.gaussian_filter1d(en, SR / 40 / 25)
    A = np.abs(rfft(a * np.hanning(len(a)))) ** 2
    fa = rfftfreq(len(a), 40 / SR)
    rough = np.sqrt(A[(fa > 30) & (fa < 150)].sum() * 2) / len(a) * 1.63 / (en.mean() + 1e-12)
    st = [loud(x[:, i:i + w], "mom") for i in range(0, max(1, x.shape[1] - w), w)]
    st = np.array(st); st = st[st > st.max() - 40]
    return L, s, top, dom, rough, st.std()


if __name__ == "__main__":
    a = sys.argv[1:]
    if a and a[0] == "--dir":
        D, a = a[1], a[2:]
    idx = json.load(open(f"{D}/index.json", encoding="utf-8"))
    print(f"{'имя':18s}{'громк':>7s}{'ноут':>7s}{'верх':>7s}{'линия':>7s}{'шерох':>7s}{'движ':>7s}")
    for n in idx:
        if a and not any(fnmatch.fnmatch(n, q) for q in a):
            continue
        L, s, t, d, ro, st = metrics(decode(f"{D}/{n}.mp3"))
        print(f"{n:18s}{L:7.1f}{s:7.1f}{t:7.1f}{d:7.2f}{ro:7.2f}{st:7.1f}")
