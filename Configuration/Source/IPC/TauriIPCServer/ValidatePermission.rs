//! # LibraryMountain::IPC::TauriIPCServer::ValidatePermission: RBAC check for one
//! operation
//!
//! ## Contract
//!
//! - `Fn(Manager:&PermissionManager, operation:&str, context:&SecurityContext)
//!   -> Result<(), String>`: unions `context.permissions` with the permissions
//!   of every role in `context.roles`, checks each permission that
//!   `PermissionManager::Required_Permissions(operation)` names and logs an
//!   `AccessGranted` event on success.
//! - `MUST` return `Ok(())` without logging when the operation requires no
//!   permission (mechanism: early return on an empty required slice).
//! - Refuses the first missing required permission with `"Missing permission:
//!   <name>"` (mechanism: `Result` via `Guard`).
//!
//! ## Limits
//!
//! - Does not log a denial; only `AccessGranted` is recorded here.
//! - Does not cache role lookups: every role in the context is read from the
//!   manager on each call.
//! - An unknown role contributes no permissions.

/// Validates `operation` against the context's direct and role permissions.
///
/// # Errors
/// Returns `"Missing permission: <name>"` for the first required permission
/// the context lacks.
pub(crate) async fn Fn(
	Manager: &PermissionManager,

	operation: &str,

	context: &SecurityContext,
) -> Result<(), String> {
	// Check if operation requires specific permissions
	let required_permissions =
		PermissionManager::Required_Permissions(operation);

	if required_permissions.is_empty() {
		return Ok(()); // No specific permissions required
	}

	// Check if user has required permissions
	let mut user_permissions: Vec<String> =
		context.permissions.iter().cloned().collect();

	for role in context.roles.iter() {
		user_permissions.extend(Manager.GetRolePermissions(role).await);
	}

	for required in required_permissions {
		M!(Guard(
			user_permissions.iter().any(|p| p == required),
			format!("Missing permission: {}", required)
		));
	}

	// Log successful access
	Manager
		.LogSecurityEvent(SecurityEvent {
			details: Some(format!(
				"Access granted for operation: {}",
				operation
			)),
			event_type: SecurityEventType::AccessGranted,
			operation: operation.to_string(),
			timestamp: Hosted::Time::System_Clock::System_Clock::System_Time_Now(),
			user_id: context.user_id.clone(),
		})
		.await;

	Ok(())
}

use super::super::Security::{
	PermissionManager::SecurityPermissionManager as PermissionManager,
	SecurityContext::SecuritySecurityContext as SecurityContext,
	SecurityEvent::SecuritySecurityEvent as SecurityEvent,
	SecurityEventType::SecuritySecurityEventType as SecurityEventType,
};
