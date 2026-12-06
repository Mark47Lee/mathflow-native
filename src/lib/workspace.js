export const WORLD = Object.freeze({width:1200,height:760});
export const DRAFT_KEY = 'mf-native-draft-v1';
export const MAX_POINTS = 100000;
export function viewport(zoom=1,x=0,y=0){
  const z=Math.max(1,Math.min(4,Number.isFinite(zoom)?zoom:1));
  const width=WORLD.width/z,height=WORLD.height/z;
  return {zoom:z,x:Math.max(0,Math.min(WORLD.width-width,Number.isFinite(x)?x:0)),y:Math.max(0,Math.min(WORLD.height-height,Number.isFinite(y)?y:0)),width,height};
}
export function zoomAt(view,zoom,anchor={x:view.x+view.width/2,y:view.y+view.height/2}){
  const next=viewport(zoom);
  return viewport(next.zoom,anchor.x-(anchor.x-view.x)*next.width/view.width,anchor.y-(anchor.y-view.y)*next.height/view.height);
}
export function dockAt(x,y,rect){
  const distances=[['top',Math.abs(y-rect.top)],['bottom',Math.abs(y-rect.bottom)],['left',Math.abs(x-rect.left)],['right',Math.abs(x-rect.right)]];
  return distances.sort((a,b)=>a[1]-b[1])[0][0];
}
export function inkBounds(strokes,padding=24){
  if(!strokes.length)return null;
  let left=Infinity,top=Infinity,right=-Infinity,bottom=-Infinity;
  for(const s of strokes)for(const p of s.points){const r=s.width/2;left=Math.min(left,p.x-r);top=Math.min(top,p.y-r);right=Math.max(right,p.x+r);bottom=Math.max(bottom,p.y+r);}
  if(!Number.isFinite(left))return null;
  return {x:Math.floor(left-padding),y:Math.floor(top-padding),width:Math.ceil(right+padding)-Math.floor(left-padding),height:Math.ceil(bottom+padding)-Math.floor(top-padding)};
}
export function decodeDraft(raw){
  try{
    if(typeof raw!=='string'||raw.length>6000000)return null;
    const d=JSON.parse(raw);if(d?.version!==1||!Array.isArray(d.strokes)||d.strokes.length>5000||typeof d.latex!=='string'||d.latex.length>100000)return null;
    let total=0;
    for(const s of d.strokes){if(!s||!Number.isFinite(s.width)||s.width<2||s.width>12||!Array.isArray(s.points)||!s.points.length)return null;total+=s.points.length;if(total>MAX_POINTS)return null;for(const p of s.points){if(!p||!Number.isFinite(p.x)||!Number.isFinite(p.y)||p.x<0||p.x>1200||p.y<0||p.y>760)return null;}}
    return {strokes:d.strokes,latex:d.latex,theme:['system','light','dark'].includes(d.theme)?d.theme:'system',background:['dots','grid','blank'].includes(d.background)?d.background:'dots',position:['top','bottom','left','right'].includes(d.position)?d.position:'bottom',comfort:d.comfort===true,width:Number.isFinite(d.width)&&d.width>=2&&d.width<=12?d.width:4,resultWidth:Number.isFinite(d.resultWidth)?Math.max(200,Math.min(500,d.resultWidth)):280};
  }catch{return null;}
}
