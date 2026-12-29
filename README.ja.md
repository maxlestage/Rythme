# Rythme

**Python よりシンプルで、それぞれのことの書き方は 1 つだけ：どこにでもヘルプがある小さなプログラミング言語。**
プログラムは `.ry` で終わるファイルです。インタープリターは Rust で書かれています。

Rythme は Web のためだけでなく、スクリプト、ファイル、データ、ツールのためにも使えます。Python、Go、Rust、Shell で書いたプログラムとも一緒に働きます：それらを起動し、値を渡し、答えを読みます（`run`、`ask`、`rythme help other_languages`）。

*[English version →](README.md) · [Version française →](README.fr.md) · [En español →](README.es.md) · [Auf Deutsch →](README.de.md) · [Em português →](README.pt.md) · [中文 →](README.zh.md) · [In italiano →](README.it.md)*

## 1 分ではじめる

**1. インストール**（Linux と macOS）：

```sh
curl -fsSL https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev/install.sh | sh
```

Windows では PowerShell で：

```powershell
irm https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev/install.ps1 | iex
```

**2. 書く** `hello.ry`：

```rythme
age = 36
print("こんにちは！10 年後：" + (age + 10))   # こんにちは！10 年後：46

if age >= 18 then print("成人")               # 成人

total = 0
for x in [1 2 3] do total += x                # 1 行のループに `end` は要らない
print(total)                                  # 6
```

**3. 実行する**：`rythme hello.ry`。何かがおかしければ、エラーが場所と理由と直し方を教えてくれます。

**4. 学ぶ**：`rythme learn` は入力したコードをその場で直してくれる短いコース、`rythme help` は短いヘルプ、`rythme help essentials` はほとんどのプログラムに必要な関数です。インストール不要：[プレイグラウンド](https://maxlestage.github.io/Rythme/ja/)でブラウザーから Rythme を実行できます。

**次に：** [マニュアル](docs/reference.md) · [例](examples/) · [Facile（Web 用）](https://github.com/maxlestage/Facile)（`rythme install facile`）

この README は概要です。Rythme のメッセージ、ヘルプ、エラーの説明は日本語でも読めます（`--lang ja`）。[教師向けガイド](docs/teaching.ja.md)も日本語版があります。完全な[リファレンスマニュアル](docs/reference.md)は英語版とフランス語版です。Web サイトとプレイグラウンドも日本語で使えます：<https://maxlestage.github.io/Rythme/ja/>。

```rythme
# 関数は値：別の関数に渡して、1 ステップずつ進める。
fn square(x) = x * x

[1 2 3 4]
  |> filter(is_even)      # 偶数だけ残す
  |> map(square)          # それぞれを 2 乗する
  |> sum                  # 合計する
  |> print                # 20
```

## なぜ Rythme？

- **Python よりシンプル。** キーワードは 18 個。クラスも `null` も例外もありません：覚える概念も、探すバグも少なくなります。そして、初心者が期待するものはそのまま動きます：`total = total + 1` や `total += 1` は名前を変え、`xs[0] = 9` はその値の一部を変え、`for` と `while` は繰り返し、`break` はループを、`return` は関数を抜けます。
- **それぞれのことの書き方は 1 つだけ。** 呼び出しには必ず括弧を付け（`print("hello")`）、名前のない関数はいつも `fn(x) = x * 2`、値はチェーン（`xs.filter(is_even).sum`）か `|>` で 1 行に 1 ステップずつ渡し、ループは `for x in xs do ... end` です。他の人のコードで読むものは、あなたが学んだものと同じです。
- **Ruby から来ても簡単。** 自分で作る質問のための `?` で終わる名前（`fn adult?(p) = ...`）、シンボル（`:ok`）、`do ... end`。`rythme help ruby` で Ruby で知っている書き方の Rythme での書き方がわかります。Ruby の習慣（`xs.each do |x|`、`unless`、`"#{name}"`）には何を書けばよいかを示すエラーが出て、`rythme fix` が書き直してくれます。
- **REBOL のように少ない単語で。** 1 つの単語でファイルや Web ページを読み（`read("notes.txt")`、`read("https://example.com")`）、`write_file` で書き戻します。`rythme help rebol` で同じところと違うところがわかります。カンマも不要です：`[1 2 3]`、`f(a b)`、`{name: "Ada" age: 36}`。
- **Rust のように安全。** ないかもしれない値は `Option`（`Some(x)` か `None`）、失敗するかもしれない操作は `Result`（`Ok(x)` か `Err(e)`）を返し、`?` がエラーを呼び出し元に渡します。プログラムは実行**前**にチェックされます。
- **どこにでもヘルプ。** どのエラーも、*どこで*、*なぜ*起きたか、*どう*直すかを伝えます。`rythme explain E003` はどのエラーコードも説明し、`rythme help` と `rythme learn`（一歩ずつ進むコース）が言語を教え、言語サーバー（`rythme lsp`）が同じヘルプをエディターに届けます。

エラーはこのように表示されます（日本語）：

```
エラー[E003]: 不明な名前 `agee`
 --> report.ry:3:17
  |
3 |   print("年齢：" + agee)
  |                    ^^^^ 未定義
  |
  = ヘルプ: もしかして `age`？
  = このエラーについて詳しく：`rythme explain E003`
```

```
エラー[E001]: `null` は Rythme では使わない
 --> search.ry:3:3
  |
3 |   null
  |   ^^^^ 別の言語のもの
  |
  = ヘルプ: Rythme に null はない：「値がない」には `None`、値があるなら `Some(x)` を使う
  = このエラーについて詳しく：`rythme explain E001`
```

日本語の文字はターミナルで 2 列分を使います：コードやメッセージに日本語があっても、`^` はいつも誤りの場所の真下にそろいます。

## インストール

**Linux と macOS：**

```sh
curl -fsSL https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev/install.sh | sh
```

**Windows**（PowerShell）：

```powershell
irm https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev/install.ps1 | iex
```

**[Rust](https://rustup.rs) でソースから：** `cargo install --git https://github.com/maxlestage/Rythme rythme`.
その他の方法は[英語の README](README.md#install)を参照してください。

## 使い方

| コマンド                    | すること                                         |
|-----------------------------|--------------------------------------------------|
| `rythme`                    | 対話モード：コードを入力して結果を見る           |
| `rythme hello.ry`           | プログラムを実行する                             |
| `rythme run --watch hello.ry` | ファイルを保存するたびにもう一度実行する      |
| `rythme check hello.ry`     | プログラムを実行せずに問題を見つける             |
| `rythme verify hello.ry`    | プログラムを実行せずに、どの約束（`requires`、`ensures` など）が証明されているかを示す |
| `rythme profile hello.ry`   | プログラムがどこで時間を使っているかを示す：最も時間のかかる関数と行 |
| `rythme bench a.ry b.ry`    | プログラムの所要時間と、どれが速いかを示す |
| `rythme test hello.ry`      | ファイルに書いたテストを実行する                 |
| `rythme fmt hello.ry`       | コードを公式のレイアウトに整形する               |
| `rythme new hello`          | 新しいプロジェクト：`rythme.toml`、`src/`、`tests/` |
| `rythme install`            | `rythme.toml` のパッケージを git やフォルダーからインストールする（[マニュアル](docs/reference.md#77-projects-and-packages)） |
| `rythme help [トピック]`    | トピックや関数のヘルプ（`rythme help リスト`）   |
| `rythme help --all`         | すべてのコマンドとトピック（`rythme help` だけなら短いヘルプ） |
| `rythme explain E003`       | エラーコードを説明する                           |
| `rythme learn`              | 14 の短いレッスンのコース。その場で答え合わせ    |
| `rythme steps fib.ry "fib(4)"` | 計算を 1 ステップずつ表示する                 |
| `rythme debug fib.ry`          | デバッガー：ブレークポイント、1 行ずつの実行、値 |

コマンドの前に `--lang ja` を付けるか、`RYTHME_LANG=ja` を設定するか、システムの言語が日本語なら（`LANG=ja_JP.UTF-8`）、メッセージは日本語になります。キーワード、組み込み関数の名前、コマンドはどの言語でも同じです。対話モードでは `:lang ja` で言語を切り替えられます。

## 安定性の約束

Rythme は[セマンティックバージョニング](https://semver.org/lang/ja/)に従います。2.0 では関数の 2 つ目の名前を取り除きました（`rythme fix` が 1.x のプログラムを書き直します）。2.1 と 2.2 でこの単純化を終えました：値は書いたとおりに表示され（`[1 2]`、`[1, 2]` ではない）、`for` がキーワードになり、括弧の中では空白が値を区切ります（`[1 -2]` は 2 つの数）。3.0 では Ruby から来た 2 つ目の書き方、つまりブロック（`do |x| ... end`、`{ |x| ... }`）、括弧なしの呼び出し（`print "hello"`）、`unless`、テキストの中の `#{x}` を取り除きました。どれも何を書けばよいかを示すエラー（E028）になり、`rythme fix` が 2.x のプログラムを書き直します。4.0 では、言語を初心者が期待するものに近づけました：名前に新しい値を与えられ（`total += 1`）、ループは周りのコードの名前を変更し、`while` と `return` があり、1 行のループに `end` は要りません。3.x のプログラムの一部は意味が変わります（周りのコードの名前をもう一度使っていたブロックは、今はその名前を変更します）：[`CHANGELOG.md`](CHANGELOG.md) に一覧があります。4.1 は追加だけです：`break` と `continue`、引数の既定値、`xs[0] = 9`、ほかのプログラムと一緒に働くための `run` と `ask`。5.0 も追加だけです：約束（`requires`、`ensures`、`invariant`、`where`）と `rythme verify`。4.x のプログラムを変える必要はありません。5.0 以降の 5.x のすべてのバージョン（5.0、5.1、5.2 など）で：動くプログラムは同じ出力（入力が同じなら）と同じ終了コードで動き続けます。エラーと警告のコード（`E003`、`W004` など）の意味は変わりません。取り除く機能には、少なくともマイナーバージョン 1 つの間、先に警告が出され、取り除かれるのは 6.0 だけです。変わりうるのは、メッセージの言い回し、性能、`rythme check` の新しい警告です。詳しくは[英語の README](README.md#stability-promise)を、各バージョンの内容は [`CHANGELOG.md`](CHANGELOG.md) を参照してください。

## ライセンス

Rythme は独占的ソフトウェアです。© 2026 Maxime Nathan Lestage. All rights reserved.
公式バージョンの利用は無料で、あなたが書いたプログラムはあなたのものです。Rythme の複製、変更、再配布には書面による許可が必要です。詳しくは[ライセンス](LICENSE)をご覧ください。

設計・開発：Maxime Nathan Lestage
