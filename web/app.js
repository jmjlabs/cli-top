import init, { render_simulated_top } from "./pkg/cli_top.js";

const statusEl = document.getElementById("wasmStatus");
const terminalEl = document.getElementById("terminalOut");
const sortEl = document.getElementById("sortSel");
const limitEl = document.getElementById("limitInput");
const tickBadge = document.getElementById("tickBadge");
const toggleBtn = document.getElementById("toggleBtn");
const mCpu = document.getElementById("mCpu");
const mMem = document.getElementById("mMem");
const mShown = document.getElementById("mShown");

let ready = false;
let running = true;
let tick = 0;

function render() {
  if (!ready) return;
  const res = JSON.parse(render_simulated_top(sortEl.value, Number(limitEl.value) || 8, tick));
  tickBadge.textContent = `tick #${tick}`;
  mCpu.textContent = `${res.cpu}%`;
  mMem.textContent = `${res.used_mib} MiB`;
  mShown.textContent = String(res.shown);
  terminalEl.textContent = res.table;
}

toggleBtn.addEventListener("click", () => {
  running = !running;
  toggleBtn.textContent = running ? "Pause Refresh" : "Resume Refresh";
});
document.getElementById("stepBtn").addEventListener("click", () => {
  tick += 1;
  render();
});
sortEl.addEventListener("change", render);
limitEl.addEventListener("change", render);

setInterval(() => {
  if (ready && running) {
    tick += 1;
    render();
  }
}, 1000);

init().then(() => {
  ready = true;
  statusEl.textContent = "Rust WASM Ready";
  statusEl.classList.add("ready");
  render();
}).catch((err) => {
  statusEl.textContent = "WASM Load Error";
  terminalEl.textContent = String(err);
});
