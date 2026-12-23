import init, { Compositor } from './rouge_compositor.js';

const FRAME_MS = 16;

self.onmessage = ({ data }) => start(data);
self.onunhandledrejection = fail;

async function start({ canvas, backends, warmup, epoch, profile }) {
  if (!self.requestAnimationFrame) throw new Error('No worker animation clock');
  canvas.addEventListener('webglcontextlost', fail);
  await init();
  const compositor = await Compositor.open(canvas, backends, warmup);
  const loop = new FrameLoop(compositor, epoch, profile);
  self.onmessage = ({ data }) => loop.receive(data);
  postMessage(compositor.limit());
}

function fail(event) {
  postMessage(String(event.reason ?? event.type));
  self.close();
}

class FrameLoop {
  #compositor;
  #origin;
  #profile;
  #frame;
  #timer;

  constructor(compositor, epoch, profile) {
    this.#compositor = compositor;
    this.#origin = performance.timeOrigin - epoch;
    this.#profile = profile;
  }

  receive(commit) {
    clearTimeout(this.#timer);
    this.#compositor.receive(commit);
    if (this.#frame === undefined) this.#draw();
  }

  #draw() {
    this.#frame = undefined;
    const start = performance.now();
    const now = (this.#origin + start) / 1000;
    this.#composite(start, now);
    this.#sleep(now);
  }

  #composite(start, now) {
    const presented = this.#compositor.frame(now);
    if (this.#profile && presented) performance.measure('rouge:composite', { start });
    if (presented?.length) postMessage(presented, [presented.buffer]);
  }

  #sleep(now) {
    const wake = this.#compositor.next_wake(now);
    if (wake === undefined) return;
    const delay = (wake - now) * 1000 - FRAME_MS;
    if (delay > 0) this.#timer = setTimeout(() => this.#schedule(), delay);
    else this.#schedule();
  }

  #schedule() {
    this.#frame ??= requestAnimationFrame(() => this.#draw());
  }
}
