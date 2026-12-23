"""Общая звуковая библиотека игры «НЕ ВПУСКАЙ».

Только numpy/scipy. Здесь: шумы, огибающие, фильтры, модальный удар, трение, капли,
голосовой источник с хаосом, движущиеся форманты, речь из слогов, реверберации,
сатурация, громкость по BS.1770, лимитер и запись mp3 с точной склейкой петель.
"""
import hashlib
import os
import struct
import subprocess

import numpy as np
from scipy import ndimage
from scipy import signal as sg
from scipy.fft import irfft, next_fast_len, rfft, rfftfreq

SR = 44100
TAU = 2 * np.pi


# ---------------------------------------------------------------- основа
def rng(name):
    return np.random.default_rng(int.from_bytes(hashlib.md5(name.encode()).digest()[:8], "little"))


def N(sec):
    return int(round(sec * SR))


def canvas(dur, ch=1):
    return np.zeros(N(dur)) if ch == 1 else np.zeros((ch, N(dur)))


def tt(n, sr=SR):
    return np.arange(n) / sr


def P(v, n, dur=None):
    """Параметр во времени: число, [(t, v), ...] или готовый массив -> массив из n отсчётов."""
    if np.isscalar(v):
        return np.full(n, float(v))
    if isinstance(v, np.ndarray):
        return v if len(v) == n else np.interp(np.linspace(0, 1, n), np.linspace(0, 1, len(v)), v)
    t, y = zip(*v)
    d = dur if dur is not None else t[-1]
    return np.interp(np.arange(n) / n * d, t, y)


def PS(v, n, dur=None, ms=25):
    """То же, но углы сглажены."""
    y = P(v, n, dur)
    k = max(1, int(ms * 1e-3 * n / (dur or (v[-1][0] if isinstance(v, list) else 1.0))))
    return ndimage.uniform_filter1d(ndimage.uniform_filter1d(y, k, mode="nearest"), k, mode="nearest")


def env(pts, n, dur=None):
    return P(pts, n, dur)


def adsr(n, a, d_t60, hold=0.0):
    """Быстрая атака a сек, полка hold, экспоненциальный спад с T60."""
    t = tt(n)
    e = np.minimum(1, t / max(a, 1e-4))
    return e * np.exp(-6.91 * np.maximum(0, t - a - hold) / d_t60)


def fade(x, i=0.002, o=0.02):
    x = np.array(x, float)
    ni, no = N(i), N(o)
    if ni:
        x[..., :ni] *= 0.5 - 0.5 * np.cos(np.linspace(0, np.pi, ni))
    if no:
        x[..., -no:] *= 0.5 + 0.5 * np.cos(np.linspace(0, np.pi, no))
    return x


def put(buf, x, t, g=1.0):
    """Добавить x в буфер с момента t (хвост обрезается)."""
    i = N(t)
    n = min(x.shape[-1], buf.shape[-1] - i)
    if n > 0:
        buf[..., i:i + n] += g * x[..., :n]
    return buf


def putw(buf, x, t, g=1.0):
    """Добавить x в петлю: хвост переходит в начало."""
    L = buf.shape[-1]
    i = N(t) % L
    p = 0
    n = x.shape[-1]
    while p < n:
        k = min(L - i, n - p)
        buf[..., i:i + k] += g * x[..., p:p + k]
        p += k
        i = 0
    return buf


def pan(x, p):
    """p от -1 до 1, равная мощность."""
    a = (p + 1) * np.pi / 4
    return np.stack([x * np.cos(a), x * np.sin(a)]) * 1.0


def peak(x):
    return np.max(np.abs(x)) + 1e-12


def norm(x, p=1.0):
    return x * (p / peak(x))


def rmsn(x, r=0.1):
    return x * (r / (np.sqrt(np.mean(x ** 2)) + 1e-12))


def db(v):
    return 10 ** (v / 20)


# ---------------------------------------------------------------- шумы (по построению бесшовные)
def shaped(n, shape, r):
    """Шум с произвольным спектром shape(f). Длина n - точный период, стык идеален."""
    f = rfftfreq(n, 1 / SR)
    s = shape(np.maximum(f, 1e-3)) * np.exp(1j * r.uniform(0, TAU, len(f))) * np.sqrt(r.exponential(1, len(f)))
    s[0] = 0
    x = irfft(s, n)
    return x / (np.std(x) + 1e-12)


def white(n, r):
    return r.standard_normal(n)


def pink(n, r):
    return shaped(n, lambda f: 1 / np.sqrt(np.maximum(f, 20)), r)


def brown(n, r, lo=20):
    return shaped(n, lambda f: 1 / np.maximum(f, lo) * (f > lo * 0.4), r)


def band(n, lo, hi, r, sl=2.0):
    """Полосовой шум с пологими краями."""
    return shaped(n, lambda f: 1 / (1 + (lo / f) ** (2 * sl)) / (1 + (f / hi) ** (2 * sl)), r)


def lfo(n, cyc, r, k=4):
    """Медленная случайная волна -1..1: сумма k гармоник вокруг cyc целых периодов на длину n."""
    t = np.arange(n) / n
    y = np.zeros(n)
    for _ in range(k):
        c = max(1, int(round(cyc * r.uniform(0.5, 1.6))))
        y += np.sin(TAU * (c * t + r.uniform())) * r.uniform(0.5, 1)
    return y / peak(y)


def ptone(n, f, r, fm=0.0, fmc=3, am=0.0, amc=4):
    """Тон с целым числом периодов на длину петли; fm - уход фазы (рад), am - дыхание громкости."""
    k = max(1, int(round(f * n / SR)))
    ph = TAU * k * np.arange(n) / n + r.uniform(0, TAU)
    if fm:
        ph = ph + fm * lfo(n, fmc, r)
    y = np.sin(ph)
    return y * (1 + am * lfo(n, amc, r)) if am else y


def wow(x, ms=0.5, cyc=20, flut=0.06, fcyc=300, r=None):
    """Плавание ленты по кругу: петля остаётся бесшовной."""
    n = x.shape[-1]
    d = (ms * lfo(n, cyc, r) + flut * lfo(n, fcyc, r)) * 1e-3 * SR
    pos = np.arange(n) + d
    if x.ndim == 1:
        return ndimage.map_coordinates(x, [pos], order=3, mode="grid-wrap")
    return np.stack([ndimage.map_coordinates(c, [pos], order=3, mode="grid-wrap") for c in x])


# ---------------------------------------------------------------- фильтры
def _bq(kind, f, q=0.707, g=0.0, sr=SR):
    A = 10 ** (g / 40)
    w = TAU * min(f, sr * 0.49) / sr
    c, s = np.cos(w), np.sin(w)
    al = s / (2 * q)
    if kind == "lp":
        b = [(1 - c) / 2, 1 - c, (1 - c) / 2]; a = [1 + al, -2 * c, 1 - al]
    elif kind == "hp":
        b = [(1 + c) / 2, -(1 + c), (1 + c) / 2]; a = [1 + al, -2 * c, 1 - al]
    elif kind == "bp":
        b = [al, 0, -al]; a = [1 + al, -2 * c, 1 - al]
    elif kind == "pk":
        b = [1 + al * A, -2 * c, 1 - al * A]; a = [1 + al / A, -2 * c, 1 - al / A]
    elif kind == "ls":
        k = 2 * np.sqrt(A) * al
        b = [A * ((A + 1) - (A - 1) * c + k), 2 * A * ((A - 1) - (A + 1) * c), A * ((A + 1) - (A - 1) * c - k)]
        a = [(A + 1) + (A - 1) * c + k, -2 * ((A - 1) + (A + 1) * c), (A + 1) + (A - 1) * c - k]
    else:  # hs
        k = 2 * np.sqrt(A) * al
        b = [A * ((A + 1) + (A - 1) * c + k), -2 * A * ((A - 1) + (A + 1) * c), A * ((A + 1) + (A - 1) * c - k)]
        a = [(A + 1) - (A - 1) * c + k, 2 * ((A - 1) - (A + 1) * c), (A + 1) - (A - 1) * c - k]
    return np.array(b) / a[0], np.array(a) / a[0]


def flt(x, kind, f, q=0.707, g=0.0, times=1, circ=False):
    b, a = _bq(kind, f, q, g)
    if circ:
        m = min(x.shape[-1], N(1.5))
        y = np.concatenate([x[..., -m:], x], axis=-1)
        for _ in range(times):
            y = sg.lfilter(b, a, y)
        return y[..., m:]
    for _ in range(times):
        x = sg.lfilter(b, a, x)
    return x


def lp(x, f, q=0.707, times=1, circ=False):
    return flt(x, "lp", f, q, 0, times, circ)


def hp(x, f, q=0.707, times=1, circ=False):
    return flt(x, "hp", f, q, 0, times, circ)


def bp(x, f, q=1.0, times=1, circ=False):
    return flt(x, "bp", f, q, 0, times, circ)


def eq(x, *bands, circ=False):
    """bands: ('pk', f, q, дБ) ..."""
    for k, f, q, g in bands:
        x = flt(x, k, f, q, g, 1, circ)
    return x


def stft_filter(x, Hfun, hop=128, win=1024, nfft=2048):
    """Меняющийся во времени фильтр. Hfun(t_центров, f) -> комплексная [кадры, бины]."""
    n = len(x)
    w = np.hanning(win + 1)[:win]
    pad = win
    y = np.concatenate([np.zeros(pad), x, np.zeros(pad + nfft)])
    T = (n + pad) // hop + 1
    idx = np.arange(T) * hop
    out = np.zeros(len(y) + nfft)
    f = rfftfreq(nfft, 1 / SR)
    for s in range(0, T, 256):  # порциями, чтобы не раздувать память
        ii = idx[s:s + 256]
        fr = y[ii[:, None] + np.arange(win)[None]] * w
        S = rfft(fr, nfft, axis=1) * Hfun((ii + win / 2 - pad) / SR, f)
        fo = irfft(S, nfft, axis=1)
        for k, i in enumerate(ii):
            out[i:i + nfft] += fo[k]
    return out[pad:pad + n] * (hop * 2 / win)


def tvlp(x, fc, order=4, res=0.0):
    """ФНЧ с движущейся частотой (точки или массив)."""
    c = P(fc, 2000, len(x) / SR)

    def H(t, f):
        k = np.interp(t, np.linspace(0, len(x) / SR, 2000), c)[:, None]
        u = 1j * f[None] / k
        return 1 / (1 + u * (1.4 - res) + u * u) ** (order / 2)
    return stft_filter(x, H)


def tvbp(x, fc, q=3.0):
    c = P(fc, 2000, len(x) / SR)

    def H(t, f):
        k = np.interp(t, np.linspace(0, len(x) / SR, 2000), c)[:, None]
        u = f[None] / k
        return 1j * u / q / (1 - u * u + 1j * u / q)
    return stft_filter(x, H)


def tone(x, lo=0.0, mid=0.0, hi=0.0, flo=110, fmid=900, fhi=2500):
    """Быстрая тембровая правка: низ, верхняя половина, верх (дБ)."""
    return eq(x, ("ls", flo, 0.7, lo), ("hs", fmid, 0.6, mid), ("hs", fhi, 0.7, hi))


# ---------------------------------------------------------------- сатурация
def drive(x, g=2.0, bias=0.0, os=4):
    """Мягкое ламповое насыщение с передискретизацией."""
    y = sg.resample_poly(x, os, 1, axis=-1)
    y = np.tanh(g * y + bias) - np.tanh(bias)
    return sg.resample_poly(y, 1, os, axis=-1)[..., :x.shape[-1]]


def fold(x, g=2.0, os=4):
    y = sg.resample_poly(x, os, 1, axis=-1)
    y = np.sin(g * y)
    return sg.resample_poly(y, 1, os, axis=-1)[..., :x.shape[-1]]


# ---------------------------------------------------------------- удары и материалы
def modal(freqs, t60, amps, dur, r, pulse=0.6, phase=True, glide=0.0):
    """Модальный синтез: сумма затухающих мод, возбуждённых ударом длиной pulse мс."""
    n = N(dur)
    t = tt(n)
    freqs, t60, amps = np.broadcast_arrays(np.atleast_1d(freqs).astype(float), t60, amps)
    ok = freqs < SR * 0.46
    y = np.zeros(n)
    for f, d, a in zip(freqs[ok], t60[ok], amps[ok]):
        m = min(n, N(d * 1.4) + 8)
        ph = TAU * f * t[:m]
        if glide:
            ph = ph * (1 + glide * np.exp(-t[:m] * 18))
        y[:m] += a * np.exp(-6.91 * t[:m] / d) * np.sin(ph + (r.uniform(0, 0.6) if phase else 0))
    if pulse > 0:
        k = max(3, N(pulse * 1e-3))
        w = np.hanning(k + 2)[1:-1]
        y = sg.fftconvolve(y, w / w.sum())[:n]
    return y


def plate(c, lx, ly, sx, sy, fmax, r, d0=0.35, d1=0.0006, spread=0.02, nmax=400):
    """Моды пластины: частоты, T60 и амплитуды для точки удара (sx, sy)."""
    F, A = [], []
    for m in range(1, 60):
        for k in range(1, 60):
            f = c * ((m / lx) ** 2 + (k / ly) ** 2)
            if f > fmax:
                break
            F.append(f * (1 + spread * r.standard_normal()))
            A.append(np.sin(m * np.pi * sx) * np.sin(k * np.pi * sy) * r.uniform(0.5, 1.1))
    F, A = np.abs(np.array(F)) + 15, np.array(A)
    if len(F) > nmax:
        i = np.sort(r.choice(len(F), nmax, replace=False))
        F, A = F[i], A[i]
    return F, d0 / (1 + d1 * F), A


def steel_hit(r, sx=0.4, sy=0.6, dur=1.0, pulse=3.0, d0=0.5, stiff=5.0, fmax=5000, bright=0.5):
    F, D, A = plate(3.54 * stiff, 0.8, 2.0, sx, sy, fmax, r, d0, 0.0012)
    return norm(modal(F, D, A * (F / 200) ** bright, dur, r, pulse * 0.7))


def glass_pane(r, sx=0.4, sy=0.6, dur=0.6, pulse=0.8, d0=0.22, fmax=9000):
    F, D, A = plate(9.8, 0.44, 1.0, sx, sy, fmax, r, d0, 0.0002)
    return norm(modal(F, D, A, dur, r, pulse))


def thump(f0, f1, dur, t60, tau=0.03, r=None, click=0.0):
    """Низкий удар с падающей высотой."""
    n = N(dur)
    t = tt(n)
    f = f1 + (f0 - f1) * np.exp(-t / tau)
    y = np.sin(TAU * np.cumsum(f) / SR) * np.exp(-6.91 * t / t60)
    if click and r is not None:
        y += click * lp(white(n, r), 2500) * np.exp(-t / 0.0025)
    return fade(y, 0.0008, 0.01)


def nburst(r, lo, hi, dur, t60, a=0.001):
    n = N(dur)
    return norm(band(n, lo, hi, r) * adsr(n, a, t60))


def _wraptail(y, n):
    y[:len(y) - n] += y[n:]
    return y[:n]


def crackle(dur, rate, r, lo=800, hi=6000, q=6, amp_pow=2.5, circ=False):
    """Россыпь щелчков; rate - событий в секунду, число или точки."""
    n = N(dur)
    y = np.zeros(n + 4000)
    rt = P(rate, n, dur)
    hits = np.nonzero(r.random(n) < rt / SR)[0]
    for i in hits:
        f = np.exp(r.uniform(np.log(lo), np.log(hi)))
        m = max(24, int(SR * q / f * 1.2))
        m = min(m, 4000)
        t = np.arange(m) / SR
        y[i:i + m] += r.uniform(0.05, 1) ** amp_pow * np.exp(-t * f * np.pi / q) * np.sin(TAU * f * t)
    return _wraptail(y, n) if circ else y[:n]


def bubbles(dur, rate, r, lo=350, hi=2200, rise=6.0, circ=False, ring=13):
    """Пузыри и хлюпанье: короткие синусы с растущей частотой. ring - сколько периодов звенит пузырь."""
    n = N(dur)
    y = np.zeros(n + N(0.2))
    rt = P(rate, n, dur)
    for i in np.nonzero(r.random(n) < rt / SR)[0]:
        f = np.exp(r.uniform(np.log(lo), np.log(hi)))
        d = ring / f + 0.004 * min(1, ring / 13)
        m = min(N(d * 5), N(0.2))
        t = np.arange(m) / SR
        y[i:i + m] += r.uniform(0.1, 1) ** 2 * np.exp(-t / d) * np.sin(TAU * f * t * (1 + rise * t * r.uniform(0.3, 1.6))) \
            * np.minimum(1, t / 0.0012)
    return _wraptail(y, n) if circ else y[:n]


def stickslip(dur, f0, r, body, jit=0.06, bw=25, noise=0.15):
    """Трение рывками: пила с дрожащей частотой, пропущенная через резонансы тела [(f, q, усиление)]."""
    n = N(dur)
    f = PS(f0, n, dur, 10)
    wob = ndimage.gaussian_filter1d(r.standard_normal(n), SR / bw / 4, mode="wrap")
    f = f * (1 + jit * wob / (np.std(wob) + 1e-9))
    ph = np.cumsum(f) / SR
    c = np.floor(ph).astype(int)
    amp = 1 - 0.5 * r.random(c[-1] + 2)
    x = (1 - 2 * (ph - c)) * amp[c]
    x = np.diff(x, prepend=x[0]) + noise * 0.05 * white(n, r)
    y = np.zeros(n)
    for fr, q, g in body:
        y += g * bp(x, fr, q)
    return norm(y)


# ---------------------------------------------------------------- голос
def _lf(oq, sk=0.75, ta=0.02, n=4096):
    """Производная потока через голосовую щель (модель LF) за один период."""
    t = np.arange(n) / n
    te, tp = oq, oq * sk
    e = (1 - te) / 0.25
    eps = 1 / max(ta, 1e-3)

    def make(al):
        y = np.zeros(n)
        o = t < te
        y[o] = np.exp(al * (t[o] - te)) * np.sin(np.pi * t[o] / tp)
        ye = abs(np.sin(np.pi * te / tp))
        c = np.exp(-eps * (1 - te))
        y[~o] = -ye * (np.exp(-eps * (t[~o] - te)) - c) / (1 - c)
        return y
    lo, hi = -40.0, 60.0
    for _ in range(50):
        mid = (lo + hi) / 2
        if make(mid).sum() > 0:
            lo = mid
        else:
            hi = mid
    y = make((lo + hi) / 2)
    return y / np.sqrt(np.mean(y ** 2))


_SOFT, _MID, _HARD = _lf(0.8, 0.72, 0.10), _lf(0.62, 0.75, 0.03), _lf(0.42, 0.78, 0.008)


def voice(dur, f0, r, press=0.6, jitter=0.010, shimmer=0.08, sub=0.0, subn=2, chaos=0.0,
          rough=0.0, roughf=70.0, asp=0.10, vib=0.0, vibf=5.5, os=4, wander=0.012):
    """Голосовой источник: пульс + придыхание + субгармоники + хаос + шероховатость крика.
    Все параметры - числа или точки [(t, v)]."""
    sr = SR * os
    n = N(dur) * os
    t = np.arange(n) / sr
    f = PS(f0, n, dur, 12)
    f = f * (1 + P(vib, n, dur) * np.sin(TAU * np.cumsum(P(vibf, n, dur)) / sr + r.uniform(0, 6)))
    drift = np.interp(np.linspace(0, 1, n), np.linspace(0, 1, max(4, int(dur * 9))), r.standard_normal(max(4, int(dur * 9))))
    f = f * (1 + wander * drift)
    if wander > 0.012:   # на крике голос ещё и мелко срывается: короткие зацепы высоты вместо гладкой дуги
        k = max(6, int(dur * 26))
        kink = np.interp(np.linspace(0, 1, n), np.linspace(0, 1, k), r.standard_normal(k) * (r.random(k) < 0.45))
        f = f * (1 + 1.1 * wander * kink)
    ch = np.clip(P(chaos, n, dur), 0, 1)
    c = np.floor(np.cumsum(f) / sr).astype(int)
    m = c[-1] * 2 + 50
    # логистическая карта: детерминированный хаос периодов
    lm = np.empty(m)
    v = r.uniform(0.2, 0.8)
    for i in range(m):
        v = 3.93 * v * (1 - v)
        lm[i] = v
    ji = P(jitter, n, dur) * np.sqrt(np.minimum(1, 180 / np.maximum(f, 20)))   # у высоких голосов дрожь периода меньше
    f = f * (1 + ji * r.standard_normal(m)[c] + 0.55 * ch * (lm[c] - 0.5))
    ph = np.cumsum(np.maximum(f, 5)) / sr
    c = np.minimum(np.floor(ph).astype(int), m - 1)
    fr = ph - np.floor(ph)
    A = (1 + P(shimmer, n, dur) * np.clip(r.standard_normal(m), -2, 2)[c])
    A = A * (1 - np.clip(P(sub, n, dur), 0, 1) * (c % subn != 0)) * (1 - 0.75 * ch * r.random(m)[c])
    p = np.clip(P(press, n, dur), 0, 1)
    k = fr * 4095
    s0, s1, s2 = (np.interp(k, np.arange(4096), q) for q in (_SOFT, _MID, _HARD))
    x = np.where(p < 0.5, s0 + (s1 - s0) * p * 2, s1 + (s2 - s1) * (p * 2 - 1)) * A
    ro = np.clip(P(rough, n, dur), 0, 1)
    if np.max(ro) > 0:
        rf = P(roughf, n, dur) * (1 + 0.25 * np.interp(np.arange(n), np.linspace(0, n, max(4, int(dur * 40))),
                                                         r.standard_normal(max(4, int(dur * 40)))))
        x = x * (1 - ro * (0.5 + 0.5 * np.sin(TAU * np.cumsum(rf) / sr)) ** 1.5)
    x = sg.resample_poly(x, 1, os)[:N(dur)]
    a = P(asp, N(dur), dur) + 0.35 * P(chaos, N(dur), dur)
    gate = 0.35 + 0.65 * np.interp(np.arange(N(dur)) * os, np.arange(n)[::os], (0.5 - 0.5 * np.cos(TAU * fr))[::os])
    return x + a * gate * white(N(dur), r) * 0.62


# форманты русских гласных (мужской голос)
VOW = dict(a=(750, 1250, 2550, 3500), o=(530, 860, 2450, 3400), u=(330, 680, 2300, 3300), e=(560, 1780, 2550, 3600),
           i=(290, 2250, 3000, 3700), y=(340, 1500, 2450, 3500), A=(980, 1480, 2750, 3700), q=(480, 1400, 2500, 3500))


def tract(x, F, scale=1.0, bw=1.0, kmax=None, hop=128, win=1024, nasal=None):
    """Движущийся речевой тракт. F: [(t, 'a' или (F1,F2,F3,F4)), ...]; scale>1 - тракт короче (выше голос).
    Формант столько, чтобы они доходили до 14 кГц: над последней спектр обрывается, и большая глотка звучала бы как из подушки."""
    dur = len(x) / SR
    if kmax is None:
        kmax = int(np.clip(np.ceil((14000 / np.min(P(scale, 400, dur)) - 3500) / 1000) + 3, 11, 30))
    if not isinstance(F, list):
        F = [(0, F), (dur, F)]
    ts = [p[0] for p in F]
    vs = np.array([VOW[p[1]] if isinstance(p[1], str) else (tuple(p[1]) + (3500,))[:4] for p in F], float)
    sc = P(scale, 400, dur)
    bwp = P(bw, 400, dur)

    def H(t, f):
        out = np.ones((len(t), len(f)), complex)
        s = np.interp(t, np.linspace(0, dur, 400), sc)[:, None]
        w = np.interp(t, np.linspace(0, dur, 400), bwp)[:, None]
        jf = 1j * f[None]
        for k in range(kmax):
            fk = np.interp(t, ts, vs[:, k])[:, None] * s if k < 4 else (3500 + 1000 * (k - 3)) * s
            b = (50 + 0.045 * fk) * w
            out *= fk * fk / (fk * fk - f[None] ** 2 + jf * b)
        if nasal is not None:
            na = np.interp(t, np.linspace(0, dur, 400), P(nasal, 400, dur))[:, None]
            z = (1000 ** 2 - f[None] ** 2 + jf * 120) / (1000 ** 2 - f[None] ** 2 + jf * 700)
            out *= 1 - na + na * z * 250 ** 2 / (250 ** 2 - f[None] ** 2 + jf * 90) * 3
        return out
    y = stft_filter(x, H, hop, win)
    return y


FRIC = dict(s=(4800, 9000, 0.5), S=(2300, 5200, 0.6), f=(1200, 9000, 0.22), h=(900, 2600, 0.35), z=(4200, 8000, 0.35),
            t=(2800, 7000, 0.9), k=(1300, 3000, 0.9), p=(300, 1500, 0.8), c=(4200, 8500, 0.8))


def speech(r, dur, f0=120, scale=1.0, rate=5.5, whisper=False, style=None):
    """Неразборчивая речь: случайные слоги с русскими формантами, взрывными и щелевыми. Моно."""
    n = N(dur)
    t = 0.03
    F, Vg, fr = [(0, "q")], [(0, 0)], np.zeros(n)
    f0p = [(0, f0 * 1.05)]
    cons = list("stkpSfhcz") + ["m", "n", "r", "l", "v", "d", "b", "g", "m", "n", "r", "l", "d", "v"]
    vows = list("aaaooieiuyeqq")
    wlen = r.integers(2, 5)
    while t < dur - 0.18:
        L = r.uniform(0.75, 1.25) / rate
        co, vo = cons[r.integers(len(cons))], vows[r.integers(len(vows))]
        cd = L * r.uniform(0.28, 0.45)
        base = np.array(VOW[vo], float) * r.uniform(0.94, 1.06)
        if co in FRIC:
            lo, hi, g = FRIC[co]
            Vg += [(t, 0.0 if co != "z" else 0.4), (t + cd * 0.85, 0.0 if co != "z" else 0.4)]
            if co in "tkpc":
                m = N(0.028 if co != "c" else 0.06)
                b = band(m, lo, hi, r) * adsr(m, 0.001, 0.05)
                put(fr, b, t + cd * 0.75, g * 0.5)
            else:
                m = N(cd)
                put(fr, fade(band(m, lo, hi, r), cd * 0.35, cd * 0.35), t, g * 0.55)
        elif co in "mn":
            Vg += [(t + 0.01, 0.35), (t + cd * 0.8, 0.35)]
            F += [(t + 0.01, (260, 1100 if co == "m" else 1600, 2300, 3300))]
        elif co == "r":
            for q in range(2):
                Vg += [(t + cd * (0.15 + 0.4 * q), 0.15), (t + cd * (0.35 + 0.4 * q), 0.7)]
            F += [(t + cd * 0.4, (420, 1350, 1900, 3300))]
        elif co == "l":
            Vg += [(t + cd * 0.3, 0.45), (t + cd * 0.8, 0.5)]
            F += [(t + cd * 0.4, (360, 1000, 2600, 3400))]
        else:
            Vg += [(t, 0.12), (t + cd * 0.7, 0.12)]
            F += [(t + cd * 0.3, (260, 800 if co in "vb" else 1700, 2300, 3300))]
        a = r.uniform(0.65, 1.0)
        F += [(t + cd * 1.25, tuple(base)), (t + L * 0.95, tuple(base * r.uniform(0.95, 1.05)))]
        Vg += [(t + cd * 1.15, a), (t + L * 0.9, a * 0.8)]
        k = 1 + 0.22 * (r.random() - 0.35)
        f0p.append((t + L * 0.6, f0 * k * (1.10 - 0.25 * t / dur)))
        t += L
        wlen -= 1
        if wlen <= 0:
            wlen = r.integers(2, 6)
            if r.random() < 0.45:
                Vg += [(t + 0.02, 0)]
                t += r.uniform(0.05, 0.14)
                Vg += [(t, 0)]
    Vg += [(min(t + 0.03, dur), 0), (dur + 0.01, 0)]
    F += [(dur + 0.01, "q")]
    f0p += [(dur + 0.01, f0 * 0.8)]
    g = PS(sorted(Vg), n, dur, 9)
    if whisper:
        src = white(n, r) * 0.5
    else:
        src = voice(dur, f0p, r, press=0.55, jitter=0.012, shimmer=0.06, asp=0.07)
    y = tract(src * g, sorted(F, key=lambda p: p[0]), scale, 1.3 if whisper else 1.0)
    y = rmsn(y, 0.1)
    if whisper:
        y = hp(y, 350)
        y = rmsn(y, 0.1)
    fr2 = fr / (np.std(fr) + 1e-9) * (0.09 if whisper else 0.045)
    return y + fr2


# ---------------------------------------------------------------- реверберации
def make_ir(r, dur, bands, early=(), pre=0.0, build=0.006, late=1.0):
    """bands: [(f_центр, T60, уровень)], early: [(мс, усиление)]."""
    n = N(dur)
    t = tt(n)
    y = np.zeros(n)
    fc = [b[0] for b in bands]
    for k, (f, d, g) in enumerate(bands):
        lo = 20 if k == 0 else np.sqrt(f * fc[k - 1])
        hi = 18000 if k == len(bands) - 1 else np.sqrt(f * fc[k + 1])
        y += g * np.sqrt((hi - lo) / 1000 / d) * band(n, lo, hi, r, 3) * np.exp(-6.91 * t / d)  # равная плотность спектра
    y *= (1 - np.exp(-t / build)) * late
    y = np.concatenate([np.zeros(N(pre)), y])[:n]
    for ms, g in early:
        i = N(ms * 1e-3)
        k = N(0.0012)
        if i + k < n:
            y[i:i + k] += g * 6 * np.hanning(k) * r.standard_normal(k)
    return _irn(y)


def _irn(h):
    """Усиление комнаты в средней полосе = 1, чтобы «wet» честно означал долю отражений."""
    h = eq(h, ("ls", 190, .7, -6))      # низ в хвосте не гудит, звук остаётся собранным
    H = np.abs(rfft(h)) ** 2
    f = rfftfreq(len(h), 1 / SR)
    return h / np.sqrt(np.mean(H[(f > 150) & (f < 3000)]))


def _early(r, dims, src, n=26, c=343.0, stretch=1.0):
    out = []
    for _ in range(n):
        m = r.integers(0, 4, 3)
        if m.sum() == 0:
            continue
        d = np.sqrt(sum((mm * dd + ss) ** 2 for mm, dd, ss in zip(m, dims, src)))
        out.append((d / c * 1000 * stretch, 0.72 ** m.sum() * r.choice([-1, 1]) * 3 / d))
    return out


_IR = {}


def ir(name, ch=0):
    """corridor - бетонный коридор, shaft - шахта, cabin - кабина, hall - большой тёмный зал, far - конец коридора."""
    key = (name, ch)
    if key in _IR:
        return _IR[key]
    r = rng(f"ir-{name}-{ch}")
    if name == "corridor":
        h = make_ir(r, 1.9, [(90, 1.7, 1.0), (350, 1.5, 1.0), (1200, 1.15, 0.8), (3500, 0.7, 0.45), (8000, 0.35, 0.2)],
                    _early(r, (2.4, 2.6, 13), (0.8, 1.2, 3)), 0.004)
    elif name == "far":
        h = make_ir(r, 2.6, [(90, 2.2, 1.0), (350, 2.0, 1.0), (1200, 1.4, 0.5), (3500, 0.7, 0.15), (8000, 0.3, 0.03)],
                    _early(r, (2.4, 2.6, 26), (0.8, 1.2, 16)), 0.012, 0.03)
    elif name == "shaft":
        h = make_ir(r, 3.4, [(60, 3.2, 1.3), (180, 3.0, 1.2), (600, 2.2, 0.8), (2000, 1.2, 0.4), (6000, 0.5, 0.12)],
                    _early(r, (1.9, 2.1, 45), (0.9, 1.0, 4)), 0.008, 0.02)
        t = tt(len(h))
        for f in (43, 82, 163, 171, 244, 327):  # стоячие волны между стенами шахты
            h += 0.0012 * np.sin(TAU * f * t + r.uniform(0, 6)) * np.exp(-6.91 * t / 1.6) * np.minimum(1, t / 0.03)
        h = _irn(h)
    elif name == "cabin":
        h = make_ir(r, 0.35, [(120, 0.25, 1.0), (500, 0.28, 1.0), (1600, 0.22, 0.9), (5000, 0.13, 0.5)],
                    _early(r, (1.6, 2.35, 1.8), (0.7, 1.0, 0.6), 18), 0.001, 0.002)
        t = tt(len(h))
        for f in (107, 146, 215, 431, 687, 1130):
            h += 0.002 * np.sin(TAU * f * t + r.uniform(0, 6)) * np.exp(-6.91 * t / 0.3)
        h = _irn(h)
    else:  # hall
        h = make_ir(r, 4.2, [(80, 4.0, 1.0), (300, 3.6, 1.0), (1000, 2.6, 0.6), (3000, 1.4, 0.25), (8000, 0.6, 0.06)],
                    (), 0.018, 0.05)
    _IR[key] = h
    return h


def rev(x, name, wet=0.3, dry=1.0, send_lp=None, circ=False):
    """Свёртка. Моно -> моно, стерео -> стерео с разными хвостами. circ - для петель."""
    wet = wet * 1.5

    def one(s, ch):
        s2 = lp(s, send_lp, circ=circ) if send_lp else s
        h = ir(name, ch)
        if circ:
            n = len(s)
            hh = np.zeros(n)
            for i in range(0, len(h), n):
                q = h[i:i + n]
                hh[:len(q)] += q
            return irfft(rfft(s2) * rfft(hh), n)
        return sg.fftconvolve(s2, h)[:len(s)]
    if x.ndim == 1:
        return dry * x + wet * one(x, 0)
    m = 0.5
    L, R = x
    return np.stack([dry * L + wet * one(L * (1 - m / 2) + R * m / 2, 1), dry * R + wet * one(R * (1 - m / 2) + L * m / 2, 2)])


def to_stereo_rev(x, name, wet, dry=1.0, p=0.0, circ=False):
    """Моно в стерео: сухой сигнал с панорамой, хвост широкий."""
    d = pan(x, p)
    w = rev(np.stack([x, x]) * 0.7, name, 1.0, 0.0, circ=circ)
    return dry * d + wet * w


def behind_door(x, cut=850, leak=0.05, circ=False):
    """Звук сквозь закрытую железную дверь: глухо, с призвуком створок, чуть свистит щель."""
    y = lp(x, cut, 0.8, 2, circ)
    y = eq(y, ("pk", 180, 3, 5), ("pk", 420, 5, 6), ("pk", 730, 6, 4), circ=circ)
    return y + leak * bp(x, 2600, 1.2, circ=circ)


# ---------------------------------------------------------------- струны, фортепиано
def saw(ph_inc):
    """Пила PolyBLEP по приращениям фазы."""
    ph = np.cumsum(ph_inc) % 1.0
    y = 2 * ph - 1
    d = ph_inc
    a = ph < d
    u = ph[a] / d[a]
    y[a] -= u + u - u * u - 1
    b = ph > 1 - d
    u = (ph[b] - 1) / d[b]
    y[b] -= u * u + u + u + 1
    return y


def hz(m):
    return 440.0 * 2 ** ((m - 69) / 12)


NOTE = {"C": 0, "D": 2, "E": 4, "F": 5, "G": 7, "A": 9, "B": 11}


def nn(s):
    """'Bb4' -> номер MIDI (B - си, Bb - си-бемоль)."""
    k = NOTE[s[0]]
    i = 1
    while s[i] in "#b":
        k += 1 if s[i] == "#" else -1
        i += 1
    return k + 12 * (int(s[i:]) + 1)


def piano(m, vel, dur, r, detune=9.0, dark=1.0, thunk=0.25, tail=1.0):
    """Старое пианино: негармоничные частичные тоны, 2-3 расстроенные струны, двойной спад, стук молоточка."""
    f0 = hz(m)
    key = rng(f"key{m}")          # каждая клавиша расстроена по-своему, но одинаково каждый раз
    f0 *= 2 ** (key.normal(0, detune * 0.55) / 1200)
    n = N(dur)
    t = tt(n)
    B = 0.00022 * 2 ** ((m - 48) / 11.0)
    ns = 1 if m < 36 else (2 if m < 48 else 3)
    y = np.zeros(n)
    bright = (0.35 + 0.65 * vel) * 3200 / dark
    T0 = 9.5 * 2 ** (-(m - 36) / 14.0) * tail
    for k in range(1, 40):
        fk = k * f0 * np.sqrt(1 + B * k * k)
        if fk > 9500:
            break
        a = abs(np.sin(np.pi * k / 7.6)) / k ** 0.65 * np.exp(-fk / bright) * key.uniform(0.55, 1.2)
        if a < 2e-4:
            continue
        T = T0 / (1 + 0.22 * k + (fk / 3800) ** 2)
        for s in range(ns):
            dt = (0 if s == 0 else key.normal(0, detune * 0.35))
            w = TAU * fk * 2 ** (dt / 1200)
            T1, T2 = T * 0.35, T * 1.4
            y += a / ns * (0.75 * np.exp(-6.91 * t / T1) + 0.32 * np.exp(-6.91 * t / T2)) * np.sin(w * t + key.uniform(0, 1.2))
    y *= np.minimum(1, t / (0.0035 - 0.002 * vel))
    y = eq(y, ("pk", 210, 1.2, 3), ("pk", 480, 2, -3), ("pk", 1350, 1.6, 2.5), ("pk", 2600, 2, -2))
    kn = modal([92, 137, 188, 251, 344, 517, 760, 1240], [.16, .14, .12, .1, .08, .06, .04, .03],
               r.uniform(0.4, 1, 8) * [1, 1, .9, .8, .6, .4, .3, .25], min(dur, 0.3), r, 1.6)
    put(y, kn * thunk * (0.3 + 0.7 * vel) * 0.35, 0)
    rel = N(0.25)
    if n > rel:
        y[-rel:] *= np.linspace(1, 0, rel) ** 2
    return y * (0.25 + 0.75 * vel)


def strings(m, dur, r, nv=6, a=0.6, rel=0.9, cut=1800, vib=0.0035, body="cello", bow=0.05, det=7.0, trem=0.0, cres=None, gliss=None, width=None):
    """Струнная группа: расстроенные пилы с живым вибрато, корпусными резонансами и шумом смычка. Стерео."""
    n = N(dur + rel)
    t = tt(n)
    out = np.zeros((2, n))
    f0 = hz(m)
    width = {"cello": .42, "violin": .70, "bass": .10}[body] if width is None else width
    gl = P(gliss, n, dur + rel) if gliss is not None else np.zeros(n)
    for v in range(nv):
        vf = r.uniform(4.6, 6.2)
        dv = np.interp(t, np.linspace(0, dur + rel, max(4, int((dur + rel) * 3))), r.standard_normal(max(4, int((dur + rel) * 3))))
        cents = r.normal(0, det) + 5 * dv + gl * 100
        ons = np.clip((t - a * 0.7) / 0.8, 0, 1)
        f = f0 * 2 ** (cents / 1200) * (1 + vib * ons * r.uniform(0.6, 1.3) * np.sin(TAU * vf * t + r.uniform(0, 6)))
        s = saw(f / SR)
        am = 1 + 0.18 * np.interp(t, np.linspace(0, dur + rel, max(4, int((dur + rel) * 5))), r.standard_normal(max(4, int((dur + rel) * 5))))
        if trem:
            am = am * (1 - trem * (0.5 + 0.5 * np.sin(TAU * r.uniform(9.5, 12.5) * t + r.uniform(0, 6))))
        s = s * am + bow * white(n, r)
        out += pan(s, r.uniform(-width, width)) / np.sqrt(nv)
    pk = {"cello": [(110, 2, 3), (225, 3, 5), (430, 3, 4), (900, 2, -4), (1700, 2, 2)],
          "violin": [(280, 3, 4), (460, 4, 4), (1050, 2, 3), (2700, 1.5, 4)],
          "bass": [(65, 2, 3), (120, 2, 4), (260, 2, 2), (700, 2, -5)]}[body]
    out = eq(out, *[("pk", f, q, g) for f, q, g in pk])
    out = lp(out, cut, 0.6, 2)
    e = np.interp(t, [0, a * 0.35, a, dur, dur + rel * 0.4, dur + rel], [0, 0.45, 1, 0.9, 0.35, 0])
    e = ndimage.uniform_filter1d(e, N(0.03), mode="constant")
    if cres is not None:
        e = e * P(cres, n, dur + rel)
    return out * e * 0.25


# ---------------------------------------------------------------- громкость (BS.1770) и лимитер
def _kw(x):
    def shelf():
        db_, Q, fc = 3.999843853973347, 0.7071752369554196, 1681.974450955533
        K = np.tan(np.pi * fc / SR)
        Vh = 10 ** (db_ / 20)
        Vb = Vh ** 0.4996667741545416
        a0 = 1 + K / Q + K * K
        return np.array([Vh + Vb * K / Q + K * K, 2 * (K * K - Vh), Vh - Vb * K / Q + K * K]) / a0, \
            np.array([1, 2 * (K * K - 1) / a0, (1 - K / Q + K * K) / a0])

    def hpf():
        Q, fc = 0.5003270373238773, 38.13547087602444
        K = np.tan(np.pi * fc / SR)
        a0 = 1 + K / Q + K * K
        return np.array([1, -2, 1.0]), np.array([1, 2 * (K * K - 1) / a0, (1 - K / Q + K * K) / a0])
    for b, a in (shelf(), hpf()):
        x = sg.lfilter(b, a, x, axis=-1)
    return x


def loud(x, mode="int"):
    """mode int - интегральная LUFS с отсечкой; mom - максимум по окну 400 мс (для коротких звуков)."""
    x = np.atleast_2d(x)
    pad = N(0.4)
    y = np.pad(x, ((0, 0), (pad if mode == "mom" else 0, pad if (mode == "mom" or x.shape[1] < pad) else 0)))
    z = np.sum(_kw(y) ** 2, axis=0) * (1 if x.shape[0] == 2 else 1)
    c = np.concatenate([[0], np.cumsum(z)])
    w, h = N(0.4), N(0.1) if mode == "int" else N(0.01)
    i = np.arange(0, max(1, len(z) - w + 1), h)
    p = (c[np.minimum(i + w, len(z))] - c[i]) / w
    L = -0.691 + 10 * np.log10(p + 1e-15)
    if mode == "mom":
        return L.max()
    k = L > -70
    if not k.any():
        return -99.0
    rel = -0.691 + 10 * np.log10(p[k].mean()) - 10
    k &= L > rel
    return -0.691 + 10 * np.log10(p[k].mean())


def tpeak(x):
    return np.max(np.abs(sg.resample_poly(np.atleast_2d(x), 4, 1, axis=-1)))


def limit(x, ceil_db=-1.5, look=0.004, circ=False):
    """Лимитер с упреждением по истинному пику."""
    X = np.atleast_2d(x)
    c = db(ceil_db)
    a = np.max(np.abs(sg.resample_poly(X, 4, 1, axis=-1)), axis=0)
    a = a[:X.shape[1] * 4].reshape(-1, 4).max(1)
    g = np.minimum(1, c / (a + 1e-12))
    k = 2 * N(look) + 1
    md = "wrap" if circ else "nearest"
    g = ndimage.minimum_filter1d(g, k, mode=md)
    w = np.hanning(k + 2)[1:-1]
    g = ndimage.convolve1d(g, w / w.sum(), mode=md)
    y = X * g
    return y if x.ndim == 2 else y[0]


def comp(x, thr_db=-20, ratio=3.0, att=0.005, rl=0.12, circ=False):
    """Плавный компрессор по огибающей мощности."""
    X = np.atleast_2d(x)
    p = np.mean(X ** 2, axis=0)
    k = np.exp(-1 / (SR * rl))
    if circ:
        p2 = np.concatenate([p, p])
        e = sg.lfilter([1 - k], [1, -k], p2)[len(p):]
    else:
        e = sg.lfilter([1 - k], [1, -k], p)
    e = ndimage.uniform_filter1d(np.maximum(e, ndimage.uniform_filter1d(p, N(att))), N(att), mode="wrap" if circ else "nearest")
    L = 10 * np.log10(e + 1e-12)
    g = -np.maximum(0, L - thr_db) * (1 - 1 / ratio)
    y = X * db(g)
    return y if x.ndim == 2 else y[0]


def body(x):
    """Сила самого удара: наибольшее среднеквадратичное за 5 мс, дБ."""
    p = ndimage.uniform_filter1d(np.sum(np.atleast_2d(x) ** 2, 0), N(.005), mode="constant")
    return 10 * np.log10(p.max() + 1e-15)


def master(x, target, mode="int", ceil_db=-1.5, circ=False, hpf=28.0, i=0.0012, o=0.02, crush=4.0):
    """Громкость до target и потолок пиков. Для коротких звуков (mode mom) удар нельзя смять больше чем на crush дБ:
    щелчок в 20 мс физически не бывает -16 LUFS, а лимитер, дотягивая его, превращал бы удар в ровный шум с раздутым хвостом."""
    x = np.asarray(x, float)
    x = x - x.mean(axis=-1, keepdims=True)
    if circ:
        n = x.shape[-1]
        f = rfftfreq(n, 1 / SR)
        x = irfft(rfft(x, axis=-1) * (f ** 4 / (f ** 4 + (hpf * 0.8) ** 4)), n, axis=-1)
    else:
        x = fade(hp(x, hpf, 0.707), i, o)
    x = x / peak(x)
    g = 1.0
    y = x
    for _ in range(9):
        y = limit(x * g, ceil_db, circ=circ)
        d = target - loud(y, mode)
        if abs(d) < 0.06:
            break
        g *= db(np.clip(d * 1.05, -12, 12))
        if g > 400:
            break
    if mode == "mom" and not circ and body(x * g) - body(y) > crush:
        lo, hi = 0.0, 20 * np.log10(g)
        for _ in range(9):
            m = (lo + hi) / 2
            y = limit(x * db(m), ceil_db)
            if body(x * db(m)) - body(y) > crush:
                hi = m
            else:
                lo = m
        y = limit(x * db(lo), ceil_db)
    return y


# ---------------------------------------------------------------- mp3
LEAD, TAIL = 1152 * 2, 1152  # запас вокруг петли; скрыт в заголовке LAME


def _crc16(data):
    c = 0
    for b in data:
        c ^= b
        for _ in range(8):
            c = (c >> 1) ^ 0xA001 if c & 1 else c >> 1
    return c


def encode(x, path, kbps, loop, cutoff=None):
    """mp3 через ffmpeg. Для петель в файл добавлены куски конца и начала, а заголовок LAME
    велит их отбросить: декодер отдаёт ровно период, и края закодированы без искажений."""
    X = np.atleast_2d(x)
    n = X.shape[1]
    if loop:
        X = np.concatenate([X[:, -LEAD:], X, X[:, :TAIL]], axis=1)
    pcm = np.ascontiguousarray(X.T / .95, dtype="<f4").tobytes()      # LAME сам убавляет до 0.95
    cmd = ["ffmpeg", "-v", "error", "-y", "-f", "f32le", "-ar", str(SR), "-ac", str(X.shape[0]), "-i", "-",
           "-c:a", "libmp3lame", "-b:a", f"{kbps}k", "-abr", "1", "-compression_level", "0", "-id3v2_version", "0", "-write_id3v1", "0",
           "-map_metadata", "-1"]
    if cutoff:
        cmd += ["-cutoff", str(cutoff)]
    subprocess.run(cmd + [path], input=pcm, check=True)
    if loop:
        b = bytearray(open(path, "rb").read())
        i = max(b[:200].find(b"Info"), b[:200].find(b"Xing"))
        assert i > 0, "нет заголовка LAME"
        q = i + 120 + 21
        v = b[q] << 16 | b[q + 1] << 8 | b[q + 2]
        d, p = v >> 12, v & 4095
        d, p = d + LEAD, p + TAIL
        assert d < 4096 and p < 4096
        v = d << 12 | p
        b[q:q + 3] = bytes([v >> 16, v >> 8 & 255, v & 255])
        b[i + 154:i + 156] = struct.pack(">H", _crc16(bytes(b[:i + 154])))
        open(path, "wb").write(b)
    return n / SR


def decode(path):
    ch = int(subprocess.run(["ffprobe", "-v", "error", "-show_entries", "stream=channels", "-of", "csv=p=0", path],
                            capture_output=True, text=True, check=True).stdout.strip())
    raw = subprocess.run(["ffmpeg", "-v", "error", "-i", path, "-f", "f32le", "-ac", str(ch), "-"], capture_output=True, check=True).stdout
    return np.frombuffer(raw, "<f4").reshape(-1, ch).T.astype(float)


# ---------------------------------------------------------------- картинки для проверки
def spectro(x, title="", w=520, h=170, fmax=16000):
    """Спектрограмма (лог. частота) + волна -> PIL.Image."""
    from PIL import Image, ImageDraw
    m = np.atleast_2d(x).mean(0)
    nfft = 2048
    hop = max(1, (len(m)) // w)
    y = np.pad(m, nfft // 2)
    idx = np.arange(w) * hop
    idx = idx[idx + nfft <= len(y)]
    S = np.abs(rfft(y[idx[:, None] + np.arange(nfft)] * np.hanning(nfft), axis=1)) / (nfft / 4)
    f = np.geomspace(35, fmax, h)
    b = np.clip(f / SR * nfft, 0, nfft // 2 - 1)
    G = S[:, b.astype(int)] * (1 - b % 1) + S[:, np.minimum(b.astype(int) + 1, nfft // 2)] * (b % 1)
    D = np.clip((20 * np.log10(G + 1e-9) + 95) / 80, 0, 1).T[::-1]
    img = np.zeros((h, w, 3), np.uint8)
    pal = np.array([[0, 0, 0], [30, 8, 60], [130, 20, 90], [220, 70, 40], [250, 180, 50], [255, 255, 220]], float)
    q = D * 5
    k = np.minimum(q.astype(int), 4)
    c = pal[k] + (pal[k + 1] - pal[k]) * (q - k)[..., None]
    img[:, :c.shape[1]] = c.astype(np.uint8)
    im = Image.new("RGB", (w, h + 56), (12, 12, 14))
    im.paste(Image.fromarray(img), (0, 14))
    dr = ImageDraw.Draw(im)
    for fl in (100, 300, 1000, 3000, 10000):
        yy = 14 + h - 1 - int(np.log(fl / 35) / np.log(fmax / 35) * h)
        dr.line([(0, yy), (5, yy)], fill=(120, 255, 160))
        dr.text((7, yy - 5), str(fl), fill=(120, 255, 160))
    s = max(1, len(m) // w)
    for i in range(w):
        q = m[i * s:(i + 1) * s]
        if len(q):
            dr.line([(i, h + 35 - q.max() * 20), (i, h + 35 - q.min() * 20)], fill=(140, 200, 255))
    dr.text((3, 1), f"{title}  {len(m) / SR:.2f}s", fill=(255, 255, 255))
    return im


def sheet(items, path, cols=3, **kw):
    from PIL import Image
    ims = [spectro(x, t, **kw) for t, x in items]
    W, H = ims[0].size
    rows = (len(ims) + cols - 1) // cols
    S = Image.new("RGB", (cols * (W + 4), rows * (H + 4)), (40, 40, 40))
    for i, im in enumerate(ims):
        S.paste(im, ((i % cols) * (W + 4), i // cols * (H + 4)))
    os.makedirs(os.path.dirname(path), exist_ok=True)
    S.save(path)
