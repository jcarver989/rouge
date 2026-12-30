export async function start(url, input, backends, warmup, profile, deliver) {
  const output = input.cloneNode(false);
  output.style.pointerEvents = 'none';
  output.setAttribute('aria-hidden', 'true');
  const canvas = output.transferControlToOffscreen();
  const worker = new Worker(url, { type: 'module', name: 'Rouge compositor' });
  let timeout;
  try {
    const epoch = performance.timeOrigin + performance.now();
    const limit = await new Promise((resolve, reject) => {
      timeout = setTimeout(() => reject(new Error('Compositor startup timed out')), 15000);
      worker.onerror = worker.onmessageerror = reject;
      worker.onmessage = ({ data }) => (typeof data === 'number' ? resolve(data) : reject(data));
      worker.postMessage({ canvas, backends, warmup, epoch, profile }, [canvas, warmup.buffer]);
    });
    worker.onerror = worker.onmessageerror = () => deliver(null);
    worker.onmessage = ({ data }) => deliver(data);
    const layer = document.createElement('div');
    layer.style.display = 'contents';
    layer.style.setProperty('--rouge-page-opacity', '1');
    input.after(layer, output);
    return {
      limit,
      layer,
      send(bytes) {
        worker.postMessage(bytes, [bytes.buffer]);
      },
      stop() {
        worker.terminate();
        output.remove();
        layer.style.removeProperty('--rouge-page-opacity');
      },
    };
  } catch (error) {
    worker.terminate();
    throw error;
  } finally {
    clearTimeout(timeout);
  }
}
