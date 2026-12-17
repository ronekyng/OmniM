/**
 * COMPATIBILITY §3 (UI-CMP-02): GPU capability detection runs once before the
 * first scene build and is cached for the session. The workspace refuses to
 * build a scene without WebGL2 and never silently falls back to a 2D mode.
 */

export type GpuCapabilities = {
  /** WebGL2 context available. Without it the viewport is blocked. */
  webgl2: boolean;
  /** UNMASKED_RENDERER_WEBGL when the debug extension is present. */
  renderer: string;
  vendor: string;
  /** Software rasteriser (SwiftShader/llvmpipe/...): allowed, warned once. */
  software: boolean;
  maxTextureSize: number;
  /** EXT_color_buffer_float: absent → disable HDR-like tone mapping. */
  colorBufferFloat: boolean;
  /** WebGL2 core feature: always true when `webgl2`; reported for diagnostics. */
  instancing: boolean;
  detectedAt: string;
};

const STORAGE_KEY = 'omnim.gpu.caps';
let cached: GpuCapabilities | null = null;

const SOFTWARE_RE = /swiftshader|llvmpipe|softpipe|software|basic render/i;

function readCached(): GpuCapabilities | null {
  try {
    const raw = sessionStorage.getItem(STORAGE_KEY);
    return raw ? (JSON.parse(raw) as GpuCapabilities) : null;
  } catch {
    return null;
  }
}

function describe(gl: WebGLRenderingContext | WebGL2RenderingContext): { renderer: string; vendor: string } {
  try {
    const ext = gl.getExtension('WEBGL_debug_renderer_info');
    if (!ext) return { renderer: 'unknown', vendor: 'unknown' };
    return {
      renderer: String(gl.getParameter(ext.UNMASKED_RENDERER_WEBGL) ?? 'unknown'),
      vendor: String(gl.getParameter(ext.UNMASKED_VENDOR_WEBGL) ?? 'unknown'),
    };
  } catch {
    return { renderer: 'unknown', vendor: 'unknown' };
  }
}

export function detectGpuCapabilities(): GpuCapabilities {
  if (cached) return cached;
  const persisted = readCached();
  if (persisted) {
    cached = persisted;
    return persisted;
  }

  const canvas = document.createElement('canvas');
  let gl2: WebGL2RenderingContext | null = null;
  try {
    gl2 = canvas.getContext('webgl2');
  } catch {
    gl2 = null;
  }

  let caps: GpuCapabilities;
  if (gl2) {
    const { renderer, vendor } = describe(gl2);
    const maxTextureSize = Number(gl2.getParameter(gl2.MAX_TEXTURE_SIZE) ?? 0);
    caps = {
      webgl2: true,
      renderer,
      vendor,
      software: SOFTWARE_RE.test(renderer),
      maxTextureSize,
      colorBufferFloat: gl2.getExtension('EXT_color_buffer_float') != null,
      instancing: true,
      detectedAt: new Date().toISOString(),
    };
    // Free the probe context immediately; the real renderer makes its own.
    gl2.getExtension('WEBGL_lose_context')?.loseContext();
  } else {
    // Still try to name the GPU for the blocking screen diagnostics.
    let renderer = 'unavailable';
    let vendor = 'unavailable';
    try {
      const gl1 = canvas.getContext('webgl');
      if (gl1) ({ renderer, vendor } = describe(gl1));
    } catch { /* no context at all */ }
    caps = {
      webgl2: false,
      renderer,
      vendor,
      software: SOFTWARE_RE.test(renderer),
      maxTextureSize: 0,
      colorBufferFloat: false,
      instancing: false,
      detectedAt: new Date().toISOString(),
    };
  }

  cached = caps;
  try {
    sessionStorage.setItem(STORAGE_KEY, JSON.stringify(caps));
  } catch { /* private mode: cache stays in memory */ }
  return caps;
}

/** Test hook: forget the session cache. */
export function resetGpuCapabilitiesCache(): void {
  cached = null;
  try {
    sessionStorage.removeItem(STORAGE_KEY);
  } catch { /* ignore */ }
}

export function gpuDiagnostics(caps: GpuCapabilities): string {
  return JSON.stringify({ capabilities: caps, userAgent: navigator.userAgent }, null, 2);
}
