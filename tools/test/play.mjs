// полный проход ботом: node tools/test/run.mjs tools/test/play.mjs ш в  (SEED, SPEED, SHOTS=1, FROM=50)
import fs from 'node:fs';
export default async ({ enter, until, ev, shot, sleep, W, H }) => {
  const seed = process.env.SEED || 5, p = `p${seed}_${W}_`; await enter('test&seed=' + seed); await ev(fs.readFileSync('tools/test/bot.js', 'utf8')); await ev(`NV.test.D.tut=1;NV.test.speed=${process.env.SPEED || 3};NV.test.start({mode:'${process.env.MODE || 'story'}',from:${process.env.FROM || 50}})`);
  let last = '', n = 0; const t0 = Date.now(); const lim = +(process.env.LIM || 95) * 1000, ft = [];
  while (Date.now() - t0 < lim) { const s = await ev(`(()=>{const s=NV.test.sim;return s?{st:NV.test.state,ph:s.phase,i:s.i,fl:s.stop.floor,ty:s.stop.type,th:s.stop.theme,sv:s.saved.length,ls:s.lost.length,by:s.over&&s.over.by,e:s.ents.map(e=>e.id+':'+e.st+':'+e.z.toFixed(1)),near:Math.min(99,...s.ents.filter(e=>!e.gone&&e.st!=='wait').map(e=>e.z)),stl:s.stalled}:{st:NV.test.state}})()`);
    const k = s.i + s.ph + (s.stl === 1 ? 'T' : ''); if (k !== last && ['open', 'closed', 'dead', 'lobby'].includes(s.ph) || (s.stl === 1 && k !== last)) { console.log(`${s.i} эт.${s.fl} ${s.ty}/${s.th} ${s.ph}${s.stl === 1 ? ' СТОИМ' : ''} спасено ${s.sv} потеряно ${s.ls} ${s.e.join(' ')}`); }
    if (process.env.SHOTS && k !== last && s.ph === 'closed') await shot(p + String(s.i).padStart(2, '0') + 'c'); if (process.env.SHOTS && s.ph === 'open' && s.near < 6 && last !== k + 'x' && n !== s.i + 100) { n = s.i + 100; await shot(p + String(s.i).padStart(2, '0') + 'o'); } last = k; if (s.st === 'death' || s.st === 'end') { await sleep(400); await shot(p + s.st); console.log('итог', s.st, JSON.stringify(s)); break; } await sleep(50); }
};
