const { contextBridge, ipcRenderer } = require('electron');

contextBridge.exposeInMainWorld('sidera', {
  lingua: ipcRenderer.sendSync('lingua'),
  getConfig: () => ipcRenderer.invoke('config:get'),
  setConfig: (patch) => ipcRenderer.invoke('config:set', patch),
  scan: () => ipcRenderer.invoke('library:scan'),
  systemTheme: () => ipcRenderer.invoke('theme:system'),
  addFolder: () => ipcRenderer.invoke('sources:addFolder'),
  addFolderPath: (p) => ipcRenderer.invoke('sources:addFolderPath', p),
  musicCandidates: () => ipcRenderer.invoke('music:candidates'),
  addNetwork: (s) => ipcRenderer.invoke('sources:addNetwork', s),
  removeSource: (id) => ipcRenderer.invoke('sources:remove', id),
  renameSource: (id, name) => ipcRenderer.invoke('sources:rename', id, name),
  lyrics: (p) => ipcRenderer.invoke('lyrics:get', p),
  chooseLyrics: (p) => ipcRenderer.invoke('lyrics:choose', p),
  removeLyrics: (p) => ipcRenderer.invoke('lyrics:remove', p),
  mpris: (u) => ipcRenderer.send('mpris:update', u),
  dataGet: (n) => ipcRenderer.invoke('data:get', n),
  dataSet: (n, v) => ipcRenderer.invoke('data:set', n, v),
  exportPlaylist: (name, items) => ipcRenderer.invoke('playlist:export', name, items),
  importPlaylist: () => ipcRenderer.invoke('playlist:import'),
  chooseCover: () => ipcRenderer.invoke('tags:chooseCover'),
  writeTags: (files, fields, cover) => ipcRenderer.invoke('tags:write', files, fields, cover),
  trayUpdate: (info) => ipcRenderer.send('tray:update', info),
  notify: (n) => ipcRenderer.send('notify', n),
  noctalia: () => ipcRenderer.invoke('system:noctalia'),
  fullscreen: (on) => ipcRenderer.invoke('window:fullscreen', on),
  showItem: (p) => ipcRenderer.invoke('shell:showItem', p),
  mini: (on) => ipcRenderer.invoke('window:mini', on),
  on: (ch, fn) => {
    const ok = ['library:progress', 'library:sources', 'library:partial', 'sources:changed', 'theme:changed', 'mpris:command'];
    if (ok.includes(ch)) ipcRenderer.on(ch, (_e, data) => fn(data));
  },
});
