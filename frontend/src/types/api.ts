// Friendly aliases over the generated OpenAPI types (src/types/api.gen.ts).
// Import these instead of reaching into `components["schemas"][...]` directly.
// Regenerate api.gen.ts with `bun run gen:openapi` (from the committed
// openapi.json, which the backend regenerates — see crates/fegod-http/examples/openapi.rs).
import type { components } from "./api.gen";

export type NowPlayingData = components["schemas"]["NowPlayingResponse"];
export type TrackInfo = components["schemas"]["TrackInfo"];
export type HealthResponse = components["schemas"]["HealthResponse"];
export type LoopMode = components["schemas"]["LoopModeDto"];

/**
 * Music control actions. These are route segments (`/api/music/{id}/{action}`),
 * not an OpenAPI schema type, so this union stays hand-maintained here.
 */
export type MusicAction = "pause" | "skip" | "stop" | "loop";
