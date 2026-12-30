// Chinese: each English text of Rythme with its translation. How to add or
// update a language: CONTRIBUTING.md, "Messages in every language".
Language {
    code: "zh",
    name: "简体中文",
    texts: &[
        // src/main.rs
        ("unknown language `{v}`", "未知语言 `{v}`"),
        (
            r#"Rythme ran into an internal problem. This is a bug in Rythme, not in your program.
Please report it, with your program, at https://github.com/maxlestage/Rythme/issues"#,
            r#"Rythme 遇到了一个内部问题。这是 Rythme 的缺陷，不是你的程序的问题。
请把问题连同你的程序一起报告到 https://github.com/maxlestage/Rythme/issues"#,
        ),
        ("`--lang` needs a language", "`--lang` 后面需要一种语言"),
        ("{what}: write `--lang` and one of {codes}, like `rythme --lang fr hello.ry`", "{what}：写 `--lang` 加上 {codes} 中的一个，例如 `rythme --lang zh hello.ry`"),
        ("usage: rythme explain CODE   (codes: {})", "用法：rythme explain 代码   （代码：{}）"),
        ("unknown code `{code}`. Known codes: {}", "未知代码 `{code}`。已知代码：{}"),
        ("no `rythme.toml` in this folder or above it: `rythme run --` runs the program of a project\nto run a file with arguments: rythme run hello.ry one two", "这个文件夹及其上级文件夹中都没有 `rythme.toml`：`rythme run --` 运行项目的程序\n要带参数运行一个文件：rythme run hello.ry one two"),
        ("which file? Example: rythme run hello.ry", "哪个文件？例如：rythme run hello.ry"),
        ("which file? Example: rythme check hello.ry", "哪个文件？例如：rythme check hello.ry"),
        ("which code? Example: rythme -e 'print(1 + 2)'", "哪段代码？例如：rythme -e 'print(1 + 2)'"),
        ("unknown command or file `{cmd}`", "未知命令或文件 `{cmd}`"),
        (
            r#"
did you mean `rythme {best}`?"#,
            r#"
你是想写 `rythme {best}` 吗？"#,
        ),
        (
            r#"
see `rythme help`"#,
            r#"
请参阅 `rythme help`"#,
        ),
        ("current folder: {}", "当前文件夹：{}"),
        ("Rythme files usually end with `.ry` ({})", "Rythme 文件通常以 `.ry` 结尾（{}）"),
        ("✓ {shown}: no problems found", "✓ {shown}：没有发现问题"),
        ("✓ {shown}: no errors, {n} warning(s)", "✓ {shown}：没有错误，{n} 个警告"),
        ("✗ {shown}: {n} error(s)", "✗ {shown}：{n} 个错误"),
        ("which lesson? Example: rythme learn 3", "哪一课？例如：rythme learn 3"),
        ("✗ {shown}: uses {other}, which has errors", "✗ {shown}：使用了有错误的 {other}"),
        // crates/rythme-syntax/src/bigint.rs
        ("this whole number would be too large (more than {MAX_DIGITS} digits)", "这个整数会太大（超过 {MAX_DIGITS} 位）"),
        ("does it grow without end, in a function that calls itself? For an approximate value, use a decimal number (Float), like `2.0 ** 1000`", "它是不是在一个调用自身的函数里无限增长？如果只需要近似值，请使用小数（Float），例如 `2.0 ** 1000`"),
        // crates/rythme-vm/src/builtins/date.rs
        ("the year must go from 1 to 9999, not {year}", "年份必须在 1 到 9999 之间，不能是 {year}"),
        ("the month must go from 1 to 12, not {month}", "月份必须在 1 到 12 之间，不能是 {month}"),
        ("the day must go from 1 to {len} in {name} {year}, not {day}", "{year}年{name}的日期必须在 1 到 {len} 之间，不能是 {day}"),
        (" ({year} is not a leap year)", " （{year} 年不是闰年）"),
        ("the hour must go from 0 to 23, not {hour}", "小时必须在 0 到 23 之间，不能是 {hour}"),
        ("the minute must go from 0 to 59, not {minute}", "分钟必须在 0 到 59 之间，不能是 {minute}"),
        ("the second must go from 0 to 59, not {second}", "秒必须在 0 到 59 之间，不能是 {second}"),
        ("the offset must go from -1080 to 1080 minutes (-18:00 to +18:00), not {offset}", "时差必须在 -1080 到 1080 分钟之间（-18:00 到 +18:00），不能是 {offset}"),
        ("a date has no field `{k}`", "日期没有字段 `{k}`"),
        (" (did you mean `{best}`?)", " （你是想写 `{best}` 吗？）"),
        ("the field `{k}` is too large for a date", "字段 `{k}` 对日期来说太大了"),
        ("the field `{k}` must be a whole number, not {}", "字段 `{k}` 必须是整数，不能是 {}"),
        ("the field `{k}` is missing", "缺少字段 `{k}`"),
        ("\"{text}\" is not a date written as ISO 8601: write it like \"2024-02-29\" or \"2024-02-29T13:05:00\"", "\"{text}\" 不是按 ISO 8601 书写的日期：请写成 \"2024-02-29\" 或 \"2024-02-29T13:05:00\" 这样的形式"),
        ("\"{text}\" is not a valid date: {why}", "\"{text}\" 不是有效的日期：{why}"),
        ("`{f}` needs a valid date: {why}", "`{f}` 需要一个有效的日期：{why}"),
        ("not a valid date", "不是有效的日期"),
        ("a date is a record like `{{year: 2024 month: 2 day: 29}}`, with `hour`, `minute`, `second` and `offset` (minutes ahead of UTC) if needed", "日期是一个记录，例如 `{{year: 2024 month: 2 day: 29}}`，需要时还可以有 `hour`、`minute`、`second` 和 `offset`（比 UTC 快的分钟数）"),
        ("`{f}` gives a date outside of the years 1 to 9999", "`{f}` 得到的日期超出了 1 到 9999 年的范围"),
        ("the month must go from 1 to 12, not {m}", "月份必须在 1 到 12 之间，不能是 {m}"),
        ("the clock of the system gives a date outside of the years 1 to 9999", "系统时钟给出的日期超出了 1 到 9999 年的范围"),
        // crates/rythme-vm/src/builtins/dicts.rs
        ("`{f}`: {} cannot be a key of a dict, nor an element of a set", "`{f}`：{} 不能作为字典的键，也不能作为集合的元素"),
        ("it holds {}", "它包含 {}"),
        ("keys and elements must be values that can be compared: anything but functions and `nan`", "键和元素必须是可以比较的值：除了函数和 `nan` 之外都可以"),
        ("`{f}` needs a list of [key value] pairs, but it contains {}", "`{f}` 需要一个由 [键 值] 对组成的列表，但其中包含 {}"),
        ("each pair is a list of two elements, like `dict([[\"Ada\" 36] [\"Alan\" 41]])`", "每一对都是包含两个元素的列表，例如 `dict([[\"Ada\" 36] [\"Alan\" 41]])`"),
        // crates/rythme-vm/src/builtins/numbers.rs
        ("`acosh` needs a number of 1 or more, not {x}", "`acosh` 需要一个大于或等于 1 的数，而不是 {x}"),
        ("`atanh` needs a number between -1 and 1 (both excluded), not {x}", "`atanh` 需要一个在 -1 和 1 之间（不含两端）的数，而不是 {x}"),
        // crates/rythme-vm/src/builtins/property.rs
        ("this is not a generator: {}", "这不是生成器：{}"),
        ("not a generator", "不是生成器"),
        ("make one with `ints()`, `floats()`, `texts()`, `bools()`, `lists_of(g)`, `one_of(list)` or `records_of({{x: g}})`", "用 `ints()`、`floats()`、`texts()`、`bools()`、`lists_of(g)`、`one_of(list)` 或 `records_of({{x: g}})` 创建一个"),
        ("generators can be put inside each other {MAX_DEPTH} times at most", "生成器最多只能互相嵌套 {MAX_DEPTH} 层"),
        ("its field `{what}` is missing or wrong", "它的字段 `{what}` 缺失或有误"),
        ("`{f}` takes no argument, or two: the smallest and the largest value, like `{f}(0 10)`", "`{f}` 不接受参数，或者接受两个参数：最小值和最大值，例如 `{f}(0 10)`"),
        ("{f}({} {}): the minimum is larger than the maximum", "{f}({} {})：最小值大于最大值"),
        ("`floats` needs finite numbers, not {} and {}", "`floats` 需要有限的数，不能是 {} 和 {}"),
        ("`{f}` needs a length from 0 to {MAX_LENGTH}, not {n}", "`{f}` 需要 0 到 {MAX_LENGTH} 之间的长度，不能是 {n}"),
        ("`one_of` needs at least one value to choose from", "`one_of` 至少需要一个可供选择的值"),
        ("the field `{k}` given to `records_of` must be a generator, like `ints()`, not {}", "传给 `records_of` 的字段 `{k}` 必须是生成器，例如 `ints()`，不能是 {}"),
        ("`check_all` tries from 1 to {MAX_CASES} values, not {cases}", "`check_all` 尝试的值的个数必须在 1 到 {MAX_CASES} 之间，不能是 {cases}"),
        ("the property is false for {v}", "对于 {v}，该性质不成立"),
        ("false for {v}", "对 {v} 不成立"),
        ("the property gives {r} for {v}", "对于 {v}，该性质给出 {r}"),
        ("{r} for {v}", "对 {v} 给出 {r}"),
        ("the property fails for {v}: {}", "对于 {v}，该性质失败：{}"),
        ("checked here", "在这里检查"),
        ("found on try {case} of {cases}", "在第 {case} 次尝试（共 {cases} 次）时发现"),
        ("found on try {case} of {cases}, then simplified from {} in {steps} step(s)", "在第 {case} 次尝试（共 {cases} 次）时发现，然后从 {} 经过 {steps} 步简化而来"),
        ("seed {seed}: every run tries the same values; `rythme test --seed N` tries others", "种子 {seed}：每次运行都尝试相同的值；`rythme test --seed N` 会尝试其他值"),
        ("the function must hold for every value of the generator: fix the function, or give the generator a smaller range, like `ints(1 100)`", "函数必须对生成器的每个值都成立：修正函数，或者给生成器一个更小的范围，例如 `ints(1 100)`"),
        // crates/rythme-vm/src/builtins/regex.rs
        ("for the sign `{c}` itself, write `[{c}]` (in a Rythme text: \"[\\{c}]\")", "要表示符号 `{c}` 本身，请写 `[{c}]`（在 Rythme 文本中写 \"[\\{c}]\"）"),
        ("for the sign `{c}` itself, write `[{c}]`", "要表示符号 `{c}` 本身，请写 `[{c}]`"),
        ("`{q}` has nothing to repeat", "`{q}` 没有可重复的内容"),
        ("nothing before it to repeat", "前面没有可重复的内容"),
        ("put it after a character or a group, like `a{q}` or `(ab){q}`; {}", "把它放在一个字符或一个分组后面，例如 `a{q}` 或 `(ab){q}`；{}"),
        ("`{{` must start a count, like {{3}} or {{2,5}}", "`{{` 必须开始一个次数，例如 {{3}} 或 {{2,5}}"),
        ("not a count", "不是次数"),
        ("{}; in a Rythme text, braces are written `\\{{` and `\\}}`, like \"[0-9]\\{{4\\}}\"", "{}；在 Rythme 文本中，花括号要写成 `\\{{` 和 `\\}}`，例如 \"[0-9]\\{{4\\}}\""),
        ("a count can be at most {MAX_COUNT}", "次数最多为 {MAX_COUNT}"),
        ("too large", "太大"),
        ("for more, use `*` or `+`, or {{n,}} without a maximum", "如果要更多，请使用 `*` 或 `+`，或者不带最大值的 {{n,}}"),
        ("the count goes backwards: {min} is more than {max}", "次数顺序反了：{min} 大于 {max}"),
        ("smallest first", "小的在前"),
        ("write the smallest number first: {{{max},{min}}}", "先写较小的数：{{{max},{min}}}"),
        ("a repetition cannot be repeated again", "重复不能再次被重复"),
        ("repeats a repetition", "重复了一个重复"),
        ("put the repeated part in parentheses, like `(a+)*`, or keep one sign, like `a*`; {}", "把要重复的部分放在括号里，例如 `(a+)*`，或者只保留一个符号，例如 `a*`；{}"),
        ("the groups are nested too deeply (more than {MAX_DEPTH})", "分组嵌套太深（超过 {MAX_DEPTH} 层）"),
        ("too deep", "太深"),
        ("`(?<` must be followed by a name and `>`", "`(?<` 后面必须跟一个名字和 `>`"),
        ("not a group name", "不是分组名"),
        ("a named group looks like `(?<year>[0-9]+)`: the name has letters, digits and `_`", "命名分组的样子是 `(?<year>[0-9]+)`：名字由字母、数字和 `_` 组成"),
        ("two groups are named `{name}`", "有两个分组都叫 `{name}`"),
        ("already used", "已被使用"),
        ("give each group its own name", "给每个分组一个不同的名字"),
        ("`(?i)` must be at the very start of the regex", "`(?i)` 必须位于正则表达式的最开头"),
        ("not at the start", "不在开头"),
        ("`(?i)` ignores the case in the whole regex: write it first", "`(?i)` 让整个正则表达式忽略大小写：请把它写在最前面"),
        ("unknown kind of group", "未知的分组类型"),
        ("unknown", "未知"),
        ("the groups are `(...)`, `(?:...)` (a group that captures nothing) and `(?<name>...)` (a named group); `(?i)` at the start ignores the case", "分组有 `(...)`、`(?:...)`（不捕获任何内容的分组）和 `(?<name>...)`（命名分组）；开头的 `(?i)` 表示忽略大小写"),
        ("this `(` is never closed", "这个 `(` 一直没有闭合"),
        ("opened here", "在这里打开"),
        ("add a `)` where the group ends; {}", "在分组结束的地方加上 `)`；{}"),
        ("the regex ends with a lone `\\`", "正则表达式以单独的 `\\` 结尾"),
        ("followed by nothing", "后面什么都没有"),
        ("a `\\` comes before a letter like d, w, s or b, or before a sign for the sign itself, like `\\.`", "`\\` 应放在 d、w、s、b 这样的字母前面，或者放在符号前面表示符号本身，例如 `\\.`"),
        ("`\\{c}` means nothing inside `[...]`", "`\\{c}` 在 `[...]` 中没有意义"),
        ("not a character", "不是字符"),
        ("`\\b` is the edge of a word: write it outside of the brackets", "`\\b` 表示单词的边界：请把它写在方括号外面"),
        ("`\\{c}` means nothing in a regex", "`\\{c}` 在正则表达式中没有意义"),
        (
            r#"the known ones: \d (a digit), \w (a letter, a digit or _), \s (a space), \b (the edge of a word),
their opposites \D, \W, \S, \B, \n, \t, and `\` before a sign for the sign itself, like \. or \("#,
            r#"已知的有：\d（一个数字）、\w（一个字母、数字或 _）、\s（一个空白）、\b（单词边界），
它们的反面 \D、\W、\S、\B，以及 \n、\t，还有放在符号前面表示符号本身的 `\`，例如 \. 或 \("#,
        ),
        ("this `[` is never closed", "这个 `[` 一直没有闭合"),
        ("add a `]` after the characters; for the sign `]` itself, put it first: `[]]`", "在字符后面加上 `]`；如果要表示符号 `]` 本身，把它放在最前面：`[]]`"),
        ("a range must end with one character", "范围必须以单个字符结束"),
        ("not a range", "不是范围"),
        ("for the sign `-` itself, put it last: `[a-]`", "如果要表示符号 `-` 本身，把它放在最后：`[a-]`"),
        ("the range `{lo}-{hi}` goes backwards", "范围 `{lo}-{hi}` 的顺序反了"),
        ("backwards", "顺序反了"),
        ("write the first character first: `{hi}-{lo}`", "先写前面的字符：`{hi}-{lo}`"),
        ("this `)` closes nothing", "这个 `)` 没有闭合任何东西"),
        ("no `(` before it", "前面没有 `(`"),
        ("the regex is too large once its repetitions are written out", "正则表达式展开重复之后太大了"),
        ("use smaller counts in {{n,m}}, or `*` and `+`, which cost nothing", "在 {{n,m}} 中使用更小的次数，或者使用不占空间的 `*` 和 `+`"),
        ("`$1` is the text of group 1, `$<name>` of a named group, `$0` the whole match; for the sign `$` itself, write `$$`", "`$1` 是第 1 个分组的文本，`$<name>` 是命名分组的文本，`$0` 是整个匹配；要表示符号 `$` 本身，请写 `$$`"),
        ("the regex has no group", "这个正则表达式没有分组"),
        ("the regex has 1 group", "这个正则表达式有 1 个分组"),
        ("the regex has {g} groups", "这个正则表达式有 {g} 个分组"),
        ("there is no group {n}: {has}", "没有第 {n} 个分组：{has}"),
        ("no such group", "没有这个分组"),
        ("`$<` must be followed by a group name and `>`", "`$<` 后面必须跟一个分组名和 `>`"),
        ("never closed", "一直没有闭合"),
        ("the regex has no named group", "这个正则表达式没有命名分组"),
        ("its named groups are {}", "它的命名分组有 {}"),
        ("the regex has no group named `{name}`: {has}", "这个正则表达式没有名为 `{name}` 的分组：{has}"),
        ("unknown group", "未知分组"),
        ("`$` must be followed by a group number, `<name>` or `$`", "`$` 后面必须跟分组编号、`<name>` 或 `$`"),
        ("a lone `$`", "单独的 `$`"),
        ("invalid replacement: {}", "无效的替换文本：{}"),
        ("invalid regex: {}", "无效的正则表达式：{}"),
        ("with this replacement", "在这个替换文本中"),
        ("with this regex", "在这个正则表达式中"),
        ("here in the replacement:", "替换文本中的这里："),
        ("here in the regex:", "正则表达式中的这里："),
        ("`named_captures` needs a regex with named groups", "`named_captures` 需要一个带命名分组的正则表达式"),
        ("name a group like this: `(?<year>[0-9]+)`; for groups without names, use `captures`", "像这样给分组命名：`(?<year>[0-9]+)`；对于没有名字的分组，请使用 `captures`"),
        // crates/rythme-vm/src/builtins/system.rs
        ("`{f}` is not available in the browser: a program here has no input to read. Run it on your computer: rythme file.ry < lines.txt", "`{f}` 在浏览器中不可用：这里的程序没有可读取的输入。请在你的电脑上运行：rythme file.ry < lines.txt"),
        ("`{f}` is not available in the browser: a program here has no files or folders. Run it on your computer: rythme file.ry", "`{f}` 在浏览器中不可用：这里的程序没有文件和文件夹。请在你的电脑上运行：rythme file.ry"),
        ("the path is empty: write \".\" for the current folder", "路径为空：当前文件夹请写 \".\""),
        ("folder not found: {path}", "找不到文件夹：{path}"),
        ("file not found: {path}", "找不到文件：{path}"),
        ("permission denied: {path}", "没有权限：{path}"),
        ("cannot access {path}: {e}", "无法访问 {path}：{e}"),
        ("{path} is a file, not a folder: `read_file` reads a file", "{path} 是文件，不是文件夹：`read_file` 用来读取文件"),
        ("{path} already exists, and it is a file, not a folder", "{path} 已经存在，而且它是文件，不是文件夹"),
        ("{path} is a folder: `delete_file` deletes only files, never folders", "{path} 是文件夹：`delete_file` 只删除文件，从不删除文件夹"),
        ("cannot read the standard input: {e}", "无法读取标准输入：{e}"),
        ("`join_path` needs a list of texts, but it contains {}", "`join_path` 需要一个文本列表，但其中包含 {}"),
        ("`text(value)` turns a value into a text", "`text(value)` 把一个值变成文本"),
        ("`join_path` cannot add \"{part}\" after \"{out}\": only the first part of a path can start at a root (`/`, `\\` or a drive like `C:`)", "`join_path` 不能把 \"{part}\" 加在 \"{out}\" 后面：只有路径的第一部分可以从根开始（`/`、`\\` 或像 `C:` 这样的驱动器）"),
        ("remove the separator at the start of \"{part}\", or put it first in the list", "去掉 \"{part}\" 开头的分隔符，或者把它放在列表的最前面"),
        ("`{w}` is not a valid option: its name starts with a letter, followed by letters, digits, `-` or `_` (write `--` before words that start with `-`)", "`{w}` 不是有效的选项：选项名以字母开头，后面是字母、数字、`-` 或 `_`（以 `-` 开头的单词前面要写 `--`）"),
        ("`{w}` is not an option that Rythme understands: write `--{name}` for a long name, or `-a -b` for several one-letter options", "`{w}` 不是 Rythme 能理解的选项：长名字写成 `--{name}`，多个单字母选项写成 `-a -b`"),
        ("`{w}` cannot be an option: the field `args` holds the words that are not options", "`{w}` 不能作为选项：字段 `args` 存放的是不是选项的单词"),
        ("the option `{name}` is given twice", "选项 `{name}` 给了两次"),
        ("`options` needs a list of texts, like the one of `args()`, but it contains {}", "`options` 需要一个文本列表，比如 `args()` 给出的那种，但其中包含 {}"),
        ("`{f}` needs a number of seconds of 0 or more, not {secs}", "`{f}` 需要一个大于或等于 0 的秒数，而不是 {secs}"),
        ("`sleep({secs})` would wait too long", "`sleep({secs})` 会等待太久"),
        // crates/rythme-vm/src/builtins/text_tools.rs
        ("`{f}` writes at most 100 decimals, not {d}", "`{f}` 最多写 100 位小数，不能是 {d}"),
        ("`{f}` does not know the language \"{l}\"", "`{f}` 不认识语言 \"{l}\""),
        ("the languages: \"en\" (1,234.5), \"fr\" (1 234,5), \"de\", \"es\", \"it\", \"nl\" and \"pt\" (1.234,5)", "可用的语言：\"en\"（1,234.5）、\"fr\"（1 234,5）、\"de\"、\"es\"、\"it\"、\"nl\" 和 \"pt\"（1.234,5）"),
        // crates/rythme-vm/src/builtins/web.rs
        ("a web address cannot contain spaces, tabs or line breaks: write a space `%20`", "网址不能包含空格、制表符或换行：空格请写成 `%20`"),
        ("this web address does not start with its scheme: write it like `https://example.com/page`", "这个网址不是以协议开头的：请像 `https://example.com/page` 这样写"),
        ("the host `{host_port}` opens a `[` that no `]` closes", "主机 `{host_port}` 打开了一个 `[`，却没有 `]` 把它闭合"),
        ("the host `{host}` cannot contain `{c}`", "主机 `{host}` 不能包含 `{c}`"),
        ("an address `{scheme}:` names a host: write it like `{scheme}://example.com/page`", "`{scheme}:` 地址要写明主机：请像 `{scheme}://example.com/page` 这样写"),
        ("the port `{port}` is not a number from 0 to 65535", "端口 `{port}` 不是 0 到 65535 之间的数"),
        // crates/rythme-vm/src/builtins.rs
        ("for a text of numbers like \"12 8 15\", make a list of them first: `{f}(map(split(text) int))`", "对于像 \"12 8 15\" 这样由数字组成的文本，请先把它变成列表：`{f}(map(split(text) int))`"),
        ("the list comes first, then the separator: `join([\"a\" \"b\"] \" \")`", "先写列表，再写分隔符：`join([\"a\" \"b\"] \" \")`"),
        ("to look for a text inside another one, use `index_of(text part)`; for a character, `find(chars(text) f)`", "要在一个文本里查找另一个文本，请使用 `index_of(text part)`；要查找字符，请使用 `find(chars(text) f)`"),
        ("`for` goes through {expected}, but got {got}", "`for` 遍历的是{expected}，但得到的是 {got}"),
        ("not a list", "不是列表"),
        ("a loop is written `for x in list do ... end`; `for i in 1..5 do ... end` counts from 1 to 5", "循环写作 `for x in list do ... end`；`for i in 1..5 do ... end` 从 1 数到 5"),
        ("this `for` goes through a dict: it gives a key and its value, but the loop has {given} name(s)", "这个 `for` 遍历的是字典：它给出一个键和它的值，但循环有 {given} 个名字"),
        ("write two names: `for key value in ages do ... end`", "写两个名字：`for key value in ages do ... end`"),
        ("this `for` gives one element at a time, but the loop has {given} names", "这个 `for` 每次给出一个元素，但循环有 {given} 个名字"),
        ("to take an element apart, write a pattern: `for [i x] in enumerate(xs) do ... end`; two names are for a dict", "要拆开一个元素，请写一个模式：`for [i x] in enumerate(xs) do ... end`；两个名字用于字典"),
        ("the names of the loop", "循环的名字"),
        ("Basics", "基础"),
        ("Numbers", "数字"),
        ("Text", "文本"),
        ("Lists", "列表"),
        ("Records", "记录"),
        ("Dictionaries and sets", "字典和集合"),
        ("Option and Result", "Option 和 Result"),
        ("Files", "文件"),
        ("Dates and times", "日期和时间"),
        ("Property tests", "属性测试"),
        ("usage: `{}`", "用法：`{}`"),
        ("a list", "列表"),
        ("a text", "文本"),
        ("a whole number (Int)", "整数（Int）"),
        ("a number", "数字"),
        ("a function", "函数"),
        ("a record", "记录"),
        ("true or false", "true 或 false"),
        ("a list or a text", "列表或文本"),
        ("a text or a list", "文本或列表"),
        ("a text, a list, a record, a dict or a set", "文本、列表、记录、字典或集合"),
        ("a list, a text, a record or a dict", "列表、文本、记录或字典"),
        ("a record or a dict", "记录或字典"),
        ("a record, a dict or a set", "记录、字典或集合"),
        ("a list, a dict or a set", "列表、字典或集合"),
        ("a list or a set", "列表或集合"),
        ("a dict or a set", "字典或集合"),
        ("a dict", "字典"),
        ("a set", "集合"),
        ("a list of [key value] pairs (or a record)", "由 [键 值] 对组成的列表（或记录）"),
        ("a list (or several values)", "列表（或多个值）"),
        ("a number or a text", "数字或文本"),
        ("a list, a set, an Option or a Result", "列表、集合、Option 或 Result"),
        ("an Option or a Result", "Option 或 Result"),
        ("an Option", "Option"),
        ("a Result", "Result"),
        ("a date (a record {{year month day}})", "日期（记录 {{year month day}}）"),
        ("a generator (like `ints()`)", "生成器（例如 `ints()`）"),
        ("a text or a function", "文本或函数"),
        ("`{f}` expects {expected} as argument {pos}, but got {got}", "`{f}` 的第 {pos} 个参数应该是{expected}，但得到的是 {got}"),
        ("wrong kind of value", "值的类型不对"),
        ("a text is not a list: `chars(text)` gives the list of its characters", "文本不是列表：`chars(text)` 会给出它的字符列表"),
        ("a record is not a list: `entries(record)`, `keys(record)` or `values(record)` give one", "记录不是列表：`entries(record)`、`keys(record)` 或 `values(record)` 会给出一个列表"),
        ("a dict is not a list: `entries(dict)`, `keys(dict)` or `values(dict)` give one", "字典不是列表：`entries(dict)`、`keys(dict)` 或 `values(dict)` 会给出一个列表"),
        ("a set is not a list: `values(set)` gives the list of its elements, in order", "集合不是列表：`values(set)` 会按顺序给出它的元素列表"),
        ("to change the values of a dict, use `map_values(dict f)`", "要改变字典的值，请使用 `map_values(dict f)`"),
        ("for a list, use `{cousin}`", "对于列表，请使用 `{cousin}`"),
        ("to read a date from a text like \"2024-02-29\", use `parse_date(text)`", "要从 \"2024-02-29\" 这样的文本中读取日期，请使用 `parse_date(text)`"),
        ("for a list, use `find(list f)`", "对于列表，请使用 `find(list f)`"),
        ("for an Option or a Result, use `and_then(x f)`", "对于 Option 或 Result，请使用 `and_then(x f)`"),
        ("the function given to `{f}` must return a list, but it returned {got}", "传给 `{f}` 的函数必须返回列表，但它返回了 {got}"),
        ("the function given to `{f}` must return a text, but it returned {got}", "传给 `{f}` 的函数必须返回文本，但它返回了 {got}"),
        ("to make a text of any value, use `text(x)`", "要把任意值变成文本，请使用 `text(x)`"),
        ("an Option (Some or None)", "Option（Some 或 None）"),
        ("a Result (Ok or Err)", "Result（Ok 或 Err）"),
        ("the function given to `{f}` must return {expected}, but it returned {got}", "传给 `{f}` 的函数必须返回{expected}，但它返回了 {got}"),
        ("to change the value inside without another check, use `map(x f)`", "如果只想改变里面的值而不再检查，请使用 `map(x f)`"),
        ("the function given to `{f}` must return true or false, but it returned {got}", "传给 `{f}` 的函数必须返回 true 或 false，但它返回了 {got}"),
        ("the number {n} is too large for `{f}`", "数字 {n} 对 `{f}` 来说太大了"),
        ("{digits} digits", "{digits} 位"),
        ("`{f}` needs a number of 0 or more, not {n}", "`{f}` 需要大于或等于 0 的数，不能是 {n}"),
        ("`{f}` needs a number of 1 or more, not 0", "`{f}` 需要大于或等于 1 的数，不能是 0"),
        ("the list is empty", "列表是空的"),
        ("the list has {len} element(s)", "列表有 {len} 个元素"),
        ("position {n} is out of range: {what}", "位置 {n} 超出范围：{what}"),
        ("no element here", "这里没有元素"),
        ("valid positions go from 0 to {last} (or from -1 backwards, counting from the end)", "有效位置是 0 到 {last}（或者从 -1 开始倒着数，从末尾算起）"),
        ("at least {min}", "至少 {min} 个"),
        ("{min} to {max}", "{min} 到 {max} 个"),
        ("`{f}` gives {given} argument(s) to this function, but it takes {expected}", "`{f}` 给这个函数传了 {given} 个参数，但它需要 {expected} 个"),
        ("takes {expected} argument(s)", "需要 {expected} 个参数"),
        ("`nan` (not a number) cannot be converted to a whole number", "`nan`（不是数字）不能转换成整数"),
        ("`nan` is the result of a calculation that has none, like `0.0 * inf`: check where this value comes from", "`nan` 是没有结果的计算的结果，例如 `0.0 * inf`：请检查这个值从哪里来"),
        ("`{}` (infinity) cannot be converted to a whole number", "`{}`（无穷大）不能转换成整数"),
        ("an infinity comes from a calculation too large for decimal numbers, like `1e308 * 10.0`, or from a division by `0.0`", "无穷大来自对小数来说太大的计算，例如 `1e308 * 10.0`，或者来自除以 `0.0`"),
        ("`text` writes at most 100 decimals, not {digits}", "`text` 最多写 100 位小数，不能是 {digits}"),
        ("`input` found the end of the input", "`input` 读到了输入的末尾"),
        ("no more lines to read", "没有更多可读的行了"),
        ("the keyboard input was closed (Ctrl-D), or the text sent to the program has ended", "键盘输入已关闭（Ctrl-D），或者发送给程序的文本已经结束"),
        ("assertion failed: {}", "断言失败：{}"),
        ("assertion failed", "断言失败"),
        ("this condition is false", "这个条件为假"),
        (
            r#"got:      {got}
expected: {expected}"#,
            r#"实际：{got}
期望：{expected}"#,
        ),
        ("first difference: character {at}", "第一个不同之处：第 {at} 个字符"),
        ("assertion failed: the values are different", "断言失败：两个值不同"),
        (" at {path}", " （位于 {path}）"),
        ("the list{at} has {} element(s), {} expected", "列表{at}有 {} 个元素，期望 {} 个"),
        ("in excess", "多出的"),
        ("missing", "缺少的"),
        ("{word} from [{from}]: {}{dots}", "从 [{from}] 开始{word}：{}{dots}"),
        ("missing field(s){at}: {}", "缺少的字段{at}：{}"),
        ("field(s) not expected{at}: {}", "不应有的字段{at}：{}"),
        (", which are of different types: {} and {}", "，它们的类型不同：{} 和 {}"),
        ("first difference at {path}: got {}, expected {}{kinds}", "第一个不同之处在 {path}：实际为 {}，期望为 {}{kinds}"),
        ("the values are of different types: {} and {}", "两个值的类型不同：{} 和 {}"),
        ("(no line)", "（没有这一行）"),
        (
            r#"first different line: line {}
  got:      {}
  expected: {}"#,
            r#"第一个不同的行：第 {} 行
  实际：{}
  期望：{}"#,
        ),
        ("the program stopped with `fail`", "程序因 `fail` 而停止"),
        ("the program stopped here", "程序在这里停止"),
        ("an exit code goes from 0 to 255, not {code}", "退出码必须在 0 到 255 之间，不能是 {code}"),
        ("the program stopped with exit({code})", "程序以 exit({code}) 停止"),
        ("cannot pick a random element in an empty list", "不能从空列表中随机选取元素"),
        ("random({lo} {hi}): the minimum is larger than the maximum", "random({lo} {hi})：最小值大于最大值"),
        ("`{name}` of an empty list", "空列表的 `{name}`"),
        ("`{name}` cannot compare {} and {}", "`{name}` 无法比较 {} 和 {}"),
        ("cannot take the square root of a negative number ({x})", "不能对负数（{x}）开平方根"),
        ("use `sqrt(abs(x))` if you want the root of its absolute value", "如果你想要它的绝对值的平方根，请使用 `sqrt(abs(x))`"),
        ("cannot convert \"{s}\" to a whole number", "无法把 \"{s}\" 转换成整数"),
        ("if the text may not be a number, use `parse_int(t)`: it gives `Ok(n)` or `Err(...)` that you can check", "如果文本可能不是数字，请使用 `parse_int(t)`：它给出 `Ok(n)` 或 `Err(...)`，你可以检查结果"),
        ("cannot convert \"{s}\" to a decimal number", "无法把 \"{s}\" 转换成小数"),
        ("if the text may not be a number, use `parse_float(t)`, which gives `Ok(x)` or `Err(...)`", "如果文本可能不是数字，请使用 `parse_float(t)`，它给出 `Ok(x)` 或 `Err(...)`"),
        ("`{name}` needs a number from -1 to 1, not {x}", "`{name}` 需要 -1 到 1 之间的数，不能是 {x}"),
        ("the logarithm only exists for positive numbers, not {x}", "对数只对正数有定义，不能是 {x}"),
        ("invalid logarithm base: {base}", "无效的对数底数：{base}"),
        ("`{f}` needs a single character, but \"{s}\" has {}", "`{f}` 需要单个字符，但 \"{s}\" 有 {} 个"),
        ("`replace` cannot replace an empty text", "`replace` 不能替换空文本"),
        ("{n} is not the number of a character", "{n} 不是字符编号"),
        ("character numbers go from 0 to 1114111, except 55296 to 57343", "字符编号的范围是 0 到 1114111，但不包括 55296 到 57343"),
        ("the repeated text would be too large", "重复后的文本会太大"),
        ("the repeated list would be too large", "重复后的列表会太大"),
        ("this number has more than {} digits", "这个数超过了 {} 位"),
        ("\"{s}\" is not a whole number", "\"{s}\" 不是整数"),
        ("\"{s}\" is not a number", "\"{s}\" 不是数字"),
        ("JSON, line {line}, column {column}: {msg}", "JSON，第 {line} 行，第 {column} 列：{msg}"),
        ("expected {what}, but found `{c}`", "期望 {what}，但遇到了 `{c}`"),
        ("expected {what}, but the text ends", "期望 {what}，但文本结束了"),
        ("a value", "一个值"),
        ("the end of the text", "文本的结尾"),
        ("`,` or `]`", "`,` 或 `]`"),
        ("`,` or `}}`", "`,` 或 `}}`"),
        ("a name in quotes", "带引号的名字"),
        ("invalid number: JSON writes numbers like 0, -12, 3.5 or 1e-3", "无效的数字：JSON 中的数字写作 0、-12、3.5 或 1e-3"),
        ("invalid escape: after `\\` comes one of \" \\ / b f n r t u", "无效的转义：`\\` 后面只能是 \" \\ / b f n r t u 之一"),
        ("a line break or a tab inside a text is written with `\\`: `\\n`, `\\t`", "文本中的换行符或制表符要用 `\\` 来写：`\\n`、`\\t`"),
        ("a text is never closed: `\"` is missing", "文本一直没有闭合：缺少 `\"`"),
        ("`\\u` must be followed by 4 hexadecimal digits", "`\\u` 后面必须跟 4 个十六进制数字"),
        ("invalid `\\u` escape: half of a character (a surrogate) without its other half", "无效的 `\\u` 转义：只有半个字符（代理项），缺少另一半"),
        ("`to_json` indents by 16 spaces at most, not {n}", "`to_json` 最多缩进 16 个空格，不能是 {n}"),
        ("the JSON text would be too large", "JSON 文本会太大"),
        ("the values are nested too deeply to be indented: write them on one line, with `to_json(value)`", "这些值嵌套太深，无法缩进：请用 `to_json(value)` 把它们写在一行里"),
        ("`to_json` cannot write {} in JSON", "`to_json` 无法把 {} 写成 JSON"),
        ("JSON has no infinite numbers and no NaN", "JSON 中没有无穷大，也没有 NaN"),
        (
            r#"a dict is written as a JSON object only when its keys are all texts, or all symbols:
turn the keys into texts first, or write `entries(dict)`"#,
            r#"只有当字典的键全是文本或全是符号时，它才会写成 JSON 对象：
请先把键变成文本，或者写 `entries(dict)`"#,
        ),
        (
            r#"JSON only holds numbers, texts, true and false, lists, records and null (`None`):
turn your value into a record first, like {{kind: "Circle" radius: r}}"#,
            r#"JSON 只能包含数字、文本、true 和 false、列表、记录以及 null（`None`）：
请先把你的值变成记录，例如 {{kind: "Circle" radius: r}}"#,
        ),
        ("`sum` needs a list of numbers, but it contains {}", "`sum` 需要一个数字列表，但其中包含 {}"),
        ("`product` needs a list of numbers, but it contains {}", "`product` 需要一个数字列表，但其中包含 {}"),
        ("all the elements must be of the same kind: all numbers, or all texts...", "所有元素必须是同一种类型：全是数字，或者全是文本……"),
        ("the result of `windows` would be too large", "`windows` 的结果会太大"),
        ("the function `key` must give values of the same kind for every element: all numbers, or all texts...", "函数 `key` 必须为每个元素给出同一种类型的值：全是数字，或者全是文本……"),
        ("`flatten` needs a list of lists, but it contains {}", "`flatten` 需要一个由列表组成的列表，但其中包含 {}"),
        ("`from_entries` needs a list of [name value] pairs, but it contains {}", "`from_entries` 需要一个由 [名字 值] 对组成的列表，但其中包含 {}"),
        ("each pair is a list of two elements whose name is a text, like [\"age\" 36]", "每一对都是包含两个元素的列表，其中名字是文本，例如 [\"age\" 36]"),
        ("`unwrap` found `None`: there is no value", "`unwrap` 遇到了 `None`：没有值"),
        ("handle the missing value with `match`, or give a default: `unwrap_or(x default)`", "用 `match` 处理缺失的值，或者给一个默认值：`unwrap_or(x default)`"),
        ("`unwrap` found an error: {}", "`unwrap` 遇到了一个错误：{}"),
        ("handle the error with `match`, pass it on with `?`, or give a default: `unwrap_or(x default)`", "用 `match` 处理这个错误，用 `?` 把它传递出去，或者给一个默认值：`unwrap_or(x default)`"),
        ("for a dict or a record, use `{cousin}`", "对于字典或记录，请用 `{cousin}`"),
        ("to read every line until the end, use `input_lines()`: it gives `Ok(list of lines)`", "要读取直到结尾的所有行，请用 `input_lines()`：它给出 `Ok(由各行组成的列表)`"),
        // crates/rythme-vm/src/check/needs.rs
        ("from how `{name}` uses `{p}`, it must be of type {kinds}", "从 `{name}` 使用 `{p}` 的方式来看，它的类型必须是 {kinds}"),
        ("`{name}` stops with this error, every time", "`{name}` 每次都会因这个错误而停止"),
        ("here", "这里"),
        ("in `{name}`: {label}", "在 `{name}` 中：{label}"),
        ("`{name}` always fails with {}", "`{name}` 总是以 {} 失败"),
        ("fails every time", "每次都失败"),
        ("defined here", "在这里定义"),
        ("from how `{name}` uses `{p}`, it needs: `{sig}`", "从 `{name}` 使用 `{p}` 的方式来看，它需要：`{sig}`"),
        // crates/rythme-vm/src/check/indent.rs
        ("this line is not in the `else`", "这一行不在 `else` 里"),
        ("runs in every case, after the `if`", "在 `if` 之后，任何情况下都会运行"),
        ("this `if` has no `end`", "这个 `if` 没有 `end`"),
        ("to put it in the `else`, add `end` after the last line of the `if`; otherwise, align it with the `if`", "如果要把它放进 `else`，请在 `if` 的最后一行后面加上 `end`；否则，请让它和 `if` 对齐"),
        // crates/rythme-vm/src/check/lost.rs
        ("to read a path that may be missing, write `dig({root} [{path}])`: it gives `Some(value)` or `None`", "要读取可能不存在的路径，请写 `dig({root} [{path}])`：它给出 `Some(值)` 或 `None`"),
        ("`main` is never called", "`main` 从未被调用"),
        (
            r#"a program runs its lines from top to bottom, and does not call `main` by itself: add a last line
  {call}"#,
            r#"程序从上到下运行每一行，不会自动调用 `main`：请在最后加上一行
  {call}"#,
        ),
        ("if `{s}` fails, nothing says so", "如果 `{s}` 失败了，没有任何提示"),
        ("this may give an `Err(...)`, which is lost", "这里可能给出 `Err(...)`，而它丢失了"),
        ("the error may come from here", "错误可能来自这里"),
        (
            r#"to stop the program with the reason, make the last line of `{s}` an `Ok(...)` (`Ok(())` if it has nothing to give), then write:
  unwrap({call})"#,
            r#"要让程序停止并说明原因，请让 `{s}` 的最后一行成为 `Ok(...)`（如果没有要给出的值，就写 `Ok(())`），然后写：
  unwrap({call})"#,
        ),
        (
            r#"to stop the program with the reason, write:
  unwrap({call})
To go on, handle both cases with `match`; to ignore an error on purpose: `_ = {call}`"#,
            r#"要让程序停止并说明原因，请写：
  unwrap({call})
要让程序继续运行，请用 `match` 处理两种情况；如果是故意忽略错误：`_ = {call}`"#,
        ),
        ("the task of `{s}` is never awaited", "`{s}` 的任务从未被等待"),
        ("stopped if the program ends first, and its error is lost", "如果程序先结束，任务就会中断，它的错误也会丢失"),
        (
            r#"to wait until it is done, write:
  {call}
To leave it alone on purpose: `_ = ...`"#,
            r#"要等到它完成，请写：
  {call}
如果是故意不管它：`_ = ...`"#,
        ),
        ("`{s}` is a function: to call it, write `{call}`", "`{s}` 是函数：要调用它，请写 `{call}`"),
        ("this line does nothing", "这一行什么也没做"),
        (
            r#"a function cannot change a `{s}` defined outside of it: make the new value the last line of `{f}`, and keep it where you call it:
  {s} = {call}"#,
            r#"函数不能改变外面的 `{s}`：请让新值成为 `{f}` 的最后一行，并在调用它的地方保存这个值：
  {s} = {call}"#,
        ),
        ("this `{s}` is a new name of the function, and nothing uses it", "这个 `{s}` 是函数自己的一个新名字，没有任何地方使用它"),
        ("this `{s}` stays as it is", "这个 `{s}` 保持原样"),
        ("the new value of `{s}` is lost when the function ends", "函数结束时，`{s}` 的新值就丢失了"),
        (
            r#"to give it back, add a last line to the function, just before its `end`:
  {s}"#,
            r#"要返回它，请在函数末尾加上一行，就写在 `end` 的前面：
  {s}"#,
        ),
        ("`{s}` never gives `{wrap}(...)`", "`{s}` 从不给出 `{wrap}(...)`"),
        ("this gives the value alone: {ty}", "这里只给出值本身：{ty}"),
        ("`{wrap}(...)` is expected here", "这里需要 `{wrap}(...)`"),
        (
            r#"a function that uses `?` gives its own value in `{wrap}(...)`:
  {wrap}({last})"#,
            r#"使用 `?` 的函数要把自己的值放在 `{wrap}(...)` 里：
  {wrap}({last})"#,
        ),
        ("this `return` leaves only this `fn`, and `each` ignores its value", "这个 `return` 只离开这个 `fn`，而 `each` 会忽略它的值"),
        ("in a loop, `return` leaves the whole function: `for {name} in {list} do ... end`", "在循环里，`return` 会离开整个函数：`for {name} in {list} do ... end`"),
        ("to go on to the next element, write `return` alone", "要继续处理下一个元素，请只写 `return`"),
        ("`{a}..{b}` is empty: this loop never runs", "`{a}..{b}` 是空的：这个循环一次也不会运行"),
        ("{a} is more than {b}", "{a} 大于 {b}"),
        ("to count down, write `for {name} in reverse({b}..{a}) do`", "要倒着数，请写 `for {name} in reverse({b}..{a}) do`"),
        ("in a text, `{{{n}}}` inserts the value {n}", "在文本中，`{{{n}}}` 会插入值 {n}"),
        ("the regex gets `{n}`", "正则表达式得到的是 `{n}`"),
        ("to repeat {n} times in a regex, write `\\{{{n}\\}}`", "要在正则表达式中重复 {n} 次，请写 `\\{{{n}\\}}`"),
        // crates/rythme-vm/src/check/spaces.rs
        ("`{s} ({arg})` is two values here", "`{s} ({arg})` 在这里是两个值"),
        ("`{s}` is not called", "`{s}` 没有被调用"),
        ("to call `{s}`, write `{s}({arg})`, without a space", "要调用 `{s}`，请写 `{s}({arg})`，不要空格"),
        ("to subtract, write `{one}`", "要做减法，请写 `{one}`"),
        ("for an index, write `{one}`", "要取索引，请写 `{one}`"),
        ("for a call, write `{one}`", "要调用，请写 `{one}`"),
        ("for a range, write `{one}`", "要写区间，请写 `{one}`"),
        ("`{shown}` is two values here", "`{shown}` 在这里是两个值"),
        ("a space before `{two}` separates them", "`{two}` 前面的空格把它们分开了"),
        ("{one}; to keep two values, separate them with a comma, like the others", "{one}；要保留两个值，请像其他值一样用逗号分开"),
        ("this `-` subtracts", "这个 `-` 是减法"),
        ("written like a negative number", "写得像一个负数"),
        ("write a space after `-` too: `{one}`; for two values, put them in a list: `[{two}]`", "在 `-` 后面也加一个空格：`{one}`；如果是两个值，请把它们放进列表：`[{two}]`"),
        ("Add a space after `-`", "在 `-` 后面加一个空格"),
        ("this `[` takes an element of the value before it", "这个 `[` 取前面那个值的一个元素"),
        ("an index, written like a new list", "一个索引，写得像一个新列表"),
        ("write the index without a space: `{one}`", "索引不要加空格：`{one}`"),
        ("Remove the space", "删除空格"),
        ("this `(` calls `{name}`", "这个 `(` 调用了 `{name}`"),
        ("a call, written like a new value", "一个调用，写得像一个新值"),
        ("write the call without a space: `{name}(...)`", "调用不要加空格：`{name}(...)`"),
        ("`{shown}` gives two arguments: a space before `-`, `[` or `(` starts a new value; for one, write `{one}`", "`{shown}` 给出两个参数：`-`、`[` 或 `(` 前面的空格开始一个新值；如果只要一个，请写 `{one}`"),
        ("in a list, a record or the arguments of a call, a space before `-x`, `[` or `(` starts a new value: `[1 -2]` is two numbers, `[x - 1]` one", "在列表、记录或调用的参数中，`-x`、`[` 或 `(` 前面的空格开始一个新值：`[1 -2]` 是两个数，`[x - 1]` 是一个"),
        // crates/rythme-syntax/src/parser.rs
        ("to call `{f}`, write `{f}(...)` without a space: in a list or the arguments of a call, a space before `(` starts a new value", "要调用 `{f}`，请写 `{f}(...)`，不要空格：在列表或调用的参数中，`(` 前面的空格开始一个新值"),
        // crates/rythme-vm/src/check/assign.rs
        ("`{s}` is a function: it keeps its value", "`{s}` 是一个函数：它的值保持不变"),
        ("given another value here", "在这里得到了另一个值"),
        ("defined as a function here", "在这里定义为函数"),
        ("choose another name for this value", "给这个值换个名字"),
        ("`{s}` is defined outside of this test, which cannot change it", "`{s}` 是在这个测试外面定义的，这个测试不能改变它"),
        ("`{s}` is defined outside of this function, which cannot change it", "`{s}` 是在这个函数外面定义的，这个函数不能改变它"),
        ("changed here", "在这里被改变"),
        (
            r#"a test has its own names, so that tests do not depend on each other: give this value another name, like
  new_{s} = ..."#,
            r#"每个测试都有它自己的名字，这样各个测试就不会互相依赖：请给这个值另起一个名字，例如
  new_{s} = ..."#,
        ),
        (
            r#"a function gives the new value back, and the code that calls it keeps it:
  {s} = f({s})
A loop (`for`, `while`) does change the names of the code it is in."#,
            r#"函数返回新值，由调用它的代码保存：
  {s} = f({s})
而循环（`for`、`while`）确实会改变它所在代码中的名字。"#,
        ),
        // crates/rythme-vm/src/check.rs
        ("to change `{s}`, write `{s} {sign} {value}`", "要改变 `{s}`，请写 `{s} {sign} {value}`"),
        ("the `+` comes first here and gives a text: put the calculation between parentheses, `{a} + ({b} - {r})`", "这里先算 `+`，得到的是文本：请把计算放进括号里，`{a} + ({b} - {r})`"),
        ("`{builtin}` wants a function: `fn({param}) = {body}`", "`{builtin}` 需要一个函数：`fn({param}) = {body}`"),
        ("`{s} [...]` is read as an index, not as a call", "`{s} [...]` 被读作索引，而不是调用"),
        ("to call `{s}`, put its argument in parentheses: `{s}([...])`; for an index, write `{s}[...]` without a space", "要调用 `{s}`，请把参数放进括号：`{s}([...])`；要取索引，请写 `{s}[...]`，不加空格"),
        ("`{s} -...` is read as a subtraction, not as a call", "`{s} -...` 被读作减法，而不是调用"),
        ("to call `{s}`, put its argument in parentheses: `{s}(-x)`; for a subtraction, write `{s} - x`", "要调用 `{s}`，请把参数放进括号：`{s}(-x)`；要做减法，请写 `{s} - x`"),
        ("`{s}` is not a value here", "`{s}` 在这里不是值"),
        ("`{s}` is a function here", "`{s}` 在这里是函数"),
        ("because `{s}` is given a value here", "因为 `{s}` 在这里得到了一个值"),
        ("a call without parentheses, like `{s} [1 2]` or `{s} -1`, is read so only when the file never gives `{s}` a value", "只有当文件从不给 `{s}` 赋值时，`{s} [1 2]` 或 `{s} -1` 这样的写法才会被读作不带括号的调用"),
        ("the type `{name}` is part of Rythme", "类型 `{name}` 是 Rythme 自带的"),
        ("give your type another name", "给你的类型换个名字"),
        ("the type `{}` is already defined", "类型 `{}` 已经定义过了"),
        ("first defined here", "第一次在这里定义"),
        ("give it another name", "给它换个名字"),
        ("the field `{f}` appears twice in `{}`", "字段 `{f}` 在 `{}` 中出现了两次"),
        ("`{s}` is already the name of the file `{file}`", "`{s}` 已经是文件 `{file}` 的名字了"),
        ("choose another name here, or give the file another one: `use ... as other_name`", "在这里换一个名字，或者给文件起另一个名字：`use ... as other_name`"),
        ("`{s}` is already defined", "`{s}` 已经定义过了"),
        ("defined again here", "在这里再次定义"),
        ("a constructor belongs to a single type: rename one of them", "一个构造器只属于一个类型：请重命名其中一个"),
        ("to give several definitions to a function (one per case), write them one right after the other", "要给一个函数写多个定义（每种情况一个），请把它们一个接一个地写在一起"),
        ("`{s}` hides the built-in function `{s}`", "`{s}` 遮蔽了内置函数 `{s}`"),
        ("`{s}` hides the built-in value `{s}`", "`{s}` 遮蔽了内置值 `{s}`"),
        ("in this file, `{s}` will now mean your definition; choose another name to keep the built-in one", "在这个文件中，`{s}` 现在表示你的定义；如果想保留内置的那个，请换个名字"),
        ("`{s}` is part of Rythme", "`{s}` 是 Rythme 自带的"),
        ("choose another name", "换个名字"),
        ("choose another name for one of them", "给其中一个换个名字"),
        ("the result of `{name}` is lost", "`{name}` 的结果丢失了"),
        ("this value is lost", "这个值丢失了"),
        (
            r#"`{sig}` gives a new value, and changes nothing: `{name}` stays as it is.
To change `{name}`, give it the new value:
  {name} = {call}"#,
            r#"`{sig}` 给出一个新值，不会改变任何东西：`{name}` 保持原样。
要改变 `{name}`，请把新值给它：
  {name} = {call}"#,
        ),
        (
            r#"`{sig}` gives a new value, and changes nothing.
To keep it, give it a name: `new = {sig}`"#,
            r#"`{sig}` 给出一个新值，不会改变任何东西。
要保留它，请给它一个名字：`new = {sig}`"#,
        ),
        ("this test can never fail", "这个测试永远不会失败"),
        ("its result, {}, is never compared with what is expected", "它的结果 {} 从未与期望值比较"),
        (
            r#"a test fails only when it stops with an error, or ends with `false`, `None` or `Err(...)`;
nothing in this one can"#,
            r#"测试只有在因错误而停止，或者以 `false`、`None` 或 `Err(...)` 结束时才会失败；
这个测试里没有任何东西能做到这一点"#,
        ),
        ("compare the result with what you expect: `assert_eq(actual expected)`", "把结果和你期望的值进行比较：`assert_eq(actual expected)`"),
        ("remove `{name}` from the pattern, or write `{name}: _{name}` if this is on purpose", "把 `{name}` 从模式中去掉，或者如果是故意的，写成 `{name}: _{name}`"),
        ("remove it, or name it `_{name}` if this is on purpose", "去掉它，或者如果是故意的，把它命名为 `_{name}`"),
        ("`{name}` is never used", "`{name}` 从未被使用"),
        ("`{s}` appears twice in this pattern", "`{s}` 在这个模式中出现了两次"),
        ("first here", "第一次在这里"),
        ("use two different names, then compare them with `==` in a condition: `[a b] if a == b -> ...`", "使用两个不同的名字，然后在条件中用 `==` 比较它们：`[a b] if a == b -> ...`"),
        ("`{s}` is used before being defined", "`{s}` 在定义之前就被使用了"),
        ("used here", "在这里使用"),
        ("defined later, here", "在后面这里定义"),
        ("move the definition above this line", "把定义移到这一行的上面"),
        ("`{s}` is the name of the file `{file}`, not a value", "`{s}` 是文件 `{file}` 的名字，不是一个值"),
        ("write `{s}.` and the name of one of its definitions, like `{s}.{example}`", "写 `{s}.` 再加上它的某个定义的名字，例如 `{s}.{example}`"),
        ("`{x}` is private to the file `{file}`", "`{x}` 是文件 `{file}` 的私有名字"),
        ("private", "私有"),
        ("a name starting with `_` can only be used in its own file", "以 `_` 开头的名字只能在它自己的文件中使用"),
        ("to use it from other files, rename it without `_` in `{file}`", "如果要在其他文件中使用它，请在 `{file}` 中把它重命名为不带 `_` 的名字"),
        ("the file `{file}` has no `{x}`", "文件 `{file}` 中没有 `{x}`"),
        ("`{m}.{x}?` is a function of `{file}`, but without `(` right after it, `?` is the operator: call it, `{m}.{x}?(...)`, or give it as `fn(v) = {m}.{x}?(v)`", "`{m}.{x}?` 是 `{file}` 中的一个函数，但它后面没有紧跟 `(` 时，`?` 是运算符：调用它，`{m}.{x}?(...)`，或者这样传递它：`fn(v) = {m}.{x}?(v)`"),
        ("not in `{file}`", "不在 `{file}` 中"),
        ("did you mean `{m}.{best}`?", "你是想写 `{m}.{best}` 吗？"),
        ("`{file}` defines nothing that other files can use", "`{file}` 没有定义任何可供其他文件使用的东西"),
        ("`{file}` gives: {}{more}", "`{file}` 提供：{}{more}"),
        ("`{name}` is private to the file `{file}`", "`{name}` 是文件 `{file}` 的私有名字"),
        ("unknown name `{name}`", "未知名字 `{name}`"),
        ("not defined here", "这里没有定义"),
        ("`{name}` is defined in `{file}`: write `{m}.{name}`", "`{name}` 定义在 `{file}` 中：请写 `{m}.{name}`"),
        ("`{name}` is defined in `{file}`: add `use {stem}` at the top of the file, then write `{stem}.{name}`", "`{name}` 定义在 `{file}` 中：在文件开头加上 `use {stem}`，然后写 `{stem}.{name}`"),
        ("not defined", "未定义"),
        ("defined here, further down", "在下面这里定义"),
        ("in a block, a function can be used only after it, unless they are written one after the other with nothing between them: move `{name}` up, next to the function that uses it", "在代码块中，函数只能在它之后使用，除非它们一个接一个地写在一起、中间没有别的东西：请把 `{name}` 移上去，放在使用它的函数旁边"),
        ("in a block, a name can be used only after the line that defines it: move `{name} = ...` up", "在代码块中，名字只能在定义它的那一行之后使用：请把 `{name} = ...` 移上去"),
        ("did you mean `{best}`?", "你是想写 `{best}` 吗？"),
        ("to create your own kind of value, define a type: `type Name = {name}(field) | Other`", "要创建你自己的值的种类，请定义一个类型：`type Name = {name}(field) | Other`"),
        ("define it before using it: `{name} = ...` or `fn {name}(...) = ...`", "先定义再使用：`{name} = ...` 或 `fn {name}(...) = ...`"),
        ("this definition of `{name}` can never be used", "`{name}` 的这个定义永远不会被用到"),
        ("this definition already accepts every argument", "这个定义已经接受所有参数"),
        ("definitions are tried in order: put the most general one last", "定义是按顺序尝试的：请把最通用的放在最后"),
        ("this definition already accepts these arguments", "这个定义已经接受这些参数"),
        ("definitions are tried in order: remove this one, or change its patterns", "定义是按顺序尝试的：去掉这个定义，或者修改它的模式"),
        ("this function receives {}, which never matches this pattern", "这个函数收到的是 {}，永远不会匹配这个模式"),
        ("never matches", "永远不匹配"),
        ("`{name}` does not handle every possible argument", "`{name}` 没有处理所有可能的参数"),
        ("not handled: {}", "未处理：{}"),
        ("add a definition for it, like `fn {name}({}) = ...`", "为它添加一个定义，例如 `fn {name}({}) = ...`"),
        ("the value {} does not match this pattern", "值 {} 不匹配这个模式"),
        ("a value of type {} never matches this pattern", "类型为 {} 的值永远不会匹配这个模式"),
        ("`_` can only be used in patterns", "`_` 只能在模式中使用"),
        ("`_` means \"anything, ignored\"; give the value a real name to use it", "`_` 的意思是“任意值，忽略掉”；要使用这个值，请给它起一个真正的名字"),
        ("`?` can only be used inside a function", "`?` 只能在函数内部使用"),
        ("outside of a function, handle the value with `match` or `unwrap_or`", "在函数外部，请用 `match` 或 `unwrap_or` 处理这个值"),
        ("`?` needs an Option or a Result, but got {}", "`?` 需要 Option 或 Result，但得到的是 {}"),
        ("`?` takes the value out of `Some(x)` / `Ok(x)`, and returns `None` / `Err(e)` from the current function", "`?` 从 `Some(x)` / `Ok(x)` 中取出值，或者让当前函数返回 `None` / `Err(e)`"),
        ("the field `{k}` appears twice", "字段 `{k}` 出现了两次"),
        ("`..` expects {expected} here, but got {}", "`..` 在这里需要{expected}，但得到的是 {}"),
        ("this value is not a function", "这个值不是函数"),
        ("cannot be called", "不能被调用"),
        ("to multiply, write `*` explicitly: `2 * (x + 1)`", "乘法要明确写出 `*`：`2 * (x + 1)`"),
        ("to take one element, use brackets: `x[0]`; between two values, a `,` may be missing", "要取一个元素，请用方括号：`x[0]`；两个值之间可能缺少一个 `,`"),
        ("to read a field, use a dot: `person.name`", "要读取字段，请用点：`person.name`"),
        ("`{s}` is not a function", "`{s}` 不是函数"),
        ("`{s}` is {}", "`{s}` 是 {}"),
        ("returns {returned}", "返回 {returned}"),
        ("this assertion always fails: {a} and {b} are never equal", "这个断言总是失败：{a} 和 {b} 永远不相等"),
        (
            r#"one value is inside an Option or a Result: compare it with `Some(...)` or `Ok(...)`,
like `assert_eq(parse_int("3") Ok(3))`"#,
            r#"其中一个值在 Option 或 Result 里面：请把它和 `Some(...)` 或 `Ok(...)` 比较，
例如 `assert_eq(parse_int("3") Ok(3))`"#,
        ),
        ("values of different kinds are never equal: Rythme never converts values to compare them", "不同种类的值永远不相等：Rythme 从不为了比较而转换值"),
        ("these are two different types named `{name}`, defined in two files: their values are never equal", "这是两个不同的类型，都叫 `{name}`，定义在两个文件中：它们的值永远不相等"),
        ("a constructor, shown as `<constructor ...>`", "一个构造器，显示为 `<constructor ...>`"),
        ("a function, shown as `<fn ...>`", "一个函数，显示为 `<fn ...>`"),
        ("this shows a function, not a value", "这里显示的是一个函数，而不是一个值"),
        ("to show what it gives, call it: `{call}`", "要显示它给出的结果，请调用它：`{call}`"),
        ("no definition of `{name}` accepts these arguments: {name}({})", "`{name}` 的定义都不接受这些参数：{name}({})"),
        ("called here", "在这里调用"),
        ("does not match", "不匹配"),
        ("add a definition that handles this case, for example one that ends with a plain name or `_`", "添加一个处理这种情况的定义，例如以普通名字或 `_` 结尾的定义"),
        ("the field `{name}` is not a function", "字段 `{name}` 不是函数"),
        ("`{name}` is {}", "`{name}` 是 {}"),
        ("to read the field, write it without parentheses: `.{name}`", "要读取这个字段，请不带括号地写：`.{name}`"),
        ("there is no function named `{shown}`", "没有名为 `{shown}` 的函数"),
        ("`value.{shown}(...)` calls `{shown}(value ...)`, or the field `{shown}` of a record", "`value.{shown}(...)` 会调用 `{shown}(value ...)`，或者记录的字段 `{shown}`"),
        ("`{name}` is a value, not a function", "`{name}` 是一个值，不是函数"),
        ("write `{name}` without parentheses", "写 `{name}` 时不要加括号"),
        ("this record has no field `{name}`", "这个记录没有字段 `{name}`"),
        ("unknown field", "未知字段"),
        ("the record is empty: {{}}", "这个记录是空的：{{}}"),
        ("its fields are: {}", "它的字段有：{}"),
        ("to get an Option instead of an error, use `get(record \"{name}\")`", "如果想得到 Option 而不是错误，请使用 `get(record \"{name}\")`"),
        ("{} has no fields", "{} 没有字段"),
        ("no field `{name}` here", "这里没有字段 `{name}`"),
        ("did you mean `.{best}`? (`value.{best}` calls `{best}(value)`)", "你是想写 `.{best}` 吗？（`value.{best}` 会调用 `{best}(value)`）"),
        ("did you mean `.{best}`? (a field of this record)", "你是想写 `.{best}` 吗？（这个记录的一个字段）"),
        ("`{c}` has no field `{name}`", "`{c}` 没有字段 `{name}`"),
        ("no variant of `{tn}` has a field `{name}`", "`{tn}` 的所有变体都没有字段 `{name}`"),
        ("`{c}` has no fields", "`{c}` 没有字段"),
        ("the fields of `{c}` are: {}", "`{c}` 的字段有：{}"),
        ("the variants of `{tn}` have no fields", "`{tn}` 的变体都没有字段"),
        ("their fields are: {}", "它们的字段有：{}"),
        ("a value of type `{tn}` may be another variant: use `match` to handle each case", "类型为 `{tn}` 的值可能是另一个变体：请用 `match` 处理每种情况"),
        ("cannot use `[...]` on {}", "不能对 {} 使用 `[...]`"),
        ("`[...]` works on lists, texts, records and dicts", "`[...]` 适用于列表、文本、记录和字典"),
        ("an index must be a whole number (Int), but got {}", "索引必须是整数（Int），但得到的是 {}"),
        ("the name of a field must be a text, but got {}", "字段名必须是文本，但得到的是 {}"),
        ("read a field with `record[\"name\"]` or `record.name`", "用 `record[\"name\"]` 或 `record.name` 读取字段"),
        ("this record has no field `{k}`", "这个记录没有字段 `{k}`"),
        ("use `get(record key)` to receive an Option instead", "如果想得到 Option，请使用 `get(record key)`"),
        ("{} and {}", "{} 和 {}"),
        ("a range needs whole numbers, but got {got}", "范围需要整数，但得到的是 {got}"),
        ("example: `1..10` is the list of the numbers from 1 to 10", "例如：`1..10` 是从 1 到 10 的数字列表"),
        ("cannot use `-` on {}", "不能对 {} 使用 `-`"),
        ("a condition must be `true` or `false`, but this is {}", "条件必须是 `true` 或 `false`，但这里是 {}"),
        ("not a Bool", "不是 Bool"),
        ("compare it explicitly, for example `x != 0` or `x > 0`", "请明确地进行比较，例如 `x != 0` 或 `x > 0`"),
        ("to test if it is empty, use `is_empty(x)` or `not is_empty(x)`", "要判断是否为空，请使用 `is_empty(x)` 或 `not is_empty(x)`"),
        ("use `is_some(x)`, `is_ok(x)`, or `match` to look inside", "用 `is_some(x)`、`is_ok(x)` 或 `match` 查看里面的内容"),
        ("cannot use `{sym}` with {ln} and {rn}", "不能对 {ln} 和 {rn} 使用 `{sym}`"),
        ("cannot use `{sym}` with {ln}", "不能对 {ln} 使用 `{sym}`"),
        ("cannot use `{sym}` with {rn}", "不能对 {rn} 使用 `{sym}`"),
        ("`{name} -x` subtracts here; to call `{name}`, write `{name}(-x)`", "`{name} -x` 在这里表示减法；要调用 `{name}`，请写 `{name}(-x)`"),
        ("to join two sets or two dicts, use `union(a b)`; to take one away from the other, `difference(a b)`", "要合并两个集合或两个字典，请使用 `union(a b)`；要从一个中去掉另一个，请使用 `difference(a b)`"),
        (
            r#"to build a text with a value inside, use braces: "total: {{x}}"
or convert the value first: text(x)"#,
            r#"要构造一个包含值的文本，请使用花括号："total: {{x}}"
或者先转换这个值：text(x)"#,
        ),
        ("to add one element to a list, use `push(list x)` or `[..list x]`", "要向列表添加一个元素，请使用 `push(list x)` 或 `[..list x]`"),
        ("to repeat a text or a list, use `repeat(x n)`", "要重复一个文本或列表，请使用 `repeat(x n)`"),
        ("convert the text to a number first, with `int(t)` or `float(t)`", "请先用 `int(t)` 或 `float(t)` 把文本转换成数字"),
        ("only values of the same kind can be compared", "只有同一种类的值才能比较"),
        ("this comparison is always false: {ln} and {rn} are never equal", "这个比较总是为假：{ln} 和 {rn} 永远不相等"),
        ("this comparison is always true: {ln} and {rn} are never equal", "这个比较总是为真：{ln} 和 {rn} 永远不相等"),
        ("to look inside an Option, use `match`, `unwrap_or(x default)` or `is_some(x)`", "要查看 Option 里面的内容，请使用 `match`、`unwrap_or(x default)` 或 `is_some(x)`"),
        ("Rythme never converts values to compare them: convert one side first, with `text(x)` or `int(t)`", "Rythme 从不为了比较而转换值：请先用 `text(x)` 或 `int(t)` 转换其中一边"),
        ("this case can never be reached", "这个情况永远不会被执行到"),
        ("this case already handles everything", "这个情况已经处理了所有值"),
        ("cases are tried in order: put `_` last", "情况是按顺序尝试的：请把 `_` 放在最后"),
        ("this case already handles these values", "这个情况已经处理了这些值"),
        ("a value goes to the first case that fits: remove this case, or change it", "值会进入第一个匹配的情况：去掉这个情况，或者修改它"),
        ("no case of this `match` handles {}", "这个 `match` 中没有情况处理 {}"),
        ("this value", "这个值"),
        ("add a case for this value, or a last case `_ -> ...` that handles everything else", "为这个值添加一个情况，或者添加最后一个情况 `_ -> ...` 来处理其他所有值"),
        ("this `match` does not handle every case", "这个 `match` 没有处理所有情况"),
        ("add a last case `_ -> ...` for all the other values", "为其他所有值添加最后一个情况 `_ -> ...`"),
        ("add the missing cases, like `{} -> ...`, or a last case `_ -> ...`", "添加缺少的情况，例如 `{} -> ...`，或者最后一个情况 `_ -> ...`"),
        ("unknown constructor `{n}`", "未知构造器 `{n}`"),
        ("constructors are defined with `type`: `type Name = {n}(field) | Other`", "构造器用 `type` 定义：`type Name = {n}(field) | Other`"),
        ("`{name}` has {} field(s), but this pattern gives {}", "`{name}` 有 {} 个字段，但这个模式给了 {} 个"),
        ("write it like `{example}`", "请写成 `{example}` 这样"),
        ("this range never matches", "这个范围永远不会匹配"),
        ("no number goes from {lo} up to {hi}", "没有数字能从 {lo} 增加到 {hi}"),
        ("a range goes from the smaller number to the larger one: `{hi}..{lo}`", "范围是从较小的数到较大的数：`{hi}..{lo}`"),
        ("patterns joined with `|` cannot give names (here `{s}`)", "用 `|` 连接的模式不能绑定名字（这里是 `{s}`）"),
        ("write separate cases instead", "请改为写成分开的情况"),
        ("handles some of these numbers", "处理了其中的一些数字"),
        ("together, the cases before it already handle all its numbers: remove it, or change it", "前面的情况合起来已经处理了它的所有数字：去掉它，或者修改它"),
        ("these ranges overlap", "这些范围有重叠"),
        ("{both} is also here", "{both} 也在这里"),
        ("{both} goes here, the first that fits", "{both} 会进入这里，即第一个匹配的情况"),
        ("both ends of a range are included: make the ranges follow each other without overlapping, like `0..9` then `10..19`", "范围的两端都包含在内：让范围一个接一个而不重叠，例如先 `0..9` 再 `10..19`"),
        ("use `match` to handle the different possible shapes of a value", "用 `match` 处理一个值可能的不同形式"),
        ("a value of type {}", "类型为 {} 的值"),
        ("this line computes a value but does nothing with it", "这一行计算了一个值，但没有使用它"),
        (
            r#"a line that starts with `-` is a new statement. To continue the line above,
end that line with `-` instead:
  total = price -
    discount"#,
            r#"以 `-` 开头的行是一条新语句。如果要接着上一行写，
请改为让上一行以 `-` 结尾：
  total = price -
    discount"#,
        ),
        (
            r#"to keep the value, give it a name: `result = ...`; to show it: `print(...)`.
Alone on its line, `x + 1` computes a result that nothing keeps."#,
            r#"要保留这个值，请给它一个名字：`result = ...`；要显示它：`print(...)`。
`x + 1` 单独占一行时，会算出一个没有被保留的结果。"#,
        ),
        ("this is a task, the call of an `async fn`: write `await` before it to use its result, like `await total(x) + 1`", "这是一个任务，即一次 `async fn` 调用：在它前面写 `await` 才能使用它的结果，例如 `await total(x) + 1`"),
        ("this `if` has no `else`", "这个 `if` 没有 `else`"),
        ("this value is only given in one case", "只有一种情况会给出这个值"),
        ("in this `if`", "在这个 `if` 里"),
        (
            r#"to give a value, `if` needs both cases:
  if age >= 18 then "adult" else "minor""#,
            r#"要给出一个值，`if` 需要两种情况：
  if age >= 18 then "adult" else "minor""#,
        ),
        ("`return` can only be used inside a function", "`return` 只能在函数内部使用"),
        ("outside of a function, the code runs to its last line: put what follows in an `if`", "在函数外面，代码会一直运行到最后一行：请把后面的内容放进一个 `if`"),
        ("add `use {s}` at the top of the file: `{x}` is defined in `{file}`, in this folder", "请在文件开头加上 `use {s}`：`{x}` 定义在这个文件夹的 `{file}` 中"),
        ("a name of this loop only", "只属于这个循环的名字"),
        (
            r#"to keep the last `{name}`, give another name a first value before the loop, like `last_{name} = {first}`,
then write `last_{name} = {name}` in the loop"#,
            r#"要保留最后一个 `{name}`，请在循环之前给另一个名字一个初始值，例如 `last_{name} = {first}`，
然后在循环里写 `last_{name} = {name}`"#,
        ),
        (
            r#"after the block, `{s}` is the built-in function again. To keep a value, give another name a first value before the block, like
  my_{s} = ..."#,
            r#"在代码块之后，`{s}` 又是内置函数了。要保留一个值，请在代码块之前给另一个名字一个初始值，例如
  my_{s} = ..."#,
        ),
        (
            r#"`{s}` is a built-in function: first give a value to a name of your own, like
  my_{s} = {first}"#,
            r#"`{s}` 是内置函数：请先给你自己的一个名字一个初始值，例如
  my_{s} = {first}"#,
        ),
        ("here, it gets a value of type {}", "这里给它的是 {} 类型的值"),
        ("{low}_value", "{low}_value"),
        ("`{shown}` cannot name a value: it starts with a capital letter", "`{shown}` 不能作为值的名字：它以大写字母开头"),
        ("a capital letter", "大写字母"),
        ("a name for a value starts with a small letter: `{low} = {value}` (capitals are for types and their cases)", "值的名字以小写字母开头：`{low} = {value}`（大写字母用于类型和构造器）"),
        ("did you mean `{best}`? (capital and small letters are different)", "你是想写 `{best}` 吗？（大写和小写字母是不同的）"),
        ("if it is a text, write it between quotes: `\"{name}\"`", "如果它是文本，请写在引号里：`\"{name}\"`"),
        // crates/rythme-base/src/diagnostic.rs
        ("error", "错误"),
        ("warning", "警告"),
        ("help", "帮助"),
        ("note", "说明"),
        ("call trace (most recent first):", "调用栈（最近的在前）："),
        ("an anonymous function", "一个匿名函数"),
        ("in", "在"),
        ("called at", "中，调用位置"),
        ("and {} more calls", "还有 {} 次调用"),
        ("more about this error: `rythme explain {}`", "关于这个错误的更多信息：`rythme explain {}`"),
        // src/doc.rs
        ("`{a}` needs a file name, like `rythme doc geometry.ry --out geometry.html`", "`{a}` 需要一个文件名，例如 `rythme doc geometry.ry --out geometry.html`"),
        ("unknown option `{o}` for `rythme doc`", "`rythme doc` 的未知选项 `{o}`"),
        (
            r#"
did you mean `{best}`?"#,
            r#"
你是想写 `{best}` 吗？"#,
        ),
        (
            r#"
see `rythme help doc`"#,
            r#"
请参阅 `rythme help doc`"#,
        ),
        (
            r#"which files? Example: rythme doc geometry.ry
  a folder documents all its .ry files: rythme doc .
  --html writes one HTML page instead of Markdown
  --out FILE writes to a file (a name ending with .html gives HTML)
see `rythme help doc`"#,
            r#"哪些文件？例如：rythme doc geometry.ry
  对文件夹会为其中所有 .ry 文件生成文档：rythme doc .
  --html 生成一个 HTML 页面，而不是 Markdown
  --out FILE 写入一个文件（以 .html 结尾的名字会生成 HTML）
请参阅 `rythme help doc`"#,
        ),
        ("no .ry file in `{target}`", "`{target}` 中没有 .ry 文件"),
        ("Documentation of {one}", "{one} 的文档"),
        ("Documentation", "文档"),
        ("written: {file}", "已写入：{file}"),
        ("cannot write the file `{file}`: {e}", "无法写入文件 `{file}`：{e}"),
        ("Types", "类型"),
        ("Functions", "函数"),
        ("Values", "值"),
        ("Tests", "测试"),
        ("Uses", "使用"),
        ("Contents", "目录"),
        ("Built-in functions mentioned", "提到的内置函数"),
        ("Example", "示例"),
        ("Nothing public to document.", "没有可以生成文档的公开内容。"),
        ("Documentation written by `rythme doc`", "由 `rythme doc` 生成的文档"),
        ("Example:", "示例："),
        (" as {open}{n}{close}", " （名为 {open}{n}{close}）"),
        (": ", ": "),
        // src/driver.rs
        ("`{shown}` is a folder, not a file", "`{shown}` 是文件夹，不是文件"),
        ("give a file inside it, like {}", "请指定其中的一个文件，例如 {}"),
        ("file `{shown}` not found", "找不到文件 `{shown}`"),
        ("no permission to read the file `{shown}`", "没有读取文件 `{shown}` 的权限"),
        ("cannot read the file `{shown}`: {e}", "无法读取文件 `{shown}`：{e}"),
        ("the file `{shown}` is not text in the UTF-8 encoding (unexpected byte on line {line})", "文件 `{shown}` 不是 UTF-8 编码的文本（第 {line} 行有意外的字节）"),
        ("it looks like it was saved in UTF-16", "它看起来是用 UTF-16 保存的"),
        ("save it again with the UTF-8 encoding (most editors have it in \"Save as\" or in the status bar)", "请用 UTF-8 编码重新保存（大多数编辑器在“另存为”或状态栏里都有这个选项）"),
        ("(`{name}` now has {n} definitions, tried in order; :reset to start again)", "（`{name}` 现在有 {n} 个定义，按顺序尝试；输入 :reset 可以重新开始）"),
        ("file `{p}` not found", "找不到文件 `{p}`"),
        ("looked for: {}", "查找过：{}"),
        ("the Rythme files there are: {}{more}", "那里的 Rythme 文件有：{}{more}"),
        ("the path is relative to the folder of the file that contains `use`", "路径是相对于包含 `use` 的文件所在的文件夹"),
        ("`{p}` uses itself", "`{p}` 使用了它自己"),
        ("`{last}` and `{first}` use each other", "`{last}` 和 `{first}` 互相使用"),
        ("the circle: {}", "循环：{}"),
        ("files cannot use each other: move what both need into a third file, used by both", "文件不能互相使用：把两者都需要的内容移到第三个文件中，让两者都使用它"),
        ("the name `{n}` is given to two files: `{first}` and `{second}`", "名字 `{n}` 被同时给了两个文件：`{first}` 和 `{second}`"),
        ("give this one another name: `use ... as other_name`", "给这个文件换个名字：`use ... as other_name`"),
        ("`{s}` is defined by two used files: `{first}` and `{second}`", "`{s}` 在两个被使用的文件中都有定义：`{first}` 和 `{second}`"),
        ("use the files with their names, without quotes, and write which one you mean: `use geometry`, then `geometry.{s}`", "用名字（不带引号）使用这些文件，并写明你指的是哪一个：`use geometry`，然后 `geometry.{s}`"),
        ("(read again after a change: {files})", "（修改后已重新读取：{files}）"),
        ("(the old version is kept: {files})", "（保留旧版本：{files}）"),
        ("this file is elsewhere: write `{right}`", "这个文件在别的地方：请写 `{right}`"),
        // src/exercise.rs
        ("which exercise? Example: rythme exercise start 1   (`rythme exercise list` shows them all)", "哪个练习？例如：rythme exercise start 1   （`rythme exercise list` 会列出全部练习）"),
        ("which file? Example: rythme exercise check 01-values.ry", "哪个文件？例如：rythme exercise check 01-values.ry"),
        ("unknown action `{other}` for `rythme exercise`", "`rythme exercise` 的未知操作 `{other}`"),
        (
            r#"
did you mean `rythme exercise {best}`?"#,
            r#"
你是想写 `rythme exercise {best}` 吗？"#,
        ),
        (
            r#"
the actions are: list, start NAME, check FILE (see `rythme help exercises`)"#,
            r#"
可用的操作有：list、start NAME、check FILE（参见 `rythme help exercises`）"#,
        ),
        ("{} exercises for a first course, from the first values to tests, from ★☆☆ (easy) to ★★★.", "适合入门课程的 {} 个练习，从最初的值到测试，难度从 ★☆☆（简单）到 ★★★。"),
        (
            r#"Start one:       rythme exercise start 1
Check your work: rythme exercise check {}.ry"#,
            r#"开始一个练习：rythme exercise start 1
检查你的作业：rythme exercise check {}.ry"#,
        ),
        ("there is no exercise `{name}`", "没有练习 `{name}`"),
        (
            r#"
the exercises are numbered from 1 to {}: `rythme exercise list` shows them"#,
            r#"
练习的编号是 1 到 {}：`rythme exercise list` 会列出它们"#,
        ),
        ("`{file}` already exists here: open it to continue, or rename it to start again", "`{file}` 在这里已经存在：打开它继续做，或者把它改名后重新开始"),
        ("cannot write `{file}`: {error}", "无法写入 `{file}`：{error}"),
        (
            r#"Created {file}: exercise {} · {title}  {level}

Open it, read the statement and the hints at the top, and replace each
`fail("to do")` with your code. Then check your work:

  rythme exercise check {file}"#,
            r#"已创建 {file}：练习 {} · {title}  {level}

打开它，阅读顶部的题目和提示，然后把每个
`fail("待完成")` 替换成你的代码。之后检查你的作业：

  rythme exercise check {file}"#,
        ),
        ("file `{name}` not found", "找不到文件 `{name}`"),
        (
            r#"
to start this exercise: rythme exercise start {}"#,
            r#"
要开始这个练习：rythme exercise start {}"#,
        ),
        (
            r#"✗ The file has errors, so its tests could not run.
  Fix the first error above, then check again."#,
            r#"✗ 文件有错误，所以它的测试无法运行。
  请先修正上面的第一个错误，然后再检查一次。"#,
        ),
        ("✗ This file has no tests. An exercise comes with its tests: is it the right file?", "✗ 这个文件没有测试。练习都带有自己的测试：这是正确的文件吗？"),
        ("✓ Well done: all {total} tests pass!", "✓ 做得好：全部 {total} 个测试都通过了！"),
        (
            r#"  Next exercise: {title}  {level}
    rythme exercise start {}"#,
            r#"  下一个练习：{title}  {level}
    rythme exercise start {}"#,
        ),
        ("  That was the last exercise: you have finished them all. Congratulations!", "  这是最后一个练习：你已经全部完成了。恭喜！"),
        ("✗ All {total} tests pass, but...", "✗ 全部 {total} 个测试都通过了，但是……"),
        ("✗ {passed} of {total} tests pass. Keep going!", "✗ {total} 个测试中通过了 {passed} 个。继续加油！"),
        (
            r#"  - The tests of the exercise were changed: the exercise is solved when its own tests
    pass. `rythme exercise start {number}` gives a fresh copy (rename your file first)."#,
            r#"  - 练习的测试被修改过：只有练习自带的测试通过，练习才算完成。
    `rythme exercise start {number}` 会给你一份新的副本（请先把你的文件改名）。"#,
        ),
        ("  - Some functions are still to do: replace each `fail(\"to do\")` with your code.", "  - 还有一些函数没有完成：把每个 `fail(\"待完成\")` 替换成你的代码。"),
        (
            r#"  - Start with the first failure above: compare what you got with what was expected.
  - Stuck? Read the hints at the top of the file, or `rythme help NAME` for a function."#,
            r#"  - 从上面的第一个失败开始：比较你得到的结果和期望的结果。
  - 卡住了？阅读文件顶部的提示，或者用 `rythme help NAME` 查看某个函数。"#,
        ),
        // crates/rythme-syntax/src/format.rs
        ("`{name}` could not be formatted safely, so it was left as it is", "无法安全地格式化 `{name}`，所以保持原样"),
        ("this is a bug in Rythme, not in your program: please report it, with the file, at https://github.com/maxlestage/Rythme/issues", "这是 Rythme 的缺陷，不是你的程序的问题：请把问题连同文件一起报告到 https://github.com/maxlestage/Rythme/issues"),
        ("unknown option `{o}` for `rythme fmt`", "`rythme fmt` 的未知选项 `{o}`"),
        (
            r#"
see `rythme help fmt`"#,
            r#"
请参阅 `rythme help fmt`"#,
        ),
        (
            r#"which files? Example: rythme fmt hello.ry
  a folder formats all its .ry files: rythme fmt .
  - reads the code from the standard input
  --check only checks, for continuous integration
see `rythme help fmt`"#,
            r#"哪些文件？例如：rythme fmt hello.ry
  对文件夹会格式化其中所有 .ry 文件：rythme fmt .
  - 从标准输入读取代码
  --check 只检查，用于持续集成
请参阅 `rythme help fmt`"#,
        ),
        ("needs formatting: {shown}", "需要格式化：{shown}"),
        ("cannot write the file `{shown}`: {e}", "无法写入文件 `{shown}`：{e}"),
        ("formatted: {shown}", "已格式化：{shown}"),
        ("needs formatting: <stdin>", "需要格式化：<stdin>"),
        ("{changed} file(s) formatted, {unchanged} already formatted", "格式化了 {changed} 个文件，{unchanged} 个已经是规范格式"),
        ("✓ {unchanged} file(s) already formatted", "✓ {unchanged} 个文件已经是规范格式"),
        ("✗ {changed} file(s) to format, {unchanged} already formatted; `rythme fmt` (without --check) formats them", "✗ {changed} 个文件需要格式化，{unchanged} 个已经是规范格式；`rythme fmt`（不带 --check）会格式化它们"),
        ("✗ {errors} file(s) left as they are because of errors", "✗ {errors} 个文件因为有错误而保持原样"),
        ("file or folder `{shown}` not found", "找不到文件或文件夹 `{shown}`"),
        ("did you mean `{}`?", "你是想写 `{}` 吗？"),
        // crates/rythme-vm/src/help.rs
        (
            r#"Rythme {v} — help

Commands
  rythme                    interactive mode (try code line by line)
  rythme file.ry            run a program
  rythme run --seed 42 f.ry run it with the same draws of random every time
  rythme check file.ry      find problems without running the program
  rythme verify file.ry     say which promises are proved (rythme help promises)
  rythme fix file.ry        apply the safe fixes of those problems (--dry-run: only show them)
  rythme test file.ry       run the tests of a file (or of a folder)
  rythme fmt file.ry        give the code its official layout (--check: only check)
  rythme doc file.ry        write its documentation, in Markdown (--html: a web page)
  rythme steps file.ry      show the calculation step by step (fib(3) → fib(2) + fib(1) → ...)
  rythme debug file.ry      pause the program where you want and look at its values
  rythme profile file.ry    show where the program spends its time
  rythme bench a.ry b.ry    say how long programs take, and which one is faster
  rythme exercise           exercises checked automatically (list, start, check)
  rythme new NAME           create a project (rythme.toml, src/, tests/)
  rythme install            download the dependencies of the project
  rythme add NAME           add a package of the registry to the project (rythme search WORDS finds them)
  rythme learn              guided tour of the language, step by step
  rythme help TOPIC         help on a topic or a function
  rythme explain E003       explain an error code
  rythme help llms          the whole language in one text, for AI assistants
  rythme -e "code"          run a piece of code
  rythme lsp                language server, for editors (VS Code, Neovim...)
  rythme mcp                server for AI assistants (Model Context Protocol)
  option --lang CODE        language of the messages: en, fr, es, de, pt, zh, it, ja (or RYTHME_LANG)

Topics (rythme help TOPIC)
  start       the language in one minute
  essentials  the notions and the functions most programs need
  syntax      the whole syntax on one page
  functions   functions, |>, recursion
  lists       lists and their functions
  text        texts
  records     records {{name: value}}
  dicts       dictionaries and sets: dict(...), set(...)
  types       your own types, and types written in the code
  promises    what a function needs and gives, checked: requires, ensures
  match       choosing according to the shape of a value
  errors      Option, Result and ?
  functional  loops (for, while), and the functions that replace them
  tests       writing and running tests
  exercises   exercises to learn, with their tests
  modules     using several files
  system      files, folders, paths, options, input, exit codes
  projects    projects and packages: rythme new, rythme.toml, rythme install
  packages    the registry of packages: rythme search, add, publish, login
  dates       dates and times: now(), today(), calendar, ISO 8601
  regex       searching, cutting and replacing with regular expressions
  csv         the tables of spreadsheets: csv_parse, csv_records, csv_format
  random      chance, and the same draws again with a seed
  ml          machine learning and AI: vectors, statistics, slopes, charts, HTTP
  server      a small web server: serve(port handler)
  terminal    colors, the cursor, keys one at a time: menus and games
  repl        the interactive mode
  fmt         the official layout of the code (rythme fmt)
  doc         documentation from the ## comments (rythme doc)
  steps       the calculation shown step by step (rythme steps)
  debug       the debugger: breakpoints, line by line, values (rythme debug)
  profile     where a program spends its time (rythme profile)
  bench       how long programs take, compared (rythme bench)
  editors     Rythme in your editor (VS Code, Neovim, Helix...)
  python      coming from Python: what changes, side by side
  ruby        coming from Ruby: blocks, symbols, method chains
  javascript  coming from JavaScript: its standard library in Rythme
  rebol       coming from REBOL: a few words, read and write, probe
  builtins    every built-in function

A specific function: rythme help map
"#,
            r#"Rythme {v} — 帮助

命令
  rythme                    交互模式（逐行试验代码）
  rythme file.ry            运行程序
  rythme run --seed 42 f.ry 每次都用相同的 random 抽取结果运行它
  rythme check file.ry      不运行程序，找出问题
  rythme verify 文件.ry     说明哪些承诺已被证明（rythme help promises）
  rythme fix file.ry        应用这些问题的安全修正（--dry-run：只显示）
  rythme test file.ry       运行一个文件（或一个文件夹）的测试
  rythme fmt file.ry        把代码整理成官方格式（--check：只检查）
  rythme doc file.ry        生成它的文档，Markdown 格式（--html：网页）
  rythme steps file.ry      一步一步显示计算过程（fib(3) → fib(2) + fib(1) → ...）
  rythme debug file.ry      在你想要的地方暂停程序，查看它的值
  rythme profile file.ry    显示程序的时间花在哪里
  rythme bench a.ry b.ry    显示程序用时，并指出哪个更快
  rythme exercise           自动检查的练习（list、start、check）
  rythme new NAME           创建项目（rythme.toml、src/、tests/）
  rythme install            下载项目的依赖
  rythme add NAME           把注册表中的包加入项目（rythme search 关键词 查找包）
  rythme learn              一步一步的语言导览
  rythme help TOPIC         某个主题或函数的帮助
  rythme explain E003       解释错误代码
  rythme help llms          整个语言写在一个文本里，供 AI 助手阅读
  rythme -e "code"          运行一段代码
  rythme lsp                语言服务器，供编辑器使用（VS Code、Neovim……）
  rythme mcp                供 AI 助手使用的服务器（Model Context Protocol）
  选项 --lang CODE          消息的语言：en、fr、es、de、pt、zh、it、ja（或 RYTHME_LANG）

主题（rythme help TOPIC）
  start       一分钟了解这门语言
  essentials  大多数程序需要的概念和函数
  syntax      一页纸看完全部语法
  functions   函数、|>、递归
  lists       列表及其函数
  text        文本
  records     记录 {{name: value}}
  dicts       字典和集合：dict(...)、set(...)
  types       你自己的类型，以及写在代码中的类型
  promises    函数需要什么、给出什么，并加以检查：requires、ensures
  match       根据值的形状进行选择
  errors      Option、Result 和 ?
  functional  循环（for、while），以及可以代替它们的函数
  tests       编写和运行测试
  exercises   用来学习的练习，带有测试
  modules     使用多个文件
  system      文件、文件夹、路径、选项、输入、退出码
  projects    项目和包：rythme new、rythme.toml、rythme install
  packages    包注册表：rythme search、add、publish、login
  dates       日期和时间：now()、today()、日历、ISO 8601
  regex       用正则表达式搜索、切分和替换
  csv         电子表格中的表格：csv_parse、csv_records、csv_format
  random      随机，以及用种子再次得到相同的抽取结果
  ml          机器学习与人工智能：向量、统计、斜率、图表、HTTP
  server      一个小型 Web 服务器：serve(port handler)
  terminal    颜色、光标、逐个读取按键：菜单和游戏
  repl        交互模式
  fmt         代码的官方格式（rythme fmt）
  doc         根据 ## 注释生成文档（rythme doc）
  steps       一步一步显示计算过程（rythme steps）
  debug       调试器：断点、逐行执行、查看值（rythme debug）
  profile     程序的时间花在哪里（rythme profile）
  bench       程序用时的比较（rythme bench）
  editors     在你的编辑器中使用 Rythme（VS Code、Neovim、Helix……）
  python      从 Python 转过来：有哪些不同，逐项对照
  ruby        从 Ruby 转过来：代码块、符号、方法链
  javascript  从 JavaScript 转过来：它的标准库在 Rythme 中的写法
  rebol       从 REBOL 转过来：几个单词，read 和 write，probe
  builtins    所有内置函数

查看某个函数：rythme help map
"#,
        ),
        (
            r#"pi
  The number π = 3.141592653589793."#,
            r#"pi
  圆周率 π = 3.141592653589793。"#,
        ),
        ("The function:", "函数："),
        ("No help found for `{name}`.", "没有找到 `{name}` 的帮助。"),
        (
            r#"
Did you mean `{best}`?"#,
            r#"
你是想找 `{best}` 吗？"#,
        ),
        (
            r#"
See the list of topics with `rythme help`."#,
            r#"
用 `rythme help` 查看主题列表。"#,
        ),
        ("keyword", "关键字"),
        (
            r#"  More: rythme help {topic}
"#,
            r#"  更多：rythme help {topic}
"#,
        ),
        (
            r#"BUILT-IN FUNCTIONS
"#,
            r#"内置函数
"#,
        ),
        ("the number π", "圆周率 π"),
        ("build an Option or a Result", "构造 Option 或 Result"),
        (
            r#"
Details and example for one function: rythme help NAME (or help(NAME) in code)
Their names in Ruby, REBOL and JavaScript: rythme help ruby, rythme help rebol, rythme help javascript
"#,
            r#"
查看某个函数的详细说明和示例：rythme help NAME（或在代码中写 help(NAME)）
它们在 Ruby、REBOL 和 JavaScript 中的名字：rythme help ruby、rythme help rebol、rythme help javascript
"#,
        ),
        (
            r#"help(x) explains x: a function (help(map)), a topic (help("lists")), or a value (help([1 2])).
Topics: start, syntax, functions, lists, text, records, types, match, errors, functional, tests, modules, builtins."#,
            r#"help(x) 解释 x：一个函数（help(map)）、一个主题（help("lists")）或一个值（help([1 2])）。
主题：start、syntax、functions、lists、text、records、types、match、errors、functional、tests、modules、builtins。"#,
        ),
        (
            r#"  (no documentation: write `## description` on the line above `fn`)
"#,
            r#"  （没有文档：在 `fn` 的上一行写 `## 说明`）
"#,
        ),
        ("defined at", "定义于"),
        (
            r#"This is a value of type {ty}: {}
"#,
            r#"这是一个类型为 {ty} 的值：{}
"#,
        ),
        (
            r#"Useful functions: {}
"#,
            r#"有用的函数：{}
"#,
        ),
        (
            r#"Also: {also}
"#,
            r#"另见：{also}
"#,
        ),
        (
            r#"Use `match` to handle each variant of `{}`.
"#,
            r#"用 `match` 处理 `{}` 的每个变体。
"#,
        ),
        (
            r#"
`main` is a name like any other: a program runs its lines from top to bottom.
If you write a function `main`, call it on the last line: `main()`"#,
            r#"
`main` 和别的名字一样：程序从上到下运行每一行。
如果你写了函数 `main`，请在最后一行调用它：`main()`"#,
        ),
        (
            r#"
Functions with this word: {}"#,
            r#"
包含这个词的函数：{}"#,
        ),
        // crates/rythme-syntax/src/hints.rs
        ("inside a text, a quote is written `\\\"`: `{new}`", "在文本里，引号要写成 `\\\"`：`{new}`"),
        ("to put two texts together, write `+`: `{new}`", "要把两个文本连在一起，请写 `+`：`{new}`"),
        ("a power is written with `**`: `{base} ** {n}`", "乘方用 `**` 来写：`{base} ** {n}`"),
        ("a comment starts with `#`: `# {words}`", "注释以 `#` 开头：`# {words}`"),
        ("`//` is the whole division; a comment starts with `#`: `# {words}`", "`//` 是整数除法；注释以 `#` 开头：`# {words}`"),
        ("the sign that multiplies is `*`: `{product}`", "乘号是 `*`：`{product}`"),
        ("a regex is a text: write `{text}`, and give it to `matches`, `find_all` or `replace_all` (see `rythme help regex`)", "正则表达式是文本：请写 `{text}`，并把它交给 `matches`、`find_all` 或 `replace_all`（参见 `rythme help regex`）"),
        ("to choose how a value is written in a text, use a function: `{new}`", "要选择值在文本中的写法，请使用函数：`{new}`"),
        ("`print` puts a space between the values; to put something else, join them first: `print(join([{values}] \"{sep}\"))`", "`print` 会在值之间放一个空格；要放别的东西，请先把它们连接起来：`print(join([{values}] \"{sep}\"))`"),
        ("`print` already goes to the next line: write `print({values})`", "`print` 本来就会换行：请写 `print({values})`"),
        (
            r#"`print` always goes to the next line: build the whole line first, then print it:
  line = ""
  for i in 1..3 do line += {piece}
  print(line)"#,
            r#"`print` 总是会换行：请先拼出整行，再显示它：
  line = ""
  for i in 1..3 do line += {piece}
  print(line)"#,
        ),
        ("default", "default"),
        ("Rythme has no named arguments (`name: value`): give only the values, in order: `{call}`", "Rythme 没有命名参数（`名字: 值`）：请只按顺序给出值：`{call}`"),
        (
            r#"a function cannot change `{target}`: use a loop:
  for {x} in {list} do {target} {sign} {value}"#,
            r#"函数不能改变 `{target}`：请使用循环：
  for {x} in {list} do {target} {sign} {value}"#,
        ),
        ("write the value again after `{word}`: `{left} {word} {value} {right}`", "请在 `{word}` 后面再写一次这个值：`{left} {word} {value} {right}`"),
        ("a function is not written with `{sign}`", "函数不是用 `{sign}` 来写的"),
        ("write `{}`", "请写 `{}`"),
        (
            r#"write the function on several lines, up to `end`:
  fn({params})
    ...
  end"#,
            r#"请把函数写成多行，一直到 `end`：
  fn({params})
    ...
  end"#,
        ),
        ("to count, `update` also takes the value of a new key, here 1: `{dict} = update({dict} {key} 1 fn(n) = n + 1)`", "要计数，`update` 还可以接受新键的值，这里是 1：`{dict} = update({dict} {key} 1 fn(n) = n + 1)`"),
        ("`fold` takes the start before the function: `.{new}`", "`fold` 的初始值写在函数前面：`.{new}`"),
        ("write `.fold(0 {f})`: the value to start from (here `0`) comes before the function", "请写 `.fold(0 {f})`：初始值（这里是 `0`）写在函数前面"),
        // crates/rythme-vm/src/interp.rs
        ("record", "record"),
        ("`:{field}` is a symbol, not a text: write `{r}.{field}` or `{r}[\"{field}\"]`, or `get({r} \"{field}\")` to receive an Option", "`:{field}` 是符号，不是文本：请写 `{r}.{field}` 或 `{r}[\"{field}\"]`，或用 `get({r} \"{field}\")` 得到 Option"),
        ("the dict has the key {shown}, which is not the same key as {key}: write `[{shown}]`", "这个字典有键 {shown}，它和 {key} 不是同一个键：请写 `[{shown}]`"),
        ("this list would be too large (more than {MAX_LIST} elements)", "这个列表会太大（超过 {MAX_LIST} 个元素）"),
        ("this text would be too large (more than {mb} MB)", "这个文本会太大（超过 {mb} MB）"),
        ("does it grow in a function that calls itself? Check that the function always reaches a case where it stops", "它是不是在一个调用自身的函数里不断增长？请检查函数是否总能到达停止的情况"),
        ("no function named `{}`", "没有名为 `{}` 的函数"),
        ("`value.{0}(...)` calls `{0}(value ...)`", "`value.{0}(...)` 会调用 `{0}(value ...)`"),
        ("`{name}` is not defined yet", "`{name}` 还没有定义"),
        ("the file runs from top to bottom: move this definition above the line that uses it (directly or through a function)", "文件是从上到下运行的：请把这个定义移到使用它的那一行（直接使用或通过函数使用）的上面"),
        ("`{ctor}` has no field `{name}`", "`{ctor}` 没有字段 `{name}`"),
        ("`{ctor}` has no fields", "`{ctor}` 没有字段"),
        ("the fields of `{ctor}` are: {}", "`{ctor}` 的字段有：{}"),
        ("a value of type `{}` may be another variant: use `match` to handle each case", "类型为 `{}` 的值可能是另一个变体：请用 `match` 处理每种情况"),
        ("too many nested calls ({depth} calls in progress)", "嵌套调用太多（正在进行 {depth} 层调用）"),
        ("this call goes too deep", "这个调用太深了"),
        (
            r#"a recursive function that never stops? Check that it always reaches a base case.
Otherwise, use a loop, which has no limit:
  total = 0
  for x in xs do total += x
or make the recursive call the last thing the function does, with an accumulator:
  fn add([] acc) = acc
  fn add([x ..rest] acc) = add(rest acc + x)"#,
            r#"是不是一个永不停止的递归函数？请检查它是否总能到达基本情况。
否则，请使用没有上限的循环：
  total = 0
  for x in xs do total += x
或者让递归调用成为函数做的最后一件事，并使用累加器：
  fn add([] acc) = acc
  fn add([x ..rest] acc) = add(rest acc + x)"#,
        ),
        ("`{s}` has no value yet", "`{s}` 还没有值"),
        ("give it a first value before this line, for example:\n  {s} = {first}", "请在这一行之前先给它一个值，例如：\n  {s} = {first}"),
        ("a branch of this `if` gives a value to a name, but the value of the `if` is used", "这个 `if` 的一个分支给名字赋值，但 `if` 的值被使用了"),
        ("write a value here", "请在这里写一个值"),
        ("the value of this `if` is used", "这个 `if` 的值被使用了"),
        ("give the value of the `if` to the name:\n  x = if ready then 1 else 2\nor write the `if` alone on its line:\n  if ready then x = 1 else x = 2", "把 `if` 的值赋给名字：\n  x = if ready then 1 else 2\n或者让 `if` 单独占一行：\n  if ready then x = 1 else x = 2"),
        ("`{name}` is a name of another file, which only that file changes: give the new value to a name of this file:\n  {name} = {new}", "`{name}` 是另一个文件中的名字，只有那个文件能改变它：请把新值赋给本文件中的名字：\n  {name} = {new}"),
        ("on this line, `{s}` is already the new name, which has no value yet", "在这一行，`{s}` 已经是新的名字，它还没有值"),
        ("choose another name, so that `{s}` keeps its meaning, like\n  my_{s} = ...", "请换一个名字，让 `{s}` 保持原来的含义，例如\n  my_{s} = ..."),
        ("`{s}` is a new name of this block, which ends without using it", "`{s}` 是这个代码块的新名字，但代码块结束时并没有用到它"),
        ("a name of this block only", "只属于这个代码块的名字"),
        ("a name given for the first time in a block is gone after it. To keep it, give it a first value before the block:\n  {s} = ...", "在代码块中第一次给出的名字，在代码块之后就不存在了。要保留它，请在代码块之前先给它一个值：\n  {s} = ..."),
        ("if you meant `{best}`, write that name instead", "如果你想写的是 `{best}`，请改用这个名字"),
        ("the result of an `async fn` has too many values inside each other", "`async fn` 的结果嵌套层数过多"),
        ("in `rythme test` and `rythme steps`, the loops and branches that use `input`, files... do not run: a name may miss the value they give it", "在 `rythme test` 和 `rythme steps` 中，使用 `input`、文件等的循环和分支不会运行：某个名字可能缺少它们给出的值"),
        ("the program was stopped: this loop goes on for longer than allowed for this run", "程序被停止了：这个循环的运行时间超过了这次运行允许的上限"),
        ("does something change in the loop, so that it ends? `while` repeats as long as its condition is true", "循环中有什么在变化，让它能结束吗？只要条件为真，`while` 就会一直重复"),
        ("name of the `for` loop", "`for` 循环的名字"),
        ("the program was stopped: it made more calls than allowed for this run", "程序被停止了：它的调用次数超过了这次运行允许的上限"),
        ("does it call itself, or repeat a `while`, forever? Check that it always reaches an end", "它是不是在无限地调用自己，或者有一个永不结束的 `while`？请检查它是否总能到达终点"),
        ("{} is not a function", "{} 不是函数"),
        ("`{0}` is a value, not a function: write `{0}` without parentheses", "`{0}` 是一个值，不是函数：写 `{0}` 时不要加括号"),
        ("`..` expects {what} here, but got {}", "`..` 在这里需要{what}，但得到的是 {}"),
        ("division by zero", "除以零"),
        (
            r#"check the divisor first: `if b == 0 then ... else a / b`,
or return a Result: `if b == 0 then Err("division by zero") else Ok(a / b)`"#,
            r#"请先检查除数：`if b == 0 then ... else a / b`，
或者返回一个 Result：`if b == 0 then Err("division by zero") else Ok(a / b)`"#,
        ),
        ("`0 ** -n` is `1 / 0 ** n`", "`0 ** -n` 等于 `1 / 0 ** n`"),
        ("{min} argument{s}", "{min} 个参数"),
        ("at least {min} argument{s}", "至少 {min} 个参数"),
        ("{min} to {max} arguments", "{min} 到 {max} 个参数"),
        ("{got} {verb}", "{got}"),
        ("`{name}` takes {expected}, but {given}", "`{name}` 需要 {expected}，但收到了 {given} 个"),
        ("{got} argument(s) here", "这里有 {got} 个参数"),
        ("usage: `{sig}`", "用法：`{sig}`"),
        ("cannot use `{sym}` with {lt} and {rt}", "不能对 {lt} 和 {rt} 使用 `{sym}`"),
        ("`nan` (not a number) cannot be compared", "`nan`（不是数字）不能比较"),
        ("a negative number ({}) to a fractional power ({}) has no value among real numbers", "负数（{}）的分数次幂（{}）在实数范围内没有值"),
        ("use `abs(x) ** p` for the power of its absolute value", "如果要计算它的绝对值的幂，请使用 `abs(x) ** p`"),
        ("this range is too large ({} elements)", "这个范围太大了（{} 个元素）"),
        ("ranges are lists: keep them under {MAX_RANGE} elements", "范围就是列表：请让它少于 {MAX_RANGE} 个元素"),
        ("a range needs whole numbers, but got {} and {}", "范围需要整数，但得到的是 {} 和 {}"),
        ("index {n} is out of range: {what}", "索引 {n} 超出范围：{what}"),
        ("valid indices go from 0 to {} (or -1 for the last element)", "有效索引是 0 到 {}（或者用 -1 表示最后一个元素）"),
        ("to get an Option instead of an error, use `get(x {n})`", "如果想得到 Option 而不是错误，请使用 `get(x {n})`"),
        ("the text is empty", "文本是空的"),
        ("the text has {len} character(s)", "文本有 {len} 个字符"),
        ("the list has {} element(s)", "列表有 {} 个元素"),
        ("this dict has no key {}", "这个字典没有键 {}"),
        ("use `get(dict key)` to receive an Option instead, or `contains(dict key)` to check first", "如果想得到 Option，请使用 `get(dict key)`；或者先用 `contains(dict key)` 检查"),
        ("to add an element to a list: `{name} = push({name} {x})`", "要给列表添加一个元素：`{name} = push({name} {x})`"),
        // crates/rythme-vm/src/kinds.rs
        ("write the whole comparison again: `{new}`", "请把整个比较再写一遍：`{new}`"),
        ("a Result is `Ok(value)` or `Err(why)`: `unwrap_or({x} {or})` takes the value, or `{or}` after a failure (`match` handles both cases)", "Result 是 `Ok(值)` 或 `Err(原因)`：`unwrap_or({x} {or})` 取出里面的值，失败时则用 `{or}`（`match` 可以处理两种情况）"),
        ("an Option is `Some(value)` or `None`: `unwrap_or({x} {or})` takes the value, or `{or}` if there is none (`match` handles both cases)", "Option 是 `Some(值)` 或 `None`：`unwrap_or({x} {or})` 取出里面的值，没有值时则用 `{or}`（`match` 可以处理两种情况）"),
        (
            r#"a Result is `Ok(text)` or `Err(why)`; for each line of the text (no line after a failure):
  for line in lines(unwrap_or({x} "")) do ... end"#,
            r#"Result 是 `Ok(文本)` 或 `Err(原因)`；要处理文本的每一行（失败时一行也没有）：
  for line in lines(unwrap_or({x} "")) do ... end"#,
        ),
        ("`{xs}[{i}]` gives the element itself (an error if there is none)", "`{xs}[{i}]` 直接给出这个元素（如果没有就会出错）"),
        ("between two dates, use `{f}`: `{f}({b} {a})`", "两个日期之间请用 `{f}`：`{f}({b} {a})`"),
        ("to compare two dates: `{f}({b} {a}) {sym} 0`", "要比较两个日期：`{f}({b} {a}) {sym} 0`"),
        ("`/` always gives a Float: `{text}` divides in whole numbers", "`/` 总是给出 Float：`{text}` 做整数除法"),
        ("`/` always gives a Float: for a whole number, divide with `//`, like `(a + b) // 2`, or cut the decimals: `int({x})`", "`/` 总是给出 Float：要得到整数，请用 `//` 来除，例如 `(a + b) // 2`，或者截掉小数部分：`int({x})`"),
        ("if `{i}` comes from a range: it includes its end, so write `0..len({xs}) - 1`", "如果 `{i}` 来自一个范围：范围包括它的终点，所以请写 `0..len({xs}) - 1`"),
        ("write the whole comparison again: `{whole} {word} {a} {cmp} {r}`", "请把整个比较再写一遍：`{whole} {word} {a} {cmp} {r}`"),
        ("a value of type `{ty}` is not a record: build it again, with its constructor: `{call}`", "类型为 `{ty}` 的值不是记录：请用它的构造器重新创建一个：`{call}`"),
        ("a date is a record, without an order: give a text instead, with `format_date(date)`", "日期是记录，没有大小顺序：请改为给出文本，用 `format_date(date)`"),
        ("for dates: `{key}(list format_date)`", "对于日期：`{key}(list format_date)`"),
        ("records have no order: choose a field, like `{key}(list fn(x) = x.{field})`", "记录没有大小顺序：请选择一个字段，例如 `{key}(list fn(x) = x.{field})`"),
        ("dict", "dict"),
        ("key", "key"),
        ("with a default value: `unwrap_or(get({d} {key}) {or})`", "使用默认值：`unwrap_or(get({d} {key}) {or})`"),
        ("to choose what to sort by, give a function of one element: `{by}({xs} fn({param}) = {key})`", "要选择按什么排序，请给出一个接受一个元素的函数：`{by}({xs} fn({param}) = {key})`"),
        ("for keys that are data, use a dict: start with `dict()`, not `{{}}` (an empty record), or write `for key value in dict(record) do`", "如果键本身就是数据，请使用字典：从 `dict()` 开始，而不是 `{{}}`（空记录），或者写 `for key value in dict(record) do`"),
        ("decimal numbers are written with a point: `{point}`; to accept a comma too: `{f}(replace(t \",\" \".\"))`", "小数用点号书写：`{point}`；如果也要接受逗号：`{f}(replace(t \",\" \".\"))`"),
        // src/learn.rs
        ("Show something", "显示内容"),
        ("`print` shows a value. A text goes between quotes.", "`print` 显示一个值。文本要写在引号里。"),
        ("show your first name", "显示你的名字"),
        ("Calculate", "计算"),
        ("The signs are `+`, `-`, `*` (times) and `/` (divided by).", "运算符号有 `+`、`-`、`*`（乘）和 `/`（除以）。"),
        ("show 12 times 12", "显示 12 乘 12"),
        ("Give a name", "起名字"),
        ("`=` gives a name to a value. The name is then used in its place.", "`=` 给一个值起名字。之后就可以用这个名字代替它。"),
        ("show 3 times `price`", "显示 `price` 的 3 倍"),
        ("Change a value", "改变一个值"),
        ("`=` again gives the name a new value. `+=` adds to it, `-=` takes away from it.", "再用一次 `=`，名字就得到一个新值。`+=` 给它加上一些，`-=` 从它减去一些。"),
        ("take 1 away from `lives`, then show it", "从 `lives` 中减去 1，然后显示它"),
        ("Join texts", "连接文本"),
        ("`+` joins a text with another text or a number. Inside a text, braces insert a value.", "`+` 把一段文本和另一段文本或一个数连接起来。在文本里，花括号可以插入一个值。"),
        ("with `name`, show `Hello Ada!`", "用 `name` 显示 `Hello Ada!`"),
        ("Choose", "选择"),
        ("`if` does something only when a condition is true, and `else` says what to do otherwise. On several lines, close it with `end`.", "`if` 只在条件为真时才做某件事，`else` 说明否则做什么。多行时用 `end` 结束。"),
        ("show `big` if `n` is greater than 5, and `small` otherwise", "如果 `n` 大于 5，就显示 `big`，否则显示 `small`"),
        ("Make a list", "创建列表"),
        ("A list goes between brackets, with spaces between its values. After a value, a dot gives it to a function.", "列表写在方括号里，值之间用空格隔开。 在一个值后面加一个点，就把它交给一个函数。"),
        ("show the sum of `marks` (the function is called `sum`)", "显示 `marks` 的总和（函数名是 `sum`）"),
        ("Repeat", "重复"),
        ("`for` does the same thing for each value of a list. `1..3` is the list `[1 2 3]`. On several lines, close it with `end`.", "`for` 对列表里的每个值做同样的事。`1..3` 就是列表 `[1 2 3]`。多行时用 `end` 结束。"),
        ("show the numbers from 1 to 5, one per line", "显示从 1 到 5 的数，每行一个"),
        ("Repeat while", "只要条件为真就重复"),
        ("`while` repeats as long as a condition is true. Something must change in the loop, or it never stops. `break` leaves the loop at once.", "`while` 只要条件为真就一直重复。 循环里必须有东西发生变化，否则它永远不会停止。`break` 会立刻离开循环。"),
        ("double `n` while it is less than 100, then show it", "只要 `n` 小于 100 就把它翻倍，然后显示它"),
        ("Write a function", "编写函数"),
        ("`fn` gives a name to a calculation, to use it again. Between its parentheses, `n = 2` is the value of `n` for the calls that leave it out.", "`fn` 给一个计算起名字，方便以后再用。括号里的 `n = 2` 是调用时省略 `n` 所用的值。"),
        ("write a function `triple`, and show `triple(7)`", "写一个函数 `triple`，然后显示 `triple(7)`"),
        ("Change a whole list", "改变整个列表"),
        ("`map` makes a new list by giving each value to a function; `filter` keeps some of the values.", "`map` 把每个值交给一个函数，做出一个新列表；`filter` 只保留其中一些值。"),
        ("show the list of `xs` with 10 added to each value", "显示列表 `xs`，其中每个值都加上 10"),
        ("Describe a thing", "描述一个事物"),
        ("A record holds values with a name. A dot reads one of them, or gives it a new value.", "记录里放着有名字的值。用一个点来读取其中一个，或者给它一个新值。"),
        ("add 5 to the score of `game`, then show it", "给 `game` 的分数加上 5，然后显示它"),
        ("When there is nothing", "什么都没有的时候"),
        ("The first value of an empty list does not exist: `first` gives `None`, or `Some(value)`. `unwrap_or` takes the value inside, or another one.", "空列表没有第一个值：`first` 给出 `None`，或者 `Some(值)`。`unwrap_or` 取出里面的值，没有时就用另一个值。"),
        ("show the first value of `xs`, or 0 if there is none", "显示 `xs` 的第一个值，如果没有就显示 0"),
        ("All together", "综合运用"),
        ("You know enough to write a real program.", "你学到的已经足够写一个真正的程序了。"),
        ("show the name of each person older than 30, one per line", "显示每个年龄大于 30 岁的人的名字，每行一个"),
        ("This is already written:", "这些已经写好了："),
        ("Your turn: {}.", "轮到你了：{}。"),
        ("Type your code, then [Enter]. [Enter] alone shows the answer, `q` stops: `rythme learn 5` starts again at lesson 5.", "输入你的代码，然后按 [Enter]。只按 [Enter] 会显示答案，输入 `q` 停止：`rythme learn 5` 从第 5 课重新开始。"),
        ("One answer:", "一个答案："),
        ("Well done!", "做得好！"),
        ("Nothing is shown: use `print(...)`. Try again.", "什么都没有显示：请用 `print(...)`。再试一次。"),
        ("Not yet: it should show `{wanted}`. Try again.", "还不对：应该显示 `{wanted}`。再试一次。"),
        ("Try again.", "再试一次。"),
        (
            r#"That is the whole base of Rythme. Now:
  write a program in a file, hello.ry, and run it: rythme hello.ry
  ask a question in it:                            name = input("Your name? ")
  ask for a number:                                age = int(input("Your age? "))
  try code line by line:                           rythme
  practice with exercises:                         rythme exercise list
  go further:                                      rythme help essentials"#,
            r#"这就是 Rythme 的全部基础。接下来：
  把程序写进文件 hello.ry，然后运行它：rythme hello.ry
  在程序里提一个问题：                 name = input("Your name? ")
  询问一个数：                         age = int(input("Your age? "))
  一行一行地试代码：                   rythme
  用练习来巩固：                       rythme exercise list
  继续深入：                           rythme help essentials"#,
        ),
        ("print(\"Hello\")            # Hello", "print(\"Hello\")            # Hello"),
        ("price = 5", "price = 5"),
        ("print(price * 3)", "print(price * 3)"),
        ("lives = 3", "lives = 3"),
        (
            r#"lives -= 1
print(lives)"#,
            r#"lives -= 1
print(lives)"#,
        ),
        (
            r#"age = 20
print("Age: " + age)       # Age: 20
print("Age: {age}")        # Age: 20
print("Total: {2 + 3}")    # Total: 5"#,
            r#"age = 20
print("Age: " + age)       # Age: 20
print("Age: {age}")        # Age: 20
print("Total: {2 + 3}")    # Total: 5"#,
        ),
        ("name = \"Ada\"", "name = \"Ada\""),
        ("Hello Ada!", "Hello Ada!"),
        ("print(\"Hello {name}!\")", "print(\"Hello {name}!\")"),
        (
            r#"age = 20
if age >= 18 then print("adult")     # adult

if age >= 65 then
  print("senior")
else
  print("not yet")                   # not yet
end"#,
            r#"age = 20
if age >= 18 then print("adult")     # adult

if age >= 65 then
  print("senior")
else
  print("not yet")                   # not yet
end"#,
        ),
        ("big", "big"),
        ("if n > 5 then print(\"big\") else print(\"small\")", "if n > 5 then print(\"big\") else print(\"small\")"),
        ("marks = [12 8 15]", "marks = [12 8 15]"),
        ("print(marks.sum)", "print(marks.sum)"),
        (
            r#"for x in [1 2] do print(x * 10)     # 10, then 20

total = 0
for x in [1 2 3] do
  total += x
end
print(total)                        # 6"#,
            r#"for x in [1 2] do print(x * 10)     # 10，然后 20

total = 0
for x in [1 2 3] do
  total += x
end
print(total)                        # 6"#,
        ),
        (
            r#"n = 3
while n > 0 do
  print(n)                # 3, then 2, then 1
  n -= 1
end

while true do
  n += 1
  if n * n > 50 then break
end
print(n)                  # 8"#,
            r#"n = 3
while n > 0 do
  print(n)                # 3，然后 2，然后 1
  n -= 1
end

while true do
  n += 1
  if n * n > 50 then break
end
print(n)                  # 8"#,
        ),
        (
            r#"ada = {name: "Ada" age: 36}
ada.age += 1
print(ada.age)            # 37"#,
            r#"ada = {name: "Ada" age: 36}
ada.age += 1
print(ada.age)            # 37"#,
        ),
        ("game = {lives: 3 score: 10}", "game = {lives: 3 score: 10}"),
        ("game.score += 5\nprint(game.score)", "game.score += 5\nprint(game.score)"),
        (
            r#"fn double(x) = x * 2
print(double(4))          # 8

fn times(x n = 2) = x * n
print(times(4))           # 8
print(times(4 10))        # 40"#,
            r#"fn double(x) = x * 2
print(double(4))          # 8

fn times(x n = 2) = x * n
print(times(4))           # 8
print(times(4 10))        # 40"#,
        ),
        (
            r#"people = [{name: "Ada" age: 36} {name: "Tom" age: 9}]
for p in people do
  if p.age < 18 then print(p.name)  # Tom
end"#,
            r#"people = [{name: "Ada" age: 36} {name: "Tom" age: 9}]
for p in people do
  if p.age < 18 then print(p.name)  # Tom
end"#,
        ),
        (r#"people = [{name: "Ada" age: 36} {name: "Tom" age: 9} {name: "Zoe" age: 41}]"#, r#"people = [{name: "Ada" age: 36} {name: "Tom" age: 9} {name: "Zoe" age: 41}]"#),
        (
            r#"Ada
Zoe"#,
            r#"Ada
Zoe"#,
        ),
        (
            r#"for p in people do
  if p.age > 30 then print(p.name)
end"#,
            r#"for p in people do
  if p.age > 30 then print(p.name)
end"#,
        ),
        ("(this is not finished: go on, or type [Enter] alone to try it as it is)", "（还没有写完：请继续，或者只按 [Enter] 就这样试一试）"),
        // crates/rythme-syntax/src/lexer.rs
        ("`...` is not an operator in Rythme", "`...` 不是 Rythme 的运算符"),
        ("write `1..10` for a range (10 included), or `[first ..rest]` in a list", "范围写作 `1..10`（包括 10），在列表中写作 `[first ..rest]`"),
        ("in a text, the braces of a regex are written `{shown}`: `{new}`", "在文本中，正则表达式的花括号写作 `{shown}`：`{new}`"),
        ("to add an element to a list, write `{new}`", "要向列表添加元素，请写 `{new}`"),
        (r#"a loop gives no value: to keep the value of each turn, add it to a list:
  {new}"#, r#"循环不给出值：要保留每一轮的值，请把它加入一个列表：
  {new}"#),
        (r#"a `for` gives no list; `map` gives the list of the results:
  {new}"#, r#"`for` 不给出列表；`map` 给出由各个结果组成的列表：
  {new}"#),
        ("for the symbol `:{name}`, write a comma before it: `{new}`", "如果指的是符号 `:{name}`，请在它前面写一个逗号：`{new}`"),
        ("`++` is not an operator in Rythme", "`++` 不是 Rythme 的运算符"),
        (
            r#"to add one, write `x += 1`;
to join two lists or two texts, use `+`: `[1] + [2]`"#,
            r#"要加一，请写 `x += 1`；
要连接两个列表或两个文本，请使用 `+`：`[1] + [2]`"#,
        ),
        ("unexpected character `&`", "意外的字符 `&`"),
        ("use `and` to combine two conditions", "用 `and` 连接两个条件"),
        ("this `{{` in a text is never closed", "文本中的这个 `{{` 一直没有闭合"),
        ("starts a value inserted in the text", "开始一个插入到文本中的值"),
        ("close it with `}}`, or write `\\{{` to get a literal brace: \"\\{{\"", "用 `}}` 闭合它，或者写 `\\{{` 表示花括号本身：\"\\{{\""),
        ("unexpected invisible character {code}", "意外的不可见字符 {code}"),
        ("this is a special space (often copied from a document or a web page): replace it with a normal space", "这是一个特殊的空格（通常是从文档或网页中复制来的）：请把它换成普通空格"),
        ("this character cannot be seen (it is often copied from a document or a web page): delete it", "这个字符看不见（通常是从文档或网页中复制来的）：请删除它"),
        ("unexpected character `{c}`", "意外的字符 `{c}`"),
        ("write `{s}` instead", "请改写为 `{s}`"),
        ("texts use double quotes: \"hello\"", "文本使用英文双引号：\"hello\""),
        ("use `**` for powers: `2 ** 10`", "幂运算用 `**`：`2 ** 10`"),
        ("use straight double quotes `\"` for texts", "文本请使用英文直双引号 `\"`"),
        ("to insert a value in a text, use braces: \"total: {{x}}\"", "要在文本中插入一个值，请使用花括号：\"total: {{x}}\""),
        ("invalid number `{text}`", "无效的数字 `{text}`"),
        ("hexadecimal numbers use the digits 0 to 9 and a to f, like `0xff`; binary numbers use 0 and 1, like `0b101`", "十六进制数使用数字 0 到 9 和字母 a 到 f，例如 `0xff`；二进制数使用 0 和 1，例如 `0b101`"),
        ("a name cannot start with a digit: `{}`", "名字不能以数字开头：`{}`"),
        ("to multiply, write it explicitly: `{num} * {word}`", "乘法要明确写出来：`{num} * {word}`"),
        ("texts are nested too deeply inside `{{...}}`", "`{{...}}` 中的文本嵌套太深"),
        ("this text is never closed", "这个文本一直没有闭合"),
        ("the text starts here", "文本从这里开始"),
        ("add a `\"` at the end of the text", "在文本末尾加上 `\"`"),
        ("remove this `\"`, which opens another text", "删掉这个 `\"`，它开始了另一个文本"),
        ("put a space before `{word}`: `{num} {word}`", "在 `{word}` 前面加一个空格：`{num} {word}`"),
        ("in the path of a file, write `/` instead of `\\`: \"{path}\"", "在文件路径中，请用 `/` 代替 `\\`：\"{path}\""),
        ("invalid unicode escape", "无效的 Unicode 转义"),
        ("write it like `\\u{{e9}}` for é", "写成 `\\u{{e9}}` 这样表示 é"),
        ("unknown escape sequence in text", "文本中有未知的转义序列"),
        ("in a regex, write the backslash twice: \"\\\\{c}\" is the text \\{c}", "在正则表达式中，反斜杠要写两次：\"\\\\{c}\" 表示文本 \\{c}"),
        (
            r#"valid escapes: \n (new line), \t (tab), \r (carriage return), \0 (null character), \\ (backslash),
\" (quote), \{{ and \}} (braces), \# (a `#` before a brace), \u{{e9}} (a character by its Unicode number: é)"#,
            r#"有效的转义：\n（换行）、\t（制表符）、\r（回车）、\0（空字符）、\\（反斜杠）、
\"（引号）、\{{ 和 \}}（花括号）、\#（花括号前面的 `#`）、\u{{e9}}（用 Unicode 编号表示的字符：é）"#,
        ),
        ("inside it, this text is never closed", "在它里面，这个文本一直没有闭合"),
        ("empty `{{}}` in a text", "文本中有空的 `{{}}`"),
        ("put a value inside, like \"{{name}}\", or write `\\{{` for a literal brace", "在里面放一个值，例如 \"{{name}}\"，或者写 `\\{{` 表示花括号本身"),
        ("inside a text, `{{` starts an inserted value: to write braces, use `\\{{` and `\\}}`, like \"\\{{\\\"a\\\": 1\\}}\"", "在文本中，`{{` 会开始一个插入的值：要写花括号，请使用 `\\{{` 和 `\\}}`，例如 \"\\{{\\\"a\\\": 1\\}}\""),
        ("the number `{n}`", "数字 `{n}`"),
        ("the number `{f}`", "数字 `{f}`"),
        ("the name `{s}`", "名字 `{s}`"),
        ("the symbol `:{s}`", "符号 `:{s}`"),
        ("the end of the line", "行尾"),
        ("the end of the code", "代码结尾"),
        ("the keyword `{k}`", "关键字 `{k}`"),
        ("`#{{...}}` was removed in Rythme 3.0", "`#{{...}}` 已在 Rythme 3.0 中移除"),
        ("write the braces alone", "只写花括号"),
        (r#"a value goes inside a text between braces: "Hello {{name}}""#, r#"值写在文本中的花括号里："你好 {{name}}""#),
        ("this text is not closed on its line", "这个文本在它所在的行没有闭合"),
        ("add a `\"` at the end of the text, on line {line}", "请在第 {line} 行的文本末尾加上 `\"`"),
        ("a text is written between double quotes, and a value in it between braces, without `$`: \"{text}\"", "文本写在英文双引号里，其中的值写在花括号里，不加 `$`：\"{text}\""),
        ("write the number alone, and put `{sign}` in a text to show it: `\"{{price}} {sign}\"`", "请只写数字，要显示 `{sign}` 就把它写在文本里：`\"{{price}} {sign}\"`"),
        // src/lsp/analysis.rs
        ("cannot read the file `{shown}`", "无法读取文件 `{shown}`"),
        ("the file `{p}` has {n} error(s)", "文件 `{p}` 有 {n} 个错误"),
        ("first: {}{place}", "第一个：{}{place}"),
        ("open `{p}` to see and fix them", "打开 `{p}` 查看并修正它们"),
        // src/lsp/extras.rs
        ("▶ Run", "▶ 运行"),
        ("▶ Run the {n} tests", "▶ 运行 {n} 个测试"),
        ("▶ Run test", "▶ 运行测试"),
        // src/lsp/features.rs
        ("list", "列表"),
        ("go through a list, a dict or a set", "遍历列表、字典或集合"),
        (
            r#"
more: `rythme explain {}`"#,
            r#"
更多信息：`rythme explain {}`"#,
        ),
        ("A value that is there, in an `Option`. The other case is `None`.", "`Option` 中存在的值。另一种情况是 `None`。"),
        ("No value, in an `Option`: what `find`, `first` or `get` give when there is nothing. Handle it with `match` or `unwrap_or`.", "`Option` 中的“没有值”：`find`、`first` 或 `get` 在什么都没有时给出的结果。请用 `match` 或 `unwrap_or` 处理它。"),
        ("The result of an operation that succeeded, in a `Result`. The other case is `Err(error)`.", "`Result` 中成功操作的结果。另一种情况是 `Err(error)`。"),
        ("The result of an operation that failed, in a `Result`. Inside a function, `?` stops and passes it on.", "`Result` 中失败操作的结果。在函数内部，`?` 会停止并把它传递出去。"),
        ("**{word}** is not used in Rythme.", "Rythme 中不使用 **{word}**。"),
        ("{} more definitions", "还有 {} 个定义"),
        ("Inferred from its code:", "根据它的代码推断："),
        ("local function", "局部函数"),
        ("parameter of `{f}`", "`{f}` 的参数"),
        ("parameter of an anonymous function", "匿名函数的参数"),
        ("local value", "局部值"),
        ("given by the case `{pattern}` of a `match`", "由 `match` 的情况 `{pattern}` 给出"),
        ("constructor of the type `{t}`", "类型 `{t}` 的构造器"),
        ("*defined in `{name}`*", "*定义于 `{name}`*"),
        ("The number π.", "圆周率 π。"),
        (
            r#"

`value.{n}(...)` calls `{n}(value ...)`, or the field `{n}` of a record; `value.{n}` reads the field `{n}`, or calls `{n}(value)`"#,
            r#"

`value.{n}(...)` 会调用 `{n}(value ...)`，或者记录的字段 `{n}`；`value.{n}` 会读取字段 `{n}`，或者调用 `{n}(value)`"#,
        ),
        ("the file `{p}` is not found", "找不到文件 `{p}`"),
        (
            r#"

Its definitions are used through the name `{n}`: `{n}.name`"#,
            r#"

它的定义通过名字 `{n}` 使用：`{n}.name`"#,
        ),
        ("Defines:", "定义了："),
        ("name", "名字"),
        ("value", "值"),
        ("other", "其他"),
        ("pattern", "模式"),
        ("result", "结果"),
        ("what it checks", "检查的内容"),
        ("actual", "实际值"),
        ("expected", "期望值"),
        ("condition", "条件"),
        ("file", "文件"),
        ("a function on several lines", "多行函数"),
        ("a function on one line", "单行函数"),
        ("choose according to the shape of a value", "根据值的形状进行选择"),
        ("a test, run by `rythme test`", "一个测试，由 `rythme test` 运行"),
        ("a test on several lines", "多行测试"),
        ("choose between two values", "在两个值之间选择"),
        ("type ${{1:Name}} = ${{2:First}}(${{3:field}}) | ${{0:Second}}", "type ${{1:Name}} = ${{2:First}}(${{3:field}}) | ${{0:Second}}"),
        ("your own type", "你自己的类型"),
        ("several steps inside an expression", "表达式中的多个步骤"),
        ("repeat while a condition is true", "只要条件为真就重复"),
        ("use another file: `use geometry`, then `geometry.area(2)`", "使用另一个文件：`use geometry`，然后 `geometry.area(2)`"),
        ("field", "字段"),
        ("package", "包"),
        ("folder", "文件夹"),
        ("Add `use {file}` and write `{stem}.{written}`", "添加 `use {file}` 并写 `{stem}.{written}`"),
        ("Replace with `{new}`", "替换为 `{new}`"),
        ("do something when a condition is true", "条件为真时做某件事"),
        // src/lsp/mod.rs
        ("rythme lsp: unknown option `{other}` (ignored)", "rythme lsp：未知选项 `{other}`（已忽略）"),
        ("rythme lsp is the language server: your editor starts it and talks to it. See `rythme help editors`. (Ctrl-C to quit)", "rythme lsp 是语言服务器：由你的编辑器启动并与它通信。参见 `rythme help editors`。（按 Ctrl-C 退出）"),
        ("the server is not initialized yet", "服务器尚未初始化"),
        ("the server is shutting down", "服务器正在关闭"),
        ("internal error in Rythme (please report it): {}", "Rythme 内部错误（请报告此问题）：{}"),
        ("not formatted: the code has an error ({first})", "未格式化：代码中有错误（{first}）"),
        // src/lsp/refs.rs
        ("there is no name here", "这里没有名字"),
        ("the name of a test is a text: edit it directly", "测试的名字是文本：请直接编辑它"),
        ("`{name}` cannot be found", "找不到 `{name}`"),
        ("`{name}` is a built-in function: it cannot be renamed", "`{name}` 是内置函数：不能重命名"),
        ("`{name}` is part of Rythme: it cannot be renamed", "`{name}` 是 Rythme 自带的：不能重命名"),
        ("`{name}` is not defined: there is nothing to rename", "`{name}` 没有定义：没有可重命名的东西"),
        ("`{new}` is not a valid name", "`{new}` 不是有效的名字"),
        ("`{new}` is a keyword", "`{new}` 是关键字"),
        ("the names of types and constructors start with an uppercase letter", "类型和构造器的名字以大写字母开头"),
        ("names start with a lowercase letter (uppercase is for types and constructors)", "名字以小写字母开头（大写字母用于类型和构造器）"),
        ("`{new}` is a built-in function: choose another name", "`{new}` 是内置函数：请换个名字"),
        ("`{shown}` has a syntax error: fix it before renaming", "`{shown}` 有语法错误：请在重命名之前修正它"),
        ("`{old_name}` is also the name of a record field, and `value.{old_name}(...)` may call that field: rename it by hand", "`{old_name}` 也是某个记录字段的名字，而 `value.{old_name}(...)` 可能会调用那个字段：请手动重命名"),
        ("cannot rename `{old_name}` to `{new_name}`: {why}", "无法把 `{old_name}` 重命名为 `{new_name}`：{why}"),
        ("some names would then refer to something else", "有些名字将会指向别的东西"),
        ("the code would not be valid", "代码将会无效"),
        // src/manifest.rs
        ("the section `[{name}]` is written twice", "节 `[{name}]` 写了两次"),
        ("put all the lines of `[{name}]` under one `[{name}]`", "把 `[{name}]` 的所有行放在同一个 `[{name}]` 下面"),
        ("`{name}` is written both as `[{name}]` and as `[[{name}]]`", "`{name}` 既写成了 `[{name}]`，又写成了 `[[{name}]]`"),
        ("expected a name here", "这里需要一个名字"),
        ("each line is `name = \"value\"`, like `version = \"0.1.0\"`", "每一行都是 `name = \"value\"`，例如 `version = \"0.1.0\"`"),
        ("this text is not closed", "这个文本没有闭合"),
        ("add `{quote}` at the end of the text", "在文本末尾加上 `{quote}`"),
        ("unknown escape in a text", "文本中有未知的转义"),
        ("write `\\\\` for a backslash, or use `/` in paths: they work on every system", "反斜杠请写成 `\\\\`，或者在路径中使用 `/`：它在所有系统上都能用"),
        ("expected `=` after `{key}`", "`{key}` 后面需要 `=`"),
        ("`{key}` is written twice", "`{key}` 写了两次"),
        ("expected `,` or `}}` here", "这里需要 `,` 或 `}}`"),
        ("a table is written on one line: `{{ git = \"...\", tag = \"...\" }}`", "表格要写在一行里：`{{ git = \"...\", tag = \"...\" }}`"),
        ("a value is a text, written in quotes", "值是写在引号里的文本"),
        ("write `\"{example}\"`", "请写 `\"{example}\"`"),
        ("expected `{close}` here", "这里需要 `{close}`"),
        ("write `{key} = \"...\"`", "请写 `{key} = \"...\"`"),
        ("first written here", "第一次在这里写"),
        ("unexpected text after the value", "值后面有意外的文本"),
        ("write one value per line; a comment starts with `#`", "每行写一个值；注释以 `#` 开头"),
        ("`{name}` cannot be the name of a package: it is used in `use {name}/file`, so it must be a Rythme name in lower case (letters, digits, `_`)", "`{name}` 不能作为包的名字：它会在 `use {name}/file` 中使用，所以必须是小写的 Rythme 名字（字母、数字、`_`）"),
        ("`{key}` is {what}, written in quotes", "`{key}` 应该是{what}，写在引号里"),
        ("unknown key `{key}`", "未知的键 `{key}`"),
        ("the keys here are {}", "这里的键有 {}"),
        ("write `name = \"{b}\"`", "请写 `name = \"{b}\"`"),
        ("`{v}` is not a version", "`{v}` 不是版本号"),
        ("a version is three numbers: `version = \"1.0.0\"` (major.minor.patch)", "版本号由三个数字组成：`version = \"1.0.0\"`（主版本.次版本.修订号）"),
        ("`entry` is the path of a `.ry` file in the project", "`entry` 是项目中一个 `.ry` 文件的路径"),
        ("like `entry = \"src/main.ry\"`", "例如 `entry = \"src/main.ry\"`"),
        ("unknown section `{n}`", "未知的节 `{n}`"),
        ("write `name`, `version` and `entry` at the top of the file, without a section", "把 `name`、`version` 和 `entry` 写在文件开头，不放在任何节中"),
        ("the only section is `[dependencies]`", "唯一的节是 `[dependencies]`"),
        ("`{shown}` has no `name`", "`{shown}` 没有 `name`"),
        ("add a line like `name = \"hello\"` at the top", "在开头加上一行，例如 `name = \"hello\"`"),
        ("`{shown}` has no `version`", "`{shown}` 没有 `version`"),
        ("add a line like `version = \"0.1.0\"` at the top", "在开头加上一行，例如 `version = \"0.1.0\"`"),
        ("write `{name} = {{ version = \"^1.0.0\" }}` (from the package index), `{name} = {{ git = \"https://...\", tag = \"v1.0.0\" }}` (or `commit = \"...\"`), or `{name} = {{ path = \"../folder\" }}`", "请写 `{name} = {{ version = \"^1.0.0\" }}`（来自包索引）、`{name} = {{ git = \"https://...\", tag = \"v1.0.0\" }}`（或 `commit = \"...\"`），或者 `{name} = {{ path = \"../folder\" }}`"),
        ("call it `{b}`", "把它命名为 `{b}`"),
        ("the project `{own}` cannot depend on itself", "项目 `{own}` 不能依赖它自己"),
        ("`use {own}/file` already reaches its own files", "`use {own}/file` 已经可以访问它自己的文件"),
        ("the dependency `{name}` is written as a table", "依赖 `{name}` 写成了表格"),
        ("the dependency `{name}` has both `git` and `path`", "依赖 `{name}` 同时有 `git` 和 `path`"),
        ("the dependency `{name}` needs `version`, `git` or `path`", "依赖 `{name}` 需要 `version`、`git` 或 `path`"),
        ("`tag` and `commit` are for a dependency from git, not from a folder", "`tag` 和 `commit` 用于来自 git 的依赖，而不是来自文件夹的依赖"),
        ("`{c}` is not a commit", "`{c}` 不是提交"),
        ("give a `tag` or a `commit`, not both", "请给出 `tag` 或 `commit`，不要两个都给"),
        ("the dependency `{name}` needs a fixed version: a `tag` or a `commit`", "依赖 `{name}` 需要固定的版本：`tag` 或 `commit`"),
        ("the `git` address of `{name}` is empty", "`{name}` 的 `git` 地址是空的"),
        ("this file is written by `rythme install`: delete it and run `rythme install` again", "这个文件由 `rythme install` 生成：请删除它，然后重新运行 `rythme install`"),
        ("unexpected line in `rythme.lock`", "`rythme.lock` 中有意外的行"),
        ("this entry of `rythme.lock` is not complete", "`rythme.lock` 的这个条目不完整"),
        (
            r#"# The exact commit of each dependency from git, written by `rythme install`.
# Keep this file with the project, so that everyone gets the same code.
"#,
            r#"# 每个来自 git 的依赖的确切提交，由 `rythme install` 写入。
# 请把这个文件和项目放在一起，让每个人都得到相同的代码。
"#,
        ),
        // crates/rythme-syntax/src/mistakes.rs
        ("missing `{close}`", "缺少 `{close}`"),
        ("this `{bracket}` is never closed", "这个 `{bracket}` 一直没有闭合"),
        ("add `{close}` before `{next}`", "请在 `{next}` 前面加上 `{close}`"),
        ("add `{close}` at the end of line {line}", "请在第 {line} 行的末尾加上 `{close}`"),
        ("Add `{close}`", "添加 `{close}`"),
        ("add `{close}` after its last element", "请在它的最后一个元素后面加上 `{close}`"),
        ("`{word}` is written `{new}`", "`{word}` 要写成 `{new}`"),
        ("write `{new}`", "请写 `{new}`"),
        ("the keywords of Rythme are in English", "Rythme 的关键字是英文的"),
        ("write `if condition then ... else ... end`", "请写 `if 条件 then ... else ... end`"),
        ("write `for x in list do ... end`", "请写 `for x in list do ... end`"),
        ("write `while condition do ... end`", "请写 `while 条件 do ... end`"),
        ("a function starts with `fn`, not with `{word}`", "函数以 `fn` 开头，而不是 `{word}`"),
        ("write `{new}`, then its lines, then `end`", "先写 `{new}`，再写函数的各行，最后写 `end`"),
        ("to know if a list, a text or a dict contains a value, write `{new}`", "要知道列表、文本或字典是否包含某个值，请写 `{new}`"),
        ("to compare two values, write `{new}`", "要比较两个值，请写 `{new}`"),
        ("write `{name} {sign} {value}`, without `{ty}`", "请写 `{name} {sign} {value}`，不加 `{ty}`"),
        ("a name is written in one word: `{name} {sign} {value}`", "名字要写成一个单词，中间没有空格：`{name} {sign} {value}`"),
        ("add `end` on its own line, after line {line}", "在第 {line} 行的后面单独写一行 `end`"),
        ("after `=`, a function has only one expression", "`=` 后面，函数只能有一个表达式"),
        ("remove this `=` to write several lines", "要写多行，请删掉这个 `=`"),
        ("write `{first}`, then `{second}`", "先写 `{first}`，再写 `{second}`"),
        ("remove this `{sign}`", "删掉这个 `{sign}`"),
        ("nothing opens this `{sign}`: remove it, or write the missing `{opening}` before it", "没有括号与这个 `{sign}` 对应：请删掉它，或在它前面补上缺少的 `{opening}`"),
        ("`{word}` is a word of the language, not a name", "`{word}` 是语言本身的词，不能用作名字"),
        ("choose another name, like `{word}_`", "换个名字，例如 `{word}_`"),
        ("the sign that divides is `/`: `{a} / {b}`", "除号是 `/`：`{a} / {b}`"),
        ("a number is written without commas: `{new}`", "数字中不写逗号：`{new}`"),
        ("a decimal number is written with a point: `{whole}.{digits}`; thousands are written without a comma: `{new}`", "小数用点号书写：`{whole}.{digits}`；千位之间不写逗号：`{new}`"),
        ("a decimal number is written with a point: `{whole}.{digits}`", "小数用点号书写：`{whole}.{digits}`"),
        ("several values go in a list, between `[` and `]`: `{new}`", "多个值要放在列表里，写在 `[` 和 `]` 之间：`{new}`"),
        ("to change two elements, give the name a new list: `{xs} = {set}({set}({xs} {at_a} {v}) {at_b} {w})`", "要改变两个元素，请给这个名字一个新列表：`{xs} = {set}({set}({xs} {at_a} {v}) {at_b} {w})`"),
        ("if condition then value else other_value", "if 条件 then 值 else 另一个值"),
        ("the condition comes first: `{new}`", "条件写在最前面：`{new}`"),
        ("comments start with `#`, and the documentation of a function with `##`, on the line above its `fn`", "注释以 `#` 开头，函数的文档以 `##` 开头，写在 `fn` 的上一行"),
        ("a text starts and ends with one `\"`, even on several lines", "文本的开头和结尾各写一个 `\"`，写成多行时也一样"),
        ("a function gives the new value back: `fn {name}({given}) = {total} {op} {added}`", "函数返回新值：`fn {name}({given}) = {total} {op} {added}`"),
        ("a function cannot change `{total}`, it gives the new value back: `fn {name}({all}) = {total} {op} {added}`, then `{total} = {call}`", "函数不能改变 `{total}`，它返回新值：`fn {name}({all}) = {total} {op} {added}`，然后 `{total} = {call}`"),
        ("`{n}%` is written `{n} / 100`: `%` gives the remainder of a division", "`{n}%` 要写成 `{n} / 100`：`%` 给出除法的余数"),
        ("a value is missing after `{sign}`", "`{sign}` 后面缺少一个值"),
        ("write the rest here", "请在这里写完剩下的部分"),
        ("a `for` cannot build a list or a dict", "`for` 不能用来构建列表或字典"),
        ("use `map` and `filter`: `map(xs fn(x) = x * 2)`, `filter(xs fn(x) = x > 1)`", "请使用 `map` 和 `filter`：`map(xs fn(x) = x * 2)`、`filter(xs fn(x) = x > 1)`"),
        ("to count, write `for {i} in 1..10 do` (10 is included), or `for {i} in 0..10 |> step_by(2) do` to count by 2; for another condition, use `while`", "要计数，请写 `for {i} in 1..10 do`（包括 10），要以 2 为步长则写 `for {i} in 0..10 |> step_by(2) do`；如果是其他条件，请使用 `while`"),
        ("a type does not end with `?`", "类型不以 `?` 结尾"),
        ("a value that may be missing is an `Option`: write `Option({ty})`", "可能缺失的值是 `Option`：请写 `Option({ty})`"),
        ("the types inside a type go between parentheses", "类型里面的类型要写在括号里"),
        ("write `List(Text)`", "请写 `List(Text)`"),
        ("the type of a parameter comes after a colon, and may be left out: `a: {ty}`, or just `a`", "参数的类型写在冒号后面，也可以省略：`a: {ty}`，或者只写 `a`"),
        // crates/rythme-syntax/src/parser.rs
        (
            r#"a `for` loop is written:
  for x in list do
    print(x)
  end"#,
            r#"`for` 循环这样写：
  for x in list do
    print(x)
  end"#,
        ),
        ("a `for` loop needs no parentheses or braces: `for x in list do ... end`", "`for` 循环不需要圆括号或花括号：`for x in list do ... end`"),
        ("a name after `for`", "`for` 后面的名字"),
        ("`in`", "`in`"),
        ("write the names without commas: `for [{a} {b}] in` for a list of pairs, like `enumerate(xs)`, or `for {a} {b} in` for a dict (its key and its value)", "名字之间不要写逗号：对于由成对的值组成的列表，例如 `enumerate(xs)`，写 `for [{a} {b}] in`；对于字典（键和值），写 `for {a} {b} in`"),
        ("`do`", "`do`"),
        ("the body of a loop starts with `do` and ends with `end`, not with `:` or braces", "循环体以 `do` 开始、以 `end` 结束，而不是用 `:` 或花括号"),
        ("a case of `match` gives one expression; for a result on several lines, write `do` after `->`, then the lines, then `end`:\n  Ok(x) -> do\n    y = x + 1\n    y * 2\n  end\nor move the lines into a function: `Ok(x) -> handle(x)`", "`match` 的一个分支只给出一个表达式；要让结果占多行，请在 `->` 后写 `do`，然后写这些行，最后写 `end`：\n  Ok(x) -> do\n    y = x + 1\n    y * 2\n  end\n或者把这些行放进一个函数：`Ok(x) -> handle(x)`"),
        ("`{name}` is read as a value here, not called, because the code gives it a value (line {line}): to call it, put its argument in parentheses, like `{name}([1 2])`", "`{name}` 在这里被读作值而不是调用，因为代码给了它一个值（第 {line} 行）：要调用它，请把参数放进括号，例如 `{name}([1 2])`"),
        ("Rythme has no `condition ? a : b`", "Rythme 没有 `条件 ? a : b`"),
        ("`?` does not choose between two values", "`?` 不会在两个值之间选择"),
        ("write `if condition then a else b`, like `if x > 2 then \"big\" else \"small\"`", "请写 `if 条件 then a else b`，例如 `if x > 2 then \"大\" else \"小\"`"),
        ("after a value, `?` takes it out of `Some(x)` or `Ok(x)` and stops on `None` or `Err(e)`; at the end of a name, it is part of the name (`even?`)", "在值之后，`?` 从 `Some(x)` 或 `Ok(x)` 中取出值，遇到 `None` 或 `Err(e)` 时停止；在名字末尾，它是名字的一部分（`even?`）"),
        ("all the definitions of `{name}` must have the same number of parameters", "`{name}` 的所有定义必须有相同数量的参数"),
        ("{} parameter(s) here", "这里有 {} 个参数"),
        ("expected {expected}, found {found}", "期望 {expected}，却遇到了 {found}"),
        ("expected {expected} here", "这里需要 {expected}"),
        ("to compare two values, use `==`", "要比较两个值，请使用 `==`"),
        ("use `->` in `match` cases; a dict is built with `dict([[key value] ...])`", "在 `match` 的情况中使用 `->`；字典用 `dict([[key value] ...])` 创建"),
        ("use `and` to combine conditions", "用 `and` 连接条件"),
        ("use `or` to combine conditions", "用 `or` 连接条件"),
        ("use `not` to negate a condition: `not done`", "用 `not` 对条件取反：`not done`"),
        ("Rythme does not use braces for blocks: write `do` ... `end`, or put a function body on the following lines and finish with `end`", "Rythme 不用花括号表示代码块：请写 `do` ... `end`，或者把函数体写在后面几行并以 `end` 结束"),
        ("Rythme does not use `:` to start a block; see `rythme help syntax`", "Rythme 不用 `:` 开始代码块；参见 `rythme help syntax`"),
        ("`{word}` is not used in Rythme", "Rythme 中不使用 `{word}`"),
        ("comes from another language", "来自其他语言"),
        ("unexpected here: {found}", "这里不应出现：{found}"),
        ("the statement should end before this", "语句应该在这之前结束"),
        ("to call a function, use parentheses: `{call}`", "要调用函数，请使用括号：`{call}`"),
        ("to go through a list, write `for name in names do print(name) end`; to give a function, `fn(x) = ...`", "要遍历列表，请写 `for name in names do print(name) end`；要传入函数，请写 `fn(x) = ...`"),
        ("`else` must follow `if condition then value`; on several lines, an `if` is closed by `end`, after its `else`", "`else` 必须跟在 `if 条件 then 值` 后面；写成多行时，`if` 在它的 `else` 之后用 `end` 结束"),
        ("put each statement on its own line", "每条语句单独占一行"),
        ("`{word}` can only be used at the top level of a file", "`{word}` 只能在文件的最外层使用"),
        ("move it outside of the function or block", "把它移到函数或代码块外面"),
        ("an `async fn` can only be defined at the top level of a file", "`async fn` 只能在文件的最外层定义"),
        ("move it outside of the function or block: its task runs on its own, apart from the values around it", "把它移到函数或代码块外面：它的任务独立运行，与周围的值分开"),
        ("before `=` comes a name or a pattern, like `[first ..rest]`, `{{name ..}}` or `Some(x)`", "`=` 前面是一个名字或一个模式，例如 `[first ..rest]`、`{{name ..}}` 或 `Some(x)`"),
        ("`=`", "`=`"),
        ("`{sign}=` changes a name, and this is not a name", "`{sign}=` 改变的是一个名字，而这不是名字"),
        ("not a name", "不是名字"),
        ("a record pattern cannot give a name to the other fields", "记录模式不能给其他字段命名"),
        ("write `{{name ..}}` to ignore the other fields; for a record without some fields, use `remove(record \"name\")`", "写 `{{name ..}}` 来忽略其他字段；如果想要去掉某些字段的记录，请使用 `remove(record \"name\")`"),
        ("only a function can have a name that ends with `?`", "只有函数的名字才能以 `?` 结尾"),
        ("define it with `fn`: `fn {s}(x) = ...`; for a value, use a name without `?`", "用 `fn` 定义它：`fn {s}(x) = ...`；如果是值，请使用不带 `?` 的名字"),
        ("invalid `..` in this pattern", "这个模式中的 `..` 无效"),
        ("`..name` must be last: `[first ..rest]`", "`..name` 必须放在最后：`[first ..rest]`"),
        ("cannot give a value to this", "不能给这个赋值"),
        ("this is not a name", "这不是一个名字"),
        ("`=` gives a name to a value", "`=` 给一个值起名字"),
        ("to define a function, write `fn name(x) = ...`", "要定义函数，请写 `fn name(x) = ...`"),
        ("a function name", "函数名"),
        ("`(` and the parameters", "`(` 和参数"),
        ("even without parameters, write the parentheses: `fn greet() = print(\"hi\")`", "即使没有参数，也要写括号：`fn greet() = print(\"hi\")`"),
        ("functions use `=`, not `{arrow}`", "函数使用 `=`，而不是 `{arrow}`"),
        ("write `fn(x) = x * 2`", "请写 `fn(x) = x * 2`"),
        ("`=` or a new line", "`=` 或换行"),
        (
            r#"a function is written `fn name(x) = expression`,
or with its body on the following lines, finished by `end`"#,
            r#"函数写作 `fn name(x) = 表达式`，
或者把函数体写在后面几行，并以 `end` 结束"#,
        ),
        ("type names start with an uppercase letter", "类型名以大写字母开头"),
        ("write `type {cap} = ...`", "请写 `type {cap} = ...`"),
        ("a type name", "类型名"),
        ("example: `type Shape = Circle(radius) | Square(side)`", "例如：`type Shape = Circle(radius) | Square(side)`"),
        ("variant names start with an uppercase letter", "变体名以大写字母开头"),
        ("write `{cap}`", "请写 `{cap}`"),
        ("a variant name, like `Circle`", "变体名，例如 `Circle`"),
        ("a field name", "字段名"),
        ("fields are named in lowercase: `Circle(radius)`", "字段名用小写：`Circle(radius)`"),
        ("the name of the test, as a text", "测试的名字，写成文本"),
        ("example: `test \"addition works\" = assert_eq(1 + 1 2)`", "例如：`test \"addition works\" = assert_eq(1 + 1 2)`"),
        ("write the name of the file without `.ry`", "写文件名时不要带 `.ry`"),
        ("example: `use {path}`", "例如：`use {path}`"),
        ("a name for the file, in lowercase", "文件的名字，用小写"),
        ("example: `use geometry as geo`, then `geo.area(2)`", "例如：`use geometry as geo`，然后 `geo.area(2)`"),
        ("the name of a file", "文件的名字"),
        ("example: `use geometry` for the file `geometry.ry`, then `geometry.area(2)`", "例如：对文件 `geometry.ry` 写 `use geometry`，然后 `geometry.area(2)`"),
        ("for a file whose name starts with an uppercase letter, write its path as a text: `use \"Shapes.ry\" as shapes`", "如果文件名以大写字母开头，请把它的路径写成文本：`use \"Shapes.ry\" as shapes`"),
        ("the end of the expression", "表达式的结尾"),
        ("comparisons cannot be chained", "比较不能连写"),
        ("combine them with `and`: `a < b and b < c`", "用 `and` 把它们连起来：`a < b and b < c`"),
        ("`{sym}` cannot follow a `|>` step directly", "`{sym}` 不能直接跟在 `|>` 步骤后面"),
        (
            r#"`|>` comes after the calculations: put the pipeline in parentheses,
like `(x |> f) {sym} 1`, or continue it with a function: `x |> f |> fn(v) = v {sym} 1`"#,
            r#"`|>` 在计算之后进行：请把管道放在括号里，
例如 `(x |> f) {sym} 1`，或者用一个函数继续它：`x |> f |> fn(v) = v {sym} 1`"#,
        ),
        ("a block must follow a call", "代码块必须跟在调用后面"),
        ("not given to a function", "没有传给任何函数"),
        ("a function without a name is written `fn(x) = x * 2`: `xs |> map(fn(x) = x * 2)`", "没有名字的函数写作 `fn(x) = x * 2`：`xs |> map(fn(x) = x * 2)`"),
        ("`unless` was removed in Rythme 3.0", "`unless` 已在 Rythme 3.0 中移除"),
        ("write `if not`", "请写 `if not`"),
        (r#"write the opposite with `not`: `if not ready then "wait" else "go"`"#, r#"用 `not` 写出相反的条件：`if not ready then "wait" else "go"`"#),
        ("Replace with `if not`", "替换为 `if not`"),
        ("a call without parentheses was removed in Rythme 3.0", "不带括号的调用已在 Rythme 3.0 中移除"),
        ("write `{name}(...)`", "请写 `{name}(...)`"),
        (r#"a call always puts its arguments between parentheses: `print("Hello")`, `print(x y)`"#, r#"调用总是把参数放在括号里：`print("你好")`、`print(x y)`"#),
        ("Write `{name}(...)`", "写成 `{name}(...)`"),
        ("a block `{{ |x| ... }}` was removed in Rythme 3.0", "代码块 `{{ |x| ... }}` 已在 Rythme 3.0 中移除"),
        ("a block", "代码块"),
        ("a block `do |x| ... end` was removed in Rythme 3.0", "代码块 `do |x| ... end` 已在 Rythme 3.0 中移除"),
        ("give the function inside the parentheses of the call: `xs.map(fn(x) = x * 2)`", "把函数写在调用的括号里：`xs.map(fn(x) = x * 2)`"),
        ("Write the block as `fn(...)`", "用 `fn(...)` 写出这个代码块"),
        ("`,` or `|`", "`,` 或 `|`"),
        ("the parameters of a block go between bars: `do |name, age| ... end`", "代码块的参数写在两条竖线之间：`do |name, age| ... end`"),
        ("`}}`", "`}}`"),
        ("the block starts here", "代码块从这里开始"),
        ("a field or function name after `.`", "`.` 后面的字段名或函数名"),
        ("an expression", "一个表达式"),
        ("`]`", "`]`"),
        ("`,` or `{closing}`", "`,` 或 `{closing}`"),
        ("this code is nested too deeply (more than {MAX_NESTING} levels)", "这段代码嵌套太深（超过 {MAX_NESTING} 层）"),
        ("split it into several named values or functions", "把它拆成几个有名字的值或函数"),
        ("this expression is too long or nested too deeply (more than {MAX_DEPTH} levels)", "这个表达式太长或嵌套太深（超过 {MAX_DEPTH} 层）"),
        (
            r#"split it into several named values or functions;
to combine many values, put them in a list: `sum([a b c])`, `join([x y z])`"#,
            r#"把它拆成几个有名字的值或函数；
要组合许多值，请把它们放进列表：`sum([a b c])`、`join([x y z])`"#,
        ),
        ("Rythme has no tuples", "Rythme 没有元组"),
        ("group values in a list `[a b]` or a record `{{x: a y: b}}`", "把值放进列表 `[a b]` 或记录 `{{x: a y: b}}` 中"),
        ("`)`", "`)`"),
        ("a named function cannot be used inside an expression", "有名字的函数不能在表达式内部使用"),
        ("define it on its own line, or use an anonymous function: `fn(x) = x * 2`", "把它定义在单独的一行，或者使用匿名函数：`fn(x) = x * 2`"),
        ("comments start with `#`", "注释以 `#` 开头"),
        ("a record is written `{{name: \"Ada\" age: 36}}`; for a block of code, use `do ... end`", "记录写作 `{{name: \"Ada\" age: 36}}`；代码块请用 `do ... end`"),
        ("`:` and a value", "`:` 和一个值"),
        ("`then`", "`then`"),
        ("an `{word}` is written: `{word} condition then value else other_value`", "`{word}` 的写法是：`{word} 条件 then 值 else 另一个值`"),
        ("`end`", "`end`"),
        ("its next case is not read", "它的下一种情况没有被读取"),
        ("its value is used: it needs both cases", "它的值会被使用：两种情况都需要"),
        ("expected `else` here", "这里需要 `else`"),
        ("write `else if`", "请写 `else if`"),
        (
            r#"on several lines, an `if` is closed by `end`:
  if age >= 18 then
    print("adult")
  end"#,
            r#"写成多行时，`if` 用 `end` 结束：
  if age >= 18 then
    print("adult")
  end"#,
        ),
        ("a new line", "换行"),
        (
            r#"write each case on its own line, then `end`:
  match x
    0 -> "zero"
    _ -> "other"
  end"#,
            r#"每种情况单独写一行，最后写 `end`：
  match x
    0 -> "zero"
    _ -> "other"
  end"#,
        ),
        ("no `|` is needed before a case", "情况前面不需要 `|`"),
        ("write each case as `pattern -> result`", "每种情况写成 `模式 -> 结果`"),
        ("`->`", "`->`"),
        ("each case is written `pattern -> result`", "每种情况写作 `模式 -> 结果`"),
        ("put each case on its own line", "每种情况单独写一行"),
        ("a `match` needs at least one case", "`match` 至少需要一种情况"),
        ("a number after `..`", "`..` 后面的数字"),
        ("only a text can come before `+` in a pattern", "在模式中，`+` 前面只能是文本"),
        ("to look at the end of a text, use a guard: `s if ends_with(s \"!\") -> ...`", "要查看文本的结尾，请使用守卫条件：`s if ends_with(s \"!\") -> ...`"),
        ("after `+`, a pattern takes a name or `_`", "在 `+` 后面，模式接受一个名字或 `_`"),
        ("a pattern cannot contain `{{...}}`", "模式中不能包含 `{{...}}`"),
        ("use a guard instead: `s if s == \"...\" -> ...`", "请改用守卫条件：`s if s == \"...\" -> ...`"),
        ("`..rest` must be the last element: `[first ..rest]`", "`..rest` 必须是最后一个元素：`[first ..rest]`"),
        ("`:` and a pattern", "`:` 和一个模式"),
        ("a pattern", "一个模式"),
        ("patterns look like: `x`, `_`, `0`, `\"text\"`, `:ok`, `Some(x)`, `[first ..rest]`, `{{name}}`", "模式的样子有：`x`、`_`、`0`、`\"text\"`、`:ok`、`Some(x)`、`[first ..rest]`、`{{name}}`"),
        ("the ends of a range in a pattern are whole numbers of 64 bits at most", "模式中范围的两端是最多 64 位的整数"),
        ("too large for a range", "对范围来说太大"),
        ("compare with a guard instead: `n if n >= low and n <= high -> ...`; a range still matches large numbers between its ends, and a decimal end like `1.0e30` works too", "请改用守卫条件比较：`n if n >= low and n <= high -> ...`；范围仍然能匹配两端之间的大数，像 `1.0e30` 这样的小数端点也可以"),
        ("a range in a pattern goes from a number to a number", "模式中的范围是从一个数到另一个数"),
        ("not a number", "不是数字"),
        ("the arguments of a call without parentheses follow its name, on its line: `print a b` (or `print a, b`)", "不带括号的调用，参数在同一行跟在名字后面：`print a b`（或 `print a, b`）"),
        ("write the numbers themselves, like `1..9` or `0.0..0.5`; to compare with names, use a guard: `n if n >= low and n <= high -> ...`", "请直接写数字，例如 `1..9` 或 `0.0..0.5`；如果要和名字比较，请使用守卫条件：`n if n >= low and n <= high -> ...`"),
        ("a text that starts with a text is written `\"Mr \" + name`: `name` is the rest of the text", "以某个文本开头的文本写作 `\"Mr \" + name`：`name` 是文本的剩余部分"),
        ("missing `end` to close this `{what}`", "缺少用来闭合这个 `{what}` 的 `end`"),
        ("this `{what}` is never closed", "这个 `{what}` 一直没有闭合"),
        ("the code ends here", "代码在这里结束"),
        ("add `end` on its own line after the last line of the block", "在代码块最后一行的后面单独写一行 `end`"),
        (
            r#"a `while` loop is written:
  while i < 10 do
    i += 1
  end"#,
            r#"`while` 循环这样写：
  while i < 10 do
    i += 1
  end"#,
        ),
        (
            r#"this `end` closes nothing. A loop or an `if` whose body follows on the same line is complete without `end`:
  for x in xs do print(x)
To give it several lines, start them on the line after `do` (or `then`):
  for x in xs do
    print(x)
  end"#,
            r#"这个 `end` 没有闭合任何东西。如果循环或 `if` 的主体紧跟在同一行，它不需要 `end` 就已经完整：
  for x in xs do print(x)
要让它有多行，请从 `do`（或 `then`）后面的那一行开始写：
  for x in xs do
    print(x)
  end"#,
        ),
        ("to keep both, give one of them another name", "要保留两者，请给其中一个换个名字"),
        (
            r#"a record needs no type: write it directly, like `{{name: "Ada" age: 36}}`;
to make a type of your own, give it a constructor: `type {name} = {name}({fields})`"#,
            r#"记录不需要类型：请直接写出来，例如 `{{name: "Ada" age: 36}}`；
要创建你自己的类型，请给它一个构造器：`type {name} = {name}({fields})`"#,
        ),
        ("`a..b` includes `b`: `0..2` is `[0 1 2]`; to stop before `n`, write `0..n - 1`", "`a..b` 包括 `b`：`0..2` 就是 `[0 1 2]`；要在 `n` 之前停下，请写 `0..n - 1`"),
        ("for a default value, write `unwrap_or({left} {default})`", "要使用默认值，请写 `unwrap_or({left} {default})`"),
        ("`??` is not an operator in Rythme: this is `?` twice, then another value", "`??` 不是 Rythme 的运算符：这里是两个 `?`，后面跟着另一个值"),
        ("`??` is not an operator in Rythme", "`??` 不是 Rythme 的运算符"),
        ("the fields of a record are names; for any other key, use a dict: `dict([[{key} \"a\"]])`", "记录的字段是名字；其他任何键都请使用字典：`dict([[{key} \"a\"]])`"),
        ("for a field whose name is in `{key}`, write `put(record {key} value)`, or `from_entries([[{key} value]])`", "如果字段的名字在 `{key}` 里，请写 `put(record {key} value)`，或 `from_entries([[{key} value]])`"),
        (
            r#"on several lines, write `then`, then `end` after the last line:
  {word} {cond} then
    ...
  end"#,
            r#"写成多行时，请写 `then`，并在最后一行之后写 `end`：
  {word} {cond} then
    ...
  end"#,
        ),
        // src/project.rs
        ("no folder to keep the packages in", "没有存放包的文件夹"),
        ("set the variable RYTHME_HOME to a folder, like `RYTHME_HOME=~/.rythme`", "把变量 RYTHME_HOME 设置为一个文件夹，例如 `RYTHME_HOME=~/.rythme`"),
        ("the folder `{p}`", "文件夹 `{p}`"),
        ("run `rythme install` here, in the folder of the project", "在这里，也就是项目的文件夹中，运行 `rythme install`"),
        ("run `rythme install` in `{root}`, the folder of the project", "在项目的文件夹 `{root}` 中运行 `rythme install`"),
        ("the folder `{p}` of the package `{name}` does not exist", "包 `{name}` 的文件夹 `{p}` 不存在"),
        ("fix its `path` in `rythme.toml`", "修正 `rythme.toml` 中它的 `path`"),
        ("the package `{name}` is not installed", "包 `{name}` 没有安装"),
        ("`rythme.toml` asks for it from {}", "`rythme.toml` 要求从 {} 获取它"),
        ("`{shown_dir}` is not a Rythme package: it has no `rythme.toml`", "`{shown_dir}` 不是 Rythme 包：它没有 `rythme.toml`"),
        ("use one of its files: `use {package}/file`", "使用它的某个文件：`use {package}/file`"),
        ("the package `{package}` has no file `{entry}`", "包 `{package}` 中没有文件 `{entry}`"),
        ("the package `{package}` has no file `{wanted}`", "包 `{package}` 中没有文件 `{wanted}`"),
        ("did you mean `use {prefix}{best}`?", "你是想写 `use {prefix}{best}` 吗？"),
        ("its files there are: {}", "它在那里的文件有：{}"),
        ("did you mean `use {best}/{rest}`?", "你是想写 `use {best}/{rest}` 吗？"),
        ("in this project, `use` also reaches the files of the packages {}", "在这个项目中，`use` 也可以访问这些包的文件：{}"),
        ("the program `git` was not found", "找不到程序 `git`"),
        ("Rythme uses git to download the dependencies that come from git", "Rythme 使用 git 下载来自 git 的依赖"),
        ("install Git (https://git-scm.com), then run `rythme install` again; dependencies with `path` do not need it", "请安装 Git（https://git-scm.com），然后重新运行 `rythme install`；使用 `path` 的依赖不需要它"),
        ("git says: {said}", "git 的输出：{said}"),
        ("the tag `{t}` of `{name}` does not exist in `{url}`", "`{name}` 的标签 `{t}` 在 `{url}` 中不存在"),
        ("the commit `{c}` of `{name}` does not exist in `{url}`", "`{name}` 的提交 `{c}` 在 `{url}` 中不存在"),
        ("did you mean `tag = \"{best}\"`?", "你是想写 `tag = \"{best}\"` 吗？"),
        ("its tags are: {}", "它的标签有：{}"),
        ("it has no tags: give a `commit` instead", "它没有标签：请改为给出 `commit`"),
        ("cannot write in `{}`: {e}", "无法写入 `{}`：{e}"),
        ("cannot download `{name}` from `{url}`", "无法从 `{url}` 下载 `{name}`"),
        ("cannot take the commit `{commit}` of `{name}`", "无法获取 `{name}` 的提交 `{commit}`"),
        ("no `rythme.toml` in this folder or above it", "这个文件夹及其上级文件夹中都没有 `rythme.toml`"),
        ("go to the folder of a project, or create one with `rythme new NAME`", "请进入某个项目的文件夹，或者用 `rythme new NAME` 创建一个"),
        ("`{name}` has no dependencies: add them under `[dependencies]` in `rythme.toml`", "`{name}` 没有依赖：请在 `rythme.toml` 的 `[dependencies]` 下添加"),
        ("Installing the dependencies of `{name}`", "正在安装 `{name}` 的依赖"),
        ("the folder `{p}` of the package `{dep_name}` does not exist", "包 `{dep_name}` 的文件夹 `{p}` 不存在"),
        ("folder {p}", "文件夹 {p}"),
        ("downloaded", "已下载"),
        ("already there", "已存在"),
        ("`{dep_name}` is not a Rythme package: `{shown_dir}` has no `rythme.toml`", "`{dep_name}` 不是 Rythme 包：`{shown_dir}` 没有 `rythme.toml`"),
        ("a package is a project made by `rythme new`: its `rythme.toml`, and its files in `src/`", "包就是用 `rythme new` 创建的项目：包括它的 `rythme.toml` 和 `src/` 中的文件"),
        ("  ✓ {dep_name} {version}: {line}", "  ✓ {dep_name} {version}：{line}"),
        ("cannot write `{}`: {e}", "无法写入 `{}`：{e}"),
        ("{count} package(s) ready", "{count} 个包已就绪"),
        ("{count} package(s) ready ({more} needed by the other ones)", "{count} 个包已就绪（其中 {more} 个是其他包需要的）"),
        ("which name? Example: rythme new hello", "什么名字？例如：rythme new hello"),
        ("`rythme new` takes one name, like `rythme new hello`", "`rythme new` 只接受一个名字，例如 `rythme new hello`"),
        ("try `rythme new {b}`", "试试 `rythme new {b}`"),
        ("`{shown_dir}` already exists", "`{shown_dir}` 已经存在"),
        ("choose another name, or another folder", "换一个名字，或者换一个文件夹"),
        ("Created the project `{name}`:", "已创建项目 `{name}`："),
        ("Next: `cd {shown_dir}`, then `rythme run` to run it and `rythme test` to test it (see `rythme help projects`)", "下一步：`cd {shown_dir}`，然后用 `rythme run` 运行它，用 `rythme test` 测试它（参见 `rythme help projects`）"),
        ("greeting", "greeting"),
        ("hello", "hello"),
        (
            r#"# The project: `rythme run`, `rythme test` and `rythme check` in this folder.
name = "{name}"
version = "0.1.0"
entry = "src/main.ry"

[dependencies]
# From git, at a tag or a commit, then `rythme install`:
# mathlib = {{ git = "https://github.com/someone/mathlib", tag = "v1.0.0" }}
# From a folder:
# tools = {{ path = "../tools" }}
"#,
            r#"# 项目：在这个文件夹中使用 `rythme run`、`rythme test` 和 `rythme check`。
name = "{name}"
version = "0.1.0"
entry = "src/main.ry"

[dependencies]
# 来自 git，指定一个标签或一个提交，然后运行 `rythme install`：
# mathlib = {{ git = "https://github.com/someone/mathlib", tag = "v1.0.0" }}
# 来自一个文件夹：
# tools = {{ path = "../tools" }}
"#,
        ),
        (
            r#"# The program: `rythme run` in the folder of the project.
use {module}

print({module}.{func}("World"))
"#,
            r#"# 程序：在项目文件夹中运行 `rythme run`。
use {module}

print({module}.{func}("世界"))
"#,
        ),
        (
            r#"## A greeting for `name`.
fn {func}(name) = "Hello, {{name}}!"
"#,
            r#"## 向 `name` 问好。
fn {func}(name) = "你好，{{name}}！"
"#,
        ),
        (
            r#"# The tests: `rythme test` in the folder of the project.
use {name}/{module}

test "{func}" = assert_eq({module}.{func}("Ada") "Hello, Ada!")
"#,
            r#"# 测试：在项目文件夹中运行 `rythme test`。
use {name}/{module}

test "{func}" = assert_eq({module}.{func}("Ada") "你好，Ada！")
"#,
        ),
        (
            r#"# {name}

A [Rythme](https://github.com/maxlestage/Rythme) project.

```sh
rythme run        # run the program (src/main.ry)
rythme test       # run the tests (tests/)
rythme check      # find problems without running
rythme fmt        # give the code its official layout
rythme build      # make one program to give away
rythme install    # download the dependencies of rythme.toml
```
"#,
            r#"# {name}

一个 [Rythme](https://github.com/maxlestage/Rythme) 项目。

```sh
rythme run        # 运行程序（src/main.ry）
rythme test       # 运行测试（tests/）
rythme check      # 不运行，找出问题
rythme fmt        # 把代码整理成官方格式
rythme build      # 制作一个可以分发的程序
rythme install    # 下载 rythme.toml 中的依赖
```
"#,
        ),
        (
            r#"# Files that git does not keep (keep rythme.lock).
.DS_Store
Thumbs.db
*.swp
*~
"#,
            r#"# git 不保存的文件（请保留 rythme.lock）。
.DS_Store
Thumbs.db
*.swp
*~
"#,
        ),
        ("src/greeting.ry", "src/greeting.ry"),
        ("tests/greeting_test.ry", "tests/greeting_test.ry"),
        ("if `{first}` is a package, add it to [dependencies] of rythme.toml: `rythme add {first}`", "如果 `{first}` 是一个包，请把它加入 rythme.toml 的 [dependencies]：`rythme add {first}`"),
        ("it is the project of the current folder: `rythme run` runs it, without a name", "它是当前文件夹的项目：`rythme run` 就会运行它，不用写名字"),
        ("it is a project: `cd {folder}`, then `rythme run` (or `rythme test`, `rythme build`)", "它是一个项目：`cd {folder}`，然后 `rythme run`（或 `rythme test`、`rythme build`）"),
        ("to give arguments to the program of the project: `rythme run -- {words}`", "要给项目的程序传递参数：`rythme run -- {words}`"),
        ("it is the program of the project: write this file, or name another one in rythme.toml, like `entry = \"{other}\"`", "它是项目的程序：请创建这个文件，或者在 rythme.toml 中写上另一个文件，例如 `entry = \"{other}\"`"),
        ("the program of the project", "项目的程序"),
        ("write this file, or correct its name here", "请创建这个文件，或者在这里改正它的名字"),
        ("`rythme new` creates the folder of the project: give its name", "`rythme new` 会创建项目的文件夹：请给出它的名字"),
        ("like `rythme new hello`", "例如 `rythme new hello`"),
        ("this folder is already a project: it has a `rythme.toml`", "这个文件夹已经是一个项目：它有 `rythme.toml`"),
        (
            r#"to turn an existing folder into a project, write a file `rythme.toml` in it, with your names:
name = "{name}"
version = "0.1.0"
entry = "{entry}""#,
            r#"要把已有的文件夹变成项目，请在里面创建文件 `rythme.toml`，并写上你自己的名字：
name = "{name}"
version = "0.1.0"
entry = "{entry}""#,
        ),
        ("# The program made by `rythme build` (a folder {name}/ is kept).", "# `rythme build` 生成的程序（名为 {name}/ 的文件夹仍会保存）。"),
        // crates/rythme-syntax/src/removed.rs
        ("Rythme 3.0 has one way to write each thing; `rythme fix` rewrites this for you", "Rythme 3.0 中每件事只有一种写法；`rythme fix` 会帮你改写"),
        // src/repl.rs
        ("usage: :explain CODE, like :explain E003   (codes: {})", "用法：:explain 代码，例如 :explain E003   （代码：{}）"),
        (":help for help, :quit to leave", "输入 :help 查看帮助，:quit 退出"),
        ("(type :quit to leave)", "（输入 :quit 退出）"),
        ("(cancelled)", "（已取消）"),
        ("cannot read what is typed: {e}", "无法读取输入：{e}"),
        ("usage: :doc NAME (a function, a topic...)", "用法：:doc NAME（一个函数、一个主题……）"),
        ("usage: :load file.ry", "用法：:load file.ry"),
        ("{} loaded", "已加载 {}"),
        ("Everything was forgotten.", "所有内容都已清除。"),
        ("Messages are now in English.", "消息现在使用简体中文。"),
        ("usage: :lang fr  (or another of {codes})", "用法：:lang zh  （或 {codes} 中的另一个）"),
        ("usage: :steps EXPRESSION, like :steps fib(4)", "用法：:steps 表达式，例如 :steps fib(4)"),
        ("Nothing defined yet.", "还没有定义任何东西。"),
        ("unknown command `{other}`", "未知命令 `{other}`"),
        (" — did you mean `{best}`?", " — 你是想输入 `{best}` 吗？"),
        (":help lists the commands", ":help 会列出所有命令"),
        ("you are already in Rythme: type :quit to go back to the terminal, then `{line}`", "你已经在 Rythme 里了：输入 :quit 回到终端，然后输入 `{line}`"),
        ("you are already in Rythme: type some code, or :quit to go back to the terminal", "你已经在 Rythme 里了：请输入代码，或者输入 :quit 回到终端"),
        ("you are already in Rythme: type {here}, or :quit to go back to the terminal", "你已经在 Rythme 里了：请输入 {here}，或者输入 :quit 回到终端"),
        // src/steps.rs
        ("unknown option `{flag}` for `rythme steps`", "`rythme steps` 的未知选项 `{flag}`"),
        ("\nthe options are: --max N, --width N (see `rythme help steps`)", "\n选项有：--max N、--width N（见 `rythme help steps`）"),
        ("... (more steps, not shown: {n} are shown at most, change it with --max)", "...（更多步骤未显示：最多显示 {n} 步，可以用 --max 修改）"),
        ("this calculation became too deep to be shown step by step (more than {MAX_DEPTH} operations inside each other)", "这个计算太深了，无法一步一步显示（超过 {MAX_DEPTH} 层嵌套的运算）"),
        ("try it with smaller values, or run the program normally: `rythme file.ry`", "试试更小的值，或者正常运行程序：`rythme file.ry`"),
        ("the evaluation was stopped after {limit} steps: does it ever end?", "求值在 {limit} 步后被停止：它会结束吗？"),
        ("a function that calls itself must always reach a case where it stops", "调用自身的函数必须总能到达停止的情况"),
        ("Nothing to show: this file only has definitions. Give an expression to compute, like: rythme steps file.ry \"fib(5)\"", "没有可显示的内容：这个文件只有定义。请给出一个要计算的表达式，例如：rythme steps file.ry \"fib(5)\""),
        ("`{flag}` needs a number, like `--max 50` or `--width 80` (20 at least)", "`{flag}` 需要一个数字，例如 `--max 50` 或 `--width 80`（至少 20）"),
        (
            r#"usage: rythme steps file.ry [expression] [--max N] [--width N]
example: rythme steps fibonacci.ry "fib(4)""#,
            r#"用法：rythme steps file.ry [表达式] [--max N] [--width N]
例如：rythme steps fibonacci.ry "fib(4)""#,
        ),
        ("a `while` stops when its condition becomes false: its body must change what the condition reads", "`while` 在条件变为假时停止：它的循环体必须改变条件所读取的内容"),
        ("... (1 more turn, not shown: {n} steps are shown at most, change it with --max)", "...（还有 1 轮未显示：最多显示 {n} 步，可用 --max 更改）"),
        ("... ({turns} more turns, not shown: {n} steps are shown at most, change it with --max)", "...（还有 {turns} 轮未显示：最多显示 {n} 步，可用 --max 更改）"),
        ("this code changes names as it runs, and cannot be shown step by step", "这段代码在运行时会改变名字，无法一步一步显示"),
        // crates/rythme-syntax/src/suggest.rs
        ("Rythme has no `pass`: take it away; where a value is needed, `()` does nothing", "Rythme 没有 `pass`：把它去掉；需要值的地方，`()` 什么也不做"),
        ("Rythme has no `del`: take this line away, a name you no longer need can stay. To take an element out of a list: `xs = remove_at(xs 0)`; a key out of a dict: `d = remove(d key)`", "Rythme 没有 `del`：去掉这一行，不再需要的名称可以留着。要从列表中去掉一个元素：`xs = remove_at(xs 0)`；要从字典中去掉一个键：`d = remove(d key)`"),
        ("Rythme has no `{word}`: take this line away. A function can read the names of the file, but not change them: it gives the new value back, like `total = add(total 5)`", "Rythme 没有 `{word}`：去掉这一行。函数可以读取文件中的名称，但不能改变它们：它返回新值，例如 `total = add(total 5)`"),
        ("go through a list with `for x in list do ... end` (`for i in 1..10 do ... end`), work on the whole list (`map`, `filter`, `fold`), or write a recursive function. See `rythme help functional`.", "用 `for x in list do ... end` 遍历列表（`for i in 1..10 do ... end`），处理整个列表（`map`、`filter`、`fold`），或者写一个递归函数。见 `rythme help functional`。"),
        ("a loop is written `while condition do ... end`, or `for x in list do ... end` to go through a list", "循环写作 `while condition do ... end`，要遍历列表则写作 `for x in list do ... end`"),
        ("to join two lists or two texts, use `+`: `[1 2] + [3]`; for a list of lists, use `flatten`", "要连接两个列表或两个文本，请使用 `+`：`[1 2] + [3]`；对于由列表组成的列表，请使用 `flatten`"),
        ("in Rythme, this is called `{rythme}`", "在 Rythme 中，它叫 `{rythme}`"),
        ("booleans are written in lowercase: `true`", "布尔值用小写：`true`"),
        ("booleans are written in lowercase: `false`", "布尔值用小写：`false`"),
        ("Rythme has no null: use `None` for \"no value\" and `Some(x)` for a value", "Rythme 没有 null：用 `None` 表示“没有值”，用 `Some(x)` 表示有值"),
        ("in Rythme, this is called `Some`", "在 Rythme 中，它叫 `Some`"),
        ("in Rythme, an error value is written `Err(...)`", "在 Rythme 中，错误值写作 `Err(...)`"),
        ("in Rythme, a success value is written `Ok(...)`", "在 Rythme 中，成功值写作 `Ok(...)`"),
        ("Rythme has no objects: functions receive their data as arguments, like `area(shape)` or `shape.area()`", "Rythme 没有对象：函数通过参数接收数据，例如 `area(shape)` 或 `shape.area()`"),
        ("write a range with `..`: `1..10` is the list from 1 to 10 (included), and `0..10 |> step_by(2)` counts by 2", "范围用 `..` 来写：`1..10` 是从 1 到 10 的列表（包括 10），`0..10 |> step_by(2)` 则以 2 为步长计数"),
        ("use the operator `//` for a whole division: `7 // 2` is 3", "整数除法请使用运算符 `//`：`7 // 2` 等于 3"),
        ("use the operator `%` for the remainder: `7 % 3` is 1", "求余数请使用运算符 `%`：`7 % 3` 等于 1"),
        ("to put values in a text, use braces: \"total: {{x}}\"; to write a number with 2 decimals: `text(x 2)`", "要把值放进文本，请使用花括号：\"total: {{x}}\"；要把数字写成 2 位小数：`text(x 2)`"),
        ("read the whole file with `read_file(path)`, then cut it with `lines(text)`; the lines of the standard input are `input_lines()`", "用 `read_file(path)` 读取整个文件，再用 `lines(text)` 切分；标准输入的各行是 `input_lines()`"),
        ("to merge two records, write `{{..a ..b}}`: the fields of `b` replace those of `a`; for two dicts or two sets, `union(a b)`", "要合并两个记录，请写 `{{..a ..b}}`：`b` 的字段会替换 `a` 的字段；对于两个字典或两个集合，请用 `union(a b)`"),
        ("write `unwrap_or(get(x key) default)`: the value, or the default if it is missing", "请写 `unwrap_or(get(x key) default)`：得到这个值，如果缺失则得到默认值"),
        ("compute the average with `sum(list) / len(list)`", "用 `sum(list) / len(list)` 计算平均值"),
        ("`n.times do |i| ... end` is written `for i in 0..n - 1 do ... end`", "`n.times do |i| ... end` 写作 `for i in 0..n - 1 do ... end`"),
        ("to use another file, write `use other_file`, then `other_file.name`", "要使用另一个文件，请写 `use other_file`，然后 `other_file.name`"),
        ("there is no `new`: build values directly, like `{{name: \"Ada\"}}` or `Circle(2.0)`", "没有 `new`：直接构造值，例如 `{{name: \"Ada\"}}` 或 `Circle(2.0)`"),
        ("just write `name = value`: no keyword is needed, and `name = other` changes it later", "直接写 `name = value` 就行：不需要关键字，以后写 `name = other` 就能改变它"),
        ("functions are written `fn name(x) = x * 2`, and anonymous ones `fn(x) = x * 2`", "函数写作 `fn name(x) = x * 2`，匿名函数写作 `fn(x) = x * 2`"),
        (
            r#"Rythme has no classes. Describe your data with `type`:
  type Shape = Circle(radius) | Square(side)
or use a record: {{name: "Ada" age: 36}}"#,
            r#"Rythme 没有类。请用 `type` 描述你的数据：
  type Shape = Circle(radius) | Square(side)
或者使用记录：{{name: "Ada" age: 36}}"#,
        ),
        (
            r#"use `match`:
  match value
    0 -> "zero"
    _ -> "other"
  end"#,
            r#"请使用 `match`：
  match value
    0 -> "zero"
    _ -> "other"
  end"#,
        ),
        (
            r#"errors are values in Rythme: return `Ok(value)` or `Err(message)`,
then handle them with `match` or pass them on with `?`. `fail(message)` stops the program."#,
            r#"在 Rythme 中错误也是值：返回 `Ok(value)` 或 `Err(message)`，
然后用 `match` 处理它们，或者用 `?` 把它们传递出去。`fail(message)` 会停止程序。"#,
        ),
        ("for a list of Results, `all_ok(list)` gives one Result", "对于由 Result 组成的列表，`all_ok(list)` 给出一个 Result"),
        ("; to count down: `reverse(1..10)`", "；要倒着数：`reverse(1..10)`"),
        ("to read a web page, write `http_get(url)`; for a value or its default, `unwrap_or(get(x key) default)`", "要读取网页，请写 `http_get(url)`；要取一个值或它的默认值，请写 `unwrap_or(get(x key) default)`"),
        ("in Rythme, write `parse_json(text)` to read JSON, and `to_json(value)` to write it", "在 Rythme 中，读取 JSON 请写 `parse_json(text)`，写出 JSON 请写 `to_json(value)`"),
        ("an `async fn` gives a task: `await task` gives its result, and `await_all(tasks)` those of a list", "`async fn` 给出一个任务：`await task` 给出它的结果，`await_all(tasks)` 给出一个列表中所有任务的结果"),
        ("the functions of records are built in: write `keys(x)`, `values(x)`, `entries(x)`... without `Object.`", "处理记录的函数是内置的：请写 `keys(x)`、`values(x)`、`entries(x)`……不加 `Object.`"),
        ("`async fn` needs a name, at the top level of the file: `async fn load(x) = ...`, then `await load(1)`", "`async fn` 需要一个名字，并写在文件的最外层：`async fn load(x) = ...`，然后 `await load(1)`"),
        ("to use the result of a task, write `await`: `result = await task`", "要使用任务的结果，请写 `await`：`result = await task`"),
        ("to look for a pattern in a text, use `find_first(text pattern)`, `find_all` or `captures`: `rythme help regex`", "要在文本中查找一个模式，请使用 `find_first(text pattern)`、`find_all` 或 `captures`：`rythme help regex`"),
        ("a date is a record: `{{year: 2026 month: 12 day: 25}}`; `today()` and `now()` give the current one (`rythme help dates`)", "日期是记录：`{{year: 2026 month: 12 day: 25}}`；`today()` 和 `now()` 给出当前的日期（`rythme help dates`）"),
        ("JSON is built in: `parse_json(text)` and `to_json(value)`", "JSON 是内置的：`parse_json(text)` 和 `to_json(value)`"),
        ("there is no race and no time limit for tasks: `await task` waits until it is done (`http_get` gives an `Err` after 30 seconds)", "任务没有 race，也没有时间限制：`await task` 会一直等到任务完成（`http_get` 在 30 秒后给出 `Err`）"),
        ("{functions}... are built in: no `import`, no `use` (see `rythme help {topic}`)", "{functions}……是内置的：不需要 `import`，也不需要 `use`（参见 `rythme help {topic}`）"),
        ("the built-in functions need no import: `rythme help builtins`", "内置函数不需要导入：`rythme help builtins`"),
        ("coming from Python? `rythme help python`", "你用过 Python？请看 `rythme help python`"),
        ("describe your data with `type`: `type Point = Point(x y)`, or write a record: `{{x: 1 y: 2}}`", "请用 `type` 描述你的数据：`type Point = Point(x y)`，或者写一个记录：`{{x: 1 y: 2}}`"),
        // crates/rythme-vm/src/tasks.rs
        ("`{f}` expects a Task, the result of a call to an `async fn`, not {shown}", "`{f}` 需要一个 Task，即调用 `async fn` 的结果，而不是 {shown}"),
        ("define the function with `async fn`, then `await` what its call gives", "用 `async fn` 定义这个函数，然后对它的调用结果使用 `await`"),
        ("in the task awaited here", "在这里等待的任务中"),
        ("`{f}` expects a list of tasks, not {shown}", "`{f}` 需要一个任务列表，而不是 {shown}"),
        ("the task was not finished after 1 second", "任务在 1 秒后还没有完成"),
        ("the task was not finished after {seconds} seconds", "任务在 {seconds} 秒后还没有完成"),
        ("this task was cancelled", "这个任务已被取消"),
        ("a cancelled task has no result; `await_for(task seconds)` gives an `Err` instead of an error", "被取消的任务没有结果；`await_for(task 秒数)` 会给出 `Err`，而不是错误"),
        ("The call of an `async fn`; `await` gives its result, of this type.", "`async fn` 的调用；`await` 给出它的结果，类型就是这个。"),
        ("What `channel()` makes: values of this type go through it, from a task to another.", "`channel()` 创建的通道：这种类型的值从一个任务传到另一个任务。"),
        ("`{f}` expects a Channel, not {shown}", "`{f}` 需要一个 Channel，而不是 {shown}"),
        ("make it with `messages = channel()`, and give it to the tasks that use it", "用 `messages = channel()` 创建它，并把它交给使用它的任务"),
        ("`channel` expects how many values may wait in it, at least 1, not {shown}", "`channel` 需要通道中最多可等待的值的个数，至少为 1，而不是 {shown}"),
        ("without a limit: `channel()`", "没有上限：`channel()`"),
        ("a function cannot go in a channel", "函数不能通过通道传递"),
        ("a task that still runs cannot go in a channel", "仍在运行的任务不能通过通道传递"),
        ("this value has too many values inside each other to go in a channel", "这个值嵌套太深，不能通过通道传递"),
        ("send its result: `send(channel await task)`", "发送它的结果：`send(channel await task)`"),
        ("this channel is closed", "这个通道已关闭"),
        ("nothing more can be sent in it", "不能再向其中发送任何值"),
        ("call `close` after the last `send`", "在最后一个 `send` 之后调用 `close`"),
        ("nothing can receive from it any more", "再也没有谁能从中接收"),
        ("start the task that receives before this `send`, or make the channel without a limit: `channel()`", "在这个 `send` 之前启动接收的任务，或者创建没有上限的通道：`channel()`"),
        ("this waits forever: the channel is empty", "这里会永远等待：通道是空的"),
        ("this waits forever: the channel is full", "这里会永远等待：通道已满"),
        ("a task stopped with an error:", "一个任务因错误而停止："),
        ("nothing can send in it any more", "再也没有谁能向其中发送"),
        (r#"the task that sends calls `close(channel)` when it has finished;
it is started before this line, with `async fn`"#, r#"发送的任务在结束时调用 `close(channel)`；
它要在这一行之前用 `async fn` 启动"#),
        ("A channel: values go through it from a task to another while both run. `send` puts one in, `for x in channel` takes them one after the other, `close` says that no more will come. With a number, at most this many values wait in it: `send` then waits for some room.", "通道：两个任务都在运行时，值从一个任务传到另一个任务。`send` 放入一个值，`for x in channel` 依次取出，`close` 表示不会再有值。给出一个数时，最多有这么多值在其中等待：此时 `send` 会等到有空位。"),
        ("Puts a copy of a value in a channel, for the task that receives from it. When the channel has a limit and is full, waits for some room. A function or a task that still runs cannot be sent, and nothing can be sent in a closed channel.", "把一个值的副本放入通道，供接收的任务使用。通道有上限且已满时，会等到有空位。函数或仍在运行的任务不能发送，已关闭的通道不能再发送任何值。"),
        ("Takes the oldest value of a channel: `Some(value)`, or `None` when the channel is closed and empty. Waits when there is none yet. Each value is received once, by one task. To take them all, use `for x in channel`.", "取出通道中最早的值：`Some(value)`；通道已关闭且为空时给出 `None`。还没有值时会等待。每个值只被一个任务接收一次。要全部取出，请使用 `for x in channel`。"),
        ("Says that no more value will be sent in a channel: those in it can still be received, then `for x in channel` ends and `receive` gives `None`. Closing it again does nothing.", "表示不会再向通道发送值：其中的值仍可接收，之后 `for x in channel` 结束，`receive` 给出 `None`。再次关闭不会有任何作用。"),
        ("`await_first` needs at least one task: the list is empty", "`await_first` 至少需要一个任务：列表是空的"),
        ("the answer is longer than {mb} MB", "响应超过了 {mb} MB"),
        ("the program could not be loaded to run the task", "无法加载程序来运行这个任务"),
        ("an `async fn` cannot give a function as its result", "`async fn` 不能把函数作为结果"),
        // src/testing.rs
        (".", "."),
        ("the test returned `false`", "测试返回了 `false`"),
        ("use `assert_eq(actual expected)` to see the values", "用 `assert_eq(actual expected)` 查看这些值"),
        ("the test ended with {}", "测试以 {} 结束"),
        ("a test passes when it ends without error, and its value is not `false`, `Err(...)` or `None`", "测试在没有错误地结束、并且它的值不是 `false`、`Err(...)` 或 `None` 时通过"),
        (
            r#"No tests found. Write one like this:
  test "addition" = assert_eq(1 + 1 2)"#,
            r#"没有找到测试。可以这样写一个：
  test "addition" = assert_eq(1 + 1 2)"#,
        ),
        ("Running {n} test(s)", "正在运行 {n} 个测试"),
        ("Running {n} of {total} test(s)", "正在运行 {n} 个测试（共 {total} 个）"),
        ("Running {n} test(s) of {file}", "正在运行 {file} 的 {n} 个测试"),
        ("Running {n} of {total} test(s) of {file}", "正在运行 {file} 的 {n} 个测试（共 {total} 个）"),
        ("{f} file(s), ", "{f} 个文件， "),
        ("{total} test(s): {passed} passed, {failed} failed", "{total} 个测试：{passed} 个通过，{failed} 个失败"),
        (", {left_out} left out by the filter", "，{left_out} 个被过滤掉"),
        (", {broken} file(s) with errors", "，{broken} 个文件有错误"),
        ("No test name contains {}.", "没有测试的名字包含 {}。"),
        (" or ", " 或 "),
        ("{red}✗{reset} {}: the file has errors, so its tests could not run", "{red}✗{reset} {}：文件有错误，所以它的测试无法运行"),
        (
            r#"No file with tests in {}. Write a test in a `.ry` file like this:
  test "addition" = assert_eq(1 + 1 2)"#,
            r#"{} 中没有包含测试的文件。可以在一个 `.ry` 文件中这样写一个测试：
  test "addition" = assert_eq(1 + 1 2)"#,
        ),
        ("Failed tests:", "失败的测试："),
        ("`{name}` needs {what}", "`{name}` 需要{what}"),
        ("a part of the name of a test", "测试名字的一部分"),
        ("a number, or `random`", "一个数字，或者 `random`"),
        ("the seed must be a whole number of 0 or more, or `random`, not `{v}`", "种子必须是大于或等于 0 的整数，或者 `random`，不能是 `{v}`"),
        ("unknown option `{name}` for `rythme test`", "`rythme test` 的未知选项 `{name}`"),
        (
            r#"
the options are: --filter NAME, --seed N, --watch, --sandbox, --format json (see `rythme help tests`)"#,
            r#"
可用的选项有：--filter NAME、--seed N、--watch、--sandbox、--format json（参见 `rythme help tests`）"#,
        ),
        ("which file or folder? Example: rythme test my_tests.ry, or rythme test . for the files of this folder", "哪个文件或文件夹？例如：rythme test my_tests.ry，或者用 rythme test . 测试这个文件夹中的文件"),
        ("Seed: {}", "种子：{}"),
        (
            r#"
Watching {} file(s): the tests run again when one changes (Ctrl+C to stop)."#,
            r#"
正在监视 {} 个文件：其中任何一个改变时，测试都会重新运行（按 Ctrl+C 停止）。"#,
        ),
        (
            r#"
{} changed: running the tests again
"#,
            r#"
{} 已改变：重新运行测试
"#,
        ),
        // crates/rythme-vm/src/value.rs
        ("constructor", "构造器"),
        // playground/src/lib.rs
        ("✓ no problems found", "✓ 没有发现问题"),
        ("✓ no errors, {n} warning(s)", "✓ 没有错误，{n} 个警告"),
        // help pages, explanations, keywords, functions, months
        (
            r#"RYTHME IN ONE MINUTE

Rythme is a simple language, made to be read: names for values, functions,
and messages that say how to fix a mistake. Programs are files ending with
.ry.

  # A comment
  name = "World"                 # a name for a value
  print("Hello, {name}!")        # {...} inserts a value in a text
  name = input("Your name? ")    # asks, and waits for the answer: a text
  age = int(input("Your age? ")) # a number: int reads it

  fn square(x) = x * x           # a function
  print(square(4))               # 16

  total = 0
  for x in [1 2 3] do total += x # a loop; `total` gets a new value each time
  print(total)                   # 6

  [1 2 3 4]
    |> filter(is_even)           # keep the even numbers
    |> map(square)               # square each one
    |> sum                       # add them up
    |> print                     # 20

Run it:     rythme hello.ry
Check it:   rythme check hello.ry
Try code:   rythme          (interactive mode)

Rythme helps you all the time: every error says where it is, why, and how
to fix it. `rythme explain E003` explains an error code in detail."#,
            r#"一分钟了解 RYTHME

Rythme 是一门简单的语言，为便于阅读而设计：值有名字，有函数，
还有告诉你如何修正错误的消息。
程序是以 .ry 结尾的文件。

  # 一条注释
  name = "World"                 # 给一个值起名字
  print("Hello, {name}!")        # {...} 把一个值插入文本中
  name = input("Your name? ")    # 提问，并等待回答：得到一个文本
  age = int(input("Your age? ")) # 一个数：由 int 读取

  fn square(x) = x * x           # 一个函数
  print(square(4))               # 16

  total = 0
  for x in [1 2 3] do total += x # 一个循环；`total` 每次得到一个新值
  print(total)                   # 6

  [1 2 3 4]
    |> filter(is_even)           # 保留偶数
    |> map(square)               # 把每个数平方
    |> sum                       # 把它们加起来
    |> print                     # 20

运行：      rythme hello.ry
检查：      rythme check hello.ry
试验代码：  rythme          （交互模式）

Rythme 一直在帮助你：每个错误都会说明它在哪里、为什么出错，以及如何修正。
`rythme explain E003` 会详细解释一个错误代码。"#,
        ),
        (
            r#"SYNTAX

Values
  42   -7   1_000_000            whole numbers (Int), of any size
  3.14   2.0                     decimal numbers (Float)
  "hello"   "total: {x}"         texts (Text); {...} inserts a value
  true   false                   booleans (Bool)
  :ok   :error                   symbols (Symbol): a name used as a value
  [1 2 3]                        lists; commas are optional, as in REBOL
  [1 -2]   [x - 1]               a space separates values: two numbers, one subtraction
  {name: "Ada" age: 36}          records
  Some(3)   None                 a value that may be missing (Option)
  Ok(3)   Err("oops")            a result that may fail (Result)
  1..5                           the list [1 2 3 4 5]

Names
  x = 5                          a name for a value
  x = x + 1   x += 1             the name gets a new value (also -= *= /=)
  xs[0] = 9   p.age += 1         the same for a part: another name keeps its value
  [a b] = [1 2]                  take a value apart
  {name age} = person

Operators
  + - * /   // (whole division)   % (remainder)   ** (power)
  == != < <= > >=   and   or   not
  x |> f(y)                      same as f(x y): steps from left to right
  xs                             the steps may go on, each line starting with |>
    |> filter(is_even)
    |> sum
  person.name                    the field name of a record
  x.f(y)                         also the same as f(x y), when x has no field f:
  xs.filter(is_even).len         a chain of calls, from left to right

Functions
  fn double(x) = x * 2           on one line, with =
  fn greet(name)                 on several lines, finished by `end`
    message = "Hello {name}"
    print(message)               the last line gives the result
  end
  fn price(p rate = 0.2) = ...   the last parameters may have a default value
  fn(x) = x + 1                  a function without a name
  xs |> map(fn(x) = x * 2)       given to another function
  fn(x)                          on several lines, finished by `end`
    print(x)
  end
  fn adult?(p) = p.age >= 18     a name may end with ?

Conditions
  if x > 0 then print("positive")          to do something, or nothing
  if x > best then best = x                or to give a name a new value
  if x > 0 then "positive" else if x == 0 then "zero" else "negative"
  if x > 0 then                            on several lines, closed by `end`
    print("positive")
  else
    print("not positive")
  end
  if not ready then "wait" else "go"

Choosing by shape
  match list
    [] -> "empty"
    [x] -> "one element: {x}"
    [x ..rest] -> "{x}, then {len(rest)} more"
  end

Going through a list
  for x in [1 2 3] do            for each element
    print(x)
  end
  for [i x] in enumerate(xs) do print("{i}: {x}")   # on one line: no `end`

Repeating while a condition is true
  while n > 0 do
    n -= 1
  end
  if n == 5 then break           leaves the loop (a for too)
  if n == 5 then continue        goes on with its next turn

Leaving a function early
  return value                   the last line gives the result anyway

Several steps inside an expression
  do
    a = 1
    a + 1
  end

Your own types
  type Shape = Circle(radius) | Rect(width height)

Types written in the code (optional, checked by rythme check)
  fn area(w: Int h: Int) -> Int = w * h
  total: Float = 0.0
  type Box(a) = Box(value: a)    a type that takes a type: Box(Int), Box(Text)

Tests and other files
  test "double works" = assert_eq(double(2) 4)
  use geometry                   then geometry.area(2)

Comments
  # an ordinary comment
  ## a documentation comment, above a function or a type, shown by help(...)"#,
            r#"语法

值
  42   -7   1_000_000            整数（Int），任意大小
  3.14   2.0                     小数（Float）
  "hello"   "total: {x}"         文本（Text）；{...} 插入一个值
  true   false                   布尔值（Bool）
  :ok   :error                   符号（Symbol）：当作值使用的名字
  [1 2 3]                        列表；逗号可以省略，就像 REBOL
  [1 -2]   [x - 1]               空格分隔值：两个数，一个减法
  {name: "Ada" age: 36}          记录
  Some(3)   None                 可能缺失的值（Option）
  Ok(3)   Err("oops")            可能失败的结果（Result）
  1..5                           列表 [1 2 3 4 5]

名字
  x = 5                          给一个值起名字
  x = x + 1   x += 1             名字得到一个新值（还有 -= *= /=）
  xs[0] = 9   p.age += 1         对其中一部分也一样：别的名字保留它的值
  [a b] = [1 2]                  拆开一个值
  {name age} = person

运算符
  + - * /   //（整数除法）   %（余数）   **（幂）
  == != < <= > >=   and   or   not
  x |> f(y)                      等同于 f(x y)：从左到右的步骤
  xs                             步骤可以继续，每行以 |> 开头
    |> filter(is_even)
    |> sum
  person.name                    记录的字段 name
  x.f(y)                         当 x 没有字段 f 时，也等同于 f(x y)：
  xs.filter(is_even).len         链式调用，从左到右

函数
  fn double(x) = x * 2           写在一行，用 =
  fn greet(name)                 写在多行，以 `end` 结束
    message = "Hello {name}"
    print(message)               最后一行给出结果
  end
  fn price(p rate = 0.2) = ...   最后的参数可以有默认值
  fn(x) = x + 1                  没有名字的函数
  xs |> map(fn(x) = x * 2)       传给另一个函数
  fn(x)                          写在多行，以 `end` 结束
    print(x)
  end
  fn adult?(p) = p.age >= 18     名字可以以 ? 结尾

条件
  if x > 0 then print("positive")          做某件事，或者什么都不做
  if x > best then best = x                或者给一个名字赋新值
  if x > 0 then "positive" else if x == 0 then "zero" else "negative"
  if x > 0 then                            写成多行，以 `end` 结束
    print("positive")
  else
    print("not positive")
  end
  if not ready then "wait" else "go"

根据形状选择
  match list
    [] -> "empty"
    [x] -> "one element: {x}"
    [x ..rest] -> "{x}, then {len(rest)} more"
  end

遍历列表
  for x in [1 2 3] do            对每个元素
    print(x)
  end
  for [i x] in enumerate(xs) do print("{i}: {x}")   # 写在一行：不需要 `end`

只要条件为真就重复
  while n > 0 do
    n -= 1
  end
  if n == 5 then break           离开循环（for 也一样）
  if n == 5 then continue        进入下一轮

提前离开函数
  return value                   最后一行本来就会给出结果

表达式中的多个步骤
  do
    a = 1
    a + 1
  end

你自己的类型
  type Shape = Circle(radius) | Rect(width height)

写在代码中的类型（可选，由 rythme check 检查）
  fn area(w: Int h: Int) -> Int = w * h
  total: Float = 0.0
  type Box(a) = Box(value: a)    接受一个类型的类型：Box(Int)、Box(Text)

测试和其他文件
  test "double works" = assert_eq(double(2) 4)
  use geometry                   然后 geometry.area(2)

注释
  # 普通注释
  ## 文档注释，写在函数或类型上面，由 help(...) 显示"#,
        ),
        (
            r#"FUNCTIONS

Define and call
  fn add(a b) = a + b
  add(2 3)                      # 5

On several lines: the last expression is the result
  fn describe(n)
    kind = if n % 2 == 0 then "even" else "odd"
    "{n} is {kind}"
  end

One definition per case (tried in order)
  fn fib(0) = 0
  fn fib(1) = 1
  fn fib(n) = fib(n - 1) + fib(n - 2)

A default value for the last parameters
  fn greet(name greeting = "Hello") = "{greeting} {name}"
  greet("Ada")                   # "Hello Ada"
  greet("Ada" "Hi")              # "Hi Ada"
  fn box(w h = w) = w * h        # computed at each call that needs it

With a condition (a guard)
  fn sign(n) if n < 0 = "negative"
  fn sign(0) = "zero"
  fn sign(_) = "positive"

Functions are values
  double = fn(x) = x * 2
  [1 2 3] |> map(double)       # [2 4 6]
  [1 2 3] |> map(fn(x) = x + 1)

Pipes read from left to right
  "  Hello  " |> trim |> upper   # "HELLO"
  x |> f(a b)    means    f(x a b)

Method style
  "hello".upper()                # same as upper("hello")

Documentation
  ## Adds two numbers.
  fn add(a b) = a + b
  help(add)                      # shows "Adds two numbers."

Recursion without limit
  When the recursive call is the very last thing a function does, it can
  repeat millions of times:
  fn count_down(0) = print("Liftoff!")
  fn count_down(n)
    print(n)
    count_down(n - 1)
  end"#,
            r#"函数

定义和调用
  fn add(a b) = a + b
  add(2 3)                      # 5

写在多行：最后一个表达式就是结果
  fn describe(n)
    kind = if n % 2 == 0 then "even" else "odd"
    "{n} is {kind}"
  end

每种情况一个定义（按顺序尝试）
  fn fib(0) = 0
  fn fib(1) = 1
  fn fib(n) = fib(n - 1) + fib(n - 2)

最后的参数的默认值
  fn greet(name greeting = "Hello") = "{greeting} {name}"
  greet("Ada")                   # "Hello Ada"
  greet("Ada" "Hi")              # "Hi Ada"
  fn box(w h = w) = w * h        # 每次调用需要时才计算

带条件（守卫）
  fn sign(n) if n < 0 = "negative"
  fn sign(0) = "zero"
  fn sign(_) = "positive"

函数也是值
  double = fn(x) = x * 2
  [1 2 3] |> map(double)       # [2 4 6]
  [1 2 3] |> map(fn(x) = x + 1)

管道从左往右读
  "  Hello  " |> trim |> upper   # "HELLO"
  x |> f(a b)    表示    f(x a b)

方法风格
  "hello".upper()                # 等同于 upper("hello")

文档
  ## 把两个数相加。
  fn add(a b) = a + b
  help(add)                      # 显示“把两个数相加。”

没有上限的递归
  当递归调用是函数做的最后一件事时，它可以重复数百万次：
  fn count_down(0) = print("Liftoff!")
  fn count_down(n)
    print(n)
    count_down(n - 1)
  end"#,
        ),
        (
            r#"LISTS

  numbers = [3 1 2]
  numbers[0]                     # 3 (the first; -1 is the last)
  len(numbers)                   # 3
  1..5                           # [1 2 3 4 5]
  [0 ..numbers]                 # [0 3 1 2]   (.. inserts a whole list)
  numbers + [9]                  # [3 1 2 9]
  [1 -2 numbers[0]]              # [1 -2 3]: a space separates values; x - 1 subtracts

Work on the whole list (no loops needed)
  map(numbers fn(x) = x * 10)            # [30 10 20]
  filter(numbers fn(x) = x > 1)          # [3 2]
  fold(numbers 0 fn(acc x) = acc + x)  # 6
  sort(numbers)                           # [1 2 3]
  numbers |> each(fn(x) = print(x))       # prints each element

Go through a list, one element at a time
  for x in numbers do                     # the body runs for each element
    print(x)
  end
  for [i x] in enumerate(numbers) do print("{i}: {x}")

Safe access (never an error)
  first([])                      # None
  get(numbers 10)               # None

"Change" a list: you get a new list, the old one stays the same
  set_at(numbers 0 9)          # [9 1 2]
  insert_at(numbers 1 7)       # [3 7 1 2]
  remove_at(numbers -1)          # [3 1]
  copy = numbers
  copy[0] = 9                    # copy = set_at(copy 0 9)
  numbers                        # [3 1 2]

Pieces of a list
  take_while(numbers fn(x) = x > 2)      # [3]
  chunks([1 2 3 4 5] 2)              # [[1 2] [3 4] [5]]
  windows([1 2 3] 2)                   # [[1 2] [2 3]]
  0..10 |> step_by(5)                     # [0 5 10]

Take a list apart with patterns
  match numbers
    [] -> "empty"
    [first ..rest] -> "{first}, then {len(rest)} more"
  end

All the functions: rythme help builtins"#,
            r#"列表

  numbers = [3 1 2]
  numbers[0]                     # 3（第一个；-1 是最后一个）
  len(numbers)                   # 3
  1..5                           # [1 2 3 4 5]
  [0 ..numbers]                 # [0 3 1 2]   （.. 插入整个列表）
  numbers + [9]                  # [3 1 2 9]
  [1 -2 numbers[0]]              # [1 -2 3]：空格分隔值；x - 1 是减法

处理整个列表（不需要循环）
  map(numbers fn(x) = x * 10)            # [30 10 20]
  filter(numbers fn(x) = x > 1)          # [3 2]
  fold(numbers 0 fn(acc x) = acc + x)  # 6
  sort(numbers)                           # [1 2 3]
  numbers |> each(fn(x) = print(x))       # 打印每个元素

逐个遍历列表
  for x in numbers do                     # 对每个元素执行循环体
    print(x)
  end
  for [i x] in enumerate(numbers) do print("{i}: {x}")

安全访问（永远不会出错）
  first([])                      # None
  get(numbers 10)               # None

“修改”列表：你会得到一个新列表，旧列表保持不变
  set_at(numbers 0 9)          # [9 1 2]
  insert_at(numbers 1 7)       # [3 7 1 2]
  remove_at(numbers -1)          # [3 1]
  copy = numbers
  copy[0] = 9                    # copy = set_at(copy 0 9)
  numbers                        # [3 1 2]

列表的片段
  take_while(numbers fn(x) = x > 2)      # [3]
  chunks([1 2 3 4 5] 2)              # [[1 2] [3 4] [5]]
  windows([1 2 3] 2)                   # [[1 2] [2 3]]
  0..10 |> step_by(5)                     # [0 5 10]

用模式拆开列表
  match numbers
    [] -> "empty"
    [first ..rest] -> "{first}, then {len(rest)} more"
  end

所有函数：rythme help builtins"#,
        ),
        (
            r#"TEXT

  name = "Ada"
  "Hello, {name}!"               # "Hello, Ada!"  ({...} inserts any expression)
  "2 + 2 = {2 + 2}"              # "2 + 2 = 4"
  "a" + "b"   "age: " + 36       # "ab"   "age: 36"  (a text and a number make a text)
  len("été")                     # 3 (characters, accents included)
  upper("abc")   lower("ABC")   trim("  x  ")
  split("a,b,c" ",")            # ["a" "b" "c"]
  join(["a" "b"] "-")          # "a-b"
  replace("2024" "4" "5")      # "2025"
  contains("hello" "ell")       # true
  text(42)                       # "42"
  text(3.14159 2)               # "3.14" (a number with 2 decimals)
  pad_left("7" 3 "0")          # "007"  (and pad_right: to line up columns)
  char_code("A")   char(66)      # 65 and "B"
  int("42")                      # 42
  parse_int("x42")               # Err(...): a conversion that cannot crash
  trim_start("  x")   trim_end("x  ")
  words("Hi, you!")              # ["Hi" "you"]
  equals_ignore_case("Ada" "ADA")          # true
  format_number(1234.5 2)       # "1,234.50"   (with "fr": "1 234,50")
  find_all("3 cats, 12 dogs" "[0-9]+")     # ["3" "12"]  (regexes: rythme help regex)

Special characters: \n (new line), \t (tab), \r (carriage return),
\0 (null character), \" (quote), \\ (backslash), \{ and \} (braces, because
{ starts an insertion), \u{e9} (any character by its Unicode number: é)."#,
            r#"文本

  name = "Ada"
  "Hello, {name}!"               # "Hello, Ada!"  （{...} 可以插入任何表达式）
  "2 + 2 = {2 + 2}"              # "2 + 2 = 4"
  "a" + "b"   "age: " + 36       # "ab"   "age: 36"  （文本加上数，得到文本）
  len("été")                     # 3（字符数，带重音的字母也算一个）
  upper("abc")   lower("ABC")   trim("  x  ")
  split("a,b,c" ",")            # ["a" "b" "c"]
  join(["a" "b"] "-")          # "a-b"
  replace("2024" "4" "5")      # "2025"
  contains("hello" "ell")       # true
  text(42)                       # "42"
  text(3.14159 2)               # "3.14"（保留 2 位小数的数字）
  pad_left("7" 3 "0")          # "007"  （还有 pad_right：用来对齐列）
  char_code("A")   char(66)      # 65 和 "B"
  int("42")                      # 42
  parse_int("x42")               # Err(...)：不会崩溃的转换
  trim_start("  x")   trim_end("x  ")
  words("Hi, you!")              # ["Hi" "you"]
  equals_ignore_case("Ada" "ADA")          # true
  format_number(1234.5 2)       # "1,234.50"   （用 "fr"："1 234,50"）
  find_all("3 cats, 12 dogs" "[0-9]+")     # ["3" "12"]  （正则表达式：rythme help regex）

特殊字符：\n（换行）、\t（制表符）、\r（回车）、\0（空字符）、\"（引号）、
\\（反斜杠）、\{ 和 \}（花括号，因为 { 会开始一个插入）、
\u{e9}（用 Unicode 编号表示的任意字符：é）。"#,
        ),
        (
            r#"RECORDS

A record groups named values:
  ada = {name: "Ada" born: 1815}
  ada.name                       # "Ada"
  ada["name"]                    # "Ada"

Records never change: build a new one from an old one
  older = {..ada born: 1816}    # same fields, `born` replaced
  older.born = 1817              # older = {..older born: 1817}

Take apart
  {name born} = ada
  fn greet({name}) = "Hello {name}"

Useful functions
  keys(ada)   values(ada)   contains(ada "name")   get(ada "x")   put(ada "x" 1)
  entries(ada)                   # [["name" "Ada"] ["born" 1815]]
  from_entries([["x" 1]])       # {x: 1}

Records as dictionaries
  counts = {apple: 2}
  put(counts "pear" 5)         # {apple: 2 pear: 5}
  map_values(counts fn(n) = n * 10)      # {apple: 20}
  group_by(["a" "b" "a"] fn(x) = x) |> map_values(len)   # {a: 2 b: 1}
  For keys that are not names (numbers, lists...), use a dict: rythme help dicts

JSON, the format of data on the web
  parse_json(text)               # Ok(...): objects become records, arrays lists
  to_json(value)                 # the text, ready to save with write_file"#,
            r#"记录

记录把有名字的值组合在一起：
  ada = {name: "Ada" born: 1815}
  ada.name                       # "Ada"
  ada["name"]                    # "Ada"

记录永远不会改变：从旧记录构造一个新记录
  older = {..ada born: 1816}    # 相同的字段，替换了 `born`
  older.born = 1817              # older = {..older born: 1817}

拆开
  {name born} = ada
  fn greet({name}) = "Hello {name}"

有用的函数
  keys(ada)   values(ada)   contains(ada "name")   get(ada "x")   put(ada "x" 1)
  entries(ada)                   # [["name" "Ada"] ["born" 1815]]
  from_entries([["x" 1]])       # {x: 1}

把记录当作字典
  counts = {apple: 2}
  put(counts "pear" 5)         # {apple: 2 pear: 5}
  map_values(counts fn(n) = n * 10)      # {apple: 20}
  group_by(["a" "b" "a"] fn(x) = x) |> map_values(len)   # {a: 2 b: 1}
  如果键不是名字（数字、列表……），请使用字典：rythme help dicts

JSON，网络上的数据格式
  parse_json(text)               # Ok(...)：对象变成记录，数组变成列表
  to_json(value)                 # 文本，可以直接用 write_file 保存"#,
        ),
        (
            r#"DICTIONARIES AND SETS

A dict (dictionary) gives a value for each key. Keys can be any value but
functions: numbers, texts, lists, records... They are always sorted,
whatever the order they were added in (a record keeps the order it is
written in).
  ages = dict([["Alan" 41] ["Ada" 36]])
  ages                           # dict("Ada" => 36 "Alan" => 41)
  ages["Ada"]                    # 36 (an error if the key is missing)
  get(ages "Bob")               # None: an Option, never an error
  grid = dict([[[0 0] "start"]])   # a list as a key
  dict({x: 1})                   # from a record: dict("x" => 1)

Dicts never change: functions give a new one, quickly (in O(log n))
  put(ages "Bob" 20)           # added (or replaced)
  ages["Bob"] = 20               # ages = put(ages "Bob" 20)
  remove(ages "Ada")            # without this key
  contains(ages "Ada")   len(ages)   keys(ages)   values(ages)   entries(ages)
  map_values(ages fn(n) = n + 1)
  filter(ages fn(name age) = age > 40)   # f receives the key and the value
  for name age in ages do print(name age) end   # filter and reject too
  union(a b)                    # both; for a key in both, b's value wins

A set holds values without repetition, in order.
  s = set([3 1 3])             # set(1 3)
  contains(s 3)   push(s 5)   remove(s 1)   len(s)   values(s)   # values: a list
  union(a b)   intersection(a b)   difference(a b)   is_subset(a b)
  filter(s is_odd)   map(s fn(x) = x * 10)

Dicts and sets compare with == and <, and print as dict(k => v ...) and
set(a b ...). `to_json` writes a dict whose keys are all texts (or all symbols) as an
object, a set as an array; `dict(parse_json(text)?)` reads an object back."#,
            r#"字典和集合

字典（dict）为每个键给出一个值。键可以是除函数以外的任何值：数字、文本、
列表、记录……它们总是排好序的，不管添加时的顺序如何（记录则保持书写时的
顺序）。
  ages = dict([["Alan" 41] ["Ada" 36]])
  ages                           # dict("Ada" => 36 "Alan" => 41)
  ages["Ada"]                    # 36（如果键不存在则出错）
  get(ages "Bob")               # None：一个 Option，永远不会出错
  grid = dict([[[0 0] "start"]])   # 用列表作为键
  dict({x: 1})                   # 从记录创建：dict("x" => 1)

字典永远不会改变：函数会很快地给出一个新字典（O(log n)）
  put(ages "Bob" 20)           # 添加（或替换）
  ages["Bob"] = 20               # ages = put(ages "Bob" 20)
  remove(ages "Ada")            # 去掉这个键
  contains(ages "Ada")   len(ages)   keys(ages)   values(ages)   entries(ages)
  map_values(ages fn(n) = n + 1)
  filter(ages fn(name age) = age > 40)   # f 接收键和值
  for name age in ages do print(name age) end   # filter 和 reject 也一样
  union(a b)                    # 两者合并；两边都有的键取 b 的值

集合保存不重复的值，并按顺序排列。
  s = set([3 1 3])             # set(1 3)
  contains(s 3)   push(s 5)   remove(s 1)   len(s)   values(s)   # values：一个列表
  union(a b)   intersection(a b)   difference(a b)   is_subset(a b)
  filter(s is_odd)   map(s fn(x) = x * 10)

字典和集合可以用 == 和 < 比较，打印出来是 dict(k => v ...) 和 set(a b ...)。
`to_json` 会把键全是文本（或全是符号）的字典写成对象，把集合写成数组；
`dict(parse_json(text)?)` 可以把对象读回来。"#,
        ),
        (
            r#"YOUR OWN TYPES

A type lists the possible shapes of a value:
  type Shape = Circle(radius) | Rect(width height) | Empty

  c = Circle(2.0)
  c.radius                       # 2.0

Handle each shape with match
  fn area(shape) = match shape
    Circle(r) -> pi * r * r
    Rect(w h) -> w * h
    Empty -> 0
  end

Or with one definition per shape
  fn perimeter(Circle(r)) = 2 * pi * r
  fn perimeter(Rect(w h)) = 2 * (w + h)
  fn perimeter(Empty) = 0

If you forget a shape, `rythme check` tells you which one.

A type can contain itself (trees...):
  type Tree = Leaf | Node(left value right)"#,
            r#"你自己的类型

类型列出一个值可能的形状：
  type Shape = Circle(radius) | Rect(width height) | Empty

  c = Circle(2.0)
  c.radius                       # 2.0

用 match 处理每种形状
  fn area(shape) = match shape
    Circle(r) -> pi * r * r
    Rect(w h) -> w * h
    Empty -> 0
  end

或者每种形状一个定义
  fn perimeter(Circle(r)) = 2 * pi * r
  fn perimeter(Rect(w h)) = 2 * (w + h)
  fn perimeter(Empty) = 0

如果你漏掉了某种形状，`rythme check` 会告诉你是哪一种。

类型可以包含它自己（树……）：
  type Tree = Leaf | Node(left value right)"#,
        ),
        (
            r#"MATCH AND PATTERNS

`match` compares a value with patterns, in order, and gives the result of the
first one that fits:

  fn describe(x) = match x
    0 -> "zero"
    1 | 2 | 3 -> "small"
    n if n < 0 -> "negative"
    _ -> "big"
  end

Patterns
  42   "text"   true             exactly this value
  1..9   -5..-1   0.0..0.5       a number from the first to the second, both included
  "Mr " + name                   a text that starts with "Mr "; name is the rest
  x                              anything, named x
  _                              anything, ignored
  Some(x)   Circle(r)            a constructor and what it contains
  []   [a b]    [first ..rest]  lists, by shape
  {name age}                     a record with these fields
  p if condition                 a pattern and a condition (guard)
  a | b                          one pattern or the other

Patterns work everywhere a name is given:
  [x y] = [1 2]
  fn head_or_zero([]) = 0
  fn head_or_zero([x ..]) = x"#,
            r#"MATCH 和模式

`match` 把一个值按顺序与各个模式比较，给出第一个匹配的模式的结果：

  fn describe(x) = match x
    0 -> "zero"
    1 | 2 | 3 -> "small"
    n if n < 0 -> "negative"
    _ -> "big"
  end

模式
  42   "text"   true             正好是这个值
  1..9   -5..-1   0.0..0.5       从第一个数到第二个数之间的数，两端都包括
  "Mr " + name                   以 "Mr " 开头的文本；name 是剩下的部分
  x                              任意值，命名为 x
  _                              任意值，忽略
  Some(x)   Circle(r)            一个构造器及其内容
  []   [a b]    [first ..rest]  列表，按形状匹配
  {name age}                     带有这些字段的记录
  p if condition                 一个模式加一个条件（守卫）
  a | b                          这个模式或那个模式

凡是给出名字的地方都可以使用模式：
  [x y] = [1 2]
  fn head_or_zero([]) = 0
  fn head_or_zero([x ..]) = x"#,
        ),
        (
            r#"ERRORS ARE VALUES (Option, Result, ?)

Rythme has no null and no exceptions. A value that may be missing is an
Option: Some(value) or None. An operation that may fail gives a Result:
Ok(value) or Err(message). `rythme check` warns when an error is lost.

  fn divide(a b) = if b == 0 then Err("division by zero") else Ok(a / b)

  match divide(10 2)
    Ok(x) -> print("result: {x}")
    Err(e) -> print("error: {e}")
  end

The ? operator: take the value, or stop and pass the error on
  fn average(a b)
    x = parse_float(a)?          # if this is Err(...), average returns it
    y = parse_float(b)?
    Ok((x + y) / 2)            # its own value goes in Ok(...)
  end
  print(unwrap(average("4" "8")))   # 6.0, or stops with the reason

Quick tools
  unwrap_or(get(list 5) 0)     # the value, or a default
  unwrap(Some(3))                # 3 (stops the program on None or Err)
  is_some(x)   is_none(x)   is_ok(x)   is_err(x)
  map(Some(2) fn(x) = x * 10)   # Some(20)
  ok_or(get(person "age") "no age")   # Err("no age") if missing: ready for ?
  and_then(x f)                 # one more step that may fail
  map_err(r fn(e) = "config: {e}")     # explain an error better

To stop the whole program: fail("message")."#,
            r#"错误也是值（Option、Result、?）

Rythme 没有 null，也没有异常。可能缺失的值是 Option：Some(value) 或 None。
可能失败的操作给出 Result：Ok(value) 或 Err(message)。
如果一个错误丢失了，`rythme check` 会发出警告。

  fn divide(a b) = if b == 0 then Err("division by zero") else Ok(a / b)

  match divide(10 2)
    Ok(x) -> print("result: {x}")
    Err(e) -> print("error: {e}")
  end

? 运算符：取出值，或者停下来把错误传递出去
  fn average(a b)
    x = parse_float(a)?          # 如果这是 Err(...)，average 就返回它
    y = parse_float(b)?
    Ok((x + y) / 2)            # 它自己的值放在 Ok(...) 里
  end
  print(unwrap(average("4" "8")))   # 6.0，或者停止并说明原因

便捷工具
  unwrap_or(get(list 5) 0)     # 这个值，或者一个默认值
  unwrap(Some(3))                # 3（遇到 None 或 Err 时停止程序）
  is_some(x)   is_none(x)   is_ok(x)   is_err(x)
  map(Some(2) fn(x) = x * 10)   # Some(20)
  ok_or(get(person "age") "no age")   # 缺失时为 Err("no age")：可以直接用 ?
  and_then(x f)                 # 再加一个可能失败的步骤
  map_err(r fn(e) = "config: {e}")     # 把错误解释得更清楚

要停止整个程序：fail("message")。"#,
        ),
        (
            r#"LOOPS, AND THE FUNCTIONS THAT REPLACE THEM

A value never changes in Rythme: `push(list 4)` gives a new list, and the
old one stays as it is. A name, however, can be given a new value, and a
loop does it again and again:

  total = 0
  for x in numbers do total += x * x    # total = total + x * x

  n = 27
  steps = 0
  while n != 1 do                       # while the condition is true
    n = if n % 2 == 0 then n // 2 else 3 * n + 1
    steps += 1
  end

  fn first_negative(xs)
    for [i x] in enumerate(xs) do
      if x < 0 then return i            # leaves the function at once
    end
    -1
  end

A loop whose body follows `do` on the same line is complete without `end`.
On one line, a branch of an `if` may give a value to a name too:

  best = 0
  for x in numbers do
    if x > best then best = x
  end

`break` leaves the nearest loop, and `continue` goes on with its next turn:

  for x in numbers do
    if x < 0 then continue
    if x > 100 then break
    print(x)
  end

A part of a value is changed through a name, and only this name changes:

  scores[0] = 9                         # scores = set_at(scores 0 9)
  game.player.score += 1
  ages["Ada"] = 36                      # ages = put(ages "Ada" 36)

Many loops are one function of the library, which says what is done rather
than how:

A loop that transforms:   map(list f)
A loop that selects:      filter(list f)
A loop that accumulates:  fold(list start f)   or sum, product
Running totals:           scan(list start f)
A loop that searches:     find, any, all, index_of, min_by, max_by
A loop that stops early:  take_while(list f)

  total = numbers |> map(fn(x) = x * x) |> sum

What stays true everywhere: a function cannot change the names of the code
that calls it. It gives a value back, and the caller keeps it. A function
that only uses its arguments always gives the same result for the same ones,
which makes programs easy to read, test and trust:

  fn older(person) = {..person age: person.age + 1}
  ada = older(ada)
  list = push(list 4)"#,
            r#"循环，以及可以代替它们的函数

在 Rythme 中，值永远不会改变：`push(list 4)` 给出一个新列表，旧列表保持
原样。不过，名字可以得到一个新值，而循环就是一遍又一遍地这样做：

  total = 0
  for x in numbers do total += x * x    # total = total + x * x

  n = 27
  steps = 0
  while n != 1 do                       # 只要条件为真
    n = if n % 2 == 0 then n // 2 else 3 * n + 1
    steps += 1
  end

  fn first_negative(xs)
    for [i x] in enumerate(xs) do
      if x < 0 then return i            # 立刻离开函数
    end
    -1
  end

循环体紧跟在 `do` 后面、写在同一行的循环，不需要 `end` 就已经完整。
写在一行时，`if` 的一个分支也可以给名字赋值：

  best = 0
  for x in numbers do
    if x > best then best = x
  end

`break` 离开最近的循环，`continue` 进入它的下一轮：

  for x in numbers do
    if x < 0 then continue
    if x > 100 then break
    print(x)
  end

值的一部分通过名字来改变，而且只有这个名字改变：

  scores[0] = 9                         # scores = set_at(scores 0 9)
  game.player.score += 1
  ages["Ada"] = 36                      # ages = put(ages "Ada" 36)

许多循环其实就是库里的一个函数，它说的是做什么，而不是怎么做：

转换的循环：              map(list f)
筛选的循环：              filter(list f)
累加的循环：              fold(list start f)   或 sum、product
累计和：                  scan(list start f)
查找的循环：              find, any, all, index_of, min_by, max_by
提前停止的循环：          take_while(list f)

  total = numbers |> map(fn(x) = x * x) |> sum

有一点在任何地方都成立：函数不能改变调用它的代码中的名字。它返回一个值，
由调用者保存。只使用自己参数的函数，对同样的参数总是给出同样的结果，
程序也就容易阅读、测试和信任：

  fn older(person) = {..person age: person.age + 1}
  ada = older(ada)
  list = push(list 4)"#,
        ),
        (
            r#"TESTS

Write tests next to your code:
  fn double(x) = x * 2

  test "double of 2 is 4" = assert_eq(double(2) 4)

  test "several checks"
    assert_eq(double(0) 0)
    assert(double(-1) < 0 "should stay negative")
  end

Run them:
  rythme test my_file.ry            the tests of one file
  rythme test .                     of every .ry file of a folder (and below)
  rythme test . --filter double     only the tests whose name contains "double"
  rythme test . --watch             again each time a file changes (Ctrl+C stops)
  rythme test my_file.ry -- a b     with `args()` giving ["a" "b"]
  rythme test                       in a project: its files with tests

While testing, top-level expressions such as print(...) are not run: the
definitions are loaded, then each test runs. (A loop or an `if` that changes a
name does run, without showing anything, unless it uses `input`, `sleep`,
`exit`, files or the web.) A test passes if it ends without error, and its
value is not false, Err(...) or None. The summary gives the counts and the
time; the exit code is 0 when every test passes.

Property tests: check that something holds for many values
  test "reversing twice gives the list back" =
    check_all(fn(l) = reverse(reverse(l)) == l lists_of(ints()))

Generators: ints(min max), floats(min max), texts(max_length), bools(),
lists_of(generator max_length), one_of(list), records_of({x: ints() y: texts()}).
`sample(generator)` shows what one gives. When a value makes the property
false, it is simplified (shrinking) and shown with the seed that made it: the
same values come back on every run, and `--seed N` tries others
(`--seed random` picks one)."#,
            r#"测试

把测试写在代码旁边：
  fn double(x) = x * 2

  test "double of 2 is 4" = assert_eq(double(2) 4)

  test "several checks"
    assert_eq(double(0) 0)
    assert(double(-1) < 0 "should stay negative")
  end

运行测试：
  rythme test my_file.ry            一个文件的测试
  rythme test .                     一个文件夹（及其子文件夹）中所有 .ry 文件的测试
  rythme test . --filter double     只运行名字包含 "double" 的测试
  rythme test . --watch             每次有文件改变时重新运行（按 Ctrl+C 停止）
  rythme test my_file.ry -- a b     让 `args()` 给出 ["a" "b"]
  rythme test                       在项目中：运行项目里带测试的文件

测试时，最外层的表达式（例如 print(...)）不会运行：先加载定义，然后运行每个
测试。（改变名字的循环或 `if` 会运行，但不显示任何内容；
使用 `input`、`sleep`、`exit`、文件或网络的除外。）
测试在没有错误地结束、并且它的值不是 false、Err(...) 或 None 时通过。
摘要会给出数量和时间；所有测试都通过时退出码为 0。

属性测试：检查某个性质对许多值都成立
  test "reversing twice gives the list back" =
    check_all(fn(l) = reverse(reverse(l)) == l lists_of(ints()))

生成器：ints(min max)、floats(min max)、texts(max_length)、bools()、
lists_of(generator max_length)、one_of(list)、records_of({x: ints() y: texts()})。
`sample(generator)` 会显示一个生成器给出的值。当某个值让性质不成立时，它会被
简化（shrinking），并和产生它的种子一起显示：每次运行都会得到同样的值，
`--seed N` 会尝试其他值（`--seed random` 随机选一个）。"#,
        ),
        (
            r#"EXERCISES

Rythme comes with 36 graded exercises for a first course, from the first
values to recursion, lists, records, types, Option, Result and tests, then six
about artificial intelligence (31 to 36: vectors, statistics, a neuron,
gradient descent, nearest neighbours, minimax). Each one is a file with a
statement, hints, the functions to write and their tests.

  rythme exercise list              the exercises, from ★☆☆ (easy) to ★★★
  rythme exercise start 7           copies exercise 7 into the current folder
  rythme exercise check 07-recursion.ry
                                    runs its tests, and says what to do next

In the file, replace each fail("to do") with your code; do not change the
tests. `rythme test file.ry` runs the tests too. The exercises follow the
language of the messages (`rythme --lang es exercise start 7`); the folder
docs/exercises of the repository of Rythme has them in English and French."#,
            r#"练习

Rythme 自带 36 个分级练习，适合入门课程，内容从最初的值到递归、列表、记录、
类型、Option、Result 和测试，最后六个关于人工智能（31 到 36：向量、统计、
神经元、梯度下降、最近邻、极小化极大）。每个练习都是一个文件，包含题目、
提示、要编写的函数以及它们的测试。

  rythme exercise list              列出练习，难度从 ★☆☆（简单）到 ★★★
  rythme exercise start 7           把练习 7 复制到当前文件夹
  rythme exercise check 07-recursion.ry
                                    运行它的测试，并告诉你下一步做什么

在文件中，把每个 fail("待完成") 替换成你的代码；不要修改测试。
`rythme test file.ry` 也会运行这些测试。练习使用消息的语言
（`rythme --lang zh exercise start 7`）；Rythme 仓库的 docs/exercises
文件夹中有它们的英文版和法文版。"#,
        ),
        (
            r#"SEVERAL FILES

To read and write files from a program: rythme help system.

  # geometry.ry
  ## Area of a rectangle.
  fn area(w h) = w * h
  fn _check(x) = x >= 0          # private: starts with `_`

  # main.ry
  use geometry                    # the file geometry.ry, next to main.ry
  print(geometry.area(2 3))      # 6

`use geometry` gives the definitions of geometry.ry through its name:
`geometry.area`, `geometry.Circle(1)`, and in a `match`, `geometry.Circle(r)`.
So you always see where a name comes from. A file in a folder:
`use shapes/circle`, then `circle.perimeter(1)`. Another name:
`use geometry as geo`, then `geo.area(2 3)`. Names starting with `_` stay
private to their file.

The path is relative to the folder of the file that contains `use`. Each file
runs only once. Rythme says which file defines a name you forgot to use.

Older form: `use "geometry.ry"` (with quotes) gives its definitions directly,
as `area(2 3)`; prefer `use geometry`."#,
            r#"多个文件

要在程序中读写文件：rythme help system。

  # geometry.ry
  ## Area of a rectangle.
  fn area(w h) = w * h
  fn _check(x) = x >= 0          # 私有：以 `_` 开头

  # main.ry
  use geometry                    # 文件 geometry.ry，和 main.ry 在同一位置
  print(geometry.area(2 3))      # 6

`use geometry` 通过名字提供 geometry.ry 的定义：`geometry.area`、
`geometry.Circle(1)`，在 `match` 中则是 `geometry.Circle(r)`。这样你总能
看出一个名字来自哪里。文件夹中的文件：`use shapes/circle`，然后
`circle.perimeter(1)`。换一个名字：`use geometry as geo`，然后
`geo.area(2 3)`。以 `_` 开头的名字只在它自己的文件中可见。

路径是相对于包含 `use` 的文件所在的文件夹。每个文件只运行一次。
如果你忘了 `use` 某个文件，Rythme 会告诉你是哪个文件定义了那个名字。

旧的写法：`use "geometry.ry"`（带引号）会直接提供它的定义，例如 `area(2 3)`；
推荐使用 `use geometry`。"#,
        ),
        (
            r#"FILES AND THE SYSTEM

Every function that touches the system returns a Result: Ok(...), or
Err(message) with a message that says what went wrong.

Files and folders (relative paths start in the current folder)
  read_file("notes.txt")         # Ok("...") or Err("file not found: notes.txt")
  unwrap(write_file("out.txt" "hi"))       # replaces the content
  unwrap(append_file("log.txt" "done\n"))  # adds at the end
  file_exists("notes.txt")       # true or false
  file_info("notes.txt")         # Ok({is_folder: false size: 11}), in bytes
  list_folder(".")               # Ok(["notes.txt" "photos"]), in order
  unwrap(create_folder("backup/2024"))     # with the missing folders around it
  delete_file("old.txt")         # Ok(()); never a folder
  copy_file("a.txt" "b.txt")     # or a folder; move_file moves or renames it
  find_files("." "*.txt")        # Ok(["a.txt" "2024/b.txt"]), at every level
  read_bytes("cat.png")          # Ok([137 80 ...]); write_bytes writes them
  current_folder()               # Ok("/home/ada"); temp_folder() makes a new one

Other programs (rythme help other_languages)
  run("git log -3")              # Ok(what it wrote) or Err(message)
  ask("mean.py" [1 2 3])         # sends and receives values in JSON

Paths that work on Linux, macOS and Windows
  join_path(["data" "notes.txt"])       # "data/notes.txt"
  split_path("/home/ada/notes.txt")      # ["/" "home" "ada" "notes.txt"]
  split_path("C:\\Users\\ada")           # ["C:\\" "Users" "ada"]

The command line: rythme tool.ry --verbose --name=Ada notes.txt
  args()                         # ["--verbose" "--name=Ada" "notes.txt"]
  options()                      # Ok({args: ["notes.txt"] verbose: true name: "Ada"})
  opts = unwrap(options())
  name = unwrap_or(get(opts "name") "World")   # an option that may be missing
  env("HOME")                    # Some("/home/ada") or None

The standard input: rythme count.ry < names.txt
  input("Name? ")                # one line
  input_lines()                  # Ok(["Ada" "Alan"]): every line until the end

Exit codes, for the scripts that run your program
  0    everything went well (also at the end of the program)
  1    an error in the program: syntax, check, while running, failed test
  2    a wrong use of the command (unknown command or option)
  101  an internal error of Rythme (a bug, to report)
  exit(code)                     # stops now with this code, from 0 to 255

In the playground, in the browser, there are no files and no input: these
functions give Err("... is not available in the browser ...")."#,
            r#"文件和系统

所有接触系统的函数都返回 Result：Ok(...)，或者带有说明出错原因的
消息的 Err(message)。

文件和文件夹（相对路径从当前文件夹开始）
  read_file("notes.txt")         # Ok("...") 或 Err("找不到文件：notes.txt")
  unwrap(write_file("out.txt" "hi"))       # 替换原有内容
  unwrap(append_file("log.txt" "done\n"))  # 添加到末尾
  file_exists("notes.txt")       # true 或 false
  file_info("notes.txt")         # Ok({is_folder: false size: 11})，单位是字节
  list_folder(".")               # Ok(["notes.txt" "photos"])，按顺序排列
  unwrap(create_folder("backup/2024"))     # 同时创建缺少的上级文件夹
  delete_file("old.txt")         # Ok(())；从不删除文件夹
  copy_file("a.txt" "b.txt")     # 或一个文件夹；move_file 移动它或给它改名
  find_files("." "*.txt")        # Ok(["a.txt" "2024/b.txt"]), 包括所有层级
  read_bytes("cat.png")          # Ok([137 80 ...]); write_bytes 写入字节
  current_folder()               # Ok("/home/ada"); temp_folder() 创建一个新的

其他程序（rythme help other_languages）
  run("git log -3")              # Ok(它写出的内容) 或 Err(消息)
  ask("mean.py" [1 2 3])         # 以 JSON 发送和接收值

在 Linux、macOS 和 Windows 上都能用的路径
  join_path(["data" "notes.txt"])       # "data/notes.txt"
  split_path("/home/ada/notes.txt")      # ["/" "home" "ada" "notes.txt"]
  split_path("C:\\Users\\ada")           # ["C:\\" "Users" "ada"]

命令行：rythme tool.ry --verbose --name=Ada notes.txt
  args()                         # ["--verbose" "--name=Ada" "notes.txt"]
  options()                      # Ok({args: ["notes.txt"] verbose: true name: "Ada"})
  opts = unwrap(options())
  name = unwrap_or(get(opts "name") "World")   # 一个可能缺失的选项
  env("HOME")                    # Some("/home/ada") 或 None

标准输入：rythme count.ry < names.txt
  input("Name? ")                # 一行
  input_lines()                  # Ok(["Ada" "Alan"])：直到结尾的所有行

退出码，供运行你的程序的脚本使用
  0    一切正常（程序结束时也是如此）
  1    程序中有错误：语法、检查、运行时错误、测试失败
  2    命令用错了（未知命令或选项）
  101  Rythme 的内部错误（一个缺陷，请报告）
  exit(code)                     # 立即以这个代码停止，范围是 0 到 255

在浏览器中的在线试玩（playground）里，没有文件也没有输入：这些函数会给出
Err("... is not available in the browser ...")。"#,
        ),
        (
            r#"PROJECTS AND PACKAGES

  rythme new hello        # a folder hello/ with a new project:
                          #   rythme.toml, src/main.ry, src/greeting.ry,
                          #   tests/greeting_test.ry, README.md, .gitignore,
                          #   AGENTS.md (for AI assistants)
  cd hello
  rythme run              # runs the program: `entry` of rythme.toml
  rythme run -- a b       # the same, with the arguments a and b
  rythme test             # runs the files with tests of src/ and tests/
  rythme check            # checks every file; also `rythme fmt`, `rythme doc`
  rythme build            # makes one program to give away

rythme.toml describes the project:

  name = "hello"
  version = "0.1.0"
  entry = "src/main.ry"
  rythme = "4.1"          # the oldest Rythme that can run it (optional)

  [dependencies]
  mathlib = { git = "https://github.com/someone/mathlib", tag = "v1.0.0" }
  tools = { path = "../tools" }
  plot = { version = "^1.2.0" }

A dependency comes from git, at a `tag` or a `commit`, from a folder, or
from a registry (a range of versions: `rythme help packages`).
`rythme install` downloads them and writes rythme.lock, the exact commit
or version of each one: keep it with the project, so that everyone gets the
same code. Then:

  use mathlib/vectors       # the file src/vectors.ry of mathlib
  use mathlib               # its program, the `entry` of its rythme.toml
  use hello/greeting        # a file of the project itself, from tests/

A file next to the one that contains `use` comes first. Downloaded packages
are kept in ~/.rythme/packages (or RYTHME_HOME/packages). Finding packages
by name and sharing yours: `rythme help packages`."#,
            r#"项目和包

  rythme new hello        # 创建一个文件夹 hello/，其中是一个新项目：
                          #   rythme.toml、src/main.ry、src/greeting.ry、
                          #   tests/greeting_test.ry、README.md、.gitignore、
                          #   AGENTS.md（供 AI 助手使用）
  cd hello
  rythme run              # 运行程序：rythme.toml 中的 `entry`
  rythme run -- a b       # 同上，并传入参数 a 和 b
  rythme test             # 运行 src/ 和 tests/ 中带测试的文件
  rythme check            # 检查所有文件；还有 `rythme fmt`、`rythme doc`
  rythme build            # 制作一个可以分发的程序

rythme.toml 描述了这个项目：

  name = "hello"
  version = "0.1.0"
  entry = "src/main.ry"
  rythme = "4.1"          # 能运行它的最旧的 Rythme 版本（可不写）

  [dependencies]
  mathlib = { git = "https://github.com/someone/mathlib", tag = "v1.0.0" }
  tools = { path = "../tools" }
  plot = { version = "^1.2.0" }

依赖来自 git（指定一个 `tag` 或一个 `commit`）、来自一个文件夹，
或者来自注册表（一个版本范围：`rythme help packages`）。
`rythme install` 会下载它们，并写入 rythme.lock，记录每个依赖的确切
提交或版本：请把它和项目放在一起，让每个人都得到相同的代码。然后：

  use mathlib/vectors       # mathlib 的文件 src/vectors.ry
  use mathlib               # 它的程序，即它的 rythme.toml 中的 `entry`
  use hello/greeting        # 项目自己的一个文件，在 tests/ 中使用

与包含 `use` 的文件在同一位置的文件优先。下载的包保存在
~/.rythme/packages（或 RYTHME_HOME/packages）中。按名字查找包、
分享你的包：`rythme help packages`。"#,
        ),
        (
            r#"DATES AND TIMES

A date is a record: {year month day}, with hour, minute and second for a
moment of the day, and offset (minutes ahead of UTC) when it is known.
  today()                        # {year: 2026 month: 10 day: 18}
  now()                          # {year: 2026 ... hour: 14 minute: 5 second: 9 offset: 120}
  birthday = {year: 1815 month: 12 day: 10}
  birthday.year                  # 1815

Text and back, in the ISO 8601 form
  parse_date("2024-02-29")       # Ok({year: 2024 month: 2 day: 29})
  parse_date("2024-02-30")       # Err("... February 2024 ...")
  parse_date("2024-02-29T13:05:00+01:00")    # with a time and an offset
  format_date({year: 2024 month: 2 day: 29 hour: 9})   # "2024-02-29T09:00:00"

Calendar arithmetic (leap years and month lengths included)
  add_days({year: 2024 month: 2 day: 28} 1)     # {year: 2024 month: 2 day: 29}
  add_seconds(now() 3600)       # in one hour
  days_between(today() {year: 2027 month: 1 day: 1})   # days left
  seconds_between(a b)          # negative when b is before a
  day_of_week(today())           # 1 = Monday ... 7 = Sunday
  days_in_month(2023 2)         # 28
  is_leap_year(2000)             # true
  is_date({year: 2023 month: 2 day: 29})   # false

A date that does not exist stops the functions with E023, which says why.
The local offset comes from the system (UTC when it does not tell); time()
gives seconds since 1970 as a Float, to measure durations."#,
            r#"日期和时间

日期是一个记录：{year month day}，表示一天中的某个时刻时还有 hour、minute
和 second，已知时差时还有 offset（比 UTC 快的分钟数）。
  today()                        # {year: 2026 month: 10 day: 18}
  now()                          # {year: 2026 ... hour: 14 minute: 5 second: 9 offset: 120}
  birthday = {year: 1815 month: 12 day: 10}
  birthday.year                  # 1815

与 ISO 8601 格式的文本互相转换
  parse_date("2024-02-29")       # Ok({year: 2024 month: 2 day: 29})
  parse_date("2024-02-30")       # Err("... 2024年2月 ...")
  parse_date("2024-02-29T13:05:00+01:00")    # 带时间和时差
  format_date({year: 2024 month: 2 day: 29 hour: 9})   # "2024-02-29T09:00:00"

日历计算（考虑闰年和每月天数）
  add_days({year: 2024 month: 2 day: 28} 1)     # {year: 2024 month: 2 day: 29}
  add_seconds(now() 3600)       # 一小时后
  days_between(today() {year: 2027 month: 1 day: 1})   # 剩余天数
  seconds_between(a b)          # b 在 a 之前时为负数
  day_of_week(today())           # 1 = 星期一 ... 7 = 星期日
  days_in_month(2023 2)         # 28
  is_leap_year(2000)             # true
  is_date({year: 2023 month: 2 day: 29})   # false

不存在的日期会让函数以 E023 停止，并说明原因。
本地时差来自系统（系统没有提供时为 UTC）；time() 以 Float 给出从 1970 年
开始的秒数，用来测量时长。"#,
        ),
        (
            r#"REGEX: SEARCHING WITH A PATTERN

A regex (regular expression) describes pieces of text: "[0-9]+" means "one
digit or more". Rythme reads the usual regexes, and a search never takes
more than (length of the text) × (size of the regex).

  matches("2024" "[0-9]+")                  # true: the WHOLE text matches
  find_first("tel: 06 12" "[0-9]+")         # Some("06"): the first piece
  find_all("3 cats, 12 dogs" "[0-9]+")      # ["3" "12"]
  split_by("a, b;c" "[,;] *")               # ["a" "b" "c"]
  replace_all("a cat" "\\b\\w" upper)      # "A Cat" (a function for each piece)
  replace_all("29/02/2024" "(\\d+)/(\\d+)/(\\d+)" "$3-$2-$1")   # "2024-02-29"
  captures("2024-02" "([0-9]+)-([0-9]+)")   # Some(["2024-02" "2024" "02"])
  named_captures("2024-02" "(?<year>[0-9]+)-(?<month>[0-9]+)")
                                             # Some({year: "2024" month: "02"})

What a regex can say
  abc          these characters, in this order
  .            any character but a line break
  [abc]        one of these characters; [a-z] one from a to z; [^0-9] any other
  \d \w \s     a digit (0-9); a letter (accents included), a digit or _; a space
  \D \W \S     anything else
  \b           the edge of a word
  ^  $         the start and the end of the text
  x|y          x or y
  (...)        a group: to repeat it, or to capture its text ($1, `captures`)
  (?:...)      a group that captures nothing; (?<name>...) a group with a name
  x*  x+  x?   x zero times or more, once or more, zero or one time (the longest)
  x{3}  x{2,5}  x{2,}    3 times, 2 to 5 times, 2 times or more
  x*?  x+?     the shortest instead of the longest
  (?i)         at the start: uppercase and lowercase letters count as equal

Writing a regex in a Rythme text
  A backslash is written twice: "\\d+" is the regex \d+. Braces are written
  \{ and \}: "[0-9]\{4\}" is the regex [0-9]{4}. For a sign itself, put it in
  brackets: "[.]" is a dot, "[(]" a parenthesis, "[$]" a dollar.

A mistake in a regex stops the program with E026, which shows where it is;
when the regex is written in the code, `rythme check` finds it before."#,
            r#"正则表达式：用模式搜索

正则表达式（regex）描述文本的片段："[0-9]+" 表示“一个或多个数字”。
Rythme 能读懂常见的正则表达式，而且一次搜索的耗时不会超过
（文本长度）×（正则表达式的大小）。

  matches("2024" "[0-9]+")                  # true：整个文本都匹配
  find_first("tel: 06 12" "[0-9]+")         # Some("06")：第一个片段
  find_all("3 cats, 12 dogs" "[0-9]+")      # ["3" "12"]
  split_by("a, b;c" "[,;] *")               # ["a" "b" "c"]
  replace_all("a cat" "\\b\\w" upper)      # "A Cat"（对每个片段调用一个函数）
  replace_all("29/02/2024" "(\\d+)/(\\d+)/(\\d+)" "$3-$2-$1")   # "2024-02-29"
  captures("2024-02" "([0-9]+)-([0-9]+)")   # Some(["2024-02" "2024" "02"])
  named_captures("2024-02" "(?<year>[0-9]+)-(?<month>[0-9]+)")
                                             # Some({year: "2024" month: "02"})

正则表达式能表达什么
  abc          按这个顺序出现的这些字符
  .            除换行符以外的任意字符
  [abc]        这些字符之一；[a-z] 从 a 到 z 中的一个；[^0-9] 其他任意字符
  \d \w \s     一个数字（0-9）；一个字母（包括带重音的）、数字或 _；一个空白
  \D \W \S     其他任何东西
  \b           单词的边界
  ^  $         文本的开头和结尾
  x|y          x 或 y
  (...)        分组：用来重复它，或者捕获它的文本（$1、`captures`）
  (?:...)      不捕获任何内容的分组；(?<name>...) 是带名字的分组
  x*  x+  x?   x 出现零次或多次、一次或多次、零次或一次（尽可能长）
  x{3}  x{2,5}  x{2,}    3 次、2 到 5 次、2 次或更多
  x*?  x+?     尽可能短，而不是尽可能长
  (?i)         放在开头：大写和小写字母视为相同

在 Rythme 文本中书写正则表达式
  反斜杠要写两次："\\d+" 是正则表达式 \d+。花括号要写成 \{ 和 \}：
  "[0-9]\{4\}" 是正则表达式 [0-9]{4}。要表示符号本身，请把它放在方括号里：
  "[.]" 是一个点，"[(]" 是一个括号，"[$]" 是一个美元符号。

正则表达式中的错误会让程序以 E026 停止，并显示错误的位置；
如果正则表达式写在代码中，`rythme check` 会提前发现它。"#,
        ),
        (
            r#"THE INTERACTIVE MODE

Run `rythme` without a file. Type an expression and see its value:
  ry> 1 + 2
  3
Definitions are kept from one line to the next. If a line is not finished
(open bracket, block without `end`...), it continues on the next line.

Commands
  :help           this help              :quit          leave (or Ctrl-D)
  :doc map        help on a name         :load f.ry     load a file
  :reset          forget everything      :lang fr       change the language (en, fr, es, de, pt, zh, it, ja)
  :learn          guided tour            :explain E003  explain an error
  :steps fib(4)   show the calculation step by step
  :names          the names defined so far
After a change in geometry.ry, type `use geometry` again: it is read again.
The Tab key completes names."#,
            r#"交互模式

不带文件运行 `rythme`。输入一个表达式，就能看到它的值：
  ry> 1 + 2
  3
定义会从一行保留到下一行。如果一行没有写完（括号没闭合、代码块没有 `end`……），
它会在下一行继续。

命令
  :help           这份帮助               :quit          退出（或 Ctrl-D）
  :doc map        某个名字的帮助         :load f.ry     加载一个文件
  :reset          清除所有内容           :lang zh       切换语言（en、fr、es、de、pt、zh、it、ja）
  :learn          导览                   :explain E003  解释一个错误
  :steps fib(4)   一步一步显示计算过程
  :names          到目前为止定义的名字
修改 geometry.ry 之后，再输入一次 `use geometry`：它会被重新读取。
Tab 键可以补全名字。"#,
        ),
        (
            r#"FORMATTING: rythme fmt

`rythme fmt` gives code the official layout of Rythme: every program looks
the same, and nobody has to argue about spaces.

  rythme fmt hello.ry            format a file (it is rewritten)
  rythme fmt .                   every .ry file of a folder and its subfolders
  rythme fmt --check .           only check: lists the files to format and
                                 fails (exit code 1) if there are any, for CI
  rythme fmt - < hello.ry        reads the code, writes the result

The style
  - 2 spaces per level of indentation
  - spaces around operators: x = a + b * 2   xs |> map(f)   n -> n * 2
  - none inside brackets or around ..: f(x)   [1 2]   {name: "Ada"}   1..10
  - a pipeline written on several lines: one step per line
      total = prices
        |> filter(fn(p) = p > 10)
        |> sum
  - a type written on several lines: one variant per line
      type Shape =
        | Circle(radius)
        | Rect(width height)
  - no commas between elements, as in REBOL: [1 2]   f(a b)   print(x y);
    a space separates them: [x -1] is two values, [x - 1] one
  - a function written on one line stays on one line:
      xs |> map(fn(x) = x * 2)
    on several lines, its statements go one level deeper than `fn`
  - one statement per line (no `;`), and `end` on its own line
  - a blank line around a definition written on several lines; never two
    blank lines in a row
  - every comment is kept; the comments at the end of consecutive lines
    are aligned

Line breaks are kept where the language allows a choice, and long lines are
kept as written. The formatter never changes what a program does: a file with
a syntax error is left as it is, and the error is shown."#,
            r#"格式化：rythme fmt

`rythme fmt` 把代码整理成 Rythme 的官方格式：所有程序看起来都一样，
谁也不用再为空格争论。

  rythme fmt hello.ry            格式化一个文件（会改写这个文件）
  rythme fmt .                   一个文件夹及其子文件夹中的所有 .ry 文件
  rythme fmt --check .           只检查：列出需要格式化的文件，如果有
                                 则失败（退出码 1），用于 CI
  rythme fmt - < hello.ry        读取代码，输出结果

风格
  - 每级缩进 2 个空格
  - 运算符两边有空格：x = a + b * 2   xs |> map(f)   n -> n * 2
  - 括号内侧和 .. 两边没有空格：f(x)   [1 2]   {name: "Ada"}   1..10
  - 写成多行的管道：每行一个步骤
      total = prices
        |> filter(fn(p) = p > 10)
        |> sum
  - 写成多行的类型：每行一个变体
      type Shape =
        | Circle(radius)
        | Rect(width height)
  - 像 REBOL 一样，元素之间不写逗号：[1 2]   f(a b)   print(x y)；
    空格分隔它们：[x -1] 是两个值，[x - 1] 是一个
  - 写在一行的函数保持在一行：
      xs |> map(fn(x) = x * 2)
    写成多行时，其中的语句比 `fn` 深一级
  - 每行一条语句（没有 `;`），`end` 单独占一行
  - 写成多行的定义前后各有一个空行；从不出现连续两个空行
  - 所有注释都会保留；连续几行末尾的注释会对齐

在语言允许选择的地方，换行会被保留，长行也保持原样。格式化工具从不改变
程序的行为：有语法错误的文件会保持原样，并显示错误。"#,
        ),
        (
            r#"DOCUMENTATION: rythme doc

`rythme doc` writes the documentation of your code from its `##` comments,
its types and the definitions of its functions.

  rythme doc geometry.ry         Markdown on the screen
  rythme doc .                   every .ry file of a folder and its subfolders
  rythme doc --html geometry.ry  one web page, which needs nothing else
  rythme doc . --out doc.html    written to a file (.html gives the web page)

Write a `##` comment just above what it documents:

  ## Shapes and their areas.      <- at the top, followed by a blank line:
                                     it describes the whole file
  ## A shape to draw.
  type Shape = Circle(radius) | Rect(width height)

  ## The area of a shape. See `len` and `area`.
  fn area(Circle(r)) = pi * r * r
  fn area(Rect(w h)) = w * h

What is written
  - for each file: its description, the files it uses (documented too),
    its types, its functions (the first line of every definition), its
    values and the names of its tests
  - names starting with `_` are left out: they stay inside their file
  - a name between backticks in a comment, like `area` or `len(list)`,
    becomes a link to its documentation; after `use geometry`,
    `geometry.area` leads to `area` in geometry.ry; the built-in functions
    named this way are explained at the end
  - the titles are in the language of the messages (`--lang fr`)

In a comment, a blank `##` line starts a new paragraph, and lines starting
with `- ` make a list."#,
            r#"文档：rythme doc

`rythme doc` 根据代码中的 `##` 注释、类型和函数定义生成文档。

  rythme doc geometry.ry         在屏幕上输出 Markdown
  rythme doc .                   一个文件夹及其子文件夹中的所有 .ry 文件
  rythme doc --html geometry.ry  一个不依赖其他任何东西的网页
  rythme doc . --out doc.html    写入一个文件（.html 会生成网页）

把 `##` 注释写在它所说明的内容的正上方：

  ## Shapes and their areas.      <- 在文件顶部，后面跟一个空行：
                                     它描述整个文件
  ## A shape to draw.
  type Shape = Circle(radius) | Rect(width height)

  ## The area of a shape. See `len` and `area`.
  fn area(Circle(r)) = pi * r * r
  fn area(Rect(w h)) = w * h

生成的内容
  - 每个文件：它的说明、它使用的文件（同样生成文档）、它的类型、它的函数
    （每个定义的第一行）、它的值以及它的测试名字
  - 以 `_` 开头的名字会被略去：它们只在自己的文件中使用
  - 注释中用反引号括起来的名字，例如 `area` 或 `len(list)`，会变成指向其文档
    的链接；在 `use geometry` 之后，`geometry.area` 会指向 geometry.ry 中的
    `area`；以这种方式提到的内置函数会在最后加以解释
  - 标题使用消息的语言（`--lang zh`）

在注释中，空的 `##` 行会开始一个新段落，以 `- ` 开头的行会组成一个列表。"#,
        ),
        (
            r#"STEP BY STEP: rythme steps

`rythme steps` shows how a program computes its values, one step at a time:
each call is replaced by the body of its function, with the values of the
arguments in place, until only the result remains.

  rythme steps fib.ry              each definition and expression of the file
  rythme steps fib.ry "fib(4)"     an expression, after the definitions of the file
  rythme steps fib.ry --max 50     show at most 50 steps of each expression
  rythme steps fib.ry --width 80   cut the lines longer than 80 characters

With  fn fib(n) = if n < 2 then n else fib(n - 1) + fib(n - 2)

  fib(3)
    → fib(2) + fib(1)
    → fib(1) + fib(0) + fib(1)
    → 1 + fib(0) + fib(1)
    → 1 + 0 + fib(1)
    → 1 + fib(1)
    → 1 + 1
    → 2

A step is one call or one operation. The body of a called function is shown
already simplified as far as it can be without calling another function.
Built-in functions (and the functions of other files) give their result in
one step. What the program prints appears between the steps. After the
steps shown (200 by default), the rest is computed without being shown.

Code that loops, changes names or uses `return` is followed line by line:
after `•`, each turn of a loop (or a call); below, what its lines do, with
the values of the moment. For a `while`, `•` shows its condition.

  for x in [1 2] do total += x
    • x = 1
      → total = 1
    • x = 2
      → total = 3
    → ()

In the interactive mode: :steps fib(4). In the playground: the Steps button.
In French: rythme etapes."#,
            r#"一步一步：rythme steps

`rythme steps` 一步一步地显示程序如何计算它的值：每次调用都被替换成它的
函数体，参数的值放在相应的位置，直到只剩下结果。

  rythme steps fib.ry              文件中的每个定义和表达式
  rythme steps fib.ry "fib(4)"     一个表达式，在文件的定义之后计算
  rythme steps fib.ry --max 50     每个表达式最多显示 50 步
  rythme steps fib.ry --width 80   截断超过 80 个字符的行

对于  fn fib(n) = if n < 2 then n else fib(n - 1) + fib(n - 2)

  fib(3)
    → fib(2) + fib(1)
    → fib(1) + fib(0) + fib(1)
    → 1 + fib(0) + fib(1)
    → 1 + 0 + fib(1)
    → 1 + fib(1)
    → 1 + 1
    → 2

一步就是一次调用或一次运算。被调用函数的函数体在显示时，已经在不调用其他
函数的前提下尽可能地化简。内置函数（以及其他文件中的函数）一步就给出结果。
程序打印的内容会出现在步骤之间。显示的步骤（默认 200 步）之后，剩下的部分
会直接计算而不显示。

有循环、改变名字或使用 `return` 的代码会逐行跟踪：`•` 之后是循环的每一轮
（或一次调用），下面是各行所做的事，用的是当时的值。对于 `while`，`•` 显示
它的条件。

  for x in [1 2] do total += x
    • x = 1
      → total = 1
    • x = 2
      → total = 3
    → ()

在交互模式中：:steps fib(4)。在在线试玩中：Steps 按钮。
法语中：rythme etapes。"#,
        ),
        (
            r#"RYTHME IN YOUR EDITOR

Rythme helps inside the editor too: problems as you type, the documentation
of a function under the mouse (with the signature inferred from its code,
like `fn area(side: Int|Float) -> Int|Float`), completion, the parameters of
a call, go to definition, references, rename, quick fixes for typos,
formatting like `rythme fmt`, the types of the names when they are certain
(and the signatures of the functions), colors that follow what each name is,
"Run" and "Run test" above the code, the names of the whole workspace,
folding. This is the language server, that the editor
starts by itself:
  rythme lsp

VS Code
  the extension in editors/vscode: colors, snippets and the language server.
  Settings: rythme.path (the program), rythme.language (en, fr, es, de, pt, zh, it, ja or auto).

Neovim, Helix, Zed, Emacs, Sublime Text, Kate...
  every editor that speaks the Language Server Protocol: tell it to start
  `rythme lsp` for .ry files. Ready-made configurations: editors/README.md
  ("Run" and "Run test" name the commands rythme.runFile, rythme.testFile and
  rythme.runTest, that the editor carries out: see editors/README.md)

Zed
  the extension in editors/zed: colors and the language server.

Colors in Neovim, Helix and Zed
  the Tree-sitter grammar in editors/tree-sitter-rythme (see editors/README.md).

The language of the messages follows the editor, unless `--lang` (en, fr, es, de, pt, zh, it, ja) or
RYTHME_LANG chooses it: rythme --lang fr lsp"#,
            r#"在你的编辑器中使用 RYTHME

Rythme 在编辑器中也能提供帮助：输入时显示问题，鼠标悬停时显示函数的文档
（带有根据代码推断出的签名，例如 `fn area(side: Int|Float) -> Int|Float`），
自动补全，调用的参数提示，跳转到定义，查找引用，重命名，快速修正拼写错误，
像 `rythme fmt` 一样格式化，确定时显示名字的类型（以及函数的签名），
按名字的种类着色，代码上方的 "Run" 和 "Run test"，整个工作区的名字，
代码折叠。这就是语言服务器，编辑器会自动启动它：
  rythme lsp

VS Code
  editors/vscode 中的扩展：着色、代码片段和语言服务器。
  设置：rythme.path（程序），rythme.language（en、fr、es、de、pt、zh、it、ja 或 auto）。

Neovim、Helix、Zed、Emacs、Sublime Text、Kate……
  所有支持 Language Server Protocol 的编辑器：让它为 .ry 文件启动
  `rythme lsp`。现成的配置：editors/README.md
  （"Run" 和 "Run test" 对应命令 rythme.runFile、rythme.testFile 和
  rythme.runTest，由编辑器执行：参见 editors/README.md）

Zed
  editors/zed 中的扩展：着色和语言服务器。

Neovim、Helix 和 Zed 中的着色
  editors/tree-sitter-rythme 中的 Tree-sitter 语法（参见 editors/README.md）。

消息的语言跟随编辑器，除非用 `--lang`（en、fr、es、de、pt、zh、it、ja）或
RYTHME_LANG 指定：rythme --lang zh lsp"#,
        ),
        (
            r#"COMING FROM RUBY

Rythme keeps Ruby's ease, with one way to write each thing, and values that
never change (`xs << 4` is `xs = push(xs 4)`): no nil, no exceptions.

  names = ["Ada" "Grace" "Alan"]
  for name in names do
    print("Hello, {name}!")
  end

  [1 2 3 4 5 6]
    .filter(is_even)
    .map(fn(x) = x * x)
    .sum                         # 56

  fn adult?(person) = person.age >= 18
  kind = if adult?(ada) then :adult else :minor

The same as in Ruby
  method calls    xs.sum   name.upper   xs.first(2)   xs.filter(is_even).len
  names with ?    fn adult?(p) = ...   adult?(ada)
  symbols         :ok   :error (compared with ==, used in match)
  for             for x in xs do ... end
  texts           "Hello {name}"

Ruby                                Rythme
  puts "hi"                           print("hi")
  xs.map do |x| x * 2 end             xs.map(fn(x) = x * 2)
  xs.select { |x| x > 2 }             xs.filter(fn(x) = x > 2)
  xs.each do |x| ... end              for x in xs do ... end
  "Hello #{name}"                     "Hello {name}"
  unless done then a else b           if not done then a else b
  x += 1                              x += 1
  while c do ... end                  while c do ... end
  break, next                         break, continue
  def f(x, n = 2) ... end             fn f(x n = 2) = ...
  a[0] = 9, a[0] += 1                 the same; b, from b = a before, keeps its value
  xs << 4                             xs = push(xs 4)
  return x                            return x, or just x on the last line
  nil                                 None, and Some(x) for a value
  raise / rescue                      Err(message) and Ok(x), passed on with ?
  case x when ... end                 match x ... end, one case per line
  class                               records {name: "Ada"} and types
  { ada: 36 }                         dict([[:ada 36]]) or {ada: 36}

Rythme 3.0 removed the Ruby ways it accepted until then that did what
another way already does (blocks, calls without parentheses, unless, #{}):
each one is an error (E028) that shows what to write, and `rythme fix`
rewrites them.

How x.name works
  x.name reads the field `name` of a record; when x has no such field, it
  calls the function `name` with x: xs.sum is sum(xs), xs.first(2) is
  first(xs 2), the same as xs |> first(2). A chain may go on over several
  lines, each starting with `.`.

The Ruby names removed in Rythme 2.0 (rythme fix writes the new ones)
  puts → print, to_s → text, to_i → int, to_f → float, even? → is_even,
  odd? → is_odd, length → len, size → len, upcase → upper, downcase → lower,
  strip → trim, include? → contains, start_with? → starts_with,
  end_with? → ends_with, select → filter, reduce → fold, inject → fold,
  uniq → unique, each_slice → chunks, each_cons → windows, any? → any,
  all? → all, empty? → is_empty, key? → contains, lstrip → trim_start,
  rstrip → trim_end, casecmp? → equals_ignore_case, clamp → constrain,
  swapcase → swap_case, ljust → pad_right, rjust → pad_left, ord → char_code,
  chr → char, delete_prefix → remove_prefix, delete_suffix → remove_suffix,
  rindex → last_index_of, positive? → x > 0, negative? → x < 0,
  zero? → x == 0, nan? → is_nan, finite? → is_finite, detect → find,
  collect → map, rotate → rotate_by, combination → combinations,
  permutation → permutations, transform_values → map_values,
  transform_keys → map_keys, each_pair → each, to_h → dict,
  subset? → is_subset, disjoint? → is_disjoint, warn → print_error.

When ? is part of a name
  adult?(ada), fn adult?(p): right after a name, before `(`. adult? without
  `(`: when such a function is defined with fn in the file. Otherwise value?
  is the ? that stops on None or Err, and (value)? always is."#,
            r#"从 RUBY 转过来

Rythme 保留了 Ruby 的简单，每件事只有一种写法，而且值永远不会改变
（`xs << 4` 就是 `xs = push(xs 4)`）：没有 nil，没有异常。

  names = ["Ada" "Grace" "Alan"]
  for name in names do
    print("Hello, {name}!")
  end

  [1 2 3 4 5 6]
    .filter(is_even)
    .map(fn(x) = x * x)
    .sum                         # 56

  fn adult?(person) = person.age >= 18
  kind = if adult?(ada) then :adult else :minor

和 Ruby 一样的地方
  方法调用        xs.sum   name.upper   xs.first(2)   xs.filter(is_even).len
  带 ? 的名字     fn adult?(p) = ...   adult?(ada)
  符号            :ok   :error（用 == 比较，在 match 中使用）
  for             for x in xs do ... end
  文本            "Hello {name}"

Ruby                                Rythme
  puts "hi"                           print("hi")
  xs.map do |x| x * 2 end             xs.map(fn(x) = x * 2)
  xs.select { |x| x > 2 }             xs.filter(fn(x) = x > 2)
  xs.each do |x| ... end              for x in xs do ... end
  "Hello #{name}"                     "Hello {name}"
  unless done then a else b           if not done then a else b
  x += 1                              x += 1
  while c do ... end                  while c do ... end
  break, next                         break, continue
  def f(x, n = 2) ... end             fn f(x n = 2) = ...
  a[0] = 9, a[0] += 1                 一样；之前由 b = a 得到的 b 保留它的值
  xs << 4                             xs = push(xs 4)
  return x                            return x，或者只在最后一行写 x
  nil                                 None，有值时用 Some(x)
  raise / rescue                      Err(message) 和 Ok(x)，用 ? 传递出去
  case x when ... end                 match x ... end，每行一种情况
  class                               记录 {name: "Ada"} 和类型
  { ada: 36 }                         dict([[:ada 36]]) 或 {ada: 36}

Rythme 3.0 移除了它此前接受的、与另一种写法作用相同的 Ruby 写法（代码块、
不带括号的调用、unless、#{}）：每一种都是一个错误（E028），会说明该怎么写，
`rythme fix` 会改写它们。

x.name 是怎么工作的
  x.name 读取记录的字段 `name`；如果 x 没有这个字段，就用 x 调用函数 `name`：
  xs.sum 就是 sum(xs)，xs.first(2) 就是 first(xs 2)，和 xs |> first(2)
  一样。链式调用可以跨越多行，每行以 `.` 开头。

在 Rythme 2.0 中移除的 Ruby 名字（rythme fix 会写成新名字）
  puts → print, to_s → text, to_i → int, to_f → float, even? → is_even,
  odd? → is_odd, length → len, size → len, upcase → upper, downcase → lower,
  strip → trim, include? → contains, start_with? → starts_with,
  end_with? → ends_with, select → filter, reduce → fold, inject → fold,
  uniq → unique, each_slice → chunks, each_cons → windows, any? → any,
  all? → all, empty? → is_empty, key? → contains, lstrip → trim_start,
  rstrip → trim_end, casecmp? → equals_ignore_case, clamp → constrain,
  swapcase → swap_case, ljust → pad_right, rjust → pad_left, ord → char_code,
  chr → char, delete_prefix → remove_prefix, delete_suffix → remove_suffix,
  rindex → last_index_of, positive? → x > 0, negative? → x < 0,
  zero? → x == 0, nan? → is_nan, finite? → is_finite, detect → find,
  collect → map, rotate → rotate_by, combination → combinations,
  permutation → permutations, transform_values → map_values,
  transform_keys → map_keys, each_pair → each, to_h → dict,
  subset? → is_subset, disjoint? → is_disjoint, warn → print_error.

什么时候 ? 是名字的一部分
  adult?(ada)、fn adult?(p)：紧跟在名字后面、在 `(` 前面。不带 `(` 的 adult?：
  当文件中用 fn 定义了这样的函数时。否则 value? 中的 ? 是遇到 None 或 Err 就
  停止的 ?，而 (value)? 总是如此。"#,
        ),
        (
            r#"COMING FROM PYTHON

Much stays the same: for, while, lists, input, len, sum. Four differences:

  - a block ends with `end`, not with its indentation;
  - no function changes a value: xs = push(xs 4), not xs.append(4);
  - 1..5 includes 5, unlike range(1, 5);
  - no exceptions: what may fail gives Ok(value) or Err(message).

  fn greet(name)                 # def greet(name):
    if name == "" then
      print("Who are you?")
    else
      print("Hello {name}!")     # print(f"Hello {name}!")
    end
  end
  for name in ["Ada" ""] do greet(name)

The language
  def f(x): return x * 2         fn f(x) = x * 2
  def f(x, n=2): return x * n    fn f(x n = 2) = x * n
  lambda x: x * 2                fn(x) = x * 2
  a if c else b                  if c then a else b
  elif                           else if
  [x * 2 for x in xs]            map(xs fn(x) = x * 2)
  [x for x in xs if x > 1]       filter(xs fn(x) = x > 1)
  for i in range(n):             for i in 0..n - 1 do ... end
  for i, x in enumerate(xs):     for [i x] in enumerate(xs) do ... end
  a, b = b, a                    [a b] = [b a]
  x in xs, x not in xs           contains(xs x), not contains(xs x)
  x is None                      x == None (a value that is there is Some(x))
  True, False                    true, false
  try/except, raise              match on Ok(x) and Err(e), and ? to pass it on
  break, continue                the same, in a for or a while
  class                          records {name: "Ada"} and types
  import math, csv, json         nothing: their functions are built in
  import shop                    use shop, then shop.f(x)
  if __name__ == "__main__":     nothing: a program runs from its first line
  """docstring"""                ## comment, above the function

Values and functions
  f"{x:.2f}", f"{n:>8}"          text(x 2), format(n ">8")
  str(n), int(s), float(s)       text(n), int(s), float(s); parse_int(s)
                                 gives Ok(42) or Err(message)
  print(x, end="")               print writes a line: build the text first
  s.upper(), s.strip()           upper(s), trim(s)
  s.split(","), ", ".join(xs)    split(s ","), join(xs ", ")
  xs[-1], xs[1:3]                xs[-1], slice(xs 1 3)
  xs[0] = 9, d[k] = v            the same (p.x = 3 and += too), and one difference:
  ys = xs, then xs[0] = 9        ys keeps its value: only the name xs changes
  for p in ps: p.hp -= 1         for [i p] in enumerate(ps) do ps[i].hp -= 1
  sorted(xs), sorted(xs, key=f)  sort(xs), sort_by(xs f)
  {}, {"Ada": 36}                dict(), dict([["Ada" 36]])
  del d[k]                       d = remove(d k)
  d.get(k, 0), k in d            unwrap_or(get(d k) 0), contains(d k)
  for k, v in d.items():         for k v in d do ... end
  random.randint(1, 6)           random(1 6)
  json.loads, json.dumps         parse_json (a Result), to_json
  open(p).read()                 read_file(p) (a Result)
  subprocess.run(["ls"])         run(["ls"]) (a Result)
  datetime.now(), sys.argv       now(), args()"#,
            r#"从 PYTHON 转过来

很多东西都一样：for、while、列表、input、len、sum。有四点不同：

  - 代码块以 `end` 结束，而不是靠缩进；
  - 没有函数会改变一个值：写 xs = push(xs 4)，而不是 xs.append(4)；
  - 1..5 包括 5，和 range(1, 5) 不同；
  - 没有异常：可能失败的操作给出 Ok(value) 或 Err(message)。

  fn greet(name)                 # def greet(name):
    if name == "" then
      print("Who are you?")
    else
      print("Hello {name}!")     # print(f"Hello {name}!")
    end
  end
  for name in ["Ada" ""] do greet(name)

语言本身
  def f(x): return x * 2         fn f(x) = x * 2
  def f(x, n=2): return x * n    fn f(x n = 2) = x * n
  lambda x: x * 2                fn(x) = x * 2
  a if c else b                  if c then a else b
  elif                           else if
  [x * 2 for x in xs]            map(xs fn(x) = x * 2)
  [x for x in xs if x > 1]       filter(xs fn(x) = x > 1)
  for i in range(n):             for i in 0..n - 1 do ... end
  for i, x in enumerate(xs):     for [i x] in enumerate(xs) do ... end
  a, b = b, a                    [a b] = [b a]
  x in xs, x not in xs           contains(xs x), not contains(xs x)
  x is None                      x == None（存在的值是 Some(x)）
  True, False                    true, false
  try/except, raise              用 match 处理 Ok(x) 和 Err(e)，用 ? 传递出去
  break, continue                一样，写在 for 或 while 里
  class                          记录 {name: "Ada"} 和类型
  import math, csv, json         不需要：它们的函数是内置的
  import shop                    use shop，然后 shop.f(x)
  if __name__ == "__main__":     不需要：程序从第一行开始运行
  """docstring"""                ## 注释，写在函数上面

值和函数
  f"{x:.2f}", f"{n:>8}"          text(x 2), format(n ">8")
  str(n), int(s), float(s)       text(n), int(s), float(s)；parse_int(s)
                                 给出 Ok(42) 或 Err(message)
  print(x, end="")               print 会写出一整行：请先拼好文本
  s.upper(), s.strip()           upper(s), trim(s)
  s.split(","), ", ".join(xs)    split(s ","), join(xs ", ")
  xs[-1], xs[1:3]                xs[-1], slice(xs 1 3)
  xs[0] = 9, d[k] = v            一样（p.x = 3 和 += 也是），只有一点不同：
  ys = xs，然后 xs[0] = 9        ys 保留它的值：只有名字 xs 改变
  for p in ps: p.hp -= 1         for [i p] in enumerate(ps) do ps[i].hp -= 1
  sorted(xs), sorted(xs, key=f)  sort(xs), sort_by(xs f)
  {}, {"Ada": 36}                dict(), dict([["Ada" 36]])
  del d[k]                       d = remove(d k)
  d.get(k, 0), k in d            unwrap_or(get(d k) 0), contains(d k)
  for k, v in d.items():         for k v in d do ... end
  random.randint(1, 6)           random(1 6)
  json.loads, json.dumps         parse_json（一个 Result）, to_json
  open(p).read()                 read_file(p)（一个 Result）
  subprocess.run(["ls"])         run(["ls"])（一个 Result）
  datetime.now(), sys.argv       now(), args()"#,
        ),
        (
            r#"COMING FROM JAVASCRIPT

Rythme looks like modern JavaScript without its traps: no function
changes a value (`push` gives a new array), there is no null, no undefined
and no exceptions, and == never converts. What you write every
day has a short equivalent:

  names = ["Ada" "Grace" "Alan"]
  names.each(fn(n) = print("Hi {n}!"))

  [3 1 2]
    .filter(fn(x) = x > 1)
    .map(fn(x) = x * 10)
    .sort()                      # [20 30]

  person = {name: "Ada" langs: ["fr"]}
  older = {..person age: 36}    # {...person, age: 36}

The language
  let x = 1, const x = 1         x = 1 (no keyword; x = 2 changes it later)
  x => x * 2                     fn(x) = x * 2
  `Hi ${name}!`                  "Hi {name}!" (without `$`)
  a === b                        a == b (never converts: 1 == "1" is false)
  c ? a : b, if/else             if c then a else b (else is optional)
  switch                         match value ... end, one case per line
  null, undefined                None, or Some(x)
  try/catch, throw               Ok(x) or Err(message), and ? to pass it on
  async function, await          async fn, await (tasks run on other cores)
  Promise.all(ps)                await_all(tasks)
  Promise.race(ps)               await_first(tasks)
  a timeout, AbortController     await_for(task seconds), cancel(task)
  [...xs, 3], {...a, b: 2}       [..xs 3], {..a b: 2}
  a?.b?.c                        dig(a ["b" "c"])
  a.b ?? 0                       unwrap_or(get(a "b") 0)
  function f(x, y = 2)           fn f(x y = 2) = ...
  {...a, [k]: v}                 put(a k v)
  a[0] = 9, p.age += 1           the same; b, from b = a before, keeps its value
  s.replace(/[0-9]+/g, "")       replace_all(s "[0-9]+" "") (see rythme help regex)
  import { f } from "./geo.js"   use geo, then geo.f(x)
  class, new, this               records {name: "Ada"} and types:
                                 type Shape = Circle(r) | Square(s)
  for (const x of xs) { ... }    for x in xs do ... end
  while (c) { ... }              while c do ... end
  x += 1                         x += 1
  xs.push(x), xs.sort()          xs = push(xs x), xs = sort(xs): new values
  return x                       return x, or just x on the last line
  break, continue                the same, in a for or a while

Methods are functions
  xs.map(f) is map(xs f), and both are written in Rythme: x.name(...)
  calls the function `name` with x first. Its names are in snake_case, and a
  JavaScript name gives the Rythme one: findLast says "did you mean
  `find_last`?". The most used:

  Math.floor, ceil, round, trunc floor, ceil, round, int
  Math.max(...xs), Math.min      max(xs), min(xs)
  Math.random()                  random(), random(1 6), random_seed(n)
  Math.atan2(y, x), Math.log2(x) atan(y x), log(x 2)
  parseInt, parseFloat           parse_int, parse_float (a Result, never NaN)
  n.toFixed(2)                   text(n 2)
  s.length, a.length             len(s), len(a)
  s.toUpperCase(), s.trim()      upper(s), trim(s)
  s.includes(x), startsWith      contains, starts_with
  s.padStart(3, "0")             pad_left(s 3 "0")
  s.replace, s.replaceAll        replace_first, replace
  s.split(","), a.join(", ")     split(s ","), join(a ", ")
  a.find, findIndex, findLast    find, find_index, find_last (an Option)
  a.some(f), a.every(f)          any, all
  a.reduce(f, init)              fold(a init f)
  a.flat(), a.flatMap(f)         flatten, flat_map
  a.toSorted(), a.toReversed()   sort, reverse
  a.at(-1)                       get(a -1) (an Option), last(a)
  Object.keys, values, entries   keys, values, entries
  new Map(), get, set            dict(), get(d k), put(d k v)
  new Set(a), s.has(x)           set(a), contains(s x)
  JSON.parse, JSON.stringify     parse_json (a Result), to_json
  new URL(s)                     parse_url(s) (a Result)
  new URLSearchParams(s)         parse_query(s), format_query(record)
  crypto.randomUUID()            uuid()
  setTimeout                     sleep(seconds)
  fetch(url)                     http_get(url), http_post(url body)
  fetch(url, {method: "PUT"})    http_request("PUT" url)
  execFileSync("ls", ["-l"])     run(["ls" "-l"])
  console.log, console.error     print, print_error

The whole standard library of JavaScript, with what is absent on purpose
and why: docs/javascript.md in the sources of Rythme; on its site, the page
of each function says what JavaScript writes for it."#,
            r#"从 JAVASCRIPT 转过来

Rythme 看起来像没有陷阱的现代 JavaScript：没有函数会改变一个值
（`push` 给出一个新的数组），没有 null，没有 undefined，也没有异常，
而且 == 从不做类型转换。你每天写的东西都有简短的对应写法：

  names = ["Ada" "Grace" "Alan"]
  names.each(fn(n) = print("Hi {n}!"))

  [3 1 2]
    .filter(fn(x) = x > 1)
    .map(fn(x) = x * 10)
    .sort()                      # [20 30]

  person = {name: "Ada" langs: ["fr"]}
  older = {..person age: 36}    # {...person, age: 36}

语言本身
  let x = 1, const x = 1         x = 1（不需要关键字；以后 x = 2 会改变它）
  x => x * 2                     fn(x) = x * 2
  `Hi ${name}!`                  "Hi {name}!"（不用 `$`）
  a === b                        a == b（从不转换：1 == "1" 是 false）
  c ? a : b, if/else             if c then a else b（else 可以省略）
  switch                         match value ... end，每行一种情况
  null, undefined                None 或 Some(x)
  try/catch, throw               Ok(x) 或 Err(message)，用 ? 传递出去
  async function, await          async fn, await（任务在其他核心上运行）
  Promise.all(ps)                await_all(tasks)
  Promise.race(ps)               await_first(tasks)
  超时、AbortController          await_for(task 秒数)、cancel(task)
  [...xs, 3], {...a, b: 2}       [..xs 3], {..a b: 2}
  a?.b?.c                        dig(a ["b" "c"])
  a.b ?? 0                       unwrap_or(get(a "b") 0)
  function f(x, y = 2)           fn f(x y = 2) = ...
  {...a, [k]: v}                 put(a k v)
  a[0] = 9, p.age += 1           一样；之前由 b = a 得到的 b 保留它的值
  s.replace(/[0-9]+/g, "")       replace_all(s "[0-9]+" "")（见 rythme help regex）
  import { f } from "./geo.js"   use geo，然后 geo.f(x)
  class, new, this               记录 {name: "Ada"} 和类型：
                                 type Shape = Circle(r) | Square(s)
  for (const x of xs) { ... }    for x in xs do ... end
  while (c) { ... }              while c do ... end
  x += 1                         x += 1
  xs.push(x), xs.sort()          xs = push(xs x), xs = sort(xs)：新的值
  return x                       return x，或者只在最后一行写 x
  break, continue                一样，写在 for 或 while 里

方法就是函数
  xs.map(f) 就是 map(xs f)，两种写法在 Rythme 中都可以：x.name(...) 以 x
  作为第一个参数调用函数 `name`。Rythme 的名字用 snake_case，JavaScript 的
  名字会引出 Rythme 的名字：写 findLast 会得到“你是想写 `find_last` 吗？”。
  最常用的：

  Math.floor, ceil, round, trunc floor, ceil, round, int
  Math.max(...xs), Math.min      max(xs), min(xs)
  Math.random()                  random(), random(1 6), random_seed(n)
  Math.atan2(y, x), Math.log2(x) atan(y x), log(x 2)
  parseInt, parseFloat           parse_int, parse_float（一个 Result，没有 NaN）
  n.toFixed(2)                   text(n 2)
  s.length, a.length             len(s), len(a)
  s.toUpperCase(), s.trim()      upper(s), trim(s)
  s.includes(x), startsWith      contains, starts_with
  s.padStart(3, "0")             pad_left(s 3 "0")
  s.replace, s.replaceAll        replace_first, replace
  s.split(","), a.join(", ")     split(s ","), join(a ", ")
  a.find, findIndex, findLast    find, find_index, find_last（一个 Option）
  a.some(f), a.every(f)          any, all
  a.reduce(f, init)              fold(a init f)
  a.flat(), a.flatMap(f)         flatten, flat_map
  a.toSorted(), a.toReversed()   sort, reverse
  a.at(-1)                       get(a -1)（一个 Option）, last(a)
  Object.keys, values, entries   keys, values, entries
  new Map(), get, set            dict(), get(d k), put(d k v)
  new Set(a), s.has(x)           set(a), contains(s x)
  JSON.parse, JSON.stringify     parse_json（一个 Result）, to_json
  new URL(s)                     parse_url(s)（一个 Result）
  new URLSearchParams(s)         parse_query(s), format_query(record)
  crypto.randomUUID()            uuid()
  setTimeout                     sleep(seconds)
  fetch(url)                     http_get(url), http_post(url body)
  fetch(url, {method: "PUT"})    http_request("PUT" url)
  execFileSync("ls", ["-l"])     run(["ls" "-l"])
  console.log, console.error     print, print_error

JavaScript 的整个标准库，以及哪些是故意没有的、为什么：见 Rythme 源代码中
的 docs/javascript.md；在 Rythme 的网站上，每个函数的页面都会说明 JavaScript
中对应的写法。"#,
        ),
        (
            r#"E001 — Syntax error

The code does not follow the grammar of Rythme at this place. The message
says what was expected. Frequent causes:
  - a missing `)`, `]` or `}`
  - `then` or `else` missing in an `if`, or the `end` of a block
  - braces { } used for a block (Rythme uses a new line and `end`)
  - a keyword from another language (let, def, elif, null...)

Wrong:   if x > 0 { print(x) }
Right:   if x > 0 then print(x) else print("not positive")"#,
            r#"E001 — 语法错误

这里的代码不符合 Rythme 的语法。消息会说明这里需要什么。常见原因：
  - 缺少 `)`、`]` 或 `}`
  - `if` 中缺少 `then` 或 `else`，或者代码块缺少 `end`
  - 用花括号 { } 表示代码块（Rythme 使用换行和 `end`）
  - 使用了其他语言的关键字（let、def、elif、null……）

错误：   if x > 0 { print(x) }
正确：   if x > 0 then print(x) else print("not positive")"#,
        ),
        (
            r#"E002 — Text never closed

A text starts with " and must end with " on the same text. A `{` inside a
text starts an insertion and must be closed by `}`.

Wrong:   print("hello)
Right:   print("hello")
To write a brace in a text: "\{not inserted\}""#,
            r#"E002 — 文本没有闭合

文本以 " 开始，并且必须在同一个文本中以 " 结束。文本中的 `{` 会开始一个
插入，必须用 `}` 闭合。

错误：   print("hello)
正确：   print("hello")
在文本中写花括号："\{not inserted\}""#,
        ),
        (
            r#"E003 — Unknown name

This name is not defined at this place. Check the spelling (uppercase and
lowercase letters are different), and that the name is defined before it is
used. Inside a function, the parameters and the names defined above are
visible, and local functions written one right after the other see each
other; at the top level, all functions are visible everywhere.

Wrong:   print(lenght([1 2]))
Right:   print(len([1 2]))

A text goes between quotes, and a name for a value starts with a small
letter: capitals are for types and their cases.

Wrong:   print(Zoe)              MAX = 3
Right:   print("Zoe")            max_size = 3

Rythme suggests the closest existing name when there is one, and the file
that defines it when it is another file of the folder:

  use geometry                   # then
  print(geometry.area(2))        # not area(2)

A name starting with `_` is private to its file: other files cannot use it."#,
            r#"E003 — 未知名字

这个名字在这里没有定义。请检查拼写（大写和小写字母是不同的），以及这个名字
是否在使用之前就已经定义。在函数内部，参数和上面定义的名字都是可见的，
一个接一个写在一起的局部函数也能互相看到；在最外层，所有函数在任何地方
都可见。

错误：   print(lenght([1 2]))
正确：   print(len([1 2]))

文本要写在引号里，值的名字以小写字母开头：大写字母用于类型和构造器。

错误：   print(Zoe)              MAX = 3
正确：   print("Zoe")            max_size = 3

如果有最接近的已有名字，Rythme 会建议它；如果名字定义在同一文件夹的另一个
文件中，Rythme 会告诉你是哪个文件：

  use geometry                   # 然后
  print(geometry.area(2))        # 而不是 area(2)

以 `_` 开头的名字是它所在文件的私有名字：其他文件不能使用它。"#,
        ),
        (
            r#"E004 — Wrong number of arguments

The function is called with more or fewer values than it takes. Remember that
with `|>`, the value on the left is the first argument.

Wrong:   fn add(a b) = a + b
         add(1)
Right:   add(1 2)
Also right:  1 |> add(2)

A parameter with a default value can be left out:
  fn add(a b = 10) = a + b
  add(1)                         # 11

`rythme help NAME` shows how to call a built-in function."#,
            r#"E004 — 参数个数不对

调用函数时给的值比它需要的多或少。请记住，使用 `|>` 时，左边的值是第一个
参数。

错误：   fn add(a b) = a + b
         add(1)
正确：   add(1 2)
也正确：  1 |> add(2)

有默认值的参数可以不给：
  fn add(a b = 10) = a + b
  add(1)                         # 11

`rythme help NAME` 会显示如何调用一个内置函数。"#,
        ),
        (
            r#"E005 — Wrong kind of value

The operation does not work with this kind of value.

Wrong:   "3" * 2                  ("3" is a text)
Right:   int("3") * 2             (convert it first)
Wrong:   "adult: " + true
Right:   "adult: {true}"          (insert the value in the text)

Only `+` joins a text and a number, into a text: "age: " + 36 is "age: 36",
and "1" + 1 is "11". So "Total: " + a + b glues a, then b: to add them
first, write "Total: {a + b}".

Conditions must be true or false:
Wrong:   if len(list) then ... else ...
Right:   if len(list) > 0 then ... else ...

When the kinds of the values are certain, `rythme check` finds this mistake
before the program runs, even in code that does not run every time, and in
the calls that give a function what it cannot use: `area("big")` when
`area(side)` computes `side * side`."#,
            r#"E005 — 值的类型不对

这个操作不能用于这种类型的值。

错误：   "3" * 2                  （"3" 是文本）
正确：   int("3") * 2             （先转换它）
错误：   "adult: " + true
正确：   "adult: {true}"          （把值插入文本中）

只有 `+` 能把文本和数连接成文本："age: " + 36 是 "age: 36"，"1" + 1 是 "11"。
所以 "Total: " + a + b 会先接上 a，再接上 b：要先把它们相加，请写
"Total: {a + b}"。

条件必须是 true 或 false：
错误：   if len(list) then ... else ...
正确：   if len(list) > 0 then ... else ...

当值的类型确定时，`rythme check` 会在程序运行之前发现这个错误，即使是在
不会每次都运行的代码中，以及在给函数传入它无法使用的值的调用中：
`area(side)` 计算 `side * side` 时的 `area("big")`。"#,
        ),
        (
            r#"E006 — No case matches

None of the cases of a `match` (or of the definitions of a function, or the
pattern of a definition like `[a b] = list`) accepts this value.

Wrong:   fn name(1) = "one"
         name(2)
Right:   fn name(1) = "one"
         fn name(_) = "another number"

`rythme check` warns about forgotten cases before running (W002). When the
kind of the value is certain, it also reports, before running, a case that
can never fit it: `[first ..rest]` for a Text, `Circle(r)` for a number."#,
            r#"E006 — 没有匹配的情况

`match` 的所有情况（或者函数的所有定义，或者像 `[a b] = list` 这样的定义
中的模式）都不接受这个值。

错误：   fn name(1) = "one"
         name(2)
正确：   fn name(1) = "one"
         fn name(_) = "another number"

`rythme check` 会在运行之前对遗漏的情况发出警告（W002）。当值的类型确定时，
它还会在运行之前指出永远无法匹配的情况：对 Text 使用 `[first ..rest]`，
对数字使用 `Circle(r)`。"#,
        ),
        (
            r#"E007 — Index out of range

Positions in a list or a text go from 0 to length - 1 (and -1 is the last).

Wrong:   [10 20][2]
Right:   [10 20][1]               # 20
Safe:    get([10 20] 2)         # None, never an error"#,
            r#"E007 — 索引超出范围

列表或文本中的位置是从 0 到长度 - 1（-1 表示最后一个）。

错误：   [10 20][2]
正确：   [10 20][1]               # 20
安全：   get([10 20] 2)         # None，永远不会出错"#,
        ),
        (
            r#"E008 — Division by zero

Dividing by zero has no meaning. Check the divisor before, or return a Result.

  fn divide(a b) = if b == 0 then Err("division by zero") else Ok(a / b)"#,
            r#"E008 — 除以零

除以零没有意义。请先检查除数，或者返回一个 Result。

  fn divide(a b) = if b == 0 then Err("division by zero") else Ok(a / b)"#,
        ),
        (
            r#"E009 — Not a function

Parentheses after a value call it, but only functions can be called.

Wrong:   x = 5
         x(3)
Wrong:   None()                   (None is a value)
Right:   None
To multiply, write it:  2 * (x + 1)"#,
            r#"E009 — 不是函数

值后面的括号表示调用它，但只有函数才能被调用。

错误：   x = 5
         x(3)
错误：   None()                   （None 是一个值）
正确：   None
要做乘法，请写出来：  2 * (x + 1)"#,
        ),
        (
            r#"E010 — Unknown field

The record (or the constructor) has no field with this name; or the dict
has no such key (`dict[key]`).

Wrong:   {name: "Ada"}.nmae
Right:   {name: "Ada"}.name
Safe:    get(record "name")     # an Option, never an error
         get(dict key)          # the same for a dict

When the fields of the record are certain, `rythme check` finds this mistake
before the program runs, and suggests the closest field."#,
            r#"E010 — 未知字段

记录（或构造器）没有这个名字的字段；或者字典没有这个键（`dict[key]`）。

错误：   {name: "Ada"}.nmae
正确：   {name: "Ada"}.name
安全：   get(record "name")     # 一个 Option，永远不会出错
         get(dict key)          # 字典也一样

当记录的字段确定时，`rythme check` 会在程序运行之前发现这个错误，并建议
最接近的字段。"#,
        ),
        (
            r#"E011 — Already defined, or changed from a function

A name can be given a new value (`x = x + 1`, `x += 1`), with two limits:

  - a function, a type or a used file keeps its name: nothing else can take
    it;
  - a function cannot change a name defined outside of it. It gives the new
    value back, and the code that calls it keeps it.

Wrong:   score = 0
         fn hit()
           score = score + 1     # `score` is outside of `hit`
         end
Right:   fn hit(score) = score + 1
         score = hit(score)

A function keeps nothing from one call to the next: a counter stays in the
code that calls it.
  fn next(n) = n + 1
  n = next(0)
  n = next(n)                    # 2

A loop is not a function: `for` and `while` do change the names of the code
they are in.
  total = 0
  for x in [1 2 3] do total += x

For a function with several cases, write the definitions one right after the
other:
  fn fib(0) = 0
  fn fib(1) = 1
  fn fib(n) = fib(n - 1) + fib(n - 2)

The name given to a used file (`use geometry`, `use ... as geo`) cannot name
anything else in the file; and two files used with quotes (`use "a.ry"`)
cannot define the same name: use them by their names instead
(`use a`, then `a.area`)."#,
            r#"E011 — 已经定义过了，或者在函数中被改变

名字可以得到一个新值（`x = x + 1`、`x += 1`），但有两个限制：

  - 函数、类型或被使用的文件会保留自己的名字：别的东西不能占用它；
  - 函数不能改变在它外面定义的名字。它返回新值，由调用它的代码保存。

错误：   score = 0
         fn hit()
           score = score + 1     # `score` 在 `hit` 的外面
         end
正确：   fn hit(score) = score + 1
         score = hit(score)

函数在两次调用之间什么也不保留：计数器要放在调用它的代码里。
  fn next(n) = n + 1
  n = next(0)
  n = next(n)                    # 2

循环不是函数：`for` 和 `while` 确实会改变它们所在代码中的名字。
  total = 0
  for x in [1 2 3] do total += x

对于有多种情况的函数，请把各个定义一个接一个地写在一起：
  fn fib(0) = 0
  fn fib(1) = 1
  fn fib(n) = fib(n - 1) + fib(n - 2)

给被使用的文件起的名字（`use geometry`、`use ... as geo`）不能再在文件中
表示别的东西；用引号使用的两个文件（`use "a.ry"`）不能定义同一个名字：
请改为通过名字使用它们（`use a`，然后 `a.area`）。"#,
        ),
        (
            r#"E012 — Number too large (no longer given)

Whole numbers (Int) have no limit any more: they grow as needed, and stay
exact. Earlier versions of Rythme stopped with this error beyond 64 bits.

  2 ** 100        # 1267650600228229401496703205376
  2.0 ** 100      # 1.2676506002282294e30 (a Float is approximate)

Only a whole number of more than 100000 digits stops the program, with
E023: it is usually a calculation that grows without end."#,
            r#"E012 — 数字太大（已不再出现）

整数（Int）不再有上限：它们会根据需要增长，并且保持精确。Rythme 的早期版本
在超过 64 位时会因这个错误而停止。

  2 ** 100        # 1267650600228229401496703205376
  2.0 ** 100      # 1.2676506002282294e30（Float 是近似值）

只有超过 100000 位的整数才会让程序停止，错误是 E023：这通常是一个无限增长
的计算。"#,
        ),
        (
            r#"E013 — unwrap found no value

`unwrap(x)` takes the value out of Some(...) or Ok(...), and stops the
program on None or Err(...). Handle the missing case instead:

  match get(list 5)
    Some(x) -> x
    None -> 0
  end
or simply:  unwrap_or(get(list 5) 0)"#,
            r#"E013 — unwrap 没有找到值

`unwrap(x)` 从 Some(...) 或 Ok(...) 中取出值，遇到 None 或 Err(...) 时
会停止程序。请改为处理值缺失的情况：

  match get(list 5)
    Some(x) -> x
    None -> 0
  end
或者简单地写：  unwrap_or(get(list 5) 0)"#,
        ),
        (
            r#"E014 — Too many nested calls

A function calls itself (or others) too many times without finishing.
Either it never reaches its base case, or it goes through too many values:
use a loop, or make the recursive call the very last thing the function
does (a tail call). Neither has a limit.

Limited:     fn add([]) = 0
             fn add([x ..rest]) = x + add(rest)       # + happens after
No limit:    total = 0
             for x in xs do total += x
No limit:    fn add([] acc) = acc
             fn add([x ..rest] acc) = add(rest acc + x)
Simplest:    sum(xs)  or  fold(xs 0 fn(a x) = a + x)"#,
            r#"E014 — 嵌套调用太多

一个函数调用自己（或其他函数）的次数太多，一直没有结束。要么它永远到达不了
基本情况，要么它要处理的值太多：请使用循环，或者让递归调用成为函数做的最后
一件事（尾调用）。这两种写法都没有上限。

有限制：     fn add([]) = 0
             fn add([x ..rest]) = x + add(rest)       # + 在调用之后进行
无限制：     total = 0
             for x in xs do total += x
无限制：     fn add([] acc) = acc
             fn add([x ..rest] acc) = add(rest acc + x)
最简单：     sum(xs)  或  fold(xs 0 fn(a x) = a + x)"#,
        ),
        (
            r#"E015 — Assertion failed

`assert(condition)` or `assert_eq(actual expected)` found that something is
not as expected. In a test, this means the test fails: the message shows the
values to compare.

`rythme check` finds before running an `assert_eq` that can never pass,
because its two values are of kinds that are never equal:
Wrong:   assert_eq(parse_int("3") 3)      # a Result is never an Int
Right:   assert_eq(parse_int("3") Ok(3))

`check_all(property generator)` reports E015 too when a value makes the
property false: it shows the simplest value found, and the seed that gave it
(the same values come back on every run; `rythme test --seed N` tries others)."#,
            r#"E015 — 断言失败

`assert(condition)` 或 `assert_eq(actual expected)` 发现有东西和期望的
不一样。在测试中，这意味着测试失败：消息会显示要比较的值。

`rythme check` 会在运行之前发现永远不可能通过的 `assert_eq`，因为它的两个值
属于永远不会相等的类型：
错误：   assert_eq(parse_int("3") 3)      # Result 永远不是 Int
正确：   assert_eq(parse_int("3") Ok(3))

当某个值让性质不成立时，`check_all(property generator)` 也会报告 E015：
它会显示找到的最简单的值，以及产生它的种子（每次运行都会得到同样的值；
`rythme test --seed N` 会尝试其他值）。"#,
        ),
        (
            r#"E016 — Wrong use of ?, return, break or continue

`x?` takes the value out of Some(...) or Ok(...); on None or Err(...), it makes
the current function return it immediately. So it only works inside a
function, on an Option or a Result.

  fn total(a b)
    x = parse_int(a)?
    y = parse_int(b)?
    Ok(x + y)
  end

`return value` leaves a function too, so it is only written inside one.
Outside of a function, the code runs to its last line: put what must not
always run in an `if`.

`break` and `continue` are about the loop around them, `for` or `while`. A
function is not one: the function given to `each` or `map` cannot leave them.
  for x in xs do
    if x < 0 then break
    print(x)
  end"#,
            r#"E016 — ?、return、break 或 continue 用错了

`x?` 从 Some(...) 或 Ok(...) 中取出值；遇到 None 或 Err(...) 时，它会让当前
函数立即返回这个值。所以它只能在函数内部、对 Option 或 Result 使用。

  fn total(a b)
    x = parse_int(a)?
    y = parse_int(b)?
    Ok(x + y)
  end

`return value` 也会离开函数，所以它只能写在函数内部。在函数外面，代码会
一直运行到最后一行：请把不应该每次都运行的部分放进一个 `if`。

`break` 和 `continue` 属于包着它们的循环，`for` 或 `while`。函数不是循环：
传给 `each` 或 `map` 的函数不能离开它们。
  for x in xs do
    if x < 0 then break
    print(x)
  end"#,
        ),
        (
            r#"E017 — File problem

A file could not be read, or a file given to `use` was not found, or files
use each other in a circle. Paths in `use` are relative to the folder of the
file that contains the `use`. Programs are text files saved in UTF-8 (the
usual choice of editors).

`input()` also stops with this error when there is nothing more to read:
the keyboard input was closed (Ctrl-D), or the text sent to the program
(`rythme prog.ry < answers.txt`) has no more lines."#,
            r#"E017 — 文件问题

无法读取某个文件，或者找不到传给 `use` 的文件，或者文件之间循环使用。`use`
中的路径是相对于包含 `use` 的文件所在的文件夹。程序是以 UTF-8 保存的文本文件
（编辑器通常的选择）。

当没有更多内容可读时，`input()` 也会因这个错误而停止：键盘输入已关闭
（Ctrl-D），或者发送给程序的文本（`rythme prog.ry < answers.txt`）没有更多行了。"#,
        ),
        (
            r#"E018 — Unexpected character

This character has no meaning in Rythme here. Texts use straight double
quotes "...", powers use **, and comments start with #."#,
            r#"E018 — 意外的字符

这个字符在 Rythme 的这个位置没有意义。文本使用英文直双引号 "..."，幂运算
使用 **，注释以 # 开头。"#,
        ),
        (
            r#"E019 — if without else

An `if` without `else` is for doing something, or nothing:

  if x > 0 then print("positive")

When its value is used, it needs both cases, so that there is always one:

Wrong:   sign = if x > 0 then "positive"
Right:   sign = if x > 0 then "positive" else "negative"

The last line of a function is its value too:

Wrong:   fn sign(x)
           if x > 0 then "positive"
         end
Right:   fn sign(x)
           if x > 0 then "positive" else "negative"
         end

On several lines, an `if` is closed by `end`:

  if x > 0 then
    print("positive")
  else if x == 0 then
    print("zero")
  else
    print("negative")
  end"#,
            r#"E019 — if 没有 else

没有 `else` 的 `if` 用来做某件事，或者什么都不做：

  if x > 0 then print("positive")

当它的值会被使用时，两种情况都需要，这样才总有一个值：

错误：   sign = if x > 0 then "positive"
正确：   sign = if x > 0 then "positive" else "negative"

函数的最后一行也是它的值：

错误：   fn sign(x)
           if x > 0 then "positive"
         end
正确：   fn sign(x)
           if x > 0 then "positive" else "negative"
         end

写成多行时，`if` 用 `end` 结束：

  if x > 0 then
    print("positive")
  else if x == 0 then
    print("zero")
  else
    print("negative")
  end"#,
        ),
        (
            r#"E020 — Missing end

A function written on several lines, a `match`, a `do` block, or a loop or
an `if` whose body is on the following lines must finish with `end` on its
own line.

  fn greet(name)
    print("Hello {name}")
  end

  for x in [1 2 3] do
    print(x)
  end

On one line, a loop or an `if` is complete without it:
  for x in [1 2 3] do print(x)"#,
            r#"E020 — 缺少 end

写成多行的函数、`match`、`do` 代码块，以及主体写在后面几行的循环或 `if`，
必须以单独一行的 `end` 结束。

  fn greet(name)
    print("Hello {name}")
  end

  for x in [1 2 3] do
    print(x)
  end

写在一行时，循环或 `if` 不需要它就已经完整：
  for x in [1 2 3] do print(x)"#,
        ),
        (
            r#"E021 — Program stopped by fail

The program called `fail(message)`, which stops everything. For errors that
the caller could handle, return Err(message) instead."#,
            r#"E021 — 程序被 fail 停止

程序调用了 `fail(message)`，它会停止一切。对于调用者可以处理的错误，请改为
返回 Err(message)。"#,
        ),
        (
            r#"E022 — Impossible conversion

The text does not contain a number. When the text comes from a user or a
file, use the safe versions, which give a Result:

  match parse_int(input("Age? "))
    Ok(age) -> print("Next year: {age + 1}")
    Err(e) -> print(e)
  end"#,
            r#"E022 — 无法转换

文本中不包含数字。当文本来自用户或文件时，请使用安全的版本，它们会给出
Result：

  match parse_int(input("Age? "))
    Ok(age) -> print("Next year: {age + 1}")
    Err(e) -> print(e)
  end"#,
        ),
        (r#"E023 — Invalid value

The function received a value of the right kind, but outside of what it
accepts: a negative count, the minimum of an empty list, the square root of
a negative number, a date that does not exist (30 February), a range, a
list or a text too large, a whole number of more than 100000 digits... The
message explains the limit.

Tasks have it too: a cancelled task has no result, a closed channel receives
nothing, and a wait that nothing can end is an error, not a program that
never answers. The task that sends in a channel calls `close(channel)` when
it has finished."#, r#"E023 — 无效的值

函数收到的值类型正确，但超出了它接受的范围：负数的个数、空列表的最小值、
负数的平方根、不存在的日期（2 月 30 日）、太大的范围、列表或文本、超过
100000 位的整数……消息会说明限制是什么。

任务也会遇到它：被取消的任务没有结果，已关闭的通道不再接收任何值，
而永远无法结束的等待是一个错误，而不是一个永不响应的程序。
向通道发送的任务在结束时调用 `close(channel)`。"#,
        ),
        (
            r#"E024 — A value is lost

A line computes a value, but nothing uses it: only the last line of a block
gives its value, so the result is simply lost.

Wrong:   total = price
         - discount              # a new line: this is a separate statement
Right:   total = price -
           discount              # end the line with the operator to continue
Wrong:   x + 1                   # does not change x
Right:   x = x + 1               # or x += 1
To show a value, print it:  print(x + 1)"#,
            r#"E024 — 一个值丢失了

某一行计算了一个值，但没有任何东西使用它：只有代码块的最后一行会给出它的值，
所以这个结果就丢失了。

错误：   total = price
         - discount              # 新的一行：这是一条单独的语句
正确：   total = price -
           discount              # 用运算符结束这一行，才能接着写
错误：   x + 1                   # 不会改变 x
正确：   x = x + 1               # 或者 x += 1
要显示一个值，请打印它：  print(x + 1)"#,
        ),
        (
            r#"E025 — Project or package problem

The `rythme.toml` of the project (or the `rythme.lock` written by
`rythme install`) cannot be read, a dependency is not installed,
`rythme install` cannot download one, or the package index (`rythme
search`, `add`, `publish`) cannot be read or does not have what was asked.
There is no public registry for now: a dependency with a `version` needs a
registry or an index that you choose.
A `rythme.toml` looks like this:

  name = "hello"                 # a Rythme name in lower case
  version = "0.1.0"              # three numbers
  entry = "src/main.ry"          # the program (this one by default)

  [dependencies]
  mathlib = { git = "https://github.com/someone/mathlib", tag = "v1.0.0" }
  tools = { path = "../tools" }
  geometry = { version = "^1.2.0" }   # from a registry

Every value is a text, in quotes. A dependency from git needs a fixed
version, a `tag` or a `commit`, and the program `git`
(https://git-scm.com). After a change of `[dependencies]`, run
`rythme install` in the folder of the project. More: `rythme help projects`
and `rythme help packages`."#,
            r#"E025 — 项目或包的问题

无法读取项目的 `rythme.toml`（或者由 `rythme install` 写入的 `rythme.lock`），
某个依赖没有安装，`rythme install` 无法下载某个依赖，或者无法读取包索引
（`rythme search`、`add`、`publish`），或者包索引中没有所要的东西。
目前没有公共注册表：带 `version` 的依赖需要你选择的注册表或包索引。
`rythme.toml` 的样子是这样的：

  name = "hello"                 # 小写的 Rythme 名字
  version = "0.1.0"              # 三个数字
  entry = "src/main.ry"          # 程序（默认是这个）

  [dependencies]
  mathlib = { git = "https://github.com/someone/mathlib", tag = "v1.0.0" }
  tools = { path = "../tools" }
  geometry = { version = "^1.2.0" }   # 来自注册表

每个值都是写在引号里的文本。来自 git 的依赖需要固定的版本（`tag` 或
`commit`），还需要程序 `git`（https://git-scm.com）。修改 `[dependencies]`
之后，请在项目文件夹中运行 `rythme install`。更多信息：`rythme help projects`
和 `rythme help packages`。"#,
        ),
        (
            r#"E026 — Invalid regex

A regex (a regular expression, given to `matches`, `find_all`, `split_by`,
`replace_all`...) breaks one of its rules, or the replacement of
`replace_all` uses a group that does not exist. The message shows where.

Wrong:   find_all(text "([0-9]+")       # the `(` is never closed
Right:   find_all(text "([0-9]+)")
Wrong:   split_by(text "*")             # `*` repeats nothing
Right:   split_by(text "[*]")           # the sign * itself, in brackets
Wrong:   replace_all(date "(\\d+)-(\\d+)" "$3")    # only 2 groups
Right:   replace_all(date "(\\d+)-(\\d+)" "$2/$1")

In a Rythme text, a backslash is written twice ("\\d") and braces are
written \{ and \} ("[0-9]\{4\}"). `rythme help regex` shows everything a
regex can say. When the regex is written in the code, `rythme check` finds
the mistake before running."#,
            r#"E026 — 无效的正则表达式

正则表达式（传给 `matches`、`find_all`、`split_by`、`replace_all` 等的
regex）违反了它的某条规则，或者 `replace_all` 的替换文本使用了不存在的分组。
消息会显示问题在哪里。

错误：   find_all(text "([0-9]+")       # `(` 一直没有闭合
正确：   find_all(text "([0-9]+)")
错误：   split_by(text "*")             # `*` 没有可重复的内容
正确：   split_by(text "[*]")           # 符号 * 本身，放在方括号里
错误：   replace_all(date "(\\d+)-(\\d+)" "$3")    # 只有 2 个分组
正确：   replace_all(date "(\\d+)-(\\d+)" "$2/$1")

在 Rythme 文本中，反斜杠要写两次（"\\d"），花括号要写成 \{ 和 \}
（"[0-9]\{4\}"）。`rythme help regex` 列出了正则表达式能表达的一切。
如果正则表达式写在代码中，`rythme check` 会在运行之前发现错误。"#,
        ),
        (
            r#"W001 — Unused name

A name is defined but never used. It is often a typo or a forgotten step.
If it is on purpose, start the name with `_`: `_unused = ...`.

A function cannot change a name defined outside of it: it gives the new
value back.

Wrong:   fn add_one(n)
           n = n + 1             # lost when the function ends
         end
Right:   fn add_one(n) = n + 1
         count = add_one(count)"#,
            r#"W001 — 未使用的名字

一个名字被定义了，但从未使用。这通常是拼写错误或者漏掉了某个步骤。
如果是故意的，请让名字以 `_` 开头：`_unused = ...`。

函数不能改变外面的名字：它返回新值。

错误：   fn add_one(n)
           n = n + 1             # 函数结束时就丢失了
         end
正确：   fn add_one(n) = n + 1
         count = add_one(count)"#,
        ),
        (
            r#"W002 — Forgotten case

A `match` (or a function with several definitions) does not handle every
possible value. The message lists what is missing. If that value comes, the
program will stop with E006.

  type Light = Red | Orange | Green
  fn next(Red) = Green
  fn next(Green) = Orange
  # W002: `next` does not handle `Orange`. Add the missing definition:
  fn next(Orange) = Red"#,
            r#"W002 — 遗漏的情况

`match`（或者有多个定义的函数）没有处理所有可能的值。消息会列出缺少了什么。
如果出现了这个值，程序会以 E006 停止。

  type Light = Red | Orange | Green
  fn next(Red) = Green
  fn next(Green) = Orange
  # W002：`next` 没有处理 `Orange`。添加缺少的定义：
  fn next(Orange) = Red"#,
        ),
        (
            r#"W003 — Built-in function hidden

You defined a name that already belongs to a built-in function. In your file,
the name now means your definition. Choose another name to keep both."#,
            r#"W003 — 遮蔽了内置函数

你定义的名字已经属于一个内置函数。在你的文件中，这个名字现在表示你的定义。
如果想两个都保留，请换一个名字。"#,
        ),
        (
            r#"W004 — Case never reached

Cases are tried in order, and a value goes to the first one that fits. A
case (or a definition of a function) can never be used when:
  - a case before it accepts everything (`_`, or a plain name): put that
    one last;
  - a case before it already handles the same values: `1 -> ...` twice;
  - the value can never have this shape: a Text never matches a list
    pattern like `[first ..rest]`, a number never matches `Some(x)`;
  - a range is empty: `9..1` holds no number, write `1..9`.

  match name                     # `name` is a Text
    [first ..] -> first         # W004: a Text is not a list
    _ -> "?"
  end
To look at the characters of a text, use `chars(name)`."#,
            r#"W004 — 永远不会执行到的情况

情况是按顺序尝试的，值会进入第一个匹配的情况。在以下情况下，一个情况（或
函数的一个定义）永远不会被用到：
  - 它前面的某个情况接受一切（`_` 或一个普通名字）：请把那个情况放在最后；
  - 它前面的某个情况已经处理了同样的值：`1 -> ...` 写了两次；
  - 值永远不可能是这种形状：Text 永远不会匹配 `[first ..rest]` 这样的
    列表模式，数字永远不会匹配 `Some(x)`；
  - 范围是空的：`9..1` 不包含任何数字，请写 `1..9`。

  match name                     # `name` 是一个 Text
    [first ..] -> first         # W004：Text 不是列表
    _ -> "?"
  end
要查看文本中的字符，请使用 `chars(name)`。"#,
        ),
        (
            r#"W005 — Unknown function after a dot

`value.name(args)` calls the function `name(value args)`, or the field `name`
of a record. No function has this name, and no record of the file has such a
field: it is probably a typo.

Wrong:   fn size(xs) = xs.lenght()
Right:   fn size(xs) = xs.len()"#,
            r#"W005 — 点后面是未知的函数

`value.name(args)` 会调用函数 `name(value args)`，或者记录的字段 `name`。
没有函数叫这个名字，文件中也没有记录有这样的字段：很可能是拼写错误。

错误：   fn size(xs) = xs.lenght()
正确：   fn size(xs) = xs.len()"#,
        ),
        (
            r#"W006 — Comparison always false

Values of different kinds are never equal: Rythme never converts them
silently. When `x` is a number, `x == "1"` is always false and `x != "1"`
always true. It is often a forgotten conversion, or a value inside an Option
compared as if it were outside.

Wrong:   if age == "3" then ...              (a number and a text)
Right:   if age == 3 then ...
Wrong:   get(scores "ada") == 19            (an Option and a number)
Right:   get(scores "ada") == Some(19)
Right:   unwrap_or(get(scores "ada") 0) == 19"#,
            r#"W006 — 比较总是为假

不同种类的值永远不相等：Rythme 从不悄悄地转换它们。当 `x` 是数字时，
`x == "1"` 总是为假，`x != "1"` 总是为真。这通常是忘了转换，或者把 Option
里面的值当成在外面来比较。

错误：   if age == "3" then ...              （一个数字和一个文本）
正确：   if age == 3 then ...
错误：   get(scores "ada") == 19            （一个 Option 和一个数字）
正确：   get(scores "ada") == Some(19)
正确：   unwrap_or(get(scores "ada") 0) == 19"#,
        ),
        (
            r#"W007 — Test that can never fail

A test fails only when it stops with an error, or when it ends with `false`,
`None` or `Err(...)`. A test that only computes or prints a value with
functions that never stop, and never compares it with what is expected,
can never fail: it checks nothing.

Wrong:   test "length" = len([1 2])
Wrong:   test "length" = print(len([1 2]))
Right:   test "length" = assert_eq(len([1 2]) 2)
Right:   test "length" = len([1 2]) == 2"#,
            r#"W007 — 永远不会失败的测试

测试只有在因错误而停止，或者以 `false`、`None` 或 `Err(...)` 结束时才会失败。
如果一个测试只是用永远不会停止的函数计算或打印一个值，却从不把它和期望值
比较，它就永远不会失败：它什么也没有检查。

错误：   test "length" = len([1 2])
错误：   test "length" = print(len([1 2]))
正确：   test "length" = assert_eq(len([1 2]) 2)
正确：   test "length" = len([1 2]) == 2"#,
        ),
        (
            r#"W008 — Result lost

Values never change in Rythme: `push(list 4)` does not add 4 to `list`, it
gives a new list. A line that only calls such a function, and does nothing
with what it gives, does nothing at all.

Wrong:   push(numbers 4)               # `numbers` is unchanged
Right:   numbers = push(numbers 4)     # the name gets the new list
Wrong:   name.upper()
Right:   print(name.upper())

An error can be lost too: `write_file` gives `Err(message)` when it fails,
and does not stop the program. So can the error of a task (`async fn`) that
is never awaited.

Wrong:   write_file("a.txt" "hi")            # nothing says that it failed
Right:   unwrap(write_file("a.txt" "hi"))    # stops, and says why
On purpose:   _ = write_file("a.txt" "hi")"#,
            r#"W008 — 结果丢失了

在 Rythme 中值永远不会改变：`push(list 4)` 不会把 4 加到 `list` 中，它会
给出一个新列表。如果一行只调用这样的函数，却不使用它给出的结果，这一行就
什么也没做。

错误：   push(numbers 4)               # `numbers` 没有改变
正确：   numbers = push(numbers 4)     # 名字得到新的列表
错误：   name.upper()
正确：   print(name.upper())

错误也可能丢失：`write_file` 失败时给出 `Err(message)`，但不会停止程序。
从未被等待的任务（`async fn`）的错误也是这样。

错误：   write_file("a.txt" "hi")            # 失败了也没有任何提示
正确：   unwrap(write_file("a.txt" "hi"))    # 停止，并说明原因
故意忽略时：  _ = write_file("a.txt" "hi")"#,
        ),
        (
            r#"W009 — A function shown instead of its value

A function shown in a text or printed appears as `<fn name>`. To show what
it gives, call it, with parentheses, even when it takes no argument.

  fn greeting() = "hello"
Wrong:   print("{greeting}")          # shows <fn greeting>
Right:   print("{greeting()}")        # shows hello"#,
            r#"W009 — 显示的是函数而不是它的值

在文本中显示或打印出来的函数会显示为 `<fn name>`。要显示它给出的结果，请
带括号调用它，即使它不接受参数。

  fn greeting() = "hello"
错误：   print("{greeting}")          # 显示 <fn greeting>
正确：   print("{greeting()}")        # 显示 hello"#,
        ),
        (
            r#"W010 — Ranges that overlap

A range pattern `a..b` matches the numbers from `a` to `b`, both included.
When two ranges of a `match` (or of the definitions of a function) share
numbers, these numbers always go to the first one: the second never sees
them. It is often an end written twice.

Wrong:   match age
           0..18 -> "young"
           18..65 -> "adult"         # W010: 18 goes to "young"
           _ -> "senior"
         end
Right:   0..17 -> "young"
         18..64 -> "adult"
For decimal numbers, which fall between 17 and 18, compare instead:
  a if a < 18 -> "young""#,
            r#"W010 — 范围有重叠

范围模式 `a..b` 匹配从 `a` 到 `b` 的数字，两端都包括。当 `match`（或函数的
定义）中的两个范围有共同的数字时，这些数字总是进入第一个范围：第二个范围
永远看不到它们。这通常是某个端点写了两次。

错误：   match age
           0..18 -> "young"
           18..65 -> "adult"         # W010：18 会进入 "young"
           _ -> "senior"
         end
正确：   0..17 -> "young"
         18..64 -> "adult"
对于落在 17 和 18 之间的小数，请改为比较：
  a if a < 18 -> "young""#,
        ),
        (
            r#"W011 — Index or subtraction instead of a call

A call always has parentheses. When the file gives `show` a value somewhere
(with `=`, as a parameter of a function, or in a pattern), `show [1]` is an
index and `show -1` a subtraction, everywhere in the file, even where `show`
is a function. The value may be given far away, to a parameter of another
function.

Wrong:   fn show(xs) = print(xs)
         fn twice(show) = show * 2
         fn one() = show [1]         # W011: an index of the function
Right:   fn one() = show([1])
Or give the parameter another name: fn twice(n) = n * 2"#,
            r#"W011 — 索引或减法，而不是调用

调用总是带括号。如果文件在某处给了 `show` 一个值（用 `=`、作为函数的参数，
或在模式中），那么在整个文件里 `show [1]` 都是索引，`show -1` 都是减法，
即使在 `show` 是函数的地方也是如此。这个值可能在很远的地方给出，比如另一个
函数的参数。

错误：   fn show(xs) = print(xs)
         fn twice(show) = show * 2
         fn one() = show [1]         # W011：对函数取索引
正确：   fn one() = show([1])
或者给参数换个名字：fn twice(n) = n * 2"#,
        ),
        (
            r#"W012 — A space between values

In a list, a record or the arguments of a call, a space separates the
values, with or without commas: a space before `-x`, `[` or `(` starts a new
value. `[1 -2]` is two numbers, `[[1] [2]]` two lists, `[f (x)]` a function
and a value. Without the space, or with spaces on both sides of `-`, it is
one value: `x - 1`, `x-1`, `xs[0]`, `f(x)`.

Elsewhere there is only one value: `y = x -1` subtracts, `xs [0]` is an
index and `f (x)` a call, but they look like two values. `rythme fix`
writes them `x - 1`, `xs[0]` and `f(x)`.

In a list or a call, the warning points at a function followed by a value
in parentheses, surely a call written with a space, and at a space that
separates two values where the others are separated by commas: before
Rythme 2.2, `[x -1, 2]` subtracted.

Wrong:   y = x -1                    # W012: subtracts, looks like two values
         print([f (2)])              # W012: f is not called
         total = sum([a -b, c])      # W012: three values
Right:   y = x - 1
         print([f(2)])
         total = sum([a - b, c])"#,
            r#"W012 — 值之间的空格

在列表、记录或调用的参数中，空格分隔各个值，不管有没有逗号：
`-x`、`[` 或 `(` 前面的空格开始一个新值。`[1 -2]` 是两个数，
`[[1] [2]]` 是两个列表，`[f (x)]` 是一个函数和一个值。没有空格，或者 `-`
两边都有空格时，就是一个值：`x - 1`、`x-1`、`xs[0]`、`f(x)`。

在其他地方只有一个值：`y = x -1` 是减法，`xs [0]` 是索引，`f (x)` 是调用，
但它们看起来像两个值。`rythme fix` 会把它们写成 `x - 1`、`xs[0]` 和 `f(x)`。

在列表或调用中，这个警告会指出后面跟着括号里的值的函数（这多半是一个
写了空格的调用），以及在其他值都用逗号分隔时分隔两个值的空格：在
Rythme 2.2 之前，`[x -1, 2]` 是减法。

错误：   y = x -1                    # W012：减法，看起来像两个值
         print([f (2)])              # W012：f 没有被调用
         total = sum([a -b, c])      # W012：三个值
正确：   y = x - 1
         print([f(2)])
         total = sum([a - b, c])"#,
        ),
        (
            r#"W013 — A line outside the `else`

On several lines, `end` closes an `if`. Without it, each branch holds one
expression: a second line under the `else` is not part of it, and runs in
every case, even when the condition is true.

Wrong:   if age >= 18 then
           print("adult")
         else
           print("minor")
           print("no entry")      # W013: also shown to adults
Right:   if age >= 18 then
           print("adult")
         else
           print("minor")
           print("no entry")
         end

If the line does come after the `if`, align it with the `if`."#,
            r#"W013 — `else` 外面的一行

写成多行时，用 `end` 结束 `if`。没有 `end` 时，每个分支只有一个表达式：
`else` 下面的第二行不属于它，任何情况下都会运行，即使条件为真。

错误：   if age >= 18 then
           print("adult")
         else
           print("minor")
           print("no entry")      # W013：成年人也会看到
正确：   if age >= 18 then
           print("adult")
         else
           print("minor")
           print("no entry")
         end

如果这一行确实是接在 `if` 之后的，请让它和 `if` 对齐。"#,
        ),
        ("Defines a function: `fn name(x) = expression`, or with its body on the following lines, finished by `end`. Without a name, `fn(x) = x * 2` is an anonymous function.", "定义一个函数：`fn name(x) = expression`，或者把函数体写在后面几行，并以 `end` 结束。没有名字的 `fn(x) = x * 2` 是匿名函数。"),
        ("Before `fn`, at the top level of a file: `async fn name(x) = ...` defines a function whose call starts it at once and gives a Task; `await task` gives its result. Tasks run at the same time, on other cores: start several, then await them. `async` is a keyword only before `fn`; elsewhere it is a name like any other.", "写在 `fn` 前面，位于文件的最外层：`async fn name(x) = ...` 定义一个函数，调用它会立即启动它并给出一个 Task；`await task` 给出它的结果。任务在其他核心上同时运行：先启动几个，再等待它们。`async` 只有在 `fn` 前面才是关键字；在别处它是一个普通的名字。"),
        ("Before a value: `await task` waits for a task (the call of an `async fn`) and gives its result, like `await(task)`. An error in the task stops the program at the `await`. `await_all(tasks)` waits for a list of tasks. `await_for(task seconds)` waits no longer than that time. A channel (`channel()`, `send`, `close`) gives values while the task runs.", "写在一个值前面：`await task` 等待一个任务（一次 `async fn` 调用）并给出它的结果，和 `await(task)` 一样。任务中的错误会让程序在这个 `await` 处停止。`await_all(tasks)` 等待一个任务列表。`await_for(task 秒数)` 只等待这么长时间。通道（`channel()`、`send`、`close`）在任务运行时给出值。"),
        ("Chooses between two values, `if condition then value else other`, or does something only when a condition is true, without `else`. On several lines, it is closed by `end`.", "在两个值之间选择：`if condition then value else other`；或者不写 `else`，只在条件为真时做某件事。写成多行时，用 `end` 结束。"),
        ("Separates the condition of an `if` from the value it gives when the condition is true.", "把 `if` 的条件和条件为真时给出的值分开。"),
        ("Gives the value of an `if` when the condition is false; `else if` chains several conditions. An `if` that only does something (`if ready then print(x)`) needs no `else`.", "给出条件为假时 `if` 的值；`else if` 可以串联多个条件。只是做某件事的 `if`（`if ready then print(x)`）不需要 `else`。"),
        ("Removed in Rythme 3.0: write the opposite with `not`, `if not condition then a else b`. `rythme fix` rewrites it.", "已在 Rythme 3.0 中移除：用 `not` 写出相反的条件，`if not condition then a else b`。`rythme fix` 会改写它。"),
        ("Chooses according to the shape of a value: one case per line, `pattern -> result`, finished by `end`. Cases are tried in order, and `rythme check` warns about forgotten cases.", "根据值的形状进行选择：每行一种情况，`pattern -> result`，以 `end` 结束。情况按顺序尝试，`rythme check` 会对遗漏的情况发出警告。"),
        ("Closes a block: a function written on several lines, a `match`, a `for` or a `while`, an `if` on several lines, a `do` or a `test`.", "结束一个代码块：写成多行的函数、`match`、`for` 或 `while`、多行的 `if`、`do` 或 `test`。"),
        ("Goes through a list, one element at a time: `for x in list do ... end` runs the body for each element, and gives `()`. The body may give new values to the names of the code around the loop (`total += x`). When the body follows `do` on the same line, the loop is complete without `end`: `for x in list do print(x)`. The name may be a pattern (`for [i x] in enumerate(xs)`); a dict gives two names, its key and its value; a set works too. The next turn always gives the name its next element, even if the body changed it: to skip some, use a `while`. A change of this name does not change the list: for that, write `for [i x] in enumerate(xs) do xs[i].hp -= 1`.", "逐个元素遍历列表：`for x in list do ... end` 对每个元素执行循环体，并给出 `()`。循环体可以给循环周围代码中的名字赋新值（`total += x`）。如果循环体紧跟在 `do` 后面、写在同一行，循环不需要 `end` 就已经完整：`for x in list do print(x)`。名字可以是一个模式（`for [i x] in enumerate(xs)`）；字典给出两个名字，键和值；集合也可以。到了下一轮，名字总会得到下一个元素，即使循环体改变过它：要跳过一些元素，请使用 `while`。改变这个名字不会改变列表：要改变列表，请写 `for [i x] in enumerate(xs) do xs[i].hp -= 1`。"),
        ("Repeats its body while a condition is true: `while condition do ... end`. The body gives a new value to a name the condition reads, or the loop never ends. When the body follows `do` on the same line, the loop is complete without `end`. It gives `()`.", "只要条件为真就重复执行循环体：`while condition do ... end`。循环体要给条件读取的某个名字一个新值，否则循环永远不会结束。如果循环体紧跟在 `do` 后面、写在同一行，循环不需要 `end` 就已经完整。它给出 `()`。"),
        ("Leaves the function at once, with a value: `return value` (`return` alone gives `()`). The last line of a function already gives its value: `return` is for leaving earlier, from an `if` or a loop. In a `fn(x) ... end` given to `each`, it leaves only that `fn`: to leave the whole function, use a `for` loop.", "立刻离开函数，并带回一个值：`return value`（单独的 `return` 给出 `()`）。函数的最后一行本来就会给出它的值：`return` 用来提前离开，比如从 `if` 或循环里。在交给 `each` 的 `fn(x) ... end` 中，它只离开这个 `fn`：要离开整个函数，请使用 `for` 循环。"),
        ("In a `for` loop, separates the names from what the loop goes through: `for x in list do ... end`. Elsewhere, `in` is a name like any other: to know if a list, a text or a dict contains a value, write `contains(xs x)`.", "在 `for` 循环中，把名字和循环遍历的对象分开：`for x in list do ... end`。在其他地方，`in` 和别的名字一样：要知道列表、文本或字典是否包含某个值，请写 `contains(xs x)`。"),
        ("Groups several steps inside an expression, up to `end`. The last line gives the value. It also opens the body of a `for` loop.", "把表达式中的多个步骤组合在一起，直到 `end`。最后一行给出值。它也用来开始 `for` 循环的循环体。"),
        ("Defines your own type and its variants. Each variant is a constructor, with or without fields.", "定义你自己的类型及其变体。每个变体都是一个构造器，可以带字段，也可以不带。"),
        ("Defines a test, next to the code. `rythme test file.ry` runs the tests of the file.", "在代码旁边定义一个测试。`rythme test file.ry` 会运行文件中的测试。"),
        ("Uses another file through its name: `use geometry`, then `geometry.area(2)`. The path is relative to the folder of the file that contains `use`.", "通过名字使用另一个文件：`use geometry`，然后 `geometry.area(2)`。路径是相对于包含 `use` 的文件所在的文件夹。"),
        ("True when both conditions are true. The second one is computed only if the first one is true.", "当两个条件都为真时为真。只有第一个条件为真时，才会计算第二个。"),
        ("True when at least one of the conditions is true. The second one is computed only if the first one is false.", "当至少一个条件为真时为真。只有第一个条件为假时，才会计算第二个。"),
        ("Inverts a condition: `not true` is `false`.", "对条件取反：`not true` 是 `false`。"),
        ("One of the two values of the type Bool.", "Bool 类型的两个值之一。"),
        ("Shows values on the screen, separated by spaces, then always goes to the next line. To write a line piece by piece, build it in a text first, then print it.", "在屏幕上显示值，用空格分隔，然后总是会换行。如果想一段一段地写出一行，请先把它拼成一个文本，再显示出来。"),
        ("Shows a value with its position in the code (on the error output) and returns it unchanged. Handy in the middle of a pipeline.", "显示一个值及其在代码中的位置（输出到错误输出），并原样返回它。在管道中间很方便。"),
        ("Converts any value to text. With a number of decimals, writes a number with exactly that many digits after the point.", "把任意值转换成文本。如果给出小数位数，会把数字写成小数点后正好有这么多位。"),
        ("Shows the prompt, then reads a line typed on the keyboard and returns it as text. For a number, convert it: `age = int(input(\"Your age? \"))`.", "显示提示语，然后读取键盘输入的一行，并把它作为文本返回。如果需要数字，请转换它：`age = int(input(\"Your age? \"))`。"),
        ("Reads all the lines of the standard input, until its end: `Ok(list of texts)`, or `Err(message)` if it cannot be read. For `rythme count.ry < names.txt`, or text typed until Ctrl-D (Ctrl-Z then Enter on Windows).", "读取标准输入的所有行，直到结尾：`Ok(list of texts)`，如果无法读取则为 `Err(message)`。用于 `rythme count.ry < names.txt`，或者一直输入到 Ctrl-D（Windows 上是 Ctrl-Z 再按回车）的文本。"),
        ("Returns the name of the type of a value: \"Int\", \"Float\", \"Text\", \"Bool\", \"List\", \"Record\", \"Function\", \"Unit\" (for `()`), \"Symbol\" (for `:ok`), \"Option\", \"Result\", or the name of your own type.", "返回值的类型名：\"Int\"、\"Float\"、\"Text\"、\"Bool\"、\"List\"、\"Record\"、\"Function\"、\"Unit\"（表示 `()`）、\"Symbol\"（表示 `:ok`）、\"Option\"、\"Result\"，或者你自己的类型的名字。"),
        ("Shows help: about a function (`help(map)`), a topic (`help(\"lists\")`), or what you can do with a value (`help([1 2])`).", "显示帮助：关于一个函数（`help(map)`）、一个主题（`help(\"lists\")`），或者一个值能做什么（`help([1 2])`）。"),
        ("Stops with an error if the condition is false. Mostly used in tests.", "如果条件为假，就以错误停止。主要用于测试。"),
        ("Stops with an error showing both values if they are different. Mostly used in tests.", "如果两个值不同，就以显示这两个值的错误停止。主要用于测试。"),
        ("Stops the program with an error message. Prefer returning `Err(...)` for errors that can be handled.", "以一条错误消息停止程序。对于可以处理的错误，最好返回 `Err(...)`。"),
        ("Returns the list of the words given after the file name on the command line.", "返回命令行中文件名后面给出的单词列表。"),
        ("Reads the options of the command line (the words of `args()`, or the list given) into a record, in a Result: `--name=value` gives the text `value`, `--name` and `-n` give `true`, a `-` in a name becomes `_`, and the other words are in the field `args` (all of them after `--`). An option given twice, or a word like `-abc`, gives `Err(message)`. Use `get(opts \"name\")` or `contains(opts \"name\")` for an option that may be missing.", "把命令行的选项（`args()` 的单词，或者给出的列表）读入一个记录，放在 Result 中：`--name=value` 给出文本 `value`，`--name` 和 `-n` 给出 `true`，名字中的 `-` 变成 `_`，其他单词放在字段 `args` 中（`--` 之后的所有单词也是）。给了两次的选项，或者像 `-abc` 这样的单词，会给出 `Err(message)`。对于可能缺失的选项，请使用 `get(opts \"name\")` 或 `contains(opts \"name\")`。"),
        ("The value of an environment variable of the system, as an Option: `Some(text)`, or `None` if it is not set.", "系统中某个环境变量的值，作为 Option：`Some(text)`，如果没有设置则为 `None`。"),
        ("Stops the program immediately. The code (0 by default) tells the system if everything went well (0) or not; Rythme itself exits with 1 after an error in the program (see `rythme help system`).", "立即停止程序。代码（默认为 0）告诉系统一切是否正常（0）；程序中出错后，Rythme 本身以 1 退出（参见 `rythme help system`）。"),
        ("Returns the current time in seconds (a Float), counted from 1 January 1970. Subtract two times to measure a duration.", "返回当前时间，以秒为单位（一个 Float），从 1970 年 1 月 1 日开始计算。把两个时间相减可以测量时长。"),
        ("random() gives a decimal number between 0 and 1; random(a b) a whole number from a to b (included); random(list) a random element.", "random() 给出 0 到 1 之间的小数；random(a b) 给出从 a 到 b（包括两端）的整数；random(list) 给出一个随机元素。"),
        ("Absolute value: the number without its sign.", "绝对值：去掉符号的数。"),
        ("The smallest of the values, or of the elements of a list.", "这些值中，或者列表的元素中最小的一个。"),
        ("The largest of the values, or of the elements of a list.", "这些值中，或者列表的元素中最大的一个。"),
        ("Square root.", "平方根。"),
        ("x to the power n (same as `x ** n`).", "x 的 n 次幂（等同于 `x ** n`）。"),
        ("Rounds down to a whole number.", "向下取整。"),
        ("Rounds up to a whole number.", "向上取整。"),
        ("Rounds to the nearest whole number, or to the given number of decimal digits. To always show 2 decimals, as in a price: `text(x 2)`.", "四舍五入到最接近的整数，或者到给定的小数位数。如果总是要显示 2 位小数，比如价格：`text(x 2)`。"),
        ("Converts to a whole number (Int): decimals are cut, texts are read. To keep the decimals, as in a price: `float`.", "转换成整数（Int）：小数部分被截掉，文本会被读取。如果要保留小数，比如价格：`float`。"),
        ("Converts to a decimal number (Float).", "转换成小数（Float）。"),
        ("Sine (x in radians).", "正弦（x 的单位是弧度）。"),
        ("Cosine (x in radians).", "余弦（x 的单位是弧度）。"),
        ("Tangent (x in radians).", "正切（x 的单位是弧度）。"),
        ("Arc sine: the angle (in radians) whose sine is x, for x from -1 to 1.", "反正弦：正弦为 x 的角（单位是弧度），x 的范围是 -1 到 1。"),
        ("Arc cosine: the angle (in radians) whose cosine is x, for x from -1 to 1.", "反余弦：余弦为 x 的角（单位是弧度），x 的范围是 -1 到 1。"),
        ("Arc tangent: the angle (in radians) whose tangent is y. With two numbers, the angle of the point (x, y), from -pi to pi.", "反正切：正切为 y 的角（单位是弧度）。给出两个数时，是点 (x, y) 的角，范围是 -pi 到 pi。"),
        ("Logarithm: natural (base e) by default, or in the given base.", "对数：默认是自然对数（以 e 为底），或者以给定的数为底。"),
        ("e to the power x.", "e 的 x 次幂。"),
        ("Is the whole number even?", "这个整数是偶数吗？"),
        ("Is the whole number odd?", "这个整数是奇数吗？"),
        ("Greatest common divisor of two whole numbers: the largest number that divides both.", "两个整数的最大公约数：能同时整除两者的最大的数。"),
        ("Least common multiple of two whole numbers: the smallest number divisible by both.", "两个整数的最小公倍数：能被两者同时整除的最小的数。"),
        ("Length of a text (in characters), a list, a record, a dict or a set.", "文本（按字符计）、列表、记录、字典或集合的长度。"),
        ("The text in uppercase.", "转换成大写的文本。"),
        ("The text in lowercase.", "转换成小写的文本。"),
        ("The text with its first character in uppercase (the rest is unchanged).", "第一个字符变成大写的文本（其余部分不变）。"),
        ("The text without spaces and line breaks at the start and the end.", "去掉开头和结尾的空格和换行的文本。"),
        ("Adds `fill` (a space by default) before the text until it is `width` characters long: numbers line up in columns. A value that is not a text is first shown as `print` shows it.", "在文本前面添加 `fill`（默认是空格），直到它有 `width` 个字符：数字会按列对齐。不是文本的值会先按 `print` 显示的样子转换。"),
        ("Adds `fill` (a space by default) after the text until it is `width` characters long.", "在文本后面添加 `fill`（默认是空格），直到它有 `width` 个字符。"),
        ("Cuts a text into a list of texts. Without separator, cuts at spaces.", "把文本切分成文本列表。没有分隔符时，按空白切分。"),
        ("Glues the elements of a list into one text, with the separator between them.", "把列表的元素粘成一个文本，元素之间放上分隔符。"),
        ("Does the text contain this piece of text? Does the list (or the set) contain this element? Does the record have this field, or the dict this key?", "文本中包含这段文本吗？列表（或集合）中包含这个元素吗？记录有这个字段吗，或者字典有这个键吗？"),
        ("Does the text start with this piece of text?", "文本以这段文本开头吗？"),
        ("Does the text end with this piece of text?", "文本以这段文本结尾吗？"),
        ("Replaces every occurrence of `old` by `new`.", "把每一处 `old` 替换成 `new`。"),
        ("The list of the characters of a text.", "文本的字符列表。"),
        ("The list of the lines of a text.", "文本的行列表。"),
        ("The number of a character (its Unicode code point).", "字符的编号（它的 Unicode 码位）。"),
        ("The character with this number (Unicode code point): the opposite of `char_code`.", "具有这个编号（Unicode 码位）的字符：`char_code` 的反操作。"),
        ("Is the text made only of digits from 0 to 9 (and not empty)?", "文本是否只由 0 到 9 的数字组成（并且不为空）？"),
        ("Is the text made only of letters, accented ones included (and not empty)?", "文本是否只由字母组成，包括带重音的字母（并且不为空）？"),
        ("Is the text made only of spaces, tabs and line breaks (and not empty)?", "文本是否只由空格、制表符和换行组成（并且不为空）？"),
        ("A text or a list repeated n times.", "重复 n 次的文本或列表。"),
        ("Reads a whole number from a text: `Ok(number)`, or `Err(message)` if the text is not a number.", "从文本中读取整数：`Ok(number)`，如果文本不是数字则为 `Err(message)`。"),
        ("Reads a decimal number from a text: `Ok(number)` or `Err(message)`.", "从文本中读取小数：`Ok(number)` 或 `Err(message)`。"),
        ("Reads a JSON text: `Ok(value)`, or `Err(message)` if the text is not valid JSON. Objects become records, arrays lists, and null `None`: a field that is null gives `Some(None)` with `get` and `dig` (what to do with it: `rythme help json`).", "读取 JSON 文本：`Ok(value)`，如果文本不是有效的 JSON 则为 `Err(message)`。对象变成记录，数组变成列表，null 变成 `None`：对于值为 null 的字段，`get` 和 `dig` 给出 `Some(None)`（怎么处理它：`rythme help json`）。"),
        ("Writes a value as JSON text: records become objects, lists arrays, and `None` null. With `indent`, one element per line, shifted by that many spaces.", "把一个值写成 JSON 文本：记录变成对象，列表变成数组，`None` 变成 null。带 `indent` 时，每行一个元素，缩进这么多个空格。"),
        ("The text without spaces and line breaks at the start.", "去掉开头的空格和换行的文本。"),
        ("The text without spaces and line breaks at the end.", "去掉结尾的空格和换行的文本。"),
        ("The list of the words of a text: letters and digits, accents included, with `'` or `-` inside a word. Punctuation and spaces separate them.", "文本中的单词列表：字母和数字，包括带重音的字母，单词内部可以有 `'` 或 `-`。标点和空白把它们分开。"),
        ("Are the two texts the same when uppercase and lowercase letters count as equal?", "在大写和小写字母视为相同时，两个文本是否相同？"),
        ("Writes a number for people: thousands separated, with exactly `decimals` decimals if given, in the style of a language: \"en\" (1,234.5, by default), \"fr\" (1 234,5), \"de\", \"es\", \"it\", \"nl\" or \"pt\" (1.234,5). To line it up in a column, use `pad_left`.", "把数字写成方便人阅读的形式：千位分隔，如果给出 `decimals` 则正好保留这么多位小数，按某种语言的习惯：\"en\"（1,234.5，默认）、\"fr\"（1 234,5）、\"de\"、\"es\"、\"it\"、\"nl\" 或 \"pt\"（1.234,5）。要按列对齐，请使用 `pad_left`。"),
        ("Does the whole text match the regex (a regular expression: see `rythme help regex`)? To look for the regex anywhere in the text, use `find_first`.", "整个文本是否匹配这个正则表达式（参见 `rythme help regex`）？要在文本中的任何位置查找，请使用 `find_first`。"),
        ("The first piece of the text that matches the regex, as an Option: `Some(piece)`, or `None` if there is none.", "文本中第一个匹配正则表达式的片段，作为 Option：`Some(piece)`，如果没有则为 `None`。"),
        ("Every piece of the text that matches the regex, from left to right.", "文本中每一个匹配正则表达式的片段，从左到右。"),
        ("The first match of the regex, as an Option of a list: the whole piece, then the text of each group `(...)`, in order (\"\" for a group that matched nothing).", "正则表达式的第一个匹配，作为列表的 Option：先是整个片段，然后按顺序是每个分组 `(...)` 的文本（没有匹配到内容的分组为 \"\"）。"),
        ("Like `captures`, for every match: a list of lists.", "和 `captures` 一样，但针对每一个匹配：一个由列表组成的列表。"),
        ("The first match of a regex with named groups `(?<name>...)`, as an Option of a record: one field for each name.", "带命名分组 `(?<name>...)` 的正则表达式的第一个匹配，作为记录的 Option：每个名字一个字段。"),
        ("Cuts a text at every piece that matches the regex.", "在每个匹配正则表达式的片段处切分文本。"),
        ("Replaces every piece that matches the regex. `new` is a text, where `$1` stands for the text of group 1 (`$<name>` for a named group, `$0` for the whole piece, `$$` for a `$`), or a function that receives each piece and gives its replacement.", "替换每个匹配正则表达式的片段。`new` 是一个文本，其中 `$1` 表示第 1 个分组的文本（`$<name>` 表示命名分组，`$0` 表示整个片段，`$$` 表示一个 `$`），或者是一个函数，它接收每个片段并给出替换后的内容。"),
        ("Applies the function f to each element and returns the list of the results. Also works on Option and Result, and on a set (giving the set of the results).", "对每个元素应用函数 f，返回结果组成的列表。也适用于 Option 和 Result，以及集合（得到结果组成的集合）。"),
        ("Keeps only the elements for which f returns true. Also works on a set, and on a dict, where f receives each key and its value.", "只保留让 f 返回 true 的元素。也适用于集合，以及字典（这时 f 接收每个键和它的值）。"),
        ("Combines all the elements into one value: starts with `start`, then computes f(result element) for each element.", "把所有元素合并成一个值：从 `start` 开始，然后对每个元素计算 f(result element)。"),
        ("Like fold, but gives the list of every intermediate result: running totals, for example.", "和 fold 一样，但给出每个中间结果组成的列表：例如累计和。"),
        ("Calls f on each element, for its effect (like printing). Returns (). Also works on a set, and on a dict, where f receives each key and its value.", "对每个元素调用 f，为了它的效果（比如打印）。返回 ()。也适用于集合，以及字典（这时 f 接收每个键和它的值）。"),
        ("The sum of the numbers of a list; with f, the sum of f(x) for each element.", "列表中数字的和；带 f 时，是每个元素的 f(x) 的和。"),
        ("The product of the numbers of a list.", "列表中数字的积。"),
        ("The first element of a list (or character of a text), as an Option: `Some(x)`, or `None` if there is none. With n, the first n elements (like `take`).", "列表的第一个元素（或文本的第一个字符），作为 Option：`Some(x)`，如果没有则为 `None`。带 n 时，是前 n 个元素（同 `take`）。"),
        ("The last element of a list (or character of a text), as an Option. With n, the last n elements.", "列表的最后一个元素（或文本的最后一个字符），作为 Option。带 n 时，是最后 n 个元素。"),
        ("The element at a position of a list or text, the field of a record, or the value of a key of a dict, as an Option (never an error). Negative positions count from the end.", "列表或文本中某个位置的元素、记录的字段，或字典中某个键的值，作为 Option（永远不会出错）。负数位置从末尾开始数。"),
        ("A new list with x added at the end; or a new set with x added.", "在末尾添加了 x 的新列表；或者添加了 x 的新集合。"),
        ("A new list where the element at position i is replaced by x. Negative positions count from the end.", "把位置 i 的元素替换成 x 的新列表。负数位置从末尾开始数。"),
        ("A new list with x inserted so that it is at position i (-1 adds it at the end).", "插入 x 使它位于位置 i 的新列表（-1 表示添加到末尾）。"),
        ("A new list without the element at position i. Negative positions count from the end.", "去掉位置 i 的元素的新列表。负数位置从末尾开始数。"),
        ("The list or text in reverse order.", "顺序反转的列表或文本。"),
        ("The list sorted from smallest to largest (numbers; texts letter by letter: capitals first, accented letters after z). For the largest first: `sort(list) |> reverse`.", "从小到大排序的列表（数字按大小；文本逐个字母比较：大写字母在前，带重音符号的字母排在 z 之后）。如果要从大到小：`sort(list) |> reverse`。"),
        ("Sorts the list by the value that the function `key` gives for each element. Elements with the same value keep their order.", "按函数 `key` 为每个元素给出的值对列表排序。值相同的元素保持原来的顺序。"),
        ("The list without duplicates (the first occurrence is kept).", "去掉重复元素的列表（保留第一次出现的元素）。"),
        ("The elements of the list in a random order.", "随机排列的列表元素。"),
        ("The part of a list or text from position `start` (included) to `end` (excluded). Negative positions count from the end.", "列表或文本从位置 `start`（包括）到 `end`（不包括）的部分。负数位置从末尾开始数。"),
        ("The first n elements of a list or text.", "列表或文本的前 n 个元素。"),
        ("The list or text without its first n elements.", "去掉前 n 个元素的列表或文本。"),
        ("The first elements of a list (or characters of a text), as long as f is true for them.", "列表的开头元素（或文本的开头字符），只要 f 对它们为真。"),
        ("The list (or text) without its first elements for which f is true.", "去掉开头那些让 f 为真的元素之后的列表（或文本）。"),
        ("One element out of n of a list (or text), starting with the first. On a range: the numbers with a step.", "列表（或文本）中每 n 个取一个元素，从第一个开始。对于范围：按步长取数字。"),
        ("Cuts a list (or text) into pieces of n elements; the last piece may be shorter.", "把列表（或文本）切成每段 n 个元素；最后一段可能更短。"),
        ("Every group of n neighbouring elements of a list (or text), in order: handy to compare each element with the next one.", "列表（或文本）中每组 n 个相邻的元素，按顺序排列：方便把每个元素和下一个比较。"),
        ("Pairs each element with its position: [[0 x0] [1 x1] ...].", "把每个元素和它的位置配对：[[0 x0] [1 x1] ...]。"),
        ("Is f true for at least one element?", "f 是否至少对一个元素为真？"),
        ("Is f true for every element?", "f 是否对每个元素都为真？"),
        ("The first element for which f is true, as an Option.", "第一个让 f 为真的元素，作为 Option。"),
        ("How many elements make f true; without f, how many elements there are.", "有多少个元素让 f 为真；不带 f 时，是元素的个数。"),
        ("The elements for which f is false: the opposite of `filter`. Also works on a set and on a dict, like `filter`.", "让 f 为假的元素：`filter` 的反面。和 `filter` 一样，也适用于集合和字典。"),
        ("The position of an element in a list (or of a piece of text in a text), as an Option.", "元素在列表中的位置（或一段文本在文本中的位置），作为 Option。"),
        ("The element for which the function `key` gives the smallest value (the first one if there are several).", "函数 `key` 给出最小值的元素（如果有多个，取第一个）。"),
        ("The element for which the function `key` gives the largest value (the first one if there are several).", "函数 `key` 给出最大值的元素（如果有多个，取第一个）。"),
        ("Joins a list of lists into one list.", "把由列表组成的列表连接成一个列表。"),
        ("Like map, when f returns a list: the lists are joined.", "和 map 一样，但 f 返回列表：这些列表会被连接起来。"),
        ("Splits a list in two: [elements where f is true, elements where f is false].", "把列表分成两部分：[让 f 为真的元素，让 f 为假的元素]。"),
        ("Groups the elements in a record: the key is the text of what `key` returns, the value the list of matching elements.", "把元素分组放进一个记录：键是 `key` 返回值的文本，值是对应元素组成的列表。"),
        ("Is the list, text, record, dict or set empty?", "列表、文本、记录、字典或集合是否为空？"),
        ("The list of the field names of a record, or of the keys of a dict (in order).", "记录的字段名列表，或字典的键列表（按顺序）。"),
        ("The list of the values of a record or of a dict (in the order of its keys), or of the elements of a set (in order).", "记录或字典的值列表（按键的顺序），或集合的元素列表（按顺序）。"),
        ("The list of the [name value] pairs of a record, or of the [key value] pairs of a dict.", "记录的 [名字 值] 对列表，或字典的 [键 值] 对列表。"),
        ("Builds a record from a list of [name value] pairs: the opposite of `entries`.", "用 [名字 值] 对的列表构造一个记录：`entries` 的反操作。"),
        ("A new record with the field set to the value (added or replaced); or a new dict with the key set to the value.", "把字段设为这个值（添加或替换）的新记录；或者把键设为这个值的新字典。"),
        ("A new record without this field; or a new dict without this key, or a new set without this element.", "去掉这个字段的新记录；或者去掉这个键的新字典，或者去掉这个元素的新集合。"),
        ("A new record (or dict) where f is applied to every value; the names (or keys) stay the same.", "对每个值应用 f 的新记录（或字典）；名字（或键）保持不变。"),
        ("A dictionary: keys of any kind (but functions), each with a value, kept in the order of the keys. Made from a list of [key value] pairs (the last value of a key wins), from a record, or empty with `dict()`. Use it with get, put, contains, remove, keys, values, entries, len, map_values, filter, union...", "字典：任何种类的键（函数除外），每个键对应一个值，按键的顺序保存。可以由 [键 值] 对的列表创建（同一个键以最后一个值为准），也可以由记录创建，或者用 `dict()` 创建空字典。可以配合 get、put、has、remove、keys、values、entries、len、map_values、filter、union 等使用。"),
        ("A set: values (but functions) without repetition, kept in order. Made from a list, or empty with `set()`. Use it with contains, push, remove, len, values, filter, map, union, intersection, difference, is_subset.", "集合：不重复的值（函数除外），按顺序保存。可以由列表创建，或者用 `set()` 创建空集合。可以配合 has、push、remove、len、values、filter、map、union、intersection、difference、is_subset 使用。"),
        ("The elements of two sets together; or the pairs of two dicts, where the value of b wins for a key in both.", "两个集合的所有元素；或者两个字典的所有键值对，两边都有的键取 b 的值。"),
        ("The elements of the set a that are also in b; or the pairs of the dict a whose key is in b.", "集合 a 中也在 b 中的元素；或者字典 a 中键在 b 中的键值对。"),
        ("The elements of the set a that are not in b; or the pairs of the dict a whose key is not in b.", "集合 a 中不在 b 中的元素；或者字典 a 中键不在 b 中的键值对。"),
        ("Is every element of the set a also in the set b?", "集合 a 的每个元素是否也都在集合 b 中？"),
        ("The value inside `Some(x)` or `Ok(x)`. Stops the program with an error for `None` or `Err(e)`.", "`Some(x)` 或 `Ok(x)` 里面的值。遇到 `None` 或 `Err(e)` 时以错误停止程序。"),
        ("The value inside `Some(x)` or `Ok(x)`, or the default value for `None` or `Err(e)`.", "`Some(x)` 或 `Ok(x)` 里面的值，遇到 `None` 或 `Err(e)` 时则为默认值。"),
        ("Is it `Some(...)`?", "是 `Some(...)` 吗？"),
        ("Is it `None`?", "是 `None` 吗？"),
        ("Is it `Ok(...)`?", "是 `Ok(...)` 吗？"),
        ("Is it `Err(...)`?", "是 `Err(...)` 吗？"),
        ("Chains steps that may fail: for `Some(x)` or `Ok(x)`, gives f(x), which must be an Option or a Result; `None` and `Err(e)` stay as they are.", "串联可能失败的步骤：对于 `Some(x)` 或 `Ok(x)`，给出 f(x)，它必须是 Option 或 Result；`None` 和 `Err(e)` 保持不变。"),
        ("Turns an Option into a Result: `Some(x)` gives `Ok(x)`, and `None` gives `Err(error)`. Handy before `?`.", "把 Option 变成 Result：`Some(x)` 给出 `Ok(x)`，`None` 给出 `Err(error)`。在 `?` 之前很方便。"),
        ("For `Err(e)`, gives `Err(f(e))`; `Ok(x)` stays as it is. Handy to explain an error better.", "对于 `Err(e)`，给出 `Err(f(e))`；`Ok(x)` 保持不变。方便把错误解释得更清楚。"),
        ("Reads a whole text file: `Ok(text)`, or `Err(message)` if it cannot be read.", "读取整个文本文件：`Ok(text)`，如果无法读取则为 `Err(message)`。"),
        ("Writes a text in a file (replacing its content): `Ok(())` or `Err(message)`.", "把文本写入文件（替换原有内容）：`Ok(())` 或 `Err(message)`。"),
        ("Adds a text at the end of a file, creating the file if needed: `Ok(())` or `Err(message)`.", "在文件末尾添加文本，需要时创建文件：`Ok(())` 或 `Err(message)`。"),
        ("Does this file (or folder) exist? Always `false` in the browser.", "这个文件（或文件夹）存在吗？在浏览器中总是 `false`。"),
        ("What is known about a file or a folder: `Ok({is_folder size})`, with its size in bytes (0 for a folder), or `Err(message)` if it does not exist or cannot be read.", "关于文件或文件夹的信息：`Ok({is_folder size})`，大小以字节为单位（文件夹为 0），如果不存在或无法读取则为 `Err(message)`。"),
        ("The names of the files and folders inside a folder, in alphabetical order: `Ok(list of texts)`, or `Err(message)`. `list_folder(\".\")` lists the current folder.", "文件夹中的文件和文件夹的名字，按字母顺序排列：`Ok(list of texts)` 或 `Err(message)`。`list_folder(\".\")` 列出当前文件夹。"),
        ("Creates a folder, and the folders around it that are missing: `Ok(())`, also when it already exists, or `Err(message)`.", "创建一个文件夹，以及缺少的上级文件夹：`Ok(())`（已经存在时也是），或 `Err(message)`。"),
        ("Deletes one file (never a folder: that is an error): `Ok(())` or `Err(message)`. A deleted file cannot be brought back.", "删除一个文件（从不删除文件夹：那是错误）：`Ok(())` 或 `Err(message)`。删除的文件无法恢复。"),
        ("Joins the parts of a path with `/`, which works on Linux, macOS and Windows (with `\\` if the parts already use only `\\`). Only the first part can start at a root (`/`, `C:`): a part like \"/etc\" after another one is an error.", "用 `/` 连接路径的各个部分，在 Linux、macOS 和 Windows 上都能用（如果各部分已经只使用 `\\`，则用 `\\`）。只有第一部分可以从根开始（`/`、`C:`）：在其他部分之后出现像 \"/etc\" 这样的部分是错误。"),
        ("The parts of a path, split at each `/` or `\\`; the first part of an absolute path is its root (`/`, `C:\\`...). `join_path` puts them back together.", "路径的各个部分，在每个 `/` 或 `\\` 处切分；绝对路径的第一部分是它的根（`/`、`C:\\`……）。`join_path` 可以把它们重新组合起来。"),
        ("The date and time now, where the program runs: a record {year month day hour minute second offset}, where `offset` is the number of minutes the local time is ahead of UTC (0 when the system does not tell).", "程序运行所在地的当前日期和时间：一个记录 {year month day hour minute second offset}，其中 `offset` 是当地时间比 UTC 快的分钟数（系统没有提供时为 0）。"),
        ("The date of today, where the program runs: a record {year month day}.", "程序运行所在地的今天的日期：一个记录 {year month day}。"),
        ("Is the value a valid date: a record {year month day} (with `hour`, `minute`, `second`, `offset` if needed) for a day that exists?", "这个值是否是有效的日期：一个表示存在的某一天的记录 {year month day}（需要时带 `hour`、`minute`、`second`、`offset`）？"),
        ("The date n days later (or earlier, when n is negative), at the same time of day.", "n 天之后（n 为负数时是之前）的日期，一天中的时间不变。"),
        ("The date and time n seconds later (or earlier, when n is negative). Add `60 * minutes` or `3600 * hours` the same way.", "n 秒之后（n 为负数时是之前）的日期和时间。用同样的方法可以加上 `60 * minutes` 或 `3600 * hours`。"),
        ("The number of whole days from date a to date b: negative when b is before a.", "从日期 a 到日期 b 的整天数：b 在 a 之前时为负数。"),
        ("The number of seconds from date a to date b, taking their offsets into account: negative when b is before a.", "从日期 a 到日期 b 的秒数，考虑了它们的时差：b 在 a 之前时为负数。"),
        ("The day of the week of a date, from 1 (Monday) to 7 (Sunday), as in ISO 8601.", "日期是星期几，从 1（星期一）到 7（星期日），和 ISO 8601 一样。"),
        ("The number of days of a month (from 1 to 12) of a year: 28 to 31.", "某年某月（1 到 12）的天数：28 到 31。"),
        ("Does the year have a 29 February? Every 4 years, except every 100 years, except every 400 years.", "这一年有 2 月 29 日吗？每 4 年一次，但每 100 年除外，而每 400 年又不除外。"),
        (
            "Checks that a property holds for many values made by a generator (100, or `cases`): the function is called with each value and must give `true` (or `()`, `Some(...)`, `Ok(...)`). When a value makes it false or stops it with an error, that value is simplified as much as possible (shrinking) and shown, with the seed that made it: the same values come back on every run. The property may also come last: `check_all(ints() fn(x) = x + 0 == x)`.",
            "检查某个性质对生成器产生的许多值（100 个，或 `cases` 个）都成立：用每个值调用函数，它必须给出 `true`（或 `()`、`Some(...)`、`Ok(...)`）。当某个值让它为假或以错误停止时，这个值会被尽可能地简化（shrinking）并显示出来，同时显示产生它的种子：每次运行都会得到同样的值。性质也可以放在最后：`check_all(ints() fn(x) = x + 0 == x)`。",
        ),
        ("A list of `n` values (10 if not given) made by a generator, to see what `check_all` will try.", "由生成器产生的 `n` 个值（没有给出时为 10 个）组成的列表，用来查看 `check_all` 会尝试什么。"),
        ("A generator of whole numbers from `min` to `max` (from -1000 to 1000 if not given), often near 0 and at the edges. A failing number is simplified towards 0.", "从 `min` 到 `max` 的整数生成器（没有给出时为 -1000 到 1000），经常接近 0 和边界。导致失败的数会向 0 简化。"),
        ("A generator of decimal numbers from `min` to `max` (from -1000.0 to 1000.0 if not given).", "从 `min` 到 `max` 的小数生成器（没有给出时为 -1000.0 到 1000.0）。"),
        ("A generator of texts of at most `max_length` characters (20 if not given): letters mostly, with digits, spaces, punctuation and accents. A failing text is made shorter and simpler.", "最多 `max_length` 个字符（没有给出时为 20）的文本生成器：大多是字母，也有数字、空格、标点和带重音的字母。导致失败的文本会被缩短并简化。"),
        ("A generator of `true` and `false`.", "`true` 和 `false` 的生成器。"),
        ("A generator of lists of at most `max_length` elements (10 if not given), each made by `generator`. A failing list is made shorter, then its elements simpler.", "最多 `max_length` 个元素（没有给出时为 10）的列表生成器，每个元素由 `generator` 产生。导致失败的列表会先被缩短，然后它的元素会被简化。"),
        ("A generator that picks one of the values of a list. A failing value is replaced by one written before it.", "从列表的值中选取一个的生成器。导致失败的值会被替换成写在它前面的值。"),
        ("A generator of records, with a generator for each field: `records_of({name: texts() age: ints(0 120)})`. Handy to give several values to `check_all`.", "记录的生成器，每个字段一个生成器：`records_of({name: texts() age: ints(0 120)})`。方便给 `check_all` 提供多个值。"),
        ("January", "1月"),
        ("February", "2月"),
        ("March", "3月"),
        ("April", "4月"),
        ("May", "5月"),
        ("June", "6月"),
        ("July", "7月"),
        ("August", "8月"),
        ("September", "9月"),
        ("October", "10月"),
        ("November", "11月"),
        ("December", "12月"),
        // docs/exercises: the exercises of `rythme exercise` (see src/exercise.rs)
        ("# --- Tests (do not change them) ---", "# --- 测试（请不要修改）---"),
        ("to do", "待完成"),
        ("01-values", "01-values"),
        (
            r#"# Exercise 01 · First values  ★☆☆
#
# A name receives a value with `=`, and keeps it until it is given another
# one.
#
# Statement
#   `seconds_per_minute` is given. Replace each `0` (and the empty text)
#   below with an expression that uses the names defined before it:
#   - `seconds_per_hour`: the number of seconds in one hour;
#   - `seconds_per_day`: the number of seconds in one day;
#   - `seconds_per_week`: the number of seconds in one week;
#   - `summary`: the text "A week has 604800 seconds.", where the number
#     comes from `seconds_per_week` (do not type it yourself).
#
# Hints
#   1. An hour has 60 minutes: `60 * seconds_per_minute`.
#   2. A day has 24 hours, a week has 7 days.
#   3. Inside a text, `{name}` is replaced by the value of `name`:
#      "I have {count} apples".
#
# Check your work:  rythme exercise check 01-values.ry
#              or:  rythme test 01-values.ry

seconds_per_minute = 60
seconds_per_hour = 0
seconds_per_day = 0
seconds_per_week = 0
summary = ""

# --- Tests (do not change them) ---

test "seconds in an hour" = assert_eq(seconds_per_hour 3600)

test "seconds in a day" = assert_eq(seconds_per_day 86400)

test "seconds in a week" = assert_eq(seconds_per_week 604800)

test "the summary" = assert_eq(summary "A week has 604800 seconds.")
"#,
            r#"# 练习 01 · 最初的值  ★☆☆
#
# 用 `=` 给一个名字赋值，它会保持这个值，直到得到另一个值为止。
#
# 题目
#   `seconds_per_minute` 已经给出。把下面的每个 `0`（以及空文本）替换成
#   一个表达式，使用在它之前定义的名字：
#   - `seconds_per_hour`：一小时的秒数；
#   - `seconds_per_day`：一天的秒数；
#   - `seconds_per_week`：一周的秒数；
#   - `summary`：文本 "一周有 604800 秒。"，其中的数字来自
#     `seconds_per_week`（不要自己手写这个数字）。
#
# 提示
#   1. 一小时有 60 分钟：`60 * seconds_per_minute`。
#   2. 一天有 24 小时，一周有 7 天。
#   3. 在文本中，`{name}` 会被替换成 `name` 的值："我有 {count} 个苹果"。
#
# 检查你的作业：  rythme exercise check 01-values.ry
#           或：  rythme test 01-values.ry

seconds_per_minute = 60
seconds_per_hour = 0
seconds_per_day = 0
seconds_per_week = 0
summary = ""

# --- 测试（请不要修改）---

test "一小时的秒数" = assert_eq(seconds_per_hour 3600)

test "一天的秒数" = assert_eq(seconds_per_day 86400)

test "一周的秒数" = assert_eq(seconds_per_week 604800)

test "总结" = assert_eq(summary "一周有 604800 秒。")
"#,
        ),
        ("02-texts", "02-texts"),
        (
            r#"# Exercise 02 · Texts  ★☆☆
#
# A function takes values and gives back a new value:
#   fn double(x) = x * 2
#
# Statement
#   Write the four functions below so that their tests pass:
#   - `greet(name)` gives "Hello, Ada!" for "Ada";
#   - `shout(text)` gives the text in uppercase followed by "!";
#   - `initials(first last)` gives "A.L." for "Ada" and "Lovelace";
#   - `introduce(name age)` gives "Ada is 36 years old.".
#
# Hints
#   1. "Hello, {name}!" inserts the value of `name` into the text.
#   2. `upper("hi")` is "HI", and `+` joins two texts: "HI" + "!".
#   3. `word[0]` is the first character of `word`; it can go inside braces
#      too: "{word[0]}.".
#
# Check your work:  rythme exercise check 02-texts.ry
#              or:  rythme test 02-texts.ry

## A greeting for `name`.
fn greet(name) = fail("to do")

## The text in uppercase, followed by "!".
fn shout(text) = fail("to do")

## The initials of a person, each followed by a dot.
fn initials(first last) = fail("to do")

## A sentence that introduces a person.
fn introduce(name age) = fail("to do")

# --- Tests (do not change them) ---

test "greet" = assert_eq(greet("Ada") "Hello, Ada!")

test "greet someone else" = assert_eq(greet("Alan") "Hello, Alan!")

test "shout"
  assert_eq(shout("hello") "HELLO!")
  assert_eq(shout("Stop") "STOP!")
end

test "initials"
  assert_eq(initials("Ada" "Lovelace") "A.L.")
  assert_eq(initials("grace" "hopper") "g.h.")
end

test "introduce" = assert_eq(introduce("Ada" 36) "Ada is 36 years old.")
"#,
            r#"# 练习 02 · 文本  ★☆☆
#
# 函数接收一些值，返回一个新的值：
#   fn double(x) = x * 2
#
# 题目
#   写出下面的四个函数，让它们的测试通过：
#   - `greet(name)` 对 "Ada" 返回 "你好，Ada！"；
#   - `shout(text)` 返回大写的文本，后面跟着 "!"；
#   - `initials(first last)` 对 "Ada" 和 "Lovelace" 返回 "A.L."；
#   - `introduce(name age)` 返回 "Ada 今年 36 岁。"。
#
# 提示
#   1. "你好，{name}！" 把 `name` 的值插入文本中。
#   2. `upper("hi")` 是 "HI"，`+` 连接两个文本："HI" + "!"。
#   3. `word[0]` 是 `word` 的第一个字符；它也可以放在花括号里：
#      "{word[0]}."。
#
# 检查你的作业：  rythme exercise check 02-texts.ry
#           或：  rythme test 02-texts.ry

## 给 `name` 的问候。
fn greet(name) = fail("待完成")

## 大写的文本，后面跟着 "!"。
fn shout(text) = fail("待完成")

## 一个人的姓名首字母，每个后面跟一个点。
fn initials(first last) = fail("待完成")

## 介绍一个人的句子。
fn introduce(name age) = fail("待完成")

# --- 测试（请不要修改）---

test "问候" = assert_eq(greet("Ada") "你好，Ada！")

test "问候另一个人" = assert_eq(greet("Alan") "你好，Alan！")

test "大喊"
  assert_eq(shout("hello") "HELLO!")
  assert_eq(shout("Stop") "STOP!")
end

test "首字母"
  assert_eq(initials("Ada" "Lovelace") "A.L.")
  assert_eq(initials("grace" "hopper") "g.h.")
end

test "介绍" = assert_eq(introduce("Ada" 36) "Ada 今年 36 岁。")
"#,
        ),
        ("03-arithmetic", "03-arithmetic"),
        (
            r#"# Exercise 03 · Arithmetic  ★☆☆
#
# Numbers are whole (Int: 3) or decimal (Float: 3.5). `/` always gives a
# Float (`7 / 2` is 3.5); `//` divides and rounds down (`7 // 2` is 3) and
# `%` gives the remainder (`7 % 2` is 1).
#
# Statement
#   - `square(x)`: x times x;
#   - `average(a b)`: the average of two numbers;
#   - `fahrenheit(celsius)`: the temperature in degrees Fahrenheit
#     (multiply by 9, divide by 5, add 32);
#   - `hypotenuse(a b)`: the long side of a right triangle whose two other
#     sides are a and b (the square root of a² + b²);
#   - `minutes_and_seconds(total)`: for a number of seconds, a text like
#     "2 min 5 s" (for 125).
#
# Hints
#   1. `sqrt(16)` is 4.0.
#   2. `125 // 60` is 2 and `125 % 60` is 5.
#   3. `3 == 3.0` is true: an Int and a Float with the same value are equal.
#
# Check your work:  rythme exercise check 03-arithmetic.ry
#              or:  rythme test 03-arithmetic.ry

fn square(x) = fail("to do")

fn average(a b) = fail("to do")

fn fahrenheit(celsius) = fail("to do")

fn hypotenuse(a b) = fail("to do")

fn minutes_and_seconds(total) = fail("to do")

# --- Tests (do not change them) ---

test "square"
  assert_eq(square(3) 9)
  assert_eq(square(-4) 16)
  assert_eq(square(1.5) 2.25)
end

test "average"
  assert_eq(average(2 4) 3)
  assert_eq(average(1 2) 1.5)
end

test "fahrenheit"
  assert_eq(fahrenheit(0) 32)
  assert_eq(fahrenheit(100) 212)
  assert_eq(fahrenheit(-40) -40)
end

test "hypotenuse"
  assert_eq(hypotenuse(3 4) 5)
  assert_eq(hypotenuse(5 12) 13)
end

test "minutes and seconds"
  assert_eq(minutes_and_seconds(125) "2 min 5 s")
  assert_eq(minutes_and_seconds(59) "0 min 59 s")
  assert_eq(minutes_and_seconds(600) "10 min 0 s")
end
"#,
            r#"# 练习 03 · 算术  ★☆☆
#
# 数分为整数（Int：3）和小数（Float：3.5）。`/` 总是得到 Float（`7 / 2`
# 是 3.5）；`//` 做除法并向下取整（`7 // 2` 是 3），`%` 得到余数
# （`7 % 2` 是 1）。
#
# 题目
#   - `square(x)`：x 乘以 x；
#   - `average(a b)`：两个数的平均值；
#   - `fahrenheit(celsius)`：华氏温度（乘以 9，除以 5，再加 32）；
#   - `hypotenuse(a b)`：直角三角形的斜边，另外两条边是 a 和 b
#     （a² + b² 的平方根）；
#   - `minutes_and_seconds(total)`：对一个秒数，给出类似 "2 分 5 秒" 的
#     文本（对 125）。
#
# 提示
#   1. `sqrt(16)` 是 4.0。
#   2. `125 // 60` 是 2，`125 % 60` 是 5。
#   3. `3 == 3.0` 为真：值相同的 Int 和 Float 是相等的。
#
# 检查你的作业：  rythme exercise check 03-arithmetic.ry
#           或：  rythme test 03-arithmetic.ry

fn square(x) = fail("待完成")

fn average(a b) = fail("待完成")

fn fahrenheit(celsius) = fail("待完成")

fn hypotenuse(a b) = fail("待完成")

fn minutes_and_seconds(total) = fail("待完成")

# --- 测试（请不要修改）---

test "平方"
  assert_eq(square(3) 9)
  assert_eq(square(-4) 16)
  assert_eq(square(1.5) 2.25)
end

test "平均值"
  assert_eq(average(2 4) 3)
  assert_eq(average(1 2) 1.5)
end

test "华氏温度"
  assert_eq(fahrenheit(0) 32)
  assert_eq(fahrenheit(100) 212)
  assert_eq(fahrenheit(-40) -40)
end

test "斜边"
  assert_eq(hypotenuse(3 4) 5)
  assert_eq(hypotenuse(5 12) 13)
end

test "分和秒"
  assert_eq(minutes_and_seconds(125) "2 分 5 秒")
  assert_eq(minutes_and_seconds(59) "0 分 59 秒")
  assert_eq(minutes_and_seconds(600) "10 分 0 秒")
end
"#,
        ),
        ("04-choosing", "04-choosing"),
        (
            r#"# Exercise 04 · Choosing with `if`  ★☆☆
#
# `if condition then value else other_value` is an expression: it gives a
# value, so `else` is always needed. `else if` chains several conditions.
#
# Statement
#   Without using the built-in functions `abs`, `min` and `max`:
#   - `absolute(n)`: n without its sign (`absolute(-5)` is 5);
#   - `larger(a b)`: the larger of two numbers;
#   - `grade(score)`: for a score from 0 to 100, "A" from 90, "B" from 80,
#     "C" from 70, "D" from 60, and "F" below 60;
#   - `ticket_price(age)`: 0 under 4 years, 5 under 12, 12 from 65, and 10
#     otherwise.
#
# Hints
#   1. `if n < 0 then -n else n`
#   2. Test the highest grade first: `if score >= 90 then "A" else if ...`.
#   3. A long `if` can continue on the next lines, each starting with
#      `else if`.
#
# Check your work:  rythme exercise check 04-choosing.ry
#              or:  rythme test 04-choosing.ry

fn absolute(n) = fail("to do")

fn larger(a b) = fail("to do")

fn grade(score) = fail("to do")

fn ticket_price(age) = fail("to do")

# --- Tests (do not change them) ---

test "absolute"
  assert_eq(absolute(-5) 5)
  assert_eq(absolute(7) 7)
  assert_eq(absolute(0) 0)
end

test "larger"
  assert_eq(larger(3 8) 8)
  assert_eq(larger(8 3) 8)
  assert_eq(larger(-1 -2) -1)
end

test "grade"
  assert_eq(grade(95) "A")
  assert_eq(grade(90) "A")
  assert_eq(grade(85) "B")
  assert_eq(grade(70) "C")
  assert_eq(grade(61) "D")
  assert_eq(grade(12) "F")
end

test "ticket price"
  assert_eq(ticket_price(2) 0)
  assert_eq(ticket_price(4) 5)
  assert_eq(ticket_price(11) 5)
  assert_eq(ticket_price(30) 10)
  assert_eq(ticket_price(65) 12)
end
"#,
            r#"# 练习 04 · 用 `if` 做选择  ★☆☆
#
# `if 条件 then 值 else 另一个值` 是一个表达式：它给出一个值，所以 `else`
# 总是必需的。`else if` 可以串起多个条件。
#
# 题目
#   不使用内置函数 `abs`、`min` 和 `max`：
#   - `absolute(n)`：去掉符号的 n（`absolute(-5)` 是 5）；
#   - `larger(a b)`：两个数中较大的那个；
#   - `grade(score)`：对 0 到 100 的分数，90 及以上是 "A"，80 及以上是
#     "B"，70 及以上是 "C"，60 及以上是 "D"，低于 60 是 "F"；
#   - `ticket_price(age)`：4 岁以下 0，12 岁以下 5，65 岁及以上 12，其他
#     情况 10。
#
# 提示
#   1. `if n < 0 then -n else n`
#   2. 先检查最高的等级：`if score >= 90 then "A" else if ...`。
#   3. 一个长的 `if` 可以在后面几行继续，每行以 `else if` 开头。
#
# 检查你的作业：  rythme exercise check 04-choosing.ry
#           或：  rythme test 04-choosing.ry

fn absolute(n) = fail("待完成")

fn larger(a b) = fail("待完成")

fn grade(score) = fail("待完成")

fn ticket_price(age) = fail("待完成")

# --- 测试（请不要修改）---

test "绝对值"
  assert_eq(absolute(-5) 5)
  assert_eq(absolute(7) 7)
  assert_eq(absolute(0) 0)
end

test "较大的数"
  assert_eq(larger(3 8) 8)
  assert_eq(larger(8 3) 8)
  assert_eq(larger(-1 -2) -1)
end

test "等级"
  assert_eq(grade(95) "A")
  assert_eq(grade(90) "A")
  assert_eq(grade(85) "B")
  assert_eq(grade(70) "C")
  assert_eq(grade(61) "D")
  assert_eq(grade(12) "F")
end

test "票价"
  assert_eq(ticket_price(2) 0)
  assert_eq(ticket_price(4) 5)
  assert_eq(ticket_price(11) 5)
  assert_eq(ticket_price(30) 10)
  assert_eq(ticket_price(65) 12)
end
"#,
        ),
        ("05-logic", "05-logic"),
        (
            r#"# Exercise 05 · True or false  ★☆☆
#
# Comparisons (`==`, `!=`, `<`, `<=`, `>`, `>=`) give a Bool: `true` or
# `false`. `and`, `or` and `not` combine Bools.
#
# Statement
#   Each function gives a Bool, and none of them needs `if`:
#   - `is_multiple(n d)`: is n a multiple of d?
#   - `is_between(x low high)`: is x from low to high (both included)?
#   - `is_leap(year)`: a year is a leap year when it is a multiple of
#     4, except the multiples of 100 that are not multiples of 400 (2000 is
#     a leap year, 1900 is not); the library has it too, as
#     `is_leap_year`, but here you write the rule yourself;
#   - `exclusive_or(a b)`: is exactly one of a and b true?
#
# Hints
#   1. n is a multiple of d when the remainder `n % d` is 0.
#   2. `x >= low and x <= high`
#   3. Write the rule for leap years with the first function:
#      `is_multiple(year 4) and (...)`.
#   4. Two Bools can be compared with `!=` too.
#
# Check your work:  rythme exercise check 05-logic.ry
#              or:  rythme test 05-logic.ry

fn is_multiple(n d) = fail("to do")

fn is_between(x low high) = fail("to do")

fn is_leap(year) = fail("to do")

fn exclusive_or(a b) = fail("to do")

# --- Tests (do not change them) ---

test "multiples"
  assert(is_multiple(12 3) "12 is a multiple of 3")
  assert(not is_multiple(12 5) "12 is not a multiple of 5")
  assert(is_multiple(0 7) "0 is a multiple of every number")
end

test "between"
  assert(is_between(5 1 10) "5 is between 1 and 10")
  assert(is_between(1 1 10) "the bounds are included")
  assert(is_between(10 1 10) "the bounds are included")
  assert(not is_between(11 1 10) "11 is too big")
  assert(not is_between(0 1 10) "0 is too small")
end

test "leap years"
  assert_eq(is_leap(2024) true)
  assert_eq(is_leap(2023) false)
  assert_eq(is_leap(1900) false)
  assert_eq(is_leap(2000) true)
end

test "exclusive or"
  assert_eq(exclusive_or(true false) true)
  assert_eq(exclusive_or(false true) true)
  assert_eq(exclusive_or(true true) false)
  assert_eq(exclusive_or(false false) false)
end
"#,
            r#"# 练习 05 · 真还是假  ★☆☆
#
# 比较（`==`、`!=`、`<`、`<=`、`>`、`>=`）得到一个 Bool：`true` 或
# `false`。`and`、`or` 和 `not` 组合多个 Bool。
#
# 题目
#   每个函数都返回一个 Bool，而且都不需要 `if`：
#   - `is_multiple(n d)`：n 是 d 的倍数吗？
#   - `is_between(x low high)`：x 是否在 low 和 high 之间（两端都包括）？
#   - `is_leap(year)`：一个年份是闰年，当它是 4 的倍数，但不是 100 的倍数，
#     除非它也是 400 的倍数（2000 年是闰年，1900 年不是）；标准库里也有
#     `is_leap_year`，但这里你要自己写出这条规则；
#   - `exclusive_or(a b)`：a 和 b 中是否恰好有一个为真？
#
# 提示
#   1. 当余数 `n % d` 为 0 时，n 是 d 的倍数。
#   2. `x >= low and x <= high`
#   3. 用第一个函数写出闰年的规则：`is_multiple(year 4) and (...)`。
#   4. 两个 Bool 也可以用 `!=` 比较。
#
# 检查你的作业：  rythme exercise check 05-logic.ry
#           或：  rythme test 05-logic.ry

fn is_multiple(n d) = fail("待完成")

fn is_between(x low high) = fail("待完成")

fn is_leap(year) = fail("待完成")

fn exclusive_or(a b) = fail("待完成")

# --- 测试（请不要修改）---

test "倍数"
  assert(is_multiple(12 3) "12 是 3 的倍数")
  assert(not is_multiple(12 5) "12 不是 5 的倍数")
  assert(is_multiple(0 7) "0 是任何数的倍数")
end

test "之间"
  assert(is_between(5 1 10) "5 在 1 和 10 之间")
  assert(is_between(1 1 10) "包括边界")
  assert(is_between(10 1 10) "包括边界")
  assert(not is_between(11 1 10) "11 太大了")
  assert(not is_between(0 1 10) "0 太小了")
end

test "闰年"
  assert_eq(is_leap(2024) true)
  assert_eq(is_leap(2023) false)
  assert_eq(is_leap(1900) false)
  assert_eq(is_leap(2000) true)
end

test "异或"
  assert_eq(exclusive_or(true false) true)
  assert_eq(exclusive_or(false true) true)
  assert_eq(exclusive_or(true true) false)
  assert_eq(exclusive_or(false false) false)
end
"#,
        ),
        ("06-cases", "06-cases"),
        (
            r#"# Exercise 06 · One definition per case  ★☆☆
#
# A function can be written as several definitions, tried in order. A
# parameter can be a value (`fn f(0) = ...`), and a guard (`if ...` before
# the `=`) adds a condition:
#   fn describe(0) = "zero"
#   fn describe(n) if n < 0 = "negative"
#   fn describe(_) = "positive"
#
# Statement
#   - `plural(n word)`: "1 cat" for 1, but "0 cats", "2 cats"...
#   - `fizzbuzz(n)`: "FizzBuzz" if n is a multiple of 3 and of 5, "Fizz"
#     for the other multiples of 3, "Buzz" for the other multiples of 5,
#     and the number as a text otherwise;
#   - `day_kind(day)`: "weekend" for "Saturday" and "Sunday", "weekday"
#     for any other text.
#
# Hints
#   1. Start with the special case: `fn plural(1 word) = ...`, then the
#      general case on the next line.
#   2. The order matters: test "FizzBuzz" before "Fizz" and "Buzz".
#   3. `text(15)` is "15".
#   4. `_` accepts anything, and is usually the last case.
#
# Check your work:  rythme exercise check 06-cases.ry
#              or:  rythme test 06-cases.ry

fn plural(n word) = fail("to do")

fn fizzbuzz(n) = fail("to do")

fn day_kind(day) = fail("to do")

# --- Tests (do not change them) ---

test "plural"
  assert_eq(plural(1 "cat") "1 cat")
  assert_eq(plural(2 "cat") "2 cats")
  assert_eq(plural(0 "dog") "0 dogs")
end

test "fizzbuzz"
  assert_eq(fizzbuzz(1) "1")
  assert_eq(fizzbuzz(3) "Fizz")
  assert_eq(fizzbuzz(10) "Buzz")
  assert_eq(fizzbuzz(30) "FizzBuzz")
  assert_eq(fizzbuzz(31) "31")
end

test "the first fifteen" = assert_eq(1..15 |> map(fizzbuzz) |> join(" ") "1 2 Fizz 4 Buzz Fizz 7 8 Fizz Buzz 11 Fizz 13 14 FizzBuzz")

test "day kind"
  assert_eq(day_kind("Saturday") "weekend")
  assert_eq(day_kind("Sunday") "weekend")
  assert_eq(day_kind("Monday") "weekday")
end
"#,
            r#"# 练习 06 · 每种情况一个定义  ★☆☆
#
# 一个函数可以写成几个定义，按顺序尝试。参数可以是一个值
# （`fn f(0) = ...`），守卫（`=` 前面的 `if ...`）可以加上一个条件：
#   fn describe(0) = "零"
#   fn describe(n) if n < 0 = "负数"
#   fn describe(_) = "正数"
#
# 题目
#   - `plural(n word)`：英语的复数：1 给出 "1 cat"，而 0 和 2 给出
#     "0 cats"、"2 cats"……
#   - `fizzbuzz(n)`：如果 n 同时是 3 和 5 的倍数，给出 "FizzBuzz"；其他 3
#     的倍数给出 "Fizz"；其他 5 的倍数给出 "Buzz"；否则给出数字的文本；
#   - `day_kind(day)`：对 "星期六" 和 "星期日" 给出 "周末"，对其他任何文本
#     给出 "工作日"。
#
# 提示
#   1. 从特殊情况开始：`fn plural(1 word) = ...`，然后在下一行写一般情况。
#   2. 顺序很重要：先检查 "FizzBuzz"，再检查 "Fizz" 和 "Buzz"。
#   3. `text(15)` 是 "15"。
#   4. `_` 接受任何值，通常是最后一种情况。
#
# 检查你的作业：  rythme exercise check 06-cases.ry
#           或：  rythme test 06-cases.ry

fn plural(n word) = fail("待完成")

fn fizzbuzz(n) = fail("待完成")

fn day_kind(day) = fail("待完成")

# --- 测试（请不要修改）---

test "复数"
  assert_eq(plural(1 "cat") "1 cat")
  assert_eq(plural(2 "cat") "2 cats")
  assert_eq(plural(0 "dog") "0 dogs")
end

test "fizzbuzz"
  assert_eq(fizzbuzz(1) "1")
  assert_eq(fizzbuzz(3) "Fizz")
  assert_eq(fizzbuzz(10) "Buzz")
  assert_eq(fizzbuzz(30) "FizzBuzz")
  assert_eq(fizzbuzz(31) "31")
end

test "前十五个" = assert_eq(1..15 |> map(fizzbuzz) |> join(" ") "1 2 Fizz 4 Buzz Fizz 7 8 Fizz Buzz 11 Fizz 13 14 FizzBuzz")

test "日子的种类"
  assert_eq(day_kind("星期六") "周末")
  assert_eq(day_kind("星期日") "周末")
  assert_eq(day_kind("星期一") "工作日")
end
"#,
        ),
        ("07-recursion", "07-recursion"),
        (
            r#"# Exercise 07 · Recursion  ★★☆
#
# To repeat without a loop, a function calls itself. Every recursive
# function needs a base case, which stops, and a recursive case, which
# brings the problem closer to the base case:
#   fn countdown(0) = "liftoff!"
#   fn countdown(n) = "{n} " + countdown(n - 1)
#
# Statement
#   - `factorial(n)`: 1 × 2 × ... × n, and `factorial(0)` is 1;
#   - `sum_to(n)`: 1 + 2 + ... + n, and `sum_to(0)` is 0;
#   - `power(x n)`: x to the power n, for n ≥ 0, without `**` or `pow`.
#
# Hints
#   1. `factorial(5)` is `5 * factorial(4)`.
#   2. What is `power(x 0)`? And `power(x n)` compared with
#      `power(x n - 1)`?
#   3. A function that never reaches its base case stops with error E014:
#      check that n gets smaller at each call.
#
# Check your work:  rythme exercise check 07-recursion.ry
#              or:  rythme test 07-recursion.ry

fn factorial(n) = fail("to do")

fn sum_to(n) = fail("to do")

fn power(x n) = fail("to do")

# --- Tests (do not change them) ---

test "factorial"
  assert_eq(factorial(0) 1)
  assert_eq(factorial(1) 1)
  assert_eq(factorial(5) 120)
  assert_eq(factorial(10) 3628800)
end

test "sum to"
  assert_eq(sum_to(0) 0)
  assert_eq(sum_to(1) 1)
  assert_eq(sum_to(10) 55)
  assert_eq(sum_to(100) 5050)
end

test "power"
  assert_eq(power(2 0) 1)
  assert_eq(power(2 10) 1024)
  assert_eq(power(3 4) 81)
  assert_eq(power(1.5 2) 2.25)
end
"#,
            r#"# 练习 07 · 递归  ★★☆
#
# 要不用循环来重复做某件事，函数就调用它自己。每个递归函数都需要
# 一个停止的基本情况，以及一个让问题更接近基本情况的递归情况：
#   fn countdown(0) = "发射！"
#   fn countdown(n) = "{n} " + countdown(n - 1)
#
# 题目
#   - `factorial(n)`：1 × 2 × ... × n，`factorial(0)` 是 1；
#   - `sum_to(n)`：1 + 2 + ... + n，`sum_to(0)` 是 0；
#   - `power(x n)`：x 的 n 次方，n ≥ 0，不使用 `**` 或 `pow`。
#
# 提示
#   1. `factorial(5)` 是 `5 * factorial(4)`。
#   2. `power(x 0)` 是多少？`power(x n)` 和 `power(x n - 1)` 有什么关系？
#   3. 一个永远到不了基本情况的函数会以错误 E014 停止：检查 n 是否在每次
#      调用时变小。
#
# 检查你的作业：  rythme exercise check 07-recursion.ry
#           或：  rythme test 07-recursion.ry

fn factorial(n) = fail("待完成")

fn sum_to(n) = fail("待完成")

fn power(x n) = fail("待完成")

# --- 测试（请不要修改）---

test "阶乘"
  assert_eq(factorial(0) 1)
  assert_eq(factorial(1) 1)
  assert_eq(factorial(5) 120)
  assert_eq(factorial(10) 3628800)
end

test "累加到 n"
  assert_eq(sum_to(0) 0)
  assert_eq(sum_to(1) 1)
  assert_eq(sum_to(10) 55)
  assert_eq(sum_to(100) 5050)
end

test "幂"
  assert_eq(power(2 0) 1)
  assert_eq(power(2 10) 1024)
  assert_eq(power(3 4) 81)
  assert_eq(power(1.5 2) 2.25)
end
"#,
        ),
        ("08-digits", "08-digits"),
        (
            r#"# Exercise 08 · The digits of a number  ★★☆
#
# `n % 10` is the last digit of n, and `n // 10` is n without its last
# digit: for 472, they are 2 and 47.
#
# Statement
#   For whole numbers n ≥ 0, and with recursion (without turning the number
#   into a text):
#   - `digit_count(n)`: how many digits n has (0 has one digit);
#   - `digit_sum(n)`: the sum of the digits of n;
#   - `reverse_number(n)`: the digits in the opposite order (1230 gives 321).
#
# Hints
#   1. A number below 10 has a single digit: that is the base case.
#   2. `digit_sum(472)` is `2 + digit_sum(47)`.
#   3. For `reverse_number`, write a helper with one more parameter, the
#      number built so far: `reverse_from(n built)`, with
#      `reverse_from(0 built) = built`. Each step moves the last digit of n
#      to the end of `built`: `built * 10 + n % 10`.
#   4. Or without a helper: with `fn reverse_number(n built = 0)`, `built`
#      is 0 for the calls that do not give it.
#
# Check your work:  rythme exercise check 08-digits.ry
#              or:  rythme test 08-digits.ry

fn digit_count(n) = fail("to do")

fn digit_sum(n) = fail("to do")

fn reverse_number(n) = fail("to do")

# --- Tests (do not change them) ---

test "digit count"
  assert_eq(digit_count(0) 1)
  assert_eq(digit_count(7) 1)
  assert_eq(digit_count(472) 3)
  assert_eq(digit_count(1000000) 7)
end

test "digit sum"
  assert_eq(digit_sum(0) 0)
  assert_eq(digit_sum(472) 13)
  assert_eq(digit_sum(99999) 45)
end

test "reverse number"
  assert_eq(reverse_number(472) 274)
  assert_eq(reverse_number(1230) 321)
  assert_eq(reverse_number(5) 5)
end
"#,
            r#"# 练习 08 · 一个数的各位数字  ★★☆
#
# `n % 10` 是 n 的最后一位数字，`n // 10` 是去掉最后一位后的 n：对 472，
# 它们分别是 2 和 47。
#
# 题目
#   对整数 n ≥ 0，使用递归（不要把数转换成文本）：
#   - `digit_count(n)`：n 有几位数字（0 有一位）；
#   - `digit_sum(n)`：n 的各位数字之和；
#   - `reverse_number(n)`：各位数字倒过来（1230 得到 321）。
#
# 提示
#   1. 小于 10 的数只有一位数字：这就是基本情况。
#   2. `digit_sum(472)` 是 `2 + digit_sum(47)`。
#   3. 对 `reverse_number`，写一个多一个参数的辅助函数，这个参数是到目前为止
#      构造出的数：`reverse_from(n built)`，并且
#      `reverse_from(0 built) = built`。每一步把 n 的最后一位移到 `built`
#      的末尾：`built * 10 + n % 10`。
#   4. 也可以不用辅助函数：写成 `fn reverse_number(n built = 0)`，调用时
#      省略 `built`，它就是 0。
#
# 检查你的作业：  rythme exercise check 08-digits.ry
#           或：  rythme test 08-digits.ry

fn digit_count(n) = fail("待完成")

fn digit_sum(n) = fail("待完成")

fn reverse_number(n) = fail("待完成")

# --- 测试（请不要修改）---

test "位数"
  assert_eq(digit_count(0) 1)
  assert_eq(digit_count(7) 1)
  assert_eq(digit_count(472) 3)
  assert_eq(digit_count(1000000) 7)
end

test "各位数字之和"
  assert_eq(digit_sum(0) 0)
  assert_eq(digit_sum(472) 13)
  assert_eq(digit_sum(99999) 45)
end

test "倒转数字"
  assert_eq(reverse_number(472) 274)
  assert_eq(reverse_number(1230) 321)
  assert_eq(reverse_number(5) 5)
end
"#,
        ),
        ("09-accumulators", "09-accumulators"),
        (
            r#"# Exercise 09 · Accumulators and tail calls  ★★☆
#
# In `n + sum_to(n - 1)`, the addition waits for the call to finish: a
# million nested calls stop with error E014 ("too many nested calls"). When
# the recursive call is the very last thing the function does (a tail
# call), nothing waits, and there is no limit. An extra parameter, the
# accumulator, carries the result built so far:
#   fn sum_from(0 total) = total
#   fn sum_from(n total) = sum_from(n - 1 total + n)
#
# Statement
#   - `big_sum(n)`: 1 + 2 + ... + n, which must work for n = 1000000;
#   - `collatz_steps(n)`: for n ≥ 1, the number of steps to reach 1, where
#     a step divides an even number by 2 and turns an odd number into
#     3 × n + 1 (6 → 3 → 10 → 5 → 16 → 8 → 4 → 2 → 1 takes 8 steps);
#   - `fib(n)`: the n-th Fibonacci number (0, 1, 1, 2, 3, 5, 8...: each
#     one is the sum of the two before), fast even for n = 90.
#
# Hints
#   1. `big_sum(n)` can simply call a helper: `sum_from(n 0)`.
#   2. `collatz_from(n steps)`: when n is 1, the answer is `steps`.
#   3. `fib(n) = fib(n - 1) + fib(n - 2)` is correct but very slow, because
#      it computes the same numbers again and again. Carry the two last
#      numbers instead: `fib_from(n a b)`, where a and b are two
#      neighbouring Fibonacci numbers, starting with `fib_from(n 0 1)`.
#
# Check your work:  rythme exercise check 09-accumulators.ry
#              or:  rythme test 09-accumulators.ry

fn big_sum(n) = fail("to do")

fn collatz_steps(n) = fail("to do")

fn fib(n) = fail("to do")

# --- Tests (do not change them) ---

test "big sum"
  assert_eq(big_sum(10) 55)
  assert_eq(big_sum(1000000) 500000500000)
end

test "collatz steps"
  assert_eq(collatz_steps(1) 0)
  assert_eq(collatz_steps(6) 8)
  assert_eq(collatz_steps(27) 111)
end

test "fibonacci"
  assert_eq(0..10 |> map(fib) [0 1 1 2 3 5 8 13 21 34 55])
  assert_eq(fib(90) 2880067194370816120)
end
"#,
            r#"# 练习 09 · 累加器和尾调用  ★★☆
#
# 在 `n + sum_to(n - 1)` 中，加法要等调用结束：一百万层嵌套调用会以错误
# E014（"嵌套调用太多"）停止。当递归调用是函数做的最后一件事（尾调用）
# 时，没有什么需要等待，也就没有限制。一个额外的参数，即累加器，携带到目前
# 为止构造出的结果：
#   fn sum_from(0 total) = total
#   fn sum_from(n total) = sum_from(n - 1 total + n)
#
# 题目
#   - `big_sum(n)`：1 + 2 + ... + n，对 n = 1000000 也必须能工作；
#   - `collatz_steps(n)`：对 n ≥ 1，到达 1 所需的步数，每一步把偶数除以 2，
#     把奇数变成 3 × n + 1（6 → 3 → 10 → 5 → 16 → 8 → 4 → 2 → 1 需要
#     8 步）；
#   - `fib(n)`：第 n 个斐波那契数（0, 1, 1, 2, 3, 5, 8...：每个数是前两个数
#     之和），即使 n = 90 也要很快。
#
# 提示
#   1. `big_sum(n)` 可以直接调用一个辅助函数：`sum_from(n 0)`。
#   2. `collatz_from(n steps)`：当 n 是 1 时，答案就是 `steps`。
#   3. `fib(n) = fib(n - 1) + fib(n - 2)` 是对的，但非常慢，因为它一次又一次
#      地计算相同的数。改为携带最后两个数：`fib_from(n a b)`，其中 a 和 b
#      是两个相邻的斐波那契数，从 `fib_from(n 0 1)` 开始。
#
# 检查你的作业：  rythme exercise check 09-accumulators.ry
#           或：  rythme test 09-accumulators.ry

fn big_sum(n) = fail("待完成")

fn collatz_steps(n) = fail("待完成")

fn fib(n) = fail("待完成")

# --- 测试（请不要修改）---

test "大的和"
  assert_eq(big_sum(10) 55)
  assert_eq(big_sum(1000000) 500000500000)
end

test "考拉兹步数"
  assert_eq(collatz_steps(1) 0)
  assert_eq(collatz_steps(6) 8)
  assert_eq(collatz_steps(27) 111)
end

test "斐波那契"
  assert_eq(0..10 |> map(fib) [0 1 1 2 3 5 8 13 21 34 55])
  assert_eq(fib(90) 2880067194370816120)
end
"#,
        ),
        ("10-divisors", "10-divisors"),
        (
            r#"# Exercise 10 · Divisors and prime numbers  ★★☆
#
# Recursion can also try every candidate, one after the other, until an
# answer is found.
#
# Statement
#   - `my_gcd(a b)`: the greatest common divisor of two whole numbers
#     ≥ 0, with Euclid's method: the gcd of a and 0 is a, and the gcd of a
#     and b is the gcd of b and `a % b` (without the built-in `gcd`);
#   - `is_prime(n)`: is n a prime number (a number ≥ 2 whose only divisors
#     are 1 and itself)?
#   - `next_prime(n)`: the smallest prime number strictly greater than n.
#
# Hints
#   1. Euclid's method is already written as two cases: translate it.
#   2. For `is_prime`, write a helper `no_divisor_from(n d)` that tries d,
#      then d + 1... It can stop as soon as `d * d > n`.
#   3. `next_prime(n)` tries n + 1: if it is prime, that is the answer;
#      otherwise, the answer is `next_prime(n + 1)`.
#   4. A loop works too: in `while true do ... end`, add 1 to n, and leave
#      with `break` as soon as n is prime.
#
# Check your work:  rythme exercise check 10-divisors.ry
#              or:  rythme test 10-divisors.ry

fn my_gcd(a b) = fail("to do")

fn is_prime(n) = fail("to do")

fn next_prime(n) = fail("to do")

# --- Tests (do not change them) ---

test "gcd"
  assert_eq(my_gcd(12 18) 6)
  assert_eq(my_gcd(17 5) 1)
  assert_eq(my_gcd(7 0) 7)
  assert_eq(my_gcd(0 9) 9)
end

test "prime numbers"
  assert_eq(1..30 |> filter(is_prime) [2 3 5 7 11 13 17 19 23 29])
  assert_eq(is_prime(0) false)
  assert_eq(is_prime(7919) true)
  assert_eq(is_prime(7917) false)
end

test "next prime"
  assert_eq(next_prime(1) 2)
  assert_eq(next_prime(13) 17)
  assert_eq(next_prime(100) 101)
end
"#,
            r#"# 练习 10 · 因数和质数  ★★☆
#
# 递归也可以一个接一个地尝试每个候选者，直到找到答案。
#
# 题目
#   - `my_gcd(a b)`：两个 ≥ 0 的整数的最大公因数，用欧几里得算法：a 和 0 的
#     最大公因数是 a，a 和 b 的最大公因数是 b 和 `a % b` 的最大公因数（不使用
#     内置函数 `gcd`）；
#   - `is_prime(n)`：n 是质数吗（一个 ≥ 2 的数，它的因数只有 1 和它自己）？
#   - `next_prime(n)`：严格大于 n 的最小质数。
#
# 提示
#   1. 欧几里得算法已经写成了两种情况：把它翻译成代码。
#   2. 对 `is_prime`，写一个辅助函数 `no_divisor_from(n d)`，它尝试 d，
#      然后 d + 1……一旦 `d * d > n` 就可以停下。
#   3. `next_prime(n)` 尝试 n + 1：如果它是质数，这就是答案；否则答案是
#      `next_prime(n + 1)`。
#   4. 用循环也可以：在 `while true do ... end` 里给 n 加 1，n 一是质数就用
#      `break` 离开。
#
# 检查你的作业：  rythme exercise check 10-divisors.ry
#           或：  rythme test 10-divisors.ry

fn my_gcd(a b) = fail("待完成")

fn is_prime(n) = fail("待完成")

fn next_prime(n) = fail("待完成")

# --- 测试（请不要修改）---

test "最大公因数"
  assert_eq(my_gcd(12 18) 6)
  assert_eq(my_gcd(17 5) 1)
  assert_eq(my_gcd(7 0) 7)
  assert_eq(my_gcd(0 9) 9)
end

test "质数"
  assert_eq(1..30 |> filter(is_prime) [2 3 5 7 11 13 17 19 23 29])
  assert_eq(is_prime(0) false)
  assert_eq(is_prime(7919) true)
  assert_eq(is_prime(7917) false)
end

test "下一个质数"
  assert_eq(next_prime(1) 2)
  assert_eq(next_prime(13) 17)
  assert_eq(next_prime(100) 101)
end
"#,
        ),
        ("11-list-patterns", "11-list-patterns"),
        (
            r#"# Exercise 11 · Taking lists apart  ★★☆
#
# A list is either empty, `[]`, or a first element followed by the rest of
# the list, `[first ..rest]`. A function on lists usually has one
# definition for each of these two cases:
#   fn count_items([]) = 0
#   fn count_items([_ ..rest]) = 1 + count_items(rest)
#
# Statement
#   With recursion, and without the built-in functions `len`, `sum`, `max`
#   and `contains`:
#   - `total(list)`: the sum of the numbers of the list;
#   - `largest(list)`: the largest element of a list that is not empty;
#   - `has_value(list x)`: is x an element of the list?
#   - `last_one(list)`: the last element of a list that is not empty.
#
# Hints
#   1. The total of an empty list is 0.
#   2. A list of one element, `[x]`, is a good base case for `largest` and
#      `last_one`.
#   3. The largest of `[x ..rest]` is the larger of x and of the largest of
#      rest.
#   4. `has_value`: an empty list contains nothing; otherwise, either the
#      first element is x, or x is in the rest (`or`).
#   5. `rythme check` warns (W002) about a forgotten case, here the empty
#      list. It has no largest element: say so with
#      `fn largest([]) = fail("the list is empty")`.
#
# Check your work:  rythme exercise check 11-list-patterns.ry
#              or:  rythme test 11-list-patterns.ry

fn total(list) = fail("to do")

fn largest(list) = fail("to do")

fn has_value(list x) = fail("to do")

fn last_one(list) = fail("to do")

# --- Tests (do not change them) ---

test "total"
  assert_eq(total([]) 0)
  assert_eq(total([4]) 4)
  assert_eq(total([1 2 3 4]) 10)
end

test "largest"
  assert_eq(largest([7]) 7)
  assert_eq(largest([3 9 2]) 9)
  assert_eq(largest([-3 -1 -2]) -1)
end

test "has value"
  assert_eq(has_value([1 2 3] 2) true)
  assert_eq(has_value([1 2 3] 5) false)
  assert_eq(has_value([] 1) false)
  assert_eq(has_value(["a" "b"] "b") true)
end

test "last one"
  assert_eq(last_one([1 2 3]) 3)
  assert_eq(last_one(["only"]) "only")
end
"#,
            r#"# 练习 11 · 拆开列表  ★★☆
#
# 一个列表要么是空的，`[]`，要么是第一个元素后面跟着列表的其余部分，
# `[first ..rest]`。处理列表的函数通常为这两种情况各写一个定义：
#   fn count_items([]) = 0
#   fn count_items([_ ..rest]) = 1 + count_items(rest)
#
# 题目
#   使用递归，不使用内置函数 `len`、`sum`、`max` 和 `contains`：
#   - `total(list)`：列表中所有数的和；
#   - `largest(list)`：非空列表中最大的元素；
#   - `has_value(list x)`：x 是列表中的元素吗？
#   - `last_one(list)`：非空列表的最后一个元素。
#
# 提示
#   1. 空列表的和是 0。
#   2. 只有一个元素的列表 `[x]` 是 `largest` 和 `last_one` 很好的基本情况。
#   3. `[x ..rest]` 中最大的元素，是 x 和 rest 中最大元素两者中较大的那个。
#   4. `has_value`：空列表什么都不包含；否则，要么第一个元素就是 x，要么 x
#      在其余部分中（`or`）。
#   5. `rythme check` 会对遗漏的情况发出警告（W002），这里是空列表。空列表
#      没有最大元素：用 `fn largest([]) = fail("列表是空的")` 说明这一点。
#
# 检查你的作业：  rythme exercise check 11-list-patterns.ry
#           或：  rythme test 11-list-patterns.ry

fn total(list) = fail("待完成")

fn largest(list) = fail("待完成")

fn has_value(list x) = fail("待完成")

fn last_one(list) = fail("待完成")

# --- 测试（请不要修改）---

test "总和"
  assert_eq(total([]) 0)
  assert_eq(total([4]) 4)
  assert_eq(total([1 2 3 4]) 10)
end

test "最大的元素"
  assert_eq(largest([7]) 7)
  assert_eq(largest([3 9 2]) 9)
  assert_eq(largest([-3 -1 -2]) -1)
end

test "包含某个值"
  assert_eq(has_value([1 2 3] 2) true)
  assert_eq(has_value([1 2 3] 5) false)
  assert_eq(has_value([] 1) false)
  assert_eq(has_value(["a" "b"] "b") true)
end

test "最后一个"
  assert_eq(last_one([1 2 3]) 3)
  assert_eq(last_one(["唯一"]) "唯一")
end
"#,
        ),
        ("12-building-lists", "12-building-lists"),
        (
            r#"# Exercise 12 · Building lists  ★★☆
#
# `[x ..rest]` also builds a list: x followed by the elements of rest.
# Lists never change: a function gives back a new list.
#   fn zeros(0) = []
#   fn zeros(n) = [0 ..zeros(n - 1)]
#
# Statement
#   With recursion, and without `map`, `reverse` or ranges (`1..n`):
#   - `countdown(n)`: the list [n, n - 1, ..., 1, 0];
#   - `repeat_value(x n)`: a list with n times the value x;
#   - `double_all(list)`: each number of the list doubled;
#   - `reversed(list)`: the elements in the opposite order.
#
# Hints
#   1. `countdown(0)` is `[0]`.
#   2. `double_all([x ..rest])` starts with `x * 2`.
#   3. For `reversed`, use an accumulator: `reversed_onto(list done)` moves
#      the first element of list to the front of done, until list is empty.
#      `reversed_onto([1 2 3] [])` → `reversed_onto([2 3] [1])` →
#      `reversed_onto([3] [2 1])`.
#
# Check your work:  rythme exercise check 12-building-lists.ry
#              or:  rythme test 12-building-lists.ry

fn countdown(n) = fail("to do")

fn repeat_value(x n) = fail("to do")

fn double_all(list) = fail("to do")

fn reversed(list) = fail("to do")

# --- Tests (do not change them) ---

test "countdown"
  assert_eq(countdown(0) [0])
  assert_eq(countdown(3) [3 2 1 0])
end

test "repeat value"
  assert_eq(repeat_value("a" 3) ["a" "a" "a"])
  assert_eq(repeat_value(1 0) [])
end

test "double all"
  assert_eq(double_all([1 2 3]) [2 4 6])
  assert_eq(double_all([]) [])
end

test "reversed"
  assert_eq(reversed([1 2 3]) [3 2 1])
  assert_eq(reversed([]) [])
  assert_eq(reversed(["x"]) ["x"])
end

test "the original list does not change"
  numbers = [1 2 3]
  reversed(numbers)
  assert_eq(numbers [1 2 3])
end
"#,
            r#"# 练习 12 · 构造列表  ★★☆
#
# `[x ..rest]` 也可以构造列表：x 后面跟着 rest 的元素。列表永远不会改变：
# 函数返回一个新的列表。
#   fn zeros(0) = []
#   fn zeros(n) = [0 ..zeros(n - 1)]
#
# 题目
#   使用递归，不使用 `map`、`reverse` 或范围（`1..n`）：
#   - `countdown(n)`：列表 [n, n - 1, ..., 1, 0]；
#   - `repeat_value(x n)`：包含 n 个值 x 的列表；
#   - `double_all(list)`：列表中的每个数都乘以 2；
#   - `reversed(list)`：元素顺序倒过来。
#
# 提示
#   1. `countdown(0)` 是 `[0]`。
#   2. `double_all([x ..rest])` 以 `x * 2` 开头。
#   3. 对 `reversed`，使用累加器：`reversed_onto(list done)` 把 list 的第一个
#      元素移到 done 的前面，直到 list 变空。
#      `reversed_onto([1 2 3] [])` → `reversed_onto([2 3] [1])` →
#      `reversed_onto([3] [2 1])`。
#
# 检查你的作业：  rythme exercise check 12-building-lists.ry
#           或：  rythme test 12-building-lists.ry

fn countdown(n) = fail("待完成")

fn repeat_value(x n) = fail("待完成")

fn double_all(list) = fail("待完成")

fn reversed(list) = fail("待完成")

# --- 测试（请不要修改）---

test "倒数"
  assert_eq(countdown(0) [0])
  assert_eq(countdown(3) [3 2 1 0])
end

test "重复一个值"
  assert_eq(repeat_value("a" 3) ["a" "a" "a"])
  assert_eq(repeat_value(1 0) [])
end

test "全部加倍"
  assert_eq(double_all([1 2 3]) [2 4 6])
  assert_eq(double_all([]) [])
end

test "倒序"
  assert_eq(reversed([1 2 3]) [3 2 1])
  assert_eq(reversed([]) [])
  assert_eq(reversed(["x"]) ["x"])
end

test "原来的列表不会改变"
  numbers = [1 2 3]
  reversed(numbers)
  assert_eq(numbers [1 2 3])
end
"#,
        ),
        ("13-library", "13-library"),
        (
            r#"# Exercise 13 · The list functions  ★★☆
#
# Most work on lists needs no recursion: the built-in functions do it.
# `1..5` is the list [1 2 3 4 5]; `map(list f)` applies f to each
# element; `filter(list f)` keeps the elements for which f gives true;
# `sum`, `len`, `sort`, `reverse`, `take`... `rythme help lists` shows them.
#
# Statement
#   - `squares(n)`: the list [1, 4, 9, ..., n × n];
#   - `evens(list)`: the even numbers of the list, in the same order;
#   - `sum_of_multiples(limit)`: the sum of the numbers from 1 to limit - 1
#     that are multiples of 3 or of 5;
#   - `mean(list)`: the average of the numbers of a list that is not empty;
#   - `smallest_three(list)`: the three smallest numbers, from the smallest.
#
# Hints
#   1. `map(1..n square)` with a function `square` written by you, or
#      `map(1..n fn(x) = x * x)` (an anonymous function, see exercise 14).
#   2. `is_even` is a built-in function: `filter(list is_even)`.
#   3. `1..0` is the empty list `[]`.
#   4. `sort` then `take`.
#
# Check your work:  rythme exercise check 13-library.ry
#              or:  rythme test 13-library.ry

fn squares(n) = fail("to do")

fn evens(list) = fail("to do")

fn sum_of_multiples(limit) = fail("to do")

fn mean(list) = fail("to do")

fn smallest_three(list) = fail("to do")

# --- Tests (do not change them) ---

test "squares"
  assert_eq(squares(5) [1 4 9 16 25])
  assert_eq(squares(0) [])
end

test "evens" = assert_eq(evens([5 2 8 1 4]) [2 8 4])

test "sum of multiples"
  assert_eq(sum_of_multiples(10) 23)
  assert_eq(sum_of_multiples(1000) 233168)
end

test "mean"
  assert_eq(mean([1 2 3 4]) 2.5)
  assert_eq(mean([7]) 7)
end

test "smallest three"
  assert_eq(smallest_three([5 1 4 2 3]) [1 2 3])
  assert_eq(smallest_three([9 8]) [8 9])
end
"#,
            r#"# 练习 13 · 列表函数  ★★☆
#
# 处理列表的大部分工作不需要递归：内置函数就能完成。`1..5` 是列表
# [1 2 3 4 5]；`map(list f)` 对每个元素应用 f；`filter(list f)` 保留
# 让 f 返回 true 的元素；还有 `sum`、`len`、`sort`、`reverse`、
# `take`……`rythme help lists` 会列出它们。
#
# 题目
#   - `squares(n)`：列表 [1, 4, 9, ..., n × n]；
#   - `evens(list)`：列表中的偶数，保持原来的顺序；
#   - `sum_of_multiples(limit)`：从 1 到 limit - 1 中是 3 或 5 的倍数的数之和；
#   - `mean(list)`：非空列表中各数的平均值；
#   - `smallest_three(list)`：最小的三个数，从小到大。
#
# 提示
#   1. `map(1..n square)`，其中 `square` 是你自己写的函数，或者
#      `map(1..n fn(x) = x * x)`（一个匿名函数，见练习 14）。
#   2. `is_even` 是一个内置函数：`filter(list is_even)`。
#   3. `1..0` 是空列表 `[]`。
#   4. 先 `sort`，再 `take`。
#
# 检查你的作业：  rythme exercise check 13-library.ry
#           或：  rythme test 13-library.ry

fn squares(n) = fail("待完成")

fn evens(list) = fail("待完成")

fn sum_of_multiples(limit) = fail("待完成")

fn mean(list) = fail("待完成")

fn smallest_three(list) = fail("待完成")

# --- 测试（请不要修改）---

test "平方数"
  assert_eq(squares(5) [1 4 9 16 25])
  assert_eq(squares(0) [])
end

test "偶数" = assert_eq(evens([5 2 8 1 4]) [2 8 4])

test "倍数之和"
  assert_eq(sum_of_multiples(10) 23)
  assert_eq(sum_of_multiples(1000) 233168)
end

test "平均值"
  assert_eq(mean([1 2 3 4]) 2.5)
  assert_eq(mean([7]) 7)
end

test "最小的三个"
  assert_eq(smallest_three([5 1 4 2 3]) [1 2 3])
  assert_eq(smallest_three([9 8]) [8 9])
end
"#,
        ),
        ("14-anonymous-functions", "14-anonymous-functions"),
        (
            r#"# Exercise 14 · Anonymous functions  ★★☆
#
# `fn(x) = x * 2` is a function without a name, written right where it is
# needed. It can use the names around it:
#   fn add_to_all(list n) = map(list fn(x) = x + n)
#
# Statement
#   - `with_tax(prices percent)`: each price increased by `percent` %;
#   - `long_words(words n)`: the words that have more than n characters;
#   - `lengths(words)`: the length of each word;
#   - `all_positive(list)`: are all the numbers greater than 0?
#   - `count_above(list limit)`: how many numbers are greater than limit.
#
# Hints
#   1. A price p increased by 20 % is `p + p * 20 / 100`.
#   2. `len("word")` is 4.
#   3. `all(list f)` is true when f gives true for every element, and
#      `count(list f)` counts the elements for which f gives true.
#
# Check your work:  rythme exercise check 14-anonymous-functions.ry
#              or:  rythme test 14-anonymous-functions.ry

fn with_tax(prices percent) = fail("to do")

fn long_words(words n) = fail("to do")

fn lengths(words) = fail("to do")

fn all_positive(list) = fail("to do")

fn count_above(list limit) = fail("to do")

# --- Tests (do not change them) ---

test "with tax"
  assert_eq(with_tax([100 50] 20) [120 60])
  assert_eq(with_tax([10] 0) [10])
end

test "long words" = assert_eq(long_words(["a" "tree" "is" "green"] 3) ["tree" "green"])

test "lengths" = assert_eq(lengths(["a" "tree" "is"]) [1 4 2])

test "all positive"
  assert_eq(all_positive([1 5 3]) true)
  assert_eq(all_positive([1 -5 3]) false)
  assert_eq(all_positive([]) true)
end

test "count above" = assert_eq(count_above([3 10 7 12] 5) 3)
"#,
            r#"# 练习 14 · 匿名函数  ★★☆
#
# `fn(x) = x * 2` 是一个没有名字的函数，直接写在需要它的地方。它可以使用
# 周围的名字：
#   fn add_to_all(list n) = map(list fn(x) = x + n)
#
# 题目
#   - `with_tax(prices percent)`：每个价格增加 `percent` %；
#   - `long_words(words n)`：超过 n 个字符的词；
#   - `lengths(words)`：每个词的长度；
#   - `all_positive(list)`：所有的数都大于 0 吗？
#   - `count_above(list limit)`：有多少个数大于 limit。
#
# 提示
#   1. 价格 p 增加 20 % 是 `p + p * 20 / 100`。
#   2. `len("函数式")` 是 3。
#   3. 当 f 对每个元素都返回 true 时，`all(list f)` 为 true；
#      `count(list f)` 计算让 f 返回 true 的元素个数。
#
# 检查你的作业：  rythme exercise check 14-anonymous-functions.ry
#           或：  rythme test 14-anonymous-functions.ry

fn with_tax(prices percent) = fail("待完成")

fn long_words(words n) = fail("待完成")

fn lengths(words) = fail("待完成")

fn all_positive(list) = fail("待完成")

fn count_above(list limit) = fail("待完成")

# --- 测试（请不要修改）---

test "含税"
  assert_eq(with_tax([100 50] 20) [120 60])
  assert_eq(with_tax([10] 0) [10])
end

test "长的词" = assert_eq(long_words(["我" "喜欢" "函数式" "编程"] 1) ["喜欢" "函数式" "编程"])

test "长度" = assert_eq(lengths(["我" "喜欢" "函数式"]) [1 2 3])

test "全是正数"
  assert_eq(all_positive([1 5 3]) true)
  assert_eq(all_positive([1 -5 3]) false)
  assert_eq(all_positive([]) true)
end

test "大于界限的个数" = assert_eq(count_above([3 10 7 12] 5) 3)
"#,
        ),
        ("15-functions-as-values", "15-functions-as-values"),
        (
            r#"# Exercise 15 · Functions are values  ★★☆
#
# A function can be given to another function, and a function can give
# back a new function:
#   fn twice(f) = fn(x) = f(f(x))
#   add_two = twice(fn(x) = x + 1)      # add_two(5) is 7
#
# Statement
#   - `apply_twice(f x)`: f applied to x, then f applied to the result;
#   - `compose(f g)`: a new function that applies g, then f;
#   - `adder(n)`: a new function that adds n to its argument;
#   - `my_map(list f)` and `my_filter(list f)`: your own versions of
#     `map` and `filter`, with recursion.
#
# Hints
#   1. `compose(f g)` gives `fn(x) = ...`.
#   2. `my_map([x ..rest] f)` starts with `f(x)`.
#   3. `my_filter([x ..rest] f)`: keep x only if `f(x)` is true, then
#      continue with rest.
#
# Check your work:  rythme exercise check 15-functions-as-values.ry
#              or:  rythme test 15-functions-as-values.ry

fn apply_twice(f x) = fail("to do")

fn compose(f g) = fail("to do")

fn adder(n) = fail("to do")

fn my_map(list f) = fail("to do")

fn my_filter(list f) = fail("to do")

# --- Tests (do not change them) ---

test "apply twice"
  assert_eq(apply_twice(fn(x) = x * 3 2) 18)
  assert_eq(apply_twice(upper "hi") "HI")
end

test "compose"
  plus_one_then_double = compose(fn(x) = x * 2 fn(x) = x + 1)
  assert_eq(plus_one_then_double(4) 10)
  assert_eq(compose(len trim)("  abc  ") 3)
end

test "adder"
  add10 = adder(10)
  assert_eq(add10(5) 15)
  assert_eq(map([1 2 3] adder(100)) [101 102 103])
end

test "my map"
  assert_eq(my_map([1 2 3] fn(x) = x * x) [1 4 9])
  assert_eq(my_map([] fn(x) = x) [])
end

test "my filter"
  assert_eq(my_filter([1 2 3 4 5 6] is_even) [2 4 6])
  assert_eq(my_filter(["a" "bb" "ccc"] fn(w) = len(w) > 1) ["bb" "ccc"])
end
"#,
            r#"# 练习 15 · 函数也是值  ★★☆
#
# 函数可以传给另一个函数，函数也可以返回一个新的函数：
#   fn twice(f) = fn(x) = f(f(x))
#   add_two = twice(fn(x) = x + 1)      # add_two(5) 是 7
#
# 题目
#   - `apply_twice(f x)`：把 f 应用到 x，再把 f 应用到结果上；
#   - `compose(f g)`：一个新函数，先应用 g，再应用 f；
#   - `adder(n)`：一个新函数，把 n 加到它的参数上；
#   - `my_map(list f)` 和 `my_filter(list f)`：你自己用递归写的 `map` 和
#     `filter`。
#
# 提示
#   1. `compose(f g)` 返回 `fn(x) = ...`。
#   2. `my_map([x ..rest] f)` 以 `f(x)` 开头。
#   3. `my_filter([x ..rest] f)`：只有当 `f(x)` 为 true 时才保留 x，然后
#      继续处理 rest。
#
# 检查你的作业：  rythme exercise check 15-functions-as-values.ry
#           或：  rythme test 15-functions-as-values.ry

fn apply_twice(f x) = fail("待完成")

fn compose(f g) = fail("待完成")

fn adder(n) = fail("待完成")

fn my_map(list f) = fail("待完成")

fn my_filter(list f) = fail("待完成")

# --- 测试（请不要修改）---

test "应用两次"
  assert_eq(apply_twice(fn(x) = x * 3 2) 18)
  assert_eq(apply_twice(upper "hi") "HI")
end

test "组合"
  plus_one_then_double = compose(fn(x) = x * 2 fn(x) = x + 1)
  assert_eq(plus_one_then_double(4) 10)
  assert_eq(compose(len trim)("  abc  ") 3)
end

test "加法器"
  add10 = adder(10)
  assert_eq(add10(5) 15)
  assert_eq(map([1 2 3] adder(100)) [101 102 103])
end

test "我的 map"
  assert_eq(my_map([1 2 3] fn(x) = x * x) [1 4 9])
  assert_eq(my_map([] fn(x) = x) [])
end

test "我的 filter"
  assert_eq(my_filter([1 2 3 4 5 6] is_even) [2 4 6])
  assert_eq(my_filter(["a" "bb" "ccc"] fn(w) = len(w) > 1) ["bb" "ccc"])
end
"#,
        ),
        ("16-fold", "16-fold"),
        (
            r#"# Exercise 16 · Folding a list into one value  ★★☆
#
# `fold(list start f)` combines all the elements into one value: it
# starts with `start`, then computes `f(result element)` for each element.
#   fold([1 2 3] 0 fn(total x) = total + x)     # 6
#
# Statement
#   With `fold`, and without recursion:
#   - `product_of(list)`: the product of the numbers (1 for an empty list);
#   - `longest_word(words)`: the longest word (the first one if several
#     have the same length; "" for an empty list);
#   - `to_number(digits)`: the number written with these digits
#     ([1 2 3] gives 123);
#   - `count_where(list f)`: how many elements give true with f (without
#     `count` or `filter`).
#
# Hints
#   1. Choose `start` well: it is the answer for the empty list.
#   2. For `longest_word`, the result so far is the longest word seen so
#      far: keep it, or take the new word if it is strictly longer.
#   3. `to_number`: with 12 so far and the digit 3, the new result is
#      12 * 10 + 3.
#
# Check your work:  rythme exercise check 16-fold.ry
#              or:  rythme test 16-fold.ry

fn product_of(list) = fail("to do")

fn longest_word(words) = fail("to do")

fn to_number(digits) = fail("to do")

fn count_where(list f) = fail("to do")

# --- Tests (do not change them) ---

test "product"
  assert_eq(product_of([2 3 4]) 24)
  assert_eq(product_of([]) 1)
end

test "longest word"
  assert_eq(longest_word(["a" "tree" "is" "green"]) "green")
  assert_eq(longest_word(["one" "two"]) "one")
  assert_eq(longest_word([]) "")
end

test "to number"
  assert_eq(to_number([1 2 3]) 123)
  assert_eq(to_number([0 7]) 7)
  assert_eq(to_number([]) 0)
end

test "count where"
  assert_eq(count_where([1 2 3 4 5] is_odd) 3)
  assert_eq(count_where(["a" "bb"] fn(w) = len(w) > 5) 0)
end
"#,
            r#"# 练习 16 · 把列表折叠成一个值  ★★☆
#
# `fold(list start f)` 把所有元素合并成一个值：它从 `start` 开始，然后对
# 每个元素计算 `f(result element)`。
#   fold([1 2 3] 0 fn(total x) = total + x)     # 6
#
# 题目
#   使用 `fold`，不使用递归：
#   - `product_of(list)`：各数的乘积（空列表为 1）；
#   - `longest_word(words)`：最长的词（如果几个词一样长，取第一个；空列表
#     为 ""）；
#   - `to_number(digits)`：用这些数字写成的数（[1 2 3] 得到 123）；
#   - `count_where(list f)`：有多少个元素让 f 返回 true（不使用 `count`
#     或 `filter`）。
#
# 提示
#   1. 选好 `start`：它就是空列表的答案。
#   2. 对 `longest_word`，到目前为止的结果就是目前见过的最长的词：保留它，
#      或者在新词严格更长时换成新词。
#   3. `to_number`：目前是 12，遇到数字 3，新的结果是 12 * 10 + 3。
#
# 检查你的作业：  rythme exercise check 16-fold.ry
#           或：  rythme test 16-fold.ry

fn product_of(list) = fail("待完成")

fn longest_word(words) = fail("待完成")

fn to_number(digits) = fail("待完成")

fn count_where(list f) = fail("待完成")

# --- 测试（请不要修改）---

test "乘积"
  assert_eq(product_of([2 3 4]) 24)
  assert_eq(product_of([]) 1)
end

test "最长的词"
  assert_eq(longest_word(["我" "喜欢" "函数式" "编程"]) "函数式")
  assert_eq(longest_word(["你好" "世界"]) "你好")
  assert_eq(longest_word([]) "")
end

test "变成数"
  assert_eq(to_number([1 2 3]) 123)
  assert_eq(to_number([0 7]) 7)
  assert_eq(to_number([]) 0)
end

test "按条件计数"
  assert_eq(count_where([1 2 3 4 5] is_odd) 3)
  assert_eq(count_where(["a" "bb"] fn(w) = len(w) > 5) 0)
end
"#,
        ),
        ("17-pipelines", "17-pipelines"),
        (
            r#"# Exercise 17 · Pipelines  ★★☆
#
# `x |> f(a)` means `f(x a)`: the value on the left becomes the first
# argument. Steps are read from left to right, in the order they happen:
#   [3 1 2] |> sort |> map(fn(x) = x * 10)        # [10 20 30]
# A line that starts with `|>` continues the line before.
#
# Statement
#   Write each function as one pipeline:
#   - `sum_of_odd_squares(n)`: the sum of the squares of the odd numbers
#     from 1 to n;
#   - `top_three(scores)`: the three best scores, the best first;
#   - `shout_words(sentence)`: each word in uppercase, separated by one
#     space ("hello  world" gives "HELLO WORLD");
#   - `initials_of(sentence)`: the first letter of each word, in uppercase
#     ("portable network graphics" gives "PNG").
#
# Hints
#   1. `filter`, then `map`, then `sum`.
#   2. `sort`, `reverse`, `take(3)`.
#   3. `split(text)` cuts a text at the spaces (several spaces count as
#      one); `join(words " ")` glues words back together.
#   4. `word[0]` is the first character of `word`.
#
# Check your work:  rythme exercise check 17-pipelines.ry
#              or:  rythme test 17-pipelines.ry

fn sum_of_odd_squares(n) = fail("to do")

fn top_three(scores) = fail("to do")

fn shout_words(sentence) = fail("to do")

fn initials_of(sentence) = fail("to do")

# --- Tests (do not change them) ---

test "sum of odd squares"
  assert_eq(sum_of_odd_squares(5) 35)
  assert_eq(sum_of_odd_squares(1) 1)
end

test "top three"
  assert_eq(top_three([12 18 9 15 20]) [20 18 15])
  assert_eq(top_three([4]) [4])
end

test "shout words" = assert_eq(shout_words("hello  world") "HELLO WORLD")

test "initials of"
  assert_eq(initials_of("portable network graphics") "PNG")
  assert_eq(initials_of("Rythme") "R")
end
"#,
            r#"# 练习 17 · 管道  ★★☆
#
# `x |> f(a)` 的意思是 `f(x a)`：左边的值成为第一个参数。各个步骤从左到右
# 阅读，也就是它们发生的顺序：
#   [3 1 2] |> sort |> map(fn(x) = x * 10)        # [10 20 30]
# 以 `|>` 开头的一行接着上一行。
#
# 题目
#   把每个函数写成一条管道：
#   - `sum_of_odd_squares(n)`：从 1 到 n 的奇数的平方和；
#   - `top_three(scores)`：最高的三个分数，最高的在前；
#   - `shout_words(sentence)`：每个单词都大写，用一个空格分开
#     （"hello  world" 得到 "HELLO WORLD"）；
#   - `initials_of(sentence)`：每个单词的第一个字母，大写
#     （"portable network graphics" 得到 "PNG"）。
#
# 提示
#   1. 先 `filter`，再 `map`，然后 `sum`。
#   2. `sort`、`reverse`、`take(3)`。
#   3. `split(text)` 在空格处切开文本（多个空格算一个）；
#      `join(words " ")` 把单词重新粘在一起。
#   4. `word[0]` 是 `word` 的第一个字符。
#
# 检查你的作业：  rythme exercise check 17-pipelines.ry
#           或：  rythme test 17-pipelines.ry

fn sum_of_odd_squares(n) = fail("待完成")

fn top_three(scores) = fail("待完成")

fn shout_words(sentence) = fail("待完成")

fn initials_of(sentence) = fail("待完成")

# --- 测试（请不要修改）---

test "奇数的平方和"
  assert_eq(sum_of_odd_squares(5) 35)
  assert_eq(sum_of_odd_squares(1) 1)
end

test "前三名"
  assert_eq(top_three([12 18 9 15 20]) [20 18 15])
  assert_eq(top_three([4]) [4])
end

test "大写每个单词" = assert_eq(shout_words("hello  world") "HELLO WORLD")

test "首字母缩写"
  assert_eq(initials_of("portable network graphics") "PNG")
  assert_eq(initials_of("Rythme") "R")
end
"#,
        ),
        ("18-text-processing", "18-text-processing"),
        (
            r#"# Exercise 18 · Working with texts  ★★☆
#
# A text can be turned into the list of its characters with `chars`, and
# the list functions do the rest. `lower`, `upper`, `replace`, `split`,
# `join`, `contains`... are described by `rythme help text`.
#
# Statement
#   - `is_palindrome(text)`: does the text read the same from both ends,
#     ignoring uppercase and spaces? ("Never odd or even" does.)
#   - `count_vowels(text)`: how many characters are vowels (a, e, i, o, u
#     or y, in lowercase or uppercase)?
#   - `title_case(text)`: each word starts with an uppercase letter, the
#     rest in lowercase ("the LORD of the rings" gives
#     "The Lord Of The Rings").
#
# Hints
#   1. `replace(text " " "")` removes the spaces, and `reverse` works on
#      texts too.
#   2. `contains("aeiouy" c)` tells whether the character c is a vowel.
#   3. `capitalize("lord")` is "Lord".
#
# Check your work:  rythme exercise check 18-text-processing.ry
#              or:  rythme test 18-text-processing.ry

fn is_palindrome(text) = fail("to do")

fn count_vowels(text) = fail("to do")

fn title_case(text) = fail("to do")

# --- Tests (do not change them) ---

test "palindromes"
  assert_eq(is_palindrome("kayak") true)
  assert_eq(is_palindrome("Never odd or even") true)
  assert_eq(is_palindrome("rythme") false)
end

test "vowels"
  assert_eq(count_vowels("Rythme") 2)
  assert_eq(count_vowels("AEIOU") 5)
  assert_eq(count_vowels("xkcd") 0)
end

test "title case" = assert_eq(title_case("the LORD of the rings") "The Lord Of The Rings")
"#,
            r#"# 练习 18 · 处理文本  ★★☆
#
# 用 `chars` 可以把文本变成它的字符列表，剩下的交给列表函数。`lower`、
# `upper`、`replace`、`split`、`join`、`contains`……在 `rythme help text`
# 中有说明。
#
# 题目
#   - `is_palindrome(text)`：忽略大小写和空格后，文本从两头读起来一样吗？
#     （"上海自来水来自海上" 和 "Never odd or even" 都是。）
#   - `count_vowels(text)`：有多少个字符是英语元音（a、e、i、o、u 或 y，
#     小写或大写）？
#   - `title_case(text)`：每个英语单词以大写字母开头，其余字母小写
#     （"the LORD of the rings" 得到 "The Lord Of The Rings"）。
#
# 提示
#   1. `replace(text " " "")` 去掉空格，`reverse` 也可以用于文本。
#   2. `contains("aeiouy" c)` 判断字符 c 是不是元音。
#   3. `capitalize("lord")` 是 "Lord"。
#
# 检查你的作业：  rythme exercise check 18-text-processing.ry
#           或：  rythme test 18-text-processing.ry

fn is_palindrome(text) = fail("待完成")

fn count_vowels(text) = fail("待完成")

fn title_case(text) = fail("待完成")

# --- 测试（请不要修改）---

test "回文"
  assert_eq(is_palindrome("上海自来水来自海上") true)
  assert_eq(is_palindrome("Never odd or even") true)
  assert_eq(is_palindrome("rythme") false)
end

test "元音"
  assert_eq(count_vowels("Rythme") 2)
  assert_eq(count_vowels("AEIOU") 5)
  assert_eq(count_vowels("xkcd") 0)
end

test "标题格式" = assert_eq(title_case("the LORD of the rings") "The Lord Of The Rings")
"#,
        ),
        ("19-sorting", "19-sorting"),
        (
            r#"# Exercise 19 · Sorting  ★★★
#
# Two classic ways to sort a list, written with recursion (without the
# built-in `sort`).
#
# Statement
#   - `insert(sorted x)`: x placed at its position in a list that is
#     already sorted;
#   - `insertion_sort(list)`: sorts the list by inserting each element, one
#     after the other, into a sorted list that starts empty;
#   - `merge(a b)`: one sorted list from two sorted lists;
#   - `merge_sort(list)`: cuts the list in two halves, sorts each half,
#     and merges them.
#
# Hints
#   1. `insert([] x)` is `[x]`. For `insert([first ..rest] x)`: if
#      x <= first, x goes in front; otherwise first stays first.
#   2. `insertion_sort([x ..rest])` is `insert(insertion_sort(rest) x)`
#      (or use `fold` with `insert`).
#   3. `merge` compares the first elements of the two lists: the smaller one
#      comes first, followed by the merge of what remains.
#   4. `take(list n)` and `drop(list n)` give the two halves, with
#      `n = len(list) // 2`. A list of 0 or 1 element is already sorted.
#
# Check your work:  rythme exercise check 19-sorting.ry
#              or:  rythme test 19-sorting.ry

fn insert(sorted x) = fail("to do")

fn insertion_sort(list) = fail("to do")

fn merge(a b) = fail("to do")

fn merge_sort(list) = fail("to do")

# --- Tests (do not change them) ---

test "insert"
  assert_eq(insert([1 3 5] 4) [1 3 4 5])
  assert_eq(insert([] 2) [2])
  assert_eq(insert([1 2] 9) [1 2 9])
end

test "insertion sort"
  assert_eq(insertion_sort([5 2 9 1 5 6]) [1 2 5 5 6 9])
  assert_eq(insertion_sort([]) [])
end

test "merge"
  assert_eq(merge([1 4 6] [2 3 7]) [1 2 3 4 6 7])
  assert_eq(merge([] [1]) [1])
  assert_eq(merge([1] []) [1])
end

test "merge sort"
  assert_eq(merge_sort([5 2 9 1 5 6]) [1 2 5 5 6 9])
  assert_eq(merge_sort(["pear" "apple" "fig"]) ["apple" "fig" "pear"])
  assert_eq(merge_sort(reverse(1..100)) 1..100)
end
"#,
            r#"# 练习 19 · 排序  ★★★
#
# 两种经典的列表排序方法，用递归来写（不使用内置函数 `sort`）。
#
# 题目
#   - `insert(sorted x)`：把 x 放到一个已经排好序的列表中它应在的位置；
#   - `insertion_sort(list)`：从一个空的有序列表开始，把每个元素一个接一个地
#     插入进去，从而给列表排序；
#   - `merge(a b)`：把两个有序列表合并成一个有序列表；
#   - `merge_sort(list)`：把列表切成两半，分别排序，再把它们合并。
#
# 提示
#   1. `insert([] x)` 是 `[x]`。对 `insert([first ..rest] x)`：如果
#      x <= first，x 放在最前面；否则 first 仍然在最前面。
#   2. `insertion_sort([x ..rest])` 是 `insert(insertion_sort(rest) x)`
#      （或者用 `fold` 和 `insert`）。
#   3. `merge` 比较两个列表的第一个元素：较小的排在前面，后面跟着剩余部分的
#      合并结果。
#   4. `take(list n)` 和 `drop(list n)` 给出两半，其中
#      `n = len(list) // 2`。只有 0 个或 1 个元素的列表已经是有序的。
#
# 检查你的作业：  rythme exercise check 19-sorting.ry
#           或：  rythme test 19-sorting.ry

fn insert(sorted x) = fail("待完成")

fn insertion_sort(list) = fail("待完成")

fn merge(a b) = fail("待完成")

fn merge_sort(list) = fail("待完成")

# --- 测试（请不要修改）---

test "插入"
  assert_eq(insert([1 3 5] 4) [1 3 4 5])
  assert_eq(insert([] 2) [2])
  assert_eq(insert([1 2] 9) [1 2 9])
end

test "插入排序"
  assert_eq(insertion_sort([5 2 9 1 5 6]) [1 2 5 5 6 9])
  assert_eq(insertion_sort([]) [])
end

test "合并"
  assert_eq(merge([1 4 6] [2 3 7]) [1 2 3 4 6 7])
  assert_eq(merge([] [1]) [1])
  assert_eq(merge([1] []) [1])
end

test "归并排序"
  assert_eq(merge_sort([5 2 9 1 5 6]) [1 2 5 5 6 9])
  assert_eq(merge_sort(["pear" "apple" "fig"]) ["apple" "fig" "pear"])
  assert_eq(merge_sort(reverse(1..100)) 1..100)
end
"#,
        ),
        ("20-records", "20-records"),
        (
            r#"# Exercise 20 · Records  ★★☆
#
# A record groups named values: `{name: "Ada" born: 1815}`. `ada.name`
# reads a field. `{..ada born: 1816}` is a new record, a copy of ada with
# another `born`; `ada.born = 1816` gives this new record to the name
# `ada`. A parameter can take a record apart:
# `fn hello({name}) = "Hello, {name}"`.
#
# Statement
#   A person is a record `{name born}`; a point is a record `{x y}`.
#   - `age_in(person year)`: the age of the person at the end of the year;
#   - `label(person)`: a text like "Ada (1815)";
#   - `renamed(person name)`: the same person with another name;
#   - `moved(point dx dy)`: the point moved by dx horizontally and dy
#     vertically;
#   - `distance(a b)`: the distance between two points.
#
# Hints
#   1. `person.born`, or a parameter `{born}`.
#   2. `{..person name: name}`, which can be written `{..person name}`.
#   3. In `moved`, `point.x += dx` changes the name `point` of the function
#      only; its last line gives `point`.
#   4. The distance is the square root of (xb - xa)² + (yb - ya)².
#
# Check your work:  rythme exercise check 20-records.ry
#              or:  rythme test 20-records.ry

fn age_in(person year) = fail("to do")

fn label(person) = fail("to do")

fn renamed(person name) = fail("to do")

fn moved(point dx dy) = fail("to do")

fn distance(a b) = fail("to do")

# --- Tests (do not change them) ---

ada = {name: "Ada" born: 1815}

test "age" = assert_eq(age_in(ada 1852) 37)

test "label" = assert_eq(label(ada) "Ada (1815)")

test "renamed"
  assert_eq(renamed(ada "Augusta") {name: "Augusta" born: 1815})
  assert_eq(ada.name "Ada")
end

test "moved"
  assert_eq(moved({x: 1 y: 2} 3 -1) {x: 4 y: 1})
  assert_eq(moved({x: 0 y: 0} 0 0) {x: 0 y: 0})
end

test "distance"
  assert_eq(distance({x: 0 y: 0} {x: 3 y: 4}) 5)
  assert_eq(distance({x: 1 y: 1} {x: 1 y: 1}) 0)
end
"#,
            r#"# 练习 20 · 记录  ★★☆
#
# 记录把带名字的值放在一起：`{name: "Ada" born: 1815}`。`ada.name` 读取一个
# 字段。`{..ada born: 1816}` 是一个新记录，是 ada 的副本，只是 `born` 不同；
# `ada.born = 1816` 把这个新记录交给名字 `ada`。参数可以拆开一个记录：
# `fn hello({name}) = "你好，{name}"`。
#
# 题目
#   一个人是一个记录 `{name born}`；一个点是一个记录 `{x y}`。
#   - `age_in(person year)`：这个人在该年年底的年龄；
#   - `label(person)`：类似 "Ada (1815)" 的文本；
#   - `renamed(person name)`：同一个人，换了一个名字；
#   - `moved(point dx dy)`：把点水平移动 dx、垂直移动 dy；
#   - `distance(a b)`：两点之间的距离。
#
# 提示
#   1. `person.born`，或者一个参数 `{born}`。
#   2. `{..person name: name}`，也可以写成 `{..person name}`。
#   3. 在 `moved` 里，`point.x += dx` 只改变函数里的名字 `point`；它的最后
#      一行给出 `point`。
#   4. 距离是 (xb - xa)² + (yb - ya)² 的平方根。
#
# 检查你的作业：  rythme exercise check 20-records.ry
#           或：  rythme test 20-records.ry

fn age_in(person year) = fail("待完成")

fn label(person) = fail("待完成")

fn renamed(person name) = fail("待完成")

fn moved(point dx dy) = fail("待完成")

fn distance(a b) = fail("待完成")

# --- 测试（请不要修改）---

ada = {name: "Ada" born: 1815}

test "年龄" = assert_eq(age_in(ada 1852) 37)

test "标签" = assert_eq(label(ada) "Ada (1815)")

test "改名"
  assert_eq(renamed(ada "Augusta") {name: "Augusta" born: 1815})
  assert_eq(ada.name "Ada")
end

test "移动"
  assert_eq(moved({x: 1 y: 2} 3 -1) {x: 4 y: 1})
  assert_eq(moved({x: 0 y: 0} 0 0) {x: 0 y: 0})
end

test "距离"
  assert_eq(distance({x: 0 y: 0} {x: 3 y: 4}) 5)
  assert_eq(distance({x: 1 y: 1} {x: 1 y: 1}) 0)
end
"#,
        ),
        ("21-lists-of-records", "21-lists-of-records"),
        (
            r#"# Exercise 21 · Lists of records  ★★☆
#
# Real data is often a list of records: a class of students, a list of
# orders... `map`, `filter`, `sort_by`, `max_by`, `group_by` and `sum` work
# on them like on any list.
#
# Statement
#   A student is a record `{name score group}` (a score from 0 to 100).
#   - `names_of_passed(students)`: the names of the students whose score is
#     at least 50, in the same order;
#   - `average_score(students)`: the average of the scores;
#   - `best(students)`: the name of the student with the best score;
#   - `ranking(students)`: the names, from the best score to the lowest;
#   - `group_sizes(students)`: a record that gives, for each group, how
#     many students are in it (`{A: 2 B: 1}`).
#
# Hints
#   1. `filter` then `map(fn(s) = s.name)`.
#   2. `max_by(list key)` gives the element whose key is the largest.
#   3. `sort_by(list fn(s) = -s.score)` sorts from the best score.
#   4. `group_by(list key)` gives a record of lists, and
#      `map_values(record f)` applies f to each of its values.
#
# Check your work:  rythme exercise check 21-lists-of-records.ry
#              or:  rythme test 21-lists-of-records.ry

fn names_of_passed(students) = fail("to do")

fn average_score(students) = fail("to do")

fn best(students) = fail("to do")

fn ranking(students) = fail("to do")

fn group_sizes(students) = fail("to do")

# --- Tests (do not change them) ---

classroom = [
  {name: "Ada" score: 92 group: "A"}
  {name: "Alan" score: 45 group: "B"}
  {name: "Grace" score: 78 group: "A"}
  {name: "Edsger" score: 50 group: "B"}
  {name: "Barbara" score: 85 group: "A"}
]

test "passed" = assert_eq(names_of_passed(classroom) ["Ada" "Grace" "Edsger" "Barbara"])

test "average" = assert_eq(average_score(classroom) 70)

test "best" = assert_eq(best(classroom) "Ada")

test "ranking" = assert_eq(ranking(classroom) ["Ada" "Barbara" "Grace" "Edsger" "Alan"])

test "group sizes" = assert_eq(group_sizes(classroom) {A: 3 B: 2})
"#,
            r#"# 练习 21 · 记录的列表  ★★☆
#
# 真实的数据常常是一个记录的列表：一个班的学生、一份订单列表……`map`、
# `filter`、`sort_by`、`max_by`、`group_by` 和 `sum` 对它们的用法和对任何
# 列表一样。
#
# 题目
#   一个学生是一个记录 `{name score group}`（分数从 0 到 100）。
#   - `names_of_passed(students)`：分数至少为 50 的学生的名字，保持原来的
#     顺序；
#   - `average_score(students)`：分数的平均值；
#   - `best(students)`：分数最高的学生的名字；
#   - `ranking(students)`：名字，从最高分到最低分；
#   - `group_sizes(students)`：一个记录，给出每个组有多少个学生
#     （`{A: 2 B: 1}`）。
#
# 提示
#   1. 先 `filter`，再 `map(fn(s) = s.name)`。
#   2. `max_by(list key)` 给出键最大的元素。
#   3. `sort_by(list fn(s) = -s.score)` 从最高分开始排序。
#   4. `group_by(list key)` 给出一个由列表组成的记录，
#      `map_values(record f)` 对它的每个值应用 f。
#
# 检查你的作业：  rythme exercise check 21-lists-of-records.ry
#           或：  rythme test 21-lists-of-records.ry

fn names_of_passed(students) = fail("待完成")

fn average_score(students) = fail("待完成")

fn best(students) = fail("待完成")

fn ranking(students) = fail("待完成")

fn group_sizes(students) = fail("待完成")

# --- 测试（请不要修改）---

classroom = [
  {name: "Ada" score: 92 group: "A"}
  {name: "Alan" score: 45 group: "B"}
  {name: "Grace" score: 78 group: "A"}
  {name: "Edsger" score: 50 group: "B"}
  {name: "Barbara" score: 85 group: "A"}
]

test "及格" = assert_eq(names_of_passed(classroom) ["Ada" "Grace" "Edsger" "Barbara"])

test "平均分" = assert_eq(average_score(classroom) 70)

test "最好的" = assert_eq(best(classroom) "Ada")

test "排名" = assert_eq(ranking(classroom) ["Ada" "Barbara" "Grace" "Edsger" "Alan"])

test "各组人数" = assert_eq(group_sizes(classroom) {A: 3 B: 2})
"#,
        ),
        ("22-own-types", "22-own-types"),
        (
            r#"# Exercise 22 · Your own types  ★★☆
#
# `type` defines a new kind of value, with one constructor for each
# possible form:
#   type Pet = Dog(name) | Cat(name lives) | Fish
# A function can have one definition per constructor:
#   fn sound(Dog(_)) = "woof"
#
# Statement
#   The type `Shape` below has three forms.
#   - `area(shape)`: the area of the shape;
#   - `perimeter(shape)`: the length of its border;
#   - `name_of(shape)`: "circle", "rectangle" or "square";
#   - `total_area(shapes)`: the sum of the areas of a list of shapes.
#
# Hints
#   1. `fn area(Circle(r)) = pi * r * r`, then one definition for each
#      other constructor.
#   2. The perimeter of a circle is 2 × π × r.
#   3. If you forget a constructor, `rythme check` tells you which one
#      (warning W002).
#
# Check your work:  rythme exercise check 22-own-types.ry
#              or:  rythme test 22-own-types.ry

type Shape = Circle(radius) | Rect(width height) | Square(side)

fn area(shape) = fail("to do")

fn perimeter(shape) = fail("to do")

fn name_of(shape) = fail("to do")

fn total_area(shapes) = fail("to do")

# --- Tests (do not change them) ---

test "area"
  assert_eq(area(Rect(2 3)) 6)
  assert_eq(area(Square(4)) 16)
  assert_eq(round(area(Circle(1)) 2) 3.14)
end

test "perimeter"
  assert_eq(perimeter(Rect(2 3)) 10)
  assert_eq(perimeter(Square(4)) 16)
  assert_eq(round(perimeter(Circle(1)) 2) 6.28)
end

test "name" = assert_eq([Circle(1) Rect(1 2) Square(3)] |> map(name_of) ["circle" "rectangle" "square"])

test "total area" = assert_eq(total_area([Rect(2 3) Square(2) Rect(1 1)]) 11)
"#,
            r#"# 练习 22 · 你自己的类型  ★★☆
#
# `type` 定义一种新的值，每种可能的形式都有一个构造器：
#   type Pet = Dog(name) | Cat(name lives) | Fish
# 函数可以为每个构造器写一个定义：
#   fn sound(Dog(_)) = "汪"
#
# 题目
#   下面的类型 `Shape` 有三种形式。
#   - `area(shape)`：图形的面积；
#   - `perimeter(shape)`：它的边界的长度；
#   - `name_of(shape)`："圆形"、"长方形" 或 "正方形"；
#   - `total_area(shapes)`：一个图形列表的面积之和。
#
# 提示
#   1. `fn area(Circle(r)) = pi * r * r`，然后为其他每个构造器各写一个定义。
#   2. 圆的周长是 2 × π × r。
#   3. 如果你漏掉了一个构造器，`rythme check` 会告诉你是哪一个（警告 W002）。
#
# 检查你的作业：  rythme exercise check 22-own-types.ry
#           或：  rythme test 22-own-types.ry

type Shape = Circle(radius) | Rect(width height) | Square(side)

fn area(shape) = fail("待完成")

fn perimeter(shape) = fail("待完成")

fn name_of(shape) = fail("待完成")

fn total_area(shapes) = fail("待完成")

# --- 测试（请不要修改）---

test "面积"
  assert_eq(area(Rect(2 3)) 6)
  assert_eq(area(Square(4)) 16)
  assert_eq(round(area(Circle(1)) 2) 3.14)
end

test "周长"
  assert_eq(perimeter(Rect(2 3)) 10)
  assert_eq(perimeter(Square(4)) 16)
  assert_eq(round(perimeter(Circle(1)) 2) 6.28)
end

test "名字" = assert_eq([Circle(1) Rect(1 2) Square(3)] |> map(name_of) ["圆形" "长方形" "正方形"])

test "总面积" = assert_eq(total_area([Rect(2 3) Square(2) Rect(1 1)]) 11)
"#,
        ),
        ("23-match", "23-match"),
        (
            r#"# Exercise 23 · Choosing with `match`  ★★☆
#
# `match` compares a value with patterns, in order, and gives the result of
# the first one that fits:
#   fn describe(n) = match n
#     0 -> "zero"
#     n if n < 0 -> "negative"
#     _ -> "positive"
#   end
# Patterns can be numbers, texts, constructors, lists (`[]`, `[x]`,
# `[x ..rest]`) or records (`{name}`).
#
# Statement
#   - `next_light(light)`: the light that comes after: Green, then Orange,
#     then Red, then Green again;
#   - `can_go(light)`: true only for Green;
#   - `describe(list)`: "empty" for [], "one: 7" for [7], "two: 1 and 2"
#     for [1 2], and "many, starting with 5" for longer lists;
#   - `greeting(person)`: for a record with a `title` field,
#     "Hello, Dr Hopper"; otherwise, with only `name`, "Hello, Grace".
#
# Hints
#   1. Each of the three lights is one case of the `match`.
#   2. `[a b]` matches lists of exactly two elements, `[first ..]` lists
#      of at least one element: put the most precise patterns first.
#   3. `{title last}` matches records that have at least these fields.
#
# Check your work:  rythme exercise check 23-match.ry
#              or:  rythme test 23-match.ry

type Light = Green | Orange | Red

fn next_light(light) = fail("to do")

fn can_go(light) = fail("to do")

fn describe(list) = fail("to do")

fn greeting(person) = fail("to do")

# --- Tests (do not change them) ---

test "next light"
  assert_eq(next_light(Green) Orange)
  assert_eq(next_light(Orange) Red)
  assert_eq(next_light(Red) Green)
end

test "can go"
  assert_eq(can_go(Green) true)
  assert_eq(can_go(Orange) false)
  assert_eq(can_go(Red) false)
end

test "describe"
  assert_eq(describe([]) "empty")
  assert_eq(describe([7]) "one: 7")
  assert_eq(describe([1 2]) "two: 1 and 2")
  assert_eq(describe([5 6 7]) "many, starting with 5")
end

test "greeting"
  assert_eq(greeting({title: "Dr" last: "Hopper" name: "Grace"}) "Hello, Dr Hopper")
  assert_eq(greeting({name: "Grace"}) "Hello, Grace")
end
"#,
            r#"# 练习 23 · 用 `match` 做选择  ★★☆
#
# `match` 按顺序把一个值和各个模式比较，给出第一个匹配的模式的结果：
#   fn describe(n) = match n
#     0 -> "零"
#     n if n < 0 -> "负数"
#     _ -> "正数"
#   end
# 模式可以是数、文本、构造器、列表（`[]`、`[x]`、`[x ..rest]`）或记录
# （`{name}`）。
#
# 题目
#   - `next_light(light)`：下一个灯：Green 之后是 Orange，然后是 Red，然后
#     又是 Green；
#   - `can_go(light)`：只有 Green 时为 true；
#   - `describe(list)`：对 [] 给出 "空"，对 [7] 给出 "一个：7"，对 [1 2]
#     给出 "两个：1 和 2"，对更长的列表给出 "多个，从 5 开始"；
#   - `greeting(person)`：对有 `title` 字段的记录给出 "你好，Hopper 博士"；
#     否则，只有 `name` 时给出 "你好，Grace"。
#
# 提示
#   1. 三种灯各是 `match` 的一种情况。
#   2. `[a b]` 匹配恰好有两个元素的列表，`[first ..]` 匹配至少有一个元素的
#      列表：把最精确的模式放在前面。
#   3. `{title last}` 匹配至少有这些字段的记录。
#
# 检查你的作业：  rythme exercise check 23-match.ry
#           或：  rythme test 23-match.ry

type Light = Green | Orange | Red

fn next_light(light) = fail("待完成")

fn can_go(light) = fail("待完成")

fn describe(list) = fail("待完成")

fn greeting(person) = fail("待完成")

# --- 测试（请不要修改）---

test "下一个灯"
  assert_eq(next_light(Green) Orange)
  assert_eq(next_light(Orange) Red)
  assert_eq(next_light(Red) Green)
end

test "可以通行"
  assert_eq(can_go(Green) true)
  assert_eq(can_go(Orange) false)
  assert_eq(can_go(Red) false)
end

test "描述"
  assert_eq(describe([]) "空")
  assert_eq(describe([7]) "一个：7")
  assert_eq(describe([1 2]) "两个：1 和 2")
  assert_eq(describe([5 6 7]) "多个，从 5 开始")
end

test "问候"
  assert_eq(greeting({title: "博士" last: "Hopper" name: "Grace"}) "你好，Hopper 博士")
  assert_eq(greeting({name: "Grace"}) "你好，Grace")
end
"#,
        ),
        ("24-trees", "24-trees"),
        (
            r#"# Exercise 24 · Trees  ★★★
#
# A type can contain itself. A binary tree is either empty (`Leaf`), or a
# node with a value and two smaller trees, on its left and on its right.
# Functions on trees follow the shape of the type: one case for `Leaf`, one
# for `Node`, which calls itself on both sides.
#
# Statement
#   - `size(tree)`: how many values the tree holds;
#   - `total(tree)`: the sum of its values;
#   - `depth(tree)`: the number of levels (0 for a Leaf);
#   - `insert(tree x)`: a search tree is a tree where the values on the
#     left of a node are smaller than its value, and the others on the
#     right; give the search tree with x added (a new Node in place of a
#     Leaf);
#   - `to_list(tree)`: the values, from left to right.
#
# Hints
#   1. `fn size(Leaf) = 0` and `fn size(Node(left _ right)) = ...`.
#   2. `max(a b)` gives the larger of two numbers.
#   3. `insert` gives a new tree: `Node(insert(left x) value right)`
#      when x goes to the left.
#   4. `to_list` of a node is: the list of the left, then the value, then
#      the list of the right (`+` joins lists).
#
# Check your work:  rythme exercise check 24-trees.ry
#              or:  rythme test 24-trees.ry

type Tree = Leaf | Node(left value right)

fn size(tree) = fail("to do")

fn total(tree) = fail("to do")

fn depth(tree) = fail("to do")

fn insert(tree x) = fail("to do")

fn to_list(tree) = fail("to do")

# --- Tests (do not change them) ---

#       5
#      / \
#     3   8
#    /
#   1
small = Node(Node(Node(Leaf 1 Leaf) 3 Leaf) 5 Node(Leaf 8 Leaf))

test "size"
  assert_eq(size(Leaf) 0)
  assert_eq(size(small) 4)
end

test "total" = assert_eq(total(small) 17)

test "depth"
  assert_eq(depth(Leaf) 0)
  assert_eq(depth(small) 3)
end

test "insert"
  assert_eq(insert(Leaf 4) Node(Leaf 4 Leaf))
  assert_eq(insert(Node(Leaf 4 Leaf) 2) Node(Node(Leaf 2 Leaf) 4 Leaf))
end

test "to list" = assert_eq(to_list(small) [1 3 5 8])

test "sorting with a tree" = assert_eq([7 2 9 4 1] |> fold(Leaf insert) |> to_list [1 2 4 7 9])
"#,
            r#"# 练习 24 · 树  ★★★
#
# 一个类型可以包含它自己。二叉树要么是空的（`Leaf`），要么是一个节点，带有
# 一个值和左右两棵更小的树。处理树的函数遵循类型的形状：`Leaf` 一种情况，
# `Node` 一种情况，后者在两边调用自己。
#
# 题目
#   - `size(tree)`：树中有多少个值；
#   - `total(tree)`：它的值之和；
#   - `depth(tree)`：层数（Leaf 为 0）；
#   - `insert(tree x)`：搜索树是这样一种树：节点左边的值都比它的值小，其余的
#     在右边；给出加入 x 之后的搜索树（用一个新的 Node 代替一个 Leaf）；
#   - `to_list(tree)`：从左到右的所有值。
#
# 提示
#   1. `fn size(Leaf) = 0` 和 `fn size(Node(left _ right)) = ...`。
#   2. `max(a b)` 给出两个数中较大的那个。
#   3. `insert` 给出一棵新树：当 x 往左走时，是
#      `Node(insert(left x) value right)`。
#   4. 一个节点的 `to_list` 是：左边的列表，然后是值，然后是右边的列表
#      （`+` 连接列表）。
#
# 检查你的作业：  rythme exercise check 24-trees.ry
#           或：  rythme test 24-trees.ry

type Tree = Leaf | Node(left value right)

fn size(tree) = fail("待完成")

fn total(tree) = fail("待完成")

fn depth(tree) = fail("待完成")

fn insert(tree x) = fail("待完成")

fn to_list(tree) = fail("待完成")

# --- 测试（请不要修改）---

#       5
#      / \
#     3   8
#    /
#   1
small = Node(Node(Node(Leaf 1 Leaf) 3 Leaf) 5 Node(Leaf 8 Leaf))

test "大小"
  assert_eq(size(Leaf) 0)
  assert_eq(size(small) 4)
end

test "总和" = assert_eq(total(small) 17)

test "深度"
  assert_eq(depth(Leaf) 0)
  assert_eq(depth(small) 3)
end

test "插入"
  assert_eq(insert(Leaf 4) Node(Leaf 4 Leaf))
  assert_eq(insert(Node(Leaf 4 Leaf) 2) Node(Node(Leaf 2 Leaf) 4 Leaf))
end

test "变成列表" = assert_eq(to_list(small) [1 3 5 8])

test "用树排序" = assert_eq([7 2 9 4 1] |> fold(Leaf insert) |> to_list [1 2 4 7 9])
"#,
        ),
        ("25-expressions", "25-expressions"),
        (
            r#"# Exercise 25 · A small calculator  ★★★
#
# A calculation like (1 + 2) × 3 is a tree: the multiplication has two
# parts, the addition and 3. With a type, a program can hold calculations,
# compute them and show them.
#
# Statement
#   - `evaluate(expr)`: the value of the calculation;
#   - `show(expr)`: the calculation as a text, with parentheses around every
#     addition and multiplication: "((1 + 2) * 3)", and a negation written
#     "-x" ("-4", "-(1 + 2)");
#   - `count_numbers(expr)`: how many numbers the calculation contains;
#   - `simplify(expr)`: the same calculation, where `Add(e Num(0))`,
#     `Mul(e Num(1))` (and the same with the number on the left) are
#     replaced by e, at every level.
#
# Hints
#   1. One case per constructor: `fn evaluate(Num(n)) = n`,
#      `fn evaluate(Add(a b)) = evaluate(a) + evaluate(b)`...
#   2. `show(Neg(e))` is "-" followed by `show(e)`.
#   3. In `simplify`, first simplify both parts, then look at the result
#      with a `match`.
#
# Check your work:  rythme exercise check 25-expressions.ry
#              or:  rythme test 25-expressions.ry

type Expr = Num(value) | Add(left right) | Mul(left right) | Neg(inner)

fn evaluate(expr) = fail("to do")

fn show(expr) = fail("to do")

fn count_numbers(expr) = fail("to do")

fn simplify(expr) = fail("to do")

# --- Tests (do not change them) ---

calculation = Mul(Add(Num(1) Num(2)) Num(3))

test "evaluate"
  assert_eq(evaluate(Num(4)) 4)
  assert_eq(evaluate(calculation) 9)
  assert_eq(evaluate(Neg(calculation)) -9)
end

test "show"
  assert_eq(show(calculation) "((1 + 2) * 3)")
  assert_eq(show(Neg(Num(4))) "-4")
  assert_eq(show(Neg(Add(Num(1) Num(2)))) "-(1 + 2)")
end

test "count numbers" = assert_eq(count_numbers(Add(calculation Neg(Num(5)))) 4)

test "simplify"
  assert_eq(simplify(Add(Num(7) Num(0))) Num(7))
  assert_eq(simplify(Mul(Num(1) Add(Num(0) Num(2)))) Num(2))
  assert_eq(simplify(calculation) calculation)
  assert_eq(simplify(Neg(Mul(Num(3) Num(1)))) Neg(Num(3)))
end
"#,
            r#"# 练习 25 · 一个小计算器  ★★★
#
# 像 (1 + 2) × 3 这样的算式是一棵树：乘法有两个部分，加法和 3。有了类型，
# 程序就可以保存算式、计算它们并显示它们。
#
# 题目
#   - `evaluate(expr)`：算式的值；
#   - `show(expr)`：算式的文本，每个加法和乘法外面都加上括号：
#     "((1 + 2) * 3)"，取负写成 "-x"（"-4"、"-(1 + 2)"）；
#   - `count_numbers(expr)`：算式中有多少个数；
#   - `simplify(expr)`：同一个算式，其中 `Add(e Num(0))`、`Mul(e Num(1))`
#     （以及数在左边的同样情况）在每一层都被替换成 e。
#
# 提示
#   1. 每个构造器一种情况：`fn evaluate(Num(n)) = n`，
#      `fn evaluate(Add(a b)) = evaluate(a) + evaluate(b)`……
#   2. `show(Neg(e))` 是 "-" 后面跟着 `show(e)`。
#   3. 在 `simplify` 中，先化简两个部分，再用 `match` 查看结果。
#
# 检查你的作业：  rythme exercise check 25-expressions.ry
#           或：  rythme test 25-expressions.ry

type Expr = Num(value) | Add(left right) | Mul(left right) | Neg(inner)

fn evaluate(expr) = fail("待完成")

fn show(expr) = fail("待完成")

fn count_numbers(expr) = fail("待完成")

fn simplify(expr) = fail("待完成")

# --- 测试（请不要修改）---

calculation = Mul(Add(Num(1) Num(2)) Num(3))

test "求值"
  assert_eq(evaluate(Num(4)) 4)
  assert_eq(evaluate(calculation) 9)
  assert_eq(evaluate(Neg(calculation)) -9)
end

test "显示"
  assert_eq(show(calculation) "((1 + 2) * 3)")
  assert_eq(show(Neg(Num(4))) "-4")
  assert_eq(show(Neg(Add(Num(1) Num(2)))) "-(1 + 2)")
end

test "数的个数" = assert_eq(count_numbers(Add(calculation Neg(Num(5)))) 4)

test "化简"
  assert_eq(simplify(Add(Num(7) Num(0))) Num(7))
  assert_eq(simplify(Mul(Num(1) Add(Num(0) Num(2)))) Num(2))
  assert_eq(simplify(calculation) calculation)
  assert_eq(simplify(Neg(Mul(Num(3) Num(1)))) Neg(Num(3)))
end
"#,
        ),
        ("26-option", "26-option"),
        (
            r#"# Exercise 26 · A value that may be missing: Option  ★★☆
#
# Rythme has no `null`. A function that may find nothing returns an Option:
# `Some(value)` when there is a value, `None` otherwise. `match` handles
# both cases, and `unwrap_or(option default)` gives the value or a default.
#   fn first_of([]) = None
#   fn first_of([x ..]) = Some(x)
#
# Statement
#   - `safe_divide(a b)`: `Some(a / b)`, or `None` when b is 0;
#   - `find_age(people name)`: the age of the person with this name, as an
#     Option (people is a list of records `{name age}`);
#   - `age_or_unknown(people name)`: a text, "36" for a known person and
#     "unknown" otherwise;
#   - `first_long_word(words)`: the first word with more than 5
#     characters, as an Option;
#   - `add_options(a b)`: `Some(x + y)` when a is `Some(x)` and b is
#     `Some(y)`, `None` otherwise.
#
# Hints
#   1. `find(list f)` gives the first element for which f is true, as an
#      Option; `map(option f)` applies f to the value inside, if any.
#   2. `match find_age(people name)` with the cases `Some(age)` and `None`.
#   3. `match [a b]` with a case `[Some(x) Some(y)]` and a case `_`.
#
# Check your work:  rythme exercise check 26-option.ry
#              or:  rythme test 26-option.ry

fn safe_divide(a b) = fail("to do")

fn find_age(people name) = fail("to do")

fn age_or_unknown(people name) = fail("to do")

fn first_long_word(words) = fail("to do")

fn add_options(a b) = fail("to do")

# --- Tests (do not change them) ---

people = [{name: "Ada" age: 36} {name: "Alan" age: 41}]

test "safe divide"
  assert_eq(safe_divide(10 4) Some(2.5))
  assert_eq(safe_divide(1 0) None)
end

test "find age"
  assert_eq(find_age(people "Alan") Some(41))
  assert_eq(find_age(people "Grace") None)
end

test "age or unknown"
  assert_eq(age_or_unknown(people "Ada") "36")
  assert_eq(age_or_unknown(people "Grace") "unknown")
end

test "first long word"
  assert_eq(first_long_word(["a" "functional" "language"]) Some("functional"))
  assert_eq(first_long_word(["short" "words"]) None)
end

test "add options"
  assert_eq(add_options(Some(2) Some(3)) Some(5))
  assert_eq(add_options(Some(2) None) None)
  assert_eq(add_options(None None) None)
end
"#,
            r#"# 练习 26 · 可能缺失的值：Option  ★★☆
#
# Rythme 没有 `null`。一个可能什么也找不到的函数返回一个 Option：有值时是
# `Some(value)`，否则是 `None`。`match` 处理这两种情况，
# `unwrap_or(option default)` 给出值或者一个默认值。
#   fn first_of([]) = None
#   fn first_of([x ..]) = Some(x)
#
# 题目
#   - `safe_divide(a b)`：`Some(a / b)`，当 b 为 0 时是 `None`；
#   - `find_age(people name)`：叫这个名字的人的年龄，作为 Option（people 是
#     由记录 `{name age}` 组成的列表）；
#   - `age_or_unknown(people name)`：一个文本，已知的人给出 "36"，否则给出
#     "未知"；
#   - `first_long_word(words)`：第一个超过 5 个字符的词，作为 Option；
#   - `add_options(a b)`：当 a 是 `Some(x)` 且 b 是 `Some(y)` 时给出
#     `Some(x + y)`，否则给出 `None`。
#
# 提示
#   1. `find(list f)` 给出第一个让 f 为 true 的元素，作为 Option；
#      `map(option f)` 对里面的值（如果有）应用 f。
#   2. `match find_age(people name)`，情况是 `Some(age)` 和 `None`。
#   3. `match [a b]`，一种情况是 `[Some(x) Some(y)]`，另一种是 `_`。
#
# 检查你的作业：  rythme exercise check 26-option.ry
#           或：  rythme test 26-option.ry

fn safe_divide(a b) = fail("待完成")

fn find_age(people name) = fail("待完成")

fn age_or_unknown(people name) = fail("待完成")

fn first_long_word(words) = fail("待完成")

fn add_options(a b) = fail("待完成")

# --- 测试（请不要修改）---

people = [{name: "Ada" age: 36} {name: "Alan" age: 41}]

test "安全除法"
  assert_eq(safe_divide(10 4) Some(2.5))
  assert_eq(safe_divide(1 0) None)
end

test "查找年龄"
  assert_eq(find_age(people "Alan") Some(41))
  assert_eq(find_age(people "Grace") None)
end

test "年龄或未知"
  assert_eq(age_or_unknown(people "Ada") "36")
  assert_eq(age_or_unknown(people "Grace") "未知")
end

test "第一个长词"
  assert_eq(first_long_word(["a" "functional" "language"]) Some("functional"))
  assert_eq(first_long_word(["short" "words"]) None)
end

test "两个 Option 相加"
  assert_eq(add_options(Some(2) Some(3)) Some(5))
  assert_eq(add_options(Some(2) None) None)
  assert_eq(add_options(None None) None)
end
"#,
        ),
        ("27-result", "27-result"),
        (
            r#"# Exercise 27 · An operation that may fail: Result  ★★☆
#
# Rythme has no exceptions. A function that may fail returns a Result:
# `Ok(value)` when it worked, `Err(message)` otherwise. The caller must
# look at both cases: no error can be forgotten.
#   parse_int("42")       # Ok(42)
#   parse_int("forty")    # Err("\"forty\" is not a whole number")
#
# Statement
#   - `checked_divide(a b)`: `Ok(a / b)`, or `Err("division by zero")`;
#   - `parse_age(text)`: the age written in the text, as a Result:
#     `Err("not a number")` if the text is not a whole number,
#     `Err("an age cannot be negative")` below 0,
#     `Err("too old")` above 150, and `Ok(age)` otherwise;
#   - `describe(result)`: "ok: 42" for `Ok(42)` and "error: too old" for
#     `Err("too old")`;
#   - `check_code(code)`: `Ok(code)` if it has at least 8
#     characters and contains a digit; otherwise an Err with the first
#     problem found: "too short" or "no digit".
#
# Hints
#   1. `match parse_int(text)` with the cases `Err(_)`, `Ok(n) if n < 0`,
#      `Ok(n) if n > 150` and `Ok(n)`.
#   2. `any(chars(code) is_digit)` tells whether there is a digit.
#
# Check your work:  rythme exercise check 27-result.ry
#              or:  rythme test 27-result.ry

fn checked_divide(a b) = fail("to do")

fn parse_age(text) = fail("to do")

fn describe(result) = fail("to do")

fn check_code(code) = fail("to do")

# --- Tests (do not change them) ---

test "checked divide"
  assert_eq(checked_divide(9 3) Ok(3))
  assert_eq(checked_divide(1 0) Err("division by zero"))
end

test "parse age"
  assert_eq(parse_age("36") Ok(36))
  assert_eq(parse_age(" 7 ") Ok(7))
  assert_eq(parse_age("seven") Err("not a number"))
  assert_eq(parse_age("-1") Err("an age cannot be negative"))
  assert_eq(parse_age("200") Err("too old"))
end

test "describe"
  assert_eq(describe(Ok(42)) "ok: 42")
  assert_eq(describe(Err("too old")) "error: too old")
  assert_eq(describe(parse_age("-5")) "error: an age cannot be negative")
end

test "check code"
  assert_eq(check_code("rythme2024") Ok("rythme2024"))
  assert_eq(check_code("abc1") Err("too short"))
  assert_eq(check_code("functional") Err("no digit"))
end
"#,
            r#"# 练习 27 · 可能失败的操作：Result  ★★☆
#
# Rythme 没有异常。一个可能失败的函数返回一个 Result：成功时是
# `Ok(value)`，否则是 `Err(message)`。调用者必须查看两种情况：任何错误都不会
# 被遗忘。
#   parse_int("42")       # Ok(42)
#   parse_int("四十")     # Err("\"四十\" is not a whole number")
#
# 题目
#   - `checked_divide(a b)`：`Ok(a / b)`，或者 `Err("除以零")`；
#   - `parse_age(text)`：文本中写的年龄，作为 Result：如果文本不是整数，给出
#     `Err("不是数字")`；小于 0 给出 `Err("年龄不能是负数")`；大于 150 给出
#     `Err("年龄太大")`；否则给出 `Ok(age)`；
#   - `describe(result)`：对 `Ok(42)` 给出 "成功：42"，对 `Err("年龄太大")`
#     给出 "错误：年龄太大"；
#   - `check_code(code)`：如果它至少有 8 个字符并且包含一个数字，给出
#     `Ok(code)`；否则给出一个 Err，带上发现的第一个问题："太短" 或
#     "没有数字"。
#
# 提示
#   1. `match parse_int(text)`，情况是 `Err(_)`、`Ok(n) if n < 0`、
#      `Ok(n) if n > 150` 和 `Ok(n)`。
#   2. `any(chars(code) is_digit)` 判断是否有数字。
#
# 检查你的作业：  rythme exercise check 27-result.ry
#           或：  rythme test 27-result.ry

fn checked_divide(a b) = fail("待完成")

fn parse_age(text) = fail("待完成")

fn describe(result) = fail("待完成")

fn check_code(code) = fail("待完成")

# --- 测试（请不要修改）---

test "检查过的除法"
  assert_eq(checked_divide(9 3) Ok(3))
  assert_eq(checked_divide(1 0) Err("除以零"))
end

test "读取年龄"
  assert_eq(parse_age("36") Ok(36))
  assert_eq(parse_age(" 7 ") Ok(7))
  assert_eq(parse_age("七") Err("不是数字"))
  assert_eq(parse_age("-1") Err("年龄不能是负数"))
  assert_eq(parse_age("200") Err("年龄太大"))
end

test "描述"
  assert_eq(describe(Ok(42)) "成功：42")
  assert_eq(describe(Err("年龄太大")) "错误：年龄太大")
  assert_eq(describe(parse_age("-5")) "错误：年龄不能是负数")
end

test "检查代码"
  assert_eq(check_code("rythme2024") Ok("rythme2024"))
  assert_eq(check_code("abc1") Err("太短"))
  assert_eq(check_code("functional") Err("没有数字"))
end
"#,
        ),
        ("28-question-mark", "28-question-mark"),
        (
            r#"# Exercise 28 · Passing errors on with `?`  ★★★
#
# Writing a `match` after each step that may fail is long. `?` after a
# Result (or an Option) takes the value out of `Ok(...)` (or `Some(...)`),
# or stops the function at once and returns the `Err(...)` (or `None`):
#   fn double_text(t)
#     n = parse_int(t)?          # stops here if t is not a number
#     Ok(n * 2)
#   end
#
# Statement
#   - `add_texts(a b)`: the sum of the two numbers written in a and b,
#     as `Ok(sum)`, or the error of `parse_int`;
#   - `parse_point(text)`: for "3,4", `Ok({x: 3 y: 4})`; the error
#     `Err("expected x,y")` if the text does not have exactly two parts
#     separated by a comma, or the error of `parse_int` for a part that is
#     not a number;
#   - `sum_of_texts(texts)`: the sum of the numbers written in a list of
#     texts, or the first error;
#   - `ratio_of_texts(a b)`: a / b for two numbers written in texts, or the
#     first error, with `Err("division by zero")` when b is 0.
#
# Hints
#   1. `Ok(parse_int(a)? + parse_int(b)?)`
#   2. `match split(text ",")` with the cases `[x y]` and `_`.
#   3. For a list, use recursion: `sum_of_texts([])` is `Ok(0)`; for
#      `[t ..rest]`, take the number of t and the sum of rest, both with
#      `?`.
#   4. `?` can be used on any function that gives a Result, your own ones
#      too.
#
# Check your work:  rythme exercise check 28-question-mark.ry
#              or:  rythme test 28-question-mark.ry

fn add_texts(a b) = fail("to do")

fn parse_point(text) = fail("to do")

fn sum_of_texts(texts) = fail("to do")

fn ratio_of_texts(a b) = fail("to do")

# --- Tests (do not change them) ---

test "add texts"
  assert_eq(add_texts("2" "40") Ok(42))
  assert(is_err(add_texts("2" "forty")) "forty is not a number")
end

test "parse point"
  assert_eq(parse_point("3,4") Ok({x: 3 y: 4}))
  assert_eq(parse_point("3") Err("expected x,y"))
  assert_eq(parse_point("1,2,3") Err("expected x,y"))
  assert(is_err(parse_point("3,four")) "four is not a number")
end

test "sum of texts"
  assert_eq(sum_of_texts(["1" "2" "3"]) Ok(6))
  assert_eq(sum_of_texts([]) Ok(0))
  assert_eq(sum_of_texts(["1" "x" "y"]) parse_int("x"))
end

test "ratio of texts"
  assert_eq(ratio_of_texts("9" "2") Ok(4.5))
  assert_eq(ratio_of_texts("9" "0") Err("division by zero"))
  assert(is_err(ratio_of_texts("nine" "0")) "nine is not a number")
end
"#,
            r#"# 练习 28 · 用 `?` 传递错误  ★★★
#
# 在每个可能失败的步骤之后都写一个 `match` 太长了。写在 Result（或 Option）
# 后面的 `?` 会取出 `Ok(...)`（或 `Some(...)`）里的值，或者立刻停止函数并
# 返回这个 `Err(...)`（或 `None`）：
#   fn double_text(t)
#     n = parse_int(t)?          # 如果 t 不是数字，就在这里停止
#     Ok(n * 2)
#   end
#
# 题目
#   - `add_texts(a b)`：写在 a 和 b 中的两个数之和，作为 `Ok(sum)`，或者
#     `parse_int` 的错误；
#   - `parse_point(text)`：对 "3,4" 给出 `Ok({x: 3 y: 4})`；如果文本不是
#     恰好由一个逗号分成两部分，给出错误 `Err("应为 x,y")`；如果某部分不是
#     数字，给出 `parse_int` 的错误；
#   - `sum_of_texts(texts)`：写在一个文本列表中的数之和，或者第一个错误；
#   - `ratio_of_texts(a b)`：写在文本中的两个数的 a / b，或者第一个错误，当
#     b 为 0 时给出 `Err("除以零")`。
#
# 提示
#   1. `Ok(parse_int(a)? + parse_int(b)?)`
#   2. `match split(text ",")`，情况是 `[x y]` 和 `_`。
#   3. 对列表使用递归：`sum_of_texts([])` 是 `Ok(0)`；对 `[t ..rest]`，取 t
#      的数和 rest 的和，两者都用 `?`。
#   4. `?` 可以用于任何返回 Result 的函数，包括你自己写的函数。
#
# 检查你的作业：  rythme exercise check 28-question-mark.ry
#           或：  rythme test 28-question-mark.ry

fn add_texts(a b) = fail("待完成")

fn parse_point(text) = fail("待完成")

fn sum_of_texts(texts) = fail("待完成")

fn ratio_of_texts(a b) = fail("待完成")

# --- 测试（请不要修改）---

test "文本相加"
  assert_eq(add_texts("2" "40") Ok(42))
  assert(is_err(add_texts("2" "四十")) "四十不是数字")
end

test "读取点"
  assert_eq(parse_point("3,4") Ok({x: 3 y: 4}))
  assert_eq(parse_point("3") Err("应为 x,y"))
  assert_eq(parse_point("1,2,3") Err("应为 x,y"))
  assert(is_err(parse_point("3,四")) "四不是数字")
end

test "文本之和"
  assert_eq(sum_of_texts(["1" "2" "3"]) Ok(6))
  assert_eq(sum_of_texts([]) Ok(0))
  assert_eq(sum_of_texts(["1" "x" "y"]) parse_int("x"))
end

test "文本之比"
  assert_eq(ratio_of_texts("9" "2") Ok(4.5))
  assert_eq(ratio_of_texts("9" "0") Err("除以零"))
  assert(is_err(ratio_of_texts("九" "0")) "九不是数字")
end
"#,
        ),
        ("29-word-counts", "29-word-counts"),
        (
            r#"# Exercise 29 · A small project: counting words  ★★★
#
# Everything together: texts, lists, records, pipelines and Options, for a
# program that analyses a text.
#
# Statement
#   - `words_of(text)`: the words of the text, in lowercase, without the
#     punctuation `.`, `,`, `!` and `?`;
#   - `frequencies(text)`: a list of `[word count]` pairs, from the most
#     frequent word to the least frequent, and in alphabetical order for
#     words that appear the same number of times;
#   - `most_frequent(text)`: the most frequent word, as an Option (`None`
#     for a text without words);
#   - `report(text n)`: the n most frequent words, one per line, each as
#     "word: count".
#
# Hints
#   1. `replace` four times (or `fold` over the list ["." "," "!" "?"]),
#      then `lower` and `split`.
#   2. `group_by(words fn(w) = w)` gives a record `{word: [word word]}`,
#      and `entries(record)` the list of its `[name value]` pairs.
#   3. `sort_by` is stable: sort by word first, then by count (the largest
#      first, with `fn([_ n]) = -n`).
#   4. `first(list)` gives an Option, and `map(option f)` changes the value
#      inside.
#   5. `join(lines "\n")` puts each element on its own line.
#
# Check your work:  rythme exercise check 29-word-counts.ry
#              or:  rythme test 29-word-counts.ry

fn words_of(text) = fail("to do")

fn frequencies(text) = fail("to do")

fn most_frequent(text) = fail("to do")

fn report(text n) = fail("to do")

# --- Tests (do not change them) ---

poem = "The cat sat. The dog sat! Did the cat see the dog?"

test "words" = assert_eq(words_of("Hello, World! Hello?") ["hello" "world" "hello"])

test "frequencies"
  assert_eq(frequencies("b a b c a b") [["b" 3] ["a" 2] ["c" 1]])
  assert_eq(frequencies(poem) |> take(3) [["the" 4] ["cat" 2] ["dog" 2]])
end

test "most frequent"
  assert_eq(most_frequent(poem) Some("the"))
  assert_eq(most_frequent(" ... ") None)
end

test "report" = assert_eq(report(poem 3) "the: 4\ncat: 2\ndog: 2")
"#,
            r#"# 练习 29 · 一个小项目：统计单词  ★★★
#
# 把学过的都用上：文本、列表、记录、管道和 Option，写一个分析文本的程序。
# 这里的文本是英语，单词之间用空格分开。
#
# 题目
#   - `words_of(text)`：文本中的单词，小写，去掉标点 `.`、`,`、`!` 和 `?`；
#   - `frequencies(text)`：由 `[word count]` 对组成的列表，从出现最多的单词
#     到出现最少的单词，出现次数相同的单词按字母顺序排列；
#   - `most_frequent(text)`：出现最多的单词，作为 Option（没有单词的文本给出
#     `None`）；
#   - `report(text n)`：出现最多的 n 个单词，每行一个，每个写成
#     "word: count"。
#
# 提示
#   1. 用四次 `replace`（或者对列表 ["." "," "!" "?"] 用 `fold`），然后
#      `lower` 和 `split`。
#   2. `group_by(words fn(w) = w)` 给出一个记录 `{word: [word word]}`，
#      `entries(record)` 给出它的 `[name value]` 对的列表。
#   3. `sort_by` 是稳定的：先按单词排序，再按次数排序（大的在前，用
#      `fn([_ n]) = -n`）。
#   4. `first(list)` 给出一个 Option，`map(option f)` 改变里面的值。
#   5. `join(lines "\n")` 把每个元素放在单独的一行。
#
# 检查你的作业：  rythme exercise check 29-word-counts.ry
#           或：  rythme test 29-word-counts.ry

fn words_of(text) = fail("待完成")

fn frequencies(text) = fail("待完成")

fn most_frequent(text) = fail("待完成")

fn report(text n) = fail("待完成")

# --- 测试（请不要修改）---

poem = "The cat sat. The dog sat! Did the cat see the dog?"

test "单词" = assert_eq(words_of("Hello, World! Hello?") ["hello" "world" "hello"])

test "频率"
  assert_eq(frequencies("b a b c a b") [["b" 3] ["a" 2] ["c" 1]])
  assert_eq(frequencies(poem) |> take(3) [["the" 4] ["cat" 2] ["dog" 2]])
end

test "最常见的单词"
  assert_eq(most_frequent(poem) Some("the"))
  assert_eq(most_frequent(" ... ") None)
end

test "报告" = assert_eq(report(poem 3) "the: 4\ncat: 2\ndog: 2")
"#,
        ),
        ("30-testing", "30-testing"),
        (
            r#"# Exercise 30 · Tests find bugs  ★★★
#
# A test checks one piece of code: `test "name" = assert_eq(actual
# expected)`. When it fails, `rythme test` shows the two values: the bug is
# somewhere between them.
#
# Statement
#   The functions below are already written, but each one has a bug.
#   1. Run the tests and read what fails.
#   2. Fix the functions (not the tests!) until every test passes.
#   3. Then write a test of your own for `clamp`, at the end of the file:
#      what should `clamp(5 5 5)` give?
#
#   - `clamp(x low high)`: x brought back between low and high;
#   - `median(list)`: the middle value of the sorted list, or the average of
#     the two middle values when the list has an even length;
#   - `count_words(text)`: how many words the text has.
#
# Hints
#   1. Read the `got:` and `expected:` lines of the first failure, and
#      compute by hand what the function does with these arguments.
#   2. `debug(value)` shows a value while the program runs, and gives it
#      back unchanged: `debug(sorted)`.
#   3. What does `split` without a separator do with several spaces?
#
# Check your work:  rythme exercise check 30-testing.ry
#              or:  rythme test 30-testing.ry

fn clamp(x low high) = max(high min(x low))

fn median(list)
  middle = len(list) // 2
  if is_even(len(list)) then (list[middle - 1] + list[middle]) / 2 else list[middle]
end

fn count_words(text) = len(split(text " "))

# --- Tests (do not change them) ---

test "clamp"
  assert_eq(clamp(15 0 10) 10)
  assert_eq(clamp(-5 0 10) 0)
  assert_eq(clamp(5 0 10) 5)
end

test "median of an odd number of values"
  assert_eq(median([1 2 3]) 2)
  assert_eq(median([3 1 2]) 2)
end

test "median of an even number of values" = assert_eq(median([4 1 3 2]) 2.5)

test "count words"
  assert_eq(count_words("one two three") 3)
  assert_eq(count_words("  one   two ") 2)
end

# Your test:
"#,
            r#"# 练习 30 · 测试能发现错误  ★★★
#
# 一个测试检查一段代码：`test "名字" = assert_eq(实际值 期望值)`。当它失败
# 时，`rythme test` 会显示这两个值：错误就在它们之间的某个地方。
#
# 题目
#   下面的函数已经写好了，但每个都有一个错误。
#   1. 运行测试，读一读哪里失败了。
#   2. 修正这些函数（不是测试！），直到每个测试都通过。
#   3. 然后在文件末尾为 `clamp` 写一个你自己的测试：`clamp(5 5 5)` 应该
#      给出什么？
#
#   - `clamp(x low high)`：把 x 限制在 low 和 high 之间；
#   - `median(list)`：排好序的列表中间的值，当列表长度是偶数时，取中间两个值
#     的平均值；
#   - `count_words(text)`：文本有多少个单词。
#
# 提示
#   1. 读一读第一个失败中的 `实际：` 和 `期望：` 两行，然后用手算一算函数对
#      这些参数做了什么。
#   2. `debug(value)` 在程序运行时显示一个值，并原样返回它：`debug(sorted)`。
#   3. 不带分隔符的 `split` 对多个空格会怎么做？
#
# 检查你的作业：  rythme exercise check 30-testing.ry
#           或：  rythme test 30-testing.ry

fn clamp(x low high) = max(high min(x low))

fn median(list)
  middle = len(list) // 2
  if is_even(len(list)) then (list[middle - 1] + list[middle]) / 2 else list[middle]
end

fn count_words(text) = len(split(text " "))

# --- 测试（请不要修改）---

test "限制范围"
  assert_eq(clamp(15 0 10) 10)
  assert_eq(clamp(-5 0 10) 0)
  assert_eq(clamp(5 0 10) 5)
end

test "奇数个值的中位数"
  assert_eq(median([1 2 3]) 2)
  assert_eq(median([3 1 2]) 2)
end

test "偶数个值的中位数" = assert_eq(median([4 1 3 2]) 2.5)

test "统计单词"
  assert_eq(count_words("one two three") 3)
  assert_eq(count_words("  one   two ") 2)
end

# 你的测试：
"#,
        ),
        // ----- CSV and seeded random (crates/rythme-vm/src/builtins/csv.rs, crates/rythme-vm/src/builtins.rs, src/main.rs, crates/rythme-vm/src/help.rs)
        // crates/rythme-vm/src/builtins/csv.rs
        ("line {line}, column {column}: the quote that starts this field is never closed (a quote inside a field is written twice: \"\")", "第 {line} 行，第 {column} 列：开始这个字段的引号从未闭合（字段里的引号要写两次：\"\"）"),
        ("line {line}, column {column}: a quote in the middle of a field: put the whole field between quotes, and write each quote inside it twice (\"5\"\" screen\")", "第 {line} 行，第 {column} 列：字段中间有一个引号：把整个字段放在引号里，并把其中的每个引号写两次（\"5\"\" screen\"）"),
        ("line {line}, column {column}: after the quote that closes a field comes {sep} or the end of the line, not {c}", "第 {line} 行，第 {column} 列：闭合字段的引号之后应是 {sep} 或行尾，而不是 {c}"),
        ("line {line}: the header names the column \"{name}\" twice", "第 {line} 行：表头两次使用了列名 \"{name}\""),
        ("line {line}: {got} field(s), but the header has {wanted} column(s)", "第 {line} 行：有 {got} 个字段，但表头有 {wanted} 列"),
        ("line {line}: this table has too many rows or fields (more than {MAX_LIST})", "第 {line} 行：这个表格的行或字段太多（超过 {MAX_LIST}）"),
        ("a tab", "一个制表符"),
        ("a space", "一个空格"),
        ("`{f}` cannot use {c} as separator: it has another meaning in CSV", "`{f}` 不能用 {c} 作分隔符：它在 CSV 中另有含义"),
        ("the separator of `{f}` is one character, not \"{s}\"", "`{f}` 的分隔符是一个字符，而不是 \"{s}\""),
        ("the usual separators: \",\" (by default), \";\" (French spreadsheets), \"\\t\" (a tab)", "常用的分隔符：\",\"（默认）、\";\"（法语等语言的电子表格）、\"\\t\"（制表符）"),
        ("`csv_format`: the field {column} of row {row} must be a text, a number or a Bool, but it is {got}", "`csv_format`：第 {row} 行的第 {column} 个字段必须是文本、数字或 Bool，但它是 {got}"),
        ("turn it into a text first, with `text(x)` or `unwrap_or(x \"\")`", "先把它变成文本，用 `text(x)` 或 `unwrap_or(x \"\")`"),
        ("`csv_format`: record {number} has the fields {{{these}}}, but the first one has {{{wanted}}}: every record must have the same fields", "`csv_format`：第 {number} 个记录的字段是 {{{these}}}，但第一个记录的是 {{{wanted}}}：所有记录必须有相同的字段"),
        ("a record, like the first row", "一个记录，和第一行一样"),
        ("a list of fields", "一个字段列表"),
        ("`csv_format`: row {number} must be {wanted}, but it is {got}", "`csv_format`：第 {number} 行必须是{wanted}，但它是 {got}"),
        ("`csv_format` takes a list of rows: lists of fields ([[\"name\" \"age\"] [\"Ada\" 36]]) or records ([{{name: \"Ada\" age: 36}}])", "`csv_format` 接受一个行的列表：字段列表（[[\"name\" \"age\"] [\"Ada\" 36]]）或记录（[{{name: \"Ada\" age: 36}}]）"),
        // src/main.rs
        ("the seed must be a whole number, like `rythme run --seed 42 game.ry`, not `{v}`", "种子必须是整数，例如 `rythme run --seed 42 game.ry`，而不是 `{v}`"),
        ("`--seed` needs a whole number, like `rythme run --seed 42 game.ry`", "`--seed` 需要一个整数，例如 `rythme run --seed 42 game.ry`"),
        // crates/rythme-vm/src/builtins.rs
        ("Makes the draws of `random` and `shuffle` that follow the same on every run: the same seed (a whole number) gives the same draws, with the same version of Rythme. For tests and classes; `rythme run --seed N file.ry` does the same from the command line.", "让之后 `random` 和 `shuffle` 的抽取结果每次运行都相同：同一个种子（一个整数）在同一版本的 Rythme 中给出相同的抽取结果。用于测试和课堂；`rythme run --seed N file.ry` 在命令行中做同样的事。"),
        ("Reads a CSV table (a spreadsheet saved as text): `Ok(list of rows)`, each row a list of texts, or `Err(message)` saying at which line and column the text is not valid CSV. A field between quotes may hold separators, line breaks and quotes (written twice). The separator is \",\" unless given: \";\" for French spreadsheets, \"\\t\" for tabs. See `rythme help csv`.", "读取一个 CSV 表格（保存为文本的电子表格）：`Ok(行的列表)`，每行是一个文本列表；或者 `Err(消息)`，说明文本在哪一行哪一列不是有效的 CSV。引号中的字段可以包含分隔符、换行和引号（写两次）。不指定时分隔符是 \",\"：法语等语言的电子表格用 \";\"，制表符用 \"\\t\"。见 `rythme help csv`。"),
        ("Reads a CSV table whose first line names the columns: `Ok(list of records)`, one record for each other line, with one field for each column, in their order, holding a text. `Err(message)` when the text is not valid CSV, when a line does not have as many fields as the header, or when two columns have the same name. To get numbers, use `parse_int` or `parse_float` on the fields.", "读取一个第一行为列名的 CSV 表格：`Ok(记录的列表)`，其余每一行一个记录，每列一个字段（按列的顺序），值是文本。当文本不是有效的 CSV、某行的字段数和表头不同、或两列同名时，给出 `Err(消息)`。要得到数字，对字段使用 `parse_int` 或 `parse_float`。"),
        ("Writes rows as a CSV text, each one on its line, ended by a line break. The rows are lists of fields, or records: then a first line names their fields. A field is a text, a number or a Bool, put between quotes only when it needs them (a separator, a quote or a line break inside). The separator is \",\" unless given.", "把多行写成 CSV 文本，每行一行，以换行结尾。行是字段列表，或者是记录：这时第一行写出它们的字段名。字段是文本、数字或 Bool，只在需要时才加引号（里面有分隔符、引号或换行）。不指定时分隔符是 \",\"。"),
        // crates/rythme-vm/src/help.rs
        (r#"CSV: THE TABLES OF SPREADSHEETS

A CSV text is a table: one row per line, its fields separated by commas.
Every spreadsheet (LibreOffice, Excel, Google Sheets...) opens and saves it.

  csv_parse("name,age\nAda,36")              # Ok([["name" "age"] ["Ada" "36"]])
  csv_records("name,age\nAda,36")            # Ok([{name: "Ada" age: "36"}])
  csv_format([["name" "age"] ["Ada" 36]]) # "name,age\nAda,36\n"
  csv_format([{name: "Ada" age: 36}])       # the same text: records give a header

With files
  match read_file("grades.csv").and_then(csv_records)
    Ok(rows) -> print(len(rows) "students")
    Err(e) -> print("Error: {e}")
  end
  unwrap(write_file("copy.csv" csv_format(rows)))

The rules (RFC 4180)
  A field between quotes may hold commas, line breaks and quotes, written
  twice: "say ""hi""" is the field  say "hi"  ; csv_format adds the quotes
  only where they are needed.
  Lines end with \n or \r\n (Windows); the last one may have no line break.
  Empty lines are skipped; spaces are kept as they are in the file.
  Every field is a text: parse_int(r.age) or parse_float(r.price) give numbers.
  csv_records: the first line names the columns, which become the fields of
  the records (r.name; get(r "first name") for a name with spaces); every
  line must have as many fields as the header.

Another separator: the last argument
  ";" (spreadsheets in French, where the comma is the decimal point), "\t"
  (tabs), "|"...
  csv_parse("a;b" ";")                      # Ok([["a" "b"]])
  csv_format(rows ";")

A text that is not valid CSV gives Err, which says where (line and column):
  csv_parse("a,b\"c")   # Err("line 1, column 4: a quote in the middle of a field: ...")"#, r#"CSV：电子表格的表格

CSV 文本就是一个表格：每行文本是表格的一行，字段用逗号分开。所有电子表格软件
（LibreOffice、Excel、Google Sheets……）都能打开和保存它。

  csv_parse("name,age\nAda,36")              # Ok([["name" "age"] ["Ada" "36"]])
  csv_records("name,age\nAda,36")            # Ok([{name: "Ada" age: "36"}])
  csv_format([["name" "age"] ["Ada" 36]]) # "name,age\nAda,36\n"
  csv_format([{name: "Ada" age: 36}])       # 同样的文本：记录会生成表头

使用文件
  match read_file("grades.csv").and_then(csv_records)
    Ok(rows) -> print(len(rows) "students")
    Err(e) -> print("Error: {e}")
  end
  unwrap(write_file("copy.csv" csv_format(rows)))

规则（RFC 4180）
  引号中的字段可以包含逗号、换行和引号（引号写两次）："say ""hi""" 就是字段
  say "hi"；csv_format 只在需要的地方加引号。
  行以 \n 或 \r\n（Windows）结尾；最后一行可以没有换行。
  空行会被跳过；空格保持文件中的原样。
  每个字段都是文本：parse_int(r.age) 或 parse_float(r.price) 得到数字。
  csv_records：第一行给出列名，列名成为记录的字段（r.name；名字带空格时用
  get(r "first name")）；每一行的字段数必须和表头相同。

另一个分隔符：最后一个参数
  ";"（法语等语言的电子表格，那里逗号用作小数点）、"\t"（制表符）、"|"……
  csv_parse("a;b" ";")                      # Ok([["a" "b"]])
  csv_format(rows ";")

不是有效 CSV 的文本给出 Err，并说明位置（行和列）：
  csv_parse("a,b\"c")   # Err("第 1 行，第 4 列：字段中间有一个引号：……")"#),
        (r#"RANDOM: CHANCE, AND THE SAME CHANCE AGAIN

  random()                   # a decimal number from 0 (included) to 1 (excluded)
  random(1 6)               # a whole number from 1 to 6, both included
  random(["a" "b" "c"])    # one element of the list
  shuffle([1 2 3])         # the list in a random order

Every run draws other values. To get the same draws again (a test, a class
where everyone sees the same game, a mistake to find again), give a seed:

  random_seed(42)                  # in the program: the draws that follow
  rythme run --seed 42 game.ry     # from the command line: the whole run

The same seed gives the same draws, in the same order, with the same version
of Rythme (another version may draw other values). Without a seed, nothing
changes: every run is different.

In a test, call random_seed at its start: its draws then do not depend on
the tests before it.
  test "a dice roll stays between 1 and 6"
    random_seed(7)
    assert(all(map(1..100 fn(_) = random(1 6)) fn(d) = d >= 1 and d <= 6))
  end

The property tests (check_all, sample) have their own seed:
rythme test --seed N (see rythme help tests)."#, r#"RANDOM：随机，以及再次得到同样的随机

  random()                   # 0（含）到 1（不含）之间的小数
  random(1 6)               # 1 到 6 之间的整数，两端都包含
  random(["a" "b" "c"])    # 列表中的一个元素
  shuffle([1 2 3])         # 顺序随机打乱的列表

每次运行都会抽到不同的值。要再次得到相同的抽取结果（一个测试、一堂大家都看
同一局游戏的课、一个要重现的错误），请给出种子：

  random_seed(42)                  # 在程序中：之后的抽取
  rythme run --seed 42 game.ry     # 在命令行中：整次运行

同一个种子在同一版本的 Rythme 中，按同样的顺序给出相同的抽取结果（其他版本
可能抽到不同的值）。没有种子时一切照旧：每次运行都不同。

在测试中，在开头调用 random_seed：这样它的抽取结果就不依赖于之前的测试。
  test "a dice roll stays between 1 and 6"
    random_seed(7)
    assert(all(map(1..100 fn(_) = random(1 6)) fn(d) = d >= 1 and d <= 6))
  end

属性测试（check_all、sample）有自己的种子：rythme test --seed N
（见 rythme help tests）。"#),

        // ----- the debugger (src/debug/, crates/rythme-vm/src/help.rs)
        ("this file is not part of the program being debugged", "这个文件不属于正在调试的程序"),
        ("top level", "顶层"),
        (" [tail call, replaced {by}]", " [尾调用，取代了 {by}]"),
        ("`{name}` gave {}", "`{name}` 得出 {}"),
        ("error: {}", "错误：{}"),
        ("Locals", "局部"),
        ("Globals", "全局"),
        ("result of {name}", "{name} 的结果"),
        ("no source to give: the files are on the disk", "没有可提供的源代码：文件就在磁盘上"),
        ("unknown request `{cmd}`", "未知的请求 `{cmd}`"),
        ("the program is running: pause it first", "程序正在运行：请先暂停它"),
        ("which program? Give its path in `program`, like \"${{file}}\"", r#"哪个程序？请在 `program` 中给出它的路径，例如 "${{file}}""#),
        ("the program has errors: see the debug console", "程序有错误：请查看调试控制台"),
        ("the program is not running: `{cmd}` has nothing to show", "程序没有在运行：`{cmd}` 没有可显示的内容"),
        ("the program has ended: `{cmd}` has nothing to show", "程序已经结束：`{cmd}` 没有可显示的内容"),
        ("`print` shows the value of one expression, like `print n * 2` or `print len(xs)`", "`print` 显示一个表达式的值，例如 `print n * 2` 或 `print len(xs)`"),
        ("`{name}` has an effect: the debugger only computes values, without changing anything", "`{name}` 有副作用：调试器只计算值，不改变任何东西"),
        ("no code where the program can pause on line {line} of {name} or after it", "{name} 的第 {line} 行及之后没有程序可以暂停的代码"),
        ("no function named `{name}` in the program", "程序中没有名为 `{name}` 的函数"),
        (": did you mean `{best}`?", "：你是不是想写 `{best}`？"),
        (r#"Commands (short forms in parentheses):
  break 12         pause at line 12 of the program (b)
  break file.ry:3  pause at line 3 of another file of the program
  break fact       pause each time the function fact starts
  delete 2         remove breakpoint 2; delete alone removes them all (d)
  breakpoints      list the breakpoints
  run              start the program (r)
  continue         go on until the next breakpoint (c)
  next             go to the next line, without entering the functions called (n)
  step             go to the next line, entering the functions called (s)
  finish           go on until this function gives its result (f)
  where            the calls in progress, with their arguments (w)
  frame 2          look at the call number 2 of where (print and locals use it)
  print n * 2      the value of an expression, computed in the current call (p)
  locals           the names of the current call and their values (l)
  list             the lines around the current one
  help             this list (h)
  quit             stop the program and the debugger (q)
An empty line repeats next, step, finish or continue."#, r#"命令（括号里是简写）：
  break 12         在程序的第 12 行暂停 (b)
  break file.ry:3  在程序的另一个文件的第 3 行暂停
  break fact       每次函数 fact 开始时暂停
  delete 2         删除断点 2；只写 delete 会删除全部断点 (d)
  breakpoints      列出断点
  run              启动程序 (r)
  continue         继续运行到下一个断点 (c)
  next             走到下一行，不进入被调用的函数 (n)
  step             走到下一行，进入被调用的函数 (s)
  finish           继续运行，直到这个函数给出结果 (f)
  where            正在进行的调用及其参数 (w)
  frame 2          查看 where 列出的第 2 个调用（print 和 locals 会用它）
  print n * 2      在当前调用中计算一个表达式的值 (p)
  locals           当前调用的名字及其值 (l)
  list             当前行周围的几行
  help             这个列表 (h)
  quit             停止程序和调试器 (q)
空行会重复 next、step、finish 或 continue。"#),
        ("unknown command `{word}`", "未知的命令 `{word}`"),
        (" (`help` lists the commands)", "（`help` 列出所有命令）"),
        ("break where? A line (`break 12`), a file and a line (`break geometry.ry:3`) or a function (`break fact`)", "在哪里 break？一行（`break 12`）、一个文件和一行（`break geometry.ry:3`）或一个函数（`break fact`）"),
        ("no file `{name}` in the program (its files: {})", "程序中没有文件 `{name}`（它的文件：{}）"),
        ("breakpoint {n} at {shown_at}", "断点 {n} 位于 {shown_at}"),
        ("breakpoint {n} at {shown_at} (line {line} has no code where the program can pause)", "断点 {n} 位于 {shown_at}（第 {line} 行没有程序可以暂停的代码）"),
        ("breakpoint {n} at the start of `{arg}`", "断点 {n} 位于 `{arg}` 的开头"),
        ("`{arg}` is not a line number", "`{arg}` 不是行号"),
        ("no breakpoints: add one with `break 12` or `break fact`", "没有断点：用 `break 12` 或 `break fact` 添加一个"),
        ("start of `{name}`", "`{name}` 的开头"),
        ("all breakpoints removed", "已删除全部断点"),
        ("breakpoint {n} removed", "已删除断点 {n}"),
        ("there is no breakpoint {n} (see `breakpoints`)", "没有断点 {n}（见 `breakpoints`）"),
        ("delete which breakpoint? Give its number, like `delete 1`", "删除哪个断点？请给出它的编号，例如 `delete 1`"),
        ("● breakpoint {}", "● 断点 {}"),
        ("● breakpoint {n}: `{name}` starts", "● 断点 {n}：`{name}` 开始"),
        ("✗ the program stops on an error: {msg}", "✗ 程序因错误而停止：{msg}"),
        ("  look at the values with where, locals and print; continue shows the whole message", "  用 where、locals 和 print 查看各个值；continue 会显示完整的信息"),
        (" · depth {depth}", " · 深度 {depth}"),
        (" ({rec} calls of `{name}` in progress)", "（`{name}` 有 {rec} 个调用正在进行）"),
        ("  (a call in tail position: it took the place of the frame of `{by}`)", "  （尾位置的调用：它取代了 `{by}` 的栈帧）"),
        ("the program is already running: continue goes on, quit stops it", "程序已经在运行：continue 继续，quit 停止它"),
        (" (replaced `{by}`: tail call)", "（取代了 `{by}`：尾调用）"),
        ("`{name}` calls itself: {rec} calls in progress", "`{name}` 调用了自身：{rec} 个调用正在进行"),
        ("which call? A number from 0 to {}, as `where` shows them", "哪个调用？一个从 0 到 {} 的编号，和 `where` 显示的一样"),
        ("no names here yet", "这里还没有名字"),
        ("print what? An expression, like `print n` or `print len(xs) * 2`", "print 什么？一个表达式，例如 `print n` 或 `print len(xs) * 2`"),
        ("debugger stopped", "调试器已停止"),
        ("the program is not running: `run` starts it (`step` pauses at its first line)", "程序没有在运行：`run` 启动它（`step` 会在第一行暂停）"),
        ("which file? Example: rythme debug factorial.ry (see `rythme help debug`)", "哪个文件？例如：rythme debug factorial.ry（见 `rythme help debug`）"),
        ("Debugging {shown}. Pause somewhere with `break 12` or `break function`, then `run`; `help` lists the commands.", "正在调试 {shown}。用 `break 12` 或 `break 函数名` 在某处暂停，然后输入 `run`；`help` 列出所有命令。"),
        ("The program finished. `run` starts it again, `quit` leaves.", "程序已结束。`run` 重新启动它，`quit` 退出。"),
        ("The program stopped on an error. `run` starts it again, `quit` leaves.", "程序因错误而停止。`run` 重新启动它，`quit` 退出。"),
        // src/profile.rs: rythme profile
        ("which file? Example: rythme profile hello.ry", "哪个文件？例如：rythme profile hello.ry"),
        ("run a program and show where it spends its time", "运行程序，并显示它的时间花在哪里"),
        ("`rythme profile` follows one run of a program: it has no `--watch`", "`rythme profile` 只跟踪程序的一次运行：它没有 `--watch`"),
        ("\nTime of the program: {}", "\n程序用时：{}"),
        ("function", "函数"),
        ("calls", "调用"),
        ("its own time", "自身用时"),
        ("with its calls", "含其调用"),
        ("line", "行"),
        ("time", "用时"),
        ("(outside of any function)", "（函数之外）"),
        ("of Rythme", "Rythme 自带"),
        (r#"  --seed N        the same draws of random on every run
  --sandbox       no files, folders, environment variables, network
                  nor other programs
  --format json   the report as JSON, with every function and every line
  The program runs as with `rythme run`, more slowly: each call is followed.
  The report comes at the end, on the error output. Exit code: the program's."#, r#"  --seed N        每次运行都得到相同的随机数
  --sandbox       不能使用文件、文件夹、环境变量、网络和其他程序
  --format json   以 JSON 给出报告，包含每个函数和每一行
  程序像 `rythme run` 那样运行，但会慢一些：每次调用都被跟踪。报告在最后写到
  错误输出。退出码：程序自己的退出码。"#),
        (r#"WHERE A PROGRAM SPENDS ITS TIME: rythme profile

`rythme profile` runs a program, then says where its time went:

  rythme profile scores.ry

  function   calls  its own time         with its calls
  sort          10      61.20 ms  58 %        61.20 ms  58 %  of Rythme
  best          10      40.02 ms  38 %       101.22 ms  96 %  scores.ry:3

  line         calls       time
  scores.ry:5     10   61.20 ms  58 %  sorted = sort(scores)

  calls            how many times it was called: counted, not estimated
  its own time     the time spent in the function itself
  with its calls   the same, with everything it calls

The functions come in the order of their own time: the first one is the one
to improve. A line shows the time of everything that runs from it: the calls
written there, or the turns of its loop. What takes less than a half percent
of the time is left out.

The words after the file are the arguments of the program, as with
`rythme run`. The program runs more slowly, since each call is followed: the
time of this work is not counted. What `async` functions do in their tasks is
not followed: the time to wait for them is the one of `await`.

What often makes a program faster:
  - a call moved out of a loop, when its result is the same at each turn;
  - `xs[i] = v` and `d = put(d key v)`, which change a value where it is;
  - a set or a dict to look for a value, instead of `contains` on a list.

`rythme profile --format json scores.ry` gives every function and every line
to programs. The place where a program is slow is seldom the one you think:
measure first, change after."#, r#"程序的时间花在哪里：rythme profile

`rythme profile` 运行一个程序，然后说明它的时间花在了哪里：

  rythme profile scores.ry

  函数     调用    自身用时         含其调用
  sort       10    61.20 ms  58 %   61.20 ms  58 %  Rythme 自带
  best       10    40.02 ms  38 %  101.22 ms  96 %  scores.ry:3

  行           调用      用时
  scores.ry:5    10  61.20 ms  58 %  sorted = sort(scores)

  调用        被调用了多少次：是数出来的，不是估计的
  自身用时    函数自己花的时间
  含其调用    同上，再加上它调用的一切

函数按自身用时排序：第一个就是最值得改进的。一行显示从它出发运行的一切所用的
时间：写在那里的调用，或者它的循环的每一轮。用时不到百分之零点五的内容不显示。

文件之后的词是程序的参数，和 `rythme run` 一样。程序会运行得慢一些，因为每次
调用都被跟踪：这项工作的时间不计入。`async` 函数在任务里做的事不被跟踪：等待它们
的时间算在 `await` 上。

常常能让程序变快的做法：
  - 如果每一轮的结果都相同，把调用移到循环外面；
  - `xs[i] = v` 和 `d = put(d key v)`，它们就地修改值；
  - 查找一个值时用集合或字典，而不是在列表上用 `contains`。

`rythme profile --format json scores.ry` 把每个函数和每一行交给程序处理。程序慢的
地方很少是你以为的地方：先测量，再修改。"#),
        (r#"THE DEBUGGER: rythme debug

`rythme debug` runs a program and pauses it where you ask, to look at the
values of its names while it runs:

  rythme debug factorial.ry          then type commands at the prompt (debug)

  break 12         pause at line 12 (or at the next line with code)
  break geo.ry:3   pause at line 3 of a file the program uses
  break fact       pause each time the function fact starts
  run              start the program (step: pause at its first line)
  next             go to the next line, without entering the functions called
  step             go to the next line, entering the functions called
  finish           go on until this function gives its result, and show it
  continue         go on until the next breakpoint
  where            the calls in progress, with their arguments
  frame 1          look at another call of where (print and locals use it)
  print n * 2      the value of an expression, computed where the program is
  locals           the names visible here and their values
  list             the lines around the current one
  delete 1         remove a breakpoint (breakpoints lists them)
  quit             stop

An empty line repeats next, step, finish or continue.

Each pause shows the line, the call (fact(n = 2)) and the depth: how many
calls are in progress, and how many of the same function when it calls
itself. A call in tail position (the last thing a function does) takes the
place of the frame of its caller: the debugger says so, and where shows it.

print computes only values: the functions that print, read, write files or
draw random numbers are refused there, so that looking never changes the
program. When an error stops the program, the debugger pauses where it
happened, so that you can look at the values before the message.

In VS Code: the Rythme extension adds the debugger (Run > Start Debugging,
or F5 on a .ry file): breakpoints in the margin, the values of the names,
step over, step into, step out. Other editors can start `rythme dap`, which
speaks the Debug Adapter Protocol.
The function `debug(value)` is something else: it prints a value and gives it back."#, r#"调试器：rythme debug

`rythme debug` 运行一个程序，并在你指定的地方暂停它，让你在程序运行时查看
它的名字的值：

  rythme debug factorial.ry          然后在提示符 (debug) 后输入命令

  break 12         在第 12 行暂停（或在下一个有代码的行）
  break geo.ry:3   在程序使用的某个文件的第 3 行暂停
  break fact       每次函数 fact 开始时暂停
  run              启动程序（step：在第一行暂停）
  next             走到下一行，不进入被调用的函数
  step             走到下一行，进入被调用的函数
  finish           继续运行，直到这个函数给出结果，并显示它
  continue         继续运行到下一个断点
  where            正在进行的调用及其参数
  frame 1          查看 where 列出的另一个调用（print 和 locals 会用它）
  print n * 2      在程序所在的位置计算一个表达式的值
  locals           这里可见的名字及其值
  list             当前行周围的几行
  delete 1         删除一个断点（breakpoints 列出它们）
  quit             停止

空行会重复 next、step、finish 或 continue。

每次暂停都会显示所在的行、调用（fact(n = 2)）和深度：有多少个调用正在进行，
以及函数调用自身时，同一个函数有多少个调用。尾位置的调用（函数做的最后一件
事）会取代调用者的栈帧：调试器会说明这一点，where 也会显示出来。

print 只计算值：输出、读取、写文件或抽随机数的函数在这里会被拒绝，这样查看
永远不会改变程序。当错误让程序停止时，调试器会在错误发生的地方暂停，让你在
看到错误信息之前查看各个值。

在 VS Code 中：Rythme 扩展加入了调试器（运行 > 启动调试，或在 .ry 文件上按
F5）：在页边设置断点，查看名字的值，单步跳过、单步进入、单步跳出。其他编辑器
可以启动 `rythme dap`，它使用 Debug Adapter Protocol。
函数 `debug(值)` 是另一回事：它输出一个值并把它返回。"#),
        // crates/rythme-vm/src/check/annot.rs, crates/rythme-syntax/src/parser.rs: types written in the code
        ("a whole number is an Int, not a Float: write it with a decimal point (`2.0`), or convert it with `float(...)`", "整数是 Int，不是 Float：写成带小数点的形式（`2.0`），或用 `float(...)` 转换"),
        ("a decimal number is a Float, not an Int: convert it with `int(...)`, `round(...)` or `floor(...)`", "小数是 Float，不是 Int：用 `int(...)`、`round(...)` 或 `floor(...)` 转换"),
        ("change the value, or the type written for it; types written in the code are checked before running, and are never needed (see `rythme help types`)", "修改这个值，或修改为它写的类型；代码中写的类型会在运行前检查，而且从来不是必需的（见 `rythme help types`）"),
        ("`{name}` is written `{w}`, but its value is {what}", "`{name}` 写的类型是 `{w}`，但它的值是 {what}"),
        ("the type written for `{name}`", "为 `{name}` 写的类型"),
        ("this value is {what}, but the type written for it is `{w}`", "这个值是 {what}，但为它写的类型是 `{w}`"),
        ("the type written here", "这里写的类型"),
        ("not `{w}`", "不是 `{w}`"),
        ("`{v}` cannot be both {a} and {b} in this call to `{f}`", "在这次对 `{f}` 的调用中，`{v}` 不能既是 {a} 又是 {b}"),
        ("`{v}` is {b} here", "`{v}` 在这里是 {b}"),
        ("`{v}` is {a} here", "`{v}` 在这里是 {a}"),
        ("a type variable like `{v}` stands for the same type everywhere in the types written for `{f}`", "像 `{v}` 这样的类型变量，在为 `{f}` 写的所有类型中都代表同一个类型"),
        ("`{f}` expects `{ws}` for `{param}`, but receives {what}", "`{f}` 的 `{param}` 应为 `{ws}`，但收到的是 {what}"),
        ("not `{ws}`", "不是 `{ws}`"),
        ("the type written for `{param}`", "为 `{param}` 写的类型"),
        ("this function receives {what}, but `{param}` is written `{w}`", "这个函数收到的是 {what}，但 `{param}` 写的类型是 `{w}`"),
        ("`{f}` is written to give `{w}`, but gives {what}", "`{f}` 写明应返回 `{w}`，但返回的是 {what}"),
        ("the type written for the result of `{f}`", "为 `{f}` 的结果写的类型"),
        ("`{f}` is written to give `{w}`, but its `?` may give back {what}", "`{f}` 写明应返回 `{w}`，但它的 `?` 可能返回 {what}"),
        ("`?` gives back the `None` or `Err(...)` it stops on: write the result as an Option or a Result, like `-> Option(Int)`", "`?` 会返回它停下时遇到的 `None` 或 `Err(...)`：把结果写成 Option 或 Result，例如 `-> Option(Int)`"),
        ("unknown type `{name}`", "未知类型 `{name}`"),
        ("in Rythme, write `{best}`", "在 Rythme 中写作 `{best}`"),
        ("the names of types start with an uppercase letter; a type variable, which stands for any type, is one lowercase letter, like `a`", "类型名以大写字母开头；类型变量代表任意类型，是单个小写字母，例如 `a`"),
        ("`{name}` takes no type between parentheses", "`{name}` 的括号里不接受类型"),
        ("write `{name}` alone", "只写 `{name}`"),
        ("a type is one of Rythme's (`Int`, `Float`, `Text`, `Bool`, `List`, `Dict`...) or one defined with `type`", "类型是 Rythme 自带的（`Int`、`Float`、`Text`、`Bool`、`List`、`Dict`……）或用 `type` 定义的"),
        ("`{name}` takes one type: `{example}`", "`{name}` 只接受一个类型：`{example}`"),
        ("`{name}` takes two types: `{example}`", "`{name}` 接受两个类型：`{example}`"),
        ("to write the type of `{name}`, put a space after `:`: `{name}: {ty} = ...`", "要写出 `{name}` 的类型，请在 `:` 后加一个空格：`{name}: {ty} = ...`"),
        ("`=` and a value", "`=` 和一个值"),
        ("a name with a written type is given its value right away: `total: Float = 0.0`", "写了类型的名字要立刻赋值：`total: Float = 0.0`"),
        ("`,`", "`,`"),
        ("to write the type of a parameter, put `:` right after its name, then a space: `x: {s}`", "要写出参数的类型，请把 `:` 紧跟在参数名后面，再加一个空格：`x: {s}`"),
        ("`:` and the type of the field", "`:` 和字段的类型"),
        ("`(`", "`(`"),
        ("`->` and the type of the result", "`->` 和结果的类型"),
        ("a type", "一个类型"),
        ("to write the type of a field, write its name first: `Circle(radius: Float)`", "要写出字段的类型，请先写字段名：`Circle(radius: Float)`"),
        ("a type is written like `Int`, `Text`, `List(Int)`, `[Int]`, `{{name: Text}}`, `fn(Int) -> Int` or `Shape`; see `rythme help types`", "类型的写法如 `Int`、`Text`、`List(Int)`、`[Int]`、`{{name: Text}}`、`fn(Int) -> Int` 或 `Shape`；见 `rythme help types`"),
        (
            r#"E027 — A type written in the code does not fit

A type written in the code, after `:` or `->`, is a promise that
`rythme check` verifies before running: a value that surely has another type
is reported where it is given. The type must also exist.

Wrong:   total: Float = 0              # 0 is an Int
Right:   total: Float = 0.0
Wrong:   fn area(w: Int h: Int) -> Int = w * h
         area(2 "3")                  # "3" is a Text
Right:   area(2 3)
Wrong:   fn label(n: Int) -> Text = n  # gives an Int
Right:   fn label(n: Int) -> Text = text(n)
Wrong:   fn twice(x: int) = x * 2      # type names start with an uppercase letter
Right:   fn twice(x: Int) = x * 2
Wrong:   fn depth(t: Tree(Int Text))  # type Tree(a) takes one type
Right:   fn depth(t: Tree(Int))

Written types are optional: removing one never changes what a program does.
More: `rythme help types`."#,
            r#"E027 — 代码中写出的类型不符

在代码中 `:` 或 `->` 之后写出的类型，是一个承诺，`rythme check` 会在运行前
检查它：一个肯定是其他类型的值，会在它被给出的地方被报告。类型本身也必须存在。

错误：   total: Float = 0              # 0 是 Int
正确：   total: Float = 0.0
错误：   fn area(w: Int h: Int) -> Int = w * h
         area(2 "3")                  # "3" 是 Text
正确：   area(2 3)
错误：   fn label(n: Int) -> Text = n  # 返回的是 Int
正确：   fn label(n: Int) -> Text = text(n)
错误：   fn twice(x: int) = x * 2      # 类型名以大写字母开头
正确：   fn twice(x: Int) = x * 2
错误：   fn depth(t: Tree(Int Text))  # type Tree(a) 只接受一个类型
正确：   fn depth(t: Tree(Int))

写出的类型是可选的：去掉一个类型，永远不会改变程序的行为。
更多：`rythme help types`。"#,
        ),
        (
            r#"E028 — A way of writing removed in Rythme 3.0

Rythme 3.0 has one way to write each thing. The other ways, borrowed from
Ruby, were removed; each one gives this error, which shows what to write,
and `rythme fix file.ry` rewrites them all.

Removed:  "Hello #{name}"                Write:  "Hello {name}"
Removed:  unless done then a else b      Write:  if not done then a else b
Removed:  print "hi"   print x y         Write:  print("hi")   print(x y)
Removed:  xs.map do |x| x * 2 end        Write:  xs.map(fn(x) = x * 2)
Removed:  xs.filter { |x| x > 2 }        Write:  xs.filter(fn(x) = x > 2)
Removed:  xs.each do |x| ... end         Write:  for x in xs do ... end

A function without a name is always `fn(x) = ...` (or `fn(x)`, its lines,
then `end`), given inside the parentheses of the call; a call always has
parentheses. Chains stay: `xs.filter(is_even).sum` and
`xs |> filter(is_even) |> sum` are the same.

More: `rythme help syntax`."#,
            r#"E028 — Rythme 3.0 中移除的写法

Rythme 3.0 中每件事只有一种写法。其他来自 Ruby 的写法已被移除；每一种都会
给出这个错误，并说明该怎么写，`rythme fix file.ry` 会把它们全部改写。

已移除：  "Hello #{name}"                写成：  "Hello {name}"
已移除：  unless done then a else b      写成：  if not done then a else b
已移除：  print "hi"   print x y         写成：  print("hi")   print(x y)
已移除：  xs.map do |x| x * 2 end        写成：  xs.map(fn(x) = x * 2)
已移除：  xs.filter { |x| x > 2 }        写成：  xs.filter(fn(x) = x > 2)
已移除：  xs.each do |x| ... end         写成：  for x in xs do ... end

没有名字的函数总是写作 `fn(x) = ...`（或者 `fn(x)`、它的各行，再加 `end`），
放在调用的括号里；调用总是带括号。链式调用保留：`xs.filter(is_even).sum` 和
`xs |> filter(is_even) |> sum` 是一样的。

更多：`rythme help syntax`。"#,
        ),
        (
            r#"TYPES WRITTEN IN THE CODE (optional)

Rythme finds the types by itself. You may also write them where they help
to read the code; `rythme check` then verifies them (E027):
  fn area(width: Int height: Int) -> Int = width * height
  total: Float = 0.0
  type Shape = Circle(radius: Float) | Rect(width: Float height: Float)
  [1 2] |> map(fn(n: Int) = n * 2)

The types
  Int  Float  Text  Bool  Unit  Symbol
  List(Int) or [Int]   Set(Text)   Dict(Text Int)
  Option(Int)   Result(Int Text)
  {name: Text age: Int}        a record with at least these fields
  fn(Int Int) -> Int           a function
  Shape                        a type defined with `type` (geometry.Shape
                               for a type of `use geometry`)
  Tree(Int)                    a type defined with parameters, with its types
  a                            any type: one lowercase letter, the same type
                               everywhere in a definition
  List, Dict, Set, Option, Result, Record, Function alone: any content
  (Tree alone too)

  fn first_of(xs: List(a)) -> a = xs[0]
  first_of([1 2]) + 1         # the checker knows it is an Int

Types with parameters: a type can take types, like List(Int)
  type Tree(a) = Leaf | Node(left: Tree(a) value: a right: Tree(a))
  type Pair(a b) = Pair(first: a second: b)

  fn depth(t: Tree(a)) -> Int = ...      a Tree of anything
  fn total(t: Tree(Int)) -> Int = ...    a Tree of whole numbers
  total(Node(Leaf "two" Leaf))         E027: this is a Tree(Text)

A type variable is one letter: a lowercase word, like `int` or `string`, is
taken for a type named as in another language, and `rythme check` gives its
Rythme name.

Written types are never needed and change nothing when the program runs;
the editors and `rythme doc` show them."#,
            r#"在代码中写出的类型（可选）

Rythme 会自己推断类型。你也可以在有助于阅读代码的地方把类型写出来；
`rythme check` 会检查它们（E027）：
  fn area(width: Int height: Int) -> Int = width * height
  total: Float = 0.0
  type Shape = Circle(radius: Float) | Rect(width: Float height: Float)
  [1 2] |> map(fn(n: Int) = n * 2)

类型
  Int  Float  Text  Bool  Unit  Symbol
  List(Int) 或 [Int]   Set(Text)   Dict(Text Int)
  Option(Int)   Result(Int Text)
  {name: Text age: Int}        至少有这些字段的记录
  fn(Int Int) -> Int           一个函数
  Shape                        用 `type` 定义的类型（`use geometry` 中的类型
                               写作 geometry.Shape）
  Tree(Int)                    带参数定义的类型，连同它的类型
  a                            任意类型：一个小写字母，在一个定义中处处
                               代表同一个类型
  单独的 List、Dict、Set、Option、Result、Record、Function：内容不限
  （单独的 Tree 也可以）

  fn first_of(xs: List(a)) -> a = xs[0]
  first_of([1 2]) + 1         # 检查器知道这是一个 Int

带参数的类型：一个类型可以接受类型，就像 List(Int)
  type Tree(a) = Leaf | Node(left: Tree(a) value: a right: Tree(a))
  type Pair(a b) = Pair(first: a second: b)

  fn depth(t: Tree(a)) -> Int = ...      任意内容的 Tree
  fn total(t: Tree(Int)) -> Int = ...    整数的 Tree
  total(Node(Leaf "two" Leaf))         E027：这是一个 Tree(Text)

类型变量是一个字母：像 `int` 或 `string` 这样的小写单词，会被当作按其他
语言命名的类型，`rythme check` 会给出它在 Rythme 中的名字。

写出的类型从来不是必需的，程序运行时也不会因此有任何不同；
编辑器和 `rythme doc` 会显示它们。"#,
        ),
        ("`type {name} = {only}` does not give another name to `{only}`: it makes a new value, called `{only}`. Write `{only}` instead of `{name}`", "`type {name} = {only}` 并不是给 `{only}` 起另一个名字：它会创建一个新的值，叫做 `{only}`。请用 `{only}` 代替 `{name}`"),
        // crates/rythme-syntax/src/fix.rs, src/machine.rs: fixes and output for programs
        ("`{f}` is not available in the sandbox: a program run by a tool (`--sandbox`) cannot touch files or folders. Run it yourself: rythme file.ry", "`{f}` 在沙箱中不可用：由工具运行的程序（`--sandbox`）不能访问文件或文件夹。请自己运行它：rythme file.ry"),
        ("Remove `{}`", "删除 `{}`"),
        (r#""not equal" is written `!=`: `a != b`"#, "“不等于”写作 `!=`：`a != b`"),
        ("an anonymous function is written `fn(x) = x * 2`", "匿名函数写作 `fn(x) = x * 2`"),
        (
            r#"on several lines, `if` is written:
  if x > 0 then
    "positive"
  else if x == 0 then
    "zero"
  else
    "negative"
  end"#,
            r#"写成多行时，`if` 这样写：
  if x > 0 then
    "positive"
  else if x == 0 then
    "zero"
  else
    "negative"
  end"#,
        ),
        (r#"Rythme texts put values in by themselves: write `"total: {{x}}"`, without `f` in front"#, r#"Rythme 的文本会自己插入值：写 `"total: {{x}}"`，前面不要 `f`"#),
        ("`--format` takes `json` or `text`, not `{v}`: `rythme check --format json file.ry`", "`--format` 只接受 `json` 或 `text`，不能是 `{v}`：`rythme check --format json file.ry`"),
        ("`--watch` does not go with `--format json`: run `rythme test --format json` again after each change", "`--watch` 不能和 `--format json` 一起用：每次修改后重新运行 `rythme test --format json`"),
        ("unknown option `{bad}` for `rythme fix`; the options are: --dry-run, --all, --format json", "`rythme fix` 没有选项 `{bad}`；可用的选项有：--dry-run、--all、--format json"),
        ("which file? Example: rythme fix hello.ry (or rythme fix --dry-run hello.ry to see the changes first)", "哪个文件？例如：rythme fix hello.ry（或者先用 rythme fix --dry-run hello.ry 查看改动）"),
        ("cannot write `{shown}`: {e}", "无法写入 `{shown}`：{e}"),
        ("{shown}: nothing to fix", "{shown}：没有要修正的地方"),
        ("{shown}: {n} fix(es) to apply", "{shown}：有 {n} 处修正可以应用"),
        ("{shown}: {n} fix(es) applied", "{shown}：已应用 {n} 处修正"),
        ("; {errors} error(s) and {warnings} warning(s) left: `rythme check {shown}`", "；还剩 {errors} 个错误和 {warnings} 个警告：`rythme check {shown}`"),
        ("Add `use {stem}`", "添加 `use {stem}`"),
        // src/mcp.rs: the server for AI assistants
        ("`rythme mcp` takes no argument, not `{bad}`", "`rythme mcp` 不接受参数，`{bad}` 也不行"),
        (
            r#"rythme mcp: a Model Context Protocol server for AI assistants, on the standard input and output.
Its tools run (in a sandbox), check, test, format and fix Rythme code, and explain errors and functions.
Cursor and others: see the manual, section 7.10."#,
            r#"rythme mcp：面向 AI 助手的 Model Context Protocol 服务器，使用标准输入和输出。
它的工具可以运行（在沙箱中）、检查、测试、格式化和修正 Rythme 代码，并解释错误和函数。
Cursor 等：见手册第 7.10 节。"#,
        ),
        ("the program was stopped after {seconds} seconds: it may never end (a recursion without a base case?)", "程序在 {seconds} 秒后被停止：它可能永远不会结束（递归缺少基本情况？）"),
        ("the program was stopped: it took more than {mb} MB of memory", "程序被停止：它占用了超过 {mb} MB 的内存"),
        // crates/rythme-syntax/src/fix.rs, crates/rythme-syntax/src/suggest.rs: habits from other languages
        ("to add up a list, write `sum(xs)`; to combine its elements, `fold(xs 0 fn(acc x) = acc + x)`", "要对列表求和，写 `sum(xs)`；要组合它的元素，写 `fold(xs 0 fn(acc x) = acc + x)`"),
        ("a part of a list or a text is taken with a function: `slice(xs 1 3)`, `drop(xs 1)` (all but the first), `take(xs 2)` (the first two)", "取列表或文本的一部分要用函数：`slice(xs 1 3)`、`drop(xs 1)`（去掉第一个）、`take(xs 2)`（前两个）"),
        ("the fields of a record are written with `:`: `{{{field}: value}}`", "记录的字段用 `:` 写：`{{{field}: value}}`"),
        ("Rythme has no named arguments (`name=value`): give the values in order, like `round(x 2)` (`rythme help NAME` shows the order)", "Rythme 没有命名参数（`name=value`）：按顺序给出值，比如 `round(x 2)`（`rythme help NAME` 会显示顺序）"),
        ("the functions of numbers are built in: write `sqrt(x)`, `abs(x)`, `floor(x)`, `pi`... without `Math.`", "数字相关的函数是内置的：直接写 `sqrt(x)`、`abs(x)`、`floor(x)`、`pi`……不需要 `Math.`"),
        ("Rythme has no generators: build the whole list (`map`, `filter`, `1..n`), or give a function to call", "Rythme 没有生成器：直接构造整个列表（`map`、`filter`、`1..n`），或者传入一个要调用的函数"),
        // crates/rythme-vm/src/builtins/ml.rs: vectors, matrices, statistics, chance
        (
            "`{f}` expects a list of numbers as argument {pos}, but its element {k} is {got}",
            "`{f}` 的第 {pos} 个参数应为数字列表，但其元素 {k} 是 {got}",
        ),
        ("a text is not a number: `parse_float(text)` reads one", "文本不是数字：`parse_float(text)` 可以读取数字"),
        (
            "`{f}` expects a matrix (a list of rows, each a list of numbers) as argument {pos}, but its row {r} is {got}",
            "`{f}` 的第 {pos} 个参数应为矩阵（由行组成的列表，每行是一个数字列表），但其第 {r} 行是 {got}",
        ),
        ("a matrix of 2 rows and 3 columns: [[1 2 3] [4 5 6]]", "一个 2 行 3 列的矩阵：[[1 2 3] [4 5 6]]"),
        (
            "`{f}`: argument {pos} is not a matrix: its row 0 has {cols} number(s), but its row {r} has {n}",
            "`{f}`：第 {pos} 个参数不是矩阵：第 0 行有 {cols} 个数字，而第 {r} 行有 {n} 个",
        ),
        ("every row of a matrix has the same length", "矩阵的每一行长度都相同"),
        (
            "`{f}` expects a matrix of numbers as argument {pos}, but its row {r} holds {got} at position {k}",
            "`{f}` 的第 {pos} 个参数应为数字矩阵，但其第 {r} 行在位置 {k} 上是 {got}",
        ),
        ("a vector of {n} number(s)", "一个含 {n} 个数字的向量"),
        ("a {n}×{c} matrix", "一个 {n}×{c} 矩阵"),
        ("a list of {n} element(s)", "一个含 {n} 个元素的列表"),
        ("`{f}` needs two values of the same shape, but got {a} and {b}", "`{f}` 需要两个形状相同的值，但收到的是 {a} 和 {b}"),
        ("`shape(x)` gives the shape of a vector or a matrix: [3] or [2 3]", "`shape(x)` 给出向量或矩阵的形状：[3] 或 [2 3]"),
        (
            "`{f}`: these lists are nested more than {MAX_NESTING} levels deep: they are not a vector nor a matrix",
            "`{f}`：这些列表嵌套超过 {MAX_NESTING} 层：它们既不是向量也不是矩阵",
        ),
        ("`{f}` works on vectors and matrices of numbers, but found {got} in them", "`{f}` 处理数字向量和矩阵，但在其中发现了 {got}"),
        (
            "`{f}` needs two vectors of the same length, but got a vector of {n} number(s) and a vector of {m}",
            "`{f}` 需要两个长度相同的向量，但收到一个含 {n} 个数字的向量和一个含 {m} 个数字的向量",
        ),
        (
            "`zip_with` needs two lists of the same length, but got {n} and {m} element(s)",
            "`zip_with` 需要两个长度相同的列表，但收到的是 {n} 个和 {m} 个元素",
        ),
        ("a {r}×{c} matrix", "一个 {r}×{c} 矩阵"),
        ("a vector of {nr} number(s)", "一个含 {nr} 个数字的向量"),
        ("a {nr}×{nc} matrix", "一个 {nr}×{nc} 矩阵"),
        (
            "`matmul` cannot multiply {first} by {second}: the first one has {c} column(s), so the second one needs {c} row(s), not {nr}",
            "`matmul` 无法将 {first} 乘以 {second}：左边的矩阵有 {c} 列，所以右边需要 {c} 行，而不是 {nr} 行",
        ),
        (
            "`shape(x)` gives the shape of each one; `transpose(m)` swaps rows and columns",
            "`shape(x)` 给出各自的形状；`transpose(m)` 交换行和列",
        ),
        (
            "`matmul`: these matrices are too large to multiply here (more than {} multiplications)",
            "`matmul`：这些矩阵太大，无法在此相乘（超过 {} 次乘法）",
        ),
        (
            "`shape`: the elements of this list do not all have the same shape: element 0 is {a}, element {i} is {b}",
            "`shape`：此列表的元素形状不全相同：元素 0 是 {a}，元素 {i} 是 {b}",
        ),
        ("`{f}` of an empty list", "空列表的 `{f}`"),
        ("`percentile` needs a percentage from 0 to 100, not {p}", "`percentile` 需要 0 到 100 之间的百分比，而不是 {p}"),
        (
            "`random_normal` needs a standard deviation of 0 or more, not {sd}",
            "`random_normal` 需要大于或等于 0 的标准差，而不是 {sd}",
        ),
        (
            "`random_choice_weighted` needs one weight per element: {n} element(s), but {m} weight(s)",
            "`random_choice_weighted` 需要每个元素一个权重：有 {n} 个元素，但有 {m} 个权重",
        ),
        (
            "`random_choice_weighted`: the weight {i} is {w}; a weight is a number of 0 or more",
            "`random_choice_weighted`：权重 {i} 是 {w}；权重必须是大于或等于 0 的数",
        ),
        ("`random_choice_weighted` needs at least one weight above 0", "`random_choice_weighted` 至少需要一个大于 0 的权重"),
        (
            "`train_test_split` needs a share from 0 to 1 for the training part (like 0.8), not {ratio}",
            "`train_test_split` 需要 0 到 1 之间的训练部分比例（如 0.8），而不是 {ratio}",
        ),
        ("Machine learning: vectors, matrices, statistics", "机器学习：向量、矩阵、统计"),
        (
            "Hyperbolic tangent: a smooth step from -1 to 1, used as the activation of neurons.",
            "双曲正切：从 -1 到 1 的平滑阶跃，用作神经元的激活函数。",
        ),
        (
            "The logistic function 1 / (1 + e^-x): a smooth step from 0 to 1, read as a probability. Its slope is `sigmoid(x) * (1 - sigmoid(x))`.",
            "逻辑函数 1 / (1 + e^-x)：从 0 到 1 的平滑阶跃，可视为概率。它的斜率是 `sigmoid(x) * (1 - sigmoid(x))`。",
        ),
        (
            "The rectifier: x when it is positive, 0.0 otherwise. The usual activation of deep networks.",
            "整流函数：x 为正时取 x，否则取 0.0。深度网络常用的激活函数。",
        ),
        (
            "Dot product of two vectors (lists of numbers) of the same length: the sum of the products of their numbers, one by one.",
            "两个长度相同的向量（数字列表）的点积：逐个相乘后求和。",
        ),
        ("Length of a vector: the square root of the sum of the squares of its numbers.", "向量的长度：各数平方和的平方根。"),
        ("Adds two vectors, or two matrices, of the same shape, number by number.", "将两个形状相同的向量或矩阵逐个数字相加。"),
        ("Subtracts two vectors, or two matrices, of the same shape, number by number.", "将两个形状相同的向量或矩阵逐个数字相减。"),
        (
            "Multiplies two vectors, or two matrices, of the same shape, number by number (not the product of matrices: that is `matmul`).",
            "将两个形状相同的向量或矩阵逐个数字相乘（不是矩阵乘积：那是 `matmul`）。",
        ),
        ("Multiplies every number of a vector, or of a matrix, by the number k.", "将向量或矩阵中的每个数乘以数 k。"),
        (
            "Calls f with the elements of two lists of the same length, one pair at a time, and gives the list of the results.",
            "用两个长度相同的列表的元素逐对调用 f，并给出结果列表。",
        ),
        ("Product of two matrices (lists of rows): a matrix of r rows and n columns times a matrix of n rows and c columns gives r rows and c columns. With a vector as `b`, gives a vector. The result is always made of Floats.", "两个矩阵（行的列表）的乘积：r 行 n 列的矩阵乘以 n 行 c 列的矩阵，得到 r 行 c 列。若 `b` 是向量，则得到向量。结果总是由 Float 组成。"),
        ("Swaps the rows and the columns of a matrix of numbers. The result is always made of Floats.", "交换数字矩阵的行和列。结果总是由 Float 组成。"),
        (
            "A vector of `rows` zeros, or with `columns`, a matrix full of zeros.",
            "由 `rows` 个零组成的向量；给出 `columns` 时，得到全为零的矩阵。",
        ),
        (
            "A vector of `rows` ones, or with `columns`, a matrix full of ones.",
            "由 `rows` 个一组成的向量；给出 `columns` 时，得到全为一的矩阵。",
        ),
        (
            "The identity matrix of n rows and n columns: ones on the diagonal, zeros elsewhere.",
            "n 行 n 列的单位矩阵：对角线上为一，其余为零。",
        ),
        (
            "The shape of a vector or a matrix (of lists nested in lists): its length at each level, `[3]` for a vector of 3 numbers, `[2 3]` for 2 rows of 3 numbers.",
            "向量或矩阵（嵌套列表）的形状：每一层的长度，含 3 个数字的向量为 `[3]`，2 行各 3 个数字为 `[2 3]`。",
        ),
        (
            "A summary of a list of numbers, as a record: `count`, `mean` (the average), `median` (the middle value), `std_dev`, `min` and `max`. `stats(xs).mean` is the mean.",
            "数字列表的摘要，以记录形式给出：`count`、`mean`（平均值）、`median`（中间的值）、`std_dev`、`min` 和 `max`。`stats(xs).mean` 即平均值。",
        ),
        (
            "The variance of a list of numbers: the mean of the squares of their distances to their mean (of the whole population: divided by n).",
            "数字列表的方差：各数与平均值之差的平方的平均值（总体方差：除以 n）。",
        ),
        (
            "The number below which p percent of the numbers of the list are (p from 0 to 100), between the two closest ones when needed. `percentile(xs 50)` is the median, the middle value.",
            "列表中有 p% 的数字小于该数（p 从 0 到 100），必要时取两个最接近的数之间的值。`percentile(xs 50)` 是中位数，即中间的值。",
        ),
        (
            "The position of the largest number of a list (the first one if several are equal).",
            "列表中最大数的位置（若有多个相等，取第一个）。",
        ),
        (
            "The position of the smallest number of a list (the first one if several are equal).",
            "列表中最小数的位置（若有多个相等，取第一个）。",
        ),
        (
            "Turns a list of scores into probabilities: each one becomes e^x divided by the sum of them all, so that they are between 0 and 1 and add up to 1, the largest score keeping the largest share.",
            "把一组分数变成概率：每个分数变为 e^x 除以所有分数的 e^x 之和，使它们介于 0 和 1 之间且总和为 1，分数最高者占比最大。",
        ),
        (
            "Rescales a list of numbers from 0.0 (the smallest) to 1.0 (the largest), keeping their proportions. When they are all equal, gives zeros.",
            "把数字列表按比例缩放到 0.0（最小值）到 1.0（最大值）之间。若全部相等，则得到零。",
        ),
        (
            "A random decimal number drawn from the normal distribution (the bell curve) of this mean and standard deviation. Follows `random_seed`.",
            "按给定平均值和标准差的正态分布（钟形曲线）随机抽取一个小数。遵循 `random_seed`。",
        ),
        (
            "An element of the list chosen at random, each one with a chance in proportion to its weight (numbers of 0 or more, one per element). Follows `random_seed`.",
            "随机选取列表中的一个元素，每个元素被选中的机会与其权重成正比（权重为大于或等于 0 的数，每个元素一个）。遵循 `random_seed`。",
        ),
        (
            "Shuffles a list, then cuts it in two: a record `{train test}`, where `train` holds this share of the elements (0.8: 80 percent) and `test` the rest. To learn on some examples and check on others. Follows `random_seed`.",
            "打乱列表，然后切成两部分：记录 `{train test}`，其中 `train` 含有这一比例的元素（0.8：80%），`test` 含其余元素。用一部分样本学习，用另一部分检验。遵循 `random_seed`。",
        ),
        // crates/rythme-vm/src/builtins/grad.rs: slopes
        (
            "the function given to `{f}` must return a number, but it returned {got}",
            "传给 `{f}` 的函数必须返回数字，但它返回了 {got}",
        ),
        (
            "The slope of the function f at x (its derivative), computed from f(x + h) and f(x - h) for a tiny h: precise to about 9 significant digits for a smooth function. f takes one number and gives one.",
            "函数 f 在 x 处的斜率（导数），由很小的 h 下的 f(x + h) 和 f(x - h) 计算得出：对光滑函数约有 9 位有效数字。f 接受一个数并返回一个数。",
        ),
        (
            "The gradient of f at the point xs: the list of the slopes of f along each number of xs (see `derivative`). f takes a list of numbers and gives one number. Going against it lowers f: the heart of gradient descent.",
            "f 在点 xs 处的梯度：f 沿 xs 中每个数方向的斜率列表（见 `derivative`）。f 接受一个数字列表并返回一个数。沿其反方向前进会使 f 减小：这就是梯度下降的核心。",
        ),
        // crates/rythme-vm/src/builtins/plot.rs: charts as text
        ("`{f}` has nothing to draw: the list is empty, or holds no finite number", "`{f}` 没有可画的内容：列表为空，或不含任何有限的数"),
        ("`histogram` draws at most 100 bars, not {bins}", "`histogram` 最多画 100 个条，而不是 {bins} 个"),
        (
            "Draws the points (x, y) as a chart in text, 50 columns wide and 11 lines high, with the smallest and largest values on the axes; with one list, draws its numbers at the positions 0, 1, 2... Gives a text: `print(plot(losses))`.",
            "把点 (x, y) 画成文本图表，宽 50 列、高 11 行，坐标轴上标出最小值和最大值；只给一个列表时，把其中的数画在位置 0、1、2……上。返回文本：`print(plot(losses))`。",
        ),
        (
            "Counts how many numbers fall in each of `bars` intervals of the same width (10 if not given) and draws them as horizontal bars of text, with the interval and the count of each. Gives a text: `print(histogram(heights))`.",
            "统计落入 `bars` 个等宽区间（默认 10 个）中每个区间的数的个数，并画成水平的文本条形，标出每个区间及其计数。返回文本：`print(histogram(heights))`。",
        ),
        // crates/rythme-vm/src/builtins/http.rs: HTTP requests
        ("`{f}`: the names and the values of the headers are texts, not {got}", "`{f}`：请求头的名称和值都是文本，而不是 {got}"),
        (
            r#"for example: {{"content-type": "application/json" "x-api-key": key}}"#,
            r#"例如：{{"content-type": "application/json" "x-api-key": key}}"#,
        ),
        (
            "`{f}` is not available in the browser: the playground cannot make requests. Run the program on your computer: rythme file.ry",
            "`{f}` 在浏览器中不可用：playground 无法发出请求。请在你的电脑上运行程序：rythme file.ry",
        ),
        (r#"a web address starts with http:// or https://, not "{url}""#, r#"网址以 http:// 或 https:// 开头，而不是 "{url}""#),
        (
            "an address or a header cannot hold a line break or a control character, and a header name is a word without `:` or space",
            "网址或请求头不能包含换行符或控制字符，请求头名称是不含 `:` 和空格的单词",
        ),
        ("the server answered {code}: {shown}{more}", "服务器返回 {code}：{shown}{more}"),
        (
            "`{f}` needs the program `curl`, which comes with Windows 10, macOS and most Linux systems: install it (on Debian or Ubuntu: sudo apt install curl)",
            "`{f}` 需要 `curl` 程序，Windows 10、macOS 和大多数 Linux 系统都自带它：请安装（Debian 或 Ubuntu 上：sudo apt install curl）",
        ),
        (
            "server not found: {host} (no connection to the Internet, or a mistake in the address?)",
            "找不到服务器：{host}（没有连接互联网，还是地址写错了？）",
        ),
        ("could not connect to {host}: {said}", "无法连接到 {host}：{said}"),
        ("no answer from {host} in time (30 seconds)", "{host} 未能及时响应（30 秒）"),
        ("the secure connection (TLS) to {host} failed: {said}", "与 {host} 的安全连接（TLS）失败：{said}"),
        ("the request to {host} failed: {said}", "对 {host} 的请求失败：{said}"),
        ("The web: HTTP requests and servers", "网络：HTTP 请求与服务器"),
        (
            r#"Fetches a web address (http:// or https://): `Ok(text of the answer)`, or `Err(message)` when there is no network, the address is wrong, the server answers with an error (404...) or does not answer within 30 seconds. `headers` is a record of texts, like `{"accept": "application/json"}`. Uses the program curl; not available in the playground."#,
            r#"获取一个网址（http:// 或 https://）：返回 `Ok(响应文本)`；当没有网络、地址错误、服务器返回错误（404……）或 30 秒内没有响应时，返回 `Err(消息)`。`headers` 是由文本组成的记录，如 `{"accept": "application/json"}`。使用 curl 程序；在 playground 中不可用。"#,
        ),
        (
            r#"Sends a text (often JSON, made with `to_json`) to a web address and gives `Ok(text of the answer)` or `Err(message)`, like `http_get`. To call a web service or a language model: `http_post(url to_json(request) {"content-type": "application/json"})`. Keep keys out of your code: read them with `env`."#,
            r#"把文本（通常是用 `to_json` 生成的 JSON）发送到一个网址，像 `http_get` 一样返回 `Ok(响应文本)` 或 `Err(消息)`。调用网络服务或语言模型：`http_post(url to_json(request) {"content-type": "application/json"})`。不要把密钥写进代码：用 `env` 读取。"#,
        ),
        ("The result of a task: the call of an `async fn` starts the function and gives a Task at once; `await` waits until it is done and gives what it returned (an error in the task stops the program here). Tasks run at the same time, on other cores: start several, then await them. A task can be awaited again: it gives the same result.", "任务的结果：调用 `async fn` 会启动这个函数并立即给出一个 Task；`await` 等到它完成，并给出函数返回的值（任务中的错误会让程序在这里停止）。任务在其他核心上同时运行：先启动几个，再等待它们。一个任务可以再次等待：它给出相同的结果。"),
        ("The results of a list of tasks (calls of `async fn`), in the order of the list, once all are done: the tasks run at the same time, so the whole takes about as long as the slowest one.", "一个任务列表（`async fn` 的调用）的结果，按列表的顺序，在全部完成后给出：这些任务同时运行，所以总用时大约等于最慢的那个。"),
        ("Waits for a task, but no longer than this number of seconds: `Ok(result)`, or `Err(message)` when the task is not finished in time; it is then cancelled. An error in the task stops the program here, like `await`.", "等待一个任务，但不超过这个秒数：给出 `Ok(结果)`；如果任务没有按时完成，则给出 `Err(消息)`，并取消该任务。任务中的错误会让程序在这里停止，和 `await` 一样。"),
        ("The result of the first task of a list that is finished; the others are cancelled. To ask the same thing to several servers and keep the quickest answer. When several are finished, the first in the list.", "给出列表中最先完成的任务的结果；其他任务会被取消。可以向几个服务器请求同样的内容，保留最快的响应。如果有几个已经完成，取列表中的第一个。"),
        ("Asks a task to stop, with the tasks it started: it stops at its next call or turn of a loop, and what it waits for (`sleep`, a request, a program) is stopped at once. Nothing happens when it is finished. A cancelled task has no result: `await` on it is an error, `await_for` gives an `Err`.", "要求一个任务停止，连同它启动的任务：它会在下一次调用或下一轮循环时停止，而它正在等待的东西（`sleep`、请求、程序）会立刻停止。如果它已经完成，什么也不会发生。被取消的任务没有结果：此时 `await` 是一个错误，`await_for` 给出 `Err`。"),
        // docs/exercises: the exercises about artificial intelligence (31 to 36)
        ("31-vectors", "31-vectors"),
        (
            r#"# Exercise 31 · Points as vectors  ★☆☆
#
# In machine learning, an example is a list of numbers: a vector. The
# built-in functions `vector_add`, `vector_sub`, `vector_scale`, `dot` and
# `norm` work on them, and always give Floats.
#   vector_sub([5 5] [1 2])     # [4.0 3.0]
#   norm([3 4])                   # 5.0
#
# Statement
#   - `distance(a b)`: the distance between the points a and b (the length
#     of the vector from one to the other);
#   - `midpoint(a b)`: the point halfway between a and b;
#   - `closest(points p)`: the point of the list nearest to p.
#
# Hints
#   1. `distance` is the `norm` of a difference.
#   2. Halfway: add the two points, then scale by 0.5.
#   3. `min_by(list f)` gives the element for which f is the smallest.
#
# Check your work:  rythme exercise check 31-vectors.ry
#              or:  rythme test 31-vectors.ry

fn distance(a b) = fail("to do")

fn midpoint(a b) = fail("to do")

fn closest(points p) = fail("to do")

# --- Tests (do not change them) ---

test "distance"
  assert_eq(distance([0 0] [3 4]) 5.0)
  assert_eq(distance([1 1 1] [1 1 1]) 0.0)
end

test "midpoint"
  assert_eq(midpoint([0 0] [4 2]) [2.0 1.0])
  assert_eq(midpoint([-1 3] [1 3]) [0.0 3.0])
end

test "closest"
  assert_eq(closest([[0 0] [5 5] [9 1]] [6 4]) [5 5])
  assert_eq(closest([[2 2]] [100 -100]) [2 2])
end
"#,
            r#"# 练习 31 · 把点当作向量  ★☆☆
#
# 在机器学习中，一个样本就是一个数字列表：一个向量。内置函数
# `vector_add`、`vector_sub`、`vector_scale`、`dot` 和 `norm` 处理向量，
# 结果总是 Float。
#   vector_sub([5 5] [1 2])     # [4.0 3.0]
#   norm([3 4])                   # 5.0
#
# 题目
#   - `distance(a b)`：点 a 和点 b 之间的距离（从一个点到另一个点的向量
#     的长度）；
#   - `midpoint(a b)`：a 和 b 正中间的点；
#   - `closest(points p)`：列表中离 p 最近的点。
#
# 提示
#   1. `distance` 就是差的 `norm`。
#   2. 正中间：把两个点相加，再乘以 0.5。
#   3. `min_by(list f)` 给出使 f 最小的元素。
#
# 检查你的作业：  rythme exercise check 31-vectors.ry
#           或：  rythme test 31-vectors.ry

fn distance(a b) = fail("待完成")

fn midpoint(a b) = fail("待完成")

fn closest(points p) = fail("待完成")

# --- 测试（请不要修改）---

test "距离"
  assert_eq(distance([0 0] [3 4]) 5.0)
  assert_eq(distance([1 1 1] [1 1 1]) 0.0)
end

test "中点"
  assert_eq(midpoint([0 0] [4 2]) [2.0 1.0])
  assert_eq(midpoint([-1 3] [1 3]) [0.0 3.0])
end

test "最近的点"
  assert_eq(closest([[0 0] [5 5] [9 1]] [6 4]) [5 5])
  assert_eq(closest([[2 2]] [100 -100]) [2 2])
end
"#,
        ),
        ("32-statistics", "32-statistics"),
        (
            r#"# Exercise 32 · Statistics on data  ★★☆
#
# Before learning from data, look at it. `stats(xs)` gives a record with the
# count, the mean, the median, the standard deviation, the min and the max:
#   stats([2 4 4 4 5 5 7 9]).mean       # 5.0
#   stats([2 4 4 4 5 5 7 9]).std_dev    # 2.0
#
# Statement
#   - `standardize(xs)`: each number becomes its distance to the mean,
#     counted in standard deviations: (x - mean) / std_dev;
#   - `outliers(xs)`: the numbers more than 2 standard deviations away from
#     the mean, in their order;
#   - `accuracy(predictions answers)`: the share (from 0.0 to 1.0) of the
#     predictions equal to the answer at the same position.
#
# Hints
#   1. Compute `stats(xs)` once, give it a name, then `map`.
#   2. `abs` gives the distance whatever the side.
#   3. `zip(a b)` pairs the elements; `count` counts those that are right.
#
# Check your work:  rythme exercise check 32-statistics.ry
#              or:  rythme test 32-statistics.ry

fn standardize(xs) = fail("to do")

fn outliers(xs) = fail("to do")

fn accuracy(predictions answers) = fail("to do")

# --- Tests (do not change them) ---

test "standardize"
  assert_eq(standardize([2 4 4 4 5 5 7 9]) [-1.5 -0.5 -0.5 -0.5 0.0 0.0 1.0 2.0])
end

test "outliers"
  assert_eq(outliers([10 11 9 10 10 12 10 9 11 10 50]) [50])
  assert_eq(outliers([1 2 3]) [])
end

test "accuracy"
  assert_eq(accuracy(["cat" "dog" "cat" "cat"] ["cat" "dog" "dog" "cat"]) 0.75)
  assert_eq(accuracy([1 0] [0 1]) 0.0)
end
"#,
            r#"# 练习 32 · 数据的统计  ★★☆
#
# 从数据中学习之前，先看看数据。`stats(xs)` 给出一个记录，包含个数、平均
# 值、中位数、标准差、最小值和最大值：
#   stats([2 4 4 4 5 5 7 9]).mean       # 5.0
#   stats([2 4 4 4 5 5 7 9]).std_dev    # 2.0
#
# 题目
#   - `standardize(xs)`：每个数变成它到平均值的距离，以标准差为单位：
#     (x - 平均值) / 标准差；
#   - `outliers(xs)`：离平均值超过 2 个标准差的数，保持原来的顺序；
#   - `accuracy(predictions answers)`：预测与同一位置的答案相等的比例
#     （从 0.0 到 1.0）。
#
# 提示
#   1. 只计算一次 `stats(xs)`，给它起个名字，然后用 `map`。
#   2. `abs` 给出距离，不管在哪一边。
#   3. `zip(a b)` 把元素配成对；`count` 数出正确的个数。
#
# 检查你的作业：  rythme exercise check 32-statistics.ry
#           或：  rythme test 32-statistics.ry

fn standardize(xs) = fail("待完成")

fn outliers(xs) = fail("待完成")

fn accuracy(predictions answers) = fail("待完成")

# --- 测试（请不要修改）---

test "标准化"
  assert_eq(standardize([2 4 4 4 5 5 7 9]) [-1.5 -0.5 -0.5 -0.5 0.0 0.0 1.0 2.0])
end

test "离群值"
  assert_eq(outliers([10 11 9 10 10 12 10 9 11 10 50]) [50])
  assert_eq(outliers([1 2 3]) [])
end

test "准确率"
  assert_eq(accuracy(["猫" "狗" "猫" "猫"] ["猫" "狗" "狗" "猫"]) 0.75)
  assert_eq(accuracy([1 0] [0 1]) 0.0)
end
"#,
        ),
        ("33-neurons", "33-neurons"),
        (
            r#"# Exercise 33 · An artificial neuron  ★★☆
#
# A neuron multiplies each input by a weight, adds them up with a bias, and
# passes the sum through an activation function such as `sigmoid`, which
# gives a number between 0 and 1.
#   sigmoid(0)                     # 0.5
#   dot([1 2] [3 4])            # 11.0
#
# Statement
#   - `neuron(weights bias inputs)`: sigmoid(weights · inputs + bias);
#   - `fires(weights bias inputs)`: true when the neuron gives 0.5 or more;
#   - `layer(matrix biases inputs)`: a layer of neurons, one per row of the
#     matrix (its weights) and per bias: the list of their outputs.
#
# Hints
#   1. `dot` gives the weighted sum.
#   2. `matmul(matrix inputs)` computes every weighted sum of a layer at
#      once; `vector_add` adds the biases; `map` applies `sigmoid`.
#
# Check your work:  rythme exercise check 33-neurons.ry
#              or:  rythme test 33-neurons.ry

fn neuron(weights bias inputs) = fail("to do")

fn fires(weights bias inputs) = fail("to do")

fn layer(matrix biases inputs) = fail("to do")

# --- Tests (do not change them) ---

test "neuron"
  assert_eq(neuron([1 -1] 0 [2 2]) 0.5)
  assert_eq(round(neuron([2 1] -1 [1 1]) 3) 0.881)
end

test "a neuron that computes AND"
  assert(fires([10 10] -15 [1 1]))
  assert(not fires([10 10] -15 [1 0]))
  assert(not fires([10 10] -15 [0 0]))
end

test "layer"
  outputs = layer([[1 -1] [1 1]] [0 1] [2 2])
  assert_eq(map(outputs fn(x) = round(x 3)) [0.5 0.993])
end
"#,
            r#"# 练习 33 · 人工神经元  ★★☆
#
# 神经元把每个输入乘以一个权重，加上偏置后求和，再把和送入激活函数，例如
# `sigmoid`，它给出 0 到 1 之间的数。
#   sigmoid(0)                     # 0.5
#   dot([1 2] [3 4])            # 11.0
#
# 题目
#   - `neuron(weights bias inputs)`：sigmoid(weights · inputs + bias)；
#   - `fires(weights bias inputs)`：神经元给出 0.5 或更大时为 true；
#   - `layer(matrix biases inputs)`：一层神经元，矩阵的每一行（它的权重）
#     和每个偏置对应一个神经元：给出它们的输出列表。
#
# 提示
#   1. `dot` 给出加权和。
#   2. `matmul(matrix inputs)` 一次算出一层的所有加权和；`vector_add` 加上
#      偏置；`map` 应用 `sigmoid`。
#
# 检查你的作业：  rythme exercise check 33-neurons.ry
#           或：  rythme test 33-neurons.ry

fn neuron(weights bias inputs) = fail("待完成")

fn fires(weights bias inputs) = fail("待完成")

fn layer(matrix biases inputs) = fail("待完成")

# --- 测试（请不要修改）---

test "神经元"
  assert_eq(neuron([1 -1] 0 [2 2]) 0.5)
  assert_eq(round(neuron([2 1] -1 [1 1]) 3) 0.881)
end

test "计算“与”的神经元"
  assert(fires([10 10] -15 [1 1]))
  assert(not fires([10 10] -15 [1 0]))
  assert(not fires([10 10] -15 [0 0]))
end

test "层"
  outputs = layer([[1 -1] [1 1]] [0 1] [2 2])
  assert_eq(map(outputs fn(x) = round(x 3)) [0.5 0.993])
end
"#,
        ),
        ("34-gradient-descent", "34-gradient-descent"),
        (
            r#"# Exercise 34 · Going down the slope  ★★☆
#
# A model learns by making its error smaller: it follows the slope of the
# error downwards, one small step at a time. That is gradient descent.
#   derivative(fn(x) = x * x 3)                      # 6.0, the slope at 3
#   gradient(fn([x y]) = x * x + y * y [1 2])      # [2.0 4.0]
#
# Statement
#   - `step(f x rate)`: one step down from x: x - rate × (slope of f at x);
#   - `descend(f x rate steps)`: that many steps from x, one after the
#     other; the point reached;
#   - `descend_all(f xs rate steps)`: the same with several numbers: each
#     step is xs - rate × (gradient of f at xs).
#
# Hints
#   1. `descend` calls itself with one step less, until 0 (or use `fold`
#      over `1..steps`).
#   2. `vector_sub` and `vector_scale` work on the list of numbers.
#
# Check your work:  rythme exercise check 34-gradient-descent.ry
#              or:  rythme test 34-gradient-descent.ry

fn step(f x rate) = fail("to do")

fn descend(f x rate steps) = fail("to do")

fn descend_all(f xs rate steps) = fail("to do")

# --- Tests (do not change them) ---

fn parabola(x) = (x - 3) ** 2

test "one step"
  assert_eq(step(parabola 0 0.5) 3.0)
  assert_eq(step(parabola 1 0.25) 2.0)
end

test "down to the bottom"
  assert_eq(round(descend(parabola 0 0.1 100) 4) 3.0)
  assert_eq(descend(parabola 10 0.1 0) 10)
end

test "several numbers"
  bowl = fn([x y]) = (x - 1) ** 2 + (y + 2) ** 2
  assert_eq(map(descend_all(bowl [0 0] 0.1 100) fn(v) = round(v 4)) [1.0 -2.0])
end
"#,
            r#"# 练习 34 · 沿着斜坡往下走  ★★☆
#
# 模型通过让误差变小来学习：它沿着误差的斜坡往下走，每次走一小步。这就是
# 梯度下降。
#   derivative(fn(x) = x * x 3)                      # 6.0，在 3 处的斜率
#   gradient(fn([x y]) = x * x + y * y [1 2])      # [2.0 4.0]
#
# 题目
#   - `step(f x rate)`：从 x 往下走一步：x - rate × (f 在 x 处的斜率)；
#   - `descend(f x rate steps)`：从 x 出发一步接一步地走这么多步；给出
#     到达的点；
#   - `descend_all(f xs rate steps)`：多个数时也一样：每一步得到
#     xs - rate × (f 在 xs 处的梯度)。
#
# 提示
#   1. `descend` 用少一步的参数调用自己，直到 0（或者对 `1..steps` 用
#      `fold`）。
#   2. `vector_sub` 和 `vector_scale` 处理数字列表。
#
# 检查你的作业：  rythme exercise check 34-gradient-descent.ry
#           或：  rythme test 34-gradient-descent.ry

fn step(f x rate) = fail("待完成")

fn descend(f x rate steps) = fail("待完成")

fn descend_all(f xs rate steps) = fail("待完成")

# --- 测试（请不要修改）---

fn parabola(x) = (x - 3) ** 2

test "一步"
  assert_eq(step(parabola 0 0.5) 3.0)
  assert_eq(step(parabola 1 0.25) 2.0)
end

test "走到最低处"
  assert_eq(round(descend(parabola 0 0.1 100) 4) 3.0)
  assert_eq(descend(parabola 10 0.1 0) 10)
end

test "多个数"
  bowl = fn([x y]) = (x - 1) ** 2 + (y + 2) ** 2
  assert_eq(map(descend_all(bowl [0 0] 0.1 100) fn(v) = round(v 4)) [1.0 -2.0])
end
"#,
        ),
        ("35-nearest-neighbours", "35-nearest-neighbours"),
        (
            r#"# Exercise 35 · Nearest neighbours  ★★★
#
# To guess the label of a new point, look at the k known examples closest to
# it, and take the label most of them have. Each example is a record:
#   {point: [1.0 2.0] label: "red"}
#
# Statement
#   - `neighbours(examples point k)`: the k examples nearest to the point,
#     from the nearest;
#   - `majority(labels)`: the label that comes most often (the first one to
#     reach that count, in the order of the list, when several tie);
#   - `classify(examples point k)`: the label most of the k nearest
#     neighbours have.
#
# Hints
#   1. `sort_by` with the distance (`norm(vector_sub(a b))`), then `take`.
#   2. `count(labels fn(l) = l == label)` counts one label; `max_by` keeps
#      the first of the largest.
#
# Check your work:  rythme exercise check 35-nearest-neighbours.ry
#              or:  rythme test 35-nearest-neighbours.ry

fn neighbours(examples point k) = fail("to do")

fn majority(labels) = fail("to do")

fn classify(examples point k) = fail("to do")

# --- Tests (do not change them) ---

garden = [
  {point: [1 1] label: "red"}
  {point: [1 2] label: "red"}
  {point: [2 1] label: "red"}
  {point: [8 8] label: "blue"}
  {point: [9 8] label: "blue"}
  {point: [5 5] label: "blue"}
]

test "neighbours"
  assert_eq(neighbours(garden [0 0] 2) |> map(fn(e) = e.point) [[1 1] [1 2]])
  assert_eq(len(neighbours(garden [0 0] 10)) 6)
end

test "majority"
  assert_eq(majority(["a" "b" "b" "c"]) "b")
  assert_eq(majority(["x" "y"]) "x")
end

test "classify"
  assert_eq(classify(garden [2 2] 3) "red")
  assert_eq(classify(garden [7 7] 3) "blue")
  assert_eq(classify(garden [4 4] 1) "blue")
end
"#,
            r#"# 练习 35 · 最近邻  ★★★
#
# 要猜一个新点的标签，就看离它最近的 k 个已知样本，取其中大多数样本的标
# 签。每个样本是一个记录：
#   {point: [1.0 2.0] label: "红"}
#
# 题目
#   - `neighbours(examples point k)`：离该点最近的 k 个样本，从最近的
#     开始；
#   - `majority(labels)`：出现最多的标签（并列时，按列表顺序取最先达到这个
#     次数的标签）；
#   - `classify(examples point k)`：k 个最近邻中大多数的标签。
#
# 提示
#   1. 用 `sort_by` 按距离排序（`norm(vector_sub(a b))`），然后 `take`。
#   2. `count(labels fn(l) = l == label)` 数出一个标签的次数；`max_by`
#      保留最大者中的第一个。
#
# 检查你的作业：  rythme exercise check 35-nearest-neighbours.ry
#           或：  rythme test 35-nearest-neighbours.ry

fn neighbours(examples point k) = fail("待完成")

fn majority(labels) = fail("待完成")

fn classify(examples point k) = fail("待完成")

# --- 测试（请不要修改）---

garden = [
  {point: [1 1] label: "红"}
  {point: [1 2] label: "红"}
  {point: [2 1] label: "红"}
  {point: [8 8] label: "蓝"}
  {point: [9 8] label: "蓝"}
  {point: [5 5] label: "蓝"}
]

test "邻居"
  assert_eq(neighbours(garden [0 0] 2) |> map(fn(e) = e.point) [[1 1] [1 2]])
  assert_eq(len(neighbours(garden [0 0] 10)) 6)
end

test "多数"
  assert_eq(majority(["a" "b" "b" "c"]) "b")
  assert_eq(majority(["x" "y"]) "x")
end

test "分类"
  assert_eq(classify(garden [2 2] 3) "红")
  assert_eq(classify(garden [7 7] 3) "蓝")
  assert_eq(classify(garden [4 4] 1) "蓝")
end
"#,
        ),
        ("36-minimax", "36-minimax"),
        (
            r#"# Exercise 36 · Playing perfectly: minimax  ★★★
#
# A game of Nim: there are n matches on the table; each player in turn takes
# 1, 2 or 3 of them, and whoever takes the last match wins. Minimax decides
# who wins with perfect play by imagining every move: the player to move
# wins if one of their moves leaves the other player in a losing position.
#
# Statement
#   - `moves(n)`: the possible numbers of matches to take (1, 2 or 3, but no
#     more than n);
#   - `wins(n)`: true when the player to move can always win from n matches
#     (with 0 matches left, the player to move has already lost);
#   - `best_move(n)`: `Some(m)`, where m is the smallest move that wins, or
#     `None` when every move loses.
#
# Hints
#   1. `filter(1..3 ...)` keeps the moves allowed.
#   2. `wins(n)`: is there `any` move after which the other player does
#      not win?
#   3. `find` gives the first element that fits, as an Option.
#
# Check your work:  rythme exercise check 36-minimax.ry
#              or:  rythme test 36-minimax.ry

fn moves(n) = fail("to do")

fn wins(n) = fail("to do")

fn best_move(n) = fail("to do")

# --- Tests (do not change them) ---

test "moves"
  assert_eq(moves(10) [1 2 3])
  assert_eq(moves(2) [1 2])
  assert_eq(moves(0) [])
end

test "who wins"
  assert_eq(map(0..8 wins) [false true true true false true true true false])
end

test "best move"
  assert_eq(best_move(5) Some(1))
  assert_eq(best_move(7) Some(3))
  assert_eq(best_move(8) None)
end
"#,
            r#"# 练习 36 · 完美地下棋：极小化极大  ★★★
#
# 一局 Nim 游戏：桌上有 n 根火柴；两名玩家轮流拿走 1、2 或 3 根，拿走最后
# 一根火柴的人获胜。极小化极大算法通过设想每一种走法来判断完美对局时谁会
# 赢：如果轮到的玩家有一种走法能让对手陷入必输的局面，他就会赢。
#
# 题目
#   - `moves(n)`：可以拿走的火柴数（1、2 或 3，但不超过 n）；
#   - `wins(n)`：轮到的玩家面对 n 根火柴总能获胜时为 true（没有火柴时，
#     轮到的玩家已经输了）；
#   - `best_move(n)`：`Some(m)`，m 是能获胜的最小走法；如果每种走法都会
#     输，则为 `None`。
#
# 提示
#   1. `filter(1..3 ...)` 保留允许的走法。
#   2. `wins(n)`：是否存在一种走法（`any`），走完后对手不能获胜？
#   3. `find` 给出第一个符合条件的元素，作为 Option。
#
# 检查你的作业：  rythme exercise check 36-minimax.ry
#           或：  rythme test 36-minimax.ry

fn moves(n) = fail("待完成")

fn wins(n) = fail("待完成")

fn best_move(n) = fail("待完成")

# --- 测试（请不要修改）---

test "走法"
  assert_eq(moves(10) [1 2 3])
  assert_eq(moves(2) [1 2])
  assert_eq(moves(0) [])
end

test "谁赢"
  assert_eq(map(0..8 wins) [false true true true false true true true false])
end

test "最佳走法"
  assert_eq(best_move(5) Some(1))
  assert_eq(best_move(7) Some(3))
  assert_eq(best_move(8) None)
end
"#,
        ),
        // crates/rythme-vm/src/help.rs: rythme help ml
        (
            r#"MACHINE LEARNING AND AI

A vector is a list of numbers, a matrix a list of rows of the same length.
These functions never change them: they give new lists, always of Floats.

Vectors and matrices
  dot([1 2] [3 4])            # 11.0
  norm([3 4])                   # 5.0, the length
  vector_add(a b)  vector_sub(a b)  vector_mul(a b)   # number by number
  vector_scale([1 2] 3)        # [3.0 6.0]
  matmul(m n)  matmul(m v)     # product of matrices, or matrix by vector
  transpose(m)  shape(m)  zeros(2 3)  ones(2)  identity_matrix(3)
  zip_with(xs ys f)            # f on the pairs, for anything else

Neurons
  sigmoid(x)  tanh(x)  relu(x)   softmax(scores)   # scores into probabilities

Statistics
  stats(xs)                      # {count mean median std_dev min max}
  variance(xs)  percentile(xs 90)  argmax(xs)  argmin(xs)
  normalize(xs)                  # from 0.0 (smallest) to 1.0 (largest)

Chance, the same on every run after random_seed(n)
  random_normal(0 1)  random_choice_weighted(xs weights)
  train_test_split(examples 0.8)    # {train test}

Slopes, for gradient descent (central differences, about 9 digits)
  derivative(fn(x) = x * x 3)               # 6.0
  gradient(fn([x y]) = x * x + y [2 5])   # [4.0 1.0]

Charts as text
  print(plot(losses))  print(plot(xs ys))  print(histogram(heights))

The web and language models
  http_get(url)  http_post(url body headers)   # Ok(text) or Err(message)
  http_request("PUT" url {body: "..."})        # any method
  Keep API keys out of the code: env("API_KEY").

A mistake of shape names both shapes ("cannot multiply a 2×3 matrix by a
2×2 matrix"). Programs to read: the examples linear_regression, perceptron,
xor_network, kmeans, knn, naive_bayes, markov, tictactoe, pathfinding and
genetic; exercises 31 to 36 (rythme exercise list)."#,
            r#"机器学习与人工智能

向量是数字列表，矩阵是由等长的行组成的列表。这些函数从不改变它们：总是给出
新的列表，元素都是 Float。

向量和矩阵
  dot([1 2] [3 4])            # 11.0
  norm([3 4])                   # 5.0，长度
  vector_add(a b)  vector_sub(a b)  vector_mul(a b)   # 逐个数字计算
  vector_scale([1 2] 3)        # [3.0 6.0]
  matmul(m n)  matmul(m v)     # 矩阵乘积，或矩阵乘向量
  transpose(m)  shape(m)  zeros(2 3)  ones(2)  identity_matrix(3)
  zip_with(xs ys f)            # 对每一对调用 f，用于其他一切运算

神经元
  sigmoid(x)  tanh(x)  relu(x)   softmax(scores)   # 把分数变成概率

统计
  stats(xs)                      # {count mean median std_dev min max}
  variance(xs)  percentile(xs 90)  argmax(xs)  argmin(xs)
  normalize(xs)                  # 从 0.0（最小）到 1.0（最大）

随机，在 random_seed(n) 之后每次运行都相同
  random_normal(0 1)  random_choice_weighted(xs weights)
  train_test_split(examples 0.8)    # {train test}

斜率，用于梯度下降（中心差分，约 9 位有效数字）
  derivative(fn(x) = x * x 3)               # 6.0
  gradient(fn([x y]) = x * x + y [2 5])   # [4.0 1.0]

文本图表
  print(plot(losses))  print(plot(xs ys))  print(histogram(heights))

网络与语言模型
  http_get(url)  http_post(url body headers)   # Ok(文本) 或 Err(消息)
  http_request("PUT" url {body: "..."})        # 任意方法
  不要把 API 密钥写进代码：用 env("API_KEY")。

形状错误会同时给出两个形状（“无法将一个 2×3 矩阵乘以一个 2×2 矩阵”）。
可以阅读的程序：示例 linear_regression、perceptron、xor_network、kmeans、
knn、naive_bayes、markov、tictactoe、pathfinding 和 genetic；练习 31 到 36
（rythme exercise list）。"#,
        ),
        // Types with parameters: crates/rythme-vm/src/check/annot.rs, crates/rythme-vm/src/help.rs, src/lsp/features.rs, crates/rythme-syntax/src/parser.rs
        ("the type variable `{name}` appears twice in `{ty}`", "类型变量 `{name}` 在 `{ty}` 中出现了两次"),
        ("give each one its own letter: `type Pair(a b)`", "给每个类型变量一个自己的字母：`type Pair(a b)`"),
        ("`{name}` cannot be a type variable: a type variable is one lowercase letter", "`{name}` 不能作为类型变量：类型变量是一个小写字母"),
        ("write one letter, like `{letter}`, here and in the fields", "写一个字母，比如 `{letter}`，这里和字段中都要改"),
        ("`{v}` is not a parameter of `{ty}`", "`{v}` 不是 `{ty}` 的参数"),
        ("not among `{header}`", "不在 `{header}` 之中"),
        ("add it to the parameters of the type: `type {with} = ...`", "把它加到类型的参数中：`type {with} = ...`"),
        ("`{name}` takes {count} types: `{example}`", "`{name}` 接受 {count} 个类型：`{example}`"),
        ("A whole number, as large as needed: `42`, `-7`.", "一个整数，要多大有多大：`42`、`-7`。"),
        ("A decimal number: `3.14`, `2.0`.", "一个小数：`3.14`、`2.0`。"),
        ("A text: `\"hello\"`.", "一个文本：`\"你好\"`。"),
        ("`true` or `false`.", "`true` 或 `false`。"),
        ("`()`: what a function gives when it gives nothing, like `print`.", "`()`：不给出任何东西的函数所给出的值，比如 `print`。"),
        ("A value that is only its name: `:ok`, `:error`.", "只是自己名字的值：`:ok`、`:error`。"),
        ("A list whose elements all have the type between parentheses; `List` alone: any list.", "元素都具有括号中类型的列表；单独的 `List`：任意列表。"),
        ("A set of values of this type: `set([1 2])`.", "这个类型的值的集合：`set([1 2])`。"),
        ("A dictionary: keys of the first type, values of the second.", "一个字典：键是第一个类型，值是第二个类型。"),
        ("`Some(value)` or `None`: a value that may be missing.", "`Some(value)` 或 `None`：可能缺失的值。"),
        ("`Ok(value)` or `Err(error)`: the result of what may fail.", "`Ok(value)` 或 `Err(error)`：可能失败的操作的结果。"),
        ("Any record; `{{name: Text}}` is a record with at least these fields.", "任意记录；`{{name: Text}}` 是至少有这些字段的记录。"),
        ("Any function; `fn(Int) -> Int` is a function with these types.", "任意函数；`fn(Int) -> Int` 是具有这些类型的函数。"),
        ("A type of Rythme: `rythme help types`", "Rythme 的一个类型：`rythme help types`"),
        ("type variable", "类型变量"),
        ("used file", "被使用的文件"),
        ("a type variable, like `a`", "一个类型变量，比如 `a`"),
        ("a type without parameters is written without parentheses: `type {name} = ...`", "没有参数的类型写的时候不带括号：`type {name} = ...`"),
        ("the parameters of a type are type variables, one lowercase letter each: `type Box(a) = Box(value: a)`", "类型的参数是类型变量，每个都是一个小写字母：`type Box(a) = Box(value: a)`"),
        // crates/rythme-vm/src/help/more.rs, crates/rythme-vm/src/help/notes.rs: blocks at the end of the help topics
        (
            r#"A function keeps nothing from one call to the next, and cannot change the
names around it (an `if` or a loop can): the caller keeps the new value
  fn next(n) = n + 1
  n = next(0)
  n = next(n)                    # 2"#,
            r#"函数在两次调用之间什么也不保留，也不能改变它周围的名字（`if` 或循环可以）：
由调用它的代码保存新值
  fn next(n) = n + 1
  n = next(0)
  n = next(n)                    # 2"#,
        ),
        (
            r#"JSON from a file, and what is deep inside
  read_file("data.json")         # Ok(the text to give to parse_json), or Err(why)
  dig(data ["user" "age"])       # Some(36), or None if one of them is missing

A field that may be missing, or null (null is read as None)
  match get(data "age")
    None | Some(None) -> 0
    Some(age) -> age
  end"#,
            r#"从文件读取 JSON，以及读取深处的内容
  read_file("data.json")         # Ok(可以交给 parse_json 的文本)，或 Err(原因)
  dig(data ["user" "age"])       # Some(36)，其中任何一个缺失时为 None

可能缺失或者为 null 的字段（null 读取后是 None）
  match get(data "age")
    None | Some(None) -> 0
    Some(age) -> age
  end"#,
        ),
        ("A file of the folder above: `use ../model`, then `model.name`.", "上一级文件夹中的文件：`use ../model`，然后 `model.name`。"),
        (
            r#"Change one field: a value of your type is built again, with its constructor
  type Item = Item(name qty)
  i = Item("pen" 1)
  i = Item(i.name 2)

Use a record for data whose fields change ({..item qty: 2}), and a type when
a value has several possible shapes."#,
            r#"改变一个字段：用构造器重新创建你自己类型的值
  type Item = Item(name qty)
  i = Item("pen" 1)
  i = Item(i.name 2)

如果数据的字段会改变，请使用记录（{..item qty: 2}）；如果一个值可能有几种
不同的形状，请使用类型。"#,
        ),
        (
            r#"Start empty, then add
  counts = dict()                 # {} is an empty record, not a dict
  counts = put(counts "a" 1)
  unwrap_or(get(counts "b") 0)    # 0: the value, or this one if it is missing"#,
            r#"从空字典开始，然后添加
  counts = dict()                 # {} 是空记录，不是字典
  counts = put(counts "a" 1)
  unwrap_or(get(counts "b") 0)    # 0：键对应的值，没有这个键时用 0"#,
        ),
        (
            r#"Compare and sort
  days_between(a b) > 0           # b is after a
  sort_by(dates format_date)      # from the oldest to the newest"#,
            r#"比较和排序
  days_between(a b) > 0           # b 在 a 之后
  sort_by(dates format_date)      # 从最早到最晚"#,
        ),
        (
            r#"Sort records by one of their fields
  sort_by(people fn(p) = p.age)   # sort_by_desc: from the largest"#,
            r#"按某个字段给记录排序
  sort_by(people fn(p) = p.age)   # sort_by_desc：从大到小"#,
        ),
        (
            r#"Divide
  7 / 2                          # 3.5: always a Float
  7 // 2   7 % 2                 # 3   1: in whole numbers, and what is left"#,
            r#"除法
  7 / 2                          # 3.5：总是 Float
  7 // 2   7 % 2                 # 3   1：整数除法，以及余数"#,
        ),
        (
            r#"Sort with a function
  a.sort((x, y) => x.age - y.age)   sort_by(a fn(x) = x.age)"#,
            r#"用函数排序
  a.sort((x, y) => x.age - y.age)   sort_by(a fn(x) = x.age)"#,
        ),
        (
            r#"Some functions give an Option, `Some(value)` or `None` (first, last, find, get,
index_of), or a Result, `Ok(value)` or `Err(why)` (parse_int, read_file). Take
the value out before using it:
Wrong:   parse_int("3") * 2
Right:   unwrap_or(parse_int("3") 0) * 2     (0 after a failure)
Right:   match parse_int("3")                (both cases)
           Ok(n) -> print(n * 2)
           Err(why) -> print(why)
         end
In a function, `parse_int(t)?` takes the value, or returns the Err at once."#,
            r#"有些函数给出 Option，即 `Some(value)` 或 `None`（first、last、find、get、
index_of），或者给出 Result，即 `Ok(value)` 或 `Err(why)`（parse_int、
read_file）。使用之前请先取出里面的值：
错误：   parse_int("3") * 2
正确：   unwrap_or(parse_int("3") 0) * 2     （失败时为 0）
正确：   match parse_int("3")                （处理两种情况）
           Ok(n) -> print(n * 2)
           Err(why) -> print(why)
         end
在函数中，`parse_int(t)?` 会取出值，或者立刻返回 Err。"#,
        ),
        (
            r#"A range includes its end, so `0..len(xs)` goes one position too far:
Wrong:   for i in 0..len(xs) do print(xs[i])
Right:   for i in 0..len(xs) - 1 do print(xs[i])
Simpler: for x in xs do print(x)"#,
            r#"范围包括它的终点，所以 `0..len(xs)` 会多走一个位置：
错误：   for i in 0..len(xs) do print(xs[i])
正确：   for i in 0..len(xs) - 1 do print(xs[i])
更简单： for x in xs do print(x)"#,
        ),
        (
            r#"To read every line until the end, use `input_lines()`: it gives
`Ok(list of lines)`."#,
            r#"要读取直到结尾的所有行，请用 `input_lines()`：它给出
`Ok(由各行组成的列表)`。"#,
        ),
        (
            r#"Decimal numbers are written with a point. To accept a comma too ("45,50"):
  float(replace(t "," "."))"#,
            r#"小数用点号书写。如果也要接受逗号（"45,50"）：
  float(replace(t "," "."))"#,
        ),
        // src/index.rs, src/packages.rs, src/project.rs, src/manifest.rs, crates/rythme-vm/src/help.rs: the package index
        ("the address is empty", "地址是空的"),
        ("`{a}` is not an address that Rythme accepts: no spaces, and no `-` at the start", "`{a}` 不是 Rythme 接受的地址：不能有空格，开头也不能是 `-`"),
        ("Rythme downloads packages only with `https://`, `ssh://` or from this computer (`file://`), not with `{other}`", "Rythme 只通过 `https://`、`ssh://` 或从这台电脑（`file://`）下载包，不用 `{other}`"),
        ("`{a}` is not the address of a repository: write `https://...`, `ssh://...` or `file://...`", "`{a}` 不是仓库的地址：请写 `https://...`、`ssh://...` 或 `file://...`"),
        ("there is no public registry of packages for now", "目前没有公共的包注册表"),
        ("neither `rythme.toml` nor the variable RYTHME_REGISTRY chooses a registry", "`rythme.toml` 和变量 RYTHME_REGISTRY 都没有指定注册表"),
        ("without a registry, a package comes from git or from a folder, in `rythme.toml`:\n[dependencies]\nmathlib = {{ git = \"https://github.com/someone/mathlib\", tag = \"v1.0.0\" }}\ntools = {{ path = \"../tools\" }}", "没有注册表时，包来自 git 或文件夹，在 `rythme.toml` 中写：\n[dependencies]\nmathlib = {{ git = \"https://github.com/someone/mathlib\", tag = \"v1.0.0\" }}\ntools = {{ path = \"../tools\" }}"),
        ("to use a registry, write `registry = \"https://packages.example.org\"` at the top of `rythme.toml`, with its address, or set the variable RYTHME_REGISTRY (see `rythme help packages`)", "要使用注册表，请在 `rythme.toml` 顶部写 `registry = \"https://packages.example.org\"`（换成它的地址），或设置变量 RYTHME_REGISTRY（见 `rythme help packages`）"),
        ("set by `index` in `rythme.toml`", "由 `rythme.toml` 中的 `index` 指定"),
        ("set by the variable RYTHME_INDEX", "由变量 RYTHME_INDEX 指定"),
        ("`{url}` is not a package index: it has no folder `packages`", "`{url}` 不是包索引：它没有 `packages` 文件夹"),
        ("an index holds one file per package, like `packages/mathlib.toml` (see `rythme help packages`)", "索引中每个包有一个文件，比如 `packages/mathlib.toml`（见 `rythme help packages`）"),
        ("an unknown day", "未知日期"),
        ("cannot update the package index from `{url}`: using the copy of {date}", "无法从 `{url}` 更新包索引：使用 {date} 的副本"),
        ("cannot download the package index from `{url}`", "无法从 `{url}` 下载包索引"),
        ("check the connection to the network, or give another index with the variable RYTHME_INDEX (an address or a folder); dependencies from git or from a folder work without the index", "请检查网络连接，或者用变量 RYTHME_INDEX 指定另一个索引（地址或文件夹）；来自 git 或文件夹的依赖不需要索引"),
        ("no package `{name}` in the package index", "包索引中没有包 `{name}`"),
        ("`rythme search WORDS` finds packages by the words of their name and description", "`rythme search 关键词` 按名字和描述中的词查找包"),
        ("the index: {place}", "索引：{place}"),
        ("{url} (copy of {date})", "{url}（{date} 的副本）"),
        ("{} (withdrawn)", "{}（已撤回）"),
        ("none", "无"),
        ("no version of `{name}` in the package index fits `{range}`", "包索引中 `{name}` 没有符合 `{range}` 的版本"),
        ("its versions: {}", "它的版本：{}"),
        ("for the newest one, write `{name} = {{ version = \"^{v}\" }}`", "要用最新版本，请写 `{name} = {{ version = \"^{v}\" }}`"),
        ("every version of `{name}` was withdrawn", "`{name}` 的所有版本都已撤回"),
        ("`{shown}` is too large for an entry of the package index", "`{shown}` 太大，不能作为包索引的条目"),
        ("`{key}` is a list of texts", "`{key}` 是文本列表"),
        ("this entry of the package index is for `{found}`, but its file is named for `{name}`", "包索引的这个条目是 `{found}` 的，但它的文件名是 `{name}`"),
        ("the entry of `{name}` has no `repository`", "`{name}` 的条目没有 `repository`"),
        ("the entry of `{name}` has no `{key}`", "`{name}` 的条目没有 `{key}`"),
        ("each version is written under `[[version]]`", "每个版本写在 `[[version]]` 下面"),
        ("this version of `{name}` has no `{k}`", "`{name}` 的这个版本没有 `{k}`"),
        ("`{commit}` is not a full commit: 40 hexadecimal digits in lower case", "`{commit}` 不是完整的 commit：应为 40 位小写十六进制数字"),
        ("`{checksum}` is not a checksum: `sha256:` and 64 hexadecimal digits, as `rythme publish` writes it", "`{checksum}` 不是校验和：应为 `sha256:` 加 64 位十六进制数字，和 `rythme publish` 写的一样"),
        ("`{t}` is not a tag", "`{t}` 不是 tag"),
        ("the version {v} is written twice", "版本 {v} 写了两次"),
        ("the entry of `{name}` has no version", "`{name}` 的条目没有版本"),
        ("expected `,` or `]` here", "这里应该是 `,` 或 `]`"),
        ("a list is written on one line: `[\"math\", \"vectors\"]`", "列表写在一行里：`[\"math\", \"vectors\"]`"),
        ("like `{key} = {example}`", "例如 `{key} = {example}`"),
        ("write `\"^1.2.0\"` (1.2.0 or a newer compatible version, below 2.0.0), `\"~1.2.0\"` (1.2.x), `\"=1.2.0\"` (exactly this one) or `\">=1.2.0, <1.5.0\"`", "请写 `\"^1.2.0\"`（1.2.0 或更新的兼容版本，低于 2.0.0）、`\"~1.2.0\"`（1.2.x）、`\"=1.2.0\"`（正好这个版本）或 `\">=1.2.0, <1.5.0\"`"),
        ("for a version from the package index, write `{name} = {{ version = \"{v}\" }}`", "要使用包索引中的版本，请写 `{name} = {{ version = \"{v}\" }}`"),
        ("a dependency comes from the package index (`version`), from git (`git`) or from a folder (`path`): give only one", "依赖来自包索引（`version`）、git（`git`）或文件夹（`path`）：只能给一个"),
        ("`{v}` is not a range of versions", "`{v}` 不是版本范围"),
        (
            r#"unknown option `{bad}` for `rythme {command}`
see `rythme help packages`"#,
            r#"`rythme {command}` 没有选项 `{bad}`
见 `rythme help packages`"#,
        ),
        ("{bad} file(s) of the package index could not be read", "包索引中有 {bad} 个文件无法读取"),
        ("{n} package(s) in {place}", "{place} 中有 {n} 个包"),
        ("No package found for `{query}` in {place}", "在 {place} 中没有找到 `{query}` 的包"),
        ("{n} package(s) found for `{query}` in {place}", "在 {place} 中找到 `{query}` 的 {n} 个包"),
        ("More about one: `rythme info {name}`; add it to a project: `rythme add {name}`", "了解某个包：`rythme info {name}`；把它加入项目：`rythme add {name}`"),
        ("`rythme search --update{words}` searches the newest copy of the index", "`rythme search --update{words}` 在最新的索引副本中查找"),
        ("which package? Example: rythme info mathlib", "哪个包？例如：rythme info mathlib"),
        ("repository", "仓库"),
        ("license", "许可证"),
        ("keywords", "关键词"),
        ("authors", "作者"),
        ("versions", "版本"),
        ("  {v} was withdrawn: {}", "  {v} 已撤回：{}"),
        ("Add it to a project: `rythme add {name}` (writes `{name} = {{ version = \"^{v}\" }}` in rythme.toml)", "把它加入项目：`rythme add {name}`（在 rythme.toml 中写入 `{name} = {{ version = \"^{v}\" }}`）"),
        ("Every version of this package was withdrawn.", "这个包的所有版本都已撤回。"),
        ("which package? Example: rythme add mathlib (or rythme add mathlib@1.2)", "哪个包？例如：rythme add mathlib（或 rythme add mathlib@1.2）"),
        ("cannot read `{}`: {e}", "无法读取 `{}`：{e}"),
        ("`{range_text}` is not a range of versions", "`{range_text}` 不是版本范围"),
        ("`{name}` came from {from}: it now comes from the package index", "`{name}` 原来来自 {from}：现在改为来自包索引"),
        ("`rythme.toml` was left as it was", "`rythme.toml` 保持原样"),
        ("Added `{line}` to rythme.toml ({version})", "已把 `{line}` 加入 rythme.toml（{version}）"),
        ("  use it with `use {name}/FILE` (see `rythme info {name}`)", "  用 `use {name}/FILE` 使用它（见 `rythme info {name}`）"),
        ("which entries? Example: rythme publish --verify packages/mathlib.toml", "哪些条目？例如：rythme publish --verify packages/mathlib.toml"),
        (
            r#"`rythme publish` takes no argument (`{a}`): it checks the package of the current folder
see `rythme help packages`"#,
            r#"`rythme publish` 不接受参数（`{a}`）：它检查当前文件夹的包
见 `rythme help packages`"#,
        ),
        ("`rythme.toml` has no `{key}`", "`rythme.toml` 没有 `{key}`"),
        ("the package index shows it, and needs it", "包索引会显示它，也需要它"),
        ("add a line like `{example}` at the top", "请在开头加一行，比如 `{example}`"),
        ("Checking `{name}` {version} before it goes into the package index", "在 `{name}` {version} 进入包索引之前进行检查"),
        ("`{version}` is not a version of semantic versioning", "`{version}` 不是语义化版本"),
        ("like `version = \"1.2.0\"`, without zeros at the start of a number", "例如 `version = \"1.2.0\"`，数字开头不能有 0"),
        ("description = \"What `{name}` is for, in one sentence\"", "description = \"用一句话说明 `{name}` 的用途\""),
        ("the `description` is too long: one sentence, at most 200 characters", "`description` 太长：一句话，最多 200 个字符"),
        ("YOU", "你的名字"),
        ("`{k}` is not a keyword: a word in lower case, at most 24 characters", "`{k}` 不是关键词：应为一个小写的词，最多 24 个字符"),
        ("at most 5 keywords", "最多 5 个关键词"),
        ("a published package cannot use a folder of this computer: `{dep_name}` comes from `{p}`", "已发布的包不能使用这台电脑上的文件夹：`{dep_name}` 来自 `{p}`"),
        ("publish `{dep_name}` too, then write `{dep_name} = {{ version = \"^...\" }}`", "也发布 `{dep_name}`，然后写 `{dep_name} = {{ version = \"^...\" }}`"),
        ("`{name}` is not in a git repository", "`{name}` 不在 git 仓库中"),
        ("the package index gives the commit of each version: a package is published from its git repository", "包索引给出每个版本的 commit：包要从它的 git 仓库发布"),
        ("`git init`, `git add .`, `git commit`, then push it to its `repository`", "`git init`、`git add .`、`git commit`，然后推送到它的 `repository`"),
        ("`rythme.toml` must be at the root of its git repository", "`rythme.toml` 必须在它的 git 仓库的根目录"),
        ("the root of the repository: {top}", "仓库的根目录：{top}"),
        ("give the package a repository of its own", "给这个包一个单独的仓库"),
        ("some changes are not committed", "有些更改还没有提交（commit）"),
        ("for example: {}", "例如：{}"),
        ("commit them (`git add`, `git commit`), or set them aside, then tag the commit", "提交它们（`git add`、`git commit`），或者先放到一边，然后给 commit 打 tag"),
        ("no tag `v{version}` for the version {version}", "版本 {version} 没有 tag `v{version}`"),
        ("tag the commit and push the tag: `git tag v{version}`, then `git push origin v{version}`", "给 commit 打 tag 并推送：`git tag v{version}`，然后 `git push origin v{version}`"),
        ("the tag `{t}` is not the current commit", "tag `{t}` 不是当前的 commit"),
        ("what is checked must be what is published", "检查的内容必须就是发布的内容"),
        ("publish from the tag (`git checkout {t}`), or move the tag to this commit (`git tag --force {t}`) before pushing it", "从 tag 发布（`git checkout {t}`），或者在推送之前把 tag 移到这个 commit（`git tag --force {t}`）"),
        ("Running `rythme check`", "正在运行 `rythme check`"),
        ("`rythme check` found errors", "`rythme check` 发现了错误"),
        ("fix them first: a package must pass `rythme check`", "请先修正它们：包必须通过 `rythme check`"),
        ("Running `rythme test`", "正在运行 `rythme test`"),
        ("`rythme test` failed", "`rythme test` 失败了"),
        ("fix them first: a package must pass its tests", "请先修正它们：包必须通过自己的测试"),
        ("the name `{name}` is already taken in the package index", "名字 `{name}` 在包索引中已被占用"),
        ("by the repository {repo}", "被仓库 {repo} 占用"),
        ("choose another `name` for your package", "请给你的包换一个 `name`"),
        ("the version {version} of `{name}` is already in the package index", "`{name}` 的版本 {version} 已经在包索引中"),
        ("a published version never changes: raise `version` in `rythme.toml`, commit and tag again", "已发布的版本永远不变：请提高 `rythme.toml` 中的 `version`，再提交并打 tag"),
        ("cannot read the package index `{url}`: it will check the name and the version itself", "无法读取包索引 `{url}`：它会自己检查名字和版本"),
        ("the tag `{t}` is not in {repo}", "tag `{t}` 不在 {repo} 中"),
        ("push it: `git push origin {t}`", "请推送它：`git push origin {t}`"),
        ("the tag `{t}` of {repo} is not this commit", "{repo} 中的 tag `{t}` 不是这个 commit"),
        ("push the tag again: `git push --force origin {t}`", "请重新推送 tag：`git push --force origin {t}`"),
        ("cannot reach {repo} to check that the tag `{t}` is there", "无法连接 {repo} 来检查 tag `{t}` 是否在那里"),
        ("cannot read the files of the commit `{commit}`", "无法读取 commit `{commit}` 的文件"),
        ("✓ `{name}` {version} is ready for the package index.", "✓ `{name}` {version} 已经可以进入包索引。"),
        ("Rythme never publishes anything by itself: a version goes into the index with a pull request on its repository, {}.", "Rythme 从不自己发布任何东西：版本通过在索引仓库 {} 上的 pull request 进入索引。"),
        ("1. Fork the repository of the index and clone your fork. Create the file {file} with:", "1. Fork 索引的仓库，再 clone 你的 fork。创建文件 {file}，内容是："),
        ("1. Fork the repository of the index and clone your fork. Add at the end of {file}:", "1. Fork 索引的仓库，再 clone 你的 fork。在 {file} 的末尾加上："),
        ("2. Commit it on a branch of your fork and push it:", "2. 在你的 fork 的一个分支上提交并推送："),
        ("3. Open a pull request on {}: its checks run `rythme publish --verify {file}`, then a maintainer merges it.", "3. 在 {} 上开一个 pull request：它的检查会运行 `rythme publish --verify {file}`，然后由维护者合并。"),
        (
            r#"
{problems} problem(s) to fix before publishing: nothing was sent anywhere"#,
            r#"
发布前要修正 {problems} 个问题：没有向任何地方发送任何东西"#,
        ),
        ("`{f}` is not an entry of the index: `packages/NAME.toml`", "`{f}` 不是索引的条目：应为 `packages/NAME.toml`"),
        ("✓ {f}: `{stem}`, {count} version(s) verified", "✓ {f}：`{stem}`，已验证 {count} 个版本"),
        ("✗ {f}", "✗ {f}"),
        ("{v}: the commit `{commit}` is not in `{url}`", "{v}：commit `{commit}` 不在 `{url}` 中"),
        ("{v}: the tag `{tag}` of `{url}` is not the commit `{commit}`", "{v}：`{url}` 中的 tag `{tag}` 不是 commit `{commit}`"),
        ("{v}: the files of the commit do not have the checksum of the entry", "{v}：commit 的文件与条目中的校验和不符"),
        (
            r#"expected: {}
found:    {found}"#,
            r#"应为：{}
实际：{found}"#,
        ),
        ("`rythme publish` in the package, at its tag, writes the right one", "在包里、在它的 tag 上运行 `rythme publish`，会写出正确的校验和"),
        ("{v}: the commit has no `rythme.toml` at its root", "{v}：commit 的根目录中没有 `rythme.toml`"),
        ("{v}: the `rythme.toml` of the commit says `{found_name}` {found_version}", "{v}：commit 中的 `rythme.toml` 写的是 `{found_name}` {found_version}"),
        ("{v}: the dependency `{dep_name}` is a folder of the computer of the author", "{v}：依赖 `{dep_name}` 是作者电脑上的文件夹"),
        ("the package index, version {range}", "包索引，版本 {range}"),
        ("the commit `{commit}` of `{name}` {version} does not exist in `{url}`", "`{name}` {version} 的 commit `{commit}` 在 `{url}` 中不存在"),
        ("the package index gives this commit for this version", "包索引为这个版本给出的是这个 commit"),
        ("tell the authors of `{name}`: the history of their repository may have been rewritten", "请告诉 `{name}` 的作者：他们仓库的历史可能被改写了"),
        ("cannot read the files of `{name}` {version}", "无法读取 `{name}` {version} 的文件"),
        ("the files of `{name}` {version} do not match the checksum of the package index", "`{name}` {version} 的文件与包索引中的校验和不符"),
        ("nothing was installed, and nothing of the package ran", "什么都没有安装，包里的任何东西都没有运行"),
        ("do not use this version; tell the maintainers of the package index", "不要使用这个版本；请告诉包索引的维护者"),
        ("Updating the dependencies of `{name}`", "正在更新 `{name}` 的依赖"),
        ("{range} from the index, commit {short} ({how})", "来自索引的 {range}，commit {short}（{how}）"),
        ("the package index gives `{dep_name}` {wanted}, but its `rythme.toml` says `{found}` {version}", "包索引给出的是 `{dep_name}` {wanted}，但它的 `rythme.toml` 写的是 `{found}` {version}"),
        ("tell the maintainers of the package index", "请告诉包索引的维护者"),
        ("`rythme update` takes the names of dependencies, not `{bad}`: `rythme update` (all of them) or `rythme update mathlib`", "`rythme update` 接受依赖的名字，不接受 `{bad}`：`rythme update`（全部）或 `rythme update mathlib`"),
        ("`{a}` is not a dependency of `{}`", "`{a}` 不是 `{}` 的依赖"),
        ("did you mean `rythme update {best}`?", "你是不是想写 `rythme update {best}`？"),
        ("`rythme add {a}` adds it from the package index", "`rythme add {a}` 会从包索引添加它"),
        ("Everything was already up to date", "一切都已经是最新的"),
        ("Updated:", "已更新："),
        ("{} {} (new)", "{} {}（新）"),
        ("The index is the folder {url}, where Rythme writes nothing.", "索引是文件夹 {url}，Rythme 不会往里面写任何东西。"),
        ("Create its file {file} with:", "创建它的文件 {file}，内容是："),
        ("Add at the end of its file {file}:", "在它的文件 {file} 末尾加上："),
        ("the pattern \"{pattern}\" has an unknown directive `%{c}`", "模式 \"{pattern}\" 有一个未知的指令 `%{c}`"),
        ("the directives are %Y (year), %m (month), %d (day), %H (hour), %M (minute), %S (second), %y (year in 2 digits), %B and %b (month name), %A and %a (day name), %I and %p (12-hour clock), %j (day of the year), %z (offset) and %% (a %)", "指令有 %Y（年）、%m（月）、%d（日）、%H（时）、%M（分）、%S（秒）、%y（两位数的年）、%B 和 %b（月份名）、%A 和 %a（星期名）、%I 和 %p（12 小时制）、%j（一年中的第几天）、%z（时差）以及 %%（一个 %）"),
        (r#""{text}" does not follow the pattern "{pattern}""#, r#""{text}" 不符合模式 "{pattern}""#),
        ("the hour must go from 1 to 12 with AM or PM, not {}", "使用 AM 或 PM 时，小时必须在 1 到 12 之间，而不是 {}"),
        ("the day of the year must go from 1 to {len}, not {n}", "一年中的第几天必须在 1 到 {len} 之间，而不是 {n}"),
        ("`{c}` is not a Base64 character", "`{c}` 不是 Base64 字符"),
        ("this Base64 text is cut short", "这段 Base64 文本被截断了"),
        ("the decoded bytes are not a text (UTF-8)", "解码后的字节不是文本（UTF-8）"),
        ("a `%` must be followed by two hexadecimal digits, like `%20`", "`%` 后面必须跟两个十六进制数字，例如 `%20`"),
        ("`{f}` would give {count} lists: too many (at most {MAX_COMBINED} elements in all)", "`{f}` 会得到 {count} 个列表：太多了（总共最多 {MAX_COMBINED} 个元素）"),
        ("the number of combinations grows very fast: try with a shorter list, or fewer elements in each one", "组合的数量增长得非常快：试试更短的列表，或者每个组合里更少的元素"),
        ("`unzip` needs a list of lists, but its element {k} is {}", "`unzip` 需要一个由列表组成的列表，但它的第 {k} 个元素是 {}"),
        ("the function given to `unfold` must return `Some([value next])` or `None`, but it returned Some({})", "传给 `unfold` 的函数必须返回 `Some([值 下一个])` 或 `None`，但它返回了 Some({})"),
        ("`{f}` needs at least two numbers in each list", "`{f}` 需要每个列表至少有两个数"),
        ("`correlation` needs numbers that vary: one of the lists has all its numbers equal", "`correlation` 需要会变化的数：其中一个列表的所有数都相等"),
        ("`{f}` cannot compare {} and {}", "`{f}` 无法比较 {} 和 {}"),
        ("the value and its bounds must be of the same kind: all numbers, or all texts...", "值和它的边界必须是同一种：都是数，或者都是文本……"),
        ("`constrain`: the lower bound {} is above the upper bound {}", "`constrain`：下界 {} 大于上界 {}"),
        ("`binomial` needs a number of 0 or more, not {n}", "`binomial` 需要一个大于或等于 0 的数，而不是 {n}"),
        ("`expect` found `None`: there is no value", "`expect` 遇到了 `None`：没有值"),
        ("`expect` found an error: {}", "`expect` 遇到了一个错误：{}"),
        ("`all_ok` needs a list of Results (Ok or Err), but its element {k} is {}", "`all_ok` 需要一个由 Result（Ok 或 Err）组成的列表，但它的第 {k} 个元素是 {}"),
        ("to keep the values of a list of Options, use `filter_map(list fn(x) = x)`", "要保留一个 Option 列表中的值，请使用 `filter_map(list fn(x) = x)`"),
        ("`format` cannot use \"{spec}\": {why}", "`format` 无法使用 \"{spec}\"：{why}"),
        (r#"a spec is written [[fill]align][sign][#][0][width][,][.precision][type]: ">8" (8 wide, on the right), "^8" (centered), "08.2f" (2 decimals, zeros before), ",d" (thousands), ".1%" (a percentage), "x" (hexadecimal), "b" (binary), "e" (exponent)"#, r#"格式说明写作 [[填充]对齐][符号][#][0][宽度][,][.精度][类型]：">8"（宽 8，靠右）、"^8"（居中）、"08.2f"（2 位小数，前面补零）、",d"（千位分隔）、".1%"（百分比）、"x"（十六进制）、"b"（二进制）、"e"（指数）"#),
        ("the width is at most {MAX_WIDTH}", "宽度最多为 {MAX_WIDTH}"),
        ("the precision is at most {MAX_PRECISION}", "精度最多为 {MAX_PRECISION}"),
        ("a number must follow the `.`", "`.` 后面必须跟一个数"),
        ("`{c}` is not a type of format", "`{c}` 不是一种格式类型"),
        ("this is not a format spec", "这不是格式说明"),
        ("`{kind}` cannot write {what}", "`{kind}` 不能写出{what}"),
        ("a whole number", "整数"),
        ("a whole number has no decimals: write a type like `f` for them", "整数没有小数：要显示小数，请写一个类型，例如 `f`"),
        ("`,` groups decimal digits only: use `_`", "`,` 只对十进制数字分组：请使用 `_`"),
        ("a decimal number", "小数"),
        ("signs, `#`, `0` and `,` are for numbers", "符号、`#`、`0` 和 `,` 只用于数"),
        ("`{f}`: the base must go from 2 to 36, not {b}", "`{f}`：进制必须在 2 到 36 之间，而不是 {b}"),
        ("\"{s}\" is not a whole number in base {radix}", "\"{s}\" 不是 {radix} 进制的整数"),
        ("`digits` needs a number of 0 or more, not {}", "`digits` 需要一个大于或等于 0 的数，而不是 {}"),
        ("`{f}`: the text to look for is empty", "`{f}`：要查找的文本是空的"),
        ("`{f}` cannot replace an empty text", "`{f}` 不能替换空文本"),
        ("`edit_distance` compares texts of at most {MAX_DISTANCE_WORK} pairs of characters, not {} by {}", "`edit_distance` 比较的文本最多有 {MAX_DISTANCE_WORK} 对字符，而不是 {} 乘 {}"),
        ("to count a piece of text in a text, use `occurrences(text piece)`", "要统计一段文本在文本中出现的次数，请使用 `occurrences(text piece)`"),
        ("to count the elements equal to a value, use `occurrences(list x)`", "要统计等于某个值的元素个数，请使用 `occurrences(list x)`"),
        ("the value comes first, then the spec: `format(42 \"05\")`; to put values in a text, use braces", "先写值，再写格式说明：`format(42 \"05\")`；要把值放进文本里，请使用花括号"),
        ("return `Some(x)` to keep x, or `None` to leave the element out", "返回 `Some(x)` 来保留 x，返回 `None` 来跳过这个元素"),
        ("return `Some([value next])` to go on, or `None` to stop", "返回 `Some([值 下一个])` 继续，返回 `None` 停止"),
        ("Pairs the elements of two lists (or more: one element of each list in every group): [[a1 b1] [a2 b2] ...]. It stops at the end of the shortest list.", "把两个（或更多）列表的元素配对（每组里每个列表各一个元素）：[[a1 b1] [a2 b2] ...]。在最短的列表结束时停止。"),
        (r#"Reads a date written as ISO 8601 ("2024-02-29", "2024-02-29T13:05:00", with `Z` or an offset like `+01:00` if needed): `Ok(date)`, or `Err(message)` if it is not a valid date. With a pattern like "%d/%m/%Y" (the directives of `format_date`), reads a date written that way."#, r#"读取按 ISO 8601 书写的日期（"2024-02-29"、"2024-02-29T13:05:00"，需要时可带 `Z` 或像 `+01:00` 这样的时差）：`Ok(date)`，如果不是有效日期则为 `Err(message)`。给出像 "%d/%m/%Y" 这样的模式（即 `format_date` 的指令）时，读取按这种方式书写的日期。"#),
        ("Writes a date as ISO 8601: \"2024-02-29\", with the time if the date has one, and `Z` or the offset if it has one. With a pattern, writes it the way `strftime` does: %Y year, %m month, %d day, %H hour, %M minute, %S second, %y year in two digits, %B and %b the month, %A and %a the day of the week (in English), %I and %p the 12-hour clock, %j the day of the year, %z the offset, %% a %.", "按 ISO 8601 写出日期：\"2024-02-29\"，如果日期有时间则带上时间，如果有时差则带上 `Z` 或时差。给出模式时，像 `strftime` 那样写出：%Y 年，%m 月，%d 日，%H 时，%M 分，%S 秒，%y 两位数的年，%B 和 %b 月份，%A 和 %a 星期几（英文），%I 和 %p 12 小时制，%j 一年中的第几天，%z 时差，%% 一个 %。"),
        ("The text that shows a value the way the REPL and `debug` show it: a text between quotes, with its special characters written as escapes. `text` gives a text as it is.", "按 REPL 和 `debug` 的方式显示一个值的文本：文本放在引号里，特殊字符写成转义序列。`text` 则原样给出文本。"),
        ("Shows values on the error output (stderr), separated by spaces, then goes to the next line: for messages that must not mix with the results of a program, which go to the standard output.", "在错误输出（stderr）上显示值，用空格分隔，然后换行：用于不应和程序结果混在一起的消息，程序结果写到标准输出。"),
        ("The value kept between two bounds: `low` if it is below, `high` if it is above, itself otherwise. For numbers, texts... any values that can be compared.", "把值限制在两个边界之间：小于下界时为 `low`，大于上界时为 `high`，否则为它本身。适用于数、文本……任何可以比较的值。"),
        ("The whole quotient and the remainder of a division at once: `[a // b a % b]`.", "同时给出除法的整数商和余数：`[a // b a % b]`。"),
        ("The binomial coefficient \"n choose k\": the number of ways to choose k elements among n, exact even when it is very large.", "二项式系数“从 n 个中选 k 个”：从 n 个元素中选出 k 个的方法数，即使非常大也是精确的。"),
        ("The digits of a whole number (0 or more), the most significant first, in base 10 or in the base given (from 2 to 36).", "整数（大于或等于 0）的各位数字，最高位在前，使用十进制或给定的进制（2 到 36）。"),
        ("Writes a whole number in a base from 2 to 36, with the digits 0 to 9 then the letters a to z.", "用 2 到 36 之间的进制写出整数，使用数字 0 到 9，然后是字母 a 到 z。"),
        ("Reads a whole number written in a base from 2 to 36: `Ok(number)`, or `Err(message)` if the text is not a number in this base. `0x`, `0o` and `0b` may come before a number in base 16, 8 and 2.", "读取用 2 到 36 之间的进制写的整数：`Ok(number)`，如果文本不是这个进制的数则为 `Err(message)`。16、8、2 进制的数前面可以有 `0x`、`0o`、`0b`。"),
        ("Is the decimal number `nan` (\"not a number\")? It is never equal to anything, not even to itself.", "这个小数是 `nan`（“不是一个数”）吗？它不等于任何值，甚至不等于它自己。"),
        ("Is the number finite: neither an infinity nor `nan`? Whole numbers always are.", "这个数是有限的吗：既不是无穷大也不是 `nan`？整数总是有限的。"),
        ("Adds `fill` (a space by default) on both sides of the text until it is `width` characters long: titles and cells of tables stay centered. A character left over goes to the right.", "在文本两边添加 `fill`（默认是空格），直到它有 `width` 个字符：标题和表格单元格保持居中。多出的一个字符放在右边。"),
        (r##"Writes a value following a format spec, like Python's `format`: ".2f" for 2 decimals, ">8" for a width of 8, aligned on the right ("<" on the left, "^" centered), "08.2f" with zeros before, "," with the thousands separated, "%" as a percentage, "x", "o" and "b" in hexadecimal, octal and binary ("#" adds 0x, 0o, 0b), "e" with an exponent. To put values in a text, use braces. To lay out code: `rythme help fmt`."##, r##"按格式说明写出值，就像 Python 的 `format`：".2f" 表示 2 位小数，">8" 表示宽度为 8、靠右对齐（"<" 靠左，"^" 居中），"08.2f" 前面补零，"," 分隔千位，"%" 写成百分比，"x"、"o"、"b" 分别是十六进制、八进制和二进制（"#" 会加上 0x、0o、0b），"e" 带指数。要把值放进文本里，请使用花括号。要整理代码的格式：`rythme help fmt`。"##),
        ("Replaces the first occurrence of `old` by `new`, and only that one.", "把第一次出现的 `old` 替换为 `new`，只替换这一次。"),
        ("How many times an element is in a list, or a piece of text in a text (pieces that do not overlap).", "一个元素在列表中出现几次，或一段文本在文本中出现几次（互不重叠的片段）。"),
        ("The position of the last occurrence of an element in a list, or of a piece of text in a text: `Some(position)`, or `None` if it is not there.", "元素在列表中最后一次出现的位置，或一段文本在文本中最后一次出现的位置：`Some(position)`，如果不存在则为 `None`。"),
        ("The text without this start, if it starts with it; otherwise the text unchanged.", "如果文本以它开头，去掉这个开头；否则原样返回文本。"),
        ("The text without this end, if it ends with it; otherwise the text unchanged.", "如果文本以它结尾，去掉这个结尾；否则原样返回文本。"),
        ("The text with the first character of each word in uppercase (the rest is unchanged). Words are separated by spaces.", "把每个单词的第一个字符变成大写（其余不变）的文本。单词之间用空格分隔。"),
        ("Writes a name in snake_case: its words in lowercase, joined by `_`. Reads names written in any style: camelCase, PascalCase, kebab-case, with spaces...", "把名字写成 snake_case：单词小写，用 `_` 连接。能读懂任何风格的名字：camelCase、PascalCase、kebab-case、带空格的……"),
        ("Writes a name in camelCase: its words glued together, each with an uppercase first letter but the first word.", "把名字写成 camelCase：单词连在一起，除第一个单词外每个单词首字母大写。"),
        ("Writes a name in kebab-case: its words in lowercase, joined by `-`, as in web addresses.", "把名字写成 kebab-case：单词小写，用 `-` 连接，就像网址里那样。"),
        ("The text with its uppercase letters in lowercase, and its lowercase letters in uppercase.", "把大写字母变成小写、小写字母变成大写的文本。"),
        ("Has the text letters, all of them in uppercase? (The other characters do not count.)", "文本有字母并且全部是大写吗？（其他字符不算。）"),
        ("Has the text letters, all of them in lowercase? (The other characters do not count.)", "文本有字母并且全部是小写吗？（其他字符不算。）"),
        ("The bytes of a text in UTF-8, as whole numbers from 0 to 255: an accented letter takes two of them, an emoji four.", "文本的 UTF-8 字节，用 0 到 255 的整数表示：一个带重音的字母占两个字节，一个表情符号占四个。"),
        ("Cuts a text in two at the first separator: `Some([before after])`, or `None` if the separator is not there. For lines like `key=value`.", "在第一个分隔符处把文本切成两段：`Some([前 后])`，如果没有分隔符则为 `None`。用于像 `key=value` 这样的行。"),
        ("Cuts the lines of a text between words so that none is longer than `width` characters (a longer word stays whole on its own line).", "在单词之间折行，使每行不超过 `width` 个字符（更长的单词独占一行，保持完整）。"),
        ("The edit distance (Levenshtein) between two texts: the fewest characters to add, remove or replace to go from one to the other. For spelling checkers, and to find the closest word.", "两个文本之间的编辑距离（Levenshtein）：从一个变成另一个最少需要添加、删除或替换的字符数。用于拼写检查，以及找出最接近的单词。"),
        ("The position of the first element for which f is true: `Some(position)`, or `None` if there is none.", "第一个使 f 为真的元素的位置：`Some(position)`，如果没有则为 `None`。"),
        ("The list with the element at position i replaced by f(element). A negative position counts from the end.", "把位置 i 的元素替换为 f(元素) 后的列表。负数位置从末尾开始数。"),
        ("The list or text turned by n places to the left (1 by default): the first elements go to the end. A negative n turns it to the right.", "把列表或文本向左旋转 n 位（默认 1 位）：前面的元素移到末尾。n 为负数时向右旋转。"),
        ("The list with `x` between every two elements.", "在每两个相邻元素之间插入 `x` 的列表。"),
        ("The elements of two lists taken in turn, one from each; what is left of the longer list comes at the end.", "轮流从两个列表中各取一个元素；较长列表剩下的元素放在最后。"),
        ("Counts how many times each value is in a list: a dict from each value to its count (like Python's `Counter`).", "统计每个值在列表中出现的次数：从每个值到它的次数的字典（就像 Python 的 `Counter`）。"),
        ("The values that come most often, with their counts: a list of `[value count]` pairs, the most frequent first (on a tie, the one seen first). With n, only the first n.", "出现最频繁的值及其次数：由 `[值 次数]` 组成的列表，最频繁的在前（次数相同时，先出现的在前）。给出 n 时，只取前 n 个。"),
        ("The list without the elements whose key (given by f) was already seen: the first element of each key stays.", "去掉键（由 f 给出）已经出现过的元素后的列表：每个键保留第一个元素。"),
        ("The list sorted by the key that the function gives, from the largest key to the smallest; elements with the same key keep their order.", "按函数给出的键排序的列表，键从大到小；键相同的元素保持原来的顺序。"),
        ("Cuts a list into runs of neighbour elements that have the same key (given by f).", "把列表切分成若干段，每段由键（由 f 给出）相同的相邻元素组成。"),
        ("Cuts a list or a text in two at position i: `[before, from i on]`. A negative position counts from the end.", "在位置 i 把列表或文本切成两段：`[之前, 从 i 开始]`。负数位置从末尾开始数。"),
        ("Every way to choose k elements of the list, each kept in the order of the list.", "从列表中选出 k 个元素的所有方式，每种都保持列表中的顺序。"),
        ("Every order of the elements of the list, or of k of them.", "列表元素（或其中 k 个元素）的所有排列。"),
        ("Every way to take one element of each list: the cartesian product.", "从每个列表各取一个元素的所有方式：笛卡尔积。"),
        ("The opposite of `zip`: a list of pairs (or of lists of the same length) becomes the list of the first elements, the list of the second ones...", "`zip` 的反操作：由数对（或等长列表）组成的列表变成第一个元素组成的列表、第二个元素组成的列表……"),
        ("A list of n values: `start`, then f(start), then f of that... For sequences where each value comes from the one before.", "由 n 个值组成的列表：`start`，然后 f(start)，再然后对它应用 f……用于每个值都由前一个值得到的数列。"),
        ("Builds a list from a starting state: f receives the state and gives `Some([value, next state])` to add a value and go on, or `None` to stop.", "从一个初始状态构造列表：f 接收状态，返回 `Some([值 下一个状态])` 表示添加一个值并继续，返回 `None` 表示停止。"),
        ("Applies f to each element and keeps the values of the `Some(...)` it gives, leaving out the `None`: filtering and transforming at once.", "对每个元素应用 f，保留它返回的 `Some(...)` 里的值，丢掉 `None`：同时完成过滤和转换。"),
        ("The value found by following a path of keys into records, dicts and lists nested in one another (names of fields, keys, positions): `Some(value)`, or `None` as soon as one is missing. For data read with `parse_json`.", "沿着一串键（字段名、键、位置）深入嵌套的记录、字典和列表找到的值：`Some(值)`，一旦缺少某个键就为 `None`。适用于用 `parse_json` 读取的数据。"),
        ("Merges two records or two dicts; for a key in both, f receives the two values and gives the one kept.", "合并两个记录或两个字典；对于两边都有的键，f 接收两个值并返回要保留的那个。"),
        ("A dict where the values of a record or a dict have become the keys, and the keys the values. When a value comes several times, the last key wins.", "把记录或字典的值变成键、键变成值的字典。某个值出现多次时，以最后一个键为准。"),
        ("The record or dict with only the keys given (in a list or a set); a key that is missing is ignored.", "只保留给定键（放在列表或集合中）的记录或字典；不存在的键会被忽略。"),
        ("The record or dict without the keys given (in a list or a set).", "去掉给定键（放在列表或集合中）的记录或字典。"),
        ("The record or dict with each key replaced by f(key); for a record, f must give a text.", "把每个键替换为 f(键) 的记录或字典；对于记录，f 必须返回文本。"),
        ("The record or dict where the value of `key` is replaced by f(value); when the key is missing, it is added with `default`. Handy to count: `update(counts word 1 fn(n) = n + 1)`.", "把 `key` 的值替换为 f(值) 的记录或字典；如果没有这个键，就以 `default` 添加它。很适合计数：`update(counts word 1 fn(n) = n + 1)`。"),
        ("The elements that are in exactly one of the two sets.", "恰好只在两个集合之一中的元素。"),
        ("Have the two sets no element in common?", "两个集合没有共同的元素吗？"),
        ("The value inside `Some(x)` or `Ok(x)`; otherwise what f gives: f receives nothing for `None`, and the error for `Err(e)`. The default is computed only when it is needed.", "`Some(x)` 或 `Ok(x)` 里的值；否则为 f 给出的值：对于 `None`，f 不接收参数；对于 `Err(e)`，f 接收错误。默认值只在需要时才计算。"),
        ("The value inside `Some(x)` or `Ok(x)`, like `unwrap`; otherwise stops the program with your message, which says what was expected.", "`Some(x)` 或 `Ok(x)` 里的值，和 `unwrap` 一样；否则用你的消息停止程序，消息说明期望的是什么。"),
        ("Makes one Result of a list of Results: `Ok(list of the values)` if they are all `Ok`, or else the first `Err`. When reading many values where one mistake must stop everything.", "把一个 Result 列表合成一个 Result：如果全部是 `Ok`，得到 `Ok(值的列表)`，否则得到第一个 `Err`。用于读取许多值、只要有一个错误就全部停止的情况。"),
        ("The date n months later (earlier if n is negative). A day that the new month does not have becomes its last day: 31 January plus one month is the end of February.", "n 个月之后的日期（n 为负数时为之前）。新月份没有的日子会变成该月的最后一天：1 月 31 日加一个月是 2 月底。"),
        ("The number of the day in its year, from 1 (1 January) to 365, or 366 in a leap year.", "这一天是一年中的第几天，从 1（1 月 1 日）到 365，闰年到 366。"),
        ("n decimal numbers evenly spaced from `start` to `end`, both included: to draw a function with `plot`, or to try values.", "从 `start` 到 `end`（都包含）等间距的 n 个小数：用于用 `plot` 画函数，或尝试一些值。"),
        ("The correlation (Pearson) of two lists of numbers of the same length: from -1 (they vary in opposite ways) to 1 (they vary together); about 0 when they are not linearly related.", "两个等长数列的（皮尔逊）相关系数：从 -1（变化方向相反）到 1（一起变化）；没有线性关系时接近 0。"),
        ("The covariance of two lists of numbers of the same length, divided by their length like `variance`.", "两个等长数列的协方差，像 `variance` 一样除以长度。"),
        ("Encodes a text in Base64 (its UTF-8 bytes), as in emails, web pages and the headers of HTTP requests.", "把文本（它的 UTF-8 字节）编码为 Base64，就像电子邮件、网页和 HTTP 请求头里那样。"),
        ("Decodes a Base64 text: `Ok(text)`, or `Err(message)` if it is not valid Base64, or not a text once decoded.", "解码 Base64 文本：`Ok(text)`；如果不是有效的 Base64，或解码后不是文本，则为 `Err(message)`。"),
        ("Encodes a text to put it in a web address: every character but the letters, the digits and `-_.~` becomes `%` and two hexadecimal digits (a space is `%20`).", "编码文本以便放进网址：除字母、数字和 `-_.~` 以外的每个字符都变成 `%` 加两个十六进制数字（空格是 `%20`）。"),
        ("Decodes a text of a web address (`%20`...): `Ok(text)`, or `Err(message)` if a `%` is not followed by two hexadecimal digits.", "解码网址中的文本（`%20`……）：`Ok(text)`；如果 `%` 后面不是两个十六进制数字，则为 `Err(message)`。"),
        ("Cube root: the number whose cube is x, for negative numbers too.", "立方根：立方等于 x 的数，负数也可以。"),
        ("The length of the hypotenuse, or the distance from (0, 0) to the point (x, y): `sqrt(x * x + y * y)`, without overflow for very large numbers.", "斜边的长度，也就是从 (0, 0) 到点 (x, y) 的距离：`sqrt(x * x + y * y)`，对非常大的数也不会溢出。"),
        ("Hyperbolic sine.", "双曲正弦。"),
        ("Hyperbolic cosine.", "双曲余弦。"),
        ("Inverse hyperbolic sine: the number whose `sinh` is x.", "反双曲正弦：`sinh` 等于 x 的数。"),
        ("Inverse hyperbolic cosine: the number (0 or more) whose `cosh` is x, for x of 1 or more.", "反双曲余弦：`cosh` 等于 x 的数（大于或等于 0），x 要大于或等于 1。"),
        ("Inverse hyperbolic tangent: the number whose `tanh` is x, for x between -1 and 1 (both excluded).", "反双曲正切：`tanh` 等于 x 的数，x 在 -1 和 1 之间（不含两端）。"),
        ("The last element for which f is true: `Some(element)`, or `None` if there is none.", "最后一个使 f 为真的元素：`Some(element)`，如果没有则为 `None`。"),
        ("The position of the last element for which f is true: `Some(position)`, or `None` if there is none.", "最后一个使 f 为真的元素的位置：`Some(position)`，如果没有则为 `None`。"),
        ("Waits `seconds` seconds (0.5 for half a second), then the program goes on: between two requests to a web service, or to show something step by step.", "等待 `seconds` 秒（0.5 是半秒），然后程序继续运行：用在两次请求网络服务之间，或者用来一步一步地展示内容。"),
        ("A new random identifier (UUID version 4): a text of 36 characters, to name the records of a database or files. Its numbers come from `random` (`random_seed` makes them repeatable): it is not for secrets.", "一个新的随机标识符（UUID 第 4 版）：一个 36 个字符的文本，用来给数据库的记录或文件命名。它的数字来自 `random`（`random_seed` 让它们可以重现）：它不能用于机密。"),
        ("The SHA-256 digest of a text (of its UTF-8 bytes), in 64 hexadecimal digits: to check that a text or a file did not change. Not for passwords, which need a slow hash.", "文本（它的 UTF-8 字节）的 SHA-256 摘要，由 64 个十六进制数字组成：用来检查文本或文件有没有改变。不能用于密码，密码需要慢速的哈希。"),
        ("Cuts a web address into its parts: `Ok({scheme user password host port path query fragment})`, or `Err(message)` if it is not a web address. The parts are texts as written, still encoded (empty when absent: `url_decode` decodes them, `parse_query` reads the query), except `port`, an `Option`; the scheme and the host are in lower case.", "把网址拆成各个部分：`Ok({scheme user password host port path query fragment})`；如果不是网址，则为 `Err(message)`。各部分都是按原样写的文本，仍然是编码过的（缺少时为空：`url_decode` 可以解码它们，`parse_query` 可以读取查询部分），只有 `port` 是 `Option`；协议和主机名都是小写。"),
        ("Reads the query of a web address (what follows the `?`, like `q=caf%C3%A9&page=2`) into a dict of texts, decoded (`+` is a space). A name given several times keeps its last value. Never fails: what cannot be decoded stays as it is.", "把网址的查询部分（`?` 后面的内容，比如 `q=caf%C3%A9&page=2`）读成一个由文本组成的字典，并且已经解码（`+` 是空格）。同一个名字出现多次时保留最后一个值。从不失败：无法解码的部分保持原样。"),
        ("Writes a record or a dict as the query of a web address: `name=value` joined by `&`, encoded like `url_encode`. A value that is not a text is shown as `print` shows it; a list gives the name once for each element.", "把记录或字典写成网址的查询部分：用 `&` 连接的 `name=value`，编码方式和 `url_encode` 一样。不是文本的值按 `print` 显示它的方式写出；列表会为每个元素各写一次名字。"),
        (r#"More functions on lists
  find_index([3 8 5] is_even)          # Some(1)
  sort_by_desc(["a" "ccc" "bb"] len)    # ["ccc" "bb" "a"]
  tally(["a" "b" "a"])                  # dict("a" => 2 "b" => 1)
  most_common(words 3)                   # the 3 most frequent, with their counts
  split_at([1 2 3] 1)                  # [[1] [2 3]]
  rotate_by([1 2 3] 1)                 # [2 3 1]
  combinations([1 2 3] 2)              # [[1 2] [1 3] [2 3]]
  iterate(1 5 fn(x) = x * 2)            # [1 2 4 8 16]
  permutations(xs)   cartesian_product(xs ys)   unzip(pairs)   zip(xs ys zs)
  filter_map(xs f)   chunk_by(xs f)   unique_by(xs f)"#, r#"列表的更多函数
  find_index([3 8 5] is_even)          # Some(1)
  sort_by_desc(["a" "ccc" "bb"] len)    # ["ccc" "bb" "a"]
  tally(["a" "b" "a"])                  # dict("a" => 2 "b" => 1)
  most_common(words 3)                   # 最频繁的 3 个，以及它们的次数
  split_at([1 2 3] 1)                  # [[1] [2 3]]
  rotate_by([1 2 3] 1)                 # [2 3 1]
  combinations([1 2 3] 2)              # [[1 2] [1 3] [2 3]]
  iterate(1 5 fn(x) = x * 2)            # [1 2 4 8 16]
  permutations(xs)   cartesian_product(xs ys)   unzip(pairs)   zip(xs ys zs)
  filter_map(xs f)   chunk_by(xs f)   unique_by(xs f)"#),
        (r##"More functions on texts
  format(3.14159 ".2f")         # "3.14"  (the format specs of Python: ">8", ",d", ".1%", "#x"...)
  center("hi" 6 "*")           # "**hi**"
  replace_first("a-b-c" "-" "+")          # "a+b-c"
  occurrences("banana" "an")    # 2
  remove_prefix("Mr Smith" "Mr ")          # "Smith"  (and remove_suffix)
  split_once("key=value" "=")   # Some(["key" "value"])
  snake_case("helloWorld")       # "hello_world"  (and camel_case, kebab_case)
  capitalize_words("ada lovelace")          # "Ada Lovelace"
  word_wrap(text 40)            # lines of at most 40 characters
  to_base(255 16)   from_base("ff" 16)    # "ff" and Ok(255)
  edit_distance("kitten" "sitting")        # 3"##, r##"文本的更多函数
  format(3.14159 ".2f")         # "3.14"（Python 的格式说明：">8"、",d"、".1%"、"#x"……）
  center("hi" 6 "*")           # "**hi**"
  replace_first("a-b-c" "-" "+")          # "a+b-c"
  occurrences("banana" "an")    # 2
  remove_prefix("Mr Smith" "Mr ")          # "Smith"（还有 remove_suffix）
  split_once("key=value" "=")   # Some(["key" "value"])
  snake_case("helloWorld")       # "hello_world"（还有 camel_case、kebab_case）
  capitalize_words("ada lovelace")          # "Ada Lovelace"
  word_wrap(text 40)            # 每行最多 40 个字符
  to_base(255 16)   from_base("ff" 16)    # "ff" 和 Ok(255)
  edit_distance("kitten" "sitting")        # 3"##),
        (r#"More functions on records and dicts
  dig(data ["user" "langs" 0])           # Some(...), or None: deep inside
  select_keys(person ["name" "age"])      # only these keys (reject_keys: without them)
  merge_with(a b fn(x y) = x + y)        # f decides for a key in both
  update(counts "apples" 1 fn(n) = n + 1)  # +1, or 1 when missing
  invert({a: 1 b: 2})                      # dict(1 => "a" 2 => "b")
  map_keys(r upper)   symmetric_difference(s t)   is_disjoint(s t)"#, r#"记录和字典的更多函数
  dig(data ["user" "langs" 0])           # Some(...) 或 None：深入内部
  select_keys(person ["name" "age"])      # 只保留这些键（reject_keys：去掉它们）
  merge_with(a b fn(x y) = x + y)        # 两边都有的键由 f 决定
  update(counts "apples" 1 fn(n) = n + 1)  # 加 1，缺少时为 1
  invert({a: 1 b: 2})                      # dict(1 => "a" 2 => "b")
  map_keys(r upper)   symmetric_difference(s t)   is_disjoint(s t)"#),
        (r#"More helpers
  unwrap_or_else(x, fn(e) = ...)   # the default, computed only when it is needed
  expect(x "a config file")       # like unwrap, with your message if it fails
  all_ok(map(texts parse_int))    # Ok([...]), or the first Err
  filter_map(xs f)                # the values of the Some(...) that f gives"#, r#"更多工具
  unwrap_or_else(x, fn(e) = ...)   # 默认值，只在需要时才计算
  expect(x "a config file")       # 和 unwrap 一样，失败时显示你的消息
  all_ok(map(texts parse_int))    # Ok([...])，或者第一个 Err
  filter_map(xs f)                # f 返回的 Some(...) 里的值"#),
        (r#"More on dates
  add_months(date 1)                       # 31 January + 1 month: the end of February
  day_of_year(date)                         # from 1 to 366
  format_date(date "%d/%m/%Y %H:%M")       # with a pattern: %Y %m %d %H %M %S %B %A...
  parse_date("29/02/2024" "%d/%m/%Y")      # Ok({year: 2024 month: 2 day: 29})"#, r#"日期的更多用法
  add_months(date 1)                       # 1 月 31 日 + 1 个月：2 月底
  day_of_year(date)                         # 从 1 到 366
  format_date(date "%Y年%m月%d日 %H:%M")    # 用模式：%Y %m %d %H %M %S %B %A……
  parse_date("2024-02-29" "%Y-%m-%d")      # Ok({year: 2024 month: 2 day: 29})"#),
        // src/cli.rs
        ("run a program; the words after the file are its arguments", "运行程序；文件后面的词是它的参数"),
        ("find problems without running the program", "不运行程序就找出问题"),
        ("run the tests of a file or of a folder", "运行一个文件或文件夹中的测试"),
        ("give the code its official layout", "给代码统一的官方格式"),
        ("write the documentation of a file from its ## comments", "根据 ## 注释写出文件的文档"),
        ("apply the safe fixes of the problems that `rythme check` finds", "应用 `rythme check` 找到的问题的安全修复"),
        ("show a calculation step by step", "一步一步地展示计算"),
        ("pause a program where you want and look at its values", "在你想要的地方暂停程序并查看它的值"),
        ("the debugger for editors (Debug Adapter Protocol)", "供编辑器使用的调试器（Debug Adapter Protocol）"),
        ("exercises checked automatically", "自动检查的练习"),
        ("create a project (rythme.toml, src/, tests/)", "创建项目（rythme.toml、src/、tests/）"),
        ("guided tour of the language, step by step", "语言导览，一步一步"),
        ("help on a topic, a function or an error code", "关于某个主题、函数或错误代码的帮助"),
        ("explain an error or warning code, like E003", "解释错误或警告代码，例如 E003"),
        ("run a piece of code given on the command line", "运行在命令行中给出的一段代码"),
        ("interactive mode: try code line by line (also `rythme` alone)", "交互模式：逐行尝试代码（也可以只输入 `rythme`）"),
        ("language server, for editors (VS Code, Neovim...)", "语言服务器，供编辑器使用（VS Code、Neovim……）"),
        ("server for AI assistants (Model Context Protocol)", "供 AI 助手使用的服务器（Model Context Protocol）"),
        ("the version of Rythme", "Rythme 的版本"),
        ("completion of the commands in a shell", "在 shell 中补全命令"),
        ("the manual page of the command, to install with `man`", "命令的手册页，可安装后用 `man` 查看"),
        ("how to install the latest version of Rythme", "如何安装最新版本的 Rythme"),
        (r#"  --seed N        the same draws of random and shuffle on every run
  --watch         run the program again whenever one of its files changes
  --sandbox       no files, folders, environment variables, network
                  nor other programs
  --format json   the output and the errors as JSON, for tools
  FILE may be `-`: the program is read from the standard input.
  At the root of a project, `rythme run` runs its program."#, r#"  --seed N        每次运行时 random 和 shuffle 抽到相同的结果
  --watch         程序的某个文件改变时重新运行程序
  --sandbox       不能使用文件、文件夹、环境变量、网络和其他程序
  --format json   以 JSON 输出结果和错误，供工具使用
  FILE 可以是 `-`：从标准输入读取程序。
  在项目根目录下，`rythme run` 运行项目的程序。"#),
        (r#"  --format json   the problems as JSON, for tools and AI assistants
  A folder checks every .ry file inside it; at the root of a project,
  `rythme check` checks the files of the project.
  Exit code: 0 without errors (warnings allowed), 1 with errors."#, r#"  --format json   以 JSON 输出问题，供工具和 AI 助手使用
  文件夹会检查其中的每个 .ry 文件；在项目根目录下，
  `rythme check` 检查项目的文件。
  退出码：没有错误时为 0（允许有警告），有错误时为 1。"#),
        (r#"  --filter NAME   only the tests whose name contains NAME
  --seed N        the same draws of random on every run
  --watch         run the tests again whenever a file changes
  --sandbox       no files, folders, environment variables, network
                  nor other programs
  --format json   the results as JSON
  Exit code: 0 when every test passes, 1 otherwise."#, r#"  --filter NAME   只运行名字包含 NAME 的测试
  --seed N        每次运行时 random 抽到相同的结果
  --watch         文件一改变就重新运行测试
  --sandbox       不能使用文件、文件夹、环境变量、网络和其他程序
  --format json   以 JSON 输出结果
  退出码：所有测试都通过时为 0，否则为 1。"#),
        (r#"  --check         only check, for continuous integration: exit code 1 when a
                  file must be formatted
  A folder formats all its .ry files; `-` reads the code from the standard
  input and writes it formatted."#, r#"  --check         只检查，用于持续集成：有文件需要格式化时
                  退出码为 1
  文件夹会格式化其中所有的 .ry 文件；`-` 从标准输入读取代码，
  并输出格式化后的代码。"#),
        (r#"  --dry-run       only show the changes, as a diff
  --all           also apply the fixes that are only likely
  --format json   the fixes as JSON
  Exit code: 0 when no error is left, 1 otherwise (with --dry-run: 1 when
  something would change)."#, r#"  --dry-run       只显示改动，以 diff 的形式
  --all           也应用只是可能正确的修复
  --format json   以 JSON 输出修复
  退出码：没有剩余错误时为 0，否则为 1（使用 --dry-run 时：
  如果会有改动则为 1）。"#),
        (r#"  --max N         show at most N steps
  --width N       cut the lines at N characters (20 at least)
  Without an expression, the steps of the whole file, line after line."#, r#"  --max N         最多显示 N 步
  --width N       在第 N 个字符处换行（至少 20）
  不给表达式时，逐行显示整个文件的步骤。"#),
        (r#"  In the debugger, `help` lists its commands: break, run, next, step,
  finish, where, print, locals, quit."#, r#"  在调试器中，`help` 会列出它的命令：break、run、next、step、
  finish、where、print、locals、quit。"#),
        ("  Your editor starts it: the VS Code extension does, for the debugger type `rythme`.", "  由编辑器启动它：VS Code 扩展会为调试器类型 `rythme` 启动它。"),
        (r#"  list            the exercises, from the easiest
  start NAME      write the file of an exercise, to complete
  check FILE.ry   run its tests and give hints"#, r#"  list            列出练习，从最简单的开始
  start NAME      写出某个练习的文件，等你完成
  check FILE.ry   运行它的测试并给出提示"#),
        (r#"  `rythme help` shows what a newcomer needs, `rythme help --all` every command
  and topic, `rythme help essentials` the functions most programs need,
  `rythme help builtins` every function, `rythme help llms` the whole language
  in one text (for AI assistants)."#, r#"  `rythme help` 给出入门所需的内容，`rythme help --all` 列出每个命令和主题，
  `rythme help essentials` 列出大多数程序需要的函数，`rythme help builtins` 列出
  每个函数，`rythme help llms` 用一个文本给出整个语言（供 AI 助手使用）。"#),
        ("  Without a code, the list of the codes; --format json gives them all.", "  不给代码时列出所有代码；--format json 会给出全部内容。"),
        ("  The value of the last expression is shown, unless it is ().", "  会显示最后一个表达式的值，除非它是 ()。"),
        ("  `:help` lists the commands of the interactive mode.", "  `:help` 会列出交互模式的命令。"),
        ("  --verbose       also the system, the languages, the functions and the formats", "  --verbose       同时显示系统、语言、函数和格式"),
        ("Then open a new shell.", "然后打开一个新的 shell。"),
        (r#"  rythme man > rythme.1 && man ./rythme.1
  To install it: put rythme.1 in a folder of the manual pages, like
  ~/.local/share/man/man1."#, r#"  rythme man > rythme.1 && man ./rythme.1
  安装方法：把 rythme.1 放进手册页的文件夹，
  例如 ~/.local/share/man/man1。"#),
        (r#"
Options of every command: --lang CODE ({codes}), --no-color
"#, r#"
所有命令的选项：--lang CODE（{codes}）、--no-color
"#),
        (r#"See also `rythme help {topic}`.
"#, r#"另见 `rythme help {topic}`。
"#),
        (r#"
Tools
  rythme CMD --help         the options of a command, like rythme test --help
  rythme run -              run the program read from the standard input
  rythme check FOLDER       check every .ry file of a folder
  rythme build FILE.ry      one program to give away, which runs without Rythme
  rythme completions SHELL  completion of the commands: bash, zsh, fish, powershell
  rythme man                the manual page of the command (rythme man > rythme.1)
  rythme version --verbose  the version, with the system and what Rythme contains
  rythme upgrade            how to install the latest version
"#, r#"
工具
  rythme CMD --help         某个命令的选项，例如 rythme test --help
  rythme run -              运行从标准输入读取的程序
  rythme check FOLDER       检查文件夹中的每个 .ry 文件
  rythme build FILE.ry      制作一个可以分发的程序，无需 Rythme 即可运行
  rythme completions SHELL  命令补全：bash、zsh、fish、powershell
  rythme man                命令的手册页（rythme man > rythme.1）
  rythme version --verbose  版本，以及系统和 Rythme 包含的内容
  rythme upgrade            如何安装最新版本
"#),
        ("unknown option `{bad}` for `rythme version`: the option is --verbose", "`rythme version` 没有选项 `{bad}`：唯一的选项是 --verbose"),
        ("`rythme upgrade` takes no argument, not `{bad}`", "`rythme upgrade` 不接受参数，`{bad}` 也不行"),
        (r#"This is rythme {v} ({exe}).
To install the latest version, type:
  {how}
The versions and what changed: https://github.com/maxlestage/Rythme/blob/master/CHANGELOG.md
Within 5.x, a program that runs keeps running, with the same output.
"#, r#"这是 rythme {v}（{exe}）。
要安装最新版本，请输入：
  {how}
各个版本及其变化：https://github.com/maxlestage/Rythme/blob/master/CHANGELOG.md
在 5.x 版本中，能运行的程序会一直能运行，并且输出相同。
"#),
        ("unknown shell `{s}`.", "未知的 shell `{s}`。"),
        ("which shell?", "哪个 shell？"),
        (r#"{what} Write one of bash, zsh, fish, powershell, like `rythme completions bash`
see `rythme completions --help`"#, r#"{what} 请写 bash、zsh、fish、powershell 之一，例如 `rythme completions bash`
参见 `rythme completions --help`"#),
        ("`rythme man` takes no argument, not `{bad}`", "`rythme man` 不接受参数，`{bad}` 也不行"),
        ("Name", "名称"),
        ("rythme - a small programming language with help everywhere", "rythme - 一门小巧的编程语言，处处有帮助"),
        ("Synopsis", "概要"),
        ("Description", "描述"),
        ("Rythme runs, checks, tests and formats programs written in Rythme. Without a command, `rythme` starts the interactive mode; `rythme file.ry` runs a program. Every message has a code explained by `rythme explain CODE`, and `rythme help` shows help on the language and its functions.", "Rythme 运行、检查、测试并格式化用 Rythme 写的程序。不带命令时，`rythme` 启动交互模式；`rythme file.ry` 运行一个程序。每条消息都有一个代码，可以用 `rythme explain CODE` 查看解释，`rythme help` 显示关于语言及其函数的帮助。"),
        ("Commands", "命令"),
        ("Options", "选项"),
        ("the language of the messages: {codes}", "消息的语言：{codes}"),
        ("messages without colors", "不带颜色的消息"),
        ("the help; after a command, its options", "帮助；放在命令后面时显示该命令的选项"),
        ("Environment", "环境"),
        ("the language of the messages, before LC_ALL, LC_MESSAGES and LANG", "消息的语言，优先于 LC_ALL、LC_MESSAGES 和 LANG"),
        ("when set, messages without colors", "设置后，消息不带颜色"),
        ("Exit status", "退出状态"),
        ("0 when everything went well; 1 after an error in the program, a failed test or a problem found; 2 for a command written wrongly. A program may choose its own code with exit(code).", "一切正常时为 0；程序出错、测试失败或发现问题时为 1；命令写错时为 2。程序可以用 exit(code) 选择自己的退出码。"),
        ("See also", "另见"),
        ("no .ry file in `{a}`", "`{a}` 中没有 .ry 文件"),
        ("the standard input cannot be read: {e}", "无法读取标准输入：{e}"),
        ("  `rythme run -- ARGS...` gives arguments to this program.", "  `rythme run -- ARGS...` 把参数传给这个程序。"),
        (
            r#"  Only the Rythme files (`use`) are inside. The files that the program reads
  (read_file...) are not: give them with it. They are looked for in the current
  folder, the one where the program is started."#,
            r#"  里面只包含 Rythme 文件（`use`）。程序读取的文件（read_file……）不在里面：
  请把它们和程序一起分发。程序会在当前文件夹中寻找它们，也就是启动程序时
  所在的文件夹。"#,
        ),
        // src/cli.rs: the commands of the package index
        ("take the newest versions that the ranges of rythme.toml allow", "采用 rythme.toml 中的版本范围所允许的最新版本"),
        (r#"  Without names, every dependency. rythme.toml does not change;
  rythme.lock gets the new versions."#, r#"  不给名称时，更新所有依赖。rythme.toml 不变；
  rythme.lock 记下新版本。"#),
        (r#"the argument `{shown}` is not valid UTF-8: Rythme reads only names and words written in UTF-8; rename the file, or give the program its input another way"#, r#"参数 `{shown}` 不是有效的 UTF-8：Rythme 只读取用 UTF-8 书写的名称和单词；请重命名该文件，或用其他方式给程序提供输入"#),
        // REBOL: its names, read, the help of its habits, rythme help rebol
        ("a word given as a value is a symbol, written with `:` before it: `:{word}` (REBOL writes `'{word}`); a text is written with double quotes: \"{word}\"", r#"作为值的单词是一个符号，前面加 `:`：`:{word}`（REBOL 写作 `'{word}`）；文本用双引号写："{word}""#),
        ("a file is named by a text: `read(\"notes.txt\")` (REBOL writes `%notes.txt`); `%` gives the remainder of a division: `7 % 3`", r#"文件用文本来命名：`read("notes.txt")`（REBOL 写作 `%notes.txt`）；`%` 给出除法的余数：`7 % 3`"#),
        ("to give `{name}` a value, write `{name} = ...`: `{name}: value` is how REBOL writes it, but in Rythme a `:` after a name starts its type, as in `total: Int = 10`", r#"要给 `{name}` 一个值，写 `{name} = ...`：`{name}: 值` 是 REBOL 的写法，但在 Rythme 中，名字后面的 `:` 开始它的类型，比如 `total: Int = 10`"#),
        ("`either condition [a] [b]` is written `if condition then a else b`", r#"`either 条件 [a] [b]` 写作 `if 条件 then a else b`"#),
        ("functions are written `fn name(x) = x * 2`, without parameters `fn hello() = print(\"hi\")`, and anonymous ones `fn(x) = x * 2`", r#"函数写作 `fn name(x) = x * 2`，没有参数时写 `fn hello() = print("hi")`，匿名函数写 `fn(x) = x * 2`"#),
        ("errors are values in Rythme: an operation that may fail gives `Ok(value)` or `Err(message)`; `unwrap_or(result default)` keeps a default", r#"在 Rythme 中错误是值：可能失败的操作给出 `Ok(值)` 或 `Err(消息)`；`unwrap_or(结果 默认值)` 保留一个默认值"#),
        ("there is no `make`: write a record directly, like `{{name: \"Ada\" age: 36}}`, or a changed copy, `{{..person age: 37}}`", r#"没有 `make`：直接写一个记录，比如 `{{name: "Ada" age: 36}}`，或者一个修改过的副本，`{{..person age: 37}}`"#),
        ("write `get(list i)`: an Option, with positions counted from 0 (`get(xs 1)` is the second element); `xs[1]` stops the program if it is missing", r#"写 `get(list i)`：一个 Option，位置从 0 开始数（`get(xs 1)` 是第二个元素）；如果缺少，`xs[1]` 会停止程序"#),
        ("`rythme help builtins` lists every built-in function, and `help(f)` explains one", r#"`rythme help builtins` 列出所有内置函数，`help(f)` 解释其中一个"#),
        (
            r#"COMING FROM REBOL

REBOL showed that a language can be small and still do a lot: a few words
that say what they do, one word to read a file or a web page, values that
can be printed and read again. Rythme keeps that spirit, with values that
never change and errors that are values:

  page = read("https://example.com")                  # read http://example.com
  unwrap(write_file("copy.html" unwrap_or(page "")))  # write %copy.html page
  name = input("Your name? ")                         # name: ask "Your name? "
  print(join(["Hello, " name "!"]))                   # print rejoin ["Hello, " name "!"]
  [1 2 3] |> debug |> sum |> print                    # probe shows [1 2 3], then 6

The same as in REBOL
  words that say what they do   print debug input read write_file now random
  questions                     is_empty file_exists is_some is_none
                                is_even is_odd (a question gives true or false)
  symbols                       :ok, like 'ok in REBOL (a word as a value)
  blocks without commas         [1 2 3], f(a b), print(a b), {name: "Ada" age: 36};
                                first, last, reverse, sort, unique (first and
                                last give an Option)
  help                          help(map), rythme help map; rythme help
                                builtins lists every function, as what does

The REBOL names of Rythme 1, removed in Rythme 2.0 (rythme fix writes the new ones)
  probe → debug, ask → input, form → text, mold → inspect, rejoin → join,
  length? → len, uppercase → upper, lowercase → lower, foreach → each,
  map_each → map, remove_each → reject, found? → is_some, none? → is_none,
  write → write_file, exists? → file_exists, info? → file_info,
  delete → delete_file, make_dir → create_folder, enbase → base64_encode,
  debase → base64_decode, dehex → url_decode, wait → sleep, quit → exit.
  read gives the text of a file, or of a web address.

What is written differently
  x: 10                         x = 10 (x: Int = 10 gives its type too)
  %notes.txt                    "notes.txt": a file is named by a text
  'ok                           :ok
  func [x] [x * 2]              fn(x) = x * 2, or fn double(x) = x * 2
  does [print "hi"]             fn hello() = print("hi")
  either c [a] [b], if c [a]    if c then a else b, if c then a
  loop 3 [...], repeat i 3 [...]
                                for i in 1..3 do ... end
  foreach x xs [...]            for x in xs do ... end, or each(xs f)
  f a b                         f(a b)
  ; a comment                   # a comment
  obj/field, make object! [...] obj.field, and records {name: "Ada" age: 36}
  append xs 4                   push(xs 4): a new list, xs stays as it was
  pick xs 2                     get(xs 1): an Option, positions from 0
  attempt [...], try            Ok(x) or Err(message), and ? to pass it on
  switch, case                  match value ... end, one case per line
  parse                         split, find_all, captures: regular
                                expressions (rythme help regex)

Operators follow the rules of mathematics, not the order of the line:
1 + 2 * 3 is 7 (REBOL gives 9). Write (1 + 2) * 3 for 9."#,
            r#"从 REBOL 转过来

REBOL 证明了一门语言可以很小却能做很多事：几个说清自己做什么的单词，用一个
单词读文件或网页，值可以打印出来再读回去。Rythme 保留了这种精神，同时值永
远不变，错误也是值：

  page = read("https://example.com")                  # read http://example.com
  unwrap(write_file("copy.html" unwrap_or(page "")))  # write %copy.html page
  name = input("你的名字？")                               # name: ask "你的名字？"
  print(join(["你好，" name "！"]))                       # print rejoin ["你好，" name "！"]
  [1 2 3] |> debug |> sum |> print                    # probe 显示 [1 2 3]，然后 6

和 REBOL 一样
  清楚的单词                    print debug input read write_file now random
  问题                          is_empty file_exists is_some is_none
                                is_even is_odd（问题给出 true 或 false）
  符号                          :ok，就像 REBOL 的 'ok（作为值的单词）
  不用逗号的块                  [1 2 3]、f(a b)、print(a b)、{name: "Ada" age: 36}；
                                first、last、reverse、sort、unique（first 和
                                last 给出 Option）
  帮助                          help(map)、rythme help map；rythme help
                                builtins 列出所有函数，就像 what

Rythme 1 的 REBOL 名字，已在 Rythme 2.0 中移除（rythme fix 会写成新名字）
  probe → debug, ask → input, form → text, mold → inspect, rejoin → join,
  length? → len, uppercase → upper, lowercase → lower, foreach → each,
  map_each → map, remove_each → reject, found? → is_some, none? → is_none,
  write → write_file, exists? → file_exists, info? → file_info,
  delete → delete_file, make_dir → create_folder, enbase → base64_encode,
  debase → base64_decode, dehex → url_decode, wait → sleep, quit → exit.
  read 给出文件或网址的文本。

写法不同的地方
  x: 10                         x = 10（x: Int = 10 同时给出类型）
  %notes.txt                    "notes.txt"：文件用文本来命名
  'ok                           :ok
  func [x] [x * 2]              fn(x) = x * 2，或 fn double(x) = x * 2
  does [print "hi"]             fn hello() = print("hi")
  either c [a] [b], if c [a]    if c then a else b，if c then a
  loop 3 [...], repeat i 3 [...]
                                for i in 1..3 do ... end
  foreach x xs [...]            for x in xs do ... end，或 each(xs f)
  f a b                         f(a b)
  ; 注释                        # 注释
  obj/field, make object! [...] obj.field，以及记录 {name: "Ada" age: 36}
  append xs 4                   push(xs 4)：一个新列表，xs 保持不变
  pick xs 2                     get(xs 1)：一个 Option，位置从 0 开始
  attempt [...], try            Ok(x) 或 Err(消息)，用 ? 传递下去
  switch, case                  match 值 ... end，每行一个情况
  parse                         split、find_all、captures：正则表达式
                                （rythme help regex）

运算符遵循数学规则，而不是这一行的顺序：1 + 2 * 3 是 7（REBOL 给出 9）。
要得到 9，写 (1 + 2) * 3。"#,
        ),
        ("Reads a whole text from a file or from a web address (http:// or https://), as REBOL does: `Ok(text)`, or `Err(message)`. The same as `read_file` for a file and `http_get` for a web address; `write_file` writes it back.", "从文件或网址（http:// 或 https://）读取整个文本，就像 REBOL 那样：`Ok(文本)`，或 `Err(消息)`。对文件等同于 `read_file`，对网址等同于 `http_get`；`write_file` 把它写回去。"),
        // src/tools.rs, src/project.rs, src/cli.rs: rythme install facile
        ("download the dependencies of the project; rythme install facile installs Facile, the web framework", "下载项目的依赖；rythme install facile 安装 Web 框架 Facile"),
        (r#"`rythme install` installs the dependencies of `rythme.toml`, or Facile with `rythme install facile` (not `{a}`)
see `rythme help projects`"#, r#"`rythme install` 安装 `rythme.toml` 的依赖，或者用 `rythme install facile` 安装 Facile（不是 `{a}`）
参见 `rythme help projects`"#),
        ("`{name}` needs a value", "`{name}` 需要一个值"),
        ("unknown option `{other}`: `rythme install facile [--version v0.2.0] [--dir FOLDER]`", "未知选项 `{other}`：`rythme install facile [--version v0.2.0] [--dir 文件夹]`"),
        ("Facile has no ready-to-use program for this system ({os} {arch}): it runs on Linux and macOS, and on Windows in WSL", "Facile 没有适用于这个系统（{os} {arch}）的现成程序：它在 Linux 和 macOS 上运行，在 Windows 上需要 WSL"),
        ("Downloading {asset} ({version})...", "正在下载 {asset}（{version}）..."),
        ("could not download {from}: {e}", "无法下载 {from}：{e}"),
        ("{asset} is not listed in SHA256SUMS", "{asset} 不在 SHA256SUMS 中"),
        ("the SHA-256 checksum of {asset} is wrong (expected {expected}, got {actual}); nothing was installed", "{asset} 的 SHA-256 校验和不对（应为 {expected}，实际为 {actual}）；没有安装任何东西"),
        ("Checksum verified (SHA-256).", "校验和已确认（SHA-256）。"),
        ("could not extract {asset}: {e}", "无法解压 {asset}：{e}"),
        (r#"Facile {version} is installed: {shown}
Try it: facile new my-app, then facile dev my-app
"#, r#"Facile {version} 已安装：{shown}
试试看：facile new my-app，然后 facile dev my-app
"#),
        // The registry of packages: src/registry.rs, src/packages.rs, src/project.rs, src/cli.rs
        ("search the registry of packages", "在包注册表中搜索"),
        ("what the registry says of a package: its versions, license and owners", "注册表对一个包的说明：它的版本、许可证和所有者"),
        ("add a package of the registry to the project, then install it", "把注册表中的包加入项目，然后安装它"),
        ("check a package, then send it to the registry (--dry-run: only show what it sends)", "检查一个包，然后把它发送到注册表（--dry-run：只显示要发送的内容）"),
        ("withdraw a version from the registry (--undo brings it back)", "从注册表撤回一个版本（--undo 恢复它）"),
        ("keep an API token of the registry, read from the standard input", "保存注册表的一个 API 令牌，从标准输入读取"),
        ("forget the API token of the registry", "忘掉注册表的 API 令牌"),
        (
            r#"  --format json   the packages found as JSON
  --update        with a package index: download its newest copy first
  Without words, every package (on a registry, the 100 newest)."#,
            r#"  --format json   以 JSON 输出找到的包
  --update        使用包索引时：先下载它最新的副本
  不给关键词时，列出所有包（在注册表上是最新的 100 个）。"#,
        ),
        (
            r#"  --format json   the package and its versions as JSON
  --update        with a package index: download its newest copy first"#,
            r#"  --format json   以 JSON 输出包和它的版本
  --update        使用包索引时：先下载它最新的副本"#,
        ),
        (
            r#"  NAME@RANGE      a range of versions, like mathlib@1.2; without a range,
                  the newest version
  rythme.toml gets the range, rythme.lock the exact version and its checksum."#,
            r#"  NAME@RANGE      一个版本范围，比如 mathlib@1.2；不给范围时，
                  取最新的版本
  rythme.toml 记录范围，rythme.lock 记录确切的版本和它的校验和。"#,
        ),
        (
            r#"  Checks rythme.toml, rythme check and rythme test, makes the archive
  (rythme.toml, the .ry files, README, LICENSE, CHANGELOG), shows its files,
  then sends it with the token of rythme login (or RYTHME_TOKEN).
  --dry-run         check and show, send nothing
  --verify FILE...  with a package index of git: its check of its entries"#,
            r#"  检查 rythme.toml、rythme check 和 rythme test，制作归档
  （rythme.toml、.ry 文件、README、LICENSE、CHANGELOG），显示其中的文件，
  然后用 rythme login 的令牌（或 RYTHME_TOKEN）发送它。
  --dry-run         只检查和显示，不发送任何东西
  --verify FILE...  使用 git 包索引时：检查它的条目"#,
        ),
        (
            r#"  A withdrawn version is never chosen again, but the projects whose
  rythme.lock has it still install it. --undo brings it back. Owners only."#,
            r#"  撤回的版本再也不会被选中，但 rythme.lock 中有它的项目
  仍然会安装它。--undo 恢复它。只有所有者可以操作。"#,
        ),
        (
            r#"  Paste a token made on the account page of the registry; it is kept in
  RYTHME_HOME/credentials.toml, readable only by you. Also: rythme login < file."#,
            r#"  粘贴在注册表账户页面上创建的令牌；它保存在
  RYTHME_HOME/credentials.toml 中，只有你能读取。也可以：rythme login < 文件。"#,
        ),
        ("no version of `{name}` on the registry {url} fits `{range}`", "注册表 {url} 中没有符合 `{range}` 的 `{name}` 版本"),
        ("give a `registry` or an `index`, not both", "请给出 `registry` 或 `index`，不要两个都给"),
        ("`registry` is a registry of packages (https://...), `index` a package index of git or a folder", "`registry` 是一个包注册表（https://...），`index` 是一个 git 包索引或一个文件夹"),
        ("owners", "所有者"),
        ("Its page: {}", "它的页面：{}"),
        ("`{name}` came from {from}: it now comes from the registry", "`{name}` 原来来自 {from}：现在它来自注册表"),
        ("the registry shows it, and needs it", "注册表会显示它，也需要它"),
        ("no API token for the registry {url}", "没有注册表 {url} 的 API 令牌"),
        ("Checking `{name}` {version} before publishing it on {url}", "在把 `{name}` {version} 发布到 {url} 之前进行检查"),
        (r#"`{f}` cannot go into the archive: a path of at most 512 characters, without `\`, `:` or control characters"#, r#"`{f}` 不能放进归档：路径最多 512 个字符，不能有 `\`、`:` 或控制字符"#),
        ("{n} files: the registry takes at most {max}", "{n} 个文件：注册表最多接受 {max} 个"),
        ("The archive {name}-{version}.tar.gz: {n} file(s), {size} bytes", "归档 {name}-{version}.tar.gz：{n} 个文件，{size} 字节"),
        ("  {f} ({bytes} bytes)", "  {f}（{bytes} 字节）"),
        ("  checksum: {checksum}", "  校验和：{checksum}"),
        ("the archive of `{name}` {version} is too large for the registry", "`{name}` {version} 的归档对注册表来说太大了"),
        ("at most 10 MB, and 64 MB once unpacked", "最多 10 MB，解压后最多 64 MB"),
        ("Nothing was sent (--dry-run): `rythme publish` sends it to {url}", "什么都没有发送（--dry-run）：`rythme publish` 会把它发送到 {url}"),
        ("Sending it to {url}", "正在发送到 {url}"),
        ("✓ Published `{name}` {version} on {url}: {page}", "✓ 已在 {url} 发布 `{name}` {version}：{page}"),
        ("Anyone can add it to a project with `rythme add {name}`; `rythme yank {name}@{version}` withdraws this version", "任何人都可以用 `rythme add {name}` 把它加入项目；`rythme yank {name}@{version}` 撤回这个版本"),
        ("which version? Example: rythme yank mathlib@1.2.0 (and rythme yank mathlib@1.2.0 --undo to bring it back)", "哪个版本？例如：rythme yank mathlib@1.2.0（用 rythme yank mathlib@1.2.0 --undo 恢复它）"),
        ("like `rythme yank {name}@1.2.0`", "比如 `rythme yank {name}@1.2.0`"),
        ("`{name}` {version} is back on {url}: it can be chosen again", "`{name}` {version} 已在 {url} 恢复：它可以再次被选中"),
        ("Withdrew `{name}` {version} on {url}: it is no longer chosen, but the projects whose `rythme.lock` has it still install it", "已在 {url} 撤回 `{name}` {version}：它不会再被选中，但 `rythme.lock` 中有它的项目仍然会安装它"),
        (
            r#"`rythme login` reads the token from its standard input, never from the command line (`{a}`), which the shell keeps in its history
run `rythme login`, then paste the token"#,
            r#"`rythme login` 从标准输入读取令牌，从不从命令行读取（`{a}`），因为 shell 会把命令行保存在历史中
请运行 `rythme login`，然后粘贴令牌"#,
        ),
        ("Paste an API token of {url} (made on {page}), then press Enter:", "请粘贴 {url} 的 API 令牌（在 {page} 创建），然后按回车："),
        ("no token was given", "没有给出令牌"),
        ("this is not an API token: one word, without spaces or quotes", "这不是 API 令牌：应该是一个词，没有空格或引号"),
        ("Token kept for {url} in {shown} (readable only by you)", "已在 {shown} 中保存 {url} 的令牌（只有你能读取）"),
        ("The variable RYTHME_TOKEN is set: it is used instead", "已设置变量 RYTHME_TOKEN：会使用它"),
        ("`rythme logout` takes no argument (`{a}`)", "`rythme logout` 不接受参数（`{a}`）"),
        ("Logged out of {url}: its token was removed from {shown}", "已从 {url} 登出：它的令牌已从 {shown} 中删除"),
        ("No token was kept for {url}", "没有保存 {url} 的令牌"),
        ("The variable RYTHME_TOKEN is still set", "变量 RYTHME_TOKEN 仍然设置着"),
        ("the registry, version {range}", "注册表，版本 {range}"),
        ("{range} from the registry ({how})", "{range} 来自注册表（{how}）"),
        ("the registry gives `{dep_name}` {wanted}, but its `rythme.toml` says `{found}` {version}", "注册表给出的是 `{dep_name}` {wanted}，但它的 `rythme.toml` 写的是 `{found}` {version}"),
        ("tell the maintainers of the registry", "请告诉注册表的维护者"),
        ("`{u}` is not the address of a registry: write `https://...` (`http://` only for this computer: 127.0.0.1 or localhost)", "`{u}` 不是注册表的地址：请写 `https://...`（`http://` 只用于这台电脑：127.0.0.1 或 localhost）"),
        ("the program `tar` was not found", "找不到程序 `tar`"),
        ("Rythme uses tar to make and open the archives of packages", "Rythme 用 tar 制作和打开包的归档"),
        ("install it: it comes with Windows 10, macOS and Linux", "请安装它：Windows 10、macOS 和 Linux 都自带它"),
        ("tar failed: {said}", "tar 失败：{said}"),
        ("set by `registry` in `rythme.toml`", "由 `rythme.toml` 中的 `registry` 指定"),
        ("set by the variable RYTHME_REGISTRY", "由变量 RYTHME_REGISTRY 指定"),
        ("the program `curl` was not found", "找不到程序 `curl`"),
        ("Rythme uses curl to reach the registry of packages", "Rythme 用 curl 访问包注册表"),
        ("install it: it comes with Windows 10, macOS and most Linux systems (on Debian or Ubuntu: sudo apt install curl)", "请安装它：Windows 10、macOS 和大多数 Linux 系统都自带它（在 Debian 或 Ubuntu 上：sudo apt install curl）"),
        ("cannot reach the registry {url}", "无法访问注册表 {url}"),
        ("curl says: {said}", "curl 的输出：{said}"),
        ("check the connection to the network; with `rythme.lock` and the packages already downloaded, `rythme install` needs no network", "请检查网络连接；有了 `rythme.lock` 和已经下载的包，`rythme install` 不需要网络"),
        ("the registry {url} refused the API token", "注册表 {url} 拒绝了 API 令牌"),
        ("you are not an owner of `{name}` on {url}", "你不是 {url} 上 `{name}` 的所有者"),
        ("only its owners publish and withdraw its versions: choose another `name` in `rythme.toml`, or ask an owner", "只有它的所有者才能发布和撤回它的版本：请在 `rythme.toml` 中换一个 `name`，或者请所有者帮忙"),
        ("{what} is not on the registry {url}", "{what} 不在注册表 {url} 中"),
        ("{what} is already published on {url}", "{what} 已经发布在 {url} 上"),
        ("a published version never changes: raise `version` in `rythme.toml`", "已发布的版本永远不会改变：请在 `rythme.toml` 中提高 `version`"),
        ("the archive of {what} is too large for the registry", "{what} 的归档对注册表来说太大了"),
        ("the registry {url} refused {what}", "注册表 {url} 拒绝了 {what}"),
        ("fix `rythme.toml` as it says, then run `rythme publish` again", "按它说的修改 `rythme.toml`，然后再次运行 `rythme publish`"),
        ("too many requests to the registry {url}", "对注册表 {url} 的请求太多"),
        ("wait a minute, then try again", "请等一分钟，然后再试"),
        ("the registry {url} cannot reach its storage right now", "注册表 {url} 现在无法访问它的存储"),
        ("try again in a moment", "请稍后再试"),
        ("the registry {url} refused the request for {what}", "注册表 {url} 拒绝了对 {what} 的请求"),
        ("the registry {url} answered {status} for {what}", "注册表 {url} 对 {what} 的回答是 {status}"),
        ("the registry says: {said}", "注册表的回答：{said}"),
        ("the registry {url} sent an answer that Rythme cannot read", "注册表 {url} 发来了 Rythme 无法读取的回答"),
        ("check the address of the registry (`registry` in `rythme.toml`, or the variable RYTHME_REGISTRY)", "请检查注册表的地址（`rythme.toml` 中的 `registry`，或变量 RYTHME_REGISTRY）"),
        ("make an API token on {page}, then give it to `rythme login` (or to the variable RYTHME_TOKEN)", "请在 {page} 创建一个 API 令牌，然后把它交给 `rythme login`（或变量 RYTHME_TOKEN）"),
        ("no package `{name}` on the registry {url}", "注册表 {url} 中没有包 `{name}`"),
        ("the registry gives another checksum for `{name}` {version} than `rythme.lock`", "注册表给出的 `{name}` {version} 的校验和与 `rythme.lock` 中的不同"),
        (
            r#"expected: {checksum}
found:    {}"#,
            r#"期望：{checksum}
实际：{}"#,
        ),
        ("a published version never changes: do not use this version, and tell the maintainers of the registry", "已发布的版本永远不会改变：不要使用这个版本，并告诉注册表的维护者"),
        ("the archive of `{name}` {version} does not have its checksum", "`{name}` {version} 的归档与它的校验和不符"),
        (
            r#"expected: {checksum}
found:    {found}"#,
            r#"期望：{checksum}
实际：{found}"#,
        ),
        ("do not use this version; tell the maintainers of the registry", "不要使用这个版本；请告诉注册表的维护者"),
        ("the archive of `{name}` {version} is refused: {why}", "`{name}` {version} 的归档被拒绝：{why}"),
        ("more than {MAX_FILES} files", "超过 {MAX_FILES} 个文件"),
        ("the path `{}` goes out of its folder", "路径 `{}` 超出了它的文件夹"),
        ("`{}` is not a plain file", "`{}` 不是普通文件"),
        ("it has no `rythme.toml` at its root", "它的根目录中没有 `rythme.toml`"),
        ("`{shown}` cannot be read", "无法读取 `{shown}`"),
        ("delete it, then run `rythme login` again", "请删除它，然后再次运行 `rythme login`"),
        (
            r#"PACKAGES AND THE REGISTRY

There is no public registry for now: a package comes from git or from a
folder (`rythme help projects`), or from a registry that you choose, with
`registry = "https://packages.example.org"` in rythme.toml or the variable
RYTHME_REGISTRY. Accounts and their API tokens are made on its pages. A
package index of git or a folder, as before: `index = "..."` in rythme.toml,
or RYTHME_INDEX.

With a registry chosen:

  rythme search vectors      # the packages whose name, description or keywords say it
  rythme info mathlib        # its description, license, owners, versions
  rythme add mathlib         # adds `mathlib = { version = "^1.2.0" }` to rythme.toml,
                             #   then installs it (rythme.lock keeps the version and its checksum)
  rythme add mathlib@1.1     # a range of versions of your choice
  rythme update              # the newest version in the range of each dependency
  rythme login               # keeps an API token, pasted on the standard input
  rythme publish             # checks your package, then sends it (--dry-run: only shows it)
  rythme audit               # are the installed packages those that their authors signed?
  rythme yank mathlib@1.2.0  # withdraws a version (--undo brings it back)

A dependency from the registry gives a range of versions:

  [dependencies]
  mathlib = { version = "^1.2.0" }    # 1.2.0 or newer, below 2.0.0 (the default)
  geometry = { version = "~0.3.1" }   # 0.3.x, from 0.3.1
  tools = { version = "=1.0.0" }      # exactly this one

`rythme install` takes the version of rythme.lock while it is in the range,
and `rythme update` the newest one; a withdrawn version is never chosen,
but a project whose rythme.lock has it still installs it.

Safety: names are Rythme names (no `/`, no `..`), the registry is reached
with https, each archive must have the checksum of the registry (and of
rythme.lock), its files must stay in their folder, and nothing of a package
runs when it is installed.

Publishing: make an API token on the account page of the registry, give it
to `rythme login` (kept in RYTHME_HOME/credentials.toml, readable only by
you; or the variable RYTHME_TOKEN), then `rythme publish` checks rythme.toml
(description, license), `rythme check` and `rythme test`, and sends
rythme.toml, the .ry files, README, LICENSE and CHANGELOG. A published
version never changes.

`rythme publish` signs the package with your key (RYTHME_HOME/signing.key,
made the first time, or the variable RYTHME_SIGNING_KEY). rythme.lock keeps
this key, and refuses a next version signed with another one: keep a copy
of the file, and show it to nobody."#,
            r#"包和注册表

目前没有公共注册表：包来自 git 或文件夹（`rythme help projects`），
或者来自你选择的注册表：在 rythme.toml 中写
`registry = "https://packages.example.org"`，或设置变量 RYTHME_REGISTRY。
账户和它们的 API 令牌在该注册表的页面上创建。和以前一样使用 git 包索引
或文件夹：在 rythme.toml 中写 `index = "..."`，或设置 RYTHME_INDEX。

选好注册表之后：

  rythme search vectors      # 名字、描述或关键词中含有它的包
  rythme info mathlib        # 它的描述、许可证、所有者、版本
  rythme add mathlib         # 把 `mathlib = { version = "^1.2.0" }` 加入 rythme.toml，
                             #   然后安装它（rythme.lock 保存版本和它的校验和）
  rythme add mathlib@1.1     # 你自己选择的版本范围
  rythme update              # 每个依赖在其范围内的最新版本
  rythme login               # 保存一个 API 令牌，从标准输入粘贴
  rythme publish             # 检查你的包，然后发送它（--dry-run：只显示它）
  rythme audit               # 安装的包是作者签名的那些吗？
  rythme yank mathlib@1.2.0  # 撤回一个版本（--undo 恢复它）

来自注册表的依赖给出一个版本范围：

  [dependencies]
  mathlib = { version = "^1.2.0" }    # 1.2.0 或更新，低于 2.0.0（默认）
  geometry = { version = "~0.3.1" }   # 0.3.x，从 0.3.1 起
  tools = { version = "=1.0.0" }      # 正好这个版本

只要 rythme.lock 中的版本还在范围内，`rythme install` 就用它，
`rythme update` 则取最新的版本；撤回的版本永远不会被选中，
但 rythme.lock 中有它的项目仍然会安装它。

安全：名字都是 Rythme 名字（没有 `/`，没有 `..`），通过 https 访问注册表，
每个归档都必须符合注册表（以及 rythme.lock）给出的校验和，其中的文件必须
留在自己的文件夹中，安装包时不会运行包里的任何东西。

发布：在注册表的账户页面上创建一个 API 令牌，把它交给 `rythme login`
（保存在 RYTHME_HOME/credentials.toml 中，只有你能读取；或者使用变量
RYTHME_TOKEN），然后 `rythme publish` 会检查 rythme.toml（描述、许可证）、
`rythme check` 和 `rythme test`，并发送 rythme.toml、.ry 文件、README、
LICENSE 和 CHANGELOG。已发布的版本永远不会改变。

`rythme publish` 用你的密钥给包签名（第一次时生成的 RYTHME_HOME/signing.key，
或变量 RYTHME_SIGNING_KEY）。rythme.lock 会记住这个密钥，并拒绝用另一个密钥签名的
下一个版本：请保存这个文件的副本，不要给任何人看。"#,
        ),
        ("make one program to give away, which runs without Rythme", "制作一个可以分发的程序，无需 Rythme 即可运行"),
        (r#"  -o OUTPUT       the program to write (by default the name of the file
                  without .ry, with .exe for Windows)
  --native        machine code: the same program, often several times faster
                  (downloads its compiler the first time)
  --for SYSTEM    for another system: linux-x86_64, linux-arm64, macos-arm64,
                  macos-x86_64, windows-x86_64, windows-arm64, or wasm
                  (WebAssembly: one file for all of them); downloads
                  the rythme of that system
  The program is checked first, and holds every file it uses. Its arguments
  are all for args() and options(). At the root of a project, `rythme build`
  makes its program. Built for macOS on another system, it may need
  `codesign --force -s - PROGRAM` on the Mac."#, r#"  -o OUTPUT       要写出的程序（默认为去掉 .ry 的文件名，
                  Windows 下加上 .exe）
  --native        机器码：同样的程序，常常快好几倍
                  （第一次会下载它的编译器）
  --for SYSTEM    为另一个系统构建：linux-x86_64、linux-arm64、macos-arm64、
                  macos-x86_64、windows-x86_64、windows-arm64，或 wasm
                  （WebAssembly：一个文件，所有系统通用）；
                  会下载该系统的 rythme
  程序会先被检查，并包含它用到的每个文件。它的参数全部交给
  args() 和 options()。在项目根目录下，`rythme build` 构建项目的程序。
  在其他系统上为 macOS 构建的程序，可能需要在 Mac 上运行
  `codesign --force -s - PROGRAM`。"#),
        ("this program, made by `rythme build`, is damaged: build it again", "这个由 `rythme build` 制作的程序已损坏：请重新构建"),
        ("see `rythme build --help`", "参见 `rythme build --help`"),
        ("unknown system `{value}` for `--for`: write one of {known}", "`--for` 不认识系统 `{value}`：请写 {known} 之一"),
        ("unknown option `{a}`: `rythme build FILE.ry [-o OUTPUT] [--native] [--for SYSTEM]`", "未知选项 `{a}`：`rythme build FILE.ry [-o OUTPUT] [--native] [--for SYSTEM]`"),
        ("cannot run `{}`: {e}", "无法运行 `{}`：{e}"),
        ("`--native` does not exist for {system} yet, only for {known}; without it, `rythme build` works here too", "`--native` 还不支持 {system}，只支持 {known}；不加它，`rythme build` 在这里也能用"),
        ("Kept in {} for the next times.", "已保存在 {}，供以后使用。"),
        ("`--native` makes a program for this computer only: leave out `--for`, or `--native`", "`--native` 只为这台计算机制作程序：请去掉 `--for`，或去掉 `--native`"),
        (" (machine code)", "（机器码）"),
        ("code that holds this many values at once (make several functions of it)", "同时保存这么多值的代码（请把它拆成几个函数）"),
        ("a constructor used as a value", "把构造器当作值使用"),
        ("a list used in this way", "这样使用的列表"),
        ("`{}`, a function whose name changes", "`{}`，它是名字会改变的函数"),
        ("a function used as a value in this way", "这样当作值使用的函数"),
        ("`{}` used as a value", "把 `{}` 当作值使用"),
        ("{at}: not supported in machine code yet: {what}", "{at}：机器码暂不支持：{what}"),
        ("`{shown}` is a file of the program: choose another name with `-o`", "`{shown}` 是程序的一个文件：请用 `-o` 选择另一个名字"),
        ("the program is too large", "程序太大"),
        ("nothing was built: without `--native`, `rythme build` makes a program of it", "没有构建任何东西：不加 `--native`，`rythme build` 可以用它制作程序"),
        ("two constructors named `{}`", "两个名为 `{}` 的构造器"),
        ("`rythme build` makes one program at a time, from one file (not also `{a}`)", "`rythme build` 一次只从一个文件制作一个程序（不能再加上 `{a}`）"),
        ("which file? Example: rythme build hello.ry", "哪个文件？例如：rythme build hello.ry"),
        ("✗ {shown}: {n} error(s), nothing was built", "✗ {shown}：{n} 个错误，没有构建任何东西"),
        ("`{out_shown}` is a folder: give the name of the program to write, like `-o {out_shown}/program`", "`{out_shown}` 是一个文件夹：请给出要写出的程序名，例如 `-o {out_shown}/program`"),
        ("the program cannot be written over `{out_shown}`: choose another name with `-o`", "程序不能覆盖 `{out_shown}`：请用 `-o` 换一个名字"),
        ("cannot find the program rythme itself: {e}", "找不到 rythme 程序本身：{e}"),
        (r#"Built {out_shown} for {target}{kind}: {count} Rythme file(s), {size} MB.
It runs without Rythme: {start}
"#, r#"已为 {target}{kind} 构建 {out_shown}：{count} 个 Rythme 文件，{size} MB。
无需 Rythme 即可运行：{start}
"#),
        ("warning: `codesign --force -s - {shown}` failed: {said}", "警告：`codesign --force -s - {shown}` 失败：{said}"),
        ("On the Mac, if macOS refuses to start it, sign it again there: codesign --force -s - {shown}", "在 Mac 上，如果 macOS 拒绝启动它，请在那里重新签名：codesign --force -s - {shown}"),
        ("the SHA-256 checksum of {asset} is wrong (expected {expected}, got {actual}); nothing was built", "{asset} 的 SHA-256 校验和不对（应为 {expected}，实际为 {actual}）；没有构建任何东西"),
        ("it does not contain {name}", "其中没有 {name}"),
        ("the rythme {version} of {target} cannot run programs made by `rythme build` (it was made before them); nothing was built", "{target} 的 rythme {version} 无法运行 `rythme build` 制作的程序（它比这个功能更早）；没有构建任何东西"),
        ("a port goes from 0 to 65535, not {p}", "端口的范围是 0 到 65535，不能是 {p}"),
        ("`serve` needs a port, like 8080, or an address, like \"0.0.0.0:8080\", not {got}", "`serve` 需要一个端口（如 8080）或一个地址（如 \"0.0.0.0:8080\"），而不是 {got}"),
        ("Serving on http://{at} (Ctrl-C to stop)", "服务器运行在 http://{at}（按 Ctrl-C 停止）"),
        ("{address} is already used by another program: choose another port, or stop that program", "{address} 已被另一个程序占用：请换一个端口，或停止那个程序"),
        ("permission denied to listen on {address}: the ports below 1024 need special rights, choose one like 8080", "没有权限监听 {address}：1024 以下的端口需要特殊权限，请选择像 8080 这样的端口"),
        ("cannot listen on {address}: {e}", "无法监听 {address}：{e}"),
        ("the function given to `serve` must return a text or a record {{status headers body}}, but it returned {got}", "传给 `serve` 的函数必须返回一个文本或一个记录 {{status headers body}}，但它返回了 {got}"),
        ("the status of a response is a whole number from 100 to 599, like 200 or 404, not {got}", "响应的状态是 100 到 599 之间的整数，如 200 或 404，而不是 {got}"),
        ("a header of a response cannot hold a line break or a control character, and its name is a word without `:` or space", "响应的头不能包含换行符或控制字符，头的名称是一个不含 `:` 和空格的词"),
        ("the body of a response is a text, not {got}: `to_json(value)` or `text(value)` makes one", "响应的正文是一个文本，而不是 {got}：`to_json(value)` 或 `text(value)` 可以生成一个"),
        ("a response has the fields `status`, `headers` and `body`, not `{other}`", "响应的字段是 `status`、`headers` 和 `body`，而不是 `{other}`"),
        ("`move_cursor` counts rows and columns from 0 (the top left corner), so it needs numbers from 0 to 99999, not {row} and {column}", "`move_cursor` 从 0 开始计算行和列（左上角），所以需要 0 到 99999 之间的数，而不是 {row} 和 {column}"),
        ("the output of the program is not a terminal (but a file, another program or a test), so it has no size", "程序的输出不是终端（而是文件、另一个程序或测试），所以没有大小"),
        ("the terminal does not tell its size (the variables COLUMNS and LINES can give it)", "终端没有告知它的大小（变量 COLUMNS 和 LINES 可以提供）"),
        ("`style` needs a style like :red, or a list of styles like [:bold :green], not {got}", "`style` 需要一个样式（如 :red）或一个样式列表（如 [:bold :green]），而不是 {got}"),
        ("unknown style `:{name}`: the styles are {styles}", "未知样式 `:{name}`：可用的样式有 {styles}"),
        ("`{f}` reads the keys of a terminal, but this program does not run in one (its input or its output is a file, another program or a test): run it in a terminal, or read lines with `input`", "`{f}` 读取终端的按键，但这个程序不在终端中运行（它的输入或输出是文件、另一个程序或测试）：请在终端中运行它，或用 `input` 读取行"),
        ("`{f}` cannot read the keys one by one on this system: read lines with `input`", "`{f}` 在这个系统上无法逐个读取按键：请用 `input` 读取行"),
        ("`{f}` is not available in the browser: the playground has no terminal and no network. Run the program on your computer: rythme file.ry", "`{f}` 在浏览器中不可用：playground 没有终端也没有网络。请在你的电脑上运行程序：rythme file.ry"),
        ("`{f}` is not available in `rythme.wasm`: a program in WebAssembly has files, but no network, no keys and no other programs. Run it with the Rythme of your computer: rythme file.ry", "`{f}` 在 `rythme.wasm` 中不可用：WebAssembly 程序可以使用文件，但不能使用网络、按键和其他程序。请用你电脑上的 Rythme 运行：rythme file.ry"),
        ("`{f}` is not available in the sandbox: a program run by a tool (`--sandbox`) has no keyboard and no network. Run it yourself: rythme file.ry", "`{f}` 在沙箱中不可用：由工具运行的程序（`--sandbox`）没有键盘也没有网络。请自己运行它：rythme file.ry"),
        ("the keyboard input was closed: no more keys to read", "键盘输入已关闭：没有更多按键可读"),
        ("`read_key_timeout` waits a number of milliseconds from 0 to 86400000 (a day), not {ms}", "`read_key_timeout` 等待的毫秒数范围是 0 到 86400000（一天），不能是 {ms}"),
        ("cannot use the terminal: {e}", "无法使用终端：{e}"),
        ("cannot read the keyboard: {e}", "无法读取键盘：{e}"),
        ("The terminal: screen, colors, keys", "终端：屏幕、颜色、按键"),
        (r#"A SMALL WEB SERVER

serve(port handler) answers each request made to http://localhost:port with
what the function handler gives for it. It runs until Ctrl-C.

  fn answer(request) =
    match request.path
      "/" -> "Hello!"
      "/hello" -> "Hello, {unwrap_or(get(request.query "name") "you")}!"
      _ -> {status: 404 body: "Not found"}
    end
  serve(8080 answer)      # then open http://localhost:8080/hello?name=Ada

The request: a record
  method    "GET", "POST"...
  path      "/hello" (decoded: %20 is a space)
  query     dict("name" => "Ada"), from ?name=Ada
  headers   dict("user-agent" => "..."), the names in lower case
  body      the text sent (POST, PUT), "" otherwise

The answer: a text (status 200), or a record whose fields may be left out
  {status: 404 headers: {"content-type": "text/css"} body: "..."}
  Without content-type: HTML if the body starts with <, JSON with { or [,
  plain text otherwise. to_json(value) writes JSON; parse_json reads a body.

serve gives Err(message) when it cannot listen (the port is already used).
serve(8080 answer) answers this computer only; serve("0.0.0.0:8080" answer)
answers the others too. Each request is written on the error output.

One request at a time. A request that is not valid HTTP gets an answer 400
(or 408, 411, 413, 431, 505) and the server goes on; a mistake in the
handler answers 500 and stops the program with its message. The handler is
an ordinary function: test it without any server.
  request = {method: "GET" path: "/" query: dict([]) headers: dict([]) body: ""}
  assert_eq(answer(request) "Hello!")
Not available in the playground. A whole one: the example server."#, r#"一个小型 WEB 服务器

serve(port handler) 用函数 handler 给出的内容回答发往
http://localhost:port 的每个请求。它一直运行到按下 Ctrl-C。

  fn answer(request) =
    match request.path
      "/" -> "Hello!"
      "/hello" -> "Hello, {unwrap_or(get(request.query "name") "you")}!"
      _ -> {status: 404 body: "Not found"}
    end
  serve(8080 answer)      # 然后打开 http://localhost:8080/hello?name=Ada

请求：一个记录
  method    "GET"、"POST"...
  path      "/hello"（已解码：%20 是空格）
  query     dict("name" => "Ada")，来自 ?name=Ada
  headers   dict("user-agent" => "...")，名称为小写
  body      发送的文本（POST、PUT），否则为 ""

回答：一个文本（状态 200），或一个字段可以省略的记录
  {status: 404 headers: {"content-type": "text/css"} body: "..."}
  没有 content-type 时：正文以 < 开头为 HTML，以 { 或 [ 开头为 JSON，
  否则为纯文本。to_json(value) 写出 JSON；parse_json 读取正文。

无法监听时（端口已被占用），serve 给出 Err(message)。
serve(8080 answer) 只回答本机；serve("0.0.0.0:8080" answer) 也回答其他电脑。
每个请求都写在错误输出上。

一次处理一个请求。不是有效 HTTP 的请求会得到 400（或 408、411、413、431、
505）的回答，服务器继续运行；handler 中的错误会回答 500，并带着错误信息
停止程序。handler 是普通函数：不需要服务器就能测试它。
  request = {method: "GET" path: "/" query: dict([]) headers: dict([]) body: ""}
  assert_eq(answer(request) "Hello!")
在 playground 中不可用。完整的服务器：示例 server。"#),
        (r#"THE TERMINAL: COLORS, CURSOR, KEYS

For menus, games and tools that use the whole terminal.

Colors and styles
  print(style("Game over" [:bold :red]))
  print(style("ok" :green) "all good")
  colors       :black :red :green :yellow :blue :magenta :cyan :white :gray
  backgrounds  :on_red, :on_blue... (the same colors)
  styles       :bold :dim :italic :underline :reverse

The screen
  clear_screen()               # an empty screen, the cursor in the top left corner
  move_cursor(row column)      # counted from 0: move_cursor(0 0) is the top left
  hide_cursor()  show_cursor() # the end of the program shows it again
  terminal_size()              # Ok({columns: 80 rows: 24}), or Err(message)
  draw_screen(lines)           # a whole frame at once, without flicker

Keys, one at a time, without Enter
  read_key()                   # Ok("a"), Ok(:up)...: waits for a key
  read_key_timeout(100)        # Ok(Some(key)), or Ok(None) after 100 ms
  A character is a text: "a", "A", " ", "é". The other keys are symbols:
  :up :down :left :right :enter :escape :backspace :tab :delete :insert
  :home :end :page_up :page_down :f1 ... :f12 :ctrl_a ... :ctrl_z
  The keys typed are not shown. Ctrl-C still stops the program, and the
  terminal comes back as it was, as at the end of the program; `input`
  reads whole lines again.

A game: a function that calls itself with the next state
  fn play(game) =
    match read_key_timeout(150)
      Ok(Some("q")) -> game.score
      Ok(key) -> play(step(game key))   # key: Some(k), or None in time
      Err(e) -> game.score
    end
  where step moves everything one step and draws the frame with draw_screen.

Outside a terminal (a file, another program, the tests, the playground):
style gives the text unchanged, clear_screen and move_cursor write nothing,
draw_screen prints the lines, terminal_size and read_key give Err. NO_COLOR turns
the colors off; CLICOLOR_FORCE=1 keeps them in a file.

A whole game to read: the example snake."#, r#"终端：颜色、光标、按键

用于使用整个终端的菜单、游戏和工具。

颜色和样式
  print(style("Game over" [:bold :red]))
  print(style("ok" :green) "all good")
  颜色         :black :red :green :yellow :blue :magenta :cyan :white :gray
  背景         :on_red、:on_blue...（同样的颜色）
  样式         :bold :dim :italic :underline :reverse

屏幕
  clear_screen()               # 清空屏幕，光标在左上角
  move_cursor(row column)      # 从 0 开始计数：move_cursor(0 0) 是左上角
  hide_cursor()  show_cursor() # 程序结束时会重新显示光标
  terminal_size()              # Ok({columns: 80 rows: 24})，或 Err(message)
  draw_screen(lines)           # 一次画出整个画面，不闪烁

按键，一次一个，不用按回车
  read_key()                   # Ok("a")、Ok(:up)...：等待一个按键
  read_key_timeout(100)        # Ok(Some(key))，或 100 毫秒后 Ok(None)
  字符是文本："a"、"A"、" "、"é"。其他按键是符号：
  :up :down :left :right :enter :escape :backspace :tab :delete :insert
  :home :end :page_up :page_down :f1 ... :f12 :ctrl_a ... :ctrl_z
  按下的键不会显示。Ctrl-C 仍然会停止程序，终端会恢复原样，就像程序结束时
  一样；`input` 重新读取整行。

一个游戏：一个用下一个状态调用自己的函数
  fn play(game) =
    match read_key_timeout(150)
      Ok(Some("q")) -> game.score
      Ok(key) -> play(step(game key))   # key：Some(k)，或超时为 None
      Err(e) -> game.score
    end
  其中 step 让一切前进一步，并用 draw_screen 画出画面。

不在终端中时（文件、另一个程序、测试、playground）：style 原样返回文本，
clear_screen 和 move_cursor 什么也不写，draw_screen 输出各行，terminal_size 和
read_key 给出 Err。NO_COLOR 关闭颜色；CLICOLOR_FORCE=1 在文件中保留颜色。

一个可以阅读的完整游戏：示例 snake。"#),
        ("Starts a small web server on a port of this computer (with 8080: http://localhost:8080) and answers each request with what `handler` gives. It receives a record `{method path query headers body}` (`query` and `headers` are dicts of texts, the names of headers in lower case) and returns a text, or a record `{status headers body}` (each field may be left out). Runs until Ctrl-C, one request at a time; gives `Err(message)` if the port cannot be used. An address like \"0.0.0.0:8080\" also answers other computers. Not available in the playground.", "在本机的一个端口上启动一个小型 Web 服务器（用 8080：http://localhost:8080），用 `handler` 给出的内容回答每个请求。它接收一个记录 `{method path query headers body}`（`query` 和 `headers` 是文本字典，头的名称为小写），返回一个文本，或一个记录 `{status headers body}`（每个字段都可以省略）。一直运行到 Ctrl-C，一次处理一个请求；端口无法使用时给出 `Err(message)`。像 \"0.0.0.0:8080\" 这样的地址也会回答其他电脑。在 playground 中不可用。"),
        ("Clears the screen of the terminal and puts the cursor in the top left corner. Does nothing when the output is not a terminal (a file, another program).", "清空终端屏幕，并把光标放到左上角。输出不是终端时（文件、另一个程序）什么也不做。"),
        ("Puts the cursor of the terminal at a row and a column, counted from 0 from the top left corner: what is printed next starts there. Does nothing when the output is not a terminal.", "把终端的光标放到某一行某一列，从左上角开始、从 0 计数：之后输出的内容从那里开始。输出不是终端时什么也不做。"),
        ("Hides the cursor of the terminal, for a game or an animation. `show_cursor` shows it again, and so does the end of the program (Ctrl-C too).", "隐藏终端的光标，用于游戏或动画。`show_cursor` 会重新显示它，程序结束时也会（Ctrl-C 也一样）。"),
        ("Shows the cursor of the terminal again, after `hide_cursor`.", "在 `hide_cursor` 之后重新显示终端的光标。"),
        ("The text with a color or a style for the terminal: a style like `:red`, or a list like `[:bold :green]`. Colors: :black :red :green :yellow :blue :magenta :cyan :white :gray; backgrounds: :on_red, :on_blue... (the same colors); styles: :bold :dim :italic :underline :reverse. When the output is not a terminal, or `NO_COLOR` is set, gives the text unchanged.", "为终端加上颜色或样式的文本：一个样式如 `:red`，或一个列表如 `[:bold :green]`。颜色：:black :red :green :yellow :blue :magenta :cyan :white :gray；背景：:on_red、:on_blue...（同样的颜色）；样式：:bold :dim :italic :underline :reverse。输出不是终端或设置了 `NO_COLOR` 时，原样返回文本。"),
        ("The size of the terminal, in characters: `Ok({columns rows})`, or `Err(message)` when the output is not a terminal.", "终端的大小，以字符计：`Ok({columns rows})`，输出不是终端时为 `Err(message)`。"),
        ("Waits for a key of the keyboard and gives it at once, without Enter and without showing it: `Ok(key)`. A key is a text for a character (\"a\", \"A\", \" \", \"é\") and a symbol for the others: :up :down :left :right :enter :escape :backspace :tab :delete :insert :home :end :page_up :page_down, :f1 to :f12, :ctrl_a to :ctrl_z. `Err(message)` when the program does not run in a terminal. Ctrl-C still stops the program.", "等待键盘上的一个按键并立即给出，不用按回车，也不显示它：`Ok(key)`。字符按键是文本（\"a\"、\"A\"、\" \"、\"é\"），其他按键是符号：:up :down :left :right :enter :escape :backspace :tab :delete :insert :home :end :page_up :page_down，:f1 到 :f12，:ctrl_a 到 :ctrl_z。程序不在终端中运行时为 `Err(message)`。Ctrl-C 仍然会停止程序。"),
        ("Like `read_key`, but waits at most `ms` milliseconds: `Ok(Some(key))`, or `Ok(None)` when no key was pressed in time. For a game that goes on between the keys.", "和 `read_key` 一样，但最多等待 `ms` 毫秒：`Ok(Some(key))`，或者在时间内没有按键时为 `Ok(None)`。用于在按键之间继续运行的游戏。"),
        ("Draws a whole screen at once, from the top left corner of the terminal: each element of the list on its line (shown as `print` shows it), the rest of each line and of the screen cleared. A game draws each of its frames this way, without flicker. When the output is not a terminal, prints the lines.", "从终端的左上角开始，一次画出整个屏幕：列表的每个元素占一行（按 `print` 的方式显示），每行的其余部分和屏幕的其余部分都被清除。游戏用它画出每一帧，不会闪烁。输出不是终端时，输出这些行。"),
        // crates/rythme-vm/src/window/, crates/rythme-vm/src/builtins/window.rs, crates/rythme-vm/src/help/window.rs: windows, drawings, games and applications
        ("`{f}`: {} is not a color", "`{f}`：{} 不是颜色"),
        ("a color is a name (`:red`, `:light_blue`...), a text `\"#ff8800\"`, or a record `{{r: 255 g: 136 b: 0}}` (with `a` for the opacity, from 0 to 255)", "颜色是一个名字（`:red`、`:light_blue`……）、一个文本 `\"#ff8800\"`，或一个记录 `{{r: 255 g: 136 b: 0}}`（用 `a` 表示不透明度，从 0 到 255）"),
        ("the names of colors: {}", "颜色的名字：{}"),
        ("`{f}` needs a list of points, each `[x y]` or `{{x y}}`: `[[0 0] [50 0] [25 40]]`", "`{f}` 需要一个点的列表，每个点是 `[x y]` 或 `{{x y}}`：`[[0 0] [50 0] [25 40]]`"),
        ("`{f}` draws shapes, but got {}", "`{f}` 绘制图形，但得到的是 {}"),
        ("give a list of shapes made by `rect`, `circle`, `line`, `polygon` and `text_at`: `[rect(0 0 100 50 :blue) circle(50 25 10 :red)]`", "请给出由 `rect`、`circle`、`line`、`polygon` 和 `text_at` 生成的图形列表：`[rect(0 0 100 50 :blue) circle(50 25 10 :red)]`"),
        ("`{f}`: the field `{k}` of a shape is a number, not {}", "`{f}`：图形的字段 `{k}` 是一个数字，而不是 {}"),
        ("`{f}`: this shape has no field `{k}`: {}", "`{f}`：这个图形没有字段 `{k}`：{}"),
        ("`list_box`: the selected item is a position (-1 or `None` for none), or `Some(position)`", "`list_box`：选中的项是一个位置（-1 或 `None` 表示没有），或 `Some(位置)`"),
        ("`{f}` shows widgets, but got {}", "`{f}` 显示控件，但得到的是 {}"),
        ("give widgets made by `label`, `button`, `text_field`, `checkbox`, `list_box`, `row` and `column` (a list is a column)", "请给出由 `label`、`button`、`text_field`、`checkbox`、`list_box`、`row` 和 `column` 生成的控件（列表就是一列）"),
        ("`{f}`: the {what} is a whole number of pixels from 1 to {MAX_SIDE}, not {}", "`{f}`：尺寸 `{what}` 是 1 到 {MAX_SIDE} 之间的整数像素，而不是 {}"),
        ("`{f}` needs an image made by `render`, not {}", "`{f}` 需要由 `render` 生成的图像，而不是 {}"),
        ("`{f}` has no setting `{k}`: the settings are {}", "`{f}` 没有设置项 `{k}`：设置项有 {}"),
        ("`{f}`: `fps` is a number of frames per second from 1 to 240, not {}", "`{f}`：`fps` 是每秒 1 到 240 帧的数字，而不是 {}"),
        ("`{f}`: `events` is a list of events, not {}", "`{f}`：`events` 是事件的列表，而不是 {}"),
        ("`{f}` is not available in the sandbox: a program run by a tool (`--sandbox`) cannot open a window. Give `events` to replay, or run it yourself: rythme file.ry", "`{f}` 在沙箱中不可用：由工具启动的程序（`--sandbox`）不能打开窗口。请给出要重放的 `events`，或自己运行它：rythme file.ry"),
        ("`{f}` cannot replay the event {}", "`{f}` 无法重放事件 {}"),
        ("the events of an app are `{{click: {{x: 10 y: 20}}}}`, `{{text: \"hello\"}}`, `{{key: :enter}}` and `{{move: {{x: 10 y: 20}}}}`", "应用的事件有 `{{click: {{x: 10 y: 20}}}}`、`{{text: \"你好\"}}`、`{{key: :enter}}` 和 `{{move: {{x: 10 y: 20}}}}`"),
        ("Windows: drawings, games and applications", "窗口：绘图、游戏和应用"),
        (r#"windows (play, app): yes
"#, r#"窗口（play、app）：有
"#),
        (r#"windows (play, app): no, built without the feature `window`
"#, r#"窗口（play、app）：没有，构建时未启用功能 `window`
"#),
        (r#"
More topics
  window      windows: drawings, games and desktop applications (play, app)
  other_languages
              programs in Python, Go, Rust, Shell, JavaScript: run and ask
"#, r#"
更多主题
  window      窗口：绘图、游戏和桌面应用（play、app）
  other_languages
              用 Python、Go、Rust、Shell、JavaScript 写的程序：run 和 ask
"#),
        ("a window is already open: show one window at a time", "已经有一个窗口打开了：一次只显示一个窗口"),
        ("this build of Rythme has no windows (it was built without the feature `window`, or runs in a browser): draw without a window with `render` and `save_png`, or give `events` to replay", "这个版本的 Rythme 没有窗口（构建时未启用功能 `window`，或运行在浏览器中）：请用 `render` 和 `save_png` 在没有窗口的情况下绘图，或给出要重放的 `events`"),
        ("windows open only in the `rythme` program: run the file with `rythme file.ry`", "窗口只能在 `rythme` 程序中打开：请用 `rythme file.ry` 运行该文件"),
        ("the window could not be opened", "无法打开窗口"),
        ("the window could not be opened: {e} (is there a screen? on Linux, X11 or Wayland must be running)", "无法打开窗口：{e}（有屏幕吗？在 Linux 上，X11 或 Wayland 必须在运行）"),
        (r##"WINDOWS: DRAWINGS, GAMES AND APPLICATIONS

A program with a window is written like the rest of Rythme, with values and
functions, in the style of Elm: a first state, a function that gives the
next state for each event, and a function that gives what to show. Nothing
changes in place: `play` and `app` keep the last state.

A game or an animation: play(settings init step draw)
  fn step(game event) = match event
    {key: :escape} -> :quit                  # stops: play gives Ok(game)
    {key: :left} -> {..game x: game.x - 10}
    {tick keys} -> {..game y: game.y + 100 * tick}   # each frame
    {click} -> {..game x: click.x}
    _ -> game
  end
  fn draw(game) = [rect(0 0 640 480 :navy) circle(game.x game.y 20 :yellow)]
  play({width: 640 height: 480 title: "Ball"} {x: 320 y: 0} step draw)

  Events: {tick: seconds keys: [keys held]}, {key: "a"} or {key: :left},
  {key_up: key}, {click: {x y}}, {release: {x y}}, {move: {x y}}.
  Keys: "a" to "z", "0" to "9", :left :right :up :down :space :enter
  :escape :backspace :tab :delete :shift :control :alt :f1 ... :f12.
  Settings: width, height, title, fps (60), background, events.

Shapes: records, changed with {..shape field: value}
  rect(x y width height color)      circle(x y radius color)
  line(x1 y1 x2 y2 color)           polygon([[x y] [x y] ...] color)
  text_at(x y text color size)      {..circle(50 50 9 :red) fill: false}
  Colors: :red, :light_blue, "#ff8800", {r: 255 g: 136 b: 0 a: 128}.
  A list may hold lists of shapes; the last ones are drawn on top.

A desktop application: app(settings init step view)
  type Msg = Edit(text) | Add | Toggle(position) | Choose(position)
  fn view(s) = [label("Shopping") row([text_field(s.draft Edit Add)
    button("Add" Add)]) checkbox("Urgent" s.urgent Toggle(0))
    list_box(s.items s.chosen Choose)]
  A click or a key sends the message of its widget to step(state message).
  text_field(value on_change on_enter): on_change(new text) at each key.
  A list of widgets is a column; row([...]) puts them side by side.

Without a window: tests, the playground, pictures for a document
  play({events: [:tick {key: :left} :tick]} init step draw)  # Ok(state)
  app({events: [{click: {x: 30 y: 60}} {text: "milk"} {key: :enter}]}
    init step view)
  image = render(200 100 draw(state))   # {width height pixels checksum}
  pixel(image 10 10)                    # Some("#e62937")
  save_png(image "frame.png")
  RYTHME_SCREENSHOT=frame.png rythme game.ry    # one frame, no window

Name your function `step`, not `update`: `update` is already a function of
Rythme, for dictionaries. Examples: examples/window/pong.ry (a game) and
examples/window/todo.ry (an application)."##, r##"窗口：绘图、游戏和应用

带窗口的程序和 Rythme 的其他部分写法一样，用值和函数，采用 Elm 的风格：
一个初始状态，一个为每个事件给出下一个状态的函数，以及一个给出要显示内容
的函数。没有什么会就地改变：`play` 和 `app` 保留最后的状态。

游戏或动画：play(settings init step draw)
  fn step(game event) = match event
    {key: :escape} -> :quit                  # 停止：play 给出 Ok(game)
    {key: :left} -> {..game x: game.x - 10}
    {tick keys} -> {..game y: game.y + 100 * tick}   # 每一帧
    {click} -> {..game x: click.x}
    _ -> game
  end
  fn draw(game) = [rect(0 0 640 480 :navy) circle(game.x game.y 20 :yellow)]
  play({width: 640 height: 480 title: "Ball"} {x: 320 y: 0} step draw)

  事件：{tick: 秒数 keys: [按住的键]}、{key: "a"} 或 {key: :left}、
  {key_up: 键}、{click: {x y}}、{release: {x y}}、{move: {x y}}。
  按键："a" 到 "z"、"0" 到 "9"、:left :right :up :down :space :enter
  :escape :backspace :tab :delete :shift :control :alt :f1 ... :f12。
  设置：width、height、title、fps（60）、background、events。

图形：记录，用 {..图形 字段: 值} 修改
  rect(x y width height color)      circle(x y radius color)
  line(x1 y1 x2 y2 color)           polygon([[x y] [x y] ...] color)
  text_at(x y text color size)      {..circle(50 50 9 :red) fill: false}
  颜色：:red、:light_blue、"#ff8800"、{r: 255 g: 136 b: 0 a: 128}。
  列表里可以有图形的列表；后面的画在上面。

桌面应用：app(settings init step view)
  type Msg = Edit(text) | Add | Toggle(position) | Choose(position)
  fn view(s) = [label("Shopping") row([text_field(s.draft Edit Add)
    button("Add" Add)]) checkbox("Urgent" s.urgent Toggle(0))
    list_box(s.items s.chosen Choose)]
  点击或按键会把其控件的消息发给 step(状态 消息)。
  text_field(value on_change on_enter)：每按一次键发送 on_change(新文本)。
  控件的列表就是一列；row([...]) 把它们并排放置。

没有窗口：测试、playground、文档中的图片
  play({events: [:tick {key: :left} :tick]} init step draw)  # Ok(state)
  app({events: [{click: {x: 30 y: 60}} {text: "milk"} {key: :enter}]}
    init step view)
  image = render(200 100 draw(state))   # {width height pixels checksum}
  pixel(image 10 10)                    # Some("#e62937")
  save_png(image "frame.png")
  RYTHME_SCREENSHOT=frame.png rythme game.ry    # 一帧，没有窗口

请把你的函数命名为 `step`，而不是 `update`：`update` 已经是 Rythme
的一个函数，用于字典。示例：examples/window/pong.ry（一个游戏）和
examples/window/todo.ry（一个应用）。"##),
        ("Opens a window and runs a game or an animation. In the style of Elm, `init` is the first state; `update(state event)` gives the next state for each event; `draw(state)` gives the list of shapes to show. Events: `{tick: seconds keys: [...]}` at each frame (with the keys held down), `{key: \"a\"}` or `{key: :left}`, `{key_up: k}`, `{click: {x y}}`, `{release: {x y}}`, `{move: {x y}}`. Settings: `{width height title fps background}` (640 × 480, 60 frames per second if not given). Ends with `Ok(last state)` when the window is closed or `update` gives `:quit`, `Err(message)` if no window can be opened. With `events: [...]` in the settings (`:tick` for one frame), it runs them without a window: for tests.", "打开一个窗口并运行一个游戏或动画。采用 Elm 的风格，`init` 是初始状态；`update(状态 事件)` 为每个事件给出下一个状态；`draw(状态)` 给出要显示的图形列表。事件：每一帧的 `{tick: 秒数 keys: [...]}`（带有按住的键）、`{key: \"a\"}` 或 `{key: :left}`、`{key_up: k}`、`{click: {x y}}`、`{release: {x y}}`、`{move: {x y}}`。设置：`{width height title fps background}`（默认 640 × 480，每秒 60 帧）。窗口关闭或 `update` 给出 `:quit` 时以 `Ok(最后的状态)` 结束；无法打开窗口时给出 `Err(消息)`。设置中有 `events: [...]` 时（`:tick` 表示一帧），会在没有窗口的情况下运行它们：用于测试。"),
        ("Opens a desktop application. In the style of Elm, `init` is the first state; `view(state)` gives its widgets (`label`, `button`, `text_field`, `checkbox`, `list_box`, `row`, `column`; a list is a column); a click or a key gives the message of its widget, and `update(state message)` gives the next state. Settings: `{width height title background}` (480 × 360 if not given). Ends with `Ok(last state)` when the window is closed or `update` gives `:quit`, `Err(message)` if no window can be opened. With `events: [...]` in the settings (`{click: {x y}}`, `{text: \"...\"}`, `{key: :enter}`), it runs them without a window: for tests.", "打开一个桌面应用。采用 Elm 的风格，`init` 是初始状态；`view(状态)` 给出它的控件（`label`、`button`、`text_field`、`checkbox`、`list_box`、`row`、`column`；列表就是一列）；点击或按键给出其控件的消息，`update(状态 消息)` 给出下一个状态。设置：`{width height title background}`（默认 480 × 360）。窗口关闭或 `update` 给出 `:quit` 时以 `Ok(最后的状态)` 结束；无法打开窗口时给出 `Err(消息)`。设置中有 `events: [...]` 时（`{click: {x y}}`、`{text: \"...\"}`、`{key: :enter}`），会在没有窗口的情况下运行它们：用于测试。"),
        ("A rectangle to draw, its top-left corner at (x, y): a record `{shape: :rect x y width height color fill thickness}`. The color is a name (`:red`), a text `\"#ff8800\"` or a record `{r g b}` (black if not given). For its outline only: `{..rect(...) fill: false thickness: 2}`.", "要绘制的矩形，左上角在 (x, y)：一个记录 `{shape: :rect x y width height color fill thickness}`。颜色是一个名字（`:red`）、一个文本 `\"#ff8800\"` 或一个记录 `{r g b}`（默认黑色）。只画轮廓：`{..rect(...) fill: false thickness: 2}`。"),
        ("A disc to draw, centered at (x, y): `{shape: :circle x y radius color fill thickness}`. For a circle only: `{..circle(...) fill: false}`.", "要绘制的圆盘，中心在 (x, y)：`{shape: :circle x y radius color fill thickness}`。只画圆圈：`{..circle(...) fill: false}`。"),
        ("A line to draw, from (x1, y1) to (x2, y2): `{shape: :line x1 y1 x2 y2 color thickness}`; `{..line(...) thickness: 4}` makes it thicker.", "要绘制的线，从 (x1, y1) 到 (x2, y2)：`{shape: :line x1 y1 x2 y2 color thickness}`；`{..line(...) thickness: 4}` 让它更粗。"),
        ("A polygon to draw, through a list of points `[x y]` (or `{x y}`), the last one joined to the first: `{shape: :polygon points color fill thickness}`.", "要绘制的多边形，经过一个点 `[x y]`（或 `{x y}`）的列表，最后一个点与第一个相连：`{shape: :polygon points color fill thickness}`。"),
        ("A text to draw, its top-left corner at (x, y), `size` pixels high (16 if not given; multiples of 8 are the sharpest), with the font built into Rythme: `{shape: :text x y text color size}`.", "要绘制的文本，左上角在 (x, y)，高 `size` 像素（默认 16；8 的倍数最清晰），使用 Rythme 内置的字体：`{shape: :text x y text color size}`。"),
        ("Draws a picture without a window: shapes (a list of them), or widgets laid out as `app` shows them. Gives the image `{width height pixels checksum}`: `pixels` holds the color `0xRRGGBB` of each pixel, line after line, and `checksum` the SHA-256 of its pixels, to compare drawings in tests. `pixel` reads one; `save_png` writes it in a file.", "在没有窗口的情况下绘制一幅图：图形（一个列表），或按 `app` 显示方式排列的控件。给出图像 `{width height pixels checksum}`：`pixels` 逐行保存每个像素的颜色 `0xRRGGBB`，`checksum` 是其像素的 SHA-256，用于在测试中比较绘图。`pixel` 读取一个像素；`save_png` 把它写入文件。"),
        ("The color of the pixel (x, y) of an image made by `render`, as a text `\"#rrggbb\"`: `Some(color)`, or `None` outside of the image.", "由 `render` 生成的图像中像素 (x, y) 的颜色，文本形式为 `\"#rrggbb\"`：`Some(颜色)`，在图像外则为 `None`。"),
        ("Writes an image made by `render` in a PNG file: `Ok(())`, or `Err(message)`. To show a drawing in a document, or a frame of a game: `RYTHME_SCREENSHOT=frame.png rythme game.ry` writes the first frame of `play` or `app` without a window.", "把由 `render` 生成的图像写入 PNG 文件：`Ok(())` 或 `Err(消息)`。要在文档中展示一幅绘图或游戏的一帧：`RYTHME_SCREENSHOT=frame.png rythme game.ry` 在没有窗口的情况下写出 `play` 或 `app` 的第一帧。"),
        ("A text shown by `app`: `{widget: :label text}`.", "`app` 显示的文本：`{widget: :label text}`。"),
        ("A button of `app`: a click on it sends `message` to `update`.", "`app` 的按钮：点击它会把 `message` 发给 `update`。"),
        ("A text field of `app`, showing `value`. Each change sends the message `on_change(new text)` (a function, often a constructor), and the Enter key sends `on_enter` if given. `{..text_field(...) width: 300 placeholder: \"Name\"}` changes its width and its hint.", "`app` 的文本框，显示 `value`。每次修改都会发送消息 `on_change(新文本)`（一个函数，通常是构造器），如果给出了 `on_enter`，回车键会发送它。`{..text_field(...) width: 300 placeholder: \"名字\"}` 改变它的宽度和提示。"),
        ("A checkbox of `app`, checked or not as `checked` says: a click on it sends `message`, and `update` decides what changes.", "`app` 的复选框，是否勾选由 `checked` 决定：点击它会发送 `message`，由 `update` 决定改变什么。"),
        ("A list of `app` whose items can be chosen. `selected` is the position of the chosen one (-1 or `None` for none), and a click on an item sends the message `on_select(position)`.", "`app` 中可以选择其项的列表。`selected` 是选中项的位置（-1 或 `None` 表示没有），点击某一项会发送消息 `on_select(位置)`。"),
        ("Widgets of `app` side by side, from left to right.", "`app` 的控件并排放置，从左到右。"),
        ("Widgets of `app` one under the other (a list of widgets is a column too).", "`app` 的控件上下排列（控件的列表也是一列）。"),
        // rythme help: the short overview, the essentials
        (
            r#"Rythme {v} — help
A simple programming language, where every error explains itself.

Start
  rythme file.ry            run a program
  rythme                    interactive mode (try code line by line)
  rythme learn              guided tour of the language, step by step
  rythme new NAME           create a project (rythme.toml, src/, tests/)
  rythme test file.ry       run the tests of a file (or of a folder)
  rythme help TOPIC         help on a topic or a function, like rythme help map

Topics to begin with
  start       the language in one minute
  essentials  the notions and the functions most programs need
  lists       lists and their functions
  text        texts
  errors      Option, Result and ?

Every command, topic and tool: rythme help --all
"#,
            r#"Rythme {v} — 帮助
一门简单的编程语言，每个错误都会解释自己。

开始
  rythme file.ry            运行程序
  rythme                    交互模式（逐行试验代码）
  rythme learn              一步一步的语言导览
  rythme new NAME           创建项目（rythme.toml、src/、tests/）
  rythme test file.ry       运行一个文件（或一个文件夹）的测试
  rythme help TOPIC         某个主题或函数的帮助，例如 rythme help map

入门主题
  start       一分钟了解这门语言
  essentials  大多数程序需要的概念和函数
  lists       列表及其函数
  text        文本
  errors      Option、Result 和 ?

所有命令、主题和工具：rythme help --all
"#,
        ),
        (
            r#"ESSENTIALS: WHAT MOST PROGRAMS NEED

A few notions and about thirty functions are enough for most programs.
Every other function: rythme help builtins. One in detail: rythme help map.

Notions
  name = "Ada"                   # a name for a value
  score = score + 1   score += 1 # the name gets a new value
  "Hello {name}!"                # a text; {...} inserts a value
  [1 2 3]   1..5                 # lists; 1..5 is [1 2 3 4 5]
  [1 -2]   [x - 1]               # a space separates values: two numbers, one subtraction
  {name: "Ada" age: 36}          # a record; person.age reads a field
  fn double(x) = x * 2           # a function; its last value is its result
  [1 2 3] |> map(double)         # |> passes a value on: map([1 2 3] double)
  if n > 0 then print("+")       # else is optional; on several lines, end closes it
  while n > 0 do n -= 1          # repeats while the condition is true
  Some(1) None   Ok(1) Err("?")  # no null, no exceptions (rythme help errors)
  test "double" = assert_eq(double(2) 4)   # a test, run by rythme test

Show and read
  print("Total:" 42)             # shows Total: 42
  input("Name? ")                # the line the user types: always a text
  age = int(input("Age? "))      # a number: `int` reads it in the text
  read_file("notes.txt")         # Ok(its text), or Err(why)

Numbers
  text(42)                       # "42"
  int("42")   int("45.50")       # 42   45: a whole number, the decimals are lost
  float("45.50")                 # 45.5: a decimal number (a point, never a comma)
  parse_int("42")                # Ok(42), or Err(why) if it is not a number
  round(2.567 2)                 # 2.57
  text(2.5 2)                    # "2.50": a text with 2 decimals, for a price

Texts
  len("hello")                   # 5
  upper("hi")   lower("HI")      # "HI"   "hi"
  trim("  hi  ")                 # "hi"
  split("a,b,c" ",")             # ["a" "b" "c"]
  join(["a" "b"] "-")            # "a-b"
  contains("hello" "ell")        # true
  replace("a-b" "-" "+")         # "a+b"

Lists
  map([1 2 3] double)            # [2 4 6]
  filter(1..6 is_even)           # [2 4 6]
  fold([1 2 3] 0 fn(acc x) = acc + x)   # 6
  sum([1 2 3])                   # 6
  each([1 2] print)              # shows 1, then 2
  for x in [1 2] do print(x)     # the same, as a loop (on one line: no end)
  sort([3 1 2])   reverse([1 2]) # [1 2 3]   [2 1]
  first([1 2])   get([1 2] 1)    # Some(1)   Some(2), or None if missing
  count([1 2 3] is_odd)          # 2
  find([1 2 3] is_even)          # Some(2)
  unwrap_or(first([]) 0)         # 0: the value inside, or this one
  assert_eq(double(2) 4)         # in a test: fails if they differ"#,
            r#"基本要点：大多数程序需要的东西

几个概念和大约三十个函数就足够写大多数程序。
其他所有函数：rythme help builtins。查看某一个的详细说明：rythme help map。

概念
  name = "Ada"                   # 给一个值起名字
  score = score + 1   score += 1 # 名字得到一个新值
  "Hello {name}!"                # 文本；{...} 插入一个值
  [1 2 3]   1..5                 # 列表；1..5 就是 [1 2 3 4 5]
  [1 -2]   [x - 1]               # 空格分隔值：两个数，一个减法
  {name: "Ada" age: 36}          # 记录；person.age 读取一个字段
  fn double(x) = x * 2           # 函数；最后一个值就是它的结果
  [1 2 3] |> map(double)         # |> 把值传下去：map([1 2 3] double)
  if n > 0 then print("+")       # else 可以省略；写成多行时，用 end 结束
  while n > 0 do n -= 1          # 只要条件为真就重复
  Some(1) None   Ok(1) Err("?")  # 没有 null，没有异常（rythme help errors）
  test "double" = assert_eq(double(2) 4)   # 一个测试，由 rythme test 运行

显示和读取
  print("Total:" 42)             # 显示 Total: 42
  input("Name? ")                # 用户输入的那一行：总是文本
  age = int(input("Age? "))      # 一个数：`int` 从文本中读取它
  read_file("notes.txt")         # Ok(它的文本)，或 Err(原因)

数字
  text(42)                       # "42"
  int("42")   int("45.50")       # 42   45：整数，小数部分会丢失
  float("45.50")                 # 45.5：小数（用点号，不用逗号）
  parse_int("42")                # Ok(42)，不是数字时为 Err(原因)
  round(2.567 2)                 # 2.57
  text(2.5 2)                    # "2.50"：带 2 位小数的文本，用于价格

文本
  len("hello")                   # 5
  upper("hi")   lower("HI")      # "HI"   "hi"
  trim("  hi  ")                 # "hi"
  split("a,b,c" ",")             # ["a" "b" "c"]
  join(["a" "b"] "-")            # "a-b"
  contains("hello" "ell")        # true
  replace("a-b" "-" "+")         # "a+b"

列表
  map([1 2 3] double)            # [2 4 6]
  filter(1..6 is_even)           # [2 4 6]
  fold([1 2 3] 0 fn(acc x) = acc + x)   # 6
  sum([1 2 3])                   # 6
  each([1 2] print)              # 显示 1，然后显示 2
  for x in [1 2] do print(x)     # 同样，用循环（写在一行：不需要 end）
  sort([3 1 2])   reverse([1 2]) # [1 2 3]   [2 1]
  first([1 2])   get([1 2] 1)    # Some(1)   Some(2)，缺少时为 None
  count([1 2 3] is_odd)          # 2
  find([1 2 3] is_even)          # Some(2)
  unwrap_or(first([]) 0)         # 0：里面的值，或者这个值
  assert_eq(double(2) 4)         # 在测试中：两者不同就失败"#,
        ),
        (
            r##"Essentials (with an example each: rythme help essentials)"##,
            r##"基本函数（每个都有示例：rythme help essentials）"##,
        ),
        // Rythme 2.0: one name for each function
        (
            r#"`{name}` was removed in Rythme 2.0: use `{new}`"#,
            r#"`{name}` 已在 Rythme 2.0 中移除：请使用 `{new}`"#,
        ),
        (
            r#"`exit()` stops the program"#,
            r#"`exit()` 会停止程序"#,
        ),
        (
            r#"`print` writes a whole line: build the text first, with `"{{a}}{{b}}"` or `join([a b] "")`"#,
            r#"`print` 写出一整行：先构造文本，用 `"{{a}}{{b}}"` 或 `join([a b] "")`"#,
        ),
        (
            r#"system: {os} {arch}
languages of the messages: {codes} (now: {now})
built-in functions: {functions}
codes: {errors} errors ({e_range}), {warnings} warnings ({w_range})
JSON output (--format json): version {json}
program: {exe}
"#,
            r#"系统：{os} {arch}
消息语言：{codes}（当前：{now}）
内置函数：{functions} 个
代码：{errors} 个错误（{e_range}），{warnings} 个警告（{w_range}）
JSON 输出（--format json）：版本 {json}
程序：{exe}
"#,
        ),
        // Rythme 2.0: one way for each thing
        (
            r#"in Rythme, write `{new}`"#,
            r#"在 Rythme 中写成 `{new}`"#,
        ),
        // crates/rythme-vm/src/check/annot.rs
        ("a number is an `Int` (whole) or a `Float` (with decimals); for both, write no type", "数字是 `Int`（整数）或 `Float`（带小数）；两种都要时，不写类型"),
        // break, continue, default values, parts of values
        ("{} cannot be a key of a dict", "{} 不能作为字典的键"),
        ("this file uses `{s}` as a name: give that name another one, then `{s}` alone on its line is about the loop", "这个文件把 `{s}` 用作名字：请给它换一个名字，这样单独占一行的 `{s}` 就是针对循环的"),
        ("write `{s}` on its own line, or after `then`: `if x > 3 then {s}`", "请把 `{s}` 单独写一行，或写在 `then` 后面：`if x > 3 then {s}`"),
        ("`{s}` can only be used in a loop", "`{s}` 只能在循环里使用"),
        ("no loop around it", "外面没有循环"),
        ("a function given to `each` or `map` cannot stop it: use a loop, which `break` leaves:\n  for x in xs do\n    if x > 3 then break\n    print(x)\n  end", "交给 `each` 或 `map` 的函数不能让它停下：请使用循环，`break` 可以离开它：\n  for x in xs do\n    if x > 3 then break\n    print(x)\n  end"),
        ("in a function given to `each` or `map`, `return` goes on to the next element; or use a loop:\n  for x in xs do\n    if x > 3 then continue\n    print(x)\n  end", "在交给 `each` 或 `map` 的函数里，`return` 会进入下一个元素；或者使用循环：\n  for x in xs do\n    if x > 3 then continue\n    print(x)\n  end"),
        ("to leave the function, use `return`", "要离开函数，请使用 `return`"),
        ("write it in the body of a `for` or of a `while`; elsewhere, put what may not run in an `if`", "请写在 `for` 或 `while` 的循环体里；在别处，请把可能不运行的部分放进 `if`"),
        ("a part of a text cannot get a new value", "文本的一部分不能得到新值"),
        ("another user made it", "它是另一个用户创建的"),
        ("`{f}`: a HEAD request has no body: remove the option `body`, or use another method", "`{f}`：HEAD 请求没有正文：请去掉选项 `body`，或者使用别的方法"),
        ("{how}: {said}", "{how}：{said}"),
        ("`{name}` was not finished in time, but could not be stopped: it goes on (it became a program of another user)", "`{name}` 没有按时结束，但无法停止它：它仍在运行（它已经变成另一个用户的程序）"),
        ("`cd` is a command of the shell, not a program: to start a program in another folder, give the option `folder`: run(\"ls\" {{folder: \"/tmp\"}})", "`cd` 是 shell 的命令，不是程序：要在另一个文件夹里启动程序，请给出选项 `folder`：run(\"ls\" {{folder: \"/tmp\"}})"),
        ("file not found: `{name}` in the folder {folder}: give its full path, or its folder with the option `folder`", "找不到文件：文件夹 {folder} 里的 `{name}`：请给出完整路径，或者用选项 `folder` 给出它的文件夹"),
        (" (signal {n})", "（信号 {n}）"),
        ("`{name}` changes while it is compiled: run it again", "`{name}` 在编译时发生了变化：请再运行一次"),
        ("to write a text, use `write_file(path text)`", "要写入文本，请使用 `write_file(path text)`"),
        ("the new value of `{s}` is lost at the next turn of the loop", "`{s}` 的新值在循环的下一轮就会丢失"),
        ("`{s}` is a name of its own; to change `{xs}` itself, write:\n  {code}", "`{s}` 是一个单独的名字；要改变 `{xs}` 本身，请写：\n  {code}"),
        ("`{s}` is a name of its own: what the loop goes through stays as it is. Change it by its index, like `xs[i]{part}`, or build a new list with `map`", "`{s}` 是一个单独的名字：循环遍历的内容保持不变。请用索引来改变它，比如 `xs[i]{part}`，或者用 `map` 建立一个新列表"),
        ("a function cannot change `{target}`, a name of its own: change the list, in a loop:\n  {code}", "函数不能通过自己的名字 `{target}` 改变列表：请在循环中改变列表：\n  {code}"),
        ("a pattern gives new names, it changes no part of a value: change each part on its own line, like `xs[0] = 9`", "模式给出新的名字，它不会改变值的一部分：请在单独的一行里改变每个部分，比如 `xs[0] = 9`"),
        ("for keys that are not texts, use a dict: start with `dict()`, not `{{}}` (an empty record)", "对于不是文本的键，请使用字典：从 `dict()` 开始，而不是 `{{}}`（空记录）"),
        ("a part of a value of type `{ty}` cannot get a new value", "类型为 `{ty}` 的值的一部分不能得到新值"),
        ("a part of {shown} cannot get a new value", "{shown} 的一部分不能得到新值"),
        ("no function changes a list: take the last element, then keep the rest:\n  {x} = {list}[-1]\n  {list} = remove_at({list} -1)", "没有函数会改变列表：先取出最后一个元素，再保留其余的：\n  {x} = {list}[-1]\n  {list} = remove_at({list} -1)"),
        ("no function changes a list: take the first element, then keep the rest:\n  {x} = {list}[0]\n  {list} = drop({list} 1)", "没有函数会改变列表：先取出第一个元素，再保留其余的：\n  {x} = {list}[0]\n  {list} = drop({list} 1)"),
        ("{min} or {max} arguments", "{min} 或 {max} 个参数"),
        ("`{s}` is written alone: it gives no value", "`{s}` 要单独写：它不给出任何值"),
        ("`{name}` has several definitions: none of them can give a parameter a default value", "`{name}` 有多个定义：其中任何一个都不能给参数设默认值"),
        ("a default value", "默认值"),
        ("another definition of `{name}`", "`{name}` 的另一个定义"),
        ("keep one definition, and choose the case in it with `match`; or give the other definitions another name", "只保留一个定义，在里面用 `match` 选择情况；或者给其他定义换一个名字"),
        ("a name of another file", "另一个文件的名字"),
        ("only a part of a name can get a new value", "只有名字的一部分才能得到新值"),
        ("a part of a name gets a value alone, on its own line: `p.x = 3`", "名字的一部分要单独占一行来得到值：`p.x = 3`"),
        ("a parameter without a default value cannot follow one that has a default value", "没有默认值的参数不能放在有默认值的参数后面"),
        ("every call must give this one", "每次调用都必须给出这个"),
        ("write the parameters that every call gives first: `fn greet(name greeting = \"Hello\") = ...`", "请先写每次调用都要给出的参数：`fn greet(name greeting = \"Hello\") = ...`"),
        ("only a name can have a default value", "只有名字才能有默认值"),
        ("give the parameter a name, then take it apart in the function:\n  fn first(xs = [1 2])\n    [x ..] = xs\n    x\n  end", "请给参数一个名字，然后在函数里拆开它：\n  fn first(xs = [1 2])\n    [x ..] = xs\n    x\n  end"),
        ("nothing can follow `{s}`", "`{s}` 后面不能有任何东西"),
        ("write the condition first: `if {test} then {s}`", "请先写条件：`if {test} then {s}`"),
        ("write the condition first: `if x > 3 then {s}`", "请先写条件：`if x > 3 then {s}`"),
        ("to keep a value, give it to a name first, then write `{s}` alone on its line; to give the result of a function, use `return value`", "要保留一个值，请先把它交给一个名字，再把 `{s}` 单独写一行；要给出函数的结果，请使用 `return value`"),
        ("`+=` changes a name or a part of one: `total += 1`, `scores[0] += 1`, `person.age += 1`", "`+=` 改变一个名字或它的一部分：`total += 1`、`scores[0] += 1`、`person.age += 1`"),
        ("a call or a value written in the code is not changed: give it a name first, then change this name:\n  x = {code}\n  x{part} {op}= ...", "调用或代码里直接写的值不能改变：请先给它一个名字，再改变这个名字：\n  x = {code}\n  x{part} {op}= ..."),
        ("no function changes a list: take an element, then keep the rest:\n  x = xs[0], then xs = drop(xs 1)            for the first\n  x = xs[-1], then xs = remove_at(xs -1)     for the last", "没有函数会改变列表：先取出一个元素，再保留其余的：\n  x = xs[0], 然后 xs = drop(xs 1)            取第一个\n  x = xs[-1], 然后 xs = remove_at(xs -1)     取最后一个"),
        ("to give a new value, write `=`: `x = 3` for a name, `p.age = 37` or `xs[0] = 9` for a part of its value", "要给一个新值，请写 `=`：名字用 `x = 3`，值的一部分用 `p.age = 37` 或 `xs[0] = 9`"),
        ("to add an element at the end of a list, use `{xs} += [x]`", "要在列表末尾添加元素，请使用 `{xs} += [x]`"),
        ("a text is changed as a whole, for example `s = replace(s \"old\" \"new\")`", "文本要整体改变，例如 `s = replace(s \"旧\" \"新\")`"),
        ("the parts that can get a new value are the elements of a list, the fields of a record and the keys of a dict", "可以得到新值的部分是：列表的元素、记录的字段和字典的键"),
        ("a dict has no fields", "字典没有字段"),
        ("write its key in brackets: `{d}[\"{name}\"]`", "请把键写在方括号里：`{d}[\"{name}\"]`"),
        ("Leaves the nearest loop at once: the program goes on after its `end`. Written alone, on its line or after `then`: `if x > 3 then break`. It gives no value. Outside of a loop, `break` is a name like any other.", "立刻离开最近的循环：程序从它的 `end` 之后继续。单独写，自成一行或写在 `then` 后面：`if x > 3 then break`。它不给出任何值。在循环外面，`break` 只是一个普通的名字。"),
        ("Goes on at once with the next turn of the nearest loop: the rest of the body does not run this time. Written alone, on its line or after `then`: `if x < 0 then continue`. It gives no value. Outside of a loop, `continue` is a name like any other.", "立刻进入最近的循环的下一轮：循环体剩下的部分这一次不运行。单独写，自成一行或写在 `then` 后面：`if x < 0 then continue`。它不给出任何值。在循环外面，`continue` 只是一个普通的名字。"),
        // Rythme 4.1: other programs, files, watching
        ("The command:", "命令："),
        ("the folder {to} already exists: give the name of a new folder", "文件夹 {to} 已经存在：请给出一个新文件夹的名字"),
        ("{to} is a folder: write {inside}", "{to} 是文件夹：请写 {inside}"),
        ("{to} already exists, and it is a file, not a folder", "{to} 已经存在，而且它是文件，不是文件夹"),
        ("{to} is inside the folder {from}: a folder cannot go into itself", "{to} 在文件夹 {from} 里面：文件夹不能放进它自己里面"),
        ("{shown} is neither a file nor a folder", "{shown} 既不是文件也不是文件夹"),
        ("{from} and {to} are the same file: nothing was moved", "{from} 和 {to} 是同一个文件：什么都没有移动"),
        ("{from} was copied to {to}, but the old one could not be deleted", "{from} 已复制到 {to}，但旧文件无法删除"),
        ("{folder} is a file, not a folder", "{folder} 是文件，不是文件夹"),
        ("`write_bytes` needs a list of bytes, whole numbers from 0 to 255, but it holds {}", "`write_bytes` 需要一个字节列表，即 0 到 255 的整数，但其中有 {}"),
        ("`{f}` needs a method, like \"PUT\", \"PATCH\" or \"DELETE\", not \"{method}\"", "`{f}` 需要一个方法，例如 \"PUT\"、\"PATCH\" 或 \"DELETE\"，而不是 \"{method}\""),
        ("`{f}`: the option `body` is a text, not {got}", "`{f}`：选项 `body` 是文本，不是 {got}"),
        ("to send a value as JSON: `body: to_json(value)`", "要以 JSON 发送一个值：`body: to_json(value)`"),
        ("`{name}` answered nothing: it must print one value in JSON", "`{name}` 什么都没有回答：它必须输出一个 JSON 值"),
        (
            r#"`{name}` did not answer in JSON: {why}
it printed: {got}"#,
            r#"`{name}` 的回答不是 JSON：{why}
它输出了：{got}"#,
        ),
        ("`{f}` is not available in the browser: a program here cannot start another one. Run it on your computer: rythme file.ry", "`{f}` 在浏览器中不可用：这里的程序不能启动另一个程序。请在你的电脑上运行：rythme file.ry"),
        ("`{f}` is not available in the sandbox: a program run by a tool (`--sandbox`) cannot start another one. Run it yourself: rythme file.ry", "`{f}` 在沙箱中不可用：由工具运行的程序（`--sandbox`）不能启动另一个程序。请自己运行它：rythme file.ry"),
        ("a quote is never closed in the command: {s}", "命令中有一个引号没有闭合：{s}"),
        ("`{f}`: the command is a list of texts, but it holds {}", "`{f}`：命令是一个文本列表，但其中有 {}"),
        ("the program, then each of its arguments: [\"git\" \"log\" \"-3\"]", "先是程序，然后是它的每个参数：[\"git\" \"log\" \"-3\"]"),
        ("`{f}` needs a command, a text or a list of texts, not {got}", "`{f}` 需要一个命令，即文本或文本列表，而不是 {got}"),
        ("for example: `{f}(\"git log -3\")` or `{f}([\"git\" \"log\" \"-3\"])`", "例如：`{f}(\"git log -3\")` 或 `{f}([\"git\" \"log\" \"-3\"])`"),
        ("the command is empty: it starts with the name of a program", "命令是空的：它以程序的名字开头"),
        ("a command cannot hold the character number 0", "命令中不能有编号为 0 的字符"),
        ("no shell reads the command, so `{word}` is plain text here; to use one, write: {write}", "没有 shell 读取这个命令，所以 `{word}` 在这里是普通文本；要使用 shell，请写：{write}"),
        ("`{f}`: the option `{name}` is {wanted}, not {got}", "`{f}`：选项 `{name}` 是{wanted}，不是 {got}"),
        ("a number of seconds", "秒数"),
        ("`{f}`: the option `seconds` is a number above 0, not {n}", "`{f}`：选项 `seconds` 是大于 0 的数，不是 {n}"),
        ("a record or a dict of texts", "由文本组成的记录或字典"),
        ("`{f}`: `{k}` cannot be the name of an environment variable", "`{f}`：`{k}` 不能作为环境变量的名字"),
        ("`{f}` has no option `{name}`", "`{f}` 没有选项 `{name}`"),
        ("its options are: {list}", "它的选项有：{list}"),
        ("`{name}` stopped with the code {code}", "`{name}` 以代码 {code} 结束"),
        ("`{name}` was stopped by the system{}", "`{name}` 被系统停止了{}"),
        ("what `{name}` wrote is not a text (UTF-8): make it write a file, then read it with `read_bytes`", "`{name}` 写出的不是文本（UTF-8）：让它写入一个文件，然后用 `read_bytes` 读取"),
        ("`{name}` was stopped: it wrote more than {mb} MB", "`{name}` 被停止了：它写出了超过 {mb} MB"),
        ("`{name}` needs {lang}, which is not installed on this computer (program not found: `{program}`)", "`{name}` 需要 {lang}，但这台电脑上没有安装（找不到程序：`{program}`）"),
        ("cannot start `{name}`: to run a program of this folder, write `./{name}`", "无法启动 `{name}`：要启动这个文件夹里的程序，请写 `./{name}`"),
        ("program not found: `{name}` (is it installed on this computer?)", "找不到程序：`{name}`（这台电脑上安装了吗？）"),
        ("permission denied: `{name}` is not a program that can be started", "权限被拒绝：`{name}` 不是可以启动的程序"),
        ("cannot start `{name}`: {e}", "无法启动 `{name}`：{e}"),
        ("`{name}` was stopped: it was not finished after {seconds} seconds", "`{name}` 被停止了：{seconds} 秒后它还没有结束"),
        ("no folder to keep the compiled `{name}`: the variable HOME is not set", "没有可以保存编译后的 `{name}` 的文件夹：没有设置变量 HOME"),
        ("cannot write the compiled `{name}` in `{shown}`: {e}", "无法把编译后的 `{name}` 写入 `{shown}`：{e}"),
        ("`{name}` does not compile: {said}", "`{name}` 无法编译：{said}"),
        ("`{name}` was stopped: the time was over before the end of its compilation", "`{name}` 被停止了：编译还没有结束，时间就到了"),
        ("`{word}` is plain text in a command", "`{word}` 在命令中是普通文本"),
        ("to ask something to the user, write `input(\"Your name? \")`; `ask` asks another program", "要向用户提问，请写 `input(\"你的名字？\")`；`ask` 是向另一个程序提问"),
        ("`--watch` cannot be used with `--format json`: the program runs again and again", "`--watch` 不能和 `--format json` 一起使用：程序会一次又一次地运行"),
        ("`--watch` needs a file: the standard input cannot change", "`--watch` 需要一个文件：标准输入不会改变"),
        ("cannot start the program: {e}", "无法启动程序：{e}"),
        (
            r#"
Watching {n} file(s): the program runs again when one changes (Ctrl+C to stop)."#,
            r#"
正在监视 {n} 个文件：其中任何一个改变时，程序都会重新运行（按 Ctrl+C 停止）。"#,
        ),
        (
            r#"
── {names} changed: running again ──
"#,
            r#"
── {names} 已改变：重新运行 ──
"#,
        ),
        (
            r#"WITH OTHER LANGUAGES

Rythme starts programs written in any language, and they start Rythme ones.

run(command options) starts a program and waits: Ok(what it wrote) or
Err(message). A file .py .go .rs .sh .js .rb or .ry is run with its language,
which must be installed (a Rust file is compiled once, then kept).
  run("git log -3")                    # a text, cut at its spaces
  run(["python3" "plot.py" "my data.csv"])   # or a list: each argument as is
  run("plot.py" {seconds: 10})         # stopped after 10 seconds
  run("make" {folder: "site" env: {MODE: "test"} live: true})
  run(["sh" "-c" "ls | wc -l"])        # | > * $X need a shell: name it

ask(command value options) sends a value in JSON to the program, on its
standard input, and reads the value it prints in JSON: Ok(value) or Err(why).
  ask("mean.py" [2 4 6])               # Ok(4.0)

The other side: the same small program, in five languages.
  mean.py
    import json, sys
    xs = json.load(sys.stdin)
    print(json.dumps(sum(xs) / len(xs)))
  mean.js
    const xs = JSON.parse(require("fs").readFileSync(0, "utf8"));
    console.log(JSON.stringify(xs.reduce((a, b) => a + b) / xs.length));
  mean.go
    package main

    import (
        "encoding/json"
        "os"
    )

    func main() {
        var xs []float64
        json.NewDecoder(os.Stdin).Decode(&xs)
        total := 0.0
        for _, x := range xs {
            total += x
        }
        json.NewEncoder(os.Stdout).Encode(total / float64(len(xs)))
    }
  mean.rs
    fn main() {
        let text = std::io::read_to_string(std::io::stdin()).unwrap();
        let list = text.trim().trim_matches(['[', ']']);
        let xs: Vec<f64> = list.split(',').map(|x| x.trim().parse().unwrap()).collect();
        println!("{}", xs.iter().sum::<f64>() / xs.len() as f64);
    }
  mean.sh
    tr -d '[] ' | tr ',' '\n' | awk '{ s += $1 } END { print s / NR }'

The program prints only its answer on the standard output; its messages go to
the error output, which you see. A code other than 0 gives an Err.

From another language, a Rythme program is a command like any other:
  double.ry
    xs = unwrap(parse_json(args()[0]))
    print(to_json(map(xs fn(x) = x * 2)))
  call.sh
    rythme double.ry "[1, 2]"
  call.py
    import json, subprocess
    out = subprocess.run(["rythme", "double.ry", "[1, 2]"], capture_output=True, text=True, check=True)
    print(json.loads(out.stdout))
  call.go
    package main

    import (
        "fmt"
        "os/exec"
    )

    func main() {
        out, err := exec.Command("rythme", "double.ry", "[1, 2]").Output()
        fmt.Print(string(out), err, "\n")
    }
  call.rs
    fn main() {
        let out = std::process::Command::new("rythme").args(["double.ry", "[1, 2]"]).output().unwrap();
        print!("{}", String::from_utf8(out.stdout).unwrap());
    }

To exchange files instead: read_file, csv_parse, read_bytes (rythme help
system). In the playground and in the sandbox, run and ask give an Err."#,
            r#"与其他语言配合

Rythme 可以启动用任何语言写的程序，它们也可以启动 Rythme 程序。

run(command options) 启动一个程序并等待：Ok(它写出的内容) 或 Err(消息)。
.py .go .rs .sh .js .rb 或 .ry 文件用它自己的语言运行，该语言必须已安装
（Rust 文件只编译一次，然后保留下来）。
  run("git log -3")                    # 一个文本，在空格处切开
  run(["python3" "plot.py" "my data.csv"])   # 或一个列表：每个参数保持原样
  run("plot.py" {seconds: 10})         # 10 秒后停止
  run("make" {folder: "site" env: {MODE: "test"} live: true})
  run(["sh" "-c" "ls | wc -l"])        # | > * $X 需要 shell：请写出它

ask(command value options) 通过标准输入把一个值以 JSON 发给程序，再读取它以
JSON 输出的值：Ok(值) 或 Err(原因)。
  ask("mean.py" [2 4 6])               # Ok(4.0)

另一方：同一个小程序，用五种语言写成。
  mean.py
    import json, sys
    xs = json.load(sys.stdin)
    print(json.dumps(sum(xs) / len(xs)))
  mean.js
    const xs = JSON.parse(require("fs").readFileSync(0, "utf8"));
    console.log(JSON.stringify(xs.reduce((a, b) => a + b) / xs.length));
  mean.go
    package main

    import (
        "encoding/json"
        "os"
    )

    func main() {
        var xs []float64
        json.NewDecoder(os.Stdin).Decode(&xs)
        total := 0.0
        for _, x := range xs {
            total += x
        }
        json.NewEncoder(os.Stdout).Encode(total / float64(len(xs)))
    }
  mean.rs
    fn main() {
        let text = std::io::read_to_string(std::io::stdin()).unwrap();
        let list = text.trim().trim_matches(['[', ']']);
        let xs: Vec<f64> = list.split(',').map(|x| x.trim().parse().unwrap()).collect();
        println!("{}", xs.iter().sum::<f64>() / xs.len() as f64);
    }
  mean.sh
    tr -d '[] ' | tr ',' '\n' | awk '{ s += $1 } END { print s / NR }'

程序在标准输出上只输出它的回答；它的消息写到错误输出，你可以看到。代码不是 0
时得到 Err。

对其他语言来说，Rythme 程序和别的命令一样：
  double.ry
    xs = unwrap(parse_json(args()[0]))
    print(to_json(map(xs fn(x) = x * 2)))
  call.sh
    rythme double.ry "[1, 2]"
  call.py
    import json, subprocess
    out = subprocess.run(["rythme", "double.ry", "[1, 2]"], capture_output=True, text=True, check=True)
    print(json.loads(out.stdout))
  call.go
    package main

    import (
        "fmt"
        "os/exec"
    )

    func main() {
        out, err := exec.Command("rythme", "double.ry", "[1, 2]").Output()
        fmt.Print(string(out), err, "\n")
    }
  call.rs
    fn main() {
        let out = std::process::Command::new("rythme").args(["double.ry", "[1, 2]"]).output().unwrap();
        print!("{}", String::from_utf8(out.stdout).unwrap());
    }

如果想改为交换文件：read_file、csv_parse、read_bytes（rythme help system）。
在 playground 和沙箱中，run 和 ask 给出 Err。"#,
        ),
        (
            r#"W014 — A command written for a shell

`run` and `ask` start a program themselves, without a shell: `|`, `>`, `&&`
or `$HOME` are then plain text, given to the program as they are. A text that
comes from somewhere else can so never start anything by itself.

Wrong:   run("ls | wc -l")              # W014: `ls` looks for a file named `|`
Right:   run(["sh" "-c" "ls | wc -l"])  # a shell reads the command
Or do it in Rythme:
         len(unwrap(list_folder(".")))
         unwrap(write_file("list.txt" unwrap(run("ls"))))

To give such a character to the program on purpose, put it between quotes, or
write the command as a list: run("grep '|' a.txt"), run(["grep" "|" "a.txt"])."#,
            r#"W014 — 为 shell 写的命令

`run` 和 `ask` 自己启动程序，不经过 shell：这时 `|`、`>`、`&&` 或 `$HOME`
都是普通文本，原样交给程序。这样，来自别处的文本永远不能自己启动任何东西。

错误：   run("ls | wc -l")              # W014：`ls` 会寻找名为 `|` 的文件
正确：   run(["sh" "-c" "ls | wc -l"])  # 由 shell 读取命令
或者用 Rythme 来做：
         len(unwrap(list_folder(".")))
         unwrap(write_file("list.txt" unwrap(run("ls"))))

如果确实要把这样的字符交给程序，请把它放在引号里，或把命令写成列表：
run("grep '|' a.txt"), run(["grep" "|" "a.txt"])."#,
        ),
        ("Copies a file, or a folder with all that it holds: `Ok(())` or `Err(message)`. Onto a file that already exists, it replaces its content, as `write_file` does; a folder is only copied to a new place.", "复制一个文件，或一个文件夹及其全部内容：`Ok(())` 或 `Err(message)`。如果目标文件已经存在，就替换它的内容，和 `write_file` 一样；文件夹只能复制到新的位置。"),
        ("Moves a file or a folder, or gives it another name, also from one disk to another: `Ok(())` or `Err(message)`. A file that already exists there is replaced, as with `write_file`; a folder only goes to a new place. When it fails, the file is still where it was.", "移动一个文件或文件夹，或给它改名，也可以从一个磁盘移到另一个磁盘：`Ok(())` 或 `Err(message)`。目标处已经存在的文件会被替换，和 `write_file` 一样；文件夹只能移到新的位置。失败时，文件仍在原处。"),
        ("The paths of the files of a folder, and of all the folders inside it, whose name fits the pattern, in alphabetical order: `Ok(list of texts)` or `Err(message)`. In the pattern, `*` stands for any characters and `?` for one. A pattern with `/` is about the whole path inside the folder, where `**` stands for any folders: `\"src/**/*.ry\"`. Links to folders are not followed.", "一个文件夹及其中所有文件夹里，名字符合模式的文件的路径，按字母顺序：`Ok(文本列表)` 或 `Err(message)`。在模式中，`*` 代表任意多个字符，`?` 代表一个字符。带 `/` 的模式针对文件夹内的整个路径，其中 `**` 代表任意多层文件夹：`\"src/**/*.ry\"`。不会进入指向文件夹的链接。"),
        ("Reads any file, even one that is not a text (an image, a sound...), as its bytes: `Ok(list of whole numbers from 0 to 255)`, or `Err(message)`.", "读取任何文件的字节，即使它不是文本（图片、声音……）：`Ok(0 到 255 的整数列表)` 或 `Err(message)`。"),
        ("Writes a list of bytes (whole numbers from 0 to 255) in a file, replacing its content: `Ok(())` or `Err(message)`. `bytes(text)` gives the bytes of a text.", "把一个字节列表（0 到 255 的整数）写入文件，替换原有内容：`Ok(())` 或 `Err(message)`。`bytes(text)` 给出文本的字节。"),
        ("The folder where the program was started, where relative paths begin: `Ok(path)` or `Err(message)`.", "启动程序时所在的文件夹，相对路径从这里开始：`Ok(路径)` 或 `Err(message)`。"),
        ("Creates a new empty folder for temporary files, that only you can open: `Ok(path)` or `Err(message)`. It is in the temporary folder of the system, which empties it some day.", "创建一个新的空文件夹，用来存放临时文件，只有你能打开它：`Ok(路径)` 或 `Err(message)`。它在系统的临时文件夹里，系统有一天会清空那里。"),
        ("Starts another program and waits for its end: `Ok(what it wrote)`, without the last line break, or `Err(message)` when it cannot start or fails (a code other than 0). The command is a text, cut at its spaces, or a list: the program, then each argument as it is. No shell reads it: `|`, `>` or `*` are plain text. A script in Python, Go, Rust, Shell, JavaScript, Ruby or Rythme is started by the name of its file. The options are a record: `input` (a text to read), `folder`, `env` (variables to add), `seconds` (stops it after this time) and `live: true` (it writes straight on the screen, and the result is `Ok(\"\")`). See `rythme help other_languages`.", "启动另一个程序并等它结束：`Ok(它写出的内容)`，不含最后的换行；如果无法启动或失败（代码不是 0），则为 `Err(message)`。命令是一个在空格处切开的文本，或一个列表：先是程序，然后是原样的每个参数。没有 shell 读取它：`|`、`>` 或 `*` 都是普通文本。用 Python、Go、Rust、Shell、JavaScript、Ruby 或 Rythme 写的脚本用文件名启动。选项是一个记录：`input`（供它读取的文本）、`folder`、`env`（要添加的变量）、`seconds`（到时间就停止它）和 `live: true`（它直接写到屏幕上，结果是 `Ok(\"\")`）。参见 `rythme help other_languages`。"),
        ("Asks another program, in any language: starts it as `run` does, sends it the value in JSON on its standard input, and reads the value that it prints in JSON: `Ok(value)` or `Err(message)`. The options are a record: `folder`, `env` and `seconds`, as for `run`. `rythme help other_languages` shows the other side in Python, Go, Rust, Shell and JavaScript.", "向另一个程序提问，它可以用任何语言写成：像 `run` 一样启动它，通过标准输入把值以 JSON 发给它，再读取它以 JSON 输出的值：`Ok(值)` 或 `Err(message)`。选项是一个记录：`folder`、`env` 和 `seconds`，和 `run` 一样。`rythme help other_languages` 展示了用 Python、Go、Rust、Shell 和 JavaScript 写的另一方。"),
        ("Sends a request with any method (PUT, PATCH, DELETE...) and gives `Ok(text of the answer)` or `Err(message)`, like `http_get`. The options are a record: `headers`, a record of texts, and `body`, a text. A redirection is followed only for GET, HEAD and POST.", "用任意方法（PUT、PATCH、DELETE……）发送一个请求，得到 `Ok(回答的文本)` 或 `Err(message)`，和 `http_get` 一样。选项是一个记录：`headers` 是由文本组成的记录，`body` 是文本。只有 GET、HEAD 和 POST 会跟随重定向。"),
        ("`{out_shown}` is not an ordinary file (it is a device, a pipe or a socket): choose another name with `-o`", "`{out_shown}` 不是普通文件（它是设备、管道或套接字）：请用 `-o` 选择另一个名字"),
        ("`{name}` was stopped: it was not finished after 1 second", "`{name}` 被停止了：1 秒后它还没有结束"),
        ("the program was stopped after 1 second: it may never end (a recursion without a base case?)", "程序在 1 秒后被停止：它可能永远不会结束（递归缺少基本情况？）"),
        (r#"  facile          install Facile, the web framework, beside rythme
  --version TAG   with facile: this version, like v0.2.0 (without it, the latest)
  --dir FOLDER    with facile: in this folder
  Alone, at the root of a project: what [dependencies] of rythme.toml asks for."#, r#"  facile          在 rythme 旁边安装 Web 框架 Facile
  --version TAG   与 facile 一起用：这个版本，如 v0.2.0（不写则为最新版）
  --dir FOLDER    与 facile 一起用：装到这个文件夹
  单独使用，在项目的根目录：安装 rythme.toml 的 [dependencies] 所要求的依赖。"#),
        ("`{p}` is not a Rythme file: in the sandbox (`--sandbox`), `use` reads only files that end with `.ry`", "`{p}` 不是 Rythme 文件：在沙箱（`--sandbox`）中，`use` 只读取以 `.ry` 结尾的文件"),
        ("run the program yourself: rythme file.ry", "请自己运行程序：rythme file.ry"),
        ("`{wanted}` is not a version of Rythme", "`{wanted}` 不是 Rythme 的版本"),
        ("`rythme` is the oldest version that can run the project: `rythme = \"4.1\"`", "`rythme` 是能运行这个项目的最旧版本：`rythme = \"4.1\"`"),
        ("this project needs Rythme {wanted} or newer, and this is Rythme {version}", "这个项目需要 Rythme {wanted} 或更新的版本，而当前是 Rythme {version}"),
        ("`rythme upgrade` says how to install the latest version", "`rythme upgrade` 会说明如何安装最新版本"),
        ("which file? Example: rythme verify hello.ry", "哪个文件？例如：rythme verify hello.ry"),
        ("the divisor is not 0", "除数不是 0"),
        ("there is a value", "有值"),
        ("the index or the key exists", "索引或键存在"),
        ("by the integer rules", "根据整数规则"),
        ("by the rules of numbers", "根据数的规则"),
        ("the rules of numbers", "数的规则"),
        ("the integer rules", "整数规则"),
        ("false with {v}", "当 {v} 时为假"),
        ("false each time", "每次都为假"),
        ("the type of `{s}` is not written: `{s}: Int`?", "没有写出 `{s}` 的类型：`{s}: Int`？"),
        ("no proof found", "没有找到证明"),
        ("called through a value, with arguments not known here", "通过一个值调用，参数在这里未知"),
        ("this code is never reached, or too complex to follow", "这段代码永远不会执行到，或者太复杂而无法跟踪"),
        ("nothing uses it in this file", "这个文件里没有任何地方使用它"),
        ("it depends on a value not known here", "它取决于一个在这里未知的值"),
        ("it uses other files", "它使用了其他文件"),
        ("a `while` may never end", "`while` 可能永远不会结束"),
        ("what `{s}` does is not known here", "这里不知道 `{s}` 做什么"),
        ("it calls a function that is not known here", "它调用了一个在这里未知的函数"),
        ("`{s}` calls itself", "`{s}` 调用了自己"),
        (
            r#"    relying on: {}
"#,
            r#"    依据：{}
"#,
        ),
        (
            r#"    true in the {} cases tried
"#,
            r#"    在尝试过的 {} 种情况中都为真
"#,
        ),
        (
            r#"
Relies on, not proved: {rules}, the compiler, the virtual machine (TESTED); the types written in the code
Leaves out: the other errors that stop a program, its time and its memory
"#,
            r#"
所依赖但没有证明的：{rules}、编译器、虚拟机（TESTED）；代码中写出的类型
不包括：其他会使程序停止的错误、程序的时间和内存
"#,
        ),
        ("`{name}` has several definitions: a promise needs a function with only one", "`{name}` 有多个定义：承诺需要只有一个定义的函数"),
        ("a promise", "一个承诺"),
        ("keep one definition, and choose the case in it with `match`", "只保留一个定义，在其中用 `match` 选择情况"),
        ("`{word}` goes at the top of a loop", "`{word}` 写在循环的开头"),
        ("`{word}` goes at the top of a function", "`{word}` 写在函数的开头"),
        ("move this line up, before the others", "把这一行移到上面，放在其他行之前"),
        (
            r#"write it on the line after the name of the function:
  fn half(n)
    requires n % 2 == 0
    n // 2
  end"#,
            r#"写在函数名之后的那一行：
  fn half(n)
    requires n % 2 == 0
    n // 2
  end"#,
        ),
        (
            r#"write it on the line after the name of the function:
  fn double(n)
    ensures result == n + n
    n * 2
  end"#,
            r#"写在函数名之后的那一行：
  fn double(n)
    ensures result == n + n
    n * 2
  end"#,
        ),
        (
            r#"write it on the line after `do`:
  for x in xs do
    invariant total >= 0
    total += x * x
  end"#,
            r#"写在 `do` 之后的那一行：
  for x in xs do
    invariant total >= 0
    total += x * x
  end"#,
        ),
        ("in `ensures`, `result` is the result of the function: a parameter cannot have this name", "在 `ensures` 中，`result` 是函数的结果：参数不能用这个名字"),
        ("which `result` is it?", "这是哪个 `result`？"),
        ("give the parameter another name", "给参数换一个名字"),
        ("`where` needs a type with only one constructor: this one has {}", "`where` 需要只有一个构造器的类型：这个类型有 {} 个"),
        ("give this constructor a type of its own: `type Age = Age(value: Int) where value >= 0`", "给这个构造器一个单独的类型：`type Age = Age(value: Int) where value >= 0`"),
        ("a constructor", "一个构造器"),
        ("an `invariant` is also checked when the loop ends, where `{s}` has no value", "循环结束时也会检查 `invariant`，而那时 `{s}` 没有值"),
        ("speak of what the loop changes: a total, a list being built...", "请描述循环所改变的东西：一个总和、一个正在构建的列表……"),
        ("the condition of `{}` only computes a value: this cannot be in it", "`{}` 的条件只计算一个值：这里不能写这个"),
        ("compute the value in the function, and write here a simple condition: `n > 0`, `len(xs) > 0`", "在函数里计算这个值，在这里写一个简单的条件：`n > 0`、`len(xs) > 0`"),
        ("a condition gives no name a value: `if` and `match` are enough", "条件不会给任何名字赋值：`if` 和 `match` 就够了"),
        ("`{s}` checks this condition itself: speak of its fields", "`{s}` 自己会检查这个条件：请描述它的字段"),
        ("the condition of a type only speaks of its fields, not of `{s}`", "类型的条件只能谈论它的字段，不能谈论 `{s}`"),
        ("write the value itself in the condition", "在条件里直接写出这个值"),
        ("the condition of `{word}` only computes a value: `{name}` does something else", "`{word}` 的条件只计算一个值：`{name}` 做的是别的事"),
        ("a program does the same thing with and without its promises", "程序有没有承诺，做的事都一样"),
        ("the condition of `{word}` only calls functions of the language: `{s}` is not one", "`{word}` 的条件只调用语言自带的函数：`{s}` 不是"),
        ("write the condition itself here, with `and`, `or`, `len`, `all`...", "在这里直接写出条件，用 `and`、`or`、`len`、`all`……"),
        ("say which promises of a program (requires, ensures...) are proved", "说明程序的哪些承诺（requires、ensures……）已被证明"),
        (
            r#"  --format json   the report as JSON, for tools and AI assistants
  Nothing of the program is run, but its functions that only compute, on a few
  values. PROVED: true each time. CHECKED: looked at while the program runs,
  which stops when it is false. BROKEN: a case where it is false was found.
  Exit code: 1 when a promise is BROKEN, or when the file has errors."#,
            r#"  --format json   JSON 格式的报告，供工具和 AI 助手使用
  不会运行程序，只会用少量的值运行其中只做计算的函数。
  PROVED：每次都为真。CHECKED：在程序运行时检查，
  为假时程序停止。BROKEN：找到了为假的情况。
  退出码：有承诺为 BROKEN，或文件有错误时为 1。"#,
        ),
        (
            r#"{}{}
  A constructor of the type `{}`.
"#,
            r#"{}{}
  类型 `{}` 的构造器。
"#,
        ),
        ("this promise is broken", "这个承诺没有兑现"),
        ("called here, with {v}", "在这里调用，{v}"),
        ("`{name}` requires `{text}`", "`{name}` 要求 `{text}`"),
        ("change what this call gives, or the promise", "修改这个调用给出的值，或者修改承诺"),
        ("`{name}` ensures `{text}`", "`{name}` 保证 `{text}`"),
        ("false here, with {v}", "这里为假，{v}"),
        ("the mistake is in `{name}`, or in what it promises, not in the call", "错误在 `{name}` 里，或在它的承诺里，而不在调用处"),
        ("this loop does not keep `{text}`", "这个循环没有保持 `{text}`"),
        ("an `invariant` is true before each turn of the loop, and when it ends", "`invariant` 在循环的每一轮之前以及循环结束时都为真"),
        ("made here, with {v}", "在这里创建，{v}"),
        ("made here", "在这里创建"),
        ("the condition of the type", "类型的条件"),
        ("check the value before making it: `if {text} then {name}(...) else ...`", "创建之前先检查这个值：`if {text} then {name}(...) else ...`"),
        (
            r#"PROMISES

What a function needs and what it gives can be written in the code, and
checked. Nothing here is required: a program without promises works the same.

What the function needs, and what its result is: at the top of its body.
  fn half(n: Int) -> Int
    requires n % 2 == 0
    ensures result * 2 == n
    n // 2
  end
  print(half(4))         # 2
  # half(3) stops with E029, and shows the call that gave 3

`requires` speaks of the parameters. `ensures` speaks of the parameters, as
the call gave them, and of `result`, what the function gives.

What stays true in a loop: at the top of a loop on several lines.
  fn sum_of_squares(xs)
    sum = 0
    for x in xs do
      invariant sum >= 0
      sum += x * x
    end
    sum
  end
It is checked at the start of each turn, and when the loop ends by itself.

What is true of every value of a type: after its only constructor.
  type Age = Age(value: Int) where value >= 0
  ada = Age(36)          # Age(-1) stops with E029

The condition
  It is `true` or `false`, and only computes: it cannot print, read a file or
  change a name. It calls functions of the language (len, all, contains...),
  not those of the program. Write one promise per line, as many as needed.

What it costs
  Promises are checked each time, and never switched off. A function with
  `ensures` still has work to do after its last call: a very deep recursion
  (more than about 600,000 calls) then needs a loop.

What can be known without running
  rythme verify file.ry  says, for each promise, whether it is PROVED (true
  every time), CHECKED (looked at while the program runs) or BROKEN.

requires, ensures, invariant, where and result stay names like any other
elsewhere: `result = 3` is fine. Error: rythme explain E029."#,
            r#"承诺

函数需要什么、给出什么，都可以写在代码里并加以检查。
这些都不是必需的：没有承诺的程序照样运行。

函数需要什么，结果是怎样的：写在函数体的开头。
  fn half(n: Int) -> Int
    requires n % 2 == 0
    ensures result * 2 == n
    n // 2
  end
  print(half(4))         # 2
  # half(3) 会以 E029 停止，并显示给出 3 的调用

`requires` 谈论参数。`ensures` 谈论参数（调用时给出的值）
以及 `result`，也就是函数给出的结果。

循环中始终为真的事：写在多行循环的开头。
  fn sum_of_squares(xs)
    sum = 0
    for x in xs do
      invariant sum >= 0
      sum += x * x
    end
    sum
  end
在每一轮开始时检查，循环自己结束时也检查。

类型的每个值都满足的事：写在它唯一的构造器之后。
  type Age = Age(value: Int) where value >= 0
  ada = Age(36)          # Age(-1) 会以 E029 停止

条件
  它是 `true` 或 `false`，并且只做计算：不能显示内容、读取文件
  或改变名字。它调用语言自带的函数（len、all、contains……），
  而不是程序里的函数。每行一个承诺，需要多少写多少。

代价
  承诺每次都会检查，永远不会关闭。带有 `ensures` 的函数在
  最后一次调用之后还有事要做：非常深的递归（大约超过 600,000 次
  调用）就需要改用循环。

不运行就能知道的事
  rythme verify 文件.ry  对每个承诺说明它是 PROVED（每次都为真）、
  CHECKED（在程序运行时检查）还是 BROKEN。

requires、ensures、invariant、where 和 result 在别处仍是普通的名字：
`result = 3` 没有问题。错误：rythme explain E029。"#,
        ),
        (
            r#"E029 — A broken promise

A function can promise something: `requires` says what it needs, `ensures`
what its result is. A loop keeps an `invariant`, and a type can have a
condition, after `where`. The program checks these promises while it runs,
and stops at the first one that is false.

`requires` is false:   the call gives a wrong value: look at the call.
`ensures` is false:    the function gives a wrong result: look at the function.
`invariant` is false:  the loop does something else than what was thought.
`where` is false:      this value of the type cannot exist.

fn half(n: Int) -> Int
  requires n % 2 == 0
  ensures result * 2 == n
  n // 2
end

Wrong:   print(half(3))                # 3 is not even
Right:   print(half(4))

When the value comes from outside (typed by a person, read in a file), look
at it before: `if n % 2 == 0 then half(n) else ...`

More: `rythme help promises`."#,
            r#"E029 — 没有兑现的承诺

函数可以作出承诺：`requires` 说明它需要什么，`ensures` 说明它的
结果是怎样的。循环保持一个 `invariant`，类型可以在 `where` 之后
带一个条件。程序在运行时检查这些承诺，遇到第一个为假的就停止。

`requires` 为假：   调用给了错误的值：请看调用处。
`ensures` 为假：    函数给出了错误的结果：请看函数。
`invariant` 为假：  循环做的不是预想的事。
`where` 为假：      这个类型不可能有这样的值。

fn half(n: Int) -> Int
  requires n % 2 == 0
  ensures result * 2 == n
  n // 2
end

错误：  print(half(3))                # 3 不是偶数
正确：  print(half(4))

当值来自外部（由人输入，或从文件读取）时，先看一看它：
`if n % 2 == 0 then half(n) else ...`

更多：`rythme help promises`。"#,
        ),
        ("At the top of a function, what it needs: `requires n > 0`. It is checked at each call; when it is false, the program stops (E029) and shows the call. Elsewhere, `requires` is a name like any other.", "写在函数的开头，说明它需要什么：`requires n > 0`。每次调用时检查；为假时程序停止（E029）并显示调用处。在别处，`requires` 是普通的名字。"),
        ("At the top of a function, what its result is: `ensures result >= 0`. `result` is what the function gives, and the parameters are as the call gave them. It is checked each time the function gives a result. Elsewhere, `ensures` is a name like any other.", "写在函数的开头，说明它的结果是怎样的：`ensures result >= 0`。`result` 是函数给出的结果，参数是调用时给出的值。函数每次给出结果时检查。在别处，`ensures` 是普通的名字。"),
        ("At the top of a loop on several lines, what stays true: `invariant total >= 0`. It is checked at the start of each turn, and when the loop ends by itself. Elsewhere, `invariant` is a name like any other.", "写在多行循环的开头，说明什么始终为真：`invariant total >= 0`。在每一轮开始时检查，循环自己结束时也检查。在别处，`invariant` 是普通的名字。"),
        ("After the only constructor of a type, what is true of all its values: `type Age = Age(value: Int) where value >= 0`. It is checked each time a value is made. Elsewhere, `where` is a name like any other.", "写在类型唯一的构造器之后，说明它的所有值都满足什么：`type Age = Age(value: Int) where value >= 0`。每次创建值时检查。在别处，`where` 是普通的名字。"),
        // embed/src/lib.rs
        ("Rythme ran into an internal problem: this program cannot be called any more", "Rythme 遇到了内部问题：这个程序不能再被调用"),
        ("the program has no function `{function}`", "程序中没有函数 `{function}`"),
        ("the arguments must be a JSON array{why}", "参数必须是一个 JSON 数组{why}"),
        ("a whole number counted too far for the machine code", "一个整数计数过大，超出了机器码的范围"),
        ("run this program with `rythme run`: its numbers have no limit", "用 `rythme run` 运行这个程序：那里的数字没有上限"),
        // src/bench.rs: rythme bench
        ("\nOne run of each, start included: `--runs 10` says more.\n", "\n每个程序只运行一次，包括启动时间：`--runs 10` 更可靠。\n"),
        ("`--runs` needs a number from 1 to {MOST_RUNS}: how many times to run each program", "`--runs` 需要一个 1 到 {MOST_RUNS} 的数字：每个程序运行多少次"),
        ("`--against` needs a file, written before by `rythme bench --format json`", "`--against` 需要一个文件，由之前的 `rythme bench --format json` 写出"),
        ("unknown option `{a}` for `rythme bench`: see rythme bench --help", "`rythme bench` 的未知选项 `{a}`：见 rythme bench --help"),
        ("which file? Example: rythme bench hello.ry", "哪个文件？例如：rythme bench hello.ry"),
        ("cannot make a folder: {e}", "无法创建文件夹：{e}"),
        ("`{name}` stops with an error: there is nothing to measure", "`{name}` 因错误而停止：没有可以测量的内容"),
        ("{} (machine code)", "{}（机器码）"),
        ("cannot read `{path}`: {e}", "无法读取 `{path}`：{e}"),
        ("`{path}` was not written by `rythme bench --format json`", "`{path}` 不是由 `rythme bench --format json` 写出的"),
        ("{} % faster", "快 {} %"),
        ("{} times as fast", "速度是 {} 倍"),
        ("{} % slower", "慢 {} %"),
        ("{} times slower", "慢 {} 倍"),
        ("no clear difference", "没有明显差别"),
        ("program", "程序"),
        ("between", "范围"),
        ("not measured before", "之前没有测量"),
        ("before:", "之前："),
        ("\n{n} runs of each, start included. The time is the median; 8 runs in 10 are in between.\n", "\n每个程序运行 {n} 次，包括启动时间。所示时间是中位数；10 次中有 8 次落在范围内。\n"),
        ("These programs do not print the same thing.\n", "这些程序显示的内容不相同。\n"),
        ("measure how long programs take, and compare them", "测量程序用时，并进行比较"),
        (r#"  --runs N            run each program N times (without it: 5 to 30 times,
                      about 3 seconds for each program)
  --native            measure its machine code too (rythme build --native)
  --against OLD.json  compare with a report kept before
  --format json       the report as JSON: `> old.json` keeps it
  The words after `--` are the arguments of every program. What the programs
  print is not shown. Exit code: 1 when a program stops with an error, or is
  slower than in the report given to `--against`."#, r#"  --runs N            每个程序运行 N 次（不写时：5 到 30 次，
                      每个程序大约 3 秒）
  --native            同时测量它的机器码（rythme build --native）
  --against OLD.json  与之前保存的报告比较
  --format json       JSON 格式的报告：用 `> old.json` 保存
  `--` 后面的词是每个程序的参数。程序显示的内容不会出现。
  退出码：程序因错误停止，或比 `--against` 的报告更慢时为 1。"#),
        (r#"HOW LONG PROGRAMS TAKE: rythme bench

`rythme bench` runs a program several times and gives its time. With two files,
it says which one is faster:

  rythme bench loop.ry fold.ry

  program       time              between
  loop.ry   41.20 ms  40.71 ms – 42.02 ms
  fold.ry   19.87 ms  19.50 ms – 20.66 ms  2.1 times as fast

  time      the median: half of the runs are faster, half are slower
  between   where 8 runs in 10 are

When these times meet, it says `no clear difference`: a computer never takes
twice the same time, and a smaller difference would mean nothing.

The words after `--` are the arguments of every program:

  rythme bench sort.ry -- 1000

`--native` measures the machine code of each program too, next to it.

To know whether a change makes a program faster, keep the report before it,
then compare:

  rythme bench --format json sort.ry > old.json
  rythme bench --against old.json sort.ry

The exit code is then 1 when a program is slower than before.
To know why a program is slow: rythme help profile."#, r#"程序需要多少时间：rythme bench

`rythme bench` 把一个程序运行多次，并给出它的用时。给两个文件时，
它会指出哪个更快：

  rythme bench loop.ry fold.ry

  程序         时间                 范围
  loop.ry  41.20 ms  40.71 ms – 42.02 ms
  fold.ry  19.87 ms  19.50 ms – 20.66 ms  速度是 2.1 倍

  时间   中位数：一半的运行更快，一半更慢
  范围   10 次运行中有 8 次落在这里

当这些时间有重叠时，它会说 `没有明显差别`：计算机两次运行的用时从不相同，
更小的差别没有意义。

`--` 后面的词是每个程序的参数：

  rythme bench sort.ry -- 1000

`--native` 还会在旁边测量每个程序的机器码。

想知道一次修改是否让程序更快，先保存之前的报告，再进行比较：

  rythme bench --format json sort.ry > old.json
  rythme bench --against old.json sort.ry

如果某个程序比之前慢，退出码就是 1。
想知道程序为什么慢：rythme help profile。"#),
        // src/signing.rs, src/project.rs, src/packages.rs: the signature of packages
        ("the variable RYTHME_SIGNING_KEY is not a key", "变量 RYTHME_SIGNING_KEY 不是密钥"),
        ("it holds the text of the file `signing.key`: `{SECRET}` and 64 digits", "它的内容是文件 `signing.key` 的文本：`{SECRET}` 和 64 位数字"),
        ("`{shown}` is not a key", "`{shown}` 不是密钥"),
        ("take the copy that you kept: with another key, the projects that use your packages refuse your next versions", "请使用你保存的副本：换了密钥，使用你的包的项目会拒绝你的下一个版本"),
        ("cannot read `{shown}`: {e}", "无法读取 `{shown}`：{e}"),
        ("cannot read `{f}`: {e}", "无法读取 `{f}`：{e}"),
        ("# The key that signs your packages. Keep this file private, and keep a copy of it.", "# 给你的包签名的密钥。请不要公开这个文件，并保存一份副本。"),
        ("`{SIGNATURE}` cannot be read", "`{SIGNATURE}` 无法读取"),
        ("its files are not those that its author signed", "它的文件不是作者签名的那些"),
        ("{how}, signed", "{how}，已签名"),
        ("the package `{name}` {version} is refused: {why}", "包 `{name}` {version} 被拒绝：{why}"),
        ("delete the folder `{shown_dir}`, then run `rythme install` again", "删除文件夹 `{shown_dir}`，然后重新运行 `rythme install`"),
        ("no signature", "没有签名"),
        ("`{name}` {version} is not signed by the author of the version in `rythme.lock`", "`{name}` {version} 不是由 `rythme.lock` 中那个版本的作者签名的"),
        ("expected: {expected}\nfound:    {found}", "预期：{expected}\n实际：{found}"),
        ("`rythme.lock` did not change, and nothing of the package ran", "`rythme.lock` 没有改变，包里的任何内容都没有运行"),
        ("do not use this version, and tell the author. If the author says that the key changed, delete the entry of `{name}` in `rythme.lock`, then run `rythme install` again", "不要使用这个版本，并告诉作者。如果作者说密钥换了，请删除 `rythme.lock` 中 `{name}` 的条目，然后重新运行 `rythme install`"),
        ("  signed with your key: {public}", "  已用你的密钥签名：{public}"),
        ("The key that signs your packages was made: {shown}\nKeep a copy of this file in a safe place: without it, the projects that use your packages refuse your next versions", "已生成给你的包签名的密钥：{shown}\n请把这个文件的副本保存在安全的地方：没有它，使用你的包的项目会拒绝你的下一个版本"),
        // src/packages.rs: rythme audit
        ("`rythme audit` takes no argument (not `{a}`)", "`rythme audit` 不接受参数（不要写 `{a}`）"),
        ("1 package is not what `rythme.lock` says", "1 个包与 `rythme.lock` 所写的不同"),
        ("{bad} packages are not what `rythme.lock` says", "{bad} 个包与 `rythme.lock` 所写的不同"),
        ("delete the folder shown beside each one, then run `rythme install`: it downloads the package again and checks it", "删除每个包旁边显示的文件夹，然后运行 `rythme install`：它会重新下载并检查这个包"),
        ("there is no `rythme.toml` here", "这里没有 `rythme.toml`"),
        ("run `rythme audit` in the folder of a project", "在项目的文件夹中运行 `rythme audit`"),
        ("This project uses no package that was downloaded.", "这个项目没有使用任何下载的包。"),
        ("not installed: run `rythme install`", "未安装：请运行 `rythme install`"),
        ("its files changed since they were downloaded", "它的文件在下载之后发生了变化"),
        ("the commit {} of {}", "提交 {}，来自 {}"),
        ("signed by its author, {found}", "由作者签名，{found}"),
        ("signed with another key: {found} instead of {k}", "使用了另一个密钥签名：是 {found}，而不是 {k}"),
        ("signed by {found}, which `rythme.lock` does not have yet", "由 {found} 签名，`rythme.lock` 中还没有它"),
        ("not signed", "未签名"),
        ("check that the installed packages are those that their authors signed", "检查安装的包是否就是作者签名的那些"),
        ("  For each package of rythme.lock: is it signed with the key of its author,\n  and did a file change since? Nothing is downloaded, nothing runs. The code\n  of the command is 1 when a package is not what rythme.lock says.", "  对 rythme.lock 中的每个包：它是否由作者的密钥签名，之后文件是否有变化？\n  不下载任何东西，也不运行任何东西。当某个包与 rythme.lock 所写的不同时，\n  命令的代码为 1。"),
        // src/standalone.rs: rythme targets
        ("`rythme targets` takes no argument (not `{a}`)", "`rythme targets` 不接受参数（不要写 `{a}`）"),
        ("this computer: rythme build", "这台电脑：rythme build"),
        ("in machine code: rythme build --native", "机器码：rythme build --native"),
        ("the systems for which rythme build makes programs, and what to write", "rythme build 能为哪些系统生成程序，以及怎么写"),
    ],
}
