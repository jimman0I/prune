import { describe, it, expect } from 'vitest';
import { productTokens, buildTokenPattern, buildMatchers, classifyLabel } from './leftoverMatch.js';

describe('productTokens', () => {
  // Found comparing a real Notepad++ uninstall: "Team" from the publisher
  // "Notepad++ Team" matched Adobe's "Team Projects Local Hub" folders and
  // Microsoft's "Windows Team Extension SDK" uninstall entries.
  it('drops words that only say a publisher is an organization', () => {
    expect(productTokens('Notepad++', 'Notepad++ Team')).toEqual(['notepad++']);
    expect(productTokens('Acme', 'Acme Labs Group Studios')).toEqual(['acme']);
    expect(productTokens('Rocket', 'Rocket Games Interactive Entertainment')).toEqual(['rocket']);
  });

  it('splits a product name into its distinctive words, lower-cased', () => {
    expect(productTokens('Adobe Photoshop 2024', 'Adobe Inc.')).toEqual(['adobe', 'photoshop']);
  });

  it('drops words that say nothing about which program it is', () => {
    // "Update", "Setup", "Runtime" and the like appear in hundreds of
    // unrelated program names, so a folder called "Updates" is not evidence.
    expect(productTokens('Acme Update Helper Runtime (x64)', null)).toEqual(['acme']);
  });

  it('drops short words and bare numbers', () => {
    expect(productTokens('7-Zip 24.09 (x64 edition)', 'Igor Pavlov')).toEqual(['igor', 'pavlov']);
  });

  it('never offers Microsoft or Windows as evidence of a program', () => {
    expect(productTokens('Microsoft Edge', 'Microsoft Corporation')).toEqual(['edge']);
  });

  it('removes duplicates and survives missing input', () => {
    expect(productTokens('Steam Steam', 'Steam')).toEqual(['steam']);
    expect(productTokens(undefined, null)).toEqual([]);
  });
});

describe('buildTokenPattern', () => {
  it('is null with no tokens, because an empty pattern matches everything', () => {
    expect(buildTokenPattern([])).toBeNull();
  });

  it('matches a token as a whole word, not inside another word', () => {
    const re = new RegExp(buildTokenPattern(['steam']), 'i');
    expect(re.test('Steam')).toBe(true);
    expect(re.test('Steam Library')).toBe(true);
    expect(re.test('msteams')).toBe(false);
    expect(re.test('steamlink')).toBe(false);
  });

  it('escapes regex metacharacters', () => {
    const re = new RegExp(buildTokenPattern(['c++lib']), 'i');
    expect(re.test('c++lib')).toBe(true);
  });
});

describe('words that only name a kind of program', () => {
  // Found live (2026-12-21) uninstalling File Converter: "file" matched the
  // "File System" folder of other software, "File Explorer" and "File
  // Locksmith" in PowerToys, and 176 registry file-type classes.
  it('are not distinctive words, so File Converter has only its publisher to search on', () => {
    expect(productTokens('File Converter', 'Adrien Allard')).toEqual(['adrien', 'allard']);
  });

  it.each(['file', 'manager', 'editor', 'viewer', 'reader', 'converter', 'cleaner', 'downloader', 'recorder',
    'monitor', 'browser', 'explorer', 'utility', 'toolkit', 'suite', 'control', 'panel'])(
    '%s is not distinctive on its own', (word) => {
      expect(productTokens(`Acme ${word}`, '')).toEqual(['acme']);
    });

  it('keeps the word that does tell programs apart', () => {
    expect(productTokens('Rainbow Six Siege', 'Ubisoft')).toEqual(['rainbow', 'siege', 'ubisoft']);
    expect(productTokens('Process Hacker', '')).toEqual(['process', 'hacker']);
  });
});

describe('buildMatchers for a program whose folders drop the space', () => {
  const matchers = buildMatchers({
    name: 'File Converter', publisher: 'Adrien Allard', tokens: productTokens('File Converter', 'Adrien Allard')
  });

  it("rates the real folder, keys and executable as the product's own name (likely)", () => {
    for (const real of ['FileConverter', 'FileConverter_RASAPI32', 'FileConverterExtension.FileConverterExtension', 'File Converter']) {
      expect(classifyLabel(real, matchers), real).toBe('likely');
    }
  });

  it('leaves other software that merely has the word "file" unmatched', () => {
    for (const other of ['File System', 'File Explorer', 'File Locksmith', 'Python.File', 'chm.file', 'file', 'JY_File_Cleaner']) {
      expect(matchers.name.test(other), other).toBe(false);
      expect(matchers.token.test(other), other).toBe(false);
      expect(matchers.publisher.test(other), other).toBe(false);
    }
  });
});
