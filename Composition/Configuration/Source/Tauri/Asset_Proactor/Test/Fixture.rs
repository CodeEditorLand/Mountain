//! # MountainComposition::Tauri::Asset_Proactor::Test::Fixture: build one small fixture with the sibling source trees Sources reads

/// Build one small fixture with the sibling source trees `Sources` reads.
pub(super) fn Fn(Name: &str) -> (PathBuf, PathBuf) {
	let Root = std::env::temp_dir()
		.join(format!("land-asset-proactor-{Name}-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

	let Base = Root.join("Mountain");

	let Sky = Root.join("Sky/Target");

	let Rest = Root.join("Rest/Target/Microsoft/VSCode");

	let Worker = Root.join("Worker/Target");

	std::fs::create_dir_all(Sky.join("assets")).expect("sky assets");

	std::fs::create_dir_all(Sky.join("Static")).expect("sky static");

	std::fs::create_dir_all(Rest.join("out/vs/workbench")).expect("vs");

	std::fs::create_dir_all(Rest.join("extensions/builtin"))
		.expect("extensions");

	std::fs::create_dir_all(Rest.join("node_modules/xterm"))
		.expect("node_modules");

	std::fs::create_dir_all(Worker.join("Worker/CSS")).expect("worker");

	std::fs::create_dir_all(Worker.join("Telemetry")).expect("telemetry");

	std::fs::create_dir_all(&Base).expect("base");

	std::fs::write(Sky.join("index.html"), "<html>land</html>")
		.expect("index");

	std::fs::write(Sky.join("assets/app.js"), "console.log('land');")
		.expect("app");

	std::fs::write(Sky.join("Static/ignored.txt"), "excluded")
		.expect("ignored");

	std::fs::write(Rest.join("out/vs/loader.js"), "define([], () => {});")
		.expect("loader");

	std::fs::write(
		Rest.join("out/vs/workbench/nested.js"),
		"export const nested = 1;",
	)
	.expect("nested");

	std::fs::write(Rest.join("product.json"), "{\"nameShort\":\"Land\"}")
		.expect("product");

	std::fs::write(Rest.join("extensions.manifest.json"), "[]")
		.expect("manifest");

	std::fs::write(
		Rest.join("extensions/builtin/package.json"),
		"{\"name\":\"builtin\"}",
	)
	.expect("package");

	std::fs::write(
		Rest.join("node_modules/xterm/index.js"),
		"module.exports = {};",
	)
	.expect("xterm");

	std::fs::write(Rest.join("node_modules.asar"), "asar").expect("asar");

	std::fs::write(Worker.join("Worker.js"), "self.onmessage = () => {};")
		.expect("worker");

	std::fs::write(Worker.join("Worker/CSS/Load.js"), "export {};")
		.expect("css");

	std::fs::write(Worker.join("Telemetry/Bridge.js"), "export {};")
		.expect("bridge");

	(Root, Base)
}

use std::path::PathBuf;
