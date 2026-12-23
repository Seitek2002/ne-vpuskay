import { createRequire } from 'module'; const rq = createRequire(import.meta.url); rq('../../game/js/config.js'); rq('../../game/js/sim.js'); const NV = globalThis.NV; const c = {}; let d = 0, n = 400;
for (let i = 1; i <= n; i++) for (const s of NV.campaign(i, 50, { saved: [], lost: [] }).stops) if (['mimic', 'double'].includes(s.type)) { const k = Math.ceil(s.floor / 10) * 10 + ' ' + (s.type === 'double' ? 'двойник' : s.dem); c[k] = (c[k] || 0) + 1; }
console.log('встречи притворщиков по десяткам этажей на', n, 'игр:', c);
