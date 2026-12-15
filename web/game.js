// SPDX-FileCopyrightText: 2026 Kevin Colyer
// SPDX-License-Identifier: GPL-3.0-or-later

// Runs the game: draws its picture, and passes it keys, gamepads and touches.

const SCORES = 'tractor-parade-scores';
/// Widest picture drawn; on a bigger screen the browser doubles the pixels.
const WIDEST = 2000;

const stage = document.getElementById('stage');
const canvas = document.getElementById('screen');
const message = document.getElementById('message');
const context = canvas.getContext('2d', { alpha: false });

let game;
let audio;
let sid;

function fail(error) {
  console.error(error);
  message.textContent = 'Sorry, the game could not run in this browser.';
  message.hidden = false;
}

// --- Memory shared with the game

const bytes = (at, length) => new Uint8Array(game.memory.buffer, at, length);
const read = (at, length) => new TextDecoder().decode(bytes(at, length));

/** Put text where the game looks for it, and return its length. */
function give(text) {
  const encoded = new TextEncoder().encode(text).subarray(0, game.text_room());
  bytes(game.text_buffer(), encoded.length).set(encoded);
  return encoded.length;
}

const page = {
  now: () => Date.now(),
  save(at, length) {
    try {
      localStorage.setItem(SCORES, read(at, length));
    } catch (error) {
      console.warn('Scores not saved:', error);
    }
  },
  sound(at, length) {
    if (sid && audio.state === 'running') sid.port.postMessage(bytes(at, length).slice());
  },
  report: (at, length) => console.error(read(at, length)),
};

function savedScores() {
  try {
    return localStorage.getItem(SCORES) ?? '';
  } catch {
    return '';
  }
}

// --- Sound, which browsers allow only once a key or button has been pressed

async function openSound(program) {
  // Browsers offer worklets only to pages served over https (or localhost).
  if (!window.AudioWorkletNode || !window.isSecureContext) return;
  audio = new AudioContext({ latencyHint: 'interactive' });
  await audio.audioWorklet.addModule('audio.js');
  sid = new AudioWorkletNode(audio, 'sid', {
    numberOfInputs: 0,
    outputChannelCount: [2],
    processorOptions: { program },
  });
  sid.connect(audio.destination);
}

function wakeSound() {
  if (audio?.state !== 'running' && !document.hidden) audio?.resume().catch(() => {});
}

// --- Keys and touches

const press = (code, down) => game?.key(give(code), down);

addEventListener('keydown', (event) => {
  wakeSound();
  // Leave the browser its own shortcuts.
  if (event.ctrlKey || event.metaKey || event.altKey) return;
  // A focused button keeps the keys that work it.
  if (event.target.closest?.('button') && ['Enter', 'Space', 'Tab'].includes(event.code)) return;
  if (event.repeat || press(event.code, true)) event.preventDefault();
});
addEventListener('keyup', (event) => press(event.code, false));
addEventListener('pointerdown', wakeSound);
addEventListener('pointerup', wakeSound);
addEventListener('blur', () => game?.release_keys());
document.addEventListener('visibilitychange', () => {
  game?.release_keys();
  if (document.hidden) audio?.suspend();
  else wakeSound();
});

for (const button of document.querySelectorAll('[data-key]')) {
  const set = (down) => (event) => {
    event.preventDefault();
    press(button.dataset.key, down);
  };
  button.addEventListener('pointerdown', set(true));
  for (const end of ['pointerup', 'pointercancel', 'lostpointercapture']) {
    button.addEventListener(end, set(false));
  }
  button.addEventListener('contextmenu', (event) => event.preventDefault());
}

const fullscreen = document.getElementById('fullscreen');
fullscreen.hidden = !document.fullscreenEnabled;
fullscreen.addEventListener('click', () => {
  // Give the keys back to the game.
  fullscreen.blur();
  stage.requestFullscreen().catch(console.warn);
});

// --- Gamepads, all merged into one

let buttonsWere = 0;

function readPads() {
  let held = 0;
  let buttons = 0;
  for (const pad of navigator.getGamepads?.() ?? []) {
    if (!pad?.connected) continue;
    const down = (n) => pad.buttons[n]?.pressed;
    const [x = 0, y = 0] = pad.axes;
    const bits = (list) => list.reduce((sum, on, bit) => sum | (on ? 1 << bit : 0), 0);
    held |= bits([
      y < -0.5 || down(12),
      y > 0.5 || down(13),
      x < -0.5 || down(14),
      x > 0.5 || down(15),
      down(0) || down(1) || down(5) || down(7),
    ]);
    buttons |= bits([down(9), down(8), down(0), down(2)]);
  }
  game.pad(held, buttons & ~buttonsWere);
  buttonsWere = buttons;
}

// --- The picture

function fitCanvas() {
  const { width, height } = stage.getBoundingClientRect();
  let scale = devicePixelRatio;
  while (width * scale > WIDEST) scale /= 2;
  const [w, h] = [width, height].map((n) => Math.max(1, Math.round(n * scale)));
  if (canvas.width !== w || canvas.height !== h) {
    canvas.width = w;
    canvas.height = h;
  }
}

let last;

function draw(now) {
  try {
    readPads();
    fitCanvas();
    const { width, height } = canvas;
    const at = game.frame(now - (last ?? now), width, height);
    last = now;
    const pixels = new Uint8ClampedArray(game.memory.buffer, at, width * height * 4);
    context.putImageData(new ImageData(pixels, width, height), 0, 0);
  } catch (error) {
    fail(error);
    return;
  }
  requestAnimationFrame(draw);
}

async function begin() {
  const response = await fetch('tractor-parade.wasm');
  if (!response.ok) throw new Error(`tractor-parade.wasm: ${response.status}`);
  const program = await response.arrayBuffer();
  const { instance } = await WebAssembly.instantiate(program, { page });
  game = instance.exports;
  game.start(give(savedScores()));
  message.hidden = true;
  requestAnimationFrame(draw);
  // The game plays on, silently, if there can be no sound.
  openSound(program).catch((error) => console.warn('No sound:', error));
}

begin().catch(fail);
