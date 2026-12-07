//! jetmux's parts: for its own binary, and for programs that attach from
//! inside themselves (jet's iOS app, over [`remote`]).

pub mod attach;
pub mod config;
pub mod daemon;
pub mod keymap;
pub mod keys;
pub mod remote;
pub mod rpc;
pub mod session;
