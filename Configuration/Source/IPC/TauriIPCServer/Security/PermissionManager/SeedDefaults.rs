//! # LibraryMountain::IPC::TauriIPCServer::Security::PermissionManager::SeedDefaults: seed the seven standard permissions and the `user`/`developer`/`admin` roles

impl SecurityPermissionManager {
	/// Seed the seven standard permissions and the `user`/`developer`/`admin`
	/// roles. Idempotent: duplicate inserts are ignored.
	pub fn Seed_Defaults(&self) {
		for (name, description) in [
			("file.read", "Read file operations"),
			("file.write", "Write file operations"),
			("config.read", "Read configuration"),
			("config.update", "Update configuration"),
			("storage.read", "Read storage"),
			("storage.write", "Write storage"),
			("system.external", "Access external system resources"),
		] {
			let _ = self.permissions.insert(
				name.to_string(),
				Permission {
					category: "standard".to_string(),
					description: description.to_string(),
					name: name.to_string(),
				},
			);
		}

		let standard_roles = [
			("user", vec!["file.read", "config.read", "storage.read"]),
			(
				"developer",
				vec![
					"file.read",
					"file.write",
					"config.read",
					"storage.read",
					"storage.write",
				],
			),
			(
				"admin",
				vec![
					"file.read",
					"file.write",
					"config.read",
					"config.update",
					"storage.read",
					"storage.write",
					"system.external",
				],
			),
		];

		for (name, role_permissions) in standard_roles {
			let _ = self.roles.insert(
				name.to_string(),
				Role {
					description: format!(
						"{} role with standard permissions",
						name
					),
					name: name.to_string(),
					permissions: role_permissions
						.iter()
						.map(|p| p.to_string())
						.collect(),
				},
			);
		}
	}
}

use super::*;
