//! The Enter guard: an Enter that would send a line whose last word
//! reads as the wrong layout is kept from the application, and the user
//! is asked — or the word is simply fixed — before it goes.
//!
//! Only a listener that can keep one key back can do this at all (the
//! same capability as the tooltip's arrow navigation), and it has to
//! decide *before* the key arrives: the hook cannot wait for a verdict.
//! So the verdict runs after every keystroke, ahead of any Enter, and
//! the Enter is claimed only while the word being typed looks wrong.
//! An Enter that is not claimed is never touched.
//!
//! A held Enter is not replayed. The guard answers by showing an offer
//! or by converting the word, and the user's *next* Enter goes through:
//! the word it was held for is remembered as spent until it changes.

use std::time::{Duration, Instant};

use crossbeam_channel::Receiver;
use poltertype_detect::{Verdict, letters_only_lower, looks_like_code_token};
use poltertype_input::{ClaimKey, ClaimSet, KeyEvent};
use poltertype_layout::LayoutId;
use poltertype_types::WordKey;
use tracing::debug;

use crate::engine::buffer::WordBuffer;
use crate::engine::enums::{SuggestionAction, SwitcherEvent};
use crate::engine::heuristics::{
    app_is_disabled, is_layout_eligible, is_structural_boundary, looks_like_all_caps,
    render_for_code_check,
};
use crate::engine::types::{GuardedWord, LastWord, PendingSuggestion, SuggestionEntry};
use crate::settings::{EnterGuard, Settings};

use super::engine::SwitcherEngine;

/// How long an armed Enter stays claimed without another keystroke
/// refreshing it. The listener enforces it, so an engine that wedges
/// costs the user Enter for this long, never the session.
const ARM_TTL: Duration = Duration::from_secs(10);

/// Shorter words are not worth stopping anybody for.
const MIN_LETTERS: usize = 3;

fn screen_of(keys: &[WordKey]) -> Vec<(u32, bool)> {
    keys.iter().map(|k| (k.scancode, k.shift)).collect()
}

impl SwitcherEngine {
    /// Re-judge the word under the caret and claim or release the Enter
    /// accordingly. Called after every event the run loop handles.
    pub(super) fn refresh_enter_guard(&self, buffer: &WordBuffer) {
        let mode = self
            .settings
            .read_with(|s| EnterGuard::from_config(&s.engine.enter_guard));
        if mode == EnterGuard::Off || !self.key_gate.can_claim() {
            let was_armed = self.enter_guard.lock().armed.take().is_some();
            if was_armed {
                self.sync_claims(None);
            }
            return;
        }
        let screen = screen_of(buffer.keys());
        let spent = {
            let mut st = self.enter_guard.lock();
            if st.spent.as_ref().is_some_and(|s| *s != screen) {
                st.spent = None;
            }
            st.spent.is_some()
        };
        let verdict = if spent {
            None
        } else {
            self.judge_in_progress_word(buffer)
        };
        self.enter_guard.lock().armed = verdict;
        self.sync_claims(None);
    }

    /// Claim what the offer on screen needs plus, while the guard is
    /// armed, the Enter. `pending` is the offer when the caller holds
    /// the slot (or has not stored it yet); `None` reads the slot.
    pub(super) fn sync_claims(&self, pending: Option<&PendingSuggestion>) {
        let mut keys = ClaimSet::default();
        let mut until = Instant::now();
        let mut add_offer = |p: &PendingSuggestion| {
            keys = Self::suggestion_claim_set(p);
            until = p.deadline;
        };
        match pending {
            Some(p) => add_offer(p),
            None => {
                if let Some(p) = self.pending_suggestion.lock().as_ref() {
                    add_offer(p);
                }
            }
        }
        if self.enter_guard.lock().armed.is_some() {
            keys = keys.with(ClaimKey::Enter);
            until = until.max(Instant::now() + ARM_TTL);
        }
        if keys.is_empty() {
            self.key_gate.release_claim();
        } else {
            self.key_gate.claim(keys, until);
        }
    }

    /// Does the word still being typed read as the wrong layout, and
    /// which layout was meant? The pre-filters mirror `decide`'s, minus
    /// everything about a boundary key and with no event sent for a
    /// word that is merely examined; unlike `decide` a verdict below the
    /// confidence threshold counts — an Enter is exactly where the
    /// engine's own caution should hand over to the user's.
    fn judge_in_progress_word(&self, buffer: &WordBuffer) -> Option<GuardedWord> {
        if buffer.keys().is_empty() || buffer.poisoned() {
            return None;
        }
        if *self.paused.read() || Instant::now() < *self.paste_guard_until.read() {
            return None;
        }
        let word = self.word_in_progress(buffer)?;
        let current = self.layout_switcher.current().ok()?;
        if word.layout != current {
            return None;
        }
        let snap = self.settings.snapshot();
        let stripped = letters_only_lower(&word.rendered);
        if stripped.chars().count() < MIN_LETTERS.max(snap.engine.min_word_length)
            || snap.exceptions.is_whitelisted(&stripped)
            || word.rendered.starts_with('-')
            || (snap.engine.suppress_for_all_caps && looks_like_all_caps(&word.rendered))
        {
            return None;
        }
        let lead = buffer.boundary_run().last().and_then(|&(sc, shift)| {
            self.layouts.get(&current).and_then(|m| {
                m.translate_key(WordKey {
                    scancode: sc,
                    shift,
                    caps: false,
                    timestamp_ms: 0,
                })
            })
        });
        if lead.is_some_and(is_structural_boundary) {
            return None;
        }
        if let Some(exe) = self.focus_tracker.focused_exe()
            && app_is_disabled(&exe, &snap.exceptions.disabled_apps)
        {
            return None;
        }
        if snap.engine.suppress_in_identifiers {
            let cleaned =
                render_for_code_check(&word.keys, &current, &self.layouts, &word.rendered);
            if looks_like_code_token(&cleaned) {
                return None;
            }
        }
        let os_active = self.layout_switcher.list_active().ok();
        let candidates: Vec<(LayoutId, String)> = self
            .layouts
            .iter()
            .filter(|(id, _)| {
                is_layout_eligible(
                    id,
                    &current,
                    &snap.languages.active,
                    &snap.languages.ignored,
                    os_active.as_deref(),
                )
            })
            .map(|(id, m)| (id.clone(), m.translate_buffer(&word.keys)))
            .collect();
        let ctx = poltertype_detect::DetectionContext {
            current_layout: &current,
            candidates: &candidates,
            recent_context: "",
        };
        let verdict = self
            .detectors
            .iter()
            .map(|d| d.judge(&ctx))
            .find(|v| !matches!(v, Verdict::NoOpinion))?;
        let Verdict::Switch(v) = verdict else {
            return None;
        };
        if v.best_layout == current {
            return None;
        }
        let corrected = candidates
            .iter()
            .find(|(l, _)| *l == v.best_layout)
            .map(|(_, t)| t.clone())?;
        Some(GuardedWord {
            keys: word.keys,
            rendered: word.rendered,
            layout: current,
            target: v.best_layout,
            corrected,
        })
    }

    /// An Enter arrived that the listener kept from the application.
    pub(super) fn guard_held_enter(
        &self,
        scancode: u32,
        buffer: &mut WordBuffer,
        key_rx: &Receiver<KeyEvent>,
    ) {
        let word = self.enter_guard.lock().armed.take();
        let Some(word) = word else {
            debug!("held Enter found nothing armed — the word changed under it");
            return;
        };
        let screen = screen_of(&word.keys);
        if screen_of(buffer.keys()) != screen {
            debug!("held Enter dropped: the buffer no longer holds the armed word");
            return;
        }
        self.enter_guard.lock().spent = Some(screen);
        self.sync_claims(None);
        let snap = self.settings.snapshot();
        match EnterGuard::from_config(&snap.engine.enter_guard) {
            EnterGuard::Off => {}
            EnterGuard::Ask => self.offer_guard_fix(&word, &snap),
            EnterGuard::Fix => {
                self.dismiss_suggestions(None);
                // The grab that kept the Enter back delivers every key
                // to us until it comes up — our Backspaces included. The
                // correction waits for that release, as an accept does.
                self.chord_state.lock().trigger_down = Some(scancode);
                self.switch_word_to(
                    Self::last_word_of(&word),
                    Some(word.target.clone()),
                    0,
                    buffer,
                    key_rx,
                );
            }
        }
    }

    fn last_word_of(word: &GuardedWord) -> LastWord {
        LastWord {
            keys: word.keys.clone(),
            rendered: word.rendered.clone(),
            layout: word.layout.clone(),
            boundary: None,
            corrected_to: None,
            user_placed: false,
        }
    }

    /// Show the fix as a tooltip row. The word has no separator after
    /// it, so it is a different kind of offer from a spelling
    /// suggestion — see [`PendingSuggestion::in_progress`].
    fn offer_guard_fix(&self, word: &GuardedWord, snap: &Settings) {
        self.dismiss_suggestions(None);
        let generation = self
            .suggestion_generation
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed)
            + 1;
        let entries = vec![SuggestionEntry {
            text: word.corrected.clone(),
            switch_to: Some(word.target.clone()),
            action: SuggestionAction::Replace,
        }];
        let (function_keys, arrows, accept) = self.offer_input_modes(snap);
        let timeout = snap.suggestions.timeout();
        let pending = PendingSuggestion {
            generation,
            keys: word.keys.clone(),
            rendered: word.rendered.clone(),
            layout: word.layout.clone(),
            entries: entries.clone(),
            trail: Vec::new(),
            deadline: Instant::now() + timeout,
            accept,
            function_keys,
            arrows,
            highlight: None,
            in_progress: true,
            click_grace_until: None,
        };
        self.sync_claims(Some(&pending));
        *self.pending_suggestion.lock() = Some(pending);
        let _ = self.out_tx.send(SwitcherEvent::SuggestionsReady {
            generation,
            original: word.rendered.clone(),
            entries,
            timeout,
            accept_modifiers: if accept.is_some() {
                snap.suggestions.accept_modifiers.clone()
            } else {
                String::new()
            },
            function_keys,
            arrows,
            enter_held: true,
        });
    }

    /// Apply the row of an Enter-guard offer: convert the word that is
    /// still under the caret, in place.
    pub(super) fn accept_guard_fix(
        &self,
        pending: &PendingSuggestion,
        entry: &SuggestionEntry,
        from_pointer: bool,
        buffer: &mut WordBuffer,
        key_rx: &Receiver<KeyEvent>,
    ) {
        // A click on the tooltip abandons the buffer without moving the
        // caret; the grace window is what vouches for the screen then.
        let vouched = screen_of(buffer.keys()) == screen_of(&pending.keys)
            || pending
                .click_grace_until
                .is_some_and(|until| Instant::now() <= until);
        if !vouched || self.layout_switcher.current().ok().as_ref() != Some(&pending.layout) {
            debug!("Enter-guard fix declined: the screen no longer matches the offer");
            return;
        }
        let word = LastWord {
            keys: pending.keys.clone(),
            rendered: pending.rendered.clone(),
            layout: pending.layout.clone(),
            boundary: None,
            corrected_to: None,
            user_placed: false,
        };
        self.switch_word_to(
            word,
            entry.switch_to.clone(),
            usize::from(from_pointer),
            buffer,
            key_rx,
        );
    }
}
