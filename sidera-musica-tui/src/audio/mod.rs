// Motor de áudio: symphonia (decodificação) → reamostragem/velocidade → ReplayGain → sem pausa/crossfade
// → equalizador → volume → cpal (PipeWire/PulseAudio/ALSA). Sem mpv.
pub mod dsp;
pub mod viz;

use crossbeam_channel::{Receiver, Sender, unbounded};
use std::collections::VecDeque;
use std::fs::File;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use symphonia::core::codecs::audio::{AudioDecoder, AudioDecoderOptions};
use symphonia::core::formats::probe::Hint;
use symphonia::core::formats::{FormatOptions, FormatReader, SeekMode, SeekTo, TrackType};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::units::{Time, TimeBase};

#[derive(Clone, Debug)]
pub struct NextTrack {
    pub path: PathBuf,
    pub gain: f32,
    pub dur: f64,
}

pub enum Cmd {
    Load { track: NextTrack, start: f64, play: bool },
    SetNext(Option<NextTrack>),
    Play,
    Pause,
    Seek(f64),
    Stop,
    Volume(f32),
    Speed(f32),
    Gain(f32),
    Eq { on: bool, gains: [f32; 10], pre: f32 },
    Crossfade(u8),
    Device(String),
    ListDevices,
}

#[derive(Debug)]
pub enum Event {
    /// começou a tocar a faixa pedida em Load
    /// passou sozinha para a próxima (sem pausa ou crossfade)
    Advanced(PathBuf),
    /// acabou e não há próxima
    Ended,
    Error(PathBuf, String),
    Devices(Vec<String>),
    Output { name: String, rate: u32 },
    OutputError(String),
}

/// Estado lido pela interface a cada quadro.
pub struct Shared {
    pos: AtomicU64,
    dur: AtomicU64,
    pub playing: AtomicBool,
    pub paused: AtomicBool,
    pub rate: AtomicU32,
    /// volume (bits de f32), aplicado na saída
    volume: AtomicU32,
    pub viz: Mutex<VecDeque<f32>>,
    ring: Mutex<VecDeque<f32>>,
}
impl Shared {
    pub fn pos(&self) -> f64 {
        f64::from_bits(self.pos.load(Ordering::Relaxed))
    }
    pub fn dur(&self) -> f64 {
        f64::from_bits(self.dur.load(Ordering::Relaxed))
    }
    fn set_pos(&self, v: f64) {
        self.pos.store(v.max(0.0).to_bits(), Ordering::Relaxed)
    }
    fn set_dur(&self, v: f64) {
        self.dur.store(v.to_bits(), Ordering::Relaxed)
    }
}

pub const VIZ_LEN: usize = 4096;

pub struct Player {
    pub tx: Sender<Cmd>,
    pub rx: Receiver<Event>,
    pub shared: Arc<Shared>,
}

impl Shared {
    fn novo() -> Shared {
        Shared {
            pos: AtomicU64::new(0),
            dur: AtomicU64::new(0),
            playing: AtomicBool::new(false),
            paused: AtomicBool::new(false),
            rate: AtomicU32::new(48000),
            volume: AtomicU32::new(0.8f32.to_bits()),
            viz: Mutex::new(VecDeque::with_capacity(VIZ_LEN)),
            ring: Mutex::new(VecDeque::new()),
        }
    }
}

impl Player {
    /// Sem placa de som, para os testes: os comandos ficam no canal.
    #[cfg(test)]
    pub fn mudo() -> (Player, Receiver<Cmd>) {
        let (tx, crx) = unbounded();
        (Player { tx, rx: unbounded().1, shared: Arc::new(Shared::novo()) }, crx)
    }
    pub fn start(device: String) -> Player {
        let (tx, crx) = unbounded();
        let (etx, rx) = unbounded();
        let shared = Arc::new(Shared::novo());
        let sh = shared.clone();
        std::thread::Builder::new()
            .name("audio".into())
            .spawn(move || Engine::new(sh, etx, device).run(crx))
            .expect("thread de áudio");
        Player { tx, rx, shared }
    }
    pub fn send(&self, c: Cmd) {
        let _ = self.tx.send(c);
    }
}

// ---------- fonte decodificada ----------
struct Src {
    path: PathBuf,
    fmt: Box<dyn FormatReader>,
    dec: Box<dyn AudioDecoder>,
    tid: u32,
    tb: Option<TimeBase>,
    rate: u32,
    buf: Vec<f32>,
    chans: usize,
    idx: usize,
    frames: usize,
    cur: [f32; 2],
    nxt: [f32; 2],
    frac: f64,
    primed: bool,
    done: bool,
    eof: bool,
    pulled: u64,
    offset: f64,
    gain: f32,
    dur: f64,
}

impl Src {
    fn open(t: &NextTrack) -> Result<Src, String> {
        let file = File::open(&t.path).map_err(|e| e.to_string())?;
        let mss = MediaSourceStream::new(Box::new(file), Default::default());
        let mut hint = Hint::new();
        if let Some(e) = t.path.extension().and_then(|e| e.to_str()) {
            hint.with_extension(e);
        }
        let fmt = symphonia::default::get_probe()
            .probe(&hint, mss, FormatOptions::default(), MetadataOptions::default())
            .map_err(|e| tf!("formato não suportado ({})", e))?;
        let track = fmt.default_track(TrackType::Audio).ok_or(t!("sem faixa de áudio"))?;
        let params = track.codec_params.as_ref().and_then(|p| p.audio()).ok_or(t!("codec desconhecido"))?.clone();
        let tid = track.id;
        let tb = track.time_base;
        let rate = params.sample_rate.unwrap_or(44100);
        let mut dur = t.dur;
        if let (Some(tb), Some(n)) = (tb, track.num_frames) {
            if let Some(tm) = tb.calc_time(symphonia::core::units::Timestamp::new(n as i64)) {
                if tm.as_secs_f64() > 0.0 {
                    dur = tm.as_secs_f64();
                }
            }
        }
        let dec = symphonia::default::get_codecs()
            .make_audio_decoder(&params, &AudioDecoderOptions::default())
            .map_err(|e| tf!("codec não suportado ({})", e))?;
        Ok(Src {
            path: t.path.clone(),
            fmt,
            dec,
            tid,
            tb,
            rate,
            buf: vec![],
            chans: 2,
            idx: 0,
            frames: 0,
            cur: [0.0; 2],
            nxt: [0.0; 2],
            frac: 0.0,
            primed: false,
            done: false,
            eof: false,
            pulled: 0,
            offset: 0.0,
            gain: t.gain,
            dur,
        })
    }

    fn time(&self) -> f64 {
        self.offset + self.pulled as f64 / self.rate as f64
    }

    fn decode_more(&mut self) -> bool {
        let mut errors = 0;
        loop {
            let pkt = match self.fmt.next_packet() {
                Ok(Some(p)) => p,
                _ => return false,
            };
            if pkt.track_id != self.tid {
                continue;
            }
            match self.dec.decode(&pkt) {
                Ok(buf) => {
                    let n = buf.samples_interleaved();
                    if n == 0 {
                        continue;
                    }
                    self.chans = buf.spec().channels().count().max(1);
                    self.buf.resize(n, 0.0);
                    buf.copy_to_slice_interleaved::<f32, _>(&mut self.buf[..]);
                    self.frames = n / self.chans;
                    self.idx = 0;
                    return true;
                }
                Err(symphonia::core::errors::Error::DecodeError(_)) => {
                    errors += 1;
                    if errors > 50 {
                        return false;
                    }
                }
                Err(_) => return false,
            }
        }
    }

    fn pull(&mut self) -> Option<[f32; 2]> {
        if self.eof {
            return None;
        }
        while self.idx >= self.frames {
            if !self.decode_more() {
                self.eof = true;
                return None;
            }
        }
        let i = self.idx * self.chans;
        self.idx += 1;
        self.pulled += 1;
        let l = self.buf[i];
        let r = if self.chans > 1 { self.buf[i + 1] } else { l };
        Some([l, r])
    }

    /// Próxima amostra já na taxa da saída (interpolação linear; `step` inclui a velocidade).
    fn out(&mut self, step: f64) -> Option<[f32; 2]> {
        if self.done {
            return None;
        }
        if !self.primed {
            match self.pull() {
                Some(x) => self.cur = x,
                None => {
                    self.done = true;
                    return None;
                }
            }
            self.nxt = self.pull().unwrap_or(self.cur);
            self.primed = true;
        }
        let f = self.frac as f32;
        let v = [
            (self.cur[0] + (self.nxt[0] - self.cur[0]) * f) * self.gain,
            (self.cur[1] + (self.nxt[1] - self.cur[1]) * f) * self.gain,
        ];
        self.frac += step;
        while self.frac >= 1.0 {
            self.frac -= 1.0;
            self.cur = self.nxt;
            match self.pull() {
                Some(x) => self.nxt = x,
                None => {
                    self.done = true;
                    break;
                }
            }
        }
        Some(v)
    }

    fn seek(&mut self, secs: f64) -> bool {
        let Some(time) = Time::try_from_secs_f64(secs.max(0.0)) else { return false };
        match self.fmt.seek(SeekMode::Accurate, SeekTo::Time { time, track_id: Some(self.tid) }) {
            Ok(s) => {
                self.dec.reset();
                self.offset = self.tb.and_then(|tb| tb.calc_time(s.actual_ts)).map(|t| t.as_secs_f64()).unwrap_or(secs);
                self.pulled = 0;
                self.idx = 0;
                self.frames = 0;
                self.primed = false;
                self.done = false;
                self.eof = false;
                self.frac = 0.0;
                true
            }
            Err(_) => false,
        }
    }
}

// ---------- saída (cpal) ----------
fn host() -> cpal::Host {
    #[cfg(target_os = "linux")]
    {
        if cpal::available_hosts().contains(&cpal::HostId::PulseAudio) {
            if let Ok(h) = cpal::host_from_id(cpal::HostId::PulseAudio) {
                if h.default_output_device().is_some() {
                    return h;
                }
            }
        }
    }
    cpal::default_host()
}

pub fn device_name(d: &cpal::Device) -> String {
    d.description().map(|x| x.name().to_string()).or_else(|_| d.id().map(|i| i.to_string())).unwrap_or_else(|_| "?".into())
}

pub fn list_devices() -> Vec<String> {
    let h = host();
    let mut v: Vec<String> = h.output_devices().map(|it| it.map(|d| device_name(&d)).collect()).unwrap_or_default();
    v.dedup();
    v
}

struct Output {
    _stream: cpal::Stream,
    rate: u32,
}

fn write_out<T: cpal::SizedSample + cpal::FromSample<f32>>(data: &mut [T], channels: usize, sh: &Shared) {
    let paused = sh.paused.load(Ordering::Relaxed) || !sh.playing.load(Ordering::Relaxed);
    let frames = data.len() / channels;
    let vol = f32::from_bits(sh.volume.load(Ordering::Relaxed));
    let mut ring = sh.ring.lock().unwrap();
    let mut viz = sh.viz.lock().unwrap();
    for f in 0..frames {
        let (l, r) = if paused || ring.len() < 2 {
            (0.0, 0.0)
        } else {
            (ring.pop_front().unwrap(), ring.pop_front().unwrap())
        };
        if !paused {
            if viz.len() >= VIZ_LEN {
                viz.pop_front();
            }
            viz.push_back((l + r) * 0.5);
        }
        let (l, r) = ((l * vol).clamp(-1.0, 1.0), (r * vol).clamp(-1.0, 1.0));
        let frame = &mut data[f * channels..(f + 1) * channels];
        if channels == 1 {
            frame[0] = T::from_sample((l + r) * 0.5);
        } else {
            for (c, s) in frame.iter_mut().enumerate() {
                *s = T::from_sample(match c {
                    0 => l,
                    1 => r,
                    _ => 0.0,
                });
            }
        }
    }
}

fn open_output(name: &str, sh: Arc<Shared>, etx: Sender<Event>) -> Result<Output, String> {
    let h = host();
    let dev = if name.is_empty() {
        None
    } else {
        h.output_devices().ok().and_then(|mut it| it.find(|d| device_name(d) == name))
    };
    let dev = dev.or_else(|| h.default_output_device()).ok_or(t!("nenhuma saída de áudio encontrada"))?;
    let cfg = dev.default_output_config().map_err(|e| e.to_string())?;
    let fmt = cfg.sample_format();
    let sc: cpal::StreamConfig = cfg.into();
    let rate = sc.sample_rate;
    let ch = sc.channels as usize;
    let e2 = etx.clone();
    let err = move |e: cpal::Error| {
        let _ = e2.send(Event::OutputError(e.to_string()));
    };
    macro_rules! build {
        ($t:ty) => {{
            let sh = sh.clone();
            dev.build_output_stream(sc.clone(), move |d: &mut [$t], _: &cpal::OutputCallbackInfo| write_out(d, ch, &sh), err, None)
        }};
    }
    let stream = match fmt {
        cpal::SampleFormat::F32 => build!(f32),
        cpal::SampleFormat::I16 => build!(i16),
        cpal::SampleFormat::I32 => build!(i32),
        cpal::SampleFormat::U16 => build!(u16),
        cpal::SampleFormat::F64 => build!(f64),
        other => return Err(tf!("formato de saída não suportado: {}", other)),
    }
    .map_err(|e| e.to_string())?;
    stream.play().map_err(|e| e.to_string())?;
    let _ = etx.send(Event::Output { name: device_name(&dev), rate });
    Ok(Output { _stream: stream, rate })
}

// ---------- motor ----------
struct Engine {
    sh: Arc<Shared>,
    etx: Sender<Event>,
    device: String,
    out: Option<Output>,
    rate: u32,
    cur: Option<Src>,
    next: Option<NextTrack>,
    /// próxima já aberta (sem pausa) ou tocando junto (crossfade)
    pre: Option<Src>,
    fade: Option<(u64, u64)>,
    crossfade: u8,
    speed: f32,
    eq: dsp::Equalizer,
    draining: bool,
}

impl Engine {
    fn new(sh: Arc<Shared>, etx: Sender<Event>, device: String) -> Engine {
        Engine {
            sh,
            etx,
            device,
            out: None,
            rate: 48000,
            cur: None,
            next: None,
            pre: None,
            fade: None,
            crossfade: 0,
            speed: 1.0,
            eq: dsp::Equalizer::new(48000.0),
            draining: false,
        }
    }

    fn ensure_output(&mut self) {
        if self.out.is_some() {
            return;
        }
        match open_output(&self.device, self.sh.clone(), self.etx.clone()) {
            Ok(o) => {
                self.rate = o.rate;
                self.sh.rate.store(o.rate, Ordering::Relaxed);
                self.eq.set_rate(o.rate as f32);
                self.out = Some(o);
            }
            Err(e) => {
                let _ = self.etx.send(Event::OutputError(e));
            }
        }
    }

    fn clear_ring(&self) {
        self.sh.ring.lock().unwrap().clear();
    }

    fn handle(&mut self, c: Cmd) {
        match c {
            Cmd::Load { track, start, play } => {
                self.clear_ring();
                self.pre = None;
                self.fade = None;
                self.draining = false;
                match Src::open(&track) {
                    Ok(mut s) => {
                        if start > 0.5 {
                            s.seek(start);
                        }
                        self.sh.set_dur(s.dur);
                        self.sh.set_pos(s.time());
                        self.cur = Some(s);
                        self.ensure_output();
                        self.sh.paused.store(!play, Ordering::Relaxed);
                        self.sh.playing.store(true, Ordering::Relaxed);
                    }
                    Err(e) => {
                        self.cur = None;
                        self.sh.playing.store(false, Ordering::Relaxed);
                        let _ = self.etx.send(Event::Error(track.path, e));
                    }
                }
            }
            Cmd::SetNext(n) => {
                if self.fade.is_none() {
                    if self.pre.as_ref().map(|p| Some(&p.path) != n.as_ref().map(|x| &x.path)).unwrap_or(false) {
                        self.pre = None;
                    }
                }
                self.next = n;
            }
            Cmd::Play => {
                if self.cur.is_some() {
                    self.ensure_output();
                    self.sh.paused.store(false, Ordering::Relaxed);
                }
            }
            Cmd::Pause => self.sh.paused.store(true, Ordering::Relaxed),
            Cmd::Seek(t) => {
                self.clear_ring();
                if let Some(s) = self.cur.as_mut() {
                    if self.fade.is_some() {
                        self.fade = None;
                        self.pre = None;
                    }
                    let t = if s.dur > 0.0 { t.min(s.dur - 0.25) } else { t };
                    s.seek(t.max(0.0));
                    self.draining = false;
                    self.sh.set_pos(s.time());
                }
            }
            Cmd::Stop => {
                self.cur = None;
                self.pre = None;
                self.fade = None;
                self.clear_ring();
                self.sh.playing.store(false, Ordering::Relaxed);
                self.sh.set_pos(0.0);
            }
            Cmd::Volume(v) => self.sh.volume.store(v.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed),
            Cmd::Speed(v) => self.speed = v.clamp(0.5, 2.0),
            Cmd::Gain(g) => {
                if let Some(s) = self.cur.as_mut() {
                    s.gain = g;
                }
            }
            Cmd::Eq { on, gains, pre } => self.eq.set(on, gains, pre),
            Cmd::Crossfade(s) => self.crossfade = s.min(12),
            Cmd::Device(name) => {
                self.device = name;
                self.out = None;
                self.clear_ring();
                if self.cur.is_some() {
                    self.ensure_output();
                }
            }
            Cmd::ListDevices => {
                let _ = self.etx.send(Event::Devices(list_devices()));
            }
        }
    }

    fn run(mut self, rx: Receiver<Cmd>) {
        loop {
            // comandos
            let idle = self.cur.is_none() || self.sh.paused.load(Ordering::Relaxed);
            let first = if idle {
                match rx.recv_timeout(Duration::from_millis(100)) {
                    Ok(c) => Some(c),
                    Err(crossbeam_channel::RecvTimeoutError::Timeout) => None,
                    Err(_) => return,
                }
            } else {
                match rx.try_recv() {
                    Ok(c) => Some(c),
                    Err(crossbeam_channel::TryRecvError::Empty) => None,
                    Err(_) => return,
                }
            };
            if let Some(c) = first {
                self.handle(c);
                while let Ok(c) = rx.try_recv() {
                    self.handle(c);
                }
            }
            if self.cur.is_none() || self.sh.paused.load(Ordering::Relaxed) {
                continue;
            }
            let target = (self.rate as usize * 2) * 15 / 100; // ~150 ms
            let have = self.sh.ring.lock().unwrap().len();
            if have >= target {
                self.update_pos(have);
                std::thread::sleep(Duration::from_millis(8));
                continue;
            }
            let mut chunk = Vec::with_capacity(2048);
            for _ in 0..1024 {
                match self.frame() {
                    Some((l, r)) => {
                        chunk.push(l);
                        chunk.push(r);
                    }
                    None => break,
                }
            }
            let len = {
                let mut ring = self.sh.ring.lock().unwrap();
                ring.extend(chunk.iter());
                ring.len()
            };
            self.update_pos(len);
            if self.cur.as_ref().map(|s| s.done).unwrap_or(false) && chunk.is_empty() {
                // acabou de verdade: espera a saída tocar o resto e avisa
                if len == 0 && !self.draining {
                    self.draining = true;
                    self.cur = None;
                    self.sh.playing.store(false, Ordering::Relaxed);
                    let _ = self.etx.send(Event::Ended);
                } else {
                    std::thread::sleep(Duration::from_millis(10));
                }
            }
        }
    }

    fn update_pos(&self, ring_len: usize) {
        if let Some(s) = &self.cur {
            let lag = (ring_len / 2) as f64 / self.rate as f64 * self.speed as f64;
            self.sh.set_pos((s.time() - lag).max(0.0));
        }
    }

    fn step(&self, s: &Src) -> f64 {
        s.rate as f64 * self.speed as f64 / self.rate as f64
    }

    fn open_pre(&mut self) {
        if self.pre.is_none() {
            if let Some(n) = self.next.clone() {
                match Src::open(&n) {
                    Ok(s) => self.pre = Some(s),
                    Err(e) => {
                        let _ = self.etx.send(Event::Error(n.path.clone(), e));
                        self.next = None;
                    }
                }
            }
        }
    }

    fn advance(&mut self) {
        if let Some(p) = self.pre.take() {
            let path = p.path.clone();
            self.sh.set_dur(p.dur);
            self.cur = Some(p);
            self.next = None;
            let _ = self.etx.send(Event::Advanced(path));
        }
    }

    /// Uma amostra estéreo pronta para a saída.
    fn frame(&mut self) -> Option<(f32, f32)> {
        let remaining = {
            let cur = self.cur.as_ref()?;
            if cur.dur > 0.0 { (cur.dur - cur.time()) / self.speed as f64 } else { f64::INFINITY }
        };
        if self.next.is_some() && self.pre.is_none() && remaining < 4.0f64.max(self.crossfade as f64 + 3.0) {
            self.open_pre();
        }
        // crossfade: começa quando falta o tempo escolhido
        if self.crossfade > 0 && self.fade.is_none() && self.pre.is_some() && remaining <= self.crossfade as f64 && remaining > 0.3 {
            let len = (remaining * self.rate as f64) as u64;
            self.fade = Some((0, len.max(1)));
            // a "antiga" vira secundária: troca as duas e avisa que avançou (como no app gráfico)
            let old = self.cur.take();
            self.advance();
            self.pre = old;
        }
        let v = if let Some((pos, len)) = self.fade {
            let p = (pos as f32 / len as f32).min(1.0);
            let st_new = self.step(self.cur.as_ref().unwrap());
            let b = self.cur.as_mut().unwrap().out(st_new).unwrap_or([0.0; 2]);
            let a = match self.pre.as_mut() {
                Some(o) => {
                    let st = o.rate as f64 * self.speed as f64 / self.rate as f64;
                    o.out(st).unwrap_or([0.0; 2])
                }
                None => [0.0; 2],
            };
            if pos + 1 >= len || self.pre.as_ref().map(|o| o.done).unwrap_or(true) {
                self.fade = None;
                self.pre = None;
            } else {
                self.fade = Some((pos + 1, len));
            }
            [a[0] * (1.0 - p) + b[0] * p, a[1] * (1.0 - p) + b[1] * p]
        } else {
            let st = self.step(cur_ref(&self.cur));
            match self.cur.as_mut().unwrap().out(st) {
                Some(v) => v,
                None => {
                    // sem pausa: emenda direto na próxima
                    if self.next.is_some() {
                        self.open_pre();
                        if self.pre.is_some() {
                            self.advance();
                            let st = self.step(cur_ref(&self.cur));
                            self.cur.as_mut().unwrap().out(st).unwrap_or([0.0; 2])
                        } else {
                            return None;
                        }
                    } else {
                        return None;
                    }
                }
            }
        };
        let (l, r) = self.eq.process(v[0], v[1]);
        Some((l.clamp(-1.5, 1.5), r.clamp(-1.5, 1.5)))
    }
}

fn cur_ref(c: &Option<Src>) -> &Src {
    c.as_ref().unwrap()
}

