//! Counting the words of a Wikipedia dump.
//!
//! For a language with no Hunspell dictionary and no frequency list, its own
//! Wikipedia is the largest honest corpus there is. The dump is streamed
//! (never held decompressed), the wikitext is stripped crudely — templates,
//! links, tags, URLs — and every remaining token is counted. A token is a
//! word of the language when it is frequent enough that a typo, a quoted
//! English phrase or a proper noun seen once cannot qualify, and, where the
//! script is the language's own, when every letter is in it.

use std::collections::{BTreeSet, HashMap};
use std::io::{BufRead, BufReader, Read};

use anyhow::{Context, Result};

/// The words of `dump` (a `pages-articles.xml.bz2` stream) seen at least
/// `min_count` times.
pub(crate) fn count_words(
    dump: impl Read,
    min_count: u64,
    ethiopic_only: bool,
) -> Result<BTreeSet<String>> {
    let decoder = bzip2_rs::DecoderReader::new(dump);
    let mut reader = BufReader::new(decoder);
    let mut counts: HashMap<String, u64> = HashMap::new();
    let mut in_text = false;
    let mut article = String::new();
    let mut line = String::new();
    loop {
        line.clear();
        if reader.read_line(&mut line).context("read the dump")? == 0 {
            break;
        }
        let mut rest = line.as_str();
        loop {
            if in_text {
                match rest.find("</text>") {
                    Some(end) => {
                        article.push_str(&rest[..end]);
                        count_article(&article, &mut counts, ethiopic_only);
                        article.clear();
                        in_text = false;
                        rest = &rest[end + "</text>".len()..];
                    }
                    None => {
                        article.push_str(rest);
                        break;
                    }
                }
            } else {
                match rest.find("<text") {
                    Some(start) => match rest[start..].find('>') {
                        Some(close) => {
                            in_text = true;
                            rest = &rest[start + close + 1..];
                        }
                        None => break,
                    },
                    None => break,
                }
            }
        }
    }
    Ok(counts
        .into_iter()
        .filter(|(_, n)| *n >= min_count)
        .map(|(w, _)| w)
        .collect())
}

fn count_article(raw: &str, counts: &mut HashMap<String, u64>, ethiopic_only: bool) {
    let text = unescape(raw);
    let text = strip_markup(&text);
    for token in text.split(|c: char| !(c.is_alphabetic() || c == '\'' || c == '’' || c == '-')) {
        let token = token.trim_matches(|c| c == '\'' || c == '’' || c == '-');
        if token.chars().filter(|c| c.is_alphabetic()).count() < 2 {
            continue;
        }
        if ethiopic_only && !token.chars().filter(|c| c.is_alphabetic()).all(is_ethiopic) {
            continue;
        }
        let word: String = token.chars().flat_map(char::to_lowercase).collect();
        *counts.entry(word).or_insert(0) += 1;
    }
}

fn is_ethiopic(c: char) -> bool {
    matches!(c, '\u{1200}'..='\u{139F}' | '\u{2D80}'..='\u{2DDF}' | '\u{AB00}'..='\u{AB2F}')
}

fn unescape(text: &str) -> String {
    text.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

/// Wikitext with the parts that are not prose removed: `{{templates}}`
/// (nested), `[[File:…]]`-style links keep only their label, `<tags>`,
/// `<ref>` bodies, external URLs and table syntax.
fn strip_markup(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut depth = 0usize;
    let mut chars = text.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        let rest = &text[i..];
        if rest.starts_with("{{") || rest.starts_with("{|") {
            depth += 1;
            chars.next();
            continue;
        }
        if (rest.starts_with("}}") || rest.starts_with("|}")) && depth > 0 {
            depth -= 1;
            chars.next();
            continue;
        }
        if depth > 0 {
            continue;
        }
        if c == '<' {
            // A ref body is footnote prose and often another language.
            if rest.starts_with("<ref") {
                let end = rest
                    .find("</ref>")
                    .map_or(rest.len(), |e| e + "</ref>".len());
                for _ in 0..rest[..end].chars().count().saturating_sub(1) {
                    chars.next();
                }
                out.push(' ');
                continue;
            }
            let end = rest.find('>').map_or(1, |e| e + 1);
            for _ in 0..rest[..end].chars().count().saturating_sub(1) {
                chars.next();
            }
            out.push(' ');
            continue;
        }
        if rest.starts_with("http://") || rest.starts_with("https://") {
            let end = rest
                .find(|ch: char| ch.is_whitespace() || ch == ']' || ch == '|')
                .unwrap_or(rest.len());
            for _ in 0..rest[..end].chars().count().saturating_sub(1) {
                chars.next();
            }
            out.push(' ');
            continue;
        }
        if rest.starts_with("[[") {
            // [[target|label]] → label; [[Fayl:x.jpg|…]] → nothing useful.
            if let Some(end) = rest.find("]]") {
                let inner = &rest[2..end];
                let label = inner.rsplit('|').next().unwrap_or(inner);
                if !inner.contains(':') {
                    out.push(' ');
                    out.push_str(label);
                    out.push(' ');
                }
                for _ in 0..rest[..end + 2].chars().count().saturating_sub(1) {
                    chars.next();
                }
                continue;
            }
        }
        out.push(c);
    }
    out
}

#[cfg(test)]
mod tests;
