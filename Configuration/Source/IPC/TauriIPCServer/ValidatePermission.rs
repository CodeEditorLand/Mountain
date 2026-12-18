//! # Mountain::IPC::TauriIPCServer::ValidatePermission
//!
//! ## What this is
//!
//! Body of `PermissionManager::validate_permission`: RBAC check combining the
//! context's direct permissions with those of its roles against the operation's
//! required permissions, logging `AccessGranted` on success.
//!
//! ## What it refuses
//!
//! - A missing required permission: `"Missing permission: <name>"`.

use super::{
	PermissionManager,
	SecurityContext,
	SecurityEvent,
	SecurityEventType,
};

pub(crate) async fn Fn(
	Manager:&PermissionManager,

	operation:&str,

	context:&SecurityContext,
) -> Result<(), String> {
	// Check if operation requires specific permissions
	let required_permissions =
		PermissionManager::Required_Permissions(operation);

	if required_permissions.is_empty() {
		return Ok(()); // No specific permissions required
	}

	// Check if user has required permissions
	let mut user_permissions:Vec<String> =
		context.permissions.iter().cloned().collect();

	for role in context.roles.iter() {
		let role_perms = Manager.GetRolePermissions(role).await;

		user_permissions.extend(role_perms);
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
			event_type:SecurityEventType::AccessGranted,
			user_id:context.user_id.clone(),
			operation:operation.to_string(),
			timestamp:std::time::SystemTime::now(),
			details:Some(format!(
				"Access granted for operation: {}",
				operation
			)),
		})
		.await;

	Ok(())
}
