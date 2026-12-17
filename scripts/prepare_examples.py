"""从 Tatoeba 的三份本地导出文件生成按词条排序的双语例句包。"""

import bz2
import csv
import gzip
import re
import subprocess
from collections import defaultdict
from difflib import SequenceMatcher
from pathlib import Path

DATA_DIR = Path(__file__).resolve().parents[1] / "data"
TATOEBA_DIR = DATA_DIR / "tatoeba"
TOKEN = re.compile(r"\w+(?:['-]\w+)*")


def sentences(lang, ids):
    result = {}
    with bz2.open(TATOEBA_DIR / f"{lang}_sentences_detailed.tsv.bz2", "rt", encoding="utf-8") as stream:
        for line in stream:
            number, _, text, author, *_ = line.split("\t")
            if number in ids and author and author != r"\N":
                text = " ".join(text.split())
                if text.isprintable():
                    result[number] = (text, author)
    return result


def pairs():
    with bz2.open(TATOEBA_DIR / "eng-cmn_links.tsv.bz2", "rt", encoding="utf-8") as stream:
        links = [line.split() for line in stream]
    english = sentences("eng", {en for en, _ in links})
    chinese = sentences("cmn", {zh for _, zh in links})
    # 仅更新语料时需要 ICU，查词和从例句包重建 SQLite 均无需安装。
    original = "\n".join(text for text, _ in chinese.values())
    simplified = subprocess.run(
        ["uconv", "-x", "Traditional-Simplified"], input=original,
        encoding="utf-8", capture_output=True, check=True,
    ).stdout.split("\n")
    translations = dict(zip(chinese, simplified, strict=True))
    for en, zh in links:
        if en not in english or zh not in chinese:
            continue
        text, author = english[en]
        translation = translations[zh]
        if not re.search(r"[一-鿿]", translation) or len(text) > 160 or len(translation) > 90:
            continue
        yield text, translation, en, author, zh, chinese[zh][1]


def terms(text):
    """匹配完整词和连续短语，不跨越标点，也不拆开缩写或连字符词。"""
    text = text.lower().replace("’", "'")
    tokens = list(TOKEN.finditer(text))
    for i, token in enumerate(tokens):
        yield token.group()
        for j in range(i + 1, min(i + 5, len(tokens))):
            if text[tokens[j - 1].end():tokens[j].start()] != " ":
                break
            yield text[token.start():tokens[j].end()]


def select(vocabulary, corpus, local=()):
    # 先挑有一定上下文、能在终端一行读完的句子，再排除重复译文。
    selected = defaultdict(list)
    for word, en, zh in local:
        if word not in vocabulary or word not in en.lower() or not zh:
            raise ValueError(f"请检查本地例句：{word}")
        selected[word].append((en, zh, "", "", "", ""))
    custom = set(selected)
    for pair in sorted(corpus, key=lambda row: abs(len(row[0]) - 36)):
        for word in (set(terms(pair[0])) & vocabulary) - custom:
            examples = selected[word]
            if len(examples) < 2 and not any(
                old[1] == pair[1] or SequenceMatcher(None, old[0].lower(), pair[0].lower()).ratio() > 0.85
                for old in examples
            ):
                examples.append(pair)
    for word in sorted(selected):
        for rank, pair in enumerate(selected[word], 1):
            yield word, rank, *pair


if __name__ == "__main__":
    with (DATA_DIR / "ecdict.csv").open(encoding="utf-8-sig", newline="") as stream:
        vocabulary = {" ".join(r["word"].lower().split()) for r in csv.DictReader(stream) if r["translation"]}
    with (DATA_DIR / "local_examples.tsv").open(encoding="utf-8", newline="") as stream:
        rows = list(select(vocabulary, pairs(), csv.reader(stream, delimiter="\t")))
    if not rows:
        raise SystemExit("没有可用的双语例句，请检查 data/tatoeba/ 下的语料文件。")
    with gzip.open(DATA_DIR / "examples.tsv.gz", "wt", encoding="utf-8", newline="") as stream:
        csv.writer(stream, delimiter="\t").writerows(rows)
    print(f"共 {len(rows):,} 条用例，覆盖 {sum(row[1] == 1 for row in rows):,} 个词条。")
