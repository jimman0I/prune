// @vitest-environment jsdom
import { describe, it, expect, vi } from 'vitest';
import { screen } from '@testing-library/react';
import { renderScreen } from '../testSupport/renderScreen.jsx';
import { isCopyable } from '../testSupport/copyable.js';
import FullPath from './FullPath.jsx';
import LeftoverReview from './LeftoverReview.jsx';

/** Issue #13: a long registry key in the leftover review was cut off at
 * one line with an ellipsis, and nothing showed the rest, so the person
 * could not see what they were about to remove. A path on a screen that
 * decides what gets removed is shown whole, wrapping where it must. */

const LONG = 'HKEY_LOCAL_MACHINE\\Software\\WOW6432Node\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\{8A69D345-D564-463C-AFF1-A69D9E530F96}';

describe('FullPath', () => {
  it('shows every character of the path, never clipped', () => {
    renderScreen(<FullPath path={LONG} className="font-mono" />);
    const el = screen.getByText(LONG);
    expect(el.textContent).toBe(LONG);
    expect(el.className).not.toMatch(/\btruncate\b/);
    expect(el.className).not.toMatch(/\bwhitespace-nowrap\b/);
    expect(el.className).not.toMatch(/\btext-ellipsis\b/);
  });

  it('may break after each separator, and inside a very long name', () => {
    renderScreen(<FullPath path={'C:/Users\\jim\\AppData'} />);
    const el = screen.getByText('C:/Users\\jim\\AppData');
    // One break opportunity after every slash or backslash.
    expect(el.querySelectorAll('wbr')).toHaveLength(3);
    expect(el.className).toMatch(/overflow-wrap:anywhere/);
  });

  it('can still be selected and copied, and has no hover-only text', () => {
    renderScreen(<FullPath path={LONG} />);
    const el = screen.getByText(LONG);
    expect(isCopyable(el)).toBe(true);
    expect(el.getAttribute('title')).toBeNull();
  });

  it('shows nothing extra for an empty path', () => {
    const { container } = renderScreen(<FullPath path="" />);
    expect(container.textContent).toBe('');
  });
});

describe('the leftover review shows the whole key (issue #13)', () => {
  it('a long registry key is shown in full', () => {
    renderScreen(
      <LeftoverReview
        scanResult={{
          files: { ok: true, items: [] },
          registryKeys: { ok: true, items: [{ path: LONG, uninstallEntry: true }] },
          scheduledTasks: { ok: true, items: [] }
        }}
        selected={new Set(['registryKeys:0'])}
        onToggle={vi.fn()} onConfirm={vi.fn()} onSkip={vi.fn()}
      />
    );
    const el = screen.getByText(LONG);
    expect(el.className).not.toMatch(/\btruncate\b/);
  });
});
