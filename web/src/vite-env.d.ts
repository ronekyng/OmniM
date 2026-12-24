/// <reference types="vite/client" />

declare module '*.module.css' {
  const classes: { [key: string]: string };
  export default classes;
}
// Diagnostics bundle (UI-FBK-10): build identity injected by vite.config.ts.
declare const __APP_VERSION__: string;
declare const __BUILD_HASH__: string;
