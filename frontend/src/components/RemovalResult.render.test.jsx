// @vitest-environment jsdom
import { describe, it, expect, afterEach } from 'vitest';
import { render, screen, cleanup, within } from '@testing-library/react';
import { translate } from '../i18n/LanguageContext.jsx';
import { CATALOG } from '../i18n/catalog.js';
import { setSizeUnits } from '../lib/formatBytes.js';
import RemovalResult, { splitSize, destinationOf, itemTotal } from './RemovalResult.jsx';
import { removalCountsOf } from '../lib/removalCounts.js';

afterEach(cleanup);

/** The summary after an uninstall's leftovers are removed: how many items
 * went and where, the space freed, and the count of each kind. Built to be
 * read at a glance and to screenshot cleanly. */

const tFor = (language) => (path, ...args) => {
  const entry = translate(language, path);
  return typeof entry === 'function' ? entry(...args) : entry;
};

const MB = 1024 * 1024;
const quarantined = {
  destination: 'quarantine',
  files: [{ isDirectory: true, fileCount: 1478 }, { isDirectory: false, fileCount: 1 }],
  registryKeys: ['HKCU:\\Software\\Vendor', 'HKCU:\\Software\\Vendor2', { path: 'HKCU:\\Run', valueName: 'Vendor' }],
  scheduledTasks: { removed: [{ name: 'Vendor Update' }], failed: [] },
  totalSizeBytes: 312.4 * MB,
  folderCount: 1, fileCount: 1479, registryKeyCount: 2, registryValueCount: 1
};

describe('RemovalResult', () => {
  it('says how many items went to Quarantine, the space freed, and each kind', () => {
    setSizeUnits('windows');
    render(<RemovalResult removal={quarantined} t={tFor('en')} />);
    // 1,479 files + 2 keys + 1 value + 1 task
    expect(screen.getByText(`Quarantined ${(1483).toLocaleString()} items`)).toBeTruthy();
    expect(document.querySelector('[data-freed]').textContent).toBe('312.4');
    expect(screen.getByText('MB')).toBeTruthy();
    expect(screen.getByText('freed')).toBeTruthy();

    const counts = document.querySelector('dl');
    const valueFor = (label) => within(counts).getByText(label).parentElement.querySelector('dd').textContent;
    expect(valueFor('Files')).toBe((1479).toLocaleString());
    expect(valueFor('Registry keys')).toBe('2');
    expect(valueFor('Scheduled tasks')).toBe('1');
    expect(screen.getByText('and 1 value')).toBeTruthy();
    expect(screen.getByText('Restore them any time from the Quarantine screen.')).toBeTruthy();
  });

  it('names the label before its figure for a screen reader', () => {
    render(<RemovalResult removal={quarantined} t={tFor('en')} />);
    const tile = document.querySelector('dl > div');
    expect(tile.firstElementChild.tagName).toBe('DT');
  });

  it('wraps a long label rather than clipping it, whatever the language', () => {
    render(<RemovalResult removal={quarantined} t={tFor('en')} />);
    for (const el of document.querySelectorAll('dl dt, dl dd')) {
      expect(el.className).not.toMatch(/\btruncate\b/);
    }
  });

  it('words a Recycle Bin and a permanent removal for where the files went', () => {
    render(<RemovalResult removal={{ ...quarantined, destination: 'recycle' }} t={tFor('en')} />);
    expect(screen.getByText(`Sent ${(1483).toLocaleString()} items to the Recycle Bin`)).toBeTruthy();
    expect(screen.getByText(/The files are in the Recycle Bin/)).toBeTruthy();
    cleanup();
    render(<RemovalResult removal={{ ...quarantined, destination: 'permanent' }} t={tFor('en')} />);
    expect(screen.getByText(`Deleted ${(1483).toLocaleString()} items permanently`)).toBeTruthy();
    expect(screen.getByText(/cannot be restored/)).toBeTruthy();
  });

  it('shows no values line when only whole keys were removed', () => {
    render(<RemovalResult removal={{ ...quarantined, registryValueCount: 0 }} t={tFor('en')} />);
    expect(screen.queryByText(/value/)).toBeNull();
  });

  it('reads a manifest from before counts existed without inventing numbers', () => {
    const old = { files: [{}, {}], registryKeys: ['HKCU:\\A'], totalSizeBytes: 0 };
    render(<RemovalResult removal={old} t={tFor('en')} />);
    expect(screen.getByText('Quarantined 3 items')).toBeTruthy();
    expect(document.querySelector('[data-freed]').textContent).toBe('0');
  });

  it('has every string in every language, and each renders', () => {
    for (const language of Object.keys(CATALOG)) {
      const t = tFor(language);
      for (const destination of ['quarantine', 'recycle', 'permanent']) {
        const text = t(`uninstallModal.result.headline.${destination}`, t('uninstallModal.summary.item', 5));
        expect(typeof text, `${language} ${destination}`).toBe('string');
        expect(text, `${language} ${destination}`).toContain('5');
        expect(typeof t(`uninstallModal.result.where.${destination}`), language).toBe('string');
      }
      for (const n of [1, 2, 5, 11, 21, 101]) {
        const values = t('uninstallModal.result.values', n);
        expect(values, `${language} values ${n}`).toMatch(/\S/);
        expect(values, `${language} values ${n}`).not.toMatch(/undefined|NaN/);
      }
      render(<RemovalResult removal={quarantined} t={t} />);
      cleanup();
    }
  });
});

describe('the helpers', () => {
  it('splits a size into figure and unit', () => {
    expect(splitSize('312.4 MB')).toEqual(['312.4', 'MB']);
    expect(splitSize('0 B')).toEqual(['0', 'B']);
    expect(splitSize('—')).toEqual(['—', '']);
  });

  it('treats anything but the two other destinations as Quarantine', () => {
    expect(destinationOf({ destination: 'recycle' })).toBe('recycle');
    expect(destinationOf({ destination: 'permanent' })).toBe('permanent');
    expect(destinationOf({ destination: 'elsewhere' })).toBe('quarantine');
    expect(destinationOf(undefined)).toBe('quarantine');
  });

  it('counts every kind once in the item total', () => {
    expect(itemTotal(removalCountsOf(quarantined))).toBe(1483);
  });
});
