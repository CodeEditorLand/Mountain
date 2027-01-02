/**
 * # Mountain/Test/App/FunctionalSmoke/Value/Options.mjs: Parsed command-line options shared by every suite leaf.
 *
 * @module Test/App/FunctionalSmoke/Value/Options
 */

import cdpPortFromEnvironment from "../CommandLine/CdpPortFromEnvironment.mjs";
import usage from "../CommandLine/Usage.mjs";

export default ((argv) => {
	const o = {
		JSON: false,
		cdpPort: cdpPortFromEnvironment(),
		conformance: false,
		expectPackageSHA256: null,
		expectProcessID: null,
		extensionRoot: null,
		list: false,
		noAlert: false,
		only: null,
		packageDirectory: null,
		port: Number.parseInt(process.env.LAND_REPL_PORT ?? "", 10) || 5052,
		prettierMode: null,
		profile: null,
		quick: false,
		scratch: null,
		timeout: 15000,
	};
	const need = (i, arg) => {
		if (i + 1 >= argv.length) {
			console.error(`functional-smoke: ${arg} needs a value`);
			process.exit(3);
		}
		return argv[i + 1];
	};
	for (let i = 0; i < argv.length; i++) {
		const a = argv[i];
		if (a === "--help" || a === "-h") {
			usage();
			process.exit(0);
		} else if (a === "--port" || a === "-p") o.port = Number(need(i++, a));
		else if (a === "--cdp-port") o.cdpPort = Number(need(i++, a));
		else if (a === "--timeout") o.timeout = Number(need(i++, a));
		else if (a === "--scratch") o.scratch = need(i++, a);
		else if (a === "--only")
			o.only = need(i++, a)
				.split(",")
				.map((s) => s.trim())
				.filter(Boolean);
		else if (a === "--quick") o.quick = true;
		else if (a === "--JSON" || a === "--json") o.JSON = true;
		else if (a === "--no-alert") o.noAlert = true;
		else if (a === "--list") o.list = true;
		else if (a === "--conformance") o.conformance = true;
		else if (a === "--profile") {
			const value = need(i++, a);
			if (!["default", "isolated"].includes(value)) {
				console.error(
					"functional-smoke: --profile must be default or isolated",
				);
				process.exit(3);
			}
			o.profile = value;
		} else if (a === "--prettier-mode") {
			const value = need(i++, a);
			if (!["required", "auto", "absent"].includes(value)) {
				console.error(
					"functional-smoke: --prettier-mode must be required, auto or absent",
				);
				process.exit(3);
			}
			o.prettierMode = value;
		} else if (a === "--extension-root") o.extensionRoot = need(i++, a);
		else if (a === "--package") o.packageDirectory = need(i++, a);
		else if (a === "--expect-package-sha256")
			o.expectPackageSHA256 = need(i++, a).toUpperCase();
		else if (a === "--expect-pid")
			o.expectProcessID = Number.parseInt(need(i++, a), 10);
		else {
			console.error(`functional-smoke: unknown option ${a}`);
			process.exit(3);
		}
	}
	if (!Number.isInteger(o.port) || o.port <= 0 || o.port > 65535) {
		console.error("functional-smoke: invalid --port");
		process.exit(3);
	}
	if (!Number.isInteger(o.cdpPort) || o.cdpPort < 0 || o.cdpPort > 65535) {
		console.error("functional-smoke: invalid --cdp-port");
		process.exit(3);
	}
	if (!Number.isFinite(o.timeout) || o.timeout <= 0) {
		console.error("functional-smoke: invalid --timeout");
		process.exit(3);
	}
	return o;
})(process.argv.slice(2));
