"""Checks for gen_languages.py: cd installers/wix && python3 -m unittest test_gen_languages

Runs against the real catalog and a fake data tree, so it needs neither
WiX nor a build. It guards what WiX would only reject on a Windows runner:
duplicate ids, and a ComponentRef to a component that was never authored.
"""
import collections
import json
import pathlib
import tempfile
import tomllib
import unittest
import xml.etree.ElementTree as ET

import gen_languages as g

HERE = pathlib.Path(__file__).resolve().parent
CATALOG = tomllib.loads((HERE.parent.parent / "data" / "languages.toml").read_text(encoding="utf-8"))["languages"]
NS = "{http://schemas.microsoft.com/wix/2006/wi}"


def fake_tree(root):
    """A data tree as build.rs would leave it: every layout, bundled dictionaries only."""
    (root / "layout-mappings").mkdir()
    (root / "wordlists").mkdir()
    by_stem = {l["stem"]: l for l in CATALOG}
    rows = []
    for lang in CATALOG:
        dictionary = lang.get("dictionary", lang["stem"])
        downloadable = by_stem[dictionary].get("download", False)
        has_words = by_stem[dictionary].get("download", False) or dictionary in ("en_us", "en_gb")
        bundled = has_words and not downloadable
        rows.append({"stem": lang["stem"], "id": lang["id"], "name": lang["name"], "english": lang["english"],
                     "region": lang["region"], "dictionary": bundled, "download": downloadable,
                     "dictionary_stem": dictionary })
        (root / "layout-mappings" / f"{lang['stem']}.toml").write_text("")
        if bundled and dictionary == lang["stem"]:
            (root / "wordlists" / f"{dictionary}.fst").write_text("")
    (root / "languages.toml").write_text("")
    (root / "languages.json").write_text(json.dumps(rows), encoding="utf-8")


class Generated(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.tmp = tempfile.TemporaryDirectory()
        root = pathlib.Path(cls.tmp.name)
        fake_tree(root)
        cls.tree = ET.fromstring(g.generate(root, HERE / "main.wxs"))

    @classmethod
    def tearDownClass(cls):
        cls.tmp.cleanup()

    def test_ids_of_definitions_are_unique(self):
        ids = [e.get("Id") for tag in ("Feature", "Component", "File", "RemoveFolder")
               for e in self.tree.iter(NS + tag)]
        self.assertEqual([k for k, v in collections.Counter(ids).items() if v > 1], [])

    def test_every_component_ref_has_a_component(self):
        comps = {e.get("Id") for e in self.tree.iter(NS + "Component")}
        refs = {e.get("Id") for e in self.tree.iter(NS + "ComponentRef")}
        self.assertEqual(refs - comps, set())

    def test_every_layout_is_installed(self):
        files = [f.get("Name") for f in self.tree.iter(NS + "File")
                 if f.get("Name").endswith(".toml") and f.get("Name") != "languages.toml"]
        self.assertEqual(len(files), len(CATALOG))

    def test_only_english_dictionaries_ship(self):
        dicts = {c.get("Id") for c in self.tree.iter(NS + "Component") if c.get("Id").startswith("Dict_")}
        self.assertEqual(dicts, {"Dict_en_us", "Dict_en_gb"})

    def test_the_catalog_the_app_reads_is_installed(self):
        names = [f.get("Name") for f in self.tree.iter(NS + "File")]
        self.assertIn("languages.toml", names)

    def test_there_is_no_language_page_to_answer(self):
        features = [f.get("Id") for f in self.tree.iter(NS + "Feature")]
        self.assertEqual(features, ["LanguagesFeature"])
        self.assertEqual(list(self.tree.iter(NS + "Condition")), [])


if __name__ == "__main__":
    unittest.main()
