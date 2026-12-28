import init, { Game } from './pkg/doom_wasm.js';
import { Pack, addZip, walk } from './pack.js';

const $ = (id) => document.getElementById(id);
const canvas = $('screen');
const msg = $('msg');
const query = new URLSearchParams(location.search);
const ready = init();

let wad = null;   // Uint8Array
let pack = null;  // Pack
let busy = 0;
let playing = false;

const update = () => { $('play').disabled = !wad || busy > 0; };

async function setWad(file) {
  const bytes = new Uint8Array(await file.arrayBuffer());
  if (String.fromCharCode(...bytes.subarray(0, 4)) !== 'IWAD') {
    throw new Error(`${file.name} is not a game WAD (IWAD)`);
  }
  wad = bytes;
  $('wad-name').textContent = file.name;
}

/** `source` fills a new pack. */
async function setPack(name, source) {
  const next = new Pack();
  await source(next, (text) => { $('pack-name').textContent = text; });
  if (!next.size) {
    $('pack-name').textContent = pack ? 'kept the earlier one' : 'optional';
    throw new Error(`${name} has no textures/, flats/, sprites/, models/ or weapons/ folder`);
  }
  pack = next;
  $('pack-name').textContent = `${name}: ${next.size} files`;
}

async function load(job) {
  busy++;
  update();
  msg.textContent = '';
  try {
    await job();
  } catch (err) {
    msg.textContent = err.message ?? String(err);
  } finally {
    busy--;
    update();
  }
}

/** Takes files by their kind: a WAD, a zip, or the files of a folder with their paths. */
function take(files) {
  const inFolders = files.filter(([path]) => path.includes('/'));
  for (const [path, file] of files) {
    if (path.includes('/')) continue;
    if (/\.wad$/i.test(path)) load(() => setWad(file));
    else if (/\.zip$/i.test(path)) load(() => setPack(path, (next, progress) => addZip(next, file, progress)));
    else msg.textContent = `${path}: neither a WAD nor a zip`;
  }
  if (inFolders.length) {
    const name = inFolders[0][0].split('/')[0];
    load(() => setPack(name, (next) => inFolders.forEach(([path, file]) => next.add(path, file))));
  }
}

for (const [button, input] of [['pick-wad', 'wad'], ['pick-zip', 'zip'], ['pick-folder', 'folder']]) {
  $(button).addEventListener('click', () => $(input).click());
  $(input).addEventListener('change', (e) => {
    take([...e.target.files].map((file) => [file.webkitRelativePath || file.name, file]));
    e.target.value = '';
  });
}

// without this the browser opens what is dropped
addEventListener('dragover', (e) => { e.preventDefault(); if (!playing) document.body.classList.add('over'); });
addEventListener('dragleave', (e) => { if (!e.relatedTarget) document.body.classList.remove('over'); });
addEventListener('drop', async (e) => {
  e.preventDefault();
  document.body.classList.remove('over');
  if (playing) return;
  // the entries are gone after the first `await`
  const entries = [...e.dataTransfer.items].map((item) => item.webkitGetAsEntry()).filter(Boolean);
  await load(async () => {
    const files = [];
    for (const entry of entries) await walk(entry, entry.name, files);
    take(files);
  });
});

async function play() {
  const audio = new AudioContext();
  const gl = canvas.getContext('webgl2', { alpha: false, antialias: false });
  if (!gl) throw new Error('this browser has no WebGL2');
  if ($('full').checked) {
    // in fullscreen the keys of the browser, such as Ctrl+W, can belong to the game
    await document.documentElement.requestFullscreen().then(() => navigator.keyboard?.lock?.()).catch(() => {});
  }
  await ready;
  const size = () => {
    const width = Math.round(canvas.clientWidth * devicePixelRatio);
    const height = Math.round(canvas.clientHeight * devicePixelRatio);
    if (width && (canvas.width !== width || canvas.height !== height)) {
      canvas.width = width;
      canvas.height = height;
    }
  };
  $('start').style.display = 'none';
  canvas.style.display = 'block';
  canvas.focus();
  playing = true;
  size();
  // the WAD is copied into the game
  const game = new Game(wad, audio.sampleRate, performance.now(), Number(query.get('scale')) || 1,
    gl, pack ?? undefined, $('third').checked);

  // sound: pull interleaved i16 stereo from the game
  const sound = game.sound();
  const node = audio.createScriptProcessor(1024, 0, 2);
  node.onaudioprocess = (e) => {
    const n = e.outputBuffer.length;
    const pcm = sound.render(n);
    const l = e.outputBuffer.getChannelData(0), r = e.outputBuffer.getChannelData(1);
    for (let i = 0; i < n; i++) { l[i] = pcm[2 * i] / 32768; r[i] = pcm[2 * i + 1] / 32768; }
  };
  node.connect(audio.destination);

  const held = new Set();
  const listeners = new AbortController();
  const on = (target, name, handler, options) =>
    target.addEventListener(name, handler, { ...options, signal: listeners.signal });
  const stop = (err) => {
    playing = false;
    listeners.abort();
    canvas.style.display = 'none';
    $('start').style.display = 'block';
    const quit = err.message === 'quit' || err === 'quit';
    msg.textContent = quit ? 'Reload the page to play again.' : `${err}\nReload the page to play again.`;
    $('play').disabled = true;
    if (document.fullscreenElement) document.exitFullscreen();
    // the quit sound is still to be heard
    setTimeout(() => node.disconnect(), quit ? 1500 : 0);
  };
  const guard = (handler) => (e) => { try { handler(e); } catch (err) { stop(err); } };

  on(window, 'keydown', guard((e) => {
    audio.resume();
    e.preventDefault();
    if (e.repeat) return;
    held.add(e.code);
    game.key(e.code, true);
  }));
  on(window, 'keyup', guard((e) => {
    e.preventDefault();
    held.delete(e.code);
    game.key(e.code, false);
  }));
  // a key that is let go elsewhere would stay down
  on(window, 'blur', guard(() => {
    held.forEach((code) => game.key(code, false));
    held.clear();
    [0, 2].forEach((button) => game.mouse_button(button, 0, 0, false, performance.now()));
  }));
  on(window, 'beforeunload', (e) => e.preventDefault());

  const at = (e) => [Math.round(e.offsetX * devicePixelRatio), Math.round(e.offsetY * devicePixelRatio)];
  // cancelling this one would take the mouse events away
  on(canvas, 'pointerdown', guard((e) => {
    audio.resume();
    canvas.focus();
    canvas.setPointerCapture(e.pointerId);
  }));
  on(canvas, 'mousedown', guard((e) => {
    e.preventDefault();
    game.mouse_button(e.button, ...at(e), true, performance.now());
  }));
  on(window, 'mouseup', guard((e) => game.mouse_button(e.button, 0, 0, false, performance.now())));
  on(canvas, 'mousemove', guard((e) => {
    const [x, y] = at(e);
    game.mouse_move(x, y, Math.round(e.movementX), Math.round(e.movementY), (e.buttons & 4) !== 0);
  }));
  on(canvas, 'wheel', guard((e) => { e.preventDefault(); game.wheel(-Math.sign(e.deltaY)); }), { passive: false });
  on(canvas, 'contextmenu', (e) => e.preventDefault());

  function loop(now) {
    if (!playing) return;
    try {
      size();
      game.frame(now, canvas.width, canvas.height);
      document.body.dataset.tic = game.gametic();
      requestAnimationFrame(loop);
    } catch (err) {
      stop(err);
    }
  }
  requestAnimationFrame(loop);
}

$('play').addEventListener('click', () => {
  $('play').disabled = true;
  play().catch((err) => {
    playing = false;
    canvas.style.display = 'none';
    $('start').style.display = 'block';
    msg.textContent = err.message ?? String(err);
  });
});
