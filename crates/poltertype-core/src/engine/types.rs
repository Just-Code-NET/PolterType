//! Plain data carried around by the engine: hotkey chords, the
//! stashed last word, and the correction-window drain summary.

use std::time::Instant;

use poltertype_input::{KeyEvent, ReplayKey};
use poltertype_layout::LayoutId;
use poltertype_types::WordKey;

use super::enums::{Binding, ModRole, SuggestionAction};

/// One correction, described in full: what to delete, what to type in
/// its place, and under which layout.
///
/// Named fields because four of these are `&str`/`&LayoutId` pairs that
/// transpose silently — a swapped `from`/`to` compiles, type-checks, and
/// then deletes the wrong number of characters under the wrong layout.
pub struct Correction<'a> {
    /// Layout the text was typed under. Equal to [`Self::to`] for a
    /// same-layout replacement (a spelling suggestion), and that
    /// equality is what the emitter keys "is this a switch?" off.
    pub from: &'a LayoutId,
    pub to: &'a LayoutId,
    /// What is on screen now — for the event payload and the log.
    pub original: &'a str,
    pub corrected: &'a str,
    /// How many characters to delete before typing the replacement.
    pub backspaces: usize,
    /// Why this is happening, for the log and the emitted event.
    pub reason: &'a str,
    pub play_sound: bool,
    /// Scancodes to replay, when the replacement can be typed as keys
    /// rather than injected as text.
    pub replay_keys: Option<&'a [ReplayKey]>,
    /// How many pointer presses the absorb machinery may swallow
    /// instead of reading as "the caret moved". Zero everywhere except
    /// a tooltip-click accept, where exactly one physical click — the
    /// one that hit the tooltip, an overlay the app below never saw —
    /// is still in flight in the key stream.
    pub pointer_click_allowance: usize,
}

/// An accepted suggestion, worked out down to what the emitter needs.
/// Separate from applying it so every reason to decline lands before
/// anything reaches the screen.
pub struct PlannedReplacement {
    pub target_layout: LayoutId,
    /// On-screen characters to delete: the word and its whole trail.
    pub backspaces: usize,
    /// The full replacement as rendered text — event payload, and the
    /// body of the text-injection fallback.
    pub corrected: String,
    /// Scancodes for the replacement, when it can be typed rather than
    /// injected.
    pub replay: Option<Vec<ReplayKey>>,
    pub reason: &'static str,
    /// The replacement word in scancode form under the target layout,
    /// used to re-point the word buffer's stash so backspacing across
    /// the boundary re-opens the right thing. `None` when the layout
    /// cannot type every character and text injection was used.
    pub replacement_keys: Option<Vec<WordKey>>,
    /// See [`TrailReplay::stash_stale`].
    pub stash_stale: bool,
}

/// A resolved hotkey chord matched against the raw key stream.
///
/// `scancode` is Win SC Set-1. Modifier fields match exactly: extra
/// held modifiers do *not* match, so `Ctrl+Shift+Space` never fires on
/// `Ctrl+Shift+Alt+Space`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Chord {
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
    pub meta: bool,
    pub scancode: u32,
}

/// A set of modifier roles — the whole of a modifier-only chord.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ModSet {
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
    pub meta: bool,
}

impl ModSet {
    pub const NONE: Self = Self {
        ctrl: false,
        shift: false,
        alt: false,
        meta: false,
    };

    pub fn is_empty(self) -> bool {
        self == Self::NONE
    }

    pub fn count(self) -> usize {
        usize::from(self.ctrl)
            + usize::from(self.shift)
            + usize::from(self.alt)
            + usize::from(self.meta)
    }

    #[must_use]
    pub fn with(mut self, role: ModRole) -> Self {
        *self.slot(role) = true;
        self
    }

    #[must_use]
    pub fn without(mut self, role: ModRole) -> Self {
        *self.slot(role) = false;
        self
    }

    pub fn contains(self, role: ModRole) -> bool {
        match role {
            ModRole::Ctrl => self.ctrl,
            ModRole::Shift => self.shift,
            ModRole::Alt => self.alt,
            ModRole::Meta => self.meta,
        }
    }

    fn slot(&mut self, role: ModRole) -> &mut bool {
        match role {
            ModRole::Ctrl => &mut self.ctrl,
            ModRole::Shift => &mut self.shift,
            ModRole::Alt => &mut self.alt,
            ModRole::Meta => &mut self.meta,
        }
    }
}

/// A hotkey made of modifier keys alone — the Punto / Caramba gesture
/// the hands already know (issue #32).
///
/// It cannot be an OS-level grab: `HotKey` needs a key code, and there
/// is no key here. It is matched off the raw key stream on every
/// backend instead, under the rule that keeps `Ctrl+C` from firing it:
/// the chord acts on *release*, and only if nothing else was pressed
/// while the modifiers were down.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModChord {
    pub mods: ModSet,
    /// Two taps rather than one — `Shift+Shift`. A single lone Shift is
    /// deliberately not offered: Shift+click is invisible to us on
    /// Windows and macOS, so a one-tap binding would fire on a
    /// selection.
    pub double_tap: bool,
}

/// The two engine hotkeys, resolved to key-stream bindings. `None`
/// means "not matched here" — either unbound, or held by the OS-level
/// grab, which never coexists with a key-stream match for the same
/// hotkey.
#[derive(Debug, Clone, Copy, Default)]
pub struct KeystreamHotkeys {
    pub pause: Option<Binding>,
    pub switch_last: Option<Binding>,
    /// The same two chords where an OS-level grab owns them instead:
    /// never matched here, only recognised. A correction has to be able
    /// to tell its own trigger — held down, autorepeating — from the
    /// user typing a shortcut, and on that path nothing else says what
    /// the trigger was. See `SwitcherEngine::is_own_hotkey_press`.
    ///
    /// `[pause, switch_last]`, in that order, mirroring the two fields
    /// above.
    pub grabbed: [Option<Chord>; 2],
}

impl KeystreamHotkeys {
    /// Every ordinary chord in force, wherever it is matched. Skips the
    /// modifier-only bindings: they fire on release and have no key of
    /// their own to hold down or repeat.
    /// The force-switch chord alone, wherever it is matched. Its own
    /// key press has to be told from an ordinary shortcut: see
    /// `SwitcherEngine::handle_key`.
    pub fn switch_chord(&self) -> Option<Chord> {
        match self.switch_last {
            Some(Binding::Key(c)) => Some(c),
            _ => self.grabbed[1],
        }
    }

    pub fn chords(&self) -> impl Iterator<Item = Chord> + '_ {
        self.matched_chords()
            .chain(self.grabbed.into_iter().flatten())
    }

    /// The chords this engine matches off the key stream itself — the
    /// ones whose *releases* it is guaranteed to see.
    ///
    /// A chord an OS grab owns is deliberately not here. On X11 the
    /// passive grab becomes active on the press, and from that moment
    /// the key's raw events stop being delivered to anyone but the
    /// grabbing client: the press arrives, the release never does.
    /// Measured on Cinnamon X11, 2026-08-29 — a latch fed from
    /// `chords()` was set by every press and cleared by nothing.
    pub fn matched_chords(&self) -> impl Iterator<Item = Chord> + '_ {
        [self.pause, self.switch_last]
            .into_iter()
            .flatten()
            .filter_map(|b| match b {
                Binding::Key(c) => Some(c),
                Binding::Mods(_) => None,
            })
    }
}

/// Per-chord rising-edge tracking. evdev reports autorepeat as repeated
/// presses, so we latch on the first press and only re-arm on release —
/// one fire per physical keypress, no matter how long it's held.
#[derive(Default)]
pub struct ChordState {
    pub pause: BindingState,
    pub switch: BindingState,
    /// One latch per digit key 1..=9 for the suggestion-accept chord.
    pub suggest_digit_down: [bool; 9],
    /// The scancode of the hotkey key the user is physically holding,
    /// latched by the press that matched a chord and cleared by that
    /// key's release. Covers chords an OS grab owns too, which nothing
    /// else here tracks. See `SwitcherEngine::track_trigger_key`.
    pub trigger_down: Option<u32>,
    /// The accept chord's modifiers while its replacement waits for
    /// them to come up. Set by the chord, cleared once the accept is
    /// done with.
    pub accept_mods: Option<AcceptModifiers>,
}

/// Everything one hotkey has to remember between key events.
#[derive(Default)]
pub struct BindingState {
    pub key_down: bool,
    pub mods: ModTapState,
}

/// The modifier-only chord's view of one hold: what came down, whether
/// anything else did, and when it started.
#[derive(Default)]
pub struct ModTapState {
    /// Modifier keys physically down right now.
    pub down: ModSet,
    /// Every modifier seen during this hold — a chord is judged on what
    /// was held together, not on what is left at the last release.
    pub peak: ModSet,
    /// A non-modifier key (or a mouse button, where we see them) was
    /// pressed during the hold, so this is a shortcut, not a tap.
    pub dirty: bool,
    /// When the hold began. `None` while no modifier is down.
    pub started: Option<Instant>,
    /// When the previous qualifying tap ended, for the double-tap gap.
    pub last_tap: Option<Instant>,
}

/// Modifier half of the suggestion-accept chord, parsed once at offer
/// time from `[suggestions].accept_modifiers`. Matched exactly, like
/// [`Chord`]: extra held modifiers do not fire.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AcceptModifiers {
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
    pub meta: bool,
}

impl AcceptModifiers {
    /// Parse `"Ctrl+Shift"`-style strings. `None` for empty / junk
    /// input (keyboard accept disabled), and for the modifier-less
    /// case — bare digits must never trigger replacements.
    pub fn parse(s: &str) -> Option<Self> {
        let mut m = Self {
            ctrl: false,
            shift: false,
            alt: false,
            meta: false,
        };
        for part in s.split('+').map(str::trim).filter(|p| !p.is_empty()) {
            match part.to_ascii_lowercase().as_str() {
                "ctrl" | "control" => m.ctrl = true,
                "shift" => m.shift = true,
                "alt" | "option" => m.alt = true,
                "meta" | "super" | "cmd" | "win" => m.meta = true,
                _ => return None,
            }
        }
        (m.ctrl || m.alt || m.meta).then_some(m)
    }
}

/// One entry of a suggestion offer, as shown in the tooltip.
#[derive(Debug, Clone)]
pub struct SuggestionEntry {
    /// For [`SuggestionAction::Replace`]: the replacement text,
    /// capitalised to match the typed token. For
    /// [`SuggestionAction::AddToDictionary`]: the typed word itself
    /// (the UI shows its own label; the text rides along so the
    /// accept path knows what to add).
    pub text: String,
    /// `Some(layout)` when applying this entry also switches the
    /// keyboard layout — the below-confidence-threshold cross-layout
    /// candidate, offered here instead of auto-applied.
    pub switch_to: Option<LayoutId>,
    pub action: SuggestionAction,
}

/// A suggestion offer awaiting the user's accept.
#[derive(Debug, Clone)]
pub struct PendingSuggestion {
    /// Ties accepts/dismissals to this exact offer.
    pub generation: u64,
    pub keys: Vec<poltertype_types::WordKey>,
    pub rendered: String,
    pub layout: LayoutId,
    pub entries: Vec<SuggestionEntry>,
    /// Everything typed right of the word since, oldest first: the
    /// punctuation glued to it, its separator, and any words after.
    /// An accept erases and retypes all of it.
    pub trail: Vec<TrailKey>,
    /// Accepts after this instant are ignored (the tooltip is gone).
    pub deadline: std::time::Instant,
    /// Parsed accept chord; `None` = click-to-apply only.
    pub accept: Option<AcceptModifiers>,
    /// `F1`..`F9` accept this offer — claimed from the application, so
    /// only ever set where the listener can claim.
    pub function_keys: bool,
    /// `Down` / `Up` / `Enter` navigate this offer. Claimed likewise.
    pub arrows: bool,
    /// The row the arrows have highlighted, if any yet.
    pub highlight: Option<usize>,
    /// Raised by the Enter guard for a word still being typed: no
    /// separator follows it, and any key typed after dismisses the
    /// offer instead of extending a trail.
    pub in_progress: bool,
    /// Set by a pointer press while the buffer still agreed with the
    /// trail: a click *on the tooltip* abandons the buffer without
    /// moving the caret, and its `Accepted` event arrives a beat later.
    /// Accepts after this instant can no longer rely on that.
    pub click_grace_until: Option<std::time::Instant>,
}

/// One keystroke of [`PendingSuggestion::trail`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TrailKey {
    pub key: WordKey,
    /// The buffer read it as part of a word rather than a separator.
    pub word: bool,
}

/// A suggestion trail as it is typed back after the replacement.
#[derive(Debug, Clone)]
pub struct TrailReplay {
    /// `None` once some character has no key in the target layout: the
    /// whole replacement then goes out as text.
    pub keys: Option<Vec<ReplayKey>>,
    pub text: String,
    /// The buffer's stash no longer matches the screen in scancodes —
    /// a separator or a kept word was retyped on other keys.
    pub stash_stale: bool,
}

#[derive(Debug, Clone)]
pub struct LastWord {
    pub keys: Vec<poltertype_types::WordKey>,
    pub rendered: String,
    pub layout: LayoutId,
    /// The key that closed the word, or `None` while it is still being
    /// typed — which is when most people reach for the manual hotkey,
    /// having arrived from Punto Switcher or Caramba where the gesture
    /// acts on the word under the fingers.
    pub boundary: Option<WordBoundaryKey>,
    /// The layout the engine's own correction moved this word to, once
    /// it has landed on screen; `None` while the word still reads as
    /// typed. This is how the manual switch-last hotkey tells its two
    /// situations apart: `None` means apply the switch the engine
    /// declined, `Some` means undo the one it made.
    pub corrected_to: Option<LayoutId>,
    /// Whether the layout the word currently reads in was chosen by the
    /// user's own hotkey rather than by the engine. It is what keeps a
    /// second press from "undoing" a correction nobody made: the first
    /// press undoes and teaches, every press after it rotates on.
    pub user_placed: bool,
}

/// The separator that closed a word, kept so a correction can put an
/// identical one back.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WordBoundaryKey {
    /// The character itself. The corrector backspaces over it and
    /// re-emits a copy.
    pub ch: char,
    /// Scancode + shift, for faithful replay. Enter/Tab are substituted
    /// with Space at replay time — re-pressing those would submit a
    /// line or move focus.
    pub scancode: u32,
    pub shift: bool,
}

/// Result of one non-blocking sweep over the key channel during a
/// correction. See [`SwitcherEngine::drain_correction_window`].
#[derive(Default)]
pub struct WindowDrain {
    /// Plain word-key presses, in arrival order.
    pub word_keys: Vec<KeyEvent>,
    /// First boundary press encountered (drain stops there).
    pub resume: Option<KeyEvent>,
    /// Backspace / nav / click / shortcut seen — screen state unclear.
    pub suspicious: bool,
    /// The press that set `suspicious`, when it is one we could still
    /// re-emit (Backspace, arrows, Esc, Enter/Tab): a held correction
    /// swallowed it before the application saw it. `None` for shortcuts
    /// and pointer presses, which have no faithful reproduction.
    pub stopper: Option<KeyEvent>,
    /// Any non-echo user press seen at all (quiet-probe signal).
    pub saw_user_press: bool,
}

/// RAII hold on the user's keyboard for one emission burst. Held keys
/// still reach the engine — they just do not reach the focused
/// application until this is dropped. The backend enforces its own
/// ceiling on top, so even a leak here cannot leave the keyboard dead.
pub struct HeldKeys<'a> {
    gate: &'a poltertype_input::KeyGate,
    active: bool,
}

impl<'a> HeldKeys<'a> {
    /// Ask the gate to hold. `active()` reports whether it actually is
    /// — callers must stay correct when it isn't.
    pub fn acquire(gate: &'a poltertype_input::KeyGate) -> Self {
        Self {
            gate,
            active: gate.hold(),
        }
    }

    pub fn active(&self) -> bool {
        self.active
    }

    /// Let the user's keys through again, before the guard goes out of
    /// scope. Idempotent.
    pub fn release(&mut self) {
        if self.active {
            self.gate.release();
            self.active = false;
        }
    }
}

impl Drop for HeldKeys<'_> {
    fn drop(&mut self) {
        self.release();
    }
}

/// The word the Enter guard is holding an Enter for. No `Debug`: it
/// carries typed text.
#[derive(Clone)]
pub struct GuardedWord {
    pub keys: Vec<WordKey>,
    pub rendered: String,
    /// The layout the word was typed in.
    pub layout: LayoutId,
    /// The layout the detectors say it was meant for.
    pub target: LayoutId,
    /// The word as it reads in `target`.
    pub corrected: String,
}

/// What the Enter guard knows between keystrokes.
#[derive(Default)]
pub struct EnterGuardState {
    /// Set while the in-progress word looks wrong and the Enter is
    /// claimed for it.
    pub armed: Option<GuardedWord>,
    /// The word an Enter was already held for, as scancodes: its next
    /// Enter goes through, until the word changes.
    pub spent: Option<Vec<(u32, bool)>>,
}
