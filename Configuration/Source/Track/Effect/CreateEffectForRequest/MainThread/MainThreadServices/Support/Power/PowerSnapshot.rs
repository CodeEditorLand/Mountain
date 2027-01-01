//! # CreateEffectForRequest::MainThread::Families::MainThreadServices::Support::Power::PowerSnapshot: last observed power state

/// Last observed power state used to detect changes for the ext-host events.
#[derive(Clone)]
pub(super) struct PowerPowerSnapshot {
	pub(super) Battery: bool,

	pub(super) Locked: bool,

	pub(super) Thermal: String,
}
