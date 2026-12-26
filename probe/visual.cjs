const {expect}=require('@playwright/test');
// Compare the same highlighted line across a chapter change and reload.
// Use this machine's own rasterization as the reference, allowing small shifts.
async function comparePassage(page,before,after){
 const result=await page.evaluate(async images=>{
  const lines=await Promise.all(images.map(async encoded=>{
   const bytes=Uint8Array.from(atob(encoded),c=>c.charCodeAt(0));
   const image=await createImageBitmap(new Blob([bytes],{type:'image/png'}));
   const canvas=document.createElement('canvas');
   canvas.width=image.width;
   canvas.height=image.height;
   const ctx=canvas.getContext('2d');
   ctx.drawImage(image,0,0);
   image.close();
   return ctx.getImageData(0,0,canvas.width,canvas.height);
  }));
  const [a,b]=lines;
  const yellow=line=>{
   let count=0;
   for(let i=0;i<line.data.length;i+=4){
    const [r,g,blue]=line.data.subarray(i,i+3);
    if(r>190&&g>165&&g-blue>22)count++;
   }
   return count/(line.width*line.height);
  };
  let best=1;
  for(let dy=-2;dy<=2;dy++)for(let dx=-2;dx<=2;dx++){
   let changed=0,total=0;
   for(let y=2;y<Math.min(a.height,b.height)-2;y++){
    for(let x=2;x<Math.min(a.width,b.width)-2;x++){
     const i=(y*a.width+x)*4,j=((y+dy)*b.width+x+dx)*4;
     if(Math.abs(a.data[i+1]-b.data[j+1])>48)changed++;
     total++;
    }
   }
   if(total)best=Math.min(best,changed/total);
  }
  return {widthDelta:Math.abs(a.width-b.width),heightDelta:Math.abs(a.height-b.height),
   yellow:lines.map(yellow),changed:best};
 },[before,after].map(buffer=>buffer.toString('base64')));
 console.log('Passage visual comparison',result);
 expect(result.widthDelta).toBeLessThanOrEqual(2);
 expect(result.heightDelta).toBeLessThanOrEqual(2);
 expect(Math.min(...result.yellow)).toBeGreaterThan(0.3);
 expect(result.changed).toBeLessThan(0.1);
}
module.exports={comparePassage};
