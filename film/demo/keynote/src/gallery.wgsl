fn effect(in: EffectInput) -> vec4<f32> {
    let ctl=param(0);
    let p=in.uv*vec2<f32>(1920.0,1080.0);
    let t=ctl.x;
    let base=sample_content(in.uv*in.size);
    if t<3.0 {
        let x=clamp(p.x,0.0,1920.0);
        let along=min(x,ctl.y);
        let dy=p.y-(650.0-0.155*along-63.0*sin(along*0.004));
        let r=198.0+52.0*sin(along*0.004+1.2)+9.0*sin(0.033*along);
        let d=length(vec2<f32>(max(x-ctl.y,0.0),dy));
        let amount=max(smoothstep(1.92,2.78,t),1.0-smoothstep(r-12.0,r+12.0,d));
        return vec4<f32>(mix(base.rgb*vec3<f32>(0.19,0.25,0.42),base.rgb,amount),1.0);
    }
    if t<9.0 {return base;}
    let u=t-9.0;
    let offset=p-ctl.yz;
    let v=offset-vec2<f32>(clamp(offset.x,-ctl.w,ctl.w),0.0);
    let n=v/max(0.001,length(v));
    let dist=174.0-length(v);
    let shadow=1.0-0.37*(1.0-smoothstep(150.0,243.0,length(v-vec2<f32>(-3.0,24.0))));
    if dist < -1.0 {return vec4<f32>(base.rgb*shadow,1.0);}
    let rim=1.0-smoothstep(0.0,56.0,dist);
    let pos=(p-n*(139.0*rim*rim+26.0*rim)-offset*0.044)*in.size/vec2<f32>(1920.0,1080.0);
    var soft=vec3<f32>(0.0);
    for(var i=0;i<12;i++) {
       let theta=f32(i)*2.4;
       let at=pos+vec2<f32>(cos(theta),sin(theta))*sqrt(f32(i))*in.size.x/1024.0;
       soft+=sample_content(at).rgb;
    }
    let f=sin(2.1*u+offset.x*0.005);
    let tint=mix(vec3<f32>(0.35,0.48,0.67),vec3<f32>(0.99,0.92,1.0),0.46-offset.y*0.0027);
    let spec=pow(abs(dot(n,normalize(vec2<f32>(f*0.8-0.48,-0.86)))),10.0);
    let glint=exp(-abs(offset.x-495.0*f)*0.016);
    var glass=soft/12.0*(0.52+0.25*rim)+tint*(0.16+0.04*rim);
    glass+=(0.23+0.52*spec+0.48*glint)*exp(-max(dist,0.0)*0.39)+(0.23*spec+0.12*glint)*rim;
    return vec4<f32>(mix(base.rgb*shadow,glass,smoothstep(-0.85,0.85,dist)),1.0);
}
