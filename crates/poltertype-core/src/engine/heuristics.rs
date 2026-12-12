//! Pure decision helpers, split out of the engine so each is
//! unit-testable without constructing a full `SwitcherEngine`.

use std::time::Instant;

use poltertype_input::{KeyDirection, KeyEvent};
use poltertype_layout::LayoutId;
use poltertype_types::{Modifiers, SC_POINTER_BUTTON};

use crate::layouts::LayoutDb;

use super::consts::{
    MOD_DOUBLE_TAP_GAP, MOD_TAP_MAX, SC_A, SC_ENTER, SC_ESC, SC_INSERT, SC_KEYPAD_ENTER, SC_N,
    SC_PAGE_DOWN, SC_PAGE_UP, SC_T, SC_TAB, SC_V, SC_W,
};
use super::enums::{Binding, ModRole};
use super::types::{BindingState, Chord, ModChord, ModSet, ModTapState};

/// Returns `true` exactly once per physical press of `chord`'s key while
/// the chord's modifiers are held. `key_down` carries the latch state
/// across calls.
pub fn match_chord(ev: &KeyEvent, chord: Chord, key_down: &mut bool) -> bool {
    if ev.scancode != chord.scancode {
        return false;
    }
    match ev.direction {
        KeyDirection::Release => {
            *key_down = false;
            false
        }
        KeyDirection::Press => {
            if *key_down {
                return false; // autorepeat — already handled this press
            }
            *key_down = true;
            ev.modifiers.control == chord.ctrl
                && ev.modifiers.shift == chord.shift
                && ev.modifiers.alt == chord.alt
                && ev.modifiers.meta == chord.meta
        }
    }
}

/// Match one key event against whichever kind of binding this hotkey
/// carries. `state` is the hotkey's own, one per hotkey.
pub fn match_binding(
    ev: &KeyEvent,
    binding: Binding,
    state: &mut BindingState,
    now: Instant,
) -> bool {
    match binding {
        Binding::Key(c) => match_chord(ev, c, &mut state.key_down),
        Binding::Mods(m) => match_mod_chord(ev, m, &mut state.mods, now),
    }
}

/// Which modifier a bare modifier key's scancode stands for, or `None`
/// for every other key — including Caps Lock, which is a key the user
/// types with, not a modifier we can bind.
///
/// Left-hand codes are SC Set-1 and shared by every backend; the
/// right-hand Ctrl / Alt / Meta ones are the raw evdev codes the Linux
/// listeners report. `0x5B` / `0x5C` are Windows' Win keys and macOS'
/// Command, which `mac_keycode_to_sc1` maps onto them.
pub fn modifier_role(sc: u32) -> Option<ModRole> {
    Some(match sc {
        0x1D | 0x61 => ModRole::Ctrl,
        0x2A | 0x36 => ModRole::Shift,
        0x38 | 0x64 => ModRole::Alt,
        0x5B | 0x5C | 0x7D | 0x7E => ModRole::Meta,
        _ => return None,
    })
}

/// Returns `true` once per completed modifier-only gesture (issue #32).
///
/// The rule that makes it live alongside `Ctrl+C` without stealing it:
/// nothing fires on press. The chord is judged when the last modifier
/// comes back up, and only if the set held was *exactly* the chord's,
/// no other key was pressed in between, and the hold was short enough
/// to be a tap. A double-tap chord additionally needs the previous tap
/// to have qualified within [`MOD_DOUBLE_TAP_GAP`].
///
/// `now` is passed in rather than read here: `KeyEvent::timestamp_ms`
/// is filled on Windows only, and a matcher that reads the clock itself
/// cannot be tested.
pub fn match_mod_chord(ev: &KeyEvent, chord: ModChord, st: &mut ModTapState, now: Instant) -> bool {
    let role = modifier_role(ev.scancode);
    match (ev.direction, role) {
        (KeyDirection::Press, Some(r)) => {
            if st.down.is_empty() {
                st.started = Some(now);
                st.peak = ModSet::NONE;
                st.dirty = false;
            }
            st.down = st.down.with(r);
            st.peak = st.peak.with(r);
            false
        }
        // Any other key during the hold — including a mouse button on
        // the backends that report one — makes this a shortcut.
        (KeyDirection::Press, None) => {
            st.dirty |= !st.down.is_empty();
            false
        }
        (KeyDirection::Release, Some(r)) => {
            st.down = st.down.without(r);
            if !st.down.is_empty() {
                return false;
            }
            let held = st.started.map(|t| now.saturating_duration_since(t));
            let qualified =
                !st.dirty && st.peak == chord.mods && held.is_some_and(|d| d <= MOD_TAP_MAX);
            st.peak = ModSet::NONE;
            st.dirty = false;
            st.started = None;
            if !qualified {
                st.last_tap = None;
                return false;
            }
            if !chord.double_tap {
                return true;
            }
            match st.last_tap {
                Some(prev) if now.saturating_duration_since(prev) <= MOD_DOUBLE_TAP_GAP => {
                    st.last_tap = None;
                    true
                }
                _ => {
                    st.last_tap = Some(now);
                    false
                }
            }
        }
        (KeyDirection::Release, None) => false,
    }
}

/// True for the common clipboard-paste chords: `Ctrl+V`, `Ctrl+Shift+V`
/// (terminals), and `Shift+Insert`.
pub fn is_paste_shortcut(ev: &KeyEvent) -> bool {
    if ev.direction != KeyDirection::Press {
        return false;
    }
    let m = ev.modifiers;
    (m.control && !m.alt && !m.meta && ev.scancode == SC_V)
        || (m.shift && !m.control && !m.alt && !m.meta && ev.scancode == SC_INSERT)
}

/// Scancodes whose replay would submit a line / move focus (Enter,
/// Tab, numpad Enter) — never safe to re-emit as part of a correction.
pub fn is_submission_scancode(sc: u32) -> bool {
    matches!(sc, 0x1C | 0x0F | 0x60)
}

/// Keys that move the caret or replace what is selected, whatever else
/// the application binds them to.
///
/// The nav cluster, Esc and the pointer — the same scancodes
/// `buffer::classify` reads as navigation, which `classify_agrees…` in
/// this module's tests keeps in step — plus `A`, for select-all.
///
/// Pressed bare, every one of these already abandons the word *and*
/// drops the stashed last word. Held with Ctrl they used to be
/// indistinguishable from any other shortcut, so the stash survived —
/// and the manual switch-last hotkey then rewrote a word the caret had
/// long left. After `Ctrl+A` it was worse than wrong: the correction's
/// first Backspace deletes an entire selection, so the hotkey would
/// erase everything the user had just selected (issue #65).
pub fn moves_caret_or_selection(sc: u32) -> bool {
    matches!(sc, SC_ESC | SC_A | 0x3B..=0x53 | 0x66..=0x6F) || sc == SC_POINTER_BUTTON
}

/// Shortcuts after which typing goes on somewhere else: anything held
/// with Super (the desktop's own), window and tab switching, opening or
/// closing a tab or window, and `Ctrl+Enter`, which sends.
pub fn leaves_text_field(sc: u32, modifiers: Modifiers) -> bool {
    if modifiers.meta {
        return true;
    }
    let tab_switch = sc == SC_TAB && (modifiers.alt || modifiers.control);
    // Not with Alt: Windows reports AltGr as Ctrl+Alt, and AltGr+N is a
    // letter in the middle of a word.
    let new_field = modifiers.control
        && !modifiers.alt
        && matches!(
            sc,
            SC_T | SC_N | SC_W | SC_ENTER | SC_KEYPAD_ENTER | SC_PAGE_UP | SC_PAGE_DOWN
        );
    tab_switch || new_field
}

/// Bare modifier keys: left/right Ctrl, Shift, Alt, Meta and Caps Lock.
/// The Linux listener emits a modifier's own press with its flag
/// already set, so without this exemption `Ctrl↓` alone reads as a
/// command and abandons the buffer, killing the suggestion-accept chord
/// before its digit arrives. Left-hand codes are SC Set-1, right-hand
/// ones the raw evdev codes.
pub fn is_modifier_scancode(sc: u32) -> bool {
    matches!(
        sc,
        0x1D | 0x2A | 0x36 | 0x38 | 0x3A | 0x61 | 0x64 | 0x7D | 0x7E
    )
}

/// Case-insensitive basename match against the user's disabled-apps
/// list. ASCII-lowercase rather than full Unicode lowering: every
/// executable basename we ever match is ASCII.
pub fn app_is_disabled(exe: &str, disabled: &[String]) -> bool {
    let needle = exe.to_ascii_lowercase();
    disabled
        .iter()
        .any(|entry| entry.eq_ignore_ascii_case(&needle))
}

/// Boundary characters that mean URL / path / email / code rather than
/// prose, and therefore suppress auto-switching.
///
/// Deliberately only characters that are almost never sentence
/// punctuation. `.`, the brackets, `"` and `+ * < > | ~ \`` are left
/// out on purpose: too common in prose to call structural.
pub fn is_structural_boundary(ch: char) -> bool {
    matches!(ch, ':' | '/' | '\\' | '@' | '=' | '#' | '&')
}

/// A boundary that *submits* or *navigates* rather than separating
/// words mid-line. Auto-correction re-emits the boundary after the
/// corrected word, and re-pressing one of these runs a command or moves
/// focus — with the line usually gone, so the replay lands on a fresh
/// prompt as garbage. The manual hotkey still works: `last_word` is
/// stashed before this filter.
pub fn is_submission_boundary(ch: char) -> bool {
    matches!(ch, '\n' | '\r' | '\t')
}

/// True when the rendered word looks like a deliberate ALL-CAPS
/// abbreviation: at least two cased letters, every one uppercase.
///
/// A lone capital (`I`, `A`, `Я`) is ambiguous with a sentence start,
/// hence ≥2. One lowercase letter disqualifies (`iPhone`, `IPv4`).
/// Uncased characters neither help nor hurt, so `URL2` and `DON'T`
/// register while a caseless script never does.
pub fn looks_like_all_caps(text: &str) -> bool {
    let mut upper_letters = 0usize;
    for c in text.chars() {
        if c.is_lowercase() {
            return false;
        }
        if c.is_uppercase() {
            upper_letters += 1;
        }
    }
    upper_letters >= 2
}

/// Decide whether `id` belongs in the candidate set the detectors score
/// against. Three filters, AND'd:
///
/// * **`active`** — empty means no allow-list. The *current* layout is
///   always admitted, so a user typing in a layout they did not
///   whitelist cannot be locked into a Switch verdict.
/// * **`ignored`** — never passes, period.
/// * **`os_active`** — layouts the OS reports as enabled, again with
///   the current one as a safety net. `None` = query failed, fail open.
pub fn is_layout_eligible(
    id: &LayoutId,
    current: &LayoutId,
    settings_active: &[LayoutId],
    settings_ignored: &[LayoutId],
    os_active: Option<&[LayoutId]>,
) -> bool {
    let allowed = settings_active.is_empty() || settings_active.contains(id) || id == current;
    let blocked = settings_ignored.contains(id);
    let os_ok = os_active
        .map(|a| a.contains(id) || id == current)
        .unwrap_or(true);
    allowed && !blocked && os_ok
}

/// Which key reproduces the boundary character `ch` under `target`.
///
/// The separator that closed a word is not part of the mistake, but the
/// replay happens *after* the layout flipped: `Shift`+`0x35` is `,`
/// under uk-UA and `?` under en-US, so replaying it as pressed rewrote
/// the user's punctuation. See `docs/ARCHITECTURE.md` § The correction
/// path.
///
/// The scancode is kept as typed when the target produces the same
/// character anyway, when the key is layout-independent (space, Enter,
/// Tab are in no mapping table), and when the target cannot produce the
/// character at all — the old glyph beats abandoning an otherwise
/// correct fix.
pub fn boundary_key_for(
    layouts: &LayoutDb,
    target: &LayoutId,
    scancode: u32,
    shift: bool,
    ch: char,
) -> (u32, bool) {
    let Some(mapping) = layouts.get(target) else {
        return (scancode, shift);
    };
    // Separators are never alphabetic, so the Caps Lock latch cannot
    // change what this key produces either way.
    let as_typed = mapping.translate_key(poltertype_types::WordKey {
        scancode,
        shift,
        caps: false,
        timestamp_ms: 0,
    });
    if as_typed == Some(ch) {
        return (scancode, shift);
    }
    mapping.key_for_char(ch).unwrap_or((scancode, shift))
}

/// Render the buffer through the current layout, skipping every
/// *cross-layout artifact* — punctuation under the current layout whose
/// scancode is a letter somewhere else.
///
/// The dictionary detector strips those before lookup and the code-token
/// guard needs the same courtesy, or it fires on every Ukrainian word
/// containing `ж`, `х`, `ї`, `є`: `Друже` under en-US renders `Lhe;t`,
/// and that `;` made `looks_like_code_token` veto the switch.
///
/// Falls back to `fallback` when the current layout is not in the DB, so
/// the mid-decision path can always continue.
pub fn render_for_code_check(
    keys: &[poltertype_types::WordKey],
    current_layout: &LayoutId,
    layouts: &LayoutDb,
    fallback: &str,
) -> String {
    let Some(mapping) = layouts.get(current_layout) else {
        return fallback.to_owned();
    };
    let mut out = String::with_capacity(keys.len());
    for &k in keys {
        let Some(c) = mapping.translate_key(k) else {
            continue;
        };
        // Shift granularity is critical: without it, 0x0C unshifted
        // being `ß` in de-DE would strip the shifted `_` of `foo_bar`.
        if !c.is_alphabetic() && layouts.is_letter_in_any_layout(k.scancode, k.shift) {
            continue;
        }
        out.push(c);
    }
    out
}
