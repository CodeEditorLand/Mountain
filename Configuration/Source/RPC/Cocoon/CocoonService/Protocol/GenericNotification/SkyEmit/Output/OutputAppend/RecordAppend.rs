//! # SkyEmit::Output::OutputAppend::RecordAppend: retain appended output text

/// Retains appended text in `Feature.OutputChannels` so
/// `sky:replay-events` can rebuild the Output panel after a late
/// SkyBridge boot. The DTO's `Append` enforces the per-channel byte cap.
#[cfg(not(feature = "ReactorOutput"))]
pub(in super::super) fn Fn(
	Environment: &MountainEnvironment,

	Channel: &str,

	Text: &str,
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

/// `ReactorOutput` mode: sends a typed `RecordAppend` command to the output
/// channels reactor, which inserts a default row when absent and applies the
/// DTO's `Append` cap.
#[cfg(feature = "ReactorOutput")]
pub(in super::super) async fn Fn(
	Environment: &MountainEnvironment,

	Channel: &str,

	Text: &str,
) {
	match Channel.is_empty() || Text.is_empty() {
		true => return,

		false => {},
	}

	Environment
		.ApplicationState
		.Feature
		.OutputChannels
		.OutputChannels
		.RecordAppend(Channel, Text)
		.await;
}

use crate::{
	ApplicationState::DTO::Surface::OutputChannelStateDTO::SurfaceOutputChannelStateDTO as OutputChannelStateDTO,
	Environment::MountainEnvironment::MountainEnvironment,
};
