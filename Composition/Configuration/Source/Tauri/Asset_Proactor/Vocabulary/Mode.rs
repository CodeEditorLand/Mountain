//! # MountainComposition::Tauri::Asset_Proactor::Vocabulary::Mode: which stages of the materialization one job runs

/// Which stages of the materialization one job runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Enum {
	/// Copy every planned file only; no prune, validation or manifest.
	Copy,

	/// Copy every planned file, then prune/validate/manifest through the
	/// existing `Embedded_Assets::Run` (the `Materialize_Static_Application_At`
	/// contract).
	Materialize,
}

pub mod As_Str;
