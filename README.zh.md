# Rythme

**比 Python 更简单，每件事只有一种写法：一门小巧的编程语言，处处都有帮助。**
程序是以 `.ry` 结尾的文件。解释器用 Rust 编写。

Rythme 适合写脚本、处理文件和数据、做小工具，不只是用于 Web。它能和你用 Python、Go、Rust 或 Shell
写的程序一起工作：启动它们，把值交给它们，再读取它们的回答（`run`、`ask`、`rythme help other_languages`）。

*[English version →](README.md) · [Version française →](README.fr.md) · [En español →](README.es.md) · [Auf Deutsch →](README.de.md) · [Em português →](README.pt.md) · [In italiano →](README.it.md) · [日本語 →](README.ja.md)*

## 1 分钟上手

**1. 安装**（Linux 和 macOS）：

```sh
curl -fsSL https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev/install.sh | sh
```

Windows 上，在 PowerShell 中：

```powershell
irm https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev/install.ps1 | iex
```

**2. 编写** `hello.ry`：

```rythme
age = 36
print("你好！10 年后：" + (age + 10))   # 你好！10 年后：46

if age >= 18 then print("成年")         # 成年

total = 0
for x in [1 2 3] do total += x          # 写在一行的循环不需要 `end`
print(total)                            # 6
```

**3. 运行**：`rythme hello.ry`。如果有问题，错误信息会告诉你在哪里、为什么，以及怎么改。

**4. 学习**：`rythme learn` 是一门简短的课程，会批改你输入的代码，`rythme help` 是简短的帮助，`rythme help essentials` 列出大多数程序需要的函数。无需安装：[在线试玩](https://maxlestage.github.io/Rythme/zh/)直接在浏览器里运行 Rythme。

**接下来：** [手册](docs/reference.md) · [示例](examples/) · [Facile，用于 Web](https://github.com/maxlestage/Facile)（`rythme install facile`）

这份 README 是一个概要。Rythme 的消息、帮助和错误解释都有简体中文版
（`--lang zh`），[教师指南](docs/teaching.zh.md)也有中文版；完整的
[参考手册](docs/reference.md)有英文版和法文版。网站和在线试玩也有中文版：
<https://maxlestage.github.io/Rythme/zh/>。

```rythme
# 函数也是值：把一个函数交给另一个函数，一步接一步。
fn square(x) = x * x

[1 2 3 4]
  |> filter(is_even)      # 保留偶数
  |> map(square)          # 把每个数平方
  |> sum                  # 把它们加起来
  |> print                # 20
```

## 为什么选择 Rythme？

- **比 Python 更简单。** 18 个关键字。没有类、没有 `null`、没有异常：要学的
  概念更少，要找的错误也更少。而且初学者期待的写法都能用：`total = total + 1`
  或 `total += 1` 改变一个名字，`xs[0] = 9` 改变它的值的一部分，`for` 和 `while` 用来重复，
  `break` 离开循环，`return` 离开函数。
- **每件事只有一种写法。** 调用总是带括号（`print("hello")`），没有名字的函数
  总是写成 `fn(x) = x * 2`，值用链式调用（`xs.filter(is_even).sum`）或 `|>` 一步一步传下去，每行一步，循环写成
  `for x in xs do ... end`。你在别人代码里读到的，就是你学过的。
- **从 Ruby 过来很容易。** 用于你自己的问题的以 `?` 结尾的名字
  （`fn adult?(p) = ...`）、符号（`:ok`）、`do ... end`。`rythme help ruby`
  给出你在 Ruby 中熟悉的写法在 Rythme 中怎么写；Ruby 的习惯写法
  （`xs.each do |x|`、`unless`、`"#{name}"`）会得到一个错误，告诉你该写什么，
  `rythme fix` 会替你改写。
- **和 REBOL 一样用词少。** 一个单词就能读文件或网页（`read("notes.txt")`、
  `read("https://example.com")`），`write_file` 把它写回去，`rythme help rebol`
  说明哪些相同、哪些不同。也不需要逗号：`[1 2 3]`、`f(a b)`、
  `{name: "Ada" age: 36}`。
- **像 Rust 一样安全。** 可能缺失的值是 `Option`（`Some(x)` 或 `None`）；可能
  失败的操作返回 `Result`（`Ok(x)` 或 `Err(e)`），`?` 会把错误向上传递。程序在
  运行**之前**就会被检查。
- **处处都有帮助。** 每个错误都会说明它在*哪里*、*为什么*，以及*如何*修正。
  `rythme explain E003` 解释每个错误代码，`rythme help` 和 `rythme learn`
  （一步一步的课程）教你这门语言，语言服务器（`rythme lsp`）把同样的帮助带到你的
  编辑器中。

错误看起来是这样的（简体中文）：

```
错误[E003]: 未知名字 `agee`
 --> report.ry:3:17
  |
3 |   print("年龄：" + agee)
  |                    ^^^^ 未定义
  |
  = 帮助: 你是想写 `age` 吗？
  = 关于这个错误的更多信息：`rythme explain E003`
```

```
错误[E001]: Rythme 中不使用 `null`
 --> search.ry:3:3
  |
3 |   null
  |   ^^^^ 来自其他语言
  |
  = 帮助: Rythme 没有 null：用 `None` 表示“没有值”，用 `Some(x)` 表示有值
  = 关于这个错误的更多信息：`rythme explain E001`
```

中文字符在终端中占两列：`^` 始终对准出错的位置，代码和消息中有中文时也是如此。

## 安装

**Linux 和 macOS：**

```sh
curl -fsSL https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev/install.sh | sh
```

**Windows**（PowerShell）：

```powershell
irm https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev/install.ps1 | iex
```

**用 [Rust](https://rustup.rs) 从源代码安装：** `cargo install --git https://github.com/maxlestage/Rythme rythme`.
更多方式见[英文 README](README.md#install)。

## 使用

| 命令                        | 作用                                             |
|-----------------------------|--------------------------------------------------|
| `rythme`                    | 交互模式：输入代码，查看结果                     |
| `rythme hello.ry`           | 运行程序                                         |
| `rythme run --watch hello.ry` | 每次保存它的文件时重新运行                     |
| `rythme check hello.ry`     | 不运行程序，找出问题                             |
| `rythme verify hello.ry`    | 不运行程序，说明哪些承诺（`requires`、`ensures` 等）已被证明 |
| `rythme profile hello.ry`   | 说明程序的时间花在哪里：最耗时的函数和行 |
| `rythme bench a.ry b.ry`    | 说明程序需要多少时间，以及哪个更快 |
| `rythme test hello.ry`      | 运行文件中写的测试                               |
| `rythme fmt hello.ry`       | 把代码整理成官方格式                             |
| `rythme new hello`          | 新项目：`rythme.toml`、`src/`、`tests/`          |
| `rythme install`            | 安装 `rythme.toml` 中的包，来自 git 或文件夹（[手册](docs/reference.md#77-projects-and-packages)） |
| `rythme help [主题]`        | 某个主题或函数的帮助（`rythme help 列表`）       |
| `rythme help --all`         | 所有命令和主题（只写 `rythme help`：简短的帮助） |
| `rythme explain E003`       | 解释错误代码                                     |
| `rythme learn`              | 14 节短课，输入后立即批改                        |
| `rythme steps fib.ry "fib(4)"` | 一步一步显示计算过程                          |
| `rythme debug fib.ry`          | 调试器：断点、逐行执行、查看值                |

在命令前加上 `--lang zh`、设置 `RYTHME_LANG=zh`，或者系统语言是中文时
（`LANG=zh_CN.UTF-8`），消息会自动使用简体中文。关键字、内置函数的名字和命令
在所有语言中都一样。在交互模式中，`:lang zh` 可以切换语言。

## 稳定性承诺

Rythme 遵循[语义化版本](https://semver.org/lang/zh-CN/)。2.0 去掉了函数的第二个名字
（`rythme fix` 会改写 1.x 的程序）；2.1 和 2.2 完成了这次简化：值按书写方式显示
（`[1 2]` 而不是 `[1, 2]`），`for` 成为关键字，方括号内空格分隔值（`[1 -2]` 是两个数）。
3.0 去掉了来自 Ruby 的第二种写法：代码块（`do |x| ... end`、`{ |x| ... }`）、不带括号的
调用（`print "hello"`）、`unless` 和文本中的 `#{x}`。现在每一种都是一个错误（E028），
告诉你该写什么，`rythme fix` 会改写 2.x 的程序。4.0 让这门语言更接近初学者的期待：
名字可以得到新值（`total += 1`），循环会改变它周围代码中的名字，有了 `while` 和
`return`，写在一行的循环不需要 `end`。少数 3.x 的程序含义会改变（重用了周围代码中
名字的代码块，现在会改变这个名字）：[`CHANGELOG.md`](CHANGELOG.md) 列出了它们。
4.1 只做增加：`break` 和 `continue`、参数的默认值、`xs[0] = 9`，以及用来和其他程序一起工作的
`run` 和 `ask`。
5.0 也只做增加：承诺（`requires`、`ensures`、`invariant`、`where`）和 `rythme verify`；
4.x 的程序都不需要改动。
从 5.0 起，在所有 5.x 版本中
（5.0、5.1、5.2、5.3、5.4……）：能运行的程序会继续运行，输出相同（输入相同时），退出码也相同；错误和
警告代码（`E003`、`W004`……）的含义不变；要移除的功能会先给出警告，至少持续
一个完整的次版本，并且只会在 6.0 中移除。可能变化的是消息的措辞、性能，以及
`rythme check` 的新警告。详情见[英文 README](README.md#stability-promise)，
每个版本的内容见 [`CHANGELOG.md`](CHANGELOG.md)。

## 许可证

Rythme 是专有软件：© 2026 Maxime Nathan Lestage，保留所有权利。官方版本可以免费使用，您编写的程序归您所有。复制、修改或再分发 Rythme 需要书面许可：请参阅[许可证](LICENSE)。

由 Maxime Nathan Lestage 设计和开发。
