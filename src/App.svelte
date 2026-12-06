<script lang="ts">
  import { onMount } from 'svelte';
  import Library from './lib/Library.svelte';
  import { chooseDraft, PENDING_KEY, serialWriter } from './lib/library.js';
  import MathEditor from './lib/MathEditor.svelte';
  import { mathMLDocument, acceptsLatex } from './lib/math-editor.js';
  import { invoke, isTauri } from '@tauri-apps/api/core';
  import { pathFor, eraseAt, bounded } from './lib/ink.js';
  import { viewport, zoomAt, dockAt, inkBounds, decodeDraft, DRAFT_KEY, MAX_POINTS } from './lib/workspace.js';
  type Point = {x:number,y:number};
  type Stroke = {points:Point[],width:number};
  type Mode = 'ink'|'photo'|'keyboard';
  type Theme = 'system'|'light'|'dark';
  let mode:Mode = 'ink', theme:Theme = 'system';
  let background = 'dots', comfort = false, menu = false, library = false, result = false, focus = false;
  let tool:'pen'|'eraser'|'hand'='pen', width=4, strokes:Stroke[] = [], past:Stroke[][] = [], future:Stroke[][] = [];
  let svg:SVGSVGElement, active:number|null=null, before:Stroke[]=[];
  let latex='', photo='', photoName='', notice='', runtime='Проверка среды…';
  let photoInput:HTMLInputElement;
  type Recognition = {latex:string,model:string,load_seconds:number,inference_seconds:number};
  const models=['PP-FormulaNet_plus-M','PP-FormulaNet_plus-S','PP-FormulaNet-S','PP-FormulaNet_plus-L','UniMERNet'];
  let model=models[0], configured=false, recognizing=false, cancelRequested=false, sending=false;
  let pending:Recognition|null=null;
  let requestId='', requestSerial=0;
  let recognitionMessage='Проверка движка…';
  async function checkEngine(){
    if(!isTauri()){recognitionMessage='Распознавание доступно в настольном приложении';return;}
    try{const state=await invoke<{configured:boolean,busy:boolean}>('recognition_status');configured=state.configured;recognitionMessage=configured?'Движок подключён · модель сохраняется до 2 мин.':'Подготовь движок через setup-engine.ps1 или MATHFLOW_PYTHON';}
    catch{configured=false;recognitionMessage='Не удалось связаться с Rust';}
  }
  async function recognizeFormula(){
    if(!configured||recognizing||active!==null||mode==='keyboard'||(mode==='ink'&&!strokes.length)||(mode==='photo'&&!photo))return;
    recognizing=true;cancelRequested=false;pending=null;requestId=`${Date.now()}-${++requestSerial}`;
    const inputMode=mode, selected=model, snapshot=strokes, photoUrl=photo;
    recognitionMessage='Подготовка изображения…';
    try{
      const blob=inputMode==='ink'?await inkPng(snapshot):await photoPng(photoUrl);
      if(cancelRequested)return;
      const bytes=Array.from(new Uint8Array(await blob.arrayBuffer()));
      if(cancelRequested)return;
      if(bytes.length>16*1024*1024)throw new Error('PNG превышает 16 МБ');
      recognitionMessage='Загрузка модели и распознавание…';sending=true;
      const response=await invoke<Recognition>('recognize_formula',{bytes,model:selected,requestId});
      if(cancelRequested)return;
      if(!acceptsLatex(response.latex))throw new Error('Слишком длинный результат');
      pending=response;result=true;focus=false;
      recognitionMessage=`Готово: загрузка ${response.load_seconds.toFixed(1)} с · распознавание ${response.inference_seconds.toFixed(1)} с`;
      notice='Проверь формулу перед применением.';
      void recordHistory(response.latex,response.model);
    }catch(e){if(!cancelRequested){recognitionMessage='Ошибка распознавания';notice=String(e);}}
    finally{recognizing=false;sending=false;if(cancelRequested){recognitionMessage='Распознавание отменено';notice='Предыдущая формула сохранена.';}}
  }
  async function cancelRecognition(){cancelRequested=true;recognitionMessage='Отмена…';if(sending){try{await invoke('cancel_recognition',{requestId});}catch(e){notice=String(e);}}}
  function acceptRecognition(){if(!pending||libraryBusy)return;latex=pending.latex;pending=null;rawMode=false;selectedId=null;title='';category='';tags='';notice='Результат принят. Можно редактировать и копировать.';}
  type Entry={id:number,latex:string,title:string,category:string,tags:string};
  let revision=0, selectedId:number|null=null, title='', category='', tags='', libraryBusy=false;
  async function recordHistory(value:string,modelName:string){try{await invoke('library_save',{formula:{latex:value,title:'Распознавание · '+modelName,category:'',tags:''},history:true});revision+=1;}catch(e){notice='Результат получен, но история не сохранена: '+String(e);}}
  function openEntry(entry:Entry){if(active!==null||recognizing||pending||libraryBusy){notice='Заверши текущую операцию перед открытием формулы.';return;}if((latex.trim()&&latex!==entry.latex)||rawMode){if(!window.confirm('Заменить текущую формулу? Несохранённые изменения LaTeX будут потеряны.'))return;}latex=entry.latex;selectedId=entry.id;title=entry.title;category=entry.category;tags=entry.tags;rawMode=false;mode='keyboard';result=true;focus=false;notice='Формула открыта. Холст сохранён.';}
  async function saveFormula(asCopy=false){if(libraryBusy||!latex.trim()||!isTauri()||rawMode||pending)return;libraryBusy=true;try{const formula={latex,title,category,tags};if(selectedId!==null&&!asCopy){await invoke('library_update',{id:selectedId,formula});}else{selectedId=await invoke<number>('library_save',{formula,history:false});}revision+=1;notice='Формула сохранена в библиотеку.';}catch(e){notice='Ошибка сохранения: '+String(e);}finally{libraryBusy=false;}}
  async function backupLibrary(){if(!await flush())throw new Error('Не удалось записать черновик в SQLite. Повтори попытку.');const path=await invoke<string>('library_backup');notice='Резервная копия: '+path;}

  async function photoPng(url:string):Promise<Blob>{
    const img=new Image();img.src=url;await img.decode();
    if(!img.naturalWidth||!img.naturalHeight)throw new Error('Пустое изображение');
    if(cropEnabled&&(![cropLeft,cropTop,cropRight,cropBottom].every(v=>Number.isFinite(v)&&v>=0&&v<=100)||cropLeft>=cropRight||cropTop>=cropBottom))throw new Error("Некорректная область обрезки");
    const x=cropEnabled?Math.floor(img.naturalWidth*cropLeft/100):0,y=cropEnabled?Math.floor(img.naturalHeight*cropTop/100):0;
    const w=cropEnabled?Math.ceil(img.naturalWidth*cropRight/100)-x:img.naturalWidth,h=cropEnabled?Math.ceil(img.naturalHeight*cropBottom/100)-y:img.naturalHeight;
    if(w<=0||h<=0)throw new Error("Проверь границы обрезки");const scale=Math.min(1,3000/Math.max(w,h));
    const canvas=document.createElement('canvas');canvas.width=Math.max(1,Math.round(w*scale));canvas.height=Math.max(1,Math.round(h*scale));
    const ctx=canvas.getContext('2d');if(!ctx)throw new Error('Canvas недоступен');ctx.fillStyle='#ffffff';ctx.fillRect(0,0,canvas.width,canvas.height);ctx.drawImage(img,x,y,w,h,0,0,canvas.width,canvas.height);
    return pngBlob(canvas);
  }
  function pngBlob(canvas:HTMLCanvasElement):Promise<Blob>{return new Promise((resolve,reject)=>canvas.toBlob(b=>b?resolve(b):reject(new Error('PNG недоступен')),'image/png'));}
  async function inkPng(source:Stroke[]):Promise<Blob>{
    const bounds=inkBounds(source);if(!bounds)throw new Error('Холст пуст');
    const canvas=document.createElement('canvas');canvas.width=bounds.width*2;canvas.height=bounds.height*2;const ctx=canvas.getContext('2d');if(!ctx)throw new Error('Canvas недоступен');ctx.fillStyle='#ffffff';ctx.fillRect(0,0,canvas.width,canvas.height);ctx.scale(2,2);ctx.translate(-bounds.x,-bounds.y);ctx.strokeStyle='#000000';ctx.fillStyle='#000000';ctx.lineCap='round';ctx.lineJoin='round';
    for(const stroke of source){const [first,...rest]=stroke.points;ctx.lineWidth=stroke.width;ctx.beginPath();if(!rest.length){ctx.arc(first.x,first.y,stroke.width/2,0,2*Math.PI);ctx.fill();}else{ctx.moveTo(first.x,first.y);for(const p of rest)ctx.lineTo(p.x,p.y);ctx.stroke();}}
    return pngBlob(canvas);
  }
  let rawMode=false, rawLatex='', copyingMathML=false;
  function toggleRaw(){if(!rawMode)rawLatex=latex;rawMode=!rawMode;}
  function applyRaw(){if(!acceptsLatex(rawLatex)){notice='Выражение слишком длинное';return;}latex=rawLatex;rawMode=false;notice='Исходный LaTeX применён.';}
  function editFormula(){if(active!==null)return;changeMode('keyboard');focus=false;rawMode=false;}
  async function copyMathML(){if(!latex.trim()||copyingMathML)return;copyingMathML=true;try{const {convertLatexToMathMl}=await import('mathlive');const output=mathMLDocument(convertLatexToMathMl(latex));await navigator.clipboard.writeText(output);notice='MathML скопирован как текст.';}catch{notice='Не удалось преобразовать или скопировать MathML.';}finally{copyingMathML=false;}}
  let wordBusy=false, wordQueue:string[]=[];
  async function exportWord(batch=false){if(wordBusy||!isTauri()||pending||rawMode)return;wordBusy=true;try{
    const {convertLatexToMathMl}=await import('mathlive');
    const values=batch?wordQueue.slice():[latex];
    const formulas=values.map(value=>mathMLDocument(convertLatexToMathMl(value)));
    const path=await invoke<string>('export_word',{formulas});notice='Word: '+path;
  }catch(e){notice='Не удалось экспортировать Word: '+String(e);}finally{wordBusy=false;}}
  function addToWord(){if(latex.trim()&&wordQueue.length<100){wordQueue=[...wordQueue,latex];notice=`В очереди Word: ${wordQueue.length}`;}}
  async function releaseModel(){try{await invoke('release_model');recognitionMessage='Модель выгружена. Следующий запрос загрузит её.';}catch(e){notice=String(e);}}
  async function pasteImage(e:ClipboardEvent){if(!loaded||recognizing||active!==null||mode==='keyboard'||e.target instanceof HTMLInputElement||e.target instanceof HTMLTextAreaElement)return;const f=Array.from(e.clipboardData?.files||[]).find(f=>['image/png','image/jpeg','image/webp'].includes(f.type));if(!f)return;e.preventDefault();if(f.size>20*1024*1024){notice='Изображение превышает 20 МБ';return;}if(photo)URL.revokeObjectURL(photo);photo=URL.createObjectURL(f);photoName='Из буфера обмена';mode='photo';cropEnabled=false;notice='Изображение вставлено.';}
  let cropEnabled=false,cropLeft=0,cropTop=0,cropRight=100,cropBottom=100;
  let position='bottom', resultWidth=280, loaded=false, draftStatus='';
  let view=viewport(), work:HTMLElement, dragId:number|null=null, exporting=false;
  let pan:{x:number,y:number,scale:number,view:ReturnType<typeof viewport>}|null=null;
  let saveTimer:ReturnType<typeof setTimeout>|undefined;
  let pointCount=0;
  $: pointCount=strokes.reduce((n,s)=>n+s.points.length,0);
  $: if(loaded && active===null) queueSave({version:1,strokes,latex,theme,background,position,comfort,width,resultWidth});
  let latestWrite=0;
  const sendDraft=serialWriter(async ({raw,seq}:{raw:string,seq:number})=>{
    await invoke('draft_save',{data:raw});
    try{if(seq===latestWrite)localStorage.removeItem(PENDING_KEY);}catch{/* DB copy remains valid */}
  });
  function queueSave(data:object){clearTimeout(saveTimer);saveTimer=setTimeout(()=>{void writeDraft(data);},350);}
  async function writeDraft(data:object):Promise<boolean>{const raw=JSON.stringify(data),seq=++latestWrite;let localOK=false;
    try{localStorage.setItem(DRAFT_KEY,raw);localStorage.setItem(PENDING_KEY,'1');localOK=true;}catch{/* DB still attempted */}
    if(!isTauri()){draftStatus=localOK?'Черновик сохранён локально':'Не удалось сохранить черновик';return localOK;}
    try{await sendDraft({raw,seq});if(seq===latestWrite)draftStatus='Черновик в SQLite';return true;}catch{if(seq===latestWrite)draftStatus=localOK?'Черновик в аварийной копии':'Не удалось сохранить черновик';return false;}
  }
  async function flush(){clearTimeout(saveTimer);if(!loaded)return false;return writeDraft({version:1,strokes:active!==null&&!pan?before:strokes,latex,theme,background,position,comfort,width,resultWidth});}
  onMount(()=>{
    let alive=true;
    async function restore(){let raw:string|null=null, remote:string|null=null, dirty=false;
      try{const t=localStorage.getItem('mf-native-theme');if(t==='light'||t==='dark'||t==='system')theme=t;raw=localStorage.getItem(DRAFT_KEY);dirty=localStorage.getItem(PENDING_KEY)==='1';}catch{/* DB fallback */}
      if(isTauri())try{remote=await invoke<string|null>('draft_load');}catch(e){if(alive){draftStatus='SQLite недоступна';notice='Не удалось прочитать базу. Перезапусти приложение; данные не перезаписаны. '+String(e);}return;}
      if(!alive)return;
      const d=chooseDraft(raw,remote,dirty,decodeDraft);
      if(d){strokes=d.strokes;latex=d.latex;theme=d.theme as Theme;background=d.background;position=d.position;comfort=d.comfort;width=d.width;resultWidth=d.resultWidth;draftStatus='Черновик восстановлен';}
      else if(raw||remote)notice='Старый черновик не удалось восстановить.';
      loaded=true;
      if(isTauri())void invoke("library_auto_backup").catch(e=>{notice="Автоматическая копия не создана: "+String(e);});
    }
    void restore();window.addEventListener('pagehide',flush);void checkEngine();
    if(isTauri()) invoke<{version:string,engine:string}>('app_info').then(info=>runtime=`Rust IPC · ${info.version}`).catch(()=>runtime='Rust IPC: ошибка связи');
    else runtime='Предпросмотр в браузере';
    return ()=>{alive=false;void flush();window.removeEventListener('pagehide',flush);if(photo)URL.revokeObjectURL(photo);};
  });
  function setTheme(t:Theme){theme=t;}
  function rawPoint(e:PointerEvent|WheelEvent):Point|null {const matrix=svg?.getScreenCTM();if(!matrix)return null;const p=new DOMPoint(e.clientX,e.clientY).matrixTransform(matrix.inverse());return {x:p.x,y:p.y};}
  function point(e:PointerEvent):Point|null {const p=rawPoint(e);return p?bounded(p):null;}
  function begin(e:PointerEvent){if(active!==null||!(e.button===0||e.button===1))return;const raw=rawPoint(e);if(!raw)return;
    if(tool==='hand'||e.button===1){const matrix=svg.getScreenCTM();if(!matrix||!matrix.a)return;active=e.pointerId;before=strokes;pan={x:e.clientX,y:e.clientY,scale:matrix.a,view};svg.setPointerCapture(e.pointerId);e.preventDefault();return;}
    if(raw.x<0||raw.x>1200||raw.y<0||raw.y>760)return;
    if(tool==='pen'&&(pointCount>=MAX_POINTS||strokes.length>=5000)){notice='Холст заполнен. Экспортируй рисунок или очисти его.';return;}
    active=e.pointerId;before=strokes;svg.setPointerCapture(e.pointerId);if(tool==='pen')strokes=[...strokes,{points:[bounded(raw)],width}];else strokes=eraseAt(strokes,bounded(raw));}
  function move(e:PointerEvent){if(e.pointerId!==active)return;if(pan){view=viewport(pan.view.zoom,pan.view.x-(e.clientX-pan.x)/pan.scale,pan.view.y-(e.clientY-pan.y)/pan.scale);return;}
    const p=point(e);if(!p)return;if(tool==='eraser'){const next=eraseAt(strokes,p);if(next.length!==strokes.length)strokes=next;return;}const last=strokes.at(-1);if(!last||pointCount>=MAX_POINTS)return;
    const previous=last.points.at(-1)!;if(Math.hypot(p.x-previous.x,p.y-previous.y)<0.35)return;
    strokes=[...strokes.slice(0,-1),{...last,points:[...last.points,p]}];}
  function finish(e:PointerEvent){if(e.pointerId!==active)return;active=null;pan=null;if(strokes!==before){past=[...past.slice(-49),before];future=[];}if(svg.hasPointerCapture(e.pointerId))svg.releasePointerCapture(e.pointerId);}
  function zoomBy(factor:number){if(active===null)view=zoomAt(view,view.zoom*factor);}
  function wheel(e:WheelEvent){if(active!==null||!(e.ctrlKey||e.metaKey))return;e.preventDefault();const anchor=rawPoint(e);if(anchor)view=zoomAt(view,view.zoom*(e.deltaY<0?1.15:1/1.15),anchor);}
  function dockStart(e:PointerEvent){if(e.button!==0||active!==null)return;dragId=e.pointerId;(e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);}
  function dockEnd(e:PointerEvent){if(dragId!==e.pointerId)return;dragId=null;if(e.type==='pointerup')position=dockAt(e.clientX,e.clientY,work.getBoundingClientRect()) as string;}
  async function exportPng(){if(exporting||active!==null)return;const bounds=inkBounds(strokes);if(!bounds)return;exporting=true;
    try{const blob=await inkPng(strokes);
      if(isTauri()){const path=await invoke<string>('export_ink_png',{bytes:Array.from(new Uint8Array(await blob.arrayBuffer()))});notice=`PNG сохранён: ${path}`;}
      else{const url=URL.createObjectURL(blob);const link=document.createElement('a');link.href=url;link.download='formula.png';link.click();setTimeout(()=>URL.revokeObjectURL(url),1000);notice='PNG подготовлен для скачивания.';}
    }catch(e){notice=`Ошибка экспорта: ${String(e)}`;}finally{exporting=false;}}
  function undo(){if(active!==null||!past.length)return;future=[...future,strokes];strokes=past.at(-1)!;past=past.slice(0,-1);}
  function redo(){if(active!==null||!future.length)return;past=[...past,strokes];strokes=future.at(-1)!;future=future.slice(0,-1);}
  function clear(){if(active!==null||!strokes.length)return;past=[...past.slice(-49),strokes];strokes=[];future=[];}
  function key(e:KeyboardEvent){if(e.key==='Escape'){focus=false;menu=false;}if(mode!=='ink'||e.target instanceof HTMLInputElement||e.target instanceof HTMLTextAreaElement||!(e.ctrlKey||e.metaKey)||e.key.toLowerCase()!=='z')return;e.preventDefault();if(e.shiftKey)redo();else undo();}
  function changeMode(m:Mode){if(active===null){mode=m;notice='';rawMode=false;}}
  function pickPhoto(e:Event){const f=(e.currentTarget as HTMLInputElement).files?.[0];if(!f)return;if(!['image/png','image/jpeg','image/webp'].includes(f.type)||f.size>20*1024*1024){notice='Выбери PNG, JPEG или WebP до 20 МБ.';return;}if(photo)URL.revokeObjectURL(photo);photo=URL.createObjectURL(f);photoName=f.name;cropEnabled=false;notice='';}
  async function copy(){try{await navigator.clipboard.writeText(latex);notice='LaTeX скопирован.';}catch{notice='Не удалось скопировать. Выдели текст вручную.';}}
</script>
<svelte:window on:keydown={key} on:paste={pasteImage}/>
<div class:comfort class="app" data-theme={theme}>
  <header><div class="brand"><span class="mark">∑</span> MathFlow <small>Native</small></div><span class="header-center">Рабочая область</span><span class="version">1.0 Beta 1</span></header>
  {#if !loaded}<div class="storage-loading" role="status">{draftStatus==='SQLite недоступна'?'База недоступна. Перезапусти приложение.':'Восстановление черновика…'}</div>{/if}
  <main inert={!loaded}>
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
      <div class="right-actions"><button class="square" title="Результат" aria-label="Результат" aria-pressed={result&&!focus} on:click={()=>{result=!result;focus=false;}}><svg viewBox="0 0 24 24"><rect x="3" y="4" width="18" height="16" rx="2"/><path d="M15 4v16"/></svg></button><span class="status" class:configured><i></i> {recognizing?'Распознавание…':configured?'Движок подключён':'Движок не подключён'}</span><button class="square" aria-label="Режим концентрации" title="Режим концентрации" aria-pressed={focus} on:click={()=>{focus=!focus;menu=false;}}><svg viewBox="0 0 24 24"><path d="M9 3H3v6m12-6h6v6M3 15v6h6m12-6v6h-6"/></svg></button></div>
    </div>
    {#if menu}<section class="floating settings" aria-label="Настройки"><h2>Настройки</h2><label>Модель распознавания <select bind:value={model} disabled={recognizing}>{#each models as name}<option value={name}>{name}</option>{/each}</select></label><p class="engine-note">{recognitionMessage}</p><button disabled={!configured||recognizing} on:click={releaseModel}>Выгрузить модель из памяти</button><label>Тема <select value={theme} on:change={e=>setTheme(e.currentTarget.value as Theme)}><option value="system">Системная</option><option value="light">Светлая</option><option value="dark">Тёмная</option></select></label><label>Фон <select bind:value={background}><option value="dots">Точки</option><option value="grid">Клетка</option><option value="blank">Чистый лист</option></select></label><label>Положение инструментов <select bind:value={position}><option value="bottom">Снизу</option><option value="top">Сверху</option><option value="left">Слева</option><option value="right">Справа</option></select></label><label class="check"><input type="checkbox" bind:checked={comfort}/> Удобный режим</label><button on:click={()=>menu=false}>Закрыть</button></section>{/if}
    <div class="workspace">
      {#if library&&!focus}<Library {revision} onOpen={openEntry} onClose={()=>library=false} onBackup={backupLibrary}/>{/if}
      <section class="work" class:dock-left={mode==='ink'&&position==='left'} class:dock-right={mode==='ink'&&position==='right'} bind:this={work} aria-label="Рабочий холст">
        {#if mode==='ink'}
          <div class="board {background}">
            <svg class="drawing" role="img" aria-label="Холст рукописного ввода" class:hand={tool==='hand'} viewBox={`${view.x} ${view.y} ${view.width} ${view.height}`} bind:this={svg} on:wheel|nonpassive={wheel} on:pointerdown={begin} on:pointermove={move} on:pointerup={finish} on:pointercancel={finish} on:lostpointercapture={finish}>
              <rect x="0" y="0" width="1200" height="760" fill="none" stroke="var(--line)" stroke-width="1" vector-effect="non-scaling-stroke" pointer-events="none"/>
              {#each strokes as stroke}<path d={pathFor(stroke.points)} stroke-width={stroke.width} stroke="currentColor" fill="none" stroke-linecap="round" stroke-linejoin="round"/>{/each}
            </svg>
            {#if !strokes.length}<div class="hint">Напишите формулу<br/><small>Мышью, пальцем или пером</small></div>{/if}
          </div>
          <div class="tools-wrap" class:at-top={position==='top'}>
            <div class="floating tools" aria-label="Инструменты рисования">
              <button class="grip" title="Перетащи к краю холста или выбери сторону в настройках" aria-label="Переместить панель" on:pointerdown={dockStart} on:pointerup={dockEnd} on:pointercancel={dockEnd} on:lostpointercapture={dockEnd} on:click={e=>{if(e.detail===0&&active===null)position=({bottom:'left',left:'top',top:'right',right:'bottom'} as Record<string,string>)[position]||'bottom';}}><svg viewBox="0 0 24 24"><path d="M9 5h.1M15 5h.1M9 12h.1M15 12h.1M9 19h.1M15 19h.1" stroke-width="3"/></svg></button>
              <button class:active={tool==='pen'} aria-pressed={tool==='pen'} disabled={active!==null} title="Перо" aria-label="Перо" on:click={()=>tool='pen'}><svg viewBox="0 0 24 24"><path d="m4 16 12-12 4 4L8 20H4v-4m9-9 4 4"/></svg>{#if comfort}<span>Перо</span>{/if}</button>
              <button class:active={tool==='eraser'} aria-pressed={tool==='eraser'} disabled={active!==null} title="Ластик (целый штрих)" aria-label="Ластик" on:click={()=>tool='eraser'}><svg viewBox="0 0 24 24"><path d="m3 14 10-11 8 8-9 10H9zM7 10l10 10M12 21h9"/></svg>{#if comfort}<span>Ластик</span>{/if}</button>
              <button class:active={tool==='hand'} aria-pressed={tool==='hand'} disabled={active!==null} title="Переместить холст" aria-label="Переместить холст" on:click={()=>tool='hand'}><svg viewBox="0 0 24 24"><path d="M8 12V6a2 2 0 0 1 4 0v5-7a2 2 0 0 1 4 0v7-4a2 2 0 0 1 4 0v8a7 7 0 0 1-7 7h-1a7 7 0 0 1-6-4l-3-5a2 2 0 0 1 3-2l2 2"/></svg></button>
              <span class="separator"></span><button title="Отменить (Ctrl+Z)" aria-label="Отменить" disabled={!past.length} on:click={undo}><svg viewBox="0 0 24 24"><path d="m8 5-5 5 5 5m-5-5h10a7 7 0 0 1 7 7"/></svg></button>
              <button title="Повторить (Ctrl+Shift+Z)" aria-label="Повторить" disabled={!future.length} on:click={redo}><svg viewBox="0 0 24 24"><path d="m16 5 5 5-5 5m5-5H11a7 7 0 0 0-7 7"/></svg></button><span class="separator"></span>
              <label class="thickness" title="Толщина линии"><span>Толщина</span><input type="range" min="2" max="12" step="1" bind:value={width} aria-label="Толщина линии"/></label>
              <button title="Очистить" aria-label="Очистить" disabled={!strokes.length} on:click={clear}><svg viewBox="0 0 24 24"><path d="m6 6 12 12M18 6 6 18"/></svg></button>
            </div>
          </div>
          <div class="view-actions"><button title="Уменьшить" aria-label="Уменьшить" disabled={view.zoom<=1||active!==null} on:click={()=>zoomBy(1/1.25)}>−</button><button title="Сбросить масштаб" disabled={active!==null} on:click={()=>view=viewport()}>{Math.round(view.zoom*100)}%</button><button title="Увеличить" aria-label="Увеличить" disabled={view.zoom>=4||active!==null} on:click={()=>zoomBy(1.25)}>+</button><button disabled={!strokes.length||exporting||active!==null} on:click={exportPng}>{exporting?'Экспорт…':'PNG'}</button></div>
        {:else if mode==='photo'}
          <div class="photo-area"><input type="file" accept="image/png,image/jpeg,image/webp" bind:this={photoInput} on:change={pickPhoto} hidden/>{#if photo}<img src={photo} alt="Загруженная формула"/><p>{photoName}</p>{:else}<h2>Добавить фотографию</h2><p>PNG, JPEG или WebP до 20 МБ</p>{/if}<button on:click={()=>photoInput.click()}>Выбрать изображение</button><p class="engine-note">Win + Shift + S → выдели формулу → вернись сюда и нажми Ctrl + V</p>{#if photo}<label class="check"><input type="checkbox" bind:checked={cropEnabled} disabled={recognizing}/> Обрезать область</label>{#if cropEnabled}<div class="crop-controls"><label>Слева, % <input type="number" min="0" max="99" bind:value={cropLeft}/></label><label>Сверху, % <input type="number" min="0" max="99" bind:value={cropTop}/></label><label>Справа, % <input type="number" min="1" max="100" bind:value={cropRight}/></label><label>Снизу, % <input type="number" min="1" max="100" bind:value={cropBottom}/></label></div>{/if}{/if}</div>
        {:else}<div class="keyboard-area math-workspace"><div class="editor-heading"><h2>Математическая формула</h2><button on:click={toggleRaw}>{rawMode?'Визуальный ввод':'Исходный LaTeX'}</button></div>
          {#if rawMode}<label for="latex">Исходный LaTeX</label><textarea id="latex" maxlength="100000" bind:value={rawLatex} placeholder="Введите LaTeX…"></textarea><div class="editor-actions"><button class="primary" on:click={applyRaw}>Применить LaTeX</button><button on:click={()=>rawMode=false}>Отмена</button></div>
          {:else}<MathEditor value={latex} onValue={v=>latex=v}/>{/if}
          <div class="editor-actions"><button disabled={!latex.trim()} on:click={copy}>Копировать LaTeX</button><button disabled={!latex.trim()||copyingMathML} on:click={copyMathML}>Копировать MathML</button><button on:click={()=>{result=true;focus=false;}}>Показать результат / сохранить</button></div>
        </div>{/if}
        {#if mode!=='keyboard'||recognizing}<div class="recognition"><div class="recognition-actions">{#if recognizing}<button on:click={cancelRecognition} disabled={cancelRequested}>Отменить</button>{:else}<button class="primary" disabled={!configured||active!==null||(mode==='ink'&&!strokes.length)||(mode==='photo'&&!photo)||mode==='keyboard'} on:click={recognizeFormula}>Распознать формулу</button>{/if}</div><small role="status">{recognitionMessage}</small></div>{/if}
      </section>
      {#if result&&!focus}<aside class="floating side result" style:--result-width={`${resultWidth}px`}><div class="panel-head"><h2>Результат</h2><button aria-label="Закрыть результат" on:click={()=>result=false}>×</button></div><label class="panel-size">Ширина панели <input type="range" min="200" max="500" step="10" bind:value={resultWidth}/></label>{#if pending}<p class="engine-note">Новый результат · {pending.model}</p><MathEditor value={pending.latex} readonly={true}/><details><summary>Распознанный LaTeX</summary><pre>{pending.latex}</pre></details><button class="primary" disabled={libraryBusy} on:click={acceptRecognition}>Принять результат</button><button on:click={()=>{pending=null;notice='Новый результат отклонён.';}}>Отклонить</button><p class="engine-note">Проверь символы и структуру. Нейросеть может ошибаться.</p>{:else}{#if latex.trim()}<MathEditor value={latex} readonly={true}/>{:else}<p>Нет выражения</p>{/if}<details><summary>Исходный LaTeX</summary><pre>{latex||'Нет выражения'}</pre></details><button on:click={editFormula}>Редактировать формулу</button><button disabled={!latex.trim()} on:click={copy}>Копировать LaTeX</button><button disabled={!latex.trim()||copyingMathML} on:click={copyMathML}>Копировать MathML</button><div class="library-save"><h3>{selectedId===null?'Сохранить формулу':'Изменить сохранённую формулу'}</h3><label>Название<input maxlength="160" bind:value={title}/></label><label>Категория<input maxlength="80" bind:value={category} placeholder="Например, алгебра"/></label><label>Теги<input maxlength="300" bind:value={tags} placeholder="Через запятую"/></label><button class="primary" disabled={libraryBusy||!latex.trim()||!isTauri()||rawMode} on:click={()=>saveFormula()}>{selectedId===null?'В библиотеку':'Сохранить изменения'}</button>{#if selectedId!==null}<button disabled={libraryBusy||!latex.trim()||rawMode} on:click={()=>saveFormula(true)}>Сохранить как новую</button><button disabled={libraryBusy} on:click={()=>{selectedId=null;title='';category='';tags='';}}>Отвязать от записи</button>{/if}</div><button class="primary" disabled={!latex.trim()||wordBusy||rawMode||!isTauri()} on:click={()=>exportWord()}>{wordBusy?'Экспорт…':'Экспорт в Word'}</button><button disabled={!latex.trim()||wordBusy||rawMode||wordQueue.length>=100} on:click={addToWord}>Добавить в очередь Word ({wordQueue.length})</button>{#if wordQueue.length}<button disabled={wordBusy||!isTauri()} on:click={()=>exportWord(true)}>Экспорт очереди ({wordQueue.length})</button><button disabled={wordBusy} on:click={()=>wordQueue=[]}>Очистить очередь</button>{/if}{/if}</aside>{/if}
    </div>
  </main>
  <footer><span>{runtime}</span><span role="status">{notice||'Локальный режим · Без регистрации'}</span><span>{draftStatus||'Library'}</span></footer>
</div>
