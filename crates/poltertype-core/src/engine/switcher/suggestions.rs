//! Spelling-suggestion offers: when to offer, how an accept is
//! validated, and applying the replacement through the same
//! absorb → delete → replay machinery as layout corrections.
//!
//! An offer survives the words typed after it — see `suggest_trail`.
//! An accept is re-validated against generation, deadline and the
//! buffer's own screen model before anything is emitted, and anything
//! that invalidates the word's screen position dismisses the offer via
//! [`SwitcherEngine::dismiss_suggestions`].

use std::sync::atomic::Ordering;
use std::time::Instant;

use crossbeam_channel::Receiver;
use poltertype_detect::letters_only_lower;
use poltertype_input::{KeyEvent, ReplayKey};
use poltertype_layout::LayoutId;
use poltertype_types::WordKey;
use tracing::{debug, warn};

use crate::engine::buffer::WordBuffer;
use crate::engine::enums::{DictionaryAddOrigin, SuggestionAction, SwitcherEvent};
use crate::engine::types::{
    AcceptModifiers, Correction, PendingSuggestion, PlannedReplacement, SuggestionEntry, TrailKey,
};
use crate::settings::{AcceptKeys, Settings, SuggestionNavigation};

use super::engine::SwitcherEngine;

/// How long a clicked offer stays acceptable: long enough for the
/// tooltip's `Accepted` event to cross popup thread → app loop → engine
/// channel, short enough that a click *elsewhere* (which also opens
/// the window, because the engine cannot tell them apart) cannot
/// authorise a replacement after the user moved on.
const CLICK_GRACE: std::time::Duration = std::time::Duration::from_millis(500);

impl SwitcherEngine {
    /// Offer suggestions for a just-completed word the engine decided
    /// to keep. Silent unless every gate below passes.
    ///
    /// `run` is the buffer's separator run, which at this moment is the
    /// separator that closed the word.
    pub(super) fn maybe_offer_suggestions(
        &self,
        token: &[WordKey],
        run: &[(u32, bool)],
        current_layout: &LayoutId,
        low_conf_alt: Option<(LayoutId, String)>,
        snap: &Settings,
    ) {
        let Some(provider) = self.suggester.as_ref() else {
            return;
        };
        if !snap.suggestions.enabled {
            return;
        }
        let Some(mapping) = self.layouts.get(current_layout) else {
            return;
        };
        // Punctuation on a key that is a letter in another active layout
        // (`,` is `б` in uk-UA) reaches us glued to the word. It is not
        // part of what gets spelled, and a replacement must not eat it:
        // it goes to the front of the trail instead.
        let glued = token
            .iter()
            .rev()
            .take_while(|k| {
                mapping
                    .translate_key(**k)
                    .is_some_and(|c| !c.is_alphanumeric())
            })
            .count();
        let (keys, glued) = token.split_at(token.len() - glued);
        let rendered = mapping.translate_buffer(keys);
        let current_text = rendered.as_str();
        let stripped = letters_only_lower(current_text);
        if stripped.chars().count() < 3 {
            return;
        }
        // The whitelist means "never touch this word" — that includes
        // not nagging about it.
        if snap.exceptions.is_whitelisted(&stripped) {
            return;
        }
        if provider.is_known(current_layout, current_text) {
            return;
        }

        let max = snap.suggestions.max_clamped();
        let mut entries: Vec<SuggestionEntry> = Vec::with_capacity(max);
        // The below-threshold cross-layout candidate leads the list:
        // when it exists it is a *dictionary word* of another active
        // language, which is a stronger signal than any same-layout
        // fuzzy match.
        if let Some((alt_layout, alt_text)) = low_conf_alt {
            entries.push(SuggestionEntry {
                text: alt_text,
                switch_to: Some(alt_layout),
                action: SuggestionAction::Replace,
            });
        }
        for s in provider.suggest(current_layout, current_text, max) {
            if entries.len() >= max {
                break;
            }
            if entries.iter().any(|e| e.text == s.text) {
                continue;
            }
            entries.push(SuggestionEntry {
                text: s.text,
                switch_to: None,
                action: SuggestionAction::Replace,
            });
        }
        if entries.is_empty() {
            // Unknown word with no nearby dictionary entries either —
            // likely cross-layout gibberish or jargon. Stay quiet.
            // Length only: the token itself never reaches the log.
            debug!(
                token_len = stripped.chars().count(),
                "no suggestion candidates — staying quiet"
            );
            return;
        }
        // "Add to dictionary" rides along only when a tooltip shows
        // anyway — one whose only content is this row would be the
        // noise it exists to stop. Trimmed to stay digit-addressable.
        entries.truncate(8);
        entries.push(SuggestionEntry {
            text: current_text.to_owned(),
            switch_to: None,
            action: SuggestionAction::AddToDictionary,
        });

        // One tooltip at a time: the previous offer goes, reported as
        // missed, before this one takes the slot.
        self.dismiss_suggestions(None);
        let trail: Vec<TrailKey> = glued
            .iter()
            .map(|&key| TrailKey { key, word: true })
            .chain(run.iter().map(|&(scancode, shift)| TrailKey {
                key: WordKey {
                    scancode,
                    shift,
                    caps: false,
                    timestamp_ms: 0,
                },
                word: false,
            }))
            .collect();
        let generation = self.suggestion_generation.fetch_add(1, Ordering::Relaxed) + 1;
        let (function_keys, arrows, accept) = self.offer_input_modes(snap);
        let timeout = snap.suggestions.timeout();
        let deadline = Instant::now() + timeout;
        let pending = PendingSuggestion {
            generation,
            keys: keys.to_vec(),
            rendered: current_text.to_owned(),
            layout: current_layout.clone(),
            entries: entries.clone(),
            trail,
            deadline,
            accept,
            function_keys,
            arrows,
            highlight: None,
            in_progress: false,
            click_grace_until: None,
        };
        self.claim_suggestion_keys(&pending);
        *self.pending_suggestion.lock() = Some(pending);
        debug!(
            generation,
            candidates = entries.len(),
            "suggestion offer stashed" // never the text itself
        );
        let _ = self.out_tx.send(SwitcherEvent::SuggestionsReady {
            generation,
            original: current_text.to_owned(),
            entries,
            timeout,
            accept_modifiers: if accept.is_some() {
                snap.suggestions.accept_modifiers.clone()
            } else {
                String::new()
            },
            function_keys,
            arrows,
            enter_held: false,
        });
    }

    /// How the tooltip about to be shown can be driven from the
    /// keyboard: F-keys and arrows reach the application unless the
    /// listener keeps them back — `F5` reloads a browser page, `Enter`
    /// sends the message — so they stay off where it cannot, and the
    /// digit chord stays on.
    pub(super) fn offer_input_modes(
        &self,
        snap: &Settings,
    ) -> (bool, bool, Option<AcceptModifiers>) {
        let can_claim = self.key_gate.can_claim();
        let function_keys = can_claim
            && AcceptKeys::from_config(&snap.suggestions.accept_keys) == AcceptKeys::FunctionKeys;
        let arrows = can_claim
            && SuggestionNavigation::from_config(&snap.suggestions.navigation)
                == SuggestionNavigation::Arrows;
        let accept = if function_keys {
            None
        } else {
            AcceptModifiers::parse(&snap.suggestions.accept_modifiers)
        };
        (function_keys, arrows, accept)
    }

    /// Is an offer pending and within its deadline? A live tooltip
    /// suspends the run loop's idle-hygiene expiry.
    pub(super) fn has_live_suggestion(&self) -> bool {
        self.pending_suggestion
            .lock()
            .as_ref()
            .is_some_and(|p| Instant::now() <= p.deadline)
    }

    /// Open the click-grace window before a pointer press abandons the
    /// buffer, in case the click landed on the tooltip and its
    /// `Accepted` event arrives a beat later. Only while the buffer
    /// still agrees with the trail.
    pub(super) fn freeze_suggestion_for_click(&self, buffer: &WordBuffer) {
        let mut slot = self.pending_suggestion.lock();
        let Some(p) = slot.as_mut() else { return };
        let now = Instant::now();
        if now > p.deadline || !Self::trail_agrees_with_buffer(p, buffer) {
            return;
        }
        p.click_grace_until = Some(now + CLICK_GRACE);
    }

    /// True while a click-grace window is open: the run loop then skips
    /// its pointer-abandon dismissal.
    pub(super) fn has_click_grace(&self) -> bool {
        self.pending_suggestion
            .lock()
            .as_ref()
            .and_then(|p| p.click_grace_until)
            .is_some_and(|until| Instant::now() <= until)
    }

    /// Per-event grace bookkeeping: a clicked offer dies on the first
    /// non-pointer keypress — the user clicked elsewhere and moved on,
    /// so the caret is somewhere we cannot vouch for — or once the
    /// window lapses.
    pub(super) fn click_grace_tick(&self, ev: &KeyEvent) {
        let stale = {
            let slot = self.pending_suggestion.lock();
            match slot.as_ref().and_then(|p| p.click_grace_until) {
                Some(until) => {
                    Instant::now() > until
                        || (!ev.injected
                            && ev.direction == poltertype_input::KeyDirection::Press
                            && ev.scancode != poltertype_types::SC_POINTER_BUTTON)
                }
                None => false,
            }
        };
        if stale {
            self.dismiss_suggestions(None);
        }
    }

    /// Drop the in-flight offer, if any, and tell the tooltip to
    /// hide. `only_generation` restricts the dismissal to one
    /// specific offer (popup-side timeouts race new offers).
    pub(super) fn dismiss_suggestions(&self, only_generation: Option<u64>) {
        let (generation, missed) = {
            let mut slot = self.pending_suggestion.lock();
            match slot.as_ref() {
                Some(p) if only_generation.is_none_or(|g| g == p.generation) => {
                    let g = p.generation;
                    // Only this path is a *missed* offer. An accepted
                    // one never reaches here: `accept_suggestion` takes
                    // the slot itself and announces its own dismissal.
                    let missed = (p.layout.clone(), p.rendered.clone());
                    *slot = None;
                    self.key_gate.release_claim();
                    (g, missed)
                }
                _ => return,
            }
        };
        let _ = self
            .out_tx
            .send(SwitcherEvent::SuggestionsDismissed { generation });
        let (layout, word) = missed;
        let _ = self
            .out_tx
            .send(SwitcherEvent::DictionaryOfferMissed { layout, word });
    }

    /// Handle an accept (tooltip click or digit chord). Validates the
    /// generation, the deadline, and that the screen still reads the
    /// way the offer's trail says. Anything else is silently declined —
    /// the tooltip is gone or lying about the screen.
    pub(super) fn accept_suggestion(
        &self,
        generation: u64,
        index: usize,
        from_pointer: bool,
        buffer: &mut WordBuffer,
        key_rx: &Receiver<KeyEvent>,
    ) {
        // Atomic take — same duplicate-fire discipline as
        // `SwitchLastForcefully`: a second fire from auto-repeat or a
        // double-click finds `None` and exits.
        let taken = {
            let mut slot = self.pending_suggestion.lock();
            if slot.as_ref().is_some_and(|p| p.generation == generation) {
                self.key_gate.release_claim();
                slot.take()
            } else {
                None
            }
        };
        let Some(pending) = taken else {
            debug!(generation, "suggestion accept ignored: stale generation");
            return;
        };
        // The offer is consumed whatever happens next, so the tooltip
        // has to agree. Idempotent: the click path already hid itself.
        let _ = self
            .out_tx
            .send(SwitcherEvent::SuggestionsDismissed { generation });

        if *self.paused.read() {
            return;
        }
        if Instant::now() > pending.deadline {
            debug!(generation, "suggestion accept ignored: offer expired");
            return;
        }
        let Some(entry) = pending.entries.get(index).cloned() else {
            debug!(generation, index, "suggestion accept ignored: bad index");
            return;
        };

        // "Add to dictionary" touches no text, so it needs no screen
        // validation — it stays meaningful even after the user typed on.
        if entry.action == SuggestionAction::AddToDictionary {
            let _ = self.out_tx.send(SwitcherEvent::AddToDictionary {
                layout: pending.layout.clone(),
                word: entry.text,
                origin: DictionaryAddOrigin::Tooltip,
            });
            return;
        }

        if pending.in_progress {
            self.accept_guard_fix(&pending, &entry, from_pointer, buffer, key_rx);
            return;
        }

        // Two ways the screen can be vouched for: the live buffer still
        // ends the way the trail does, or the click's own pointer press
        // abandoned the buffer after opening the grace window — a click
        // ON the overlay never reached the app, so the trail is exact.
        let vouched = Self::trail_agrees_with_buffer(&pending, buffer)
            || pending
                .click_grace_until
                .is_some_and(|until| Instant::now() <= until);
        if !vouched {
            debug!(
                generation,
                "suggestion accept declined: the screen no longer matches the offer"
            );
            return;
        }
        // The absorb machinery must swallow the one physical click in
        // flight rather than abort on it. An unused allowance is
        // harmless: it only ever ignores pointer presses.
        let click_allowance = usize::from(from_pointer);
        let Some(plan) = self.plan_suggestion_replacement(&pending, &entry) else {
            return;
        };
        self.apply_suggestion_replacement(&pending, &entry, &plan, click_allowance, buffer, key_rx);
    }

    /// Work out the replacement: which layout to end up in, how much of
    /// the screen to delete, what to replay, and how it reads once
    /// typed. `None` declines the accept — every reason to give up
    /// belongs here rather than half-way through emitting.
    fn plan_suggestion_replacement(
        &self,
        pending: &PendingSuggestion,
        entry: &SuggestionEntry,
    ) -> Option<PlannedReplacement> {
        let target_layout = entry
            .switch_to
            .clone()
            .unwrap_or_else(|| pending.layout.clone());
        let Some(target_mapping) = self.layouts.get(&target_layout) else {
            warn!(%target_layout, "suggestion target layout not in DB");
            return None;
        };
        if pending.trail.iter().all(|t| t.word) {
            // Belt and braces: losing the word's separator dismisses the
            // offer, see `track_suggestion_trail`.
            debug!("suggestion accept declined: no separator after the word");
            return None;
        }
        // The trail is scancodes, and only the layout they were typed in
        // turns them back into the same text. A hand switch since then
        // would retype the user's words as another script.
        if self.layout_switcher.current().ok().as_ref() != Some(&pending.layout) {
            debug!("suggestion accept declined: the layout changed since the offer");
            return None;
        }

        // Read once: this plan turns *characters* back into keystrokes,
        // and Caps Lock decides which Shift state produces each one.
        let caps_on = self.caps_on();

        // Screen model left of the caret: `<word><trail>[caret]` —
        // delete all of it, retype with the word replaced. The accept
        // chord's digit is not on screen: every chord holds Ctrl, Alt or
        // Meta, and the engine reads such a keystroke as a shortcut.
        let backspaces = pending.keys.len()
            + pending.trail.len()
            + self.extra_backspaces(
                &pending.layout,
                pending
                    .keys
                    .iter()
                    .chain(pending.trail.iter().map(|t| &t.key))
                    .map(|k| (k.scancode, k.shift)),
            );

        // Cross-layout entries replay the original scancodes under the
        // switched layout; spelling entries reverse-map the suggestion
        // text. A character the layout cannot type (uk apostrophe) falls
        // back to text injection.
        let word_replay: Option<Vec<ReplayKey>> = if entry.switch_to.is_some() {
            Some(
                pending
                    .keys
                    .iter()
                    .map(|k| ReplayKey {
                        scancode: k.scancode,
                        shift: k.shift,
                    })
                    .collect(),
            )
        } else {
            entry
                .text
                .chars()
                .map(|c| {
                    target_mapping
                        .press_for_char(c, caps_on)
                        .map(|(scancode, shift)| ReplayKey { scancode, shift })
                })
                .collect()
        };
        let word_text = if entry.switch_to.is_some() {
            target_mapping.translate_buffer(&pending.keys)
        } else {
            entry.text.clone()
        };

        let rest = self.replay_trail(&pending.trail, &pending.layout, &target_layout)?;
        let corrected = word_text + &rest.text;
        let full_replay: Option<Vec<ReplayKey>> = word_replay.zip(rest.keys).map(|(mut w, r)| {
            w.extend(r);
            w
        });
        let reason = if entry.switch_to.is_some() {
            "cross-layout suggestion accepted"
        } else {
            "spelling suggestion accepted"
        };

        // For re-pointing the buffer's stash afterwards. `None` when the
        // layout cannot type every character, which is exactly when the
        // stash must be dropped.
        let replacement_keys: Option<Vec<WordKey>> = {
            let keys: Vec<WordKey> = entry
                .text
                .chars()
                .filter_map(|c| target_mapping.press_for_char(c, caps_on))
                .map(|(scancode, shift)| WordKey {
                    scancode,
                    shift,
                    caps: caps_on,
                    timestamp_ms: 0,
                })
                .collect();
            (keys.len() == entry.text.chars().count()).then_some(keys)
        };

        Some(PlannedReplacement {
            target_layout,
            backspaces,
            corrected,
            replay: full_replay,
            reason,
            replacement_keys,
            stash_stale: rest.stash_stale,
        })
    }

    /// Emit the replacement through `apply_correction`: its absorb
    /// window, echo bookkeeping, compensation loop and buffer re-seeding
    /// all apply here identically.
    fn apply_suggestion_replacement(
        &self,
        pending: &PendingSuggestion,
        entry: &SuggestionEntry,
        plan: &PlannedReplacement,
        click_allowance: usize,
        buffer: &mut WordBuffer,
        key_rx: &Receiver<KeyEvent>,
    ) {
        let snap = self.settings.snapshot();
        let applied = self.apply_correction(
            &Correction {
                from: &pending.layout,
                to: &plan.target_layout,
                original: &pending.rendered,
                corrected: &plan.corrected,
                backspaces: plan.backspaces,
                reason: plan.reason,
                play_sound: snap.general.sound_on_correct,
                replay_keys: plan.replay.as_deref(),
                pointer_click_allowance: click_allowance,
            },
            Some((key_rx, buffer)),
        );
        if !applied {
            return;
        }

        let _ = self.out_tx.send(SwitcherEvent::SuggestionApplied {
            original: pending.rendered.clone(),
            replacement: entry.text.clone(),
        });

        // A cross-layout entry leaves the word's scancodes unchanged, so
        // the buffer stash stays valid unless the trail was retyped on
        // other keys; a spelling entry changes them and the stash has to
        // follow, or backspacing re-opens the old word. Only while the
        // stash still names the offered word: after a finished word in
        // the trail it names that one, retyped as it was.
        //
        // The manual switch-last stash is dropped either way:
        // re-transliterating a word the user just hand-picked is never
        // what the hotkey should do next.
        let glued: Vec<WordKey> = pending
            .trail
            .iter()
            .take_while(|t| t.word)
            .map(|t| t.key)
            .collect();
        let names_offered = buffer.completed().len() == pending.keys.len() + glued.len()
            && buffer
                .completed()
                .iter()
                .zip(pending.keys.iter().chain(&glued))
                .all(|(a, b)| a.scancode == b.scancode && a.shift == b.shift);
        if plan.stash_stale {
            buffer.forget_completed();
        } else if entry.switch_to.is_none() && names_offered {
            // `None` (text injection, no scancode form) forgets the
            // stash rather than pointing it off screen.
            buffer.replace_completed(
                plan.replacement_keys
                    .clone()
                    .map(|mut k| {
                        k.extend(glued);
                        k
                    })
                    .unwrap_or_default(),
            );
        }
        *self.last_word.write() = None;
    }
}
