//! # CreateEffectForRequest::SCM::Transport::SkyRequest: SCM Sky UI request

/// Sends one SCM UI request and returns its reply, falling back to `null` when
/// Sky does not answer.
pub(in super::super) async fn Fn(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	Channel:&str,

	Payload:Value,
) -> Value {

	match crate::Environment::UserInterfaceProvider::Request::SendUserInterfaceRequest::Fn(
		Environment,

		Channel,

		Payload,
	)
	.await
	{
		Ok(Result) => Result,

		Err(Error) => {
			dev_log!(
				"scm",

				"warn: [SCM] {} did not answer ({:?}); returning null",

				Channel,

				Error
			);

			Value::Null
		},
	}
}

use serde_json::Value;

use crate::dev_log;
