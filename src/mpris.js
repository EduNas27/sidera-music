// MPRIS próprio do Sidera Música: manda título, artista, álbum, duração e CAPA
// para o painel do sistema (Noctalia, GNOME, KDE, playerctl...).
// Se não houver D-Bus, o app segue funcionando normalmente, só sem isso.
const { pathToFileURL } = require('url');

let dbus, Interface, Variant;
try {
  dbus = require('dbus-next');
  ({ Interface } = dbus.interface);
  Variant = dbus.Variant;
} catch { dbus = null; }

const R = () => dbus.interface.ACCESS_READ;
const RW = () => dbus.interface.ACCESS_READWRITE;

function start({ onCommand, onRaise }) {
  if (!dbus) return null;
  const st = {
    status: 'Stopped', meta: {}, position: 0, volume: 0.8, shuffle: false, loop: 'None',
  };

  class Root extends Interface {
    get CanQuit() { return true; }
    get CanRaise() { return true; }
    get HasTrackList() { return false; }
    get Identity() { return 'Sidera Música'; }
    get DesktopEntry() { return 'sidera-musica'; }
    get SupportedUriSchemes() { return ['file']; }
    get SupportedMimeTypes() { return ['audio/mpeg', 'audio/flac', 'audio/ogg', 'audio/mp4', 'audio/wav']; }
    Raise() { onRaise && onRaise(); }
    Quit() { onCommand('quit'); }
  }
  Root.configureMembers({
    properties: {
      CanQuit: { signature: 'b', access: R() }, CanRaise: { signature: 'b', access: R() },
      HasTrackList: { signature: 'b', access: R() }, Identity: { signature: 's', access: R() },
      DesktopEntry: { signature: 's', access: R() }, SupportedUriSchemes: { signature: 'as', access: R() },
      SupportedMimeTypes: { signature: 'as', access: R() },
    },
    methods: { Raise: { inSignature: '', outSignature: '' }, Quit: { inSignature: '', outSignature: '' } },
  });

  class Player extends Interface {
    get PlaybackStatus() { return st.status; }
    get LoopStatus() { return st.loop; }
    set LoopStatus(v) { onCommand('loop', v); }
    get Rate() { return 1.0; }
    set Rate(_v) {}
    get Shuffle() { return st.shuffle; }
    set Shuffle(v) { onCommand('shuffle', v); }
    get Metadata() { return metaVariant(); }
    get Volume() { return st.volume; }
    set Volume(v) { onCommand('volume', Math.max(0, Math.min(1, v))); }
    get Position() { return BigInt(Math.round(st.position * 1e6)); }
    get MinimumRate() { return 1.0; }
    get MaximumRate() { return 1.0; }
    get CanGoNext() { return true; }
    get CanGoPrevious() { return true; }
    get CanPlay() { return true; }
    get CanPause() { return true; }
    get CanSeek() { return true; }
    get CanControl() { return true; }
    Next() { onCommand('next'); }
    Previous() { onCommand('prev'); }
    Pause() { onCommand('pause'); }
    PlayPause() { onCommand('playpause'); }
    Stop() { onCommand('pause'); }
    Play() { onCommand('play'); }
    Seek(offset) { onCommand('seekby', Number(offset) / 1e6); }
    SetPosition(_track, pos) { onCommand('seekto', Number(pos) / 1e6); }
    OpenUri(_uri) {}
    Seeked(pos) { return pos; }
  }
  const p = (signature, access) => ({ signature, access });
  Player.configureMembers({
    properties: {
      PlaybackStatus: p('s', R()), LoopStatus: p('s', RW()), Rate: p('d', RW()), Shuffle: p('b', RW()),
      Metadata: p('a{sv}', R()), Volume: p('d', RW()), Position: p('x', R()),
      MinimumRate: p('d', R()), MaximumRate: p('d', R()), CanGoNext: p('b', R()), CanGoPrevious: p('b', R()),
      CanPlay: p('b', R()), CanPause: p('b', R()), CanSeek: p('b', R()), CanControl: p('b', R()),
    },
    methods: {
      Next: { inSignature: '', outSignature: '' }, Previous: { inSignature: '', outSignature: '' },
      Pause: { inSignature: '', outSignature: '' }, PlayPause: { inSignature: '', outSignature: '' },
      Stop: { inSignature: '', outSignature: '' }, Play: { inSignature: '', outSignature: '' },
      Seek: { inSignature: 'x', outSignature: '' }, SetPosition: { inSignature: 'ox', outSignature: '' },
      OpenUri: { inSignature: 's', outSignature: '' },
    },
    signals: { Seeked: { signature: 'x' } },
  });

  function metaVariant() {
    const m = st.meta;
    if (!m.id) return { 'mpris:trackid': new Variant('o', '/org/mpris/MediaPlayer2/TrackList/NoTrack') };
    const out = {
      'mpris:trackid': new Variant('o', '/org/sidera/musica/track/t' + m.id.replace(/[^A-Za-z0-9_]/g, '_')),
      'mpris:length': new Variant('x', BigInt(Math.round((m.duration || 0) * 1e6))),
      'xesam:title': new Variant('s', m.title || ''),
      'xesam:artist': new Variant('as', [m.artist || '']),
      'xesam:album': new Variant('s', m.album || ''),
      'xesam:albumArtist': new Variant('as', [m.albumArtist || m.artist || '']),
      'xesam:url': new Variant('s', m.path ? pathToFileURL(m.path).href : ''),
    };
    if (m.cover) out['mpris:artUrl'] = new Variant('s', pathToFileURL(m.cover).href);
    if (m.trackNo) out['xesam:trackNumber'] = new Variant('i', m.trackNo);
    return out;
  }

  const root = new Root('org.mpris.MediaPlayer2');
  const player = new Player('org.mpris.MediaPlayer2.Player');
  let bus;
  (async () => {
    try {
      bus = dbus.sessionBus();
      bus.on('error', () => {});
      // se o nome já estiver em uso, usa um nome próprio desta instância (padrão do MPRIS)
      const base = 'org.mpris.MediaPlayer2.sidera_musica';
      const r = await bus.requestName(base, 4 /* DO_NOT_QUEUE */);
      if (r !== 1 /* PRIMARY_OWNER */ && r !== 4 /* ALREADY_OWNER */) await bus.requestName(`${base}.instance${process.pid}`, 4);
      bus.export('/org/mpris/MediaPlayer2', root);
      bus.export('/org/mpris/MediaPlayer2', player);
    } catch { bus = null; }
  })();

  const changed = (props) => { try { Interface.emitPropertiesChanged(player, props, []); } catch {} };
  return {
    update(u) {
      const props = {};
      if (u.meta) { st.meta = u.meta; props.Metadata = metaVariant(); }
      if (u.status && u.status !== st.status) { st.status = u.status; props.PlaybackStatus = st.status; }
      if (u.volume != null && u.volume !== st.volume) { st.volume = u.volume; props.Volume = st.volume; }
      if (u.shuffle != null && u.shuffle !== st.shuffle) { st.shuffle = u.shuffle; props.Shuffle = st.shuffle; }
      if (u.loop && u.loop !== st.loop) { st.loop = u.loop; props.LoopStatus = st.loop; }
      if (u.position != null) st.position = u.position;
      if (u.seeked != null) { st.position = u.seeked; try { player.Seeked(BigInt(Math.round(u.seeked * 1e6))); } catch {} }
      if (Object.keys(props).length) changed(props);
    },
  };
}

module.exports = { start };
