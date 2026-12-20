fn survey(p: vec2<f32>, size: vec2<f32>) -> vec2<f32> {
    let data = sample_content(clamp(p * 0.05 + 0.5, vec2<f32>(0.002), vec2<f32>(0.998)) * size);
    let altitude = dot(data.rg, vec2<f32>(4.08, 0.0159375));
    return vec2<f32>(altitude, data.b);
}

fn mountain(p: vec2<f32>, size: vec2<f32>) -> f32 {
    let edge = max(abs(p.x),abs(p.y));
    return survey(p,size).x * (1.0 - smoothstep(8.7,10.0,edge));
}

fn contour(h: f32, period: f32, dx: f32) -> f32 {
    let d = abs(fract(h/period+0.5)-0.5) * period;
    return 1.0 - smoothstep(0.0, dx, d);
}

fn grit(p: vec2<f32>) -> f32 {
    let q = fract(vec3<f32>(p.xyx)*vec3<f32>(0.1031,0.103,0.0973));
    let v = q + dot(q,q.yzx + 33.33);
    return fract((v.x+v.y)*v.z);
}

fn rock(p: vec2<f32>) -> f32 {
    let i=floor(p);
    let a=fract(p);
    let b=a*a*(3.0-2.0*a);
    return mix(mix(grit(i),grit(i+vec2<f32>(1.0,0.0)),b.x),
               mix(grit(i+vec2<f32>(0.0,1.0)),grit(i+1.0),b.x),b.y)-0.5;
}

fn effect(in: EffectInput) -> vec4<f32> {
    let control = param(0);
    let time = control.x;
    let turn = control.y;
    let tilt = control.z;
    let angle = tilt*1.355;
    let size = in.size;
    let across = vec2<f32>(cos(turn),sin(turn));
    let ahead = vec2<f32>(-across.y,across.x);
    let field = mix(13.5,10.0,tilt) + 3.75*smoothstep(0.15,1.05,turn);
    let crop = param(1);
    let uv = crop.xy + in.uv * crop.zw;
    let xy = (uv - vec2<f32>(0.5,0.46)) * size / max(size.x,0.74*size.y) * field;
    let foot = across*xy.x + ahead * xy.y / cos(angle);
    let ray = ahead * tan(angle) * 1.13;
    let base = 2.90 + 2.33*smoothstep(0.15,1.05,turn);
    var level = 3.79;
    var near = level;
    for(var i=0;i<160;i++) {
        let ground = mountain(foot + ray*(level-base),size);
        let gap = level - ground;
        if (gap <= 0.0) {break;}
        near=level;
        level -= max(0.004,gap/(1.00 + 3.15*length(ray)));
    }
    for(var j=0;j<5;j++) {
        let mid=0.5*(level+near);
        if (mid > mountain(foot + ray*(mid-base),size)) {near=mid;} else {level=mid;}
    }
    let p = foot + ray*(level-base);
    let detail = survey(p,size).y;
    let eps = 0.016;
    let dx = vec2<f32>(eps,0.0);
    let dy = dx.yx;
    let slope = vec2<f32>(mountain(p+dx,size)-mountain(p-dx,size),mountain(p+dy,size)-mountain(p-dy,size))/(2.0*eps);
    let fault = vec2<f32>(p.x*0.8 + 0.45*p.y + 0.35*level, p.y - p.x*0.54 + level*0.53);
    let strata = rock(fault*vec2<f32>(6.5,21.0))+0.55*rock(fault*vec2<f32>(13.0,37.0));
    let grain = 0.47*rock(fault*58.0)+0.34*rock(fault*124.0)+0.19*rock(fault*230.0);
    let ridges = rock(fault*vec2<f32>(85.0,19.0)+grain*0.36);
    let normal = normalize(vec3<f32>(-slope + vec2<f32>(grain,ridges)*0.48,1.0));
    let azimuth = 0.39-1.21*time;
    let east = vec2<f32>(cos(azimuth),sin(azimuth));
    let elevation = -0.13+0.86*time;
    let sun = vec3<f32>(east*cos(elevation),sin(elevation));
    var shadow = 1.0;
    var r = 0.028;
    for(var k=0;k<53;k++) {
        let obstruction = (mountain(p+east*r,size)-level-0.006)/r;
        shadow=min(shadow,smoothstep(-0.019,0.019,tan(elevation)-obstruction));
        r=r*1.116+0.013;
    }
    let day = smoothstep(-0.035,0.39,elevation);
    let dawn = smoothstep(-0.105,0.045,elevation);
    let gold = smoothstep(0.0,0.24,elevation);
    let light = shadow*smoothstep(-0.038,0.028,elevation)*pow(max(0.0,dot(normal,sun)),0.62);
    let fill = 0.5+0.5*dot(normal,normalize(vec3<f32>(-0.9,-0.48,0.31)));
    let powder = normal.z+0.18*grain+0.11*ridges-0.11*strata+0.16*(detail-0.5)-0.07*normal.x;
    let snow = smoothstep(1.22,2.51,level+0.19*strata) * smoothstep(0.45,0.71,powder);
    let stone = vec3<f32>(0.265,0.23,0.221)*(0.82+0.24*strata+0.2*grain);
    let ice = mix(stone,vec3<f32>(0.96,0.985,1.0),snow);
    let sky = mix(vec3<f32>(0.135,0.209,0.38),vec3<f32>(0.53,0.69,0.86),day);
    let beam = mix(vec3<f32>(1.7,0.56,0.29),vec3<f32>(1.04,0.918,0.75),gold);
    let ambient = sky * (0.24+0.60*normal.z) * (0.35+0.75*detail)*(0.68+0.53*fill);
    let bounce = vec3<f32>(0.109,0.046,0.057)*dawn*(1.0-day)*snow*normal.z;
    let radiance = ice*(ambient+0.019)+bounce+beam*light*(0.20+0.84*ice)*(0.97+0.19*grain);
    let bright = max(radiance-0.65,vec3<f32>(0.0));
    let albedo = min(radiance,vec3<f32>(0.65)) + 0.37*bright/(0.29+bright) + vec3<f32>(0.008,0.012,0.036);
    let distance = smoothstep(-1.9,10.1,-dot(p,ahead));
    let air = vec2<f32>((xy.x+turn*6.5)*0.42+time*0.53, xy.y*3.94);
    let cirrus = rock(air)+0.49*rock(air*2.7)+0.26*rock(air*5.8)+0.15*rock(air*11.6)+0.08*rock(air*24.3);
    let eastward = smoothstep(-6.3,5.4,xy.x+turn*4.7);
    let warmth = (0.32+0.68*eastward)*(1.0-day);
    let horizon = mix(vec3<f32>(0.92,0.385,0.36),vec3<f32>(1.11,0.74,0.54),dawn);
    let mist = mix(horizon,vec3<f32>(1.0,0.9,0.77),day);
    let zenith = mix(vec3<f32>(0.074,0.092,0.235),vec3<f32>(0.225,0.485,0.718),day);
    let scatter = smoothstep(1.45,4.55,-xy.y+0.42*cirrus+0.2*day);
    let cloud = smoothstep(0.0,0.74,cirrus)*scatter;
    let haze = mix(mist,zenith,scatter)+cloud*mix(vec3<f32>(0.45,0.184,0.149),vec3<f32>(0.38),day)+cirrus*0.038;
    let low = (1.0-smoothstep(0.55,2.34,level+0.118*strata))*smoothstep(-3.0,6.0,-dot(p,ahead));
    let fog = mix(vec3<f32>(0.315,0.378,0.613),mist,0.21+0.44*warmth);
    let ranges = mix(albedo,fog,min(0.84,0.64*distance+0.27*low));
    let world = mix(ranges,haze,1.0-smoothstep(0.02,0.44,level));
    let paper = vec3<f32>(0.053,0.079,0.114) * (normal.z+detail*0.74);
    let pen = vec3<f32>(1.0,0.78,0.46);
    let width = clamp(0.85*fwidth(level),0.0025,0.024);
    let lines = 0.57*contour(level,0.064,width) + 0.52*contour(level,0.32,width*1.7);
    let chart = mix(paper,pen,lines) * (1.0-0.64*distance);
    let rise = smoothstep(0.5,0.94,tilt+0.085*(level-2.14));
    return vec4<f32>(mix(chart,world,rise),1.0);
}
