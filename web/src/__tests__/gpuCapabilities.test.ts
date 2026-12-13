// @vitest-environment jsdom
import { afterEach, describe, expect, it, vi } from 'vitest';
import {
  detectGpuCapabilities,
  gpuDiagnostics,
  resetGpuCapabilitiesCache,
} from '../shared/gpuCapabilities';

/** COMPATIBILITY §3 (UI-CMP-02): capability detection is a hard gate for the
 *  scene build, cached per session, and drives the quality fallbacks. */

type FakeGl = {
  MAX_TEXTURE_SIZE: number;
  getExtension: (name: string) => unknown;
  getParameter: (param: number) => unknown;
};

function fakeGl(options: {
  renderer?: string;
  vendor?: string;
  colorBufferFloat?: boolean;
  maxTextureSize?: number;
}): FakeGl {
  const renderer = options.renderer ?? 'ANGLE (NVIDIA, GeForce RTX 3060, D3D11)';
  const vendor = options.vendor ?? 'Google Inc. (NVIDIA)';
  return {
    MAX_TEXTURE_SIZE: 0x0d33,
    getExtension: (name: string) => {
      if (name === 'WEBGL_debug_renderer_info') {
        return { UNMASKED_RENDERER_WEBGL: 0x9246, UNMASKED_VENDOR_WEBGL: 0x9245 };
      }
      if (name === 'EXT_color_buffer_float') {
        return options.colorBufferFloat === false ? null : {};
      }
      if (name === 'WEBGL_lose_context') return { loseContext: () => {} };
      return null;
    },
    getParameter: (param: number) => {
      if (param === 0x9246) return renderer;
      if (param === 0x9245) return vendor;
      if (param === 0x0d33) return options.maxTextureSize ?? 16384; // MAX_TEXTURE_SIZE
      return 0;
    },
  };
}

afterEach(() => {
  resetGpuCapabilitiesCache();
  vi.restoreAllMocks();
});

describe('gpu capabilities (COMPATIBILITY §3)', () => {
  it('reports a hardware WebGL2 context with float colour buffers', () => {
    vi.spyOn(HTMLCanvasElement.prototype, 'getContext').mockImplementation(function (
      this: HTMLCanvasElement,
      type: string,
    ) {
      return type === 'webgl2' ? (fakeGl({}) as unknown as WebGL2RenderingContext) : null;
    });

    const caps = detectGpuCapabilities();
    expect(caps.webgl2).toBe(true);
    expect(caps.colorBufferFloat).toBe(true);
    expect(caps.software).toBe(false);
    expect(caps.instancing).toBe(true);
    expect(caps.renderer).toContain('GeForce RTX 3060');
    expect(caps.maxTextureSize).toBe(16384);
  });

  it('flags software rasterisers (warn once, still allowed)', () => {
    vi.spyOn(HTMLCanvasElement.prototype, 'getContext').mockImplementation(function (
      this: HTMLCanvasElement,
      type: string,
    ) {
      return type === 'webgl2'
        ? (fakeGl({ renderer: 'ANGLE (Google, Vulkan 1.3.0 (SwiftShader Device (Subzero)))' }) as unknown as WebGL2RenderingContext)
        : null;
    });
    const caps = detectGpuCapabilities();
    expect(caps.webgl2).toBe(true);
    expect(caps.software).toBe(true);
  });

  it('blocks when WebGL2 is missing but still names the GPU via WebGL1', () => {
    vi.spyOn(HTMLCanvasElement.prototype, 'getContext').mockImplementation(function (
      this: HTMLCanvasElement,
      type: string,
    ) {
      if (type === 'webgl2') return null;
      if (type === 'webgl') {
        return fakeGl({ renderer: 'Mesa llvmpipe (LLVM 15.0)' }) as unknown as WebGLRenderingContext;
      }
      return null;
    });
    const caps = detectGpuCapabilities();
    expect(caps.webgl2).toBe(false);
    expect(caps.instancing).toBe(false);
    expect(caps.renderer).toContain('llvmpipe');
    expect(caps.software).toBe(true);
  });

  it('caches the result for the session', () => {
    const spy = vi.spyOn(HTMLCanvasElement.prototype, 'getContext').mockImplementation(function (
      this: HTMLCanvasElement,
      type: string,
    ) {
      return type === 'webgl2' ? (fakeGl({}) as unknown as WebGL2RenderingContext) : null;
    });
    detectGpuCapabilities();
    const afterFirst = spy.mock.calls.length;
    detectGpuCapabilities();
    expect(spy.mock.calls.length).toBe(afterFirst);
  });

  it('diagnostics export includes capabilities and user agent', () => {
    vi.spyOn(HTMLCanvasElement.prototype, 'getContext').mockImplementation(() => null);
    const caps = detectGpuCapabilities();
    const json = JSON.parse(gpuDiagnostics(caps)) as {
      capabilities: { webgl2: boolean };
      userAgent: string;
    };
    expect(json.capabilities.webgl2).toBe(false);
    expect(json.userAgent).toBe(navigator.userAgent);
  });
});
