// Pure shared timeline for DUI and Police NUI. Seven variable characters; fixed hyphen.
const DFPSequence={
 indices:[0,1,3,4,5,6,7],
 duration(d){return Math.max(3500,Math.min(70000,Number(d.duration)||14000));},
 frame(d,t){
  const duration=this.duration(d),elapsed=Math.max(0,Number(t)||0),interval=duration/7;
  const count=Math.min(7,Math.floor(elapsed/interval+1e-8));
  const chars=['·','·','-','·','·','·','·','·'];
  for(let i=0;i<count;i++)chars[this.indices[i]]=d.plate[this.indices[i]];
  return {chars,count,active:count<7?this.indices[count]:-1,done:count===7,interval};
 }
};
