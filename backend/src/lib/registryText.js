/** A registry string as Windows means it: up to its first NUL. REG_SZ
 * values are NUL-terminated, and some installers write one too many and
 * then more text -- Roblox's DisplayName is "Roblox Player for <user>"
 * followed by a NUL. Kept, that character went into the leftover scan's
 * search term and every part of the scan failed (found 2026-12-10 against
 * 4.0, which reads registry text this way, as does regfReader.js here). */
export function registryText(value) {
  if (typeof value !== 'string') return value;
  const at = value.indexOf('\u0000');
  return at < 0 ? value : value.slice(0, at);
}
