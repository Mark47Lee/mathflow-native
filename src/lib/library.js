export const PENDING_KEY='mf-native-draft-pending-v1';
// Prefer an unsynchronized journal, otherwise the valid database snapshot.
export function chooseDraft(local,remote,pending,decode){
  const l=decode(local),r=decode(remote);
  return pending&&l?l:r||l;
}
export function pageOf(rows){return {entries:rows.slice(0,50),more:rows.length>50};}
// Serialize writes; a failure does not poison later operations.
export function serialWriter(write){let tail=Promise.resolve();return value=>{const next=tail.catch(()=>{}).then(()=>write(value));tail=next;return next;};}
