# Wordlist sources & licensing

The dictionaries shipped in this directory power the
`DictionaryDetector` in `poltertype-detect`. Each source has a different
license; we list them here so contributors and downstream packagers
can audit the project's overall license posture.

The PolterType binary is MIT-licensed, and stays MIT: every source
here permits verbatim redistribution, and each licence attaches to
**the wordlist data**, not to the code that reads it. What differs
between sources is what redistributing *the bundle* obliges you to do
— which ranges from "nothing" (Public Domain, BSD, MPL) to
AGPL-3.0-or-later for Hebrew. The table below is the per-language
detail; read it before shipping a build to anyone else.

## en_us.txt, en_gb.txt

* **Source:** [`dwyl/english-words`](https://github.com/dwyl/english-words),
  file `words_alpha.txt`.
* **License:** Public Domain / Unlicense — see the source repo's
  `LICENSE.md`.
* **Processing:** dropped blank lines and non-`[a-z]+` entries,
  sorted, de-duplicated.
* **Size:** ~370k entries. Shared across US (`en_us`) and British (`en_gb`)
  English layouts.

## uk_ua.txt

* **Source:** [LibreOffice/dictionaries](https://github.com/LibreOffice/dictionaries),
  file `uk_UA/uk_UA.dic`. Itself derived from
  [brown-uk/dict_uk](https://github.com/brown-uk/dict_uk).
* **License:** **MPL 1.1** (Mozilla Public License). Authors:
  Andriy Rysin et al., 2007–. The dictionary stays under MPL even
  after embedding; consuming code (the PolterType engine) remains
  MIT.
* **Processing:** stripped Hunspell affix flags (`/...`), dropped
  `+cs=...` case-sensitive metadata, lowercased, kept only entries
  composed of Ukrainian letters + apostrophe + hyphen, sorted,
  de-duplicated.
* **Size:** ~333k entries.

## The other LibreOffice-derived lists

Everything below comes from
[LibreOffice/dictionaries](https://github.com/LibreOffice/dictionaries)
through one pipeline: download `.dic` + `.aff`, expand the affix rules
into surface forms (`xtask/src/hunspell/`), lowercase, keep entries
made of letters plus apostrophe and hyphen, sort, de-duplicate, gzip.
The exact URLs are in `xtask/src/consts.rs::HUNSPELL_SOURCES`; re-run
them with `cargo xtask wordlists fetch`.

**Every licence in this table attaches to the wordlist data only.**
The PolterType engine stays MIT. What the licence constrains is
redistribution of a *built binary that embeds these lists* — read the
row before shipping PolterType anywhere but your own machine. Each
entry was checked against the upstream licence file on 2026-08-01;
the generic "probably GPL, go and look" hedge that stood here before
was wrong about at least Russian, which is BSD.

| Stem | Upstream `.dic` | Licence | Forms |
|---|---|---|---|
| `ru_ru` | `ru_RU/ru_RU.dic` | BSD-style, 4-clause (A. I. Lebedev) | 1.4 M |
| `de_de` | `de/de_DE_frami.dic` | GPL-2 or GPL-3 | 789 k |
| `es_es` | `es/es_ES.dic` | GPL-3+ / LGPL-3+ / MPL-1.1+ (disjoint; pick one) | 652 k |
| `fr_fr` | `fr_FR/dictionaries/fr.dic` | MPL-2.0 (Dicollecte / Grammalecte) | 2.2 M |
| `pl_pl` | `pl_PL/pl_PL.dic` | GPL / LGPL / MPL / Apache-2.0 / CC-SA (pick one) | 4.0 M |
| `cs_cz` | `cs_CZ/cs_CZ.dic` | GPL, with GNU FDL 1.1 portions | 3.1 M |
| `el_gr` | `el_GR/el_GR.dic` | MPL-1.1 / GPL-2.0 / LGPL-2.1 (pick one) | 827 k |
| `he_il` | `he_IL/he_IL.dic` | **AGPL-3.0-or-later** (Hspell) — see below | 469 k |
| `tr_tr` | `tr_TR/tr_TR.dic` | MPL-2.0 | 5.8 M |
| `bg_bg` | `bg_BG/bg_BG.dic` | GPL-2 | 2.1 M |
| `it_it` | `it_IT/it_IT.dic` | GPL-3 | 3.3 M |
| `pt_pt` | `pt_PT/pt_PT.dic` | GPL-2-or-later | 1.3 M |
| `pt_br` | `pt_BR/pt_BR.dic` | LGPL-3 / MPL | 8.1 M |
| `ar` | `ar/ar.dic` | GPL-2.0+ / LGPL-2.1+ / MPL-1.1+ (Ayaspell; pick one) | 2.5 M |

### Hebrew is the row to look at twice

Hspell is **AGPL-3.0-or-later** — the strictest licence in this tree
and the only one with a network clause. It still attaches to the data
rather than to the engine, and PolterType builds no network service
out of it, so bundling it in a locally-installed desktop app is
within the terms. But it is a materially heavier obligation than
anything else here, and a downstream packager or a company shipping a
modified build needs to know it is present.

If it ever becomes awkward, `he_il` can be dropped without touching
another language: nothing else bundled uses the Hebrew script. Hebrew
detection would suffer, though. Since 0.39.0 a Hebrew word typed in
Hebrew leaves only on dictionary evidence, so without a list it never
leaves at all.

### Arabic ships stems too

Ayaspell's `ar.aff` compresses its flags into a 333-entry `AF` alias
table under `FLAG long`, and its rules attach the article and the
clitic particles (ال و ف ب ل ك) as prefixes — the same combinatorial
shape as Hebrew. `ar` is therefore processed with
`ExpandMode::StemsOnly`, and the article forms come back through the
source's `Extras` instead of the affix rules: every stem is also
emitted behind `ال`, `وال`, `بال`, `فال`, `كال` and `لل`, then every
form holding `لا` (or `لأ`, `لإ`, `لآ`) also in the one-code-point
spelling the `B` key types. That gives 2.5 M forms from 466 k `.dic`
lines. A word with a bare one-letter clitic (`وكتاب`, `بسم`) still
misses the dictionary, and stays as typed: plausibility does not decide
in Arabic or Hebrew.

### Hebrew also ships stems, not surface forms

`he_IL.aff` is not an inflection table — it is 3335 **prefix** rules
and zero suffix rules, encoding the clitic particles (ב ל כ מ ש ו ה,
and the legal pairs of them) as affixes. Expanding it faithfully
produces 60.6 M forms: a 141 MB `.txt.gz` here and a far larger FST
inside every installer. So `he_il` alone is processed with
`ExpandMode::StemsOnly` (`xtask/src/enums.rs`) and ships its 469 k
stems. A Hebrew word typed with a clitic prefix therefore misses the
dictionary and falls through to plausibility — which, for a script
nothing else here shares, is enough.

### Polish carries the wordlist on its own

`pl_pl.toml` maps to exactly the same characters as `en_us.toml`: the
standard Polish "programmer's" layout is US QWERTY with the diacritics
on AltGr, which PolterType does not track. So there is no pl-PL ↔
en-US correction to make, and the Polish wordlist exists for the other
direction — stopping Polish prose from being dragged toward whichever
other layout the user has active. See the header of
`data/layout-mappings/pl_pl.toml`.

## Language packs (downloaded, not shipped)

These dictionaries are **not in any installer and not in git**. CI expands
them from the upstream sources below into language packs published beside
each release, and the app downloads one only when the user asks
(`docs/LANGUAGE_PACKS.md`). Licences were read from each upstream's own
README or licence file on 2026-11-30; as above they attach to the word
data only. Sources are LibreOffice/dictionaries unless the Upstream column
says `wooorm/`, which republishes each dictionary under its own licence.

| Stem | Upstream | Licence |
|---|---|---|
| `nl_nl` | `nl_NL/nl_NL.dic` (OpenTaal) | Revised BSD or CC BY 3.0 |
| `sv_se` | `sv_SE/dictionaries/sv_SE.dic` | LGPL-3 |
| `da_dk` | `da_DK/da_DK.dic` | GPL-2 / LGPL-2.1 (pick one) |
| `nb_no` | `no/nb_NO.dic` | CC BY 4.0 |
| `ro_ro` | `ro/ro_RO.dic` | GPL-2 / LGPL-2.1 / MPL-1.1 (pick one) |
| `sk_sk` | `sk_SK/sk_SK.dic` | GPL-2 / LGPL-2.1 / MPL (pick one) |
| `sl_si` | `sl_SI/sl_SI.dic` | LGPL / GPL |
| `hr_hr` | `hr_HR/hr_HR.dic` | GPL-2 / LGPL-2.1 / MPL-1.1 (pick one) |
| `sr_rs` | `sr/sr.dic` | LGPL-3+ / MPL-2+ / GPL (pick one) |
| `bs_ba` | `bs_BA/bs_BA.dic` | GPL-2+ / LGPL-2.1+ / MPL-1.1+ (pick one) |
| `lt_lt` | `lt_LT/lt.dic` | BSD-style |
| `lv_lv` | `lv_LV/lv_LV.dic` | LGPL-2.1 |
| `et_ee` | `et_EE/et_EE.dic` | LGPL (with EKI licence for the lexicon) |
| `is_is` | `is/is.dic` | released into the public domain by its authors; Wiktionary parts per the file |
| `sq_al` | `sq_AL/sq_AL.dic` | GPL-2+ |
| `af_za` | `af_ZA/af_ZA.dic` | public domain / permission / LGPL (per word source) |
| `vi_vn` | `vi/vi_VN.dic` | GPL-2 |
| `gl_es` | `gl/gl_ES.dic` | GPL (stems only, no affix expansion) |
| `ca_es` | `ca/dictionaries/ca.dic` | LGPL / GPL |
| `be_by` | `be_BY/be-official.dic` | CC BY-SA 4.0 or LGPL-3 |
| `fa_ir` | `fa_IR/fa-IR.dic` | Apache-2.0 |
| `hu_hu` | `hu_HU/hu_HU.dic` | MPL-2 and LGPL-3+ |
| `hi_in` | `hi_IN/hi_IN.dic` | GPL |
| `id_id` | `id/id_ID.dic` | LGPL |
| `mn_mn` | `mn_MN/mn_MN.dic` | LaTeX Project Public License (stems only) |
| `sw_ke` | `sw_TZ/sw_TZ.dic` (Jambo) | LGPL |
| `th_th` | `th_TH/th_TH.dic` | LGPL |
| `cy_gb` | `wooorm/` `cy` | LGPL-3 |
| `eu_es` | `wooorm/` `eu` | GPL-2 (stems only, no affix expansion) |
| `ga_ie` | `wooorm/` `ga` | GPL-2 |
| `hy_am` | `wooorm/` `hy` | GPL-2 / LGPL-2.1 / MPL-1.1 (pick one) |
| `ka_ge` | `wooorm/` `ka` | MIT |
| `mk_mk` | `wooorm/` `mk` | GPL-3 |
| `az_az` | `mozillaz/spellchecker` `dictionaries/az` (wordlist from azerdict.com) | MPL-2.0 |

### Word lists counted from a corpus

Where no Hunspell dictionary exists — or the one that does misses the
common words — a plain list is counted from a corpus. **These are weaker
than a dictionary:** no inflection rules, so a form the corpus never held
is a miss, and a typo above the count floor is a hit.

| Stem | Source | Licence | Used as |
|---|---|---|---|
| `fi_fi`, `kk_kz` | OpenSubtitles frequency lists, `hermitdave/FrequencyWords` `content/2018` (counts ≥ 5 and ≥ 1) | CC BY-SA 4.0 (data), MIT (code) | the whole list |
| `hu_hu`, `nl_nl`, `et_ee`, `gl_es`, `eu_es` | the same, counts ≥ 5, 100, 100, 10, 10 | CC BY-SA 4.0 | added to the Hunspell result, which misses closed-class and modern words (hu `hogy`, nl `zijn`); Hungarian is stems only because `Full` is 68 M forms |
| `mt_mt`, `am_et`, `zu_za` | the language's own Wikipedia (`mtwiki`, `amwiki`, `zuwiki` `latest-pages-articles`), words seen ≥ 3 times; Amharic only words wholly in Ethiopic script | CC BY-SA 4.0 | the whole list |
| `mn_mn` | `mnwiki`, words seen ≥ 8 times | CC BY-SA 4.0 | added to the Hunspell stems |

## Refreshing

Use the `cargo xtask wordlists fetch` command to re-download and
re-process every source. The script verifies the upstream URLs return
200 and applies the same processing rules described above.

## User overrides

The runtime supports drop-in user wordlists at
`<config-dir>/poltertype/wordlists/<layout-id>.txt`. The format is
one lowercase word per line, blank lines / `#`-comments ignored.
Entries from the user file are merged into the embedded set at
startup — useful for adding domain-specific vocabulary (proper
nouns, project terms, slang) without rebuilding the binary.
