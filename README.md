# dic · 离线英汉词典

在终端里直接输入英文单词或短语，即可预览音标、中文释义和双语例句。也可以用 `dic -p` 把结果输出到命令行。查词只读本地 SQLite 数据库，无需联网或运行后台服务。

![查询 dictionary 时的终端界面，左侧为候选词，右侧为音标、中文释义和双语例句](assets/dic-demo.png)

另见 Ghostty 80 × 24 窗口下的[待机页](docs/rust-standby.png)和[查词页](docs/rust-lookup.png)。界面使用终端字体，建议选用支持中文的等宽字体。

## 快速开始

### Homebrew 安装

支持 macOS 和 Linux 的 ARM64、x86_64 架构。安装包包含预编译程序、SQLite 词库和双语例句，装好即可离线查词。

```sh
brew install lichking-w/tap/dic
dic -p "apple pie"
dic
```

更新时运行 `brew update && brew upgrade lichking-w/tap/dic`。如果以前手动链接过源码版，可用 `type -a dic` 检查当前使用的版本。下文中的 `./dic` 是源码目录下的启动脚本，Homebrew 用户直接运行 `dic`。

### 从源码运行

以下命令在项目根目录执行。Linux 和 macOS 上首次编译需要 Rust 1.89 或更高版本、Cargo 和 C 编译器。首次获取依赖需要联网，SQLite 随程序编译。

**已有 `data/ecdict.sqlite3`** 时直接运行。首次启动会自动编译发布版。

```sh
./dic
```

**尚未建库** 时需要 Python 3.10 或更高版本，只用标准库。项目已附带双语例句包。如果已有 `data/ecdict.csv`，跳过下载即可。

```sh
curl -fL https://raw.githubusercontent.com/skywind3000/ECDICT/master/ecdict.csv -o data/ecdict.csv
python3 scripts/build_db.py
./dic -p "apple pie"
```

**在任意目录使用** 时，可将启动脚本链接到 PATH 中的目录。若已安装该链接，直接运行 `dic` 即可。

```sh
mkdir -p "$HOME/.local/bin"
ln -s "$PWD/dic" "$HOME/.local/bin/dic"
```

确认 `$HOME/.local/bin` 在 PATH 中。移动整个项目后需要更新链接。

## 交互查词

启动后直接打字。完整匹配排在最前，其余候选按词频优先、字母序补齐，每次最多显示 12 个。输入框显示「匹配」或「预览」，顶部指针跟随所选候选词移动。

A 面显示词条、音标和分组后的中文释义，当前义项与词性标签同色。B 面显示最多两组双语例句，高亮英文原句中的查询词。例句与整个词条关联，切换义项时保持不变。未收录音标或例句时省略对应内容。

| 按键 | 功能 |
| --- | --- |
| ↑ / ↓ | 循环选择上一个或下一个候选词 |
| Enter | 确认候选词，接着打字会开始新查询 |
| Tab | 补全候选词，继续输入可组成短语 |
| F2 / Shift+F2 | 循环选择下一个或上一个中文义项 |
| F3 | 有例句且内容超出一屏时，在例句和释义顶部之间切换 |
| Page Up / Page Down | 翻阅长词条 |
| ← / → | 移动输入光标 |
| Home / End 或 Ctrl+A / Ctrl+E | 跳到输入开头或末尾 |
| Backspace / Delete | 删除光标前或光标处的字符 |
| Ctrl+U / Ctrl+L | 清空输入，返回待机页 |
| Esc / Ctrl+D / Ctrl+C | 退出 |

窗口小于 58 列时隐藏候选列表，仍可用 ↑ / ↓ 选词。最小可用窗口为 24 列 × 8 行。程序在终端事件到来时重绘，查询和排版缓存随进程退出清空。

## 命令行查词

```sh
./dic -p apple                 # 打印释义和已有例句
./dic --print "look up"        # 用引号包住短语
./dic -p apple --brief         # 只打印释义
./dic --help
```

命令行只查完整词条，忽略英文字母大小写，合并多余空格。结果以纯文本写入标准输出，错误信息写入标准错误。成功返回 `0`，没有匹配返回 `1`，参数或词库错误返回 `2`。

| 环境变量 | 用法 |
| --- | --- |
| `HORIZON_DB` | 指定兼容的 SQLite 文件，例如 `HORIZON_DB=/path/to/ecdict.sqlite3 dic -p apple`。Homebrew 版默认读取安装包内的 `share/dic/ecdict.sqlite3`，源码版读取项目下的 `data/ecdict.sqlite3` |
| `NO_COLOR` | 设为非空值时使用单色和反白高亮。可用 `env -u NO_COLOR ./dic` 临时恢复终端配色 |

## 项目结构与开发

| 路径 | 内容 |
| --- | --- |
| [dic](dic) | POSIX shell 启动脚本，定位项目目录并运行 `target/release/horizon` |
| [src/](src/) | Rust 应用、键盘事件、查询、释义拆分及主题 |
| [src/ui/](src/ui/) | 磁带待机页、候选列表、释义排版和快捷键栏 |
| [tests/](tests/) | 命令行集成测试。界面和交互测试随源码放在 `src/` |
| [scripts/](scripts/) | 词库导入、例句筛选及其 Python 测试 |
| [data/](data/) | 词库、例句包、语料和 ECDICT 许可证 |
| [assets/](assets/) | README 主界面截图 |
| [docs/](docs/) | 小窗口截图、设计参考图及[词库维护说明](docs/data.md) |

[Cargo.toml](Cargo.toml) 定义直接依赖，[Cargo.lock](Cargo.lock) 锁定实际版本。Ratatui 提供界面和 Crossterm 后端，`unicode-width` 用于计算显示宽度，`rusqlite` 负责只读查询，`lru` 缓存前缀、词条和排版结果。运行 `cargo tree --locked` 可查看完整依赖树。

```sh
cargo run --locked                  # 从当前源码编译并启动开发版
cargo build --release --locked      # 更新 ./dic 使用的发布版
```

启动脚本只在发布版缺失时自动构建。修改 Rust 源码或依赖后，请重新构建发布版。

### 验证

Rust 测试使用项目下的实际词库。Python 测试使用临时数据库，无需下载语料。

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
python3 -B -m unittest -v

# 可选，逐条检查全库精确匹配、释义读取和窄屏排版
cargo test --locked --release every_headword -- --ignored --nocapture
```

词库来自 [ECDICT](https://github.com/skywind3000/ECDICT)，例句来自 [Tatoeba](https://tatoeba.org/) 贡献者和项目本地补充。见[数据统计、许可和重建步骤](docs/data.md)。
Homebrew 安装后可在 `$(brew --prefix lichking-w/tap/dic)/share/dic/` 查看许可文件和例句作者清单 `ATTRIBUTION.txt`。
