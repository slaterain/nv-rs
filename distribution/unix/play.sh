#!/bin/sh
# nv-rs on Linux and macOS: finds your game, offers to copy your saves from Steam's Proton folder,
# and starts the game.
#
#   ./play.sh                  start (the first time it finds your game, or asks for its folder)
#   ./play.sh --game FOLDER    use the game in FOLDER, and remember it
#   ./play.sh --forget-game    forget the remembered game folder, then start (it asks again)
#   ./play.sh --import-saves   offer again to copy the saves found in Steam's Proton folder, then stop
#   ./play.sh --check          only check the game and say whether it can start
#   ./play.sh --mods           play with mods: those installed with nv-rs and those put in the
#                              "my mods" folder in nv-rs's own folder (it says where), laid over a
#                              copy of the game's folder made of links in nv-rs's own folder (saves
#                              made with mods stay apart; --mods --import-saves copies saves in)
#   ./play.sh --mod-manager    play a mod manager's game (Amethyst): the game's own Data folder as the
#                              manager deployed it, and the plugin list it put in Steam's Proton
#                              folder (only read); saves and settings stay apart in nv-rs's own
#                              folder (--mod-manager --import-saves copies saves in)
#   ./play.sh --install-mods   install mods put in the "my mods" folder (.7z, .zip, .fomod),
#                              answering each installer's questions; or remove one
#   ./play.sh --help           this text
#
# nv-rs never writes into the game's folder, Steam's folders or your Documents. Everything it
# keeps (your nv-rs saves, settings, logs, reports, the game folder it remembers) is in its own
# folder: on Linux $XDG_DATA_HOME/nv-rs (usually ~/.local/share/nv-rs), on macOS
# ~/Library/Application Support/nv-rs.
#
# For testing: NV_RS_PROGRAM=FILE runs FILE instead of app/nv-viewer; NV_RS_GAME=FOLDER is used
# like --game but not remembered; NV_RS_ANSWERS_FROM_INPUT=1 asks questions without a terminal.

# This script runs under every POSIX sh: dash, BusyBox, bash, and macOS's /bin/sh (bash 3.2, which
# cannot parse a `case` inside `$( )`: every `case` here is outside one, and every pattern has its
# opening bracket). CI runs its tests under all of them (distribution/unix/test-play.sh).

set -u

say() { printf '%s\n' "$*"; }
# Whether the program goes on to start the game on this processor and system (host
# not_provided_on: x86-64, and Apple silicon: arm64 on macOS; ARM Linux is refused).
starts_here() {
    case "$(uname -s) $(uname -m)" in
        *" x86_64" | "Darwin arm64") return 0 ;;
        *) return 1 ;;
    esac
}
# The line every stop ends with: where to report.
REPORT="This preview has not been played by the team on Linux or macOS. Please report what happened at https://github.com/slaterain/nv-rs/issues with the newest log from nv-rs's logs folder."
# The program's status for its expected stop on a processor nv-rs is not built for (anything but
# x86-64 and Apple silicon on macOS, ARM Linux included: on those two the program goes on):
# it found the game, but the game does not run on this system yet (sysexits' EX_UNAVAILABLE;
# host::NOT_PROVIDED_STATUS). Not a fault: it needs no report.
NOT_PROVIDED_STATUS=69
EXPECTED="As expected for this preview: the game does not run on this system yet (a processor other than x86-64 and Apple silicon, ARM Linux included; the READ ME says what works today). Nothing to report unless something above looks wrong."
fail() {
    printf 'nv-rs: %s\n' "$*" >&2
    exit 1
}
lower() { printf '%s' "$1" | LC_ALL=C tr '[:upper:]' '[:lower:]'; }
tab=$(printf '\t')

# The script's own folder, through any links to the script (a link in ~/bin, for example).
script=$0
while [ -L "$script" ]; do
    link=$(readlink -- "$script") || break
    case $link in
    (/*) script=$link ;;
    (*) script=$(dirname -- "$script")/$link ;;
    esac
done
here=$(CDPATH='' cd -- "$(dirname -- "$script")" && pwd -P) || fail "could not find the folder play.sh is in"
program=${NV_RS_PROGRAM:-$here/app/nv-viewer}

# Whether questions can be asked (a terminal is attached).
can_ask() { [ -t 0 ] || [ -n "${NV_RS_ANSWERS_FROM_INPUT:-}" ]; }
# ask PROMPT: the answer in $answer (empty at the end of the input).
ask() {
    printf '%s ' "$1"
    IFS= read -r answer || answer=''
}
typed_yes() {
    case $(lower "$1") in
    (y | yes) return 0 ;;
    esac
    return 1
}

# The names in DIR matching NAME without case, one a line: the exact name first, then the others
# in ls's order. Each caller joins the directory afterwards, so line breaks in DIR are kept.
children() {
    [ -e "$1/$2" ] && printf '%s\n' "$2"
    ls -1 -- "$1" 2>/dev/null | while IFS= read -r entry; do
        [ "$entry" = "$2" ] && continue
        if [ "$(lower "$entry")" = "$(lower "$2")" ]; then
            printf '%s\n' "$entry"
        fi
    done
}
# The first entry of DIR named NAME without case (the exact name first), or nothing.
child() {
    name=$(children "$1" "$2" | head -n 1)
    [ -z "$name" ] || printf '%s/%s\n' "$1" "$name"
}

# Whether FOLDER holds FalloutNV.esm (any case) as a file.
has_master() {
    [ -n "$(children "$1" FalloutNV.esm | while IFS= read -r m; do
        if [ -f "$1/$m" ]; then
            echo y
            break
        fi
    done)" ]
}
# Whether FOLDER is the game's folder or its Data: FalloutNV.esm in it or in any of its Data
# folders (any case: a stray lower-case "data" from a mod does not hide the game's Data).
has_game() {
    [ -d "$1" ] || return 1
    has_master "$1" && return 0
    [ -n "$(children "$1" Data | while IFS= read -r data; do
        if [ -d "$1/$data" ] && has_master "$1/$data"; then
            echo y
            break
        fi
    done)" ]
}

# The script extender plugin DLLs in the Data folder of FOLDER (the game's folder or its Data) in
# NVSE/Plugins (any case) that nv-rs has not built in (game-folders' BUILT_IN_NVSE_PLUGINS: those
# of JIP LN, UI Organizer, JohnnyGuitar NVSE and ShowOff NVSE; xNVSE itself is built in): each named, a line.
nvse_not_built_in() {
    if has_master "$1"; then
        nv_data=$1
    else
        nv_data=$(children "$1" Data | while IFS= read -r d; do
            if [ -d "$1/$d" ] && has_master "$1/$d"; then
                printf '%s/%s\n' "$1" "$d"
                break
            fi
        done)
    fi
    [ -n "$nv_data" ] || return 0
    children "$nv_data" NVSE | while IFS= read -r nv_nvse; do
        nv_nvse=$nv_data/$nv_nvse
        children "$nv_nvse" Plugins | while IFS= read -r nv_plugins; do
            nv_plugins=$nv_nvse/$nv_plugins
            ls -1A -- "$nv_plugins" 2>/dev/null | while IFS= read -r nv_name; do
                [ -f "$nv_plugins/$nv_name" ] || continue
                case $(lower "$nv_name") in
                (.dll | jip_nvse.dll | johnnyguitarnvse.dll | showoffnvse.dll | ui_organizer.dll) ;;
                (*.dll) printf '%s\n' "$nv_name" ;;
                esac
            done
        done
    done | LC_ALL=C sort -fu | while IFS= read -r nv_name; do
        say "nv-rs: the script extender plugin $nv_name can't load in nv-rs (xNVSE, JIP LN, UI Organizer, JohnnyGuitar NVSE and ShowOff NVSE are built in): mods that need it may not work"
    done
}

# Each field of --find is escaped: every byte but ASCII letters, digits and ` /._-+,:@=~()` is
# written %XX, so no field holds a tab or a line break. decode undoes it, byte for byte (through
# printf's octal escapes; CI checks it against the program's own escaping). A shell's $(...) drops
# line breaks at the end of what it catches, so a game folder whose name ends in a line break is
# left out below with a warning (nv-rs's own folder ends in nv-rs, a saves folder in FalloutNV).
decode() {
    octal=$(printf '%s' "$1" | LC_ALL=C awk '{
        s = $0; r = ""; hex = "0123456789ABCDEF"
        while ((i = index(s, "%")) > 0) {
            h = toupper(substr(s, i + 1, 2))
            n = (index(hex, substr(h, 1, 1)) - 1) * 16 + index(hex, substr(h, 2, 1)) - 1
            r = r substr(s, 1, i - 1) sprintf("\\0%03o", n)
            s = substr(s, i + 3)
        }
        printf "%s", r s
    }')
    decoded=$(printf '%bx' "$octal")
    printf '%s' "${decoded%x}"
}

# A folder as typed, pasted or dropped into the terminal: spaces around it taken off; quotes
# around it taken off (GNOME's '\'' for a quote inside undone); without quotes, backslashes
# before characters undone (macOS Terminal writes Fallout\ New\ Vegas); a file:// link read
# (its %XX undone); a leading ~ read as the home folder.
typed_folder() {
    folder=$(printf '%s' "$1" | sed -e 's/^[[:space:]]*//' -e 's/[[:space:]]*$//')
    case $folder in
    ("'"*"'") folder=$(printf '%s' "$folder" | sed -e "s/^'//" -e "s/'\$//" -e "s/'\\\\''/'/g") ;;
    ('"'*'"') folder=$(printf '%s' "$folder" | sed -e 's/^"//' -e 's/"$//') ;;
    (file://*)
        folder=${folder#file://}
        folder=${folder#localhost}
        folder=$(decode "$folder")
        ;;
    (*) folder=$(printf '%s' "$folder" | sed -e 's/\\\(.\)/\1/g') ;;
    esac
    case $folder in
    ("~") folder=$HOME ;;
    ("~/"*) folder=$HOME/${folder#"~/"} ;;
    esac
    printf '%s' "$folder"
}
# Why FOLDER is not a game folder, in plain words.
not_a_game() {
    if [ ! -e "$1" ]; then
        printf 'that folder does not exist: %s' "$1"
    else
        printf "no game in %s: it is not the game's folder (the one holding Data, with FalloutNV.esm in it)" "$1"
    fi
}

usage() {
    sed -n '2,/^$/p' "$script" | sed -e 's/^# \{0,1\}//'
}

# The command line.
opt_game=''
opt_forget=0
opt_import=0
opt_check=0
opt_mods=0
opt_manager=0
opt_install=0
while [ $# -gt 0 ]; do
    case $1 in
    (--game)
        [ -n "${2:-}" ] || fail "--game needs the game's folder"
        opt_game=$2
        shift
        ;;
    (--forget-game) opt_forget=1 ;;
    (--import-saves) opt_import=1 ;;
    (--check) opt_check=1 ;;
    (--mods) opt_mods=1 ;;
    (--mod-manager) opt_manager=1 ;;
    (--install-mods) opt_install=1 ;;
    (-h | --help)
        usage
        exit 0
        ;;
    (*) fail "unknown option $1 (./play.sh --help lists them)" ;;
    esac
    shift
done
if [ "$opt_mods" = 1 ] && [ "$opt_manager" = 1 ]; then
    fail "--mods and --mod-manager are two ways to play with mods: choose one"
fi

# Never as root: nv-rs's folder and saves in your home would become root's, and later starts
# could not write them.
if [ "$(id -u)" = 0 ] && [ -z "${NV_RS_ALLOW_ROOT_FOR_TESTS:-}" ]; then
    fail "do not run nv-rs as root (with sudo): run ./play.sh as yourself"
fi

[ -f "$program" ] || fail "the program $program is missing: extract the whole archive again, keeping its folders"
if [ ! -x "$program" ]; then
    if [ -n "$(find "$program" -perm -u+x 2>/dev/null)" ]; then
        fail "the drive or folder $here does not allow programs to run (it is mounted noexec): extract the archive into your home folder and start it there"
    fi
    fail "the program $program may not be run: extract the archive with tar (it keeps the files' permissions), or run: chmod +x \"$program\""
fi
# macOS: a downloaded program keeps the download's quarantine mark until the player removes it
# (READ ME, step 2), and macOS refuses to start it while it has it. Said here, before the first
# start, with the one command that removes the mark from this package's own files (no system
# protection is turned off).
if [ "$(uname -s)" = Darwin ] && xattr -p com.apple.quarantine "$program" >/dev/null 2>&1; then
    fail "macOS has not allowed nv-viewer to start yet: this download still has macOS's quarantine mark. In Terminal, run:
  xattr -dr com.apple.quarantine \"$here\"
(the READ ME, step 2: it removes the mark from this package's files only), then start again."
fi

# The system libraries the program needs, named in app/libraries.txt (one a line: the library's
# file name, then what to install; empty while the program needs none beyond the C library):
# the missing ones named plainly, before anything else (Linux; macOS has them all).
check_libraries() {
    list=$here/app/libraries.txt
    [ -f "$list" ] || return 0
    [ "$(uname -s)" = Linux ] || return 0
    known=$({ ldconfig -p || /sbin/ldconfig -p; } 2>/dev/null) || return 0
    missing=$(while read -r lib package; do
        if [ -z "$lib" ] || [ "${lib#\#}" != "$lib" ]; then
            continue
        fi
        # The 64-bit library (ldconfig: "(libc6,x86-64)"): a 32-bit one alone does not count.
        if ! printf '%s\n' "$known" | grep -F "$lib (" | grep -qF "x86-64"; then
            printf '  %s (install: %s)\n' "$lib" "${package:-see the READ ME}"
        fi
    done <"$list")
    [ -z "$missing" ] || fail "these system libraries are missing; install them, then start again:
$missing"
}
check_libraries

# What the program finds: its own folder, the games and the saves folders (only read).
found=$("$program" --find) || fail "the program could not look for your game (above). $REPORT"
field() { # KIND N: field N of the first record of KIND, still escaped
    printf '%s\n' "$found" | awk -F '\t' -v kind="$1" -v n="$2" '$1 == kind { print $n; exit }'
}
# Print the selected CrossOver bottle's AppData (empty when that bottle has no plugin list); fail
# for a game in no discovered bottle. Either way the caller falls back to the first plugin list.
bottle_appdata() {
    bottles=$(printf '%s\n' "$found" | awk -F '\t' '$1 == "bottle" { print $2 "\t" $3 }')
    while IFS="$tab" read -r bottle local_appdata; do
        [ -n "$bottle" ] || continue
        bottle=$(decode "$bottle" && printf x)
        case "$game/" in
        ("${bottle%x}/"*) decode "$local_appdata"; return 0 ;;
        esac
    done <<EOF
$bottles
EOF
    return 1
}
own=$(decode "$(field own 2)")
[ -n "$own" ] || fail "the program did not name nv-rs's own folder"
case $own in
(/*) ;;
(*) fail "nv-rs's own folder is not a full path: $own" ;;
esac
# The program refuses nv-rs's own folder (a `..` in its path, a path inside Steam's or Wine's
# folders, a link into your own folders): nothing is written, with its reason.
refusal=$(field refused 2)
[ -z "$refusal" ] || fail "$(decode "$refusal")"
printf '%s\n' "$found" | awk -F '\t' '$1 == "warning" { print $2 }' | while IFS= read -r warning; do
    printf 'nv-rs: WARNING: %s\n' "$(decode "$warning")" >&2
done
remembered=$own/game-folder.txt
# The profile: saves and settings made with mods stay apart (`mods`), as on Windows. The program
# reads NV_RS_PROFILE for the game's Documents and AppData folders (engine-platform machine_table).
profile=game
[ "$opt_mods" = 0 ] || profile=mods
# A mod manager's game (--mod-manager) has its own profile, as Windows' userdata\manager.
[ "$opt_manager" = 0 ] || profile=manager
NV_RS_PROFILE=$profile
export NV_RS_PROFILE
# The note that the saves were offered, one a profile: a first start with mods offers them into
# the mods profile and leaves plain play's offer as it was.
offered=$own/saves-offered.txt
[ "$profile" = game ] || offered=$own/$profile/saves-offered.txt
# The folder of mods put in by hand: in nv-rs's own folder, never beside play.sh (a package
# unpacked in the game's folder must never have a folder made there).
mods=$own/my\ mods
documents=$own/$profile/Documents/My\ Games/FalloutNV
saves=$documents/Saves
# Nothing nv-rs writes is a link: mkdir -p and cp would follow it out of nv-rs's folder.
for path in "$own" "$own/$profile" "$own/$profile/Documents" "$own/$profile/Documents/My Games" \
    "$documents" "$saves" "$own/modgame" "$own/mod installs" "$mods" "$own/logs" "$own/reports" "$own/machine" "$remembered" "$remembered.part" "$offered"; do
    [ ! -L "$path" ] || fail "$path is a link: nv-rs writes only into plain folders and files of its own there. Make it a plain folder (or remove the link), then start again."
done

# The copies of the game found that really hold it (still escaped, STORE<TAB>FOLDER a line); the
# others are said and left out.
usable_games() {
    printf '%s\n' "$found" | awk -F '\t' '$1 == "game" { print $2 "\t" $3 }' |
        while IFS="$tab" read -r store folder; do
            case $folder in
            (*%0A | *%0a)
                printf 'nv-rs: WARNING: %s\n' "a copy of the game in a folder whose name ends in a line break is left out (nv-rs cannot pass such a name on: rename the folder): $(decode "$folder")" >&2
                continue
                ;;
            esac
            if has_game "$(decode "$folder")"; then
                printf '%s\t%s\n' "$store" "$folder"
            else
                printf 'nv-rs: WARNING: the copy %s found at %s has no FalloutNV.esm in its Data folder: left out\n' "$store" "$(decode "$folder")" >&2
            fi
        done
}

# The game's folder.
remember=0
game=''
if [ -n "$opt_game" ]; then
    game=$opt_game
    # Pasted paths may need decoding. An existing path is already unambiguous.
    if [ ! -e "$game" ]; then
        game=$(typed_folder "$opt_game")
    fi
    has_game "$game" || fail "$(not_a_game "$game")"
    remember=1
elif [ -n "${NV_RS_GAME:-}" ]; then
    game=$NV_RS_GAME
    has_game "$game" || fail "NV_RS_GAME: $(not_a_game "$game")"
else
    if [ "$opt_forget" = 1 ] && [ -f "$remembered" ]; then
        rm -f -- "$remembered"
        say "Forgot the game folder nv-rs remembered."
    fi
    if [ -f "$remembered" ]; then
        # The whole file but its last line break.
        game=$(cat -- "$remembered" && printf x)
        game=${game%x}
        game=${game%"
"}
        if ! has_game "$game"; then
            say "The game nv-rs remembered is no longer in $game."
            game=''
        fi
    fi
    if [ -z "$game" ]; then
        games=$(usable_games)
        count=$(printf '%s' "$games" | grep -c '' || true)
        if [ "$count" = 1 ]; then
            game=$(decode "$(printf '%s\n' "$games" | cut -f 2-)")
            say "Found your game ($(printf '%s\n' "$games" | cut -f 1)): $game"
            remember=1
        elif [ "$count" -gt 1 ]; then
            can_ask || fail "several copies of the game were found; start with --game FOLDER to choose one"
            say "Found these copies of the game:"
            number=0
            printf '%s\n' "$games" | while IFS="$tab" read -r store folder; do
                number=$((number + 1))
                say "  $number. $(decode "$folder") ($store)"
            done
            while [ -z "$game" ]; do
                ask "Type the number of the one to play (or press Enter to stop):"
                [ -n "$answer" ] || fail "stopped: no copy chosen"
                if [ "$answer" -ge 1 ] 2>/dev/null && [ "$answer" -le "$count" ]; then
                    game=$(decode "$(printf '%s\n' "$games" | sed -n "${answer}p" | cut -f 2-)")
                else
                    say "Type a number from 1 to $count."
                fi
            done
            remember=1
        else
            can_ask || fail "your game was not found; start with --game FOLDER (the game's folder, the one holding Data)"
            say "nv-rs did not find Fallout: New Vegas. It looks in Steam's libraries (also Steam from"
            say "Flathub), and where Heroic and Lutris say they installed it."
            say "On macOS no store installs the game: copy the game's folder from a Windows PC (or"
            say "another Windows installation) onto this Mac, and name that folder here."
            while [ -z "$game" ]; do
                ask "Type (or drag in) the game's folder, the one holding Data, or press Enter to stop:"
                [ -n "$answer" ] || fail "stopped: no game folder given"
                candidate=$(typed_folder "$answer")
                if has_game "$candidate"; then
                    game=$candidate
                else
                    say "No game: $(not_a_game "$candidate")."
                fi
            done
            remember=1
        fi
    fi
fi
# A full path: the program starts in nv-rs's own folder, and a remembered folder must not depend
# on where play.sh was started from.
case $game in
(/*) ;;
(*) game=./$game ;;
esac
# Keep line breaks in the folder name. Strip the sentinel and pwd's own final line break.
game=$(CDPATH='' cd -P -- "$game" && pwd -P && printf x) || fail "could not enter the game's folder"
game=${game%"
x"}
if [ "$remember" = 1 ] && [ -z "${NV_RS_GAME:-}" ]; then
    mkdir -p -- "$own" || fail "could not make nv-rs's own folder $own"
    rm -f -- "$remembered.part"
    printf '%s\n' "$game" >"$remembered.part" && mv -f -- "$remembered.part" "$remembered" ||
        fail "could not remember the game folder in $remembered"
fi
# A package unpacked inside the game's folder: said plainly. Nothing is written there all the same
# (everything nv-rs keeps is in its own folder).
case "$here/" in
("$game"/*) say "Note: nv-rs is in the game's folder ($here). It never writes there, but it is better kept apart: move the nv-rs folder out of $game." ;;
esac

# Installing mods: the text chooser, as the launcher's Mods on Windows (nv-viewer --install-mods):
# into nv-rs's own folder (mod installs), never the game's; then nothing is started.
if [ "$opt_install" = 1 ]; then
    mkdir -p -- "$mods" || fail "could not make the mods folder $mods"
    say "The mods folder: $mods (put a mod's .7z, .zip or .fomod there)"
    "$program" --install-mods "$game" "$own/mod installs" "$mods"
    exit $?
fi

# The saves in Steam's Proton folder (or another Wine prefix): COPIED into nv-rs's own folder on
# the player's typed yes, never moved, never changed there. A save (.fos) and its script
# extender co-save (.nvse) go together. Offered once (a note in nv-rs's own folder says the
# question was asked), and again with --import-saves.
has_own_saves() {
    [ -d "$saves" ] && ls -1 -- "$saves" 2>/dev/null | grep -qi '\.fos$'
}
asked=0
# copy_file FROM TO: FROM copied to TO through TO.part (a link at TO.part removed first, so cp
# never writes through one; mv replaces a link at TO instead of following it).
copy_file() {
    rm -f -- "$2.part" && cp -- "$1" "$2.part" && mv -f -- "$2.part" "$2" && return 0
    rm -f -- "$2.part"
    return 1
}
# put_pair FROM CO TO TO_CO: a save and its co-save (CO empty: none) put as a whole pair or not at
# all, as the launcher's import puts them (crates/nv-launcher saves.rs): both copied beside their
# places first (.part), the old pair moved aside (.old), the co-save moved in, then the save last
# (the file the game lists); on any failure the new files go and the old pair is put back. A
# folder in the way of a .part or .old name stops it (mv would move into the folder).
put_pair() {
    rm -f -- "$3.part" "$4.part" 2>/dev/null
    if [ -d "$3.part" ] || [ -d "$4.part" ] || ! cp -- "$1" "$3.part" ||
        { [ -n "$2" ] && ! cp -- "$2" "$4.part"; }; then
        rm -f -- "$3.part" "$4.part" 2>/dev/null
        return 1
    fi
    aside_co=
    aside=
    if [ -e "$4" ] || [ -L "$4" ]; then
        rm -f -- "$4.old" 2>/dev/null
        if [ -d "$4.old" ] || ! mv -f -- "$4" "$4.old"; then
            rm -f -- "$3.part" "$4.part" 2>/dev/null
            return 1
        fi
        aside_co=1
    fi
    if [ -e "$3" ] || [ -L "$3" ]; then
        rm -f -- "$3.old" 2>/dev/null
        if [ -d "$3.old" ] || ! mv -f -- "$3" "$3.old"; then
            [ -z "$aside_co" ] || mv -f -- "$4.old" "$4" || say "Could not put back $4 (it is at $4.old)."
            rm -f -- "$3.part" "$4.part" 2>/dev/null
            return 1
        fi
        aside=1
    fi
    placed_co=
    if [ -z "$2" ] || { mv -f -- "$4.part" "$4" && placed_co=1; }; then
        if mv -f -- "$3.part" "$3"; then
            rm -f -- "$3.old" "$4.old" 2>/dev/null
            return 0
        fi
    fi
    [ -z "$placed_co" ] || rm -f -- "$4"
    rm -f -- "$3.part" "$4.part" 2>/dev/null
    [ -z "$aside" ] || mv -f -- "$3.old" "$3" || say "Could not put back $3 (it is at $3.old)."
    [ -z "$aside_co" ] || mv -f -- "$4.old" "$4" || say "Could not put back $4 (it is at $4.old)."
    return 1
}
copy_saves() { # FROM-NAME FOLDER
    source=$(child "$2" Saves)
    [ -n "$source" ] && [ -d "$source" ] || return 0
    names=$(ls -1 -- "$source" 2>/dev/null | grep -i '\.fos$' || true)
    total=$(printf '%s' "$names" | grep -c '' || true)
    [ "$total" -gt 0 ] || return 0
    say ""
    say "Your saves from $1: $total in"
    say "  $source"
    say "nv-rs can COPY them (each with its .nvse file when there is one) into its own folder"
    say "($saves). They stay where they are: nothing in that folder is changed."
    can_ask || {
        say "(Not copied: no terminal to ask in. Run ./play.sh --import-saves in a terminal.)"
        return 0
    }
    asked=1
    ask "Type yes to copy them, or press Enter to leave them:"
    typed_yes "$answer" || {
        say "Not copied."
        return 0
    }
    mkdir -p -- "$saves" || fail "could not make $saves"
    copied=0
    kept=0
    # Names one a line (save names have no line breaks).
    while IFS= read -r name <&4; do
        [ -n "$name" ] || continue
        base=${name%.*}
        from=$source/$name
        [ -f "$from" ] || continue
        co=$(child "$source" "$base.nvse")
        [ -z "$co" ] || [ -f "$co" ] || co=''
        to=$saves/$name
        to_co=$saves/$base.nvse
        # The same save already there (and the same co-save, or none on both sides): nothing to do.
        if [ -e "$to" ] && cmp -s -- "$from" "$to"; then
            if { [ -n "$co" ] && cmp -s -- "$co" "$to_co"; } || { [ -z "$co" ] && [ ! -e "$to_co" ]; }; then
                continue
            fi
        fi
        if [ -e "$to" ] || [ -e "$to_co" ]; then
            ask "nv-rs's folder already has a different $name (or its .nvse file). Type yes to replace both with the copy:"
            typed_yes "$answer" || {
                kept=$((kept + 1))
                continue
            }
        fi
        if put_pair "$from" "$co" "$to" "$to_co"; then
            copied=$((copied + 1))
        else
            say "Could not copy $name (nv-rs's own $name, if any, is as it was)."
        fi
    done 4<<EOF
$names
EOF
    say "Copied $copied save(s); kept $kept of nv-rs's own unchanged."
}
if [ "$opt_check" = 0 ] && { [ "$opt_import" = 1 ] || { ! has_own_saves && [ ! -f "$offered" ]; }; }; then
    folders=$(printf '%s\n' "$found" | awk -F '\t' '$1 == "saves" { print $2 "\t" $3 }')
    if [ -n "$folders" ]; then
        while IFS="$tab" read -r from folder <&3; do
            copy_saves "$(decode "$from")" "$(decode "$folder")"
        done 3<<EOF
$folders
EOF
        if [ "$asked" = 1 ]; then
            mkdir -p -- "$(dirname -- "$offered")" && say "Asked $(date)" >"$offered"
        fi
    elif [ "$opt_import" = 1 ]; then
        say "No saves were found in Steam's Proton folder or in Heroic's or Lutris's prefixes."
    fi
fi
# --import-saves (the launcher's Import saves, as Windows' Play.exe --import-saves): the copy
# only; the game is started by a plain ./play.sh (or the launcher's Play).
if [ "$opt_import" = 1 ]; then
    exit 0
fi
if [ "$profile" = mods ] && ! has_own_saves; then
    say "Saves made with mods are kept apart from your other nv-rs saves, in $saves. To copy saves from Steam's Proton folder into them: ./play.sh --mods --import-saves"
fi
if [ "$profile" = manager ] && ! has_own_saves; then
    say "Saves made with your mod manager's mods are kept apart from your other nv-rs saves, in $saves. To copy saves from Steam's Proton folder into them: ./play.sh --mod-manager --import-saves"
fi

# The start: nv-rs's own folders, the program's switches, its output in a log too.
mkdir -p -- "$saves" "$own/logs" "$own/reports" "$own/machine" || fail "could not make nv-rs's folders in $own"
stamp=$(date +%Y-%m-%d_%H-%M-%S)
log=$own/logs/game-$stamp.log
# The play run's variables, as Windows' Play.exe passes them (crates/nv-launcher play/mod.rs): NV_SOUND,
# NV_SAVE_OUT, NV_PREFS_OUT, NV_REPORT_DIR, NV_REPORT_LOG, NV_WGPU_CACHE, NV_D3DX_CACHE and
# NV_SETTINGS. NV_SETTINGS makes the run a play run (host fixes::is_play_run): the play defaults
# then hold (the fixes preset, real threads, the render thread, the borderless window, drawing on
# Vulkan), and Fallout.ini's [nv-rs ...] lines decide over them. The settings file it names may be
# missing. Play.exe's other two, NV_D3D9_ADAPTER and NV_DSOUND_TABLE, name tables made with
# Windows' own functions: off Windows the program makes this machine's answers itself.
NV_SOUND=out
NV_SAVE_OUT=$saves
NV_PREFS_OUT=$documents/FalloutPrefs.ini
NV_REPORT_DIR=$own/reports
NV_REPORT_LOG=$log
NV_WGPU_CACHE=$own/machine/wgpu-cache
NV_D3DX_CACHE=$own/machine/d3dx-cache
export NV_SOUND NV_SAVE_OUT NV_PREFS_OUT NV_REPORT_DIR NV_REPORT_LOG NV_WGPU_CACHE NV_D3DX_CACHE
# Only where the start goes on (x86-64, and Apple silicon: arm64 on macOS; starts_here): elsewhere
# the program stops first with its expected status, and the play settings are not read before that stop.
if starts_here; then
    NV_SETTINGS=$own/settings.ini
    # The launcher's Settings screen keeps a profile's own choices in $own/PROFILE/settings.ini
    # until the game's first start of that profile moves them in (the shared file is moved into
    # the profile played first only): that one, when there is no shared file.
    if [ ! -e "$own/settings.ini" ] && [ -f "$own/$profile/settings.ini" ]; then
        NV_SETTINGS=$own/$profile/settings.ini
    fi
    export NV_SETTINGS
fi
# A mod manager's game (--mod-manager): the game's own Data folder as the manager deployed it
# (Amethyst's links), and the plugin list the manager put in a prefix's local AppData (Amethyst:
# the game's Proton prefix), from the selected CrossOver bottle if it has one, otherwise the
# first the program found (--find's appdata records): a manager in another bottle may start the
# game there, so the game's own bottle need not hold the list. The program
# answers the game's local AppData with it (NV_RS_MANAGER_APPDATA, engine-platform machine_table):
# only read, every file the game writes stays in memory. Its Documents (INIs, saves) are the
# manager profile's in nv-rs's own folder.
if [ "$opt_manager" = 1 ]; then
    appdata=$(bottle_appdata) || appdata=''
    [ -n "$appdata" ] || appdata=$(decode "$(field appdata 2)")
    [ -n "$appdata" ] || fail "your mod manager's plugin list was not found. nv-rs looks for FalloutNV/plugins.txt in the local AppData folder (drive_c/users/<user>/AppData/Local) of the game's CrossOver bottle, Steam's Proton folder for the game, or the Wine prefixes it finds. Deploy your mods in the manager first, or play without --mod-manager"
    NV_RS_MANAGER_APPDATA=$appdata
    export NV_RS_MANAGER_APPDATA
    say "Playing your mod manager's game: its mods in $game, its plugin list $appdata/FalloutNV/plugins.txt (only read)"
fi
cd -- "$own" || fail "could not enter $own"

if [ "$opt_check" = 1 ]; then
    "$program" "$game" --check
    status=$?
    if [ "$status" = "$NOT_PROVIDED_STATUS" ]; then
        say ""
        say "Your game's FalloutNV.exe was checked: it is the version nv-rs needs (1.4.0.525)."
        say "$EXPECTED"
    fi
    exit "$status"
fi

# The newest 10 logs are kept.
ls -1t -- "$own/logs" 2>/dev/null | grep '^game-.*\.log$' | tail -n +10 | while IFS= read -r old; do
    rm -f -- "$own/logs/$old"
done

# Mods: the whole game folder in nv-rs's own folder (modgame): the game's files linked, never
# copied or written, the installed mods (mod installs) and then the "my mods" folder in nv-rs's
# own folder copied over them. The program makes it as Play.exe does on Windows (mod-install's
# overlay).
if [ "$opt_mods" = 1 ]; then
    made=0
    if [ ! -d "$mods" ]; then
        mkdir -p -- "$mods" || fail "could not make the mods folder $mods"
        made=1
    fi
    if [ -f "$here/app/mods READ ME.txt" ] && [ ! -e "$mods/READ ME.txt" ]; then
        copy_file "$here/app/mods READ ME.txt" "$mods/READ ME.txt" || say "Could not put the READ ME in $mods."
    fi
    say "The mods folder: $mods"
    if [ "$made" = 1 ] || [ -z "$(ls -1A -- "$mods" | grep -v '^READ ME' || true)" ]; then
        say "It is empty$([ "$made" = 1 ] && printf ' (just made)'): put a mod's files in it as they would go in the game's Data folder (its .esp or .esm, its .bsa, and folders such as Meshes, Textures or Sound). Its READ ME says more."
    fi
    # A mods folder beside play.sh from an earlier version: said, never used.
    if [ -d "$here/mods" ]; then
        say "Note: the mods folder beside play.sh ($here/mods) is not used any more: move its files to $mods."
    fi
    say "Getting the mods ready..."
    "$program" --build-mods "$game" "$own" "$mods" ||
        fail "the mods could not be made ready (above); your game's folder was not changed"
    game=$own/modgame
fi

say "Starting the game ($game). Log: $log"
status_file=$own/logs/.status
rm -f -- "$status_file"
{
    # The mod manager's game: each script extender plugin that can't load, named once, in the log.
    [ "$opt_manager" = 0 ] || nvse_not_built_in "$game"
    "$program" "$game" 2>&1
    printf '%s\n' "$?" >"$status_file"
} | tee -- "$log"
status=$(cat -- "$status_file" 2>/dev/null || echo 1)
rm -f -- "$status_file"
if [ "$status" = "$NOT_PROVIDED_STATUS" ]; then
    say ""
    say "$EXPECTED"
    say "Everything the program said is in $log"
elif [ "$status" != 0 ]; then
    say ""
    say "nv-rs stopped (status $status). Everything it said is in $log"
    say "Problem reports made with F12 in the game are in $own/reports."
    say "$REPORT"
fi
exit "$status"
