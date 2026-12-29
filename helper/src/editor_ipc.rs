// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 MOSSLS

//! Per-session External Editor IPC client & `/dev/shm` Exchange frame reader for `mos_particular`.
//!
//! Speaks EffectCraft's Protocol v1 External Editor Session (newline-delimited JSON without the
//! `@ec-helper ` prefix on the dedicated session socket; premultiplied RGBA `f32` pixels read
//! straight from the session `Exchange` file).

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fs::File;
use std::io::{BufRead, BufReader, Read, Seek, SeekFrom, Write};
use std::net::TcpStream;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Arc;
use std::thread;

const MAX_FRAME_PIXELS: u64 = 1 << 26; // 67M px safety cap

#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize)]
pub struct ImageRef {
    pub offset: u64,
    pub width: u32,
    pub height: u32,
    #[serde(default)]
    pub origin: [f64; 2],
    #[serde(default = "one")]
    pub scale: f64,
}

fn one() -> f64 {
    1.0
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct OpenEditorPayload {
    pub session_id: String,
    pub ipc_addr: String,
    pub auth_token: String,
    pub exchange_path: String,
    pub effect: String,
    pub param_id: String,
    pub time: f64,
    pub title: String,
    pub state: String,
    pub flat: Vec<f64>,
    #[serde(default)]
    pub texts: Vec<String>,
    #[serde(default)]
    pub input: Option<ImageRef>,
    pub layer_size: [f64; 2],
    pub comp_size: [f64; 2],
    pub fps: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct UiParamUpdate {
    pub id: String,
    pub value: Value,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum EditorToHost {
    Hello {
        session_id: String,
        auth_token: String,
    },
    RequestFrame {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        time: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        max_dim: Option<u32>,
    },
    PreviewParams {
        #[serde(default)]
        set_params: Vec<UiParamUpdate>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        merge_key: Option<String>,
    },
    Commit {
        #[serde(default)]
        set_params: Vec<UiParamUpdate>,
    },
    Cancel {},
    Closed {},
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum HostToEditor {
    FrameReady {
        time: f64,
        image: ImageRef,
        layer_size: [f64; 2],
        comp_size: [f64; 2],
    },
    FrameError {
        message: String,
    },
    ParamsChanged {
        time: f64,
        state: String,
        flat: Vec<f64>,
        #[serde(default)]
        texts: Vec<String>,
    },
    Focus {},
    Close {},
}

#[derive(Clone, Debug)]
pub enum ClientEvent {
    Message(HostToEditor),
    #[allow(dead_code)]
    Disconnected(Option<String>),
}

#[derive(Clone)]
#[allow(dead_code)]
pub struct LoadedFrame {
    pub width: usize,
    pub height: usize,
    pub origin: [f64; 2],
    pub scale: f64,
    pub layer_size: [f64; 2],
    pub rgba: Vec<f32>, // premultiplied RGBA f32
    pub gen: u64,
    pub is_synthetic: bool,
}

/// Read premultiplied native-endian RGBA `f32` pixels from the session `Exchange` file.
pub fn read_exchange_frame(path: &str, r: &ImageRef) -> Result<Vec<f32>, String> {
    if r.width == 0 || r.height == 0 {
        return Err(format!("invalid frame size {}x{}", r.width, r.height));
    }
    let px_count = (r.width as u64)
        .checked_mul(r.height as u64)
        .ok_or_else(|| "frame pixel count overflow".to_string())?;
    if px_count > MAX_FRAME_PIXELS {
        return Err(format!("frame {}x{} exceeds safety limit", r.width, r.height));
    }
    let float_count = (px_count as usize)
        .checked_mul(4)
        .ok_or_else(|| "frame float count overflow".to_string())?;
    let byte_len = float_count
        .checked_mul(4)
        .ok_or_else(|| "frame byte length overflow".to_string())?;

    let mut file = File::open(path).map_err(|e| format!("open exchange `{path}`: {e}"))?;
    file.seek(SeekFrom::Start(r.offset))
        .map_err(|e| format!("seek exchange: {e}"))?;
    let mut raw = vec![0u8; byte_len];
    file.read_exact(&mut raw)
        .map_err(|e| format!("read exchange: {e}"))?;

    let mut out = Vec::with_capacity(float_count);
    for c in raw.chunks_exact(4) {
        out.push(f32::from_ne_bytes([c[0], c[1], c[2], c[3]]));
    }
    Ok(out)
}

enum IpcStream {
    #[cfg(unix)]
    Unix(std::os::unix::net::UnixStream),
    Tcp(TcpStream),
}

impl IpcStream {
    fn try_clone(&self) -> std::io::Result<Self> {
        match self {
            #[cfg(unix)]
            Self::Unix(s) => Ok(Self::Unix(s.try_clone()?)),
            Self::Tcp(s) => Ok(Self::Tcp(s.try_clone()?)),
        }
    }
}

impl Read for IpcStream {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        match self {
            #[cfg(unix)]
            Self::Unix(s) => s.read(buf),
            Self::Tcp(s) => s.read(buf),
        }
    }
}

impl Write for IpcStream {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        match self {
            #[cfg(unix)]
            Self::Unix(s) => s.write(buf),
            Self::Tcp(s) => s.write(buf),
        }
    }

    fn flush(&mut self) -> std::io::Result<()> {
        match self {
            #[cfg(unix)]
            Self::Unix(s) => s.flush(),
            Self::Tcp(s) => s.flush(),
        }
    }
}

fn connect_stream(ipc_addr: &str) -> Result<IpcStream, String> {
    if let Some(addr) = ipc_addr.strip_prefix("tcp://") {
        TcpStream::connect(addr)
            .map(IpcStream::Tcp)
            .map_err(|e| format!("connect {ipc_addr}: {e}"))
    } else {
        #[cfg(unix)]
        {
            let path = ipc_addr.strip_prefix("unix://").unwrap_or(ipc_addr);
            std::os::unix::net::UnixStream::connect(path)
                .map(IpcStream::Unix)
                .map_err(|e| format!("connect {ipc_addr}: {e}"))
        }
        #[cfg(not(unix))]
        {
            Err(format!("unsupported IPC address `{ipc_addr}`"))
        }
    }
}

pub struct EditorSessionClient {
    out_tx: Sender<EditorToHost>,
    in_rx: Receiver<ClientEvent>,
    writer_handle: Option<thread::JoinHandle<()>>,
}

impl EditorSessionClient {
    pub fn connect(
        ipc_addr: &str,
        session_id: &str,
        auth_token: &str,
        wake: Arc<dyn Fn() + Send + Sync>,
    ) -> Result<Self, String> {
        let stream = connect_stream(ipc_addr)?;
        let mut writer = stream.try_clone().map_err(|e| e.to_string())?;
        let reader = BufReader::new(stream);

        let hello = EditorToHost::Hello {
            session_id: session_id.to_string(),
            auth_token: auth_token.to_string(),
        };
        let mut line = serde_json::to_string(&hello).map_err(|e| e.to_string())?;
        line.push('\n');
        writer
            .write_all(line.as_bytes())
            .and_then(|_| writer.flush())
            .map_err(|e| format!("editor IPC hello failed: {e}"))?;

        let (out_tx, out_rx) = mpsc::channel::<EditorToHost>();
        let (in_tx, in_rx) = mpsc::channel::<ClientEvent>();

        let writer_handle = thread::Builder::new()
            .name("mos-editor-wr".into())
            .spawn(move || {
                while let Ok(msg) = out_rx.recv() {
                    let is_terminal = matches!(
                        msg,
                        EditorToHost::Closed {} | EditorToHost::Cancel {}
                    );
                    if let Ok(mut s) = serde_json::to_string(&msg) {
                        s.push('\n');
                        if writer.write_all(s.as_bytes()).is_err() || writer.flush().is_err() {
                            break;
                        }
                    }
                    if is_terminal {
                        break;
                    }
                }
            })
            .ok();

        let _ = thread::Builder::new()
            .name("mos-editor-rd".into())
            .spawn(move || {
                let mut reader = reader;
                let mut line = String::new();
                let reason = loop {
                    line.clear();
                    match reader.read_line(&mut line) {
                        Ok(0) => break None,
                        Ok(_) => {
                            let trimmed = line.trim();
                            if trimmed.is_empty() {
                                continue;
                            }
                            match serde_json::from_str::<HostToEditor>(trimmed) {
                                Ok(msg) => {
                                    let is_close = matches!(msg, HostToEditor::Close {});
                                    let _ = in_tx.send(ClientEvent::Message(msg));
                                    wake();
                                    if is_close {
                                        return;
                                    }
                                }
                                Err(e) => {
                                    break Some(format!("bad host message: {e}"));
                                }
                            }
                        }
                        Err(e) => break Some(e.to_string()),
                    }
                };
                let _ = in_tx.send(ClientEvent::Disconnected(reason));
                wake();
            });

        Ok(Self {
            out_tx,
            in_rx,
            writer_handle,
        })
    }

    pub fn send(&self, msg: EditorToHost) -> bool {
        self.out_tx.send(msg).is_ok()
    }

    pub fn try_recv(&self) -> Option<ClientEvent> {
        self.in_rx.try_recv().ok()
    }

    /// Briefly wait for queued terminal messages (e.g. `commit`/`cancel`/`closed`) to flush.
    pub fn flush_on_exit(&mut self) {
        let (dummy_tx, _) = mpsc::channel();
        let old_tx = std::mem::replace(&mut self.out_tx, dummy_tx);
        drop(old_tx);
        if let Some(h) = self.writer_handle.take() {
            let _ = h.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    #[cfg(unix)]
    fn editor_ipc_roundtrip_and_exchange_read() {
        use std::os::unix::net::UnixListener;

        let dir = std::env::temp_dir().join(format!("mos-particular-ipc-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let sock_path = dir.join("sess.sock");
        let ex_path = dir.join("sess.frames");

        let px: Vec<[f32; 4]> = vec![
            [0.25, 0.5, 0.75, 1.0],
            [1.0, 0.2, 0.1, 1.0],
            [0.0, 0.0, 0.0, 1.0],
            [0.8, 0.8, 0.8, 0.5],
        ];
        {
            let mut f = File::create(&ex_path).unwrap();
            let mut bytes = Vec::with_capacity(px.len() * 16);
            for p in &px {
                for &v in p {
                    bytes.extend_from_slice(&v.to_ne_bytes());
                }
            }
            f.write_all(&bytes).unwrap();
        }

        let listener = UnixListener::bind(&sock_path).unwrap();
        let addr = format!("unix://{}", sock_path.display());

        let server = thread::spawn(move || {
            let (mut s, _) = listener.accept().unwrap();
            s.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
            let mut r = BufReader::new(s.try_clone().unwrap());
            let mut line = String::new();

            r.read_line(&mut line).unwrap();
            let m: EditorToHost = serde_json::from_str(line.trim()).unwrap();
            assert_eq!(
                m,
                EditorToHost::Hello {
                    session_id: "s1".into(),
                    auth_token: "tok".into()
                }
            );

            line.clear();
            r.read_line(&mut line).unwrap();
            let m: EditorToHost = serde_json::from_str(line.trim()).unwrap();
            assert!(matches!(m, EditorToHost::RequestFrame { time: Some(1.0), max_dim: Some(64) }));

            let frame_msg = HostToEditor::FrameReady {
                time: 1.0,
                image: ImageRef { offset: 0, width: 2, height: 2, origin: [0.0, 0.0], scale: 1.0 },
                layer_size: [2.0, 2.0],
                comp_size: [2.0, 2.0],
            };
            writeln!(s, "{}", serde_json::to_string(&frame_msg).unwrap()).unwrap();
            writeln!(s, "{}", serde_json::to_string(&HostToEditor::Focus {}).unwrap()).unwrap();
            writeln!(s, "{}", serde_json::to_string(&HostToEditor::Close {}).unwrap()).unwrap();
            s.flush().unwrap();

            line.clear();
            r.read_line(&mut line).unwrap();
            assert!(matches!(serde_json::from_str::<EditorToHost>(line.trim()).unwrap(), EditorToHost::PreviewParams { .. }));
            line.clear();
            r.read_line(&mut line).unwrap();
            assert!(matches!(serde_json::from_str::<EditorToHost>(line.trim()).unwrap(), EditorToHost::Commit { .. }));
            line.clear();
            r.read_line(&mut line).unwrap();
            assert_eq!(serde_json::from_str::<EditorToHost>(line.trim()).unwrap(), EditorToHost::Closed {});
        });

        let mut client = EditorSessionClient::connect(&addr, "s1", "tok", Arc::new(|| {})).unwrap();
        assert!(client.send(EditorToHost::RequestFrame { time: Some(1.0), max_dim: Some(64) }));

        let mut got_frame = None;
        let mut got_focus = false;
        let mut got_close = false;
        let deadline = std::time::Instant::now() + Duration::from_secs(3);
        while std::time::Instant::now() < deadline && !(got_frame.is_some() && got_focus && got_close) {
            if let Some(ev) = client.try_recv() {
                match ev {
                    ClientEvent::Message(HostToEditor::FrameReady { image, .. }) => got_frame = Some(image),
                    ClientEvent::Message(HostToEditor::Focus {}) => got_focus = true,
                    ClientEvent::Message(HostToEditor::Close {}) => got_close = true,
                    _ => {}
                }
            } else {
                thread::sleep(Duration::from_millis(5));
            }
        }
        let img = got_frame.expect("frame_ready");
        let read_px = read_exchange_frame(ex_path.to_str().unwrap(), &img).unwrap();
        assert_eq!(read_px.len(), 16);
        assert!((read_px[0] - 0.25).abs() < 1e-6);
        assert!((read_px[5] - 0.2).abs() < 1e-6);
        assert!((read_px[15] - 0.5).abs() < 1e-6);
        assert!(got_focus && got_close);

        assert!(client.send(EditorToHost::PreviewParams {
            set_params: vec![UiParamUpdate { id: "particular_studio_ui".into(), value: serde_json::json!("{}") }],
            merge_key: Some("live".into()),
        }));
        assert!(client.send(EditorToHost::Commit { set_params: vec![] }));
        assert!(client.send(EditorToHost::Closed {}));
        client.flush_on_exit();
        server.join().unwrap();
        let _ = std::fs::remove_dir_all(&dir);
    }
}
