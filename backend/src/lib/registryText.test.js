import { describe, it, expect } from 'vitest';
import { registryText } from './registryText.js';

describe('registryText', () => {
  it('ends a registry string at its first NUL, as Windows does', () => {
    expect(registryText('Roblox Player for alex\u0000')).toBe('Roblox Player for alex');
    expect(registryText('A\u0000junk after it')).toBe('A');
  });

  it('leaves an ordinary string, and anything that is not one, alone', () => {
    expect(registryText('7-Zip 25.01 (x64)')).toBe('7-Zip 25.01 (x64)');
    expect(registryText('')).toBe('');
    expect(registryText(null)).toBe(null);
    expect(registryText(42)).toBe(42);
  });
});
