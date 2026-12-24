'use strict';
/* Логика игры без графики: расписание остановок, двери, жильцы, демоны. Работает и в Node — для проверки баланса ботами. */
var NV = globalThis.NV = globalThis.NV || {};
(() => {
  const PUSH = 0.105, PRY_SLOW = 1.2, PRY_DEAD = 0.52, DOOR = 1.6, OPEN_T = 1.0, CLOSE_T = 1.15, SLIP = 0.30, GRAB = 0.22;
  const lerp = (a, b, t) => a + (b - a) * t, clamp = (x, a, b) => Math.min(b, Math.max(a, x));
  NV.rng = (seed) => { let s = seed >>> 0 || 1; const f = () => { s = (s + 0x6D2B79F5) | 0; let t = Math.imul(s ^ (s >>> 15), 1 | s); t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t; return ((t ^ (t >>> 14)) >>> 0) / 4294967296; };
    f.pick = (a) => a[Math.floor(f() * a.length)]; f.range = (a, b) => a + (b - a) * f(); f.shuffle = (a) => { a = a.slice(); for (let i = a.length - 1; i > 0; i--) { const j = Math.floor(f() * (i + 1)); [a[i], a[j]] = [a[j], a[i]]; } return a; }; return f; };
  const lane = (e) => (e.lane || 0) * clamp((e.z - 2) / 1.8, 0, 1); // своя сторона коридора, у дверей — к середине
  const gapClose = (t) => clamp(1 - Math.pow(clamp(t / CLOSE_T, 0, 1), 1.2), 0, 1);
  const T_GRAB = CLOSE_T * Math.pow(1 - GRAB, 1 / 1.2);  // через сколько после нажатия демон уже не пролезет

  /* ---------- расписание ---------- */
  // Время считается от момента, когда двери полностью открылись
  function demonEnt(id, tLethal, D, R, extra) {
    const c = NV.DEM[id], v1 = c.v1 * lerp(1, 1.22, D) * ((extra && extra.spd) || 1), v2 = c.v2 * lerp(1, 1.14, D);
    // «поздно» = если нажать после tLethal, демон успеет: рывок начинается с закрытия, если он ближе zr+1.5
    const zl = DOOR + v2 * T_GRAB; const e = { kind: 'dem', id, v1, v2, zr: Math.max(c.zr, zl + 0.15), x: R.range(-0.3, 0.3), ph: R(), clip: 'walk', ...extra };
    let z0 = zl + v1 * tLethal; e.t0 = 0; if (z0 > 15) { e.t0 = tLethal - (15 - zl) / v1; z0 = 15; } if (z0 < zl + 1.2) { z0 = zl + 1.2; } e.z = z0; e.zl = zl; e.tl = tLethal; return e;
  }
  // run — бежит (множитель скорости); turnZ/turnT — остановится на этом расстоянии, оглянется и дальше побежит
  function resEnt(id, tCross, R, extra) {
    const c = NV.RES[id], o = extra || {}, v = c.v * (o.run || 1); let z, t0 = 0;
    if (o.turnZ) z = o.turnZ + v * Math.max(0.35, tCross - o.turnT - (o.turnZ - DOOR) / (c.v * TURN_V)); else z = DOOR + v * tCross;
    if (z > 9.5) { t0 = (z - 9.5) / v; z = 9.5; } return { kind: 'res', id, v, z, t0, x: R.range(-0.32, 0.32), ph: R(), clip: 'walk', ...o };
  }
  const TURN_V = 1.75;
  const win = (D) => Math.max(0.62, lerp(1.85, 0.85, clamp(D, 0, 1)) - Math.max(0, D - 1) * 0.14); // окно безошибочного нажатия, секунды
  const mask = (e, D, a, b) => { e.clip = 'norm'; e.mimic = 1; e.rev = e.zl + e.v1 * lerp(a, b, clamp(D, 0, 1)); return e; }; // притворяется человеком и раскрывается за a…b секунд до «поздно»
  const stand = (e, z, tl) => { e.z = z; e.t0 = 0; e.ph = e.ph < 0.5 ? 0 : 0.5; e.stand = Math.max(0.05, tl - (z - e.zl) / e.v1); return e; }; // стоит неподвижно, потом срывается с места
  const split = (l, side) => l.forEach((e, i) => { e.lane = e.x = (i % 2 ? -1 : 1) * side * (e.kind === 'dem' ? 0.46 : 0.4); }); // соседи идут по разным сторонам, чтобы задний был виден
  const mimicId = (id) => id === 'double' || !!(NV.DEM[id] || {}).mimic;
  function plan(type, D, R, o) {
    const p = { type, ents: [], dark: o.dark ? 1 : 0, jam: 0, auto: 0, glass: null, D }; const res = o.res || [], dem = o.dem, sl = o.slack || 0, side = R() < 0.5 ? -1 : 1; let t = lerp(2.6, 2.0, D) + R.range(0, 0.6);
    const addRes = (gap = 1.25, ex) => { res.forEach((id, i) => { const tc = t + i * gap; p.ents.push(resEnt(id, tc, R, { x: (i % 2 ? 1 : -1) * R.range(0.12, 0.42), ...ex })); p.last = tc; }); };
    const late = () => p.last - 0.7 + win(D) + sl; // последний миг, когда ещё не поздно закрыть за жильцом
    if (type === 'res') { addRes(); }
    else if (type === 'chase') { addRes(); p.ents.push(demonEnt(dem, late(), D, R)); if (res.length === 1) split(p.ents, side); }
    else if (type === 'demon') { p.ents.push(demonEnt(dem, Math.max(1.1, lerp(2.7, 1.3, D)) + R.range(0, 0.5) + sl, D, R)); }
    else if (type === 'stare') { addRes(); const e = demonEnt(dem, late(), D, R); p.ents.push(stand(e, Math.min(e.z, e.zl + e.v1 * 1.3), late())); split(p.ents, side); }
    // жилец выбегает из-за спины стоящего чудовища
    else if (type === 'pass') { t += 1.0; addRes(1.1, { run: 1.5, x: side * 0.42, cry: 1 }); const e = demonEnt(dem, late(), D, R, { x: -side * 0.42 }); p.ents.push(stand(e, e.zl + e.v1 * lerp(1.15, 0.95, D), late())); split(p.ents, side); }
    // стоит, и никто не придёт
    else if (type === 'lure') { const e = demonEnt(dem, 3, D, R), tl = R.range(3.0, 4.6); p.ents.push(stand(e, e.zl + e.v1 * lerp(1.5, 1.1, D), tl)); }
    // коридор пуст, жилец выбегает из темноты позже
    else if (type === 'late') { t = R.range(4.3, 5.2); p.far = 0.5; addRes(1.0, { run: 1.65, cry: 1 }); if (dem) p.ents.push(demonEnt(dem, late(), D, R, { spd: 1.25 })); split(p.ents, side); }
    // жилец останавливается и оглядывается, потом бежит
    else if (type === 'turn') { t = Math.max(3.15, t + 1.5); addRes(1.25, { turnZ: R.range(4.3, 5.4), turnT: 0.95 }); p.ents.push(demonEnt(dem, late(), D, R, { spd: 1.12 })); split(p.ents, side); }
    // два чудовища: медленное ближе, быстрое его обгоняет
    else if (type === 'swarm') { t += 0.4; addRes(); if (!res.length) return p; p.ents.push(demonEnt(dem, late() + 0.5, D, R, { x: -side * 0.42 })); p.ents.push(demonEnt(o.dem2, late(), D, R, { x: side * 0.38, spd: 1.4 })); [0.5, -0.56, -0.08].forEach((x, i) => { p.ents[i].lane = p.ents[i].x = side * x; }); }
    // впереди притворщик, за ним чудовище: выглядит как погоня
    else if (type === 'pair') { const tl = lerp(3.3, 2.5, D) + R.range(0, 0.4); const e = mask(demonEnt(dem, tl, D, R, { x: side * 0.2, as: o.as }), D, 1.75, 1.05); if (dem === 'double') e.clip = 'walk'; p.ents.push(e, demonEnt(o.dem2, tl + lerp(1.1, 0.7, D), D, R, { x: -side * 0.32 })); split(p.ents, side); }
    // жилец (или двое), а последним притворщик
    else if (type === 'mimic') { if (res.length) { addRes(1.15); p.ents.push(mask(demonEnt(dem, late() + 0.1, D, R, { x: R.range(-0.2, 0.2) }), D, 1.9, 1.05)), split(p.ents, side); } else p.ents.push(mask(demonEnt(dem, lerp(3.2, 2.3, D), D, R), D, 2.0, 1.1)); }
    else if (type === 'double') { const e = mask(demonEnt('double', lerp(3.2, 2.6, D), D, R, { as: o.as }), D, 1.5, 0.95); e.clip = 'walk'; p.ents.push(e); }
    // двое одинаковых: первый настоящий
    else if (type === 'twin') { addRes(1.2, { x: side * 0.3 }); const e = mask(demonEnt('double', late() + 0.1, D, R, { as: res[0], x: -side * 0.3 }), D, 1.0, 0.7); e.clip = 'walk'; p.ents.push(e); split(p.ents, side); }
    else if (type === 'dark') { p.dark = 1; t += 0.8; addRes(); if (!o.calm) { const tl = (res.length ? late() : 3.6) + 0.35; const e = demonEnt('kukla', tl, D, R); e.jump = 1; e.tl = tl; p.ents.push(e); } }
    else if (type === 'empty') { p.auto = lerp(3.2, 2.6, D); if (dem) p.glass = dem; }
    if ((type === 'late' || type === 'turn') && p.ents.length) { const r0 = p.ents[0].t0; for (const e of p.ents) if (e.kind === 'dem' && r0 > 0 && e.t0 < r0 + 0.3) { e.t0 = r0 + 0.3; e.z = Math.max(e.zl + 1.2, e.zl + e.v1 * (e.tl - e.t0)); } } // чудовище показывается после жильца, иначе его не отличить от одиночного
    if (o.jam) { p.jam = o.jam; for (const e of p.ents) if (e.kind === 'dem') { e.z += e.v1 * 0.5 * o.jam; e.tl += 0.5 * o.jam; } }
    if (o.pry) p.pry = { rate: lerp(0.27, 0.40, clamp(D, 0, 1)), dur: lerp(2.6, 3.4, clamp(D, 0, 1)) }; // после закрытия раздвигает двери: удерживать частыми нажатиями
    return p;
  }
  NV.DEM.double = { v1: 1.6, v2: 3.4, zr: 3.4, cyc: 1.35, rcyc: 1.5, snd: '', every: 1, mimic: 1 };

  /** Все остановки кампании начиная с этажа from. st — {saved,lost} до этого момента */
  NV.campaign = (seed, from, st) => {
    const R = NV.rng(seed), soft = 1 - Math.min(0.75, (st.ease || 0) * 0.2); /* после каждой смерти на том же участке чуть легче */ const pool = R.shuffle(NV.resIds.filter((i) => !st.saved.includes(i) && !st.lost.includes(i))); const nx = () => pool.shift(); const stops = [];
    // ребёнок и бабушка не на самых жестоких этажах
    const late = ['babushka', 'malchik']; const slots = { 50: 3, 40: 2, 30: 3, 20: 2, 10: 2 }; const decs = NV.STARTS.filter((d) => d <= from); const need = decs.reduce((s, d) => s + slots[d], 0); while (pool.length > need) pool.pop();
    for (const l of late) { const i = pool.indexOf(l); const lim = Math.max(0, need - 2); if (i >= lim && lim > 0) { const j = Math.floor(R() * lim); [pool[i], pool[j]] = [pool[j], pool[i]]; } }
    const floors = (top, n) => { const lo = top === 10 ? 2 : top - 9, hi = top === 50 ? 48 : top - 1; const out = []; const span = (hi - lo) / Math.max(1, n - 1); for (let i = 0; i < n; i++) out.push(Math.round(hi - span * i + (i && i < n - 1 ? R.range(-0.8, 0.8) : 0))); for (let i = 1; i < n; i++) if (out[i] >= out[i - 1]) out[i] = out[i - 1] - 1; return out; };
    const push = (list, top) => { if (stops.length && stops[stops.length - 1].type === list[0].type) [list[0], list[1]] = [list[1], list[0]]; /* одно и то же дважды подряд не показываем */ const f = floors(top, list.length); list.forEach((l, i) => { const D = clamp((50 - f[i]) / 48, 0, 1); stops.push({ floor: f[i], D, ...l, plan: plan(l.type, D * 0.95 * soft, R, l) }); }); };
    const masks = R.shuffle(['bezlikaya', 'krikun']); // кто из притворщиков встретится первым — каждый раз по-разному
    for (const d of decs) {
      if (d === 50) push([{ type: 'res', res: [nx()], tut: 1, say: 'i0' }, { type: 'demon', dem: 'utoplennik', tut: 2, say: 'i1', slack: 1.2 }, { type: 'chase', res: [nx()], dem: 'polzun', say: 'i11' }, ...R.shuffle([{ type: 'empty', dem: 'vdova' }, { type: 'late', res: [nx()], dem: 'utoplennik', say: 'i7' }])], 50);
      if (d === 40) { const two = R.shuffle([{ type: 'turn', res: [nx()], dem: 'vdova' }, { type: 'pass', res: [nx()], dem: 'dolgovyaz', say: 'i10' }]); push([{ type: 'mimic', dem: masks[0], say: 'i2' }, two[0], ...R.shuffle([{ type: 'pair', dem: masks[0], dem2: 'polzun', say: 'i8' }, two[1]]), { type: 'demon', dem: 'polzun' }], 40); }
      if (d === 30) push([...R.shuffle([{ type: 'chase', res: [nx()], dem: 'myasnik', pry: 1, say: 'i9' }, { type: 'mimic', dem: masks[1], res: [nx()] }]), { type: 'dark', stall: 1, say: 'i3' }, ...R.shuffle([R.pick([{ type: 'swarm', res: [], need: 1, dem: 'utoplennik', dem2: 'polzun' }, { type: 'turn', res: [], dem: 'dolgovyaz', need: 1 }]), { type: 'pair', dem: masks[1], dem2: 'vdova' }, R.pick([{ type: 'empty', dem: 'krikun' }, { type: 'lure', dem: 'dolgovyaz' }])])], 30);
      if (d === 20) push([{ type: 'swarm', res: [nx()], dem: 'utoplennik', dem2: 'potolochnik' }, { type: 'double', lazy: 1, say: 'i4' }, ...R.shuffle([{ type: 'twin', res: [nx()] }, { type: 'demon', dem: 'myasnik', jam: 2 }]), { type: 'pair', dem: 'double', dem2: R.pick(['dolgovyaz', 'polzun']), lazy: 1 }], 20);
      if (d === 10) push([...R.shuffle([R.pick([{ type: 'pair', dem: 'double', dem2: 'vdova', lazy: 1, dark: 1 }, { type: 'pair', dem: R.pick(masks), dem2: 'potolochnik', dark: 1 }]), R.pick([{ type: 'dark', res: [], need: 1 }, { type: 'late', res: [], dem: 'polzun', need: 1, slack: 0.12 }]), { type: 'demon', dem: R.pick(['potolochnik', 'myasnik']), jam: 1, pry: 1 }]), { type: 'chase', res: [], need: 1, dem: 'rogatyi', say: 'i5', slack: 0.12, pry: 1 }], 10);
    }
    for (const s of stops) if (s.need && pool.length) { s.res = [nx()]; s.plan = plan(s.type, s.D * 0.95 * soft, R, s); }
    // жильцы кончились (старое сохранение): остановка без жильца
    for (const s of stops) { s.res = (s.res || []).filter(Boolean); if (!s.res.length && ['chase', 'turn', 'swarm', 'stare', 'pass'].includes(s.type)) { s.type = 'demon'; s.plan = plan('demon', s.D * 0.95 * soft, R, s); } if (!s.res.length && ['res', 'late', 'twin'].includes(s.type)) { s.type = 'empty'; s.plan = plan('empty', s.D, R, s); } }
    let last = ''; for (const s of stops) { let th = R.pick(NV.THEMES.filter((x) => x !== last)); s.theme = th; last = th; }
    stops.push({ floor: 1, type: 'lobby', theme: 'lobby', plan: { type: 'lobby', ents: [], dark: 0, jam: 0 }, D: 1, res: [] });
    return { stops, R };
  };
  /** Подвал: бесконечные остановки, n — номер, prev — прошлая остановка */
  const DEEP = [['chase', 16], ['crowd', 9], ['mimic', 8], ['mimicR', 8], ['pair', 13], ['pass', 8], ['late', 7], ['turn', 8], ['swarm', 9], ['twin', 7], ['lure', 5], ['dark', 7], ['calm', 3], ['jam', 7], ['empty', 4]];
  NV.endlessStop = (R, n, last, prev) => {
    const D = Math.min(3.2, 0.42 + n * 0.045); const all = NV.demIds.filter((d) => !['kukla', 'bezlikaya', 'krikun'].includes(d)); const m = () => R.pick(['bezlikaya', 'krikun']), two = R.shuffle(NV.resIds), dd = R.shuffle(all); let s;
    const L = DEEP.filter((x) => !prev || x[0] !== prev.kind); let r = R() * L.reduce((a, x) => a + x[1], 0), k = L[0][0]; for (const x of L) { r -= x[1]; if (r <= 0) { k = x[0]; break; } }
    if (n === 0) { k = 'chase'; dd[0] = 'utoplennik'; } const res = [two[0]], strong = ['myasnik', 'rogatyi', 'dolgovyaz'];
    if (k === 'chase') s = { type: 'chase', res, dem: dd[0], pry: n > 1 && strong.includes(dd[0]) && R() < 0.6 }; else if (k === 'crowd') s = { type: R() < 0.5 ? 'chase' : 'mimic', res: [two[0], two[1]] }; else if (k === 'mimic') s = { type: 'mimic', dem: m(), res: [] }; else if (k === 'mimicR') s = { type: 'mimic', dem: m(), res };
    else if (k === 'pair') { const db = R() < 0.4; s = { type: 'pair', dem: db ? 'double' : m(), as: two[2], dem2: dd[0], res: [], dark: n > 5 && R() < 0.3 }; } else if (k === 'pass') s = { type: 'pass', res, dem: R.pick(['dolgovyaz', 'rogatyi', 'vdova']) }; else if (k === 'late') s = { type: 'late', res, dem: dd[0] }; else if (k === 'turn') s = { type: 'turn', res, dem: dd[0] };
    else if (k === 'swarm') s = { type: 'swarm', res, dem: 'utoplennik', dem2: R.pick(['polzun', 'potolochnik', 'dolgovyaz']) }; else if (k === 'twin') s = { type: 'twin', res }; else if (k === 'lure') s = { type: 'lure', dem: R.pick(['dolgovyaz', 'rogatyi', 'vdova']) }; else if (k === 'dark') s = { type: 'dark', res: R() < 0.6 ? res : [] }; else if (k === 'calm') s = { type: 'dark', calm: 1, res };
    else if (k === 'jam') s = { type: 'demon', dem: dd[0], jam: 2, pry: n > 3 && strong.includes(dd[0]) }; else s = { type: 'empty', dem: dd[0] };
    if (k === 'crowd') s.dem = s.type === 'chase' ? dd[0] : m(); if (n === 0) s.say = 'i6'; s.kind = k; s.res = s.res || []; s.D = D; s.plan = plan(s.type, D, R, s); s.floor = last - (R() < 0.35 ? 2 : 1); s.theme = R() < 0.55 ? 'hell' : R.pick(NV.THEMES); return s;
  };

  /* ---------- игра ---------- */
  class Sim {
    constructor(o) { // {mode:'story'|'deep', seed, from, saved, lost, tut}
      this.mode = o.mode; this.seed = o.seed; this.ev = []; this.saved = (o.saved || []).slice(); this.lost = (o.lost || []).slice(); this.score = 0; this.t = 0; this.tut = o.tut !== false; this.soft = 1 - Math.min(0.75, (o.ease || 0) * 0.2); this.ents = []; this.gap = 0; this.floor = o.mode === 'deep' ? 0 : o.from; this.y = 0; this.vy = 0; this.R = NV.rng(o.seed ^ 0x5bd1);
      if (o.mode === 'deep') { this.dr = NV.rng(o.seed); this.stops = [NV.endlessStop(this.dr, 0, 0)]; this.stops.push(NV.endlessStop(this.dr, 1, this.stops[0].floor, this.stops[0])); this.floorShown = 0; } else { const c = NV.campaign(o.seed, o.from, { saved: this.saved, lost: this.lost, ease: o.ease }); this.stops = c.stops; }
      this.i = -1; this.light = [1, 1, 1, 1]; this.power = 1; this.jam = 0; this.press = 0; this.over = null; this.go();
    }
    emit(n, d) { this.ev.push([n, d]); }
    get stop() { return this.stops[this.i]; } get next() { return this.stops[this.i + 1]; }
    set(p) { this.phase = p; this.pt = 0; this.emit(p); }
    go() { // поехали к следующей остановке
      const from = this.i < 0 ? this.floor : this.stop.floor; this.i++; if (this.mode === 'deep') { while (this.stops.length < this.i + 3) { const pr = this.stops[this.stops.length - 1]; this.stops.push(NV.endlessStop(this.dr, this.stops.length, pr.floor, pr)); } }
      const s = this.stop; if (s.lazy) { const as = this.saved.length ? this.R.pick(this.saved) : null; if (as) s.as = as; else if (s.type === 'pair') s.dem = 'bezlikaya'; else { s.type = 'demon'; s.dem = 'dolgovyaz'; } s.plan = plan(s.type, s.D * 0.95 * this.soft, this.R, s); }
      this.from = from; const n = Math.max(1, from - s.floor); this.trip = this.i === 0 && this.mode !== 'deep' && from === 50 ? 5.2 : 1.7 + 0.42 * Math.min(n, 4) + 0.12 * Math.max(0, n - 4); this.stalled = 0; this.ents = []; this.set('move');
    }
    /** нажата кнопка закрытия */
    button() {
      if (this.over) return; if (this.phase === 'pry') { this.gap = Math.max(0, this.gap - PUSH); this.pushes++; this.emit('push', this.gap); return; } if (this.stop.type !== 'lobby' && (this.phase === 'open' || (this.phase === 'opening' && this.pt > 0.55))) { if (this.jamLeft > 0) { this.jamLeft--; this.emit('jam', this.jamLeft); return; } this.gap0 = this.gap; this.closeT = this.phase === 'opening' ? CLOSE_T * Math.pow(1 - this.gap, 1 / 1.2) : 0; this.emit('press'); this.tClosePress = this.t; this.set('closing'); } else this.emit('click');
    }
    step(dt) {
      this.t += dt; this.pt += dt; const s = this.stop, p = s.plan;
      if (this.phase === 'move') { let u = this.pt / this.trip;
        if (s.stall && !this.stalled && u > 0.45) { this.stalled = 1; this.stallT = 0; this.power = 0; this.emit('stall'); }
        if (this.stalled === 1) { this.pt -= dt; this.stallT += dt; if (this.stallT > 3.6) { this.stalled = 2; this.power = 1; this.emit('unstall'); } }
        u = clamp(this.pt / this.trip, 0, 1); const e = u < 0.5 ? 2 * u * u : 1 - 2 * (1 - u) * (1 - u); this.y = lerp(this.from, s.floor, lerp(e, u, 0.45)); this.vy = this.stalled === 1 ? 0 : 1; this.floor = this.mode === 'deep' ? Math.ceil(this.y) : Math.max(s.floor, Math.ceil(this.y - 0.5));
        if (!s.said && s.say && u > 0.2) { s.said = 1; this.emit('say', s.say); }
        if (this.pt >= this.trip) { this.y = this.floor = s.floor; this.vy = 0; this.set('arrive'); } }
      else if (this.phase === 'arrive') { if (this.pt > 0.55) { this.begin(); this.set('opening'); } }
      else if (this.phase === 'opening') { const u = clamp(this.pt / OPEN_T, 0, 1); this.gap = u * u * (3 - 2 * u); this.et += dt; this.run(dt); if (u >= 1 && !this.over) this.set(s.type === 'lobby' ? 'lobby' : 'open'); }
      else if (this.phase === 'open') { this.et += dt; this.run(dt); if (this.over) return; const left = this.ents.filter((e) => !e.gone); if (!left.length) { this.idle += dt; if (this.idle > (p.auto || 3.2)) { this.emit('auto'); this.gap0 = 1; this.closeT = 0; this.tClosePress = null; this.set('closing'); } } else this.idle = 0; }
      else if (this.phase === 'closing') { this.et += dt; this.closeT += dt; this.gap = gapClose(this.closeT); this.run(dt); if (!this.over && this.closeT >= CLOSE_T) { this.gap = 0; this.shut(); } }
      else if (this.phase === 'closed') { this.et += dt; this.run(dt); const g = p.pry && !this.pried && this.ents.find((e) => e.st === 'glass' && !e.sneak && e.gt > 0.35); if (g) { this.pried = g; this.pushes = 0; this.gap = 0.1; this.set('pry'); return; } if (this.pt > this.hold) { if (this.mode === 'deep') this.score = -s.floor; this.emit('leave', { ents: this.ents, floor: s.floor, theme: s.theme }); this.go(); } }
      else if (this.phase === 'pry') { // чудовище раздвигает двери: каждое нажатие сдвигает их обратно
        this.et += dt; this.run(dt); const g = this.pried; const q = Math.exp(-dt * 7); g.gx = (g.gx || 0) * q; g.x *= q; this.gap += p.pry.rate * (this.pt < PRY_SLOW ? 0.45 : 1) * dt; if (this.gap >= PRY_DEAD) { g.z = DOOR; this.kill(g); return; } if (this.pt >= p.pry.dur && this.gap < 0.3) { this.gap = 0; this.hold = 1.1; this.emit('held', g); this.set('closed'); } }
      else if (this.phase === 'dead' || this.phase === 'lobby') { this.et += dt; if (this.phase === 'dead') this.run(dt); }
    }
    begin() { const p = this.stop.plan; this.pried = null; this.farT = p.far; this.et = -OPEN_T; this.idle = 0; this.jamLeft = p.jam || 0; this.ents = p.ents.map((e, i) => ({ ...e, n: i, dist: 0, st: 'wait', a: 0, snd: 0 })); for (const e of this.ents) if (e.t0 <= 0) { e.t0 = -OPEN_T; if (e.stand > 0) e.stand += OPEN_T; else if (!e.jump) e.z += (e.v || e.v1) * OPEN_T; } /* идут уже во время открытия, не возникают из пустоты */ if (p.dark) { this.dk = 0; this.dkOn = true; } if (this.stop.type === 'lobby') this.emit('win'); }
    /** доля света в «тёмных» сценах: лампы гаснут и вспыхивают */
    blink(dt) { this.dk -= dt; if (this.dk <= 0) { this.dkOn = !this.dkOn; this.dk = this.dkOn ? this.R.range(0.28, 0.55) : this.R.range(0.42, 0.8); this.emit(this.dkOn ? 'lampOn' : 'lampOff'); } }
    run(dt) {
      const closing = this.phase === 'closing', shut = this.phase === 'closed' || this.phase === 'pry', p = this.stop.plan; if (this.farT !== undefined && this.et >= this.farT) { this.farT = undefined; if (!closing && !shut) this.emit('far', this.ents.find((e) => e.kind === 'res')); } if (p.dark && !shut) this.blink(dt);
      for (const e of this.ents) { if (e.gone) continue; const c = e.kind === 'res' ? NV.RES[e.id] : NV.DEM[e.id];
        if (e.st === 'wait') { if (this.et < e.t0) continue; e.st = 'walk'; e.a = e.t0 > 0 ? 0 : 1; this.emit('appear', e); if (e.cry) this.emit('cry', e); }
        e.a = Math.min(1, e.a + dt * 1.6);
        if (e.kind === 'res') {
          if (e.st === 'turn') { e.tt += dt; if (e.tt < e.turnT && !closing && !shut) continue; e.st = 'walk'; e.v = c.v * TURN_V; this.emit('cry', e); }
          if (e.st === 'walk' && e.turnZ && !e.tt && e.z <= e.turnZ && !closing && !shut) { e.st = 'turn'; e.tt = 0.001; this.emit('turn', e); continue; }
          if (e.st === 'walk') { let v = e.v; if (closing && e.z < 5) v *= 1.4; if (shut) v *= 1.2; const z1 = e.z - v * dt; e.dist += v * dt; e.x += (lane(e) - e.x) * dt * (closing && e.z - DOOR < v * (0.95 - this.closeT) ? 5 : e.lane ? 2.5 : 0.25);
            if (e.z > DOOR && z1 <= DOOR) { if (this.gap > SLIP || (closing && this.gap > SLIP * 0.8)) { e.st = 'board'; this.emit('board', e); } else { e.z = DOOR + 0.1; e.st = 'bang'; e.bt = 0; e.gx = this.side(e); if (!e.miss) { e.miss = 1; } this.emit('bang', e); continue; } }
            e.z = z1; }
          else if (e.st === 'board') { e.z -= e.v * 0.95 * dt; e.dist += e.v * dt; e.x -= dt * (0.75 + Math.max(0, 1.35 - e.z) * 5) * Math.max(1, e.v / c.v); if (e.z < 0.72) { e.gone = 1; if (this.mode === 'story') this.saved.push(e.id); else this.count = (this.count || 0) + 1; this.emit('saved', e); } }
          else if (e.st === 'bang') { e.bt += dt; }
        } else if (e.kind === 'dem') {
          if (e.st === 'walk' || e.st === 'rage') {
            if (e.stand > 0) { e.stand -= dt; if (e.stand <= 0) this.emit('moves', e); if (closing) e.stand = 0; continue; }
            if (e.mimic && !e.shown && (e.z <= e.rev || (closing && e.z < e.rev + 1.2) || shut)) { e.shown = 1; e.rt = 0; this.emit('reveal', e); } if (e.shown) e.rt += dt;
            const rage = e.z <= e.zr || (closing && e.z < e.zr + 1.5) || shut; if (rage && e.st === 'walk' && (!e.mimic || e.shown)) { e.st = 'rage'; e.dist = 0; this.emit('rage', e); }
            let v = e.st === 'rage' ? e.v2 : e.v1; if (!closing && !shut && e.st === 'rage' && e.z > e.zl) v = lerp(e.v1, e.v2, 0.25); // пока двери открыты — крадётся, у порога срывается
            if (e.jump && !shut) { if (this.dkOn && e.z > e.zl) v = 0; else if (e.z > e.zl) { v *= 1.75; if (!closing && e.tl) v = Math.min(v, Math.max(0, (e.z - e.zl - Math.max(0, e.tl - this.et) * e.v1 * 0.8) / dt)); } } // свет моргает случайно, но раньше срока кукла не доберётся
            if (shut) v = Math.max(v, 3.5); e.z -= v * dt; e.dist += v * dt; e.x += (lane(e) - e.x) * dt * (e.lane ? 3 : 0.8);
            if (e.z <= DOOR + 0.02) { if (this.gap > GRAB && !shut) { e.z = DOOR; this.kill(e); return; } e.z = DOOR + 0.12; e.st = 'glass'; e.gt = 0; e.gx = this.side(e); this.emit('glass', e); this.hold = Math.max(this.hold || 0, (shut ? this.pt : 0) + 1.5); }
          } else if (e.st === 'glass') e.gt += dt;
        }
      }
      // оставшихся снаружи настигают
      if (shut) for (const e of this.ents) if (e.st === 'bang' && !e.taken) { const d = this.ents.find((q) => q.kind === 'dem' && (q.st === 'glass' || q.z < 2.6)); if (d && e.bt > 0.5) { e.taken = 1; this.emit('taken', e); } }
    }
    /** у какого окна встать: левого или правого, лучше у свободного */
    side(e) { const o = this.ents.find((q) => q !== e && !q.gone && !q.taken && q.gx && (q.st === 'bang' || q.st === 'glass')); return o ? -Math.sign(o.gx) * 0.38 : e.x < -0.05 ? -0.38 : e.x > 0.05 ? 0.38 : this.R() < 0.5 ? -0.38 : 0.38; }
    shut() {
      let h = 0.75; for (const e of this.ents) { if (e.gone) continue; if (e.kind === 'res') { if (e.st === 'board') continue; h = Math.max(h, 1.9); if (e.st !== 'wait' || true) { if (this.mode === 'story' && !this.lost.includes(e.id)) { this.lost.push(e.id); } this.emit('lost', e); } } else { const t = (e.z - DOOR) / 3.5; if (e.st === 'glass') h = Math.max(h, 1.5); else if (t < (this.stop.plan.pry ? 2.4 : 1.5)) h = Math.max(h, t + 1.2); } }
      this.hold = h; this.set('closed'); const g = this.stop.plan.glass; if (g) { const e = { kind: 'dem', id: g, st: 'glass', z: DOOR + 0.12, x: 0, gx: this.R() < 0.5 ? -0.38 : 0.38, gt: 0, a: 1, dist: 0, clip: 'walk', n: 9, sneak: 1, v1: 1, v2: 1, zr: 0, zl: 0 }; if (this.R() < 0.75) { this.ents.push(e); this.hold = 1.7; this.emit('glass', e); this.emit('appear', e); } }
    }
    kill(e) { if (this.over) return; e.st = 'grab'; this.over = { by: e.id, as: e.as, floor: this.stop.floor }; this.emit('kill', e); this.set('dead'); }
  }
  NV.Sim = Sim; NV.plan = plan; NV.mimicId = mimicId; NV.simConst = { DOOR, OPEN_T, CLOSE_T, SLIP, GRAB, T_GRAB };
  if (typeof module !== 'undefined') module.exports = NV;
})();
