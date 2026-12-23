'use strict';
/* Загрузка: всё скачивается заранее, картинки распаковываются в видеопамять по мере приближения к этажу. */
var NV = globalThis.NV = globalThis.NV || {};
(() => {
  const BASE = 'assets/';
  const A = NV.assets = { blobs: {}, sheets: {}, pack: null, world: {}, use: 0, queue: [] };
  const src = (f) => (NV.EMBED && NV.EMBED[f]) ? NV.EMBED[f] : BASE + f;
  const get = async (f, tries = 6) => { for (let i = 0; ; i++) { try { const r = await fetch(src(f)); if (!r.ok) throw new Error(f + ' ' + r.status); return await r.blob(); } catch (e) { if (i + 1 >= tries) throw e; await new Promise((r) => setTimeout(r, 600 * (i + 1))); } } };
  A.load = async (onp) => {
    A.pack = NV.PACK || JSON.parse(await (await get('pack.json')).text()); const fl = A.pack.files.filter((f) => /\.(webp|mp3)$/.test(f[0])); const tot = fl.reduce((s, f) => s + f[1], 0); let done = 0, i = 0; const fail = [];
    const work = async () => { while (i < fl.length) { const f = fl[i++]; try { A.blobs[f[0]] = await get(f[0]); } catch (e) { if (fail.push(f[0]) > 5) throw e; } done += f[1]; onp(done / tot); } };
    await Promise.all(Array.from({ length: 6 }, work)); if (fail.some((f) => f.endsWith('.webp'))) throw new Error('не загрузились: ' + fail.join(', ')); return fail;
  };
  const bmp = async (blob) => { if (globalThis.createImageBitmap) { try { return await createImageBitmap(blob, { premultiplyAlpha: 'none', colorSpaceConversion: 'none' }); } catch (e) { /* старый Safari: ниже обычная картинка */ } } const u = URL.createObjectURL(blob); try { const im = new Image(); im.src = u; await im.decode(); return im; } finally { setTimeout(() => URL.revokeObjectURL(u), 1000); } };
  A.bmp = bmp;
  A.url = (f) => { const b = A.blobs[f]; if (!b) return ''; return (b._u = b._u || URL.createObjectURL(b)); };
  A.initWorld = async (gl, onp) => { // коридоры и кабина живут в видеопамяти всегда
    A.gl = gl; const W = A.pack.world, ks = Object.keys(W); let n = 0; for (const k of ks) { const j = W[k]; const L = []; for (const l of [0, 1, 2, 3]) L[l] = j.layers.includes(l) ? gl.img(await bmp(A.blobs[`world/${k}_l${l}.webp`]), false, true) : null; const m = A.blobs[`world/${k}_m.webp`]; A.world[k] = { ...j, L, M: m ? gl.img(await bmp(m), false, true) : null }; onp && onp(++n / ks.length); }
    for (const e of ['glass', 'title_ru', 'title_en']) { const b = A.blobs[`world/${e}.webp`]; if (b) { const im = await bmp(b); A.world[e] = { t: gl.img(im, false, true), w: im.width, h: im.height }; } }
    if (A.blobs['faces.webp']) A.faces = await bmp(A.blobs['faces.webp']);
  };
  A.theme = (t) => A.world[t] || A.world.tech2 || A.world.tech;
  /** подготовить персонажа: группы main | back | scare */
  A.want = (id, grp) => { const p = A.pack.sprites[id]; if (!p || !p[grp]) return null; const k = id + '/' + grp; let s = A.sheets[k]; if (!s) { s = A.sheets[k] = { k, id, grp, meta: p[grp], st: 0, use: 0 }; Promise.all([bmp(A.blobs['sprites/' + p[grp].a]), bmp(A.blobs['sprites/' + p[grp].b])]).then(([a, b]) => { s.ia = a; s.ib = b; s.st = 1; A.queue.push(s); }).catch(() => { s.st = -1; }); } s.use = ++A.use; return s; };
  /** не больше одной загрузки в видеопамять за кадр — без рывков */
  A.pump = (max = 1) => { let n = 0; while (A.queue.length && n < max) { const s = A.queue[0]; if (s.st === 1) { s.a = A.gl.img(s.ia, true); s.ia.close && s.ia.close(); s.ia = null; s.st = 2; } else if (s.st === 2) { s.b = A.gl.img(s.ib, true); s.ib.close && s.ib.close(); s.ib = null; s.st = 3; A.queue.shift(); } else A.queue.shift(); n++; } };
  A.trim = (keep, u0 = A.use) => { const l = Object.values(A.sheets).filter((s) => s.st === 3).sort((a, b) => b.use - a.use); let m = 0; for (const [i, s] of l.entries()) { m += s.meta.w * s.meta.h * 10.7; if (s.use > u0 || (i < keep && m < 150e6)) continue; // не больше 150 МБ персонажей сверх нужных сейчас
      A.gl.drop(s.a); A.gl.drop(s.b); delete A.sheets[s.k]; } };
  A.lost = () => { A.sheets = {}; A.queue = []; A.world = {}; };
  A.faceIdx = (id) => NV.resIds.concat(NV.demIds.filter((d) => d !== 'double')).indexOf(id);
})();
