(() => {
 const profile=new Uint8Array(256*4),running=new WeakMap();
 for(let i=0;i<256;i++){
  const z=i*.5-86,w=z<0?23:10,g=Math.exp(-.5*z*z/(w*w)),k=2*Math.PI/28;
  const slope=-3.7*g*(k*Math.sin(k*z)+z*Math.cos(k*z)/(w*w));
  profile.set([128+Math.round(124*slope),Math.round(255*g),0,255],4*i);
 }
 function smooth(t){t=Math.max(0,Math.min(1,t));return t*t*(3-2*t)}
 function press(el,x=el.clientWidth/2,y=el.clientHeight/2,strength=1){
  running.get(el)?.();const w=el.clientWidth,h=el.clientHeight;
  const quiet=()=>matchMedia('(prefers-reduced-motion:reduce)').matches||document.documentElement.matches('.no-motion,.reduce-motion');
  if(!w||!h||quiet()||strength<=0)return;
  const canvas=document.createElement('canvas');canvas.className='apt-optics';canvas.setAttribute('aria-hidden','true');canvas.width=w;canvas.height=h;
  const ctx=canvas.getContext('2d');if(!ctx)return;el.prepend(canvas);
  const out=ctx.createImageData(w,h),reach=Math.hypot(Math.max(x,w-x),Math.max(y,h-y)/.62)+18,start=performance.now(),ms=parseFloat(getComputedStyle(el).getPropertyValue('--apt-settle'))||320;
  let frame;function stop(){cancelAnimationFrame(frame);canvas.remove();running.delete(el)}running.set(el,stop);
  function draw(now){const t=Math.max(0,(now-start)/ms);if(t>=1||quiet()||document.hidden||!el.isConnected){stop();return}
   const front=reach*t*(1.22-.22*t),gain=strength*smooth(t/.065)*(1-smooth((t-.45)/.55));
   for(let j=0;j<h;j++)for(let i=0;i<w;i++){
    const dy=(j+.5-y)/.62,dx=i+.5-x+.085*dy,r=Math.sqrt(dx*dx+dy*dy),k=4*Math.round(Math.max(0,Math.min(255,2*(r-front+86))));
    const e=gain/(1+.005*r),wet=profile[k+1]/255*e,n=(profile[k]-128)/124*e/Math.max(1,r),nx=dx*n,ny=dy*n;
    const light=(-.48*nx-.88*ny)*.48+Math.pow(Math.max(0,(.82-.31*nx-.48*ny)/Math.sqrt(1+nx*nx+ny*ny)),48)*wet*.62-.13*wet;
    const o=(j*w+i)*4;out.data[o]=light>0?229:17;out.data[o+1]=light>0?248:48;out.data[o+2]=light>0?242:43;out.data[o+3]=Math.min(.8,Math.abs(light))*255;
   }ctx.putImageData(out,0,0);frame=requestAnimationFrame(draw);
  }frame=requestAnimationFrame(draw);
 }
 window.AptosWater=Object.freeze({profile,press});
})();
