"""«Кадр в сцене» для звука: сводит звуки так, как это делает game/js/audio.js (громкости шин, дверной фильтр),
и говорит, слышно ли событие поверх фона.
python scene.py [--dir папка] [картинка.png]
  над фоном - максимум по критическим полосам, на сколько дБ событие выше фона (<3 не слышно, 3-8 едва, >10 уверенно)
  ноут      - то же на динамиках без баса;  LUFS - громкость самого события на выходе
"""
import os, sys
sys.dont_write_bytecode = True
from listen import small, D  # noqa: E402
from synth import *  # noqa: E402

AMB, MUS = .8, .8                                   # шины фона и музыки (mus уже умножена на S.mus)
C = {}


def g(n, d):
    if (n, d) not in C:
        x = decode(f"{d}/{n}.mp3")
        C[n, d] = np.stack([x[0], x[-1]])
    return C[n, d]


def corr(x, gap):                                   # шина «corr»: фильтр дверей
    f = 420 * 40 ** min(1, gap * 1.4)
    b, a = _bqc(min(f, 20000))
    return sg.lfilter(b, a, x, axis=-1) * (.55 + .45 * min(1, gap * 2))


def _bqc(f):
    w = TAU * f / SR
    al = np.sin(w) / (2 * 10 ** (.3 / 20))
    c = np.cos(w)
    return np.array([(1 - c) / 2, 1 - c, (1 - c) / 2]) / (1 + al), np.array([1 + al, -2 * c, 1 - al]) / (1 + al)


def rate(x, r):
    if r == 1:
        return x
    n = int(x.shape[1] / r)
    p = np.arange(n) * r
    return np.stack([np.interp(p, np.arange(x.shape[1]), c) for c in x])


def bed(loops, dur, gap, d):
    y = np.zeros((2, N(dur)))
    for n, v, bus, r, off in loops:
        x = rate(g(n, d), r)
        k = (np.arange(N(dur)) + N(off)) % x.shape[1]
        x = x[:, k] * v
        y += corr(x, gap) if bus == "corr" else x * (AMB if bus == "amb" else MUS)
    return y


def ev(e, dur, gap, d):
    n, v, bus, r, t, f = e
    x = rate(g(n, d), r) * v
    if f:
        x = lp(x, f, 1.12)
    y = np.zeros((2, N(dur)))
    put(y, x, t)
    return corr(y, gap) if bus == "corr" else y * (MUS if bus == "mus" else 1)


ERB = 21.4 * np.log10(1 + .00437 * np.array([90, 9000]))
EDG = (10 ** (np.linspace(*ERB, 31) / 21.4) - 1) / .00437


def exc(x):
    w, h = N(.06), N(.03)
    m = np.sum(np.array([_pw(c, w, h) for c in x]), 0)
    s = np.zeros_like(m)                            # маскировка вверх по частоте: -10 дБ на полосу
    for k in range(m.shape[1]):
        for j in range(max(0, k - 4), k + 1):
            s[:, k] = np.maximum(s[:, k], m[:, j] * 10 ** (-(k - j) * 1.0))
    return s


def _pw(c, w, h):
    i = np.arange(0, len(c) - w, h)
    S = np.abs(rfft(c[i[:, None] + np.arange(w)] * np.hanning(w), axis=1)) ** 2
    q = np.concatenate([np.zeros((len(S), 1)), np.cumsum(S, 1)], 1)
    b = (EDG / SR * w).astype(int)
    return q[:, b[1:]] - q[:, b[:-1]]


def above(e, b):
    E, B = exc(e), exc(b)
    act = E.sum(1) > E.sum(1).max() * 10 ** -2.0     # кадры, где событие звучит
    s = 10 * np.log10((E[act].max(0) + 1e-15) / (np.median(B, 0) + 1e-9))
    fr = 10 * np.log10((E[act] + 1e-15) / (np.median(B, 0) + 1e-9)).max(1)
    return np.sort(s)[-3:].mean(), (fr > 3).mean()


def step(z, dem):
    return min(1, (1.5 if dem else 1.0) / (.5 + z * .28))


def heart(near):
    return ("heartbeat", near * .8, "amb", .9 + near * .6, 0)


STAND = [("elevator_loop", .12, "amb", .7, 0), ("corridor_tone", .6, "amb", 1, 3), ("lamp_buzz", .35, "corr", 1, 0)]
SC = {
    "двери открыты, спокойно": (1, STAND + [("music_tension", .15, "mus", 1, 20)],
        [(n, step(z, 0), "corr", 1, .1, 0) for n, z in (("step_shoe1", 10), ("step_soft1", 10), ("step_soft2", 5), ("step_shoe2", 2.5))]
        + [("lamp_flicker", .25, "corr", 1, .1, 0), ("save_chime", .5, "sfx", 1, .1, 0), ("sigh_relief1", .5, "sfx", .95, .1, 0), ("sigh_relief2", .5, "sfx", 1.12, .1, 0),
           ("ding", .55, "sfx", 1, .1, 0), ("door_open", .8, "sfx", 1, .1, 0)]),
    "двери открыты, демон далеко": (1, STAND + [("music_tension", .32, "mus", 1, 10), heart(.4)],
        [("stinger1", .55, "sfx", 1, .1, 0), ("stinger4", .55, "sfx", 1, .1, 0)] + [(f"growl{i}", .5, "corr", 1, .1, 1800) for i in (1, 2, 3, 4)]
        + [(n, step(8, 1), "corr", 1, .1, 0) for n in ("step_heavy1", "step_hoof1", "step_claw1", "step_wet1", "porcelain1", "cloth_glide")]),
    "демон у дверей, закрываются": (.4, STAND + [("music_tension", .75, "mus", 1, 30), heart(1), ("breath_loop", .55, "corr", 1, 2)],
        [("growl2", 1, "corr", 1.15, .1, 0), ("growl3", 1, "corr", 1.15, .1, 0), ("step_heavy1", 1, "corr", 1, .1, 0), ("step_claw1", 1, "corr", 1, .1, 0), ("door_close", .9, "sfx", 1, .1, 0),
         ("door_slam", .95, "sfx", 1, .1, 0), ("reveal", 1, "sfx", 1, .1, 0)]),
    "двери закрыты, человек снаружи": (0, STAND + [("music_tension", .15, "mus", 1, 20)],
        [("bang_door1", 1, "sfx", 1, .1, 0)] + [(f"human_yell_{s}", .7, "corr", 1, .1, 0) for s in ("m1", "m2", "f1", "f2")] + [("human_yell_f1", .55, "corr", 1, .1, 0), ("lost_hit", .7, "sfx", 1, .1, 0)]),
    "двери закрыты, демон снаружи": (0, STAND + [("music_tension", .6, "mus", 1, 30), heart(1), ("breath_loop", .55, "corr", 1, 2)],
        [("glass_hit1", 1, "sfx", 1, .1, 0), ("bang_door2", 1, "sfx", 1, .1, 0), ("growl1", .85, "sfx", 1, .1, 0), ("growl2", 1, "corr", 1, .1, 0), ("glass_scratch", .4, "corr", 1, .1, 0), ("scream_krikun", .45, "corr", 1, .1, 2600)]),
    "едем": (0, [("elevator_loop", .75, "amb", 1, 0), ("corridor_tone", .6, "amb", 1, 3), ("music_tension", .15, "mus", 1, 20)],
        [("start_move", .8, "sfx", 1, .1, 0), ("ding", .55, "sfx", 1, .1, 0), ("stop_move", .7, "sfx", 1, .1, 0), ("intercom_voice1", .55, "sfx", 1, .1, 0), ("intercom_voice2", .55, "sfx", 1, .1, 0)]),
    "свет погас": (0, [("whisper_loop", .7, "amb", 1, 0), ("corridor_tone", .6, "amb", 1, 3), ("music_tension", .15, "mus", 1, 20)],
        [("power_down", .9, "sfx", 1, .1, 0), ("bang_door3", .65, "sfx", .7, .1, 700), ("power_up", .8, "sfx", 1, .1, 0)]),
}
FON = [("двери открыты, демон далеко", "heartbeat"), ("демон у дверей, закрываются", "heartbeat"), ("демон у дверей, закрываются", "breath_loop"), ("двери закрыты, демон снаружи", "breath_loop"),
       ("свет погас", "whisper_loop"), ("едем", "elevator_loop"), ("двери закрыты, демон снаружи", "music_tension")]

if __name__ == "__main__":
    a = sys.argv[1:]
    if a and a[0] == "--dir":
        D, a = a[1], a[2:]
    for s, (gap, loops, evs) in SC.items():
        B = bed(loops, 4.5, gap, D)
        print(f"\n{s}: фон {loud(B, 'mom'):.1f} LUFS")
        Bs = small(B)
        for e in evs:
            y = ev(e, 4.5, gap, D)
            p, q = above(y, B)
            ps, _ = above(small(y), Bs)
            fl = "  <-- НЕ СЛЫШНО" if p < 3 else "  <-- едва" if p < 8 else "  <-- на ноуте едва" if ps < 8 else ""
            print(f"  {e[0]:16s} x{e[1]:.2f}  {loud(y, 'mom'):6.1f} LUFS   над фоном {p:5.1f} дБ   ноут {ps:5.1f}   времени слышно {q * 100:3.0f}%{fl}")
    print("\nфоновые слои против остального фона")
    for s, n in FON:
        gap, loops, _ = SC[s]
        y = bed([q for q in loops if q[0] == n], 6, gap, D)
        B = bed([q for q in loops if q[0] != n], 6, gap, D)
        p, q = above(y, B)
        ps, _ = above(small(y), small(B))
        print(f"  {s:32s} {n:16s} {loud(y, 'mom'):6.1f} LUFS   над фоном {p:5.1f} дБ   ноут {ps:5.1f}")
