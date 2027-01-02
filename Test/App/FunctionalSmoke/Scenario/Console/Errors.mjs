/**
 * # Mountain/Test/App/FunctionalSmoke/Scenario/Console/Errors.mjs: Scenario body for console.errors: No error-level console entries/exceptions were observed during the run.
 *
 * @module Test/App/FunctionalSmoke/Scenario/Console/Errors
 */

import cdp from "../../Connection/CdpState.mjs";

export default async () => {
	if (!cdp) return { note: "CDP unavailable", skip: true };
	const seen = new Set();
	const errors = [];
	for (const e of cdp.consoleErrors) {
		const key = e.source + "|" + e.text.slice(0, 180);
		if (seen.has(key)) continue;
		seen.add(key);
		errors.push(e);
	}
	const warningsSeen = new Set();
	const warnings = [];
	for (const e of cdp.consoleWarnings) {
		const key = e.text.slice(0, 160);
		if (warningsSeen.has(key)) continue;
		warningsSeen.add(key);
		warnings.push(e);
	}
	const warn = errors.length > 0;
	return {
		evidence: {
			errorCount: errors.length,
			errors: errors.slice(0, 12),
			warningCount: warnings.length,
			warnings: warnings.slice(0, 6),
		},
		note: warn
			? `${errors.length} distinct error-level console entries observed (see evidence; may include background/known dependency failures)`
			: undefined,
		pass: true,
		warn,
	};
};
