// The HD pack: a folder or a zip with `textures/`, `flats/`, `sprites/`, `models/`, `weapons/` and `props/`.
// The files stay where they are. One is read when the game asks for it, which it does in the middle of a frame.

const FOLDERS = new Set(['textures', 'flats', 'sprites', 'models', 'weapons', 'props']);

export class Pack {
  folders = new Map(); // folder → name → Blob
  size = 0;

  /** `path` is kept if it ends in one of the folders and a name. */
  add(path, blob) {
    const parts = path.split('/');
    const name = parts.pop(), folder = parts.pop();
    if (!name || !FOLDERS.has(folder)) return;
    if (!this.folders.has(folder)) this.folders.set(folder, new Map());
    this.folders.get(folder).set(name, blob);
    this.size += 1;
  }

  names(folder) {
    return [...(this.folders.get(folder)?.keys() ?? [])];
  }

  read(folder, name) {
    const blob = this.folders.get(folder)?.get(name);
    if (!blob) return undefined;
    // only a synchronous request can give the bytes at once, and on this thread only as text
    const url = URL.createObjectURL(blob);
    try {
      const request = new XMLHttpRequest();
      request.open('GET', url, false);
      request.overrideMimeType('text/plain; charset=x-user-defined');
      request.send();
      const text = request.responseText;
      const bytes = new Uint8Array(text.length);
      for (let i = 0; i < text.length; i++) bytes[i] = text.charCodeAt(i) & 0xff;
      return bytes;
    } catch (err) {
      console.error(`${folder}/${name}: ${err}`);
      return undefined;
    } finally {
      URL.revokeObjectURL(url);
    }
  }
}

/** Adds the files of a zip to the pack. */
export async function addZip(pack, zip, progress) {
  const view = async (from, to) => new DataView(await zip.slice(from, to).arrayBuffer());
  // the directory is found from the end of the file, after which a comment may follow
  const tailStart = Math.max(0, zip.size - 22 - 0xffff);
  const tail = await view(tailStart, zip.size);
  let end = tail.byteLength - 22;
  while (end >= 0 && tail.getUint32(end, true) !== 0x06054b50) end--;
  if (end < 0) throw new Error(`${zip.name} is not a zip file`);
  const count = tail.getUint16(end + 10, true);
  const length = tail.getUint32(end + 12, true);
  const start = tail.getUint32(end + 16, true);
  if (count === 0xffff || start === 0xffffffff) throw new Error('zip files over 4 GB are not supported');
  const directory = await view(start, start + length);
  let at = 0;
  for (let i = 0; i < count; i++) {
    const method = directory.getUint16(at + 10, true);
    const packed = directory.getUint32(at + 20, true);
    const nameLength = directory.getUint16(at + 28, true);
    const skip = directory.getUint16(at + 30, true) + directory.getUint16(at + 32, true);
    const header = directory.getUint32(at + 42, true);
    const name = new TextDecoder().decode(new Uint8Array(directory.buffer, at + 46, nameLength));
    at += 46 + nameLength + skip;
    const parts = name.split('/');
    if (name.endsWith('/') || !FOLDERS.has(parts[parts.length - 2])) continue;
    const local = await view(header, header + 30);
    const data = header + 30 + local.getUint16(26, true) + local.getUint16(28, true);
    let blob = zip.slice(data, data + packed);
    if (method === 8) {
      blob = await new Response(blob.stream().pipeThrough(new DecompressionStream('deflate-raw'))).blob();
    } else if (method !== 0) {
      throw new Error(`${name}: unknown compression`);
    }
    pack.add(name, blob);
    if (i % 20 === 0) progress(`Reading the HD pack… ${Math.round((100 * i) / count)} %`);
  }
}

/** Adds what was dropped to `files`, as pairs of path and file, going into folders. */
export async function walk(entry, path, files) {
  if (entry.isFile) {
    files.push([path, await new Promise((ok, fail) => entry.file(ok, fail))]);
    return;
  }
  const reader = entry.createReader();
  for (;;) {
    // a folder is listed in parts
    const part = await new Promise((ok, fail) => reader.readEntries(ok, fail));
    if (!part.length) return;
    for (const child of part) await walk(child, `${path}/${child.name}`, files);
  }
}
