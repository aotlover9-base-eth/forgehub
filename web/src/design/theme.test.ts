/// <reference types="node" />
import { readdirSync, readFileSync, statSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import * as design from './index';
import { obsidianPalette } from './tokens';

function read(relative: string): string {
  return readFileSync(fileURLToPath(new URL(relative, import.meta.url)), 'utf8');
}

const tokensCss = read('./tokens.css');
const themeCss = read('./theme.css');
const componentsCss = read('./components.css');
const appShellTsx = read('./components/AppShell.tsx');
const indexHtml = read('../../index.html');

function luminance(hex: string): number {
  const channels = [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16) / 255);
  const linear = channels.map((c) => (c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4));
  return 0.2126 * linear[0] + 0.7152 * linear[1] + 0.0722 * linear[2];
}

function contrast(a: string, b: string): number {
  const [hi, lo] = [luminance(a), luminance(b)].sort((x, y) => y - x);
  return (hi + 0.05) / (lo + 0.05);
}

describe('Obsidian Precision theme contract', () => {
  it('pins dark theme in index.html with no light-switch bootstrap', () => {
    expect(indexHtml).toContain('<html lang="en" data-theme="dark">');
    expect(indexHtml).not.toContain('theme-init');
  });

  it('exports no theme preference toggle', () => {
    expect('useThemePreference' in design).toBe(false);
    expect('setThemePreference' in design).toBe(false);
    expect('resolveTheme' in design).toBe(false);
  });

  it('defines the Obsidian neutral ramp, semantic safety colours, and crisp radii', () => {
    expect(tokensCss).toContain('--fh-canvas: #09090b;');
    expect(tokensCss).toContain('--fh-rail: #0c0d10;');
    expect(tokensCss).toContain('--fh-surface: #111216;');
    expect(tokensCss).toContain('--fh-surface-raised: #171920;');
    expect(tokensCss).toContain('--fh-code: #0a0b0e;');
    expect(tokensCss).toContain('--fh-emerald: #34d399;');
    expect(tokensCss).toContain('--fh-amber: #fbbf24;');
    expect(tokensCss).toContain('--fh-red: #f87171;');
    expect(tokensCss).toContain('--fh-sky: #7dd3fc;');
    expect(tokensCss).toContain('--md-sys-shape-corner-small: 6px;');
    expect(tokensCss).toContain('--md-sys-shape-corner-medium: 8px;');
    expect(tokensCss).toContain('--md-sys-shape-corner-large: 12px;');
  });

  it('scopes the app shell to .fh-app with solid surfaces and sky focus', () => {
    const scope = tokensCss.slice(tokensCss.lastIndexOf('.fh-app {'));
    expect(scope).toContain('--md-sys-color-primary: var(--fh-text);');
    expect(scope).toContain('--md-sys-color-on-primary: var(--fh-canvas);');
    expect(scope).toContain('--md-sys-color-surface: var(--fh-canvas);');
    expect(scope).toContain('--md-sys-color-outline: var(--fh-outline);');
    expect(tokensCss).toContain('--fh-focus-ring: var(--fh-sky);');
    expect(tokensCss).toContain('--fh-nav-active: var(--fh-surface-raised);');
  });

  it('removes observe-bg and backdrop-filter from the app shell and theme stylesheets', () => {
    expect(appShellTsx).toContain('fh-app');
    expect(appShellTsx).not.toContain('observe-app');
    expect(appShellTsx).not.toContain('observe-app-bg');
    expect(themeCss).not.toContain('backdrop-filter');
    expect(themeCss).not.toContain('.liquid-glass');
    expect(componentsCss).not.toContain('backdrop-filter');
  });

  it('meets WCAG AA (4.5:1 text, 3:1 outline) across every Obsidian surface pair', () => {
    const bgs = [
      obsidianPalette.canvas,
      obsidianPalette.rail,
      obsidianPalette.surface,
      obsidianPalette.surfaceRaised,
      obsidianPalette.code,
    ];
    const fgs = [
      obsidianPalette.text,
      obsidianPalette.text2,
      obsidianPalette.text3,
      obsidianPalette.emerald,
      obsidianPalette.amber,
      obsidianPalette.red,
      obsidianPalette.sky,
    ];
    for (const bg of bgs) {
      for (const fg of fgs) {
        expect(contrast(fg, bg), `${fg} on ${bg}`).toBeGreaterThanOrEqual(4.5);
      }
      expect(contrast(obsidianPalette.outline, bg), `outline on ${bg}`).toBeGreaterThanOrEqual(3);
    }
    expect(contrast(obsidianPalette.canvas, obsidianPalette.text)).toBeGreaterThanOrEqual(4.5);
  });

  it('uses only icons bundled in material-symbols.woff2 subset across TSX files', () => {
    const allowed = new Set([
      'access_time', 'account_circle', 'add', 'app_registration', 'arrow_back', 'bookmark',
      'call_split', 'check', 'chevron_right', 'clear', 'close', 'code', 'content_copy',
      'contrast', 'create', 'dark_mode', 'delete', 'devices', 'download', 'edit', 'error',
      'expand_more', 'explore', 'file_download', 'file_upload', 'filter_list', 'grade',
      'help', 'history', 'home', 'https', 'info', 'key', 'library_books', 'light_mode',
      'link', 'local_offer', 'lock', 'login', 'logout', 'menu', 'more_vert', 'person',
      'phonelink', 'play_arrow', 'public', 'refresh', 'report', 'restore', 'save_alt',
      'schedule', 'search', 'sell', 'send', 'settings', 'share', 'shield', 'sort', 'star',
      'tag', 'terminal', 'update', 'upload', 'verified', 'visibility', 'visibility_off',
      'warning', 'watch_later',
    ]);
    const srcRoot = join(process.cwd(), 'src');
    const bad: string[] = [];
    const walk = (dir: string) => {
      for (const entry of readdirSync(dir)) {
        const full = join(dir, entry);
        if (statSync(full).isDirectory()) {
          walk(full);
        } else if (entry.endsWith('.tsx') && !entry.endsWith('.test.tsx')) {
          const text = readFileSync(full, 'utf8');
          for (const re of [/<Icon\s+name="([a-z_]+)"/g, /\bicon="([a-z_]+)"/g, /\bbuttonIcon="([a-z_]+)"/g, /\bicon:\s*'([a-z_]+)'/g]) {
            let match: RegExpExecArray | null;
            while ((match = re.exec(text)) !== null) {
              if (!allowed.has(match[1])) bad.push(`${full}: ${match[1]}`);
            }
          }
        }
      }
    };
    walk(srcRoot);
    expect(bad).toEqual([]);
  });
});
