//! Plain data shapes shared across the xtask commands.

use crate::enums::ExpandMode;

/// A single upstream Hunspell dictionary, as listed in
/// [`crate::consts::HUNSPELL_SOURCES`].
pub(crate) struct HunspellSource {
    /// Upstream file stem, e.g. `"de_DE_frami"` — what the `.dic` and
    /// `.aff` are called under `data/wordlists/sources/`.
    pub(crate) base: &'static str,
    pub(crate) dic: &'static str,
    pub(crate) aff: &'static str,
    /// Output file under `data/wordlists/`, e.g. `"de_de.txt.gz"`.
    pub(crate) output: &'static str,
    /// Whether to run the affix rules. [`ExpandMode::Full`] unless the
    /// dictionary's affix table is pathological — see the enum.
    pub(crate) expand: ExpandMode,
    /// Language-specific touch-ups to the processed list —
    /// [`NO_EXTRAS`](crate::consts::NO_EXTRAS) for nearly every source.
    pub(crate) extras: Extras,
}

/// A word-frequency list used as a dictionary where no Hunspell source
/// exists. Words only — no inflection rules — so it is only as good as the
/// corpus: a count floor keeps the typos out.
pub(crate) struct FrequencySource {
    /// Output file under `data/wordlists/`, e.g. `"fi_fi.txt.gz"`.
    pub(crate) output: &'static str,
    /// One `word count` pair per line.
    pub(crate) url: &'static str,
    /// Words seen fewer times than this are dropped.
    pub(crate) min_count: u64,
    /// Add to the dictionary already built for this stem instead of
    /// replacing it. For languages whose Hunspell dictionary exists but
    /// misses the closed-class and modern words (hu `hogy`, nl `zijn`).
    pub(crate) supplement: bool,
}

/// A language list counted out of that language's Wikipedia, for the
/// languages no dictionary or frequency list exists for. The dump is the
/// raw text of every article; a word is kept when it is spelled in the
/// language's own script (where the script is unique to it) and is seen
/// often enough that a typo or a quoted foreign name cannot qualify.
pub(crate) struct WikiSource {
    pub(crate) output: &'static str,
    /// `…-latest-pages-articles.xml.bz2` of the language's Wikipedia.
    pub(crate) url: &'static str,
    pub(crate) min_count: u64,
    /// Keep only words written entirely in Ethiopic script (Amharic).
    pub(crate) ethiopic_only: bool,
    pub(crate) supplement: bool,
}

/// Applied in field order after the `.dic` is processed. Every entry
/// names its reason where it is listed.
pub(crate) struct Extras {
    /// Attached to every form as well as kept off it: for a stems-only
    /// list whose language writes its article as a prefix, so `كتاب`
    /// also yields `الكتاب`. Without them the commonest form of a noun
    /// is the one the dictionary lacks.
    pub(crate) prefixes: &'static [&'static str],
    /// `(from, to)`: every form containing `from` is kept and also
    /// emitted with each `from` replaced by `to`. For a key that types
    /// in one code point what the dictionary spells in two.
    pub(crate) respell: &'static [(&'static str, &'static str)],
    /// Forms removed last: real but rare words that would shadow a far
    /// more common entry of another layout.
    pub(crate) drop: &'static [&'static str],
}
