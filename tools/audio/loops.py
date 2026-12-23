"""Бесшовные петли. Всё строится по кругу: шум из БПФ, тоны с целым числом периодов,
хвосты событий и реверберации переходят из конца в начало, поэтому стыка нет физически."""
from fx import *


def loop(name, lufs, kbps, **kw):
    return snd(name, lufs, "int", kbps, True, -2.0, **kw)


@loop("elevator_loop", -24, 64)
def elevator_loop(r):
    d = 12.0
    n = N(d)
    B = np.zeros(n)
    for f, a in ((25, .5), (50, .9), (100, 1.0), (150, .42), (200, .5), (300, .26), (400, .15), (500, .10), (600, .08), (800, .045)):
        B += a * ptone(n, f, r, .5, 5, .22, 6)
    B *= .10
    for f, a in ((296, .030), (592, .020), (889, .012), (1185, .010), (1777, .005)):   # червячная передача
        B += a * ptone(n, f, r, 5.0 * f / 296, 4, .5, 9)
    B += .085 * band(n, 34, 130, r) * (1 + .35 * lfo(n, 14, r))
    B += .045 * band(n, 250, 1500, r) * (1 + .5 * np.sin(TAU * 18 * np.arange(n) / n)) * (1 + .3 * lfo(n, 5, r))   # трос по шкиву
    B += .012 * band(n, 1800, 6000, r) * (1 + .5 * np.sin(TAU * 18 * np.arange(n) / n + 1)) ** 2
    K = np.zeros(n)
    for k in range(8):                       # стыки направляющих: «ту-тук»
        t = k * d / 8 + r.uniform(-.02, .02)
        g = r.uniform(.6, 1)
        for dt, gg in ((0, 1), (.118, .62)):
            putw(K, thump(118, 58, .3, .16, .02), t + dt, .46 * g * gg)
            putw(K, steel_hit(r, .2, r.uniform(.3, .7), .45, 3, .22, 6), t + dt, .34 * g * gg)
            putw(K, tick(r, [640, 1180, 1960, 3100], .05, .12, .4), t + dt + .004, .15 * g * gg)
    for k in range(16):                      # дребезг панелей
        putw(K, tick(r, r.uniform(500, 2600, 5), .06, .12, .4), r.uniform(0, d), .075 * r.uniform(.3, 1))
    C = np.zeros(n)
    for t, dd, f, g in ((1.9, .9, [(0, 190), (.5, 330), (.9, 240)], .7), (4.6, .5, [(0, 420), (.5, 510)], .4),
                        (7.1, 1.3, [(0, 150), (.6, 210), (1.3, 360)], .85), (10.3, .7, [(0, 560), (.4, 430), (.7, 470)], .45)):
        s = stickslip(dd, f, r, [(420, 7, 1), (910, 9, .8), (1650, 11, .5), (2850, 12, .25)], .06)
        putw(C, s * np.sin(np.pi * np.arange(len(s)) / len(s)) ** 1.5, t, .26 * g)
    y = B + rev(K, "cabin", .5, 1.3, circ=True) + rev(C, "shaft", .9, .8, circ=True) + rev(K, "shaft", .5, 0, circ=True)
    return drive(y, 1.3, .08)


@loop("lamp_buzz", -24, 56)
def lamp_buzz(r):
    d = 6.0
    n = N(d)
    t = np.arange(n) / n
    y = np.zeros(n)
    for k in range(1, 62):                   # гармоники 100 Гц, собранные дросселем в резонансы
        f = 100 * k
        a = k ** -1.05 + .22 * np.exp(-((f - 1250) / 260) ** 2) + .16 * np.exp(-((f - 2900) / 420) ** 2) + .07 * np.exp(-((f - 4700) / 600) ** 2)
        y += a * r.uniform(.55, 1.1) * ptone(n, f, r, .10, 6, .25, 5)
    y += .35 * ptone(n, 50, r) + .20 * ptone(n, 150, r) + .10 * ptone(n, 250, r)
    g = np.abs(np.sin(TAU * 50 * d * t)) ** 10
    y += .55 * band(n, 1800, 7000, r) * g * (1 + .5 * lfo(n, 11, r))      # плазма трещит на пиках сети
    sag = 1 - .55 * np.exp(-(((t * d - 2.31) / .05) ** 2)) - .4 * np.exp(-(((t * d - 2.45) / .03) ** 2)) - .35 * np.exp(-(((t * d - 4.9) / .08) ** 2))
    y = y * sag
    for tm in (2.33, 2.46, 4.93):
        putw(y, tick(r, [1870, 2940, 4620], .05, .1, .2), tm, .9)
    y = eq(y, ("pk", 230, 1.5, -3), circ=True)
    return rev(drive(y / 8, 1.4, .1), "corridor", .12, circ=True)


def wide(a, b, w=.8):
    """Стерео из двух независимых шумов: общая середина и бока."""
    return np.stack([a + w * b, a - w * b])


@loop("corridor_tone", -24, 64, cutoff=11000)
def corridor_tone(r):
    d = 24.0
    n = N(d)

    def vent(f):
        s = 1 / (1 + (f / 170) ** 1.7) * (f > 24) * np.minimum(1, (f / 75) ** 1.2)
        for c, w, g in ((86, 9, 2.6), (131, 12, 2.2), (207, 16, 1.6), (318, 26, .9), (505, 40, .5)):
            s = s + g * np.exp(-((f - c) / w) ** 2) / (1 + (f / 400))
        return s
    B = wide(shaped(n, vent, r), shaped(n, vent, r), .7) * .10
    B = B * np.stack([1 + .25 * lfo(n, 5, r), 1 + .25 * lfo(n, 5, r)])
    B += wide(band(n, 500, 2600, r), band(n, 500, 2600, r), 1) * .007 * (1 + .5 * lfo(n, 4, r))
    for f, a in ((41.2, .055), (43.6, .032), (61.7, .035), (82.3, .030), (123.4, .016)):   # низкий тон с биениями
        B += a * np.stack([ptone(n, f, r, .6, 2, .5, 3), ptone(n, f, r, .6, 2, .5, 3)])
    wh = wide(band(n, 1050, 1180, r, 8), band(n, 1050, 1180, r, 8), .6) * .004 + wide(band(n, 1580, 1700, r, 8), band(n, 1580, 1700, r, 8), .6) * .0025
    B += wh * (1 + lfo(n, 3, r))             # сквозняк посвистывает
    G = np.zeros((2, n))
    for t, dd, f, g, p in ((2.5, 3.6, [(0, 47), (1.4, 71), (3.6, 52)], 1.0, -.6), (10.4, 2.6, [(0, 92), (1.0, 78), (2.6, 104)], .6, .7),
                           (16.8, 4.2, [(0, 38), (2.0, 44), (3.1, 66), (4.2, 58)], .9, .2)):   # стонет здание
        s = stickslip(dd, f, r, [(118, 5, 1), (197, 6, 1), (311, 7, .8), (492, 8, .5), (760, 9, .22)], .09, 12, .1)
        s = lp(s, 900, .7, 2) * np.sin(np.pi * np.arange(len(s)) / len(s)) ** 1.6
        putw(G, pan(norm(s), p), t, .42 * g)
    for t, p, g in ((7.3, .8, 1), (7.62, .8, .6), (14.9, -.7, .8), (21.6, .4, .7)):           # далёкий стук по трубе
        k = modal(np.array([212, 388, 547, 921, 1390]) * r.uniform(.95, 1.05), .35, [1, .8, .6, .3, .15], .7, r, 1.8)
        putw(G, pan(norm(lp(k, 1100)), p), t, .20 * g)
    putw(G, pan(lp(steel_hit(r, .1, .5, 1.0, 3, .5, 5), 500), -.3), 19.4, .28)                # где-то хлопнула дверь
    return B + rev(G, "far", 1.35, .30, circ=True)


@loop("hell_tone", -23, 64, cutoff=11000)
def hell_tone(r):
    d = 24.0
    n = N(d)
    t = np.arange(n) / n
    swell = .72 + .28 * np.sin(TAU * 4 * t - 1.2)          # огромное дыхание, 6 секунд на цикл
    D = np.zeros((2, n))
    for f, a in ((36.7, 1), (38.9, .55), (55.1, .5), (73.5, .55), (77.9, .3), (110.4, .22), (116.6, .16)):
        D += a * np.stack([ptone(n, f, r, 1.0, 3, .45, 5), ptone(n, f, r, 1.0, 3, .45, 5)])
    D = drive(D * .30, 2.2, .25) * .20 * swell
    fire = wide(shaped(n, lambda f: (f > 28) / (1 + (f / 90) ** 1.25), r), shaped(n, lambda f: (f > 28) / (1 + (f / 90) ** 1.25), r), .8)
    fl = np.stack([1 + .55 * lfo(n, 130, r, 24) + .3 * lfo(n, 30, r, 8), 1 + .55 * lfo(n, 130, r, 24) + .3 * lfo(n, 30, r, 8)])
    F = fire * np.clip(fl, .1, 3) * .095 * (.6 + .5 * swell)
    cr = np.stack([crackle(d, 9, r, 500, 4200, 4, 3, circ=True), crackle(d, 9, r, 500, 4200, 4, 3, circ=True)]) * .10
    V = np.zeros((2, n))
    vw = ["u", "o", "a", "o", "u"]
    for k in range(11):                                     # хор стонущих
        L = r.uniform(4.0, 6.5)
        f0 = hz([38, 39, 45, 50, 51, 57, 44, 33, 56, 62, 46][k]) * r.uniform(.98, 1.02)
        q = r.uniform(.80, .94)
        y = voice(L, [(0, f0 * .97), (L * .3, f0 * 1.05), (L, f0 * q)], r, press=.45, asp=.35, vib=.012, vibf=4.6, chaos=[(0, .02), (L * .6, .10), (L, .3)], sub=.15, jitter=.02)
        y = tract(y, [(L * i / 4, v) for i, v in enumerate(vw)], r.uniform(.72, 1.0), 1.2)
        y = rmsn(y, .1) * np.sin(np.pi * np.arange(len(y)) / len(y)) ** 1.3
        if k % 3 == 2:
            y = y[::-1].copy()
        putw(V, pan(lp(y, 2600), r.uniform(-.9, .9)), k * d / 11 + r.uniform(-.6, .6), .44)
    M = np.zeros((2, n))
    for tm, dd, f, g, p in ((5.0, 3.5, [(0, 210), (1.8, 340), (3.5, 160)], 1, .6), (15.5, 4.5, [(0, 130), (2.0, 95), (4.5, 280)], 1, -.7)):
        s = stickslip(dd, f, r, [(330, 6, 1), (610, 8, .9), (1080, 9, .6), (1900, 10, .3)], .08, 14, .1)
        putw(M, pan(lp(s, 1800) * np.sin(np.pi * np.arange(len(s)) / len(s)) ** 2, p), tm, .15 * g)
    # события, чтобы «ад» жил: далёкие вопли, цепи, створ огромных ворот и чьё-то горло внизу
    W = np.zeros((2, n))
    for tm, L, f, sc, p, g in ((2.6, 1.9, [(0, 300), (.12, 520), (.8, 590), (1.3, 470), (1.9, 230)], 1.08, -.7, 1.0), (9.3, 2.3, [(0, 180), (.2, 330), (1.1, 385), (1.6, 300), (2.3, 140)], .92, .55, .9),
                               (13.6, 1.5, [(0, 420), (.1, 700), (.6, 640), (1.5, 340)], 1.16, .85, .7), (20.9, 2.6, [(0, 220), (.3, 410), (1.2, 455), (1.9, 350), (2.6, 170)], 1.0, -.35, 1.0)):
        s = voice(L, f, r, press=1, rough=.6, roughf=58, chaos=[(0, .1), (L * .5, .45), (L, .3)], sub=[(0, 0), (L * .5, .5), (L, .3)], asp=.3, wander=.022)
        s = tract(s, [(0, "o"), (.15, (780, 1420, 2550, 3600)), (L * .6, "a"), (L, "u")], sc, 2.6)
        putw(W, pan(lp(rmsn(s, .1) * PS([(0, 0), (.06, 1), (L * .55, .9), (L * .9, .15), (L, 0)], len(s), L, 30), 2900), p), tm, .55 * g)
    for tm, p, g in ((6.9, -.8, 1.0), (17.9, .75, .85)):    # цепь протащили по камню
        q = 0.0
        for _ in range(26):
            k = tick(r, np.array([870, 1430, 2260, 3350, 4900]) * r.uniform(.8, 1.25), r.uniform(.05, .13), .22, .2)
            putw(W, pan(k, p), tm + q, .20 * g * r.uniform(.25, 1))
            q += r.exponential(.05) + .012
    for tm, p in ((11.9, .1), (23.2, -.15)):                # ворота
        putw(W, pan(lp(steel_hit(r, .4, .3, 2.6, 5, 2.4, 2.6, 2600), 1500), p), tm, .27)
        putw(W, np.stack([thump(86, 34, 2.0, 1.5, .12, r, .2)] * 2), tm, .19)
    L = 3.4                                                 # зверь внизу
    s = voice(L, [(0, 38), (.8, 61), (2.2, 52), (L, 33)], r, press=1, rough=.3, roughf=17, sub=.4, chaos=.12, asp=.3, wander=.02)
    s = rmsn(tract(s, [(0, "u"), (1.0, "o"), (1.9, "a"), (L, "u")], .56, 1.1), .1) * np.sin(np.pi * np.linspace(0, 1, N(L))) ** 1.2
    putw(W, pan(lp(s, 2200), .3), 15.0, .62)
    y = (D + F) * .85 + cr + rev(V, "hall", 1.0, .55, circ=True) + rev(M, "hall", 1.1, .35, circ=True) + rev(W, "hall", .75, .45, circ=True) * 2.4
    return eq(y, ("pk", 230, .8, -2), circ=True)


@loop("rain_loop", -24, 80, cutoff=14500)
def rain_loop(r):
    d = 14.0
    n = N(d)
    sh = lambda f: (f / 500) ** .8 / (1 + (f / 500) ** .8) / (1 + (f / 4200) ** 1.3)  # noqa: E731
    B = wide(shaped(n, sh, r), shaped(n, sh, r), .9) * .060
    B = B * np.stack([1 + .16 * lfo(n, 4, r), 1 + .16 * lfo(n, 4, r)])
    B += np.stack([crackle(d, 420, r, 1400, 9500, 3.0, 4, circ=True), crackle(d, 420, r, 1400, 9500, 3.0, 4, circ=True)]) * .10
    B += np.stack([crackle(d, 45, r, 500, 2600, 4, 3, circ=True), crackle(d, 45, r, 500, 2600, 4, 3, circ=True)]) * .10
    for _ in range(85):                                     # капли по жести подоконника и стеклу
        if r.random() < .6:
            k = tick(r, np.array([610, 1130, 1720, 2890, 4100]) * r.uniform(.85, 1.25), .035, .1, r.uniform(.3, .7))
        else:
            k = glass_pane(r, r.uniform(.1, .9), r.uniform(.1, .9), .15, .8, .05)
        putw(B, pan(k, r.uniform(-.8, .8)), r.uniform(0, d), .11 * r.uniform(.15, 1) ** 1.6)
    g = bubbles(d, 26, r, 280, 1100, 5, circ=True)          # водосток слева
    B += pan(lp(g, 1500, circ=True), -.75) * .045
    for lo, hi, a, c in ((90, 260, .034, 3), (260, 620, .020, 4)):   # ветер
        B += wide(band(n, lo, hi, r, 3), band(n, lo, hi, r, 3), .6) * a * np.clip(1 + .55 * lfo(n, c, r), .35, 3)     # порыв стихает, но не выключается
    return rev(B, "cabin", .12, circ=True)


@loop("heartbeat", -21, 64, hpf=32)
def heartbeat(r):
    d = 1.0
    B = np.zeros(N(d))
    for t, g, f in ((.03, 1.0, 1.0), (.315, .72, 1.22)):
        putw(B, thump(92 * f, 48 * f, .34, .16, .035), t, .58 * g)
        putw(B, thump(205 * f, 108 * f, .18, .09, .02), t + .003, .62 * g)
        # удар клапана в груди: 150-600 Гц. Низ ноутбук и телефон не играют, без этого сердце там молчит
        k = modal(np.array([148, 221, 297, 402, 538]) * f, [.085, .075, .06, .045, .03], [1, .95, .8, .5, .28], .2, r, 5.5, phase=False)
        putw(B, norm(k), t + .004, .95 * g)
        b = norm(lp(band(N(.12), 120, 560, r), 620, .7, 2) * adsr(N(.12), .010, .07))
        putw(B, b, t + .002, .30 * g)
    return drive(B, 1.9, .15)
