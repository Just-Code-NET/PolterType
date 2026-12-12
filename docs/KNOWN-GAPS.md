# Known gaps (as of v0.42.0)

Things a reader of the docs might reasonably assume work, but don't.
Check here before promising any of them (especially on the website).
**Re-stamp this heading and re-verify every bullet at every release —
`docs/RELEASING.md` step 2 makes that a blocker, not a chore.**

Say which platform a pass actually covered rather than re-stamping
silently: a heading that claims more than was checked is worse than a
stale one, because nobody can tell which bullets it means. It also went
three releases without a stamp (0.14.3 → 0.17.2), which is what the
sentence above exists to prevent.

## What each release pass actually checked

**What the 0.42.0 release pass actually checked (2026-12-12).** The
language catalog, the dictionary download, and one engine fix: an
unfinished word left behind by a click or a window shortcut no longer
costs the first word typed afterwards. Debug builds on the Linux matrix
guest; the test suite, both clippy passes and `cargo deny` on Linux.
**Sixteen sessions** ran the probe set (correction, manual hotkey,
config reload, editing, tray). Every session that differed from the
August baseline was then run with the released 0.41.2 beside this build
(Plasma, Sway, Ubuntu GNOME, Cinnamon, Cinnamon 2D, LXQt, Xfce, MATE,
i3): nothing it passed failed here. The first-word fix was seen live,
failing before and passing after, on Cinnamon X11, LXQt and Xfce (click
and Alt+Tab), Plasma and Ubuntu GNOME (Alt+Tab) and Sway (a Super
chord); the probe for it does not work on Cinnamon 2D, MATE or i3.
Hyprland is not among the guest's sessions and was **not** run. Budgie, labwc and Xfce's Wayland session correct nothing
(no layout backend) and cinnamon-wayland takes no injected key, as
before; `i3-with-shmlog` did not become ready. The download was run end
to end on Cinnamon X11 against a local index signed with a test key:
offline first start, retry, live reload, correction with the fetched
dictionary, a removed one staying removed, and with updates off no
request and the Languages pane instead. **Not** run: Windows, macOS, and
the download from a published release, which exists only once this one
is tagged.

**What the 0.42.0 pass actually checked (2026-11-30).** One feature,
Enter protection (`[engine] enter_guard`). Engine tests against a
claiming backend; and **live on the matrix guest's Cinnamon X11
session**, debug build, by `enter-guard-probe.py`: `ask` (first Enter
held, second sent, a fine word never held), `fix` (word converted in
place, then sent), `off`, and `ask` accepted with `Ctrl+Shift+1`, all
passing — the run found and fixed two bugs the engine tests had not
(the held Enter's grab swallowing the correction's Backspaces, and the
accept chord's own `Ctrl` dismissing the offer). Windows, macOS and
Wayland were **not** run: on Wayland the feature is unavailable by
design and the Settings pane says so. Both clippy passes, the test
suite and `cargo deny` ran on Linux. One bullet was added (under
*Focus, the tooltip and the Settings window*); none changed state.

**What the 0.41.2 pass actually checked (2026-11-30).** One engine
change: a word whose layout stamp moved during the first half-second
after a click, shortcut or focus change is typed again when the
detectors would otherwise keep it. Reproduced and fixed live on Hyprland
with a per-window-layout script (`Super+Q` terminal, `св` typed at once
after it took focus: `сd` before, `cd` after); the unit tests
and both clippy passes ran on Linux, Windows and macOS were not run. One
bullet was added (under *Focus, the tooltip and the Settings window*);
none changed state.

**What the 0.41.1 pass actually checked (2026-11-23).** Dependency
security updates (`rustls`, `webpki-roots`, `rustls-webpki`, `url`, plus
two yanked crates) and `deny.toml` cleanup; no behaviour or UI changes.
`cargo deny check` (default and `--all-features`), `cargo fmt`,
`cargo xtask style`, both clippy passes and `cargo test --workspace` ran
on Linux; Windows and macOS were not run. No bullet below changed state.

**What the 0.40.0 pass actually checked (2026-11-13).** This release
changes the Settings window and nothing that corrects a word. The
window was looked at on Hyprland at 960, 760 and 520 px wide: the
basic view, the Expert switch, a plug-in pane's grouped section list,
its search (including a match that only opens its section) and the
narrow-window picker. Tests and both clippy passes ran on Linux;
Windows and macOS were not run. No bullet below changed state, and
none was re-measured.

**What the 0.39.0 pass actually checked (2026-11-04).** Arabic in a
real session, in the desktop-matrix guest on openbox X11, against xterm
and a GTK text field, read back byte for byte: both directions of a
correction, a word typed with the lam-alef key, a suggestion accepted on
one, the manual hotkey undoing and redoing one, and a selection converted
with the clipboard restored. The tooltip and the Languages pane were
looked at. sway recognises `Arabic` as `ar`, but that rig scrambles
keystrokes with or without Arabic, so nothing else was read from it.
Windows and macOS were compiled, not run: `describe_keymaps` on macOS,
the `ar-*` mapping and `switch_to` change on Windows. The chime on a
converted selection reached the guest's sound card (the PCM ran around the
conversion with the chime on, 69 of 93 polls, and never with it off, 0 of
77). Out-of-dictionary words were measured on about 90,000 Arabic, 74,000
Hebrew and 3,600 out-of-dictionary English words from Wikipedia through the
real detectors. Every other bullet was re-read and not re-measured.

**What the 0.38.2 pass actually checked (2026-10-19).** The accept
chord held past the digit, in the desktop-matrix guest with a debug
build of the release code: `Ctrl+Meta` held 1.5 s typed 0.38.1's
replacement as shortcuts on **KDE Plasma Wayland** (with and without
keyd) and **sway**, and the fix is clean there and on **Cinnamon,
Xfce, LXQt, i3, Openbox and Fluxbox** (X11), with the fast `Ctrl+Shift`
chord clean on all of them too. Ubuntu's GNOME and IceWM fail the
`Meta` chord the same way before and after (entry under the tooltip
keys below); the sessions with no layout backend offer no tooltip. Not
run on Hyprland, Windows or macOS.

**What the 0.38.1 pass actually checked (2026-10-18).** The one fix,
in the desktop-matrix guest with a debug build of the release code:
`hwllo wor`, 3.5 s of reading (past the 2 s idle timeout), then
`Ctrl+Shift+1` came back as `hello wor` on **KDE Plasma Wayland** (foot)
and **Cinnamon X11** (xterm). The same run against 0.38.0 left `hwllo
wor`, which is the report. The five 0.38.0 phases were re-run beside it
and passed on both. Nothing else was re-run; no bullet below moved.

**What the 0.38.0 pass actually checked (2026-10-18).** A suggestion
accepted after typing on, in the desktop-matrix guest with a debug
build of the release code (`suggest-trail-probe.py`), on **KDE Plasma
Wayland** in foot and on **Cinnamon X11** in xterm, each `Ctrl+Shift+1`:
`hwllo world ab`, `hwllo , ab` and `hwllo, ab` came back as `hello
world ab`, `hello , ab` and `hello, ab`, and `hwllo ` as `hello `;
after Enter the chord changed nothing above it. The Settings window
was looked at on Cinnamon. Nothing else was re-run: not the per-user
plug-in install (`--install-plugin`), which has unit tests only, not
Windows or macOS, not GNOME. Every bullet below was read against the
two changes and none of them moved.

**What the 0.37.0 pass actually checked (2026-10-15).** The
suggestion tooltip's new keys, size and place, in the desktop-matrix
guest with a debug build of the release code, and nowhere else. On
**Cinnamon X11** (the reporter's desktop for #77–#81): a word accepted
with `Ctrl+Shift+1` keeps the space before it in a GTK text field and in
xterm; Down + Enter, F1 and Up/Down/Enter replace the word with nothing
reaching the application, and no key stays grabbed after the app
exits; with `Xft.dpi` at 192 the tooltip draws at twice its size by
itself, `scale_percent = 200` doubles it again, and the bottom-centre,
top-right and middle-left cells land exactly where the window's
rectangle puts them. The desktop's scale was raised through its text
scaling factor, which feeds the same `Xft.dpi` as the display's
interface scaling. On **KDE Plasma Wayland**: the GTK field keeps the
space; F-keys and arrows are left to the application and nothing is
replaced; xterm ends one Backspace short, as the entry below says. The
merged Settings pane was looked at on Hyprland. **Windows and macOS
were not run** — their key-claiming code is compiled by CI alone — and
neither were GNOME Wayland or a real 5120×2160 screen.

**What the 0.36.5 pass actually checked (2026-10-07).** On **Hyprland**
on this machine, and nowhere else. Idle memory of a debug build with
two layouts, read from `/proc`: 127 MB of the app's own memory before
the font-library change, 24 MB after; five dictionary reloads in a row
added 36 kB where each used to add about 83 MB. The tooltip was
rendered before and after and compared: it differs only in glyph
antialiasing. **macOS was not run**: the Accessibility check of #76 is
compiled by CI and by nobody's Mac, and the memory figures are Linux
figures — the reporter's 260 MB on macOS has not been re-measured. The
held-Backspace change is covered by the engine's tests; this pass did
not re-run it by hand. Nothing else below was re-measured.

**What the 0.36.4 pass actually checked (2026-09-30).** On **KDE
Plasma 6 Wayland** in the desktop-matrix guest, with the key gate
holding (keyd stopped, so nothing proxies our emitter), and nowhere
else — issue #74's sequence, filed from Hyprland.

A wrong-layout word closed by a space held like a finger, then one more
space tap: 0.36.3 kept both spaces in 8 of 8 rounds with a 30 ms tap,
1 of 8 with a 150 ms press, 0 of 8 with 300 ms; this build, 8 of 8 in
all three. The failure is libinput's, so every Wayland compositor is
exposed the same way, but **Hyprland — the reporter's — was not
re-run**: this machine runs keyd, which proxies our emitter and turns
the gate off, so the bug cannot happen here at all. Nor was
input-remapper, the reporter's remapper.

Issue #72 was re-run against 0.36.3 on the same session: an
`Alt+Tab` between two windows, a second's pause, a word and the hotkey
converted 24 of 24 across Electron (native Wayland and XWayland), an
XWayland terminal and far2l's terminal mode, with keyd proxying the
keyboard. On 2026-10-06 the same test on 0.36.4 added a Qt 6 window
(kwrite, the toolkit Telegram Desktop uses) paired with Electron and
with a terminal, with and without keyd: 36 of 36. The issue is closed
as not reproducible, the reporter never sent a log. What the reporter
has and this did not — InputActions, Telegram itself, far2l's GUI
backend — is unmeasured. Nothing else below was re-measured.

**What the 0.36.3 pass actually checked (2026-09-25).** On **KDE
Plasma 6 Wayland** in the desktop-matrix guest, and nothing else — the
sequence issue #72 turned out to be.

With KWin keeping a layout per window, two terminals, and `Alt+Tab`
between them followed by a word 50, 150 or 300 ms later: the new
window's layout lands about 70 ms after `Alt` comes up, and a word
begun before that was filed under the old window's. Eight rounds per
delay, the manual hotkey and the automatic pass run separately. 0.36.2
converted 19 of 24 by hotkey and corrected 21 of 24 on its own, every
miss at 50 or 150 ms; this build, 24 of 24 in both. With KDE's default,
one layout for everything, 0.36.2 already converted 20 of 20 — the bug
needs a layout that changes with the window. A pasted image (the first
form of the report) was run on the same session before the cause was
known and converted every time, which is consistent: `wl-copy` into a
terminal opens no new window.

Not measured: the reporter's own stack (keyd, InputActions, Telegram,
far2l) — they saw it fail more often than not, so their compositor is
slower to apply the layout than the guest's, and the half-second window
is a margin chosen for that rather than a measured bound. A word typed
entirely inside the compositor's delay and not touched again for half
a second keeps the old window's layout. Hyprland with a per-window
layout script — this machine's own set-up — has the same shape and was
not re-run. Nothing else below was re-measured.

**What the 0.36.2 pass actually checked (2026-09-19).** The Linux
tray's fallback path on **Hyprland/Wayland**, this machine, and nothing
else — the one sequence issue #73 is about.

An inert instance (scratch XDG directories, paused, updater off) was
started on a private D-Bus session with no StatusNotifierItem host on
it, so the tray library fell back to a `GtkStatusIcon`; a stub host was
then brought up, which is what frees that icon; the tooltip text was
then changed a dozen times by flipping `ui_language`. The 0.36.1 build
segfaults on the sixth change, with the reported backtrace frame for
frame. The same run against this build survives and logs the stale
handler being dropped once. A C program making the same library calls
gives the same before/after, which is where the mechanism was read.

Not measured: whether the fallback icon is of any use on Wayland in the
first place (it is created defective there — GTK logs
`gtk_widget_get_scale_factor: GTK_IS_WIDGET failed` the moment it
appears — and PolterType does not change that), and the X11 XEmbed
tray, where the same fallback is the real thing and the crash sequence
should be identical. Nothing else below was re-measured.

**What the 0.36.1 pass actually checked (2026-09-17).** On
**Hyprland/Wayland with keyd**, this machine, and nowhere else — a
single path, the one issue #72 is about.

A 1×1 PNG was put on the clipboard, pasted into a text editor (which
inserts nothing, the report's own situation), a word typed 472 ms
later, and the manual switch hotkey pressed. The word converted, and
the log shows the paste window still declining the automatic pass. The
engine's own harness covers the before/after: the hotkey emits nothing
inside the window on 0.36.0 and converts on 0.36.1.

Not re-measured this release: every other row below. The report came
from **Debian 13 KDE Wayland**, which was not re-tested — the change is
in the engine's word bookkeeping and touches no per-desktop code, but
that is reasoning, not a measurement.

**What the 0.36.0 pass actually checked (2026-09-10).** On
**Hyprland/Wayland with keyd**, this machine, and nowhere else.

The manual switch, timed from outside the app. The latency was read
off PolterType's own emitted key events — through keyd's virtual
keyboard, which is where they surface, since keyd holds our emitter
exclusively — using the kernel's timestamps, so the numbers do not
depend on any log line and the same measurement runs against an
unpatched binary. A six-letter word, `hold_keys = false`, from the
trigger key rising to the first emitted key and to the last:

| build | first key | whole burst |
|---|---|---|
| 0.35.0, `normal` | 172 ms | 320 ms |
| 0.36.0, `normal` | 70 ms | 217 ms |
| 0.36.0, `fast` | 40 ms | 144 ms |
| 0.36.0, `instant` | 25 ms | 82 ms |

The app's own new timing line agrees and says where the rest goes: at
`normal`, 1 ms switching, 60 ms waiting for the key stream to settle,
**0 ms** verifying (80 ms before this release), 184 ms emitting.

The gear changing without a restart, verified the way a user would hit
it: `replay_speed` was rewritten in `config.toml` under a running app,
which logged `config.toml changed on disk; applying it`, and the next
measurement moved to the new numbers with no restart in between.

The tray tooltip's two fields, read where a panel reads them: with
waybar as the StatusNotifierHost and libayatana-appindicator 0.6.0
installed, the item's `ToolTip` property is
`"" 0 "PolterType" "uk-UA"` — the name in the title, the state in the
description. That is issue #59's follow-up closed by reading the
property rather than by looking at a rendered tooltip.

What this pass did **not** check: **KDE Plasma Wayland**, which is
where issue #71 was reported. The changed code is desktop-independent
— the 80 ms belonged to a backend answering "cannot tell", which KDE's
does — but the reporter's own total also contains KDE's D-Bus switch
cost and an InputActions + keyd stack that may hold a modifier release
longer than this machine does. That last case is now visible in a
debug log rather than inferred. MATE was not re-run either; that its
protection survives is covered by a unit test counting the readings,
not by a live session. Windows and macOS never ran this build: the
pacing half of `replay_speed` does nothing on either by construction,
while the settle half applies everywhere and was measured only here.
The tooltip split was not seen rendered on Plasma. No other bullet
below was re-measured — read them as the 0.35.0 pass left them.

**What the 0.35.0 pass actually checked (2026-09-09).** On **Cinnamon
X11** in the desktop-matrix guest, and on `ubuntu:24.04` — the release
runner's own image — for the packaging half.

The popup on two monitors, live. VirtualBox will not light a second
virtual head here, but RandR lets a *monitor* be declared over part of
the screen, and a declared monitor is exactly what `GetMonitors`
returns, which is all this code reads. With the guest's 1280×800 screen
split into two 640-wide monitors, the tooltip mapped at x=220 with a
width of 200 — wholly inside the left one. Centred in the root, which
is what every release before this did, it would have started at 540 and
been drawn across the seam at 640. That is issue #70 reproduced and
fixed on a live server; the test that does it lives in the popup crate,
`#[ignore]`d with the `xrandr --setmonitor` lines in its doc comment.
The caret and focused-window anchors are covered by unit tests against
the reporter's own geometry (1920×1080+0+120 beside 1920×1200+1920+0)
and were **not** run against a server.

The tray tooltip end to end, twice in one session (issue #59). Against
the guest's own libayatana-appindicator **0.5.94** — the version Debian
13 ships and the AppImage has been bundling — the app logs "tray
library has no tooltip API" and the item's `ToolTip` property cannot be
read at all. Against **0.6.0 built exactly as `build-appimage.sh` now
builds it**, the same property reads `PolterType — ru-RU`. The library
build was also run on the runner's image, where the system copy exports
zero tooltip symbols and the built one exports seven.

The replay pacing, measured rather than argued (issue #67). Seven
backspaces and seven keys through a real uinput device in the guest:
**152 ms** at `normal`, **100 ms** at `fast`, **77 ms** at `instant`.
The first two match the constants almost exactly; the third does not —
with the pacing gone, what is left is the boundary guards, which should
be ~44 ms and measured 77, so read the guest's timers as coarse and the
instant figure as an upper bound. The measurement is a `#[ignore]`d
test, so it can be repeated on real hardware.

What this pass did **not** check: the AppImage itself, on any machine —
the packaging change is verified by the library build and the property
read above, plus the build script's own two assertions, not by
installing a built AppImage on Debian 13. Windows and macOS never ran
this build; `replay_speed` does nothing on either by construction. No
other bullet below was re-measured — read them as the 0.34.x passes
left them.

**What the 0.34.1 pass actually checked (2026-09-08).** Bug-fix-only
release — two fixes from contributor PRs. The selection-direction fix
(#68) is platform-neutral (`poltertype-core` only), verified by three
regression tests and the full 407-test suite. The Windows modifier
snapshot fix (#69) was measured by the contributor on Windows Server 2025
over RDP: manual switches that previously stalled 1.5–5 s now take
0.13–0.26 s, and selection conversion works on the first press. No gaps
were added or closed; every existing bullet re-verified against the
current code.

**What the 0.34.0 pass actually checked (2026-09-07).** On **Cinnamon
X11**, in the desktop-matrix guest — which is where the X11 listener
rewritten in 0.33.2 could finally be run at all. The full sweep passes:
a word typed under the wrong layout arrives corrected *in the
application*, the manual hotkey undoes it and puts it back, the pause
chord fires, the layout normalises. The same session measured that
listener idling at **0.05 % of a core**, which is the figure 0.33.2
claimed on the evdev side and could not test here.

On that session, two more: the manual hotkey pressed after
`Ctrl+Shift+←` performs no correction, while the same hotkey after
`Ctrl+S` still does (issue #65); and the AT-SPI caret watcher's thread
is present with `caret_anchor = true`, absent with it `false`, and
absent again with the tooltip itself switched off (issue #66).

**Not checked: Telegram's banner.** Cinnamon raises
`org.a11y.Status.IsEnabled` for its own reasons before PolterType
starts, so on that desktop the flag cannot be attributed to us either
way. What was verified is the cause — that PolterType no longer joins
the accessibility bus when nothing wants a caret. The symptom itself
rests on the reporter's account.

**What the 0.33.2 pass actually checked (2026-09-07).** The idle cost
of the input loop, on **Linux/Wayland** (Hyprland, evdev) on the
development laptop, measured on the shipped 0.33.1 AppImage and on this
build with the engine paused and nothing typed: 0.55 % of a core and
502 context switches a second before, 0.05 % and 38 after, all of it in
the `poltertype-input` thread both times. Corrections were then checked
live in both directions on the new build — `yjdbyf` → `новина` with the
layout switched to uk-UA, then the `hello` keys back to en-US — because
a loop that waits instead of spinning is only cheaper if it still
delivers every keystroke. **Not checked on X11**, whose loop changed the
same way and is covered by nothing but its unit tests here: this machine
has no X session. The key gate's own wake path is unit-tested rather
than exercised, because keyd proxies our emitter on this machine and the
gate turns itself off.

**What the 0.33.1 pass actually checked (2026-09-07): nothing new,
because nothing changed.** That release carries no change to the
program — it exists so the tag points at a tree that passes the
project's own lint. Every bullet below stands exactly as the 0.33.0
pass left it, and the stamp above moved only so the heading is not
claiming to describe an older release than the one shipping.

**What the 0.33.0 pass actually checked (2026-09-07).** The Commands
pane's three greyed examples, on **Hyprland/Wayland** on the
development laptop: with the interface in Ukrainian all three drew out
of `uk.toml` — including the path one, whose backslashes survive TOML
escaping — and the same build asked for English drew the English. The
four shipped catalogs are 279 keys each and a test now fails the build
when they stop agreeing on which keys they carry.

**A guide in another language has never been opened, because none
exists.** The mechanism added for issue #61 is covered by tests,
including one that writes a catalog to disk, loads it and reads the
address that comes out — but no `PERMISSIONS.<lang>.md` has been
written, so nothing has yet followed that address to a real page on
GitHub. What ships is the way to add one, not a translated guide.

What this pass did **not** check: the macOS and Windows panes, the
tray, and anything the 0.32.1 and 0.32.0 passes covered — read those
below as they left them.

**What the 0.32.1 pass actually checked (2026-09-06).** The Setup
pane's own rows — until this release the one part of the window no
catalog could reach. On **Hyprland/Wayland** on the development
laptop, with the interface in Ukrainian: both Linux steps drew their
title, their explanation and their button out of `uk.toml`, and the
same build asked for English drew them in English, unchanged from
0.32.0. The four shipped catalogs were re-checked the
way the 0.31.0 pass checked them — 273 keys each now, none missing,
every `{}` count matching the English at the call site.

What this pass did **not** check: the macOS and Windows rows. Their
text moved the same way and CI compiles it on those runners, but
neither pane was drawn on either OS, and on Linux the compiler does
not even read those modules. The tray was not re-measured either —
read every bullet below as the 0.32.0 and 0.31.0 passes left them.

**What the 0.32.0 pass actually checked (2026-09-05).** The tray — on
**KDE Plasma Wayland** and **Cinnamon X11** in the matrix guest, and on
**Hyprland/Wayland** on the development laptop, against a build made in
each place. The indicator is PolterType's own on Linux from this
release, so the pass is about the tray and nothing else.

The tooltip end to end, where the library allows one at all: with
libayatana-appindicator 0.6.0 on the loader path, hovering the icon in
Plasma drew **"PolterType — en-US"** beside the highlighted badge —
photographed with KDE's own grabber, because the VirtualBox framebuffer
composites a click but not a tooltip surface, and both the icon's
tooltip and the panel clock's were invisible to it. Against Ubuntu's
own 0.5.94 the same run drew nothing and logged the missing symbol,
which is the honest state of the AppImage today; see the Linux bullet
under "Loose ends".

The menu underneath was re-measured on both guest sessions, since it
now reaches the panel through an indicator we create: `tray-probe.py`
walked the missed-word submenu off the item's own dbusmenu — empty
state, an offer deferred, the word present afterwards — with no errors,
on Plasma Wayland against each library version and on Cinnamon X11.

The item's own properties were read back off D-Bus in all three
sessions: id `poltertype`, title `PolterType`, an icon path that
changes on every redraw, and a `ToolTip` carrying the same sentence the
other two platforms have shown all along — the property that was empty
in every release before this one.

What this pass did **not** check: everything else. Windows and macOS
never ran this build, and their tray is still `tray-icon`'s, untouched
by any of it. No bullet below was re-measured — read them as the 0.31.0
and 0.30.0 passes left them.

**What the 0.31.0 pass actually checked (2026-09-04).** The interface
language, on **Hyprland/Wayland** on the development laptop, against a
debug build in a config directory of its own. Picking French in
Settings redrew the whole window with no save and no reopening; after
Save, the tray menu — read back entry by entry from the same dbusmenu
a panel draws — had gone from Ukrainian to French in the process that
was already running, down to the submenu's empty row. The four shipped
catalogs were checked mechanically as well: 249 keys each, none
missing, extra or empty, and every `{}` count matching the English at
the call site.

What this pass did **not** check: everything else. No bullet below was
re-measured — read them as the 0.30.0 pass left them — and no other
desktop, no Windows and no macOS ran this build at all. The relabel
reaches them through `tray-icon`'s own `set_text`, the same call the
pause entry has used on every platform all along, so elsewhere it is
reasoned rather than measured.

**What the 0.30.0 pass actually checked (2026-09-02).** Three reports
that all name the same session, so the pass was run on that session:
**Cinnamon X11**, in the matrix guest, against the built binary.

Selection conversion (#51) end to end, with the **default**
`Ctrl+Shift+Backspace` rather than a modifier-only stand-in — which
matters, because on X11 that is a real `XGrabKey` and the grab is half
of what was broken. Two words of wrong-layout text in a Pluma
document, selected, the hotkey pressed: the document came back
converted, the log said `selection converted from=en-US to=ru-RU`, and
the marker that was on the clipboard beforehand was there again
afterwards — read while the app was still running, since an
owner-served clipboard empties when its owner dies and reading after
the teardown measures the teardown.

The manual hotkey after a caret move (#56, #57), in the same session,
each phase measured against a reference line: an arrow key then a
word, and a pointer button then a word, both converted the word that
followed, and the log carried no refusal at all.

What this pass did **not** check: every other session. The two engine
fixes are session-independent in a way the clipboard is not — they are
about what the buffer does with a nav key or a click, and both
triggers arrive through the listener, which is per-session code. Read
them as measured on X11 and reasoned elsewhere. The macOS half of this
release (#42, #55) was measured by its contributor on an M1 Pro and by
nobody here; there is still no Mac on this team.

**What the 0.29.0 pass actually checked (2026-08-30).** Two reports,
one of them a photograph — so the check is a photograph too, taken on
**KDE Plasma Wayland**, the session both were filed from.

The tray icon (#54) was run in the guest at both styles and the panel
photographed each time: `color` is the green `EN` tile it has always
been, now crisp; `mono` is two flat letters with nothing behind them,
sitting in the row with the volume, brightness and display icons and
no longer the one object with a background. The frame is off the
VirtualBox framebuffer, which this file elsewhere warns against for
window contents — two frames ten seconds apart were compared, and the
panel clock read the minute the app was running.

Its **polarity is a guess**: the letters are drawn light or dark from
the *desktop's* dark/light preference, sampled once at startup, and a
panel is free to use neither. The halo around each letter is what makes
a wrong guess cost contrast instead of the icon, and a desktop whose
theme flips mid-session keeps the old polarity until PolterType is
restarted. Windows and macOS were not photographed: the change is the
buffer handed to `tray-icon`, and both take the same one.

**"Settings…" while the window is open does nothing, and does not raise
it** (#53). The window is a separate process; raising one process's
window from another is not something a Wayland session offers, and
there is no IPC between the two to ask it to raise itself. So a window
that is open but buried answers a click with silence. The duplicate
windows it replaces were worse — each had its own copy of the settings
and the last one saved won — but this is not the whole of what a user
expects from the menu item.

**What the 0.28.0 pass actually checked (2026-08-30).** One report
(#52): `№` could not be switched, because a symbol is not a word.
Measured in the guest on **Cinnamon X11** with
`separator-switch-probe.py`, again on the default
`Ctrl+Shift+Backspace`, each line read against a reference line of the
same keys ended with Enter.

| what was typed | what the hotkey did |
|---|---|
| `Shift+3` alone | switched it to the other layout's character |
| a word, a pause, then `Shift+3` | switched the separator, and left the word behind it alone |
| a word and two spaces | nothing — a space is every layout's space |

That middle row is a bug the probe found rather than one the report
named: the stash outlives an idle abandon by design, the buffer's own
copy of the word does not, and the hotkey used to splice seven
characters from a caret that was one further right — `привет №` came
back as `пghbdtn `. Fixed in the same release.

**What is still not switchable this way:** anything more than the one
character left of the caret; `Enter` and `Tab`, whose replay would
submit the line or move focus; and a separator whose two renderings
agree. **Not measured on the reporter's own desktop** — KDE Wayland
with keyd and InputActions — because what this changes is the engine's
own model rather than anything a compositor answers, and the one
desktop-shaped part of it (the grab that delivers the chord) was
already measured for #51.

**What the 0.27.0 pass actually checked (2026-08-30).** One report
(#51), asking for a manual-only conversion mode and saying the pause is
not one — that pausing auto-switch leaves the manual hotkey with
nothing to convert. Nothing in the correction path was changed, so what
this pass owed was a measurement of the claim rather than of a fix.

Measured in the guest on **Cinnamon X11**, the session the report came
from, with `manual-mode-probe.py` — and with the **default**
`Ctrl+Shift+Backspace`, not the modifier-only chord the other probes
bind, because the default is what a reporter has, and it is the one
chord an OS grab owns whose key the engine would otherwise read as a
word-delete.
Every measured line is read against a reference line of the same word
ended with Enter.

| the run | what converted |
|---|---|
| auto-switch on | the boundary converted it; the chord then put it back |
| `paused = true` in `config.toml` | the chord converted a finished word, an unfinished one, and the second word of a line |
| paused at runtime by `Ctrl+Shift+Space` | the same three, and nothing converted on its own |

So the mode already existed and worked here; what was missing was a
name for it, which is what 0.27.0 adds to the General pane. **The report
is not reproduced, and that is a reading with a limit**: one desktop,
one distribution, a stock configuration and a chord the app succeeded in
grabbing. A chord some other application already owns is registered by
nobody, and PolterType says so only in its log — that gap is real and
open, listed under hotkeys below.

**What the 0.26.0 pass actually checked (2026-08-30).** Two reports,
each about something on a screen, so each was checked by looking at
one. Nothing in the correction path moved, and the 0.25.3 desktop
sweep stands.

The Settings window (#49) was shot on this machine before and after the
change: the mark in the sidebar drew as a fragment and the larger one on
the About card drew not at all, and both draw whole now. That is the
only way this class of bug is visible at all — the fault is in the
renderer, and the full test suite passed through all four releases that
shipped it.

**And the 0.23.0 entry below is wrong.** It says the mark "rendered
whole" after the iced 0.14 migration; the drawing code has not been
touched since, and the *published* 0.23.0 AppImage, run in the guest for
this pass, draws the same fragment. The photograph that pass rested on
was misread. Which is the argument for shooting the window at every
release rather than at the one where it changed — now step 1 of
`RELEASING.md`. Windows and macOS were not opened: they compile the same
renderer and the same widget, and the mark now arrives by the same
rasteriser that already draws the window icon on all three.

The tray icon (#50) was measured in the guest on **Cinnamon X11** — the
desktop it was asked from — with `tray-visibility-probe.py`, which asks
two questions per value and does not conflate them: what the app told
the desktop, read off its own `org.kde.StatusNotifierItem`, and what the
desktop did about it, read off a screenshot of the session.

| `[general] tray_icon` | item `Status` | what the panel drew |
|---|---|---|
| `color` | Active | the green `EN` badge |
| `mono` | Active | the same `EN`, slate |
| `hidden` | Passive | nothing; the panel closed the gap |

And the way back was measured too, because with the icon hidden there is
no menu to undo it from: an app started `hidden` and then pointed at
`tray_icon = "color"` by an edit to `config.toml` went Active and
reappeared in the panel without being restarted.

**`flag` was checked as pixels, not in a panel.** It adds a fourth
value and no new mechanism — the same `set_icon` with the same 64×64
RGBA buffer the two rows above were measured through — so what was
verified is the drawing: every flag in the table rendered, box-filtered
down to the 16 pixels a panel shows, and read on a dark and a light
panel colour. No session in the guest has been photographed wearing
one. Two honest limits inside that: **thirty-nine countries have a
drawing** and everything else — including every layout id Windows and
macOS cannot resolve to a locale — falls back to the lettered `color`
badge; and the flags that *are* drawn are simplifications, so the
United States has twenty stars and Portugal's armillary sphere is three
rings. Countries whose flags differ only by an emblem this size cannot
carry (Slovakia, Slovenia, Serbia, Croatia, Mexico) are left to the
letters on purpose.

**`hidden` is a request, not a guarantee, and only Cinnamon has
answered it.** `Passive` is what the StatusNotifier spec offers, and a
host may draw a passive item anyway. Windows and macOS hide the icon
through their own APIs and were not checked; the other fifteen sessions
in the guest were not either — this row is about a desktop's own policy,
so a sweep would measure fifteen policies nobody asked about.

**What the 0.25.5 pass actually checked (2026-08-30).** One report, and
only one desktop here can even have it: KDE Plasma Wayland, which is
where it was reported from. `ksycoca` is the only on-disk menu cache among the sessions this
guest offers — GTK and Qt-without-Plasma read a `.desktop` entry per
process and cannot go stale this way — so a sixteen-session sweep would
be fifteen rows of "not applicable".

Measured with `menu-probe.sh`, which asks the *desktop* what it would
launch rather than reading the file, and never refreshes anything: an
entry the session has already indexed, then the AppImage replaced by a
differently-named one, then two minutes of watching. Both builds, same
session, same hour:

| build | `applications/` mtime | what the menu would launch |
|---|---|---|
| 0.25.4, entry rewritten in place | unchanged | the old path, still, after 120 s |
| 0.25.5, entry renamed into place | moves | the new path, within 5 s |

The rest of the release is a rename where there was a write, so nothing
in the correction path moved and the 0.25.3 desktop sweep stands. The
property the fix rests on — that replacing the file, rather than its
contents, is what a menu cache can see — is a unit test now, and that
one runs on every platform CI builds.

**What the 0.25.4 pass actually checked (2026-08-29).** One report on
0.25.3, and no desktop dimension to it: whether the force-switch plays a
sound is decided in `poltertype-core` before any backend is involved,
and the guest has no audio device to hear it with. So the reading is a
unit test rather than a sweep — but a new kind of one. The engine's test
audio player used to drop every command on the floor, so sound was the
one thing nothing in this repository asserted on, and that is exactly
how a hardcoded `play_sound: true` sat in the manual-switch path since
the gesture existed (#47). The player now hands its receiver back and
the test reads both directions: chime off means silence, chime on means
one `Correct`.

The 0.25.3 desktop sweep stands unchanged — nothing in this release
touches the correction path itself.

**What the 0.25.3 pass actually checked (2026-08-29).** The one thing
this release changes, on every session the guest offers, plus a re-run
of the three the 0.25.2 pass covered. `edit-probe.py` clears a line —
once with `Ctrl+Backspace`, once with `Ctrl+A` and a plain Backspace —
and then asks both the force-switch and the automatic pass for the word
typed straight afterwards.

Each phase is measured against its own **reference line**: the same word
typed and closed with Enter, which is a submission boundary and so
switches nothing and corrects nothing. The measured line then has to
come back as something else. The first version of this probe counted
switches instead and expected an even number to land back where it
started — and one correction abandoned because the chord still looked
held, which is 0.25.1 behaviour and not a fault, shifted every line
after it and reported GNOME as broken while the app's own log carried
no refusal at all. The last two columns exist so that those two can
never be read as each other again: `refusals` counts the decline this
release is about, `applied/tried` shows a correction that started and
stood down.

| session          | corrects at all | chord | after Ctrl+Backspace | after Ctrl+A + BS | auto after the delete | refusals | applied/tried |
|------------------|-----------------|-------|----------------------|-------------------|-----------------------|----------|---------------|
| budgie-desktop   | **no**          | n/a   | n/a                  | n/a               | n/a                   | 0        | 0/0           |
| cinnamon         | yes             | yes   | yes                  | yes               | yes                   | 0        | 3/3           |
| cinnamon-wayland | **no**          | n/a   | n/a                  | n/a               | n/a                   | 0        | 0/0           |
| cinnamon2d       | yes             | yes   | yes                  | yes               | yes                   | 0        | 3/3           |
| fluxbox          | yes             | yes   | yes                  | yes               | yes                   | 0        | 3/3           |
| i3               | yes             | yes   | yes                  | yes               | yes                   | 0        | 3/3           |
| icewm-session    | yes             | yes   | yes                  | yes               | yes                   | 0        | 3/3           |
| labwc            | **no**          | n/a   | n/a                  | n/a               | n/a                   | 0        | 0/0           |
| lxqt             | yes             | yes   | yes                  | yes               | yes                   | 0        | 3/3           |
| mate             | **no**          | n/a   | n/a                  | n/a               | n/a                   | 0        | 0/0           |
| openbox          | yes             | yes   | yes                  | yes               | yes                   | 0        | 3/3           |
| plasma           | yes             | yes   | yes                  | yes               | yes                   | 0        | 3/3           |
| sway             | yes             | yes   | yes                  | yes               | yes                   | 0        | 3/3           |
| ubuntu           | yes             | yes   | yes                  | yes               | yes                   | 0        | 3/3           |
| xfce             | yes             | yes   | yes                  | yes               | yes                   | 0        | 3/3           |
| xfce-wayland     | **no**          | n/a   | n/a                  | n/a               | n/a                   | 0        | 0/0           |

Eleven of sixteen sessions can be read at all, and all eleven are green
in every column: no refusal anywhere in the sweep, and every correction
the gesture started also finished. KDE Plasma Wayland, which is where
#44 was reported from, is one of them.

The five that cannot be read are the rows this matrix has always called
unmeasurable, and none of them are about this release. Budgie, labwc and
Xfce's Wayland session have no layout backend, so nothing is ever
corrected and "the gesture answered" and "nothing happened" put the same
bytes in the terminal. cinnamon-wayland delivers no injected key to the
application at all. **MATE** is the interesting one: the X11 backend
stands down there by design — that desktop's settings daemon owns the
xkb group and its state does not track what the keyboard produces, so a
correction would delete a word and retype it unchanged — and pinning the
gsettings backend instead gets four gestures that start a correction and
stand down, with no refusal logged. Its row read `no` at 0.25.1 for the
same reason.

`config-probe.py` re-ran unchanged and every session that delivers our
injected keys is green on all six of its columns — the chord bound, the
old one retired, the new one live, pause written, read back at startup,
and resumed — with cinnamon-wayland the only `n/a`, for the reason
above. `tray-probe.py` likewise: every session with a StatusNotifier
host that lists our item shows the missed-word submenu holding the word.
It now reads the submenu's own **label** off D-Bus as well, because
naming the dictionary there is the other half of what this release does
for #38; on KDE Plasma Wayland it comes back as `Add a missed word to
the dictionary…`, which is the string the app was built with.

**What the 0.25.2 pass actually checked (2026-08-29).** Two settings
that only exist between a file and a running app, so neither can be
read off a screen. `config-probe.py` rewrites `config.toml` under a
running app and then presses the new chord and the old one; it also
quits the app and starts it again to see whether the pause state came
back. `tray-probe.py` reads the missed-word submenu off the tray's own
`com.canonical.dbusmenu` — the rows the desktop is holding, not the
ones we think we sent.

| session | display | chord bound | old chord dead | new chord live | pause written | starts paused | resumes | missed-word row |
|---|---|---|---|---|---|---|---|---|
| budgie-desktop | wayland | yes | yes | yes | yes | yes | yes | n/a |
| cinnamon | x11 | yes | yes | yes | yes | yes | yes | yes |
| cinnamon-wayland | wayland | **n/a** | n/a | n/a | n/a | n/a | n/a | n/a |
| cinnamon2d | x11 | yes | yes | yes | yes | yes | yes | yes |
| fluxbox | x11 | yes | yes | yes | yes | yes | yes | n/a |
| i3 | x11 | yes | yes | yes | yes | yes | yes | n/a |
| icewm-session | x11 | yes | yes | yes | yes | yes | yes | n/a |
| labwc | wayland | **n/a** | n/a | n/a | n/a | n/a | n/a | n/a |
| lxqt | x11 | yes | yes | yes | yes | yes | yes | yes |
| mate | x11 | yes | yes | yes | yes | yes | yes | n/a |
| openbox | x11 | yes | yes | yes | yes | yes | yes | n/a |
| plasma | wayland | yes | yes | yes | yes | yes | yes | yes |
| sway | wayland | yes | yes | yes | yes | yes | yes | n/a |
| ubuntu | wayland | yes | yes | yes | yes | yes | yes | yes |
| xfce | x11 | yes | yes | yes | yes | yes | yes | yes |
| xfce-wayland | wayland | yes | yes | yes | yes | yes | yes | n/a |

Fourteen of sixteen green in every column. The two that are not are
cinnamon-wayland and labwc, where no injected key reaches the app at
all — the same two rows the correction table calls unmeasurable, for
the same reason. `n/a` in the last column is a session with no
StatusNotifier host, or one whose watcher never registered our item
(Budgie and Xfce's Wayland session both have a watcher and neither
lists us); the row measures nothing there rather than failing. The
missed word itself was seen arriving in the tray on KDE Plasma
Wayland, which is where #38 was reported.

The X11 rows are the load-bearing ones for the rebind: there a chord is
an OS-level grab, so changing it means releasing one grab and taking
another, and that is the half that can fail quietly.

**The first sweep's rows for this probe were wrong, and the app was
not what changed.** The probe waited a fixed eight seconds after
starting the app — but the config watcher is started with the event
loop, and building that loop initialises GTK, which on a session with
no tray host takes tens of seconds. So the file was rewritten before
anything was watching it, and sway read as a rebind that never took.
It now waits for the app to say it is up, and keeps one virtual
keyboard across the restart rather than making a second one the app has
to rescan for. Same binary, same commit: plasma, sway, budgie, mate and
xfce-wayland all went from failing to green.

The correction matrix itself is unchanged from 0.25.1 — every session
with a layout backend corrects, `Shift+Shift` puts the word back, all
three 0.22.0 phases pass, and no control character reached any
application anywhere in the sweep. GNOME needed a second run of the
hotkey probe: the first left two of six lines corrected-but-not-undone,
the second was clean in all six. That is the gnome-settings-daemon
layout-revert race already recorded for 0.25.1, not a change in this
release.

**What the 0.25.1 pass actually checked (2026-08-29).** The
force-switch hotkey again, in every shape the guest can produce, on
every session the display manager offers — because the release is two
fixes to the previous release's fix and neither was caught by a test.

The probe now drives six lines instead of two: the chord tapped, held
~1 s, held ~3 s, tapped again, held ~6 s — past the wait — and tapped
once more. The last two are what #44 turned out to need. It also counts
**control characters** in the capture, which is the only reading that
separates "nothing was typed" from "something illegible was": a burst
that goes out under a held Ctrl arrives as `^H` and the control code of
every letter, and `read_lines` strips escape sequences and applies
erases, so it renders that as a plausible-looking word.

| session        | corrects at all | tap | held ~1 s (#39) | held ~3 s (#44) | pressed after (#44) | held past the wait | pressed after that | Caps Lock (#41) | stray control bytes |
|----------------|-----------------|-----|-----------------|-----------------|---------------------|--------------------|--------------------|-----------------|---------------------|
| budgie-desktop | **no**          | n/a | n/a             | n/a             | n/a                 | n/a                | n/a                | n/a             | 0                   |
| cinnamon       | yes             | yes | yes             | yes             | yes                 | yes                | yes                | yes             | 0                   |
| cinnamon2d     | yes             | yes | yes             | yes             | yes                 | yes                | yes                | yes             | 0                   |
| fluxbox        | yes             | yes | yes             | yes             | yes                 | yes                | yes                | yes             | 0                   |
| i3             | yes             | yes | yes             | yes             | yes                 | yes                | yes                | yes             | 0                   |
| icewm-session  | yes             | yes | yes             | yes             | yes                 | yes                | yes                | yes             | 0                   |
| labwc          | **no**          | n/a | n/a             | n/a             | n/a                 | n/a                | n/a                | n/a             | 0                   |
| lxqt           | yes             | yes | yes             | yes             | yes                 | yes                | yes                | yes             | 0                   |
| mate           | **no**          | n/a | n/a             | n/a             | n/a                 | n/a                | n/a                | n/a             | 0                   |
| openbox        | yes             | yes | yes             | yes             | yes                 | yes                | yes                | yes             | 0                   |
| plasma         | yes             | yes | yes             | yes             | yes                 | yes                | yes                | n/a             | 0                   |
| sway           | yes             | yes | yes             | yes             | yes                 | yes                | yes                | n/a             | 0                   |
| ubuntu         | yes             | yes | yes             | yes             | yes                 | yes                | yes                | n/a             | 0                   |
| xfce           | yes             | yes | yes             | yes             | yes                 | yes                | yes                | yes             | 0                   |
| xfce-wayland   | **no**          | n/a | n/a             | n/a             | n/a                 | n/a                | n/a                | n/a             | 0                   |

Every session that can switch layouts is green in every column, and no
control character reached any application anywhere in the sweep. Read
only those rows: Budgie, labwc, MATE and Xfce's Wayland session have no
layout-switching backend, so nothing is corrected there and every
hotkey verdict is unmeasurable rather than failed. Caps Lock reads
`n/a` on the three Wayland sessions that do correct, for the same
reason as in 0.25.0 — the binding needs `caps:none` and none of the
three can be given it from outside.

Two sessions were **not run**: Cinnamon's Wayland session never became
ready (it has produced no terminal in any sweep since it was
installed), and `i3-with-shmlog`, which is i3's debug variant and is
covered by the i3 row.

One row is honestly intermittent, and it is not this release's doing.
GNOME's settings daemon sometimes puts the layout back before
PolterType can type, and the guard then declines with `the desktop put
the layout back before we could type; leaving the word alone` — the
right answer, but it makes whichever phase it lands on read as a
failure. Three runs on GNOME: the race was lost in two of them, at a
different phase each time, and the third was green in every column.
Nothing in this release touches that path, and the new wait was never
the cause — zero give-ups in every one of those logs.

What this pass did **not** check: anything on macOS or Windows. The
engine change is platform-neutral and unit-tested; the Hotkeys-pane
change was measured on this laptop's own session rather than compiled
and hoped for, but on Wayland/Hyprland, not on the platforms whose
listeners report Caps Lock differently.

**What the 0.25.0 pass actually checked (2026-08-28).** The
force-switch hotkey, which four of the five reports are about, across
the whole desktop matrix — and two shapes of it the matrix had never
been able to ask.

`matrix.py` binds `Shift+Shift`, because a modifier-only chord needs no
OS-level grab and so is the one shape that works on every session in
the guest. That is exactly why the sweep had never measured the two
that were reported: an ordinary chord **held down** past the kernel's
repeat delay (#39), and **Caps Lock** as the whole binding (#41). A
second probe runs those now, each as its own app run with its own
`config.toml`, after every session. A third phase went into `matrix.py`
itself for #40 — the hotkey on a word with no separator after it,
twice, then that word rubbed out, a shorter one typed, and the hotkey
again, which has to act on the second word.

| session | corrects at all | hotkey undo | pressed twice | the word after one it switched (#40) | chord held down (#39) | Caps Lock (#41) |
|---|---|---|---|---|---|---|
| KDE Plasma (Wayland) | yes | yes | yes | yes | yes | n/a |
| sway | yes | yes | yes | yes | yes | n/a |
| GNOME (Wayland) | yes | yes | yes | yes | yes | n/a |
| Cinnamon (X11) | yes | yes | yes | yes | yes | yes |
| Xfce (X11) | yes | yes | yes | yes | yes | yes |
| LXQt | yes | yes | yes | yes | yes | yes |
| i3 | yes | yes | yes | yes | yes | yes |
| openbox | yes | yes | yes | yes | yes | yes |
| fluxbox | yes | yes | yes | yes | yes | yes |
| IceWM | yes | yes | yes | yes | yes | yes |
| MATE | **no** | n/a | n/a | n/a | n/a | n/a |
| Budgie (Wayland) | **no** | n/a | n/a | n/a | n/a | n/a |
| labwc | **no** | n/a | n/a | n/a | n/a | n/a |
| Xfce (Wayland) | **no** | n/a | n/a | n/a | n/a | n/a |
| Cinnamon (Wayland) | **no** | n/a | n/a | n/a | n/a | n/a |

Read only the rows where the session corrects at all. Budgie, labwc,
Xfce's Wayland session and MATE have no layout-switching backend in
this guest, so nothing is ever corrected there and "the hotkey put the
word back" and "nothing happened" write the same bytes; Cinnamon's
Wayland session delivered nothing to the terminal, as it has in every
sweep since it was installed. Caps Lock reads `n/a` on the three
Wayland sessions that do correct because the binding needs `caps:none`
and none of the three could be given it from outside: sway keeps its
keymap in its own config, and KDE's `kxkbrc` route did not take.

That is also what closes a gap this file had carried since 0.20.0 —
the mid-word switch that "did nothing at all" on Xfce/X11 under
`Ctrl+Shift+Backspace`. It was the Ctrl, not the Backspace, and Xfce
(X11) is a yes in every column above.

What this pass did **not** check: anything on macOS or Windows. Four
things in this release live there — the TCC state the Setup pane now
recognises (#42), the two system-theme probes, the punctuation
scancodes as those listeners report them, and Caps Lock on the
key-stream path — and every one is compiled, unit-tested where there is
logic to test, and run by nobody.

One measurement in this pass was wrong for most of an afternoon, and
the next person will hit it too. An ordinary chord hotkey reaches the
focused application as well as us — that is what `observed_not_consumed`
means — and a terminal renders `Ctrl+Shift+F9` as six literal bytes of
`ESC [20;6~`, which land in the line the correction is about to fix and
soak up six of its seven backspaces. Every Wayland row then read as a
correction that erased nothing, which looks exactly like a regression
and is not one: strip the escape sequence before applying the erases
and the word is correct. X11 does not show it, because there the grab
consumes the key.

**What the 0.24.0 pass actually checked (2026-08-28).** Selection
conversion, which the release exists for, in two passes.

End to end on **KDE Plasma Wayland** in the matrix guest: a two-word
passage typed on the wrong layout, selected, the hotkey pressed — the
converted text on screen, and the clipboard afterwards holding what it
held before. That run is also what found the two mechanisms that
*compile* and do the wrong thing (`send_text` typing `43f` through
Wayland's compose path; a scancode replay that cannot express the
newline `Ctrl+A` picks up) and the modifier trap: the hotkey fires on
the press, so its own `Ctrl+Shift` is still down when the copy chord
goes out.

Then the precondition on **all fifteen sessions** — can a process with
no window and no focus round-trip this session's clipboard at all. That
is the table below, and it is a measurement of the *session*, not of
PolterType: the same question the app's own probe asks before it lets
the toggle be ticked. Two sessions answer no.

What this pass did **not** check: the end-to-end conversion on the
other fourteen sessions, or on Windows. The Windows `send_chord` is new
in this release and has been **compiled, not run** — the engine's *use*
of it is unit-tested through a fake emitter, but no test and no person
has exercised the `SendInput` path on a Windows machine. macOS is not
a gap here for once: it has no `send_chord` at all, so the toggle
reports itself unavailable rather than half-working.

> **macOS has a `send_chord` since v0.30.0** and the toggle is offered
> there — so the sentence above is history, not the current state. It
> posts the chord as `Cmd`-flagged key events and was measured by the
> contributor on an M1 Pro (#55); nobody on this team has a Mac to
> confirm it independently.

> **Windows is no longer unrun** (reported on #32, 2026-08-30, against
> 0.28.0 on Windows Server 2025). A selection typed in the wrong layout
> converts, the `SendInput` copy and paste chords land, and the
> clipboard is restored afterwards. Two things came with that report
> and belong here rather than in a release note: the direction is taken
> from the **active OS layout** and not from the text, so converting a
> selection twice in a row does nothing the second time until the OS
> layout is switched back — the same rule the force-switch applies to a
> word; and on **Server editions the per-user MSI cannot be installed
> by an unelevated user at all** (`DisableMsi` defaults to 1, msiexec
> answers 1625), so "no admin rights needed" holds for Windows 10/11
> and not for Server.

> **And the Linux half of that pass was resting on Klipper** (measured
> 2026-09-02, from #51 on Cinnamon X11). X11 and Wayland both serve the
> clipboard from the process that owns it, and `arboard` tears its
> serving window down with the last handle — so the writes this feature
> makes were destroyed the moment `set_text` returned. A marker written
> through a dropped handle and read back through a fresh one is gone on
> a nested X server, on XWayland and on Hyprland's data-control, and
> survives on all three when the handle is kept. The KDE Plasma run
> above passed because KDE ships a clipboard manager that adopts an
> orphaned selection; Cinnamon and the bare sessions ship none, and
> there the converted text was never on the clipboard when the paste
> asked for it — and the restore wiped the user's own clipboard instead
> of putting it back. The writing handle is now held for the life of
> the process. Windows was never affected: its clipboard is owned by
> the OS rather than served by the writer, which is why the report
> above could pass there.
>
> The same issue carried a second fault, and it is the one that reaches
> **every X11 session**: the copy chord was pressed while the hotkey
> that asked for it was still held, where a passive `XGrabKey` is an
> *active* grab and everything emitted goes to the client holding it.
> Every other force-switch path already waited for the key to come up;
> this one now does too. Both fixes were then run end to end on
> Cinnamon X11 for the 0.30.0 pass above, under the default grabbed
> chord — converted document, restored clipboard.

**What the 0.23.0 pass actually checked (2026-08-27).** One machine —
this Hyprland laptop — and the Settings window, because the release
moves it to iced 0.14 and that touches every pane. The window was
opened and photographed after each step of the migration, which is how
three separate wrong spellings of the brand-mark canvas were caught: it
drew at the window's origin, then masked to a sliver, then not at all,
before the idiomatic form rendered it whole. The resize crash below was
re-tested by driving the window through 300×300, 1400×1000, 320×340 and
900×700 in sequence.

Two gaps came out of this file rather than being re-stamped: the
"winit window" ghost toplevel (#35) and that resize crash. The ghost
**was** measured where it lived — a `WAYLAND_DEBUG=1` trace of the
Settings process on KDE Plasma Wayland in the matrix guest, run against
the *published* AppImages with 0.22.0 as a control: 0.22.0 creates two
toplevels and titles one of them `winit window`, 0.23.0 creates one and
titles it Settings. Neither destroys anything, which is why the old one
lingered. The control matters — without it the trace showing one
toplevel proves only that the trace ran.

The missed-word tray list (#38) was checked on a live run: three
tooltips offered and lost, the list logging 1, 2, 3 rows, and none of
the three words appearing anywhere in the log.


**What the 0.22.0 pass actually checked (2026-08-27).** The manual
force-switch, which the release exists for, on two machines.

On this Hyprland + keyd laptop: a wrong-layout word typed through a
virtual keyboard, auto-corrected, then three presses of the hotkey
running, each read back out of the saved file rather than out of our
own API — undone, moved on, undone again, with the dictionary taught by
the first press only. Then the same word typed with auto-switching
paused: left alone, and still switched by the hotkey.

Then the desktop matrix, fifteen sessions, with three checks the sweep
had never made before — the hotkey pressed **twice**, the pause chord
pressed **after** a correction had already run, and the manual switch
made **while paused**. All three pass on every session that corrects at
all: KDE Plasma Wayland, GNOME Wayland, sway, and Cinnamon, Xfce, LXQt,
i3, icewm, openbox and fluxbox on X11 — ten sessions, covering both
hotkey paths (an OS-level grab on X11, the key stream on Wayland).

Four sessions measure nothing because they have no layout-switching
backend at all — Budgie, labwc, Xfce/Wayland and MATE, each logging
`no layout switcher backend` on every word. That is unchanged from the
0.21.0 pass and is the gap already recorded below, not a regression.
MATE is worth naming twice: with the session itself sitting on the
second layout, the word the harness types renders as the *corrected*
form without anybody correcting it, and the sweep reported a green row
for a desktop where layout switching was off entirely. The report now
reads the log rather than the text for that distinction.


**What the 0.21.0 pass actually checked (2026-08-27).** Linux only,
and three things: the modifier-only chord this release adds, whether
the Settings window renders its own text, and — because the sweep that
measured the first one said so — which layout backend a session picks.

- **The modifier-only force-switch, across the desktop matrix.**
  `Shift+Shift` bound as the force-switch, a wrong-layout word typed
  through a virtual keyboard, auto-corrected, and then put back by two
  taps of Shift — read out of a terminal, never out of our own API
  (#26's lesson). Measured working on every session that corrects at
  all: KDE Plasma Wayland, GNOME Wayland, sway, Cinnamon X11 (both
  sessions), Xfce X11, i3, fluxbox, icewm, LXQt, openbox.
- **The Hotkeys pane's capture of that gesture**, driven by injected
  keystrokes in the guest's Xfce/X11 session: one tap of Shift leaves
  the row asking for its twin, the second binds `Shift+Shift`, and
  Ctrl+Shift held together binds on release. This is where the first
  attempt was broken — the capture subscribed to key presses only, so
  the gesture accumulated and never completed. No test can drive an
  iced subscription; only the VM could catch it.
- **That the window renders its text at all.** It did not, on a stock
  Ubuntu 26.04 desktop: both it and the suggestion tooltip asked for a
  font family by a name most machines do not have, and what the font
  database answered with had no letters in it. Fixed and re-measured
  in the same session.

Two bugs the sweep found that had nothing to do with the release, both
fixed in it and both re-measured after: hotkeys armed 25 seconds late
on a session where GTK's start-up blocks (sway), and the gsettings
backend claiming any session on a machine whose `dconf` a GNOME
install had ever populated.

Not re-run: everything on Windows and macOS, the updater, the tooltip
backends, and every bullet below that is not dated today. Two of those
are worth naming:

- **The modifier-only chord has never run on Windows or macOS.** It
  takes the same key-stream matcher the suggestion digits already use
  there, off the same listeners, and the scancodes it matches come
  from those listeners' own tables — but that is reasoning, not
  measurement, and this file only counts the second one.
- **The Settings window writes no log.** It is a child process that
  starts before `init_tracing` on purpose (it would steal the tray's
  log rotation), so every `info!`/`warn!` inside it goes nowhere. A
  user reporting "the pane did nothing" cannot be answered from a log
  file today.

**What the 0.20.0 pass actually checked (2026-08-26).** Two things, and
nothing else was re-run.

- **The Windows self-update, from the event log rather than a rerun.**
  Windows cannot be booted from here without ending the session, so this
  pass read the machine instead: `Microsoft-Windows-PowerShell/Operational`
  has five of our installer spawns across three releases, each logging
  event 40961 ("console is starting up") and then no 53504 and no 40962 —
  the process died mid-initialisation every time. `Application.evtx`
  carries every MsiInstaller transaction the machine has ever run and
  **not one** from the staging directory. Both facts are what
  `DETACHED_PROCESS` predicts, and the fix is verified only as far as
  code and its tests: **the next person to touch this must click
  "Restart to update" on a real Windows install fed by a published
  release.** Running the installer script by hand does not test it —
  that is exactly the mistake the 0.18.0 pass made.
- **KDE Plasma Wayland**, in the desktop-matrix VM (Ubuntu 26.04,
  `kwin_wayland`), because two bug reports came from it. Measured:
  the layout backend picks `linux-kde-qdbus`, the listener is
  `linux-wayland-evdev` with the key gate on, a wrong-layout word is
  corrected end to end, and — measured for the first time anywhere —
  the manual switch-last hotkey fires and both of its cases work.

**What the 0.19.0 pass actually checked (2026-08-24/25).** Linux
only, in a VirtualBox guest (Ubuntu 26.04) carrying seventeen sessions.
Each was measured the same way: a wrong-layout word injected through a
virtual keyboard, and the bytes that reached the terminal read back —
never what the desktop said about itself.

Corrects a word end to end — Hyprland on this machine, the rest in the
guest:

| Session | Display | Layout backend |
|---|---|---|
| Hyprland | Wayland | `linux-hyprland-hyprctl` |
| KDE Plasma 6 | Wayland | `linux-kde-qdbus` |
| GNOME 49 | Wayland | `linux-gsettings` + the shell's shortcut |
| sway 1.11 | Wayland | `linux-sway-swaymsg` |
| Xfce 4.20 | X11 | `linux-x11-xkb` |
| LXQt | X11 | `linux-x11-xkb` |
| Cinnamon 6.4 | X11 | `linux-cinnamon-xkb` |
| i3 | X11 | `linux-x11-xkb` |
| icewm | X11 | `linux-x11-xkb` |
| openbox | X11 | `linux-x11-xkb` |
| fluxbox | X11 | `linux-x11-xkb` |

Declines with the reason in the log; **the word is left untouched**:

| Session | Why |
|---|---|
| MATE | its group state tracks neither our write nor its own switch |
| labwc, Budgie (Wayland), Xfce (Wayland) | wlroots: no layout API |

Also new since 0.18.1:

- **The X11 input stack ran for the first time** — `linux-x11-xinput2`,
  `linux-x11-xtest`, `linux-x11-ewmh`, `linux-x11-override-redirect`.
  This laptop runs Hyprland and had never executed any of them.
- **Caps Lock**, on this machine: a word typed under a latched lock
  comes back in the right case, a digit stays a digit, and the latch is
  read from the kernel LED.
- **A layout switch is checked, not assumed** — three readings across
  ~80 ms, where a source that can contradict us exists.

**Not** measured:

- the **key gate** never engages under VirtualBox, so held keystrokes
  were tested only on this laptop;
- **niri** and **river** have no backend: neither is packaged for
  Ubuntu 26.04, so neither could be run before shipping;
- **Cinnamon on Wayland** (experimental in 6.4) produced no terminal to
  type into — unmeasured, not passing;
- every **Windows** and **macOS** bullet stands on its earlier date.

**Earlier passes (0.17.2 → 0.18.1)** are in this file's git history:
each stamped what it had actually run — a Windows pass on real
hardware at 0.18.0, NixOS end to end at 0.17.6, the manifest-signature
sweep at 0.17.2 — and every conclusion of theirs that still stands was
folded into the bullets below. One thing they left is a rule rather
than a record: **injection is faster than a person.** The 0.17.5 pass
confirmed a hotkey by driving the whole sequence through uinput,
which landed inside a two-second window a real hand would have missed
and signed off a feature that worked for nobody. A green check can
move too fast to be true.

## Switching the layout on Linux

- **The KDE layout backend is now observed end to end** — but only on
  Plasma **6**, and only on Wayland. 0.17.3 rewrote it (Plasma has
  addressed layouts by index since 5.23, and we were passing xkb names;
  the layout *list* was being read out of a `qdbus` error sentence that
  arrives on stdout with a success exit code, which is how a user's
  Plasma 6 session came up with zero usable layouts — issue #31).
  Reading was confirmed from that reporter's log in 0.17.4. The write
  half — `setLayout` by index — was measured on 2026-08-24 in the
  desktop-matrix guest: the call returns `true`, `getLayout` agrees,
  Plasma's own tray indicator moves, and a wrong-layout word typed into
  a terminal comes back corrected. What is **still** only reasoned is
  the **pre-5.23 name fallback**, which no Plasma 5 session here has
  ever exercised, and **Plasma on X11**, which Ubuntu 26.04 no longer
  packages a session for.

- **A backend that is merely installed used to take the session.**
  Ubuntu autostarts fcitx5 with language support; `fcitx5-remote -t 1`
  exits 0 on a desktop where fcitx owns no input method, and
  `fcitx5-remote -n` then answers with an empty line. Measured across
  the seventeen-session sweep on 2026-08-24: on GNOME, Xfce, MATE,
  LXQt, Budgie, sway, labwc, i3, openbox, fluxbox and icewm the app
  came up on `linux-fcitx5-remote`, reported `count=1` of an empty
  layout id, loaded **zero** layouts — and logged `layout switcher
  ready` while being unable to correct anything at all. Fixed twice
  over: a backend must now name a layout before it is selected, and an
  input method must be the one *this session uses* —
  `XMODIFIERS=@im=fcitx` — rather than merely a running process. IBus
  gets the same guard; its own doc comment had warned about exactly
  this for releases.

- **MATE has no layout backend, and cannot have one yet.** Measured
  2026-08-24: the X11 group lock returns success, `XkbGetState` keeps
  reporting the new group 80 ms later, and the keystrokes still come
  out in the old layout — while the session's own `Alt+Shift` moves the
  keyboard for real and the same `XkbGetState` fails to notice *that*
  either. Its group state tracks neither direction, so there is nothing
  to verify a correction against, and a correction that goes ahead
  regardless deletes a word and retypes it unchanged. PolterType stands
  down and says so. Making MATE work needs a reading that follows what
  the keys actually produce; `mate-settings-daemon` publishes none we
  have found.

- **The wlroots compositors have no layout API to drive.** labwc, and
  therefore Budgie's and Xfce's Wayland sessions, keep their xkb
  configuration in their own config files with no runtime interface.
  Where a GNOME schema happens to be populated the app used to write to
  it and believe the switch — the #26 shape again — and now stands
  down instead. sway is the exception and is supported, because it has
  an IPC that answers honestly. niri and river expose the same kind of
  CLI; neither is packaged for the distro the desktop matrix runs, so
  neither has a backend.

## Languages and keyboard data

- **The 46 layouts added after 0.41.2 (the catalog in
  `data/languages.toml`) are generated from xkb and have never been
  typed on a real keyboard of that language.** On 2026-11-30 every one
  of them that X11 can name was checked in the VM on an X11 session: the app reported each by its catalog id and loaded
  it, and 96 injected keys per layout (plain and shift) produced exactly
  what the TOML says, apart from dead keys (2–6 per layout, recorded as
  their spacing character) and the three Persian characters the first
  generator dropped (the zero-width joiners and `÷`), which it now writes as
  `\uXXXX` escapes. Windows and
  macOS keyboards were not run. The macOS source ids
  (`com.apple.keylayout.*`) were checked against GitHub code search — 80 of
  81 appear in real code (`SwedishPro` does not, and is the one to doubt);
  no Mac was involved. The Windows language ids the catalog used to carry
  agreed with Python's `locale.windows_locale` for all 63 languages.
  Only the plain and shift levels exist, so Amharic, Persian and Armenian
  have no ASCII full stop or comma on them, and Indonesian, Afrikaans and
  Zulu are identical to en-US — they give the detector a name to target,
  not a correction signal.
- **Six of the new layouts cannot be told apart from a sibling by
  Linux/X11.** The session reports the base xkb layout and a variant;
  where the variant differs (`ch(fr)` Swiss French, `es(cat)` Catalan,
  `ca(eng)` Canadian English) it is read — X11, GNOME, Cinnamon and IBus —
  and the layout arrives under its own id. Where the sibling differs by
  nothing the session can name — Belgian French and Dutch (`be`), Galician
  and Basque and Spanish (`es`), Zulu and Afrikaans (`za`), Indonesian and
  US English (`us`), Welsh and British English (`gb`, xkb has no Welsh) —
  the sibling's id arrives and its dictionary and table apply, which for
  these pairs read the same keys. They are named by the OS on Windows and
  macOS. On 2026-11-30 every layout that exists on X11 was checked in the
  VM: each reproduces what an X11 session types, apart from dead keys and
  the Amharic keys the data model cannot hold (a key with only a shifted
  character, `0x2B`).
  The last build was run in the VM on 2026-12-01: the variant ids on X11
  and Cinnamon (`us,ch` + `,fr` → `fr-CH`, `ca`+`eng` → `en-CA`,
  `es`+`cat` → `ca-ES`), the Persian table with its zero-width keys, the
  first-start dictionary offer and the whole download. GNOME's gsettings
  path (`ch+fr`) is unit-tested but was not run live — the guest has no
  GNOME session installed.
- **The Languages pane shows a dictionary's size only after the index is
  loaded.** Nothing leaves the machine before a button is pressed, and the
  size comes from the signed index, so the first *Download* shows the
  button without it. The cyrillic search box was not driven live (the VM
  harness cannot type it); the filter is a plain case-insensitive match on
  the native and English names.
- **Some dictionaries are word lists, not inflecting dictionaries.**
  Finnish and Kazakh are OpenSubtitles frequency lists; Maltese, Amharic
  and Zulu are counted from their own Wikipedia (a few tens of thousands
  of words each); Galician, Mongolian, Basque and Hungarian are Hunspell
  *stems* with a count list added, because their affix tables expand
  without bound (30 M Galician forms from 232 k stems, Basque past 16 GB
  of RAM, Hungarian 68 M forms even one affix deep). A form such a list
  never held is a miss, and a typo above the count floor is a hit, so
  detection is weaker for these than for the Hunspell-expanded rest.
- **Every dictionary except English is a download.** The app fetches the
  ones the OS keyboards lack by itself, on a fresh install and after an
  update from a version that bundled them; until they arrive — seconds on a
  working connection, never offline — those keyboards are judged by
  plausibility alone. After three failed attempts, or at once with
  `[updates].enabled = false`, the Languages pane opens once instead. A
  keyboard added while the app runs gets its dictionary at the next start.
  The index is pinned to the running version's release tag, so a copy
  built from an unreleased version finds none. Offline machines install the packs by hand
  (`docs/LANGUAGE_PACKS.md`). The pack index must be signed by `cargo
  xtask release sign`; until a release publishes it, the button shows the
  download error and nothing else changes. A debug build can be pointed
  at a local server to test the path; the whole path — index, hash,
  unpack, live reload, a corrupted file, a wrong key, and a word typed on
  a Ukrainian, Bulgarian, Russian and Belgian-Dutch keyboard being
  corrected after the pack arrived — was exercised in the VM on
  2026-11-30; no published pack has been downloaded by a shipped build.
- **The MSI has been built and installed only under wine.** On
  2026-12-01 WiX 3.14.1 (`candle`, `light`) compiled and linked it under
  wine 11, and `msiexec` there installed it per-user, installed it over
  itself and uninstalled it: 63 layouts, the language catalog and the
  English dictionaries landed, no other dictionary did, and the uninstall
  left nothing behind. That run found the catalog missing from the payload
  (fixed). Wine's installer is not Windows': `light` could not run its ICE
  validation there (`-sval`), so the ICE rules, the Add/Remove entry, the
  Start-menu shortcut and a real elevation-free install on Windows have not
  been seen — the CI `msi` job is the first to do that. The installer has
  no language page; every platform carries the same payload.
- **Nine of the sixteen bundled layouts have never been typed on.**
  0.9.0 added pl, cs, el, he, tr, bg, it, pt-PT and pt-BR. The
  mappings were generated from `xkeyboard-config` rather than
  transcribed by hand — which is why they are trustworthy at all, and
  the generator reproduced the existing `de_de.toml` byte-for-byte as
  a control — but generated-and-reviewed is not the same as *used*,
  and nobody here owns a Czech or a Bulgarian keyboard. What that
  does and doesn't cover:
  * The **characters** are as authoritative as the OS's own keymap
    data on Linux, and **someone has now checked Windows**
    (2026-08-04, by loading each keymap with `LoadKeyboardLayoutW` and
    reading it back through `MapVirtualKeyExW` + `ToUnicodeEx`). All
    fifteen match at the plain and shift levels, the nine unproven
    ones included; four keys differ in the whole set — `uk-UA` `0x2B`
    (`ґ`/`Ґ` on xkb, `\`/`/` on Windows), two in `el-GR`, one in
    `fr-FR`. Those four are no longer anybody's problem on Windows:
    since 0.14.3 the OS's own answer replaces the bundled table there
    (`ґ` turns out to live on `0x56`, and Windows users get it back),
    while Linux keeps reading the TOML. The data is deliberately left
    alone — one TOML serves three operating systems, and editing it
    for Windows would break Linux. macOS is still unchecked and still
    reads the TOML.
    Watch the method as much as the result — `ToUnicodeEx` answers
    `-1` for a dead key and still writes the character, so counting
    that as "produces nothing" reports every accent key on half of
    Europe as broken. It did, until it didn't.
  * **AltGr / third-level characters are not tracked at all**, by
    design and for every layout including the six older ones. This
    is what makes pl-PL a no-op against en-US.
  * The **macOS TIS identifiers** for the new languages
    (`com.apple.keylayout.Czech`, …) are from Apple's naming
    convention, not from a Mac. A wrong one means "switch to this
    language" silently targets a keyboard the user doesn't have; the
    reverse table is deliberately narrower than the forward one for
    exactly this reason. Same standing caveat as every other macOS
    path here.
  A report that a correction produces the wrong letter under one of
  these is a data bug in one TOML, not an engine bug — fix the row.

- **Arabic (new in this release) has been typed on Linux only.** On
  X11 (openbox, xterm and a GTK text field) both directions, a suggestion,
  the manual hotkey and a selection were checked byte for byte; on sway the
  layout is recognised and corrections go through, though that rig
  scrambles keystrokes with or without Arabic, so its text proves little.
  macOS was read on the contributor's Mac (`Arabic - North Africa`, 47 keys
  adopted). Windows has not run at all: its `ar-*` mapping and lam-alef fold
  are unit-tested and compile, nothing more.
  The lam-alef keys carry the limits. One key puts two code points on
  screen, which a correction erases with two Backspaces: measured under
  GTK and xterm, where libX11's Compose table makes the pair, and assumed
  on macOS and Windows. An application that shows xkb's U+FEFB uncomposed
  would lose one character more. Converting a selection reads any
  `لا` as that one key, so `gh` typed on `G` and `H` comes back as `b`.
  Words with a bare one-letter clitic (`وكتاب`) miss the dictionary. On an
  Arabic or Hebrew keyboard about 60 % of out-of-dictionary English still
  stays as typed (`debian`, `ubuntu`, `linux` on Arabic), because keeping a
  real word matters more. A real word whose rendering is itself in the
  English list (`שביקר` → `acher`, about 4 in 10,000 Arabic and 22 in 10,000
  Hebrew words on Wikipedia) is still switched: that is the dictionary sweep
  every layout has, not this rule.

- **On macOS the OS answers too, since this release.** `describe_keymaps`
  reads each keyboard with `UCKeyTranslate` and replaces the bundled table,
  for **every** macOS user rather than only Arabic ones. It compiles and
  passes in CI, and was seen working on one Mac; a wrong table there is
  fixed by a TOML in `<config-dir>/poltertype/layouts/`, which outranks it.

- **On Windows a language is not a keyboard — handled since 0.14.3,
  but not all the way down.** `hkl_to_layout_id` still keeps only the
  LCID, so all three of Windows' genuinely different Bulgarian
  keyboards are `bg-BG`. What changed is that we no longer *guess*
  which one: `LayoutSwitcher::describe_keymaps()` asks the OS what
  each installed keyboard actually produces, and `LayoutDb` lays that
  over the bundled table (`layouts/os_keymap.rs`). Precedence is
  bundled ← plug-ins ← **OS** ← user TOML.
  The numbers that made this worth doing, measured through the
  shipping path: `bg_bg.toml` reproduces Phonetic Traditional exactly,
  differs from Typewriter on 7 keys and from **Phonetic on 45 of 48**.
  That last user got corrections built from a keyboard they do not
  own, silently. Turkish (Q vs F) and Ukrainian (standard vs Enhanced)
  had the same exposure and are covered by the same change — as is any
  custom layout, which is the argument for querying the OS over
  declaring variants in TOML (see `docs/DECISIONS.md`, 2026-08-08).
  **The residual is real and narrow.** Two keyboards for one language
  still collapse to one `LayoutId` and only one table can be held; we
  keep the one currently in effect, else the first the OS lists. A
  user who keeps two keyboards for a language *and* types on the
  second gets the first one's table — a dropped `<config-dir>/
  poltertype/layouts/*.toml` is the answer, because it outranks the
  OS. Fixing it properly means putting the variant into `LayoutId`,
  which reaches config, UI, dictionary stems and `switch_to`.
  What 0.18.0 did fix is the half a user could see: `list_active` was
  handing the same id back once per *keyboard*, so three Bulgarian
  keyboards became three identical `bg-BG` rows in the Languages pane
  — two of them rows the engine had already logged it was ignoring.
  It deduplicates now, first one wins, which is the choice everything
  downstream was making anyway.
  So a "corrections are garbage on Windows" report is no longer
  answered by asking which variant they use — ask for the log instead:
  `adopted the OS keymap` says which keyboard was read, and at debug
  level the next line names every key that disagreed.

- **Idle memory, measured on Linux only**
  ([#76](https://github.com/Just-Code-NET/PolterType/issues/76), which
  reported 260 MB on macOS 15). 0.36.4 with two layouts held 124 MB of
  its own memory at idle, about 100 MB of it the tooltip's font library
  reading every monospaced system font into the heap on a thread per
  core, and every Settings close or *Reload Settings* leaked another
  83 MB of wordlists. Since the fix the same debug build idles at
  24 MB, and five reloads add 36 kB. File-backed pages — the binary,
  the wordlists, system fonts and libraries — are not in that number
  and are what `top`'s RES adds on top. Not re-measured on macOS or
  Windows, whose activity monitors count differently.
- **The installers roughly tripled in 0.9.0**, from 17–28 MB to
  55–65 MB (MSI 54, DMG 63, AppImages 65), and the bundled data tree
  from 21 MB to 78 MB. Nine
  dictionaries did that, over half of it Turkish alone (agglutination
  → 5.8 M surface forms → two 15 MB FSTs). Nothing is *loaded* that
  the user's OS doesn't have enabled, so RAM is unaffected — but the
  download is now the first thing a new user experiences, and the
  updater pushes it at every existing install. Before bundling
  another large language, ask whether the answer is a language pack
  rather than more `data/`.

## Corrections, the key gate and hotkeys

- **Holding keystrokes back during a correction: on by default on
  Linux/evdev, opt-in and measured on Windows (0.11.0) and macOS
  (0.13.0).**
  The Windows gate ran on real hardware for the first time on
  2026-08-04 and #7 closed with the answer "works, still not the
  default". Two bugs were fixed getting there, both of which lost
  typing outright rather than scrambling it: the flush called
  `send_keys`, which Windows and macOS answer `Unsupported`, and had
  no fallback — so held keys were swallowed and then dropped; and once
  it had one, translating held keys through a layout overlay dropped
  everything structural, the **spacebar** most of all, which is the
  boundary that triggers most corrections. Both fixes are shared with
  macOS, which had the same two holes; 0.13.0 then validated the gate
  there on Intel hardware — a four-key burst fired mid-correction
  lands exactly once, in order, in the freshly switched layout.
  It stays **off unless `POLTERTYPE_HOLD_KEYS=1`**, and the reason is
  now latency rather than fear: the absorb-and-sweep loop withholds
  keys for ≥75–100 ms after every correction, which reads as the caret
  lagging behind typing. That trades a rare mangled word for a
  constant delay, and it is the wrong default. No keyboard wedge was
  ever observed; `HoldState`'s self-healing deadline was never reached.
  Do not flip the default without the synchronous stream check
  described in #7.

  The rest of this bullet is about evdev. The key gate
  (`poltertype-input::KeyGate`, 0.6.0) is what stops a keystroke
  landing inside a correction; X11 is deliberately out (XTest
  serialises with real input). On Linux it also disables itself wherever it cannot
  work: keyd and friends hold our own uinput device, so grabbing the
  user's keyboard would block the correction too. Those users get the
  detect-and-repair path, which is *better than 0.5.0 but not
  airtight* — typing a whole command without pausing can still come
  out scrambled. Don't describe corrections as race-proof anywhere;
  say what `docs/PERMISSIONS.md` says. Since 0.6.3 the remapper check
  runs before **every** hold, not just at startup — the startup probe
  races keyd's async grab of our fresh emitter, and losing silently
  used to end with the gate funnelling the whole session's input into
  the app (see `docs/DECISIONS.md`, 2026-07-31). An `EBUSY` at hold
  time turns the gate off until restart.
- **The manual switch on a word still being typed: the X11 hole has a
  name now.** 0.20.0 made the force-switch act on the word under the
  caret, and it was measured working on KDE Plasma Wayland and GNOME
  Wayland — where the default chord is already substituted to
  `Ctrl+Shift+F9` — while the same probe on Xfce/`xfwm4` (X11, default
  chord `Ctrl+Shift+Backspace`) switched the *finished* word and did
  nothing at all mid-word, logging an empty word buffer. This file said
  the reason was not established, and ruled out the obvious suspect: a
  Backspace pops one key rather than clearing the buffer.
  It was not the Backspace. It was the **Ctrl**. `handle_key` reads any
  press carrying Ctrl/Alt/Meta as a shortcut that may have edited the
  text arbitrarily and drops the word buffer — so the chord's own key
  emptied the buffer the switch was about to read. 0.25.0 exempts the
  force-switch chord's own key from that (and only that chord: the
  pause default is Space, which would close the word). The same taint
  is what made the gesture stop answering for every word typed after
  one it had switched, which is how it was reported (#40).
  Measured, not just reasoned: Xfce (X11) is a yes in every column of
  the 0.25.0 table above, as is every other session in the guest that
  can switch layouts at all. Windows and macOS carry the same
  Backspace-based default and have never been measured for it.

- **Caps Lock works as the force-switch key, and only if you take the
  lock off it first** (0.25.0, #41). PolterType watches keys and never
  swallows them, so binding this one still latches the lock on every
  press — and a latched lock makes the corrected word come back in
  capitals, because the replay is scancodes and the *system* applies
  the lock to them. `caps:none` (or the equivalent in whatever remapper
  you run) is what makes the key carry the binding and nothing else;
  the Hotkeys pane says so under the row. Once it is neutralised no
  OS-level shortcut registry can find the key any more — `XGrabKey`
  resolves a key through its keysym and it no longer has one — so the
  binding is read off the key stream on every platform instead.
  Measured on all seven X11 sessions in the guest that can switch
  layouts, 2026-08-28: bound live the word comes back in capitals,
  bound with `caps:none` it comes back exactly as typed. Unmeasured on
  the Wayland sessions, where nothing outside the compositor can set
  that option — sway keeps its keymap in its own config — and on
  Windows and macOS, where the same key-stream path is now used and the
  listeners do report the key.

  The precondition and the Hotkeys pane were at odds until 0.25.1:
  neutralising the key is what leaves it with no keysym, the pane
  matched Caps Lock by *name*, and so *Rebind* recognised the key only
  until the user did the one thing the pane told them to do. It now
  matches the physical code. Measured both ways on a live `caps:none`
  session, 2026-08-29 — 0.25.0 never sees the key, 0.25.1 captures
  `CapsLock`.

- **A correction cannot happen while the key that asked for it is
  still down, on either display server** (0.25.1, #44). On X11 the
  passive grab that delivered the chord goes *active* on the press:
  everything the correction emits is handed to the grabbing client
  rather than to the application, and the key's own release is never
  delivered to us at all. On Wayland the modifiers are the problem
  instead — the release PolterType sends for them comes from a virtual
  keyboard that never pressed them and changes nothing, so the burst
  arrives as `Ctrl+H`, `Ctrl+G`, `Ctrl+B`. Both measured in the guest,
  2026-08-28/29. So nothing is switched, deleted or typed until the
  key comes up; past five seconds the word is left exactly as typed
  and the gesture stays live for the next press. What this costs is
  real and is the design: **lean on the key for more than five seconds
  and that press does nothing at all.**

- **A hotkey another application already owns is silently dead.** The
  OS-level grab is taken once at startup and again on every config
  reload; when the desktop refuses it — because something else holds
  that chord — the app writes one `could not register hotkey` line to
  its log and carries on. Nothing else says so: the Settings window
  renders the chord exactly as it would if it had been taken, the
  Setup pane probes permissions rather than hotkeys, and the tray shows
  no alert. Pressing the chord then does nothing at all, which is
  indistinguishable from the gesture being broken — and on the
  automatic path nobody notices, because auto-switch is doing the same
  job. Rebinding in Settings → Hotkeys is the cure once you know; the
  gap is that nothing tells you. Not measured against a real conflict,
  and no platform is exempt.

- **A shortcut that edits the line without a backwards deletion we can
  see still leaves the force-switch declining the next word** (#44). A
  press carrying Ctrl/Alt/Meta can edit the text arbitrarily, so the
  buffer stops vouching for what is on screen, and both the manual
  switch and the automatic pass then refuse the word typed straight
  afterwards — a word half-switched in place is worse than one left
  alone. The refusal is deliberate; how far it reached was not. From
  0.25.3 a deletion lifts it, because a deletion erases the very text
  the refusal protects: `Ctrl+Backspace`, `Cmd`/`Alt+Backspace`, and any
  plain Backspace run that goes past everything we track — which is what
  `Ctrl+A` or `Shift+Home` followed by Backspace comes to.

  What still declines is a selection removed with **Delete** rather than
  Backspace — from the outside that is indistinguishable from a Delete
  with no selection, which leaves the text to the left exactly where it
  was — and any shortcut that edits nothing at all (`Ctrl+C`, `Ctrl+S`,
  `Ctrl+Z`) pressed in the middle of a word. A space re-syncs the buffer
  in every case, and the refusal now has its own debug line rather than
  sharing one with "the hotkey fired and there was nothing to switch".
  Measured across the desktop matrix, 2026-08-29.

- **A shortcut pressed mid-correction while keys are held is lost.**
  Backspace, arrows and Esc are re-emitted behind the correction, but
  a chord needs modifiers the emitter cannot reproduce, so the gate
  lets go and that one keypress never reaches the application. Narrow
  (the window is the length of one burst) but real.

- **Until 0.18.0, Windows ignored every keystroke that arrived from
  another program.** The engine drops events flagged `injected` — it
  has to, or it corrects its own replay — and macOS flags only the
  events *we* stamped. The Windows listener computed `ours` the same
  way and then OR-ed in `LLKHF_INJECTED`, which Windows sets for
  anything synthetic. So a software KM switch (Deskflow, Synergy,
  Barrier), the on-screen keyboard, voice typing and every remapper
  that re-injects made PolterType go quiet — on Windows and nowhere
  else, with no log line and nothing in this file. Its own listener
  comment said those keys should be treated "exactly like the user's".
  Now they are.
  Two things follow. The safety net for a remapper that strips our
  marker is the engine's expected-echo queue, the same one keyd made
  necessary on Linux — it has never been exercised on Windows, because
  nothing on Windows was stripping anything. And this is *why* no
  Windows runtime test had ever run: injection is the only way to
  drive the app without a person, and the app was built to ignore it.

## Focus, the tooltip and the Settings window

- **A layout that flips in the middle of a word can only be repaired in
  the first half-second after a focus change, and by retyping.** With a
  keyboard layout kept per window the OS moves it a moment after the
  window opens, so the first keys of a word may land in one layout and
  the rest in the other (`сd`). The engine cannot see the screen: it
  notices that the layout it read at the first key differs from the one
  it reads half a key later, and — only for a word that began after a
  click, a shortcut or a focus change, within `FOCUS_SETTLE` of its first
  key — retypes the whole word in the layout now active when the
  detectors would keep it. Where the layout had already settled before
  the first key, that retype replaces the word with itself (a visible
  flicker, no change of text). A flip later in a word, or in a word that
  began after a plain boundary, is read as a switch by hand and left
  alone.

- **Anything the app writes to `config.toml` drops comments you added
  by hand.** The file is serialised from the settings struct, never
  edited in place. That has always been true of the Settings window's
  Save; since 0.25.2 it is also true of pausing, which records its
  state there.

- **Focus tracking is complete on Windows, macOS, Hyprland and X11,
  and partial on other Wayland.** macOS answers since 0.15.0
  (frontmost pid via `NSWorkspace` → `proc_pidpath`). On non-Hyprland
  Wayland it is no longer
  `None` either: since 0.10.0 `atspi_focus` watches `window:activate` on the
  a11y bus and asks the bus which process owns the sending connection
  (`GetConnectionUnixProcessID` → `/proc/<pid>/exe`), which is the
  same executable basename the other backends report. Verified live
  on 2026-08-01 — reported `exe=chrome` 272 ms after an activation.
  **Read the partial carefully before relying on it.** Only apps with
  a live accessibility bridge are ever seen. GTK, Qt and Electron-with-
  a11y answer; most terminals do not — and a terminal is exactly where
  a developer types. An app that never emits also never *un*-focuses
  the previous one, so the answer can be stale in a way a compositor
  query never is; samples therefore carry an age and anything older
  than five minutes is treated as no answer. Do not write "focus
  tracking works on GNOME/KDE" anywhere: it is an improvement on
  nothing, not an equivalent of a real window query.
  *This gap has teeth.* The skip-list was harmless while it was dead
  everywhere; when the Hyprland/X11 tracker landed in 0.3.0 it made
  the shipped default list suddenly **live**, and the app went quiet
  in every editor and terminal a developer uses. 0.4.2 reversed it —
  `disabled_apps` is now **empty by default** and opt-in. Before you
  make anything else focus-keyed, ask what it does the day a tracker
  appears on a platform that didn't have one.
- **The suggestion tooltip renders on all three platforms; what
  varies is how well it can be aimed.** On Linux `poltertype-popup`
  *probes*: layer-shell, then X11, then noop. Layer-shell covers
  wlroots compositors **and KWin** (verified against KWin 6.7.3 on
  2026-07-31 — the "no-op on KDE" line that stood here was simply
  wrong). Mutter has no layer-shell, but GNOME Wayland sessions run
  XWayland, so the X11 override-redirect probe still maps a window
  there. The remaining Linux gap is a Wayland session with neither
  layer-shell nor XWayland. Never re-state this as a list of
  desktop names: the code asks the compositor, and a name-based claim
  goes stale silently. Positioning is an anchor chain, best first: AT-SPI
  caret extents (apps with a live a11y bridge; PolterType raises
  `org.a11y.Status.IsEnabled` so bridges activate — apps already
  running before the first launch stay silent until restarted) →
  window bottom-centre → screen edge. **Without a caret the tooltip
  is only ever window-accurate, not caret-accurate** — it hangs above
  the focused window's bottom edge, which is right for a chat input
  and coarse for a caret mid-document. The pointer used to sit in
  that gap and is gone: an idle mouse dragged the tooltip to
  wherever it was parked. Since 0.17.8 a caret is used **only when it
  can be proved to belong to the focused window** — same process, same
  window size — because one desktop-wide slot holds whichever app
  moved a caret last, and a background chat window's caret composed
  with a maximised editor's rect placed the tooltip a thousand pixels
  off. The honest reading of that rung is therefore "caret-accurate in
  apps with a live bridge, window-accurate everywhere else", never
  "caret-accurate on Linux". See `docs/DECISIONS.md`, 2026-07-24,
  2026-07-29 and 2026-08-22.
  **Windows has a backend since 0.11.0, and a caret since 0.18.0.**
  A layered, topmost, `WS_EX_NOACTIVATE` window fed by
  `UpdateLayeredWindow`, sharing the renderer and the placement
  arithmetic the Linux backends already used — and now the same anchor
  chain, because `caret_hint()` reads `GetGUIThreadInfo`'s `rcCaret`
  off the **foreground thread**. That makes the sample this window's by
  construction, so unlike Linux it carries no age and nothing to prove:
  there is no desktop-wide slot to be confused by. Looked at on real
  hardware for the first time this release (see the 0.18.0 stamp).
  **Read the same caveat as everywhere else:** only apps that keep a
  real Win32 caret are ever seen. Notepad-shaped controls do; a program
  that draws its own — most browsers, most terminals, most Electron —
  reports `hwndCaret` as null and gets the window rung, exactly as
  before. Measured here: Notepad yes, Firefox no, our own iced Settings
  window no.
  The tooltip's own arithmetic also needed the process to stop being
  DPI-*unaware*, which every build up to and including 0.17.8 was: it
  sized itself from the monitor's real DPI and positioned itself in
  coordinates Windows had virtualised to 96, and the two only agree at
  100% scale. 0.18.0 ships a per-monitor-v2 manifest. **That fix is
  unobserved at any other scale** — this machine has one 100% panel.
  **macOS has a backend since 0.15.0** — a non-activating `NSPanel`,
  anchored on the Accessibility API's caret, hardware-verified on
  Intel (`docs/MACOS_POPUP.md`). Its caret answers are validated
  rather than trusted: Chrome and Terminal report ones nowhere near
  the text, and a rejected caret costs that window the caret rung, not
  the tooltip.

- **The tooltip's size and its place in the window are verified on X11
  only (#79, #81).** Measured on the matrix guest's Cinnamon X11 session
  (see the 0.37.0 pass above); everything else here is true by
  construction and covered by unit tests:
  - *Size.* `[suggestions].scale_percent` multiplies whatever scale the
    backend already uses — output scale on Wayland, monitor DPI on
    Windows, backing scale on macOS, and on X11 `Xft.dpi / 96` from the
    root window's `RESOURCE_MANAGER`. That last one is new: X11 used to
    draw at 1.0 whatever the screen. It is one scale for every monitor,
    because X11 has no other; a desktop that writes no `Xft.dpi`, or
    one below 96, gets the designed size and the setting is the way to
    change it. Read in the source of gnome-settings-daemon,
    cinnamon-settings-daemon, mate-settings-daemon and xfsettingsd that
    each writes it, and Cinnamon's was watched doing so live; **Plasma
    on X11 is unconfirmed**, and no real 5120×2160 screen has been
    looked at. A desktop scale and `scale_percent` multiply, and a
    tooltip that ends up taller than the screen is pinned to its top
    edge and cut off at the bottom rather than shrunk. Wayland's scale is the output's integer one, so on a
    fractional 1.5 the compositor downsamples a 2× buffer, as before.
  - *Place in the window.* The 3×3 picker needs the focused window's
    rectangle, which Windows, macOS, Hyprland and X11 report and
    **GNOME and KDE on Wayland do not**: there the tooltip stays at the
    bottom centre of the screen whatever is picked. The margin is in
    the backend's own pixels — physical on Windows, root pixels on X11,
    logical on Wayland and macOS — so on a scaled X11 or Windows screen
    96 is visually less than it reads.
  - `caret_anchor = false` now means "always the window" on Windows and
    macOS as well; it used to be ignored there. A config that had it
    off on those platforms changes behaviour on upgrade.
- **Enter protection (`[engine] enter_guard`) needs the same listener
  capability as the arrow navigation just below** — Windows, X11, and
  macOS with `[engine] hold_keys`; on Wayland nothing can keep one key
  from the compositor, so the Enter is sent as usual and the General
  pane says so. It guards only the word still being typed when Enter is
  pressed; Shift+Enter and Ctrl+Enter are never held; and a held Enter
  is not replayed — the user presses it again. **X11 verified live**
  (Cinnamon, debug build, 0.42.0: `ask`, `fix`, `off` and the accept
  chord); Windows and macOS are covered by engine tests against a
  claiming backend only and **not yet exercised live**.
- **F-key accept and arrow navigation in the tooltip (#78, #80) need a listener that can keep one key from the
  application.** The Windows low-level hook and X11 (a passive key grab
  while the tooltip is up) can; macOS can only with `[engine]
  hold_keys` on, since otherwise its event tap is listen-only; Linux on
  Wayland cannot at all — the evdev listener's only way to keep a key
  from the compositor is `EVIOCGRAB` of the whole device. Where it
  cannot, the Suggestions pane says so, F1–F9 fall back to the modifier
  + digit chord and the arrows stay the application's. **X11 verified
  live** on the matrix guest's Cinnamon X11 session, debug build,
  2026-10-15, typing into xterm: Down + Enter, F1 and Up/Down/Enter each
  replace the word with nothing leaking; Enter with nothing highlighted,
  Esc, and the arrows with no tooltip up reach the application; and
  after the app exits F1, the arrows and `Ctrl+Shift+1` reach xterm
  again — no grab is left behind. On KDE Plasma Wayland the same keys
  were left to the application and nothing was replaced. **The Windows hook and the macOS tap
  have not been run live**, and their code is compiled by CI alone. Two
  smaller edges: on X11 a key another client already grabs (a desktop
  binding bare F1 to help) stays that client's and is simply not
  claimed; and every highlight move re-creates the tooltip window,
  which can flicker. See `docs/DECISIONS.md`, 2026-10-15.

- **On Wayland the digit accept chord still reaches the application.**
  Where keys can be claimed (Windows, X11, macOS with `hold_keys`) the
  chord is kept from the application while the tooltip is up, so the
  replacement erases exactly the word. On Wayland it cannot be, and the
  replacement assumes the chord typed nothing — true of GTK and Qt text
  fields, false of xterm, which types `!` for `Ctrl+Shift+1` and is
  then left one Backspace short (a stray character before the word).
  Verified both ways on Cinnamon X11, 2026-10-15, before and after the
  claim (#77).

- **A `Meta` accept chord collides with desktops that own the Super
  key.** On Ubuntu's GNOME `Ctrl+Super+1` launches the dock's first
  application, and focus goes with it; on IceWM (`Win95Keys=1`, the
  default) the window manager grabs Super, so PolterType never sees it
  held and the chord types its digit instead. Neither is something the
  app can take back, and `Ctrl+Shift`, the default, works on both.
  Measured 2026-10-18 in the desktop-matrix guest, the same with 0.38.1
  and with the fix after it.

- **No tooltip where there is no layout backend.** Suggestions read the
  word in the layout it was typed in, so a session PolterType cannot ask
  for the current layout — Budgie, labwc and Xfce's Wayland session in
  the matrix — offers none, as it corrects none.

- **Selection conversion is unavailable on GNOME and Cinnamon's
  Wayland sessions, and on macOS.** Reading the clipboard from a
  process that holds no window and never takes focus needs a
  data-control protocol. Measured 2026-08-28 on **all fifteen matrix
  sessions**, by asking each one whether a windowless process can put a
  marker on its clipboard and read the same marker back:

  | session | `ext_data_control` | `zwlr_data_control` | windowless round trip |
  |---|---|---|---|
  | KDE Plasma (Wayland) | yes | no | yes |
  | sway, labwc, Budgie, Xfce (Wayland) | yes | yes | yes |
  | **GNOME (Wayland)** | **no** | **no** | only by taking focus |
  | **Cinnamon (Wayland)** | **no** | **no** | **no** |
  | Cinnamon, Xfce, MATE, LXQt, i3, openbox, fluxbox, icewm (X11) | n/a | n/a | yes |

  The eight X11 sessions need no protocol — an X client owns a
  selection without a mapped window — and all eight round-trip. Of the
  seven Wayland sessions, five advertise a data-control protocol and
  two do not.

  GNOME is the trap in that table: `wl-clipboard` appears to work
  there, because it falls back to creating a surface and taking focus —
  the one thing this app will not do. The library we link has no such
  fallback, so the feature reports itself unavailable instead of
  stealing focus, and GNOME reads as unavailable despite the "yes" a
  naive probe returns.

  macOS is unavailable for a different reason: its emitter cannot yet
  hold modifiers around a key (`send_chord`), so it cannot press the
  copy shortcut at all. The Hotkeys pane disables the toggle and gives
  the reason in each case.
- **A clipboard holding an image or files cannot be preserved across a
  selection conversion.** The conversion reads and writes text; a
  non-text clipboard is replaced by the selection and not put back.
  Part of why the feature is off by default.
- **Nothing distinguishes a password field.** A selection inside one is
  copied like any other text while selection conversion is enabled.

## AI, plug-ins and onboarding

- **The AI subsystem is an interface with no backend, on purpose.**
  Since 0.10.0 the stubs are gone: one `LlmDetector` speaks three HTTP
  shapes and calls whatever endpoint the **user** configured — their
  Ollama, their API key, their gateway. We ship no model, no vendor
  SDK and no default endpoint, so **out of the box nothing answers**
  and enabling the feature changes no decision until the user points
  it somewhere. Never write "AI-powered".
  The gates are layered and each is real: the `ai` cargo feature, the
  `remote` sub-feature (without which no HTTP client is compiled in —
  `cargo tree` confirms it), `[ai].enabled`, and `[ai].allow_remote`
  for a **non-loopback** endpoint only. That last distinction is
  deliberate: `allow_remote` gates typed words *leaving the machine*,
  and 127.0.0.1 does not. `locality.rs` decides it, resolves no DNS,
  and fails closed. See `docs/AI.md`.
- **Portal key-sending exists but has never run; the AT-SPI
  *listener* was measured and refused.** 0.10.0 added a
  `RemoteDesktop` portal emitter (`linux/portal/`) so a Wayland user
  who never ran `setup-linux.sh` can still be typed for. It is tried
  **only when `uinput` cannot be opened**, so nobody with the group
  membership meets a consent dialog. Written from the specification
  against a machine with no RemoteDesktop backend — treat it exactly
  like the macOS paths: compiled, unit-tested where the logic is
  host-portable, executed by nobody. Its keycodes are evdev numbers,
  not X11's; that is the mistake to look for first. `libei` was
  skipped deliberately — the portal's `NotifyKeyboardKeycode` does the
  same job without a new protocol implementation.
  X11 uses XInput2 + XTest. AT-SPI keystroke listening is not a todo
  — `RegisterKeystrokeListener` returns false on wlroots and delivers
  nothing even with injected keys, because at-spi2-registryd relays
  only what the compositor hands it and only mutter does (see
  `DECISIONS.md`, 2026-08-01). AT-SPI *is* used for the caret and the
  focused application, which is a different interface entirely.
- **A plug-in's tray entries keep the language PolterType started
  in.** The interface itself changes language while it runs — the
  window as you pick it, the tray menu once the settings are saved —
  and a plug-in's *settings pane* follows, because its manifest is
  re-read. Its **tray** entries do not: those are built from that
  manifest when the plug-in is discovered, so they take the new
  language at PolterType's next start — and neither does a plug-in
  **service**, started once and keeping the `POLTERTYPE_LOCALE` it was
  handed then. A command run on demand is spawned per call and gets
  the current one.
- **The onboarding walkthrough exists since 0.7.0, and has never run
  on macOS.** The tray alert opens the Settings window on its **Setup**
  pane (`poltertype --setup`), which probes the live machine via
  `poltertype_input::setup::probe_setup` and renders the result — plus
  a banner when no layout switcher exists. Verified on Wayland/evdev,
  and on Windows since 0.18.0, where the pane has nothing to ask for
  and says so ("Nothing to set up on Windows") while naming the live
  backend; the macOS half (`AXIsProcessTrustedWithOptions`,
  `IOHIDCheckAccess`, the `x-apple.systempreferences:` deep links) is
  compiled by CI and executed by nobody. Two things it deliberately
  does NOT do: run anything with `sudo` (the Linux button copies the
  command instead), and imitate a system permission dialog (macOS shows
  its own). What is still missing from issue #10's wish list is the
  screenshots/GIFs of the macOS toggles.
- **macOS without Accessibility now says so — compiled by CI, run by
  nobody** ([#76](https://github.com/Just-Code-NET/PolterType/issues/76)).
  With the key gate off the event tap is listen-only, which Input
  Monitoring alone allows, so a user who granted only that saw layouts
  switch while every retyped word was dropped, and nothing anywhere
  said why. At startup the tray now checks `AXIsProcessTrusted`; when
  it is false it shows a "Words can't be corrected — Setup…" entry and
  tooltip, sends one notification and opens the Settings window on the
  Setup pane. Linux and Windows answer "can post" unconditionally, so
  nothing changes there. No Mac has run this build: the check, the
  notification and the window opening by themselves are all unverified
  on the platform they are for.

## Updating and installing

- **Self-update: the Linux AppImage path was a coin flip until
  the fix below, macOS is proven end to end, and Windows was broken
  from the first release that shipped it until 0.20.0.**
  **Linux, found on a NixOS + Hyprland laptop and true of every
  session that runs the app as a systemd user service — including the
  unit PolterType's own "run at login" toggle writes.** The updater
  spawned a helper script, in its own process group, whose first act
  was to wait for the app's PID to disappear before swapping the
  AppImage. A process group is not a cgroup: systemd stops a service
  when its main process exits and, under the default
  `KillMode=control-group`, SIGKILLs everything still in that cgroup —
  so the helper was killed at the exact instant it was waiting for,
  inside its poll loop, before it reached the swap. It left no marker
  and no second log line, so from the outside "the app quit and never
  came back" was the entire symptom. One maintainer laptop's logs
  record eight "Restart to update" clicks across five releases: the
  five made from the systemd unit all failed, and the three that
  worked were instances the *previous* helper had started, which
  inherit a session scope instead — a scope has no main process, so
  nothing tears it down. The updater now renames the new AppImage over
  the old one from inside the app, where nothing has to outlive us:
  `rename`
  replaces a directory entry and leaves the running image's inode
  alone. Only the relaunch is delegated now, and under a service it
  goes to a transient `systemd-run` unit — its own cgroup — which
  starts the service again rather than launching the file beside a
  dead unit. An update that installs but cannot restart the app now
  says so and leaves the app running, instead of quitting into
  nothing.
  The `.app`-bundle swap was validated
  on Apple Silicon by a contributor at 0.19.0 (0.18.1 → 0.19.0 on an
  M1 Pro, issue #3) — it had been written from Apple's docs and never
  run. It also strips `com.apple.quarantine` from the installed bundle:
  defensible only while the app is unsigned, and it must come out the
  day we ship notarised builds.
  **Windows never once installed an update of its own accord.** The
  0.18.0 pass recorded the MSI path as "watched", and it had been —
  but what was watched was the *script*, started by hand from a
  console. The step nobody watched was the hand-off, and the hand-off
  was where it was broken: the installer was spawned with
  `DETACHED_PROCESS`, which leaves a process with no console at all,
  and Windows PowerShell 5.1 cannot start without one. The event log
  on the maintainer's own machine records five spawns across three
  releases, each logging "PowerShell console is starting up" and then
  dying before its first statement, and not one Windows Installer
  transaction from the staging directory in the whole log. From inside
  the app it was indistinguishable from success: the tray quit, the
  update did not install, the app did not come back, and after three
  such clicks the verified download was deleted as un-installable.
  0.20.0 spawns with `CREATE_NO_WINDOW` — what the rest of this
  codebase already used — and no longer takes the app down on trust:
  every installer script announces itself, the app reads that greeting
  back before quitting, and a hand-off that never happened leaves the
  app running and says so. **A note for whoever verifies this next:
  running the installer script by hand does not test the updater.**
  The only run that counts is clicking "Restart to update" in a tray
  fed by a published release.
  Still open: five minutes of retries on a busy Windows Installer
  (1618) is a guess, and a machine whose installer is busy for longer
  still loses that attempt — though it now says so instead of going
  quiet.
- **Manifest signatures are mandatory from v0.17.2 — which turns a
  forgotten signing step into an outage.** This is no longer a gap in
  the product; it is a gap in *us*, so it stays on this list. Since
  0.7.0 `latest.json` has carried a detached ed25519 signature, checked
  against a key compiled into the binary before any URL in the manifest
  is read; the private half is on the maintainer's machine and never
  enters CI, so a compromised GitHub account cannot forge it.
  `REQUIRE_SIGNATURE` was `false` until v0.17.2 — a wrong signature
  refused, a missing one warned about — because flipping early would
  have stranded users whose updater still resolved to an unsigned
  manifest.
  **Checked live through the real redirector on 2026-08-16: every
  release from v0.7.0 to v0.17.1 is signed.** The rollout condition (a
  signed `latest.json` for a full cycle, so 0.9.0 at the earliest) had
  therefore held eight times over, and the constant is now `true`.
  What that costs: signing stays a **manual** step
  (`cargo xtask manifest sign`, `docs/RELEASING.md` §7) because the key
  must not be a CI secret, so publishing a release without signing it
  is now every v0.17.2+ updater reporting "cannot update" until
  somebody signs and re-uploads the manifest. Nothing automated checks
  this. Builds older than v0.17.2 carry their own `false` and are
  unaffected.
  **The updater may now be described as verifying signed manifests —
  the installers still may not be called signed.** Those need
  certificates we do not hold; see `docs/CODE_SIGNING.md` and say what
  the README says.
- **On macOS every self-update costs both permissions, and until
  0.25.0 the app offered a button that could not give them back**
  (#42). Our bundles are ad-hoc signed, so TCC keys Accessibility and
  Input Monitoring to the code-directory hash rather than to a team
  identifier: the updater replaces the bundle, the hash changes, and
  the app is denied while both switches still read "on". Because a
  record exists, `AXIsProcessTrustedWithOptions` and
  `IOHIDRequestAccess` return without raising a dialog — so *Ask macOS
  now* did nothing at all, and the only fix is removing PolterType from
  each list and adding it back. `IOHIDCheckAccess` can tell a recorded
  denial from "never asked", which the Setup pane now uses to say that
  in words and open the pane; `AXIsProcessTrusted` cannot, so
  Accessibility follows Input Monitoring on the reasoning that TCC is
  asked for both at the same moment. The Updates card says the price
  before it is paid.
  **A Developer ID signature is the actual fix** and is out of scope
  until there is an Apple developer account; see
  `docs/CODE_SIGNING.md`. Everything in this bullet is **compiled, not
  run** — there is no Mac here, and the reporter's machine reproduces
  it every time.
- **An install that isn't ours can't self-update.** A distro package,
  a `cargo run` dev build, or a bare binary has no AppImage to swap
  (`$APPIMAGE` is unset) and no bundle to replace. Those users get a
  notification pointing at the Releases page instead — by design; we
  do not overwrite files a package manager owns.
- **We ship x86_64 and aarch64 Linux, x86_64 Windows, universal
  macOS — and nothing else.** `release.yml` publishes exactly four
  installers and `platform_key()` names exactly those four; anything
  else (ARM Windows, armv7, 32-bit) resolves to a key that isn't in
  the manifest and gets "no update for you" rather than a wrong
  download. aarch64 Linux is built natively on `ubuntu-24.04-arm`,
  added in 0.7.0. Keep the workflow, `platform_key()` and its test in
  step: a key one of them knows and the others don't is a silent
  no-updates bug for that platform.
- **Autostart works on all three platforms since 0.6.2** (registered
  per-user: LaunchAgent / HKCU run key / XDG entry; unticking removes
  it). The "never worked on any platform" bullet that used to sit here
  was deleted at 0.6.3 per its own instruction; the shape of that bug
  — a defaulted-on setting nothing reads — is preserved in
  `docs/DECISIONS.md` and the 0.6.2 changelog entry.

## Loose ends, per platform

- **Linux: the tray icon's tooltip needs libayatana-appindicator
  0.6.0, which the AppImage now carries and most distributions still
  do not.** The tooltip API is a 0.6.0 addition; Debian 13, Debian sid
  and every current Ubuntu ship 0.5.9x, where those functions do not
  exist at all. PolterType looks the symbol up once at startup, misses
  it and does without — so **installed from a distribution package on
  those systems, the icon has no hover text**, exactly as in every
  release before 0.32.0.

  The AppImage used to be on the wrong side of this as well, since it
  bundles the copy from the machine that built it and that copy wins
  over whatever the user has installed. From **0.35.0** it builds
  0.6.0 from source and bundles that instead, and fails the build
  rather than shipping one without it (issue #59). Verified on Ubuntu
  with 0.5.94 installed: the same binary logs "no tooltip API" against
  the system library and publishes a `ToolTip` property against the
  built one. Not yet verified by installing a released AppImage on
  Debian 13 — that reading belongs to the reporter or to the next
  pass.

- **macOS: what 0.7.0 changed in the input path has still never been
  exercised.** 0.6.2 was runtime-tuned on real hardware (macOS 15,
  Intel, by an outside contributor) — and then 0.7.0 rewrote the part
  that had been validated: the tap subscribes to `FlagsChanged`, so
  modifier edges reach the word buffer, and the emitter clears event
  flags and posts modifier releases. Real Macs have been back since —
  0.15.0 for the tooltip, focus tracking and caret validation (Intel),
  0.19.0 for Apple Silicon, where first launch, detection,
  corrections, the force-switch hotkey and the self-update were all
  confirmed on an M1 Pro (#3) — but a correction typed under a *held*
  modifier, which is exactly what those changes are for, has been in
  nobody's report. If one arrives about words vanishing or a ⌘⌫ going
  out instead of a correction, start here.
- **Autostart on a bare compositor still needs one manual step.** The
  unit PolterType installs is wanted by `graphical-session.target`,
  which GNOME, KDE, Xfce and `uwsm` sessions reach on their own —
  verified on one such session (Hyprland via a display manager,
  2026-08-21). A bare Hyprland/Sway/river session started from a TTY
  reaches neither that target nor `~/.config/autostart`, so the unit
  sits there enabled and never runs. PolterType logs a warning when it
  installs into such a session and `docs/PERMISSIONS.md` carries the
  five-line wiring, but **the warning path itself is untested** — the
  machines here both reach the target.
- **On the X11 backend the OS hotkey grab still trusts a library that
  does not check its display.** `global-hotkey` opens the X display on
  its own thread and uses the handle unconditionally; PolterType now
  waits up to 15 s for a display before building the manager, which
  covers being started early, and skips it entirely on the evdev
  backend, which never used it. What it cannot cover is an X server
  that goes away *later* in the session — that is upstream's thread and
  upstream's null check.

## Deliberately out of scope (not gaps)

- **Code signing** — installers ship UNSIGNED. Apple Developer ID +
  Windows EV/OV cert tracked for a later phase. (Per-platform
  installers themselves *do* exist — see `installers/` and
  `.github/workflows/release.yml`.)
- **Store submissions.** Users install from the GitHub Release page.
  Nothing is published to any package manager yet; AUR, winget and
  Homebrew manifests are *staged* in `packaging/`.
  **`packaging/README.md` is the single source on this** — which
  targets exist, which are blocked and why, and the publish step for
  each. Don't re-derive the answer here or enumerate targets in this
  file: that list went stale once already. Two things that file will
  tell you and that get asked repeatedly: Flatpak is a decided **no**
  (uinput is not grantable, and layout switching needs host binaries),
  and Snap is blocked on a classic-confinement review rather than on
  code. Until a package *is* live, the README install table and the
  site must not mention it. `packaging/bump.sh <version>` re-points
  every staged target at a published release.
- **Global hotkey capture on Wayland** — works inside the focused
  Settings window; Wayland's security model means we don't see global
  key presses while another app has focus.
- **Downloading plug-in packs.** Installing one is supported since
  0.10.0 (`poltertype_core::plugins::install`, and since 0.38.0 per
  user with `poltertype --install-plugin DIR`) — but from a directory
  already on disk, never from a URL. That is the security boundary,
  not a missing feature: fetching third-party content into a process
  that reads every keystroke is a much wider channel than the
  updater's signed, no-payload manifest fetch, and a user who
  downloaded a pack themselves made the trust decision where they
  could see it. No archive also means no zip-slip and no
  decompression bomb. A marketplace **UI** is still queued.
- **Placeholders in smart-command actions** — nothing substitutes the
  typed text into an action. For `run_shell` that would be an
  argument-injection channel; elsewhere nobody has asked for it.
  (`run_shell` itself and multi-token triggers landed in 0.10.0 —
  `run_shell` is off by default behind `[commands].allow_run_shell`,
  runs no shell, and its threat model is in `commands/shell.rs`.)
- **WASM plug-in marketplace.**
- **Telemetry of any kind.**
