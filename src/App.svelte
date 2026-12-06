<script lang="ts">
  import { onMount } from 'svelte';
  import { invoke, isTauri } from '@tauri-apps/api/core';
  import { pathFor, eraseAt, bounded } from './lib/ink.js';
  type Point = {x:number,y:number};
  type Stroke = {points:Point[],width:number};
  type Mode = 'ink'|'photo'|'keyboard';
  type Theme = 'system'|'light'|'dark';
  let mode:Mode = 'ink', theme:Theme = 'system';
  let background = 'dots', comfort = false, menu = false, library = false, result = false, focus = false;
  let tool:'pen'|'eraser'='pen', width=4, strokes:Stroke[] = [], past:Stroke[][] = [], future:Stroke[][] = [];
  let svg:SVGSVGElement, active:number|null=null, before:Stroke[]=[];
  let latex='', photo='', photoName='', notice='', runtime='Проверка среды…';
  let photoInput:HTMLInputElement;
  let position='bottom';
  onMount(()=>{
    try {const t=localStorage.getItem('mf-native-theme'); if(t==='light'||t==='dark'||t==='system')theme=t;}catch{}
    if(isTauri()) invoke<{version:string,engine:string}>('app_info').then(info=>runtime=`Rust IPC · ${info.version}`).catch(()=>runtime='Rust IPC: ошибка связи');
    else runtime='Предпросмотр в браузере';
    return ()=>{if(photo)URL.revokeObjectURL(photo);};
  });
  function setTheme(t:Theme){theme=t;try{localStorage.setItem('mf-native-theme',t);}catch{}}
  function point(e:PointerEvent):Point|null {const matrix=svg.getScreenCTM();if(!matrix)return null;const p=new DOMPoint(e.clientX,e.clientY).matrixTransform(matrix.inverse());return bounded(p);}
  function begin(e:PointerEvent){if(active!==null||e.button!==0)return; const p=point(e);if(!p)return;active=e.pointerId;before=strokes;svg.setPointerCapture(e.pointerId);if(tool==='pen')strokes=[...strokes,{points:[p],width}];else strokes=eraseAt(strokes,p);}
  function move(e:PointerEvent){if(e.pointerId!==active)return; const p=point(e);if(!p)return;if(tool==='eraser'){strokes=eraseAt(strokes,p);return;}const last=strokes.at(-1);if(!last)return;strokes=[...strokes.slice(0,-1),{...last,points:[...last.points,p]}];}
  function finish(e:PointerEvent){if(e.pointerId!==active)return;active=null;if(strokes!==before){past=[...past.slice(-49),before];future=[];}if(svg.hasPointerCapture(e.pointerId))svg.releasePointerCapture(e.pointerId);}
  function undo(){if(active!==null||!past.length)return;future=[...future,strokes];strokes=past.at(-1)!;past=past.slice(0,-1);}
  function redo(){if(active!==null||!future.length)return;past=[...past,strokes];strokes=future.at(-1)!;future=future.slice(0,-1);}
  function clear(){if(active!==null||!strokes.length)return;past=[...past.slice(-49),strokes];strokes=[];future=[];}
  function key(e:KeyboardEvent){if(mode!=='ink'||e.target instanceof HTMLInputElement||e.target instanceof HTMLTextAreaElement||!(e.ctrlKey||e.metaKey)||e.key.toLowerCase()!=='z')return;e.preventDefault();if(e.shiftKey)redo();else undo();}
  function changeMode(m:Mode){if(active===null){mode=m;notice='';}}
  function pickPhoto(e:Event){const f=(e.currentTarget as HTMLInputElement).files?.[0];if(!f)return;if(!['image/png','image/jpeg','image/webp'].includes(f.type)||f.size>20*1024*1024){notice='Выбери PNG, JPEG или WebP до 20 МБ.';return;}if(photo)URL.revokeObjectURL(photo);photo=URL.createObjectURL(f);photoName=f.name;notice='';}
  async function copy(){try{await navigator.clipboard.writeText(latex);notice='LaTeX скопирован.';}catch{notice='Не удалось скопировать. Выдели текст вручную.';}}
</script>
<svelte:window on:keydown={key}/>
<div class:comfort class="app" data-theme={theme}>
  <header><div class="brand"><span class="mark">∑</span> MathFlow <small>Native</small></div><span class="header-center">Рабочая область</span><span class="version">0.1 Foundation</span></header>
  <main>
    <div class="topbar">
      <div class="left-actions">
        <button class="square" title="Настройки" aria-label="Настройки" aria-expanded={menu} on:click={()=>menu=!menu}><svg viewBox="0 0 24 24"><path d="M5 6h14M5 12h14M5 18h14"/></svg></button>
        <button class="square" title="Библиотека" aria-label="Библиотека" aria-pressed={library} on:click={()=>{library=!library;focus=false;}}><svg viewBox="0 0 24 24"><rect x="3" y="4" width="18" height="16" rx="2"/><path d="M9 4v16"/></svg></button>
      </div>
      <nav class="floating modes" aria-label="Способ ввода">
        <button class:active={mode==='ink'} aria-pressed={mode==='ink'} on:click={()=>changeMode('ink')}>Рукопись</button>
        <button class:active={mode==='photo'} aria-pressed={mode==='photo'} on:click={()=>changeMode('photo')}>Фото</button>
        <button class:active={mode==='keyboard'} aria-pressed={mode==='keyboard'} on:click={()=>changeMode('keyboard')}>Клавиатура</button>
      </nav>
      <div class="right-actions"><span class="status"><i></i> Движок не подключён</span><button class="square" aria-label="Режим концентрации" title="Режим концентрации" aria-pressed={focus} on:click={()=>{focus=!focus;menu=false;}}><svg viewBox="0 0 24 24"><path d="M9 3H3v6m12-6h6v6M3 15v6h6m12-6v6h-6"/></svg></button></div>
    </div>
    {#if menu}<section class="floating settings" aria-label="Настройки"><h2>Настройки</h2><label>Тема <select value={theme} on:change={e=>setTheme(e.currentTarget.value as Theme)}><option value="system">Системная</option><option value="light">Светлая</option><option value="dark">Тёмная</option></select></label><label>Фон <select bind:value={background}><option value="dots">Точки</option><option value="grid">Клетка</option><option value="blank">Чистый лист</option></select></label><label>Положение инструментов <select bind:value={position}><option value="bottom">Снизу</option><option value="top">Сверху</option></select></label><label class="check"><input type="checkbox" bind:checked={comfort}/> Удобный режим</label><button on:click={()=>menu=false}>Закрыть</button></section>{/if}
    <div class="workspace">
      {#if library&&!focus}<aside class="floating side library"><div class="panel-head"><h2>Мои формулы</h2><button aria-label="Закрыть библиотеку" on:click={()=>library=false}>×</button></div><p>Библиотека появится на этапе SQLite. Пока сохранение формул не реализовано.</p></aside>{/if}
      <section class="work" aria-label="Рабочий холст">
        {#if mode==='ink'}
          <div class="board {background}">
            <svg class="drawing" role="img" aria-label="Холст рукописного ввода" viewBox="0 0 1200 760" bind:this={svg} on:pointerdown={begin} on:pointermove={move} on:pointerup={finish} on:pointercancel={finish} on:lostpointercapture={finish}>
              {#each strokes as stroke}<path d={pathFor(stroke.points)} stroke-width={stroke.width} stroke="currentColor" fill="none" stroke-linecap="round" stroke-linejoin="round"/>{/each}
            </svg>
            {#if !strokes.length}<div class="hint">Напишите формулу<br/><small>Мышью, пальцем или пером</small></div>{/if}
          </div>
          <div class="tools-wrap" class:at-top={position==='top'}>
            <div class="floating tools" aria-label="Инструменты рисования">
              <button class:active={tool==='pen'} aria-pressed={tool==='pen'} title="Перо" aria-label="Перо" on:click={()=>tool='pen'}><svg viewBox="0 0 24 24"><path d="m4 16 12-12 4 4L8 20H4v-4m9-9 4 4"/></svg>{#if comfort}<span>Перо</span>{/if}</button>
              <button class:active={tool==='eraser'} aria-pressed={tool==='eraser'} title="Ластик (целый штрих)" aria-label="Ластик" on:click={()=>tool='eraser'}><svg viewBox="0 0 24 24"><path d="m3 14 10-11 8 8-9 10H9zM7 10l10 10M12 21h9"/></svg>{#if comfort}<span>Ластик</span>{/if}</button>
              <span class="separator"></span><button title="Отменить (Ctrl+Z)" aria-label="Отменить" disabled={!past.length} on:click={undo}><svg viewBox="0 0 24 24"><path d="m8 5-5 5 5 5m-5-5h10a7 7 0 0 1 7 7"/></svg></button>
              <button title="Повторить (Ctrl+Shift+Z)" aria-label="Повторить" disabled={!future.length} on:click={redo}><svg viewBox="0 0 24 24"><path d="m16 5 5 5-5 5m5-5H11a7 7 0 0 0-7 7"/></svg></button><span class="separator"></span>
              <label class="thickness" title="Толщина линии"><span>Толщина</span><input type="range" min="2" max="12" step="1" bind:value={width} aria-label="Толщина линии"/></label>
              <button title="Очистить" aria-label="Очистить" disabled={!strokes.length} on:click={clear}><svg viewBox="0 0 24 24"><path d="m6 6 12 12M18 6 6 18"/></svg></button>
            </div>
          </div>
        {:else if mode==='photo'}
          <div class="photo-area"><input type="file" accept="image/png,image/jpeg,image/webp" bind:this={photoInput} on:change={pickPhoto} hidden/>{#if photo}<img src={photo} alt="Загруженная формула"/><p>{photoName}</p>{:else}<h2>Добавить фотографию</h2><p>PNG, JPEG или WebP до 20 МБ</p>{/if}<button on:click={()=>photoInput.click()}>Выбрать изображение</button></div>
        {:else}<div class="keyboard-area"><h2>Ввод LaTeX</h2><label for="latex">Математическое выражение</label><textarea id="latex" bind:value={latex} placeholder="Введите LaTeX…"></textarea><button class="primary" on:click={()=>{result=true;focus=false;}}>Показать исходный текст</button><p>Визуальный редактор MathLive будет подключён отдельно.</p></div>{/if}
        {#if mode!=='keyboard'}<div class="recognition"><button class="primary" disabled title="Подключение нейросети запланировано на следующий этап">Распознать формулу</button><small>Распознавание пока недоступно</small></div>{/if}
      </section>
      {#if result&&!focus}<aside class="floating side result"><div class="panel-head"><h2>Результат</h2><button aria-label="Закрыть результат" on:click={()=>result=false}>×</button></div><p>Исходный LaTeX, введённый вручную:</p><pre>{latex||'Нет выражения'}</pre><button disabled={!latex} on:click={copy}>Копировать LaTeX</button><button disabled>Экспорт в Word</button></aside>{/if}
    </div>
  </main>
  <footer><span>{runtime}</span><span role="status">{notice||'Локальный режим · Без регистрации'}</span><span>Foundation</span></footer>
</div>
