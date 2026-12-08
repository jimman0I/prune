import { removalCountsOf } from '../lib/removalCounts.js';
import { formatBytes } from '../lib/formatBytes.js';

/** "1.2 GB" as ["1.2", "GB"], so the figure and its unit can be set apart.
 * Text with no unit (an em dash) is all figure. */
export function splitSize(text) {
  const at = String(text).lastIndexOf(' ');
  return at < 0 ? [String(text), ''] : [text.slice(0, at), text.slice(at + 1)];
}

/** Which of the three destinations a removal went to; anything else is the
 * default, Quarantine. */
export function destinationOf(removal) {
  return removal?.destination === 'recycle' || removal?.destination === 'permanent' ? removal.destination : 'quarantine';
}

/** Everything a removal took, as one number of items. */
export function itemTotal(counts) {
  return counts.fileCount + counts.registryKeyCount + counts.registryValueCount + counts.taskCount;
}

/** "1,483 items" in the current language. The catalog's plural helper takes
 * the raw number (it chooses the word form from it) and writes it as digits,
 * so the figure is given its separators afterwards, as the tiles have. */
export function itemPhrase(t, items) {
  return String(t('uninstallModal.summary.item', items)).replace(String(items), items.toLocaleString());
}

function Tile({ value, label, note }) {
  return (
    // The label comes first for a screen reader (a <dl> names, then gives);
    // the figure is drawn first, as the thing to read at a glance.
    <div className="flex flex-col px-4 py-3.5 min-w-0">
      <dt className="order-2 mt-2 text-[12.5px] leading-snug text-[color:var(--text-secondary)] [overflow-wrap:anywhere]">{label}</dt>
      <dd className="order-1 font-mono text-[22px] leading-none text-[color:var(--text-primary)]" style={{ fontVariantNumeric: 'tabular-nums' }}>
        {value.toLocaleString()}
      </dd>
      {note && <dd className="order-3 mt-0.5 text-[11.5px] leading-snug text-[color:var(--text-muted)] [overflow-wrap:anywhere]">{note}</dd>}
    </div>
  );
}

/** What an uninstall's leftover removal did, in figures: how many items went
 * and where, the space freed, and the count of each kind. Laid out to be
 * read at a glance (and to screenshot cleanly): one large figure, three
 * counts, one line on how to get it back. Failures are not shown here; the
 * dialog lists them by name underneath, never folded into these totals. */
export default function RemovalResult({ removal, t }) {
  const counts = removalCountsOf(removal);
  const destination = destinationOf(removal);
  const items = itemTotal(counts);
  const [figure, unit] = splitSize(formatBytes(counts.bytes));
  return (
    <section data-removal-result className="mb-5">
      <p className="flex items-center gap-2 text-[13.5px] font-medium text-[color:var(--text-primary)]">
        <svg aria-hidden="true" xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" className="text-[color:var(--success)] shrink-0">
          <path d="M20 6 9 17l-5-5" />
        </svg>
        <span data-headline>{t(`uninstallModal.result.headline.${destination}`, itemPhrase(t, items))}</span>
      </p>
      <p className="mt-4 flex items-baseline gap-2">
        <span data-freed className="display-heading text-[44px] leading-none" style={{ fontVariantNumeric: 'tabular-nums' }}>{figure}</span>
        {unit && <span className="font-mono text-[16px] text-[color:var(--text-secondary)]">{unit}</span>}
        <span className="text-[13px] text-[color:var(--text-muted)]">{t('uninstallModal.result.freed')}</span>
      </p>
      <dl className="mt-5 grid grid-cols-3 rounded-xl border border-[color:var(--border-subtle)] bg-[color:var(--bg-panel)] divide-x divide-[color:var(--border-subtle)]">
        <Tile value={counts.fileCount} label={t('uninstallModal.result.files')} />
        <Tile
          value={counts.registryKeyCount}
          label={t('uninstallModal.result.registryKeys')}
          note={counts.registryValueCount > 0 ? t('uninstallModal.result.values', counts.registryValueCount) : null}
        />
        <Tile value={counts.taskCount} label={t('uninstallModal.result.tasks')} />
      </dl>
      <p className="mt-4 text-[12.5px] leading-relaxed text-[color:var(--text-secondary)]">{t(`uninstallModal.result.where.${destination}`)}</p>
    </section>
  );
}
