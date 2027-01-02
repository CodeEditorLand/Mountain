//! # LibraryMountain::IPC::DevLog::Path::AppDataPrefix::DetectAppDataPrefix: scan the app-data base directory for a `SegmentPrefix*MountainSegment` entry, preferring one that ends with the binary signature

/// Scan the app-data base directory for a `SegmentPrefix*MountainSegment`
/// entry, preferring one that ends with the binary signature.
pub(in crate::IPC::DevLog::Output::Path::AppDataPrefix) fn Fn() -> Option<String>
{
	let Home = Hosted::Environment::Read::String(
		Common::Probe::ToolInstall::Environment::HomeEnv::Const,
	)?;

	let Base = Common::Probe::Root::Lookup::Resolve::Fn(
		std::path::Path::new(&Home),
		Common::Probe::Root::Root::MacAppSupport::Const,
	);

	let Signature = BinarySignature();

	let mut FirstMatchingMountain: Option<String> = None;

	match std::fs::read_dir(&Base) {
		Ok(Entries) => {
			for Entry in Entries.flatten() {
				let Name = Entry.file_name();

				let Name = Name.to_string_lossy().into_owned();

				if !Name.starts_with(
					Common::Probe::Root::Segment::SegmentPrefix::Const,
				) || !Name.contains(
					Common::Probe::Root::Segment::MountainSegment::Const,
				) {
					continue;
				}

				let Candidate = Base.join(&Name);

				if Name.ends_with(&Signature) {
					return Some(Candidate.to_string_lossy().into_owned());
				}

				if FirstMatchingMountain.is_none() {
					FirstMatchingMountain =
						Some(Candidate.to_string_lossy().into_owned());
				}
			}
		},

		Err(_) => {},
	}

	FirstMatchingMountain
}

use std::sync::{Mutex, OnceLock};

use crate::IPC::DevLog::Path::AppDataPrefix::BinarySignature::Fn as BinarySignature;
