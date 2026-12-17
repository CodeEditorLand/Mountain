//! # Surface: the derived service and boundary registries
//!
//! ## What this is
//!
//! `Services`, `Boundaries`, `Channels` and `Proxies`: the generated tables of
//! the `Store::Service` rows (825 services: id, symbol, module, side,
//! dependents), the `Store::Boundary` rows (per service: schemas, channels,
//! proxies, holes), the `Store::Channel` rows (78 IPC channels: id, service,
//! module, side) and the `Store::Proxy` rows (170 proxies: id, interface,
//! module, side), written by `Build.rs` into `Generated/Services.rs`,
//! `Generated/Boundaries.rs`, `Generated/Channels.rs` and
//! `Generated/Proxies.rs`.
//!
//! ## Why it exists
//!
//! The derived service surface lives in `Knowledge.redb`; the binary cannot
//! read the store at runtime, so the build script emits the registries as
//! constants beside the command and route tables. A name is then checkable
//! against the binary without a store read.
//!
//! ## What it refuses
//!
//! - A handwritten list: every row comes from the store; an absent store emits
//!   an empty registry.
//!
//! ## Schema index
//!
//! `Service` and `Boundary` declare the registries.

pub mod Services {

	#![allow(non_upper_case_globals)]

	include!("Generated/Services.rs");
}

pub mod Boundaries {

	#![allow(non_upper_case_globals)]

	include!("Generated/Boundaries.rs");
}

pub mod Channels {

	#![allow(non_upper_case_globals)]

	include!("Generated/Channels.rs");
}

pub mod Proxies {

	#![allow(non_upper_case_globals)]

	include!("Generated/Proxies.rs");
}
