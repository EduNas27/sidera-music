// Sidera Música — interface
const $ = (s, r = document) => r.querySelector(s);
const $$ = (s, r = document) => [...r.querySelectorAll(s)];
const esc = (s) => String(s ?? '').replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
const fmt = (s) => { s = Math.max(0, Math.floor(s || 0)); return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, '0')}`; };
const fmtLong = (s) => { s = Math.round(s || 0); const h = Math.floor(s / 3600), m = Math.round((s % 3600) / 60); return h ? `${h} h ${m} min` : `${m} min`; };
const norm = (s) => String(s || '').toLowerCase().normalize('NFD').replace(/[\u0300-\u036f]/g, '').replace(/[^a-z0-9]+/g, ' ').trim();
const trackKey = (t) => [norm(t.artist), norm(t.title), norm(t.album)].join('|');
const uid = () => Math.random().toString(36).slice(2, 10) + Date.now().toString(36);

const svg = (p, cls = '') => `<svg viewBox="0 0 24 24" class="${cls}" aria-hidden="true">${p}</svg>`;
const IC = {
  note: svg('<path d="M9 18V5l11-2v13"/><circle cx="6" cy="18" r="3"/><circle cx="17" cy="16" r="3"/>', 'ph'),
  shuffle: svg('<path d="M16 3h5v5M4 20 21 3M21 16v5h-5M15 15l6 6M4 4l5 5"/>'),
  prev: svg('<path d="M6 5h2v14H6zM20 5v14L9 12z"/>', 'fill'),
  next: svg('<path d="M16 5h2v14h-2zM4 5v14l11-7z"/>', 'fill'),
  back10: svg('<path d="M3 12a9 9 0 1 0 3-6.7L3 8"/><path d="M3 3v5h5"/><text x="12" y="15.5" text-anchor="middle" font-size="7.5" font-weight="600" fill="currentColor" stroke="none">10</text>'),
  fwd10: svg('<path d="M21 12a9 9 0 1 1-3-6.7L21 8"/><path d="M21 3v5h-5"/><text x="12" y="15.5" text-anchor="middle" font-size="7.5" font-weight="600" fill="currentColor" stroke="none">10</text>'),
  repeat: svg('<path d="M17 2l4 4-4 4M3 11V9a3 3 0 0 1 3-3h15M7 22l-4-4 4-4M21 13v2a3 3 0 0 1-3 3H3"/>'),
  vol: svg('<path d="M4 10v4h4l5 4V6L8 10zM16 9a4 4 0 0 1 0 6M18.5 6.5a8 8 0 0 1 0 11"/>'),
  lyrics: svg('<path d="M4 6h10M4 10h10M4 14h6"/><circle cx="17" cy="17" r="3"/><path d="M20 17V6l2-1"/>'),
  queue: svg('<path d="M4 6h16M4 12h10M4 18h10"/><path d="M17 14v6l4-3z" fill="currentColor"/>'),
  close: svg('<path d="M6 6l12 12M18 6 6 18"/>'),
  mini: svg('<rect x="3" y="4" width="18" height="16" rx="2"/><rect x="12" y="12" width="7" height="6" rx="1"/>'),
  full: svg('<path d="M4 9V4h5M20 9V4h-5M4 15v5h5M20 15v5h-5"/>'),
  unfull: svg('<path d="M9 4v5H4M15 4v5h5M9 20v-5H4M15 20v-5h5"/>'),
  viz: svg('<path d="M4 14v-4M8 18V6M12 15V9M16 20V4M20 14v-4"/>'),
  speed: svg('<path d="M12 13l4-4"/><path d="M3.5 18a9.5 9.5 0 1 1 17 0"/>'),
  heart: svg('<path d="M12 20s-7-4.4-9-8.6C1.6 8.3 3.5 5 6.8 5c2 0 3.4 1.1 4.2 2.4C11.8 6.1 13.2 5 15.2 5c3.3 0 5.2 3.3 3.8 6.4C19 15.6 12 20 12 20z"/>'),
  plus: svg('<path d="M12 5v14M5 12h14"/>'),
  edit: svg('<path d="M4 20h4L19 9l-4-4L4 16z"/><path d="M13 7l4 4"/>'),
  folder: svg('<path d="M3 6a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/>', 'ph'),
  drag: svg('<path d="M9 6h.01M15 6h.01M9 12h.01M15 12h.01M9 18h.01M15 18h.01"/>'),
  trash: svg('<path d="M4 7h16M10 11v6M14 11v6M6 7l1 13h10l1-13M9 7V4h6v3"/>'),
  play: svg('<path d="M8 5v14l11-7z"/>', 'fill'),
};
const PLAY = '<path d="M8 5v14l11-7z"/>', PAUSE = '<path d="M7 5h3.5v14H7zM13.5 5H17v14h-3.5z"/>';
const SIDERA = { accent: '#5b8cff', bg: '#070b18', text: '#e6ecff', muted: '#9fb0d8' };
const SWATCHES = ['#5b8cff', '#9b7bff', '#3fc6d6', '#4fd18b', '#ffb454', '#ff8a5b', '#ff6b9a'];

// ---------- configurações padrão ----------
const ACTIONS = {
  playpause: ['Tocar / pausar', 'Space'], next: ['Próxima música', 'Ctrl+ArrowRight'], prev: ['Música anterior', 'Ctrl+ArrowLeft'],
  fwd: ['Avançar 10 s', 'ArrowRight'], back: ['Voltar 10 s', 'ArrowLeft'], volup: ['Aumentar volume', 'ArrowUp'], voldown: ['Diminuir volume', 'ArrowDown'],
  search: ['Pesquisar', 'Ctrl+F'], nowplaying: ['Abrir Tocando agora', 'Ctrl+P'], lyrics: ['Mostrar letra', 'Ctrl+L'], queue: ['Mostrar fila', 'Ctrl+J'],
  mini: ['Mini player', 'Ctrl+M'], fullscreen: ['Tela cheia', 'F11'], shuffle: ['Aleatório', 'Ctrl+S'], repeat: ['Repetir', 'Ctrl+R'], favorite: ['Favoritar música atual', 'Ctrl+D'],
};
const DEFAULTS = {
  appearance: 'dark', gridSize: 'm', visualizer: 'bars', speed: 1, replayGain: 'track', transition: 'gapless', crossfade: 6,
  eq: { on: false, preset: 'Normal', gains: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0], pre: 0 }, eqCustom: {}, outputDevice: '', closeToTray: true,
  notifications: null, shortcuts: {},
};

const state = {
  config: null, tracks: [], sources: [], view: 'library', tab: 'albums', sort: 'added', filter: 'all', query: '',
  detail: null, queue: [], qi: -1, scanProgress: {}, systemTheme: null, coverColor: null, progress: '',
  npLyrics: false, npQueue: false, vizOn: false, folder: null, fullscreen: false, noctalia: false,
  playlists: [], favorites: new Set(), stats: { plays: {}, days: {}, history: [] },
};
const engine = new Engine();
const audio = engine; // o motor se comporta como um <audio>

// ---------- dados do usuário ----------
const saveSoon = {};
function persist(name) {
  clearTimeout(saveSoon[name]);
  saveSoon[name] = setTimeout(() => {
    const v = name === 'favoritas' ? [...state.favorites] : name === 'playlists' ? state.playlists : state.stats;
    window.sidera.dataSet(name, v);
  }, 400);
}
async function loadUserData() {
  state.playlists = (await window.sidera.dataGet('playlists')) || [];
  state.favorites = new Set((await window.sidera.dataGet('favoritas')) || []);
  state.stats = { plays: {}, days: {}, history: [], ...((await window.sidera.dataGet('estatisticas')) || {}) };
}
const isFav = (t) => t && state.favorites.has(trackKey(t));
function toggleFav(t) {
  if (!t) return;
  const k = trackKey(t);
  state.favorites.has(k) ? state.favorites.delete(k) : state.favorites.add(k);
  persist('favoritas'); syncFavButton(); state._keepScroll = true; render();
}

// ---------- biblioteca ----------
const byId = () => new Map(state.tracks.map((t) => [t.id, t]));
function visibleTracks() {
  let list = state.tracks;
  if (state.filter !== 'all') list = list.filter((t) => t.sourceId === state.filter);
  const q = state.query.trim().toLowerCase();
  if (q) list = list.filter((t) => `${t.title} ${t.artist} ${t.album} ${t.albumArtist} ${t.genre || ''} ${t.composer || ''}`.toLowerCase().includes(q));
  return list;
}
function sortTracksAlbum(a) { return a.sort((x, y) => (x.disc - y.disc) || (x.trackNo - y.trackNo) || x.title.localeCompare(y.title)); }
function groupAlbums(list, sort = state.sort) {
  const m = new Map();
  for (const t of list) {
    const k = t.albumArtist + ' — ' + t.album;
    if (!m.has(k)) m.set(k, { key: k, title: t.album, artist: t.albumArtist, year: t.year, coverUrl: t.coverUrl, tracks: [], added: 0 });
    const a = m.get(k);
    a.tracks.push(t);
    if (!a.coverUrl && t.coverUrl) a.coverUrl = t.coverUrl;
    if (!a.year && t.year) a.year = t.year;
    a.added = Math.max(a.added, t.added);
  }
  const arr = [...m.values()];
  arr.forEach((a) => sortTracksAlbum(a.tracks));
  arr.sort((a, b) => sort === 'az' ? a.title.localeCompare(b.title) : sort === 'artist' ? a.artist.localeCompare(b.artist) || a.title.localeCompare(b.title) : sort === 'year' ? (b.year || 0) - (a.year || 0) : b.added - a.added);
  return arr;
}
function groupBy(list, field, fallback) {
  const m = new Map();
  for (const t of list) {
    const k = t[field] || fallback;
    if (!k) continue;
    if (!m.has(k)) m.set(k, { name: k, covers: [], tracks: [] });
    const g = m.get(k); g.tracks.push(t);
    if (t.coverUrl && g.covers.length < 4 && !g.covers.includes(t.coverUrl)) g.covers.push(t.coverUrl);
  }
  return [...m.values()].sort((a, b) => a.name.localeCompare(b.name));
}
// resolve uma entrada de playlist para uma música da biblioteca: pelo caminho, senão pelos metadados
function resolver() {
  const byPath = new Map(); const byFull = new Map(); const byTA = new Map();
  for (const t of state.tracks) {
    byPath.set(t.path, t);
    const k = trackKey(t); if (!byFull.has(k)) byFull.set(k, t);
    const ta = norm(t.artist) + '|' + norm(t.title); if (!byTA.has(ta)) byTA.set(ta, t);
  }
  return (it) => byPath.get(it.path) || byFull.get(trackKey(it)) || (it.title ? byTA.get(norm(it.artist) + '|' + norm(it.title)) : null) || null;
}
const toItem = (t) => ({ path: t.path, title: t.title, artist: t.artist, album: t.album, duration: t.duration });

// ---------- playlists automáticas ----------
const AUTO = {
  'auto:fav': { name: 'Favoritas', desc: 'Músicas com coração', list: () => state.tracks.filter(isFav) },
  'auto:top': { name: 'Mais tocadas', desc: 'As 50 que você mais ouviu', list: () => state.tracks.filter((t) => (state.stats.plays[trackKey(t)] || {}).count).sort((a, b) => state.stats.plays[trackKey(b)].count - state.stats.plays[trackKey(a)].count).slice(0, 50) },
  'auto:recent': { name: 'Tocadas recentemente', desc: 'O que você ouviu por último', list: () => { const r = resolverByKey(); const seen = new Set(); const out = []; for (const h of [...state.stats.history].reverse()) { if (seen.has(h.k)) continue; seen.add(h.k); const t = r.get(h.k); if (t) out.push(t); if (out.length >= 50) break; } return out; } },
  'auto:never': { name: 'Nunca tocadas', desc: 'Para descobrir a própria coleção', list: () => state.tracks.filter((t) => !(state.stats.plays[trackKey(t)] || {}).count).sort((a, b) => b.added - a.added).slice(0, 200) },
  'auto:added': { name: 'Adicionadas recentemente', desc: 'As 50 mais novas na biblioteca', list: () => [...state.tracks].sort((a, b) => b.added - a.added).slice(0, 50) },
};
function resolverByKey() { const m = new Map(); for (const t of state.tracks) { const k = trackKey(t); if (!m.has(k)) m.set(k, t); } return m; }

// ---------- tema ----------
function hexToRgb(h) { const m = h.replace('#', '').match(/.{2}/g); return m ? m.slice(0, 3).map((x) => parseInt(x, 16)) : [91, 140, 255]; }
const darkQuery = window.matchMedia('(prefers-color-scheme: dark)');
function isLight() { const a = state.config.appearance; return a === 'light' || (a === 'system' && !darkQuery.matches); }
function applyTheme() {
  const c = state.config.theme;
  const light = isLight();
  document.body.classList.toggle('light', light);
  const sys = c.mode === 'sidera' ? (state.systemTheme || {}) : {};
  let accent = c.mode === 'sidera' ? (sys.accent || SIDERA.accent) : c.accent;
  if (c.coverAccent && state.coverColor) accent = state.coverColor;
  if (light) accent = darken(accent);
  const r = document.documentElement.style;
  r.setProperty('--accent', accent);
  r.setProperty('--accent-rgb', hexToRgb(accent).join(','));
  for (const [k, v] of [['--bg', sys.bg], ['--text', sys.text], ['--muted', sys.muted]]) {
    if (v && !light) r.setProperty(k, v); else r.removeProperty(k);
  }
  document.body.dataset.grid = state.config.gridSize;
}
function darken(hex) { const [r, g, b] = hexToRgb(hex); const l = (0.299 * r + 0.587 * g + 0.114 * b) / 255; if (l < 0.55) return hex; const f = 0.55 / l; return '#' + [r, g, b].map((v) => Math.round(v * f).toString(16).padStart(2, '0')).join(''); }
darkQuery.addEventListener('change', () => state.config && applyTheme());
function coverAccent(url) {
  if (!url) { state.coverColor = null; applyTheme(); return; }
  const img = new Image();
  img.onload = () => {
    const c = document.createElement('canvas'); c.width = c.height = 24;
    const x = c.getContext('2d'); x.drawImage(img, 0, 0, 24, 24);
    const d = x.getImageData(0, 0, 24, 24).data;
    let best = null, bestScore = -1; const buckets = {};
    for (let i = 0; i < d.length; i += 4) {
      const [r, g, b] = [d[i], d[i + 1], d[i + 2]];
      const mx = Math.max(r, g, b), mn = Math.min(r, g, b); const sat = mx ? (mx - mn) / mx : 0;
      if (mx < 50 || sat < 0.25) continue;
      const k = `${r >> 5},${g >> 5},${b >> 5}`;
      const bk = (buckets[k] = buckets[k] || { n: 0, r: 0, g: 0, b: 0, s: 0 });
      bk.n++; bk.r += r; bk.g += g; bk.b += b; bk.s += sat;
    }
    for (const k in buckets) { const bk = buckets[k]; const score = bk.n * (bk.s / bk.n); if (score > bestScore) { bestScore = score; best = bk; } }
    if (!best) { state.coverColor = null; applyTheme(); return; }
    let [r, g, b] = [best.r / best.n, best.g / best.n, best.b / best.n];
    const mx = Math.max(r, g, b); if (mx < 200) { const f = 200 / mx; r *= f; g *= f; b *= f; }
    state.coverColor = '#' + [r, g, b].map((v) => Math.min(255, Math.round(v)).toString(16).padStart(2, '0')).join('');
    applyTheme();
  };
  img.onerror = () => { state.coverColor = null; applyTheme(); };
  img.src = url;
}

// ---------- barras (parte antes da bolinha preenchida) ----------
function paint(el) {
  if (!el) return;
  const min = +el.min || 0, max = +el.max || 100;
  el.style.setProperty('--p', (((+el.value - min) / (max - min)) * 100).toFixed(2) + '%');
}
const paintAll = (root = document) => $$('input[type=range]', root).forEach(paint);
document.addEventListener('input', (e) => { if (e.target.type === 'range') paint(e.target); });

// ---------- componentes ----------
const coverHtml = (url, alt) => `<div class="cover">${url ? `<img src="${esc(url)}" alt="${esc(alt)}" loading="lazy">` : IC.note}</div>`;
const mosaic = (covers) => covers.length >= 4 ? `<div class="cover mosaic">${covers.slice(0, 4).map((c) => `<img src="${esc(c)}" alt="" loading="lazy">`).join('')}</div>` : coverHtml(covers[0], '');
function trackRows(list, { showAlbum = true, numbered = false, drag = null, removable = false, missing = null } = {}) {
  const cur = state.queue[state.qi];
  const rows = list.map((t, i) => {
    if (!t) { const it = missing && missing[i]; return `<tr class="missing" ${drag ? `draggable="true" data-drag="${drag}" data-idx="${i}"` : ''}><td class="n">${drag ? IC.drag : ''}</td><td>${esc(it ? it.title : '?')}</td><td>${esc(it ? it.artist : '')}</td>${showAlbum ? `<td>${esc(it ? it.album : '')}</td>` : ''}<td class="src">não encontrada</td><td class="d">${it ? fmt(it.duration) : ''}</td><td class="act">${removable ? `<button class="ib" data-plremove="${i}" title="Tirar da playlist" aria-label="Tirar da playlist">${IC.close}</button>` : ''}</td></tr>`; }
    const fav = isFav(t);
    return `<tr data-play="${t.id}" class="${cur === t.id ? 'playing' : ''}" ${drag ? `draggable="true" data-drag="${drag}" data-idx="${i}"` : ''}>
      <td class="n">${drag ? `<span class="grip">${IC.drag}</span>` : numbered ? (t.trackNo || i + 1) : ''}</td>
      <td>${esc(t.title)}</td>
      <td>${esc(t.artist)}</td>
      ${showAlbum ? `<td>${esc(t.album)}</td>` : ''}
      <td class="src" title="${t.copies > 1 ? 'Também em: ' + esc(t.otherSources.join(', ')) : ''}">${esc(t.sourceName)}${t.copies > 1 ? ' +' + (t.copies - 1) : ''}</td>
      <td class="d">${fmt(t.duration)}</td>
      <td class="act">
        <button class="ib ${fav ? 'on' : ''}" data-fav="${t.id}" title="${fav ? 'Tirar das favoritas' : 'Favoritar'}" aria-label="${fav ? 'Tirar das favoritas' : 'Favoritar'}">${IC.heart}</button>
        <button class="ib" data-addpl="${t.id}" title="Adicionar à playlist" aria-label="Adicionar à playlist">${IC.plus}</button>
        <button class="ib" data-edit="${t.id}" title="Editar informações" aria-label="Editar informações">${IC.edit}</button>
        ${removable ? `<button class="ib" data-plremove="${i}" title="Tirar da playlist" aria-label="Tirar da playlist">${IC.close}</button>` : ''}
      </td>
    </tr>`;
  });
  return `<table class="tracks"><tbody>${rows.join('')}</tbody></table>`;
}
function sourceChips() {
  const avail = state.sources.filter((s) => s.available);
  if (avail.length < 2) return '';
  return `<div class="chips" role="group" aria-label="Filtrar por fonte">
    <button class="chip ${state.filter === 'all' ? 'active' : ''}" data-filter="all">Todas as fontes</button>
    ${avail.map((s) => `<button class="chip ${state.filter === s.id ? 'active' : ''}" data-filter="${esc(s.id)}">${esc(s.name)}</button>`).join('')}
  </div>`;
}
const albumCard = (a, sub) => `<button class="card" data-album="${esc(a.key)}">${coverHtml(a.coverUrl, 'Capa de ' + a.title)}<div class="t">${esc(a.title)}</div><div class="s">${esc(sub ?? a.artist)}</div></button>`;

// ---------- telas ----------
const TABS = [['albums', 'Álbuns'], ['artists', 'Artistas'], ['songs', 'Músicas'], ['genres', 'Gêneros'], ['composers', 'Compositores'], ['folders', 'Pastas']];
function viewLibrary() {
  if (state.detail) return ({ album: viewAlbum, artist: viewArtist, genre: viewGroup, composer: viewGroup })[state.detail.type]();
  const list = visibleTracks();
  let body;
  if (!state.tracks.length) body = `<div class="empty">${state.progress ? 'Lendo suas músicas…' : 'Nenhuma música encontrada ainda.<br>Adicione pastas, HDs ou PCs da rede em <b>Fontes de música</b>.'}<br><br><button class="btn primary" data-go="sources">Abrir Fontes de música</button></div>`;
  else if (state.tab === 'folders') body = viewFolders();
  else if (!list.length) body = `<div class="empty">Nada encontrado com esse filtro.</div>`;
  else if (state.tab === 'albums') body = `<div class="grid">${groupAlbums(list).map((a) => albumCard(a)).join('')}</div>`;
  else if (state.tab === 'artists') body = `<div class="grid">${groupBy(list, 'albumArtist').map((a) => `
      <button class="card round" data-artist="${esc(a.name)}">${coverHtml(a.covers[0], a.name)}<div class="t">${esc(a.name)}</div><div class="s">${a.tracks.length} músicas</div></button>`).join('')}</div>`;
  else if (state.tab === 'genres' || state.tab === 'composers') {
    const field = state.tab === 'genres' ? 'genre' : 'composer';
    const groups = groupBy(list, field);
    body = groups.length ? `<div class="grid">${groups.map((g) => `<button class="card" data-group="${field}" data-name="${esc(g.name)}">${mosaic(g.covers)}<div class="t">${esc(g.name)}</div><div class="s">${g.tracks.length} músicas</div></button>`).join('')}</div>`
      : `<div class="empty">Nenhuma música tem ${field === 'genre' ? 'gênero' : 'compositor'} nas tags.<br><small>Dá para preencher pelo botão de editar de cada música.</small></div>`;
  }
  else body = `<div style="margin-bottom:12px"><button class="btn primary" data-playall="visible">${IC.play} Tocar tudo</button></div>` + trackRows([...list].sort((a, b) => a.title.localeCompare(b.title)));
  return `<h1>Minhas músicas</h1>
    <div class="tabs">
      ${TABS.map(([k, n]) => `<button class="tab ${state.tab === k ? 'active' : ''}" data-tab="${k}">${n}</button>`).join('')}
      <span class="grow"></span>
      ${state.tab === 'albums' ? `<select id="sort" aria-label="Ordenar">
        <option value="added" ${state.sort === 'added' ? 'selected' : ''}>Adicionados recentemente</option>
        <option value="az" ${state.sort === 'az' ? 'selected' : ''}>A a Z</option>
        <option value="artist" ${state.sort === 'artist' ? 'selected' : ''}>Artista</option>
        <option value="year" ${state.sort === 'year' ? 'selected' : ''}>Ano</option>
      </select>` : ''}
    </div>
    <div class="progress-note">${esc(state.progress)}</div>
    ${state.tab === 'folders' ? '' : sourceChips()}${body}`;
}
function viewFolders() {
  const roots = state.sources.filter((s) => s.available && s.path);
  if (!state.folder) {
    return `<div class="grid">${roots.map((s) => { const n = state.tracks.filter((t) => t.path.startsWith(s.path + '/')).length; return `<button class="card" data-folder="${esc(s.path)}"><div class="cover folder">${IC.folder}</div><div class="t">${esc(s.name)}</div><div class="s">${n} músicas</div></button>`; }).join('')}</div>`;
  }
  const cur = state.folder;
  const root = roots.find((s) => cur === s.path || cur.startsWith(s.path + '/'));
  const inside = state.tracks.filter((t) => t.path.startsWith(cur + '/'));
  const subs = new Map(); const here = [];
  for (const t of inside) {
    const rest = t.path.slice(cur.length + 1);
    const i = rest.indexOf('/');
    if (i < 0) here.push(t);
    else { const name = rest.slice(0, i); const g = subs.get(name) || { name, n: 0, cover: null }; g.n++; if (!g.cover && t.coverUrl) g.cover = t.coverUrl; subs.set(name, g); }
  }
  const crumbs = []; if (root) { crumbs.push([root.path, root.name]); let p = root.path; for (const seg of cur.slice(root.path.length).split('/').filter(Boolean)) { p += '/' + seg; crumbs.push([p, seg]); } }
  return `<div class="crumbs"><button class="linkbtn" data-folder="">Pastas</button>${crumbs.map(([p, n]) => ` / <button class="linkbtn" data-folder="${esc(p)}">${esc(n)}</button>`).join('')}</div>
    <div style="margin:10px 0 18px;display:flex;gap:10px;flex-wrap:wrap"><button class="btn primary" data-playfolder="${esc(cur)}">${IC.play} Tocar esta pasta (${inside.length})</button></div>
    ${subs.size ? `<div class="grid small">${[...subs.values()].sort((a, b) => a.name.localeCompare(b.name)).map((g) => `<button class="card" data-folder="${esc(cur + '/' + g.name)}">${g.cover ? coverHtml(g.cover, '') : `<div class="cover folder">${IC.folder}</div>`}<div class="t">${esc(g.name)}</div><div class="s">${g.n} músicas</div></button>`).join('')}</div>` : ''}
    ${here.length ? `<h2>Músicas nesta pasta</h2>${trackRows(here.sort((a, b) => a.path.localeCompare(b.path)))}` : ''}`;
}
function viewAlbum() {
  const a = groupAlbums(state.tracks).find((x) => x.key === state.detail.key);
  if (!a) { state.detail = null; return viewLibrary(); }
  const total = a.tracks.reduce((s, t) => s + t.duration, 0);
  return `<button class="btn back" data-back>← Voltar</button>
    <div class="album-head">${coverHtml(a.coverUrl, 'Capa de ' + a.title)}
      <div><h1>${esc(a.title)}</h1><p class="sub">${esc(a.artist)}${a.year ? ' · ' + a.year : ''} · ${a.tracks.length} músicas · ${fmtLong(total)}</p>
      <div class="row-btns"><button class="btn primary" data-playalbum="${esc(a.key)}">${IC.play} Tocar tudo</button>
      <button class="btn" data-addalbum="${esc(a.key)}">${IC.plus} Adicionar à playlist</button>
      <button class="btn" data-editalbum="${esc(a.key)}">${IC.edit} Editar álbum</button></div></div></div>
    ${trackRows(a.tracks, { showAlbum: false, numbered: true })}`;
}
function viewArtist() {
  const list = state.tracks.filter((t) => t.albumArtist === state.detail.name);
  const albums = groupAlbums(list, 'year');
  return `<button class="btn back" data-back>← Voltar</button><h1>${esc(state.detail.name)}</h1>
    <p class="sub">${albums.length} álbuns · ${list.length} músicas</p>
    <div class="grid">${albums.map((a) => albumCard(a, a.year || '')).join('')}</div>`;
}
function viewGroup() {
  const { type, name } = state.detail;
  const field = type === 'genre' ? 'genre' : 'composer';
  const list = state.tracks.filter((t) => t[field] === name);
  const albums = groupAlbums(list);
  return `<button class="btn back" data-back>← Voltar</button><h1>${esc(name)}</h1>
    <p class="sub">${type === 'genre' ? 'Gênero' : 'Compositor'} · ${albums.length} álbuns · ${list.length} músicas</p>
    <div class="row-btns" style="margin-bottom:20px"><button class="btn primary" data-playgroup="${field}" data-name="${esc(name)}">${IC.play} Tocar tudo</button></div>
    ${type === 'genre' ? `<div class="grid">${albums.map((a) => albumCard(a)).join('')}</div>` : trackRows(list)}`;
}
function viewRecent() {
  const albums = groupAlbums(visibleTracks()).sort((a, b) => b.added - a.added).slice(0, 40);
  return `<h1>Recente</h1><p class="sub">Álbuns adicionados por último, de todas as fontes.</p>${sourceChips()}
    ${albums.length ? `<div class="grid">${albums.map((a) => albumCard(a)).join('')}</div>` : '<div class="empty">Nada por aqui ainda.</div>'}`;
}
function plCovers(tracks) { const c = []; for (const t of tracks) { if (t && t.coverUrl && !c.includes(t.coverUrl)) c.push(t.coverUrl); if (c.length >= 4) break; } return c; }
function viewPlaylists() {
  if (state.detail && state.detail.type === 'playlist') return viewPlaylist();
  const r = resolver();
  const autoCards = Object.entries(AUTO).map(([id, a]) => { const l = a.list(); return `<button class="card" data-openpl="${id}">${mosaic(plCovers(l))}<div class="t">${esc(a.name)}</div><div class="s">${l.length} músicas · automática</div></button>`; }).join('');
  const mine = state.playlists.map((p) => { const ts = p.items.map(r); return `<button class="card" data-openpl="${esc(p.id)}">${mosaic(plCovers(ts))}<div class="t">${esc(p.name)}</div><div class="s">${p.items.length} músicas</div></button>`; }).join('');
  return `<div class="src-head"><div><h1>Playlists</h1><p class="sub" style="margin:0">As suas e as automáticas.</p></div>
      <button class="btn primary" data-newpl>${IC.plus} Nova playlist</button>
      <button class="btn" data-importpl>Importar M3U</button></div>
    <h2>Suas playlists</h2>
    ${mine ? `<div class="grid">${mine}</div>` : '<div class="empty" style="padding:24px">Nenhuma playlist ainda. Crie uma ou importe um arquivo .m3u/.m3u8.</div>'}
    <h2>Automáticas</h2><div class="grid">${autoCards}</div>`;
}
function viewPlaylist() {
  const id = state.detail.id;
  const auto = AUTO[id];
  const p = auto ? null : state.playlists.find((x) => x.id === id);
  if (!auto && !p) { state.detail = null; return viewPlaylists(); }
  const r = resolver();
  const tracks = auto ? auto.list() : p.items.map(r);
  const found = tracks.filter(Boolean);
  const total = found.reduce((s, t) => s + t.duration, 0);
  const miss = tracks.length - found.length;
  return `<button class="btn back" data-back>← Voltar</button>
    <div class="album-head">${mosaic(plCovers(found))}
      <div><h1>${esc(auto ? auto.name : p.name)}</h1>
      <p class="sub">${auto ? esc(auto.desc) + ' · ' : ''}${tracks.length} músicas · ${fmtLong(total)}${miss ? ` · ${miss} não encontrada${miss > 1 ? 's' : ''}` : ''}</p>
      <div class="row-btns">
        <button class="btn primary" data-playpl="${esc(id)}">${IC.play} Tocar</button>
        <button class="btn" data-playpl="${esc(id)}" data-shuffle="1">${IC.shuffle} Aleatório</button>
        <button class="btn" data-exportpl="${esc(id)}">Exportar M3U8</button>
        ${p ? `<button class="btn" data-renamepl="${esc(id)}">Renomear</button><button class="btn" data-deletepl="${esc(id)}">${IC.trash} Excluir</button>` : ''}
      </div></div></div>
    ${tracks.length ? trackRows(tracks, { drag: p ? 'pl' : null, removable: !!p, missing: p ? p.items : null }) : `<div class="empty">${p ? 'Playlist vazia. Use o botão + numa música para adicionar.' : 'Nada por aqui ainda.'}</div>`}
    ${p ? '<p class="hint">Arraste pela alça para mudar a ordem.</p>' : ''}`;
}
function viewStats() {
  const st = state.stats;
  const r = resolverByKey();
  const entries = Object.entries(st.plays);
  const totalSecs = Object.values(st.days).reduce((a, b) => a + b, 0);
  const totalPlays = entries.reduce((a, [, v]) => a + (v.count || 0), 0);
  const topTracks = entries.filter(([, v]) => v.count).sort((a, b) => b[1].count - a[1].count).slice(0, 10);
  const byArtist = new Map(), byGenre = new Map();
  for (const [k, v] of entries) {
    const t = r.get(k); const artist = t ? t.artist : k.split('|')[0];
    byArtist.set(artist, (byArtist.get(artist) || 0) + (v.secs || 0));
    if (t && t.genre) byGenre.set(t.genre, (byGenre.get(t.genre) || 0) + (v.secs || 0));
  }
  const topArtists = [...byArtist].sort((a, b) => b[1] - a[1]).slice(0, 10);
  const topGenres = [...byGenre].sort((a, b) => b[1] - a[1]).slice(0, 6);
  const days = []; for (let i = 13; i >= 0; i--) { const d = new Date(Date.now() - i * 864e5); const k = d.toISOString().slice(0, 10); days.push([d, st.days[k] || 0]); }
  const maxDay = Math.max(60, ...days.map((d) => d[1]));
  const list = (rows, fmtV) => rows.length ? `<ol class="rank">${rows.map(([n, v]) => `<li><span>${n}</span><b>${fmtV(v)}</b></li>`).join('')}</ol>` : '<p class="sub">Ainda sem dados.</p>';
  return `<div class="src-head"><div><h1>Estatísticas</h1><p class="sub" style="margin:0">Tudo fica só neste computador.</p></div><button class="btn" data-clearstats>${IC.trash} Apagar histórico</button></div>
    <div class="kpis">
      <div class="kpi"><b>${fmtLong(totalSecs)}</b><span>de música ouvida</span></div>
      <div class="kpi"><b>${totalPlays.toLocaleString('pt-BR')}</b><span>vezes que músicas tocaram</span></div>
      <div class="kpi"><b>${entries.length.toLocaleString('pt-BR')}</b><span>músicas diferentes</span></div>
      <div class="kpi"><b>${state.favorites.size.toLocaleString('pt-BR')}</b><span>favoritas</span></div>
    </div>
    <div class="set-group wide"><h3>Últimos 14 dias</h3>
      <div class="bars" role="img" aria-label="Minutos ouvidos por dia nos últimos 14 dias">${days.map(([d, v]) => `<div class="bar" title="${d.toLocaleDateString('pt-BR')}: ${fmtLong(v)}"><i style="height:${Math.max(2, (v / maxDay) * 100)}%"></i><span>${d.getDate()}</span></div>`).join('')}</div></div>
    <div class="two">
      <div class="set-group"><h3>Músicas mais tocadas</h3>${list(topTracks.map(([k, v]) => { const t = r.get(k); return [esc(t ? `${t.title} — ${t.artist}` : k.split('|').slice(0, 2).reverse().join(' — ')), v.count]; }), (v) => v + '×')}</div>
      <div class="set-group"><h3>Artistas mais ouvidos</h3>${list(topArtists.map(([n, v]) => [esc(n), v]), fmtLong)}</div>
    </div>
    ${topGenres.length ? `<div class="set-group wide"><h3>Gêneros</h3>${list(topGenres.map(([n, v]) => [esc(n), v]), fmtLong)}</div>` : ''}`;
}
function lyricsHtml(t) {
  const L = state.lyrics;
  if (!L || L.trackId !== t.id || L.loading) return `<div class="ly-empty">Procurando a letra…</div>`;
  if (!L.lines.length) return `<div class="ly-empty">Sem letra para esta música.<br><small>O app procura a letra embutida no arquivo e um .lrc com o mesmo nome da música.</small><br><br><button class="btn" data-lyr="choose">Escolher arquivo de letra (.lrc ou .txt)</button></div>`;
  const from = { app: 'escolhida por você', lrc: 'do arquivo .lrc', embutida: 'embutida na música' }[L.from] || '';
  return `<div class="ly-lines ${L.synced ? 'synced' : ''}">${L.lines.map((l, i) => `<p class="ly" data-ly="${i}" ${L.synced ? `data-seekto="${l.t}"` : ''}>${esc(l.text) || '♪'}</p>`).join('')}</div>
    <div class="ly-foot">Letra ${from}${L.synced ? ' · sincronizada' : ''} · <button class="linkbtn" data-lyr="choose">trocar</button>${L.from === 'app' ? ` · <button class="linkbtn" data-lyr="remove">remover</button>` : ''}</div>`;
}
function npTool(id, icon, label, on) { return `<button class="np-tool ${on ? 'on' : ''}" data-npt="${id}" title="${label}" aria-label="${label}" ${on != null ? `aria-pressed="${!!on}"` : ''}>${icon}</button>`; }
function viewNowPlaying() {
  const map = byId();
  const t = map.get(state.queue[state.qi]);
  if (!t) return `<h1>Tocando agora</h1><div class="empty">Nada tocando. Escolha um álbum ou uma música.</div>`;
  const upcoming = state.queue.slice(state.qi + 1).map((id) => map.get(id));
  const r = state.config.repeat;
  const d = audio.duration || t.duration || 0;
  const fav = isFav(t);
  const sp = state.config.speed;
  return `<div class="np-view">${t.coverUrl ? `<div class="np-bg" style="background-image:url('${esc(t.coverUrl)}')"></div>` : ''}
    <div class="np-tools">
      ${npTool('lyrics', IC.lyrics, 'Letra', state.npLyrics)}
      ${npTool('viz', IC.viz, 'Visualizador', state.vizOn)}
      <button class="np-tool" data-npt="speed" title="Velocidade (${String(sp).replace('.', ',')}x)" aria-label="Velocidade">${sp === 1 ? IC.speed : `<span class="sp">${String(sp).replace('.', ',')}x</span>`}</button>
      ${npTool('mini', IC.mini, 'Mini player')}
      ${npTool('full', state.fullscreen ? IC.unfull : IC.full, state.fullscreen ? 'Sair da tela cheia' : 'Tela cheia')}
      ${npTool('queue', IC.queue, `Fila${upcoming.length ? ' (' + upcoming.length + ')' : ''}`, state.npQueue)}
    </div>
    <div class="np-stage ${state.npLyrics ? 'split' : ''}">
      <div class="np-main">
        ${coverHtml(t.coverUrl, 'Capa de ' + t.album)}
        <div class="np-titlebar"><div class="np-big">${esc(t.title)}</div><button class="ib big ${fav ? 'on' : ''}" data-fav="${t.id}" title="${fav ? 'Tirar das favoritas' : 'Favoritar'}" aria-label="${fav ? 'Tirar das favoritas' : 'Favoritar'}">${IC.heart}</button></div>
        <div class="np-artist">${esc(t.artist)} · ${esc(t.album)}</div>
        <div class="np-src">Tocando de: ${esc(t.sourceName)}</div>
        ${state.vizOn ? `<canvas id="viz" class="viz" width="1040" height="120" aria-hidden="true"></canvas>` : ''}
        <div class="np-seek"><span id="npCur">${fmt(audio.currentTime)}</span><input type="range" id="npSeek" min="0" max="1000" value="${d ? (audio.currentTime / d) * 1000 : 0}" aria-label="Posição da música"><span id="npDur">${fmt(d)}</span></div>
        <div class="np-ctrls">
          <button class="icon-btn small ${state.config.shuffle ? 'on' : ''}" data-npact="shuffle" aria-label="Aleatório" title="Aleatório">${IC.shuffle}</button>
          <button class="icon-btn" data-npact="prev" aria-label="Música anterior" title="Música anterior">${IC.prev}</button>
          <button class="icon-btn" data-npact="back10" aria-label="Voltar 10 segundos" title="Voltar 10 s">${IC.back10}</button>
          <button class="play-btn big" data-npact="play" aria-label="${audio.paused ? 'Tocar' : 'Pausar'}" title="${audio.paused ? 'Tocar' : 'Pausar'}"><svg viewBox="0 0 24 24" class="fill" id="npPlayIcon">${audio.paused ? PLAY : PAUSE}</svg></button>
          <button class="icon-btn" data-npact="fwd10" aria-label="Avançar 10 segundos" title="Avançar 10 s">${IC.fwd10}</button>
          <button class="icon-btn" data-npact="next" aria-label="Próxima música" title="Próxima música">${IC.next}</button>
          <button class="icon-btn small ${r !== 'off' ? 'on' : ''} ${r === 'one' ? 'one' : ''}" data-npact="repeat" aria-label="Repetir" title="${{ off: 'Repetir: desligado', all: 'Repetir: tudo', one: 'Repetir: esta música' }[r]}">${IC.repeat}<span class="rep1">1</span></button>
        </div>
        <div class="np-vol">${IC.vol}<input type="range" id="npVol" min="0" max="100" value="${Math.round(audio.volume * 100)}" aria-label="Volume"></div>
      </div>
      ${state.npLyrics ? `<div class="np-lyrics" id="npLyrics">${lyricsHtml(t)}</div>` : ''}
    </div>
    ${state.npQueue ? `<aside class="np-queue" aria-label="Fila"><div class="nq-head"><h3>A seguir</h3><button class="icon-btn small" data-npt="queue" aria-label="Fechar fila" title="Fechar fila">${IC.close}</button></div>
      ${upcoming.length ? trackRows(upcoming, { showAlbum: false, drag: 'queue' }) : '<div class="ly-empty">Nada depois desta música.</div>'}
      ${upcoming.length ? '<p class="hint">Arraste para mudar a ordem.</p>' : ''}</aside>` : ''}
  </div>`;
}
const scanLabel = (id) => {
  const p = state.scanProgress[id];
  if (p) return `Analisando ${p.done.toLocaleString('pt-BR')} de ${p.total.toLocaleString('pt-BR')}`;
  const s = state.sources.find((x) => x.id === id);
  return s && s.count == null ? 'Na fila' : 'Analisando…';
};
function viewSources() {
  const tag = (s) => s.type === 'network' ? 'NET' : s.type === 'removable' ? 'USB' : 'PC';
  const rows = state.sources.map((s) => `
    <div class="src-row">
      <div class="src-tag">${tag(s)}</div>
      <div class="info"><div class="nm">${esc(s.name)}</div><div class="pt">${esc(s.type === 'network' ? s.uri : s.type === 'removable' ? 'Detectado ao plugar · ' + s.path : s.path)}${s.error ? ' · ' + esc(s.error) : ''}</div></div>
      <div class="ct">${s.count != null ? s.count.toLocaleString('pt-BR') + ' músicas' : s.scanning ? 'Aguardando' : '—'}</div>
      <div class="status ${s.scanning ? 'scan' : s.available ? 'on' : 'off'}" data-status="${esc(s.id)}">${s.scanning ? scanLabel(s.id) : s.available ? 'Conectado' : 'Desconectado'}</div>
      ${s.auto ? '' : `<button class="btn" data-rename="${esc(s.id)}">Renomear</button><button class="btn" data-remove="${esc(s.id)}">Remover</button>`}
    </div>`).join('');
  return `<div class="src-head"><div><h1>Fontes de música</h1><p class="sub" style="margin:0">Tudo o que estiver aqui entra numa biblioteca só.</p></div>
      <button class="btn" data-addfolder>+ Adicionar pasta ou HD</button>
      <button class="btn primary" data-addnet>+ Adicionar PC da rede</button>
      <button class="btn" data-rescan>↻ Atualizar</button></div>
    <div class="progress-note">${esc(state.progress)}</div>
    <div class="src-list">${rows || `<div class="empty">Nenhuma fonte ainda.<br><br><button class="btn primary" data-welcome>Escolher pastas de música</button></div>`}</div>
    <div class="rules">
      <div class="rule"><b>Pendrives e HDs externos</b><p>Aparecem sozinhos quando você pluga. Quando desconecta, as músicas deles somem da biblioteca e voltam ao reconectar.</p></div>
      <div class="rule"><b>Músicas repetidas</b><p>A mesma música em dois lugares aparece uma vez só. Toca da cópia local quando ela existir.</p></div>
    </div>`;
}
const seg = (key, opts, cur) => `<div class="seg">${opts.map(([v, n]) => `<button class="${cur === v ? 'active' : ''}" data-set="${key}" data-val="${esc(v)}">${n}</button>`).join('')}</div>`;
const prettyKey = (k) => !k ? '—' : k.replace('ArrowRight', '→').replace('ArrowLeft', '←').replace('ArrowUp', '↑').replace('ArrowDown', '↓').replace('Space', 'Espaço').split('+').join(' + ');
function viewSettings() {
  const c = state.config; const th = c.theme; const eq = c.eq;
  const presets = { ...EQ_PRESETS, ...c.eqCustom };
  return `<h1>Configurações</h1><p class="sub">Tudo aqui é salvo na hora.</p>
    <div class="set-tabs">${[['look', 'Aparência'], ['sound', 'Som'], ['window', 'Janela'], ['keys', 'Atalhos'], ['about', 'Sobre']].map(([k, n]) => `<button class="tab ${state.setTab === k ? 'active' : ''}" data-settab="${k}">${n}</button>`).join('')}</div>
    ${state.setTab === 'look' ? `
    <div class="set-group"><h3>Tema</h3><p>Claro, escuro ou igual ao sistema.</p>${seg('appearance', [['dark', 'Escuro'], ['light', 'Claro'], ['system', 'Seguir o sistema']], c.appearance)}</div>
    <div class="set-group"><h3>Idioma</h3><p>Vale quando o app abre de novo.</p>${seg('language', [['sidera', 'O mesmo do Sidera'], ...window.sidera.lingua.linguas], c.language || 'sidera')}</div>
    <div class="set-group"><h3>Cores</h3><p>“Seguir o Sidera” usa as cores do Noctalia quando ele existir, e o azul Sidera quando não.</p>
      <div class="seg"><button class="${th.mode === 'sidera' ? 'active' : ''}" data-mode="sidera">Seguir o Sidera</button><button class="${th.mode === 'custom' ? 'active' : ''}" data-mode="custom">Cor própria</button></div>
      ${th.mode === 'custom' ? `<div class="swatches">${SWATCHES.map((s) => `<button class="sw ${th.accent === s ? 'active' : ''}" style="background:${s}" data-accent="${s}" aria-label="Cor ${s}" title="${s}"></button>`).join('')}<input type="color" id="customColor" value="${esc(th.accent)}" aria-label="Escolher outra cor"></div>` : `<p style="margin:12px 0 0">${state.systemTheme ? 'Cores do Noctalia encontradas e aplicadas.' : 'Noctalia não encontrado; usando o azul Sidera.'}</p>`}
      <label class="toggle"><input type="checkbox" id="coverAccent" ${th.coverAccent ? 'checked' : ''}> Puxar a cor de destaque da capa do álbum (como no Groove)</label></div>
    <div class="set-group"><h3>Tamanho das capas</h3><p>Na grade de álbuns, artistas e playlists.</p>${seg('gridSize', [['s', 'Pequenas'], ['m', 'Médias'], ['l', 'Grandes']], c.gridSize)}</div>
    <div class="set-group"><h3>Menu lateral</h3><p>Também dá para alternar pelo botão ☰ no topo do menu.</p>
      <div class="seg"><button class="${!c.sidebarCollapsed ? 'active' : ''}" data-side="full">Ícones e nomes</button><button class="${c.sidebarCollapsed ? 'active' : ''}" data-side="icons">Só ícones</button></div></div>
    <div class="set-group"><h3>Visualizador</h3><p>Aparece no Tocando agora pelo botão de barras.</p>${seg('visualizer', [['bars', 'Barras'], ['wave', 'Ondas']], c.visualizer)}</div>` : ''}
    ${state.setTab === 'sound' ? `
    <div class="set-group wide"><h3>Equalizador</h3>
      <label class="toggle"><input type="checkbox" id="eqOn" ${eq.on ? 'checked' : ''}> Ligado</label>
      <div class="eq-top"><select id="eqPreset" aria-label="Predefinição">${Object.keys(presets).map((n) => `<option ${eq.preset === n ? 'selected' : ''}>${esc(n)}</option>`).join('')}${presets[eq.preset] ? '' : '<option selected>Personalizado</option>'}</select>
        <button class="btn" data-eqsave>Salvar como predefinição</button>${c.eqCustom[eq.preset] ? `<button class="btn" data-eqdel>Excluir “${esc(eq.preset)}”</button>` : ''}</div>
      <div class="eq ${eq.on ? '' : 'off'}">
        <div class="eq-band pre"><span class="v" id="eqPreV">${eq.pre > 0 ? '+' : ''}${eq.pre} dB</span><input type="range" class="eqs" id="eqPre" min="-12" max="12" step="1" value="${eq.pre}" aria-label="Pré-amplificação"><span>Pré</span></div>
        ${EQ_FREQS.map((f, i) => `<div class="eq-band"><span class="v" id="eqV${i}">${eq.gains[i] > 0 ? '+' : ''}${eq.gains[i]}</span><input type="range" class="eqs" data-band="${i}" min="-12" max="12" step="1" value="${eq.gains[i]}" aria-label="${f < 1000 ? f + ' Hz' : f / 1000 + ' kHz'}"><span>${f < 1000 ? f : f / 1000 + 'k'}</span></div>`).join('')}
      </div></div>
    <div class="set-group"><h3>Passagem entre músicas</h3>${seg('transition', [['gapless', 'Sem pausa'], ['crossfade', 'Crossfade']], c.transition)}
      ${c.transition === 'crossfade' ? `<div class="slider-row"><span>Duração</span><input type="range" id="crossfade" min="1" max="12" step="1" value="${c.crossfade}"><b id="cfV">${c.crossfade} s</b></div>` : ''}</div>
    <div class="set-group"><h3>Igualar volume (ReplayGain)</h3><p>Usa as tags de ReplayGain dos arquivos. Músicas sem a tag tocam no volume normal.</p>${seg('replayGain', [['off', 'Desligado'], ['track', 'Por música'], ['album', 'Por álbum']], c.replayGain)}</div>
    <div class="set-group"><h3>Velocidade</h3>${seg('speed', [0.5, 0.75, 1, 1.25, 1.5, 2].map((v) => [v, String(v).replace('.', ',') + 'x']), c.speed)}</div>
    <div class="set-group"><h3>Saída de áudio</h3><p>Fone, caixa Bluetooth, HDMI… “Padrão do sistema” segue o que estiver escolhido no painel.</p>
      <select id="outDev" aria-label="Saída de áudio"><option value="">Padrão do sistema</option>${(state.devices || []).map((d, i) => `<option value="${esc(d.deviceId)}" ${c.outputDevice === d.deviceId ? 'selected' : ''}>${esc(d.label || 'Saída ' + (i + 1))}</option>`).join('')}</select></div>` : ''}
    ${state.setTab === 'window' ? `
    <div class="set-group"><h3>Ao fechar a janela</h3>${seg('closeToTray', [[true, 'Continuar tocando na bandeja'], [false, 'Fechar o app']], c.closeToTray)}<p style="margin-top:10px">Para sair de vez com a bandeja ligada: menu da bandeja › Sair.</p></div>
    <div class="set-group"><h3>Notificação ao trocar de música</h3>
      <p>${state.noctalia ? 'Noctalia detectado: o painel já mostra a música, por isso ela vem desligada.' : 'Aparece só quando a janela não está em foco.'}</p>
      ${seg('notifications', [[true, 'Ligada'], [false, 'Desligada']], c.notifications)}</div>` : ''}
    ${state.setTab === 'keys' ? `
    <div class="set-group wide"><h3>Atalhos de teclado</h3><p>Clique em “Alterar” e aperte a nova combinação. Esc cancela.</p>
      <table class="keys"><tbody>${Object.entries(ACTIONS).map(([k, [n, def]]) => { const cur = c.shortcuts[k] ?? def; return `<tr><td>${n}</td><td><kbd>${esc(prettyKey(cur))}</kbd></td><td><button class="btn small" data-setkey="${k}">${state.capture === k ? 'Aperte as teclas…' : 'Alterar'}</button>${cur ? ` <button class="btn small" data-clearkey="${k}">Remover</button>` : ''}</td></tr>`; }).join('')}</tbody></table>
      <button class="btn" data-resetkeys style="margin-top:14px">Restaurar padrões</button></div>` : ''}
    ${state.setTab === 'about' ? `<div class="set-group"><h3>Sobre</h3><p style="margin:0;line-height:1.7">Sidera Música ${window.sidera.lingua.versao} · um produto EduNasc.<br>Configurações em ~/.config/sidera-musica<br>Playlists, favoritas, estatísticas e letras em ~/.local/share/sidera-musica<br>Capas em ~/.cache/sidera-musica</p></div>` : ''}`;
}

function render() {
  const views = { library: viewLibrary, recent: viewRecent, playlists: viewPlaylists, stats: viewStats, nowplaying: viewNowPlaying, sources: viewSources, settings: viewSettings };
  const main = $('#main');
  const keep = main.scrollTop;
  main.innerHTML = views[state.view]();
  if (state._keepScroll) main.scrollTop = keep;
  state._keepScroll = false;
  $$('.nav').forEach((n) => n.classList.toggle('active', n.dataset.view === state.view));
  document.body.classList.toggle('np-mode', state.view === 'nowplaying' && state.qi >= 0);
  if (state.view === 'nowplaying') { syncLyrics(true); bindNowPlaying(); startViz(); }
  paintAll(main);
}
function go(view) { state.view = view; state.detail = null; if (view === 'settings' && !state.setTab) state.setTab = 'look'; render(); $('#main').scrollTop = 0; }

// ---------- reprodução ----------
const LOOP = { off: 'None', all: 'Playlist', one: 'Track' };
const current = () => byId().get(state.queue[state.qi]);
function peekNextIndex() {
  if (!state.queue.length) return -1;
  if (state.config.repeat === 'one') return state.qi;
  if (state.qi < state.queue.length - 1) return state.qi + 1;
  return state.config.repeat === 'all' ? 0 : -1;
}
engine.nextProvider = () => {
  const i = peekNextIndex(); if (i < 0) return null;
  const t = byId().get(state.queue[i]); if (!t) return null;
  return { url: t.url, gain: replayGain(t, state.config.replayGain), index: i };
};
engine.addEventListener('advance', (e) => { // a música seguinte começou sozinha (sem pausa / crossfade)
  finishListen();
  state.qi = e.detail.index;
  onTrackChanged(current());
});
function playList(ids, start = 0) {
  if (!ids.length) return;
  let q = [...ids];
  if (state.config.shuffle) { const first = q.splice(start, 1)[0]; for (let i = q.length - 1; i > 0; i--) { const j = Math.floor(Math.random() * (i + 1)); [q[i], q[j]] = [q[j], q[i]]; } q.unshift(first); start = 0; }
  state.queue = q; state.qi = start; loadCurrent(true);
}
function queueChanged() { engine.resetNext(); }
function loadCurrent(autoplay) {
  const t = current();
  if (!t) return;
  finishListen();
  engine.load(t.url, replayGain(t, state.config.replayGain));
  if (autoplay) engine.play().catch(() => {});
  onTrackChanged(t);
}
function onTrackChanged(t) {
  $('#npTitle').textContent = t.title; $('#miniTitle').textContent = t.title;
  $('#npSub').textContent = `${t.artist} · ${t.album}`; $('#miniSub').textContent = t.artist;
  const bg = t.coverUrl ? `url("${t.coverUrl}")` : '';
  $('#npCover').style.backgroundImage = bg; $('#miniCover').style.backgroundImage = bg;
  document.title = `${t.title} — Sidera Música`;
  if (state.config.theme.coverAccent) coverAccent(t.coverUrl);
  window.sidera.mpris({ meta: { id: t.id, title: t.title, artist: t.artist, albumArtist: t.albumArtist, album: t.album, duration: t.duration, cover: t.cover, path: t.path, trackNo: t.trackNo }, position: 0 });
  window.sidera.trayUpdate({ title: t.title, artist: t.artist, playing: !audio.paused });
  if (state.config.notifications) window.sidera.notify({ title: t.title, body: `${t.artist} · ${t.album}`, icon: t.cover });
  startListen(t);
  syncFavButton();
  loadLyrics(t);
  if (['nowplaying', 'library', 'playlists'].includes(state.view)) { state._keepScroll = true; render(); }
}
function next() {
  if (!state.queue.length) return;
  if (state.qi < state.queue.length - 1) state.qi++;
  else state.qi = 0;
  loadCurrent(true);
}
function prev() {
  if (audio.currentTime > 4) { seekTo(0); return; }
  if (state.qi > 0) { state.qi--; loadCurrent(true); }
}
function seekTo(sec) {
  if (!audio.src) return;
  const d = audio.duration || 0;
  audio.currentTime = Math.max(0, d ? Math.min(d - 0.2, sec) : sec);
  window.sidera.mpris({ seeked: audio.currentTime });
}
function togglePlay() { if (!audio.src) { const v = visibleTracks(); if (v.length) playList(v.map((t) => t.id)); return; } audio.paused ? audio.play() : audio.pause(); }
function setVolume(v, save = true) {
  v = Math.max(0, Math.min(1, v));
  audio.volume = v; $('#volume').value = v * 100; paint($('#volume'));
  const nv = $('#npVol'); if (nv) { nv.value = v * 100; paint(nv); }
  window.sidera.mpris({ volume: v });
  if (save) { clearTimeout(setVolume.t); setVolume.t = setTimeout(() => saveConfig({ volume: v }), 500); }
}
async function toggleShuffle(v) { await saveConfig({ shuffle: v ?? !state.config.shuffle }); syncButtons(); }
async function cycleRepeat(to) {
  const o = ['off', 'all', 'one'];
  await saveConfig({ repeat: to || o[(o.indexOf(state.config.repeat) + 1) % 3] }); syncButtons(); queueChanged();
}
function syncPlayIcons() {
  const p = audio.paused;
  for (const id of ['#playIcon', '#miniPlayIcon', '#npPlayIcon']) { const el = $(id); if (el) el.innerHTML = p ? PLAY : PAUSE; }
  $('#btnPlay').setAttribute('aria-label', p ? 'Tocar' : 'Pausar'); $('#btnPlay').title = p ? 'Tocar' : 'Pausar';
  const nb = $('[data-npact="play"]'); if (nb) { nb.setAttribute('aria-label', p ? 'Tocar' : 'Pausar'); nb.title = p ? 'Tocar' : 'Pausar'; }
  window.sidera.mpris({ status: !audio.src ? 'Stopped' : p ? 'Paused' : 'Playing', position: audio.currentTime });
  const t = current(); window.sidera.trayUpdate(t ? { title: t.title, artist: t.artist, playing: !p } : null);
}
function syncFavButton() { const t = current(); const b = $('#btnFav'); b.classList.toggle('on', isFav(t)); b.title = isFav(t) ? 'Tirar das favoritas' : 'Favoritar'; b.setAttribute('aria-label', b.title); }
audio.addEventListener('play', syncPlayIcons);
audio.addEventListener('pause', syncPlayIcons);
audio.addEventListener('ended', () => { finishListen(); syncPlayIcons(); });
audio.addEventListener('error', () => { if (state.queue.length > 1) setTimeout(() => next(), 400); });
audio.addEventListener('loadedmetadata', () => { const el = $('#npDur'); if (el) el.textContent = fmt(audio.duration); });
let lastPos = 0;
audio.addEventListener('timeupdate', () => {
  const d = audio.duration || 0, c = audio.currentTime;
  $('#tCur').textContent = fmt(c); $('#tDur').textContent = fmt(d);
  if (!seeking) { $('#seek').value = d ? (c / d) * 1000 : 0; paint($('#seek')); }
  $('#miniFill').style.width = d ? (c / d) * 100 + '%' : '0';
  const ns = $('#npSeek');
  if (ns && !npSeeking) { ns.value = d ? (c / d) * 1000 : 0; paint(ns); $('#npCur').textContent = fmt(c); $('#npDur').textContent = fmt(d); }
  syncLyrics();
  tickListen(c);
  if (Math.abs(c - lastPos) >= 1) { lastPos = c; window.sidera.mpris({ position: c }); }
});
let seeking = false, npSeeking = false;
$('#seek').addEventListener('input', () => { seeking = true; });
$('#seek').addEventListener('change', (e) => { if (audio.duration) seekTo((e.target.value / 1000) * audio.duration); seeking = false; });
$('#volume').addEventListener('input', (e) => setVolume(e.target.value / 100));
$('#btnPlay').onclick = togglePlay; $('#btnNext').onclick = () => next(); $('#btnPrev').onclick = prev;
$('#btnShuffle').onclick = () => toggleShuffle();
$('#btnRepeat').onclick = () => cycleRepeat();
$('#btnMini').onclick = () => setMini(true);
$('#btnFav').onclick = () => toggleFav(current());
$('.np-info').onclick = () => go('nowplaying');
$$('.mini [data-act]').forEach((b) => b.onclick = () => ({ prev, next: () => next(), play: togglePlay, expand: () => setMini(false) })[b.dataset.act]());

function bindNowPlaying() {
  const ns = $('#npSeek'), nv = $('#npVol');
  if (ns) {
    ns.oninput = () => { npSeeking = true; if (audio.duration) $('#npCur').textContent = fmt((ns.value / 1000) * audio.duration); };
    ns.onchange = () => { if (audio.duration) seekTo((ns.value / 1000) * audio.duration); npSeeking = false; };
  }
  if (nv) nv.oninput = () => setVolume(nv.value / 100);
}
function npAction(a) {
  ({
    play: togglePlay, prev, next: () => next(),
    back10: () => seekTo(audio.currentTime - 10), fwd10: () => seekTo(audio.currentTime + 10),
    shuffle: async () => { await toggleShuffle(); render(); }, repeat: async () => { await cycleRepeat(); render(); },
  })[a]();
}
async function toggleFullscreen(on) {
  state.fullscreen = await window.sidera.fullscreen(on);
  document.body.classList.toggle('np-full', state.fullscreen);
  if (state.fullscreen && state.view !== 'nowplaying') go('nowplaying'); else { state._keepScroll = true; render(); }
}
function speedDialog() {
  const m = modal(`<h3>Velocidade</h3><p style="color:var(--soft);font-size:13px;margin:0 0 14px">O tom da voz é mantido.</p>
    <div class="seg">${[0.5, 0.75, 1, 1.25, 1.5, 2].map((v) => `<button class="${state.config.speed === v ? 'active' : ''}" data-sp="${v}">${String(v).replace('.', ',')}x</button>`).join('')}</div>
    <div class="actions"><button class="btn" id="spClose">Fechar</button></div>`);
  $$('[data-sp]', m.root).forEach((b) => b.onclick = async (e) => { e.stopPropagation(); await setSetting('speed', +b.dataset.sp); m.close(); });
  $('#spClose').onclick = m.close;
}

// comandos vindos do painel do sistema (MPRIS) e da bandeja
window.sidera.on('mpris:command', ({ cmd, arg }) => {
  if (cmd === 'play') { if (audio.src) audio.play(); else togglePlay(); }
  else if (cmd === 'pause') audio.pause();
  else if (cmd === 'playpause') togglePlay();
  else if (cmd === 'next') next();
  else if (cmd === 'prev') prev();
  else if (cmd === 'seekby') seekTo(audio.currentTime + arg);
  else if (cmd === 'seekto') seekTo(arg);
  else if (cmd === 'volume') setVolume(arg);
  else if (cmd === 'shuffle') toggleShuffle(!!arg).then(() => state.view === 'nowplaying' && render());
  else if (cmd === 'loop') cycleRepeat({ None: 'off', Playlist: 'all', Track: 'one' }[arg] || 'off').then(() => state.view === 'nowplaying' && render());
});

// ---------- estatísticas ----------
let listen = null;
function startListen(t) { listen = { key: trackKey(t), dur: t.duration || 0, secs: 0, last: null, counted: false }; }
function tickListen(c) {
  if (!listen || audio.paused) { if (listen) listen.last = c; return; }
  if (listen.last != null) { const dt = c - listen.last; if (dt > 0 && dt < 2) listen.secs += dt; }
  listen.last = c;
}
function finishListen() {
  if (!listen || listen.secs < 1) { listen = null; return; }
  const st = state.stats; const p = st.plays[listen.key] || (st.plays[listen.key] = { count: 0, secs: 0, last: 0 });
  p.secs += listen.secs;
  const day = new Date().toISOString().slice(0, 10);
  st.days[day] = (st.days[day] || 0) + listen.secs;
  if (listen.secs >= Math.min(30, (listen.dur || 60) * 0.5)) {
    p.count++; p.last = Date.now();
    st.history.push({ k: listen.key, ts: Date.now() });
    if (st.history.length > 500) st.history.splice(0, st.history.length - 500);
  }
  listen = null;
  persist('estatisticas');
}
window.addEventListener('beforeunload', finishListen);

// ---------- letras ----------
function parseLyrics(text) {
  const lines = [];
  let offset = 0, synced = false;
  const om = text.match(/\[offset:\s*([+-]?\d+)\]/i); if (om) offset = +om[1] / 1000;
  for (const raw of text.replace(/\r/g, '').split('\n')) {
    const tags = [...raw.matchAll(/\[(\d{1,3}):(\d{1,2}(?:[.:]\d{1,3})?)\]/g)];
    const content = raw.replace(/\[[^\]]*\]/g, '').replace(/<\d+:\d+(?:\.\d+)?>/g, '').trim();
    if (tags.length) { synced = true; for (const m of tags) lines.push({ t: Math.max(0, +m[1] * 60 + parseFloat(m[2].replace(':', '.')) - offset), text: content }); }
    else if (!/^\[[a-z]+:.*\]$/i.test(raw.trim())) lines.push({ t: null, text: content });
  }
  if (synced) return { synced, lines: lines.filter((l) => l.t != null).sort((a, b) => a.t - b.t) };
  while (lines.length && !lines[0].text) lines.shift();
  return { synced, lines };
}
async function loadLyrics(t, fn) {
  state.lyrics = { trackId: t.id, loading: true, lines: [] };
  if (state.view === 'nowplaying' && state.npLyrics) refreshLyrics();
  let r = await (fn || window.sidera.lyrics)(t.path);
  if (r === null && fn) r = await window.sidera.lyrics(t.path);
  if (!current() || current().id !== t.id) return;
  state.lyrics = { trackId: t.id, loading: false, from: r && r.from, ...(r ? parseLyrics(r.text) : { synced: false, lines: [] }) };
  if (state.view === 'nowplaying') refreshLyrics();
}
function refreshLyrics() { const box = $('#npLyrics'); const t = current(); if (box && t) { box.innerHTML = lyricsHtml(t); lastLy = -1; syncLyrics(true); } }
let lastLy = -1;
function syncLyrics(force) {
  const L = state.lyrics; const box = $('#npLyrics');
  if (!box || !L || !L.synced || L.loading) return;
  const c = audio.currentTime + 0.15;
  let i = -1;
  for (let k = 0; k < L.lines.length; k++) { if (L.lines[k].t <= c) i = k; else break; }
  if (i === lastLy && !force) return;
  lastLy = i;
  $$('.ly.active', box).forEach((el) => el.classList.remove('active'));
  const el = box.querySelector(`[data-ly="${i}"]`);
  if (el) { el.classList.add('active'); box.scrollTo({ top: el.offsetTop - box.clientHeight / 2 + el.offsetHeight / 2, behavior: force ? 'auto' : 'smooth' }); }
}

// ---------- visualizador ----------
let vizRaf = 0;
function startViz() {
  cancelAnimationFrame(vizRaf);
  const cv = $('#viz'); if (!cv) return;
  const g = cv.getContext('2d'); const an = engine.analyser;
  const freq = new Uint8Array(an.frequencyBinCount); const wave = new Uint8Array(an.fftSize);
  const N = 56; const smooth = new Float32Array(N);
  const draw = () => {
    if (!document.body.contains(cv)) return;
    const W = cv.width, H = cv.height; g.clearRect(0, 0, W, H);
    const accent = getComputedStyle(document.documentElement).getPropertyValue('--accent').trim() || '#5b8cff';
    if (state.config.visualizer === 'wave') {
      an.getByteTimeDomainData(wave);
      g.lineWidth = 3; g.strokeStyle = '#fff'; g.shadowColor = accent; g.shadowBlur = 12; g.beginPath();
      for (let i = 0; i < W; i++) { const v = wave[Math.floor((i / W) * wave.length)] / 128 - 1; const y = H / 2 + v * H * 0.45; i ? g.lineTo(i, y) : g.moveTo(i, y); }
      g.stroke();
    } else {
      an.getByteFrequencyData(freq);
      const bw = W / N; g.shadowBlur = 0;
      for (let i = 0; i < N; i++) {
        const lo = Math.floor(Math.pow(freq.length, i / N)), hi = Math.max(lo + 1, Math.floor(Math.pow(freq.length, (i + 1) / N)));
        let s = 0; for (let k = lo; k < hi && k < freq.length; k++) s = Math.max(s, freq[k]);
        smooth[i] = smooth[i] * 0.6 + (s / 255) * 0.4;
        const h = Math.max(3, smooth[i] * H);
        g.fillStyle = i % 2 ? accent : '#fff'; g.globalAlpha = 0.55 + smooth[i] * 0.45;
        g.fillRect(i * bw + bw * 0.18, (H - h) / 2, bw * 0.64, h);
      }
      g.globalAlpha = 1;
    }
    vizRaf = requestAnimationFrame(draw);
  };
  draw();
}

// ---------- atalhos ----------
function keyString(e) {
  const k = e.code === 'Space' ? 'Space' : e.key.length === 1 ? e.key.toUpperCase() : e.key;
  if (['Control', 'Shift', 'Alt', 'Meta'].includes(k)) return null;
  return [e.ctrlKey && 'Ctrl', e.altKey && 'Alt', e.shiftKey && 'Shift', e.metaKey && 'Super', k].filter(Boolean).join('+');
}
const shortcutOf = (a) => state.config.shortcuts[a] ?? ACTIONS[a][1];
function runAction(a) {
  ({
    playpause: togglePlay, next: () => next(), prev, fwd: () => seekTo(audio.currentTime + 10), back: () => seekTo(audio.currentTime - 10),
    volup: () => setVolume(audio.volume + 0.05), voldown: () => setVolume(audio.volume - 0.05),
    search: async () => { if (state.config.sidebarCollapsed) { await saveConfig({ sidebarCollapsed: false }); syncButtons(); } $('#search').focus(); },
    nowplaying: () => go('nowplaying'),
    lyrics: () => { state.npLyrics = !state.npLyrics || state.view !== 'nowplaying'; go('nowplaying'); },
    queue: () => { state.npQueue = !state.npQueue || state.view !== 'nowplaying'; go('nowplaying'); },
    mini: () => setMini(!document.body.classList.contains('mini-mode')),
    fullscreen: () => toggleFullscreen(),
    shuffle: async () => { await toggleShuffle(); if (state.view === 'nowplaying') render(); },
    repeat: async () => { await cycleRepeat(); if (state.view === 'nowplaying') render(); },
    favorite: () => toggleFav(current()),
  })[a]();
}
document.addEventListener('keydown', async (e) => {
  if (state.capture) {
    e.preventDefault();
    if (e.key === 'Escape') { state.capture = null; render(); return; }
    const k = keyString(e); if (!k) return;
    const sc = { ...state.config.shortcuts };
    for (const a of Object.keys(ACTIONS)) if (a !== state.capture && shortcutOf(a) === k) sc[a] = ''; // tira de quem já usava
    sc[state.capture] = k; state.capture = null;
    await saveConfig({ shortcuts: sc }); render(); return;
  }
  if (e.key === 'Escape' && state.fullscreen) { toggleFullscreen(false); return; }
  if (!$('#modalBg').hidden) return;
  const tg = e.target instanceof Element ? e.target : document.body;
  const typing = tg.matches('input:not([type=range]):not([type=checkbox]), select, textarea');
  const k = keyString(e); if (!k) return;
  for (const a of Object.keys(ACTIONS)) {
    if (shortcutOf(a) !== k) continue;
    if (typing && !k.includes('Ctrl') && !k.startsWith('F')) return; // digitando: só atalhos com Ctrl ou F1–F12
    e.preventDefault(); runAction(a); return;
  }
});

// ---------- arrastar para reordenar ----------
let dragFrom = null;
document.addEventListener('dragstart', (e) => {
  const tr = e.target.closest('tr[data-drag]'); if (!tr) return;
  dragFrom = { kind: tr.dataset.drag, idx: +tr.dataset.idx };
  tr.classList.add('dragging'); e.dataTransfer.effectAllowed = 'move';
  e.dataTransfer.setData('text/plain', String(dragFrom.idx));
});
document.addEventListener('dragover', (e) => {
  const tr = e.target.closest('tr[data-drag]'); if (!tr || !dragFrom || tr.dataset.drag !== dragFrom.kind) return;
  e.preventDefault();
  $$('tr.drop-above, tr.drop-below').forEach((x) => x.classList.remove('drop-above', 'drop-below'));
  const r = tr.getBoundingClientRect(); tr.classList.add(e.clientY < r.top + r.height / 2 ? 'drop-above' : 'drop-below');
});
document.addEventListener('drop', (e) => {
  const tr = e.target.closest('tr[data-drag]'); if (!tr || !dragFrom || tr.dataset.drag !== dragFrom.kind) return;
  e.preventDefault();
  let to = +tr.dataset.idx + (tr.classList.contains('drop-below') ? 1 : 0);
  const from = dragFrom.idx; if (to > from) to--;
  if (dragFrom.kind === 'pl') {
    const p = state.playlists.find((x) => x.id === state.detail.id);
    const [it] = p.items.splice(from, 1); p.items.splice(to, 0, it); persist('playlists');
  } else if (dragFrom.kind === 'queue') {
    const base = state.qi + 1; const [id] = state.queue.splice(base + from, 1); state.queue.splice(base + to, 0, id); queueChanged();
  }
  state._keepScroll = true; render();
});
document.addEventListener('dragend', () => { dragFrom = null; $$('.dragging, .drop-above, .drop-below').forEach((x) => x.classList.remove('dragging', 'drop-above', 'drop-below')); });

// ---------- cliques ----------
const CLICKABLE = '[data-view],[data-tab],[data-album],[data-artist],[data-group],[data-folder],[data-playfolder],[data-playgroup],[data-back],[data-fav],[data-addpl],[data-addalbum],[data-edit],[data-editalbum],[data-plremove],[data-openpl],[data-newpl],[data-importpl],[data-playpl],[data-exportpl],[data-renamepl],[data-deletepl],[data-clearstats],[data-play],[data-playalbum],[data-playall],[data-filter],[data-go],[data-addfolder],[data-addnet],[data-remove],[data-rename],[data-rescan],[data-welcome],[data-npt],[data-npact],[data-lyr],[data-seekto],[data-mode],[data-accent],[data-side],[data-set],[data-settab],[data-setkey],[data-clearkey],[data-resetkeys],[data-eqsave],[data-eqdel]';
document.addEventListener('click', async (e) => {
  const el = e.target.closest(CLICKABLE);
  if (!el || el.closest('.modal')) return;
  e.preventDefault();
  const d = el.dataset; const map = byId();
  if (d.npt) {
    if (d.npt === 'mini') setMini(true);
    else if (d.npt === 'full') toggleFullscreen();
    else if (d.npt === 'speed') speedDialog();
    else { if (d.npt === 'lyrics') state.npLyrics = !state.npLyrics; else if (d.npt === 'viz') state.vizOn = !state.vizOn; else state.npQueue = !state.npQueue; state._keepScroll = true; render(); }
  }
  else if (d.npact) npAction(d.npact);
  else if (d.seekto) seekTo(+d.seekto);
  else if (d.lyr) { const t = current(); if (t) loadLyrics(t, d.lyr === 'choose' ? window.sidera.chooseLyrics : window.sidera.removeLyrics); }
  else if (d.fav) toggleFav(map.get(d.fav));
  else if (d.addpl) addToPlaylistDialog([map.get(d.addpl)].filter(Boolean));
  else if (d.addalbum) { const a = groupAlbums(state.tracks).find((x) => x.key === d.addalbum); if (a) addToPlaylistDialog(a.tracks); }
  else if (d.edit) tagEditor([map.get(d.edit)].filter(Boolean), false);
  else if (d.editalbum) { const a = groupAlbums(state.tracks).find((x) => x.key === d.editalbum); if (a) tagEditor(a.tracks, true); }
  else if (d.plremove) { const p = state.playlists.find((x) => x.id === state.detail.id); p.items.splice(+d.plremove, 1); persist('playlists'); state._keepScroll = true; render(); }
  else if (d.view) go(d.view);
  else if (d.go) go(d.go);
  else if (d.settab) { state.setTab = d.settab; state.capture = null; render(); if (d.settab === 'sound') listDevices(); }
  else if (d.tab) { state.tab = d.tab; state.detail = null; state.folder = null; render(); }
  else if (d.album) { state.view = 'library'; state.detail = { type: 'album', key: d.album }; render(); $('#main').scrollTop = 0; }
  else if (d.artist) { state.detail = { type: 'artist', name: d.artist }; render(); $('#main').scrollTop = 0; }
  else if (d.group) { state.detail = { type: d.group, name: d.name }; render(); $('#main').scrollTop = 0; }
  else if (d.folder != null) { state.folder = d.folder || null; render(); $('#main').scrollTop = 0; }
  else if (d.playfolder) playList(state.tracks.filter((t) => t.path.startsWith(d.playfolder + '/')).sort((a, b) => a.path.localeCompare(b.path)).map((t) => t.id));
  else if (d.playgroup) playList(groupAlbums(state.tracks.filter((t) => t[d.playgroup] === d.name)).flatMap((a) => a.tracks).map((t) => t.id));
  else if (d.back != null) { state.detail = null; render(); }
  else if (d.filter) { state.filter = d.filter; render(); }
  else if (d.openpl) { state.view = 'playlists'; state.detail = { type: 'playlist', id: d.openpl }; render(); $('#main').scrollTop = 0; }
  else if (d.newpl != null) { const name = await promptDialog('Nova playlist', ''); if (name) { state.playlists.push({ id: uid(), name, items: [], created: Date.now() }); persist('playlists'); render(); } }
  else if (d.importpl != null) importPlaylists();
  else if (d.playpl) { const ts = playlistTracks(d.playpl).filter(Boolean); if (ts.length) { const ids = ts.map((t) => t.id); if (d.shuffle) { await saveConfig({ shuffle: true }); syncButtons(); } playList(ids, d.shuffle ? Math.floor(Math.random() * ids.length) : 0); } }
  else if (d.exportpl) exportPlaylist(d.exportpl);
  else if (d.renamepl) { const p = state.playlists.find((x) => x.id === d.renamepl); const n = await promptDialog('Renomear playlist', p.name); if (n) { p.name = n; persist('playlists'); render(); } }
  else if (d.deletepl) { const p = state.playlists.find((x) => x.id === d.deletepl); if (await confirmDialog('Excluir playlist', `Excluir “${p.name}”? As músicas continuam na biblioteca.`, 'Excluir')) { state.playlists = state.playlists.filter((x) => x !== p); persist('playlists'); state.detail = null; render(); } }
  else if (d.clearstats != null) { if (await confirmDialog('Apagar histórico', 'Apagar todas as estatísticas e o histórico? As favoritas e playlists continuam.', 'Apagar')) { state.stats = { plays: {}, days: {}, history: [] }; persist('estatisticas'); render(); } }
  else if (d.play && el.closest('.np-queue')) { state.qi = state.queue.indexOf(d.play, state.qi + 1); loadCurrent(true); }
  else if (d.play) {
    const rows = $$('[data-play]', el.closest('tbody')).map((r) => r.dataset.play);
    playList(rows, rows.indexOf(d.play));
  }
  else if (d.playalbum) { const a = groupAlbums(state.tracks).find((x) => x.key === d.playalbum); if (a) playList(a.tracks.map((t) => t.id)); }
  else if (d.playall) playList([...visibleTracks()].sort((a, b) => a.title.localeCompare(b.title)).map((t) => t.id));
  else if (d.addfolder != null) {
    const r = await window.sidera.addFolder();
    if (r && !r.ok) notice('Pasta não adicionada', r.error);
    else if (r) { if (r.merged && r.merged.length) notice('Pasta adicionada', `Ela já inclui: ${r.merged.join(', ')}. Essas fontes foram juntadas a ela.`); rescan(); }
  }
  else if (d.welcome != null) welcome();
  else if (d.addnet != null) openNetworkDialog();
  else if (d.remove) {
    await window.sidera.removeSource(d.remove);
    state.sources = state.sources.filter((s) => s.id !== d.remove);
    state.tracks = state.tracks.filter((t) => t.sourceId !== d.remove);
    if (state.filter === d.remove) state.filter = 'all';
    render(); rescan();
  }
  else if (d.rename) { const s = state.sources.find((x) => x.id === d.rename); const name = await promptDialog('Renomear fonte', s ? s.name : ''); if (name) { await window.sidera.renameSource(d.rename, name); rescan(); } }
  else if (d.rescan != null) rescan();
  else if (d.mode) { await saveConfig({ theme: { ...state.config.theme, mode: d.mode } }); applyTheme(); render(); }
  else if (d.accent) { await saveConfig({ theme: { ...state.config.theme, accent: d.accent } }); applyTheme(); render(); }
  else if (d.side) { await saveConfig({ sidebarCollapsed: d.side === 'icons' }); syncButtons(); render(); }
  else if (d.set) { let v = d.val; if (v === 'true') v = true; else if (v === 'false') v = false; else if (!isNaN(+v) && d.set === 'speed') v = +v; await setSetting(d.set, v); }
  else if (d.setkey) { state.capture = d.setkey; render(); }
  else if (d.clearkey) { await saveConfig({ shortcuts: { ...state.config.shortcuts, [d.clearkey]: '' } }); render(); }
  else if (d.resetkeys != null) { await saveConfig({ shortcuts: {} }); render(); }
  else if (d.eqsave != null) { const n = await promptDialog('Nome da predefinição', ''); if (n) { await saveConfig({ eqCustom: { ...state.config.eqCustom, [n]: [...state.config.eq.gains] }, eq: { ...state.config.eq, preset: n } }); render(); } }
  else if (d.eqdel != null) { const c = { ...state.config.eqCustom }; delete c[state.config.eq.preset]; await saveConfig({ eqCustom: c, eq: { ...state.config.eq, preset: 'Normal', gains: [...EQ_PRESETS.Normal] } }); applyAudio(); render(); }
});
document.addEventListener('change', async (e) => {
  const id = e.target.id;
  if (id === 'sort') { state.sort = e.target.value; render(); }
  else if (id === 'customColor') { await saveConfig({ theme: { ...state.config.theme, accent: e.target.value } }); applyTheme(); render(); }
  else if (id === 'coverAccent') {
    await saveConfig({ theme: { ...state.config.theme, coverAccent: e.target.checked } });
    if (e.target.checked) { const t = current(); coverAccent(t && t.coverUrl); } else { state.coverColor = null; applyTheme(); }
  }
  else if (id === 'eqOn') { await saveConfig({ eq: { ...state.config.eq, on: e.target.checked } }); applyAudio(); render(); }
  else if (id === 'eqPreset') { const p = { ...EQ_PRESETS, ...state.config.eqCustom }[e.target.value]; if (p) { await saveConfig({ eq: { ...state.config.eq, preset: e.target.value, gains: [...p] } }); applyAudio(); render(); } }
  else if (id === 'crossfade') await setSetting('crossfade', +e.target.value, true);
  else if (id === 'outDev') await setSetting('outputDevice', e.target.value, true);
  else if (e.target.classList.contains('eqs')) await saveConfig({ eq: { ...state.config.eq } });
});
document.addEventListener('input', (e) => {
  const t = e.target;
  if (t.classList.contains('eqs')) {
    const eq = state.config.eq;
    if (t.id === 'eqPre') { eq.pre = +t.value; $('#eqPreV').textContent = `${eq.pre > 0 ? '+' : ''}${eq.pre} dB`; }
    else { const i = +t.dataset.band; eq.gains[i] = +t.value; $('#eqV' + i).textContent = `${eq.gains[i] > 0 ? '+' : ''}${eq.gains[i]}`; if (eq.preset !== 'Personalizado') { eq.preset = 'Personalizado'; const sel = $('#eqPreset'); if (sel && !$$('option', sel).some((o) => o.value === 'Personalizado')) sel.add(new Option('Personalizado', 'Personalizado', true, true)); else if (sel) sel.value = 'Personalizado'; } }
    applyAudio();
  }
  if (t.id === 'crossfade') $('#cfV').textContent = t.value + ' s';
});
$('#toggleSide').onclick = async () => { await saveConfig({ sidebarCollapsed: !state.config.sidebarCollapsed }); syncButtons(); if (state.view === 'settings') render(); };
$('.search').addEventListener('click', async () => { if (state.config.sidebarCollapsed) { await saveConfig({ sidebarCollapsed: false }); syncButtons(); $('#search').focus(); } });
$('#search').addEventListener('input', (e) => { state.query = e.target.value; if (state.view !== 'library' && state.view !== 'recent') state.view = 'library'; state.detail = null; if (state.tab === 'folders') state.tab = 'songs'; render(); });

// ---------- configurações ----------
async function setSetting(key, value, quiet) {
  await saveConfig({ [key]: value });
  if (['speed', 'replayGain', 'transition', 'crossfade', 'outputDevice'].includes(key)) applyAudio();
  if (['appearance', 'gridSize'].includes(key)) applyTheme();
  if (!quiet) { state._keepScroll = true; render(); }
}
function applyAudio() {
  const c = state.config;
  engine.setEq(c.eq.on, c.eq.gains, c.eq.pre);
  engine.playbackRate = c.speed;
  engine.transition = { mode: c.transition, seconds: c.transition === 'crossfade' ? c.crossfade : 0 };
  const t = current(); if (t) engine.setTrackGain(replayGain(t, c.replayGain));
  engine.setSink(c.outputDevice);
  queueChanged();
}
async function listDevices() {
  try { state.devices = (await navigator.mediaDevices.enumerateDevices()).filter((d) => d.kind === 'audiooutput' && d.deviceId !== 'default' && d.deviceId !== 'communications'); } catch { state.devices = []; }
  if (state.view === 'settings' && state.setTab === 'sound') { state._keepScroll = true; render(); }
}
function syncButtons() {
  $('#btnShuffle').classList.toggle('on', !!state.config.shuffle);
  const r = state.config.repeat;
  $('#btnRepeat').classList.toggle('on', r !== 'off'); $('#btnRepeat').classList.toggle('one', r === 'one');
  document.body.classList.toggle('collapsed', !!state.config.sidebarCollapsed);
  window.sidera.mpris({ shuffle: !!state.config.shuffle, loop: LOOP[r] || 'None' });
}
function setMini(on) { document.body.classList.toggle('mini-mode', on); window.sidera.mini(on); }
async function saveConfig(patch) { state.config = withDefaults(await window.sidera.setConfig(patch)); }
function withDefaults(c) { return { ...DEFAULTS, ...c, eq: { ...DEFAULTS.eq, ...(c.eq || {}) }, eqCustom: c.eqCustom || {}, shortcuts: c.shortcuts || {} }; }

// ---------- playlists: importar, exportar, adicionar ----------
function playlistTracks(id) { if (AUTO[id]) return AUTO[id].list(); const p = state.playlists.find((x) => x.id === id); const r = resolver(); return p ? p.items.map(r) : []; }
async function exportPlaylist(id) {
  const auto = AUTO[id]; const p = state.playlists.find((x) => x.id === id);
  const r = resolver();
  const items = auto ? auto.list().map(toItem) : p.items.map((it) => { const t = r(it); return t ? toItem(t) : it; });
  const file = await window.sidera.exportPlaylist(auto ? auto.name : p.name, items);
  if (file) notice('Playlist exportada', `Salva em ${file}. Cada música leva o caminho e também o artista, o título e o álbum, para ser achada mesmo se o arquivo mudar de lugar.`);
}
async function importPlaylists() {
  const lists = await window.sidera.importPlaylist();
  if (!lists.length) return;
  const r = resolver(); const msgs = [];
  for (const l of lists) {
    const items = l.items.map((it) => { const t = r(it); return t ? toItem(t) : it; });
    const found = l.items.filter((it) => r(it)).length;
    state.playlists.push({ id: uid(), name: l.name, items, created: Date.now() });
    msgs.push(`“${l.name}”: ${found} de ${l.items.length} músicas encontradas`);
  }
  persist('playlists'); state.view = 'playlists'; state.detail = null; render();
  notice('Playlist importada', msgs.join('. ') + '. As que não foram achadas ficam marcadas e aparecem sozinhas quando a música entrar na biblioteca.');
}
function addToPlaylistDialog(tracks) {
  if (!tracks.length) return;
  const m = modal(`<h3>Adicionar à playlist</h3><p style="color:var(--soft);font-size:13px;margin:0 0 12px">${tracks.length === 1 ? esc(tracks[0].title) : tracks.length + ' músicas'}</p>
    <div class="pl-pick">${state.playlists.map((p) => `<button class="btn" data-pick="${esc(p.id)}">${esc(p.name)} <small>${p.items.length}</small></button>`).join('') || '<p style="color:var(--muted);font-size:13px">Nenhuma playlist ainda.</p>'}</div>
    <div class="actions"><button class="btn" id="apNew">${IC.plus} Nova playlist</button><button class="btn" id="apQueue">Tocar a seguir</button><button class="btn" id="apClose">Fechar</button></div>`);
  const add = (p) => { p.items.push(...tracks.map(toItem)); persist('playlists'); m.close(); toast(`Adicionado a “${p.name}”`); if (state.view === 'playlists') render(); };
  $$('[data-pick]', m.root).forEach((b) => b.onclick = () => add(state.playlists.find((x) => x.id === b.dataset.pick)));
  $('#apNew').onclick = async () => { m.close(); const n = await promptDialog('Nova playlist', ''); if (n) { const p = { id: uid(), name: n, items: [], created: Date.now() }; state.playlists.push(p); p.items.push(...tracks.map(toItem)); persist('playlists'); toast(`Adicionado a “${n}”`); if (state.view === 'playlists') render(); } };
  $('#apQueue').onclick = () => { if (state.qi < 0) playList(tracks.map((t) => t.id)); else { state.queue.splice(state.qi + 1, 0, ...tracks.map((t) => t.id)); queueChanged(); toast('Vai tocar a seguir'); } m.close(); };
  $('#apClose').onclick = m.close;
}

// ---------- editor de tags ----------
function tagEditor(tracks, album) {
  if (!tracks.length) return;
  const t = tracks[0];
  let newCover = null;
  const f = (id, label, val, type = 'text') => `<label class="field">${label}<input id="${id}" type="${type}" value="${esc(val ?? '')}"></label>`;
  const m = modal(`<h3>${album ? 'Editar álbum' : 'Editar música'}</h3>
    <div class="tag-ed"><div class="tag-cover"><div id="tcPrev" class="cover">${t.coverUrl ? `<img src="${esc(t.coverUrl)}" alt="">` : IC.note}</div><button class="btn small" id="tcPick">Trocar capa</button></div>
    <div class="tag-fields">
      ${album ? '' : f('tTitle', 'Título', t.title)}
      ${album ? '' : f('tArtist', 'Artista', t.artist)}
      ${f('tAlbum', 'Álbum', t.album)}
      ${f('tAA', 'Artista do álbum', t.albumArtist)}
      <div class="two-f">${f('tGenre', 'Gênero', t.genre)}${f('tYear', 'Ano', t.year, 'number')}</div>
      ${album ? '' : `<div class="two-f">${f('tComp', 'Compositor', t.composer)}${f('tNo', 'Faixa', t.trackNo || '', 'number')}</div>`}
    </div></div>
    <p class="hint">${album ? `Vale para as ${tracks.length} músicas do álbum. ` : ''}As mudanças são gravadas direto no arquivo.</p>
    <div class="err" id="tErr"></div>
    <div class="actions"><button class="btn" id="tCancel">Cancelar</button><button class="btn primary" id="tSave">Salvar</button></div>`);
  $('#tcPick').onclick = async () => { const p = await window.sidera.chooseCover(); if (p) { newCover = p; $('#tcPrev').innerHTML = `<img src="file://${encodeURI(p)}" alt="">`; } };
  $('#tCancel').onclick = m.close;
  $('#tSave').onclick = async () => {
    const v = (id) => { const el = $('#' + id); return el ? el.value.trim() : null; };
    const fields = { album: v('tAlbum'), albumArtist: v('tAA'), genre: v('tGenre'), year: v('tYear') };
    if (!album) Object.assign(fields, { title: v('tTitle'), artist: v('tArtist'), composer: v('tComp'), trackNo: v('tNo') });
    $('#tSave').disabled = true; $('#tErr').textContent = 'Gravando…';
    const res = await window.sidera.writeTags(tracks.map((x) => x.path), fields, newCover);
    for (const r of res.results) {
      const i = state.tracks.findIndex((x) => x.path === r.path);
      if (i >= 0) state.tracks[i] = { ...state.tracks[i], ...r.track };
    }
    if (res.errors.length) { $('#tErr').textContent = 'Não deu para gravar: ' + res.errors.join('; '); $('#tSave').disabled = false; }
    else { m.close(); toast('Informações salvas'); }
    if (state.detail && state.detail.type === 'album' && res.results[0]) { const nt = state.tracks.find((x) => x.path === res.results[0].path); if (nt) state.detail.key = nt.albumArtist + ' — ' + nt.album; }
    const cur = current(); if (cur && res.results.some((r) => r.path === cur.path)) onTrackInfoUpdated(cur);
    state._keepScroll = true; render();
  };
}
function onTrackInfoUpdated(t) {
  $('#npTitle').textContent = t.title; $('#npSub').textContent = `${t.artist} · ${t.album}`; $('#miniTitle').textContent = t.title; $('#miniSub').textContent = t.artist;
  const bg = t.coverUrl ? `url("${t.coverUrl}")` : ''; $('#npCover').style.backgroundImage = bg; $('#miniCover').style.backgroundImage = bg;
  window.sidera.mpris({ meta: { id: t.id, title: t.title, artist: t.artist, albumArtist: t.albumArtist, album: t.album, duration: t.duration, cover: t.cover, path: t.path, trackNo: t.trackNo } });
}

// ---------- diálogos ----------
function modal(html) {
  const bg = $('#modalBg'); bg.innerHTML = `<div class="modal" role="dialog" aria-modal="true">${html}</div>`; bg.hidden = false;
  const close = () => { bg.hidden = true; bg.innerHTML = ''; };
  bg.onclick = (e) => { if (e.target === bg) close(); };
  bg.onkeydown = (e) => { if (e.key === 'Escape') close(); };
  setTimeout(() => { const f = bg.querySelector('input, button'); if (f) f.focus(); }, 0);
  return { root: bg, close };
}
function notice(title, text) {
  const m = modal(`<h3>${esc(title)}</h3><p style="color:var(--soft);font-size:14px;line-height:1.5;margin:0">${esc(text)}</p><div class="actions"><button class="btn primary" id="okN">OK</button></div>`);
  $('#okN').onclick = m.close;
}
function confirmDialog(title, text, ok) {
  return new Promise((resolve) => {
    const m = modal(`<h3>${esc(title)}</h3><p style="color:var(--soft);font-size:14px;line-height:1.5;margin:0">${esc(text)}</p><div class="actions"><button class="btn" id="cNo">Cancelar</button><button class="btn primary" id="cYes">${esc(ok)}</button></div>`);
    $('#cNo').onclick = () => { m.close(); resolve(false); };
    $('#cYes').onclick = () => { m.close(); resolve(true); };
  });
}
let toastTimer;
function toast(text) { let t = $('#toast'); if (!t) { t = document.createElement('div'); t.id = 'toast'; t.setAttribute('role', 'status'); document.body.appendChild(t); } t.textContent = text; t.classList.add('show'); clearTimeout(toastTimer); toastTimer = setTimeout(() => t.classList.remove('show'), 2200); }
async function welcome() {
  const cands = await window.sidera.musicCandidates();
  const picked = new Set(cands.slice(0, 1));
  const m = modal(`<h3>Bem-vindo ao Sidera Música</h3>
    <p style="color:var(--soft);font-size:14px;margin:0 0 16px">De onde vêm as suas músicas? Dá para mudar depois em Fontes de música.</p>
    <div id="wList">${cands.length ? cands.map((c, i) => `<label class="toggle" style="margin:0 0 10px"><input type="checkbox" data-cand="${i}" ${picked.has(c) ? 'checked' : ''}> ${esc(c)}</label>`).join('') : '<p style="color:var(--muted);font-size:13px">Nenhuma pasta Música ou Music encontrada.</p>'}</div>
    <button class="btn" id="wOther" style="margin-top:6px">+ Escolher outra pasta…</button>
    <div class="err" id="wMsg" style="color:var(--soft);margin-top:10px"></div>
    <div class="actions"><button class="btn" id="wSkip">Agora não</button><button class="btn primary" id="wGo">Começar</button></div>`);
  m.root.onclick = null;
  $$('[data-cand]', m.root).forEach((cb) => cb.onchange = () => { const c = cands[+cb.dataset.cand]; cb.checked ? picked.add(c) : picked.delete(c); });
  let added = 0;
  $('#wOther').onclick = async () => { const r = await window.sidera.addFolder(); if (r && r.ok) { added++; $('#wMsg').textContent = `Pasta adicionada (${added}).`; } else if (r) $('#wMsg').textContent = r.error; };
  const finish = async (useChoice) => { if (useChoice) for (const c of picked) await window.sidera.addFolderPath(c); await saveConfig({ firstRunDone: true }); m.close(); rescan(); };
  $('#wSkip').onclick = () => finish(false);
  $('#wGo').onclick = () => finish(true);
}
function promptDialog(title, value) {
  return new Promise((resolve) => {
    const m = modal(`<h3>${esc(title)}</h3><label class="field">Nome<input id="pv" value="${esc(value)}"></label><div class="actions"><button class="btn" id="pc">Cancelar</button><button class="btn primary" id="po">Salvar</button></div>`);
    $('#pv').focus(); $('#pv').select();
    $('#pv').onkeydown = (e) => { if (e.key === 'Enter') $('#po').click(); };
    $('#pc').onclick = () => { m.close(); resolve(null); };
    $('#po').onclick = () => { const v = $('#pv').value.trim(); m.close(); resolve(v); };
  });
}
function openNetworkDialog() {
  let proto = 'smb';
  const m = modal(`<h3>Adicionar PC da rede</h3>
    <div class="seg" style="margin-bottom:14px"><button class="active" data-p="smb">Pasta compartilhada (Samba)</button><button data-p="ssh">SSH</button></div>
    <label class="field">Nome para mostrar<input id="nName" placeholder="IdeaPad"></label>
    <label class="field">Endereço do PC<input id="nHost" placeholder="192.168.0.20 ou ideapad.local"></label>
    <label class="field"><span id="nFolderLbl">Compartilhamento e pasta</span><input id="nFolder" placeholder="Musica"></label>
    <label class="field">Usuário<input id="nUser"></label>
    <label class="field" id="nPassWrap">Senha (deixe vazio se não tiver)<input id="nPass" type="password"></label>
    <label class="toggle"><input type="checkbox" id="nRemember" checked> Lembrar a senha no chaveiro do sistema</label>
    <div class="err" id="nErr"></div>
    <div class="actions"><button class="btn" id="nCancel">Cancelar</button><button class="btn primary" id="nOk">Conectar</button></div>`);
  $$('[data-p]', m.root).forEach((b) => b.onclick = (e) => {
    e.stopPropagation(); proto = b.dataset.p;
    $$('[data-p]', m.root).forEach((x) => x.classList.toggle('active', x === b));
    $('#nFolderLbl').textContent = proto === 'ssh' ? 'Pasta no outro PC (ex.: home/usuario/Música)' : 'Compartilhamento e pasta';
    $('#nPassWrap').firstChild.textContent = proto === 'ssh' ? 'Senha do SSH (vazio se usar chave)' : 'Senha (deixe vazio se não tiver)';
  });
  $('#nCancel').onclick = m.close;
  $('#nOk').onclick = async () => {
    const s = { proto, name: $('#nName').value.trim(), host: $('#nHost').value.trim(), folder: $('#nFolder').value.trim(), user: $('#nUser').value.trim(), password: $('#nPass').value, remember: $('#nRemember').checked };
    if (!s.host) { $('#nErr').textContent = 'Informe o endereço do PC.'; return; }
    $('#nErr').textContent = 'Conectando…'; $('#nOk').disabled = true;
    const r = await window.sidera.addNetwork(s);
    $('#nOk').disabled = false;
    if (!r.ok) { $('#nErr').textContent = 'Não conectou: ' + r.error; return; }
    m.close(); rescan();
  };
}

// ---------- leitura das fontes ----------
let rescanTimer = null;
async function rescan() {
  state.scanning = true; state.progress = 'Procurando músicas nas fontes…'; state.scanProgress = {}; render();
  try {
    const r = await window.sidera.scan();
    if (!r) return;
    state.tracks = r.tracks; state.sources = r.sources; guardarNomes();
    if (state.filter !== 'all' && !state.sources.some((s) => s.id === state.filter && s.available)) state.filter = 'all';
    state.progress = '';
  } catch (err) { state.progress = 'Erro ao ler as fontes: ' + err.message; }
  state.scanning = false;
  state._keepScroll = true; render();
}
window.sidera.on('library:progress', (p) => {
  if (!state.scanning) return;
  state.scanProgress[p.sourceId] = p;
  state.progress = `Lendo ${p.source}: ${p.done.toLocaleString('pt-BR')} de ${p.total.toLocaleString('pt-BR')}`;
  const n = $('.progress-note'); if (n) n.textContent = state.progress;
  const st = document.querySelector(`[data-status="${CSS.escape(p.sourceId)}"]`); if (st) st.textContent = scanLabel(p.sourceId);
});
window.sidera.on('library:sources', (list) => { state.sources = list; if (state.view === 'sources') { state._keepScroll = true; render(); } });
let partialTimer = null;
window.sidera.on('library:partial', (tracks) => {
  state.tracks = tracks; guardarNomes();
  clearTimeout(partialTimer);
  partialTimer = setTimeout(() => { if (['library', 'recent'].includes(state.view) && $('#modalBg').hidden) { state._keepScroll = true; render(); } }, 300);
});
window.sidera.on('sources:changed', () => { clearTimeout(rescanTimer); rescanTimer = setTimeout(rescan, 1500); });
window.sidera.on('theme:changed', (t) => { state.systemTheme = t; applyTheme(); });

// Nomes que vêm das músicas não passam pela tradução (lingua.js).
function guardarNomes() {
  for (const t of state.tracks) preservar(t.title, t.artist, t.albumArtist, t.album, t.genre, t.composer);
  preservar(...(state.playlists || []).map((p) => p.name), ...(state.sources || []).map((s) => s.name));
}
(async function init() {
  state.config = withDefaults(await window.sidera.getConfig());
  state.systemTheme = await window.sidera.systemTheme();
  state.noctalia = await window.sidera.noctalia();
  if (state.config.notifications == null) await saveConfig({ notifications: !state.noctalia }); // com Noctalia vem desligada
  await loadUserData();
  setVolume(state.config.volume ?? 0.8, false);
  applyAudio(); syncButtons(); applyTheme(); render(); paintAll();
  if (!state.config.firstRunDone) { state.view = 'sources'; render(); welcome(); }
  else rescan();
})();
