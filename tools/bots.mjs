// Проверка баланса: node tools/bots.mjs [игр]. Боты с разной реакцией проходят кампанию и подвал.
import { createRequire } from 'module'; const rq = createRequire(import.meta.url); rq('../game/js/config.js'); rq('../game/js/sim.js'); const NV = globalThis.NV;
const N = +(process.argv[2] || 400), DT = 1 / 60;
// бот видит то же, что игрок: нажимает через react секунд после того, как последний видимый жилец вошёл и в коридоре демон/пусто
function play(seed, bot, mode = 'story') {
  const R = NV.rng(seed * 7 + 3); const s = new NV.Sim({ mode, seed, from: 50 }); let want = -1, reason = null, guard = 0; const log = {};
  while (!s.over && s.phase !== 'lobby' && guard++ < 60 * 60 * 40) { s.step(DT); s.ev.length = 0; if (mode === 'deep' && s.score > 300) break;
    if (s.phase === 'open' || s.phase === 'opening') { const vis = s.ents.filter((e) => !e.gone && e.st !== 'wait' && e.a > 0.3); const res = vis.filter((e) => e.kind === 'res' && (e.z > 1.6 + e.v * bot.early)); const threat = vis.filter((e) => e.kind === 'dem' && (!e.mimic || e.shown) && (!e.jump || s.dkOn || e.seen)); vis.forEach((e) => { if (s.dkOn) e.seen = 1; });
      const near = Math.min(99, ...threat.map((e) => e.z)); let go = null; if (threat.length && !res.length) go = 'clear'; else if (threat.length && near < bot.panic) go = 'panic';
      if (go) { if (reason === null) { reason = go; want = s.t + Math.max(0.12, bot.react + (R() + R() - 1) * bot.jit); } } else if (reason !== null && want > s.t) { reason = null; }
      if (reason !== null && s.t >= want) { s.button(); want = s.t + 0.16; if (s.phase === 'closing') reason = null; } } else reason = null; }
  return { win: s.phase === 'lobby', saved: s.saved.length, lost: s.lost.length, floor: s.over ? s.over.floor : 1, by: s.over?.by, t: s.t, score: s.score, type: s.stop.type, cnt: s.count || 0 };
}
const bots = { 'мастер 0.25с': { react: 0.25, jit: 0.1, early: 0.55, panic: 4.6 }, 'обычный 0.45с': { react: 0.45, jit: 0.25, early: 0.3, panic: 4.6 }, 'новичок 0.7с': { react: 0.7, jit: 0.4, early: 0.05, panic: 4.4 }, 'медленный 0.95с': { react: 0.95, jit: 0.4, early: 0, panic: 4.2 } };
for (const [n, b] of Object.entries(bots)) { const r = Array.from({ length: N }, (_, i) => play(i + 1, b)); const w = r.filter((x) => x.win); const by = {}, ty = {}; r.filter((x) => !x.win).forEach((x) => { by[x.by] = (by[x.by] || 0) + 1; ty[x.type] = (ty[x.type] || 0) + 1; }); const avg = (a, f) => (a.reduce((s, x) => s + f(x), 0) / Math.max(1, a.length));
  const dec = [50, 40, 30, 20, 10].map((d) => r.filter((x) => !x.win && x.floor <= d && x.floor > d - 10).length); console.log(`${n}: победы ${(100 * w.length / N).toFixed(0)}%, спасено ${avg(w, (x) => x.saved).toFixed(1)}/12, время ${avg(w, (x) => x.t).toFixed(0)}с, смерти по десяткам ${dec.join('/')}, кто: ${JSON.stringify(by)} тип: ${JSON.stringify(ty)}`);
  const d = Array.from({ length: Math.min(N, 150) }, (_, i) => play(i + 1, b, 'deep')); console.log(`   подвал: средняя глубина ${avg(d, (x) => x.score).toFixed(1)}, макс ${Math.max(...d.map((x) => x.score))}`); }
