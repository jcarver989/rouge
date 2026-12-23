const channels = new WeakMap();

export function disconnect(frame) {
  const channel = channels.get(frame);
  channel?.controller.abort();
  channel?.port?.close();
  channels.delete(frame);
}

export function post(frame, text) {
  channels.get(frame)?.port?.postMessage(text);
}

export function sandbox(frame, html, script) {
  if (!html) return html;
  const ticket = crypto.getRandomValues(new Uint32Array(4)).join('-');
  const channel = { controller: new AbortController(), port: null };
  channels.set(frame, channel);
  const { signal } = channel.controller;
  const connect = (event) => {
    if (event.source !== frame.contentWindow || event.origin !== 'null' || event.data !== ticket || !event.ports[0]) return;
    window.removeEventListener('message', connect);
    frame.addEventListener('load', () => disconnect(frame), { signal, once: true });
    channel.port = event.ports[0];
    channel.port.onmessage = ({ data }) => {
      if (!signal.aborted && typeof data === 'string') frame.dispatchEvent(new MessageEvent('message', { data }));
    };
  };
  window.addEventListener('message', connect, { signal });

  const bootstrap = `<script>(() => {
    document.currentScript.remove();
    const { port1, port2 } = new MessageChannel();
    const rouge = { post: port1.postMessage.bind(port1), onmessage: null };
    port1.onmessage = ({ data }) => rouge.onmessage?.(data);
    addEventListener('load', parent.postMessage.bind(parent, '${ticket}', '*', [port2]), { once: true });
    ${script}
  })();</script>`;
  return html.replace(/^(?:\s*<!doctype[^>]*>)?/i, prefix => prefix + bootstrap);
}
