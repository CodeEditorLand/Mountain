/**
 * # Mountain/Test/App/FunctionalSmoke/State/DefineCheck.mjs: Registers one scenario check in the shared check list.
 *
 * @module Test/App/FunctionalSmoke/State/DefineCheck
 */

import checks from "./Checks.mjs";

export default (id, area, title, fn, meta = {}) => {
	checks.push({ area, fn, id, meta, quick: !!meta.quick, title });
};
