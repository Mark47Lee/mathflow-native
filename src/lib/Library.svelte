<script lang="ts">
 import { invoke, isTauri } from '@tauri-apps/api/core';
 import MathEditor from './MathEditor.svelte';
 import { pageOf } from './library.js';
 type Entry={id:number,latex:string,title:string,category:string,tags:string,source:string,saved:boolean,favorite:boolean,deleted:boolean,created:number,updated:number};
 export let revision=0;
 export let onOpen:(e:Entry)=>void=()=>{};
 export let onClose:()=>void=()=>{};
 export let onBackup:()=>Promise<void>=async()=>{};
 let previewId:number|null=null;
 let backupNames:string[]=[],chosenBackup='',backupNote='';
 async function listBackups(){try{backupNames=await invoke<string[]>('library_backups');chosenBackup=backupNames[0]||'';backupNote=backupNames.length?'':'Копий пока нет';}catch(e){error=String(e);}}
 async function importBackup(){if(busy||!chosenBackup||!window.confirm('Добавить формулы из копии? Текущие данные и черновик сохранятся.'))return;busy=true;try{const n=await invoke<number>('library_import_backup',{name:chosenBackup});backupNote=`Импортировано: ${n}`;await load(filter,query,offset,revision);}catch(e){error=String(e);}finally{busy=false;}}
 let filter='all',query='',offset=0,rows:Entry[]=[],more=false,loading=false,busy=false,error='',serial=0;
 const filters=[['all','Все'],['saved','Сохранённые'],['history','История'],['favorite','Избранное'],['trash','Корзина']];
 $: void load(filter,query,offset,revision);
 async function load(f:string,q:string,o:number,_rev:number){const ticket=++serial;if(!isTauri()){error='Библиотека доступна в настольном приложении.';return;}loading=true;error='';try{const result=await invoke<Entry[]>('library_list',{filter:f,query:q,offset:o});if(ticket!==serial)return;const page=pageOf(result);rows=page.entries;more=page.more;if(!rows.length&&o>0){offset=Math.max(0,o-50);}}catch(e){if(ticket===serial){error=String(e);rows=[];more=false;}}finally{if(ticket===serial)loading=false;}}
 async function change(id:number,action:string){if(busy)return;busy=true;try{await invoke('library_change',{id,action});await load(filter,query,offset,revision);}catch(e){error=String(e);}finally{busy=false;}}
 async function backup(){if(busy)return;busy=true;try{await onBackup();}catch(e){error=String(e);}finally{busy=false;}}
 function date(n:number){return new Date(n).toLocaleDateString('ru-RU');}
</script>
<aside class="floating side library library-panel" aria-label="Библиотека формул">
 <div class="panel-head"><h2>Мои формулы</h2><button aria-label="Закрыть библиотеку" on:click={onClose}>×</button></div>
 <input class="library-search" aria-label="Поиск формул" placeholder="Название, тег или LaTeX" maxlength="300" bind:value={query} on:input={()=>offset=0}/>
 <div class="library-filters" aria-label="Фильтр библиотеки">{#each filters as f}<button class:active={filter===f[0]} aria-pressed={filter===f[0]} on:click={()=>{filter=f[0];offset=0;}}>{f[1]}</button>{/each}</div>
 {#if error}<p role="alert" class="engine-note">{error}</p>{/if}
 {#if loading}<p role="status">Загрузка…</p>{:else if !rows.length}<p>Формул пока нет.</p>{/if}
 <div class="library-items" aria-busy={loading}>{#each rows as entry (entry.id)}
   <article class="library-entry"><div class="library-entry-title">{entry.title||'Без названия'}</div><div class="library-latex" title={entry.latex}>{entry.latex}</div>{#if previewId===entry.id}<MathEditor value={entry.latex} readonly={true}/>{/if}<button on:click={()=>previewId=previewId===entry.id?null:entry.id}>{previewId===entry.id?'Скрыть формулу':'Предпросмотр'}</button>
   <small>{entry.category||'Без категории'} · {date(entry.created)}{#if entry.source==='recognition'} · ИИ (проверь){/if}</small>{#if entry.tags}<small>{entry.tags}</small>{/if}
   <div class="library-actions">{#if entry.deleted}<button disabled={busy||loading} on:click={()=>change(entry.id,'restore')}>Восстановить</button>{:else}<button disabled={busy||loading} on:click={()=>onOpen(entry)}>Открыть</button><button disabled={busy||loading} aria-label={entry.favorite?'Убрать из избранного':'В избранное'} title={entry.favorite?'Убрать из избранного':'В избранное'} on:click={()=>change(entry.id,'favorite')}>{entry.favorite?'★':'☆'}</button>{#if !entry.saved}<button disabled={busy||loading} on:click={()=>change(entry.id,'save')}>В библиотеку</button>{/if}<button disabled={busy||loading} on:click={()=>change(entry.id,'trash')}>В корзину</button>{/if}</div></article>
 {/each}</div>
 <div class="library-actions"><button disabled={offset===0||loading||busy} on:click={()=>offset=Math.max(0,offset-50)}>Назад</button><button disabled={!more||loading||busy} on:click={()=>offset+=50}>Далее</button></div>
 <button disabled={busy||!isTauri()} on:click={backup}>Резервная копия SQLite</button><button disabled={busy||!isTauri()} on:click={listBackups}>Показать копии</button>{#if backupNames.length}<label>Копия<select bind:value={chosenBackup}>{#each backupNames as name}<option value={name}>{name}</option>{/each}</select></label><button disabled={busy||!chosenBackup} on:click={importBackup}>Импорт формул из копии</button>{/if}{#if backupNote}<p role="status">{backupNote}</p>{/if}
</aside>
