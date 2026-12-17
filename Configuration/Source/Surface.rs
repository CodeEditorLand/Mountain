//! # Surface: the derived service and boundary registries
//!
//! ## What this is
//!
//! `Services`, `Boundaries`, `Channels`, `Proxies`, `ExtensionPoints`,
//! `StateFamilies` and `Menus`: the generated tables of the `Store::Service`
//! rows (825 services: id, symbol, module, side, dependents), the
//! `Store::Boundary` rows (per service: schemas, channels, proxies, holes),
//! the `Store::Channel` rows (78 IPC channels: id, service, module, side),
//! the `Store::Proxy` rows (170 proxies: id, interface, module, side), the
//! `Store::ExtensionPoint` rows (53 extension points: id, owner, module), the
//! `Store::StateFamily` rows (350 state families: name, module, members) and
//! the `Store::Menu` rows (593 menus: command, group, when, module), written
//! by `Build.rs` into `Generated/<Name>.rs`.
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

pub mod ExtensionPoints {
	#![allow(non_upper_case_globals)]

	include!("Generated/ExtensionPoints.rs");
}

pub mod StateFamilies {
	#![allow(non_upper_case_globals)]

	include!("Generated/StateFamilies.rs");
}

pub mod Menus {
	#![allow(non_upper_case_globals)]

	include!("Generated/Menus.rs");
}

pub mod Settlement {
	#![allow(non_upper_case_globals)]

	include!("Generated/Settlement.rs");
}
