(() => {
'use strict';
const $ = (s, r = document) => r.querySelector(s);
const $$ = (s, r = document) => [...r.querySelectorAll(s)];
const root = document.documentElement;
const reduced = () => root.dataset.motion === 'reduced';
const chromium = /Chrom(e|ium)\//.test(navigator.userAgent);
const cssv = (el, n) => getComputedStyle(el).getPropertyValue(n).trim();
const OUT = 'cubic-bezier(.2,.8,.2,1)';
const pace = n => parseFloat(cssv(root, '--t-' + n));
if (!$('#flow')) document.body.insertAdjacentHTML('afterbegin', `<svg width="0" height="0" style="position:absolute" aria-hidden="true"><defs id="defs">
  <filter id="flow" x="-8%" y="-8%" width="116%" height="116%" color-interpolation-filters="sRGB">
    <feTurbulence type="fractalNoise" baseFrequency="0.012 0.02" numOctaves="2" seed="11" result="n"/>
    <feDisplacementMap in="SourceGraphic" in2="n" scale="0" xChannelSelector="R" yChannelSelector="G"/>
  </filter>
</defs></svg>`);

/* ── Icons (Lucide-style, 24 grid) ── */
const I = {
  search:'<circle cx="11" cy="11" r="6.5"/><path d="m20 20-4.3-4.3"/>', plus:'<path d="M12 5v14M5 12h14"/>', minus:'<path d="M5 12h14"/>',
  check:'<path d="M5 12.5l4.5 4.5L19 7.5"/>', x:'<path d="M6 6l12 12M18 6 6 18"/>',
  'chev-down':'<path d="m6 9 6 6 6-6"/>', 'chev-up':'<path d="m6 15 6-6 6 6"/>', 'chev-right':'<path d="m9 6 6 6-6 6"/>', 'chev-left':'<path d="m15 6-6 6 6 6"/>',
  'arrow-up':'<path d="M12 19V5M6 11l6-6 6 6"/>', 'arrow-down':'<path d="M12 5v14M6 13l6 6 6-6"/>', 'arrow-right':'<path d="M5 12h14M13 6l6 6-6 6"/>',
  more:'<circle cx="5" cy="12" r="1.1" fill="currentColor"/><circle cx="12" cy="12" r="1.1" fill="currentColor"/><circle cx="19" cy="12" r="1.1" fill="currentColor"/>',
  grip:'<circle cx="9" cy="6" r="1" fill="currentColor"/><circle cx="15" cy="6" r="1" fill="currentColor"/><circle cx="9" cy="12" r="1" fill="currentColor"/><circle cx="15" cy="12" r="1" fill="currentColor"/><circle cx="9" cy="18" r="1" fill="currentColor"/><circle cx="15" cy="18" r="1" fill="currentColor"/>',
  file:'<path d="M7 3h7l5 5v11a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2z"/><path d="M14 3v5h5"/>',
  folder:'<path d="M3 7a2 2 0 0 1 2-2h4l2 2.5h8a2 2 0 0 1 2 2V17a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/>',
  paperclip:'<path d="m20 11.5-8.2 8.2a5 5 0 0 1-7-7l8.6-8.6a3.3 3.3 0 0 1 4.7 4.7l-8.5 8.5a1.7 1.7 0 0 1-2.4-2.4L15 7.2"/>',
  bell:'<path d="M6 16v-5a6 6 0 0 1 12 0v5l1.5 2h-15z"/><path d="M10 20.5a2.2 2.2 0 0 0 4 0"/>',
  user:'<circle cx="12" cy="8" r="4"/><path d="M4.5 20c1.4-3.6 4.4-5 7.5-5s6.1 1.4 7.5 5"/>',
  calendar:'<rect x="4" y="5" width="16" height="15" rx="2.5"/><path d="M4 10h16M8 3v4M16 3v4"/>',
  trash:'<path d="M4 7h16M9 7V4.5h6V7M6.5 7l.8 12.2a1 1 0 0 0 1 .8h7.4a1 1 0 0 0 1-.8L17.5 7M10 11v5M14 11v5"/>',
  copy:'<rect x="8" y="8" width="12" height="12" rx="2.5"/><path d="M16 8V6a2 2 0 0 0-2-2H6a2 2 0 0 0-2 2v8a2 2 0 0 0 2 2h2"/>',
  star:'<path d="m12 3.6 2.6 5.3 5.8.8-4.2 4.1 1 5.8-5.2-2.8-5.2 2.8 1-5.8-4.2-4.1 5.8-.8z"/>',
  inbox:'<path d="m3 13 3-8h12l3 8v5a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/><path d="M3 13h5l1.5 3h5L16 13h5"/>',
  hash:'<path d="M9.5 4 7.5 20M16.5 4l-2 16M4.5 9h16M3.5 15h16"/>',
  sun:'<circle cx="12" cy="12" r="4"/><path d="M12 2.5v2M12 19.5v2M2.5 12h2M19.5 12h2M5.3 5.3l1.4 1.4M17.3 17.3l1.4 1.4M5.3 18.7l1.4-1.4M17.3 6.7l1.4-1.4"/>',
  moon:'<path d="M20 14.2A8 8 0 0 1 9.8 4 8 8 0 1 0 20 14.2z"/>',
  droplet:'<path d="M12 3.2c3 3.7 6 6.9 6 10.6a6 6 0 0 1-12 0c0-3.700 3-6.900 6-10.600z"/>',
  waves:'<path d="M3 8c2-2 4-2 6 0s4 2 6 0 4-2 6 0M3 13c2-2 4-2 6 0s4 2 6 0 4-2 6 0M3 18c2-2 4-2 6 0s4 2 6 0 4-2 6 0"/>',
  trees:'<path d="m12 3 4.500 6.500h-2.500l4 6H6l4-6H7.500z"/><path d="M12 15.500V21"/>',
  info:'<circle cx="12" cy="12" r="9"/><path d="M12 11v5M12 7.8v.2"/>', alert:'<path d="M12 4 21 19.500H3z"/><path d="M12 10v4M12 16.800v.2"/>',
  'check-circle':'<circle cx="12" cy="12" r="9"/><path d="m8 12.500 3 3 5-6"/>', 'x-circle':'<circle cx="12" cy="12" r="9"/><path d="m9 9 6 6M15 9l-6 6"/>',
  image:'<rect x="3" y="5" width="18" height="14" rx="2.5"/><circle cx="8.500" cy="10" r="1.500"/><path d="m21 16-5-5-8 8"/>',
  smile:'<circle cx="12" cy="12" r="9"/><path d="M8.500 14c1 1.300 2.200 2 3.500 2s2.500-.7 3.500-2M9 9.800v.2M15 9.800v.2"/>',
  code:'<path d="m8 7-5 5 5 5M16 7l5 5-5 5"/>', at:'<circle cx="12" cy="12" r="4"/><path d="M16 8v5a2.500 2.500 0 0 0 5 0v-1a9 9 0 1 0-3.500 7.100"/>',
  sidebar:'<rect x="3" y="4" width="18" height="16" rx="2.500"/><path d="M9 4v16"/>', 'sidebar-right':'<rect x="3" y="4" width="18" height="16" rx="2.500"/><path d="M15 4v16"/>',
  window:'<rect x="3" y="4" width="18" height="16" rx="2.500"/><path d="M3 9h18"/>', square:'<rect x="5.500" y="5.500" width="13" height="13" rx="2"/>',
  layers:'<path d="m12 3 9 5-9 5-9-5z"/><path d="m3 13 9 5 9-5"/>', pointer:'<path d="m5 4 5.500 15 2.300-6.200L19 10.500z"/>',
  edit:'<path d="m4 20 1-4L16.500 4.500a2.100 2.100 0 0 1 3 3L8 19z"/>', compass:'<circle cx="12" cy="12" r="9"/><path d="m15.500 8.500-2 5-5 2 2-5z"/>',
  list:'<path d="M8 6h12M8 12h12M8 18h12M4 6h.010M4 12h.010M4 18h.010"/>', grid:'<rect x="4" y="4" width="6.500" height="6.500" rx="1.500"/><rect x="13.500" y="4" width="6.500" height="6.500" rx="1.500"/><rect x="4" y="13.500" width="6.500" height="6.500" rx="1.500"/><rect x="13.500" y="13.500" width="6.500" height="6.500" rx="1.500"/>',
  map:'<path d="m3 6 6-2 6 2 6-2v14l-6 2-6-2-6 2z"/><path d="M9 4v14M15 6v14"/>', filter:'<path d="M4 5h16l-6 7.500V19l-4-2v-4.500z"/>',
  download:'<path d="M12 4v11M7 11l5 5 5-5M5 20h14"/>', reply:'<path d="M9 8 4 13l5 5"/><path d="M4 13h10a6 6 0 0 1 6 6"/>',
  lock:'<rect x="5" y="11" width="14" height="9" rx="2.500"/><path d="M8 11V8a4 4 0 0 1 8 0v3"/>', eye:'<path d="M2.500 12S6 5.500 12 5.500 21.500 12 21.500 12 18 18.500 12 18.500 2.500 12 2.500 12z"/><circle cx="12" cy="12" r="2.800"/>',
  message:'<path d="M5 4h14a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2h-8l-5 4v-4H5a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2z"/>',
  globe:'<circle cx="12" cy="12" r="9"/><path d="M3 12h18M12 3c3 3.500 3 14.500 0 18M12 3c-3 3.500-3 14.500 0 18"/>',
  refresh:'<path d="M20 11a8 8 0 0 0-14.500-4M4 4v4h4M4 13a8 8 0 0 0 14.500 4M20 20v-4h-4"/>',
  expand:'<path d="M14 4h6v6M20 4l-7 7M10 20H4v-6M4 20l7-7"/>', corner:'<path d="M4 20V11a7 7 0 0 1 7-7h9"/>',
  signal:'<path d="M5 19v-3M10 19v-6M15 19v-9M20 19V6"/>', battery:'<rect x="2.500" y="8" width="17" height="8" rx="2.500"/><path d="M22 11v2"/><rect x="5" y="10.500" width="9" height="3" rx="1" fill="currentColor" stroke="none"/>',
  power:'<path d="M12 3v9"/><path d="M6.300 6.500a8 8 0 1 0 11.400 0"/>', laptop:'<rect x="4" y="5" width="16" height="11" rx="2"/><path d="M2.500 19.500h19"/>',
  bot:'<rect x="4.500" y="8" width="15" height="11" rx="3"/><path d="M12 8V4.500M9.500 13v1.500M14.500 13v1.500M2.500 13v2M21.500 13v2"/><circle cx="12" cy="3.800" r="1"/>',
  'message-circle':'<path d="M20.500 11.500a8.300 8.300 0 0 1-12.200 7.300L3.500 20l1.300-4.500A8.300 8.300 0 1 1 20.500 11.500z"/>',
  timer:'<circle cx="12" cy="13.500" r="7.500"/><path d="M12 9.500v4l2.500 1.500M9.500 3h5"/>', unplug:'<path d="m19 5-3 3M5 19l3-3M8.500 12.500l-2 2a3.500 3.500 0 0 0 5 5l2-2zM15.500 11.500l2-2a3.500 3.500 0 0 0-5-5l-2 2zM3 3l18 18"/>',
  users:'<circle cx="9" cy="8.500" r="3.500"/><path d="M2.500 19.500c.8-3.300 3.400-4.800 6.500-4.800s5.700 1.500 6.500 4.800M16 5.300a3.500 3.500 0 0 1 0 6.500M18.500 15.200c1.600.7 2.600 2 3 4.300"/>',
  bold:'<path d="M7 5h6a3.500 3.500 0 0 1 0 7H7zM7 12h7a3.500 3.500 0 0 1 0 7H7z"/>', italic:'<path d="M10 5h7M7 19h7M14 5l-4 14"/>', strike:'<path d="M4 12h16M16 7.500C15.500 6 14 5 12 5c-2.500 0-4 1.300-4 3 0 1 .5 1.800 1.500 2.400M8 16.500c.5 1.500 2 2.500 4 2.500 2.500 0 4-1.300 4-3 0-.700-.2-1.300-.6-1.800"/>',
  link:'<path d="M10 14a4 4 0 0 0 5.700 0l3-3a4 4 0 0 0-5.700-5.700l-1 1M14 10a4 4 0 0 0-5.700 0l-3 3a4 4 0 0 0 5.700 5.700l1-1"/>',
  'list-ol':'<path d="M10 6h10M10 12h10M10 18h10M4 4.500l1.500-.5v4M4 15.500c.3-1 2.500-1 2.500.3 0 1-2.500 1.700-2.500 3.200h2.700"/>', quote:'<path d="M5 6v12M9 8h10M9 12h10M9 16h6"/>',
  phone:'<rect x="7" y="3" width="10" height="18" rx="2.500"/><path d="M11 18h2"/>',
  'bell-off':'<path d="M6 16v-5a6 6 0 0 1 .8-3M9 5.800A6 6 0 0 1 18 11v3M4.500 18H17M10 20.500a2.200 2.200 0 0 0 4 0M3 3l18 18"/>',
};
function hydrate(scope = document) {
  $$('i[data-i]', scope).forEach(el => {
    const t = document.createElement('template');
    const style = el.getAttribute('style');
    t.innerHTML = `<svg class="i ${el.className}" viewBox="0 0 24 24" aria-hidden="true"${style ? ` style="${style}"` : ''}>${I[el.dataset.i] || ''}</svg>`;
    el.replaceWith(t.content.firstChild);
  });
  $$('.chk', scope).forEach(c => { if (!c.firstChild) c.innerHTML = '<svg viewBox="0 0 12 12"><path class="tick" d="M2.500 6.300l2.300 2.300 4.700-5"/><path class="dash" d="M3 6h6"/></svg>'; });
}

/* ── Tension: one indicator per region, edges move at different speeds ── */
function place(c, animate) {
  const ind = $('.ind', c), on = $(':scope > button.is-on', c);
  if (!ind || !on) return;
  const inset = +c.dataset.inset || 0, cr = c.getBoundingClientRect(), r = on.getBoundingClientRect();
  const l = r.left - cr.left + inset, rt = cr.right - r.right + inset;
  const forward = l > (parseFloat(ind.style.getPropertyValue('--l')) || 0);
  ind.style.setProperty('--tl', animate ? (forward ? '340ms' : '180ms') : '0ms');
  ind.style.setProperty('--tr', animate ? (forward ? '180ms' : '340ms') : '0ms');
  ind.style.setProperty('--l', l + 'px');
  ind.style.setProperty('--r', rt + 'px');
}
const placeAll = () => $$('[data-ind]').forEach(c => place(c, false));

/* ── Ripple: one refracting ring from the pointer ── */
let ringMapUrl = null, ripSeq = 0;
function ringMap() {
  if (ringMapUrl) return ringMapUrl;
  const n = 256, c = document.createElement('canvas'); c.width = c.height = n;
  const g = c.getContext('2d'), img = g.createImageData(n, n);
  for (let y = 0; y < n; y++) for (let x = 0; x < n; x++) {
    const dx = (x + .5 - n / 2) / (n / 2), dy = (y + .5 - n / 2) / (n / 2), d = Math.hypot(dx, dy);
    let s = 0;
    if (d > .6 && d < 1) { const u = (d - .6) / .4; s = Math.sin(u * Math.PI * 2) * Math.sin(u * Math.PI); }
    const i = (y * n + x) * 4;
    img.data[i] = 128 + 127 * (d ? dx / d : 0) * s; img.data[i + 1] = 128 + 127 * (d ? dy / d : 0) * s; img.data[i + 2] = 128; img.data[i + 3] = 255;
  }
  g.putImageData(img, 0, 0);
  return ringMapUrl = c.toDataURL();
}
function paintRing(el, cx, cy, R, w, a) {
  const dark = root.dataset.mode === 'dark';
  el.style.background = `radial-gradient(circle at ${cx}px ${cy}px, transparent ${Math.max(0, R - w)}px, rgb(var(--deep) / ${(.14 * a).toFixed(3)}) ${Math.max(0, R - w * .6)}px, rgb(255 255 255 / ${((dark ? .3 : .55) * a).toFixed(3)}) ${Math.max(0, R - w * .16)}px, transparent ${R}px)`;
}
function ripple(el, x, y, freeze) {
  if (reduced()) return;
  const r = el.getBoundingClientRect(), cx = x - r.left, cy = y - r.top, big = el.dataset.ripple === 'big';
  const reach = Math.hypot(Math.max(cx, r.width - cx), Math.max(cy, r.height - cy)) + 14;
  const dur = big ? 1000 : pace('ripple'), amp = big ? 26 : 6;
  const ring = document.createElement('span'); ring.className = 'rip'; el.appendChild(ring);
  const id = 'rip' + (++ripSeq), pad = 24, NS = 'http://www.w3.org/2000/svg';
  const f = document.createElementNS(NS, 'filter');
  f.setAttribute('id', id); f.setAttribute('filterUnits', 'userSpaceOnUse'); f.setAttribute('primitiveUnits', 'userSpaceOnUse'); f.setAttribute('color-interpolation-filters', 'sRGB');
  f.setAttribute('x', -pad); f.setAttribute('y', -pad); f.setAttribute('width', r.width + pad * 2); f.setAttribute('height', r.height + pad * 2);
  f.innerHTML = `<feFlood flood-color="rgb(128,128,128)" result="g"/><feImage href="${ringMap()}" preserveAspectRatio="none" result="m"/><feMerge result="map"><feMergeNode in="g"/><feMergeNode in="m"/></feMerge><feDisplacementMap in="SourceGraphic" in2="map" scale="0" xChannelSelector="R" yChannelSelector="G" result="d"/><feComposite in="d" in2="SourceGraphic" operator="in" result="c"/><feMerge><feMergeNode in="SourceGraphic"/><feMergeNode in="c"/></feMerge>`;
  $('#defs').appendChild(f);
  const im = f.querySelector('feImage'), dm = f.querySelector('feDisplacementMap');
  el.style.filter = `url(#${id})`;
  const t0 = performance.now();
  const step = now => {
    const t = freeze ?? Math.min(1, Math.max(0, (now - t0) / dur)), e = 1 - (1 - t) * (1 - t), R = 4 + reach * e, fade = Math.pow(1 - t, 1.3);
    im.setAttribute('x', cx - R); im.setAttribute('y', cy - R); im.setAttribute('width', R * 2); im.setAttribute('height', R * 2);
    dm.setAttribute('scale', (amp * fade).toFixed(2));
    paintRing(ring, cx, cy, R, Math.max(7, R * .22), fade);
    if (t < 1 && freeze == null) requestAnimationFrame(step);
    else if (freeze == null) { ring.remove(); f.remove(); if (el.style.filter.includes(id)) el.style.filter = ''; }
  };
  requestAnimationFrame(step);
}

/* ── Every pressable control ripples inside its own bounds, unless it pours a menu, a dialog or a pane, or fills while held ── */
document.addEventListener('pointerdown', e => {
  const el = e.button === 0 && e.target.closest?.('[data-ripple],.btn,.ib,.chip,.fab');
  if (el && !el.matches('[data-pop],[data-menu],[data-open],[data-pane],.btn--hold')) ripple(el, e.clientX, e.clientY);
});

/* ── Pour: one sheet of clear water makes every surface that arrives. It falls from a trigger, or runs in from an edge,
      with a ragged front and a line of foam. What is behind shows through it, bent, and the material clouds in once it
      lands. Leaving, the material turns back to water, which lets go and falls away or draws back to its edge. ── */
const Pour = (() => {
  const N = 48, runs = new Map(), maps = {};
  const slow = Math.max(.1, +new URLSearchParams(location.search).get('slow') || 1);
  const c01 = x => Math.min(1, Math.max(0, x)), sm = x => { x = c01(x); return x * x * (3 - 2 * x); };
  const EASE = { fall: x => x * (.8 + .2 * x), run: x => 1 - Math.pow(1 - x, 2.4), go: x => Math.pow(x, 1.8) };
  const AXES = { down: [0, 0, 1, 0, 0, 1], up: [0, 1, 1, 0, 0, -1], right: [0, 0, 0, 1, 1, 0], left: [1, 0, 0, 1, -1, 0] };
  const TO = { down: 'bottom', up: 'top', right: 'right', left: 'left' };
  const rng = s => () => (s = (s * 16807 + 11) % 2147483647) / 2147483647;
  const wave = (cells, r) => { const k = Array.from({ length: cells + 2 }, r); return x => { const p = x * cells, j = Math.floor(p), f = p - j, s = f * f * (3 - 2 * f); return k[j] * (1 - s) + k[j + 1] * s; }; };
  let fx = null, raf = 0, seq = 0, hold = null;

  const VS = 'attribute vec4 a;uniform vec2 uO,uU,uV,uVp;varying vec2 vP,vE;void main(){vP=a.xy;vE=a.zw;vec2 p=uO+a.x*uU+a.y*uV;gl_Position=vec4(p.x/uVp.x*2.-1.,1.-p.y/uVp.y*2.,0.,1.);}';
  const FS = `precision highp float;
varying vec2 vP,vE;uniform vec3 uSz,uHi,uLo;uniform vec4 uK,uM;uniform vec2 uG,uS;
float h1(vec2 p){p=fract(p*vec2(.1031,.103));p+=dot(p,p.yx+33.33);return fract((p.x+p.y)*p.x);}
float vn(vec2 p){vec2 i=floor(p),f=fract(p);f=f*f*(3.-2.*f);return mix(mix(h1(i),h1(i+vec2(1.,0.)),f.x),mix(h1(i+vec2(0.,1.)),h1(i+vec2(1.,1.)),f.x),f.y);}
float sheet(vec2 p){float s=uK.x,z=uM.w;return .55*vn(vec2(p.x/13.+z,(p.y-s)/95.))+.3*vn(vec2(p.x/31.+z+7.3,(p.y-s*.8)/190.))+.15*vn(vec2(p.x/6.+z,(p.y-s*1.3)/48.));}
void main(){
  float u=vP.x,v=vP.y,df=vE.x-v,db=v-vE.y;
  vec2 q=abs(vec2(u,v)-.5*uSz.xy)-.5*uSz.xy+uM.z;
  float sd=length(max(q,0.))+min(max(q.x,q.y),0.)-uM.z;
  float m=smoothstep(-.7,.7,df)*smoothstep(-.7,.7,db)*smoothstep(0.,2.,vE.x-vE.y)*smoothstep(.6,-.6,sd);
  float g=(sheet(vec2(u+2.,v))-sheet(vec2(u-2.,v)))/4.;
  float lit=clamp(g*14.,0.,1.),shd=clamp(-g*14.,0.,1.);
  float crest=smoothstep(.6,.95,vn(vec2(u/70.+uM.w,(v-uK.x*1.15)/16.)));
  float grain=vn(vec2(u/2.4,(v-uK.x)/6.)),d=max(df,0.);
  float rim=exp(-d/1.4),foam=exp(-d/(6.+10.*vn(vec2(u/13.+uM.w,uK.x/40.))))*(.3+.7*grain);
  float land=uK.w*exp(-max(uSz.z-v,0.)/9.)*(.45+.55*grain);
  float bead=uM.x*exp(-max(db,0.)/2.2);
  float alive=smoothstep(uM.x*1.25-.25,uM.x*1.25,vn(vec2(u/7.+uM.w*3.,v/160.)));
  float act=uK.y*(.2+.8*smoothstep(uS.x-uS.y*.5,uS.x+uS.y*.5,v));
  float hi=(act*(lit*lit*.95+crest*.22)+uK.z*(rim*.8+foam*.5)+land+bead*.6)*uG.x;
  float lo=(act*shd*shd*.3+uK.z*exp(-abs(d-3.5)/2.4)*.45)*uG.y;
  hi=min(hi,1.);lo=min(lo,1.)*(1.-hi);
  gl_FragColor=vec4(uHi*hi+uLo*lo,hi+lo)*m*alive*uM.y;
}`;
  function gl() {
    if (fx !== null) return fx;
    const c = document.createElement('canvas'), g = c.getContext('webgl', { alpha: true, premultipliedAlpha: true, antialias: false });
    if (!g) return fx = false;
    const sh = (type, src) => { const s = g.createShader(type); g.shaderSource(s, src); g.compileShader(s); if (!g.getShaderParameter(s, g.COMPILE_STATUS)) console.warn(g.getShaderInfoLog(s)); return s; };
    const p = g.createProgram();
    g.attachShader(p, sh(g.VERTEX_SHADER, VS)); g.attachShader(p, sh(g.FRAGMENT_SHADER, FS)); g.bindAttribLocation(p, 0, 'a'); g.linkProgram(p); g.useProgram(p);
    g.bindBuffer(g.ARRAY_BUFFER, g.createBuffer()); g.enableVertexAttribArray(0); g.vertexAttribPointer(0, 4, g.FLOAT, false, 0, 0);
    g.enable(g.BLEND); g.blendFunc(g.ONE, g.ONE_MINUS_SRC_ALPHA); g.clearColor(0, 0, 0, 0);
    c.className = 'pour__fx'; c.setAttribute('aria-hidden', 'true'); document.body.append(c);
    const U = {}; for (const n of ['uO', 'uU', 'uV', 'uVp', 'uSz', 'uHi', 'uLo', 'uK', 'uM', 'uG', 'uS']) U[n] = g.getUniformLocation(p, n);
    return fx = { c, g, U, buf: new Float32Array((N + 1) * 8) };
  }
  function draw() {
    const f = gl(); if (!f) return;
    const { c, g, U, buf } = f;
    c.style.display = runs.size ? 'block' : 'none';
    if (!runs.size) return;
    const S = Math.min(devicePixelRatio || 1, 2), vw = c.clientWidth, vh = c.clientHeight, pw = Math.round(vw * S), ph = Math.round(vh * S);
    if (c.width !== pw || c.height !== ph) { c.width = pw; c.height = ph; }
    g.viewport(0, 0, pw, ph); g.clear(g.COLOR_BUFFER_BIT);
    for (const r of runs.values()) {
      const { b, ax, k } = r;
      for (let i = 0; i <= N; i++) { const u = r.W * i / N, o = i * 8; buf[o] = buf[o + 4] = u; buf[o + 1] = r.vb[i] - 1.5; buf[o + 5] = r.vf[i] + 1.5; buf[o + 2] = buf[o + 6] = r.vf[i]; buf[o + 3] = buf[o + 7] = r.vb[i]; }
      g.bufferData(g.ARRAY_BUFFER, buf, g.DYNAMIC_DRAW);
      g.uniform2f(U.uO, b.left + ax[0] * b.width, b.top + ax[1] * b.height); g.uniform2f(U.uU, ax[2], ax[3]); g.uniform2f(U.uV, ax[4], ax[5]); g.uniform2f(U.uVp, vw, vh);
      g.uniform3f(U.uSz, r.W, r.H + r.over, r.H); g.uniform3fv(U.uHi, r.hi); g.uniform3fv(U.uLo, r.lo); g.uniform2fv(U.uG, r.gain);
      g.uniform4f(U.uK, k.scroll, k.energy, k.foam, k.land); g.uniform4f(U.uM, k.brk, k.alpha, r.o.radius || 0, r.seed); g.uniform2f(U.uS, k.still, r.band);
      g.drawArrays(g.TRIANGLE_STRIP, 0, (N + 1) * 2);
    }
  }

  /* The water bends what is behind it along the way it runs. The bend is a tiling map of long streaks that scrolls with the flow. */
  function flowMap(side) {
    if (maps[side]) return maps[side];
    const w = 256, t = 512, r = rng(4099), c = document.createElement('canvas'); c.width = side ? t : w; c.height = side ? w : t;
    const lat = (cx, cy) => { const k = Float32Array.from({ length: cx * cy }, r); return (x, y) => { x *= cx / w; y *= cy / t; const i = Math.floor(x), j = Math.floor(y); let f = x - i, e = y - j; f = f * f * (3 - 2 * f); e = e * e * (3 - 2 * e); const at = (a, b) => k[((b % cy) + cy) % cy * cx + ((a % cx) + cx) % cx]; return (at(i, j) * (1 - f) + at(i + 1, j) * f) * (1 - e) + (at(i, j + 1) * (1 - f) + at(i + 1, j + 1) * f) * e; }; };
    const A = lat(16, 5), B = lat(7, 3), C = lat(36, 8), h = (x, y) => .55 * A(x, y) + .3 * B(x, y) + .15 * C(x, y);
    const g = c.getContext('2d'), img = g.createImageData(c.width, c.height);
    for (let y = 0; y < t; y++) for (let x = 0; x < w; x++) {
      const gx = Math.max(-1, Math.min(1, (h(x + 2, y) - h(x - 2, y)) * 9)), gy = Math.max(-1, Math.min(1, (h(x, y + 4) - h(x, y - 4)) * 5));
      const i = (side ? x * t + y : y * w + x) * 4;
      img.data[i] = 128 + 127 * (side ? gy : gx); img.data[i + 1] = 128 + 127 * (side ? gx : gy); img.data[i + 2] = 128; img.data[i + 3] = 255;
    }
    g.putImageData(img, 0, 0);
    return maps[side] = c.toDataURL();
  }
  function lens(r) {
    if (!chromium) return null;
    const side = r.ax[4] !== 0, id = 'pour' + r.seq, t = document.createElement('template'), w = r.b.width, h = r.b.height + r.over, tw = side ? 512 : 256, th = side ? 256 : 512;
    const nx = Math.ceil(w / tw) + (side ? 1 : 0), ny = Math.ceil(h / th) + (side ? 0 : 1), href = flowMap(side);
    let tiles = '', nodes = '';
    for (let j = 0; j < ny; j++) for (let i = 0; i < nx; i++) { tiles += `<feImage href="${href}" data-x="${i * tw}" data-y="${j * th}" x="${i * tw}" y="${j * th}" width="${tw}" height="${th}" preserveAspectRatio="none" result="t${j * nx + i}"/>`; nodes += `<feMergeNode in="t${j * nx + i}"/>`; }
    t.innerHTML = `<svg><filter id="${id}" filterUnits="userSpaceOnUse" primitiveUnits="userSpaceOnUse" x="0" y="0" width="${w}" height="${h}" color-interpolation-filters="sRGB"><feFlood flood-color="rgb(128,128,128)" result="g"/>${tiles}<feMerge result="m"><feMergeNode in="g"/>${nodes}</feMerge><feDisplacementMap in="SourceGraphic" in2="m" scale="0" xChannelSelector="R" yChannelSelector="G"/></filter></svg>`;
    const f = t.content.firstChild.firstChild; $('#defs').appendChild(f);
    r.dew.style.backdropFilter = `url(#${id}) blur(.8px)`;
    return { f, tiles: [...f.querySelectorAll('feImage')], dm: f.querySelector('feDisplacementMap'), side };
  }
  function fit(el, b, extra) {
    Object.assign(el.style, { left: '0px', top: '0px', width: b.width + 'px', height: b.height + extra + 'px' });
    const q = el.getBoundingClientRect(); el.style.left = b.left - q.left + 'px'; el.style.top = b.top - q.top + 'px';
  }
  function poly(r) {
    const { b, ax, W } = r, s = [], pt = (i, v) => { const u = W * i / N; s.push(`${(ax[0] * b.width + u * ax[2] + v * ax[4]).toFixed(1)}px ${(ax[1] * b.height + u * ax[3] + v * ax[5]).toFixed(1)}px`); };
    for (let i = 0; i <= N; i++) pt(i, r.vb[i]);
    for (let i = N; i >= 0; i--) pt(i, r.vf[i]);
    return `polygon(${s.join(',')})`;
  }
  /* A surface that blurs what is behind it is cut to the water with a mask of one strip for each column, because a clip path only bounds a backdrop. */
  const MASK = ['maskImage', 'maskRepeat', 'maskPosition', 'maskSize'], WEB = k => 'webkitM' + k.slice(1);
  function veil(el) { el.style.maskImage = el.style.webkitMaskImage = Array(N + 1).fill('linear-gradient(#000 0 0)').join(','); el.style.maskRepeat = el.style.webkitMaskRepeat = 'no-repeat'; }
  function strips(r) {
    const { b, ax, W } = r, w = W / N, pos = [], size = [];
    for (let i = 0; i <= N; i++) {
      const u = w * (i - .5) - .3, v = r.vb[i], du = w + .6, dv = Math.max(0, r.vf[i] - v);
      const x = ax[0] * b.width + u * ax[2] + v * ax[4], y = ax[1] * b.height + u * ax[3] + v * ax[5], dx = du * ax[2] + dv * ax[4], dy = du * ax[3] + dv * ax[5];
      pos.push(`${Math.min(x, x + dx).toFixed(1)}px ${Math.min(y, y + dy).toFixed(1)}px`); size.push(`${Math.abs(dx).toFixed(1)}px ${Math.abs(dy).toFixed(1)}px`);
    }
    return [pos.join(','), size.join(',')];
  }
  const cut = (el, [pos, size]) => { el.style.maskPosition = el.style.webkitMaskPosition = pos; el.style.maskSize = el.style.webkitMaskSize = size; };
  const bare = el => { for (const k of ['clipPath', 'opacity', 'transform', ...MASK, ...MASK.map(WEB)]) el.style[k] = ''; };
  function strip(r) { if (r.set) return; r.set = true; r.dew.remove(); r.shade?.remove(); r.lens?.f.remove(); [...r.mat, ...r.body].forEach(bare); }
  function finish(r, ok) {
    if (runs.get(r.o.host) === r) runs.delete(r.o.host);
    const told = r.told; r.told = true;
    if (!r.o.open && ok && !told) r.o.end?.(true);
    strip(r);
    if ((r.o.open || !ok) && !told) r.o.end?.(ok);
  }
  function cancel(host) { const r = runs.get(host); if (r) finish(r, false); }

  function step(r, now) {
    const { o, D, H, cols } = r, e = hold ?? (now - r.t0) / slow, open = o.open, ease = EASE[open ? o.ease || 'fall' : 'go'], v0 = H / D * .85;
    if (open) {
      for (let i = 0; i <= N; i++) { const c = cols[i]; r.vb[i] = 0; r.vf[i] = H * ease(c01((e - c.reach) / (c.land - c.reach))); }
      const calm = Math.max(0, e - D);
      r.k = { scroll: v0 * (e < D ? e : D + 110 * (1 - Math.exp(-calm / 110))), energy: Math.exp(-Math.max(0, e - .85 * D) / 80), foam: Math.exp(-Math.max(0, e - .8 * D) / 60), land: (o.land ?? .25) * Math.exp(-Math.pow((e - .96 * D) / 50, 2)), brk: 0, alpha: 1, still: -r.band + (H + 2 * r.band) * ease(c01(e / (.92 * D))) };
      if (!r.set && e >= D) { strip(r); r.told = true; o.end?.(true); }
      if (!r.set) {
        const a = Math.min(H, r.k.still), clip = poly(r);
        const mask = `linear-gradient(to ${TO[o.dir]},#000 ${a.toFixed(1)}px,transparent ${(a + r.band).toFixed(1)}px)`;
        const wet = strips(r);
        for (const el of r.mat) { cut(el, wet); el.style.opacity = sm((e - .55 * D) / (.45 * D)); }
        for (const el of r.body) { el.style.clipPath = clip; el.style.maskImage = el.style.webkitMaskImage = mask; }
        cut(r.dew, wet); r.dew.style.opacity = 1 - sm((e - .82 * D) / (.18 * D));
        if (r.shade) r.shade.style.opacity = sm((e - .4 * D) / (.6 * D));
        r.lens?.dm.setAttribute('scale', (12 * (1 - sm((e - .25 * D) / (.75 * D)))).toFixed(2));
      }
      if (e >= D + r.tail) return finish(r, true);
    } else {
      const fall = o.mode === 'fall', B = r.B;
      for (let i = 0; i <= N; i++) {
        const c = cols[i], p = ease(c01((e - c.wait) / (D - c.wait)));
        if (fall) { r.vb[i] = (H + r.over) * p; r.vf[i] = H + r.over * ease(c01(e / D)) * (.8 + .2 * c.lead); } else { r.vb[i] = 0; r.vf[i] = H * (1 - p); }
      }
      r.k = { scroll: v0 * e * (1 + e / D), energy: sm(e / (.25 * B)), foam: fall ? .5 : 1, land: 0, brk: fall ? .8 * sm((e - .25 * D) / (.75 * D)) : 0, alpha: 1 - sm((e - (fall ? .62 : .8) * D) / ((fall ? .38 : .2) * D)), still: -1e4 };
      if (e >= D) return finish(r, true);
      const clip = poly(r), wet = strips(r), drop = fall ? `translateY(${(.5 * r.over * ease(c01(e / D))).toFixed(1)}px)` : '';
      for (const el of r.mat) { cut(el, wet); el.style.opacity = 1 - sm(e / (.6 * B)); }
      for (const el of r.body) { el.style.clipPath = clip; el.style.opacity = 1 - sm(e / (.5 * B)); el.style.transform = drop; }
      cut(r.dew, wet); r.dew.style.opacity = fall ? 1 - sm((e - .7 * D) / (.3 * D)) : 1;
      if (r.shade) r.shade.style.opacity = 1 - sm(e / (.4 * B));
      r.lens?.dm.setAttribute('scale', (12 * sm(e / (.4 * B))).toFixed(2));
    }
    if (r.lens && !r.set) { const s = r.k.scroll % 512, back = o.dir === 'up' || o.dir === 'left', k = r.lens.side ? 'x' : 'y', off = back ? -s : s - 512; for (const im of r.lens.tiles) im.setAttribute(k, (+im.dataset[k] + off).toFixed(1)); }
  }
  function frame(now) {
    raf = 0;
    for (const r of [...runs.values()]) step(r, now);
    draw();
    if (runs.size) raf = requestAnimationFrame(frame);
  }

  /* o: host, before, dir, open, ms, and optionally from, ease, mode, radius, material, body, shade, rag, land, end. */
  function run(o) {
    cancel(o.host);
    const b = o.host.getBoundingClientRect(), ax = AXES[o.dir], side = ax[4] !== 0, W = side ? b.height : b.width, H = side ? b.width : b.height, B = o.ms, D = !o.open && o.mode === 'fall' ? B * 1.7 : B;
    if (W < 2 || H < 2 || !(D > 0)) { o.end?.(true); return; }
    const id = ++seq, r01 = rng(id * 7919 + 13), broad = wave(Math.min(8, Math.max(2, Math.round(W / 90))), r01), fine = wave(Math.min(22, Math.max(4, Math.round(W / 15))), r01);
    const comb = o.mode === 'fall' ? .45 : .15;
    let lead = Array.from({ length: N + 1 }, (_, i) => (1 - comb) * broad(i / N) + comb * fine(i / N));
    const lo = Math.min(...lead), span = Math.max(...lead) - lo || 1, [a0, a1] = o.from || [0, W], far = Math.max(a0, W - a1, 1), rag = o.rag ?? .13;
    const cols = lead.map((v, i) => {
      const ld = (v - lo) / span, u = W * i / N, reach = .3 * D * (1 - Math.sqrt(1 - Math.min(1, Math.max(a0 - u, u - a1, 0) / far)));
      return { lead: ld, reach, land: Math.min(D, Math.max(D * (1 - rag * ld), reach + .5 * D)), wait: B * (o.mode === 'fall' ? .45 * (1 - ld) : .28 * ld) };
    });
    const dark = (o.host.closest('[data-mode]') || root).dataset.mode === 'dark', rgb = n => cssv(o.host, n).split(/\s+/).map(v => v / 255);
    const over = !o.open && o.mode === 'fall' && o.dir === 'down' ? Math.min(170, 60 + .5 * H) : 0, R = o.radius || 0;
    const r = { o, b, ax, W, H, D, B, cols, over, seq: id, seed: id * 3.7 % 97, t0: performance.now(), tail: pace('still'), band: Math.min(90, Math.max(28, .3 * H)), vf: new Float32Array(N + 1), vb: new Float32Array(N + 1),
      mat: o.material || [], body: o.body || [], hi: dark ? rgb('--rim') : [1, 1, 1], lo: rgb('--deep'), gain: dark ? [.5, .5] : [.9, .5], set: false, told: false };
    const mk = cls => { const el = document.createElement('i'); el.className = cls; o.before.before(el); fit(el, b, cls === 'pour__dew' ? over : 0); return el; };
    if (o.shade) { r.shade = mk('pour__shade'); Object.assign(r.shade.style, { borderRadius: R + 'px', boxShadow: o.shade, opacity: o.open ? 0 : 1 }); }
    r.dew = mk('pour__dew'); r.dew.style.borderRadius = over ? `${R}px ${R}px 0 0` : R + 'px';
    r.lens = lens(r); [r.dew, ...r.mat].forEach(veil);
    runs.set(o.host, r); step(r, r.t0);
    if (!raf) raf = requestAnimationFrame(frame);
  }
  return { run, cancel, slow, get hold() { return hold; }, set hold(v) { hold = v; } };
})();

/* ── Menus, selects and popovers fall from their trigger. One that opens upward wells up from it and sinks back. ── */
const Pop = (() => {
  let cur = null, tok = 0;
  const stop = p => p.getAnimations({ subtree: true }).forEach(a => a.cancel());
  const water = (pop, o) => Pour.run({ host: pop, before: $('.pop__water', pop), radius: 16, material: [$('.pop__water', pop)], body: [$('.pop__body', pop)], shade: 'var(--sh3)', ...o });
  function open(pop, rect, trigger, ctx) {
    if (cur) close(true);
    stop(pop); Pour.cancel(pop); pop._tok = ++tok; pop.hidden = false; pop.style.pointerEvents = '';
    pop.style.width = pop.hasAttribute('data-match') ? Math.max(rect.width, 160) + 'px' : '';
    const w = pop.offsetWidth, h = pop.offsetHeight, gap = ctx ? 0 : 6;
    let x = rect.left, y = rect.bottom + gap, up = false;
    if (x + w > innerWidth - 8) x = rect.right - w;
    if (pop.dataset.place === 'above' || (y + h > innerHeight - 8 && rect.top - gap - h > 8)) { y = rect.top - gap - h; up = true; }
    x = Math.max(8, Math.round(x));
    pop.style.left = x + 'px'; pop.style.top = Math.round(y) + 'px';
    const a = Math.min(w - 18, Math.max(0, rect.left - x)), from = [a, Math.max(a + 18, Math.min(w, rect.right - x))];
    cur = { pop, trigger, up };
    trigger?.setAttribute('aria-expanded', 'true');
    if (!pop.hasAttribute('data-nofocus')) pop.focus({ preventScroll: true });
    if (reduced()) { for (const el of [$('.pop__water', pop), $('.pop__body', pop)]) el.animate([{ opacity: 0 }, { opacity: 1 }], { duration: 100 }); return; }
    water(pop, { dir: up ? 'up' : 'down', from, ms: pace('flow'), open: true });
  }
  function close(instant) {
    if (!cur) return;
    const { pop, trigger, up } = cur; cur = null;
    document.dispatchEvent(new CustomEvent('aptos:pop-close', { detail: { pop } }));
    trigger?.setAttribute('aria-expanded', 'false');
    const mine = pop._tok = ++tok; stop(pop); Pour.cancel(pop);
    if (instant || reduced()) { pop.hidden = true; return; }
    pop.style.pointerEvents = 'none';
    water(pop, { dir: up ? 'up' : 'down', mode: up ? 'recede' : 'fall', ms: pace('drain'), open: false, end: ok => { if (ok && pop._tok === mine) { pop.hidden = true; pop.style.pointerEvents = ''; } } });
  }
  return { open, close, get cur() { return cur; } };
})();

/* ── Layers: a dialog is the same water falling to a larger size, while the page sinks into Deep ── */
const Layer = (() => {
  let cur = null, last = null, tok = 0;
  const settle = l => { l.getAnimations({ subtree: true }).forEach(a => a.cancel()); Pour.cancel($('.dlg', l)); l.style.pointerEvents = ''; };
  /* The lip is where the opener lines up with the dialog, or a short one at its centre when nothing on screen opened it. */
  function lip(from, d) {
    const r = from?.isConnected && from.getBoundingClientRect();
    if (!r || !r.width) return { up: false, from: [d.width / 2 - 28, d.width / 2 + 28] };
    const a = Math.min(d.width - 56, Math.max(0, r.left - d.left));
    return { up: r.top + r.height / 2 > d.top + d.height / 2, from: [a, Math.max(a + 56, Math.min(d.width, r.right - d.left))] };
  }
  const water = (dlg, o) => Pour.run({ host: dlg, before: dlg, radius: parseFloat(getComputedStyle(dlg).borderRadius) || 22, material: [dlg], shade: 'var(--sh4)', ...o });
  function open(id, from) {
    if (cur) close(true);
    Pop.close(true);
    const l = $('#' + id), scrim = $('.layer__scrim', l), dlg = $('.dlg', l);
    l._tok = ++tok; cur = l; last = document.activeElement; l.hidden = false; settle(l);
    l.dispatchEvent(new CustomEvent('aptos:open', { bubbles: true, detail: { from } }));
    (dlg.querySelector('input,textarea') || dlg.querySelector('button')).focus({ preventScroll: true });
    if (reduced()) { for (const el of [scrim, dlg]) el.animate([{ opacity: 0 }, { opacity: 1 }], { duration: 100 }); return; }
    const D = pace('flow-l'), at = lip(from, dlg.getBoundingClientRect());
    l._up = at.up;
    scrim.animate([{ opacity: 0 }, { opacity: 1 }], { duration: D * Pour.slow, easing: 'ease-out' });
    water(dlg, { dir: at.up ? 'up' : 'down', from: at.from, ms: D, open: true });
  }
  function close(instant) {
    if (!cur) return;
    const l = cur, mine = l._tok = ++tok; cur = null;
    const done = () => { if (l._tok !== mine) return; l.hidden = true; settle(l); };
    last?.focus?.({ preventScroll: true });
    if (instant || reduced()) return done();
    settle(l); l.style.pointerEvents = 'none';
    const X = pace('drain-l');
    $('.layer__scrim', l).animate([{ opacity: 1 }, { opacity: 0 }], { duration: X * Pour.slow, easing: 'ease-in', fill: 'forwards' });
    water($('.dlg', l), { dir: l._up ? 'up' : 'down', mode: l._up ? 'recede' : 'fall', ms: X, open: false, end: ok => ok && done() });
  }
  return { open, close, get cur() { return cur; } };
})();

/* ── Panes: a side panel is the same water running in from its edge, and it draws back to that edge to close ── */
const Pane = {
  set(pane, open, { done, instant } = {}) {
    const surface = $('.pane__surface', pane), body = $('.pane__body', pane);
    Pour.cancel(pane); pane._open = open;
    if (instant || reduced()) { if (open && !instant) body.animate([{ opacity: 0 }, { opacity: 1 }], { duration: 120 }); return done?.(); }
    Pour.run({ host: pane, before: surface, dir: pane.dataset.side === 'left' ? 'right' : 'left', ease: 'run', mode: 'recede', rag: .2, land: .15, material: [surface], body: [body], ms: pace(open ? 'flow-l' : 'drain-l'), open, end: ok => ok && done?.() });
  },
  toggle(pane, by) {
    const open = !(pane._open ?? !pane.hidden);
    by?.classList.toggle('is-on', open); by?.setAttribute('aria-pressed', open);
    if (open) pane.hidden = false;
    pane.parentElement.style.setProperty('--pane-' + pane.dataset.side, open ? pane.offsetWidth + 'px' : '0px');
    Pane.set(pane, open, { done: () => { if (!open) pane.hidden = true; } });
  },
};

/* ── Toasts ── */
function toast({ tone, icon = 'info', title, detail, action, ms = 3800 }) {
  let host = $('#toasts');
  if (!host) { host = document.createElement('div'); host.id = host.className = 'toasts'; host.setAttribute('aria-live', 'polite'); document.body.append(host); }
  const before = new Map([...host.children].map(c => [c, c.getBoundingClientRect().top]));
  const el = document.createElement('div');
  el.className = 'toast m-seaglass' + (tone ? ' tone-' + tone : '');
  el.innerHTML = `<i data-i="${icon}"></i><div class="grow"><b>${title}</b>${detail ? `<p>${detail}</p>` : ''}</div>${action ? `<button class="btn btn--ghost btn--s">${action}</button>` : ''}`;
  hydrate(el); host.append(el);
  if (!reduced()) {
    el.animate([{ opacity: 0, transform: 'translateY(14px) scale(.98)' }, { opacity: 1, transform: 'none' }], { duration: 240, easing: OUT });
    before.forEach((top, c) => c.animate([{ transform: `translateY(${top - c.getBoundingClientRect().top}px)` }, { transform: 'none' }], { duration: 300, easing: OUT }));
  }
  const out = () => el.animate([{ opacity: 1, transform: 'none' }, { opacity: 0, transform: 'translateY(8px)' }], { duration: reduced() ? 1 : 150, easing: 'ease-in', fill: 'forwards' }).finished.then(() => el.remove());
  const timer = setTimeout(out, ms), btn = $('button', el);
  if (btn) btn.onclick = () => { clearTimeout(timer); out(); };
  return el;
}

/* ── Dew: a drop is a lens. What is under it is magnified, least at the middle and most at the rim, where the surface is steepest ── */
const lenses = new Map();
function lens(w, h, rad, depth, scale) {
  const key = [w, h, rad, depth, scale].join(' ');
  if (lenses.has(key)) return lenses.get(key);
  const c = document.createElement('canvas'); c.width = w; c.height = h;
  const g = c.getContext('2d'), img = g.createImageData(w, h);
  for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
    const px = x + .5 - w / 2, py = y + .5 - h / 2, qx = Math.abs(px) - (w / 2 - rad), qy = Math.abs(py) - (h / 2 - rad);
    const dist = Math.hypot(Math.max(qx, 0), Math.max(qy, 0)) + Math.min(Math.max(qx, qy), 0) - rad;
    let nx = 0, ny = 0;
    if (qx > 0 && qy > 0) { const l = Math.hypot(qx, qy); nx = qx / l * Math.sign(px); ny = qy / l * Math.sign(py); } else if (qx > qy) nx = Math.sign(px); else ny = Math.sign(py);
    const t = Math.min(1, Math.max(0, 1 + dist / depth)), m = dist > 0 ? 0 : t / Math.sqrt(1.12 - t * t) * Math.sqrt(.12), i = (y * w + x) * 4;
    img.data[i] = 128 - 127 * nx * m; img.data[i + 1] = 128 - 127 * ny * m; img.data[i + 2] = 128; img.data[i + 3] = 255;
  }
  g.putImageData(img, 0, 0);
  const id = 'lens' + lenses.size, t = document.createElement('template');
  t.innerHTML = `<svg><filter id="${id}" filterUnits="userSpaceOnUse" primitiveUnits="userSpaceOnUse" x="0" y="0" width="${w}" height="${h}" color-interpolation-filters="sRGB"><feImage href="${c.toDataURL()}" x="0" y="0" width="${w}" height="${h}" preserveAspectRatio="none" result="m"/><feDisplacementMap in="SourceGraphic" in2="m" scale="${scale}" xChannelSelector="R" yChannelSelector="G"/></filter></svg>`;
  $('#defs').appendChild(t.content.firstChild.firstChild);
  lenses.set(key, id);
  return id;
}
/* Every Dew surface bends what is behind it where the browser can do it, and is plain clear water where it cannot. */
function dew(scope = document) {
  if (!chromium) return;
  $$('.m-dew', scope).forEach(el => {
    const w = el.offsetWidth, h = el.offsetHeight; if (!w || !h) return;
    const rad = Math.min(parseFloat(getComputedStyle(el).borderTopLeftRadius) || 0, w / 2, h / 2), depth = Math.min(24, w / 2, h / 2);
    el.style.backdropFilter = `url(#${lens(w, h, rad, depth, Math.round(depth * 1.5))}) saturate(1.15)`;
  });
}

/* ── Drop: a bead of water as one shader. The surface is a spherical cap on an ellipse, and everything seen comes from it:
      the track bent through it by Snell's law with a little dispersion, the room reflected by Fresnel's, and the light it
      gathers onto the far side and keeps off the near one. A shader in a page cannot read the page, so the drop draws the
      ground under it from what a slider knows: its track, its fill and the colour behind them. ── */
const Drop = (() => {
  const SIZE = 84;
  const FS = `precision highp float;
uniform float uDpr,uSize,uOff,uCaus;uniform vec2 uAx,uEnds,uLit;uniform vec4 uDef;uniform vec3 uBg,uFill,uTrack,uShade,uSky,uFloor,uLamp;
const float IOR=1.333,RS=1.0154,RC=.1763;const vec3 LD=vec3(.38,.46,-.80);
float hs(){return min(uAx.x,uAx.y);}
float rr(vec2 p){vec2 q=(p-vec2(uOff,0.))/uAx;return dot(q,q);}
float hgt(vec2 p){float r=rr(p);return r<1.?(sqrt(RS*RS-r)-RC)*hs():0.;}
vec3 nrm(vec2 p){vec2 q=(p-vec2(uOff,0.))/uAx;float r=min(dot(q,q),1.);return normalize(vec3(q/sqrt(RS*RS-r)*hs()/uAx,1.));}
vec3 ground(vec2 g){
  float xt=clamp(g.x,uEnds.x+2.,uEnds.y-2.),dt=length(g-vec2(xt,0.))-2.;
  float xf=clamp(g.x,uEnds.x+2.,max(uEnds.x+2.,-2.)),df=length(g-vec2(xf,0.))-2.;
  return mix(mix(uBg,uTrack,smoothstep(.45,-.45,dt)),uFill,smoothstep(.45,-.45,df));}
float gathered(vec2 g){
  float k=.3*hs(),sum=0.;
  for(int j=0;j<9;j++)for(int i=0;i<9;i++){
    vec2 s=(vec2(float(i),float(j))+.5)/4.5-1.;
    if(dot(s,s)<1.){vec2 q=s*uAx+vec2(uOff,0.);vec3 t=refract(LD,nrm(q),1./IOR);vec2 d=(g-q-t.xy*(hgt(q)/-t.z))/k;sum+=exp(-dot(d,d));}
  }
  return sum*(4.*uAx.x*uAx.y/81.)/(3.14159*k*k);}
float blocked(vec2 g){vec2 k=LD.xy/-LD.z;float top=(RS-RC)*hs(),b=0.;for(int i=0;i<8;i++){float z=top*(float(i)+.5)/8.;b=max(b,smoothstep(0.,.5*hs(),hgt(g-k*z)-z));}return b;}
float light(vec2 g){return uLit.x+uLit.y*(1.-blocked(g)+.96*gathered(g));}
void main(){
  vec2 p=vec2(gl_FragCoord.x/uDpr-.5*uSize,.5*uSize-gl_FragCoord.y/uDpr);
  float edge=(sqrt(rr(p))-1.)*hs(),w=.7/uDpr,inside=smoothstep(w,-w,edge);
  vec4 col=vec4(0.);
  if(edge>-1.){float g=light(p),a=clamp((1.-g)*uDef.z+uDef.y*exp(-max(edge,0.)/1.6),0.,1.);col=vec4(uShade*a,a);}
  if(edge<1.){
    vec3 n=nrm(p),t=refract(vec3(0.,0.,-1.),n,1./IOR);vec2 o=t.xy*((hgt(p)+.5*hs())/-t.z);
    float lit=light(p+o);lit=lit<1.?lit:1.+(lit-1.)*.3;
    vec3 c=vec3(ground(p+o*.96).r,ground(p+o).g,ground(p+o*1.04).b)*lit*(1.-uDef.x*pow(1.-n.z,2.5))+vec3(max(lit-1.,0.)*uCaus+uDef.w);
    vec3 r=vec3(2.*n.z*n.xy,2.*n.z*n.z-1.);
    float f=.02+.98*pow(1.-n.z,5.);
    vec3 env=mix(uFloor,uSky,clamp(.5-.5*r.y,0.,1.))+uLamp*smoothstep(.85,.995,dot(r,-LD));
    col=mix(col,vec4(c*(1.-f)+env*f,1.),inside);
  }
  gl_FragColor=col;
}`;
  let fx = null, tone = null;
  const rgb = c => { const m = (c.match(/-?[\d.]+(e-?\d+)?/g) || []).map(Number); if (m.length < 3) return null; const k = c.startsWith('color(') ? 1 : 255; return [m[0] / k, m[1] / k, m[2] / k, m[3] ?? 1]; };
  /* The colour behind a slider, or nothing when it sits on a picture or on glass, where a drawn ground would be wrong. */
  function under(el) {
    const layers = [];
    for (let n = el; n; n = n.parentElement) {
      const cs = getComputedStyle(n);
      if (cs.backgroundImage !== 'none' || (cs.backdropFilter || 'none') !== 'none') return null;
      const c = rgb(cs.backgroundColor);
      if (c && c[3] > 0) { layers.push(c); if (c[3] >= 1) break; }
      if (!n.parentElement && !(c && c[3] >= 1)) layers.push([1, 1, 1, 1]);
    }
    let out = layers.pop().slice(0, 3);
    while (layers.length) { const c = layers.pop(); out = out.map((v, i) => v * (1 - c[3]) + c[i] * c[3]); }
    return out;
  }
  function gl() {
    if (fx !== null) return fx;
    const c = document.createElement('canvas'), g = c.getContext('webgl', { alpha: true, premultipliedAlpha: true, antialias: false });
    if (!g) return fx = false;
    const sh = (type, src) => { const s = g.createShader(type); g.shaderSource(s, src); g.compileShader(s); if (!g.getShaderParameter(s, g.COMPILE_STATUS)) console.warn(g.getShaderInfoLog(s)); return s; };
    const p = g.createProgram();
    g.attachShader(p, sh(g.VERTEX_SHADER, 'attribute vec2 a;void main(){gl_Position=vec4(a,0.,1.);}')); g.attachShader(p, sh(g.FRAGMENT_SHADER, FS)); g.bindAttribLocation(p, 0, 'a'); g.linkProgram(p);
    if (!g.getProgramParameter(p, g.LINK_STATUS)) return fx = false;
    g.useProgram(p); g.bindBuffer(g.ARRAY_BUFFER, g.createBuffer()); g.bufferData(g.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), g.STATIC_DRAW); g.enableVertexAttribArray(0); g.vertexAttribPointer(0, 2, g.FLOAT, false, 0, 0);
    c.className = 'sld__drop'; c.setAttribute('aria-hidden', 'true');
    const U = {}; for (const n of ['uDpr', 'uSize', 'uOff', 'uCaus', 'uAx', 'uEnds', 'uLit', 'uBg', 'uFill', 'uTrack', 'uShade', 'uSky', 'uFloor', 'uLamp', 'uDef']) U[n] = g.getUniformLocation(p, n);
    return fx = { c, g, U };
  }
  function show(sld) {
    const bg = under(sld.parentElement), f = bg && gl(); if (!f) return false;
    const dark = (sld.closest('[data-mode]') || root).dataset.mode === 'dark', S = Math.min(devicePixelRatio || 1, 3), px = Math.round(SIZE * S);
    tone = { bg, fill: rgb(getComputedStyle($('.sld__fill', sld)).backgroundColor), track: rgb(getComputedStyle($('.sld__track', sld)).backgroundColor), shade: cssv(sld, '--deep').split(/\s+/).map(v => v / 255), dark, S, sld };
    if (!tone.fill || !tone.track) return false;
    if (tone.track[3] < 1) tone.track = tone.track.map((v, i) => i < 3 ? bg[i] * (1 - tone.track[3]) + v * tone.track[3] : 1);
    if (f.c.width !== px) f.c.width = f.c.height = px;
    if (f.c.parentElement !== sld) sld.append(f.c);
    return true;
  }
  function draw(a, b, off) {
    if (!fx || !tone) return;
    const { c, g, U } = fx, { sld, dark, S } = tone, tr = $('.sld__track', sld).getBoundingClientRect(), cx = tr.left + parseFloat(sld.style.getPropertyValue('--p')) / 100 * tr.width;
    g.viewport(0, 0, c.width, c.height);
    g.uniform1f(U.uDpr, S); g.uniform1f(U.uSize, SIZE); g.uniform1f(U.uOff, off); g.uniform2f(U.uAx, a, b); g.uniform2f(U.uEnds, tr.left - cx, tr.right - cx);
    g.uniform3fv(U.uBg, tone.bg); g.uniform3fv(U.uFill, tone.fill.slice(0, 3)); g.uniform3fv(U.uTrack, tone.track.slice(0, 3)); g.uniform3fv(U.uShade, tone.shade);
    g.uniform2f(U.uLit, dark ? .76 : .85, dark ? .24 : .15); g.uniform1f(U.uCaus, dark ? .8 : .1);
    g.uniform3fv(U.uSky, dark ? [.95, 1, .97] : [1, 1, 1]); g.uniform3fv(U.uFloor, dark ? [.34, .37, .355] : [.82, .84, .83]); g.uniform3fv(U.uLamp, dark ? [20, 20, 20] : [12, 12, 12]);
    g.uniform4f(U.uDef, dark ? 0 : .5, dark ? 0 : .2, dark ? 1 : 1.25, dark ? .035 : 0);
    g.drawArrays(g.TRIANGLES, 0, 3);
  }
  return { show, draw };
})();

/* ── Sliders ── */
function sliders() {
  $$('[data-sld]').forEach(s => {
    if (s._sld) return; s._sld = true;
    if (!s.children.length) s.innerHTML = '<div class="sld__track"><i class="sld__fill"></i></div><i class="sld__thumb"></i><span class="sld__val"></span>';
    const min = +s.dataset.min || 0, max = +s.dataset.max || 100, step = +s.dataset.step || 1, fx = +s.dataset.fixed || 0, suf = s.dataset.suffix || '';
    const out = s.dataset.bind && $(`[data-out="${s.dataset.bind}"]`), val = $('.sld__val', s), track = $('.sld__track', s);
    if (chromium) $('.sld__thumb', s).style.setProperty('--lens', 'url(#' + lens(18, 18, 9, 9, 12) + ')');
    let v = +s.dataset.val;
    const render = () => { s.style.setProperty('--p', (v - min) / (max - min) * 100 + '%'); const txt = v.toFixed(fx) + suf; val.textContent = txt; if (out) out.textContent = txt; s.setAttribute('aria-valuenow', v); };
    const at = x => { const r = track.getBoundingClientRect(); v = Math.round((min + Math.min(1, Math.max(0, (x - r.left) / r.width)) * (max - min)) / step) * step; render(); };
    /* A held drop is soft. It swells with a wobble when grabbed, stretches and trails as it is pulled, and jiggles to rest when it stops. */
    const thumb = $('.sld__thumb', s), spring = (o, to, k, c, dt) => { o.v += (-k * (o.x - to) - c * o.v) * dt; o.x += o.v * dt; };
    let size, pull, trail, wet = false, vel = 0, raf = 0, lastT = 0, lastX = 0, lastMove = 0;
    const tick = now => {
      raf = 0; if (!s.classList.contains('is-drag')) return;
      const dt = Math.min(.032, (now - lastT) / 1000) / 2; lastT = now;
      if (now - lastMove > 48) vel = 0;
      for (let i = 0; i < 2; i++) { spring(size, 1.5, 900, 26, dt); spring(pull, Math.min(.2, Math.abs(vel) * .42), 1700, 17, dt); spring(trail, Math.max(-6, Math.min(6, -vel * 8)), 1300, 22, dt); }
      thumb.style.transform = `translateX(${trail.x.toFixed(2)}px) scale(${(size.x * (1 + pull.x)).toFixed(3)},${(size.x * (1 - pull.x * .55)).toFixed(3)})`;
      if (wet) Drop.draw(9 * size.x * (1 + pull.x), 9 * size.x * (1 - pull.x * .55), trail.x);
      const still = o => Math.abs(o.v) < .02, rest = Math.abs(vel) < .005 && Math.abs(size.x - 1.5) < .002 && Math.abs(pull.x) < .002 && Math.abs(trail.x) < .05 && still(size) && still(pull) && still(trail);
      if (!rest) raf = requestAnimationFrame(tick);
    };
    const stir = () => { if (!raf && !reduced()) { lastT = performance.now(); raf = requestAnimationFrame(tick); } };
    s.addEventListener('pointerdown', e => {
      s.setPointerCapture(e.pointerId); s.classList.add('is-drag'); at(e.clientX);
      size = { x: 1, v: 0 }; pull = { x: 0, v: -2.4 }; trail = { x: 0, v: 0 }; vel = 0; lastX = e.clientX; lastMove = e.timeStamp;
      wet = !reduced() && Drop.show(s); if (wet) Drop.draw(9, 9, 0); s.classList.toggle('is-wet', wet); stir();
    });
    s.addEventListener('pointermove', e => {
      if (!s.classList.contains('is-drag')) return;
      at(e.clientX); if (wet && !raf) Drop.draw(9 * size.x * (1 + pull.x), 9 * size.x * (1 - pull.x * .55), trail.x);
      const dt = e.timeStamp - lastMove; if (dt > 0) vel = vel * .5 + (e.clientX - lastX) / dt * .5;
      lastX = e.clientX; lastMove = e.timeStamp; stir();
    });
    for (const n of ['pointerup', 'pointercancel']) s.addEventListener(n, () => { s.classList.remove('is-drag', 'is-wet'); wet = false; cancelAnimationFrame(raf); raf = 0; thumb.style.transform = ''; });
    s.addEventListener('keydown', e => { const d = { ArrowRight: 1, ArrowUp: 1, ArrowLeft: -1, ArrowDown: -1 }[e.key]; if (!d) return; e.preventDefault(); v = Math.min(max, Math.max(min, v + d * step)); render(); });
    render();
  });
}

/* ── Composer: grows with its text ── */
const grow = ta => { ta.style.height = 'auto'; ta.style.height = Math.min(220, ta.scrollHeight) + 'px'; };

/* ── Still: focusing the composer stirs the clear water under it, which stills into sea glass ── */
document.addEventListener('focusin', e => {
  const c = e.target.closest?.('.composer.m-seaglass'), host = c?.parentElement;
  if (!c || c.contains(e.relatedTarget) || reduced() || !chromium || c.matches(':has(textarea:not(:placeholder-shown))')) return;
  const disp = $('#flow feDisplacementMap'), turb = $('#flow feTurbulence'), hr = host.getBoundingClientRect(), r = c.getBoundingClientRect();
  host._lens?.remove();
  const lens = host._lens = document.createElement('i'); lens.className = 'cmp__lens';
  Object.assign(lens.style, { left: r.left - hr.left + 'px', top: r.top - hr.top + 'px', width: r.width + 'px', height: r.height + 'px', borderRadius: getComputedStyle(c).borderRadius });
  host.insertBefore(lens, c);
  const D = 360, t0 = performance.now();
  const step = now => {
    const t = Math.min(1, Math.max(0, (now - t0) / D));
    disp.setAttribute('scale', (26 * Math.pow(1 - t, 1.3)).toFixed(2));
    turb.setAttribute('baseFrequency', `${(.014 + .006 * t).toFixed(4)} ${(.022 + .014 * t).toFixed(4)}`);
    if (t < 1 && host._lens === lens) requestAnimationFrame(step); else if (host._lens === lens) { lens.remove(); host._lens = null; }
  };
  requestAnimationFrame(step);
});

/* ── Settings: theme, mode and motion live on the root; a page can add its own keys and listen for aptos:setting ── */
function setting(k, v, by) {
  if (k === 'theme' || k === 'mode' || k === 'motion') root.dataset[k] = v;
  $$(`[data-set="${k}"] button`).forEach(b => b.classList.toggle('is-on', b.dataset.v === v));
  $$(`[data-set="${k}"]`).forEach(c => c.matches('[data-ind]') && place(c, true));
  $$(`.tog[data-set="${k}"]`).forEach(t => t.setAttribute('aria-checked', v === 'full' || v === 'on'));
  document.dispatchEvent(new CustomEvent('aptos:setting', { detail: { k, v, by } }));
}

/* ── Controls: every page gets the same behaviour from the same markup ── */
document.addEventListener('pointerdown', e => {
  const t = e.target, pop = Pop.cur?.pop;
  if (pop && !pop.contains(t) && !t.closest('[data-pop],[data-menu]') && !(pop.hasAttribute('data-nofocus') && t.closest('textarea,input'))) Pop.close();
});
document.addEventListener('contextmenu', e => {
  const c = e.target.closest('[data-context]'); if (!c) return;
  e.preventDefault();
  Pop.open($('#' + c.dataset.context), { left: e.clientX, right: e.clientX, top: e.clientY, bottom: e.clientY, width: 0 }, null, true);
});
document.addEventListener('click', e => {
  const t = e.target;
  const seg = t.closest('[data-ind] > button:not(.ib)');
  if (seg) { const c = seg.parentElement; $$(':scope > button', c).forEach(b => b.classList.toggle('is-on', b === seg)); place(c, !reduced()); if (c.dataset.set) setting(c.dataset.set, seg.dataset.v, seg); return; }
  const tog = t.closest('.tog');
  if (tog) { const on = tog.getAttribute('aria-checked') !== 'true', k = tog.dataset.set; tog.setAttribute('aria-checked', on); if (k) setting(k, k === 'motion' ? (on ? 'full' : 'reduced') : on ? 'on' : 'off', tog); return; }
  const chk = t.closest('.chk'); if (chk) return chk.setAttribute('aria-checked', chk.getAttribute('aria-checked') === 'true' ? 'false' : 'true');
  const rad = t.closest('.rad'); if (rad) return $$('.rad', rad.closest('[role="radiogroup"]')).forEach(r => r.setAttribute('aria-checked', r === rad));
  const chip = t.closest('[data-chips] .chip'); if (chip) return chip.classList.toggle('is-on');
  const disc = t.closest('[data-disc]'); if (disc) { const open = disc.getAttribute('aria-expanded') !== 'true'; disc.setAttribute('aria-expanded', open); const body = disc.nextElementSibling; body.hidden = !open; if (open && !reduced()) [...body.children].forEach((r, i) => r.animate([{ opacity: 0, transform: 'translateY(-4px)' }, { opacity: 1, transform: 'none' }], { duration: 180, delay: i * 30, easing: OUT, fill: 'backwards' })); return; }
  const opener = t.closest('[data-open]'); if (opener) return Layer.open(opener.dataset.open, opener);
  if (t.closest('[data-close]')) return Layer.close();
  const pane = t.closest('[data-pane]'); if (pane) return Pane.toggle($('#' + pane.dataset.pane), pane);
  const trig = t.closest('[data-pop]');
  if (trig) { if (Pop.cur?.trigger === trig) Pop.close(); else Pop.open($('#' + trig.dataset.pop), trig.getBoundingClientRect(), trig); return; }
  if (t.closest('.pop .mi')) { const pop = Pop.cur?.pop; return setTimeout(() => Pop.cur?.pop === pop && Pop.close()); }
  const stp = t.closest('.step button');
  if (stp) { const f = stp.closest('[data-num]'), inp = $('input', f), s = +f.dataset.step, dec = (f.dataset.step.split('.')[1] || '').length; const dir = stp === stp.parentElement.firstElementChild ? -1 : 1; inp.value = Math.min(+f.dataset.max, Math.max(+f.dataset.min, (+inp.value || 0) + dir * s)).toFixed(dec); return; }
});
const otpCell = (e, d) => { const o = e.target.closest?.('[data-otp]'), cells = o ? $$('input', o) : []; return cells[cells.indexOf(e.target) + d]; };
document.addEventListener('input', e => {
  if (e.target.matches('.composer textarea')) grow(e.target);
  if (e.target.value) otpCell(e, 1)?.focus();
});
document.addEventListener('paste', e => {
  const o = e.target.closest?.('[data-otp]'); if (!o) return;
  e.preventDefault(); const cells = $$('input', o);
  [...e.clipboardData.getData('text').replace(/\D/g, '')].slice(0, cells.length).forEach((ch, i) => cells[i].value = ch);
});
document.addEventListener('keydown', e => {
  if (e.key === 'Backspace' && !e.target.value) otpCell(e, -1)?.focus();
  if (e.key === 'Escape' && (Pop.cur || Layer.cur)) {
    e.preventDefault();
    if (Pop.cur) { const tr = Pop.cur.trigger; Pop.close(); tr?.focus(); } else Layer.close();
    return;
  }
  if (Pop.cur && !Pop.cur.pop.hasAttribute('data-nofocus') && (e.key === 'ArrowDown' || e.key === 'ArrowUp')) {
    e.preventDefault();
    const items = $$('.mi:not([aria-disabled="true"]),.lr', Pop.cur.pop).filter(el => !el.hidden), i = items.indexOf(document.activeElement);
    items[(i + (e.key === 'ArrowDown' ? 1 : -1) + items.length) % items.length]?.focus();
  }
});
addEventListener('scroll', () => Pop.close(true), { passive: true });
addEventListener('resize', () => { Pop.close(true); placeAll(); dew(); });

/* ── Boot: the OS motion preference, then ?theme= ?mode= ?motion= ── */
{
  const params = new URLSearchParams(location.search);
  if (matchMedia('(prefers-reduced-motion: reduce)').matches) root.dataset.motion = 'reduced';
  hydrate(); sliders(); dew();
  for (const k of ['theme', 'mode', 'motion']) setting(k, params.get(k) || root.dataset[k]);
  placeAll();
  document.fonts?.ready.then(() => { placeAll(); dew(); });
}

window.Aptos = { $, $$, root, reduced, chromium, cssv, OUT, pace, I, hydrate, place, placeAll, ripple, Pour, Pop, Layer, Pane, toast, sliders, dew, setting, grow };
})();
