//! Wrap a Mountain command execution in an `INFO`-level span. Errors are
//! returned as `Error::Common::Enum` (the project-wide error type from
//! `CommonLibrary`).

use CommonLibrary::Error::Common;

#[cfg(feature = "Telemetry")]
use crate::dev_log;

#[cfg(feature = "Telemetry")]
/// Public entry point for this module.
pub async fn Fn<F, T>(
	CommandName:&str,

	Operation:F,
) -> Result<T, Common::Enum>
where
	F: std::future::Future<Output = Result<T, Common::Enum>>, {
	let Span = tracing::span!(
		tracing::Level::INFO,

		"command_execute",

		command = %CommandName
	);

	let _Enter = Span.enter();

	dev_log!("lifecycle", "Executing command: {}", CommandName);

	let Start = std::time::Instant::now();

	match Operation.await {
		Ok(Result) => {
			dev_log!(
				"lifecycle",
				"Command executed successfully: {} (duration: {:?})",
				CommandName,
				Start.elapsed()
			);

			Ok(Result)
		},

		Err(Err) => {
			dev_log!(
				"lifecycle",
				"error: Command execution failed: {} (duration: {:?}, error: \
				 {})",
				CommandName,
				Start.elapsed(),
				Err
			);

			Err(Err)
		},
	}
}

#[cfg(not(feature = "Telemetry"))]
/// Public entry point for this module.
pub async fn Fn<F, T>(
	_CommandName:&str,

	Operation:F,
) -> Result<T, Common::Enum>
where
	F: std::future::Future<Output = Result<T, Common::Enum>>, {
	Operation.await
}
