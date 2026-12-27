import { clearImmediate, setImmediate } from "node:timers";

// MSW's request interception needs these, and jsdom doesn't provide them
globalThis.setImmediate = setImmediate;
globalThis.clearImmediate = clearImmediate;
