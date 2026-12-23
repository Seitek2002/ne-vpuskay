"""Сборка звука.  python build.py            - всё
                    python build.py имя [имя] - выборочно (маска с * можно)
                    python build.py --index   - только пересобрать index.json по готовым файлам
                    python build.py --sheet папка имя... - ещё и спектрограммы
"""
import fnmatch
import json
import os
import sys
import time
import traceback
from concurrent.futures import ProcessPoolExecutor

os.environ.setdefault("OMP_NUM_THREADS", "1")
import fx  # noqa: E402
import loops  # noqa: E402,F401
import music  # noqa: E402,F401
import voices  # noqa: E402,F401
from synth import SR, db, decode, encode, loud, master, np, peak, rng, sheet, tpeak  # noqa: E402

OUT = os.environ.get("SND_OUT") or os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../game/assets/audio"))   # SND_OUT - черновая папка
REG = fx.REG


def render(name):
    q = REG[name]
    t = time.time()
    x = q["fn"](rng(name))
    x = master(x, q["lufs"], q["mode"], q["ceil"], circ=q["loop"], hpf=q["args"].get("hpf", 28.0), crush=q["args"].get("crush", 4.0), **({"o": .004, "i": .0004} if not q["loop"] else {}))
    p = f"{OUT}/{name}.mp3"
    encode(x, p, q["kbps"], q["loop"], q["args"].get("cutoff"))
    y = decode(p)
    over = tpeak(y)
    if over > db(-.15):  # кодек поднял пики - опускаем и пишем снова
        x = x * (db(-.4) / over)
        encode(x, p, q["kbps"], q["loop"], q["args"].get("cutoff"))
        y = decode(p)
    np.save(f"{CACHE}/{name}.npy", y.astype("f4"))
    return name, y.shape[1] / SR, loud(y, q["mode"]), 20 * np.log10(peak(y)), os.path.getsize(p), time.time() - t


CACHE = os.environ.get("SND_CACHE", os.path.join(os.path.dirname(os.path.abspath(__file__)), "_cache"))


def main():
    a = sys.argv[1:]
    os.makedirs(OUT, exist_ok=True)
    os.makedirs(CACHE, exist_ok=True)
    sh = None
    if a and a[0] == "--sheet":
        sh, a = a[1], a[2:]
    names = [n for n in REG if not a or any(fnmatch.fnmatch(n, m) for m in a)]
    if a != ["--index"]:
        with ProcessPoolExecutor(3) as ex:
            for n, f in [(n, ex.submit(render, n)) for n in names]:
                try:
                    n, d, L, pk, sz, t = f.result()
                except Exception:
                    print("ОШИБКА", n)
                    traceback.print_exc()
                    continue
                print(f"{n:22s} {d:6.2f}s {L:6.1f} LUFS  пик {pk:5.1f} дБ {sz / 1024:6.1f} КБ  ({t:.1f}с)", flush=True)
    idx = {}
    for n in REG:
        p = f"{OUT}/{n}.mp3"
        if os.path.exists(p):
            c = f"{CACHE}/{n}.npy"
            d = (np.load(c, mmap_mode="r").shape[1] if os.path.exists(c) else decode(p).shape[1]) / SR
            idx[n] = {"d": round(d, 4), "loop": REG[n]["loop"]}
    with open(f"{OUT}/index.json", "w", encoding="utf-8") as f:
        f.write("{\n" + ",\n".join(f' {json.dumps(k)}: {json.dumps(v)}' for k, v in idx.items()) + "\n}\n")
    tot = sum(os.path.getsize(f"{OUT}/{n}.mp3") for n in idx)
    print(f"всего {len(idx)} из {len(REG)} файлов, {tot / 1e6:.2f} МБ")
    if sh and names:
        for i in range(0, len(names), 15):
            sheet([(n, np.load(f"{CACHE}/{n}.npy").astype(float)) for n in names[i:i + 15]], f"{sh}_{i // 15}.png")


if __name__ == "__main__":
    main()
