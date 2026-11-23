// The engine worker: loads {{px}}-engine-web, opens the browser's GPU, then answers the page's
// requests ({id, request, spec}) one at a time with {id, result} or {id, error}. Built next to its
// module by app/{{px}}-app-web/build.sh.
import init, { start, {% if gpu %}gpu_lost, {% endif %}pipeline_order } from "./{{px}}_engine_web.js";

await init();
let ready = start().then(
  () => null,
  (e) => String(e),
);

self.onmessage = async (e) => {
  const { id, request, spec } = e.data;
  const failed = await ready;
  try {
{%- if gpu %}
    if (failed) throw new Error(`the engine has no GPU: ${failed}`);
    const lost = gpu_lost();
    if (lost) throw new Error(`the browser took its GPU back: ${lost}`);
{%- else %}
    if (failed) throw new Error(`the engine did not start: ${failed}`);
{%- endif %}
    switch (request) {
      case "pipeline_order":
        self.postMessage({ id, result: pipeline_order(spec) });
        break;
      default:
        throw new Error(`unknown request ${request}`);
    }
  } catch (error) {
    self.postMessage({ id, error: String(error) });
  }
};
