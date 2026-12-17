# 词库与例句维护

[返回使用说明](../README.md)

以下命令从项目根目录执行。两个 Python 脚本都根据自身位置定位 `data/`。应用的 `HORIZON_DB` 只改变查词时打开的文件，不改变脚本输出路径。

## 离线重建词库

需要 Python 3.10 或更高版本及其标准库模块 `sqlite3`。准备好以下两个输入文件后，可以断网执行。

| 文件 | 来源 |
| --- | --- |
| `data/ecdict.csv` | [ECDICT 基础版](https://github.com/skywind3000/ECDICT)，下载步骤见 [README](../README.md) |
| [data/examples.tsv.gz](../data/examples.tsv.gz) | 随项目提供的双语例句包，常规建库无需下载 Tatoeba 语料 |

```sh
python3 scripts/build_db.py
./dic -p "apple pie"
```

[build_db.py](../scripts/build_db.py) 在同一文件系统中建立临时数据库，导入成功后替换 `data/ecdict.sqlite3`。导入失败时旧数据库保持不变。重建后重新启动正在运行的词典即可读取新数据。

## 更新例句包

仅在修改本地例句或刷新 Tatoeba 语料时需要这一步。除 Python 和 `data/ecdict.csv` 外，还需要 ICU 的 `uconv` 命令，以及 `data/tatoeba/` 下的三个压缩文件。

### 本地补充

编辑 [data/local_examples.tsv](../data/local_examples.tsv)。每行按顺序填写小写词条、英文原句、中文译文，用制表符分隔，不加表头。每个词条最多两行，英文原句应包含该词条。本地例句优先，已补充的词条不会再从外部语料选句。

### 获取语料

已有下列三个文件且只需更新本地例句时，可以跳过下载。重新下载会覆盖对应语料文件。

```sh
mkdir -p data/tatoeba
for part in eng/eng_sentences_detailed.tsv.bz2 cmn/cmn_sentences_detailed.tsv.bz2 eng/eng-cmn_links.tsv.bz2; do
  curl -fL "https://downloads.tatoeba.org/exports/per_language/$part" -o "data/tatoeba/${part##*/}" || break
done
```

### 生成并导入

确认三个文件已下载完整。第一条命令会覆盖当前的 `data/examples.tsv.gz`，第二条命令将新例句写入词库。

```sh
python3 scripts/prepare_examples.py && python3 scripts/build_db.py
```

[prepare_examples.py](../scripts/prepare_examples.py) 只选用直接关联、双方均有作者信息的英汉句对，并用 ICU 将中文转为简体。脚本匹配完整单词或连续的二至五词短语，优先选取长度适中的句子并过滤近似重复。社区译文未经逐句校对，例句中的用法可能与首条释义不同。

## 当前数据快照

下表统计项目现有词库。更新上游 CSV 或例句包后，数字可能变化。

| 内容 | 数量 | 说明 |
| --- | ---: | --- |
| 词条 | 770,238 | `entries` 表，去重并过滤空词条和空中文释义 |
| 英文释义 | 160,511 | `definitions` 表，单独保存，当前界面展示中文释义 |
| 例句记录 | 33,047 | `examples` 表，一个词条最多两条 |
| 不重复的英汉句对 | 21,441 | 同一句对可用于多个词条 |
| 含例句的词条 | 21,281 | 其中 6,435 个为多词词条 |
| 项目补写的例句 | 41 | 已计入上面的例句统计 |

按正数 `frq` 升序排列，前 1,000 个词条都有例句。中文释义取自 ECDICT 的 `translation` 字段，部分词条只有词形说明或英文参照。用于本次建库的 CSV 的 SHA-256 为 `d1ecbdf9ee2b920afb6f430ca6b6bb9f559588cf0dff86e04bd255f9390843cc`。

## 来源和署名

- [ECDICT](https://github.com/skywind3000/ECDICT) 使用 MIT 许可证，见 [LICENSE-ECDICT](../data/LICENSE-ECDICT)。
- Tatoeba 双语例句来自贡献者提供的 [2026 年 12 月 12 日每周导出](https://tatoeba.org/en/downloads)，沿用 [CC BY 2.0 FR](https://creativecommons.org/licenses/by/2.0/fr/) 许可。例句经过筛选和简体转换。
- 例句包与 SQLite 的 `examples` 表均保留作者名 `en_author`、`zh_author` 和原句编号 `en_id`、`zh_id`。将编号填入 `https://tatoeba.org/en/sentences/show/编号` 可查看原句。项目补写的例句将这四列留空。

## 版本管理

随项目保留例句包、本地补充和许可证。下载的 CSV、Tatoeba 原始语料、生成的 SQLite 数据库和 Cargo 构建产物由 [.gitignore](../.gitignore) 排除。迁移到新机器时，可以直接复制 `data/ecdict.sqlite3`，也可以按上述步骤重新建库。
