/**
 * # Mountain/Test/App/FunctionalSmoke/Prettier/EffectiveMode.mjs: Resolves the Prettier expectation mode from options, profile and defaults.
 *
 * @module Test/App/FunctionalSmoke/Prettier/EffectiveMode
 */

import opts from "../Value/Options.mjs";

export default () => {
	if (opts.prettierMode) return opts.prettierMode;
	if (opts.profile === "isolated") return "absent";
	return "required";
};
