"""Разовые звуки: механизмы лифта, свет, шаги, удары, стекло, интерфейс."""
from synth import *

REG = {}


def snd(name, lufs=-15.0, mode="mom", kbps=64, loop=False, ceil=-1.5, **kw):
    """Регистрация звука. Функция получает генератор случайных чисел и возвращает сигнал."""
    def deco(fn):
        REG[name] = dict(fn=fn, lufs=lufs, mode=mode, kbps=kbps, loop=loop, ceil=ceil, args=kw)
        return fn
    return deco


def many(base, count, **opt):
    def deco(fn):
        for i in range(1, count + 1):
            REG[f"{base}{i}"] = dict(fn=lambda r, i=i: fn(r, i), lufs=opt.get("lufs", -15.0), mode=opt.get("mode", "mom"),
                                     kbps=opt.get("kbps", 64), loop=False, ceil=opt.get("ceil", -1.5), args={k: v for k, v in opt.items() if k in ("hpf", "cutoff", "crush")})
        return fn
    return deco


# ---------------------------------------------------------------- гонг, двери
@snd("ding", -16, kbps=72)
def ding(r):
    C = canvas(2.3)
    f0 = 612.0
    rat = np.array([0.5, 1.0, 1.0, 1.188, 1.503, 2.004, 2.004, 2.61, 3.02, 3.02, 4.17, 5.43, 6.81, 8.2])
    det = np.array([1, 1, 1.0058, 1, 1, 1, 1.0043, 1, 1, 1.0061, 1, 1, 1, 1])
    amp = np.array([.35, .8, .66, .46, .34, .60, .52, .50, .40, .36, .34, .28, .2, .14])      # чашка звенит обертонами, а не одним тоном
    T = np.array([1.9, 2.3, 2.1, 1.3, 1.1, 1.45, 1.35, 1.0, .85, .8, .55, .40, .28, .18])
    bell = modal(f0 * rat * det, T, amp, 2.2, r, 0.35)
    bell = bell * (1 + 0.10 * np.sin(TAU * 5.1 * tt(len(bell))))
    put(C, bell, 0.012)
    # молоточек дребезжит о чашку
    for t, g in ((0.071, .20), (0.112, .12), (0.139, .07)):
        put(C, modal(f0 * rat[5:] * det[5:] * 1.003, T[5:] * .4, amp[5:], .5, r, .25), t, g)
    put(C, modal([1900, 3100, 4700, 640], [.03, .02, .015, .05], [1, .7, .5, .8], .12, r, .3), 0.0, .28)  # щелчок соленоида
    C = drive(C * 0.5, 1.4, 0.15)
    return rev(C, "cabin", .18) * .8 + rev(C, "shaft", .10, 0)


def rail_slide(r, dur, speed, rate=15.0, squeak=0.0):
    """Створка едет по ржавой направляющей: качение, ролики на стыках, дрожь листа."""
    n = N(dur)
    v = PS(speed, n, dur, 30)
    ph = np.cumsum(v) * rate / SR
    lo = band(n, 60, 260, r) * .9
    mid = band(n, 300, 1400, r) * .55
    hi = band(n, 1800, 6500, r) * .22
    grit = 1 + 0.6 * ndimage.gaussian_filter1d(r.standard_normal(n), SR * .004) * np.sqrt(SR * .004) * 1.8
    y = (lo * v + mid * v ** 1.5 * grit + hi * v ** 2.2 * np.clip(grit, 0, 3)) * .5
    y = y * (1 + 0.45 * np.sin(TAU * ph) ** 3)
    sheet_f = np.array([74, 118, 163, 241, 302, 377, 463, 588, 731, 904, 1180, 1510])
    hits = np.nonzero(np.diff(np.floor(ph * 1.0)) > 0)[0]
    for i in hits:  # ролик перескакивает стык
        g = v[i] * r.uniform(.25, .9)
        k = modal(sheet_f * r.uniform(.97, 1.03, 12), .16, r.uniform(.3, 1, 12) / (1 + sheet_f / 900), .22, r, 1.0)
        put(y, k, i / SR, g * .45)
    if squeak:
        s = stickslip(dur, [(0, 620), (dur * .5, 980), (dur, 760)], r, [(980, 14, 1), (1960, 18, .7), (3120, 20, .5), (4400, 16, .25)], .05)
        w = np.clip(ndimage.gaussian_filter1d(r.standard_normal(n), SR * .05), 0, None)
        y += squeak * s * v * w / (w.max() + 1e-9)
    return y


def motor(r, dur, f, g, whine=5.02):
    """Мотор привода: гармоники сети, свист шестерён, щётки."""
    n = N(dur)
    ff = PS(f, n, dur, 25)
    ph = np.cumsum(ff) / SR
    y = np.zeros(n)
    for k, a in ((1, 1), (2, .8), (3, .35), (4, .45), (6, .28), (8, .15), (11, .1)):
        y += a * np.sin(TAU * k * ph + r.uniform(0, 6))
    y += .30 * np.sin(TAU * whine * 2 * ph + 1.2 * np.sin(TAU * ph))
    y += .16 * np.sin(TAU * whine * 3.98 * ph + 1.0 * np.sin(TAU * ph * .5))
    y += .5 * band(n, 500, 3000, r) * (.5 + .5 * np.sin(TAU * 2 * ph)) ** 2 * .4
    return y * PS(g, n, dur, 20)


@snd("door_open", -15)
def door_open(r):
    d = 1.2
    C = canvas(d)
    lock = modal([172, 265, 418, 690, 1130, 1790, 2870], [.16, .14, .1, .08, .06, .04, .025], [1, .9, .8, .7, .6, .45, .3], .35, r, .9)
    put(C, norm(lock), 0.004, .75)
    put(C, norm(lock[::1]) * .5, 0.062, .5)
    put(C, motor(r, 1.05, [(0, 34), (.25, 58), (.85, 62), (1.05, 26)], [(0, 0), (.08, 1), (.85, .9), (1.05, 0)]), .06, .085)
    sl = rail_slide(r, 1.02, [(0, 0), (.16, .55), (.4, 1), (.75, .95), (.93, .4), (1.02, 0)], 15, .35)
    put(C, sl, .075, .42)
    put(C, norm(steel_hit(r, .1, .5, .3, 2.2, .22, 6)) + .5 * thump(120, 62, .3, .16), 1.0, .62)
    C = drive(C, 1.5)
    return fade(rev(C, "cabin", .30) + rev(C, "shaft", .10, 0), .001, .05)


@snd("door_close", -15)
def door_close(r):
    d = 1.15
    C = canvas(d)
    put(C, norm(modal([210, 340, 560, 900, 1500, 2300], .07, [1, .9, .7, .6, .4, .3], .2, r, .7)), .002, .5)
    put(C, motor(r, 1.1, [(0, 30), (.2, 52), (.9, 66), (1.1, 60)], [(0, 0), (.07, 1), (1.0, 1), (1.1, .5)], 4.7), .02, .09)
    sl = rail_slide(r, 1.12, [(0, 0), (.14, .5), (.4, .9), (.95, 1.12), (1.12, 1.1)], 17, .55)
    put(C, sl, .025, .46)
    C = drive(C, 1.5)
    return fade(rev(C, "cabin", .30) + rev(C, "shaft", .08, 0), .001, .035)


@snd("door_slam", -13.5, kbps=72)
def door_slam(r):
    C = canvas(1.25)
    a = steel_hit(r, .06, .47, 1.0, 1.7, .42, 6.5)
    b = steel_hit(r, .05, .55, 1.0, 1.2, .38, 7.1)
    put(C, a, .003, 1.0)
    put(C, b, .019, .8)
    put(C, thump(150, 48, .5, .30, .02, r, .5), .002, 1.1)
    put(C, nburst(r, 900, 5200, .12, .045), .002, .55)
    for k in range(9):  # стекло дребезжит в рамке
        t = .03 + .030 * k * r.uniform(.8, 1.2)
        put(C, glass_pane(r, r.uniform(.2, .8), r.uniform(.2, .8), .25, .35, .10), t, .28 * .72 ** k)
    put(C, norm(modal([310, 486, 1240, 2210, 3480], .05, [1, .8, .9, .6, .4], .15, r, .4)), .115, .32)  # защёлка
    C = drive(tone(C, -4, 5, 5, fmid=450), 2.2, .08)
    return fade(rev(C, "cabin", .28) + rev(C, "shaft", .22, 0), .0005, .12)


# ---------------------------------------------------------------- кнопки и реле
def tick(r, f, t60, dur=.12, pulse=.25, a=None):
    f = np.array(f, float)
    return norm(modal(f, t60, a if a is not None else 1 / (1 + f / 2500), dur, r, pulse))


@snd("button", -16, hpf=70, crush=6)
def button(r):
    """Большая кнопка в железной панели: щелчок, глухой ход пружины, панель отзывается, кнопка отскакивает."""
    C = canvas(.36)
    put(C, tick(r, [285, 610, 1420, 2380, 3850, 5600], [.04, .035, .024, .018, .012, .008]), .002, .8)
    put(C, thud(r, 128, .2, .095), .003, .95)
    put(C, norm(modal([176, 263, 391, 584, 866, 1290], [.15, .13, .10, .08, .05, .035], [1, .9, .8, .6, .4, .25], .25, r, 1.2)), .003, .55)
    put(C, nburst(r, 1500, 7000, .03, .012), .001, .22)
    put(C, tick(r, [340, 790, 1810, 3020, 4700], [.03, .025, .018, .012, .008]), .102, .42)
    put(C, thud(r, 170, .1, .05), .102, .25)
    put(C, nburst(r, 600, 3000, .09, .08, .02), .008, .05)
    return fade(rev(C, "cabin", .16), .0004, .06)


@snd("button_dead", -16)
def button_dead(r):
    C = canvas(.55)
    put(C, thump(170, 92, .14, .08, .02), .002, .9)
    put(C, tick(r, [230, 410, 830, 1350], [.05, .04, .03, .02], pulse=.8), .002, .8)
    put(C, tick(r, [250, 450, 870, 1500], [.04, .03, .02, .02], pulse=.8), .105, .5)
    n = N(.27)  # контакт искрит, но цепи нет
    z = np.sign(np.sin(TAU * 100 * tt(n))) * .5 + .5
    b = bp(white(n, r), 2300, .8) * z * r.uniform(.4, 1, 60)[np.minimum((tt(n) * 200).astype(int), 59)]
    put(C, b * P([(0, 0), (.01, 1), (.12, .6), (.16, .05), (.18, .8), (.27, 0)], n, .27), .13, .30)
    put(C, lp(z - .5, 900) * P([(0, 0), (.02, 1), (.2, .8), (.27, 0)], n, .27), .13, .35)
    return fade(rev(C, "cabin", .22), .0004, .08)


@snd("relay", -18, crush=5)
def relay(r):
    C = canvas(.34)
    put(C, tick(r, [520, 980, 1750, 2900, 4300, 6700], [.05, .045, .03, .022, .016, .01], .2), .002, 1.0)
    for t, g in ((.0135, .5), (.0215, .28), (.027, .15)):  # контакты подпрыгивают
        put(C, tick(r, [1250, 2650, 4100, 6900], [.02, .016, .012, .008], .1, .15), t, g)
    put(C, thump(260, 130, .1, .06), .002, .55)
    put(C, norm(modal([188, 296, 431, 655, 1015], [.22, .2, .16, .12, .08], [1, .8, .7, .5, .3], .3, r, 1.0)), .003, .4)
    return fade(rev(C, "cabin", .25), .0004, .08)


def cable(r, f0, dur, t60, B=.0009, pulse=1.5):
    """Дрожь стального троса: негармоничная струна."""
    k = np.arange(1, 26)
    return norm(modal(k * f0 * np.sqrt(1 + B * k * k), t60 / (1 + .13 * k), np.abs(np.sin(k * .52)) / k ** .7, dur, r, pulse))


@snd("start_move", -15)
def start_move(r):
    C = canvas(1.7)
    put(C, tick(r, [310, 520, 980, 1750, 2900], [.09, .07, .05, .03, .02], .2, .5), .002, .55)
    put(C, thump(95, 41, .8, .5, .05, r, .25), .085, 1.1)
    put(C, steel_hit(r, .3, .5, .9, 4, .5, 4.2), .085, .6)
    put(C, cable(r, 31, 1.4, 1.2), .09, .55)
    put(C, cable(r, 46.7, 1.2, .9), .115, .4)
    put(C, motor(r, 1.55, [(0, 14), (.35, 32), (.9, 48), (1.55, 50)], [(0, 0), (.1, .8), (.5, 1), (1.1, .8), (1.55, 0)]), .1, .16)
    s = stickslip(.55, [(0, 210), (.25, 390), (.55, 300)], r, [(410, 6, 1), (860, 9, .8), (1540, 11, .5), (2700, 12, .3)], .07)
    put(C, s * P([(0, 0), (.08, 1), (.35, .7), (.55, 0)], len(s), .55), .16, .22)
    C = drive(tone(C, -5, 6, 5, fmid=350), 1.9, .05)
    return fade(rev(C, "cabin", .22) + rev(C, "shaft", .30, 0), .0008, .35)


@snd("stop_move", -15)
def stop_move(r):
    C = canvas(1.6)
    put(C, motor(r, .75, [(0, 50), (.35, 34), (.75, 9)], [(0, .0), (.05, .9), (.4, .8), (.75, 0)]), 0, .16)
    s = stickslip(.42, [(0, 720), (.2, 560), (.42, 330)], r, [(700, 8, 1), (1420, 11, .8), (2500, 13, .45), (3900, 12, .2)], .05)
    put(C, s * P([(0, 0), (.05, .8), (.3, 1), (.42, 0)], len(s), .42), .05, .26)
    put(C, thump(110, 44, .7, .42, .04, r, .3), .455, 1.1)
    put(C, steel_hit(r, .35, .4, .9, 3, .42, 4.6), .455, .75)
    put(C, cable(r, 37, 1.0, .9), .46, .4)
    put(C, thump(70, 46, .4, .25, .04), .70, .35)  # кабину качнуло
    put(C, steel_hit(r, .5, .3, .4, 4, .2, 5), .70, .18)
    C = drive(tone(C, -5, 6, 5, fmid=350), 1.9, .05)
    return fade(rev(C, "cabin", .22) + rev(C, "shaft", .28, 0), .004, .3)


# ---------------------------------------------------------------- свет
def zap(r, dur, f=100, dens=1.0):
    """Электрический разряд: треск, запертый сетью 100 Гц."""
    n = N(dur)
    t = tt(n)
    g = np.maximum(0, np.sin(TAU * f / 2 * t + r.uniform(0, 3))) ** 6 + np.maximum(0, -np.sin(TAU * f / 2 * t)) ** 6
    x = hp(white(n, r), 900) * g * (r.random(n) < .5)
    hum = np.sign(np.sin(TAU * f * t)) * .22 + .3 * saw(np.full(n, f / SR))
    return (x * dens + lp(hum, 2500)) * np.exp(-t / dur * 1.2)


@snd("lamp_flicker", -17)
def lamp_flicker(r):
    C = canvas(1.0)
    for t, d, g in ((.003, .05, 1), (.11, .03, .6), (.17, .11, .9), (.36, .025, .5), (.44, .20, .8), (.71, .04, .55)):
        z = zap(r, d + .02)
        put(C, fade(z, .0006, .01), t, g * .6)
        put(C, tick(r, [1870, 2940, 4620, 7300], [.06, .045, .03, .02], .15, .2), t, .33 * g)     # дроссель звякнул
        put(C, tick(r, [205, 410, 640], [.05, .04, .03], .1, .8), t, .22 * g)
    return fade(rev(C, "corridor", .16), .0004, .1)


@snd("lamp_pop", -14.5, kbps=72)
def lamp_pop(r):
    C = canvas(1.5)
    put(C, nburst(r, 250, 12000, .2, .05, .0002), .002, 1.3)
    put(C, thump(330, 75, .25, .14, .012), .002, 1.0)
    put(C, zap(r, .16, 100, 1.8), .01, .5)
    for k in range(46):  # осколки сыплются на пол
        t = .03 + r.exponential(.20) if k < 34 else r.uniform(.35, .9)
        if t > 1.25:
            continue
        f = np.exp(r.uniform(np.log(2300), np.log(9500)))
        q = tick(r, f * np.array([1, 1.47, 2.09, 2.8]), r.uniform(.02, .09) * np.array([1, .8, .6, .4]), .14, .12)
        put(C, q, t, .34 * r.uniform(.15, 1) * np.exp(-t * 1.2))
    n = N(1.1)
    put(C, hp(white(n, r), 3500) * np.exp(-tt(n) / .22) * .05 + crackle(1.1, [(0, 160), (.5, 25), (1.1, 0)], r, 2500, 9000) * .25, .05)
    return fade(rev(C, "corridor", .30), .0003, .25)


@snd("power_down", -15)
def power_down(r):
    d = 2.0
    C = canvas(d)
    n = N(d)
    put(C, tick(r, [240, 420, 790, 1500, 2600], [.12, .1, .07, .04, .025], .3, .6), .002, 1.0)
    put(C, thump(130, 45, .5, .35, .03), .002, .9)
    f = P(100 * np.exp(-np.linspace(0, 1.75, 400) ** 1.5), n)
    y = np.zeros(n)
    ph = np.cumsum(f) / SR
    for k, a in ((1, 1), (2, .8), (3, .5), (4, .4), (5, .25), (7, .2), (9, .13), (12, .08), (17, .05)):
        y += a * np.sin(TAU * k * ph + r.uniform(0, 6))
    wh = .25 * np.sin(TAU * ph * 23.4) + .15 * np.sin(TAU * ph * 31.1)
    put(C, tvlp((y + wh) * P([(0, 0), (.03, 1), (.8, .7), (1.9, 0), (2, 0)], n, d), [(0, 5000), (.6, 1600), (2, 200)]), 0, .30)
    for t, g in ((.33, .5), (.58, .4), (.95, .3)):
        put(C, tick(r, [330, 610, 1150, 2100], [.08, .06, .04, .03], .2, .5), t, g)
    C = drive(tone(C, -3, 4, 3, fmid=400), 1.6, .1)
    return fade(rev(C, "cabin", .2) + rev(C, "shaft", .22, 0), .0005, .3)


@snd("power_up", -15)
def power_up(r):
    d = 1.9
    C = canvas(d)
    n = N(d)
    put(C, tick(r, [280, 520, 990, 1900, 3100], [.1, .08, .06, .04, .02], .3, .5), .002, 1.0)
    put(C, thump(120, 60, .3, .2, .02), .002, .7)
    f = P([(0, 18), (.35, 62), (.7, 94), (1.0, 100), (1.9, 100)], n, d)
    ph = np.cumsum(f) / SR
    y = sum(a * np.sin(TAU * k * ph + r.uniform(0, 6)) for k, a in ((1, 1), (2, .9), (3, .4), (4, .5), (6, .3), (8, .2), (11, .1), (14, .07)))
    y = y + .16 * np.sin(TAU * ph * 21.7)
    put(C, tvlp(y * P([(0, 0), (.1, .5), (.9, 1), (1.3, .7), (1.9, 0)], n, d), [(0, 300), (.6, 1800), (1, 4000), (1.9, 1500)]), 0, .26)
    for t, g in ((.42, .55), (.50, .4), (.74, .8), (.79, .3)):   # лампы зажигаются одна за другой
        put(C, tick(r, [1650, 2780, 4350, 6400], [.09, .07, .05, .03], .2, .2), t, g * .5)
        put(C, fade(zap(r, .05), .0005, .01), t, g * .35)
    C = drive(C, 1.4, .1)
    return fade(rev(C, "cabin", .2) + rev(C, "corridor", .16, 0), .0005, .35)


# ---------------------------------------------------------------- шаги
def thud(r, f, dur=.16, t60=.075, grain=1.0):
    """Глухой стук ступни о пол: короткие негармоничные моды плиты и толчок воздуха. Чистый падающий синус
    (thump) в каждом шаге выдавал бы драм-машину."""
    k = np.array([1, 1.37, 1.86, 2.41, 3.2, 4.3])
    y = modal(f * k * r.uniform(.94, 1.06, 6), t60 / (1 + .35 * np.arange(6)), r.uniform(.6, 1, 6) / (1 + .3 * np.arange(6)), dur, r, 3.2)
    n = N(dur)
    nb = lp(band(n, 60, 700, r), 900) * adsr(n, .003, t60 * .8)
    return norm(norm(y) + .55 * grain * norm(nb))


def _step_out(C, wet=.11, o=.1, lo=-4.5, mid=3, hi=4):
    """Комнаты немного: иначе хвост заливает сам удар и шаг становится ватным."""
    C = tone(C, lo, mid, hi, fmid=600)
    return fade(rev(C, "corridor", wet), .0004, o)


@many("step_shoe", 4, lufs=-21.5, crush=8)
def step_shoe(r, i):
    C = canvas(.48)
    p = [1, 1.06, .95, 1.02][i - 1]
    # каблук: твёрдая набойка по линолеуму на бетоне
    put(C, tick(r, np.array([410, 780, 1290, 2060, 3150, 4600]) * p, [.035, .028, .022, .016, .011, .007], .12, .45,
                np.array([.9, 1, .95, .6, .4, .22])), .002, .85)
    put(C, thud(r, 112 * p, .2, .080), .002, 1.0)
    put(C, nburst(r, 700, 5500, .04, .016), .002, .36)
    dt = r.uniform(.068, .092)
    put(C, tick(r, np.array([260, 520, 940, 1500]) * p, [.03, .025, .018, .012], .1, 1.1), dt, .24)
    put(C, thud(r, 150 * p, .1, .055), dt, .22)
    put(C, nburst(r, 350, 2600, .07, .06, .006), dt, .12)
    put(C, nburst(r, 1500, 6500, .12, .10, .03) * .6, dt + .015, .06)  # подошва шаркнула
    put(C, norm(crackle(.09, [(0, 500), (.09, 0)], r, 1800, 7000, 3, 2)), dt + .005, .035)    # песок на линолеуме
    return _step_out(C, .12)


@many("step_soft", 3, lufs=-21, crush=8)
def step_soft(r, i):
    C = canvas(.46)
    p = [1, .93, 1.07][i - 1]
    put(C, thud(r, 96 * p, .22, .095), .004, .95)
    put(C, norm(lp(band(N(.12), 120, 900, r), 1200) * adsr(N(.12), .004, .07)), .003, .55)
    dt = r.uniform(.09, .12)
    put(C, norm(lp(band(N(.12), 160, 1300, r), 1700) * adsr(N(.12), .006, .06)), dt, .15)
    n = N(.17)
    put(C, norm(band(n, 1200, 4200, r) * np.sin(np.pi * tt(n) / .17) ** 2), .05 + .02 * i, .04)  # тапок шаркает
    return _step_out(C, .10, lo=-3, mid=2, hi=0)


@many("step_wet", 3, lufs=-18.5, crush=6)
def step_wet(r, i):
    C = canvas(.62)
    put(C, thud(r, 92, .18, .09), .003, .75)
    put(C, nburst(r, 450, 5500, .09, .05, .002), .002, .75)  # шлепок
    n = N(.26)                                               # ступня отлипает: чавк
    sq = tvbp(white(n, r), [(0, 600), (.12, 1500 + 300 * i), (.26, 700)], 2.2) * np.sin(np.pi * tt(n) / .26) ** 1.5
    put(C, norm(sq), .10, .20)
    put(C, norm(bubbles(.32, [(0, 520), (.2, 240), (.32, 0)], r, 380, 2600, 2.5, ring=4)), .04, .32)     # много мелких лопающихся пузырей
    put(C, norm(crackle(.26, [(0, 420), (.26, 0)], r, 1200, 6000, 2.5, 2)), .08, .12)                      # брызги
    put(C, norm(bubbles(.3, [(0, 22), (.3, 6)], r, 900, 3000, 3, ring=6)), .28, .14)                       # капли с ноги
    return _step_out(C, .13, .14)


@many("step_heavy", 3, lufs=-14.5)
def step_heavy(r, i):
    C = canvas(.85)
    p = [1, .92, 1.07][i - 1]
    put(C, thump(125 * p, 41, .6, .30, .03, r, .35), .003, .80)
    put(C, thud(r, 112 * p, .3, .15), .003, .95)
    put(C, norm(modal(np.array([58, 83, 121, 176, 243, 335, 480]) * p, [.3, .26, .2, .16, .12, .09, .06], [1, .9, .8, .6, .5, .4, .25], .5, r, 5)), .003, .6)
    put(C, norm(lp(band(N(.16), 160, 1800, r), 2600) * adsr(N(.16), .002, .09)), .002, .80)
    for k in range(5):  # на стенах звякают щитки и трубы
        put(C, tick(r, r.uniform(600, 2600, 4), .10, .18, .5), .03 + r.uniform(0, .16), .07)
    put(C, norm(crackle(.3, [(0, 260), (.3, 0)], r, 500, 3500)), .02, .16)
    return fade(rev(drive(tone(C, -4, 7, 4, flo=80, fmid=300), 1.9, .06), "corridor", .17), .0006, .2)


@many("step_hoof", 3, lufs=-18, crush=6)
def step_hoof(r, i):
    C = canvas(.6)
    p = [1, 1.07, .94][i - 1]
    f = np.array([330, 545, 870, 1190, 1730, 2480, 3600]) * p
    a = np.array([.8, 1, .95, .6, .45, .28, .15])
    put(C, norm(modal(f, [.075, .07, .055, .04, .03, .02, .013], a, .25, r, .5)), .002, 1.0)
    put(C, thump(170 * p, 66, .3, .14, .016), .002, .45)
    put(C, thud(r, 98 * p, .24, .075), .002, .75)
    dt = r.uniform(.034, .052)  # вторая половинка раздвоенного копыта
    put(C, norm(modal(f * 1.13, [.06, .055, .045, .03, .024, .016, .01], a, .2, r, .45)), dt, .55)
    put(C, nburst(r, 1400, 6500, .10, .07, .02), dt + .02, .08)
    return fade(rev(drive(tone(C, -5, 4, 7, fmid=450, fhi=1500), 1.5), "corridor", .14), .0004, .14)


@many("step_claw", 4, lufs=-19, crush=6)
def step_claw(r, i):
    C = canvas(.5)
    put(C, nburst(r, 280, 2600, .07, .035, .0015), .003, .8)  # ладонь шлёпнула
    put(C, thump(210, 96, .12, .07, .012), .003, .7)
    t = .010
    for k in range(4 + i % 2):  # когти вразнобой
        f = r.uniform(1900, 3300)
        put(C, tick(r, f * np.array([.41, 1, 1.63, 2.4]), [.02, .022, .015, .01], .08, .16, np.array([.4, 1, .6, .35])), t, r.uniform(.3, .65))
        t += r.uniform(.006, .022)
    n = N(r.uniform(.10, .16))  # и поскребли по полу
    e = np.sin(np.pi * np.arange(n) / n) ** 1.4 * (.6 + .4 * np.sin(TAU * r.uniform(45, 70) * tt(n)))
    put(C, norm(tvbp(white(n, r), [(0, 2300), (.1, 3700)], 1.6) * e), .06, .22)
    return _step_out(C, .14, .12)


@many("porcelain", 3, lufs=-20, crush=6)
def porcelain(r, i):
    C = canvas(.6)
    base = [1480, 1720, 1310][i - 1]
    rat = np.array([.55, 1, 1.62, 2.33, 3.14, 4.4, 5.6])

    def clink(g, t, f):
        put(C, modal(f * rat * r.uniform(.99, 1.01, 7), np.array([.05, .10, .085, .06, .045, .03, .02]), [.4, 1, .7, .55, .35, .22, .12], .3, r, .15), t, g)
    clink(1.0, .002, base)
    clink(.45, .002 + r.uniform(.035, .05), base * 1.21)
    clink(.22, .11 + r.uniform(0, .02), base * .83)
    put(C, thump(240, 150, .1, .06), .002, .5)
    n = N(.16)  # шарнир скрипнул
    s = stickslip(.16, [(0, 330), (.16, 520)], r, [(1150, 6, 1), (2300, 8, .7), (3600, 9, .4)], .08)
    put(C, s * np.sin(np.pi * np.arange(n) / n) ** 2, .13, .10)
    return _step_out(C, .17, .15)


@snd("cloth_glide", -17)
def cloth_glide(r):
    d = 1.5
    n = N(d)
    e = np.sin(np.pi * np.linspace(0, 1, n) ** .8) ** 1.3
    w = 1 + .5 * ndimage.gaussian_filter1d(r.standard_normal(n), SR * .012) * 28
    a = tvbp(white(n, r), [(0, 1400), (.6, 2600), (1.5, 1300)], .8)
    b = tvbp(white(n, r), [(0, 420), (.7, 700), (1.5, 380)], 1.0)
    y = (a * .7 + b * 1.1) * np.clip(w, .1, 3) * e
    y += .35 * norm(crackle(d, 90, r, 1500, 5000, 3)) * e          # тяжёлая ткань цепляет линолеум
    y += .10 * band(n, 60, 180, r) * e
    return fade(rev(norm(y), "corridor", .3), .02, .2)


# ---------------------------------------------------------------- удары снаружи
@many("bang_door", 4, lufs=-13, kbps=72)
def bang_door(r, i):
    C = canvas(1.25)
    hits = [[(0, 1)], [(0, .75), (.135, 1)], [(0, 1), (.012, .5)], [(0, .6), (.11, .7), (.215, 1)]][i - 1]
    for t, g in hits:
        t += .004
        put(C, steel_hit(r, r.uniform(.25, .7), r.uniform(.5, .75), 1.0, 4.2, .5, 4.8), t, .9 * g)
        put(C, thump(135, 52, .5, .30, .025, r, .3), t, 1.0 * g)
        put(C, norm(modal([146, 233, 341, 518, 790, 1180], [.12, .1, .08, .06, .04, .03], [1, 1, .8, .6, .4, .25], .2, r, 2.2)), t, .5 * g)
        put(C, glass_pane(r, .4, .55, .4, 1.2, .16), t, .55 * g)
        tk = t
        for k in range(11):  # створки и стекло дребезжат, затухая
            tk += .021 * (1 + .9 * r.random()) * (1 + .03 * k)
            put(C, glass_pane(r, r.uniform(.1, .9), r.uniform(.1, .9), .2, .3, .07), tk, .26 * g * .80 ** k)
            if k % 2:
                put(C, steel_hit(r, .1, r.uniform(.2, .8), .25, .9, .14, 8), tk + .006, .20 * g * .80 ** k)
    C = drive(tone(C, -5, 7, 5, fmid=420, fhi=1800), 2.3, .06)
    return fade(rev(C, "cabin", .34) + rev(C, "shaft", .20, 0), .0005, .2)


@snd("glass_scratch", -15.5)
def glass_scratch(r):
    d = 1.6
    C = canvas(d)
    for t0, dd, f, g in ((.01, .55, [(0, 1750), (.2, 2350), (.55, 2050)], 1.0), (.60, .80, [(0, 1500), (.35, 2700), (.8, 2150)], .9)):
        n = N(dd)
        s = stickslip(dd, f, r, [(1900, 7, .8), (2450, 9, 1), (3700, 10, .55), (5200, 9, .3), (7400, 8, .15)], .035, 40, .5)
        s2 = stickslip(dd, [(a, b * .53) for a, b in f], r, [(1100, 8, 1), (2100, 9, .7), (3300, 9, .4)], .07, 30, .4)
        am = .55 + .45 * np.sin(TAU * np.cumsum(PS([(0, 38), (dd * .6, 62), (dd, 30)], n, dd)) / SR) ** 2
        e = PS([(0, 0), (.04, 1), (dd * .75, .8), (dd, 0)], n, dd, 15)
        gr = hp(white(n, r), 3000) * .10 * np.clip(1 + 20 * ndimage.gaussian_filter1d(r.standard_normal(n), 300), 0, 3)
        put(C, (s * .8 + s2 * .55 + gr) * am * e, t0, g)
    # скрежет уходит в раму: низкий стон железа и дрожь стекла, их слышно и сквозь закрытые двери
    m = np.minimum(1, ndimage.uniform_filter1d(np.abs(C), N(.012)) / (np.abs(C).mean() * 1.6 + 1e-9))
    fr = stickslip(d, [(0, 46), (.3, 74), (.58, 40), (.62, 52), (1.0, 88), (d, 58)], r, [(212, 5, 1), (338, 7, .9), (497, 8, .7), (731, 9, .5), (1120, 9, .25)], .10, 22, .4)
    C = C + 1.15 * fr * m + .35 * norm(crackle(d, 70, r, 1800, 6500)) * (np.abs(C) > .02)
    return fade(rev(C, "cabin", .28), .002, .12)


@many("glass_hit", 2, lufs=-14)
def glass_hit(r, i):
    C = canvas(.95)
    put(C, glass_pane(r, .35, .4 + .15 * i, .7, .9, .34), .003, 1.0)
    put(C, thump(230, 98, .25, .15, .016, r, .4), .003, .85)
    put(C, nburst(r, 900, 7000, .05, .018), .002, .4)
    if i == 2:  # стекло пошло трещинами
        t = .012
        for k in range(26):
            put(C, tick(r, np.exp(r.uniform(np.log(1800), np.log(7800))) * np.array([1, 1.6, 2.5]), [.018, .012, .008], .06, .1), t, r.uniform(.15, .6) * np.exp(-t * 5))
            t += r.exponential(.012) * (1 + t * 9)
    for k in range(7):
        put(C, glass_pane(r, r.uniform(.1, .9), r.uniform(.1, .9), .2, .3, .08), .03 + .026 * k * r.uniform(.8, 1.2), .25 * .75 ** k)
    return fade(rev(drive(tone(C, -3, 3, 5, fmid=700), 1.6), "cabin", .32) + rev(C, "shaft", .1, 0), .0004, .2)


# ---------------------------------------------------------------- интерфейс
@snd("ui_hover", -27, kbps=56, hpf=170, crush=6)
def ui_hover(r):
    C = canvas(.13)
    put(C, tick(r, [520, 1180, 2350], [.03, .02, .012], .1, .5), .002, .7)
    put(C, nburst(r, 900, 3500, .05, .03, .004), .002, .12)
    return fade(C, .0006, .03)


@snd("ui_click", -21, kbps=56, hpf=90, crush=6)
def ui_click(r):
    C = canvas(.24)
    put(C, tick(r, [330, 720, 1560, 2700, 4300], [.035, .028, .02, .014, .01], .12, .35), .002, 1.0)
    put(C, thud(r, 165, .16, .075), .002, .9)
    put(C, tick(r, [410, 930, 2050, 3600], [.02, .018, .012, .009], .1, .25), .052, .4)
    return fade(rev(C, "cabin", .16), .0005, .05)


@snd("save_chime", -17, kbps=72)
def save_chime(r):
    C = canvas(1.9)
    for t, m, g in ((.004, nn("F4"), .8), (.115, nn("C5"), .75), (.235, nn("A5"), .5)):
        f = hz(m)
        y = modal(f * np.array([1, 1.002, 2.003, 3.01, 4.05, 5.42, 6.8, 8.9]), np.array([1.7, 1.5, 1.0, .7, .5, .34, .24, .15]), [.62, .42, .30, .20, .15, .10, .07, .04], 1.7, r, .3)
        put(C, y, t, g)
        put(C, tick(r, [420, 900, 1700], [.02, .015, .01], .06, .8), t, .05)
    pad = strings(nn("F3"), 1.0, r, 4, .35, .5, 900).mean(0) + strings(nn("C4"), 1.0, r, 4, .35, .5, 1000).mean(0) * .8
    put(C, pad, .05, .8)
    return fade(rev(lp(C, 9000), "hall", .22), .002, .4)


@snd("lost_hit", -15, kbps=72)
def lost_hit(r):
    C = canvas(2.6)
    put(C, thump(105, 36, 1.3, .95, .06), .004, 1.0)
    for m, g, t in ((nn("D2"), .9, 0), (nn("Eb2"), .55, .006), (nn("A3"), .45, .01), (nn("Ab3"), .40, .02)):
        put(C, piano(m, .75, 2.4, r, 16, 1.5), t, g * .55)
    put(C, piano(nn("F4"), .4, 2.0, r, 14, 1.6), .42, .35)
    put(C, piano(nn("E4"), .35, 1.8, r, 14, 1.7), .84, .33)
    s = strings(nn("D3"), 1.3, r, 6, .5, .9, 800, gliss=[(0, 0), (.6, 0), (2.2, -1)]).mean(0)
    put(C, s, .05, .9)
    C = tone(C, -5, 4, 4, flo=90, fmid=260, fhi=1400)       # удар держится серединой: на ноутбуке баса нет
    put(C, thud(r, 120, .4, .22), .004, .5 * peak(C))
    return fade(rev(C, "hall", .30), .001, .6)


@snd("win_bell", -16, kbps=72)
def win_bell(r):
    C = canvas(3.2)
    for t, m, g in ((.004, "F4", 1.0), (.34, "A4", .85), (.68, "C5", .8), (1.06, "F5", .75)):
        f = hz(nn(m))
        rat = np.array([.5, 1, 1.0016, 1.19, 2, 2.0025, 2.52, 2.99, 4.1, 5.35, 6.7, 8.3])       # колокол: гул, прима, терция, октава и звон сверху
        put(C, modal(f * rat, np.array([1.8, 2.4, 2.2, 1.2, 1.7, 1.5, 1.0, 1.1, .8, .55, .38, .24]), [.26, .62, .42, .20, .42, .32, .20, .30, .26, .20, .14, .09], 2.6, r, .35), t, g)
        put(C, tick(r, [1900, 3400, 5100], [.03, .02, .012], .06, .15), t, .12)
    put(C, (strings(nn("F3"), 2.0, r, 5, .8, 1.0, 1100) + strings(nn("C4"), 2.0, r, 5, .8, 1.0, 1200) + strings(nn("A3"), 2.0, r, 5, .8, 1.0, 1200)).mean(0), .1, .6)
    return fade(rev(C, "hall", .24), .002, .7)
