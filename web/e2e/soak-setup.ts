import { mkdirSync, rmSync } from 'node:fs';

/** Isolated project root for the 8-hour soak (independent from e2e runs). */
export default function soakSetup(): void {
  rmSync('/tmp/opencode/omnim-soak', { recursive: true, force: true });
  mkdirSync('/tmp/opencode/omnim-soak', { recursive: true });
}
