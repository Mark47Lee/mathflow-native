<script lang="ts">
  import { onMount } from 'svelte';
  import type { MathfieldElement } from 'mathlive';
  import { groups, acceptsLatex } from './math-editor.js';
  export let value = '';
  export let readonly = false;
  export let onValue: (value:string)=>void = ()=>{};
  let host: HTMLDivElement;
  let field: MathfieldElement|undefined;
  let lastValue = '';
  let status = 'Загрузка математического редактора…';
  let category = 0;
  let disposed = false;
  function sync(f:MathfieldElement,v:string){
    if(v===lastValue)return;
    if(!acceptsLatex(v)){status='Выражение слишком длинное';return;}
    try{f.setValue(v,{silenceNotifications:true});lastValue=v;status='';}catch{status='Не удалось отобразить LaTeX. Исходный текст сохранён.';}
  }
  $: if(field)sync(field,value);
  function update(){if(!field||readonly)return;const next=field.value;
    if(!acceptsLatex(next)){field.setValue(lastValue,{silenceNotifications:true});status='Достигнут предел длины формулы';return;}
    lastValue=next;status='';onValue(next);
  }
  function insert(latex:string){if(!field||readonly)return;try{field.focus();field.insert(latex,{format:'latex',selectionMode:'placeholder'});update();}catch{status='Не удалось вставить символ';}}
  onMount(()=>{
    async function start(){try{
      const {MathfieldElement}=await import('mathlive');
      await import('mathlive/fonts.css');
      if(disposed)return;
      MathfieldElement.computeEngine=null;
      MathfieldElement.soundsDirectory=null;
      MathfieldElement.keypressVibration=false;
      const f=new MathfieldElement();
      f.readOnly=readonly;f.mathVirtualKeyboardPolicy='manual';
      f.setAttribute('aria-label',readonly?'Предпросмотр формулы':'Визуальный редактор формулы');
      host.appendChild(f);f.menuItems=[];
      lastValue='';field=f;status='';sync(f,value);
      f.addEventListener('input',update);
    }catch(e){status='MathLive не загрузился. Можно использовать исходный LaTeX.';console.error(e);}}
    void start();
    return ()=>{disposed=true;field?.removeEventListener('input',update);field?.remove();field=undefined;};
  });
</script>
<div class="math-editor" class:preview={readonly}>
  <div class="math-host" bind:this={host}></div>
  {#if status}<p class="editor-status" role="status">{status}</p>{/if}
  {#if !readonly&&field}
    <div class="math-categories" aria-label="Категории математической клавиатуры">
      {#each groups as group,i}<button class:active={category===i} aria-pressed={category===i} on:click={()=>category=i}>{group.name}</button>{/each}
    </div>
    <div class="math-keys" aria-label="Математическая клавиатура">
      {#each groups[category].keys as k}<button title={k.name} aria-label={k.name} on:mousedown|preventDefault={()=>{}} on:click={()=>insert(k.latex)}>{k.label}</button>{/each}
    </div>
    <p class="editor-help">Вводи с клавиатуры или выбирай шаблоны. Tab — следующий заполнитель.</p>
  {/if}
</div>
