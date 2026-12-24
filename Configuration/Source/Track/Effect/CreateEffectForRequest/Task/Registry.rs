//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Task::Registry: task registry and signature helpers
//!
//! ## Contract
//!
//! - `CanonicalJSON::Fn(&Value) -> String`: serializes a JSON value with object
//!   keys sorted so equal task DTOs always produce the same signature.
//! - `TaskSignature::Fn(&Value) -> String`: builds a canonical signature for a
//!   task DTO, ignoring its transient ids.
//! - `ResolveTaskDTO::Fn(&RunTime, &Value) -> Option<Value>`: resolves a handle
//!   DTO to its stored task definition; full task DTOs pass through.
//! - `EnsureTaskID::Fn(&RunTime, &mut Value) -> u64`: assigns (or reuses) a
//!   stable run id and `_id` for a task DTO, storing it in the task registry.
//! - `RegisterFetchedTask::Fn(&RunTime, &Value) -> Value`: assigns a stable id
//!   to one fetched task and stores its definition.
//!
//! ## Limits
//!
//! - These leaves do not fetch, execute or terminate tasks; the execution
//!   lifecycle lives in `Execution`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Canonical JSON serializer.
#[path = "Registry/CanonicalJSON.rs"]
pub mod CanonicalJSON;

/// Task DTO signature builder.
#[path = "Registry/TaskSignature.rs"]
pub mod TaskSignature;

/// Stored task definition resolver.
#[path = "Registry/ResolveTaskDTO.rs"]
pub mod ResolveTaskDTO;

/// Stable task id assigner.
#[path = "Registry/EnsureTaskID.rs"]
pub mod EnsureTaskID;

/// Fetched task registrar.
#[path = "Registry/RegisterFetchedTask.rs"]
pub mod RegisterFetchedTask;
