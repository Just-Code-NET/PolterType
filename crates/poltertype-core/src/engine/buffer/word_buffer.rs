//! `WordBuffer` — the scancode-level word accumulator.

use std::time::Instant;

use super::*;
use poltertype_input::{KeyDirection, KeyEvent};
use poltertype_types::{SC_POINTER_BUTTON, WordKey};

#[derive(Debug)]
pub struct WordBuffer {
    keys: Vec<WordKey>,
    /// When the last letter arrived; listeners stamp no usable time.
    last_key_at: Option<Instant>,
    /// Keys of the most recently completed word — still on screen
    /// immediately left of `boundary_run`. Cleared whenever the
    /// screen can no longer be assumed to contain them.
    prev_word: Vec<WordKey>,
    /// Boundary keys (scancode, shift) typed since the last completed
    /// word, oldest first. Screen layout is
    /// `…<prev_word><boundary_run><keys>[caret]`.
    boundary_run: Vec<(u32, bool)>,
    /// Boundary key immediately left of the word being typed, when one
    /// was observed. `/tmp` and `foo tmp` are the same three letters to
    /// every detector; only this says which.
    lead: Option<(u32, bool)>,
    /// `lead` of the completed word in `prev_word`.
    prev_lead: Option<(u32, bool)>,
    /// Set when the current word's tracking is known-unreliable;
    /// cleared at the next boundary. See module docs.
    poisoned: bool,
    /// A word the buffer stopped recording is still on screen
    /// immediately left of the caret, so what gets typed next
    /// continues it. Converting only the part we watched would split
    /// one on-screen word across two layouts — which is why the
    /// manual hotkey refuses while this stands.
    ///
    /// Narrower than `poisoned`, which the same interruption also
    /// sets and which nothing but a boundary clears. A gesture that
    /// moves the caret *away* from that remainder ends it: the next
    /// word then starts under the caret and every key of it is ours,
    /// and refusing those left the hotkey dead after an arrow key
    /// (issue #57), and after clicking away from a window and back
    /// (issue #56).
    remainder_at_caret: bool,
    /// The user settled this word's layout by hand — the force-switch
    /// hotkey. Its completion must not get a second opinion, but unlike
    /// `poisoned` the caret is exactly where we typed it, so the word
    /// itself stays switchable. Cleared when the next word starts.
    settled: bool,
    /// Is the caret known to sit right after a boundary? False after
    /// clicks / nav / Esc / idle abandons, where the caret may be
    /// mid-word in text we never saw.
    context_clean: bool,
    /// `context_clean` at the moment the in-progress word started.
    word_clean: bool,
    /// `word_clean` of the completed word in `prev_word` (restored on
    /// backspace re-open).
    prev_clean: bool,
}

impl Default for WordBuffer {
    fn default() -> Self {
        Self {
            keys: Vec::new(),
            last_key_at: None,
            prev_word: Vec::new(),
            boundary_run: Vec::new(),
            lead: None,
            prev_lead: None,
            poisoned: false,
            remainder_at_caret: false,
            settled: false,
            // Fresh tracking starts trusted: nothing is left of the
            // caret that we could be splitting.
            context_clean: true,
            word_clean: true,
            prev_clean: true,
        }
    }
}

impl WordBuffer {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn keys(&self) -> &[WordKey] {
        &self.keys
    }

    /// Keys of the most recently completed word (valid right after
    /// [`feed`](Self::feed) returned [`WordBoundary::WordCompleted`]).
    pub fn completed(&self) -> &[WordKey] {
        &self.prev_word
    }

    /// The separator the completed word opened after, if the buffer saw
    /// one — valid at the same moment as [`Self::completed`]. `None`
    /// after a caret move, where what precedes the word is unknown.
    pub fn completed_lead(&self) -> Option<(u32, bool)> {
        self.prev_lead
    }

    /// Boundary keys typed since the last completed word, oldest
    /// first. Together with [`Self::completed`] and [`Self::keys`]
    /// this is the full screen model left of the caret — the
    /// suggestion-accept path derives its backspace count from it.
    pub fn boundary_run(&self) -> &[(u32, bool)] {
        &self.boundary_run
    }

    /// Re-point the stash after a suggestion replaced the completed
    /// word on screen, so backspacing across the boundary re-opens the
    /// *new* word. An empty vec (text-injection fallback, scancodes
    /// unknown) just drops it, same as [`Self::forget_completed`].
    pub fn replace_completed(&mut self, keys: Vec<WordKey>) {
        if keys.is_empty() {
            self.forget_completed();
        } else {
            self.prev_word = keys;
        }
    }

    pub fn poisoned(&self) -> bool {
        self.poisoned
    }

    /// Did the in-progress word start where the caret was known to be —
    /// after a boundary, rather than after a click, a shortcut or a
    /// focus change?
    pub fn word_started_clean(&self) -> bool {
        self.word_clean
    }

    /// See [`Self::remainder_at_caret`] — the manual hotkey's
    /// question, where [`Self::poisoned`] is the automatic decision's.
    pub fn remainder_at_caret(&self) -> bool {
        self.remainder_at_caret
    }

    /// Explicitly taint the in-progress word — the engine's route for
    /// keystrokes racing a correction that it could not attribute.
    /// Those keystrokes are on screen at the caret and are seeded into
    /// the buffer unplaced, which is the same hazard.
    pub fn poison(&mut self) {
        self.poisoned = true;
        self.remainder_at_caret = true;
    }

    /// The user has just placed this word's layout by hand. Skips the
    /// decision at its boundary — which could only disagree — without
    /// pretending the caret is lost: `abandon` did that, and it left
    /// the hotkey dead for every word typed afterwards until a
    /// separator arrived (issue #40).
    pub fn settle(&mut self) {
        self.settled = true;
    }

    /// Full reset to a clean, trusted state — only when the caller
    /// knows the next word can be trusted (settings reload).
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// The caret context is gone (shortcut fired, idle gap, focus
    /// change). Drops all stashes; a word in progress leaves an
    /// untracked remainder on screen, so the *next* completion is
    /// tainted.
    ///
    /// Deliberately does not touch `context_clean`: after an *idle*
    /// abandon the caret is almost certainly where it was, so the next
    /// word stays suggestion-eligible. Callers whose trigger really
    /// moves the caret pair this with [`Self::mark_context_unclean`].
    pub fn abandon(&mut self) {
        if !self.keys.is_empty() {
            self.poisoned = true;
            // Its head stays on screen at the caret, so the next keys
            // extend it rather than start a word of their own.
            self.remainder_at_caret = true;
        }
        self.settled = false;
        self.keys.clear();
        self.prev_word.clear();
        self.boundary_run.clear();
        self.lead = None;
        self.prev_lead = None;
    }

    /// The user has gone to another text field — a click, a window or
    /// tab shortcut, a send. Unlike [`Self::abandon`], what was left
    /// unfinished is behind them: the next word is watched from its
    /// first key and nothing may hold it back.
    pub fn leave(&mut self) {
        self.abandon();
        self.poisoned = false;
        self.remainder_at_caret = false;
        self.mark_context_unclean();
    }

    /// A whole word or line was deleted to the *left* of the caret
    /// (`Ctrl`/`Alt`/`Cmd`+Backspace).
    ///
    /// Like [`Self::abandon`], except that it must not taint: the taint
    /// exists to protect the next word from being spliced into an
    /// unrecorded remainder, and this is the one shortcut that erases
    /// that remainder rather than leaving it on screen. Tainting anyway
    /// left the force-switch — and auto-correction — dead for every
    /// word typed after a line was cleared, until the next space
    /// (issue #44).
    pub fn delete_word_left(&mut self) {
        self.leave();
    }

    /// The caret may now be anywhere — including mid-word in text the
    /// buffer never saw. The next word starts unclean (no suggestion
    /// tooltip) until a boundary is observed again.
    pub fn mark_context_unclean(&mut self) {
        self.context_clean = false;
    }

    /// The just-completed word no longer exists on screen (a smart
    /// command erased and replaced it). Forget it so backspace never
    /// tries to re-open it.
    pub fn forget_completed(&mut self) {
        self.prev_word.clear();
        self.boundary_run.clear();
        self.prev_lead = None;
    }

    /// Feed a [`KeyEvent`] with the character it produces under the
    /// **currently active** OS layout (`None` for scancodes with no
    /// mapping at all), plus a hint of whether the same scancode is a
    /// *letter* under any known layout — the hint is what keeps a
    /// Cyrillic word typed under en-US from splitting at every `ж`.
    pub fn feed(
        &mut self,
        ev: KeyEvent,
        produced: Option<char>,
        letter_in_any_layout: bool,
    ) -> WordBoundary {
        if ev.direction != KeyDirection::Press {
            return WordBoundary::InProgress;
        }

        match classify(ev.scancode, produced, letter_in_any_layout) {
            KeyKind::Word => {
                if self.keys.is_empty() {
                    self.word_clean = self.context_clean;
                    self.settled = false;
                    if self.boundary_run.is_empty() && !self.prev_word.is_empty() {
                        // No boundary since the previous completion can
                        // only mean that word was re-opened and fully
                        // backspaced away: it is already `keys`' ancestor
                        // and must not be re-openable behind it.
                        self.prev_word.clear();
                    }
                }
                self.last_key_at = Some(Instant::now());
                self.keys.push(WordKey {
                    scancode: ev.scancode,
                    shift: ev.modifiers.shift,
                    caps: ev.modifiers.caps,
                    timestamp_ms: ev.timestamp_ms,
                });
                WordBoundary::InProgress
            }
            KeyKind::Boundary => {
                let tainted = self.poisoned || self.settled;
                self.settled = false;
                // Any boundary re-syncs tracking: the next word is
                // observed from its first key and starts right after a
                // separator we saw, so the caret cannot be mid-word.
                self.poisoned = false;
                self.remainder_at_caret = false;
                self.context_clean = true;
                // Whatever the last separator before the next word is,
                // that word opened after it.
                let lead = self.lead.replace((ev.scancode, ev.modifiers.shift));
                if self.keys.is_empty() {
                    // A consecutive boundary (double space, ". ") — or
                    // one with no word in front of it at all, like a
                    // lone `№`. Recorded either way: the run is the
                    // screen model left of the caret, and the manual
                    // hotkey converts its last key when there is no
                    // word to convert (issue #52). While it also guards
                    // a stashed word, a taint or an overlong run means
                    // that word can no longer be trusted.
                    if tainted && !self.prev_word.is_empty() {
                        self.forget_completed();
                    } else if self.boundary_run.len() < MAX_BOUNDARY_RUN {
                        self.boundary_run.push((ev.scancode, ev.modifiers.shift));
                    } else if self.prev_word.is_empty() {
                        // Nothing to guard, so the cap is only about
                        // memory: keep the newest, since the last
                        // separator is the one the hotkey acts on.
                        self.boundary_run.remove(0);
                        self.boundary_run.push((ev.scancode, ev.modifiers.shift));
                    } else {
                        self.forget_completed();
                    }
                    return WordBoundary::InProgress;
                }
                let started_clean = self.word_clean;
                self.prev_word = std::mem::take(&mut self.keys);
                self.prev_clean = started_clean;
                self.prev_lead = lead;
                self.boundary_run.clear();
                self.boundary_run.push((ev.scancode, ev.modifiers.shift));
                if tainted {
                    // Never re-open (or auto-correct) a word we only
                    // partially observed.
                    self.forget_completed();
                }
                WordBoundary::WordCompleted {
                    boundary_scancode: ev.scancode,
                    boundary_shift: ev.modifiers.shift,
                    tainted,
                    started_clean,
                }
            }
            KeyKind::Backspace if ev.kernel_repeat => {
                // How many characters the hold really took is the
                // compositor's count, not ours, so the caret may have
                // stopped anywhere in the text we tracked — mid-word
                // included. A word typed next may continue that
                // remainder; a later repeat on the emptied buffer
                // proves nothing about how far the screen got, so it
                // must not clear the taint the way a tap does.
                if !self.keys.is_empty() || !self.boundary_run.is_empty() {
                    self.abandon();
                    self.poison();
                }
                self.context_clean = false;
                self.lead = None;
                WordBoundary::Abandoned
            }
            KeyKind::Backspace => {
                if self.keys.pop().is_some() {
                    return WordBoundary::InProgress;
                }
                if self.boundary_run.pop().is_some() {
                    if self.boundary_run.is_empty() {
                        // Last separator gone: the caret now touches the
                        // previous word, so re-open it with its
                        // start-trust restored.
                        self.keys = std::mem::take(&mut self.prev_word);
                        self.word_clean = self.prev_clean;
                        self.lead = self.prev_lead.take();
                    }
                    return WordBoundary::InProgress;
                }
                // Deleting text the buffer never saw: everything left of
                // the caret is unknown from here on, so the engine must
                // drop caret-dependent state too — hence `Abandoned`.
                //
                // Deliberately no poison: `keys` is empty here by
                // construction, so there is no half-seen word to protect
                // and the flag could only reach the *next* word — which
                // is watched from its first key. Poisoning it left every
                // word typed after a rubbed-out line uncorrectable.
                //
                // An *inherited* taint goes for the same reason: the
                // remainder it stands for sat left of the caret, and
                // the user has just rubbed out past it (issue #44).
                self.poisoned = false;
                self.remainder_at_caret = false;
                self.context_clean = false;
                self.lead = None;
                WordBoundary::Abandoned
            }
            KeyKind::Discard => WordBoundary::InProgress,
            // A click right on the heels of a letter may have landed
            // inside the word being typed; one that comes later is
            // the user going somewhere else.
            KeyKind::EndAndDiscard
                if ev.scancode == SC_POINTER_BUTTON
                    && self
                        .last_key_at
                        .is_none_or(|at| at.elapsed() >= CLICK_WHILE_TYPING) =>
            {
                self.leave();
                WordBoundary::Abandoned
            }
            KeyKind::EndAndDiscard => {
                // Nav / Esc — the caret genuinely moved, and
                // may now sit mid-word in text we never observed.
                self.abandon();
                // Away from the remainder `abandon` just left behind,
                // which is the whole difference from a shortcut or an
                // idle gap: what gets typed next is a word of its own,
                // wherever the caret landed, and the manual hotkey can
                // measure it (issues #56, #57).
                self.remainder_at_caret = false;
                self.mark_context_unclean();
                WordBoundary::Abandoned
            }
        }
    }
}
