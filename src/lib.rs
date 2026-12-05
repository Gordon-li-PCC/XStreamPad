//! X流柄 / XStreamPad — XBOX Streaming & Mapping Control Pad.
//! Xbox 串流 + 键鼠映射手柄。

pub mod i18n;
pub mod keys;
mod native_input;
mod input_timing;
pub mod vigem;
pub mod audio;
pub mod auth;
pub mod chime;
pub mod mapper;
pub mod packet;
pub mod profile;
pub mod storage;
pub mod stream;
pub mod glpipe;
pub mod pacing;
pub mod testvideo;
pub mod video;
#[cfg(windows)]
pub mod hwdecode;
pub mod xhome;

/// Pick the TLS crypto backend once (several dependencies enable different ones).
pub fn init_crypto() {
    let _ = rustls::crypto::ring::default_provider().install_default();
}

mod mouse_layout;
mod support;
pub mod app;
pub mod keyboard;
pub mod padview;
pub mod theme;

pub mod branding;
