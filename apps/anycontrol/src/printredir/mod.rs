//! B1 print redirection: make a printer attached to one machine usable from
//! the other machine's print dialogs (Ctrl+P), with spool bytes riding the
//! AnyControl channel instead of a local port.
//!
//! - `ipp`: minimal IPP codec for the controller-side virtual queue.
//! - `spool`: host-side RAW spooler writer (USB and network printers alike).
//! - `queue`: controller-side virtual queue creation/removal.
//!
//! Channel mount/unmount and UI wiring land with the first on-device round.

pub mod ipp;
pub use ipp::PRINTREDIR_ALPN;
pub mod http;
pub mod queue;
pub mod server;
pub mod spool;

#[cfg(windows)]
pub mod channel;