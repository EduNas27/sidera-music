// MPRIS próprio: o painel do sistema (Noctalia, GNOME, KDE, playerctl) recebe título, artista,
// álbum, duração e a capa (mpris:artUrl apontando para a capa salva no cache).
// Sem D-Bus o app segue funcionando, só sem essa integração.
use crossbeam_channel::{Receiver, Sender, unbounded};
use mpris_server::{LoopStatus, Metadata, PlaybackStatus, Player, Time};
use std::path::PathBuf;
use std::time::Duration;

#[derive(Debug, Clone)]
pub enum Command {
    PlayPause,
    Play,
    Pause,
    Stop,
    Next,
    Previous,
    Seek(f64),
    SetPosition(f64),
    Volume(f32),
    Shuffle(bool),
    Loop(String),
    Quit,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Meta {
    pub id: u64,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub album_artist: String,
    pub length: f64,
    pub art: Option<PathBuf>,
    pub track_no: u32,
    pub url: String,
}

#[derive(Debug, Clone)]
pub enum Update {
    Meta(Option<Meta>),
    Status { playing: bool, paused: bool },
    Position(f64),
    Seeked(f64),
    Volume(f32),
    Shuffle(bool),
    Loop(&'static str),
}

pub struct Mpris {
    pub tx: Sender<Update>,
    pub rx: Receiver<Command>,
}

pub fn start() -> Mpris {
    let (utx, urx) = unbounded::<Update>();
    let (ctx, crx) = unbounded::<Command>();
    std::thread::Builder::new()
        .name("mpris".into())
        .spawn(move || {
            let rt = match zruntime::LocalRuntime::new() {
                Ok(r) => r,
                Err(_) => return,
            };
            let rt2 = rt.clone();
            rt.block_on(async move {
                let player = match Player::builder("sidera_musica_tui")
                    .identity(t!("Sidera Música (terminal)"))
                    .desktop_entry("sidera-musica-tui")
                    .can_play(true)
                    .can_pause(true)
                    .can_go_next(true)
                    .can_go_previous(true)
                    .can_seek(true)
                    .can_control(true)
                    .can_quit(true)
                    .supported_uri_schemes(["file"])
                    .supported_mime_types(["audio/mpeg", "audio/flac", "audio/ogg", "audio/mp4", "audio/wav"])
                    .build()
                    .await
                {
                    Ok(p) => p,
                    Err(_) => return,
                };
                macro_rules! on {
                    ($m:ident, $c:expr) => {{
                        let t = ctx.clone();
                        player.$m(move |_| {
                            let _ = t.send($c);
                        });
                    }};
                }
                on!(connect_play_pause, Command::PlayPause);
                on!(connect_play, Command::Play);
                on!(connect_pause, Command::Pause);
                on!(connect_stop, Command::Stop);
                on!(connect_next, Command::Next);
                on!(connect_previous, Command::Previous);
                on!(connect_quit, Command::Quit);
                {
                    let t = ctx.clone();
                    player.connect_seek(move |_, off| {
                        let _ = t.send(Command::Seek(off.as_micros() as f64 / 1e6));
                    });
                }
                {
                    let t = ctx.clone();
                    player.connect_set_position(move |_, _, pos| {
                        let _ = t.send(Command::SetPosition(pos.as_micros() as f64 / 1e6));
                    });
                }
                {
                    let t = ctx.clone();
                    player.connect_set_volume(move |_, v| {
                        let _ = t.send(Command::Volume(v as f32));
                    });
                }
                {
                    let t = ctx.clone();
                    player.connect_set_shuffle(move |_, v| {
                        let _ = t.send(Command::Shuffle(v));
                    });
                }
                {
                    let t = ctx.clone();
                    player.connect_set_loop_status(move |_, v| {
                        let s = match v {
                            LoopStatus::None => "nao",
                            LoopStatus::Track => "uma",
                            LoopStatus::Playlist => "todas",
                        };
                        let _ = t.send(Command::Loop(s.into()));
                    });
                }
                rt2.spawn("mpris-servidor", player.run()).detach();
                let mut last: Option<Meta> = None;
                loop {
                    rt2.sleep(Duration::from_millis(120)).await;
                    loop {
                        let u = match urx.try_recv() {
                            Ok(u) => u,
                            Err(crossbeam_channel::TryRecvError::Empty) => break,
                            Err(_) => return,
                        };
                        match u {
                            Update::Meta(m) => {
                                if m == last {
                                    continue;
                                }
                                let md = match &m {
                                    None => Metadata::new(),
                                    Some(m) => {
                                        let mut b = Metadata::builder()
                                            .trackid(mpris_server::TrackId::try_from(format!("/org/sidera/musica/faixa/t{}", format!("{:x}", m.id))).unwrap_or(mpris_server::TrackId::NO_TRACK))
                                            .title(m.title.clone())
                                            .artist([m.artist.clone()])
                                            .album(m.album.clone())
                                            .album_artist([m.album_artist.clone()])
                                            .length(Time::from_micros((m.length * 1e6) as i64))
                                            .url(m.url.clone());
                                        if m.track_no > 0 {
                                            b = b.track_number(m.track_no as i32);
                                        }
                                        if let Some(a) = &m.art {
                                            b = b.art_url(crate::util::file_url(a));
                                        }
                                        b.build()
                                    }
                                };
                                last = m;
                                let _ = player.set_metadata(md).await;
                            }
                            Update::Status { playing, paused } => {
                                let s = if !playing {
                                    PlaybackStatus::Stopped
                                } else if paused {
                                    PlaybackStatus::Paused
                                } else {
                                    PlaybackStatus::Playing
                                };
                                if player.playback_status() != s {
                                    let _ = player.set_playback_status(s).await;
                                }
                            }
                            Update::Position(p) => player.set_position(Time::from_micros((p * 1e6) as i64)),
                            Update::Seeked(p) => {
                                player.set_position(Time::from_micros((p * 1e6) as i64));
                                let _ = player.seeked(Time::from_micros((p * 1e6) as i64)).await;
                            }
                            Update::Volume(v) => {
                                if (player.volume() - v as f64).abs() > 0.001 {
                                    let _ = player.set_volume(v as f64).await;
                                }
                            }
                            Update::Shuffle(s) => {
                                if player.shuffle() != s {
                                    let _ = player.set_shuffle(s).await;
                                }
                            }
                            Update::Loop(l) => {
                                let v = match l {
                                    "uma" => LoopStatus::Track,
                                    "todas" => LoopStatus::Playlist,
                                    _ => LoopStatus::None,
                                };
                                if player.loop_status() != v {
                                    let _ = player.set_loop_status(v).await;
                                }
                            }
                        }
                    }
                }
            });
        })
        .ok();
    Mpris { tx: utx, rx: crx }
}
