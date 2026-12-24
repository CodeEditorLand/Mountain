//! # LibraryMountain::ExtensionManagement::Gallery::Platform::Engine::Engine_Range_Allows_At: Engine_Range_Allows_At

/// `Engine_Range_Allows` with a product date for the `notBefore` suffix check.
pub fn Fn(
	Range:&str,

	ProductVersion:&str,

	ProductDate:Option<&str>,
) -> bool {
	let Range = Range.trim();

	if Range == "*" {
		return true;
	}

	let Parsed = match Parse_Range::Fn(Range) {
		Some(Parsed) => Parsed,

		None => return false,
	};

	let (Current_Major, Current_Minor, Current_Patch) =
		match Parse_Version_Core::Fn(ProductVersion) {
			Some(Version) => Version,

			None => return false,
		};

	let ProductParts = ProductDate.and_then(Parse_ProductDate::Fn);

	// VS Code requires a specific major (and minor for 0.x) in the range.
	if Parsed.Major == 0 {
		if !Parsed.MajorEqual || !Parsed.MinorEqual {
			return false;
		}
	} else if !Parsed.MajorEqual {
		return false;
	}

	let mut MajorBase = Parsed.Major;

	let mut MinorBase = Parsed.Minor;

	let mut PatchBase = Parsed.Patch;

	let mut MajorEqual = Parsed.MajorEqual;

	let mut MinorEqual = Parsed.MinorEqual;

	let mut PatchEqual = Parsed.PatchEqual;

	if Parsed.Caret {
		if MajorBase == 0 {
			PatchEqual = false;
		} else {
			MinorEqual = false;

			PatchEqual = false;
		}
	}

	if Parsed.Minimum {
		if Current_Major > MajorBase {
			return true;
		}

		if Current_Major < MajorBase {
			return false;
		}

		if Current_Minor > MinorBase {
			return true;
		}

		if Current_Minor < MinorBase {
			return false;
		}

		if Current_Patch < PatchBase {
			return false;
		}

		if let (Some(Parts), Some(NotBefore)) = (ProductParts, Parsed.NotBefore)
		{
			if Parts < NotBefore {
				return false;
			}
		}

		return true;
	}

	// Anything < 1.0.0 is compatible with >= 1.0.0, except exact matches.
	if Current_Major == 1
		&& MajorBase == 0
		&& (!MajorEqual || !MinorEqual || !PatchEqual)
	{
		MajorBase = 1;

		MinorBase = 0;

		PatchBase = 0;

		MajorEqual = true;

		MinorEqual = false;

		PatchEqual = false;
	}

	if Current_Major < MajorBase {
		return false;
	}

	if Current_Major > MajorBase {
		return !MajorEqual;
	}

	if Current_Minor < MinorBase {
		return false;
	}

	if Current_Minor > MinorBase {
		return !MinorEqual;
	}

	if Current_Patch < PatchBase {
		return false;
	}

	if Current_Patch > PatchBase {
		return !PatchEqual;
	}

	if let (Some(Parts), Some(NotBefore)) = (ProductParts, Parsed.NotBefore) {
		if Parts < NotBefore {
			return false;
		}
	}

	true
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

use crate::ExtensionManagement::Gallery::Platform::Engine::Parse_ProductDate;
use crate::ExtensionManagement::Gallery::Platform::Engine::Parse_Range;
use crate::ExtensionManagement::Gallery::Platform::Version::Parse_Version_Core;
