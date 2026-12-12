//! The `SwitcherEngine` struct: state fields and construction.
//! Behaviour lives in the sibling files, one `impl` per concern.

use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::time::Instant;

use crossbeam_channel::Sender;
use parking_lot::{Mutex, RwLock};
use poltertype_detect::{Detector, SuggestionProvider};
use poltertype_input::{Clipboard, FocusTracker, KeyEmitter, KeyGate};
use poltertype_layout::{LayoutId, LayoutSwitcher};
use poltertype_types::Modifiers;

use crate::audio::AudioPlayer;
use crate::commands::WordHistory;
use crate::engine::enums::SwitcherEvent;
use crate::engine::types::{
    ChordState, EnterGuardState, KeystreamHotkeys, LastWord, PendingSuggestion,
};
use crate::layouts::LayoutDb;
use crate::settings::SettingsStore;

use super::types::EngineDeps;

pub struct SwitcherEngine {
    pub(super) settings: Arc<SettingsStore>,
    pub(super) layouts: Arc<LayoutDb>,
    pub(super) detectors: Vec<Box<dyn Detector>>,
    pub(super) layout_switcher: Arc<dyn LayoutSwitcher>,
    pub(super) key_emitter: Arc<dyn KeyEmitter>,
    /// The system clipboard, when this session lets a windowless
    /// process reach one. `None` is not a failure state — it is most of
    /// the desktops PolterType runs on answering honestly, and the
    /// selection path checks it before it touches anybody's text.
    pub(super) clipboard: Option<Arc<dyn Clipboard>>,
    /// Holds the user's keystrokes back while a correction burst is on
    /// the wire. A no-op gate (every platform but Linux/evdev, and
    /// stacks where grabbing would gag us instead) leaves the engine on
    /// its absorb-and-repair path.
    pub(super) key_gate: KeyGate,
    /// Modifiers the user was holding as of the last event we saw. A
    /// correction fired *by* a chord must let them go before replaying:
    /// under a held `Ctrl` every replayed key arrives as a shortcut and
    /// nothing is typed.
    pub(super) held_modifiers: RwLock<Modifiers>,
    /// Non-modifier keys the user is holding right now, with when each
    /// went down — what the correction waits on before it emits. See
    /// [`SwitcherEngine::keys_held`].
    pub(super) keys_down: Mutex<Vec<(u32, Instant)>>,
    pub(super) focus_tracker: Arc<dyn FocusTracker>,
    pub(super) audio: Arc<AudioPlayer>,
    pub(super) out_tx: Sender<SwitcherEvent>,
    pub(super) paused: Arc<RwLock<bool>>,
    /// The last few completed words, so a smart-command trigger can span
    /// more than one (`best regards`). Bounded by length, idle timeout
    /// and focus change, because this is the one place the engine holds
    /// more of the user's text than the word being typed. See
    /// [`crate::commands::phrase`].
    pub(super) word_history: Arc<RwLock<WordHistory>>,
    /// Buffer of the previous fully-completed word (for "switch-last").
    pub(super) last_word: Arc<RwLock<Option<LastWord>>>,
    /// When the last force-switch finished. See [`FORCE_SWITCH_REARM`].
    pub(super) last_force_switch: RwLock<Option<Instant>>,
    /// What each keystream chord has seen so far. Engine state rather
    /// than the run loop's, because key events reach us by two paths:
    /// the loop, and the correction window reading the channel
    /// directly. A latch only one of them can clear sticks down — see
    /// [`SwitcherEngine::observe_swallowed_release`].
    pub(super) chord_state: Mutex<ChordState>,
    /// Layout in effect when the in-progress word's first key arrived.
    ///
    /// The buffer holds scancodes, so what a word *reads* as depends on
    /// the layout active while it was typed — and the user may have
    /// switched by hand since. Without this stamp `decide` reads the
    /// word under whatever is active at the boundary, finds gibberish
    /// where the screen holds good text, and "corrects" it: retyping the
    /// word and dragging the layout off the one the user just chose.
    ///
    /// `None` when the OS could not be asked, read as "assume it never
    /// changed".
    pub(super) word_layout: RwLock<Option<LayoutId>>,
    /// Until when [`Self::word_layout`] is still provisional: set when a
    /// word starts after a click, a shortcut or a focus change, and read
    /// again, past any cache, on each key of the word before it lapses.
    /// See [`FOCUS_SETTLE`](crate::engine::consts::FOCUS_SETTLE).
    pub(super) word_layout_settles_at: RwLock<Option<Instant>>,
    /// The stamp [`Self::word_layout`] held before the settle re-read
    /// replaced it. Set when the layout moved under a word that started
    /// right after the focus changed: the keys typed before the move
    /// sit on screen under this layout, the rest under the new one, and
    /// nothing says where the line falls.
    pub(super) word_layout_replaced: RwLock<Option<LayoutId>>,
    /// Expected echoes of our own injected keystrokes: the scancode of
    /// every *press* the emitter put on the wire, oldest first, each
    /// with an expiry deadline.
    ///
    /// keyd and friends proxy our events through their own virtual
    /// keyboard, stripping the `injected` marker; left unguarded the
    /// engine reads its own replay back, corrects it again, and spirals
    /// into a backspace+space loop.
    ///
    /// Match-and-consume rather than a blanket suppression window:
    /// suppressing everything for 300–400 ms ate the first real
    /// keystrokes of the next word for fast typists, so the next
    /// correction under-counted its backspaces and left the leading
    /// characters behind.
    ///
    /// Releases are exempt: they are state-neutral downstream, and
    /// remappers sometimes filter ours, which would desync the queue.
    pub(super) expected_echo: Mutex<VecDeque<(u32, Instant)>>,
    /// Hotkey chords matched directly off the key stream. Empty unless
    /// the app enables them (Wayland) via
    /// [`EngineCommand::SetKeystreamHotkeys`](crate::engine::enums::EngineCommand::SetKeystreamHotkeys).
    pub(super) keystream_hotkeys: RwLock<KeystreamHotkeys>,
    /// Spelling-suggestion provider (`None` = feature not wired /
    /// disabled at construction). See `docs/PLAN.md` §3.8.B — this is
    /// the suggestion seam the AI subsystem can later replace.
    pub(super) suggester: Option<Arc<dyn SuggestionProvider>>,
    /// The one in-flight suggestion offer, if any. Generation-stamped
    /// so a stale tooltip click can never replace the wrong word.
    pub(super) pending_suggestion: Mutex<Option<PendingSuggestion>>,
    /// Monotonic stamp source for [`PendingSuggestion::generation`].
    pub(super) suggestion_generation: AtomicU64,
    /// Deadline before which auto-correction is suppressed because the
    /// user just pasted (Ctrl+V / Ctrl+Shift+V / Shift+Insert).
    ///
    /// A paste is not typing and must never be retyped into another
    /// layout, but on Wayland a compositor or remapper can replay the
    /// inserted text through a virtual keyboard, indistinguishable from
    /// human typing event by event. Hence a window rather than a filter.
    /// The buffer keeps tracking, so correction resumes the moment it
    /// lapses.
    pub(super) paste_guard_until: RwLock<Instant>,
    /// What the Enter guard is holding an Enter for. See
    /// `enter_guard.rs`.
    pub(super) enter_guard: Mutex<EnterGuardState>,
}

impl SwitcherEngine {
    pub fn new(deps: EngineDeps) -> Self {
        let EngineDeps {
            settings,
            layouts,
            detectors,
            layout_switcher,
            key_emitter,
            clipboard,
            key_gate,
            focus_tracker,
            audio,
            out_tx,
            suggester,
        } = deps;
        let start_paused = settings.snapshot().general.paused;
        Self {
            settings,
            layouts,
            detectors,
            layout_switcher,
            key_emitter,
            clipboard,
            key_gate,
            held_modifiers: RwLock::new(Modifiers::NONE),
            keys_down: Mutex::new(Vec::new()),
            focus_tracker,
            audio,
            out_tx,
            paused: Arc::new(RwLock::new(start_paused)),
            word_history: Arc::new(RwLock::new(WordHistory::default())),
            last_word: Arc::new(RwLock::new(None)),
            last_force_switch: RwLock::new(None),
            chord_state: Mutex::new(ChordState::default()),
            word_layout: RwLock::new(None),
            word_layout_settles_at: RwLock::new(None),
            word_layout_replaced: RwLock::new(None),
            expected_echo: Mutex::new(VecDeque::new()),
            keystream_hotkeys: RwLock::new(KeystreamHotkeys::default()),
            suggester,
            pending_suggestion: Mutex::new(None),
            suggestion_generation: AtomicU64::new(0),
            paste_guard_until: RwLock::new(Instant::now()),
            enter_guard: Mutex::new(EnterGuardState::default()),
        }
    }

    pub fn paused(&self) -> bool {
        *self.paused.read()
    }
}
