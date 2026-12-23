export default async ({ enter, until, ev, shot, sleep }) => {
  await enter('test&seed=5'); await sleep(2500); await shot('1menu');
  await ev(`document.querySelector('#bPlay').click()`); await sleep(1500); await shot('2move'); await until(`NV.test.sim && NV.test.sim.phase==='open'`, 30000); await sleep(1200); await shot('3open'); await sleep(1500); await shot('4open');
  console.log(await ev(`JSON.stringify({i:NV.test.sim.i,ph:NV.test.sim.phase,ents:NV.test.sim.ents.map(e=>[e.id,e.st,e.z.toFixed(1)]),vw:NV.view.vw,vh:NV.view.vh})`));
};
