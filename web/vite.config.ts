/// <reference types="vitest/config" />
import { defineConfig, type Plugin } from "vite";

// The page talks to nobody but itself. Added at build time only, so the dev server's live reload keeps working.
const CSP =
  "default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self' data: blob:; " +
  "connect-src 'self'; font-src 'self'; media-src 'self'; base-uri 'none'; form-action 'none'";

function contentSecurityPolicy(): Plugin {
  return {
    name: "content-security-policy",
    apply: "build",
    transformIndexHtml: (html) =>
      html.replace("<head>", `<head>\n    <meta http-equiv="Content-Security-Policy" content="${CSP}" />`),
  };
}

export default defineConfig({
  // Relative asset paths, so the same build works at /Code2Quest/ on GitHub Pages and locally.
  base: "./",
  build: { target: "es2022", assetsInlineLimit: 0 },
  plugins: [contentSecurityPolicy()],
  // Unit tests only; the browser tests in e2e/ run with Playwright.
  test: { include: ["src/**/*.test.ts"] },
});
