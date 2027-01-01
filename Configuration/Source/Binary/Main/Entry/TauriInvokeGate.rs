//! # LibraryMountain::Binary::Main::Entry::TauriInvokeGate: static allowlist gate for Tauri invokes
//!
//! ## Contract
//!
//! - `Fn(Handler) -> impl Fn(Invoke<Wry>) -> bool`: wraps Tauri's generated
//!   invoke handler. Every application command is evaluated through
//!   `Hosted::Authorization` against the compile-time generated
//!   `Tables::TauriSecurity::ALLOWED_COMMANDS` table (strictly sorted,
//!   allocation-free binary search on allow) before the generated dispatcher
//!   runs; a refusal records the evaluator's audit diagnostic.
//! - A command absent from the generated allowlist is rejected with Tauri's own
//!   release-mode ACL error text (`Command <name> not allowed by ACL`) and
//!   never dispatched.
//! - Tauri's resolved ACL remains authoritative: it runs before this gate and
//!   still enforces denies, windows/webviews, origins and scopes, producing its
//!   own diagnostics. Plugin commands (`plugin:<name>|<command>`) are routed by
//!   Tauri before the application invoke handler and never reach this gate.
//!
//! ## Limits
//!
//! - Additive defence in depth, not a replacement for the ACL: a stale
//!   generated table can only make the gate stricter than the embedded ACL.
//!   `Binary/Main/Entry/TauriSecurity::Fn` reports that drift once the event
//!   loop is ready (`RunEvent::Ready`).
//! - With Tauri's `dynamic-acl` feature enabled, capabilities added at runtime
//!   would not be in the static table; Land keeps `dynamic-acl` off
//!   (`Element/Mountain/Cargo.toml`).

/// Wrap Tauri's generated invoke handler with the generated static allowlist
/// gate.
pub fn Fn<Handler>(
	Handler: Handler,
) -> impl Fn(tauri::ipc::Invoke<tauri::Wry>) -> bool + Send + Sync + 'static
where
	Handler: Fn(tauri::ipc::Invoke<tauri::Wry>) -> bool + Send + Sync + 'static,
{
	move |Invoke: tauri::ipc::Invoke<tauri::Wry>| {
		let Policy = crate::Tables::TauriSecurity::Authorization_Policy();

		let Requirements = [Hosted::Authorization::Requirement::TauriCommand(
			Invoke.message.command(),
		)];

		// `Permits` is allocation-free on the allowed hot path; the audit
		// record is built only when the evaluator refuses.
		if !Hosted::Authorization::Permits(&Requirements, &Policy) {
			let Outcome =
				Hosted::Authorization::Evaluate(&Requirements, &Policy);

			let _ = Outcome.Audit.Record();

			let Message = Rejection_Message(Invoke.message.command());

			Invoke.resolver.reject(Message);

			return true;
		}

		Handler(Invoke)
	}
}

/// The rejection text Tauri's release-mode ACL check uses for a command that
/// is not allowed (`webview/mod.rs`: `Command {cmd} not allowed by ACL`).
///
/// Kept identical so the additive static gate does not introduce a new wire
/// error shape.
pub fn Rejection_Message(Command: &str) -> String {
	format!("Command {Command} not allowed by ACL")
}

/// Unit tests pinning the rejection text.
#[cfg(test)]
mod Test;
