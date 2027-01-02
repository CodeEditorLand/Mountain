//! # MountainComposition::Tauri::Asset_Proactor::Vocabulary::Lane: the bounded worker lane one operation runs on

/// The bounded worker lane one operation runs on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Enum {
	/// One per-file copy (`Options::Copy_Workers` concurrent operations).
	Copy,

	/// A plan walk or the embed/prune/manifest stage
	/// (`Options::Stage_Workers` concurrent operations).
	Stage,
}

pub mod As_Str;
