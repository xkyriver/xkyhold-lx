import { readFileSync } from 'node:fs'
import { svelte } from '@sveltejs/vite-plugin-svelte'
import { defineConfig } from 'vite'
import pkg from './package.json' with { type: 'json' }

/** When this version came out, DD/MM/YYYY: its line in CHANGELOG.md. */
const changelog = readFileSync(new URL('../CHANGELOG.md', import.meta.url), 'utf8')
const released = new RegExp(`^## ${pkg.version.replaceAll('.', '\\.')} \\((\\d{4})-(\\d\\d)-(\\d\\d)\\)$`, 'm').exec(changelog)

// Tauri loads the dev server on a fixed port; 5173 belongs to XkyHold web.
export default defineConfig({
  plugins: [svelte()],
  define: { __APP_DATE__: JSON.stringify(released ? `${released[3]}/${released[2]}/${released[1]}` : '') },
  clearScreen: false,
  server: { port: 5174, strictPort: true },
  build: { target: 'safari16', outDir: 'dist' },
})
