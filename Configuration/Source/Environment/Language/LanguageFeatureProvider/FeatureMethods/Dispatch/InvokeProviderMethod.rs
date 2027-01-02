//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Dispatch::InvokeProviderMethod: invokes a provider under an explicit RPC method
//!
//! ## Contract
//!
//! - `Fn(<Environment>, <Registration>, <Method>, <Arguments>) -> Result<Value,
//!   Error_Common::Enum>`: forwards `json!(<Arguments>)` to `<Method>` on the
//!   registration's sidecar through `InvokeProvider::ForwardCancellable`; a
//!   non-empty string at argument index 3 becomes the renderer request id; the
//!   task-local `ForwardRequestIdentifier` bound by the effect layer from the
//!   `$provide*` wire's cancellation token takes precedence.
//! - `MUST NOT` derive the RPC name from `ProviderType`; the caller supplies
//!   the exact method (for example `$prepareCallHierarchy`).
//! - Refuses a cancelled request, a Vine error or a task join error as
//!   `Error_Common::Enum::IPCError` (mechanism: `Result` returned by
//!   `ForwardCancellable`, propagated with `?`).
//!
//! ## Limits
//!
//! - Does not validate `<Method>` or the reply; the sidecar JSON value is
//!   returned as-is.
//! - Does not inspect `<Arguments>` beyond the request-id string at index 3 and
//!   the task-local cancellation key bound by the effect layer.
//! - Under `ReactorProviders` the invocation is admitted by the shared
//!   `Proactor::Runtime` with the registration's provider kind and the exact
//!   explicit method. Methods the derived catalog does not list as invocation
//!   surfaces (for example the `$resolve*` callbacks) become a structured
//!   `UnknownInvocation` gap; the default `Fallback::Legacy` policy delegates
//!   that gap to the same `ForwardCancellable` invoker, while
//!   `Fallback::Unavailable` returns the gap as an `IPCError`.

/// Forwards `<Arguments>` to the registration's sidecar under the explicit
/// `<Method>` name.
///
/// # Errors
///
/// Propagates `Error_Common::Enum::IPCError` from
/// `InvokeProvider::ForwardCancellable`.
pub(crate) async fn Fn(
	Environment: &crate::Environment::MountainEnvironment::MountainEnvironment,

	registration: &ProviderRegistrationDTO,

	method: &str,

	arguments: Vec<Value>,
) -> Result<Value, Error_Common::ErrorCommon> {
	// Prefer the cancellation token forwarded from the `$provide*` wire as a
	// task-local, then fall back to the renderer-supplied request id at
	// argument index 3.
	let RequestIdentifier = ForwardRequestIdentifier
		.try_with(|Identifier| Identifier.clone())
		.ok()
		.flatten()
		.or_else(|| {
			arguments
				.get(3)
				.and_then(|v| v.as_str())
				.filter(|s| !s.is_empty())
				.map(String::from)
		});

	#[cfg(feature = "ReactorProviders")]
	{
		use crate::Environment::Language::ReactorProviders::Proactor::{
			Invocation::{Invocation, Invoker},
			Outcome::ProviderError,
			Runtime::Runtime,
		};

		let Invocation = BuildInvocation(
			registration,
			method,
			&arguments,
			RequestIdentifier,
		);

		let OwnedEnvironment = Environment.clone();

		let Invoker: Invoker = Arc::new(move |Invocation: Invocation| {
			let Environment = OwnedEnvironment.clone();

			let SideCar = Invocation.sidecar.clone();

			let Method = Invocation.method.clone();

			let Arguments = json!(Invocation.arguments);

			let RequestID = Invocation.request_id.clone();

			let Cancellations = Environment
				.ApplicationState
				.Feature
				.LanguageProviderCancellations
				.clone();

			Box::pin(async move {
				super::super::InvokeProvider::ForwardCancellable(
					SideCar,
					Method,
					Arguments,
					Cancellations,
					RequestID,
				)
				.await
				.map_err(ProviderError::FromCommon)
			})
		});

		Runtime::Shared().Invoke(Invocation, Invoker).await.Into_Result()
	}

	#[cfg(not(feature = "ReactorProviders"))]
	{
		super::super::InvokeProvider::ForwardCancellable(
			registration.SideCarIdentifier.clone(),
			method.to_string(),
			json!(arguments),
			Environment
				.ApplicationState
				.Feature
				.LanguageProviderCancellations
				.clone(),
			RequestIdentifier,
		)
		.await
	}
}

/// Builds the proactor invocation for an explicit-method provider call.
#[cfg(feature = "ReactorProviders")]
fn BuildInvocation(
	registration:&ProviderRegistrationDTO,

	method:&str,

	arguments:&[Value],

	request_id:Option<String>,
) -> crate::Environment::Language::ReactorProviders::Proactor::Invocation::Invocation
{
	crate::Environment::Language::ReactorProviders::Proactor::Invocation::Invocation {
		kind:registration.ProviderType,

		method:method.to_string(),

		sidecar:registration.SideCarIdentifier.clone(),

		handle:registration.Handle,

		arguments:arguments.to_vec(),

		request_id,
	}
}

#[cfg(all(test, feature = "ReactorProviders"))]
mod Test {
	use std::sync::{
		Arc,
		Mutex,
		atomic::{AtomicUsize, Ordering},
	};

	use Common::LanguageFeature::DTO::ProviderType;
	use Reactor::Capability::Fallback::Fallback;
	use serde_json::json;

	use crate::{
		ApplicationState::DTO::Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO,
		Environment::Language::ReactorProviders::Proactor::{
			Config::Config,
			Invocation::{Invocation, Invoker, InvokerFuture},
			Outcome::{Outcome, ProviderGap},
			Runtime::Runtime,
			Shared,
		},
	};
	use super::BuildInvocation;

	/// Minimal registration carrying only the fields the invocation uses.
	fn Registration(
		kind: ProviderType::DTOProviderType,

		handle: u32,

		sidecar: &str,
	) -> ProviderRegistrationDTO {
		ProviderRegistrationDTO {
			Handle: handle,

			ProviderType: kind,

			Selector: json!(null),

			SideCarIdentifier: sidecar.to_string(),

			ExtensionIdentifier: json!("test.extension"),

			Options: None,
		}
	}

	/// Explicit-method invocations keep the registration identity, arguments
	/// and renderer request id.
	#[test]
	fn explicit_method_invocation_carries_registration_and_request_id() {
		let registration = Registration(
			ProviderType::DTOProviderType::CallHierarchy,
			7,
			"cocoon-main",
		);

		let arguments = vec![
			json!(7),
			json!("file:///workspace/main.rs"),
			json!({ "lineNumber":1, "column":1 }),
		];

		let invocation = BuildInvocation(
			&registration,
			"$prepareCallHierarchy",
			&arguments,
			Some("request-1".to_string()),
		);

		assert_eq!(
			invocation.kind,
			ProviderType::DTOProviderType::CallHierarchy
		);

		assert_eq!(invocation.method, "$prepareCallHierarchy");

		assert_eq!(invocation.sidecar, "cocoon-main");

		assert_eq!(invocation.handle, 7);

		assert_eq!(invocation.arguments, arguments);

		assert_eq!(invocation.request_id.as_deref(), Some("request-1"));

		let without = BuildInvocation(
			&registration,
			"$provideCallHierarchyIncomingCalls",
			&arguments,
			None,
		);

		assert_eq!(without.request_id, None);

		assert_eq!(without.method, "$provideCallHierarchyIncomingCalls");
	}

	/// A derived hierarchy explicit method is admitted by the proactor and the
	/// invoker receives the same invocation the hook built.
	#[test]
	fn derived_hierarchy_method_runs_through_proactor_invoker() {
		Shared::Get().block_on(async {
			let runtime = Runtime::New(Config::default());

			let registration = Registration(
				ProviderType::DTOProviderType::CallHierarchy,
				11,
				"cocoon-main",
			);

			let invocation = BuildInvocation(
				&registration,
				"$prepareCallHierarchy",
				&[json!(11), json!("file:///workspace/main.rs")],
				Some("req-hierarchy".to_string()),
			);

			let seen = Arc::new(Mutex::new(None::<Invocation>));

			let calls = Arc::new(AtomicUsize::new(0));

			let invoker: Invoker = {
				let seen = seen.clone();

				let calls = calls.clone();

				Arc::new(move |invocation: Invocation| -> InvokerFuture {
					let seen = seen.clone();

					let calls = calls.clone();

					Box::pin(async move {
						calls.fetch_add(1, Ordering::SeqCst);

						*seen.lock().expect("seen lock") = Some(invocation);

						Ok(json!([{ "name":"main" }]))
					})
				})
			};

			assert_eq!(
				runtime.Invoke(invocation, invoker).await,
				Outcome::Delivered(json!([{ "name":"main" }]))
			);

			assert_eq!(calls.load(Ordering::SeqCst), 1);

			let seen = seen
				.lock()
				.expect("seen lock")
				.clone()
				.expect("invocation recorded");

			assert_eq!(seen.kind, ProviderType::DTOProviderType::CallHierarchy);

			assert_eq!(seen.method, "$prepareCallHierarchy");

			assert_eq!(seen.sidecar, "cocoon-main");

			assert_eq!(seen.handle, 11);

			assert_eq!(seen.request_id.as_deref(), Some("req-hierarchy"));

			assert_eq!(runtime.Metrics().gaps.Value(), 0);
		});
	}

	/// A resolve callback is not a derived invocation surface: the default
	/// `Legacy` fallback still runs the existing forward, while `Unavailable`
	/// returns the structured gap without calling the invoker.
	#[test]
	fn resolve_callback_gap_delegates_to_legacy_or_is_structured() {
		Shared::Get().block_on(async {
			let registration = Registration(
				ProviderType::DTOProviderType::Completion,
				3,
				"cocoon-main",
			);

			let arguments = vec![json!(3), json!({ "id":1 })];

			let counting = |calls: Arc<AtomicUsize>| -> Invoker {
				Arc::new(move |_invocation: Invocation| -> InvokerFuture {
					let calls = calls.clone();

					Box::pin(async move {
						calls.fetch_add(1, Ordering::SeqCst);

						Ok(json!({ "label":"resolved" }))
					})
				})
			};

			let legacy_calls = Arc::new(AtomicUsize::new(0));

			let legacy = Runtime::New(Config::default());

			assert_eq!(
				legacy
					.Invoke(
						BuildInvocation(
							&registration,
							"$resolveCompletionItem",
							&arguments,
							Some("req-resolve".to_string()),
						),
						counting(legacy_calls.clone()),
					)
					.await,
				Outcome::Delivered(json!({ "label":"resolved" }))
			);

			assert_eq!(legacy_calls.load(Ordering::SeqCst), 1);

			assert_eq!(legacy.Metrics().gaps.Value(), 1);

			assert_eq!(legacy.Metrics().fallbacks.Value(), 1);

			let unavailable_calls = Arc::new(AtomicUsize::new(0));

			let unavailable = Runtime::New(
				Config::default().With_Fallback(Fallback::Unavailable),
			);

			let outcome = unavailable
				.Invoke(
					BuildInvocation(
						&registration,
						"$resolveCompletionItem",
						&arguments,
						None,
					),
					counting(unavailable_calls.clone()),
				)
				.await;

			assert_eq!(
				outcome,
				Outcome::Gap(ProviderGap::UnknownInvocation {
					kind: "Completion".to_string(),

					method: "$resolveCompletionItem".to_string(),
				})
			);

			assert_eq!(unavailable_calls.load(Ordering::SeqCst), 0);

			assert!(outcome.Into_Result().is_err());
		});
	}
}

use std::sync::Arc;

use Common::Error::Common as Error_Common;
use serde_json::{Value, json};

use crate::{
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO,
	Environment::LanguageFeatureProvider::State::TaskLocal::ForwardRequestIdentifier,
};
