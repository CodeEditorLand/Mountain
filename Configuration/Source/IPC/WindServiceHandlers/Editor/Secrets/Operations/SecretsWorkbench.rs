//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Secrets::Operations::SecretsWorkbench: secrets:workbench
//!
//! ## Contract
//!
//! - `Fn(<RunTime>, <Arguments>) -> Result<Value, String>`: handles the one
//!   `secrets:workbench` wire with `[operation, key?, value?]` arguments:
//!   - `get`: reads `key` from the workbench secret namespace and returns the
//!     stored string or `null` when absent;
//!   - `set`: stores `value` under `key` and returns `null`;
//!   - `delete`: removes `key` and returns `null` (an absent key is success);
//!   - `keys`: returns every workbench secret key as a JSON array of strings.
//! - `MUST` delegate every operation to `Common::Secret::Provider::Trait` (the
//!   one OS keyring owner) under `Secrets::Namespace::Const`; no local cache or
//!   table exists (mechanism: the single `Dispatch` call and the
//!   `RunTime.Environment.Require()` provider).
//! - `MUST NOT` log or echo a secret value: `dev_log!` receives only the
//!   operation name and key, and error strings come from the provider's own
//!   `Common::ErrorCommon` display (mechanism: `DescribeOperation` and the
//!   `set` arm).
//! - Refuses a missing or non-string operation, key or value, and an unknown
//!   operation, as `Err(String)` (mechanism: `Result` via `ok_or_else`).
//!
//! ## Limits
//!
//! - Does not validate key length or format beyond being a JSON string.
//! - The provider logs the extension identifier and key only; this handler adds
//!   the same key-only trace under the `storage-verbose` dev-log tag.
//! - Keys are the opaque `ISecretStorageProvider` keys; extension secrets use
//!   the `{ extensionId, key }` JSON shape from `MainThreadSecretState`.
//!
//! ## Surface descriptor projection
//!
//! - Derived row addresses from `DeriveTransport::Transport::Project::
//!   SurfaceDescriptor`: IPC entry `HostBoundaryIPC:IPC.secrets:workbench`
//!   (`Command`, `Hosted::Boundary` codec, `TierIPC`, `Mountain`), prefix
//!   channel `HostBoundaryIPC:Channel.IPC/secrets` (`Stream`, `Mountain`) and
//!   handler row `WorkbenchService:Handler.secrets:workbench`
//!   (`RequestResponse`); the channel entry lives in
//!   `Common::Workbench::IPC::Channel::Enum::SecretsWorkbench`.
//! - Folded onto `Common::Surface::Runtime::Bridge<RequestResponse>`: `Run`
//!   looks up the generated `HostBoundaryIPC:IPC.secrets:workbench` row from
//!   `crate::Generated_Transport_SurfaceDescriptor::By_Kind` (no hand
//!   descriptor table), wraps it in `Bridge<RequestResponse>` with the
//!   `MountainIPCInvoke` transport, encodes/decodes through
//!   `Runtime::JsonCodec` (`Hosted::Boundary`) and executes through
//!   `Surface<RequestResponse>::Execute` (descriptor validation, owner gate,
//!   scope, effect ledger, diagnostics).
//! - Because `Surface::Execute` is synchronous and the keyring provider is
//!   async, `Run` validates the generated descriptor before the provider call,
//!   then executes the result through the synchronous bridge handler; the
//!   bridge still validates the descriptor, request codec, owner gate, scope,
//!   effect ledger and response codec around the result.

/// Handles the `secrets:workbench` wire for `Arguments`.
///
/// # Errors
///
/// Returns `Err` when an argument is missing or has the wrong type, the
/// operation is unknown, or the keyring provider refuses the operation.
pub async fn Fn(
	RunTime: Arc<ApplicationRunTime>,

	Arguments: Vec<Value>,
) -> Result<Value, String> {
	let Provider: Arc<dyn Secret::Provider::SecretProviderTrait> =
		RunTime.Environment.Require();

	Run(Provider.as_ref(), Arguments).await
}

/// The generated `SurfaceDescriptor` row for the `secrets:workbench` IPC entry.
pub(crate) fn Descriptor() -> Result<Common::Notice::SurfaceDescriptor, String>
{
	crate::Generated_Transport_SurfaceDescriptor::By_Kind(
		Common::Surface::Kind::Enum::HostBoundaryIPC,
	)
	.into_iter()
	.find(|Row| {
		Row.Body.Shape == "IPC"
			&& Row.Body.Member
				== Store::Foundation::Vocabulary::IPC::Secrets::Workbench::Const
	})
	.ok_or_else(|| {
		"secrets:workbench: generated HostBoundaryIPC descriptor row is missing; \
		 run Maintain Codegen Transport"
			.to_string()
	})
}

/// Runs one workbench secret operation through the generic
/// `Bridge<RequestResponse>` surface over the generated descriptor row.
pub(crate) async fn Run(
	Provider: &dyn Secret::Provider::SecretProviderTrait,

	Arguments: Vec<Value>,
) -> Result<Value, String> {
	let Descriptor = Descriptor()?;

	let Bridge = Common::Surface::Runtime::Bridge::<
		Common::Surface::Pattern::RequestResponse,
	>::New(Descriptor.Body, "MountainIPCInvoke".to_string());

	let Codec = Common::Surface::Runtime::JsonCodec;

	Bridge.Surface().Validate()?;

	let Encoded_Request = Codec.Encode(&Value::Array(Arguments.clone()))?;

	let Outcome = Dispatch(Provider, &Arguments).await;

	let Encoded_Response =
		Bridge.Request(Encoded_Request, move |_Surface, Request| {
			let _ = Codec.Decode(&Request)?;

			let Response = Outcome?;

			Codec.Encode(&Response)
		})?;

	Bridge.Close();

	Codec.Decode(&Encoded_Response)
}

/// Dispatches one workbench secret operation through the keyring provider.
pub(crate) async fn Dispatch(
	Provider: &dyn Secret::Provider::SecretProviderTrait,

	Arguments: &[Value],
) -> Result<Value, String> {
	let Operation = Arguments
		.first()
		.and_then(Value::as_str)
		.ok_or_else(|| "Missing secrets operation".to_string())?;

	match Operation {
		"get" => {
			let Key = RequiredKey(Arguments)?;

			dev_log!("storage-verbose", "{}", DescribeOperation("get", &Key));

			match Provider.GetSecret(Namespace::Const.to_string(), Key).await {
				Ok(Some(Stored)) => Ok(json!(Stored)),

				Ok(None) => Ok(Value::Null),

				Err(Error) => Err(Error.to_string()),
			}
		},

		"set" => {
			let Key = RequiredKey(Arguments)?;

			let SecretValue = Arguments
				.get(2)
				.and_then(Value::as_str)
				.ok_or_else(|| "Missing secret value".to_string())?;

			dev_log!("storage-verbose", "{}", DescribeOperation("set", &Key));

			Provider
				.StoreSecret(
					Namespace::Const.to_string(),
					Key,
					SecretValue.to_string(),
				)
				.await
				.map(|()| Value::Null)
				.map_err(|Error| Error.to_string())
		},

		"delete" => {
			let Key = RequiredKey(Arguments)?;

			dev_log!(
				"storage-verbose",
				"{}",
				DescribeOperation("delete", &Key)
			);

			Provider
				.DeleteSecret(Namespace::Const.to_string(), Key)
				.await
				.map(|()| Value::Null)
				.map_err(|Error| Error.to_string())
		},

		"keys" => {
			dev_log!("storage-verbose", "secrets:keys");

			Provider
				.GetSecretKeys(Namespace::Const.to_string())
				.await
				.map(|Keys| json!(Keys))
				.map_err(|Error| Error.to_string())
		},

		_ => Err(format!("Unknown secrets operation: {Operation}")),
	}
}

/// The required string key at `Arguments[1]`.
fn RequiredKey(Arguments: &[Value]) -> Result<String, String> {
	Arguments
		.get(1)
		.and_then(Value::as_str)
		.map(str::to_string)
		.ok_or_else(|| "Missing secrets key".to_string())
}

/// The key-only dev-log line for one operation; never receives a value.
pub(crate) fn DescribeOperation(Operation: &str, Key: &str) -> String {
	format!("secrets:{Operation} key: {Key}")
}

#[cfg(test)]
mod Test {
	use std::{collections::BTreeMap, sync::Mutex};

	use async_trait::async_trait;
	use serde_json::json;

	/// An in-memory keyring stand-in that fails for the key `fail`.
	#[derive(Default)]
	struct FakeProvider {
		Entries: Mutex<BTreeMap<String, String>>,
	}

	impl Common::Environment::RuntimeEnvironment for FakeProvider {}

	#[async_trait]
	impl Secret::Provider::SecretProviderTrait for FakeProvider {
		async fn GetSecret(
			&self,

			ExtensionIdentifier: String,

			Key: String,
		) -> Result<Option<String>, Error_Common::ErrorCommon> {
			if Key == "fail" {
				return Err(Error_Common::ErrorCommon::SecretsAccess {
					Key,
					Reason: "keyring unavailable".to_string(),
				});
			}

			let _ = ExtensionIdentifier;

			Ok(self.Entries.lock().unwrap().get(&Key).cloned())
		}

		async fn StoreSecret(
			&self,

			ExtensionIdentifier: String,

			Key: String,

			Value: String,
		) -> Result<(), Error_Common::ErrorCommon> {
			if Key == "fail" {
				return Err(Error_Common::ErrorCommon::SecretsAccess {
					Key,
					Reason: "keyring unavailable".to_string(),
				});
			}

			let _ = ExtensionIdentifier;

			self.Entries.lock().unwrap().insert(Key, Value);

			Ok(())
		}

		async fn DeleteSecret(
			&self,

			ExtensionIdentifier: String,

			Key: String,
		) -> Result<(), Error_Common::ErrorCommon> {
			if Key == "fail" {
				return Err(Error_Common::ErrorCommon::SecretsAccess {
					Key,
					Reason: "keyring unavailable".to_string(),
				});
			}

			let _ = ExtensionIdentifier;

			self.Entries.lock().unwrap().remove(&Key);

			Ok(())
		}

		async fn GetSecretKeys(
			&self,

			ExtensionIdentifier: String,
		) -> Result<Vec<String>, Error_Common::ErrorCommon> {
			let _ = ExtensionIdentifier;

			Ok(self.Entries.lock().unwrap().keys().cloned().collect())
		}
	}

	#[test]
	fn descriptor_row_is_the_generated_ipc_entry_and_builds_the_generic_bridge()
	{
		let Row =
			Descriptor().expect("generated secrets:workbench descriptor row");

		assert_eq!(Row.NoticeID, "HostBoundaryIPC:IPC.secrets:workbench");

		assert_eq!(Row.Body.Kind, Common::Surface::Kind::Enum::HostBoundaryIPC);

		assert_eq!(Row.Body.Pattern, Common::Surface::Pattern::Enum::Command);

		Common::Surface::Validate::Notice_Row(&Row)
			.expect("generated descriptor row must validate");

		let Bridge = Common::Surface::Runtime::Bridge::<
			Common::Surface::Pattern::RequestResponse,
		>::New(Row.Body, "MountainIPCInvoke".to_string());

		assert_eq!(Bridge.Surface().Describe().Member, "secrets:workbench");

		assert_eq!(
			Bridge.Surface().Route().as_deref(),
			Some("HostBoundaryIPC/IPC")
		);
	}

	#[tokio::test]
	async fn round_trip_set_get_keys_delete() {
		let Provider = FakeProvider::default();

		let Stored = Dispatch(
			&Provider,
			&[json!("set"), json!("github.auth"), json!("token")],
		)
		.await;

		assert_eq!(Stored, Ok(json!(null)));

		let Read =
			Dispatch(&Provider, &[json!("get"), json!("github.auth")]).await;

		assert_eq!(Read, Ok(json!("token")));

		let Keys = Dispatch(&Provider, &[json!("keys")]).await;

		assert_eq!(Keys, Ok(json!(["github.auth"])));

		let Deleted =
			Dispatch(&Provider, &[json!("delete"), json!("github.auth")]).await;

		assert_eq!(Deleted, Ok(json!(null)));

		assert_eq!(
			Dispatch(&Provider, &[json!("get"), json!("github.auth")]).await,
			Ok(json!(null))
		);
	}

	#[tokio::test]
	async fn failure_maps_to_error_without_the_secret_value() {
		let Provider = FakeProvider::default();

		let Failed = Dispatch(
			&Provider,
			&[json!("set"), json!("fail"), json!("super-secret-value")],
		)
		.await;

		let Error = Failed.expect_err("a keyring refusal must surface");

		assert!(Error.contains("keyring unavailable"));

		assert!(!Error.contains("super-secret-value"));

		assert!(
			!DescribeOperation("set", "fail").contains("super-secret-value")
		);
	}

	#[tokio::test]
	async fn missing_arguments_and_unknown_operations_are_refused() {
		let Provider = FakeProvider::default();

		assert!(Dispatch(&Provider, &[]).await.is_err());

		assert!(Dispatch(&Provider, &[json!("get")]).await.is_err());

		assert!(
			Dispatch(&Provider, &[json!("set"), json!("k")]).await.is_err()
		);

		assert!(Dispatch(&Provider, &[json!("unknown")]).await.is_err());
	}

	use Common::{
		Error::Common as Error_Common,
		Secret,
		Secret::Provider::SecretProviderTrait as _,
	};

	use super::*;
}

use std::sync::Arc;

use Common::{
	Environment::Requires::EnvironmentRequires as _,
	Secret,
	Secret::Provider::SecretProviderTrait as _,
	Surface::Runtime::Codec as _,
};
use serde_json::{Value, json};

use super::super::Namespace;
use crate::{
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
