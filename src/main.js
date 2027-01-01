// Sidera Música — processo principal (Electron)
// Biblioteca única a partir de várias fontes: pastas/HDs, pendrives/HDs externos
// (detectados sozinhos) e PCs da rede (Samba ou SSH, montados via GVFS/gio).
const { app, BrowserWindow, ipcMain, dialog, Tray, Menu, Notification, nativeImage, session, shell } = require('electron');
const path = require('path');
const fs = require('fs');
const os = require('os');
const crypto = require('crypto');
const { execFile, spawn } = require('child_process');
const { pathToFileURL } = require('url');

app.setName('Sidera Música');
// O MPRIS do Chromium não manda a capa; o app usa o próprio (src/mpris.js).
app.commandLine.appendSwitch('disable-features', 'HardwareMediaKeyHandling,MediaSessionService');
app.commandLine.appendSwitch('autoplay-policy', 'no-user-gesture-required');
const CACHE_VERSION = 2; // sobe quando a leitura das tags ganha campos novos
const CONFIG_DIR = path.join(app.getPath('appData'), 'sidera-musica');
const CACHE_DIR = path.join(process.env.XDG_CACHE_HOME || path.join(os.homedir(), '.cache'), 'sidera-musica');
const COVER_DIR = path.join(CACHE_DIR, 'capas');
const CONFIG_FILE = path.join(CONFIG_DIR, 'config.json');
const LIB_CACHE = path.join(CACHE_DIR, 'biblioteca.json');
const LYRICS_DIR = path.join(process.env.XDG_DATA_HOME || path.join(os.homedir(), '.local', 'share'), 'sidera-musica', 'letras');
const AUDIO_EXT = new Set(['.mp3', '.flac', '.ogg', '.oga', '.opus', '.m4a', '.aac', '.wav', '.webm']);
const USER = os.userInfo().username;
const REMOVABLE_ROOTS = [`/run/media/${USER}`, `/media/${USER}`];

fs.mkdirSync(CONFIG_DIR, { recursive: true });
fs.mkdirSync(COVER_DIR, { recursive: true });

// ---------- configuração ----------
const DEFAULT_CONFIG = {
  sources: [], // {id, type:'folder'|'network', name, path?, uri?, user?, domain?, proto?}
  firstRunDone: false,
  sidebarCollapsed: false,
  theme: { mode: 'sidera', accent: '#5b8cff', coverAccent: true },
  volume: 0.8,
  shuffle: false,
  repeat: 'off',
};
function loadConfig() {
  try { return { ...DEFAULT_CONFIG, ...JSON.parse(fs.readFileSync(CONFIG_FILE, 'utf8')) }; }
  catch { return { ...DEFAULT_CONFIG }; }
}
let config = loadConfig();
delete config.includeMusicFolder;
// fontes repetidas de versões antigas
config.sources = config.sources.filter((s, i, a) => a.findIndex((x) => x.id === s.id) === i);
// ---------- língua ----------
// language: 'sidera' (a escolhida no app Sidera, em ~/.config/sidera/idioma.conf), 'pt' ou um arquivo de src/idiomas.
const LINGUAS = [['pt', 'Português'], ...fs.readdirSync(path.join(__dirname, 'idiomas')).filter((f) => f.endsWith('.json')).sort().map((f) => { const c = f.slice(0, -5); return [c, JSON.parse(fs.readFileSync(path.join(__dirname, 'idiomas', f), 'utf8'))._nome || c]; })];
function escolherLingua() {
  let c = config.language || 'sidera';
  if (c === 'sidera') { try { c = (/^IDIOMA="?([\w-]+)"?\s*$/m.exec(fs.readFileSync(path.join(app.getPath('appData'), 'sidera', 'idioma.conf'), 'utf8')) || [])[1]; } catch { c = 'pt'; } }
  if (c === 'auto') c = (app.getLocale() || 'pt').split('-')[0];
  return LINGUAS.some(([x]) => x === c) ? c : 'pt';
}
const LINGUA = escolherLingua();
const TEXTOS = LINGUA === 'pt' ? {} : JSON.parse(fs.readFileSync(path.join(__dirname, 'idiomas', LINGUA + '.json'), 'utf8'));
const tr = require('./lingua').criar(TEXTOS);
ipcMain.on('lingua', (e) => { e.returnValue = { cod: LINGUA, textos: TEXTOS, linguas: LINGUAS, versao: app.getVersion() }; });
function saveConfig() { fs.writeFileSync(CONFIG_FILE, JSON.stringify(config, null, 2)); }

// Pastas de música padrão do usuário (em português ou inglês, conforme a instalação).
function musicCandidates() {
  const out = [];
  const add = (p) => { if (p && fs.existsSync(p) && !out.includes(p)) out.push(p); };
  try {
    const f = fs.readFileSync(path.join(os.homedir(), '.config', 'user-dirs.dirs'), 'utf8');
    const m = f.match(/XDG_MUSIC_DIR="([^"]+)"/);
    if (m) add(m[1].replace('$HOME', os.homedir()));
  } catch {}
  for (const n of ['Músicas', 'Música', 'Music']) add(path.join(os.homedir(), n));
  return out;
}

// Uma pasta já coberta por outra fonte (igual ou dentro dela) não é adicionada de novo.
function coveredBy(p) {
  const norm = (x) => path.resolve(x) + path.sep;
  return config.sources.find((s) => s.type === 'folder' && norm(p).startsWith(norm(s.path)));
}
function addFolderSource(p) {
  const c = coveredBy(p);
  if (c) return { ok: false, error: `Essa pasta já faz parte da fonte "${c.name}".` };
  // Se a nova pasta contém fontes antigas, elas viram parte dela.
  const inside = config.sources.filter((s) => s.type === 'folder' && (path.resolve(s.path) + path.sep).startsWith(path.resolve(p) + path.sep));
  config.sources = config.sources.filter((s) => !inside.includes(s));
  config.sources.push({ id: 'dir:' + shortHash(p), type: 'folder', name: path.basename(p) || p, path: p });
  saveConfig();
  return { ok: true, merged: inside.map((s) => s.name) };
}

// ---------- utilidades ----------
const run = (cmd, args, input) => new Promise((resolve) => {
  const p = spawn(cmd, args, { stdio: ['pipe', 'pipe', 'pipe'] });
  let out = '', err = '';
  p.stdout.on('data', (d) => (out += d));
  p.stderr.on('data', (d) => (err += d));
  p.on('error', (e) => resolve({ code: -1, out, err: String(e) }));
  p.on('close', (code) => resolve({ code, out, err }));
  if (input != null) p.stdin.end(input); else p.stdin.end();
  setTimeout(() => { try { p.kill(); } catch {} }, 30000);
});
const hasCmd = (c) => new Promise((r) => execFile('sh', ['-c', `command -v ${c}`], (e) => r(!e)));
const shortHash = (s) => crypto.createHash('sha1').update(s).digest('hex').slice(0, 16);

// ---------- fontes ----------
function removableDevices() {
  const out = [];
  for (const root of REMOVABLE_ROOTS) {
    let entries = [];
    try { entries = fs.readdirSync(root, { withFileTypes: true }); } catch { continue; }
    for (const e of entries) {
      if (!e.isDirectory()) continue;
      const p = path.join(root, e.name);
      out.push({ id: 'usb:' + p, type: 'removable', name: e.name, path: p, auto: true });
    }
  }
  return out;
}

function networkUri(s) {
  const host = s.host.replace(/^\w+:\/\//, '').replace(/\/+$/, '');
  const folder = (s.folder || '').replace(/^\/+/, '');
  if (s.proto === 'ssh') return `sftp://${s.user ? s.user + '@' : ''}${host}/${folder}`;
  return `smb://${host}/${folder}`;
}

async function secretGet(uri) {
  if (!(await hasCmd('secret-tool'))) return null;
  const r = await run('secret-tool', ['lookup', 'app', 'sidera-musica', 'uri', uri]);
  return r.code === 0 ? r.out : null;
}
async function secretSet(uri, password) {
  if (!(await hasCmd('secret-tool'))) return false;
  const r = await run('secret-tool', ['store', '--label', `Sidera Música: ${uri}`, 'app', 'sidera-musica', 'uri', uri], password);
  return r.code === 0;
}

// Monta (se preciso) e devolve o caminho local da pasta de rede via GVFS.
async function resolveNetwork(s, password) {
  const uri = networkUri(s);
  const info = async () => {
    const r = await run('gio', ['info', uri]);
    const m = r.out.match(/^local path:\s*(.+)$/m);
    return m ? m[1].trim() : null;
  };
  let local = await info();
  if (local && fs.existsSync(local)) return { ok: true, path: local };
  if (!(await hasCmd('gio'))) return { ok: false, error: 'O comando "gio" (GVFS) não foi encontrado no sistema.' };
  const mountRoot = s.proto === 'ssh' ? uri.replace(/^(sftp:\/\/[^/]+).*/, '$1/') : uri.replace(/^(smb:\/\/[^/]+\/[^/]+).*/, '$1');
  const pw = password ?? (await secretGet(uri)) ?? '';
  const answers = s.proto === 'ssh' ? `${pw}\n` : `${s.user || USER}\n${s.domain || 'WORKGROUP'}\n${pw}\n`;
  const r = await run('gio', ['mount', mountRoot], answers);
  local = await info();
  if (local && fs.existsSync(local)) return { ok: true, path: local };
  return { ok: false, error: (r.err || r.out || 'Não foi possível conectar.').trim().split('\n').pop() };
}

async function allSources() {
  const list = [];
  for (const s of config.sources) {
    if (s.type === 'folder') list.push({ ...s, available: fs.existsSync(s.path) });
    else if (s.type === 'network') {
      const r = await resolveNetwork(s);
      list.push({ ...s, uri: networkUri(s), path: r.ok ? r.path : null, available: r.ok, error: r.ok ? null : r.error });
    }
  }
  for (const d of removableDevices()) list.push({ ...d, available: true });
  return list;
}

// ---------- varredura ----------
let libCache = {};
try { libCache = JSON.parse(fs.readFileSync(LIB_CACHE, 'utf8')); } catch {}
let mm = null;
async function parseTrack(file, stat) {
  const key = file;
  const c = libCache[key];
  if (c && c.v === CACHE_VERSION && c.mtime === stat.mtimeMs && c.size === stat.size) return c.track;
  mm = mm || require('music-metadata');
  let common = {}, format = {};
  try {
    // Um arquivo estranho não pode travar a leitura: depois de 8 s, segue sem as tags dele.
    const meta = await Promise.race([
      mm.parseFile(file, { duration: false }),
      new Promise((_, rej) => setTimeout(() => rej(new Error('tempo esgotado')), 8000)),
    ]);
    common = meta.common; format = meta.format;
  } catch {}
  const base = path.basename(file, path.extname(file));
  const album = common.album || path.basename(path.dirname(file));
  const albumArtist = common.albumartist || common.artist || 'Artista desconhecido';
  let cover = null;
  const pic = common.picture && common.picture[0];
  // o nome do arquivo depende da própria imagem: trocar a capa de uma música não quebra a das outras
  const coverName = shortHash(albumArtist + '|' + album + '|' + (pic ? pic.data.length + ':' + shortHash(Buffer.from(pic.data.subarray(0, 4096)).toString('base64')) : '')) + (pic && /png/.test(pic.format) ? '.png' : '.jpg');
  const coverPath = path.join(COVER_DIR, coverName);
  if (pic) {
    if (!fs.existsSync(coverPath)) { try { fs.writeFileSync(coverPath, pic.data); } catch {} }
    cover = coverPath;
  } else {
    for (const n of ['cover.jpg', 'folder.jpg', 'Cover.jpg', 'Folder.jpg', 'cover.png', 'front.jpg', 'AlbumArt.jpg']) {
      const p = path.join(path.dirname(file), n);
      if (fs.existsSync(p)) { cover = p; break; }
    }
  }
  const track = {
    title: common.title || base,
    artist: common.artist || albumArtist,
    albumArtist,
    album,
    trackNo: (common.track && common.track.no) || 0,
    disc: (common.disk && common.disk.no) || 0,
    year: common.year || null,
    genre: (common.genre && common.genre[0]) || null,
    composer: (common.composer && common.composer[0]) || null,
    duration: format.duration || 0,
    cover,
  };
  const rg = {
    track: common.replaygain_track_gain && common.replaygain_track_gain.dB,
    album: common.replaygain_album_gain && common.replaygain_album_gain.dB,
    trackPeak: common.replaygain_track_peak && common.replaygain_track_peak.ratio,
    albumPeak: common.replaygain_album_peak && common.replaygain_album_peak.ratio,
  };
  if (rg.track != null || rg.album != null) track.rg = rg;
  libCache[key] = { v: CACHE_VERSION, mtime: stat.mtimeMs, size: stat.size, track };
  return track;
}

async function walk(dir, out, depth = 0) {
  if (depth > 12) return;
  let entries;
  try { entries = await fs.promises.readdir(dir, { withFileTypes: true }); } catch { return; }
  for (const e of entries) {
    if (e.name.startsWith('.')) continue;
    const p = path.join(dir, e.name);
    if (e.isDirectory()) await walk(p, out, depth + 1);
    else if (e.isFile() && AUDIO_EXT.has(path.extname(e.name).toLowerCase())) out.push(p);
  }
}

const PRIORITY = { folder: 0, removable: 1, network: 2 };
const norm = (s) => String(s || '').toLowerCase().normalize('NFD').replace(/[\u0300-\u036f]/g, '').replace(/[^a-z0-9]+/g, ' ').trim();

// Músicas repetidas: uma só, preferindo a cópia local.
function dedupe(tracks) {
  const best = new Map();
  for (const t of tracks) {
    const k = [norm(t.artist), norm(t.title), norm(t.album), Math.round(t.duration / 5)].join('|');
    const cur = best.get(k);
    if (!cur) best.set(k, { ...t, copies: 1, otherSources: [] });
    else if (PRIORITY[t.sourceType] < PRIORITY[cur.sourceType]) best.set(k, { ...t, copies: cur.copies + 1, otherSources: [...cur.otherSources, cur.sourceName] });
    else { cur.copies++; cur.otherSources.push(t.sourceName); }
  }
  return [...best.values()];
}
const saveLibCache = () => { try { fs.writeFileSync(LIB_CACHE, JSON.stringify(libCache)); } catch {} };

let scanGen = 0;
async function scanLibrary(win) {
  const gen = ++scanGen; // uma nova leitura (remover, adicionar, atualizar) cancela a anterior
  const live = () => gen === scanGen;
  const send = (ch, data) => { if (live() && win && !win.isDestroyed()) win.webContents.send(ch, data); };
  const sources = await allSources();
  const info = sources.map((s) => ({ ...s, count: null, scanning: !!(s.available && s.path) }));
  send('library:sources', info); // a tela de Fontes já mostra tudo antes da leitura
  const tracks = [];
  const seen = new Set(); // o mesmo arquivo nunca entra duas vezes
  for (const s of info) {
    if (!live()) return null;
    if (!s.scanning) continue;
    const found = [];
    await walk(s.path, found);
    const files = found.filter((f) => !seen.has(f));
    files.forEach((f) => seen.add(f));
    s.count = files.length;
    send('library:sources', info);
    let i = 0;
    for (const f of files) {
      if (!live()) return null;
      i++;
      let st; try { st = await fs.promises.stat(f); } catch { continue; }
      const t = await parseTrack(f, st);
      tracks.push({ ...t, id: shortHash(f), path: f, url: pathToFileURL(f).href, coverUrl: t.cover ? pathToFileURL(t.cover).href : null, sourceId: s.id, sourceName: s.name, sourceType: s.type, added: st.mtimeMs });
      if (i % 25 === 0 || i === files.length) send('library:progress', { sourceId: s.id, source: s.name, done: i, total: files.length });
      if (i % 400 === 0) { send('library:partial', dedupe(tracks)); saveLibCache(); }
    }
    s.scanning = false;
    send('library:sources', info);
    send('library:partial', dedupe(tracks));
  }
  saveLibCache();
  if (!live()) return null;
  return { tracks: dedupe(tracks), sources: info };
}

// ---------- tema do Sidera / Noctalia ----------
const NOCTALIA_COLORS = path.join(os.homedir(), '.config', 'noctalia', 'colors.json');
function readSystemTheme() {
  try {
    const c = JSON.parse(fs.readFileSync(NOCTALIA_COLORS, 'utf8'));
    const pick = (...k) => k.map((x) => c[x]).find((v) => typeof v === 'string' && /^#/.test(v));
    const t = {
      accent: pick('mPrimary', 'primary'),
      bg: pick('mSurface', 'surface', 'background'),
      panel: pick('mSurfaceVariant', 'surfaceVariant', 'surface_container'),
      text: pick('mOnSurface', 'onSurface', 'on_surface'),
      muted: pick('mOnSurfaceVariant', 'onSurfaceVariant'),
      line: pick('mOutline', 'outline'),
    };
    return t.accent ? t : null;
  } catch { return null; }
}

// ---------- janela ----------
let win;
let normalBounds = null;
function createWindow() {
  win = new BrowserWindow({
    width: 1280, height: 800, minWidth: 360, minHeight: 200,
    backgroundColor: '#070b18', title: 'Sidera Música',
    icon: path.join(__dirname, '..', 'build', 'icon.png'),
    autoHideMenuBar: true,
    webPreferences: { preload: path.join(__dirname, 'preload.js'), contextIsolation: true, sandbox: false },
  });
  win.setMenuBarVisibility(false);
  setupTray();
  win.on('close', (e) => {
    if (!quitting && tray && config.closeToTray !== false) { e.preventDefault(); win.hide(); }
  });
  // nomes das saídas de áudio (Configurações > Som) sem pedir microfone
  session.defaultSession.setPermissionCheckHandler((_wc, perm) => perm === 'media' || perm === 'speaker-selection');
  try {
    mpris = require('./mpris').start({
      onCommand: (cmd, arg) => { if (cmd === 'quit') return app.exit(0); if (win && !win.isDestroyed()) win.webContents.send('mpris:command', { cmd, arg }); },
      onRaise: () => { if (win) { win.show(); win.focus(); } },
    });
  } catch { mpris = null; }
  win.loadFile(path.join(__dirname, 'renderer', 'index.html'));
  if (process.env.SIDERA_SHOTS) runShots(JSON.parse(process.env.SIDERA_SHOTS)); // só para testes automáticos

  let lastDevices = JSON.stringify(removableDevices().map((d) => d.path));
  setInterval(() => {
    const now = JSON.stringify(removableDevices().map((d) => d.path));
    if (now !== lastDevices) { lastDevices = now; win && win.webContents.send('sources:changed'); }
  }, 3000);
  try { fs.watchFile(NOCTALIA_COLORS, { interval: 2000 }, () => win && win.webContents.send('theme:changed', readSystemTheme())); } catch {}
}

async function runShots(steps) {
  win.webContents.on('console-message', (_e, level, msg, line, src) => { if (level >= 2) console.log('[console]', msg, (src || '').split('/').pop() + ':' + line); });
  const wait = (ms) => new Promise((r) => setTimeout(r, ms));
  await wait(4000);
  for (const [name, js] of steps) {
    try { const out = await win.webContents.executeJavaScript(js || 'null'); if (out != null) console.log('[teste]', name, JSON.stringify(out)); } catch (e) { console.log('[teste] erro', name, e.message); }
    await wait(1200);
    const img = await win.webContents.capturePage();
    fs.writeFileSync(`/tmp/shot-${name}.png`, img.toPNG());
  }
  app.exit(0);
}

// ---------- letras ----------
const myLyricsFile = (trackPath) => path.join(LYRICS_DIR, shortHash(trackPath) + '.lrc');
async function readLyrics(trackPath) {
  // 1) letra escolhida no app  2) .lrc ao lado da música  3) letra embutida no arquivo
  const base = trackPath.slice(0, -path.extname(trackPath).length);
  for (const f of [myLyricsFile(trackPath), base + '.lrc', base + '.LRC', base + '.txt']) {
    try { const t = fs.readFileSync(f, 'utf8'); if (t.trim()) return { text: t, from: f === myLyricsFile(trackPath) ? 'app' : 'lrc' }; } catch {}
  }
  try {
    mm = mm || require('music-metadata');
    const meta = await Promise.race([mm.parseFile(trackPath, { skipCovers: true, duration: false }), new Promise((_, r) => setTimeout(() => r(new Error('t')), 6000))]);
    const asText = (v) => (typeof v === 'string' ? v : v && (v.text || v.description === undefined && v.value) || '');
    let text = (meta.common.lyrics || []).map(asText).join('\n');
    if (!text.trim()) {
      // ID3 (USLT), Vorbis/FLAC (LYRICS, UNSYNCEDLYRICS), MP4 (©lyr), APE (Lyrics)
      const ids = /^(USLT|ULT|LYRICS|UNSYNCEDLYRICS|UNSYNCED LYRICS|©lyr|Lyrics|TXXX:(USLT|LYRICS|UNSYNCEDLYRICS))$/i;
      for (const k in meta.native) for (const tag of meta.native[k]) if (ids.test(tag.id)) { text = asText(tag.value); if (text.trim()) break; }
    }
    if (text.trim()) return { text, from: 'embutida' };
  } catch {}
  return null;
}
ipcMain.handle('lyrics:get', (_e, p) => readLyrics(p));
ipcMain.handle('lyrics:choose', async (_e, p) => {
  const r = await dialog.showOpenDialog(win, { title: tr('Escolha a letra (.lrc ou .txt)'), properties: ['openFile'], filters: [{ name: tr('Letras'), extensions: ['lrc', 'txt'] }] });
  if (r.canceled || !r.filePaths[0]) return null;
  fs.mkdirSync(LYRICS_DIR, { recursive: true });
  fs.copyFileSync(r.filePaths[0], myLyricsFile(p));
  return readLyrics(p);
});
ipcMain.handle('lyrics:remove', (_e, p) => { try { fs.unlinkSync(myLyricsFile(p)); } catch {} return readLyrics(p); });

// ---------- MPRIS ----------
let mpris = null;
ipcMain.on('mpris:update', (_e, u) => { if (mpris) mpris.update(u); });

// ---------- dados do usuário (playlists, favoritas, estatísticas) ----------
const DATA_DIR = path.join(process.env.XDG_DATA_HOME || path.join(os.homedir(), '.local', 'share'), 'sidera-musica');
const DATA_NAMES = new Set(['playlists', 'favoritas', 'estatisticas']);
ipcMain.handle('data:get', (_e, name) => {
  if (!DATA_NAMES.has(name)) return null;
  try { return JSON.parse(fs.readFileSync(path.join(DATA_DIR, name + '.json'), 'utf8')); } catch { return null; }
});
ipcMain.handle('data:set', (_e, name, value) => {
  if (!DATA_NAMES.has(name)) return false;
  fs.mkdirSync(DATA_DIR, { recursive: true });
  const f = path.join(DATA_DIR, name + '.json');
  fs.writeFileSync(f + '.tmp', JSON.stringify(value));
  fs.renameSync(f + '.tmp', f); // grava inteiro ou não grava
  return true;
});

// ---------- playlists M3U/M3U8 ----------
ipcMain.handle('playlist:export', async (_e, name, items) => {
  const safe = String(name || 'Playlist').replace(/[\\/:*?"<>|]+/g, ' ').trim() || 'Playlist';
  const r = process.env.SIDERA_TEST_SAVE ? { filePath: process.env.SIDERA_TEST_SAVE } : await dialog.showSaveDialog(win, { title: tr('Exportar playlist'), defaultPath: path.join(app.getPath('music') || os.homedir(), safe + '.m3u8'), filters: [{ name: 'Playlist M3U8', extensions: ['m3u8', 'm3u'] }] });
  if (r.canceled || !r.filePath) return null;
  const lines = ['#EXTM3U', `#PLAYLIST:${name}`];
  for (const t of items) {
    lines.push(`#EXTINF:${Math.round(t.duration || -1)},${(t.artist || '').replace(/[\r\n]/g, ' ')} - ${(t.title || '').replace(/[\r\n]/g, ' ')}`);
    if (t.album) lines.push(`#EXTALB:${t.album.replace(/[\r\n]/g, ' ')}`);
    lines.push(t.path || '');
  }
  fs.writeFileSync(r.filePath, lines.join('\n') + '\n', 'utf8');
  return r.filePath;
});
ipcMain.handle('playlist:import', async () => {
  const r = process.env.SIDERA_TEST_OPEN ? { filePaths: [process.env.SIDERA_TEST_OPEN] } : await dialog.showOpenDialog(win, { title: tr('Importar playlist'), properties: ['openFile', 'multiSelections'], filters: [{ name: 'Playlist M3U/M3U8', extensions: ['m3u8', 'm3u'] }] });
  if (r.canceled) return [];
  const out = [];
  for (const file of r.filePaths) {
    let text = fs.readFileSync(file, 'utf8').replace(/^\uFEFF/, '');
    const items = []; let info = null; let album = null; let name = path.basename(file).replace(/\.m3u8?$/i, '');
    for (const raw of text.split(/\r?\n/)) {
      const line = raw.trim();
      if (!line) continue;
      if (line.startsWith('#PLAYLIST:')) { name = line.slice(10).trim() || name; continue; }
      if (line.startsWith('#EXTINF:')) {
        const m = line.match(/^#EXTINF:(-?\d+(?:\.\d+)?)[^,]*,(.*)$/);
        info = m ? { duration: Math.max(0, +m[1]), label: m[2].trim() } : null; continue;
      }
      if (line.startsWith('#EXTALB:')) { album = line.slice(8).trim(); continue; }
      if (line.startsWith('#')) continue;
      let p = line;
      if (/^file:\/\//i.test(p)) { try { p = decodeURIComponent(new URL(p).pathname); } catch {} }
      p = p.replace(/\\/g, '/');
      if (!path.isAbsolute(p)) p = path.resolve(path.dirname(file), p);
      let artist = '', title = '';
      if (info && info.label) {
        const i = info.label.indexOf(' - ');
        if (i > 0) { artist = info.label.slice(0, i).trim(); title = info.label.slice(i + 3).trim(); } else title = info.label;
      }
      if (!title) title = path.basename(p, path.extname(p));
      items.push({ path: p, title, artist, album: album || '', duration: info ? info.duration : 0 });
      info = null; album = null;
    }
    out.push({ name, items });
  }
  return out;
});

// ---------- edição de tags ----------
ipcMain.handle('tags:chooseCover', async () => {
  const r = process.env.SIDERA_TEST_COVER ? { filePaths: [process.env.SIDERA_TEST_COVER] } : await dialog.showOpenDialog(win, { title: tr('Escolher capa'), properties: ['openFile'], filters: [{ name: 'Imagens', extensions: ['jpg', 'jpeg', 'png', 'webp'] }] });
  return r.canceled ? null : r.filePaths[0];
});
ipcMain.handle('tags:write', async (_e, files, fields, coverPath) => {
  const { File, Picture } = require('node-taglib-sharp');
  const results = []; const errors = [];
  for (const file of files) {
    try {
      const f = File.createFromPath(file);
      const t = f.tag;
      if (fields.title != null) t.title = fields.title;
      if (fields.artist != null) t.performers = fields.artist ? [fields.artist] : [];
      if (fields.albumArtist != null) t.albumArtists = fields.albumArtist ? [fields.albumArtist] : [];
      if (fields.album != null) t.album = fields.album;
      if (fields.genre != null) t.genres = fields.genre ? [fields.genre] : [];
      if (fields.composer != null) t.composers = fields.composer ? [fields.composer] : [];
      if (fields.year != null) t.year = +fields.year || 0;
      if (fields.trackNo != null) t.track = +fields.trackNo || 0;
      if (coverPath) t.pictures = [Picture.fromPath(coverPath)];
      f.save(); f.dispose();
      // relê o arquivo com as tags novas (e a capa nova, se mudou)
      delete libCache[file];
      const st = fs.statSync(file);
      const track = await parseTrack(file, st);
      results.push({ path: file, track: { ...track, coverUrl: track.cover ? pathToFileURL(track.cover).href + '?v=' + Date.now() : null } });
    } catch (e) { errors.push(`${path.basename(file)}: ${e.message}`); }
  }
  saveLibCache();
  return { results, errors };
});

// ---------- janela, bandeja e notificações ----------
let tray = null; let quitting = false;
function trayMenu(info) {
  return Menu.buildFromTemplate([
    { label: info && info.title ? `${info.title} — ${info.artist || ''}` : tr('Nada tocando'), enabled: false },
    { type: 'separator' },
    { label: info && info.playing ? tr('Pausar') : tr('Tocar'), click: () => win.webContents.send('mpris:command', { cmd: 'playpause' }) },
    { label: tr('Próxima'), click: () => win.webContents.send('mpris:command', { cmd: 'next' }) },
    { label: tr('Anterior'), click: () => win.webContents.send('mpris:command', { cmd: 'prev' }) },
    { type: 'separator' },
    { label: tr('Mostrar o Sidera Música'), click: () => { win.show(); win.focus(); } },
    { label: tr('Sair'), click: () => { quitting = true; app.exit(0); } },
  ]);
}
function setupTray() {
  try {
    tray = new Tray(nativeImage.createFromPath(path.join(__dirname, 'icon.png')).resize({ width: 22, height: 22 }));
    tray.setToolTip('Sidera Música');
    tray.setContextMenu(trayMenu(null));
    tray.on('click', () => { if (win.isVisible() && win.isFocused()) win.hide(); else { win.show(); win.focus(); } });
  } catch { tray = null; }
}
ipcMain.on('tray:update', (_e, info) => { if (tray) { tray.setContextMenu(trayMenu(info)); tray.setToolTip(info && info.title ? `${info.title} — ${info.artist || ''}` : 'Sidera Música'); } });
ipcMain.on('notify', (_e, n) => {
  try {
    if (!Notification.isSupported() || (win && win.isFocused())) return;
    new Notification({ title: n.title, body: n.body, icon: n.icon ? nativeImage.createFromPath(n.icon) : undefined, silent: true }).show();
  } catch {}
});
ipcMain.handle('system:noctalia', () => new Promise((resolve) => {
  execFile('ps', ['-eo', 'args'], (err, out) => resolve(!err && /noctalia/i.test(out)));
}));
ipcMain.handle('window:fullscreen', (_e, on) => { if (win) win.setFullScreen(on == null ? !win.isFullScreen() : !!on); return win ? win.isFullScreen() : false; });
ipcMain.handle('shell:showItem', (_e, p) => { try { shell.showItemInFolder(p); } catch {} });

ipcMain.handle('config:get', () => config);
ipcMain.handle('config:set', (_e, patch) => { config = { ...config, ...patch }; saveConfig(); return config; });
ipcMain.handle('library:scan', () => scanLibrary(win));
ipcMain.handle('theme:system', () => readSystemTheme());
ipcMain.handle('sources:addFolder', async () => {
  const r = await dialog.showOpenDialog(win, { title: tr('Escolha uma pasta ou HD com músicas'), properties: ['openDirectory'] });
  if (r.canceled || !r.filePaths[0]) return null;
  return addFolderSource(r.filePaths[0]);
});
ipcMain.handle('sources:addFolderPath', (_e, p) => (fs.existsSync(p) ? addFolderSource(p) : { ok: false, error: 'Pasta não encontrada.' }));
ipcMain.handle('music:candidates', () => musicCandidates());
ipcMain.handle('sources:addNetwork', async (_e, s) => {
  const src = { id: 'net:' + shortHash(JSON.stringify([s.proto, s.host, s.folder, s.user])), type: 'network', name: s.name || s.host, proto: s.proto, host: s.host, folder: s.folder, user: s.user, domain: s.domain };
  const r = await resolveNetwork(src, s.password || '');
  if (!r.ok) return { ok: false, error: r.error };
  if (s.password && s.remember) await secretSet(networkUri(src), s.password);
  config.sources.push(src);
  saveConfig();
  return { ok: true };
});
ipcMain.handle('sources:remove', (_e, id) => { config.sources = config.sources.filter((s) => s.id !== id); saveConfig(); return true; });
ipcMain.handle('sources:rename', (_e, id, name) => { const s = config.sources.find((x) => x.id === id); if (s) { s.name = name; saveConfig(); } return true; });
ipcMain.handle('window:mini', (_e, on) => {
  if (!win) return;
  if (on) {
    normalBounds = win.getBounds();
    win.setMinimumSize(360, 200);
    win.setSize(380, 200);
    win.setAlwaysOnTop(true, 'floating');
  } else {
    win.setAlwaysOnTop(false);
    if (normalBounds) win.setBounds(normalBounds);
    win.setMinimumSize(720, 480);
  }
});

// Um app só: abrir de novo pelo launcher traz de volta a janela que já existe
// (com a bandeja, a janela fechada continua rodando).
if (!app.requestSingleInstanceLock()) {
  app.exit(0);
} else {
  app.on('second-instance', () => {
    if (!win) return;
    if (win.isMinimized()) win.restore();
    win.show(); win.focus();
  });
  app.whenReady().then(createWindow);
}
app.on('before-quit', () => { quitting = true; });
app.on('window-all-closed', () => app.exit(0)); // sai mesmo se algum arquivo ainda estiver sendo lido
