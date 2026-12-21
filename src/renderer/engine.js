// Sidera Música — motor de áudio
// Dois elementos de áudio alternados (para "sem pausa" e crossfade) passando por:
// ganho de cada faixa (ReplayGain + fades) → equalizador 10 bandas → analisador → volume → saída.
// Por fora ele se comporta como um <audio>: src, play(), pause(), currentTime, duration, volume, eventos.
const EQ_FREQS = [31, 62, 125, 250, 500, 1000, 2000, 4000, 8000, 16000];
const EQ_PRESETS = {
  'Normal': [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
  'Grave forte': [6, 5, 4, 2, 0, 0, 0, 0, 0, 0],
  'Rock': [4, 3, 1, -1, -2, -1, 1, 3, 4, 4],
  'Pop': [-1, 1, 3, 4, 3, 0, -1, -1, 1, 2],
  'Vocal': [-2, -2, -1, 1, 3, 4, 3, 1, 0, -1],
  'Eletrônica': [5, 4, 1, 0, -2, 1, 0, 2, 4, 5],
  'Clássica': [3, 2, 1, 0, 0, 0, -1, 1, 2, 3],
  'Jazz': [3, 2, 1, 2, -1, -1, 0, 1, 2, 3],
  'Agudo forte': [0, 0, 0, 0, 0, 1, 2, 4, 5, 6],
  'Fone de ouvido': [3, 2, 0, -1, 0, 1, 2, 2, 3, 2],
};

class Engine extends EventTarget {
  constructor() {
    super();
    this.ctx = new AudioContext({ latencyHint: 'playback' });
    this.els = [new Audio(), new Audio()];
    this.cur = 0;
    this.trackGain = [];
    this.fadeTimer = null;
    this.transition = { mode: 'gapless', seconds: 6 };
    this.nextProvider = null; // () => { url, gain } | null
    this.pending = null;      // próxima faixa já carregada no outro elemento
    this.rate = 1;

    // corrente de áudio
    this.eq = EQ_FREQS.map((f, i) => {
      const b = this.ctx.createBiquadFilter();
      b.type = i === 0 ? 'lowshelf' : i === EQ_FREQS.length - 1 ? 'highshelf' : 'peaking';
      b.frequency.value = f; b.Q.value = 1.1; b.gain.value = 0;
      return b;
    });
    this.preamp = this.ctx.createGain();
    this.analyser = this.ctx.createAnalyser(); this.analyser.fftSize = 2048; this.analyser.smoothingTimeConstant = 0.78;
    this.master = this.ctx.createGain();
    this.bus = this.ctx.createGain();
    this.eqOn = false;
    this.bus.connect(this.preamp);
    this.preamp.connect(this.analyser);
    this.analyser.connect(this.master);
    this.master.connect(this.ctx.destination);

    this.els.forEach((el, i) => {
      el.preload = 'auto';
      el.preservesPitch = true;
      const src = this.ctx.createMediaElementSource(el);
      const g = this.ctx.createGain();
      src.connect(g); g.connect(this.bus);
      this.trackGain[i] = g;
      for (const ev of ['play', 'pause', 'timeupdate', 'loadedmetadata', 'error', 'seeked']) {
        el.addEventListener(ev, (e) => { if (i === this.cur) this.dispatchEvent(new Event(ev)); });
      }
      el.addEventListener('ended', () => this._ended(i));
      el.addEventListener('timeupdate', () => { if (i === this.cur) this._tick(); });
    });
  }

  // ----- API parecida com <audio> -----
  get el() { return this.els[this.cur]; }
  get src() { return this.el.src; }
  get paused() { return this.el.paused; }
  get currentTime() { return this.el.currentTime; }
  set currentTime(v) { this._cancelFade(); this.el.currentTime = v; }
  get duration() { return this.el.duration; }
  get error() { return this.el.error; }
  get volume() { return this.master.gain.value; }
  set volume(v) { this.master.gain.value = Math.max(0, Math.min(1, v)); }
  get playbackRate() { return this.rate; }
  set playbackRate(r) { this.rate = r; this.els.forEach((e) => { e.playbackRate = r; e.defaultPlaybackRate = r; }); }
  play() { if (this.ctx.state === 'suspended') this.ctx.resume(); return this.el.play(); }
  pause() { this._cancelFade(); this.els.forEach((e) => e.pause()); }

  // carrega uma faixa escolhida (corta qualquer transição em andamento)
  load(url, gain = 1) {
    this._cancelFade();
    const other = this.els[1 - this.cur];
    other.pause(); other.removeAttribute('src'); other.load();
    this.pending = null;
    const el = this.el;
    el.src = url; el.playbackRate = this.rate;
    this.trackGain[this.cur].gain.cancelScheduledValues(this.ctx.currentTime);
    this.trackGain[this.cur].gain.value = gain;
  }
  setTrackGain(gain) { this.trackGain[this.cur].gain.value = gain; }

  // ----- transição entre faixas -----
  _preloadNext() {
    if (this.pending || !this.nextProvider) return;
    const n = this.nextProvider();
    if (!n) return;
    const other = this.els[1 - this.cur];
    other.src = n.url; other.playbackRate = this.rate; other.load();
    this.trackGain[1 - this.cur].gain.value = 0;
    this.pending = n;
  }
  _swap() {
    const n = this.pending; this.pending = null;
    this.cur = 1 - this.cur;
    this.dispatchEvent(new CustomEvent('advance', { detail: n }));
    this.dispatchEvent(new Event('play'));
    this.dispatchEvent(new Event('loadedmetadata'));
  }
  _tick() {
    const el = this.el; const d = el.duration;
    if (!d || el.paused || this.fadeTimer) return;
    const left = (d - el.currentTime) / this.rate;
    const fade = this.transition.mode === 'crossfade' ? this.transition.seconds : 0;
    if (left < Math.max(4, fade + 3)) this._preloadNext();
    if (fade > 0 && this.pending && left <= fade && left > 0.3) this._crossfade(left);
  }
  _crossfade(len) {
    const now = this.ctx.currentTime;
    const a = this.trackGain[this.cur].gain, b = this.trackGain[1 - this.cur].gain;
    const target = this.pending.gain ?? 1;
    this.fadeTarget = target;
    a.cancelScheduledValues(now); a.setValueAtTime(a.value, now); a.linearRampToValueAtTime(0.0001, now + len);
    b.cancelScheduledValues(now); b.setValueAtTime(0.0001, now); b.linearRampToValueAtTime(target, now + len);
    const old = this.el;
    this.els[1 - this.cur].play().catch(() => {});
    this._swap();
    this.fadeTimer = setTimeout(() => { old.pause(); this.fadeTimer = null; }, len * 1000 + 200);
  }
  _cancelFade() {
    if (!this.fadeTimer) return;
    clearTimeout(this.fadeTimer); this.fadeTimer = null;
    const other = this.els[1 - this.cur];
    other.pause();
    const g = this.trackGain[this.cur].gain; const now = this.ctx.currentTime;
    g.cancelScheduledValues(now); g.setValueAtTime(this.fadeTarget ?? 1, now);
  }
  _ended(i) {
    if (i !== this.cur) return; // a faixa antiga de um crossfade terminou
    if (!this.pending) this._preloadNext();
    if (this.pending) {
      const other = this.els[1 - this.cur];
      this.trackGain[1 - this.cur].gain.value = this.pending.gain ?? 1;
      other.play().catch(() => {});
      this._swap();
    } else this.dispatchEvent(new Event('ended'));
  }
  // a fila mudou: descarta a próxima já carregada
  resetNext() { if (!this.fadeTimer && this.pending) { const o = this.els[1 - this.cur]; o.removeAttribute('src'); o.load(); this.pending = null; } }

  // ----- equalizador -----
  setEq(enabled, gains, pre = 0) {
    this.eqOn = enabled;
    this.bus.disconnect();
    if (enabled) {
      this.bus.connect(this.eq[0]);
      for (let i = 0; i < this.eq.length - 1; i++) { this.eq[i].disconnect(); this.eq[i].connect(this.eq[i + 1]); }
      this.eq[this.eq.length - 1].disconnect(); this.eq[this.eq.length - 1].connect(this.preamp);
      this.eq.forEach((b, i) => { b.gain.value = gains[i] || 0; });
      this.preamp.gain.value = Math.pow(10, pre / 20);
    } else {
      this.bus.connect(this.preamp);
      this.preamp.gain.value = 1;
    }
  }

  // ----- saída de áudio -----
  async setSink(id) {
    try { if (this.ctx.setSinkId) await this.ctx.setSinkId(id || ''); return true; } catch { return false; }
  }
}

// ReplayGain: ganho linear a partir das tags, sem deixar estourar (pico).
function replayGain(t, mode) {
  if (!t || !t.rg || mode === 'off') return 1;
  const db = mode === 'album' ? (t.rg.album ?? t.rg.track) : (t.rg.track ?? t.rg.album);
  if (db == null) return 1;
  let g = Math.pow(10, db / 20);
  const peak = mode === 'album' ? (t.rg.albumPeak ?? t.rg.trackPeak) : (t.rg.trackPeak ?? t.rg.albumPeak);
  if (peak && g * peak > 1) g = 1 / peak;
  return Math.min(g, 4);
}
