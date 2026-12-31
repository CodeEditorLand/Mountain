//! # LibraryMountain::Binary::Build::Builder::Scheme::DNSPort: DNS port managed state
//!
//! ## Contract
//!
//! - `Struct(pub u16)`: holds the DNS server port number as Tauri managed state
//!   so the Mist DNS commands receive it through `State<Struct>`.
//!
//! ## Limits
//!
//! - None: plain newtype over the port number; `0` means the DNS server is not
//!   running.

/// DNS port managed state structure
///
/// This struct holds the DNS server port number and is managed by Tauri
/// as application state, making it accessible to Tauri commands.
#[derive(Clone, Debug)]
pub struct SchemeDNSPort(pub u16);
