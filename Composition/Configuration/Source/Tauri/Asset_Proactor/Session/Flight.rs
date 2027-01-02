//! # MountainComposition::Tauri::Asset_Proactor::Session::Flight: owner metadata of one in-flight operation

/// One in-flight operation's owner metadata.
pub(super) struct Struct {
	pub(super) Kind: Flight_Kind,

	pub(super) Generation: u64,

	pub(super) Lane: Lane,
}

pub mod Job;

use crate::Tauri::Asset_Proactor::Session::Flight_Kind::Enum as Flight_Kind;
use crate::Tauri::Asset_Proactor::Vocabulary::Lane::Enum as Lane;
