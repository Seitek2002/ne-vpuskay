'use strict';
/* Логика игры без графики: расписание остановок, двери, жильцы, демоны. Работает и в Node — для проверки баланса ботами. */
var NV = globalThis.NV = globalThis.NV || {};
(() => {
  const DOOR = 1.6, OPEN_T = 1.0, CLOSE_T = 1.15, SLIP = 0.30, GRAB = 0.22;
  const lerp = (a, b, t) => a + (b - a) * t, clamp = (x, a, b) => Math.min(b, Math.max(a, x));
  NV.rng = (seed) => { let s = seed >>> 0 || 1; const f = () => { s = (s + 0x6D2B79F5) | 0; let t = Math.imul(s ^ (s >>> 15), 1 | s); t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t; return ((t ^ (t >>> 14)) >>> 0) / 4294967296; };
    f.pick = (a) => a[Math.floor(f() * a.length)]; f.range = (a, b) => a + (b - a) * f(); f.shuffle = (a) => { a = a.slice(); for (let i = a.length - 1; i > 0; i--) { const j = Math.floor(f() * (i + 1)); [a[i], a[j]] = [a[j], a[i]]; } return a; }; return f; };
  const gapClose = (t) => clamp(1 - Math.pow(clamp(t / CLOSE_T, 0, 1), 1.2), 0, 1);
  const T_GRAB = CLOSE_T * Math.pow(1 - GRAB, 1 / 1.2);  // через сколько после нажатия демон уже не пролезет

  /* ---------- расписание ---------- */
  // Время считается от момента, когда двери полностью открылись
  function demonEnt(id, tLethal, D, R, extra) {
    const c = NV.DEM[id], v1 = c.v1 * lerp(1, 1.18, D), v2 = c.v2 * lerp(1, 1.12, D);
    // «поздно» = если нажать после tLethal, демон успеет: рывок начинается с закрытия, если он ближе zr+1.5
    const zl = DOOR + v2 * T_GRAB; const e = { kind: 'dem', id, v1, v2, zr: Math.max(c.zr, zl + 0.15), x: R.range(-0.3, 0.3), ph: R(), clip: 'walk', ...extra };
    let z0 = zl + v1 * tLethal; e.t0 = 0; if (z0 > 15) { e.t0 = tLethal - (15 - zl) / v1; z0 = 15; } if (z0 < zl + 1.2) { z0 = zl + 1.2; } e.z = z0; e.zl = zl; return e;
  }
  function resEnt(id, tCross, R, extra) { const c = NV.RES[id]; let z = DOOR + c.v * tCross, t0 = 0; if (z > 9.5) { t0 = tCross - (9.5 - DOOR) / c.v; z = 9.5; } return { kind: 'res', id, v: c.v, z, t0, x: R.range(-0.32, 0.32), ph: R(), clip: 'walk', ...extra }; }
  const win = (D) => lerp(2.5, 1.15, clamp(D, 0, 1)) - Math.max(0, D - 1) * 0.2; // окно безошибочного нажатия, секунды
  function plan(type, D, R, o) {
    const p = { type, ents: [], dark: 0, jam: 0, auto: 0, glass: null }; const res = o.res || [], dem = o.dem; let t = lerp(2.6, 2.0, D) + R.range(0, 0.6);
    const addRes = (gap = 1.25) => { res.forEach((id, i) => { const tc = t + i * gap; p.ents.push(resEnt(id, tc, R, { x: (i % 2 ? 1 : -1) * R.range(0.12, 0.42) })); p.last = tc; }); };
    if (type === 'res') { addRes(); }
    else if (type === 'chase') { addRes(); p.ents.push(demonEnt(dem, p.last - 0.7 + win(D) + (o.slack || 0), D, R)); }
    else if (type === 'demon') { p.ents.push(demonEnt(dem, Math.max(1.2, lerp(3.6, 2.0, D)) + R.range(0, 0.8), D, R)); }
    else if (type === 'stare') { addRes(); const e = demonEnt(dem, p.last - 0.7 + win(D), D, R); const c = 2.4; e.z = Math.max(e.zl + 1.6, e.z - 1.5); e.stand = Math.max(0, p.last - 0.7 + win(D) - (e.z - e.zl) / e.v1); e.t0 = 0; p.ents.push(e); void c; }
    else if (type === 'mimic') { const tl = lerp(3.4, 2.6, D) + (res.length ? 0.6 : 0); const e = demonEnt(dem, tl, D, R, { clip: 'norm', mimic: 1 }); e.rev = e.zl + e.v1 * lerp(2.2, 1.15, clamp(D, 0, 1)); p.ents.push(e); if (res.length) { t = tl - 0.95; res.forEach((id, i) => p.ents.push(resEnt(id, t - i * 1.2, R, { x: -Math.sign(e.x || 1) * 0.35 }))); e.x = Math.abs(e.x) * (e.x < 0 ? -1 : 1); } }
    else if (type === 'double') { const e = demonEnt('double', 3.4, D, R, { clip: 'walk', as: o.as, mimic: 1 }); e.rev = e.zl + e.v1 * lerp(1.5, 0.95, D); p.ents.push(e); if (res.length) { res.forEach((id) => p.ents.push(resEnt(id, 2.2, R, { x: 0.35 }))); e.x = -0.3; } }
    else if (type === 'dark') { p.dark = 1; t += 0.8; addRes(); const tl = (res.length ? p.last - 0.7 + win(D) : 4.2) + 0.25; const e = demonEnt('kukla', tl, D, R); e.jump = 1; e.tl = tl; p.ents.push(e); }
    else if (type === 'empty') { p.auto = lerp(3.2, 2.6, D); if (dem) p.glass = dem; }
    if (o.jam) { p.jam = o.jam; for (const e of p.ents) if (e.kind === 'dem') { e.z += e.v1 * 0.55 * o.jam; e.zl += 0; } }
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
    const push = (list, top) => { const f = floors(top, list.length); list.forEach((l, i) => { const D = clamp((50 - f[i]) / 48, 0, 1); stops.push({ floor: f[i], D, ...l, plan: plan(l.type, D * 0.95 * soft, R, l) }); }); };
    const doubleOf = () => ({ lazy: 1 }), masks = R.shuffle(['bezlikaya', 'krikun']); // кто из притворщиков встретится первым — каждый раз по-разному
    for (const d of decs) {
      if (d === 50) push([{ type: 'res', res: [nx()], tut: 1, say: 'i0' }, { type: 'demon', dem: 'utoplennik', tut: 2, say: 'i1' }, { type: 'chase', res: [nx()], dem: 'polzun' }, ...R.shuffle([{ type: 'empty', dem: 'vdova' }, { type: 'chase', res: [nx()], dem: 'utoplennik' }])], 50);
      if (d === 40) push([{ type: 'mimic', dem: masks[0], say: 'i2' }, ...R.shuffle([{ type: 'chase', res: [nx()], dem: 'vdova' }, { type: 'stare', res: [nx()], dem: 'dolgovyaz' }, { type: 'demon', dem: 'polzun' }])], 40);
      if (d === 30) push([...R.shuffle([{ type: 'chase', res: [nx()], dem: 'myasnik' }, { type: 'mimic', dem: masks[1], res: [nx()] }]), { type: 'dark', stall: 1, say: 'i3' }, ...R.shuffle([{ type: 'chase', res: [nx()], dem: R.pick(['utoplennik', 'vdova']) }, { type: 'empty', dem: 'krikun' }])], 30);
      if (d === 20) push([{ type: 'chase', res: [nx()], dem: 'potolochnik' }, { type: 'double', ...doubleOf(), say: 'i4' }, ...R.shuffle([{ type: 'chase', res: [nx()], dem: R.pick(['polzun', 'dolgovyaz']) }, { type: 'demon', dem: 'myasnik', jam: 2 }])], 20);
      if (d === 10) push([...R.shuffle([R() < 0.6 ? { type: 'double', ...doubleOf() } : { type: 'mimic', dem: R.pick(masks) }, { type: 'dark', res: [nx()] }, { type: 'chase', dem: R.pick(['potolochnik', 'myasnik']), res: [], jam: 1 }]), { type: 'chase', res: [nx()], dem: 'rogatyi', say: 'i5', slack: 0.22 }], 10);
    }
    for (const s of stops) { s.res = (s.res || []).filter(Boolean); if (!s.res.length && s.type === 'chase') { s.type = 'demon'; s.plan = plan('demon', s.D, R, s); } if (s.type === 'res' && !s.res.length) { s.type = 'empty'; s.plan = plan('empty', s.D, R, s); } }
    let last = ''; for (const s of stops) { let th = R.pick(NV.THEMES.filter((x) => x !== last)); s.theme = th; last = th; }
    stops.push({ floor: 1, type: 'lobby', theme: 'lobby', plan: { type: 'lobby', ents: [], dark: 0, jam: 0 }, D: 1, res: [] });
    return { stops, R };
  };
  /** Подвал: бесконечные остановки, n — номер */
  NV.endlessStop = (R, n, last) => {
    const D = Math.min(3.2, 0.45 + n * 0.045); const all = NV.demIds.filter((d) => !['kukla', 'bezlikaya', 'krikun'].includes(d)); const res = () => R.pick(NV.resIds); const r = R(); let s;
    if (n === 0) s = { type: 'chase', res: [res()], dem: 'utoplennik', say: 'i6' };
    else if (r < 0.40) s = { type: 'chase', res: [res()], dem: R.pick(all) }; else if (r < 0.52) { const a = R.shuffle(NV.resIds); s = { type: 'chase', res: [a[0], a[1]], dem: R.pick(all) }; } else if (r < 0.62) s = { type: 'mimic', dem: R.pick(['bezlikaya', 'krikun']), res: R() < 0.5 ? [res()] : [] };
    else if (r < 0.74) s = { type: 'dark', res: R() < 0.6 ? [res()] : [] }; else if (r < 0.84) s = { type: 'demon', dem: R.pick(all), jam: R() < 0.6 ? 2 : 0 }; else if (r < 0.93) s = { type: 'stare', res: [res()], dem: R.pick(['dolgovyaz', 'rogatyi', 'vdova']) }; else s = { type: 'empty', dem: R.pick(all) };
    s.res = s.res || []; s.D = D; s.plan = plan(s.type, D, R, s); s.floor = last - (R() < 0.35 ? 2 : 1); s.theme = R() < 0.55 ? 'hell' : R.pick(NV.THEMES); return s;
  };

  /* ---------- игра ---------- */
  class Sim {
    constructor(o) { // {mode:'story'|'deep', seed, from, saved, lost, tut}
      this.mode = o.mode; this.seed = o.seed; this.ev = []; this.saved = (o.saved || []).slice(); this.lost = (o.lost || []).slice(); this.score = 0; this.t = 0; this.tut = o.tut !== false; this.soft = 1 - Math.min(0.75, (o.ease || 0) * 0.2); this.ents = []; this.gap = 0; this.floor = o.mode === 'deep' ? 0 : o.from; this.y = 0; this.vy = 0; this.R = NV.rng(o.seed ^ 0x5bd1);
      if (o.mode === 'deep') { this.dr = NV.rng(o.seed); this.stops = [NV.endlessStop(this.dr, 0, 0)]; this.stops.push(NV.endlessStop(this.dr, 1, this.stops[0].floor)); this.floorShown = 0; } else { const c = NV.campaign(o.seed, o.from, { saved: this.saved, lost: this.lost, ease: o.ease }); this.stops = c.stops; }
      this.i = -1; this.light = [1, 1, 1, 1]; this.power = 1; this.jam = 0; this.press = 0; this.over = null; this.go();
    }
    emit(n, d) { this.ev.push([n, d]); }
    get stop() { return this.stops[this.i]; } get next() { return this.stops[this.i + 1]; }
    set(p) { this.phase = p; this.pt = 0; this.emit(p); }
    go() { // поехали к следующей остановке
      const from = this.i < 0 ? this.floor : this.stop.floor; this.i++; if (this.mode === 'deep') { while (this.stops.length < this.i + 3) this.stops.push(NV.endlessStop(this.dr, this.stops.length, this.stops[this.stops.length - 1].floor)); }
      const s = this.stop; if (s.lazy) { const as = this.saved.length ? this.R.pick(this.saved) : null; if (as) { s.as = as; s.plan = plan('double', s.D * this.soft, this.R, s); } else { s.type = 'demon'; s.dem = 'dolgovyaz'; s.plan = plan('demon', s.D, this.R, s); } }
      this.from = from; const n = Math.max(1, from - s.floor); this.trip = this.i === 0 && this.mode !== 'deep' && from === 50 ? 5.2 : 1.7 + 0.42 * Math.min(n, 4) + 0.12 * Math.max(0, n - 4); this.stalled = 0; this.ents = []; this.set('move');
    }
    /** нажата кнопка закрытия */
    button() {
      if (this.over) return; if (this.stop.type !== 'lobby' && (this.phase === 'open' || (this.phase === 'opening' && this.pt > 0.55))) { if (this.jamLeft > 0) { this.jamLeft--; this.emit('jam', this.jamLeft); return; } this.gap0 = this.gap; this.closeT = this.phase === 'opening' ? CLOSE_T * Math.pow(1 - this.gap, 1 / 1.2) : 0; this.emit('press'); this.tClosePress = this.t; this.set('closing'); } else this.emit('click');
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
      else if (this.phase === 'closed') { this.et += dt; this.run(dt); if (this.pt > this.hold) { if (this.mode === 'deep') this.score = -s.floor; this.emit('leave', { ents: this.ents, floor: s.floor, theme: s.theme }); this.go(); } }
      else if (this.phase === 'dead' || this.phase === 'lobby') { this.et += dt; if (this.phase === 'dead') this.run(dt); }
    }
    begin() { const p = this.stop.plan; this.et = -OPEN_T; this.idle = 0; this.jamLeft = p.jam || 0; this.ents = p.ents.map((e, i) => ({ ...e, n: i, dist: 0, st: 'wait', a: 0, snd: 0 })); for (const e of this.ents) if (e.t0 <= 0) { e.t0 = -OPEN_T; if (e.stand > 0) e.stand += OPEN_T; else if (!e.jump) e.z += (e.v || e.v1) * OPEN_T; } /* идут уже во время открытия, не возникают из пустоты */ if (p.dark) { this.dk = 0; this.dkOn = true; } if (this.stop.type === 'lobby') this.emit('win'); }
    /** доля света в «тёмных» сценах: лампы гаснут и вспыхивают */
    blink(dt) { this.dk -= dt; if (this.dk <= 0) { this.dkOn = !this.dkOn; this.dk = this.dkOn ? this.R.range(0.28, 0.55) : this.R.range(0.42, 0.8); this.emit(this.dkOn ? 'lampOn' : 'lampOff'); } }
    run(dt) {
      const closing = this.phase === 'closing', shut = this.phase === 'closed', p = this.stop.plan; if (p.dark && !shut) this.blink(dt);
      for (const e of this.ents) { if (e.gone) continue; const c = e.kind === 'res' ? NV.RES[e.id] : NV.DEM[e.id];
        if (e.st === 'wait') { if (this.et < e.t0) continue; e.st = 'walk'; e.a = e.t0 > 0 ? 0 : 1; this.emit('appear', e); }
        e.a = Math.min(1, e.a + dt * 1.6);
        if (e.kind === 'res') {
          if (e.st === 'walk') { let v = e.v; if (closing && e.z < 5) v *= 1.4; if (shut) v *= 1.2; const z1 = e.z - v * dt; e.dist += v * dt; e.x += (0 - e.x) * dt * (closing && e.z - DOOR < v * (0.95 - this.closeT) ? 5 : 0.25);
            if (e.z > DOOR && z1 <= DOOR) { if (this.gap > SLIP || (closing && this.gap > SLIP * 0.8)) { e.st = 'board'; this.emit('board', e); } else { e.z = DOOR + 0.1; e.st = 'bang'; e.bt = 0; e.gx = this.side(e); if (!e.miss) { e.miss = 1; } this.emit('bang', e); continue; } }
            e.z = z1; }
          else if (e.st === 'board') { e.z -= e.v * 0.95 * dt; e.dist += e.v * dt; e.x -= dt * (0.75 + Math.max(0, 1.35 - e.z) * 5); if (e.z < 0.72) { e.gone = 1; if (this.mode === 'story') this.saved.push(e.id); else this.count = (this.count || 0) + 1; this.emit('saved', e); } }
          else if (e.st === 'bang') { e.bt += dt; }
        } else if (e.kind === 'dem') {
          if (e.st === 'walk' || e.st === 'rage') {
            if (e.stand > 0) { e.stand -= dt; if (e.stand <= 0) this.emit('moves', e); if (closing) e.stand = 0; continue; }
            if (e.mimic && !e.shown && (e.z <= e.rev || (closing && e.z < e.rev + 1.2) || shut)) { e.shown = 1; e.rt = 0; this.emit('reveal', e); } if (e.shown) e.rt += dt;
            const rage = e.z <= e.zr || (closing && e.z < e.zr + 1.5) || shut; if (rage && e.st === 'walk' && (!e.mimic || e.shown)) { e.st = 'rage'; e.dist = 0; this.emit('rage', e); }
            let v = e.st === 'rage' ? e.v2 : e.v1; if (!closing && !shut && e.st === 'rage' && e.z > e.zl) v = lerp(e.v1, e.v2, 0.25); // пока двери открыты — крадётся, у порога срывается
            if (e.jump && !shut) { if (this.dkOn && e.z > e.zl) v = 0; else if (e.z > e.zl) { v *= 1.75; if (!closing && e.tl) v = Math.min(v, Math.max(0, (e.z - e.zl - Math.max(0, e.tl - this.et) * e.v1 * 0.8) / dt)); } } // свет моргает случайно, но раньше срока кукла не доберётся
            if (shut) v = Math.max(v, 3.5); e.z -= v * dt; e.dist += v * dt; e.x += (0 - e.x) * dt * 0.8;
            if (e.z <= DOOR + 0.02) { if (this.gap > GRAB) { e.z = DOOR; this.kill(e); return; } e.z = DOOR + 0.12; e.st = 'glass'; e.gt = 0; e.gx = this.side(e); this.emit('glass', e); this.hold = Math.max(this.hold || 0, (shut ? this.pt : 0) + 1.5); }
          } else if (e.st === 'glass') e.gt += dt;
        }
      }
      // оставшихся снаружи настигают
      if (shut) for (const e of this.ents) if (e.st === 'bang' && !e.taken) { const d = this.ents.find((q) => q.kind === 'dem' && (q.st === 'glass' || q.z < 2.6)); if (d && e.bt > 0.5) { e.taken = 1; this.emit('taken', e); } }
    }
    /** у какого окна встать: левого или правого, лучше у свободного */
    side(e) { const o = this.ents.find((q) => q !== e && !q.gone && q.gx && (q.st === 'bang' || q.st === 'glass')); return o ? -Math.sign(o.gx) * 0.38 : e.x < -0.05 ? -0.38 : e.x > 0.05 ? 0.38 : this.R() < 0.5 ? -0.38 : 0.38; }
    shut() {
      let h = 0.75; for (const e of this.ents) { if (e.gone) continue; if (e.kind === 'res') { if (e.st === 'board') continue; h = Math.max(h, 1.9); if (e.st !== 'wait' || true) { if (this.mode === 'story' && !this.lost.includes(e.id)) { this.lost.push(e.id); } this.emit('lost', e); } } else { const t = (e.z - DOOR) / 3.5; if (e.st === 'glass') h = Math.max(h, 1.5); else if (t < 1.5) h = Math.max(h, t + 1.2); } }
      this.hold = h; this.set('closed'); const g = this.stop.plan.glass; if (g) { const e = { kind: 'dem', id: g, st: 'glass', z: DOOR + 0.12, x: 0, gx: this.R() < 0.5 ? -0.38 : 0.38, gt: 0, a: 1, dist: 0, clip: 'walk', n: 9, sneak: 1, v1: 1, v2: 1, zr: 0, zl: 0 }; if (this.R() < 0.75) { this.ents.push(e); this.hold = 1.7; this.emit('glass', e); this.emit('appear', e); } }
    }
    kill(e) { if (this.over) return; e.st = 'grab'; this.over = { by: e.id, as: e.as, floor: this.stop.floor }; this.emit('kill', e); this.set('dead'); }
  }
  NV.Sim = Sim; NV.simConst = { DOOR, OPEN_T, CLOSE_T, SLIP, GRAB, T_GRAB };
  if (typeof module !== 'undefined') module.exports = NV;
})();
