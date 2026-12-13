import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';
import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

function buildIdentity(): { version: string; hash: string } {
  try {
    const pkgPath = fileURLToPath(new URL('./package.json', import.meta.url));
    const version = (JSON.parse(readFileSync(pkgPath, 'utf-8')) as { version?: string }).version ?? 'dev';
    const hash = execFileSync('git', ['rev-parse', '--short', 'HEAD'], { encoding: 'utf-8' }).trim();
    return { version, hash };
  } catch {
    return { version: 'dev', hash: 'dev' };
  }
}

export default defineConfig(({ command }) => {
  // E2E uses a dedicated API port so it never reuses (or writes into) a
  // developer's running server.
  const apiTarget =
    (globalThis as { process?: { env?: Record<string, string | undefined> } }).process?.env
      ?.OMNIM_API_URL || 'http://localhost:3000';
  const identity = buildIdentity();
  return {
    define: {
      __APP_VERSION__: JSON.stringify(identity.version),
      __BUILD_HASH__: JSON.stringify(identity.hash),
    },
    plugins: [react()],
    base: command === 'build' ? './' : '/',
    build: {
      rollupOptions: {
        input: 'index.html',
      },
      outDir: 'dist',
    },
    server: {
      // Same failure philosophy as the Rust server: an occupied port means a
      // stale instance (or the E2E server on 5174) — fail loudly instead of
      // silently drifting to the next port.
      strictPort: true,
      proxy: {
        '/api': apiTarget,
      },
    },
  };
});
