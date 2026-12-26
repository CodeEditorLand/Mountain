//! # LibraryMountain::ExtensionManagement::Gallery::Platform::Version::Compare_Pre: Compare_Pre

/// Compares the prerelease suffixes of two versions.
pub(in crate::ExtensionManagement::Gallery) fn Fn(
	Left:&str,

	Right:&str,
) -> Ordering {

	let mut LeftParts = Left.split('.');

	let mut RightParts = Right.split('.');

	loop {
		match (LeftParts.next(), RightParts.next()) {
			(None, None) => return Ordering::Equal,

			(None, Some(_)) => return Ordering::Less,

			(Some(_), None) => return Ordering::Greater,

			(Some(Left), Some(Right)) => {
				let Compared = match (Left.parse::<u64>(), Right.parse::<u64>())

				{
					(Ok(Left), Ok(Right)) => Left.cmp(&Right),

					(Ok(_), Err(_)) => Ordering::Less,

					(Err(_), Ok(_)) => Ordering::Greater,

					(Err(_), Err(_)) => Left.cmp(Right),
				};

				if Compared != Ordering::Equal {
					return Compared;
				}
			},
		}
	}
}

use std::{
	cmp::Ordering,
	path::PathBuf,
	sync::{
		OnceLock,
		atomic::{AtomicU64, Ordering as AtomicOrdering},
	},
	time::{SystemTime, UNIX_EPOCH},
};

use serde_json::{Map, Value, json};
