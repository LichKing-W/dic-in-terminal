"""将 ECDICT 的 CSV 转换为可直接查询的本地词库。"""

import csv
import gzip
import sqlite3
from contextlib import closing
from pathlib import Path
from tempfile import TemporaryDirectory

DATA_DIR = Path(__file__).resolve().parents[1] / "data"


def entries(source):
    with source.open(encoding="utf-8-sig", newline="") as stream:
        rows = csv.DictReader(stream, strict=True)
        for row in rows:
            if None in row or None in row.values():
                raise ValueError(f"第 {rows.line_num} 行字段不完整")
            word = " ".join(row["word"].split())
            meaning = row["translation"].replace(r"\r", "").replace(r"\n", "\n")
            meaning = "\n".join(line.strip() for line in meaning.splitlines() if line.strip())
            if word and meaning:
                yield word, row["phonetic"].strip(), meaning, int(row["frq"] or 0)


def add_definitions(db, source):
    """独立保存英文释义，兼容未包含 definition 列的 CSV 和原有词库。"""
    db.execute("""
        CREATE TABLE definitions (
            word TEXT PRIMARY KEY COLLATE NOCASE,
            definition TEXT NOT NULL
        ) WITHOUT ROWID
    """)
    with source.open(encoding="utf-8-sig", newline="") as stream:
        rows = csv.DictReader(stream, strict=True)
        if "definition" not in rows.fieldnames:
            return
        db.executemany(
            "INSERT OR IGNORE INTO definitions VALUES (?, ?)",
            ((" ".join(row["word"].split()), row["definition"].replace(r"\r", "").replace(r"\n", "\n"))
             for row in rows if row["definition"].strip() and row["translation"].strip()),
        )


def build(source, target, example_pack=None):
    # 在同一文件系统内构建并替换，导入失败时保留原词库。
    with TemporaryDirectory(dir=target.parent) as folder:
        temp = Path(folder) / target.name
        with closing(sqlite3.connect(temp)) as db, db:
            db.execute("""
                CREATE TABLE entries (
                    word TEXT PRIMARY KEY COLLATE NOCASE,
                    phonetic TEXT NOT NULL,
                    meaning TEXT NOT NULL,
                    frequency_rank INTEGER NOT NULL
                ) WITHOUT ROWID
            """)
            db.executemany("INSERT OR IGNORE INTO entries VALUES (?, ?, ?, ?)", entries(source))
            db.execute("CREATE INDEX common ON entries(word, frequency_rank) WHERE frequency_rank > 0")
            count = db.execute("SELECT count(*) FROM entries").fetchone()[0]
            if not count:
                raise ValueError("没有可用的英汉词条")
            add_definitions(db, source)
            db.execute("""
                CREATE TABLE examples (
                    word TEXT COLLATE NOCASE,
                    position INTEGER CHECK(position IN (1, 2)),
                    english TEXT NOT NULL,
                    chinese TEXT NOT NULL,
                    en_id TEXT, en_author TEXT, zh_id TEXT, zh_author TEXT,
                    PRIMARY KEY(word, position)
                ) WITHOUT ROWID
            """)
            if example_pack is not None:
                with gzip.open(example_pack, "rt", encoding="utf-8", newline="") as stream:
                    db.executemany(
                        "INSERT INTO examples VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
                        csv.reader(stream, delimiter="\t", strict=True),
                    )
                db.execute("DELETE FROM examples WHERE word NOT IN (SELECT word FROM entries)")
                if not db.execute("SELECT 1 FROM examples LIMIT 1").fetchone():
                    raise ValueError("例句包中没有匹配的词条")
        temp.replace(target)
    return count


if __name__ == "__main__":
    try:
        count = build(DATA_DIR / "ecdict.csv", DATA_DIR / "ecdict.sqlite3", DATA_DIR / "examples.tsv.gz")
    except (OSError, EOFError, csv.Error, ValueError, KeyError, sqlite3.Error) as exc:
        raise SystemExit(f"导入失败，请检查 data/ecdict.csv、data/examples.tsv.gz 和目录权限。{exc}") from exc
    print(f"已导入 {count:,} 个词条。")
