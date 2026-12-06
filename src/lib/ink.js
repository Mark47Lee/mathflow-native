/** @typedef {{x:number,y:number}} Point */
/** @typedef {{points:Point[],width:number}} Stroke */
/** @param {Point[]} points */
export function pathFor(points) {
  if (!points.length) return '';
  const [p,...rest] = points;
  return `M ${p.x} ${p.y} ` + (rest.length ? rest.map(q=>`L ${q.x} ${q.y}`).join(' ') : `L ${p.x+0.01} ${p.y}`);
}
/** @param {Point} p @param {Point} a @param {Point} b */
export function distance(p,a,b) {
  const dx=b.x-a.x,dy=b.y-a.y, len=dx*dx+dy*dy;
  const t=len ? Math.max(0,Math.min(1,((p.x-a.x)*dx+(p.y-a.y)*dy)/len)) : 0;
  return Math.hypot(p.x-a.x-t*dx,p.y-a.y-t*dy);
}
/** @param {Stroke[]} strokes @param {Point} p @param {number} [radius] */
export function eraseAt(strokes,p,radius=12) {
  return strokes.filter(s=>!s.points.some((a,i)=>distance(p,a,s.points[Math.min(i+1,s.points.length-1)])<=radius+s.width/2));
}
/** @param {Point} p */
export function bounded(p) {return {x:Math.max(0,Math.min(1200,p.x)),y:Math.max(0,Math.min(760,p.y))};}
