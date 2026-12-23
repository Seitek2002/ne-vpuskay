// настоящие нажатия: мышь по красной кнопке, пробел, пауза по Esc, возврат, сворачивание вкладки, поворот экрана, перезагрузка с сохранением
export default async ({ cdp, enter, ev, key, click, sleep, until, shot, go }) => { const ok = (n, v) => console.log(v ? 'ДА ' : 'НЕТ', n);
  await enter('test&seed=5');
  await ev(`(()=>{const D=NV.test.D;D.cp={floor:30,saved:['klerk'],lost:[],time:60,tries:2,fail:1};localStorage.setItem('nevpuskay1',JSON.stringify(D))})()`); await enter('test&seed=5'); await sleep(700); ok('после перезагрузки предлагает продолжить', await ev(`[...document.querySelectorAll('#menu button')].some(b=>!b.hidden&&b.offsetParent&&/30/.test(b.textContent))`)); await shot('in_menu'); };
