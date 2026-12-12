# Language packs

A *language pack* is one dictionary — the files `<stem>.fst`,
`<stem>-surface.fst`, `-stop.txt`, `-weak.txt` — that the installers do
not carry. **Every installer, on every platform, carries the same two
things: all keyboard layouts and the English dictionary.** Every other
dictionary is fetched from this project's GitHub release when the user
asks; there is no per-platform difference and no language page in an
installer.

Which dictionaries are packs is one flag in `data/languages.toml`:
`download = true` (every language except English). Regional keyboards
(`fr-CA`) borrow the dictionary of their language and therefore its pack.

## For the user

**Settings → Languages.** *Your keyboards* lists the layouts the OS
reports with the state of each dictionary and a button when one can be
downloaded; *Download dictionaries for my keyboards (N)* fetches all of
them. *All languages* lists the whole catalog by region with a search
box. A downloaded pack can be removed again.

A pack is stored in `<data-local-dir>/poltertype/packs/wordlists/`
(`~/.local/share/poltertype/packs` on Linux) and is picked up by the
running app within a couple of seconds — no restart.

**The dictionaries of the OS keyboards arrive by themselves.** On start the
tray fetches the ones that are missing — a fresh install, or an update from
a version that still bundled them — retrying with growing pauses (15 s up to
hourly) while there is no network. That is the "default to the languages of
the OS" an installer page would give, on every platform. Anything else is
fetched only when a button is pressed, and a removed dictionary stays
removed (`<stem>.removed` beside the packs).

With `[updates].enabled = false` nothing is requested by itself: the
Languages pane opens once for a missing dictionary instead
(`[languages].offered` remembers it), and the same happens after three
failed attempts.

Offline machines: the packs are plain files. Download `pack-<stem>*.gz`
from the release on another machine, `gunzip` them (drop the `pack-` and
`.gz`: `pack-nl_nl.fst.gz` → `nl_nl.fst`) into
`<data-local-dir>/poltertype/packs/wordlists/` and `touch` the sibling
file `changed`; the running app picks them up.

## What is trusted, and how

```text
GitHub release vX.Y.Z
  packs.json            signed index, read from the running version's tag (ed25519, same key as latest.json)
  pack-nl_nl.fst.gz     one asset per file, gzip
  pack-nl_nl-surface.fst.gz ...
```

1. `packs.json` must verify against the key compiled into the binary.
   Its signed payload starts `poltertype-packs-v1`, so a `latest.json`
   signature can never be replayed as a pack index.
2. Every file must hash (SHA-256 of the gzip) to the index's value, and
   its URL must begin with this repository's release-download prefix.
3. A file's name must be `<stem>.fst`, `-surface.fst`, `-stop.txt` or
   `-weak.txt` of the pack's own stem — nothing outside `wordlists/`.
4. Compressed and decompressed sizes are capped.
5. Files are written as `.part` and renamed together, the main FST last:
   a half-installed pack is never loaded.

`PACK_FORMAT` (in `poltertype-update`) is the on-disk dictionary format.
An index in another format offers no packs rather than garbage.

## For the maintainer

CI (`release.yml`, job `packs`) fetches the Hunspell and frequency
sources of every `download = true` language (`cargo xtask wordlists fetch
<stems>`), builds the FSTs through `poltertype-core/build.rs` into
`target/dist/packs/`, and runs `cargo xtask packs build --tag vX.Y.Z`,
which gzips them and writes an **unsigned** `packs.json`. The fetched
words go to `data/wordlists/downloads/` (gitignored); a plain checkout
without them builds from the bulk lists still committed beside the curated
`-extras`/`-stop`/`-weak` files, so local builds need no network.

Signing is part of the release procedure, not an extra: `cargo xtask
release sign vX.Y.Z --key …` signs `latest.json` **and** `packs.json` in
one command (`docs/RELEASING.md`). An unsigned `packs.json` is refused by
every app, so forgetting it degrades to "no dictionaries offered", not to
anything unsafe — but every user of every non-English language would be
in that state.

### Adding a pack

1. Catalog row gets `download = true`.
2. A source in `xtask/src/consts.rs`: `HUNSPELL_SOURCES` first choice;
   where no Hunspell dictionary exists, `FREQUENCY_SOURCES` (an
   OpenSubtitles count list) or `WIKI_SOURCES` (the language's Wikipedia,
   counted by `xtask/src/wikipedia.rs`). `SUPPLEMENT_SOURCES` adds a count
   list to a Hunspell result that misses the common words. The counted
   lists have no inflection rules and are weaker; the credits table in
   `data/wordlists/CREDITS.md` says which are which.
3. `cargo xtask wordlists fetch <stem>` — read the reported form count; tens of
   millions means the affix table is combinatorial and wants
   `ExpandMode::StemsOnly` (Hebrew, Mongolian, Galician).
4. Credit the source in `data/wordlists/CREDITS.md`.

### Testing without a release

A **debug** build reads `POLTERTYPE_PACKS_URL` (the `packs.json` URL) and
`POLTERTYPE_PACKS_PUBKEY` (base64 ed25519 public key) and trusts those
instead; release builds ignore both. Serve the output of
`cargo xtask packs build --tag vX.Y.Z` over HTTP, sign it with a key of your own
(`cargo xtask packs sign … --key`), and the whole path — index, hash,
unpack, live reload — runs offline.
