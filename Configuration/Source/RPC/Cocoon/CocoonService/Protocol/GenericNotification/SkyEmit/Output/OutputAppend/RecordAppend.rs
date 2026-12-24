//! # SkyEmit::Output::OutputAppend::RecordAppend: retain appended output text

use crate::{
	ApplicationState::DTO::Surface::OutputChannelStateDTO::Struct as OutputChannelStateDTO,
	Environment::MountainEnvironment::MountainEnvironment,
};

/// Retains appended text in `Feature.OutputChannels` so
/// `sky:replay-events` can rebuild the Output panel after a late
/// SkyBridge boot. The DTO's `Append` enforces the per-channel byte cap.
pub(in super::super) fn Fn(
	Environment:&MountainEnvironment,

	Channel:&str,

	Text:&str,
) {
	match Channel.is_empty() || Text.is_empty() {
		true => return,

		false => {},
	}

	let _ = Environment
		.ApplicationState
		.Feature
		.OutputChannels
		.OutputChannels
		.update_or_insert(
			Channel.to_string(),
			OutputChannelStateDTO::default(),
			|_, Entry, _| {
				let _ = Entry.Append(Text);
			},
		);
}
