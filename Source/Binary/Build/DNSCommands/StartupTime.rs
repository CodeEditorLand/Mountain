//! # DNSCommands::StartupTime: when the DNS server bound
//!
//! ## What this is
//!
//! The wall-clock instant the Hickory server bound its UDP socket, captured
//! once and returned to the webview through `dns_get_server_info`.
//!
//! ## What it refuses
//!
//! - A second capture: the cell is set once by `Init::Fn`.
//! - A panic when nothing was recorded: `Get::Fn` reads `unknown`.
//!
//! Schema index: this file declares its children and holds the one cell.

use once_cell::sync::OnceCell;

pub(crate) static Const:OnceCell<String> = OnceCell::new();

pub mod Get;

pub mod Init;
