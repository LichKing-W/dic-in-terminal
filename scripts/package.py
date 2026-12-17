"""Build a relocatable dic archive from a release binary and populated database."""

import csv
import json
import os
import shutil
import sqlite3
import subprocess
import sys
import tarfile
from contextlib import closing
from pathlib import Path
from tempfile import TemporaryDirectory


def write_notices(directory, packages):
    shutil.copy("data/LICENSE-ECDICT", directory)
    with (directory / "ATTRIBUTION.txt").open("w", encoding="utf-8") as out:
        out.write(
            "ECDICT · https://github.com/skywind3000/ECDICT · MIT (LICENSE-ECDICT)\n"
            "Tatoeba · https://tatoeba.org/ · CC BY 2.0 FR\n"
            "https://creativecommons.org/licenses/by/2.0/fr/\n"
            "英汉例句经筛选，中文已转换为简体。下表列出每个原句的编号及作者。\n"
            "原句链接 https://tatoeba.org/en/sentences/show/<id>\n\n"
        )
        with closing(sqlite3.connect("file:data/ecdict.sqlite3?mode=ro", uri=True)) as db:
            rows = db.execute("""
                SELECT en_id, en_author FROM examples WHERE en_id != ''
                UNION SELECT zh_id, zh_author FROM examples WHERE zh_id != ''
            """)
            csv.writer(out, delimiter="\t", lineterminator="\n").writerows(rows)
    with (directory / "THIRD-PARTY.txt").open("wb") as out:
        for package in packages:
            if package["source"] is None:
                continue
            root = Path(package["manifest_path"]).parent
            for path in sorted(root.iterdir()):
                if path.is_file() and path.name.startswith(("LICENSE", "COPYING", "NOTICE")):
                    label = f"{package['name']} {package['version']} / {path.name}"
                    out.write(f"\n\n--- {label} ---\n\n".encode() + path.read_bytes())


def package(target):
    metadata = json.loads(subprocess.check_output([
        "cargo", "metadata", "--locked", "--format-version=1", "--filter-platform", target,
    ]))
    version = next(p["version"] for p in metadata["packages"] if p["id"] == metadata["resolve"]["root"])
    name = f"dic-{version}-{target}"
    with TemporaryDirectory() as tmp:
        prefix = Path(tmp) / name
        share = prefix / "share/dic"
        share.mkdir(parents=True)
        (prefix / "bin").mkdir()
        shutil.copy(Path(metadata["target_directory"]) / target / "release/horizon", prefix / "bin/dic")
        shutil.copy("data/ecdict.sqlite3", share)
        write_notices(share, metadata["packages"])

        # Test the symlink from outside the checkout, including a missing override.
        link = Path(tmp) / "dic"
        link.symlink_to(prefix / "bin/dic")
        env = dict(os.environ, HORIZON_DB="")
        command = [link, "-p", "apple pie"]
        result = subprocess.check_output(command, cwd=tmp, env=env, encoding="utf-8")
        if not result.startswith("苹果馅饼\n\n例句\n1. "):
            raise RuntimeError("packaged dictionary lookup failed")
        env["HORIZON_DB"] = str(Path(tmp) / "missing.sqlite3")
        failure = subprocess.run(command, cwd=tmp, env=env, capture_output=True)
        if failure.returncode != 2 or b"missing.sqlite3" not in failure.stderr:
            raise RuntimeError("HORIZON_DB override failed")
        with tarfile.open(f"{name}.tar.gz", "w:gz", compresslevel=6) as archive:
            archive.add(prefix, arcname=name)


if __name__ == "__main__":
    package(sys.argv[1])
