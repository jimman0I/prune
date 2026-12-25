# Contributing

## Set expectations first

Prune is one person's project. Pull requests are welcome, but a large one
that arrives unannounced is likely to sit, and may be declined on
direction rather than on quality — which wastes your time more than mine.
**Open an issue before writing anything substantial**, and say what you
mean to change.

Small, self-contained fixes need no preamble. Send them.

[PRODUCT.md](PRODUCT.md) says who this is for and what it is trying to
be. A change that argues with it is a conversation, not a patch.

## Running it

Prune is the Rust workspace in `native/`. Rust (the version in `native/rust-toolchain.toml`, which rustup fetches by itself), and the
Visual Studio C++ build tools.

```bash
cd native
cargo run -p prune-app
```

Before anything is sent, from the same folder:

```bash
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

GitHub Actions runs all of it on every push and pull request, on a Windows
runner, but a red build is a slower way to find out than running it first.

The tests work on throwaway folders and registry keys of their own
(`HKCU\Software\PruneTest-…`), and no test asks for administrator rights,
empties the Recycle Bin or touches a program you have installed. A test for
something Windows holds uses the real thing in such a place, because a mock
cannot prove that Prune removes it.

`backend/`, `frontend/` and `electron/` are Prune 3. 4.0 was written from
them, and a comment at the top of most files in `native/` names the 3.x file it
follows. They get no new features. The cleaner rules and the installer's pages
in them are still what 4.0 ships.

## How code is written here

Read a few files before writing any. The conventions are visible and
consistent, and a patch that ignores them will be asked to change.

**Comments say why, not what.** Nearly every non-obvious decision in this
codebase carries the reason it was made, and often the bug that produced
it. `git log` and the comments are the design documentation; there is no
wiki. If you fix something subtle, write down what made it subtle.

**Tests come first, and they have to be able to fail.** New behaviour
starts with a failing test. More importantly:

> **Break your own test before you send it.** Change the line it covers
> so the behaviour is wrong, and confirm the test goes red. A test that
> stays green against broken code is worse than no test — it is a claim
> of coverage that is not there.

This is not a formality. Several tests in this repo were caught doing
exactly that and were rewritten or deleted; two files carry comments
explaining what could not be tested and why, rather than shipping an
assertion that could not fail.

**Say what you could not test.** If a test cannot express the thing (a real
UAC prompt, a real notification), write a comment saying so and how it was
verified instead.

**Prefer the root cause.** Two symptoms with one cause get one fix. A
guard belongs with the function it protects rather than repeated at every
call site.

## Working on the destructive parts

Deep Clean, the leftover sweep, the uninstaller and Quarantine all remove
things from the machine you are developing on.

- **Use the Sandbox Test in Settings.** It exercises the cleanup engine
  against a throwaway directory and is the intended way to check a change
  to it.
- **Do not test by pressing the real buttons** unless you mean it. Start
  uninstall, Confirm clean, Remove selected and Empty Quarantine all do
  what they say, on your machine.
- **Quarantine is the safety net, so changes to it get extra scrutiny.**
  Everything the cleaner removes is moved there rather than deleted, and
  registry keys are exported before removal. A change that makes a
  restore write the wrong thing, or to the wrong place, defeats every
  other guard in the app.
- **Cleaner rules stay English in `backend/src/data/cleaners.json`.** Their
  translated names, descriptions and category labels live in
  `native/crates/prune-core/locales/<lang>/cleaners.ftl`. A test fails if a
  rule or a category is missing in any language, so add a new rule to all of
  them.

## Commits

Conventional-commit subjects (`fix(startup): …`, `feat(deep-clean): …`),
and a body that explains the reasoning rather than restating the diff.
The existing log is the reference — commits here tend to be long, because
what was tried and rejected is worth as much as what landed.

## Security

Do not open a pull request that fixes a vulnerability before it has been
reported and discussed — the diff discloses it. See
[SECURITY.md](SECURITY.md).

## License

Prune is MIT licensed. Anything you contribute is contributed under the
same terms — there is no CLA to sign, and no separate assignment.
