/**
 * apiconf - Load API keys from shared config for your applications.
 */

// Error classes
export {
  ApiconfError,
  AppNotFoundError,
  ConfigNotFoundError,
  KeyNotFoundError,
  ParseError,
} from "./errors.js";
// Loader API
export { getConfigPath, getKey, load, loadConfig, onWarn } from "./loader.js";
// Provider registry
export {
  isKnownProvider,
  KNOWN_DEFAULTS,
  listProviders,
  type ProviderInfo,
  resolveEnvVar,
} from "./providers.js";
// Types
export type { AppConfig, RawApp, RawConfig, RawKey } from "./types.js";

// Version
export const VERSION = "0.2.0";
