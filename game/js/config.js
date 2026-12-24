'use strict';
/* Данные игры: персонажи, тексты, темы этажей. Все файлы кладут себя в NV — так игра работает и с сайта, и из одного файла. */
var NV = globalThis.NV = globalThis.NV || {};
(() => {
  // шаг: сколько метров за полный цикл ходьбы; v — обычная скорость, м/с; snd — шаги
  NV.RES = {
    elektrik:  { v: 1.75, cyc: 1.45, snd: 'step_shoe', sex: 'm' }, ohrannik: { v: 1.6, cyc: 1.4, snd: 'step_shoe', sex: 'm' },
    klerk:     { v: 1.8, cyc: 1.4, snd: 'step_shoe', sex: 'm' },   medsestra: { v: 1.75, cyc: 1.3, snd: 'step_soft', sex: 'f' },
    student:   { v: 1.9, cyc: 1.35, snd: 'step_soft', sex: 'f' },  babushka: { v: 1.2, cyc: 0.85, snd: 'step_soft', sex: 'f' },
    dvornik:   { v: 1.5, cyc: 1.3, snd: 'step_heavy', sex: 'm' },  uchitel: { v: 1.55, cyc: 1.2, snd: 'step_shoe', sex: 'f' },
    kurier:    { v: 2.0, cyc: 1.45, snd: 'step_soft', sex: 'm' },  uchenyi: { v: 1.5, cyc: 1.25, snd: 'step_shoe', sex: 'm' },
    povar:     { v: 1.45, cyc: 1.25, snd: 'step_heavy', sex: 'm' }, malchik: { v: 1.7, cyc: 0.95, snd: 'step_soft', sex: 'f' },
  };
  // v1 — подход, v2 — рывок, zr — с какого расстояния рывок; cyc/rcyc — метров на цикл
  NV.DEM = {
    polzun:      { v1: 1.7, v2: 3.4, zr: 5.0, cyc: 1.5, rcyc: 1.9, snd: 'step_claw', every: 0.5 },
    vdova:       { v1: 1.5, v2: 3.2, zr: 4.4, cyc: 2.6, rcyc: 2.4, snd: 'cloth_glide', every: 1, float: 1 },
    dolgovyaz:   { v1: 1.5, v2: 3.6, zr: 5.2, cyc: 2.4, rcyc: 2.6, snd: 'step_soft', every: 0.5 },
    myasnik:     { v1: 1.6, v2: 3.9, zr: 5.6, cyc: 1.7, rcyc: 2.1, snd: 'step_heavy', every: 0.5, pop: 1 },
    potolochnik: { v1: 1.9, v2: 3.7, zr: 4.8, cyc: 1.6, rcyc: 1.8, snd: 'step_claw', every: 0.25, ceil: 1 },
    kukla:       { v1: 1.6, v2: 4.0, zr: 2.9, cyc: 1.4, rcyc: 1.6, snd: 'porcelain', every: 0.5, dark: 1 },
    rogatyi:     { v1: 1.7, v2: 4.2, zr: 5.8, cyc: 1.9, rcyc: 2.4, snd: 'step_hoof', every: 0.5 },
    utoplennik:  { v1: 1.25, v2: 3.0, zr: 4.2, cyc: 1.1, rcyc: 1.5, snd: 'step_wet', every: 0.5 },
    bezlikaya:   { v1: 1.5, v2: 3.3, zr: 3.4, cyc: 1.3, rcyc: 1.6, snd: '', every: 1, mimic: 1 },
    krikun:      { v1: 1.6, v2: 3.5, zr: 3.6, cyc: 1.4, rcyc: 1.7, snd: '', every: 1, mimic: 1 },
  };
  NV.resIds = Object.keys(NV.RES); NV.demIds = Object.keys(NV.DEM);
  NV.THEMES = ['tech2', 'office', 'hotel', 'hospital', 'archive', 'flats'];
  NV.wet = { tech2: 'step_wet', hell: 'step_wet' };
  NV.STARTS = [50, 40, 30, 20, 10];

  const ru = {
    title: 'Не впускай', play: 'Войти в лифт', cont: 'Продолжить с {n} этажа', basement: 'Спуститься в подвал', journal: 'Журнал', settings: 'Настройки',
    warn: 'Наденьте наушники. В игре есть вспышки света и резкие громкие звуки.', loading: 'Лифт вызван', tap: 'Нажмите, чтобы войти', full: 'На весь экран', unfull: 'Выйти из полного экрана',
    close: 'ЗАКРЫТЬ', closeBig: 'Закрыть двери', list: 'ЖИЛЬЦЫ', pause: 'Пауза', resume: 'Продолжить', menu: 'В главное меню', again: 'Сыграть ещё раз', retry: 'Ещё раз с {n} этажа', restart: 'Начать с 50 этажа', back: 'Назад',
    vol: 'Громкость', mus: 'Музыка', calm: 'Меньше вспышек и тряски', lang: 'Язык', on: 'Вкл', off: 'Выкл',
    youLet: 'Кого вы впустили', deep: 'Глубина', best: 'Рекорд', floorU: 'этаж', saved: 'Спасено жильцов', of: 'из', deaths: 'Попыток', time: 'Время', newRec: 'Новый рекорд',
    unknown: 'Ещё не встречали', jResidents: 'Жильцы', jDemons: 'Те, кого нельзя впускать', jHint: 'Записи появляются после встречи.',
    tWait: 'Подождите, пока жилец войдёт', tClose: 'Теперь закройте двери', tDemon: 'Не впускайте. Закройте двери', tKeys: 'Кнопка на панели или пробел', tJam: 'Кнопку заело. Жмите ещё', tPry: 'Оно раздвигает двери. Жмите ещё и ещё',
    i0: 'Диспетчер: лифт пойдёт до первого. По дороге заберите жильцов.', i1: 'Диспетчер: на этажах посторонние. Не впускайте.', i2: 'Диспетчер: не все, кто похож на человека, люди.', i3: 'Диспетчер: шахта обесточена. Стойте тихо.', i4: 'Диспетчер: сверяйтесь со списком. Второго такого же жильца быть не может.', i5: 'Диспетчер: почти приехали. Оно знает, что вы уезжаете.', i6: 'Диспетчер: ниже первого этажа ничего нет.', i7: 'Диспетчер: на этаже кто-то живой. Если пусто, подождите.', i8: 'Диспетчер: не каждый, кто убегает от чудовища, человек.', i9: 'Диспетчер: они научились раздвигать двери. Жмите кнопку, пока не отстанут.', i10: 'Диспетчер: пока чудовище стоит, подождите. За ним может быть живой.', i11: 'Диспетчер: двери закрываются не сразу. Жмите, когда жилец подходит к порогу.',
    lost: 'За дверью', gpuLost: 'Видеокарта отключилась. Обновите страницу.', iphone: 'Беззвучный режим iPhone выключает и звук игры.', end0: 'До первого этажа доехали только вы. Лифт больше никто не вызовет.', end1: 'Кто-то дождался утра. Остальных лучше не вспоминать.', end2: 'Большинство вышло на улицу. На верхних этажах ещё горит свет.', end3: 'Все двенадцать вышли на улицу. Светает.', endT: 'Первый этаж',
    offline: 'Игре нужен WebGL 2. Откройте её в свежем Chrome, Edge, Firefox или Safari.', loadErr: 'Не удалось загрузить часть файлов. Проверьте интернет и обновите страницу.', reload: 'Обновить',
    n: { elektrik: 'Электрик Семён', ohrannik: 'Охранник Палыч', klerk: 'Клерк Аркадий', medsestra: 'Медсестра Вера', student: 'Студентка Лиза', babushka: 'Баба Нюра', dvornik: 'Дворник Захар', uchitel: 'Учительница Инна Львовна', kurier: 'Курьер Тимур', uchenyi: 'Профессор Гольц', povar: 'Повар Вахтанг', malchik: 'Мальчик Егорка',
      polzun: 'Ползун', vdova: 'Вдова', dolgovyaz: 'Долговязый', myasnik: 'Мясник', potolochnik: 'Потолочник', kukla: 'Кукла', rogatyi: 'Рогатый', utoplennik: 'Утопленник', bezlikaya: 'Безликая', krikun: 'Крикун', double: 'Двойник' },
    d: { elektrik: 'Менял проводку на 44-м. Говорит, провода были тёплыми, как руки.', ohrannik: 'Тридцать лет на вахте. Сегодня впервые закрыл пост раньше времени.', klerk: 'Остался доделать отчёт. Коллеги ушли неделю назад и до сих пор стучат.', medsestra: 'Ночная смена. Половины её пациентов нет в картотеке.', student: 'Снимает комнату. Музыку в наушниках не включает: так слышнее.', babushka: 'Вышла за хлебом во вторник. Дошла сегодня.', dvornik: 'Подметает лестницы. На некоторых следы только в одну сторону.', uchitel: 'Проверяет тетради. Почерк в них один и тот же.', kurier: 'Заказ на 33-й этаж. Дверь открыли, но никто не вышел.', uchenyi: 'Измерял высоту здания. Каждый раз получалось больше.', povar: 'Кормил весь дом. Вчера вернулись только пустые тарелки.', malchik: 'Потерял маму на лестнице. Мишку держит крепко.',
      polzun: 'Сначала вы слышите ладони. До лифта он допрыгнет за секунду.', vdova: 'Парит, и слышен только шорох платья. Ускоряется, когда поднимает вуаль.', dolgovyaz: 'Пока стоит, время есть. Весь коридор проходит в два шага.', myasnik: 'Идёт, и лампы над ним лопаются. Закрытые двери умеет раздвигать.', potolochnik: 'Смотрите не только на пол.', kukla: 'Двигается, только когда темно.', rogatyi: 'Ждёт у самого низа. Быстрее всех. Раздвигает закрытые двери, но отстанет, если жать без остановки.', utoplennik: 'Медленный, пока далеко. Рядом с лифтом бросается.', bezlikaya: 'Издали обычная женщина. Шагов не слышно, пол её не отражает, даже если за ней погоня.', krikun: 'Улыбается, пока не подойдёт. В списке жильцов его нет.', double: 'Точная копия жильца, только без шагов и без отражения. Из двоих одинаковых настоящий идёт первым.' },
  };
  const en = {
    title: 'Keep Them Out', play: 'Enter the elevator', cont: 'Continue from floor {n}', basement: 'Go down to the basement', journal: 'Journal', settings: 'Settings',
    warn: 'Wear headphones. The game has flashing lights and sudden loud sounds.', loading: 'Elevator called', tap: 'Press to enter', full: 'Full screen', unfull: 'Exit full screen',
    close: 'CLOSE', closeBig: 'Close the doors', list: 'RESIDENTS', pause: 'Paused', resume: 'Resume', menu: 'Main menu', again: 'Play again', retry: 'Retry from floor {n}', restart: 'Start from floor 50', back: 'Back',
    vol: 'Volume', mus: 'Music', calm: 'Reduce flashes and shaking', lang: 'Language', on: 'On', off: 'Off',
    youLet: 'You let in', deep: 'Depth', best: 'Best', floorU: 'floor', saved: 'Residents saved', of: 'of', deaths: 'Attempts', time: 'Time', newRec: 'New record',
    unknown: 'Not met yet', jResidents: 'Residents', jDemons: 'Those you must keep out', jHint: 'Entries appear once you meet them.',
    tWait: 'Wait for the resident to get in', tClose: 'Now close the doors', tDemon: 'Keep it out. Close the doors', tKeys: 'Panel button or space bar', tJam: 'The button is stuck. Keep pressing', tPry: 'It is forcing the doors. Keep pressing',
    i0: 'Dispatcher: the elevator goes to floor one. Pick up the residents on the way.', i1: 'Dispatcher: there are strangers on the floors. Keep them out.', i2: 'Dispatcher: not everyone who looks human is human.', i3: 'Dispatcher: the shaft has lost power. Stand still.', i4: 'Dispatcher: check the list. There cannot be two of the same resident.', i5: 'Dispatcher: almost there. It knows you are leaving.', i6: 'Dispatcher: there is nothing below floor one.', i7: 'Dispatcher: someone is alive on this floor. If it looks empty, wait.', i8: 'Dispatcher: not everyone running from a monster is human.', i9: 'Dispatcher: they have learned to force the doors. Keep pressing until they give up.', i10: 'Dispatcher: while it stands still, wait. Someone alive may be behind it.', i11: 'Dispatcher: the doors take a moment to close. Press as the resident reaches the door.',
    lost: 'Left behind', end0: 'You came down alone. Nobody will call this elevator again.', end1: 'Some of them lived to see the morning. Best not to think of the rest.', end2: 'Most of them made it out. A light is still on upstairs.', gpuLost: 'The graphics driver stopped. Refresh the page.', iphone: 'Silent mode on iPhone also mutes the game.', end3: 'All twelve walked out into the street. The sky is getting lighter.', endT: 'Floor one',
    offline: 'This game needs WebGL 2. Open it in a recent Chrome, Edge, Firefox or Safari.', loadErr: 'Some files did not load. Check your connection and refresh the page.', reload: 'Refresh',
    n: { elektrik: 'Semyon, electrician', ohrannik: 'Palych, guard', klerk: 'Arkady, clerk', medsestra: 'Vera, nurse', student: 'Liza, student', babushka: 'Granny Nyura', dvornik: 'Zakhar, caretaker', uchitel: 'Inna Lvovna, teacher', kurier: 'Timur, courier', uchenyi: 'Professor Golts', povar: 'Vakhtang, cook', malchik: 'Yegorka, a boy',
      polzun: 'The Crawler', vdova: 'The Widow', dolgovyaz: 'The Lanky One', myasnik: 'The Butcher', potolochnik: 'The Ceiling One', kukla: 'The Doll', rogatyi: 'The Horned One', utoplennik: 'The Drowned', bezlikaya: 'The Faceless', krikun: 'The Howler', double: 'The Double' },
    d: { elektrik: 'Rewired floor 44. Says the wires were warm, like hands.', ohrannik: 'Thirty years at the desk. Tonight he closed it early for the first time.', klerk: 'Stayed to finish a report. His colleagues left a week ago and are still knocking.', medsestra: 'Night shift. Half her patients are not in the files.', student: 'Rents a room. Keeps the music off so she can hear better.', babushka: 'Went out for bread on Tuesday. Arrived today.', dvornik: 'Sweeps the stairs. Some footprints only go one way.', uchitel: 'Grades homework. All of it is in the same handwriting.', kurier: 'A delivery to floor 33. The door opened, but nobody came out.', uchenyi: 'Measured the building. It was taller every time.', povar: 'Fed the whole building. Yesterday only empty plates came back.', malchik: 'Lost his mother on the stairs. Holds the bear tight.',
      polzun: 'You hear the palms first. It reaches the elevator in one second.', vdova: 'Floats. You only hear the rustle of her dress. Speeds up when the veil lifts.', dolgovyaz: 'While it stands still, there is time. It crosses the whole corridor in two steps.', myasnik: 'Lamps burst as he passes. He can force closed doors apart.', potolochnik: 'Do not just watch the floor.', kukla: 'Moves only in the dark.', rogatyi: 'Waits near the bottom. Faster than the rest. Forces closed doors, but gives up if you keep pressing.', utoplennik: 'Slow while it is far away. Close to the elevator, it lunges.', bezlikaya: 'An ordinary woman from afar. No footsteps and no reflection, even with a monster chasing her.', krikun: 'Smiles until he gets close. He is not on the list.', double: 'An exact copy of a resident, but with no footsteps and no reflection. If you see two of them, the first one is real.' },
  };
  NV.TXT = { ru, en };
  NV.lang = 'ru';
  NV.t = (k, o) => { let s = (NV.TXT[NV.lang][k] ?? ru[k] ?? k); if (o) for (const i in o) s = s.replace('{' + i + '}', o[i]); return s; };
})();
