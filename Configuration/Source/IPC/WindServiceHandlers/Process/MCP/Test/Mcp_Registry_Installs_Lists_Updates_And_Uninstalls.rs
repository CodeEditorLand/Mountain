//! # LibraryMountain::IPC::WindServiceHandlers::Process::MCP::Test::Mcp_Registry_Installs_Lists_Updates_And_Uninstalls: MCP registry test
//!

#[test]
fn Mcp_Registry_Installs_Lists_Updates_And_Uninstalls() {
	Clear();

	assert_eq!(
		Route(
			"mcpManagement:install",
			&[json!({ "command": "npx", "name": "filesystem" })],
		)
		.expect("install arm")
		.expect("install ok")["id"],
		json!("filesystem")
	);

	assert_eq!(
		Route("mcpManagement:getInstalled", &[])
			.expect("list arm")
			.expect("list ok")
			.as_array()
			.expect("array")
			.len(),
		1
	);

	assert_eq!(
		Route("mcpWorkbenchManagement:getLocalServers", &[])
			.expect("local arm")
			.expect("local ok")
			.as_array()
			.expect("array")
			.len(),
		1
	);

	assert_eq!(
		Route(
			"mcpManagement:updateMetadata",
			&[json!("filesystem"), json!({ "version": "1.2.3" })],
		)
		.expect("update arm")
		.expect("update ok")["version"],
		json!("1.2.3")
	);

	Route(
		"mcpGalleryManifest:setMcpGalleryManifest",
		&[
			json!({ "servers": [{ "name": "filesystem", "version": "2.0.0" }] }),
		],
	)
	.expect("manifest arm")
	.expect("manifest ok");

	assert_eq!(
		Route("mcpManagement:getLatest", &[json!("filesystem")])
			.expect("latest arm")
			.expect("latest ok")["version"],
		json!("2.0.0")
	);

	assert_eq!(
		Route("mcpManagement:getLatest", &[json!("missing")])
			.expect("latest arm")
			.expect("latest ok"),
		Value::Null
	);

	assert_eq!(
		Route("mcpManagement:getGalleryServers", &[])
			.expect("gallery arm")
			.expect("gallery ok"),
		json!([])
	);

	Route("mcpManagement:uninstall", &[json!("filesystem")])
		.expect("uninstall arm")
		.expect("uninstall ok");

	assert!(
		Route("mcpManagement:getInstalled", &[])
			.expect("list arm")
			.expect("list ok")
			.as_array()
			.expect("array")
			.is_empty()
	);

	assert!(Route("mcpGateway:anything", &[]).is_none());

	Clear();
}

use serde_json::{Value, json};

use super::super::{Clear, Route};
