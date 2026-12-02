# Reporting a bug

nv-rs plays Fallout: New Vegas from your own copy of the game, on the game's code translated to
Rust. Bugs are expected: a crash, a freeze, or anything that differs from the original game is a
place where nv-rs does not yet match it, and a report is what gets it found. Playing and reporting
is the first thing [CONTRIBUTING.md](../CONTRIBUTING.md) asks for, and the addresses in a report
are what point at the function to fix.

This page takes you from a fresh build to a report someone can act on. You do not need to know
Rust.

## Get a build running

The easiest way is the release for your system: download it from
[the releases page](https://github.com/slaterain/nv-rs/releases/latest). It needs your own
installed copy of the game, version 1.4.0.525, and no Rust at all. On Windows, extract the ZIP to
a folder of its own (not Documents, AppData, Program Files or the game's folder) and run
`Play.exe`; on Linux and macOS, unpack it and start `./nv-rs`. The launcher finds your game and
starts it.

To test something newer than the last release, build it yourself. You need Rust, which you install
with `rustup`: the version is pinned in `rust-toolchain.toml`, and rustup picks it up from there.

```sh
git clone https://github.com/slaterain/nv-rs
cd nv-rs
cargo build --profile play -p nv-viewer      # the quick play build: target/play/nv-viewer(.exe)
```

`play` is the one to use while playing and testing. The packages are built from optimised profiles
(`play-opt` for the Windows and Linux/macOS previews, `release` for the Windows package's
default), so a bug can show in one build and not another: say in your report which one you ran.

Started by hand, the program needs your game's `Data` folder (or the installation folder above it)
and two variables: which renderer draws, and sound on.

```powershell
$env:NV_D3D9 = 'wgpu'; $env:NV_SOUND = 'out'
.\target\play\nv-viewer.exe 'C:\Games\Steam\steamapps\common\Fallout New Vegas\Data'
```

`NV_D3D9=wgpu` draws with wgpu (Vulkan, Direct3D 12 or Metal); on Windows, `real` uses the
system's Direct3D 9 instead. On Windows the game also reads tables that describe this machine, and
the launcher makes or reuses them at every start; a run started without the launcher that lacks
one stops, and its last line names the tool to run and the variable that points at its file. On
Linux and macOS, `play.sh` finds the game and starts it:

```sh
NV_RS_PROGRAM="$PWD/target/play/nv-viewer" distribution/unix/play.sh
NV_RS_PROGRAM="$PWD/target/play/nv-viewer" distribution/unix/play.sh --check
```

`--check` reads the game's version and code page and says whether it can start, without starting
it.

## While you play

- Play the parts of the game you know well, and compare with the original game when you can. If it
  behaves the same there, it is not an nv-rs bug and there is nothing to report.
- Press F12 when something looks wrong (in the Windows package you hear a beep too), and a
  numbered folder appears in nv-rs's `reports` folder (`userdata\reports` in the Windows package)
  with `picture.bmp`, `log.txt`, `log-start.txt`, `place.txt`, `hitches.txt` and `note.txt` (the
  exact set depends on the run). Write in `note.txt` what you saw and what you did just before it:
  that note is the part only you can write.
- Try it again after a restart, and once with the switches in the launcher's Settings that narrow a
  problem down: "One at a time (slower)" under Game threads, "Main thread (slower)" under Drawing
  thread, "Direct3D 9 (the original's)" under Renderer (Windows). Say which you had set.
- When the game stops, the launcher keeps a crash report beside the F12 reports, in a
  `crash-<date and time>` folder holding `report.txt` and `log.txt`. Attach both, and
  `launcher.log` from `userdata\logs`.
- Reports for things that work are wanted too, and one line is enough:

  > commit abc1234: tested Goodsprings and the opening quest, matched the original, no issues.

  They are how a fix is known to hold, and how a regression is noticed.

## The report

Open an issue at <https://github.com/slaterain/nv-rs/issues> with the bug report template
([.github/ISSUE_TEMPLATE/bug_report.yml](../.github/ISSUE_TEMPLATE/bug_report.yml)) and this filled
in:

```text
Commit:          <git rev-parse HEAD, or the version and commit BUILD.txt names>
Build:           play / release, and: release download, or built from source
Game:            Fallout New Vegas 1.4.0.525, from Steam / GOG / Epic, with these mods or none
Where:           place, quest, menu or save, and whether it is a fresh start or a loaded save
Steps:           1. ... 2. ... (from a known starting point)
The original:    what the original game does in the same place
nv-rs:           what nv-rs does instead
Log:             the log's last lines, with the stop line if there is one
Backtrace:       the RUST_BACKTRACE=1 output, pasted with the stop line
Hardware:        graphics card and driver, processor
OS:              Windows 11 / macOS 15 / your Linux distribution, and its version
```

- **Commit.** In your checkout, `git rev-parse HEAD`. From a release package, `BUILD.txt` beside
  the launcher names the version and the commit.
- **Log.** Started by the launcher or `play.sh`, the run's output is the newest
  `game-<date and time>.log` in nv-rs's logs folder. Started by hand, it is what your terminal
  printed; copy its last lines.
- **Stop line.** When the game's code stops, the log's last line names the place:
  `Game's main stopped in frame N: <why> (in <exe addresses>)`. The addresses are what lead to the
  function, so paste them as they are, unedited. A run that ended cleanly says so instead:
  `Game's main returned <code> in frame N`, or `The game ended its process in frame N:
  ExitProcess(<code>) (in <exe addresses>)`.
- **Backtrace.** If nv-rs's own code panicked, the log holds a line saying `panicked at`, with the
  message after it. Run it again with `RUST_BACKTRACE=1` (`$env:RUST_BACKTRACE = '1'` in
  PowerShell, `RUST_BACKTRACE=1` before the command elsewhere) and paste that output with the stop
  line: it says which of nv-rs's functions was running.
- **Hardware and OS.** A crash report already names the system, the processor, the memory, the
  graphics card and the renderer. If you ran by hand, write them in yourself.
- **Personal details.** Logs carry folder paths, and a path can carry your user or computer name.
  An F12 report is written straight from your run, so look through it before you post: replace
  names with `<name>` and leave the diagnostic lines alone. Never attach game files, saves,
  recordings, executable data or decompilation output.
- **AI help.** If an agent helped you write the report or read the log, say so and what it did. A
  person still has to stand behind what the report claims; the rule in
  [CONTRIBUTING.md](../CONTRIBUTING.md) applies to reports as it does to pull requests.

Crash reports go to nv-rs's developers through sentry.io only if you said yes when the launcher
first asked; Settings, Crash reports, changes the answer. A report you attach to an issue is
readable by everyone, so the sanitising above is the one that matters.
