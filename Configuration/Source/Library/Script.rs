//! # LibraryMountain::Script: compiled-script include macro
//!
//! ## Contract
//!
//! - `Script!` includes one compiled script from `OUT_DIR/<Path>.js`; the
//!   build's `Scripts` phase compiles every `.ts`/`.cts` under
//!   `Configuration/Source` with OXC and stores the compact form, so the
//!   runtime never parses, transforms, or re-emits a script and no OXC or tsrs
//!   crate is linked into the runtime.
//! - Scripts that need runtime request values are build-compiled templates: the
//!   script is an immediately-invoked arrow whose parameter carries one JSON
//!   object and whose call argument is the `__LAND_BIND_PAYLOAD__` expression
//!   placeholder. The caller replaces that single placeholder with
//!   `serde_json::Value::to_string()` of the payload object (the same
//!   expression-position substitution used by `CSSShim`, `InitialState` and
//!   `gRPCConfig`); the inserted JSON is never rescanned.
//! - Build-known values are pre-bound at build time instead (see
//!   `Build/Scripts.rs`, which emits `OfflineScript.true.js` /
//!   `OfflineScript.false.js` through `Syntactic::TypeScript::Bind::Fn`).
//!
//! ## Limits
//!
//! - There is no runtime binder: the textual token splice (`Bind`) was removed.
//!   A script that needs a new runtime value must add a key to its payload
//!   object and reference it through the template parameter.

/// Include one compiled script from `OUT_DIR/<Path>.js`.
macro_rules! Script {

	($Path:literal) => {
		include_str!(concat!(env!("OUT_DIR"), "/", $Path, ".js"))
	};
}
