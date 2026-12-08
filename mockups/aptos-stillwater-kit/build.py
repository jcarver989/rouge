from pathlib import Path
import json
import re

here = Path(__file__).resolve().parent
root = here.parent
gallery = root / 'aptos-water-gallery.html'
kit = (here / 'aptos.css').read_text()
water = (here / 'water.js').read_text()
app = (root / 'chat-app-astra.html').read_text()
app = app.replace('</head>', f'<style>{kit}\n{(here / "astra.css").read_text()}</style><script>{water}</script></head>')
app = app.replace('aptos-studio-fieldlight-v1', 'aptos-astra-stillwater-v1').replace('Fieldlight', 'Stillwater').replace('Edge light', 'Water intensity').replace('edge light in', 'water intensity in')
app = re.sub(r'function release\(el\)\{[^\n]+', 'function release(el){if(el&&!reduced())AptosWater.press(el,...pointFor(el),strength()/100)}', app)
app = re.sub(r'function drawFront\(opening\)\{.*?(?=function concealPop)', '', app, flags=re.S)
app = app.replace('drawFront(false);', '').replace('drawFront(true);', '').replace('stopFront()},180)', 'stopFront()},220)')
app = app.replace('Field<i>light</i>', 'Still<i>water</i>').replace('A 140 ms pulse of gold confirms the action.', 'A refractive wave stays inside the control and settles in 320 ms.').replace('Light follows the work. It gathers where you touch, travels with a change, and settles when the action is complete.', 'A matte surface carries the work. Water appears on contact, never behind the transcript.').replace('A menu unfolds in 180 ms.', 'A menu pours open in 220 ms.')
app = app.replace('const reduced=()=>deviceMotion.matches', 'let guideQuiet=false;const reduced=()=>guideQuiet||deviceMotion.matches')
app = app.replace("lightPrefs();themeApply(store.theme,store.mode);nav();", "document.addEventListener('aptos-appearance',e=>{const {theme,mode,quiet,solid}=e.detail;guideQuiet=quiet;root.dataset.solids=String(solid);lightPrefs();if(root.dataset.theme!==theme||root.dataset.mode!==mode)themeApply(theme,mode)});lightPrefs();themeApply(store.theme,store.mode);nav();")
app = app.replace("root.dataset.mode=m;store.theme=t;", "root.dataset.mode=m;if(document.readyState!=='loading'&&parent!==window)parent.postMessage({kind:'aptos-astra-appearance',theme:t,mode:m},'*');store.theme=t;")
app = app.replace('<form id="composer">','<form id="composer" data-material="sea-glass">').replace('<div class="pop-skin"','<div data-material="sea-glass" class="pop-skin"').replace('<button id="search"','<button data-material="silt" id="search"').replace('class="primary"','class="primary" data-material="mineral"').replace('class="send"','class="send" data-material="mineral"')
s = gallery.read_text()
for tag, ident, content in [('style','aptos-kit',kit),('script','aptos-water',water),('script','astra-source',json.dumps(app,ensure_ascii=False).replace('<','\\u003c'))]:
    pattern = rf'(<{tag} id="{ident}"[^>]*>).*?(</{tag}>)'
    s, n = re.subn(pattern, lambda m: m[1]+content+m[2], s, flags=re.S)
    if n != 1: raise ValueError(ident)
gallery.write_text(s)
