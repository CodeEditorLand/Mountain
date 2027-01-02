/**
 * # Mountain/Test/App/FunctionalSmoke/CommandLine/CdpPortFromEnvironment.mjs: Resolves the CDP port from the CdpPort environment override.
 *
 * @module Test/App/FunctionalSmoke/CommandLine/CdpPortFromEnvironment
 */

// WebView2 CDP endpoint (Common::Endpoint::Table `WebView2CDP` row, generated
// `Common::Generated::Endpoint::WebView2CDP_DefaultPort`): default 9222,
// overridden by `CdpPort` with the same spellings Mountain accepts
// (0/off/false/disabled/no disable; 1/on/true/yes select the default; a
// positive integer selects that port). `--cdp-port` overrides this.
export default () => {
	const fallback = 9222;
	const raw = (process.env.CdpPort ?? "").trim();
	if (raw === "") return fallback;
	const lower = raw.toLowerCase();
	if (["0", "off", "false", "disabled", "no"].includes(lower)) return 0;
	if (["1", "on", "true", "yes"].includes(lower)) return fallback;
	const parsed = Number(raw);
	return Number.isInteger(parsed) && parsed > 0 && parsed <= 65535
		? parsed
		: 0;
};
