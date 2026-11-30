import { invoke } from "@tauri-apps/api/core";
import "./style.css";
import { listen } from "@tauri-apps/api/event";

type Status = { state: "idle" | "recording" | "paused" | "finalizing" | "error"; speed: number; output: string | null };
const $ = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;
const app = $("app");
app.innerHTML = `
<div class="app">
  <header class="topbar"><div class="brand"><span class="brand-mark">●</span><strong>LoLRecord</strong></div><div class="status" id="status"><i></i><span>Bereit</span></div></header>
  <main>
    <section class="record-card"><h1>Bildschirmaufnahme</h1><div class="timer" id="timer">00:00:00</div><div class="controls"><button class="primary" id="start">Aufnahme starten</button><button id="pause" disabled>Pause</button><button class="stop" id="stop" disabled>Stop</button></div></section>
    <section class="settings"><h2>Einstellungen</h2>
      <div class="field-row"><label for="fps">Bildrate</label><select id="fps"><option value="30">30 FPS</option><option value="60">60 FPS</option><option value="24">24 FPS</option><option value="15">15 FPS</option></select></div>
      <div class="field-row"><label for="camera">Webcam</label><select id="camera"><option value="">Keine Webcam</option></select></div>
      <div class="field-row"><label for="folder">Speicherort</label><div class="path-control"><input id="folder" value="" spellcheck="false"><button id="save-folder">Speichern</button></div></div>
      <div class="field-row"><label>Geschwindigkeit</label><div class="speed-grid" id="speeds"><button class="speed active" data-speed="1">1×</button><button class="speed" data-speed="2">2×</button><button class="speed" data-speed="4">4×</button><button class="speed" data-speed="8">8×</button><button class="speed" data-speed="16">16×</button></div></div>
      <p class="hint">Lokal als MP4 speichern · Alt+R: Start/Stop · Alt+P: Pause</p>
    </section>
    <div class="footer" id="ffmpeg-state">Prüfe Aufnahme-Komponente …</div>
  </main><div class="toast" id="toast"></div>
</div>`;
const statusEl = $("status"), timer = $("timer"), startBtn = $("start") as HTMLButtonElement, pauseBtn = $("pause") as HTMLButtonElement, stopBtn = $("stop") as HTMLButtonElement;
let state: Status = { state: "idle", speed: 1, output: null }, startedAt = 0, elapsed = 0, ticker: number | undefined, commandPending = false, statusPending = false, lastStatusPoll = 0;
const defaultFolder = "C:/Users/Public/Videos/LoLRecord";
const folderInput = $("folder") as HTMLInputElement;
folderInput.value = localStorage.getItem("lolrecord.folder") || defaultFolder;
($("fps") as HTMLSelectElement).value = localStorage.getItem("lolrecord.fps") || "30";
$("folder").setAttribute("placeholder", defaultFolder);
const toast = (message: string) => { const element = $("toast"); element.textContent = message; element.classList.add("show"); setTimeout(() => element.classList.remove("show"), 3600); };

function render() {
  const running = state.state === "recording", paused = state.state === "paused", failed = state.state === "error";
  statusEl.className = "status-pill " + (running ? "recording" : paused ? "paused" : failed ? "error" : "");
  statusEl.querySelector("span")!.textContent = running ? "Aufnahme läuft" : paused ? "Pausiert" : state.state === "finalizing" ? "Wird exportiert" : failed ? "Fehler – Wiederherstellung möglich" : "Bereit";
  startBtn.disabled = commandPending || running || paused || state.state === "finalizing" || failed;
  pauseBtn.disabled = commandPending || !(running || paused);
  stopBtn.disabled = commandPending || !(running || paused || failed);
  pauseBtn.textContent = paused ? "▶" : "Ⅱ";
  $("live-dot").classList.toggle("on", running);
  document.querySelectorAll<HTMLButtonElement>(".speed").forEach(button => {
    button.classList.toggle("active", Number(button.dataset.speed) === state.speed);
    button.disabled = commandPending || state.state === "finalizing" || failed;
  });
  $("speed-current").textContent = state.speed + "×";
}

function tick() {
  if (state.state === "recording") {
    const now = Date.now();
    timer.textContent = format(elapsed + (now - startedAt));
    if (!commandPending && now - lastStatusPoll >= 1000) {
      lastStatusPoll = now;
      void refresh();
    }
  }
}
function format(ms: number) {
  const seconds = Math.floor(ms / 1000);
  return [Math.floor(seconds / 3600), Math.floor(seconds / 60) % 60, seconds % 60].map(value => String(value).padStart(2, "0")).join(":");
}
async function refresh() {
  if (statusPending) return;
  statusPending = true;
  try {
    const previousState = state.state;
    const nextState = await invoke<Status>("recording_status");
    if (previousState === "recording" && nextState.state !== "recording" && startedAt !== 0) {
      elapsed += Date.now() - startedAt;
      startedAt = 0;
      timer.textContent = format(elapsed);
      endTicker();
      if (nextState.state === "error") toast("FFmpeg wurde unerwartet beendet. Die Aufnahme kann möglicherweise noch teilweise gerettet werden.");
    }
    state = nextState;
    render();
  } catch (error) {
    toast("Aufnahmestatus konnte nicht gelesen werden: " + String(error));
  } finally {
    statusPending = false;
  }
}
function beginTicker() {
  if (ticker !== undefined) window.clearInterval(ticker);
  ticker = window.setInterval(tick, 250);
}
function endTicker() {
  if (ticker !== undefined) window.clearInterval(ticker);
  ticker = undefined;
}

startBtn.onclick = async () => {
  if (commandPending) return;
  commandPending = true; render();
  try {
    const folder = folderInput.value.trim() || defaultFolder;
    localStorage.setItem("lolrecord.folder", folder);
    localStorage.setItem("lolrecord.fps", ($("fps") as HTMLSelectElement).value);
    const output = await invoke<string>("start_recording", {
      outputDir: folder,
      fps: Number(($("fps") as HTMLSelectElement).value),
      cameraDevice: ($("camera") as HTMLSelectElement).value || null
    });
    state = { state: "recording", speed: 1, output };
    startedAt = Date.now(); elapsed = 0; lastStatusPoll = startedAt; timer.textContent = "00:00:00"; beginTicker();
    toast("Aufnahme gestartet.");
  } catch (error) {
    await refresh();
    toast(String(error));
  } finally {
    commandPending = false; render();
  }
};

pauseBtn.onclick = async () => {
  if (commandPending || !(state.state === "recording" || state.state === "paused")) return;
  commandPending = true; render();
  try {
    if (state.state === "recording") {
      await invoke("pause_recording");
      elapsed += Date.now() - startedAt; startedAt = 0;
      state.state = "paused"; timer.textContent = format(elapsed);
    } else {
      await invoke("resume_recording");
      startedAt = Date.now(); lastStatusPoll = startedAt; state.state = "recording"; beginTicker();
    }
  } catch (error) {
    if (state.state === "recording") { endTicker(); elapsed += Date.now() - startedAt; startedAt = 0; }
    await refresh();
    toast(String(error));
  } finally {
    commandPending = false; render();
  }
};

stopBtn.onclick = async () => {
  if (commandPending || !(state.state === "recording" || state.state === "paused" || state.state === "error")) return;
  commandPending = true;
  const finalElapsed = elapsed + (state.state === "recording" ? Date.now() - startedAt : 0);
  state.state = "finalizing"; render();
  endTicker();
  try {
    const path = await invoke<string>("stop_recording");
    state = { state: "idle", speed: 1, output: null };
    timer.textContent = format(finalElapsed); startedAt = 0; elapsed = 0;
    toast("MP4 gespeichert: " + path);
  } catch (error) {
    startedAt = 0; elapsed = finalElapsed; timer.textContent = format(elapsed);
    await refresh();
    toast(String(error) + " – Temporäre Aufnahmedaten wurden, soweit möglich, beibehalten.");
  } finally {
    commandPending = false; render();
  }
};

$("speeds").addEventListener("click", async event => {
  const button = (event.target as HTMLElement).closest<HTMLButtonElement>("button[data-speed]");
  if (!button || commandPending) return;
  const speed = Number(button.dataset.speed);
  commandPending = true; render();
  try {
    await invoke("set_recording_speed", { speed });
    state.speed = speed;
  } catch (error) {
    await refresh();
    toast(String(error));
  } finally {
    commandPending = false; render();
  }
});

$("save-folder").onclick = () => {
  localStorage.setItem("lolrecord.folder", folderInput.value.trim() || defaultFolder);
  toast("Ausgabeordner gespeichert.");
};

invoke<string>("check_ffmpeg").then(value => $("ffmpeg-state").textContent = value).catch(error => $("ffmpeg-state").textContent = String(error));
invoke<string[]>("list_video_devices").then(devices => {
  const select = $("camera") as HTMLSelectElement;
  for (const name of devices) {
    const option = document.createElement("option"); option.value = name; option.textContent = name; select.append(option);
  }
  const saved = localStorage.getItem("lolrecord.camera");
  if (saved && devices.includes(saved)) select.value = saved;
}).catch(() => {});
$("camera").addEventListener("change", () => localStorage.setItem("lolrecord.camera", ($("camera") as HTMLSelectElement).value));

refresh();
listen<string>("global-hotkey", ({ payload }) => {
  if (commandPending) return;
  if (payload === "toggle") {
    if (state.state === "idle") startBtn.click();
    else if (state.state !== "finalizing") stopBtn.click();
  }
  if (payload === "pause" && !pauseBtn.disabled) pauseBtn.click();
}).catch(error => console.error("Hotkeys konnten nicht registriert werden:", error));
