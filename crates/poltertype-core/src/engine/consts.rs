//! Timing windows and fixed scancodes the engine matches against.

use std::time::Duration;

/// Longest a modifier-only chord may be held and still count as a tap.
///
/// The gesture is a tap, not a hold, and the cut-off is what keeps a
/// long `Shift` hold — reaching for a capital that never came, or a
/// Shift+click on Windows and macOS, where mouse buttons are invisible
/// to us — from reading as one.
pub const MOD_TAP_MAX: Duration = Duration::from_millis(500);

/// Longest gap between the two taps of a `Shift+Shift`-style chord,
/// measured release to release.
pub const MOD_DOUBLE_TAP_GAP: Duration = Duration::from_millis(500);

/// How long after a paste shortcut we decline to auto-correct. Covers
/// a paste replayed as a keystroke burst without swallowing the next
/// genuinely-typed word.
pub const PASTE_GUARD: Duration = Duration::from_millis(1200);

/// How long a key may be seen down before the engine stops waiting for
/// its release. Past this it is either held on purpose or its release
/// never reached us (a device unplugged mid-press), and a correction
/// that waited on it would wait on every word.
pub const KEY_DOWN_STALE: Duration = Duration::from_secs(2);

/// How long after a word's first key its layout stamp is re-read, when
/// the word started after a click, a shortcut or a focus change.
///
/// The listener reads a key off the device before the compositor has
/// finished handling the focus change in front of it, and a desktop
/// that keeps a layout per window answers with the previous window's
/// until it has — about 70 ms after `Alt` comes up on Plasma 6, measured
/// in the VM on 2026-09-25 (issue #72), and plainly longer on the
/// reporter's machine, where it failed more often than not. Generous on
/// purpose: inside it the stamp follows the compositor, which costs a
/// few reads; a switch by hand this early in a word is what it gives up.
pub const FOCUS_SETTLE: Duration = Duration::from_millis(500);

/// How long the last completed word stays reachable by the manual
/// switch-last hotkey once typing stops.
///
/// Separate from `[engine].idle_timeout_ms`, which abandons the word
/// still being typed: that one is about a caret we can no longer vouch
/// for, and two seconds is right for it. The stash is about a word
/// already on screen, and the hotkey exists precisely for the case
/// where the automatic pass did not fire — which a person needs longer
/// than two seconds to notice and act on. Everything that really
/// invalidates the stash (a click, a nav key, deleting text we never
/// saw, the next completed word) drops it through its own path; this
/// only bounds how long an untouched machine keeps one word in RAM.
pub const LAST_WORD_TTL: Duration = Duration::from_secs(60);

/// The copy chord selection conversion presses into the focused
/// application. Defined in `poltertype-input`, which is a crate
/// allowed to know that macOS wants `Cmd` where everything else wants
/// `Ctrl`; re-exported here so the engine's constants still read as
/// one set.
pub use poltertype_input::COPY_CHORD;

/// Pause between releasing the hotkey's own modifiers and pressing the
/// copy chord, so the compositor does not read both in one frame.
pub const CHORD_RELEASE_SETTLE: Duration = Duration::from_millis(40);

/// How long a correction will wait for the key that asked for it to
/// come back up. Nothing is switched, deleted or typed until it does.
///
/// Neither desktop lets us type underneath a key the user is holding.
/// On X11 the passive grab that delivered the chord is *active* while
/// the key is down, so every keystroke we emit goes to the grabbing
/// client rather than to the application — measured on IceWM,
/// 2026-08-28. On Wayland the modifiers are the problem instead: we
/// release them before typing, because a replay under a held Ctrl
/// produces shortcuts, but libinput drops a release for a key the
/// sending device never pressed — so the Ctrl in the user's hand stays
/// down and the correction goes into the application as `Ctrl+H`,
/// `Ctrl+G`, `Ctrl+B`. Measured on KDE Plasma Wayland, 2026-08-28,
/// which is what issue #44 was: seven `^H` and five control characters
/// where a word should have been.
///
/// So the wait is not politeness and not a deadline to type past — it
/// is the only moment a correction can happen at all. Long enough to
/// outlast a deliberate hold; past it the word is left exactly as the
/// user typed it, which is the one outcome that cannot make things
/// worse.
pub const CHORD_RELEASE_WAIT: Duration = Duration::from_millis(5000);

/// The paste chord that puts the converted selection back. Same
/// origin as [`COPY_CHORD`], for the same reason.
pub use poltertype_input::PASTE_CHORD;

/// How long the converted text stays on the clipboard after the paste
/// chord goes out, before the user's own clipboard is put back.
///
/// The application reads the clipboard when it handles the paste, not
/// when the keys arrive, and there is no handshake to wait on. Too
/// short and the user gets their old clipboard pasted instead.
pub const PASTE_SETTLE: Duration = Duration::from_millis(250);

/// How long to wait for a copy to reach the clipboard before deciding
/// nothing was selected.
///
/// The clipboard is not readable the instant the chord goes out: the
/// application has to notice it, and on Wayland ownership changes hands
/// asynchronously. Polled inside this window rather than slept through,
/// so the common case — a selection, copied at once — costs one poll
/// and the miss costs the whole window exactly once.
pub const SELECTION_COPY_WAIT: Duration = Duration::from_millis(400);

/// Shortest gap between two force-switches of the same word.
///
/// Not a debounce for human taste — it is what replaces the stash being
/// self-consuming. `force_switch_last` emits Backspaces, and Win32
/// `RegisterHotKey` reads them together with the user's still-held
/// Ctrl+Shift as a fresh press of `Ctrl+Shift+Backspace`; that command
/// is queued while we are still injecting and handled microseconds
/// later. Now that a switch puts a word *back* on the stash so the
/// hotkey can be pressed twice (issue #37), only this window tells the
/// echo apart from a person pressing again — and a person needs to see
/// the result first, which no one does in a fifth of a second.
pub const FORCE_SWITCH_REARM: Duration = Duration::from_millis(200);

/// How often the two release waits look again at whether the key that
/// asked for a correction has come up.
///
/// Pure detection latency — nothing at all happens between the key
/// rising and our next look, so this poll is a floor under every
/// manual switch, and the 20 ms it used to be was a fifth of the
/// budget issue #71 was about. Small enough to disappear next to the
/// rest of the path, large enough that a hotkey held down is not a
/// spin loop.
pub const TRIGGER_POLL: Duration = Duration::from_millis(4);

/// Gap between the probes that wait for the user's fingers to settle
/// before a correction goes out.
///
/// Three empty probes end the wait, so the cost is two of these. Past
/// a fast typist's inter-key gap at the default — a keystroke that
/// arrives after it lands *inside* the burst and has to be repaired
/// instead of absorbed, which is why the faster gears scale it rather
/// than the guards.
pub const ABSORB_PROBE: Duration = Duration::from_millis(30);

/// How long to wait after an emission burst before probing the key
/// stream for keystrokes that raced it — the trip from the device
/// through the listener thread into our channel. Every millisecond
/// between that probe and our next emitted key is a window for a
/// keystroke to land *inside* the correction, so the probe sits as
/// late as it can while still seeing the racer.
pub const POST_EMIT_LAG: Duration = Duration::from_millis(25);

/// Minimum gap between switching the OS layout and replaying scancodes
/// against it: the compositor propagates the new xkb state to the
/// focused client asynchronously, and a replay that outruns it comes
/// out in the layout we just left. A floor, waited out *before* the
/// deletion so it never widens the window between our last look at the
/// key stream and our first emitted key.
pub const LAYOUT_SETTLE: Duration = Duration::from_millis(30);

/// How long to give a desktop to act on its **own** switch shortcut
/// before asking whether the layout moved.
///
/// Longer than [`LAYOUT_SETTLE`] on purpose: that one waits for xkb
/// state to propagate after a switch we performed, while this waits for
/// a shell to notice a keystroke, run its handler and change the layout
/// — an event-loop round trip in another process. Measured on GNOME 49
/// and MATE, where the switch lands well inside this, 2026-08-24.
pub const CHORD_SETTLE: Duration = Duration::from_millis(180);

/// How many times a completed switch is re-read before the deletion,
/// and how long between them.
///
/// A settings daemon that disagrees with us does not disagree
/// instantly: MATE lets the group lock land and restores its own a
/// moment later, so the single reading taken 30 ms after the switch
/// said yes while the keystrokes 60 ms later still came out in the old
/// layout. Three readings across ~80 ms cover the window the deletion
/// would otherwise occupy — and cost nothing where the backend cannot
/// answer at all, which is most of them.
pub const SWITCH_HOLD_PROBES: usize = 3;
pub const SWITCH_HOLD_STEP: Duration = Duration::from_millis(40);

/// How many times a correction re-emits itself after a user keystroke
/// physically landed inside its own replay burst. Past this we stop
/// touching their text at all.
pub const INTRUSION_REPAIRS: usize = 2;

/// How many times the intrusion probe samples the key stream before
/// giving up on finding a pause, so a user who never pauses cannot
/// stall the engine.
///
/// Counted in probes rather than wall-clock: the loop's unit is one
/// [`POST_EMIT_LAG`] sleep per sample, so a clock deadline races the
/// sleeps that drive it — overshoot enough of them (142 tests on a
/// 3-core CI runner will) and the deadline expires before
/// [`INTRUSION_QUIET_PROBES`] silent samples accumulate, declining a
/// repair that should have happened.
///
/// Must stay comfortably above [`INTRUSION_QUIET_PROBES`].
pub const INTRUSION_PROBES: u8 = 24;

/// Consecutive silent probes (of [`POST_EMIT_LAG`] each) that count as
/// "the user has stopped typing" before a repair burst goes out. The
/// product must exceed a burst's own duration: a gap merely as long as
/// one inter-key interval means the next keystroke arrives mid-repair
/// and wins the same race again.
pub const INTRUSION_QUIET_PROBES: u8 = 5;

/// How long a correction keeps typing out keystrokes the key gate held
/// back, before letting the rest reach the application on its own.
/// Covers a user who carries straight on through the correction; the
/// gate's own ceiling is the hard stop.
pub const HELD_FLUSH: Duration = Duration::from_millis(250);

/// Consecutive empty sweeps (of [`POST_EMIT_LAG`] each) that end the
/// flush. One is not enough: it is shorter than an inter-key gap, so
/// letting go on it drops whatever the user presses in the moment
/// between our last sweep and the grab actually lifting.
pub const HELD_FLUSH_QUIET_PROBES: u8 = 3;

/// SC Set-1 scancode for the `V` key (matches evdev `KEY_V` on Linux).
pub const SC_V: u32 = 0x2F;
/// SC Set-1 scancode for the `A` key (matches evdev `KEY_A`), which is
/// select-all nearly everywhere and a caret jump in the rest.
pub const SC_A: u32 = 0x1E;
/// SC Set-1 scancode for Esc, which every text field reads as "never
/// mind" — the buffer already treats it as the caret moving.
pub const SC_ESC: u32 = 0x01;
/// evdev `KEY_INSERT` — used for the Shift+Insert paste shortcut. (Insert
/// has no plain SC-1 byte; the listener reports the raw evdev code.)
pub const SC_INSERT: u32 = 110;

/// SC Set-1 scancodes of the keys that, under Ctrl or Alt, move typing to
/// another field (see `leaves_text_field`). The pages are evdev's codes.
pub const SC_TAB: u32 = 0x0F;
pub const SC_T: u32 = 0x14;
pub const SC_N: u32 = 0x31;
pub const SC_W: u32 = 0x11;
pub const SC_ENTER: u32 = 0x1C;
pub const SC_KEYPAD_ENTER: u32 = 96;
pub const SC_PAGE_UP: u32 = 104;
pub const SC_PAGE_DOWN: u32 = 109;

/// SC Set-1 scancode for the spacebar.
///
/// A layout overlay describes the 46 character keys and nothing else,
/// so the spacebar has no entry in any of them and has to be
/// special-cased wherever held keystrokes are replayed as *text* —
/// otherwise the boundary that triggered the correction is the one
/// keystroke that never comes back.
pub const SC_SPACE: u32 = 0x39;
/// SC Set-1 scancode for Backspace. Also layout-independent, and also
/// not text — it has to be re-emitted as a keypress, in order.
pub const SC_BACKSPACE: u32 = 0x0E;

/// Most keystrokes an open suggestion offer follows past its word. An
/// accept erases and retypes all of them in one burst, so past a short
/// sentence the offer is dismissed instead.
pub const MAX_SUGGESTION_TRAIL: usize = 64;
