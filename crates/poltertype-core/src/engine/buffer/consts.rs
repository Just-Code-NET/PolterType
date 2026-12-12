//! Buffer hygiene limits.

use std::time::Duration;

/// Longest run of consecutive boundary keys (spaces, dots, …) we
/// track for previous-word re-open. Backspacing across a longer run
/// than this abandons the stash instead of guessing.
pub(crate) const MAX_BOUNDARY_RUN: usize = 8;

/// A click this soon after a letter counts as made while typing the word.
pub(crate) const CLICK_WHILE_TYPING: Duration = Duration::from_secs(1);
