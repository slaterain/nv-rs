# Builds the Windows preview package: one ZIP a player can extract and play without building
# anything. The file list below is the whole package: nothing else can get in, and it holds no game
# files, no saves, no reports, no machine tables, no debug files.
#
#   ./scripts/package-playtest.ps1 -Version 2026-11-06.1
#       -Game 'path of the game's FalloutNV.exe, only read: the check that no data of it is in the programs'
#       [-TestBuild]     a package for testing, from a commit that is not on GitHub (yet): its BUILD.txt
#                        says "test build, not for release" and its name ends in -test. Without this
#                        flag the script refuses unless HEAD is on origin's main (BUILD.txt links to it).
#                        With no -Game (a build on a machine without the game) the check against the
#                        game is left out, as the Linux and macOS script's --test-build does.
#       [-GameCheckLater]   a release package built where the game is not (GitHub's runners): named
#                        and filled as a release package (crash-reports.txt in it), HEAD on origin's
#                        main, and BUILD.txt says the check against the game was not made where it
#                        was built: it is made on Windows before the package is published. Not with
#                        -TestBuild or -Game.
#       [-System windows-x64|windows-arm64]   which package (default windows-x64). windows-arm64
#                        builds the game program and the launcher for aarch64-pc-windows-msvc; the
#                        capture tools stay x64 and i686, as the x64 package has them (d3d9-capture
#                        reads CPUID, which an ARM64 Windows has no answer for, and Windows runs
#                        the x64 tools under emulation).
#       [-UseBuilt]      use programs built before (with the flags below), under -Target
#       [-Target DIR]    the Cargo target folder (default: target)
#       [-CargoProfile release|play-opt]   the Cargo profile of the game program and the
#                        launcher (default release; play-opt has the same settings under the name
#                        of the build the project plays and measures, in target\play-opt). The
#                        tools are always release.
#       [-Source DIR]    the checkout to package (default: this script's own), so the script of one
#                        commit can package another
#       [-Toolchain32 stable]   the Rust toolchain that has i686-pc-windows-msvc, for the 32-bit tools
#
# The 32-bit tools need `rustup target add i686-pc-windows-msvc` on that toolchain once. A Windows
# ARM64 package also needs `rustup target add aarch64-pc-windows-msvc x86_64-pc-windows-msvc`
# (aarch64 for the programs, x86_64 for the tools), built on an ARM64 Windows PC or cross-built
# from an x64 one with MSVC's ARM64 build tools.
[CmdletBinding()]
param(
    [Parameter(Mandatory)][ValidatePattern('^[a-zA-Z0-9][a-zA-Z0-9._-]+$')][string]$Version,
    [string]$Game,
    [switch]$TestBuild,
    [switch]$GameCheckLater,
    [ValidateSet('windows-x64', 'windows-arm64')][string]$System = 'windows-x64',
    [switch]$UseBuilt,
    [string]$Target,
    [ValidateSet('release', 'play-opt')][string]$CargoProfile = 'release',
    [string]$Source,
    [string]$Toolchain32 = 'stable',
    [string]$Out
)
$ErrorActionPreference = 'Stop'
if ($GameCheckLater -and $TestBuild) {
    throw '-GameCheckLater makes a release package, and -TestBuild a test one: give one of them'
}
if ($GameCheckLater -and $Game) {
    throw '-GameCheckLater is for a machine without the game: with -Game the check is made here'
}
$root = if ($Source) {
    if (!(Test-Path -LiteralPath $Source -PathType Container)) { throw "-Source must be a checkout's folder, and this one is not there: $Source" }
    (Resolve-Path -LiteralPath $Source).Path
} else { Split-Path $PSScriptRoot }
if (!$Target) { $Target = Join-Path $root 'target' }
if (!$Out) { $Out = Join-Path $root 'dist' }
Push-Location $root
try {
    $commit = git rev-parse HEAD
    if ($LASTEXITCODE) { throw 'Package from a committed Git checkout.' }
    $dirty = git status --porcelain --untracked-files=normal
    if ($dirty) { throw 'Commit or remove untracked changes before packaging.' }
    if ($Game -and !(Test-Path -LiteralPath $Game -PathType Leaf)) { throw "-Game must be the game's FalloutNV.exe, and this file is not there: $Game" }
    # A release package is checked against the game, as the x64 package always is: here, or (with
    # -GameCheckLater) on Windows before it is published.
    if (!$TestBuild -and !$Game -and !$GameCheckLater) {
        throw "a release package needs -Game (the game's FalloutNV.exe, only read): the check that no data of it is in the programs. Without the game make a test build (-TestBuild), or a release package checked on Windows before it is published (-GameCheckLater)."
    }
    # BUILD.txt links to the commit, so a release package is only made from one GitHub has.
    if (!$TestBuild) {
        git fetch --quiet origin
        if ($LASTEXITCODE) { throw 'Could not ask origin which commits it has. Fix the connection, or use -TestBuild for a package that is not for release.' }
        # Only origin's main counts: another remote, or a feature branch deleted on GitHub that this
        # checkout still lists, would let a commit through that GitHub may not keep.
        git merge-base --is-ancestor $commit refs/remotes/origin/main
        if ($LASTEXITCODE -eq 1) { throw "HEAD ($commit) is not on origin's main, so BUILD.txt's source link may lead nowhere. The final package is made from main after the merge; use -TestBuild for a test package." }
        if ($LASTEXITCODE) { throw "Could not compare HEAD with origin/main (git merge-base status $LASTEXITCODE)." }
    }
    $licenseLock = (Get-Content -LiteralPath (Join-Path $root 'distribution/DEPENDENCY-LOCK.sha256') -Raw).Trim()
    # The hash of the file with LF line ends, whichever way this checkout has them.
    $lockText = [IO.File]::ReadAllText((Join-Path $root 'Cargo.lock')) -replace "`r`n", "`n"
    $lockHash = [BitConverter]::ToString([Security.Cryptography.SHA256]::Create().ComputeHash([Text.Encoding]::UTF8.GetBytes($lockText))).Replace('-', '').ToLowerInvariant()
    if ($licenseLock -ne $lockHash) {
        throw 'Dependency lockfile changed. Refresh license notices and their lockfile hash before packaging.'
    }
    $notice = Join-Path $root 'distribution/THIRD-PARTY-NOTICES.txt'
    if (!(Test-Path -LiteralPath $notice)) { throw 'Dependency notices must be assembled before packaging.' }

    # The game program and the launcher in the profile's folder; the tools in release. A Windows
    # ARM64 package builds its programs for aarch64 and keeps the capture tools x64: d3d9-capture
    # reads CPUID, which an ARM64 Windows has no answer for, and Windows runs the x64 tools under
    # emulation (as the task that asked for this package allows).
    $arm = $System -eq 'windows-arm64'
    $programArgs = if ($arm) { @('--target', 'aarch64-pc-windows-msvc') } else { @() }
    $toolArgs = if ($arm) { @('--target', 'x86_64-pc-windows-msvc') } else { @() }
    $programs = if ($arm) { Join-Path $Target "aarch64-pc-windows-msvc/$CargoProfile" } else { Join-Path $Target $CargoProfile }
    $tools = if ($arm) { Join-Path $Target 'x86_64-pc-windows-msvc/release' } else { Join-Path $Target 'release' }
    $x86 = Join-Path $Target 'i686-pc-windows-msvc/release'
    if (!$UseBuilt) {
        # A static C runtime, because a new PC may not have the Visual C++ runtime. The build
        # machine's folders stay out of the programs.
        $registry = Join-Path $(if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $env:USERPROFILE '.cargo' }) 'registry\src'
        $rustup = if ($env:RUSTUP_HOME) { $env:RUSTUP_HOME } else { Join-Path $env:USERPROFILE '.rustup' }
        $env:CARGO_ENCODED_RUSTFLAGS = @('-C', 'target-feature=+crt-static', "--remap-path-prefix=$root=nv-rs", "--remap-path-prefix=$registry=cargo", "--remap-path-prefix=$rustup=rustup") -join [char]0x1f
        $env:CARGO_TARGET_DIR = $Target
        cargo build --profile $CargoProfile --locked @programArgs -p nv-viewer -p nv-launcher
        if ($LASTEXITCODE) { throw 'The game program or the launcher did not build.' }
        foreach ($manifest in @('d3d9-capture', 'package-check')) {
            cargo build --release --locked @toolArgs --manifest-path "scripts/$manifest/Cargo.toml"
            if ($LASTEXITCODE) { throw "$manifest did not build." }
        }
        foreach ($manifest in @('nvapi-capture', 'dsound-capture')) {
            cargo "+$Toolchain32" build --release --locked --target i686-pc-windows-msvc --manifest-path "scripts/$manifest/Cargo.toml"
            if ($LASTEXITCODE) { throw "$manifest did not build." }
        }
        Remove-Item Env:CARGO_ENCODED_RUSTFLAGS
    }

    $name = "nv-rs-preview-$Version-$System" + $(if ($TestBuild) { '-test' } else { '' })
    $stage = Join-Path $Out $name
    $zip = "$stage.zip"
    if ((Test-Path -LiteralPath $stage) -or (Test-Path -LiteralPath $zip)) { throw 'This package version already exists. Use a new version.' }
    New-Item -ItemType Directory -Path (Join-Path $stage 'app/tools') -Force | Out-Null

    # Our own programs. app\FalloutNV.exe is nv-viewer under that name: NVIDIA's driver fixes and
    # Windows' per-program sound go by the name (docs/SOUND.md), and no link is needed.
    # Play.exe is the launcher's nv-rs program under the name the package has always had.
    Copy-Item -LiteralPath (Join-Path $programs 'nv-rs.exe') -Destination (Join-Path $stage 'Play.exe')
    Copy-Item -LiteralPath (Join-Path $programs 'nv-viewer.exe') -Destination (Join-Path $stage 'app/FalloutNV.exe')
    Copy-Item -LiteralPath (Join-Path $tools 'd3d9-capture.exe') -Destination (Join-Path $stage 'app/tools/d3d9-capture.exe')
    Copy-Item -LiteralPath (Join-Path $x86 'nvapi-capture.exe') -Destination (Join-Path $stage 'app/tools/nvapi-capture.exe')
    Copy-Item -LiteralPath (Join-Path $x86 'dsound-capture.exe') -Destination (Join-Path $stage 'app/tools/dsound-capture.exe')
    # The READ MEs (Play with mods, Mods, Import saves and Settings are the launcher's own entries).
    foreach ($file in @('READ ME.txt', 'THIRD-PARTY-NOTICES.txt')) {
        Copy-Item -LiteralPath (Join-Path $root "distribution/$file") -Destination $stage
    }
    # The crash service's address beside Play.exe, in a release package only: a test build sends
    # no crash reports.
    if (!$TestBuild) {
        Copy-Item -LiteralPath (Join-Path $root 'distribution/crash-reports.txt') -Destination $stage
    }
    New-Item -ItemType Directory -Path (Join-Path $stage 'mods') | Out-Null
    Copy-Item -LiteralPath (Join-Path $root 'distribution/mods/READ ME.txt') -Destination (Join-Path $stage 'mods')
    # The licences and notices LEGAL.md asks for.
    Copy-Item -LiteralPath (Join-Path $root 'distribution/licenses') -Destination $stage -Recurse
    foreach ($file in @('LICENSE', 'LEGAL.md')) { Copy-Item -LiteralPath (Join-Path $root $file) -Destination $stage }
    # The notices of code that is not a crates.io crate: every one distribution/notices.txt lists (a
    # file, a tab, its name in licenses/), the list the Linux and macOS script copies too, so the
    # packages cannot drift apart; package-check --notices below refuses a package without one.
    $noticeList = Join-Path $root 'distribution/notices.txt'
    foreach ($line in [IO.File]::ReadAllLines($noticeList)) {
        $line = $line.TrimEnd("`r")
        if (!$line -or $line.StartsWith('#')) { continue }
        $file, $named = $line -split "`t", 2
        if (!$named) { throw "distribution/notices.txt names no file in the package for: $line" }
        $from = Join-Path $root $file
        if (!(Test-Path -LiteralPath $from -PathType Leaf)) { throw "The notice $file is missing." }
        Copy-Item -LiteralPath $from -Destination (Join-Path $stage "licenses/$named")
    }
    # Text files for Notepad.
    foreach ($file in @('READ ME.txt', 'mods/READ ME.txt')) {
        $path = Join-Path $stage $file
        $text = [IO.File]::ReadAllText($path) -replace "`r?`n", "`r`n"
        [IO.File]::WriteAllText($path, $text, (New-Object Text.UTF8Encoding($false)))
    }
    $sha = (Get-FileHash -LiteralPath (Join-Path $stage 'app/FalloutNV.exe') -Algorithm SHA256).Hash
    $source = if ($TestBuild) { 'test build, not for release' } else { "Source: https://github.com/slaterain/nv-rs/tree/$commit" }
    $platform = if ($arm) { 'Windows ARM64 (aarch64)' } else { 'Windows x64' }
    $buildText = @("nv-rs Windows preview $Version", "Source commit: $commit", "app\FalloutNV.exe SHA256: $sha", "Platform: $platform, Cargo profile $CargoProfile", $source)
    if (!$Game) {
        if ($GameCheckLater) {
            $buildText += "Checked against the game: not where it was built (no game there). A package the project publishes must be checked first against the game's own FalloutNV.exe (package-check --game --max-run 4096: no data of the game's program in this program) on Windows before it is published."
        } else {
            $buildText += 'Checked against the game: not here (a test build).'
        }
    }
    $buildText | Set-Content -LiteralPath (Join-Path $stage 'BUILD.txt') -Encoding ascii

    # What must not be in it: the file types first, then the build machine's traces and game data.
    $forbidden = '\.(esm|esp|bsa|nif|kf|dds|ogg|mp3|wav|lip|bik|fos|sdp|pdb|tsv|ini|log|dll|sym)$'
    $bad = Get-ChildItem -LiteralPath $stage -Recurse -File | Where-Object { $_.Name -match $forbidden }
    if ($bad) { throw "These must not be in the package: $($bad.FullName -join ', ')" }
    # (LEGAL.md names fnv_decomp, so that one only counts in the programs.)
    $needles = @(@($env:USERNAME, $env:USERPROFILE, $root) | Where-Object { $_ })
    # The research folders and any Windows user folder, in every file: scripts/package-needles.txt,
    # which the Linux and macOS script reads too. (The research folder's name counts with a path
    # separator before or after it: the bare word also matched the render thread's name, nv-render,
    # which stopped the 2026-11-16 package.)
    $shared = @(Get-Content -LiteralPath (Join-Path $root 'scripts/package-needles.txt') |
        ForEach-Object { $_.TrimEnd("`r") } | Where-Object { $_ -and -not $_.StartsWith('#') })
    if ($shared.Count -eq 0) { throw 'scripts/package-needles.txt lists no needle.' }
    $needles += $shared
    # FUN_, DAT_ and LAB_ are the names a disassembler gives code and data nobody has named.
    $programNeedles = @('fnv_decomp', '\target\release', "\target\$CargoProfile", 'FUN_', 'DAT_', 'LAB_')
    if ($arm) { $programNeedles += @("\target\aarch64-pc-windows-msvc\$CargoProfile", '\target\x86_64-pc-windows-msvc\release') }
    $programNeedles = $programNeedles | Select-Object -Unique
    $checkArguments = @($stage) + ($needles | ForEach-Object { '--needle'; $_ }) + ($programNeedles | ForEach-Object { '--program-needle'; $_ })
    # Required: no run of the game's bytes longer than the C runtime's own tables (the longest seen
    # is about 2 KB) in any program. A build without the game (a test build, or -GameCheckLater)
    # leaves this check to the Windows machine that checks the package before publishing.
    if ($Game) { $checkArguments += @('--game', $Game, '--max-run', '4096') }
    # Every notice of distribution/notices.txt in licenses/ under its name.
    $checkArguments += @('--notices', $noticeList)
    # The crash service's file beside Play.exe, as the repository has it (a public key only), in a
    # release package.
    if (!$TestBuild) {
        $checkArguments += @('--crash-reports', (Join-Path $root 'distribution/crash-reports.txt'))
    }
    & (Join-Path $tools 'package-check.exe') @checkArguments
    if ($LASTEXITCODE) { throw 'package-check found something that must not be in the package.' }

    Add-Type -AssemblyName System.IO.Compression, System.IO.Compression.FileSystem
    # File by file: entry names need forward slashes, which Windows PowerShell's CreateFromDirectory
    # doesn't give them, and every ZIP tool reads.
    $archive = [IO.Compression.ZipFile]::Open($zip, [IO.Compression.ZipArchiveMode]::Create)
    try {
        foreach ($file in Get-ChildItem -LiteralPath $stage -Recurse -File) {
            $entry = $name + '/' + ($file.FullName.Substring($stage.TrimEnd('\', '/').Length + 1) -replace '\\', '/')
            [void][IO.Compression.ZipFileExtensions]::CreateEntryFromFile($archive, $file.FullName, $entry, [IO.Compression.CompressionLevel]::Optimal)
        }
    } finally { $archive.Dispose() }
    $zipHash = (Get-FileHash -LiteralPath $zip -Algorithm SHA256).Hash.ToLowerInvariant()
    "$zipHash  $name.zip" | Set-Content -LiteralPath "$zip.sha256" -Encoding ascii
    [pscustomobject]@{ Zip = $zip; Bytes = (Get-Item -LiteralPath $zip).Length; Checksum = "$zip.sha256"; Commit = $commit; ExecutableSHA256 = $sha }
} finally { Pop-Location }
