//! Wordlist pipeline: download, Hunspell-expand, write sorted.

#[cfg(test)]
mod tests;

use crate::*;
use anyhow::{Context, Result, bail};
use std::collections::BTreeSet;
use std::fs::{self, File};
use std::io::{BufWriter, Read, Write};
use std::path::Path;

/// Stems whose dictionary ships as a downloadable language pack rather
/// than inside the installers (`download = true` in the catalog). Their
/// words are not committed: `fetch` writes them under
/// `data/wordlists/downloads/` (gitignored) and CI rebuilds them for
/// every release.
pub(crate) fn download_stems() -> BTreeSet<String> {
    include_str!("../../data/languages.toml")
        .lines()
        .filter(|l| l.contains("download = true"))
        .filter_map(|l| {
            let rest = l.split("stem = \"").nth(1)?;
            Some(rest.split('"').next()?.to_owned())
        })
        .collect()
}

/// Where `fetch` puts `output`'s sources and result.
fn dirs_for(wl_dir: &Path, output: &str) -> (std::path::PathBuf, std::path::PathBuf) {
    let stem = output.trim_end_matches(".txt.gz");
    if download_stems().contains(stem) {
        let out = wl_dir.join("downloads");
        (out.join("sources"), out)
    } else {
        (wl_dir.join("sources"), wl_dir.to_path_buf())
    }
}

pub(crate) fn fetch_wordlists(only: &[String]) -> Result<()> {
    let repo_root = repo_root()?;
    let wl_dir = repo_root.join("data").join("wordlists");
    let src_dir = wl_dir.join("sources");
    fs::create_dir_all(&src_dir).with_context(|| format!("create {}", src_dir.display()))?;

    // English: plain word list, no Hunspell rules to apply. Skipped when
    // the caller named stems — a partial fetch must not rewrite the
    // committed English lists.
    if only.is_empty() {
        println!("Downloading {EN_URL}");
        let en_raw = http_get(EN_URL)?;
        let en_src_path = src_dir.join("words_alpha.txt");
        fs::write(&en_src_path, &en_raw)
            .with_context(|| format!("write {}", en_src_path.display()))?;
        println!("  saved {} ({} bytes)", en_src_path.display(), en_raw.len());
        process_en(&en_src_path, &wl_dir.join("en_us.txt.gz"))?;
        process_en(&en_src_path, &wl_dir.join("en_gb.txt.gz"))?;
    }

    // The affix expander turns ~350k stems into ~1-3M surface forms.
    // Each language is independent — a transient 404/5xx on one source
    // shouldn't take the whole script down.
    let mut failed: Vec<&str> = Vec::new();
    let mut attempted = 0;
    for source in HUNSPELL_SOURCES {
        let stem = source.output.trim_end_matches(".txt.gz");
        if !only.is_empty() && !only.iter().any(|s| s == stem) {
            continue;
        }
        attempted += 1;
        let (src, out) = dirs_for(&wl_dir, source.output);
        fs::create_dir_all(&src).with_context(|| format!("create {}", src.display()))?;
        if !fetch_hunspell(&src, &out, source) {
            failed.push(source.output);
        }
    }
    for source in FREQUENCY_SOURCES.iter().chain(SUPPLEMENT_SOURCES) {
        let stem = source.output.trim_end_matches(".txt.gz");
        if !only.is_empty() && !only.iter().any(|s| s == stem) {
            continue;
        }
        attempted += 1;
        let (_, out) = dirs_for(&wl_dir, source.output);
        fs::create_dir_all(&out).with_context(|| format!("create {}", out.display()))?;
        if let Err(e) = fetch_frequency(&out, source) {
            eprintln!("  frequency list {} failed: {e:#}", source.output);
            failed.push(source.output);
        }
    }
    for source in WIKI_SOURCES {
        let stem = source.output.trim_end_matches(".txt.gz");
        if !only.is_empty() && !only.iter().any(|s| s == stem) {
            continue;
        }
        attempted += 1;
        let (_, out) = dirs_for(&wl_dir, source.output);
        fs::create_dir_all(&out).with_context(|| format!("create {}", out.display()))?;
        if let Err(e) = fetch_wiki(&out, source) {
            eprintln!("  wikipedia list {} failed: {e:#}", source.output);
            failed.push(source.output);
        }
    }
    if attempted == 0 {
        bail!("none of {only:?} is a source in xtask/src/consts.rs");
    }

    // uk_UA's README is kept next to the sources for license
    // attribution.
    if only.is_empty() {
        if let Ok(readme) = http_get(UK_README_URL) {
            let p = src_dir.join("uk_UA-README.txt");
            let _ = fs::write(&p, &readme);
            println!("  saved {} ({} bytes)", p.display(), readme.len());
        }
    }

    // Per-language recovery is right, but a non-zero exit is what stops
    // a dead upstream URL from passing for a green run while a stale
    // `.txt.gz` stays committed — see the French entry in `consts`.
    if !failed.is_empty() {
        bail!(
            "{} of {} Hunspell sources failed: {}. \
             Their previously committed wordlists were left untouched — \
             check the URLs in xtask/src/consts.rs against upstream.",
            failed.len(),
            attempted,
            failed.join(", ")
        );
    }

    println!("\nDone. Review with `git diff data/wordlists/` and commit.");
    Ok(())
}

/// Download one language's `.dic` and `.aff` into `sources/`, then run
/// the affix expander to produce `<wl_dir>/<output>`.
///
/// Errors go to stderr without aborting the rest of the run — partial
/// progress beats none here. Returns whether this language came
/// through, so the caller can still fail the command.
pub(crate) fn fetch_hunspell(src_dir: &Path, wl_dir: &Path, source: &HunspellSource) -> bool {
    let dic_path = src_dir.join(format!("{}.dic", source.base));
    let aff_path = src_dir.join(format!("{}.aff", source.base));

    if let Err(e) = download(source.dic, &dic_path) {
        eprintln!("  {e}");
        return false;
    }
    if let Err(e) = download(source.aff, &aff_path) {
        eprintln!("  {e}");
        return false;
    }

    let out = wl_dir.join(source.output);
    if let Err(e) =
        process_hunspell_with_aff(&dic_path, &aff_path, &out, source.expand, &source.extras)
    {
        eprintln!("  process {} failed: {e:#}", dic_path.display());
        return false;
    }
    true
}

/// Download a `word count` list and keep the words seen at least
/// `min_count` times that are made of letters, apostrophes and hyphens.
fn fetch_frequency(out_dir: &Path, source: &FrequencySource) -> Result<()> {
    println!("Downloading {}", source.url);
    let raw = http_get(source.url)?;
    let text = String::from_utf8(raw).context("frequency list is not UTF-8")?;
    let words = parse_frequency(&text, source.min_count);
    write_list(
        &out_dir.join(source.output),
        words,
        source.supplement,
        source.min_count,
    )
}

/// Write a word list, merged into what is already there when `supplement`.
fn write_list(
    path: &Path,
    mut words: BTreeSet<String>,
    supplement: bool,
    min_count: u64,
) -> Result<()> {
    let found = words.len();
    if supplement {
        let existing = read_gz_words(path).with_context(|| {
            format!(
                "{} must exist before it can be supplemented",
                path.display()
            )
        })?;
        words.extend(existing);
    }
    write_sorted(path, &words)?;
    let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("?");
    let how = if supplement {
        "added to the dictionary"
    } else {
        "counted"
    };
    println!(
        "  {name}: {} words ({found} {how}, count >= {min_count})",
        words.len()
    );
    Ok(())
}

fn read_gz_words(path: &Path) -> Result<BTreeSet<String>> {
    let file = File::open(path).with_context(|| format!("open {}", path.display()))?;
    let reader = std::io::BufReader::new(flate2::read::GzDecoder::new(file));
    std::io::BufRead::lines(reader)
        .map(|l| l.map_err(Into::into))
        .collect()
}

/// Count a Wikipedia dump's words (`wikipedia.rs`) into a list.
fn fetch_wiki(out_dir: &Path, source: &WikiSource) -> Result<()> {
    println!("Downloading {}", source.url);
    let response = ureq::get(source.url)
        .timeout(std::time::Duration::from_secs(1800))
        .call()?;
    let words = crate::wikipedia::count_words(
        response.into_reader(),
        source.min_count,
        source.ethiopic_only,
    )?;
    write_list(
        &out_dir.join(source.output),
        words,
        source.supplement,
        source.min_count,
    )
}

/// The words of a `word count` list worth keeping. Split out of the fetch so
/// it can be tested without a network.
pub(crate) fn parse_frequency(text: &str, min_count: u64) -> BTreeSet<String> {
    text.lines()
        .filter_map(|line| {
            let (word, count) = line.rsplit_once(' ')?;
            let count: u64 = count.trim().parse().ok()?;
            let word = word.trim().to_lowercase();
            let wordlike = word.chars().any(char::is_alphabetic)
                && word
                    .chars()
                    .all(|c| c.is_alphabetic() || c == '\'' || c == '-')
                && !word.starts_with(['-', '\''])
                && !word.ends_with(['-', '\'']);
            (count >= min_count && wordlike).then_some(word)
        })
        .collect()
}

pub(crate) fn download(url: &str, dest: &Path) -> Result<()> {
    println!("Downloading {url}");
    let raw = http_get(url).with_context(|| format!("download {url}: HTTP request failed"))?;
    fs::write(dest, &raw).with_context(|| format!("write {} failed", dest.display()))?;
    println!("  saved {} ({} bytes)", dest.display(), raw.len());
    Ok(())
}

/// Read the `SET <encoding>` directive out of a `.aff`.
///
/// **This is the encoding of the whole dictionary pair, `.dic`
/// included** — Hunspell declares it once. Reading each file's own
/// bytes and falling back to Latin-1 is how Polish and Greek shipped as
/// mojibake: the `.aff` decoded, the `.dic` did not, and nothing
/// failed. (German survived only because German *is* Latin-1.) So an
/// unrecognised or absent `SET` is an error rather than a guess.
pub(crate) fn detect_encoding(aff_path: &Path) -> Result<Encoding> {
    let bytes = fs::read(aff_path).with_context(|| format!("read {}", aff_path.display()))?;
    encoding_of_aff(&bytes)
        .with_context(|| format!("determining the encoding of {}", aff_path.display()))
}

/// The byte-level half of [`detect_encoding`], split out so it can be
/// tested without touching the filesystem.
pub(crate) fn encoding_of_aff(bytes: &[u8]) -> Result<Encoding> {
    // A UTF-8 BOM would otherwise glue itself to the front of the very
    // first line and hide a `SET` sitting there — pt_BR ships one.
    let bytes = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes);

    // Latin-1 view of the whole file: safe on any byte, which matters
    // because the encoding is what we are still looking for. Not just
    // the head — ar.aff declares `SET` on line 360, after its `AF` table —
    // and the separator may be a tab (`SET\tUTF-8`), as ar.aff writes it.
    let preview: String = bytes.iter().map(|&b| b as char).collect();
    let declared = preview
        .lines()
        .filter_map(|l| l.split('#').next())
        .find_map(|l| {
            let mut words = l.split_whitespace();
            (words.next() == Some("SET"))
                .then(|| words.next())
                .flatten()
        })
        .map(str::to_uppercase);

    let normalized = declared
        .as_deref()
        .map(|e| e.replace("ISO-8859", "ISO8859"));
    match normalized.as_deref() {
        Some("UTF-8") => Ok(Encoding::Utf8),
        Some("ISO8859-1" | "LATIN1" | "WINDOWS-1252") => Ok(Encoding::Latin1),
        Some("ISO8859-2" | "LATIN2") => Ok(Encoding::Latin2),
        Some("ISO8859-7") => Ok(Encoding::Greek),
        Some("ISO8859-15" | "LATIN9") => Ok(Encoding::Latin9),
        Some(other) => bail!(
            "declares `SET {other}`, which this expander cannot decode. \
             Add the codepage to xtask/src/consts.rs and a variant to \
             `Encoding` — do NOT let it fall through to Latin-1, that is \
             what silently mangled Polish and Greek."
        ),
        None => bail!(
            "no `SET <encoding>` directive, so the encoding of the matching \
             .dic is unknown. Guessing here corrupts every non-ASCII word \
             without failing; add an explicit SET or extend \
             `encoding_of_aff`."
        ),
    }
}

/// Read a Hunspell `.aff` or `.dic` and decode it with the encoding
/// [`detect_encoding`] found in the pair's `.aff`.
pub(crate) fn read_hunspell_text(path: &Path, encoding: Encoding) -> Result<String> {
    let raw = fs::read(path).with_context(|| format!("read {}", path.display()))?;
    // Left in place the BOM becomes a U+FEFF on the first line, which
    // `str::trim` does not remove — quietly corrupting the first `.dic`
    // entry.
    let bytes = raw.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(&raw);
    match encoding {
        // Hunspell flags are *bytes*: hu_HU declares `SET UTF-8` and still
        // uses 8-bit flag characters that are not valid UTF-8. Decoding them
        // lossily turned every one into U+FFFD and merged thousands of
        // different flags into one. So an invalid byte is kept as its own
        // private-use character, which compares equal only to itself and
        // never passes the letters-only filter on an output word.
        Encoding::Utf8 => Ok(decode_utf8_keeping_bytes(bytes)),
        // Every ISO-8859-N agrees with Unicode below 0xA0; only the
        // top 96 bytes need a table, and Latin-1's is the identity.
        Encoding::Latin1 => Ok(bytes.iter().map(|&b| b as char).collect()),
        Encoding::Latin2 => Ok(decode_high(bytes, &LATIN2_HIGH)),
        Encoding::Greek => Ok(decode_high(bytes, &GREEK_HIGH)),
        Encoding::Latin9 => Ok(bytes
            .iter()
            .map(|&b| match b {
                0xA4 => '€',
                0xA6 => 'Š',
                0xA8 => 'š',
                0xB4 => 'Ž',
                0xB8 => 'ž',
                0xBC => 'Œ',
                0xBD => 'œ',
                0xBE => 'Ÿ',
                _ => b as char,
            })
            .collect()),
    }
}

/// UTF-8 with every invalid byte `b` mapped to `U+F700 + b` instead of a
/// replacement character. See the caller for why.
pub(crate) fn decode_utf8_keeping_bytes(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len());
    let mut rest = bytes;
    loop {
        match std::str::from_utf8(rest) {
            Ok(valid) => {
                out.push_str(valid);
                return out;
            }
            Err(e) => {
                let (valid, after) = rest.split_at(e.valid_up_to());
                out.push_str(std::str::from_utf8(valid).unwrap_or_default());
                let Some((&bad, tail)) = after.split_first() else {
                    return out;
                };
                out.push(char::from_u32(0xF700 + u32::from(bad)).unwrap_or('\u{FFFD}'));
                rest = tail;
            }
        }
    }
}

/// Decode a single-byte codepage: `0x00..0xA0` pass through as their
/// own code point, `0xA0..=0xFF` come from `high`.
fn decode_high(bytes: &[u8], high: &[char; 96]) -> String {
    bytes
        .iter()
        .map(|&b| {
            if b < 0xA0 {
                b as char
            } else {
                high[usize::from(b) - 0xA0]
            }
        })
        .collect()
}

pub(crate) fn process_en(input: &Path, output: &Path) -> Result<()> {
    let raw = fs::read_to_string(input).with_context(|| format!("read {}", input.display()))?;
    let mut words: BTreeSet<String> = BTreeSet::new();
    for line in raw.lines() {
        let w = line.trim().to_ascii_lowercase();
        if w.is_empty() {
            continue;
        }
        // Keep only pure-letter words.
        if w.chars().all(|c| c.is_ascii_lowercase()) {
            words.insert(w);
        }
    }
    write_sorted(output, &words)?;
    println!("  en_us.txt: {} words", words.len());
    Ok(())
}

/// Hunspell `.dic` + `.aff` → expanded surface-form list.
///
/// Expansion takes an inflected language from ~350k stems to 1M+
/// entries, which FST encoding grows a further ~3-5× on disk — still
/// within the embed budget. [`ExpandMode::StemsOnly`] skips it; see the
/// enum for the one dictionary that needs that.
pub(crate) fn process_hunspell_with_aff(
    dic: &Path,
    aff: &Path,
    output: &Path,
    mode: ExpandMode,
    extras: &Extras,
) -> Result<()> {
    // The .aff declares the encoding for both halves of the pair.
    let encoding = detect_encoding(aff)?;
    // Stems-only never reads a rule, so it never needs the rules parsed:
    // ar.aff uses `FLAG long` with an `AF` alias table, which the
    // expander does not model and has no reason to for stems.
    let parsed = match mode {
        ExpandMode::Full | ExpandMode::Shallow => {
            let aff_text = read_hunspell_text(aff, encoding)?;
            Some(
                hunspell::Aff::parse(&aff_text)
                    .with_context(|| format!("parse {}", aff.display()))?,
            )
        }
        ExpandMode::StemsOnly => None,
    };

    let dic_text = read_hunspell_text(dic, encoding)?;
    let mut words: BTreeSet<String> = BTreeSet::new();
    let mut stem_count = 0usize;
    let mut iter = dic_text.lines();
    let _count = iter.next(); // first Hunspell line is the entry count

    for line in iter {
        let line = line.trim();
        if line.is_empty() || line.starts_with('+') || line.starts_with('#') {
            continue;
        }
        let (stem, flags) = dic_entry(line);
        if stem.is_empty() || is_abbreviation(stem) {
            continue;
        }
        stem_count += 1;
        let forms = match &parsed {
            Some(parsed) if mode == ExpandMode::Shallow => parsed.expand_to(stem, flags, 0),
            Some(parsed) => parsed.expand(stem, flags),
            None => std::iter::once(stem.to_owned()).collect(),
        };
        for form in forms {
            let lower: String = form.chars().flat_map(char::to_lowercase).collect();
            let acceptable = lower
                .chars()
                .all(|c| c.is_alphabetic() || matches!(c, '\'' | '-' | 'ʼ' | '\u{2019}'));
            let has_letter = lower.chars().any(|c| c.is_alphabetic());
            if acceptable && has_letter {
                words.insert(lower);
            }
        }
    }
    apply_extras(&mut words, extras);

    write_sorted(output, &words)?;
    let name = output.file_name().and_then(|s| s.to_str()).unwrap_or("?");
    let how = match mode {
        ExpandMode::Full => format!("expanded from {stem_count} stems via .aff rules"),
        ExpandMode::Shallow => format!("{stem_count} stems, one layer of affixes"),
        ExpandMode::StemsOnly => format!("{stem_count} stems, affix expansion skipped"),
    };
    println!("  {name}: {} forms ({how})", words.len());
    Ok(())
}

/// `(stem, flags)` of one `.dic` line.
///
/// A line is `word[/FLAGS]` followed, in some dictionaries, by morphological
/// fields: after a tab (`og<TAB>700`, `észrevétel/4<TAB>3` in is_IS and
/// hu_HU) or after a space (`kat/S po:noun`). Left on, the field is glued to
/// the word and the letters-only filter drops the whole entry — which cost
/// Hungarian `hogy` and Icelandic `og` and `við`, most of the function words.
pub(crate) fn dic_entry(line: &str) -> (&str, &str) {
    let head = line.split('\t').next().unwrap_or(line);
    let head = match head.split_once(' ') {
        Some((word, rest)) if is_morph_field(rest) => word,
        _ => head,
    };
    match head.split_once('/') {
        Some((stem, flags)) => (stem.trim(), flags.trim()),
        None => (head.trim(), ""),
    }
}

/// An all-capitals entry of two or more letters (`SZS`, `SMS`, `OSN`): an
/// abbreviation, not a word. Lowercased by the pipeline it becomes `szs` and
/// matches what a QWERTZ keyboard makes of the English `sys` — a collision
/// the dictionaries have no business causing. Scripts without case never
/// count: their letters are not uppercase.
fn is_abbreviation(stem: &str) -> bool {
    let letters: Vec<char> = stem.chars().filter(|c| c.is_alphabetic()).collect();
    letters.len() >= 2 && letters.iter().all(|c| c.is_uppercase())
}

/// `po:noun`, `st:stem`, … — two lowercase letters and a colon.
fn is_morph_field(text: &str) -> bool {
    let mut chars = text.trim_start().chars();
    matches!(
        (chars.next(), chars.next(), chars.next()),
        (Some(a), Some(b), Some(':')) if a.is_ascii_lowercase() && b.is_ascii_lowercase()
    )
}

/// Write `words` sorted, one per line, to `path`. A `.gz` suffix wraps
/// the stream in `GzEncoder`, cutting the bulk wordlists ~5× (uk_ua:
/// 84 MB raw, ~25 MB gzipped) and with them the first-clone size.
pub(crate) fn write_sorted(path: &Path, words: &BTreeSet<String>) -> Result<()> {
    let file = File::create(path).with_context(|| format!("create {}", path.display()))?;
    let is_gz = path
        .extension()
        .and_then(|s| s.to_str())
        .is_some_and(|s| s.eq_ignore_ascii_case("gz"));
    let mut w: Box<dyn Write> = if is_gz {
        // `Compression::default()` is level 6.
        Box::new(BufWriter::new(flate2::write::GzEncoder::new(
            file,
            flate2::Compression::default(),
        )))
    } else {
        Box::new(BufWriter::new(file))
    };
    for word in words {
        writeln!(w, "{word}")?;
    }
    Ok(())
}

pub(crate) fn http_get(url: &str) -> Result<Vec<u8>> {
    let resp = ureq::get(url)
        .timeout(std::time::Duration::from_secs(120))
        .call()?;
    let mut buf = Vec::new();
    resp.into_reader().read_to_end(&mut buf)?;
    Ok(buf)
}

/// [`Extras`] in field order: prefixes, then respellings of the
/// prefixed forms too, then drops — so a dropped form cannot come back
/// through a prefix or a respelling.
fn apply_extras(words: &mut BTreeSet<String>, extras: &Extras) {
    let prefixed: Vec<String> = extras
        .prefixes
        .iter()
        .flat_map(|p| words.iter().map(move |w| format!("{p}{w}")))
        .collect();
    words.extend(prefixed);
    for (from, to) in extras.respell {
        let respelled: Vec<String> = words
            .iter()
            .filter(|w| w.contains(from))
            .map(|w| w.replace(from, to))
            .collect();
        words.extend(respelled);
    }
    for form in extras.drop {
        words.remove(*form);
    }
}
