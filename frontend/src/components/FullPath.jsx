import { Fragment } from 'react';

/** A path shown whole, on the screens that decide what gets removed.
 *
 * These lists used to clip a long path at one line with an ellipsis, and
 * the app shows no hover text, so the end of a long registry key could not
 * be read at all (issue #13): the part that says which program's key it is
 * was the part cut off. A person deciding what to delete has to be able to
 * read all of it.
 *
 * So the path wraps instead. It may break after every slash or backslash,
 * which keeps folder and key names intact, and inside a very long single
 * name only when nothing else fits. The break points are <wbr>, which adds
 * nothing to the text: selecting and copying it gives the path exactly as
 * it is, ready to paste into Explorer or Registry Editor. */
export default function FullPath({ path, className = '' }) {
  if (!path) return null;
  const parts = String(path).split(/(?<=[\\/])/);
  return (
    <div className={`${className} select-text whitespace-normal [overflow-wrap:anywhere]`}>
      {parts.map((part, i) => (
        <Fragment key={i}>
          {part}
          {i < parts.length - 1 && <wbr />}
        </Fragment>
      ))}
    </div>
  );
}
