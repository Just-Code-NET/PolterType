#!/usr/bin/env python3
"""Generate data/layout-mappings/<stem>.toml from the system's xkb data.

    python3 -I scripts/gen-layout-from-xkb.py            # every catalog language with no TOML yet
    python3 -I scripts/gen-layout-from-xkb.py uk_ua ...  # only these stems, overwriting

xkb knows what every keyboard produces per key, so the table is read from
libxkbcommon instead of transcribed from a picture. Only group 1, levels 1
and 2 (plain, shift) are read: that is all the engine tracks. The result is
meant to be reviewed by a human who types the language.
"""
import ctypes
import ctypes.util
import pathlib
import sys
import tomllib
import unicodedata

ROOT = pathlib.Path(__file__).resolve().parent.parent
CATALOG = ROOT / "data" / "languages.toml"
OUT = ROOT / "data" / "layout-mappings"

# Win SC Set-1 scancodes of the character block == evdev keycodes; xkb adds 8.
SCANCODES = (
    list(range(0x02, 0x0E)) + list(range(0x10, 0x1C)) + list(range(0x1E, 0x29))
    + [0x29, 0x2B] + list(range(0x2C, 0x36)) + [0x56]
)
ROWS = [
    ("Number row", range(0x02, 0x0E)),
    ("Top letter row", range(0x10, 0x1C)),
    ("Home row", range(0x1E, 0x29)),
    ("Left of 1 (backtick position)", [0x29]),
    ("Key above Enter", [0x2B]),
    ("Bottom row", range(0x2C, 0x36)),
    ("Extra key of the 105-key board, left of Z", [0x56]),
]
# Dead keys are recorded as their spacing character — what lands in a
# mid-correction buffer the rare time someone presses one alone.
DEAD = {
    "dead_acute": "´", "dead_grave": "`", "dead_circumflex": "^", "dead_diaeresis": "¨",
    "dead_tilde": "~", "dead_cedilla": "¸", "dead_caron": "ˇ", "dead_abovering": "°",
    "dead_macron": "¯", "dead_breve": "˘", "dead_abovedot": "˙", "dead_ogonek": "˛",
    "dead_doubleacute": "˝", "dead_stroke": "/", "dead_belowdot": ".", "dead_hook": "ˀ",
    "dead_horn": "'", "dead_currency": "¤", "dead_greek": "µ",
}

xkb = ctypes.CDLL(ctypes.util.find_library("xkbcommon") or "libxkbcommon.so.0")
xkb.xkb_context_new.restype = ctypes.c_void_p
xkb.xkb_keymap_new_from_names.restype = ctypes.c_void_p
xkb.xkb_keymap_new_from_names.argtypes = [ctypes.c_void_p, ctypes.c_void_p, ctypes.c_int]
xkb.xkb_keymap_key_get_syms_by_level.argtypes = [
    ctypes.c_void_p, ctypes.c_uint32, ctypes.c_uint32, ctypes.c_uint32,
    ctypes.POINTER(ctypes.POINTER(ctypes.c_uint32)),
]
xkb.xkb_keysym_to_utf8.argtypes = [ctypes.c_uint32, ctypes.c_char_p, ctypes.c_size_t]
xkb.xkb_keysym_get_name.argtypes = [ctypes.c_uint32, ctypes.c_char_p, ctypes.c_size_t]


class Names(ctypes.Structure):
    _fields_ = [(f, ctypes.c_char_p) for f in ("rules", "model", "layout", "variant", "options")]


def glyph(keymap, scancode, level):
    syms = ctypes.POINTER(ctypes.c_uint32)()
    n = xkb.xkb_keymap_key_get_syms_by_level(keymap, scancode + 8, 0, level, ctypes.byref(syms))
    if n < 1:
        return None
    sym = syms[0]
    buf = ctypes.create_string_buffer(16)
    if xkb.xkb_keysym_to_utf8(sym, buf, 16) > 0:
        ch = buf.value.decode()
        # Zero-width joiners (Persian ZWNJ, ZWJ) are format characters: not
        # printable, yet real keys. They are written as `\\uXXXX` escapes.
        if unicodedata.category(ch) == "Cf":
            return ch
        return ch if ch.isprintable() and not ch.isspace() else None
    name = ctypes.create_string_buffer(64)
    xkb.xkb_keysym_get_name(sym, name, 64)
    return DEAD.get(name.value.decode())


def compile_keymap(spec):
    layout, _, variant = spec.partition("(")
    names = Names(b"evdev", b"pc105", layout.encode(), variant.rstrip(")").encode(), b"")
    ctx = xkb.xkb_context_new(0)
    keymap = xkb.xkb_keymap_new_from_names(ctx, ctypes.byref(names), 0)
    if not keymap:
        raise SystemExit(f"xkb: cannot compile {spec!r}")
    return keymap


def toml_str(s):
    out = []
    for ch in s:
        if ch == "\\":
            out.append("\\\\")
        elif ch == '"':
            out.append('\\"')
        elif unicodedata.category(ch) == "Cf":
            out.append("\\u%04X" % ord(ch))
        else:
            out.append(ch)
    return '"' + "".join(out) + '"'


def render(lang, keymap):
    lines = [
        f"# Layout mapping: {lang['name']} ({lang['english']}).",
        "#",
        f"# Generated from xkb `{lang['xkb']}` (scripts/gen-layout-from-xkb.py) and keyed by",
        "# Win SC Set-1 scancode. Only the plain and shift levels are tracked; AltGr",
        "# characters are deliberately absent. Where a key is not listed it produces",
        "# nothing at those levels. If your keyboard differs, copy this file to",
        "# <config-dir>/poltertype/layouts/ and edit — a user TOML with the same id",
        "# wins over the bundled one.",
        "",
        f"id     = {toml_str(lang['id'])}",
        f"name   = {toml_str(lang['name'])}",
        f"script = {toml_str(lang['script'])}",
        "",
        "[keys]",
    ]
    count = 0
    for title, codes in ROWS:
        rows = []
        for sc in codes:
            plain, shift = glyph(keymap, sc, 0), glyph(keymap, sc, 1)
            if plain is None:
                continue
            cell = f"plain = {toml_str(plain)}"
            if shift is not None:
                cell += f", shift = {toml_str(shift)}"
            rows.append(f"0x{sc:02X} = {{ {cell} }}")
            count += 1
        if rows:
            lines.append(f"# {title}")
            lines.extend(rows)
    return "\n".join(lines) + "\n", count


def main():
    langs = tomllib.loads(CATALOG.read_text(encoding="utf-8"))["languages"]
    wanted = set(sys.argv[1:])
    for lang in langs:
        path = OUT / f"{lang['stem']}.toml"
        if wanted and lang["stem"] not in wanted:
            continue
        if not wanted and path.exists():
            continue
        text, count = render(lang, compile_keymap(lang["xkb"]))
        path.write_text(text, encoding="utf-8")
        print(f"{lang['stem']:8} {lang['xkb']:10} {count} keys")


main()
