// подвал: спуск ботом, смерть, строка рекорда
export default async ({ enter, ev, sleep, until, shot, W }) => { await enter('test&seed=9'); await sleep(300); await ev(`NV.test.start({mode:'deep'})`); await sleep(3000); await shot(`d2_${W}_a`);
  const st = await ev(`JSON.stringify({m:NV.test.sim.mode,f:NV.test.sim.stop.floor,ph:NV.test.sim.phase})`); console.log('подвал', st);
  await until(`NV.test.state==='death'`, 45000); await sleep(500); await shot(`d2_${W}_b`);
  console.log(await ev(`JSON.stringify({st:NV.test.state,txt:document.querySelector('#death').innerText.replace(/\\n+/g,' | '),scroll:document.querySelector('#death').scrollHeight+'/'+document.querySelector('#death').clientHeight})`)); };
