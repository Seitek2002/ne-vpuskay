"""Музыка: тема меню, нарастающее напряжение, финал; короткие музыкальные удары.
Тема одна: мотив «ля - си-бемоль - ля - фа», в меню он в ре миноре на расстроенном пианино,
в финале тот же мотив в фа мажоре. Все хвосты завёрнуты по кругу, петли бесшовные."""
from fx import *


def _roll(r, ms=12):
    return r.normal(0, ms) * 1e-3


class Keys:
    """Пианино с кэшем нот."""
    def __init__(self, r, detune, dark, thunk=.25):
        self.r, self.k, self.c = r, dict(detune=detune, dark=dark, thunk=thunk), {}

    def note(self, m, vel, dur):
        q = (m, round(vel * 10), round(dur, 1))
        if q not in self.c:
            y = piano(m, q[1] / 10, q[2], self.r, **self.k)
            self.c[q] = pan(y, np.clip((m - 62) / 34, -.6, .6))
        return self.c[q]


# ---------------------------------------------------------------- меню
@snd("music_menu", -20, "int", 80, True, -2.0)
def music_menu(r):
    beat, d = 1.0, 64.0
    n = N(d)
    K = Keys(r, 13, 1.75, .35)
    Pn = np.zeros((2, n))
    mel = [  # такт, доля, нота, длина, сила
        (1, 0, "A4", 1.5, .52), (1, 1.5, "Bb4", .5, .40), (1, 2, "A4", 2, .46),
        (2, 0, "F4", 1.5, .44), (2, 1.5, "G4", .5, .36), (2, 2, "E4", 2, .42),
        (3, 0, "D4", 1, .42), (3, 1, "F4", 1, .40), (3, 2, "Bb4", 2, .50),
        (4, 0, "A4", 1.5, .46), (4, 1.5, "G4", .5, .36), (4, 2, "E4", 2, .38),
        (5, 0, "A4", 1.5, .52), (5, 1.5, "Bb4", .5, .42), (5, 2, "A4", 2, .46),
        (6, 0, "D5", 1.5, .56), (6, 1.5, "C5", .5, .42), (6, 2, "A4", 2, .46),
        (7, 0, "Bb4", 1.5, .50), (7, 1.5, "G4", .5, .40), (7, 2, "Eb4", 2, .44),
        (8, 0, "E4", 2, .42), (8, 2, "C#4", 2, .36),
        (9, 0, "D5", 1, .55), (9, 1, "Bb4", 1, .46), (9, 2, "G4", 2, .46),
        (10, 0, "A4", 1.5, .48), (10, 1.5, "F4", .5, .38), (10, 2, "D4", 2, .42),
        (11, 0, "G4", 1, .46), (11, 1, "Bb4", 1, .48), (11, 2, "Eb5", 2, .58),
        (12, 0, "D5", 1, .52), (12, 1, "C#5", 3, .54),
        (13, 0, "Bb4", 1.5, .48), (13, 1.5, "A4", .5, .38), (13, 2, "G4", 2, .42),
        (14, 0, "F4", 1, .40), (14, 1, "E4", 1, .38), (14, 2, "C#4", 2, .38),
        (15, 0, "D4", 4, .42), (15, 2, "A5", 2, .26),
        (16, 1, "Eb6", 3, .20), (16, 2.5, "D6", 2, .17)]
    lh = {1: "D2 A2 F3 A2", 2: "C2 A2 F3 A2", 3: "Bb1 F2 D3 F2", 4: "A1 E2 C#3 G3", 5: "D2 A2 F3 A2", 6: "F2 C3 A3 C3",
          7: "Eb2 Bb2 G3 Bb2", 8: "A1 E2 C#3 G2", 9: "G1 D2 Bb2 D3", 10: "F2 A2 D3 A2", 11: "Eb2 G2 Bb2 G2", 12: "A1 E2 G2 C#3",
          13: "Bb1 D2 G2 D3", 14: "A1 C#2 Bb2 E3", 15: "D2 A2 D3 F3", 16: "D1 - - -"}
    for bar, b, m, L, v in mel:
        t = ((bar - 1) * 4 + b) * beat + _roll(r, 16) + (.035 if b == 2 else 0)
        putw(Pn, K.note(nn(m), v, min(7.0, 4.0 + L)), t, 1.15)
        if bar in (9, 10, 11) and b == 0:                       # октава тенью
            putw(Pn, K.note(nn(m) - 12, v * .6, 5.0), t + .02, .5)
    for bar, s in lh.items():
        for i, m in enumerate(s.split()):
            if m != "-":
                putw(Pn, K.note(nn(m), (.42 if i == 0 else .28) * r.uniform(.9, 1.08), 6.5 if i == 0 else 4.0), (bar - 1) * 4 + i + _roll(r, 14), .62 if i == 0 else .74)
    S = np.zeros((2, n))
    low = ["D2 A2", "C2 A2", "Bb1 F2", "A1 E2", "D2 A2 F3", "F2 C3 A3", "Eb2 Bb2 G3", "A1 E2 C#3", "G1 D2 Bb2", "F2 D3 A3", "Eb2 Bb2 G3", "A1 G2 C#3",
           "Bb1 G2 D3", "A1 G2 Bb2", "D2 A2 D3", "D1 A2"]
    dyn = [.62, .62, .66, .70, .68, .75, .84, .70, .92, .85, 1.0, 1.0, .85, .80, .72, .66]
    for i, c in enumerate(low):
        for j, m in enumerate(c.split()):
            mm = nn(m)
            b = "bass" if mm < 43 else "cello"
            y = strings(mm, 3.7, r, 5, 1.0, 1.5, 620 if mm < 43 else 900 + 300 * dyn[i], body=b, bow=.035, det=8)
            putw(S, y, i * 4 - .25, dyn[i] * (1.0 if j == 0 else .62))
    hi = [(5, "A4", 7.5, .35), (7, "Bb4", 3.6, .4), (8, "A4", 3.6, .35), (9, "D5", 3.7, .5), (10, "C5", 3.7, .45), (11, "Bb4", 3.7, .5), (12, "A4", 3.8, .5),
          (13, "G4", 3.8, .4), (14, "G4", 3.6, .4), (15, "F4", 6.5, .35)]
    for bar, m, L, g in hi:                                     # скрипки у подставки, как сквозняк
        putw(S, strings(nn(m), L, r, 5, 1.4, 1.6, 2100, body="violin", bow=.10, det=11, vib=.004), (bar - 1) * 4 - .3, g * .42)
    for bar, m, g in ((4, "D6", .3), (8, "A5", .3), (12, "Bb5", .35), (16, "Eb5", .3)):     # фальшивый флажолет в конце фразы
        putw(S, strings(nn(m) + .35, 3.0, r, 3, 1.5, 1.5, 3800, body="violin", bow=.12, det=16, vib=.002), (bar - 1) * 4, g * .16)
    A = np.zeros((2, n))
    A += wide_noise(n, r) * .005
    for t, g in ((15.2, .8), (30.6, 1), (47.1, .8), (61.5, 1)):   # лифт проехал где-то в шахте
        putw(A, np.stack([thump(74, 40, 1.0, .7, .05)] * 2), t, .20 * g)
        putw(A, pan(lp(steel_hit(r, .3, .5, 1.0, 4, .6, 4), 420), .3), t + .02, .16 * g)
    for t, f in ((22.0, 170), (54.5, 230)):
        s = stickslip(1.8, [(0, f), (.9, f * 1.5), (1.8, f * 1.1)], r, [(410, 7, 1), (890, 9, .7), (1500, 11, .4)], .07)
        putw(A, pan(lp(s, 1500) * np.sin(np.pi * np.arange(len(s)) / len(s)) ** 2, -.5), t, .035)
    Pn = eq(Pn, ("hs", 4500, .7, -5), circ=True)
    S = eq(S, ("ls", 120, .7, -6), ("hs", 700, .7, 3), circ=True)
    y = rev(Pn, "hall", .22, .90, circ=True) + rev(S, "hall", .30, .60, circ=True) * .68 + rev(A, "shaft", .7, .3, circ=True)
    y = eq(y, ("ls", 110, .7, -3), ("pk", 900, .7, 2), ("hs", 2200, .7, 3), circ=True)
    y = wow(y, .55, 32, .05, 380, r)                            # старая плёнка плывёт
    return comp(y / peak(y), -20, 1.8, .02, .3, circ=True)


def wide_noise(n, r):
    a, b = (shaped(n, lambda f: (f > 60) / (1 + (f / 700) ** .7), r) for _ in range(2))
    return np.stack([a + .7 * b, a - .7 * b])


# ---------------------------------------------------------------- напряжение
@snd("music_tension", -20, "int", 80, True, -1.5)
def music_tension(r):
    beat, d = .75, 48.0
    n = N(d)
    T = lambda bar, b=0.0: ((bar - 1) * 4 + b) * beat  # noqa: E731
    up = lambda bar, b=0.0: (((bar - 1) * 4 + b) / 64)  # noqa: E731  положение 0..1
    D = np.zeros((2, n))                    # сухие низы
    X = np.zeros((2, n))                    # в реверберацию
    for bar in range(1, 17):                # сердце
        for b, g in ((0, 1), (.5, .6), (2, .9), (2.5, .55)):
            u = up(bar, b)
            k = put(thump(88, 41, .6, .34, .035), thump(190, 84, .25, .13, .02), 0, .35)
            putw(D, np.stack([k, k]), T(bar, b), (.34 + .42 * u) * g)
            if bar >= 13 and b in (0, 2):
                putw(D, np.stack([thump(120, 50, .4, .2)] * 2), T(bar, b + 1.5), .35)
    pat = ["D2", "D2", "Eb2", "D2", "F2", "D2", "Eb2", "C#2"]   # остинато виолончелей
    for m, g in ((38, .42), (44, .22), (50, .20)):              # тёмная нота с первого такта, чтобы слой не проваливался
        putw(X, strings(m, 47.0, r, 5, 2.0, 1.0, 1100, body="cello", bow=.06, det=9), 0, g)
    putw(X, strings(86, 11.0, r, 3, 3.0, 2.0, 5000, body="violin", bow=.10, det=16, vib=.002, cres=[(0, .3), (8, 1), (13, .2)]), 1.0, .10)
    putw(X, strings(87, 11.0, r, 3, 3.0, 2.0, 5000, body="violin", bow=.10, det=16, vib=.002, cres=[(0, .3), (8, 1), (13, .2)]), 13.0, .12)
    cache = {}
    for bar in range(3, 17):
        for i in range(8):
            u = up(bar, i / 2)
            m = nn(pat[i]) + (12 if bar >= 9 and i % 2 else 0)
            key = (m, i % 2, bar >= 9)
            if key not in cache:
                cache[key] = [strings(m, .13, r, 5, .012, .22, 1500 if bar < 9 else 2300, body="cello", bow=.22, det=9, vib=0) for _ in range(3)]
            g = (.25 + 1.0 * u ** 1.2) * (1.15 if i in (0, 4) else .8)
            putw(X, cache[key][(i * 7 + bar) % 3], T(bar, i / 2) + _roll(r, 5), g)
            if bar >= 13:                   # шестнадцатые под конец
                putw(X, cache[key][(i + bar) % 3], T(bar, i / 2 + .25) + _roll(r, 5), g * .55)
    for bar in range(2, 17):                # часы в стене
        for i in range(8 if bar < 11 else 16):
            q = i / 2 if bar < 11 else i / 4
            k = tick(r, np.array([1850, 2900, 4300]) * (1 if i % 2 else 1.18), .03, .08, .15)
            putw(X, pan(k, .5 if i % 2 else -.5), T(bar, q), (.035 + .07 * up(bar)) * (1 if i % 2 == 0 else .6))
    for bar, ms, L in ((5, (50, 51), 12), (9, (50, 51, 56), 12), (13, (50, 51, 56, 57), 11.6)):       # тёмный кластер
        for m in ms:
            u = up(bar)
            putw(X, strings(m, L, r, 5, 2.5, .5, 900 + 1300 * u, body="cello", bow=.05, det=10, trem=0 if bar < 9 else .6,
                            cres=[(0, .45), (L, 1.0), (L + .5, 1)]), T(bar) - .3, .30 + .30 * u)
    L = 6 * 4 * beat - .1                   # скрипки ползут вверх
    for i, m in enumerate((69, 70, 73, 74, 75, 80)):
        putw(X, strings(m, L, r, 4, 4.0, .10, 5200, body="violin", bow=.06, det=16, trem=.7, vib=.003,
                        cres=[(0, .12), (L * .6, .5), (L + .1, 1.0)], gliss=[(0, 0), (L * .35, .5), (L, 9 + i * .7)]), T(11), .52)
    K = Keys(r, 15, 1.3, .3)
    for bar, g in ((1, 1.0), (5, .7), (9, .8), (11, .6), (13, .9), (14, .8), (15, .95), (16, 1.0)):
        for m in ("D1", "Ab1", "D2"):
            putw(X, K.note(nn(m), .8, 6.0), T(bar) + _roll(r, 4), .55 * g)
    for bar, b, g, p in ((4, 3, .5, .6), (8, 2, .7, -.6), (10, 3, .5, .5), (12, 2, .9, .3), (14, 2, .8, -.4), (15, 3, .9, .6), (16, 2, 1.0, -.2), (16, 3, 1.0, .4)):
        putw(X, pan(steel_hit(r, r.uniform(.2, .8), r.uniform(.2, .8), 1.2, 1.5, .9, 7), p), T(bar, b), .30 * g)
    for bar, f, g in ((7, 520, .5), (12, 760, .8), (15, 990, 1.0)):
        s = stickslip(2.2, [(0, f * .8), (1.6, f * 1.25), (2.2, f)], r, [(740, 8, 1), (1650, 10, .7), (2900, 11, .4)], .05)
        putw(X, pan(s * np.sin(np.pi * np.arange(len(s)) / len(s)) ** 2, r.uniform(-.7, .7)), T(bar), .10 * g)
    m = N(4 * 4 * beat)                     # вихрь в конце, обрывается в удар первого такта
    w = np.stack([tvbp(white(m, r), [(0, 260), (8, 1100), (12, 4600)], 1.3) for _ in range(2)])
    e = np.linspace(0, 1, m) ** 2.6
    e[-N(.02):] *= np.linspace(1, 0, N(.02))
    putw(X, w / np.std(w) * e, T(13), .16)
    boom = thump(120, 30, 2.6, 2.0, .06, r, .5)
    putw(D, np.stack([boom, boom]), 0, 1.0)
    putw(X, pan(steel_hit(r, .4, .4, 1.4, 2.5, 1.0, 5), 0), 0, .45)
    y = D * .55 + rev(X, "hall", .24, .90, circ=True)
    y = eq(y, ("ls", 100, .7, -3), ("pk", 800, .7, 2.5), ("hs", 2500, .7, 2), circ=True)
    # игра держит этот слой включённым всё время и может войти в любой такт: нарастает плотность и верх,
    # а громкость от начала к концу растёт умеренно, без провала в первых тактах
    y = y * db(P([(0, 0), (1.2, 0), (4.5, 8.5), (12, 7), (24, 4.5), (36, 2.0), (45, 0), (48, 0)], n, d))
    return comp(drive(y / peak(y), 1.6, .05), -18, 1.8, .01, .2, circ=True)


# ---------------------------------------------------------------- финал
@snd("music_end", -20, "int", 80, True, -2.0)
def music_end(r):
    beat, d = .875, 56.0
    n = N(d)
    K = Keys(r, 4.5, 1.9, .30)
    Pn, S, Ce = np.zeros((2, n)), np.zeros((2, n)), np.zeros((2, n))
    T = lambda bar, b=0.0: ((bar - 1) * 4 + b) * beat  # noqa: E731
    mel = [(1, 0, "A4", 1.5, .44), (1, 1.5, "Bb4", .5, .34), (1, 2, "A4", 2, .40),
           (2, 0, "G4", 1.5, .40), (2, 1.5, "A4", .5, .33), (2, 2, "G4", 2, .37),
           (3, 0, "F4", 1, .38), (3, 1, "A4", 1, .38), (3, 2, "D5", 2, .47),
           (4, 0, "C5", 1.5, .43), (4, 1.5, "Bb4", .5, .34), (4, 2, "F4", 2, .37),
           (5, 0, "A4", 1.5, .44), (5, 1.5, "C5", .5, .38), (5, 2, "F5", 2, .52),
           (6, 0, "E5", 1, .46), (6, 1, "D5", 1, .42), (6, 2, "Bb4", 2, .40),
           (7, 0, "C5", 1.5, .43), (7, 1.5, "Bb4", .5, .34), (7, 2, "A4", 2, .38), (8, 0, "G4", 4, .38),
           (9, 0, "D5", 1.5, .48), (9, 1.5, "F5", .5, .42), (9, 2, "Bb5", 2, .54),
           (10, 0, "A5", 1.5, .50), (10, 1.5, "G5", .5, .40), (10, 2, "F5", 2, .44),
           (11, 0, "D5", 1, .44), (11, 1, "E5", 1, .42), (11, 2, "F5", 2, .46),
           (12, 0, "A4", 1, .38), (12, 1, "D5", 1, .42), (12, 2, "C5", 2, .42),
           (13, 0, "Bb4", 1.5, .42), (13, 1.5, "A4", .5, .33), (13, 2, "G4", 2, .37),
           (14, 0, "A4", 1.5, .38), (14, 1.5, "G4", .5, .30), (14, 2, "E4", 2, .33), (15, 0, "F4", 4, .38), (15, 2, "C5", 2, .24), (16, 0, "A5", 4, .22)]
    ch = {1: "F2 C3 A3 C3", 2: "E2 C3 G3 C3", 3: "D2 A2 F3 A2", 4: "Bb1 F2 D3 F2", 5: "A1 F2 C3 F3", 6: "G1 D2 Bb2 F3", 7: "C2 G2 E3 G2", 8: "C2 G2 Bb2 E3",
          9: "Bb1 F2 D3 F3", 10: "A1 F2 C3 A3", 11: "G1 D2 Bb2 F3", 12: "D2 A2 F3 A2", 13: "Bb1 F2 D3 F2", 14: "C2 G2 E3 G2", 15: "F2 C3 A3 C3", 16: "F1 C3 F3 -"}
    for bar, b, m, L, v in mel:
        t = T(bar, b) + _roll(r, 14)
        putw(Pn, K.note(nn(m), v, min(6.5, 3.6 + L)), t, 1.15)
        if 9 <= bar <= 12 or bar == 16:       # челеста подхватывает
            f = hz(nn(m) + (12 if nn(m) < 77 else 0))
            c = modal(f * np.array([1, 1.001, 2.0, 3.0, 4.02]), [1.4, 1.3, .6, .3, .15], [.7, .4, .18, .08, .05], 1.6, r, 1.2)
            putw(Ce, pan(c, r.uniform(-.4, .4)), t + .01, .11)
    for bar, s in ch.items():
        for i, m in enumerate(s.split()):
            if m != "-":
                putw(Pn, K.note(nn(m), (.38 if i == 0 else .24) * r.uniform(.9, 1.08), 5.5 if i == 0 else 3.6), T(bar, i) + _roll(r, 12), .62 if i == 0 else .75)
    dyn = [.35, .4, .5, .55, .65, .7, .65, .6, .95, 1.0, .95, .85, .75, .65, .5, .4]
    for bar, s in ch.items():
        q = [x for x in s.split() if x != "-"]
        for j, m in enumerate(dict.fromkeys(q[:3])):
            mm = nn(m) + (12 if j == 2 else 0)
            putw(S, strings(mm, 4 * beat - .25, r, 6, 1.1, 1.6, 700 if mm < 43 else 1250, body="bass" if mm < 43 else "cello", bow=.02, det=5), T(bar) - .3, dyn[bar - 1] * (.8 if j == 0 else .6))
    for bar, m, L in ((5, "C5", 2), (7, "Bb4", 2), (9, "D5", 1), (10, "C5", 1), (11, "Bb4", 1), (12, "A4", 1), (13, "F4", 1), (14, "E4", 1), (15, "F4", 2)):
        putw(S, strings(nn(m), L * 4 * beat - .3, r, 6, 1.4, 1.8, 2000, body="violin", bow=.03, det=6), T(bar) - .3, dyn[bar - 1] * .42)
    S = eq(S, ("ls", 120, .7, -6), ("hs", 700, .7, 2), circ=True)
    y = rev(Pn, "hall", .22, .9, circ=True) + rev(S, "hall", .32, .55, circ=True) * .56 + rev(lp(Ce, 6000, circ=True), "hall", .5, .7, circ=True)
    y = y + wide_noise(n, r) * peak(y) * .0035
    y = eq(y, ("ls", 110, .7, -3), ("pk", 900, .7, 1.5), ("hs", 2200, .7, 3), circ=True)
    y = wow(y, .22, 20, .02, 250, r)
    return comp(y / peak(y), -20, 1.6, .02, .3, circ=True)


# ---------------------------------------------------------------- короткие удары
def cluster(r, ms, dur, cut=5000, a=.012, rel=.9, body="violin", **kw):
    return sum(strings(m, dur, r, 4, a, rel, cut, body=body, det=14, **kw) for m in ms).mean(0)


def hit(C, r, t=0.0, g=1.0, dec=1.1, room="hall", wet=.24, dr=1.5, lo=-7, o=.4):
    """Общая отделка удара: щелчок в начале, быстрый спад, меньше мутного низа, больше середины."""
    n = len(C)
    q = tt(n) - t
    e = np.where(q < 0, 1, .34 + .66 * np.exp(-np.maximum(q, 0) / (dec * .30)))
    C = norm(tone(C, lo, 3, 3, flo=95, fmid=500)) * e
    put(C, nburst(r, 500, 9000, .2, .05, .0004), t, .50 * g)
    put(C, norm(modal([410, 730, 1190, 1870, 2960], .10, [1, .9, .7, .5, .35], .3, r, .5)), t, .40 * g)
    return fade(rev(drive(C, dr), room, wet), .0004, o)


ST = dict(lufs=-13, kbps=72)


@snd("stinger1", **ST)
def stinger1(r):
    """Скрипичный визг в лоб и низкое пианино."""
    C = canvas(2.2)
    c = cluster(r, (76, 77, 82, 83, 88), .35, 6500, .008, 1.4, bow=.16, trem=.35)
    put(C, norm(c), .002, .85)
    for m, g in ((26, 1), (27, .8), (38, .6), (44, .5)):
        put(C, piano(m, .95, 2.1, r, 14, .9, .5), .002, .6 * g)
    put(C, thump(130, 36, 1.2, .8, .05, r, .5), .002, .9)
    put(C, steel_hit(r, .4, .4, 1.0, 1.5, .6, 7), .002, .30)
    return hit(C, r, .001)


@snd("stinger2", **ST)
def stinger2(r):
    """Обратный вдох и медный кластер."""
    C = canvas(2.3)
    n = N(.26)
    sw = tvbp(white(n, r), [(0, 400), (.26, 3500)], 1.2) * np.linspace(0, 1, n) ** 2.5
    put(C, norm(sw), 0, .55)
    m = N(1.9)
    y = np.zeros(m)
    for k in (33, 34, 40, 45, 46):
        for dt in (-7, 5):
            y += saw(np.full(m, hz(k + dt / 100) / SR) * (1 - .015 * np.linspace(0, 1, m) ** 2))
    y = tvlp(drive(y / 6, 1.8), [(0, 600), (.05, 4200), (.5, 1500), (1.9, 260)], 4, .5) * P([(0, 0), (.012, 1), (.5, .7), (1.9, 0)], m, 1.9)
    put(C, norm(y), .26, .95)
    put(C, thump(110, 33, 1.4, 1.0, .06, r, .4), .26, .9)
    put(C, norm(cluster(r, (71, 72, 78), .8, 3800, .02, .9, bow=.1, trem=.6)), .27, .35)
    put(C, nburst(r, 600, 8000, .4, .2), .26, .25)
    return hit(C, r, .259)


@snd("stinger3", **ST)
def stinger3(r):
    """Скрипки съезжают вниз, как падающий трос."""
    C = canvas(2.1)
    y = 0
    for i, m in enumerate((93, 91, 88, 86, 81)):
        y = y + strings(m, .9, r, 3, .010, 1.0, 7000, body="violin", bow=.2, det=18, gliss=[(0, 0), (.12, .4), (1.9, -9 - 2.5 * i)]).mean(0)
    put(C, norm(y), .002, .8)
    for m, g in ((32, 1), (38, .8), (56, .5), (57, .5)):
        put(C, piano(m, .9, 2.0, r, 16, .9, .5), .002, .6 * g)
    put(C, thump(150, 40, 1.0, .7, .04, r, .6), .002, .8)
    put(C, cable(r, 58, 1.6, 1.3), .004, .45)
    return hit(C, r, .001, dec=1.4)


@snd("stinger4", **ST)
def stinger4(r):
    """Низкий рёв контрабасов и двойной удар."""
    C = canvas(2.4)
    y = sum(strings(m, 1.1, r, 5, .02, 1.1, 2600, body="bass" if m < 40 else "cello", bow=.3, det=12, gliss=[(0, .8), (.15, 0), (2.2, -.7)]) for m in (26, 27, 33, 38, 39)).mean(0)
    put(C, drive(norm(y), 2.6, .15), .002, .8)
    for t, g in ((.002, 1), (.17, .75)):
        put(C, thump(125, 38, 1.0, .6, .04, r, .5), t, .95 * g)
        put(C, steel_hit(r, .3, .5, 1.1, 1.8, .7, 5.5), t, .5 * g)
    put(C, norm(cluster(r, (62, 63, 68, 69), .9, 4200, .05, 1.0, "cello", trem=.75, bow=.16)), .02, .75)
    C = tone(C, -3, 3, 3, flo=90, fmid=350, fhi=1600)
    return hit(C, r, .001, dec=1.5, lo=-7)


@snd("reveal", -12, kbps=80)
def reveal(r):
    """Подменыш раскрылся: лицо рвётся, кластер взлетает и падает вниз."""
    d = 2.6
    C = canvas(d)
    up = .42
    y = 0
    for i, m in enumerate((69, 70, 74, 75, 80)):
        y = y + strings(m, up - .02, r, 4, .05, .06, 6000, body="violin", bow=.12, det=14, trem=.4, cres=[(0, .15), (up, 1)], gliss=[(0, 0), (up, 7 + i)]).mean(0)
    put(C, norm(y), 0, .6)
    put(C, norm(crackle(.75, [(0, 200), (.35, 1500), (.45, 500), (.75, 0)], r, 700, 6500, 3, 1.5)), .05, .55)       # рвётся кожа
    put(C, norm(bubbles(.6, [(0, 40), (.35, 160), (.6, 20)], r, 300, 1600, 6)), .1, .3)
    a = 0
    for i, m in enumerate((88, 83, 82, 77, 76)):
        a = a + strings(m, 1.0, r, 4, .008, 1.0, 6500, body="violin", bow=.16, det=16, gliss=[(0, 0), (.25, 0), (2.0, -6 - 2 * i)], trem=.3).mean(0)
    put(C, norm(a), up, .75)
    put(C, thump(140, 34, 1.6, 1.1, .06, r, .5), up, 1.1)
    put(C, steel_hit(r, .4, .4, 1.2, 1.4, .8, 6.5), up, .45)
    for m, g in ((25, 1), (26, .8), (37, .7), (43, .5)):
        put(C, piano(m, 1.0, 2.1, r, 14, .9, .5), up, .55 * g)
    v = tract(voice(1.6, [(0, 190), (.1, 320), (.6, 210), (1.6, 70)], r, press=.9, rough=.7, roughf=42, chaos=.5, sub=.5, asp=.4), [(0, "o"), (.1, "A"), (1.6, "u")], .7)
    put(C, norm(v) * P([(0, 0), (.03, 1), (.7, .7), (1.6, 0)], len(v), 1.6), up, .45)
    return hit(C, r, up - .001, dec=1.6)
