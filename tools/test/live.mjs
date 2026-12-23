// страница глазами обычного игрока: без режима проверки, настоящими нажатиями
export default async ({ cdp, ev, sleep, until, shot, click, key, W, H }) => { const t0 = Date.now(); await cdp('Page.navigate', { url: process.env.BASE }); await sleep(500);
  await until(`document.querySelector('#bGo')&&!document.querySelector('#bGo').hidden`, 50000); console.log('загрузка, с', ((Date.now() - t0) / 1000).toFixed(1));
  const mid = async (s) => { const r = JSON.parse(await ev(`(()=>{const b=document.querySelector('${s}').getBoundingClientRect();return JSON.stringify([b.x+b.width/2,b.y+b.height/2])})()`)); await click(r[0], r[1]); };
  await mid('#bGo'); await sleep(1800); await shot(`lv_${W}_menu`); await mid('#menu .main'); await sleep(9000); await shot(`lv_${W}_game`); await key('Space', ' ', 32); await sleep(1500); await shot(`lv_${W}_close`);
  console.log(await ev(`JSON.stringify({адрес:location.href,язык:document.documentElement.lang,кнопка:!document.querySelector('#bFull').hidden,звук:NV.audio?NV.audio.ctx?.state:'?',поделиться:document.querySelector('claude-share').getBoundingClientRect().width})`)); };
