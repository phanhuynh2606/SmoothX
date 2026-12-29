# Changing SmoothX

Start with [docs/DESIGN.md](docs/DESIGN.md); it is short and says which rules must hold.
Base SmoothX changes on `main` and target that branch in pull requests.

## Updating from Smooth

Start from a clean, up-to-date `main`. Run these commands from the repository root with Git and Python 3.

```sh
python scripts/sync-upstream.py --check
python scripts/sync-upstream.py
```

The first command compares [Smooth](https://github.com/fursonek/smooth) with the last imported commit in [`.smooth-upstream`](.smooth-upstream).
The second stages the new changes on a `sync/smooth-…` branch. It uses a three-way merge so edits to the same lines appear as conflicts.
Resolve conflicts with `git add`, review `git diff --cached` and check the SmoothX update source, executable name, settings paths and workflows.
Run the checks below, commit the changes together with `.smooth-upstream` and open a pull request into `main`.
The script never pushes or publishes a release. Keep the previous marker on `main` if you skip an update.

## Building

[Rust](https://rustup.rs) and the Visual Studio C++ build tools build the shell on Windows x64.

```
cargo build -p smooth-shell --profile fast     builds in seconds, runs like the release
target\fast\smoothx.exe --try                   beside your taskbar, no keys taken
```

Please use `--try` while working. If you do hide the taskbar and something goes wrong, `smoothx --restore` brings it back.

## Before you send a change

```
cargo fmt --all
cargo clippy --workspace --all-targets
cargo test --workspace
```

- Logic belongs in `core`, with a test. A bug that can be tested gets a test that failed before the fix.
- A change to a view comes with a picture: `smoothx --render home out.png`, dark and light, and once with `de` or `ru`, whose texts are
  longer. It also says which texts did not fit.
- Nothing may run while nothing happens. After a change to timers or animations, look at the processor time of an idle copy.
- Anything near the taskbar must survive `taskkill /F` at any moment.
- `unsafe` stays in `platform`, `compose` and the few window files of `shell`, close to the call that needs it.
- Texts of the interface go through `tr("…")`. English is the key; the other languages are files in `crates/core/src/lang/`, one line each.
  A sentence with a value in it is one text with `{}`, never pieces put together, because the order of words differs.
- New dependencies need a reason. There are few on purpose.

## Languages

A better translation is a change to one line in one file, and very welcome. Another language is a copy of `lang/pl.txt` and its name in
`languages!` in `i18n.rs`; the list in the settings, the detection of the language of Windows and `--render` pick it up, and a test checks that the file has
everything the others have. At the top of a file:

- `@tags`: what Windows calls the language, such as `zh-TW|zh-HK`. Only needed when it is not the name of the file.
- `@plural`: how many forms a number has: `one`, `one-other`, `french`, `czech`, `polish` or `east-slavic`. The texts with `one|many` as the key need as many forms.
  The number goes in front, or where a form has `{}`.
- `@long_date`, `@month_year`, `@months` (as in a date), `@months_nominative` (on their own), `@days`, `@days_short`, `@units`.
- `@add_…`: words that are understood when somebody adds an appointment or starts a timer, with commas between them. `@add_short` are those names of days
  that are also ordinary words, `@add_joiners` the words in front of a day or a time ("on", "at"), `@add_at` those of them that only stand before a time.

Look at the result with `smoothx --render settings-general out.png de`, and at narrow places such as `quick`, `home`, `settings-bar` and `settings-ai`.
The command names the texts that were cut.

## Making a release

1. Write a section `## x.y.z` at the top of [CHANGELOG.md](CHANGELOG.md). It is the text of the release and what people read before they update.
   Use headings, lists and plain sentences; the program shows nothing else.
2. Set the same version in `Cargo.toml`, and run `cargo check` so that `Cargo.lock` follows.
3. Commit on `main`, then run `git tag vx.y.z` and `git push origin main vx.y.z`.

[The workflow](.github/workflows/release.yml) checks the versions, runs tests, builds and publishes the release.
It also notifies Discord if a webhook is configured. Try the build locally before tagging it.

## Reporting a problem

Say which build of Windows you have (`winver`), how many screens and at what scaling, and whether it also happens with `--try`. If SmoothX ended by itself,
add `%LOCALAPPDATA%\SmoothX\crash.txt`.

## Licence

Contributions to `motion`, `shapes` and `compose` are under MIT or Apache-2.0, at the choice of whoever uses them; everything else is under GPL-3.0.
