//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Grove: Grove service registry commands
//!
//! ## Contract
//!
//! - `Route::Fn(Command: &str, Arguments: &[Value]) -> Option<Result<Value,
//!   String>>`: dispatches the Grove Spine commands:
//!   - `grove:registerService`: parses a `ServiceRegistration` payload (`{name,
//!     service_type, version, endpoint, capabilities, metadata}`, as an object
//!     at `Arguments[0]` or a JSON string holding it) and answers a
//!     `ServiceRegistrationResult` (`{success, service_id, error, timestamp}`)
//!     with a fresh `service_id`;
//!   - `grove:updateService`: `{serviceId, registration}` replaces a registered
//!     service's registration;
//!   - `grove:heartbeat`: `{serviceId, timestamp?}` refreshes `last_seen`;
//!   - `grove:unregisterService`: `{serviceId}` removes the service;
//!   - `grove:getServiceInfo`: `{serviceId}` returns the stored registration or
//!     the placeholder `{name: serviceId, service_type: "ExtensionHost",
//!     version: "unknown", endpoint: "", capabilities: [], metadata: null}`;
//!   - `grove:getAllServices`: returns the JSON array of registrations;
//!   - any other `grove:*` command returns `None`.
//! - `MUST` answer every known command with a JSON value (a
//!   `ServiceRegistrationResult` with `success: false` and an `error` for an
//!   invalid payload or unknown service) - never a silent null.
//! - `MUST` normalise the registration shape so `getServiceInfo` /
//!   `getAllServices` replies deserialize into Grove's `ServiceRegistration`
//!   (`service_type` is the variant name string; numeric `0`/`1`/`2`/`99` is
//!   accepted on input).
//! - Refuses malformed payloads and unknown service ids through the result
//!   object (mechanism: `success: false` + `error`).
//!
//! ## Limits
//!
//! - In-memory registry only (process lifetime); no persistence.
//! - Heartbeats refresh `last_seen`; entries not refreshed within
//!   `ServiceTTLMs::Const` are swept on the next registry command.
//!   `getServiceInfo` for an unknown or swept id still answers Grove's
//!   placeholder registration (the Grove client expects that shape rather than
//!   an error).
//! - `grove:getAllServices` ignores its payload and returns every registration.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Contract;

pub mod Lifecycle;

pub mod Query;
