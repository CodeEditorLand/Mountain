//! # CreateEffectForRequest::MainThread::Families::MainThreadServices::Support::MCP::MCPDefinitionSnapshot: stored MCP definition snapshot

/// Collects the stored MCP server definitions (objects carrying a `launch`)
/// in registry order for `$onDidChangeMcpServerDefinitions`.
pub(crate) fn Fn(
	State:&crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::ServiceState::FeaturesServiceState,
) -> Vec<Value> {

	let mut Definitions = Vec::new();

	for Key in State.MCPServers.Keys() {
		let Some(Server) = State.MCPServers.Get(&Key) else {
			continue;
		};

		if Server.get("launch").is_some()

			&& (Server.get("label").is_some() || Server.get("id").is_some())

		{
			Definitions.push(Server);
		}
	}

	Definitions
}

use serde_json::Value;
