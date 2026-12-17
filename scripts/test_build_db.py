"""检查离线词库导入和例句筛选，不依赖本地完整词库。"""

import csv
import gzip
import sqlite3
import tempfile
import unittest
from contextlib import closing
from pathlib import Path

from scripts.build_db import build
from scripts.prepare_examples import select, terms


class BuildTests(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.folder = Path(tmp.name)
        self.source = self.folder / "ecdict.csv"
        self.target = self.folder / "ecdict.sqlite3"
        with self.source.open("w", newline="", encoding="utf-8") as stream:
            csv.writer(stream).writerows([
                ("word", "phonetic", "translation", "frq", "definition"),
                ("apple", "æpl", r"n. 苹果\r\n[医] 苹果", "200", "a fruit"),
                ("APPLE", "", "重复词条", "0", ""),
                ("apple   pie", "", "苹果馅饼", "", ""),
                ("absent", "", "", "0", ""),
            ])
        self.assertEqual(build(self.source, self.target), 2)

    def test_import(self):
        with closing(sqlite3.connect(self.target)) as db:
            self.assertEqual(db.execute("SELECT * FROM entries ORDER BY word").fetchall(), [
                ("apple", "æpl", "n. 苹果\n[医] 苹果", 200),
                ("apple pie", "", "苹果馅饼", 0),
            ])
            self.assertEqual(db.execute("SELECT * FROM definitions").fetchall(),
                             [("apple", "a fruit")])

    def test_bad_import_preserves_dictionary(self):
        original = self.target.read_bytes()
        self.source.write_text("word,phonetic,translation,frq\nbroken,,", encoding="utf-8")
        with self.assertRaises(ValueError):
            build(self.source, self.target)
        self.assertEqual(self.target.read_bytes(), original)

    def test_example_import(self):
        pack = self.folder / "examples.tsv.gz"
        rows = [
            ("apple pie", 1, "I like apple pie.", "我喜欢苹果派。", "1", "A", "2", "B"),
            ("apple pie", 2, "Try the apple pie.", "尝尝苹果派。", "", "", "", ""),
        ]
        with gzip.open(pack, "wt", encoding="utf-8", newline="") as stream:
            writer = csv.writer(stream, delimiter="\t")
            writer.writerows(reversed(rows))
            writer.writerow(("other", 1, "Other.", "其他。", "", "", "", ""))
        build(self.source, self.target, pack)
        with closing(sqlite3.connect(self.target)) as db:
            self.assertEqual(db.execute("SELECT * FROM examples ORDER BY position").fetchall(), rows)
        original = self.target.read_bytes()
        pack.write_bytes(b"broken")
        with self.assertRaises(gzip.BadGzipFile):
            build(self.source, self.target, pack)
        self.assertEqual(self.target.read_bytes(), original)


class PrepareExamplesTests(unittest.TestCase):
    def test_example_matching(self):
        matches = set(terms("I can’t eat apple pie, but I like pineapple."))
        self.assertIn("can't", matches)
        self.assertIn("apple pie", matches)
        self.assertNotIn("pie but", matches)
        self.assertNotIn("pine", matches)
        self.assertNotIn("apple", set(terms("Pineapple juice.")))

    def test_example_selection(self):
        rows = [
            ("I like apple pie.", "我喜欢苹果派。", "1", "A", "2", "B"),
            ("I like apple pie!", "我爱吃苹果派！", "3", "C", "4", "D"),
        ]
        local = [("apple", "Try this apple.", "尝尝这个苹果。")]
        result = list(select({"apple", "apple pie"}, rows, local))
        self.assertEqual(len(result), 2)
        self.assertEqual(result[0][:4], ("apple", 1, "Try this apple.", "尝尝这个苹果。"))
        self.assertEqual(result[1], ("apple pie", 1, *rows[0]))
