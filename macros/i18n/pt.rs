// Portuguese: each English text of Rythme with its translation. How to add or
// update a language: CONTRIBUTING.md, "Messages in every language".
Language {
    code: "pt",
    name: "português",
    texts: &[
        // src/main.rs
        ("unknown language `{v}`", "idioma desconhecido `{v}`"),
        (
            r#"Rythme ran into an internal problem. This is a bug in Rythme, not in your program.
Please report it, with your program, at https://github.com/maxlestage/Rythme/issues"#,
            r#"O Rythme encontrou um problema interno. Isso é um bug do Rythme, não do seu programa.
Por favor, informe o problema, junto com o seu programa, em https://github.com/maxlestage/Rythme/issues"#,
        ),
        ("`--lang` needs a language", "`--lang` precisa de um idioma"),
        ("{what}: write `--lang` and one of {codes}, like `rythme --lang fr hello.ry`", "{what}: escreva `--lang` e um dos códigos {codes}, como `rythme --lang pt ola.ry`"),
        ("usage: rythme explain CODE   (codes: {})", "uso: rythme explain CÓDIGO   (códigos: {})"),
        ("unknown code `{code}`. Known codes: {}", "código desconhecido `{code}`. Códigos conhecidos: {}"),
        ("no `rythme.toml` in this folder or above it: `rythme run --` runs the program of a project\nto run a file with arguments: rythme run hello.ry one two", "nenhum `rythme.toml` nesta pasta nem acima dela: `rythme run --` executa o programa de um projeto\npara executar um arquivo com argumentos: rythme run ola.ry um dois"),
        ("which file? Example: rythme run hello.ry", "qual arquivo? Exemplo: rythme run ola.ry"),
        ("which file? Example: rythme check hello.ry", "qual arquivo? Exemplo: rythme check ola.ry"),
        ("which code? Example: rythme -e 'print(1 + 2)'", "qual código? Exemplo: rythme -e 'print(1 + 2)'"),
        ("unknown command or file `{cmd}`", "comando ou arquivo desconhecido `{cmd}`"),
        (
            r#"
did you mean `rythme {best}`?"#,
            r#"
você quis dizer `rythme {best}`?"#,
        ),
        (
            r#"
see `rythme help`"#,
            r#"
veja `rythme help`"#,
        ),
        ("current folder: {}", "pasta atual: {}"),
        ("Rythme files usually end with `.ry` ({})", "os arquivos do Rythme costumam terminar em `.ry` ({})"),
        ("✓ {shown}: no problems found", "✓ {shown}: nenhum problema encontrado"),
        ("✓ {shown}: no errors, {n} warning(s)", "✓ {shown}: nenhum erro, {n} aviso(s)"),
        ("✗ {shown}: {n} error(s)", "✗ {shown}: {n} erro(s)"),
        ("which lesson? Example: rythme learn 3", "qual lição? Exemplo: rythme learn 3"),
        ("✗ {shown}: uses {other}, which has errors", "✗ {shown}: usa {other}, que tem erros"),
        // crates/rythme-syntax/src/bigint.rs
        ("this whole number would be too large (more than {MAX_DIGITS} digits)", "este número inteiro ficaria grande demais (mais de {MAX_DIGITS} algarismos)"),
        ("does it grow without end, in a function that calls itself? For an approximate value, use a decimal number (Float), like `2.0 ** 1000`", "ele cresce sem parar, em uma função que chama a si mesma? Para um valor aproximado, use um número decimal (Float), como `2.0 ** 1000`"),
        // crates/rythme-vm/src/builtins/date.rs
        ("the year must go from 1 to 9999, not {year}", "o ano deve ir de 1 a 9999, não {year}"),
        ("the month must go from 1 to 12, not {month}", "o mês deve ir de 1 a 12, não {month}"),
        ("the day must go from 1 to {len} in {name} {year}, not {day}", "o dia deve ir de 1 a {len} em {name} de {year}, não {day}"),
        (" ({year} is not a leap year)", " ({year} não é um ano bissexto)"),
        ("the hour must go from 0 to 23, not {hour}", "a hora deve ir de 0 a 23, não {hour}"),
        ("the minute must go from 0 to 59, not {minute}", "o minuto deve ir de 0 a 59, não {minute}"),
        ("the second must go from 0 to 59, not {second}", "o segundo deve ir de 0 a 59, não {second}"),
        ("the offset must go from -1080 to 1080 minutes (-18:00 to +18:00), not {offset}", "o deslocamento deve ir de -1080 a 1080 minutos (-18:00 a +18:00), não {offset}"),
        ("a date has no field `{k}`", "uma data não tem o campo `{k}`"),
        (" (did you mean `{best}`?)", " (você quis dizer `{best}`?)"),
        ("the field `{k}` is too large for a date", "o campo `{k}` é grande demais para uma data"),
        ("the field `{k}` must be a whole number, not {}", "o campo `{k}` deve ser um número inteiro, não {}"),
        ("the field `{k}` is missing", "falta o campo `{k}`"),
        ("\"{text}\" is not a date written as ISO 8601: write it like \"2024-02-29\" or \"2024-02-29T13:05:00\"", "\"{text}\" não é uma data escrita em ISO 8601: escreva como \"2024-02-29\" ou \"2024-02-29T13:05:00\""),
        ("\"{text}\" is not a valid date: {why}", "\"{text}\" não é uma data válida: {why}"),
        ("`{f}` needs a valid date: {why}", "`{f}` precisa de uma data válida: {why}"),
        ("not a valid date", "não é uma data válida"),
        ("a date is a record like `{{year: 2024 month: 2 day: 29}}`, with `hour`, `minute`, `second` and `offset` (minutes ahead of UTC) if needed", "uma data é um registro como `{{year: 2024 month: 2 day: 29}}`, com `hour`, `minute`, `second` e `offset` (minutos à frente do UTC) se necessário"),
        ("`{f}` gives a date outside of the years 1 to 9999", "`{f}` dá uma data fora dos anos 1 a 9999"),
        ("the month must go from 1 to 12, not {m}", "o mês deve ir de 1 a 12, não {m}"),
        ("the clock of the system gives a date outside of the years 1 to 9999", "o relógio do sistema dá uma data fora dos anos 1 a 9999"),
        // crates/rythme-vm/src/builtins/dicts.rs
        ("`{f}`: {} cannot be a key of a dict, nor an element of a set", "`{f}`: {} não pode ser chave de um dicionário, nem elemento de um conjunto"),
        ("it holds {}", "ele contém {}"),
        ("keys and elements must be values that can be compared: anything but functions and `nan`", "chaves e elementos devem ser valores que podem ser comparados: qualquer coisa, menos funções e `nan`"),
        ("`{f}` needs a list of [key value] pairs, but it contains {}", "`{f}` precisa de uma lista de pares [chave valor], mas ela contém {}"),
        ("each pair is a list of two elements, like `dict([[\"Ada\" 36] [\"Alan\" 41]])`", "cada par é uma lista de dois elementos, como `dict([[\"Ada\" 36] [\"Alan\" 41]])`"),
        // crates/rythme-vm/src/builtins/numbers.rs
        ("`acosh` needs a number of 1 or more, not {x}", "`acosh` precisa de um número maior ou igual a 1, não {x}"),
        ("`atanh` needs a number between -1 and 1 (both excluded), not {x}", "`atanh` precisa de um número entre -1 e 1 (ambos excluídos), não {x}"),
        // crates/rythme-vm/src/builtins/property.rs
        ("this is not a generator: {}", "isto não é um gerador: {}"),
        ("not a generator", "não é um gerador"),
        ("make one with `ints()`, `floats()`, `texts()`, `bools()`, `lists_of(g)`, `one_of(list)` or `records_of({{x: g}})`", "crie um com `ints()`, `floats()`, `texts()`, `bools()`, `lists_of(g)`, `one_of(list)` ou `records_of({{x: g}})`"),
        ("generators can be put inside each other {MAX_DEPTH} times at most", "os geradores podem ser colocados uns dentro dos outros no máximo {MAX_DEPTH} vezes"),
        ("its field `{what}` is missing or wrong", "o campo `{what}` dele está faltando ou está errado"),
        ("`{f}` takes no argument, or two: the smallest and the largest value, like `{f}(0 10)`", "`{f}` não recebe nenhum argumento, ou recebe dois: o menor e o maior valor, como `{f}(0 10)`"),
        ("{f}({} {}): the minimum is larger than the maximum", "{f}({} {}): o mínimo é maior que o máximo"),
        ("`floats` needs finite numbers, not {} and {}", "`floats` precisa de números finitos, não {} e {}"),
        ("`{f}` needs a length from 0 to {MAX_LENGTH}, not {n}", "`{f}` precisa de um comprimento de 0 a {MAX_LENGTH}, não {n}"),
        ("`one_of` needs at least one value to choose from", "`one_of` precisa de pelo menos um valor para escolher"),
        ("the field `{k}` given to `records_of` must be a generator, like `ints()`, not {}", "o campo `{k}` dado a `records_of` deve ser um gerador, como `ints()`, não {}"),
        ("`check_all` tries from 1 to {MAX_CASES} values, not {cases}", "`check_all` testa de 1 a {MAX_CASES} valores, não {cases}"),
        ("the property is false for {v}", "a propriedade é falsa para {v}"),
        ("false for {v}", "falsa para {v}"),
        ("the property gives {r} for {v}", "a propriedade dá {r} para {v}"),
        ("{r} for {v}", "{r} para {v}"),
        ("the property fails for {v}: {}", "a propriedade falha para {v}: {}"),
        ("checked here", "verificada aqui"),
        ("found on try {case} of {cases}", "encontrado na tentativa {case} de {cases}"),
        ("found on try {case} of {cases}, then simplified from {} in {steps} step(s)", "encontrado na tentativa {case} de {cases}, depois simplificado a partir de {} em {steps} passo(s)"),
        ("seed {seed}: every run tries the same values; `rythme test --seed N` tries others", "semente {seed}: cada execução testa os mesmos valores; `rythme test --seed N` testa outros"),
        ("the function must hold for every value of the generator: fix the function, or give the generator a smaller range, like `ints(1 100)`", "a função deve valer para todo valor do gerador: corrija a função, ou dê ao gerador um intervalo menor, como `ints(1 100)`"),
        // crates/rythme-vm/src/builtins/regex.rs
        ("for the sign `{c}` itself, write `[{c}]` (in a Rythme text: \"[\\{c}]\")", "para o próprio sinal `{c}`, escreva `[{c}]` (em um texto do Rythme: \"[\\{c}]\")"),
        ("for the sign `{c}` itself, write `[{c}]`", "para o próprio sinal `{c}`, escreva `[{c}]`"),
        ("`{q}` has nothing to repeat", "`{q}` não tem nada para repetir"),
        ("nothing before it to repeat", "nada antes dele para repetir"),
        ("put it after a character or a group, like `a{q}` or `(ab){q}`; {}", "coloque-o depois de um caractere ou de um grupo, como `a{q}` ou `(ab){q}`; {}"),
        ("`{{` must start a count, like {{3}} or {{2,5}}", "`{{` deve começar uma contagem, como {{3}} ou {{2,5}}"),
        ("not a count", "não é uma contagem"),
        ("{}; in a Rythme text, braces are written `\\{{` and `\\}}`, like \"[0-9]\\{{4\\}}\"", "{}; em um texto do Rythme, as chaves se escrevem `\\{{` e `\\}}`, como \"[0-9]\\{{4\\}}\""),
        ("a count can be at most {MAX_COUNT}", "uma contagem pode ser no máximo {MAX_COUNT}"),
        ("too large", "grande demais"),
        ("for more, use `*` or `+`, or {{n,}} without a maximum", "para mais, use `*` ou `+`, ou {{n,}} sem máximo"),
        ("the count goes backwards: {min} is more than {max}", "a contagem está ao contrário: {min} é maior que {max}"),
        ("smallest first", "o menor primeiro"),
        ("write the smallest number first: {{{max},{min}}}", "escreva o menor número primeiro: {{{max},{min}}}"),
        ("a repetition cannot be repeated again", "uma repetição não pode ser repetida de novo"),
        ("repeats a repetition", "repete uma repetição"),
        ("put the repeated part in parentheses, like `(a+)*`, or keep one sign, like `a*`; {}", "coloque a parte repetida entre parênteses, como `(a+)*`, ou mantenha um só sinal, como `a*`; {}"),
        ("the groups are nested too deeply (more than {MAX_DEPTH})", "os grupos estão aninhados fundo demais (mais de {MAX_DEPTH})"),
        ("too deep", "fundo demais"),
        ("`(?<` must be followed by a name and `>`", "`(?<` deve ser seguido de um nome e de `>`"),
        ("not a group name", "não é um nome de grupo"),
        ("a named group looks like `(?<year>[0-9]+)`: the name has letters, digits and `_`", "um grupo com nome se parece com `(?<year>[0-9]+)`: o nome tem letras, algarismos e `_`"),
        ("two groups are named `{name}`", "dois grupos se chamam `{name}`"),
        ("already used", "já usado"),
        ("give each group its own name", "dê a cada grupo um nome próprio"),
        ("`(?i)` must be at the very start of the regex", "`(?i)` deve ficar bem no início da regex"),
        ("not at the start", "não está no início"),
        ("`(?i)` ignores the case in the whole regex: write it first", "`(?i)` ignora maiúsculas e minúsculas na regex inteira: escreva-o primeiro"),
        ("unknown kind of group", "tipo de grupo desconhecido"),
        ("unknown", "desconhecido"),
        ("the groups are `(...)`, `(?:...)` (a group that captures nothing) and `(?<name>...)` (a named group); `(?i)` at the start ignores the case", "os grupos são `(...)`, `(?:...)` (um grupo que não captura nada) e `(?<name>...)` (um grupo com nome); `(?i)` no início ignora maiúsculas e minúsculas"),
        ("this `(` is never closed", "este `(` nunca é fechado"),
        ("opened here", "aberto aqui"),
        ("add a `)` where the group ends; {}", "adicione um `)` onde o grupo termina; {}"),
        ("the regex ends with a lone `\\`", "a regex termina com um `\\` sozinho"),
        ("followed by nothing", "seguido de nada"),
        ("a `\\` comes before a letter like d, w, s or b, or before a sign for the sign itself, like `\\.`", "um `\\` vem antes de uma letra como d, w, s ou b, ou antes de um sinal para o próprio sinal, como `\\.`"),
        ("`\\{c}` means nothing inside `[...]`", "`\\{c}` não significa nada dentro de `[...]`"),
        ("not a character", "não é um caractere"),
        ("`\\b` is the edge of a word: write it outside of the brackets", "`\\b` é a borda de uma palavra: escreva-o fora dos colchetes"),
        ("`\\{c}` means nothing in a regex", "`\\{c}` não significa nada em uma regex"),
        (
            r#"the known ones: \d (a digit), \w (a letter, a digit or _), \s (a space), \b (the edge of a word),
their opposites \D, \W, \S, \B, \n, \t, and `\` before a sign for the sign itself, like \. or \("#,
            r#"os conhecidos: \d (um algarismo), \w (uma letra, um algarismo ou _), \s (um espaço), \b (a borda de uma palavra),
seus opostos \D, \W, \S, \B, \n, \t, e `\` antes de um sinal para o próprio sinal, como \. ou \("#,
        ),
        ("this `[` is never closed", "este `[` nunca é fechado"),
        ("add a `]` after the characters; for the sign `]` itself, put it first: `[]]`", "adicione um `]` depois dos caracteres; para o próprio sinal `]`, coloque-o primeiro: `[]]`"),
        ("a range must end with one character", "um intervalo deve terminar com um único caractere"),
        ("not a range", "não é um intervalo"),
        ("for the sign `-` itself, put it last: `[a-]`", "para o próprio sinal `-`, coloque-o por último: `[a-]`"),
        ("the range `{lo}-{hi}` goes backwards", "o intervalo `{lo}-{hi}` está ao contrário"),
        ("backwards", "ao contrário"),
        ("write the first character first: `{hi}-{lo}`", "escreva o primeiro caractere primeiro: `{hi}-{lo}`"),
        ("this `)` closes nothing", "este `)` não fecha nada"),
        ("no `(` before it", "nenhum `(` antes dele"),
        ("the regex is too large once its repetitions are written out", "a regex fica grande demais quando suas repetições são escritas por extenso"),
        ("use smaller counts in {{n,m}}, or `*` and `+`, which cost nothing", "use contagens menores em {{n,m}}, ou `*` e `+`, que não custam nada"),
        ("`$1` is the text of group 1, `$<name>` of a named group, `$0` the whole match; for the sign `$` itself, write `$$`", "`$1` é o texto do grupo 1, `$<name>` o de um grupo com nome, `$0` a correspondência inteira; para o próprio sinal `$`, escreva `$$`"),
        ("the regex has no group", "a regex não tem nenhum grupo"),
        ("the regex has 1 group", "a regex tem 1 grupo"),
        ("the regex has {g} groups", "a regex tem {g} grupos"),
        ("there is no group {n}: {has}", "não existe o grupo {n}: {has}"),
        ("no such group", "grupo inexistente"),
        ("`$<` must be followed by a group name and `>`", "`$<` deve ser seguido de um nome de grupo e de `>`"),
        ("never closed", "nunca fechado"),
        ("the regex has no named group", "a regex não tem nenhum grupo com nome"),
        ("its named groups are {}", "os grupos com nome dela são {}"),
        ("the regex has no group named `{name}`: {has}", "a regex não tem nenhum grupo chamado `{name}`: {has}"),
        ("unknown group", "grupo desconhecido"),
        ("`$` must be followed by a group number, `<name>` or `$`", "`$` deve ser seguido de um número de grupo, de `<name>` ou de `$`"),
        ("a lone `$`", "um `$` sozinho"),
        ("invalid replacement: {}", "substituição inválida: {}"),
        ("invalid regex: {}", "regex inválida: {}"),
        ("with this replacement", "com esta substituição"),
        ("with this regex", "com esta regex"),
        ("here in the replacement:", "aqui na substituição:"),
        ("here in the regex:", "aqui na regex:"),
        ("`named_captures` needs a regex with named groups", "`named_captures` precisa de uma regex com grupos com nome"),
        ("name a group like this: `(?<year>[0-9]+)`; for groups without names, use `captures`", "dê nome a um grupo assim: `(?<year>[0-9]+)`; para grupos sem nome, use `captures`"),
        // crates/rythme-vm/src/builtins/system.rs
        ("`{f}` is not available in the browser: a program here has no input to read. Run it on your computer: rythme file.ry < lines.txt", "`{f}` não está disponível no navegador: aqui um programa não tem nenhuma entrada para ler. Execute-o no seu computador: rythme arquivo.ry < linhas.txt"),
        ("`{f}` is not available in the browser: a program here has no files or folders. Run it on your computer: rythme file.ry", "`{f}` não está disponível no navegador: aqui um programa não tem arquivos nem pastas. Execute-o no seu computador: rythme arquivo.ry"),
        ("the path is empty: write \".\" for the current folder", "o caminho está vazio: escreva \".\" para a pasta atual"),
        ("folder not found: {path}", "pasta não encontrada: {path}"),
        ("file not found: {path}", "arquivo não encontrado: {path}"),
        ("permission denied: {path}", "permissão negada: {path}"),
        ("cannot access {path}: {e}", "não é possível acessar {path}: {e}"),
        ("{path} is a file, not a folder: `read_file` reads a file", "{path} é um arquivo, não uma pasta: `read_file` lê um arquivo"),
        ("{path} already exists, and it is a file, not a folder", "{path} já existe, e é um arquivo, não uma pasta"),
        ("{path} is a folder: `delete_file` deletes only files, never folders", "{path} é uma pasta: `delete_file` apaga apenas arquivos, nunca pastas"),
        ("cannot read the standard input: {e}", "não é possível ler a entrada padrão: {e}"),
        ("`join_path` needs a list of texts, but it contains {}", "`join_path` precisa de uma lista de textos, mas ela contém {}"),
        ("`text(value)` turns a value into a text", "`text(value)` transforma um valor em texto"),
        ("`join_path` cannot add \"{part}\" after \"{out}\": only the first part of a path can start at a root (`/`, `\\` or a drive like `C:`)", "`join_path` não pode adicionar \"{part}\" depois de \"{out}\": só a primeira parte de um caminho pode começar em uma raiz (`/`, `\\` ou uma unidade como `C:`)"),
        ("remove the separator at the start of \"{part}\", or put it first in the list", "remova o separador no início de \"{part}\", ou coloque-o primeiro na lista"),
        ("`{w}` is not a valid option: its name starts with a letter, followed by letters, digits, `-` or `_` (write `--` before words that start with `-`)", "`{w}` não é uma opção válida: o nome dela começa com uma letra, seguida de letras, algarismos, `-` ou `_` (escreva `--` antes de palavras que começam com `-`)"),
        ("`{w}` is not an option that Rythme understands: write `--{name}` for a long name, or `-a -b` for several one-letter options", "`{w}` não é uma opção que o Rythme entende: escreva `--{name}` para um nome longo, ou `-a -b` para várias opções de uma letra"),
        ("`{w}` cannot be an option: the field `args` holds the words that are not options", "`{w}` não pode ser uma opção: o campo `args` guarda as palavras que não são opções"),
        ("the option `{name}` is given twice", "a opção `{name}` foi dada duas vezes"),
        ("`options` needs a list of texts, like the one of `args()`, but it contains {}", "`options` precisa de uma lista de textos, como a de `args()`, mas ela contém {}"),
        ("`{f}` needs a number of seconds of 0 or more, not {secs}", "`{f}` precisa de um número de segundos maior ou igual a 0, não {secs}"),
        ("`sleep({secs})` would wait too long", "`sleep({secs})` esperaria tempo demais"),
        // crates/rythme-vm/src/builtins/text_tools.rs
        ("`{f}` writes at most 100 decimals, not {d}", "`{f}` escreve no máximo 100 casas decimais, não {d}"),
        ("`{f}` does not know the language \"{l}\"", "`{f}` não conhece o idioma \"{l}\""),
        ("the languages: \"en\" (1,234.5), \"fr\" (1 234,5), \"de\", \"es\", \"it\", \"nl\" and \"pt\" (1.234,5)", "os idiomas: \"en\" (1,234.5), \"fr\" (1 234,5), \"de\", \"es\", \"it\", \"nl\" e \"pt\" (1.234,5)"),
        // crates/rythme-vm/src/builtins/web.rs
        ("a web address cannot contain spaces, tabs or line breaks: write a space `%20`", "um endereço web não pode conter espaços, tabulações nem quebras de linha: escreva um espaço como `%20`"),
        ("this web address does not start with its scheme: write it like `https://example.com/page`", "este endereço web não começa pelo seu esquema: escreva-o como `https://example.com/page`"),
        ("the host `{host_port}` opens a `[` that no `]` closes", "o host `{host_port}` abre um `[` que nenhum `]` fecha"),
        ("the host `{host}` cannot contain `{c}`", "o host `{host}` não pode conter `{c}`"),
        ("an address `{scheme}:` names a host: write it like `{scheme}://example.com/page`", "um endereço `{scheme}:` nomeia um host: escreva-o como `{scheme}://example.com/page`"),
        ("the port `{port}` is not a number from 0 to 65535", "a porta `{port}` não é um número de 0 a 65535"),
        // crates/rythme-vm/src/builtins.rs
        ("for a text of numbers like \"12 8 15\", make a list of them first: `{f}(map(split(text) int))`", "para um texto de números como \"12 8 15\", faça primeiro uma lista com eles: `{f}(map(split(text) int))`"),
        ("the list comes first, then the separator: `join([\"a\" \"b\"] \" \")`", "a lista vem primeiro, depois o separador: `join([\"a\" \"b\"] \" \")`"),
        ("to look for a text inside another one, use `index_of(text part)`; for a character, `find(chars(text) f)`", "para procurar um texto dentro de outro, use `index_of(text part)`; para um caractere, `find(chars(text) f)`"),
        ("`for` goes through {expected}, but got {got}", "`for` percorre {expected}, mas recebeu {got}"),
        ("not a list", "não é uma lista"),
        ("a loop is written `for x in list do ... end`; `for i in 1..5 do ... end` counts from 1 to 5", "um laço se escreve `for x in lista do ... end`; `for i in 1..5 do ... end` conta de 1 a 5"),
        ("this `for` goes through a dict: it gives a key and its value, but the loop has {given} name(s)", "este `for` percorre um dicionário: dá uma chave e o seu valor, mas o laço tem {given} nome(s)"),
        ("write two names: `for key value in ages do ... end`", "escreva dois nomes: `for chave valor in idades do ... end`"),
        ("this `for` gives one element at a time, but the loop has {given} names", "este `for` dá um elemento de cada vez, mas o laço tem {given} nomes"),
        ("to take an element apart, write a pattern: `for [i x] in enumerate(xs) do ... end`; two names are for a dict", "para decompor um elemento, escreva um padrão: `for [i x] in enumerate(xs) do ... end`; dois nomes são para um dicionário"),
        ("the names of the loop", "os nomes do laço"),
        ("Basics", "Básico"),
        ("Numbers", "Números"),
        ("Text", "Texto"),
        ("Lists", "Listas"),
        ("Records", "Registros"),
        ("Dictionaries and sets", "Dicionários e conjuntos"),
        ("Option and Result", "Option e Result"),
        ("Files", "Arquivos"),
        ("Dates and times", "Datas e horas"),
        ("Property tests", "Testes de propriedades"),
        ("usage: `{}`", "uso: `{}`"),
        ("a list", "uma lista"),
        ("a text", "um texto"),
        ("a whole number (Int)", "um número inteiro (Int)"),
        ("a number", "um número"),
        ("a function", "uma função"),
        ("a record", "um registro"),
        ("true or false", "true ou false"),
        ("a list or a text", "uma lista ou um texto"),
        ("a text or a list", "um texto ou uma lista"),
        ("a text, a list, a record, a dict or a set", "um texto, uma lista, um registro, um dicionário ou um conjunto"),
        ("a list, a text, a record or a dict", "uma lista, um texto, um registro ou um dicionário"),
        ("a record or a dict", "um registro ou um dicionário"),
        ("a record, a dict or a set", "um registro, um dicionário ou um conjunto"),
        ("a list, a dict or a set", "uma lista, um dicionário ou um conjunto"),
        ("a list or a set", "uma lista ou um conjunto"),
        ("a dict or a set", "um dicionário ou um conjunto"),
        ("a dict", "um dicionário"),
        ("a set", "um conjunto"),
        ("a list of [key value] pairs (or a record)", "uma lista de pares [chave valor] (ou um registro)"),
        ("a list (or several values)", "uma lista (ou vários valores)"),
        ("a number or a text", "um número ou um texto"),
        ("a list, a set, an Option or a Result", "uma lista, um conjunto, uma Option ou um Result"),
        ("an Option or a Result", "uma Option ou um Result"),
        ("an Option", "uma Option"),
        ("a Result", "um Result"),
        ("a date (a record {{year month day}})", "uma data (um registro {{year month day}})"),
        ("a generator (like `ints()`)", "um gerador (como `ints()`)"),
        ("a text or a function", "um texto ou uma função"),
        ("`{f}` expects {expected} as argument {pos}, but got {got}", "`{f}` espera {expected} como argumento {pos}, mas recebeu {got}"),
        ("wrong kind of value", "tipo de valor errado"),
        ("a text is not a list: `chars(text)` gives the list of its characters", "um texto não é uma lista: `chars(text)` dá a lista dos seus caracteres"),
        ("a record is not a list: `entries(record)`, `keys(record)` or `values(record)` give one", "um registro não é uma lista: `entries(record)`, `keys(record)` ou `values(record)` dão uma"),
        ("a dict is not a list: `entries(dict)`, `keys(dict)` or `values(dict)` give one", "um dicionário não é uma lista: `entries(dict)`, `keys(dict)` ou `values(dict)` dão uma"),
        ("a set is not a list: `values(set)` gives the list of its elements, in order", "um conjunto não é uma lista: `values(set)` dá a lista dos seus elementos, em ordem"),
        ("to change the values of a dict, use `map_values(dict f)`", "para mudar os valores de um dicionário, use `map_values(dict f)`"),
        ("for a list, use `{cousin}`", "para uma lista, use `{cousin}`"),
        ("to read a date from a text like \"2024-02-29\", use `parse_date(text)`", "para ler uma data de um texto como \"2024-02-29\", use `parse_date(text)`"),
        ("for a list, use `find(list f)`", "para uma lista, use `find(list f)`"),
        ("for an Option or a Result, use `and_then(x f)`", "para uma Option ou um Result, use `and_then(x f)`"),
        ("the function given to `{f}` must return a list, but it returned {got}", "a função dada a `{f}` deve devolver uma lista, mas devolveu {got}"),
        ("the function given to `{f}` must return a text, but it returned {got}", "a função dada a `{f}` deve devolver um texto, mas devolveu {got}"),
        ("to make a text of any value, use `text(x)`", "para transformar qualquer valor em texto, use `text(x)`"),
        ("an Option (Some or None)", "uma Option (Some ou None)"),
        ("a Result (Ok or Err)", "um Result (Ok ou Err)"),
        ("the function given to `{f}` must return {expected}, but it returned {got}", "a função dada a `{f}` deve devolver {expected}, mas devolveu {got}"),
        ("to change the value inside without another check, use `map(x f)`", "para mudar o valor de dentro sem outra verificação, use `map(x f)`"),
        ("the function given to `{f}` must return true or false, but it returned {got}", "a função dada a `{f}` deve devolver true ou false, mas devolveu {got}"),
        ("the number {n} is too large for `{f}`", "o número {n} é grande demais para `{f}`"),
        ("{digits} digits", "{digits} algarismos"),
        ("`{f}` needs a number of 0 or more, not {n}", "`{f}` precisa de um número igual ou maior que 0, não {n}"),
        ("`{f}` needs a number of 1 or more, not 0", "`{f}` precisa de um número igual ou maior que 1, não 0"),
        ("the list is empty", "a lista está vazia"),
        ("the list has {len} element(s)", "a lista tem {len} elemento(s)"),
        ("position {n} is out of range: {what}", "a posição {n} está fora do intervalo: {what}"),
        ("no element here", "nenhum elemento aqui"),
        ("valid positions go from 0 to {last} (or from -1 backwards, counting from the end)", "as posições válidas vão de 0 a {last} (ou de -1 para trás, contando a partir do fim)"),
        ("at least {min}", "pelo menos {min}"),
        ("{min} to {max}", "{min} a {max}"),
        ("`{f}` gives {given} argument(s) to this function, but it takes {expected}", "`{f}` dá {given} argumento(s) a esta função, mas ela recebe {expected}"),
        ("takes {expected} argument(s)", "recebe {expected} argumento(s)"),
        ("`nan` (not a number) cannot be converted to a whole number", "`nan` (não é um número) não pode ser convertido em número inteiro"),
        ("`nan` is the result of a calculation that has none, like `0.0 * inf`: check where this value comes from", "`nan` é o resultado de um cálculo que não tem resultado, como `0.0 * inf`: verifique de onde vem esse valor"),
        ("`{}` (infinity) cannot be converted to a whole number", "`{}` (infinito) não pode ser convertido em número inteiro"),
        ("an infinity comes from a calculation too large for decimal numbers, like `1e308 * 10.0`, or from a division by `0.0`", "um infinito vem de um cálculo grande demais para números decimais, como `1e308 * 10.0`, ou de uma divisão por `0.0`"),
        ("`text` writes at most 100 decimals, not {digits}", "`text` escreve no máximo 100 casas decimais, não {digits}"),
        ("`input` found the end of the input", "`input` chegou ao fim da entrada"),
        ("no more lines to read", "não há mais linhas para ler"),
        ("the keyboard input was closed (Ctrl-D), or the text sent to the program has ended", "a entrada do teclado foi fechada (Ctrl-D), ou o texto enviado ao programa terminou"),
        ("assertion failed: {}", "asserção falhou: {}"),
        ("assertion failed", "asserção falhou"),
        ("this condition is false", "esta condição é falsa"),
        (
            r#"got:      {got}
expected: {expected}"#,
            r#"obtido:   {got}
esperado: {expected}"#,
        ),
        ("first difference: character {at}", "primeira diferença: caractere {at}"),
        ("assertion failed: the values are different", "asserção falhou: os valores são diferentes"),
        (" at {path}", " em {path}"),
        ("the list{at} has {} element(s), {} expected", "a lista{at} tem {} elemento(s), {} esperado(s)"),
        ("in excess", "a mais"),
        ("missing", "faltando"),
        ("{word} from [{from}]: {}{dots}", "{word} a partir de [{from}]: {}{dots}"),
        ("missing field(s){at}: {}", "campo(s) faltando{at}: {}"),
        ("field(s) not expected{at}: {}", "campo(s) não esperado(s){at}: {}"),
        (", which are of different types: {} and {}", ", que são de tipos diferentes: {} e {}"),
        ("first difference at {path}: got {}, expected {}{kinds}", "primeira diferença em {path}: obtido {}, esperado {}{kinds}"),
        ("the values are of different types: {} and {}", "os valores são de tipos diferentes: {} e {}"),
        ("(no line)", "(nenhuma linha)"),
        (
            r#"first different line: line {}
  got:      {}
  expected: {}"#,
            r#"primeira linha diferente: linha {}
  obtido:   {}
  esperado: {}"#,
        ),
        ("the program stopped with `fail`", "o programa parou com `fail`"),
        ("the program stopped here", "o programa parou aqui"),
        ("an exit code goes from 0 to 255, not {code}", "um código de saída vai de 0 a 255, não {code}"),
        ("the program stopped with exit({code})", "o programa parou com exit({code})"),
        ("cannot pick a random element in an empty list", "não é possível escolher um elemento aleatório em uma lista vazia"),
        ("random({lo} {hi}): the minimum is larger than the maximum", "random({lo} {hi}): o mínimo é maior que o máximo"),
        ("`{name}` of an empty list", "`{name}` de uma lista vazia"),
        ("`{name}` cannot compare {} and {}", "`{name}` não consegue comparar {} e {}"),
        ("cannot take the square root of a negative number ({x})", "não é possível calcular a raiz quadrada de um número negativo ({x})"),
        ("use `sqrt(abs(x))` if you want the root of its absolute value", "use `sqrt(abs(x))` se você quiser a raiz do valor absoluto"),
        ("cannot convert \"{s}\" to a whole number", "não é possível converter \"{s}\" em número inteiro"),
        ("if the text may not be a number, use `parse_int(t)`: it gives `Ok(n)` or `Err(...)` that you can check", "se o texto pode não ser um número, use `parse_int(t)`: ele dá `Ok(n)` ou `Err(...)`, que você pode verificar"),
        ("cannot convert \"{s}\" to a decimal number", "não é possível converter \"{s}\" em número decimal"),
        ("if the text may not be a number, use `parse_float(t)`, which gives `Ok(x)` or `Err(...)`", "se o texto pode não ser um número, use `parse_float(t)`, que dá `Ok(x)` ou `Err(...)`"),
        ("`{name}` needs a number from -1 to 1, not {x}", "`{name}` precisa de um número de -1 a 1, não {x}"),
        ("the logarithm only exists for positive numbers, not {x}", "o logaritmo só existe para números positivos, não para {x}"),
        ("invalid logarithm base: {base}", "base de logaritmo inválida: {base}"),
        ("`{f}` needs a single character, but \"{s}\" has {}", "`{f}` precisa de um único caractere, mas \"{s}\" tem {}"),
        ("`replace` cannot replace an empty text", "`replace` não pode substituir um texto vazio"),
        ("{n} is not the number of a character", "{n} não é o número de um caractere"),
        ("character numbers go from 0 to 1114111, except 55296 to 57343", "os números de caractere vão de 0 a 1114111, exceto de 55296 a 57343"),
        ("the repeated text would be too large", "o texto repetido ficaria grande demais"),
        ("the repeated list would be too large", "a lista repetida ficaria grande demais"),
        ("this number has more than {} digits", "este número tem mais de {} algarismos"),
        ("\"{s}\" is not a whole number", "\"{s}\" não é um número inteiro"),
        ("\"{s}\" is not a number", "\"{s}\" não é um número"),
        ("JSON, line {line}, column {column}: {msg}", "JSON, linha {line}, coluna {column}: {msg}"),
        ("expected {what}, but found `{c}`", "esperava {what}, mas encontrou `{c}`"),
        ("expected {what}, but the text ends", "esperava {what}, mas o texto termina"),
        ("a value", "um valor"),
        ("the end of the text", "o fim do texto"),
        ("`,` or `]`", "`,` ou `]`"),
        ("`,` or `}}`", "`,` ou `}}`"),
        ("a name in quotes", "um nome entre aspas"),
        ("invalid number: JSON writes numbers like 0, -12, 3.5 or 1e-3", "número inválido: o JSON escreve números como 0, -12, 3.5 ou 1e-3"),
        ("invalid escape: after `\\` comes one of \" \\ / b f n r t u", "escape inválido: depois de `\\` vem um de \" \\ / b f n r t u"),
        ("a line break or a tab inside a text is written with `\\`: `\\n`, `\\t`", "uma quebra de linha ou uma tabulação dentro de um texto se escreve com `\\`: `\\n`, `\\t`"),
        ("a text is never closed: `\"` is missing", "um texto nunca é fechado: falta `\"`"),
        ("`\\u` must be followed by 4 hexadecimal digits", "`\\u` deve ser seguido de 4 algarismos hexadecimais"),
        ("invalid `\\u` escape: half of a character (a surrogate) without its other half", "escape `\\u` inválido: metade de um caractere (um surrogate) sem a outra metade"),
        ("`to_json` indents by 16 spaces at most, not {n}", "`to_json` indenta no máximo 16 espaços, não {n}"),
        ("the JSON text would be too large", "o texto JSON ficaria grande demais"),
        ("the values are nested too deeply to be indented: write them on one line, with `to_json(value)`", "os valores estão aninhados fundo demais para serem indentados: escreva-os em uma linha, com `to_json(value)`"),
        ("`to_json` cannot write {} in JSON", "`to_json` não pode escrever {} em JSON"),
        ("JSON has no infinite numbers and no NaN", "o JSON não tem números infinitos nem NaN"),
        (
            r#"a dict is written as a JSON object only when its keys are all texts, or all symbols:
turn the keys into texts first, or write `entries(dict)`"#,
            r#"um dicionário só é escrito como objeto JSON quando suas chaves são todas textos, ou todas símbolos:
transforme as chaves em textos primeiro, ou escreva `entries(dict)`"#,
        ),
        (
            r#"JSON only holds numbers, texts, true and false, lists, records and null (`None`):
turn your value into a record first, like {{kind: "Circle" radius: r}}"#,
            r#"o JSON só guarda números, textos, true e false, listas, registros e null (`None`):
transforme seu valor em um registro primeiro, como {{kind: "Circle" radius: r}}"#,
        ),
        ("`sum` needs a list of numbers, but it contains {}", "`sum` precisa de uma lista de números, mas ela contém {}"),
        ("`product` needs a list of numbers, but it contains {}", "`product` precisa de uma lista de números, mas ela contém {}"),
        ("all the elements must be of the same kind: all numbers, or all texts...", "todos os elementos devem ser do mesmo tipo: todos números, ou todos textos..."),
        ("the result of `windows` would be too large", "o resultado de `windows` ficaria grande demais"),
        ("the function `key` must give values of the same kind for every element: all numbers, or all texts...", "a função `key` deve dar valores do mesmo tipo para todos os elementos: todos números, ou todos textos..."),
        ("`flatten` needs a list of lists, but it contains {}", "`flatten` precisa de uma lista de listas, mas ela contém {}"),
        ("`from_entries` needs a list of [name value] pairs, but it contains {}", "`from_entries` precisa de uma lista de pares [nome valor], mas ela contém {}"),
        ("each pair is a list of two elements whose name is a text, like [\"age\" 36]", "cada par é uma lista de dois elementos cujo nome é um texto, como [\"age\" 36]"),
        ("`unwrap` found `None`: there is no value", "`unwrap` encontrou `None`: não há nenhum valor"),
        ("handle the missing value with `match`, or give a default: `unwrap_or(x default)`", "trate o valor ausente com `match`, ou dê um valor padrão: `unwrap_or(x default)`"),
        ("`unwrap` found an error: {}", "`unwrap` encontrou um erro: {}"),
        ("handle the error with `match`, pass it on with `?`, or give a default: `unwrap_or(x default)`", "trate o erro com `match`, repasse-o com `?`, ou dê um valor padrão: `unwrap_or(x default)`"),
        ("for a dict or a record, use `{cousin}`", "para um dicionário ou um registro, use `{cousin}`"),
        ("to read every line until the end, use `input_lines()`: it gives `Ok(list of lines)`", "para ler todas as linhas até o fim, use `input_lines()`: ela dá `Ok(lista das linhas)`"),
        // crates/rythme-vm/src/check/annot.rs
        ("a number is an `Int` (whole) or a `Float` (with decimals); for both, write no type", "um número é um `Int` (inteiro) ou um `Float` (com casas decimais); para os dois, não escreva o tipo"),
        ("`type {name} = {only}` does not give another name to `{only}`: it makes a new value, called `{only}`. Write `{only}` instead of `{name}`", "`type {name} = {only}` não dá outro nome a `{only}`: cria um valor novo, chamado `{only}`. Escreva `{only}` em vez de `{name}`"),
        // crates/rythme-vm/src/check/assign.rs
        ("`{s}` is a function: it keeps its value", "`{s}` é uma função: ela mantém o seu valor"),
        ("given another value here", "recebe outro valor aqui"),
        ("defined as a function here", "definida como função aqui"),
        ("choose another name for this value", "escolha outro nome para este valor"),
        ("`{s}` is defined outside of this test, which cannot change it", "`{s}` está definido fora deste teste, que não pode mudá-lo"),
        ("`{s}` is defined outside of this function, which cannot change it", "`{s}` está definido fora desta função, que não pode mudá-lo"),
        ("changed here", "mudado aqui"),
        (
            r#"a test has its own names, so that tests do not depend on each other: give this value another name, like
  new_{s} = ..."#,
            r#"um teste tem os seus próprios nomes, para que os testes não dependam uns dos outros: dê outro nome a este valor, como
  novo_{s} = ..."#,
        ),
        (
            r#"a function gives the new value back, and the code that calls it keeps it:
  {s} = f({s})
A loop (`for`, `while`) does change the names of the code it is in."#,
            r#"uma função devolve o novo valor, e o código que a chama o guarda:
  {s} = f({s})
Já um laço (`for`, `while`) muda os nomes do código em que está."#,
        ),
        // crates/rythme-vm/src/check/indent.rs
        ("this line is not in the `else`", "esta linha não está dentro do `else`"),
        ("runs in every case, after the `if`", "é executada em todos os casos, depois do `if`"),
        ("this `if` has no `end`", "este `if` não tem `end`"),
        ("to put it in the `else`, add `end` after the last line of the `if`; otherwise, align it with the `if`", "para colocá-la no `else`, adicione `end` depois da última linha do `if`; senão, alinhe-a com o `if`"),
        // crates/rythme-vm/src/check/lost.rs
        ("to read a path that may be missing, write `dig({root} [{path}])`: it gives `Some(value)` or `None`", "para ler um caminho que pode faltar, escreva `dig({root} [{path}])`: isso dá `Some(valor)` ou `None`"),
        ("`main` is never called", "`main` nunca é chamada"),
        (
            r#"a program runs its lines from top to bottom, and does not call `main` by itself: add a last line
  {call}"#,
            r#"um programa executa as suas linhas de cima para baixo, e não chama `main` sozinho: adicione uma última linha
  {call}"#,
        ),
        ("if `{s}` fails, nothing says so", "se `{s}` falhar, nada avisa"),
        ("this may give an `Err(...)`, which is lost", "isto pode dar um `Err(...)`, que se perde"),
        ("the error may come from here", "o erro pode vir daqui"),
        (
            r#"to stop the program with the reason, make the last line of `{s}` an `Ok(...)` (`Ok(())` if it has nothing to give), then write:
  unwrap({call})"#,
            r#"para parar o programa dizendo o motivo, faça da última linha de `{s}` um `Ok(...)` (`Ok(())` se ela não tiver nada para dar), depois escreva:
  unwrap({call})"#,
        ),
        (
            r#"to stop the program with the reason, write:
  unwrap({call})
To go on, handle both cases with `match`; to ignore an error on purpose: `_ = {call}`"#,
            r#"para parar o programa dizendo o motivo, escreva:
  unwrap({call})
Para continuar, trate os dois casos com `match`; para ignorar um erro de propósito: `_ = {call}`"#,
        ),
        ("the task of `{s}` is never awaited", "ninguém espera a tarefa de `{s}`"),
        ("stopped if the program ends first, and its error is lost", "ela é parada se o programa terminar antes, e o erro dela se perde"),
        (
            r#"to wait until it is done, write:
  {call}
To leave it alone on purpose: `_ = ...`"#,
            r#"para esperar que ela termine, escreva:
  {call}
Para deixá-la sozinha de propósito: `_ = ...`"#,
        ),
        ("`{s}` is a function: to call it, write `{call}`", "`{s}` é uma função: para chamá-la, escreva `{call}`"),
        ("this line does nothing", "esta linha não faz nada"),
        (
            r#"a function cannot change a `{s}` defined outside of it: make the new value the last line of `{f}`, and keep it where you call it:
  {s} = {call}"#,
            r#"uma função não pode mudar o `{s}` de fora: faça do novo valor a última linha de `{f}`, e guarde-o onde você a chama:
  {s} = {call}"#,
        ),
        ("this `{s}` is a new name of the function, and nothing uses it", "este `{s}` é um nome novo, só da função, e nada o usa"),
        ("this `{s}` stays as it is", "este `{s}` continua como está"),
        ("the new value of `{s}` is lost when the function ends", "o novo valor de `{s}` se perde no fim da função"),
        (
            r#"to give it back, add a last line to the function, just before its `end`:
  {s}"#,
            r#"para devolvê-lo, adicione uma última linha à função, logo antes do `end` dela:
  {s}"#,
        ),
        ("`{s}` never gives `{wrap}(...)`", "`{s}` nunca dá `{wrap}(...)`"),
        ("this gives the value alone: {ty}", "isto dá só um valor do tipo {ty}"),
        ("`{wrap}(...)` is expected here", "aqui se espera `{wrap}(...)`"),
        (
            r#"a function that uses `?` gives its own value in `{wrap}(...)`:
  {wrap}({last})"#,
            r#"uma função que usa `?` dá o seu próprio valor dentro de `{wrap}(...)`:
  {wrap}({last})"#,
        ),
        ("this `return` leaves only this `fn`, and `each` ignores its value", "este `return` só sai desta `fn`, e `each` ignora o valor dele"),
        ("in a loop, `return` leaves the whole function: `for {name} in {list} do ... end`", "em um laço, `return` sai da função inteira: `for {name} in {list} do ... end`"),
        ("to go on to the next element, write `return` alone", "para passar ao elemento seguinte, escreva `return` sozinho"),
        ("`{a}..{b}` is empty: this loop never runs", "`{a}..{b}` está vazio: este laço nunca roda"),
        ("{a} is more than {b}", "{a} é maior que {b}"),
        ("to count down, write `for {name} in reverse({b}..{a}) do`", "para contar de trás para a frente, escreva `for {name} in reverse({b}..{a}) do`"),
        ("in a text, `{{{n}}}` inserts the value {n}", "em um texto, `{{{n}}}` insere o valor {n}"),
        ("the regex gets `{n}`", "a regex recebe `{n}`"),
        ("to repeat {n} times in a regex, write `\\{{{n}\\}}`", "para repetir {n} vezes em uma regex, escreva `\\{{{n}\\}}`"),
        // crates/rythme-vm/src/check/needs.rs
        ("from how `{name}` uses `{p}`, it must be of type {kinds}", "pelo jeito como `{name}` usa `{p}`, ele deve ser do tipo {kinds}"),
        ("`{name}` stops with this error, every time", "`{name}` para com este erro, todas as vezes"),
        ("here", "aqui"),
        ("in `{name}`: {label}", "em `{name}`: {label}"),
        ("`{name}` always fails with {}", "`{name}` sempre falha com {}"),
        ("fails every time", "falha todas as vezes"),
        ("defined here", "definido aqui"),
        ("from how `{name}` uses `{p}`, it needs: `{sig}`", "pelo jeito como `{name}` usa `{p}`, ele precisa de: `{sig}`"),
        // crates/rythme-vm/src/check/spaces.rs
        ("`{s} ({arg})` is two values here", "`{s} ({arg})` são dois valores aqui"),
        ("`{s}` is not called", "`{s}` não é chamada"),
        ("to call `{s}`, write `{s}({arg})`, without a space", "para chamar `{s}`, escreva `{s}({arg})`, sem espaço"),
        ("to subtract, write `{one}`", "para subtrair, escreva `{one}`"),
        ("for an index, write `{one}`", "para um índice, escreva `{one}`"),
        ("for a call, write `{one}`", "para uma chamada, escreva `{one}`"),
        ("for a range, write `{one}`", "para um intervalo, escreva `{one}`"),
        ("`{shown}` is two values here", "`{shown}` são dois valores aqui"),
        ("a space before `{two}` separates them", "um espaço antes de `{two}` os separa"),
        ("{one}; to keep two values, separate them with a comma, like the others", "{one}; para manter dois valores, separe-os com uma vírgula, como os outros"),
        ("this `-` subtracts", "este `-` subtrai"),
        ("written like a negative number", "escrito como um número negativo"),
        ("write a space after `-` too: `{one}`; for two values, put them in a list: `[{two}]`", "escreva também um espaço depois de `-`: `{one}`; para dois valores, coloque-os em uma lista: `[{two}]`"),
        ("Add a space after `-`", "Adicionar um espaço depois de `-`"),
        ("this `[` takes an element of the value before it", "este `[` pega um elemento do valor antes dele"),
        ("an index, written like a new list", "um índice, escrito como uma nova lista"),
        ("write the index without a space: `{one}`", "escreva o índice sem espaço: `{one}`"),
        ("Remove the space", "Remover o espaço"),
        ("this `(` calls `{name}`", "este `(` chama `{name}`"),
        ("a call, written like a new value", "uma chamada, escrita como um novo valor"),
        ("write the call without a space: `{name}(...)`", "escreva a chamada sem espaço: `{name}(...)`"),
        ("`{shown}` gives two arguments: a space before `-`, `[` or `(` starts a new value; for one, write `{one}`", "`{shown}` dá dois argumentos: um espaço antes de `-`, `[` ou `(` começa um novo valor; para um só, escreva `{one}`"),
        ("in a list, a record or the arguments of a call, a space before `-x`, `[` or `(` starts a new value: `[1 -2]` is two numbers, `[x - 1]` one", "em uma lista, um registro ou os argumentos de uma chamada, um espaço antes de `-x`, `[` ou `(` começa um novo valor: `[1 -2]` são dois números, `[x - 1]` um só"),
        // crates/rythme-syntax/src/parser.rs
        ("to call `{f}`, write `{f}(...)` without a space: in a list or the arguments of a call, a space before `(` starts a new value", "para chamar `{f}`, escreva `{f}(...)` sem espaço: em uma lista ou nos argumentos de uma chamada, um espaço antes de `(` começa um novo valor"),
        // crates/rythme-vm/src/check.rs
        ("to change `{s}`, write `{s} {sign} {value}`", "para mudar `{s}`, escreva `{s} {sign} {value}`"),
        ("the `+` comes first here and gives a text: put the calculation between parentheses, `{a} + ({b} - {r})`", "aqui o `+` vem primeiro e dá um texto: coloque o cálculo entre parênteses, `{a} + ({b} - {r})`"),
        ("`{builtin}` wants a function: `fn({param}) = {body}`", "`{builtin}` quer uma função: `fn({param}) = {body}`"),
        ("`{s} [...]` is read as an index, not as a call", "`{s} [...]` é lido como um índice, não como uma chamada"),
        ("to call `{s}`, put its argument in parentheses: `{s}([...])`; for an index, write `{s}[...]` without a space", "para chamar `{s}`, coloque o argumento entre parênteses: `{s}([...])`; para um índice, escreva `{s}[...]` sem espaço"),
        ("`{s} -...` is read as a subtraction, not as a call", "`{s} -...` é lido como uma subtração, não como uma chamada"),
        ("to call `{s}`, put its argument in parentheses: `{s}(-x)`; for a subtraction, write `{s} - x`", "para chamar `{s}`, coloque o argumento entre parênteses: `{s}(-x)`; para uma subtração, escreva `{s} - x`"),
        ("`{s}` is not a value here", "`{s}` não é um valor aqui"),
        ("`{s}` is a function here", "`{s}` é uma função aqui"),
        ("because `{s}` is given a value here", "porque `{s}` recebe um valor aqui"),
        ("a call without parentheses, like `{s} [1 2]` or `{s} -1`, is read so only when the file never gives `{s}` a value", "uma chamada sem parênteses, como `{s} [1 2]` ou `{s} -1`, só é lida assim quando o arquivo nunca dá um valor a `{s}`"),
        ("the type `{name}` is part of Rythme", "o tipo `{name}` faz parte do Rythme"),
        ("give your type another name", "dê outro nome ao seu tipo"),
        ("the type `{}` is already defined", "o tipo `{}` já está definido"),
        ("first defined here", "definido primeiro aqui"),
        ("give it another name", "dê outro nome a ele"),
        ("the field `{f}` appears twice in `{}`", "o campo `{f}` aparece duas vezes em `{}`"),
        ("`{s}` is already the name of the file `{file}`", "`{s}` já é o nome do arquivo `{file}`"),
        ("choose another name here, or give the file another one: `use ... as other_name`", "escolha outro nome aqui, ou dê outro nome ao arquivo: `use ... as other_name`"),
        ("`{s}` is already defined", "`{s}` já está definido"),
        ("defined again here", "definido de novo aqui"),
        ("a constructor belongs to a single type: rename one of them", "um construtor pertence a um único tipo: renomeie um deles"),
        ("choose another name for one of them", "escolha outro nome para um deles"),
        ("to give several definitions to a function (one per case), write them one right after the other", "para dar várias definições a uma função (uma por caso), escreva-as uma logo depois da outra"),
        ("`{s}` hides the built-in function `{s}`", "`{s}` esconde a função embutida `{s}`"),
        ("`{s}` hides the built-in value `{s}`", "`{s}` esconde o valor embutido `{s}`"),
        ("in this file, `{s}` will now mean your definition; choose another name to keep the built-in one", "neste arquivo, `{s}` agora vai significar a sua definição; escolha outro nome para manter a embutida"),
        ("`{s}` is part of Rythme", "`{s}` faz parte do Rythme"),
        ("choose another name", "escolha outro nome"),
        ("the result of `{name}` is lost", "o resultado de `{name}` se perde"),
        ("this value is lost", "este valor se perde"),
        (
            r#"`{sig}` gives a new value, and changes nothing: `{name}` stays as it is.
To change `{name}`, give it the new value:
  {name} = {call}"#,
            r#"`{sig}` dá um valor novo, e não muda nada: `{name}` continua como está.
Para mudar `{name}`, dê a ele o novo valor:
  {name} = {call}"#,
        ),
        (
            r#"`{sig}` gives a new value, and changes nothing.
To keep it, give it a name: `new = {sig}`"#,
            r#"`{sig}` dá um valor novo, e não muda nada.
Para guardá-lo, dê um nome a ele: `new = {sig}`"#,
        ),
        ("this test can never fail", "este teste nunca pode falhar"),
        ("its result, {}, is never compared with what is expected", "o resultado dele, {}, nunca é comparado com o que se espera"),
        (
            r#"a test fails only when it stops with an error, or ends with `false`, `None` or `Err(...)`;
nothing in this one can"#,
            r#"um teste só falha quando para com um erro, ou termina com `false`, `None` ou `Err(...)`;
nada neste aqui pode fazer isso"#,
        ),
        ("compare the result with what you expect: `assert_eq(actual expected)`", "compare o resultado com o que você espera: `assert_eq(actual expected)`"),
        ("remove `{name}` from the pattern, or write `{name}: _{name}` if this is on purpose", "remova `{name}` do padrão, ou escreva `{name}: _{name}` se for de propósito"),
        ("remove it, or name it `_{name}` if this is on purpose", "remova-o, ou chame-o de `_{name}` se for de propósito"),
        ("`{name}` is never used", "`{name}` nunca é usado"),
        ("`{s}` appears twice in this pattern", "`{s}` aparece duas vezes neste padrão"),
        ("first here", "primeiro aqui"),
        ("use two different names, then compare them with `==` in a condition: `[a b] if a == b -> ...`", "use dois nomes diferentes e depois compare-os com `==` em uma condição: `[a b] if a == b -> ...`"),
        ("`{s}` is used before being defined", "`{s}` é usado antes de ser definido"),
        ("used here", "usado aqui"),
        ("defined later, here", "definido depois, aqui"),
        ("move the definition above this line", "mova a definição para cima desta linha"),
        ("`{s}` is the name of the file `{file}`, not a value", "`{s}` é o nome do arquivo `{file}`, não um valor"),
        ("write `{s}.` and the name of one of its definitions, like `{s}.{example}`", "escreva `{s}.` e o nome de uma das definições dele, como `{s}.{example}`"),
        ("`{x}` is private to the file `{file}`", "`{x}` é privado do arquivo `{file}`"),
        ("private", "privado"),
        ("a name starting with `_` can only be used in its own file", "um nome que começa com `_` só pode ser usado no próprio arquivo"),
        ("to use it from other files, rename it without `_` in `{file}`", "para usá-lo em outros arquivos, renomeie-o sem `_` em `{file}`"),
        ("the file `{file}` has no `{x}`", "o arquivo `{file}` não tem `{x}`"),
        ("`{m}.{x}?` is a function of `{file}`, but without `(` right after it, `?` is the operator: call it, `{m}.{x}?(...)`, or give it as `fn(v) = {m}.{x}?(v)`", "`{m}.{x}?` é uma função de `{file}`, mas sem `(` logo depois, `?` é o operador: chame-a, `{m}.{x}?(...)`, ou passe-a como `fn(v) = {m}.{x}?(v)`"),
        ("not in `{file}`", "não está em `{file}`"),
        ("did you mean `{m}.{best}`?", "você quis dizer `{m}.{best}`?"),
        ("`{file}` defines nothing that other files can use", "`{file}` não define nada que outros arquivos possam usar"),
        ("`{file}` gives: {}{more}", "`{file}` oferece: {}{more}"),
        ("`{name}` is private to the file `{file}`", "`{name}` é privado do arquivo `{file}`"),
        ("unknown name `{name}`", "nome desconhecido `{name}`"),
        ("not defined here", "não definido aqui"),
        ("`{name}` is defined in `{file}`: write `{m}.{name}`", "`{name}` está definido em `{file}`: escreva `{m}.{name}`"),
        ("`{name}` is defined in `{file}`: add `use {stem}` at the top of the file, then write `{stem}.{name}`", "`{name}` está definido em `{file}`: adicione `use {stem}` no início do arquivo e depois escreva `{stem}.{name}`"),
        ("not defined", "não definido"),
        ("defined here, further down", "definido aqui, mais abaixo"),
        ("in a block, a function can be used only after it, unless they are written one after the other with nothing between them: move `{name}` up, next to the function that uses it", "em um bloco, uma função só pode ser usada depois dela, a não ser que estejam escritas uma logo após a outra, sem nada entre elas: suba `{name}`, para perto da função que a usa"),
        ("in a block, a name can be used only after the line that defines it: move `{name} = ...` up", "em um bloco, um nome só pode ser usado depois da linha que o define: suba `{name} = ...`"),
        ("did you mean `{best}`?", "você quis dizer `{best}`?"),
        ("to create your own kind of value, define a type: `type Name = {name}(field) | Other`", "para criar o seu próprio tipo de valor, defina um tipo: `type Name = {name}(field) | Other`"),
        ("define it before using it: `{name} = ...` or `fn {name}(...) = ...`", "defina-o antes de usá-lo: `{name} = ...` ou `fn {name}(...) = ...`"),
        ("this definition of `{name}` can never be used", "esta definição de `{name}` nunca pode ser usada"),
        ("this definition already accepts every argument", "esta definição já aceita qualquer argumento"),
        ("definitions are tried in order: put the most general one last", "as definições são testadas em ordem: coloque a mais geral por último"),
        ("this definition already accepts these arguments", "esta definição já aceita esses argumentos"),
        ("definitions are tried in order: remove this one, or change its patterns", "as definições são testadas em ordem: remova esta, ou mude os padrões dela"),
        ("this function receives {}, which never matches this pattern", "esta função recebe {}, que nunca corresponde a este padrão"),
        ("never matches", "nunca corresponde"),
        ("`{name}` does not handle every possible argument", "`{name}` não trata todos os argumentos possíveis"),
        ("not handled: {}", "não tratado: {}"),
        ("add a definition for it, like `fn {name}({}) = ...`", "adicione uma definição para isso, como `fn {name}({}) = ...`"),
        ("the value {} does not match this pattern", "o valor {} não corresponde a este padrão"),
        ("a value of type {} never matches this pattern", "um valor do tipo {} nunca corresponde a este padrão"),
        ("`_` can only be used in patterns", "`_` só pode ser usado em padrões"),
        ("`_` means \"anything, ignored\"; give the value a real name to use it", "`_` significa \"qualquer coisa, ignorada\"; dê um nome de verdade ao valor para usá-lo"),
        ("`return` can only be used inside a function", "`return` só pode ser usado dentro de uma função"),
        ("outside of a function, the code runs to its last line: put what follows in an `if`", "fora de uma função, o código é executado até a última linha: coloque o que vem depois em um `if`"),
        ("`?` can only be used inside a function", "`?` só pode ser usado dentro de uma função"),
        ("outside of a function, handle the value with `match` or `unwrap_or`", "fora de uma função, trate o valor com `match` ou `unwrap_or`"),
        ("`?` needs an Option or a Result, but got {}", "`?` precisa de uma Option ou de um Result, mas recebeu {}"),
        ("`?` takes the value out of `Some(x)` / `Ok(x)`, and returns `None` / `Err(e)` from the current function", "`?` tira o valor de dentro de `Some(x)` / `Ok(x)`, e devolve `None` / `Err(e)` da função atual"),
        ("the field `{k}` appears twice", "o campo `{k}` aparece duas vezes"),
        ("`..` expects {expected} here, but got {}", "`..` espera {expected} aqui, mas recebeu {}"),
        ("this value is not a function", "este valor não é uma função"),
        ("cannot be called", "não pode ser chamado"),
        ("to multiply, write `*` explicitly: `2 * (x + 1)`", "para multiplicar, escreva `*` explicitamente: `2 * (x + 1)`"),
        ("to take one element, use brackets: `x[0]`; between two values, a `,` may be missing", "para pegar um elemento, use colchetes: `x[0]`; entre dois valores, talvez falte uma `,`"),
        ("to read a field, use a dot: `person.name`", "para ler um campo, use um ponto: `person.name`"),
        ("`{s}` is not a function", "`{s}` não é uma função"),
        ("`{s}` is {}", "`{s}` é {}"),
        ("returns {returned}", "devolve {returned}"),
        ("this assertion always fails: {a} and {b} are never equal", "esta asserção sempre falha: {a} e {b} nunca são iguais"),
        (
            r#"one value is inside an Option or a Result: compare it with `Some(...)` or `Ok(...)`,
like `assert_eq(parse_int("3") Ok(3))`"#,
            r#"um dos valores está dentro de uma Option ou de um Result: compare-o com `Some(...)` ou `Ok(...)`,
como `assert_eq(parse_int("3") Ok(3))`"#,
        ),
        ("values of different kinds are never equal: Rythme never converts values to compare them", "valores de tipos diferentes nunca são iguais: o Rythme nunca converte valores para compará-los"),
        ("these are two different types named `{name}`, defined in two files: their values are never equal", "são dois tipos diferentes chamados `{name}`, definidos em dois arquivos: seus valores nunca são iguais"),
        ("a constructor, shown as `<constructor ...>`", "um construtor, mostrado como `<constructor ...>`"),
        ("a function, shown as `<fn ...>`", "uma função, mostrada como `<fn ...>`"),
        ("this shows a function, not a value", "isto mostra uma função, não um valor"),
        ("to show what it gives, call it: `{call}`", "para mostrar o que ela dá, chame-a: `{call}`"),
        ("no definition of `{name}` accepts these arguments: {name}({})", "nenhuma definição de `{name}` aceita estes argumentos: {name}({})"),
        ("called here", "chamado aqui"),
        ("does not match", "não corresponde"),
        ("add a definition that handles this case, for example one that ends with a plain name or `_`", "adicione uma definição que trate este caso, por exemplo uma que termine com um nome simples ou `_`"),
        ("the field `{name}` is not a function", "o campo `{name}` não é uma função"),
        ("`{name}` is {}", "`{name}` é {}"),
        ("to read the field, write it without parentheses: `.{name}`", "para ler o campo, escreva-o sem parênteses: `.{name}`"),
        ("there is no function named `{shown}`", "não existe nenhuma função chamada `{shown}`"),
        ("`value.{shown}(...)` calls `{shown}(value ...)`, or the field `{shown}` of a record", "`value.{shown}(...)` chama `{shown}(value ...)`, ou o campo `{shown}` de um registro"),
        ("`{name}` is a value, not a function", "`{name}` é um valor, não uma função"),
        ("write `{name}` without parentheses", "escreva `{name}` sem parênteses"),
        ("this record has no field `{name}`", "este registro não tem o campo `{name}`"),
        ("unknown field", "campo desconhecido"),
        ("the record is empty: {{}}", "o registro está vazio: {{}}"),
        ("its fields are: {}", "os campos dele são: {}"),
        ("to get an Option instead of an error, use `get(record \"{name}\")`", "para receber uma Option em vez de um erro, use `get(record \"{name}\")`"),
        ("{} has no fields", "{} não tem campos"),
        ("no field `{name}` here", "nenhum campo `{name}` aqui"),
        ("did you mean `.{best}`? (`value.{best}` calls `{best}(value)`)", "você quis dizer `.{best}`? (`value.{best}` chama `{best}(value)`)"),
        ("did you mean `.{best}`? (a field of this record)", "você quis dizer `.{best}`? (um campo deste registro)"),
        ("`{c}` has no field `{name}`", "`{c}` não tem o campo `{name}`"),
        ("no variant of `{tn}` has a field `{name}`", "nenhuma variante de `{tn}` tem o campo `{name}`"),
        ("`{c}` has no fields", "`{c}` não tem campos"),
        ("the fields of `{c}` are: {}", "os campos de `{c}` são: {}"),
        ("the variants of `{tn}` have no fields", "as variantes de `{tn}` não têm campos"),
        ("their fields are: {}", "os campos delas são: {}"),
        ("a value of type `{tn}` may be another variant: use `match` to handle each case", "um valor do tipo `{tn}` pode ser outra variante: use `match` para tratar cada caso"),
        ("cannot use `[...]` on {}", "não é possível usar `[...]` em {}"),
        ("`[...]` works on lists, texts, records and dicts", "`[...]` funciona com listas, textos, registros e dicionários"),
        ("an index must be a whole number (Int), but got {}", "um índice deve ser um número inteiro (Int), mas recebeu {}"),
        ("the name of a field must be a text, but got {}", "o nome de um campo deve ser um texto, mas recebeu {}"),
        ("read a field with `record[\"name\"]` or `record.name`", "leia um campo com `record[\"name\"]` ou `record.name`"),
        ("this record has no field `{k}`", "este registro não tem o campo `{k}`"),
        ("use `get(record key)` to receive an Option instead", "use `get(record key)` para receber uma Option em vez disso"),
        ("{} and {}", "{} e {}"),
        ("a range needs whole numbers, but got {got}", "um intervalo precisa de números inteiros, mas recebeu {got}"),
        ("example: `1..10` is the list of the numbers from 1 to 10", "exemplo: `1..10` é a lista dos números de 1 a 10"),
        ("cannot use `-` on {}", "não é possível usar `-` com {}"),
        ("a condition must be `true` or `false`, but this is {}", "uma condição deve ser `true` ou `false`, mas isto é {}"),
        ("not a Bool", "não é um Bool"),
        ("compare it explicitly, for example `x != 0` or `x > 0`", "compare explicitamente, por exemplo `x != 0` ou `x > 0`"),
        ("to test if it is empty, use `is_empty(x)` or `not is_empty(x)`", "para testar se está vazio, use `is_empty(x)` ou `not is_empty(x)`"),
        ("use `is_some(x)`, `is_ok(x)`, or `match` to look inside", "use `is_some(x)`, `is_ok(x)` ou `match` para olhar dentro"),
        ("cannot use `{sym}` with {ln} and {rn}", "não é possível usar `{sym}` com {ln} e {rn}"),
        ("cannot use `{sym}` with {ln}", "não é possível usar `{sym}` com {ln}"),
        ("cannot use `{sym}` with {rn}", "não é possível usar `{sym}` com {rn}"),
        ("`{name} -x` subtracts here; to call `{name}`, write `{name}(-x)`", "`{name} -x` subtrai aqui; para chamar `{name}`, escreva `{name}(-x)`"),
        ("to join two sets or two dicts, use `union(a b)`; to take one away from the other, `difference(a b)`", "para juntar dois conjuntos ou dois dicionários, use `union(a b)`; para tirar um do outro, `difference(a b)`"),
        (
            r#"to build a text with a value inside, use braces: "total: {{x}}"
or convert the value first: text(x)"#,
            r#"para montar um texto com um valor dentro, use chaves: "total: {{x}}"
ou converta o valor primeiro: text(x)"#,
        ),
        ("to add one element to a list, use `push(list x)` or `[..list x]`", "para adicionar um elemento a uma lista, use `push(list x)` ou `[..list x]`"),
        ("to repeat a text or a list, use `repeat(x n)`", "para repetir um texto ou uma lista, use `repeat(x n)`"),
        ("convert the text to a number first, with `int(t)` or `float(t)`", "converta o texto em número primeiro, com `int(t)` ou `float(t)`"),
        ("only values of the same kind can be compared", "só valores do mesmo tipo podem ser comparados"),
        ("this comparison is always false: {ln} and {rn} are never equal", "esta comparação é sempre falsa: {ln} e {rn} nunca são iguais"),
        ("this comparison is always true: {ln} and {rn} are never equal", "esta comparação é sempre verdadeira: {ln} e {rn} nunca são iguais"),
        ("to look inside an Option, use `match`, `unwrap_or(x default)` or `is_some(x)`", "para olhar dentro de uma Option, use `match`, `unwrap_or(x default)` ou `is_some(x)`"),
        ("Rythme never converts values to compare them: convert one side first, with `text(x)` or `int(t)`", "o Rythme nunca converte valores para compará-los: converta um dos lados primeiro, com `text(x)` ou `int(t)`"),
        ("this case can never be reached", "este caso nunca pode ser alcançado"),
        ("this case already handles everything", "este caso já trata tudo"),
        ("cases are tried in order: put `_` last", "os casos são testados em ordem: coloque `_` por último"),
        ("this case already handles these values", "este caso já trata esses valores"),
        ("a value goes to the first case that fits: remove this case, or change it", "um valor vai para o primeiro caso que serve: remova este caso, ou mude-o"),
        ("no case of this `match` handles {}", "nenhum caso deste `match` trata {}"),
        ("this value", "este valor"),
        ("add a case for this value, or a last case `_ -> ...` that handles everything else", "adicione um caso para este valor, ou um último caso `_ -> ...` que trate todo o resto"),
        ("this `match` does not handle every case", "este `match` não trata todos os casos"),
        ("add a last case `_ -> ...` for all the other values", "adicione um último caso `_ -> ...` para todos os outros valores"),
        ("add the missing cases, like `{} -> ...`, or a last case `_ -> ...`", "adicione os casos que faltam, como `{} -> ...`, ou um último caso `_ -> ...`"),
        ("unknown constructor `{n}`", "construtor desconhecido `{n}`"),
        ("constructors are defined with `type`: `type Name = {n}(field) | Other`", "os construtores são definidos com `type`: `type Name = {n}(field) | Other`"),
        ("`{name}` has {} field(s), but this pattern gives {}", "`{name}` tem {} campo(s), mas este padrão dá {}"),
        ("write it like `{example}`", "escreva-o como `{example}`"),
        ("this range never matches", "este intervalo nunca corresponde"),
        ("no number goes from {lo} up to {hi}", "nenhum número vai de {lo} até {hi}"),
        ("a range goes from the smaller number to the larger one: `{hi}..{lo}`", "um intervalo vai do número menor ao maior: `{hi}..{lo}`"),
        ("patterns joined with `|` cannot give names (here `{s}`)", "padrões unidos com `|` não podem dar nomes (aqui `{s}`)"),
        ("write separate cases instead", "escreva casos separados em vez disso"),
        ("handles some of these numbers", "trata alguns destes números"),
        ("together, the cases before it already handle all its numbers: remove it, or change it", "juntos, os casos anteriores já tratam todos os números dele: remova-o, ou mude-o"),
        ("these ranges overlap", "estes intervalos se sobrepõem"),
        ("{both} is also here", "{both} também está aqui"),
        ("{both} goes here, the first that fits", "{both} vai para cá, o primeiro que serve"),
        ("both ends of a range are included: make the ranges follow each other without overlapping, like `0..9` then `10..19`", "as duas pontas de um intervalo estão incluídas: faça os intervalos se seguirem sem se sobrepor, como `0..9` e depois `10..19`"),
        ("use `match` to handle the different possible shapes of a value", "use `match` para tratar as diferentes formas possíveis de um valor"),
        ("a value of type {}", "um valor do tipo {}"),
        ("this line computes a value but does nothing with it", "esta linha calcula um valor mas não faz nada com ele"),
        (
            r#"a line that starts with `-` is a new statement. To continue the line above,
end that line with `-` instead:
  total = price -
    discount"#,
            r#"uma linha que começa com `-` é uma nova instrução. Para continuar a linha de cima,
termine aquela linha com `-` em vez disso:
  total = price -
    discount"#,
        ),
        (
            r#"to keep the value, give it a name: `result = ...`; to show it: `print(...)`.
Alone on its line, `x + 1` computes a result that nothing keeps."#,
            r#"para guardar o valor, dê um nome a ele: `result = ...`; para mostrá-lo: `print(...)`.
Sozinho na sua linha, `x + 1` calcula um resultado que nada guarda."#,
        ),
        ("this is a task, the call of an `async fn`: write `await` before it to use its result, like `await total(x) + 1`", "isto é uma tarefa, a chamada de uma `async fn`: escreva `await` antes dela para usar o seu resultado, como `await total(x) + 1`"),
        ("this `if` has no `else`", "este `if` não tem `else`"),
        ("this value is only given in one case", "este valor só é dado em um dos casos"),
        ("in this `if`", "neste `if`"),
        (
            r#"to give a value, `if` needs both cases:
  if age >= 18 then "adult" else "minor""#,
            r#"para dar um valor, `if` precisa dos dois casos:
  if age >= 18 then "adulto" else "menor""#,
        ),
        ("add `use {s}` at the top of the file: `{x}` is defined in `{file}`, in this folder", "adicione `use {s}` no início do arquivo: `{x}` está definido em `{file}`, nesta pasta"),
        ("a name of this loop only", "um nome só deste laço"),
        (
            r#"to keep the last `{name}`, give another name a first value before the loop, like `last_{name} = {first}`,
then write `last_{name} = {name}` in the loop"#,
            r#"para guardar o último `{name}`, dê um primeiro valor a outro nome antes do laço, como `ultimo_{name} = {first}`,
depois escreva `ultimo_{name} = {name}` dentro do laço"#,
        ),
        (
            r#"after the block, `{s}` is the built-in function again. To keep a value, give another name a first value before the block, like
  my_{s} = ..."#,
            r#"depois do bloco, `{s}` volta a ser a função embutida. Para guardar um valor, dê um primeiro valor a outro nome antes do bloco, como
  meu_{s} = ..."#,
        ),
        (
            r#"`{s}` is a built-in function: first give a value to a name of your own, like
  my_{s} = {first}"#,
            r#"`{s}` é uma função embutida: antes, dê um primeiro valor a um nome seu, como
  meu_{s} = {first}"#,
        ),
        ("here, it gets a value of type {}", "isto lhe dá um valor do tipo {}"),
        ("{low}_value", "valor_{low}"),
        ("`{shown}` cannot name a value: it starts with a capital letter", "`{shown}` não pode ser o nome de um valor: começa com letra maiúscula"),
        ("a capital letter", "uma letra maiúscula"),
        ("a name for a value starts with a small letter: `{low} = {value}` (capitals are for types and their cases)", "o nome de um valor começa com letra minúscula: `{low} = {value}` (as maiúsculas são para os tipos e os seus casos)"),
        ("did you mean `{best}`? (capital and small letters are different)", "você quis dizer `{best}`? (letras maiúsculas e minúsculas são diferentes)"),
        ("if it is a text, write it between quotes: `\"{name}\"`", "se for um texto, escreva-o entre aspas: `\"{name}\"`"),
        // crates/rythme-base/src/diagnostic.rs
        ("error", "erro"),
        ("warning", "aviso"),
        ("help", "ajuda"),
        ("note", "nota"),
        ("call trace (most recent first):", "chamadas em andamento (a mais recente primeiro):"),
        ("an anonymous function", "uma função anônima"),
        ("in", "em"),
        ("called at", "chamada em"),
        ("and {} more calls", "e mais {} chamadas"),
        ("more about this error: `rythme explain {}`", "mais sobre este erro: `rythme explain {}`"),
        // src/doc.rs
        ("`{a}` needs a file name, like `rythme doc geometry.ry --out geometry.html`", "`{a}` precisa de um nome de arquivo, como `rythme doc geometria.ry --out geometria.html`"),
        ("unknown option `{o}` for `rythme doc`", "opção desconhecida `{o}` para `rythme doc`"),
        (
            r#"
did you mean `{best}`?"#,
            r#"
você quis dizer `{best}`?"#,
        ),
        (
            r#"
see `rythme help doc`"#,
            r#"
veja `rythme help doc`"#,
        ),
        (
            r#"which files? Example: rythme doc geometry.ry
  a folder documents all its .ry files: rythme doc .
  --html writes one HTML page instead of Markdown
  --out FILE writes to a file (a name ending with .html gives HTML)
see `rythme help doc`"#,
            r#"quais arquivos? Exemplo: rythme doc geometria.ry
  uma pasta documenta todos os seus arquivos .ry: rythme doc .
  --html escreve uma página HTML em vez de Markdown
  --out ARQUIVO escreve em um arquivo (um nome terminado em .html dá HTML)
veja `rythme help doc`"#,
        ),
        ("no .ry file in `{target}`", "nenhum arquivo .ry em `{target}`"),
        ("Documentation of {one}", "Documentação de {one}"),
        ("Documentation", "Documentação"),
        ("written: {file}", "escrito: {file}"),
        ("cannot write the file `{file}`: {e}", "não é possível escrever o arquivo `{file}`: {e}"),
        ("Types", "Tipos"),
        ("Functions", "Funções"),
        ("Values", "Valores"),
        ("Tests", "Testes"),
        ("Uses", "Usa"),
        ("Contents", "Conteúdo"),
        ("Built-in functions mentioned", "Funções embutidas mencionadas"),
        ("Example", "Exemplo"),
        ("Nothing public to document.", "Nada público para documentar."),
        ("Documentation written by `rythme doc`", "Documentação escrita por `rythme doc`"),
        ("Example:", "Exemplo:"),
        (" as {open}{n}{close}", " com o nome {open}{n}{close}"),
        (": ", ": "),
        // src/driver.rs
        ("`{shown}` is a folder, not a file", "`{shown}` é uma pasta, não um arquivo"),
        ("give a file inside it, like {}", "indique um arquivo dentro dela, como {}"),
        ("file `{shown}` not found", "arquivo `{shown}` não encontrado"),
        ("no permission to read the file `{shown}`", "sem permissão para ler o arquivo `{shown}`"),
        ("cannot read the file `{shown}`: {e}", "não é possível ler o arquivo `{shown}`: {e}"),
        ("the file `{shown}` is not text in the UTF-8 encoding (unexpected byte on line {line})", "o arquivo `{shown}` não é texto na codificação UTF-8 (byte inesperado na linha {line})"),
        ("it looks like it was saved in UTF-16", "parece que ele foi salvo em UTF-16"),
        ("save it again with the UTF-8 encoding (most editors have it in \"Save as\" or in the status bar)", "salve-o de novo com a codificação UTF-8 (a maioria dos editores tem isso em \"Salvar como\" ou na barra de status)"),
        ("(`{name}` now has {n} definitions, tried in order; :reset to start again)", "(`{name}` agora tem {n} definições, testadas em ordem; :reset para recomeçar)"),
        ("file `{p}` not found", "arquivo `{p}` não encontrado"),
        ("looked for: {}", "procurado: {}"),
        ("the Rythme files there are: {}{more}", "os arquivos do Rythme lá são: {}{more}"),
        ("the path is relative to the folder of the file that contains `use`", "o caminho é relativo à pasta do arquivo que contém `use`"),
        ("`{p}` uses itself", "`{p}` usa a si mesmo"),
        ("`{last}` and `{first}` use each other", "`{last}` e `{first}` usam um ao outro"),
        ("the circle: {}", "o círculo: {}"),
        ("files cannot use each other: move what both need into a third file, used by both", "os arquivos não podem usar um ao outro: mova o que os dois precisam para um terceiro arquivo, usado pelos dois"),
        ("the name `{n}` is given to two files: `{first}` and `{second}`", "o nome `{n}` é dado a dois arquivos: `{first}` e `{second}`"),
        ("give this one another name: `use ... as other_name`", "dê outro nome a este: `use ... as other_name`"),
        ("`{s}` is defined by two used files: `{first}` and `{second}`", "`{s}` é definido por dois arquivos usados: `{first}` e `{second}`"),
        ("use the files with their names, without quotes, and write which one you mean: `use geometry`, then `geometry.{s}`", "use os arquivos pelos nomes, sem aspas, e escreva qual você quer: `use geometry`, depois `geometry.{s}`"),
        ("(read again after a change: {files})", "(lido de novo depois de uma mudança: {files})"),
        ("(the old version is kept: {files})", "(a versão anterior foi mantida: {files})"),
        ("this file is elsewhere: write `{right}`", "este arquivo está em outro lugar: escreva `{right}`"),
        // src/exercise.rs
        ("which exercise? Example: rythme exercise start 1   (`rythme exercise list` shows them all)", "qual exercício? Exemplo: rythme exercise start 1   (`rythme exercise list` mostra todos)"),
        ("which file? Example: rythme exercise check 01-values.ry", "qual arquivo? Exemplo: rythme exercise check 01-valores.ry"),
        ("unknown action `{other}` for `rythme exercise`", "ação desconhecida `{other}` para `rythme exercise`"),
        (
            r#"
did you mean `rythme exercise {best}`?"#,
            r#"
você quis dizer `rythme exercise {best}`?"#,
        ),
        (
            r#"
the actions are: list, start NAME, check FILE (see `rythme help exercises`)"#,
            r#"
as ações são: list, start NOME, check ARQUIVO (veja `rythme help exercises`)"#,
        ),
        ("{} exercises for a first course, from the first values to tests, from ★☆☆ (easy) to ★★★.", "{} exercícios para um primeiro curso, dos primeiros valores até os testes, de ★☆☆ (fácil) a ★★★."),
        (
            r#"Start one:       rythme exercise start 1
Check your work: rythme exercise check {}.ry"#,
            r#"Comece um:              rythme exercise start 1
Verifique seu trabalho: rythme exercise check {}.ry"#,
        ),
        ("there is no exercise `{name}`", "não existe o exercício `{name}`"),
        (
            r#"
the exercises are numbered from 1 to {}: `rythme exercise list` shows them"#,
            r#"
os exercícios são numerados de 1 a {}: `rythme exercise list` mostra todos"#,
        ),
        ("`{file}` already exists here: open it to continue, or rename it to start again", "`{file}` já existe aqui: abra-o para continuar, ou renomeie-o para recomeçar"),
        ("cannot write `{file}`: {error}", "não é possível escrever `{file}`: {error}"),
        (
            r#"Created {file}: exercise {} · {title}  {level}

Open it, read the statement and the hints at the top, and replace each
`fail("to do")` with your code. Then check your work:

  rythme exercise check {file}"#,
            r#"Criado {file}: exercício {} · {title}  {level}

Abra-o, leia o enunciado e as dicas no topo, e substitua cada
`fail("a fazer")` pelo seu código. Depois verifique seu trabalho:

  rythme exercise check {file}"#,
        ),
        ("file `{name}` not found", "arquivo `{name}` não encontrado"),
        (
            r#"
to start this exercise: rythme exercise start {}"#,
            r#"
para começar este exercício: rythme exercise start {}"#,
        ),
        (
            r#"✗ The file has errors, so its tests could not run.
  Fix the first error above, then check again."#,
            r#"✗ O arquivo tem erros, então os testes dele não puderam rodar.
  Corrija o primeiro erro acima e verifique de novo."#,
        ),
        ("✗ This file has no tests. An exercise comes with its tests: is it the right file?", "✗ Este arquivo não tem testes. Um exercício vem com os seus testes: é o arquivo certo?"),
        ("✓ Well done: all {total} tests pass!", "✓ Muito bem: todos os {total} testes passam!"),
        (
            r#"  Next exercise: {title}  {level}
    rythme exercise start {}"#,
            r#"  Próximo exercício: {title}  {level}
    rythme exercise start {}"#,
        ),
        ("  That was the last exercise: you have finished them all. Congratulations!", "  Esse foi o último exercício: você terminou todos. Parabéns!"),
        ("✗ All {total} tests pass, but...", "✗ Todos os {total} testes passam, mas..."),
        ("✗ {passed} of {total} tests pass. Keep going!", "✗ {passed} de {total} testes passam. Continue assim!"),
        (
            r#"  - The tests of the exercise were changed: the exercise is solved when its own tests
    pass. `rythme exercise start {number}` gives a fresh copy (rename your file first)."#,
            r#"  - Os testes do exercício foram alterados: o exercício está resolvido quando os próprios testes
    dele passam. `rythme exercise start {number}` dá uma cópia nova (renomeie seu arquivo antes)."#,
        ),
        ("  - Some functions are still to do: replace each `fail(\"to do\")` with your code.", "  - Algumas funções ainda estão por fazer: substitua cada `fail(\"a fazer\")` pelo seu código."),
        (
            r#"  - Start with the first failure above: compare what you got with what was expected.
  - Stuck? Read the hints at the top of the file, or `rythme help NAME` for a function."#,
            r#"  - Comece pela primeira falha acima: compare o que você obteve com o que era esperado.
  - Travou? Leia as dicas no topo do arquivo, ou `rythme help NOME` para uma função."#,
        ),
        // crates/rythme-syntax/src/format.rs
        ("`{name}` could not be formatted safely, so it was left as it is", "`{name}` não pôde ser formatado com segurança, então foi deixado como está"),
        ("this is a bug in Rythme, not in your program: please report it, with the file, at https://github.com/maxlestage/Rythme/issues", "isso é um bug do Rythme, não do seu programa: por favor, informe o problema, com o arquivo, em https://github.com/maxlestage/Rythme/issues"),
        ("unknown option `{o}` for `rythme fmt`", "opção desconhecida `{o}` para `rythme fmt`"),
        (
            r#"
see `rythme help fmt`"#,
            r#"
veja `rythme help fmt`"#,
        ),
        (
            r#"which files? Example: rythme fmt hello.ry
  a folder formats all its .ry files: rythme fmt .
  - reads the code from the standard input
  --check only checks, for continuous integration
see `rythme help fmt`"#,
            r#"quais arquivos? Exemplo: rythme fmt ola.ry
  uma pasta formata todos os seus arquivos .ry: rythme fmt .
  - lê o código da entrada padrão
  --check só verifica, para a integração contínua
veja `rythme help fmt`"#,
        ),
        ("needs formatting: {shown}", "precisa de formatação: {shown}"),
        ("cannot write the file `{shown}`: {e}", "não é possível escrever o arquivo `{shown}`: {e}"),
        ("formatted: {shown}", "formatado: {shown}"),
        ("needs formatting: <stdin>", "precisa de formatação: <stdin>"),
        ("{changed} file(s) formatted, {unchanged} already formatted", "{changed} arquivo(s) formatado(s), {unchanged} já formatado(s)"),
        ("✓ {unchanged} file(s) already formatted", "✓ {unchanged} arquivo(s) já formatado(s)"),
        ("✗ {changed} file(s) to format, {unchanged} already formatted; `rythme fmt` (without --check) formats them", "✗ {changed} arquivo(s) para formatar, {unchanged} já formatado(s); `rythme fmt` (sem --check) formata todos"),
        ("✗ {errors} file(s) left as they are because of errors", "✗ {errors} arquivo(s) deixado(s) como estão por causa de erros"),
        ("file or folder `{shown}` not found", "arquivo ou pasta `{shown}` não encontrado"),
        ("did you mean `{}`?", "você quis dizer `{}`?"),
        // crates/rythme-syntax/src/fix.rs
        ("Add `use {stem}`", "Adicionar `use {stem}`"),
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
            r#"Rythme {v} — ajuda

Comandos
  rythme                    modo interativo (testar código linha por linha)
  rythme arquivo.ry         executar um programa
  rythme run --seed 42 f.ry executá-lo com os mesmos sorteios de random toda vez
  rythme check arquivo.ry   encontrar problemas sem executar o programa
  rythme verify ficheiro.ry dizer que promessas estão provadas (rythme help promises)
  rythme fix arquivo.ry     aplicar as correções seguras desses problemas (--dry-run: só mostrá-las)
  rythme test arquivo.ry    executar os testes de um arquivo (ou de uma pasta)
  rythme fmt arquivo.ry     dar ao código o seu layout oficial (--check: só verificar)
  rythme doc arquivo.ry     escrever a documentação dele, em Markdown (--html: uma página web)
  rythme steps arquivo.ry   mostrar o cálculo passo a passo (fib(3) → fib(2) + fib(1) → ...)
  rythme debug arquivo.ry   pausar o programa onde quiser e olhar seus valores
  rythme profile file.ry    mostra onde o programa passa o seu tempo
  rythme bench a.ry b.ry    dizer quanto tempo levam os programas e qual é o mais rápido
  rythme exercise           exercícios verificados automaticamente (list, start, check)
  rythme new NOME           criar um projeto (rythme.toml, src/, tests/)
  rythme install            baixar as dependências do projeto
  rythme add NOME           adicionar um pacote do registro ao projeto (rythme search PALAVRAS os encontra)
  rythme learn              visita guiada pela linguagem, passo a passo
  rythme help TEMA          ajuda sobre um tema ou uma função
  rythme explain E003       explicar um código de erro
  rythme help llms          toda a linguagem em um texto, para os assistentes de IA
  rythme -e "código"        executar um trecho de código
  rythme lsp                servidor de linguagem, para editores (VS Code, Neovim...)
  rythme mcp                servidor para os assistentes de IA (Model Context Protocol)
  opção --lang CÓDIGO       idioma das mensagens: en, fr, es, de, pt, zh, it, ja (ou RYTHME_LANG)

Temas (rythme help TEMA)
  start       a linguagem em um minuto
  essentials  as noções e as funções de que a maioria dos programas precisa
  syntax      toda a sintaxe em uma página
  functions   funções, |>, recursão
  lists       listas e suas funções
  text        textos
  records     registros {{name: value}}
  dicts       dicionários e conjuntos: dict(...), set(...)
  types       os seus próprios tipos, e os tipos escritos no código
  promises    o que uma função precisa e dá, verificado: requires, ensures
  match       escolher de acordo com a forma de um valor
  errors      Option, Result e ?
  functional  os laços (for, while), e as funções que os substituem
  tests       escrever e executar testes
  exercises   exercícios para aprender, com os seus testes
  modules     usar vários arquivos
  system      arquivos, pastas, caminhos, opções, entrada, códigos de saída
  projects    projetos e pacotes: rythme new, rythme.toml, rythme install
  packages    o registro de pacotes: rythme search, add, publish, login
  dates       datas e horas: now(), today(), calendário, ISO 8601
  regex       buscar, cortar e substituir com expressões regulares
  csv         as tabelas das planilhas: csv_parse, csv_records, csv_format
  random      o acaso, e os mesmos sorteios de novo com uma semente
  ml          aprendizado de máquina e IA: vetores, estatística, inclinações, gráficos, HTTP
  server      um pequeno servidor web: serve(port handler)
  terminal    cores, o cursor, as teclas uma a uma: menus e jogos
  repl        o modo interativo
  fmt         o layout oficial do código (rythme fmt)
  doc         documentação a partir dos comentários ## (rythme doc)
  steps       o cálculo mostrado passo a passo (rythme steps)
  debug       o depurador: pontos de parada, linha por linha, valores (rythme debug)
  profile     onde um programa passa o seu tempo (rythme profile)
  bench       quanto tempo levam os programas, comparados (rythme bench)
  editors     o Rythme no seu editor (VS Code, Neovim, Helix...)
  python      vindo do Python: o que muda, lado a lado
  ruby        vindo do Ruby: blocos, símbolos, cadeias de métodos
  javascript  vindo do JavaScript: sua biblioteca padrão em Rythme
  rebol       vindo do REBOL: poucas palavras, read e write, probe
  builtins    todas as funções embutidas

Uma função específica: rythme help map
"#,
        ),
        (
            r#"pi
  The number π = 3.141592653589793."#,
            r#"pi
  O número π = 3.141592653589793."#,
        ),
        ("The function:", "A função:"),
        ("No help found for `{name}`.", "Nenhuma ajuda encontrada para `{name}`."),
        (
            r#"
Did you mean `{best}`?"#,
            r#"
Você quis dizer `{best}`?"#,
        ),
        (
            r#"
See the list of topics with `rythme help`."#,
            r#"
Veja a lista de temas com `rythme help`."#,
        ),
        ("keyword", "palavra-chave"),
        (
            r#"  More: rythme help {topic}
"#,
            r#"  Mais: rythme help {topic}
"#,
        ),
        (
            r#"BUILT-IN FUNCTIONS
"#,
            r#"FUNÇÕES EMBUTIDAS
"#,
        ),
        ("the number π", "o número π"),
        ("build an Option or a Result", "criar uma Option ou um Result"),
        (
            r#"
Details and example for one function: rythme help NAME (or help(NAME) in code)
Their names in Ruby, REBOL and JavaScript: rythme help ruby, rythme help rebol, rythme help javascript
"#,
            r#"
Detalhes e exemplo de uma função: rythme help NOME (ou help(NOME) no código)
Seus nomes em Ruby, REBOL e JavaScript: rythme help ruby, rythme help rebol, rythme help javascript
"#,
        ),
        (
            r#"help(x) explains x: a function (help(map)), a topic (help("lists")), or a value (help([1 2])).
Topics: start, syntax, functions, lists, text, records, types, match, errors, functional, tests, modules, builtins."#,
            r#"help(x) explica x: uma função (help(map)), um tema (help("lists")) ou um valor (help([1 2])).
Temas: start, syntax, functions, lists, text, records, types, match, errors, functional, tests, modules, builtins."#,
        ),
        (
            r#"  (no documentation: write `## description` on the line above `fn`)
"#,
            r#"  (sem documentação: escreva `## descrição` na linha acima de `fn`)
"#,
        ),
        ("defined at", "definido em"),
        (
            r#"This is a value of type {ty}: {}
"#,
            r#"Este é um valor do tipo {ty}: {}
"#,
        ),
        (
            r#"Useful functions: {}
"#,
            r#"Funções úteis: {}
"#,
        ),
        (
            r#"Also: {also}
"#,
            r#"Também: {also}
"#,
        ),
        (
            r#"Use `match` to handle each variant of `{}`.
"#,
            r#"Use `match` para tratar cada variante de `{}`.
"#,
        ),
        (
            r#"
`main` is a name like any other: a program runs its lines from top to bottom.
If you write a function `main`, call it on the last line: `main()`"#,
            r#"
`main` é um nome como qualquer outro: um programa executa as suas linhas de cima para baixo.
Se você escrever uma função `main`, chame-a na última linha: `main()`"#,
        ),
        (
            r#"
Functions with this word: {}"#,
            r#"
Funções com esta palavra: {}"#,
        ),
        // crates/rythme-syntax/src/hints.rs
        ("inside a text, a quote is written `\\\"`: `{new}`", "dentro de um texto, as aspas se escrevem `\\\"`: `{new}`"),
        ("to put two texts together, write `+`: `{new}`", "para juntar dois textos, escreva `+`: `{new}`"),
        ("a power is written with `**`: `{base} ** {n}`", "uma potência se escreve com `**`: `{base} ** {n}`"),
        ("a comment starts with `#`: `# {words}`", "um comentário começa com `#`: `# {words}`"),
        ("`//` is the whole division; a comment starts with `#`: `# {words}`", "`//` é a divisão inteira; um comentário começa com `#`: `# {words}`"),
        ("the sign that multiplies is `*`: `{product}`", "o sinal que multiplica é `*`: `{product}`"),
        ("a regex is a text: write `{text}`, and give it to `matches`, `find_all` or `replace_all` (see `rythme help regex`)", "uma regex é um texto: escreva `{text}`, e passe-a para `matches`, `find_all` ou `replace_all` (veja `rythme help regex`)"),
        ("to choose how a value is written in a text, use a function: `{new}`", "para escolher como um valor é escrito em um texto, use uma função: `{new}`"),
        ("`print` puts a space between the values; to put something else, join them first: `print(join([{values}] \"{sep}\"))`", "`print` põe um espaço entre os valores; para pôr outra coisa, junte-os antes: `print(join([{values}] \"{sep}\"))`"),
        ("`print` already goes to the next line: write `print({values})`", "`print` já passa para a linha seguinte: escreva `print({values})`"),
        (
            r#"`print` always goes to the next line: build the whole line first, then print it:
  line = ""
  for i in 1..3 do line += {piece}
  print(line)"#,
            r#"`print` sempre passa para a linha seguinte: monte primeiro a linha inteira, depois mostre-a:
  linha = ""
  for i in 1..3 do linha += {piece}
  print(linha)"#,
        ),
        ("default", "padrao"),
        ("Rythme has no named arguments (`name: value`): give only the values, in order: `{call}`", "o Rythme não tem argumentos nomeados (`nome: valor`): dê só os valores, na ordem: `{call}`"),
        (
            r#"a function cannot change `{target}`: use a loop:
  for {x} in {list} do {target} {sign} {value}"#,
            r#"uma função não pode mudar `{target}`: use um laço:
  for {x} in {list} do {target} {sign} {value}"#,
        ),
        ("write the value again after `{word}`: `{left} {word} {value} {right}`", "escreva o valor de novo depois de `{word}`: `{left} {word} {value} {right}`"),
        ("a function is not written with `{sign}`", "uma função não se escreve com `{sign}`"),
        ("write `{}`", "escreva `{}`"),
        (
            r#"write the function on several lines, up to `end`:
  fn({params})
    ...
  end"#,
            r#"escreva a função em várias linhas, até o `end`:
  fn({params})
    ...
  end"#,
        ),
        ("to count, `update` also takes the value of a new key, here 1: `{dict} = update({dict} {key} 1 fn(n) = n + 1)`", "para contar, `update` também recebe o valor de uma chave nova, aqui 1: `{dict} = update({dict} {key} 1 fn(n) = n + 1)`"),
        ("`fold` takes the start before the function: `.{new}`", "`fold` recebe o valor inicial antes da função: `.{new}`"),
        ("write `.fold(0 {f})`: the value to start from (here `0`) comes before the function", "escreva `.fold(0 {f})`: o valor inicial (aqui `0`) vem antes da função"),
        // crates/rythme-vm/src/interp.rs
        ("record", "record"),
        ("`:{field}` is a symbol, not a text: write `{r}.{field}` or `{r}[\"{field}\"]`, or `get({r} \"{field}\")` to receive an Option", "`:{field}` é um símbolo, não um texto: escreva `{r}.{field}` ou `{r}[\"{field}\"]`, ou `get({r} \"{field}\")` para receber uma Option"),
        ("the dict has the key {shown}, which is not the same key as {key}: write `[{shown}]`", "o dicionário tem a chave {shown}, que não é a mesma chave que {key}: escreva `[{shown}]`"),
        ("this list would be too large (more than {MAX_LIST} elements)", "esta lista ficaria grande demais (mais de {MAX_LIST} elementos)"),
        ("this text would be too large (more than {mb} MB)", "este texto ficaria grande demais (mais de {mb} MB)"),
        ("does it grow in a function that calls itself? Check that the function always reaches a case where it stops", "ele cresce em uma função que chama a si mesma? Verifique se a função sempre chega a um caso em que para"),
        ("no function named `{}`", "nenhuma função chamada `{}`"),
        ("`value.{0}(...)` calls `{0}(value ...)`", "`value.{0}(...)` chama `{0}(value ...)`"),
        ("`{name}` is not defined yet", "`{name}` ainda não está definido"),
        ("the file runs from top to bottom: move this definition above the line that uses it (directly or through a function)", "o arquivo roda de cima para baixo: mova esta definição para cima da linha que a usa (diretamente ou por meio de uma função)"),
        ("`{ctor}` has no field `{name}`", "`{ctor}` não tem o campo `{name}`"),
        ("`{ctor}` has no fields", "`{ctor}` não tem campos"),
        ("the fields of `{ctor}` are: {}", "os campos de `{ctor}` são: {}"),
        ("a value of type `{}` may be another variant: use `match` to handle each case", "um valor do tipo `{}` pode ser outra variante: use `match` para tratar cada caso"),
        ("too many nested calls ({depth} calls in progress)", "chamadas aninhadas demais ({depth} chamadas em andamento)"),
        ("this call goes too deep", "esta chamada vai fundo demais"),
        (
            r#"a recursive function that never stops? Check that it always reaches a base case.
Otherwise, use a loop, which has no limit:
  total = 0
  for x in xs do total += x
or make the recursive call the last thing the function does, with an accumulator:
  fn add([] acc) = acc
  fn add([x ..rest] acc) = add(rest acc + x)"#,
            r#"uma função recursiva que nunca para? Verifique se ela sempre chega a um caso base.
Senão, use um laço, que não tem limite:
  total = 0
  for x in xs do total += x
ou faça da chamada recursiva a última coisa que a função faz, com um acumulador:
  fn add([] acc) = acc
  fn add([x ..rest] acc) = add(rest acc + x)"#,
        ),
        ("`{s}` has no value yet", "`{s}` ainda não tem valor"),
        ("give it a first value before this line, for example:\n  {s} = {first}", "dê a ele um primeiro valor antes desta linha, por exemplo:\n  {s} = {first}"),
        ("a branch of this `if` gives a value to a name, but the value of the `if` is used", "um ramo deste `if` dá um valor a um nome, mas o valor do `if` é usado"),
        ("write a value here", "escreva um valor aqui"),
        ("the value of this `if` is used", "o valor deste `if` é usado"),
        ("give the value of the `if` to the name:\n  x = if ready then 1 else 2\nor write the `if` alone on its line:\n  if ready then x = 1 else x = 2", "dê o valor do `if` ao nome:\n  x = if ready then 1 else 2\nou escreva o `if` sozinho na linha dele:\n  if ready then x = 1 else x = 2"),
        ("`{name}` is a name of another file, which only that file changes: give the new value to a name of this file:\n  {name} = {new}", "`{name}` é um nome de outro arquivo, que só aquele arquivo muda: dê o novo valor a um nome deste arquivo:\n  {name} = {new}"),
        ("on this line, `{s}` is already the new name, which has no value yet", "nesta linha, `{s}` já é o novo nome, que ainda não tem valor"),
        ("choose another name, so that `{s}` keeps its meaning, like\n  my_{s} = ...", "escolha outro nome, para que `{s}` mantenha o significado dele, como\n  meu_{s} = ..."),
        ("`{s}` is a new name of this block, which ends without using it", "`{s}` é um nome novo deste bloco, que termina sem usá-lo"),
        ("a name of this block only", "um nome só deste bloco"),
        ("a name given for the first time in a block is gone after it. To keep it, give it a first value before the block:\n  {s} = ...", "um nome dado pela primeira vez em um bloco desaparece depois dele. Para mantê-lo, dê a ele um primeiro valor antes do bloco:\n  {s} = ..."),
        ("if you meant `{best}`, write that name instead", "se você quis dizer `{best}`, escreva esse nome"),
        ("the result of an `async fn` has too many values inside each other", "o resultado de uma `async fn` tem valores demais uns dentro dos outros"),
        ("in `rythme test` and `rythme steps`, the loops and branches that use `input`, files... do not run: a name may miss the value they give it", "em `rythme test` e `rythme steps`, os laços e os ramos que usam `input`, arquivos... não são executados: pode faltar a um nome o valor que eles dão"),
        ("the program was stopped: this loop goes on for longer than allowed for this run", "o programa foi parado: este laço dura mais do que o permitido para esta execução"),
        ("does something change in the loop, so that it ends? `while` repeats as long as its condition is true", "alguma coisa muda no laço, para que ele termine? `while` repete enquanto a condição dele é verdadeira"),
        ("name of the `for` loop", "nome do laço `for`"),
        ("the program was stopped: it made more calls than allowed for this run", "o programa foi parado: ele fez mais chamadas do que o permitido para esta execução"),
        ("does it call itself, or repeat a `while`, forever? Check that it always reaches an end", "ele chama a si mesmo, ou repete um `while`, para sempre? Verifique se ele sempre chega a um fim"),
        ("{} is not a function", "{} não é uma função"),
        ("`{0}` is a value, not a function: write `{0}` without parentheses", "`{0}` é um valor, não uma função: escreva `{0}` sem parênteses"),
        ("`..` expects {what} here, but got {}", "`..` espera {what} aqui, mas recebeu {}"),
        ("division by zero", "divisão por zero"),
        (
            r#"check the divisor first: `if b == 0 then ... else a / b`,
or return a Result: `if b == 0 then Err("division by zero") else Ok(a / b)`"#,
            r#"verifique o divisor primeiro: `if b == 0 then ... else a / b`,
ou devolva um Result: `if b == 0 then Err("divisão por zero") else Ok(a / b)`"#,
        ),
        ("`0 ** -n` is `1 / 0 ** n`", "`0 ** -n` é `1 / 0 ** n`"),
        ("{min} argument{s}", "{min} argumento{s}"),
        ("at least {min} argument{s}", "pelo menos {min} argumento{s}"),
        ("{min} to {max} arguments", "de {min} a {max} argumentos"),
        ("{got} {verb}", "{got}"),
        ("`{name}` takes {expected}, but {given}", "`{name}` espera {expected}, mas recebeu {given}"),
        ("{got} argument(s) here", "{got} argumento(s) aqui"),
        ("usage: `{sig}`", "uso: `{sig}`"),
        ("cannot use `{sym}` with {lt} and {rt}", "não é possível usar `{sym}` com {lt} e {rt}"),
        ("`nan` (not a number) cannot be compared", "`nan` (não é um número) não pode ser comparado"),
        ("a negative number ({}) to a fractional power ({}) has no value among real numbers", "um número negativo ({}) elevado a uma potência fracionária ({}) não tem valor entre os números reais"),
        ("use `abs(x) ** p` for the power of its absolute value", "use `abs(x) ** p` para a potência do valor absoluto"),
        ("this range is too large ({} elements)", "este intervalo é grande demais ({} elementos)"),
        ("ranges are lists: keep them under {MAX_RANGE} elements", "os intervalos são listas: mantenha-os abaixo de {MAX_RANGE} elementos"),
        ("a range needs whole numbers, but got {} and {}", "um intervalo precisa de números inteiros, mas recebeu {} e {}"),
        ("index {n} is out of range: {what}", "o índice {n} está fora do intervalo: {what}"),
        ("valid indices go from 0 to {} (or -1 for the last element)", "os índices válidos vão de 0 a {} (ou -1 para o último elemento)"),
        ("to get an Option instead of an error, use `get(x {n})`", "para receber uma Option em vez de um erro, use `get(x {n})`"),
        ("the text is empty", "o texto está vazio"),
        ("the text has {len} character(s)", "o texto tem {len} caractere(s)"),
        ("the list has {} element(s)", "a lista tem {} elemento(s)"),
        ("this dict has no key {}", "este dicionário não tem a chave {}"),
        ("use `get(dict key)` to receive an Option instead, or `contains(dict key)` to check first", "use `get(dict key)` para receber uma Option em vez disso, ou `contains(dict key)` para verificar antes"),
        ("to add an element to a list: `{name} = push({name} {x})`", "para adicionar um elemento a uma lista: `{name} = push({name} {x})`"),
        // crates/rythme-vm/src/kinds.rs
        ("write the whole comparison again: `{new}`", "escreva de novo a comparação inteira: `{new}`"),
        ("a Result is `Ok(value)` or `Err(why)`: `unwrap_or({x} {or})` takes the value, or `{or}` after a failure (`match` handles both cases)", "um Result é `Ok(valor)` ou `Err(motivo)`: `unwrap_or({x} {or})` pega o valor, ou `{or}` depois de uma falha (`match` trata os dois casos)"),
        ("an Option is `Some(value)` or `None`: `unwrap_or({x} {or})` takes the value, or `{or}` if there is none (`match` handles both cases)", "uma Option é `Some(valor)` ou `None`: `unwrap_or({x} {or})` pega o valor, ou `{or}` se não houver nenhum (`match` trata os dois casos)"),
        (
            r#"a Result is `Ok(text)` or `Err(why)`; for each line of the text (no line after a failure):
  for line in lines(unwrap_or({x} "")) do ... end"#,
            r#"um Result é `Ok(texto)` ou `Err(motivo)`; para cada linha do texto (nenhuma linha depois de uma falha):
  for linha in lines(unwrap_or({x} "")) do ... end"#,
        ),
        ("`{xs}[{i}]` gives the element itself (an error if there is none)", "`{xs}[{i}]` dá o próprio elemento (um erro se não houver nenhum)"),
        ("between two dates, use `{f}`: `{f}({b} {a})`", "entre duas datas, use `{f}`: `{f}({b} {a})`"),
        ("to compare two dates: `{f}({b} {a}) {sym} 0`", "para comparar duas datas: `{f}({b} {a}) {sym} 0`"),
        ("`/` always gives a Float: `{text}` divides in whole numbers", "`/` sempre dá um Float: `{text}` divide em números inteiros"),
        ("`/` always gives a Float: for a whole number, divide with `//`, like `(a + b) // 2`, or cut the decimals: `int({x})`", "`/` sempre dá um Float: para um número inteiro, divida com `//`, como `(a + b) // 2`, ou corte as casas decimais: `int({x})`"),
        ("if `{i}` comes from a range: it includes its end, so write `0..len({xs}) - 1`", "se `{i}` vem de um intervalo: ele inclui o seu fim, então escreva `0..len({xs}) - 1`"),
        ("write the whole comparison again: `{whole} {word} {a} {cmp} {r}`", "escreva de novo a comparação inteira: `{whole} {word} {a} {cmp} {r}`"),
        ("a value of type `{ty}` is not a record: build it again, with its constructor: `{call}`", "um valor do tipo `{ty}` não é um registro: crie-o de novo, com o seu construtor: `{call}`"),
        ("a date is a record, without an order: give a text instead, with `format_date(date)`", "uma data é um registro, e não tem ordem: dê um texto em vez dela, com `format_date(date)`"),
        ("for dates: `{key}(list format_date)`", "para datas: `{key}(lista format_date)`"),
        ("records have no order: choose a field, like `{key}(list fn(x) = x.{field})`", "os registros não têm ordem: escolha um campo, como `{key}(lista fn(x) = x.{field})`"),
        ("dict", "dicionario"),
        ("key", "chave"),
        ("with a default value: `unwrap_or(get({d} {key}) {or})`", "com um valor padrão: `unwrap_or(get({d} {key}) {or})`"),
        ("to choose what to sort by, give a function of one element: `{by}({xs} fn({param}) = {key})`", "para escolher por qual critério ordenar, dê uma função de um elemento: `{by}({xs} fn({param}) = {key})`"),
        ("for keys that are data, use a dict: start with `dict()`, not `{{}}` (an empty record), or write `for key value in dict(record) do`", "para chaves que são dados, use um dicionário: comece com `dict()`, não com `{{}}` (um registro vazio), ou escreva `for chave valor in dict(registro) do`"),
        (r#"decimal numbers are written with a point: `{point}`; to accept a comma too: `{f}(replace(t "," "."))`"#, r#"os números decimais se escrevem com ponto: `{point}`; para aceitar também a vírgula: `{f}(replace(t "," "."))`"#),
        // src/learn.rs
        ("Show something", "Mostrar algo"),
        ("`print` shows a value. A text goes between quotes.", "`print` mostra um valor. Um texto fica entre aspas."),
        ("show your first name", "mostre seu primeiro nome"),
        ("Calculate", "Calcular"),
        ("The signs are `+`, `-`, `*` (times) and `/` (divided by).", "Os sinais são `+`, `-`, `*` (vezes) e `/` (dividido por)."),
        ("show 12 times 12", "mostre 12 vezes 12"),
        ("Give a name", "Dar um nome"),
        ("`=` gives a name to a value. The name is then used in its place.", "`=` dá um nome a um valor. Depois, o nome é usado no lugar dele."),
        ("show 3 times `price`", "mostre 3 vezes `preco`"),
        ("Change a value", "Mudar um valor"),
        ("`=` again gives the name a new value. `+=` adds to it, `-=` takes away from it.", "`=` de novo dá ao nome um novo valor. `+=` soma a ele, `-=` tira dele."),
        ("take 1 away from `lives`, then show it", "tire 1 de `vidas`, depois mostre-o"),
        ("Join texts", "Juntar textos"),
        ("`+` joins a text with another text or a number. Inside a text, braces insert a value.", "`+` junta um texto com outro texto ou com um número. Dentro de um texto, as chaves inserem um valor."),
        ("with `name`, show `Hello Ada!`", "com `nome`, mostre `Olá, Ada!`"),
        ("Choose", "Escolher"),
        ("`if` does something only when a condition is true, and `else` says what to do otherwise. On several lines, close it with `end`.", "`if` faz algo só quando uma condição é verdadeira, e `else` diz o que fazer caso contrário. Em várias linhas, feche-o com `end`."),
        ("show `big` if `n` is greater than 5, and `small` otherwise", "mostre `grande` se `n` for maior que 5, e `pequeno` caso contrário"),
        ("Make a list", "Fazer uma lista"),
        ("A list goes between brackets, with spaces between its values. After a value, a dot gives it to a function.", "Uma lista fica entre colchetes, com espaços entre seus valores. Depois de um valor, um ponto o passa para uma função."),
        ("show the sum of `marks` (the function is called `sum`)", "mostre a soma de `notas` (a função se chama `sum`)"),
        ("Repeat", "Repetir"),
        ("`for` does the same thing for each value of a list. `1..3` is the list `[1 2 3]`. On several lines, close it with `end`.", "`for` faz a mesma coisa para cada valor de uma lista. A lista `[1 2 3]` também se escreve `1..3`. Em várias linhas, feche-o com `end`."),
        ("show the numbers from 1 to 5, one per line", "mostre os números de 1 a 5, um por linha"),
        ("Repeat while", "Repetir enquanto"),
        ("`while` repeats as long as a condition is true. Something must change in the loop, or it never stops. `break` leaves the loop at once.", "`while` repete enquanto uma condição é verdadeira. Algo precisa mudar no laço, senão ele nunca para. `break` sai do laço na hora."),
        ("double `n` while it is less than 100, then show it", "dobre `n` enquanto ele for menor que 100, depois mostre-o"),
        ("Write a function", "Escrever uma função"),
        ("`fn` gives a name to a calculation, to use it again. Between its parentheses, `n = 2` is the value of `n` for the calls that leave it out.", "`fn` dá um nome a um cálculo, para usá-lo de novo. Entre os parênteses dela, `n = 2` é o valor de `n` para as chamadas que não o dão."),
        ("write a function `triple`, and show `triple(7)`", "escreva uma função `triple`, e mostre `triple(7)`"),
        ("Change a whole list", "Mudar uma lista inteira"),
        ("`map` makes a new list by giving each value to a function; `filter` keeps some of the values.", "`map` faz uma nova lista dando cada valor a uma função; `filter` fica com alguns dos valores."),
        ("show the list of `xs` with 10 added to each value", "mostre a lista `xs` com 10 somado a cada valor"),
        ("Describe a thing", "Descrever uma coisa"),
        ("A record holds values with a name. A dot reads one of them, or gives it a new value.", "Um registro contém valores que têm um nome. Um ponto lê um deles, ou dá a ele um novo valor."),
        ("add 5 to the score of `game`, then show it", "some 5 aos pontos de `jogo`, depois mostre-os"),
        ("When there is nothing", "Quando não há nada"),
        ("The first value of an empty list does not exist: `first` gives `None`, or `Some(value)`. `unwrap_or` takes the value inside, or another one.", "O primeiro valor de uma lista vazia não existe: `first` dá `None`, ou `Some(valor)`. `unwrap_or` pega o valor que está dentro, ou outro."),
        ("show the first value of `xs`, or 0 if there is none", "mostre o primeiro valor de `xs`, ou 0 se não houver nenhum"),
        ("All together", "Tudo junto"),
        ("You know enough to write a real program.", "Você já sabe o bastante para escrever um programa de verdade."),
        ("show the name of each person older than 30, one per line", "mostre o nome de cada pessoa com mais de 30 anos, um por linha"),
        ("This is already written:", "Isto já está escrito:"),
        ("Your turn: {}.", "Sua vez: {}."),
        ("Type your code, then [Enter]. [Enter] alone shows the answer, `q` stops: `rythme learn 5` starts again at lesson 5.", "Digite seu código e depois [Enter]. [Enter] sozinho mostra a resposta, `q` para: `rythme learn 5` recomeça na lição 5."),
        ("One answer:", "Uma resposta:"),
        ("Well done!", "Muito bem!"),
        ("Nothing is shown: use `print(...)`. Try again.", "Nada é mostrado: use `print(...)`. Tente de novo."),
        ("Not yet: it should show `{wanted}`. Try again.", "Ainda não: deveria mostrar `{wanted}`. Tente de novo."),
        ("Try again.", "Tente de novo."),
        (
            r#"That is the whole base of Rythme. Now:
  write a program in a file, hello.ry, and run it: rythme hello.ry
  ask a question in it:                            name = input("Your name? ")
  ask for a number:                                age = int(input("Your age? "))
  try code line by line:                           rythme
  practice with exercises:                         rythme exercise list
  go further:                                      rythme help essentials"#,
            r#"Esta é toda a base do Rythme. Agora:
  escreva um programa em um arquivo, ola.ry, e execute-o: rythme ola.ry
  faça uma pergunta nele:                                 nome = input("Seu nome? ")
  peça um número:                                         idade = int(input("Sua idade? "))
  experimente código linha por linha:                     rythme
  pratique com exercícios:                                rythme exercise list
  vá mais longe:                                          rythme help essentials"#,
        ),
        ("print(\"Hello\")            # Hello", "print(\"Olá\")              # Olá"),
        ("price = 5", "preco = 5"),
        ("print(price * 3)", "print(preco * 3)"),
        ("lives = 3", "vidas = 3"),
        (
            r#"lives -= 1
print(lives)"#,
            r#"vidas -= 1
print(vidas)"#,
        ),
        (
            r#"age = 20
print("Age: " + age)       # Age: 20
print("Age: {age}")        # Age: 20
print("Total: {2 + 3}")    # Total: 5"#,
            r#"idade = 20
print("Idade: " + idade)   # Idade: 20
print("Idade: {idade}")    # Idade: 20
print("Total: {2 + 3}")    # Total: 5"#,
        ),
        ("name = \"Ada\"", "nome = \"Ada\""),
        ("Hello Ada!", "Olá, Ada!"),
        ("print(\"Hello {name}!\")", "print(\"Olá, {nome}!\")"),
        (
            r#"age = 20
if age >= 18 then print("adult")     # adult

if age >= 65 then
  print("senior")
else
  print("not yet")                   # not yet
end"#,
            r#"idade = 20
if idade >= 18 then print("adulto")  # adulto

if idade >= 65 then
  print("idoso")
else
  print("ainda não")                 # ainda não
end"#,
        ),
        ("big", "grande"),
        (r#"if n > 5 then print("big") else print("small")"#, r#"if n > 5 then print("grande") else print("pequeno")"#),
        ("marks = [12 8 15]", "notas = [12 8 15]"),
        ("print(marks.sum)", "print(notas.sum)"),
        (
            r#"for x in [1 2] do print(x * 10)     # 10, then 20

total = 0
for x in [1 2 3] do
  total += x
end
print(total)                        # 6"#,
            r#"for x in [1 2] do print(x * 10)     # 10, depois 20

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
  print(n)                # 3, depois 2, depois 1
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
            r#"ada = {nome: "Ada" idade: 36}
ada.idade += 1
print(ada.idade)          # 37"#,
        ),
        ("game = {lives: 3 score: 10}", "jogo = {vidas: 3 pontos: 10}"),
        ("game.score += 5\nprint(game.score)", "jogo.pontos += 5\nprint(jogo.pontos)"),
        (
            r#"fn double(x) = x * 2
print(double(4))          # 8

fn times(x n = 2) = x * n
print(times(4))           # 8
print(times(4 10))        # 40"#,
            r#"fn double(x) = x * 2
print(double(4))          # 8

fn vezes(x n = 2) = x * n
print(vezes(4))           # 8
print(vezes(4 10))        # 40"#,
        ),
        (
            r#"people = [{name: "Ada" age: 36} {name: "Tom" age: 9}]
for p in people do
  if p.age < 18 then print(p.name)  # Tom
end"#,
            r#"pessoas = [{nome: "Ada" idade: 36} {nome: "Tom" idade: 9}]
for p in pessoas do
  if p.idade < 18 then print(p.nome)  # Tom
end"#,
        ),
        (r#"people = [{name: "Ada" age: 36} {name: "Tom" age: 9} {name: "Zoe" age: 41}]"#, r#"pessoas = [{nome: "Ada" idade: 36} {nome: "Tom" idade: 9} {nome: "Zoe" idade: 41}]"#),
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
            r#"for p in pessoas do
  if p.idade > 30 then print(p.nome)
end"#,
        ),
        ("(this is not finished: go on, or type [Enter] alone to try it as it is)", "(ainda não terminou: continue, ou digite só [Enter] para testar assim mesmo)"),
        // crates/rythme-syntax/src/lexer.rs
        ("`...` is not an operator in Rythme", "`...` não é um operador do Rythme"),
        ("write `1..10` for a range (10 included), or `[first ..rest]` in a list", "escreva `1..10` para um intervalo (10 incluído), ou `[first ..rest]` em uma lista"),
        ("in a text, the braces of a regex are written `{shown}`: `{new}`", "em um texto, as chaves de uma regex são escritas `{shown}`: `{new}`"),
        ("to add an element to a list, write `{new}`", "para adicionar um elemento a uma lista, escreva `{new}`"),
        (r#"a loop gives no value: to keep the value of each turn, add it to a list:
  {new}"#, r#"um laço não dá nenhum valor: para guardar o de cada volta, adicione-o a uma lista:
  {new}"#),
        (r#"a `for` gives no list; `map` gives the list of the results:
  {new}"#, r#"um `for` não dá uma lista; `map` dá a lista dos resultados:
  {new}"#),
        ("for the symbol `:{name}`, write a comma before it: `{new}`", "para o símbolo `:{name}`, escreva uma vírgula antes: `{new}`"),
        ("`++` is not an operator in Rythme", "`++` não é um operador do Rythme"),
        (
            r#"to add one, write `x += 1`;
to join two lists or two texts, use `+`: `[1] + [2]`"#,
            r#"para somar um, escreva `x += 1`;
para juntar duas listas ou dois textos, use `+`: `[1] + [2]`"#,
        ),
        ("unexpected character `&`", "caractere inesperado `&`"),
        ("use `and` to combine two conditions", "use `and` para combinar duas condições"),
        ("this `{{` in a text is never closed", "esta `{{` em um texto nunca é fechada"),
        ("starts a value inserted in the text", "começa um valor inserido no texto"),
        ("close it with `}}`, or write `\\{{` to get a literal brace: \"\\{{\"", "feche-a com `}}`, ou escreva `\\{{` para ter uma chave literal: \"\\{{\""),
        ("unexpected invisible character {code}", "caractere invisível inesperado {code}"),
        ("this is a special space (often copied from a document or a web page): replace it with a normal space", "este é um espaço especial (muitas vezes copiado de um documento ou de uma página web): troque-o por um espaço normal"),
        ("this character cannot be seen (it is often copied from a document or a web page): delete it", "este caractere não pode ser visto (muitas vezes é copiado de um documento ou de uma página web): apague-o"),
        ("unexpected character `{c}`", "caractere inesperado `{c}`"),
        ("write `{s}` instead", "escreva `{s}` em vez disso"),
        ("texts use double quotes: \"hello\"", "os textos usam aspas duplas: \"olá\""),
        ("use `**` for powers: `2 ** 10`", "use `**` para potências: `2 ** 10`"),
        ("use straight double quotes `\"` for texts", "use aspas duplas retas `\"` para textos"),
        ("to insert a value in a text, use braces: \"total: {{x}}\"", "para inserir um valor em um texto, use chaves: \"total: {{x}}\""),
        ("invalid number `{text}`", "número inválido `{text}`"),
        ("hexadecimal numbers use the digits 0 to 9 and a to f, like `0xff`; binary numbers use 0 and 1, like `0b101`", "os números hexadecimais usam os algarismos de 0 a 9 e de a a f, como `0xff`; os binários usam 0 e 1, como `0b101`"),
        ("a name cannot start with a digit: `{}`", "um nome não pode começar com um algarismo: `{}`"),
        ("to multiply, write it explicitly: `{num} * {word}`", "para multiplicar, escreva explicitamente: `{num} * {word}`"),
        ("texts are nested too deeply inside `{{...}}`", "os textos estão aninhados fundo demais dentro de `{{...}}`"),
        ("this text is never closed", "este texto nunca é fechado"),
        ("the text starts here", "o texto começa aqui"),
        ("add a `\"` at the end of the text", "adicione um `\"` no fim do texto"),
        ("remove this `\"`, which opens another text", "remova este `\"`, que abre outro texto"),
        ("put a space before `{word}`: `{num} {word}`", "coloque um espaço antes de `{word}`: `{num} {word}`"),
        ("in the path of a file, write `/` instead of `\\`: \"{path}\"", "no caminho de um arquivo, escreva `/` em vez de `\\`: \"{path}\""),
        ("invalid unicode escape", "escape unicode inválido"),
        ("write it like `\\u{{e9}}` for é", "escreva como `\\u{{e9}}` para é"),
        ("unknown escape sequence in text", "sequência de escape desconhecida no texto"),
        ("in a regex, write the backslash twice: \"\\\\{c}\" is the text \\{c}", "em uma regex, escreva a barra invertida duas vezes: \"\\\\{c}\" é o texto \\{c}"),
        (
            r#"valid escapes: \n (new line), \t (tab), \r (carriage return), \0 (null character), \\ (backslash),
\" (quote), \{{ and \}} (braces), \# (a `#` before a brace), \u{{e9}} (a character by its Unicode number: é)"#,
            r#"escapes válidos: \n (nova linha), \t (tabulação), \r (retorno de carro), \0 (caractere nulo), \\ (barra invertida),
\" (aspas), \{{ e \}} (chaves), \# (um `#` antes de uma chave), \u{{e9}} (um caractere pelo seu número Unicode: é)"#,
        ),
        ("inside it, this text is never closed", "dentro dele, este texto nunca é fechado"),
        ("empty `{{}}` in a text", "`{{}}` vazio em um texto"),
        ("put a value inside, like \"{{name}}\", or write `\\{{` for a literal brace", "coloque um valor dentro, como \"{{name}}\", ou escreva `\\{{` para uma chave literal"),
        ("inside a text, `{{` starts an inserted value: to write braces, use `\\{{` and `\\}}`, like \"\\{{\\\"a\\\": 1\\}}\"", "dentro de um texto, `{{` começa um valor inserido: para escrever chaves, use `\\{{` e `\\}}`, como \"\\{{\\\"a\\\": 1\\}}\""),
        ("the number `{n}`", "o número `{n}`"),
        ("the number `{f}`", "o número `{f}`"),
        ("the name `{s}`", "o nome `{s}`"),
        ("the symbol `:{s}`", "o símbolo `:{s}`"),
        ("the end of the line", "o fim da linha"),
        ("the end of the code", "o fim do código"),
        ("the keyword `{k}`", "a palavra-chave `{k}`"),
        ("`#{{...}}` was removed in Rythme 3.0", "`#{{...}}` foi removido no Rythme 3.0"),
        ("write the braces alone", "escreva só as chaves"),
        (r#"a value goes inside a text between braces: "Hello {{name}}""#, r#"um valor vai dentro de um texto entre chaves: "Olá {{nome}}""#),
        ("this text is not closed on its line", "este texto não é fechado na sua linha"),
        ("add a `\"` at the end of the text, on line {line}", "adicione um `\"` no fim do texto, na linha {line}"),
        ("a text is written between double quotes, and a value in it between braces, without `$`: \"{text}\"", "um texto se escreve entre aspas duplas, e um valor dentro dele entre chaves, sem `$`: \"{text}\""),
        ("write the number alone, and put `{sign}` in a text to show it: `\"{{price}} {sign}\"`", "escreva o número sozinho, e coloque `{sign}` em um texto para mostrá-lo: `\"{{preco}} {sign}\"`"),
        // crates/rythme-syntax/src/mistakes.rs
        ("missing `{close}`", "falta `{close}`"),
        ("this `{bracket}` is never closed", "este `{bracket}` nunca é fechado"),
        ("add `{close}` before `{next}`", "adicione `{close}` antes de `{next}`"),
        ("add `{close}` at the end of line {line}", "adicione `{close}` no fim da linha {line}"),
        ("Add `{close}`", "Adicionar `{close}`"),
        ("add `{close}` after its last element", "adicione `{close}` depois do último elemento"),
        ("`{word}` is written `{new}`", "`{word}` se escreve `{new}`"),
        ("write `{new}`", "escreva `{new}`"),
        ("the keywords of Rythme are in English", "as palavras-chave do Rythme são em inglês"),
        ("write `if condition then ... else ... end`", "escreva `if condição then ... else ... end`"),
        ("write `for x in list do ... end`", "escreva `for x in lista do ... end`"),
        ("write `while condition do ... end`", "escreva `while condição do ... end`"),
        ("a function starts with `fn`, not with `{word}`", "uma função começa com `fn`, não com `{word}`"),
        ("write `{new}`, then its lines, then `end`", "escreva `{new}`, depois as linhas dela, depois `end`"),
        ("to know if a list, a text or a dict contains a value, write `{new}`", "para saber se uma lista, um texto ou um dicionário contém um valor, escreva `{new}`"),
        ("to compare two values, write `{new}`", "para comparar dois valores, escreva `{new}`"),
        ("write `{name} {sign} {value}`, without `{ty}`", "escreva `{name} {sign} {value}`, sem `{ty}`"),
        ("a name is written in one word: `{name} {sign} {value}`", "um nome se escreve em uma só palavra: `{name} {sign} {value}`"),
        ("add `end` on its own line, after line {line}", "adicione `end` em uma linha própria, depois da linha {line}"),
        ("after `=`, a function has only one expression", "depois de `=`, uma função tem uma única expressão"),
        ("remove this `=` to write several lines", "remova este `=` para escrever várias linhas"),
        ("write `{first}`, then `{second}`", "escreva `{first}`, depois `{second}`"),
        ("remove this `{sign}`", "remova este `{sign}`"),
        ("nothing opens this `{sign}`: remove it, or write the missing `{opening}` before it", "nada abre este `{sign}`: remova-o, ou escreva antes dele o `{opening}` que falta"),
        ("`{word}` is a word of the language, not a name", "`{word}` é uma palavra da linguagem, não um nome"),
        ("choose another name, like `{word}_`", "escolha outro nome, como `{word}_`"),
        ("the sign that divides is `/`: `{a} / {b}`", "o sinal que divide é `/`: `{a} / {b}`"),
        ("a number is written without commas: `{new}`", "um número se escreve sem vírgulas: `{new}`"),
        ("a decimal number is written with a point: `{whole}.{digits}`; thousands are written without a comma: `{new}`", "um número decimal se escreve com ponto: `{whole}.{digits}`; os milhares se escrevem sem vírgula: `{new}`"),
        ("a decimal number is written with a point: `{whole}.{digits}`", "um número decimal se escreve com ponto: `{whole}.{digits}`"),
        ("several values go in a list, between `[` and `]`: `{new}`", "vários valores vão em uma lista, entre `[` e `]`: `{new}`"),
        ("to change two elements, give the name a new list: `{xs} = {set}({set}({xs} {at_a} {v}) {at_b} {w})`", "para mudar dois elementos, dê ao nome uma lista nova: `{xs} = {set}({set}({xs} {at_a} {v}) {at_b} {w})`"),
        ("if condition then value else other_value", "if condição then valor else outro_valor"),
        ("the condition comes first: `{new}`", "a condição vem primeiro: `{new}`"),
        ("comments start with `#`, and the documentation of a function with `##`, on the line above its `fn`", "os comentários começam com `#`, e a documentação de uma função com `##`, na linha acima do seu `fn`"),
        ("a text starts and ends with one `\"`, even on several lines", "um texto começa e termina com um só `\"`, mesmo em várias linhas"),
        ("a function gives the new value back: `fn {name}({given}) = {total} {op} {added}`", "uma função devolve o novo valor: `fn {name}({given}) = {total} {op} {added}`"),
        ("a function cannot change `{total}`, it gives the new value back: `fn {name}({all}) = {total} {op} {added}`, then `{total} = {call}`", "uma função não pode mudar `{total}`, ela devolve o novo valor: `fn {name}({all}) = {total} {op} {added}`, depois `{total} = {call}`"),
        ("`{n}%` is written `{n} / 100`: `%` gives the remainder of a division", "`{n}%` se escreve `{n} / 100`: `%` dá o resto de uma divisão"),
        ("a value is missing after `{sign}`", "falta um valor depois de `{sign}`"),
        ("write the rest here", "escreva o resto aqui"),
        ("a `for` cannot build a list or a dict", "um `for` não pode construir uma lista nem um dicionário"),
        ("use `map` and `filter`: `map(xs fn(x) = x * 2)`, `filter(xs fn(x) = x > 1)`", "use `map` e `filter`: `map(xs fn(x) = x * 2)`, `filter(xs fn(x) = x > 1)`"),
        ("to count, write `for {i} in 1..10 do` (10 is included), or `for {i} in 0..10 |> step_by(2) do` to count by 2; for another condition, use `while`", "para contar, escreva `for {i} in 1..10 do` (10 está incluído), ou `for {i} in 0..10 |> step_by(2) do` para contar de 2 em 2; para outra condição, use `while`"),
        ("a type does not end with `?`", "um tipo não termina com `?`"),
        ("a value that may be missing is an `Option`: write `Option({ty})`", "um valor que pode faltar é uma `Option`: escreva `Option({ty})`"),
        ("the types inside a type go between parentheses", "os tipos dentro de um tipo ficam entre parênteses"),
        ("write `List(Text)`", "escreva `List(Text)`"),
        ("the type of a parameter comes after a colon, and may be left out: `a: {ty}`, or just `a`", "o tipo de um parâmetro vem depois de dois-pontos, e não é obrigatório: `a: {ty}`, ou só `a`"),
        // src/lsp/analysis.rs
        ("cannot read the file `{shown}`", "não é possível ler o arquivo `{shown}`"),
        ("the file `{p}` has {n} error(s)", "o arquivo `{p}` tem {n} erro(s)"),
        ("first: {}{place}", "primeiro: {}{place}"),
        ("open `{p}` to see and fix them", "abra `{p}` para vê-los e corrigi-los"),
        // src/lsp/extras.rs
        ("▶ Run", "▶ Executar"),
        ("▶ Run the {n} tests", "▶ Executar os {n} testes"),
        ("▶ Run test", "▶ Executar teste"),
        // src/lsp/features.rs
        ("list", "lista"),
        ("go through a list, a dict or a set", "percorrer uma lista, um dicionário ou um conjunto"),
        ("repeat while a condition is true", "repetir enquanto uma condição é verdadeira"),
        (
            r#"
more: `rythme explain {}`"#,
            r#"
mais: `rythme explain {}`"#,
        ),
        ("A value that is there, in an `Option`. The other case is `None`.", "Um valor que está presente, em uma `Option`. O outro caso é `None`."),
        ("No value, in an `Option`: what `find`, `first` or `get` give when there is nothing. Handle it with `match` or `unwrap_or`.", "Nenhum valor, em uma `Option`: o que `find`, `first` ou `get` dão quando não há nada. Trate-o com `match` ou `unwrap_or`."),
        ("The result of an operation that succeeded, in a `Result`. The other case is `Err(error)`.", "O resultado de uma operação que deu certo, em um `Result`. O outro caso é `Err(error)`."),
        ("The result of an operation that failed, in a `Result`. Inside a function, `?` stops and passes it on.", "O resultado de uma operação que falhou, em um `Result`. Dentro de uma função, `?` para e o repassa."),
        ("**{word}** is not used in Rythme.", "**{word}** não é usado no Rythme."),
        ("{} more definitions", "mais {} definições"),
        ("Inferred from its code:", "Deduzido do código:"),
        ("local function", "função local"),
        ("parameter of `{f}`", "parâmetro de `{f}`"),
        ("parameter of an anonymous function", "parâmetro de uma função anônima"),
        ("local value", "valor local"),
        ("given by the case `{pattern}` of a `match`", "dado pelo caso `{pattern}` de um `match`"),
        ("constructor of the type `{t}`", "construtor do tipo `{t}`"),
        ("*defined in `{name}`*", "*definido em `{name}`*"),
        ("The number π.", "O número π."),
        (
            r#"

`value.{n}(...)` calls `{n}(value ...)`, or the field `{n}` of a record; `value.{n}` reads the field `{n}`, or calls `{n}(value)`"#,
            r#"

`value.{n}(...)` chama `{n}(value ...)`, ou o campo `{n}` de um registro; `value.{n}` lê o campo `{n}`, ou chama `{n}(value)`"#,
        ),
        ("the file `{p}` is not found", "o arquivo `{p}` não foi encontrado"),
        (
            r#"

Its definitions are used through the name `{n}`: `{n}.name`"#,
            r#"

As definições dele são usadas pelo nome `{n}`: `{n}.name`"#,
        ),
        ("Defines:", "Define:"),
        ("name", "nome"),
        ("value", "valor"),
        ("other", "outro"),
        ("pattern", "padrao"),
        ("result", "resultado"),
        ("what it checks", "o que ele verifica"),
        ("actual", "obtido"),
        ("expected", "esperado"),
        ("condition", "condicao"),
        ("file", "arquivo"),
        ("a function on several lines", "uma função em várias linhas"),
        ("a function on one line", "uma função em uma linha"),
        ("choose according to the shape of a value", "escolher de acordo com a forma de um valor"),
        ("a test, run by `rythme test`", "um teste, executado por `rythme test`"),
        ("a test on several lines", "um teste em várias linhas"),
        ("choose between two values", "escolher entre dois valores"),
        ("type ${{1:Name}} = ${{2:First}}(${{3:field}}) | ${{0:Second}}", "type ${{1:Nome}} = ${{2:Primeiro}}(${{3:campo}}) | ${{0:Segundo}}"),
        ("your own type", "o seu próprio tipo"),
        ("several steps inside an expression", "várias etapas dentro de uma expressão"),
        ("use another file: `use geometry`, then `geometry.area(2)`", "usar outro arquivo: `use geometry`, depois `geometry.area(2)`"),
        ("field", "campo"),
        ("package", "pacote"),
        ("folder", "pasta"),
        ("Add `use {file}` and write `{stem}.{written}`", "Adicionar `use {file}` e escrever `{stem}.{written}`"),
        ("Replace with `{new}`", "Substituir por `{new}`"),
        ("do something when a condition is true", "fazer algo quando uma condição é verdadeira"),
        // src/lsp/mod.rs
        ("rythme lsp: unknown option `{other}` (ignored)", "rythme lsp: opção desconhecida `{other}` (ignorada)"),
        ("rythme lsp is the language server: your editor starts it and talks to it. See `rythme help editors`. (Ctrl-C to quit)", "rythme lsp é o servidor de linguagem: o seu editor o inicia e conversa com ele. Veja `rythme help editors`. (Ctrl-C para sair)"),
        ("the server is not initialized yet", "o servidor ainda não foi inicializado"),
        ("the server is shutting down", "o servidor está sendo encerrado"),
        ("internal error in Rythme (please report it): {}", "erro interno no Rythme (por favor, informe o problema): {}"),
        ("not formatted: the code has an error ({first})", "não formatado: o código tem um erro ({first})"),
        // src/lsp/refs.rs
        ("there is no name here", "não há nenhum nome aqui"),
        ("the name of a test is a text: edit it directly", "o nome de um teste é um texto: edite-o diretamente"),
        ("`{name}` cannot be found", "`{name}` não foi encontrado"),
        ("`{name}` is a built-in function: it cannot be renamed", "`{name}` é uma função embutida: ela não pode ser renomeada"),
        ("`{name}` is part of Rythme: it cannot be renamed", "`{name}` faz parte do Rythme: não pode ser renomeado"),
        ("`{name}` is not defined: there is nothing to rename", "`{name}` não está definido: não há nada para renomear"),
        ("`{new}` is not a valid name", "`{new}` não é um nome válido"),
        ("`{new}` is a keyword", "`{new}` é uma palavra-chave"),
        ("the names of types and constructors start with an uppercase letter", "os nomes de tipos e de construtores começam com letra maiúscula"),
        ("names start with a lowercase letter (uppercase is for types and constructors)", "os nomes começam com letra minúscula (a maiúscula é para tipos e construtores)"),
        ("`{new}` is a built-in function: choose another name", "`{new}` é uma função embutida: escolha outro nome"),
        ("`{shown}` has a syntax error: fix it before renaming", "`{shown}` tem um erro de sintaxe: corrija-o antes de renomear"),
        ("`{old_name}` is also the name of a record field, and `value.{old_name}(...)` may call that field: rename it by hand", "`{old_name}` também é o nome de um campo de registro, e `value.{old_name}(...)` pode chamar esse campo: renomeie-o à mão"),
        ("cannot rename `{old_name}` to `{new_name}`: {why}", "não é possível renomear `{old_name}` para `{new_name}`: {why}"),
        ("some names would then refer to something else", "alguns nomes passariam a se referir a outra coisa"),
        ("the code would not be valid", "o código não seria válido"),
        // src/manifest.rs
        ("the section `[{name}]` is written twice", "a seção `[{name}]` está escrita duas vezes"),
        ("put all the lines of `[{name}]` under one `[{name}]`", "coloque todas as linhas de `[{name}]` sob um único `[{name}]`"),
        ("`{name}` is written both as `[{name}]` and as `[[{name}]]`", "`{name}` está escrito ao mesmo tempo como `[{name}]` e como `[[{name}]]`"),
        ("expected a name here", "esperava um nome aqui"),
        ("each line is `name = \"value\"`, like `version = \"0.1.0\"`", "cada linha é `name = \"value\"`, como `version = \"0.1.0\"`"),
        ("this text is not closed", "este texto não está fechado"),
        ("add `{quote}` at the end of the text", "adicione `{quote}` no fim do texto"),
        ("unknown escape in a text", "escape desconhecido em um texto"),
        ("write `\\\\` for a backslash, or use `/` in paths: they work on every system", "escreva `\\\\` para uma barra invertida, ou use `/` nos caminhos: funciona em todos os sistemas"),
        ("expected `=` after `{key}`", "esperava `=` depois de `{key}`"),
        ("`{key}` is written twice", "`{key}` está escrito duas vezes"),
        ("expected `,` or `}}` here", "esperava `,` ou `}}` aqui"),
        ("a table is written on one line: `{{ git = \"...\", tag = \"...\" }}`", "uma tabela é escrita em uma linha: `{{ git = \"...\", tag = \"...\" }}`"),
        ("a value is a text, written in quotes", "um valor é um texto, escrito entre aspas"),
        ("write `\"{example}\"`", "escreva `\"{example}\"`"),
        ("expected `{close}` here", "esperava `{close}` aqui"),
        ("write `{key} = \"...\"`", "escreva `{key} = \"...\"`"),
        ("first written here", "escrito primeiro aqui"),
        ("unexpected text after the value", "texto inesperado depois do valor"),
        ("write one value per line; a comment starts with `#`", "escreva um valor por linha; um comentário começa com `#`"),
        ("`{name}` cannot be the name of a package: it is used in `use {name}/file`, so it must be a Rythme name in lower case (letters, digits, `_`)", "`{name}` não pode ser o nome de um pacote: ele é usado em `use {name}/file`, então deve ser um nome do Rythme em minúsculas (letras, algarismos, `_`)"),
        ("`{key}` is {what}, written in quotes", "`{key}` é {what}, escrito entre aspas"),
        ("unknown key `{key}`", "chave desconhecida `{key}`"),
        ("the keys here are {}", "as chaves aqui são {}"),
        ("write `name = \"{b}\"`", "escreva `name = \"{b}\"`"),
        ("`{v}` is not a version", "`{v}` não é uma versão"),
        ("a version is three numbers: `version = \"1.0.0\"` (major.minor.patch)", "uma versão são três números: `version = \"1.0.0\"` (maior.menor.correção)"),
        ("`entry` is the path of a `.ry` file in the project", "`entry` é o caminho de um arquivo `.ry` do projeto"),
        ("like `entry = \"src/main.ry\"`", "como `entry = \"src/main.ry\"`"),
        ("unknown section `{n}`", "seção desconhecida `{n}`"),
        ("write `name`, `version` and `entry` at the top of the file, without a section", "escreva `name`, `version` e `entry` no início do arquivo, sem seção"),
        ("the only section is `[dependencies]`", "a única seção é `[dependencies]`"),
        ("`{shown}` has no `name`", "`{shown}` não tem `name`"),
        ("add a line like `name = \"hello\"` at the top", "adicione uma linha como `name = \"ola\"` no início"),
        ("`{shown}` has no `version`", "`{shown}` não tem `version`"),
        ("add a line like `version = \"0.1.0\"` at the top", "adicione uma linha como `version = \"0.1.0\"` no início"),
        ("write `{name} = {{ version = \"^1.0.0\" }}` (from the package index), `{name} = {{ git = \"https://...\", tag = \"v1.0.0\" }}` (or `commit = \"...\"`), or `{name} = {{ path = \"../folder\" }}`", "escreva `{name} = {{ version = \"^1.0.0\" }}` (do índice de pacotes), `{name} = {{ git = \"https://...\", tag = \"v1.0.0\" }}` (ou `commit = \"...\"`), ou `{name} = {{ path = \"../pasta\" }}`"),
        ("call it `{b}`", "chame-o de `{b}`"),
        ("the project `{own}` cannot depend on itself", "o projeto `{own}` não pode depender de si mesmo"),
        ("`use {own}/file` already reaches its own files", "`use {own}/file` já alcança os próprios arquivos dele"),
        ("the dependency `{name}` is written as a table", "a dependência `{name}` é escrita como uma tabela"),
        ("the dependency `{name}` has both `git` and `path`", "a dependência `{name}` tem `git` e `path` ao mesmo tempo"),
        ("the dependency `{name}` needs `version`, `git` or `path`", "a dependência `{name}` precisa de `version`, de `git` ou de `path`"),
        ("`tag` and `commit` are for a dependency from git, not from a folder", "`tag` e `commit` são para uma dependência vinda do git, não de uma pasta"),
        ("`{c}` is not a commit", "`{c}` não é um commit"),
        ("give a `tag` or a `commit`, not both", "dê uma `tag` ou um `commit`, não os dois"),
        ("the dependency `{name}` needs a fixed version: a `tag` or a `commit`", "a dependência `{name}` precisa de uma versão fixa: uma `tag` ou um `commit`"),
        ("the `git` address of `{name}` is empty", "o endereço `git` de `{name}` está vazio"),
        ("this file is written by `rythme install`: delete it and run `rythme install` again", "este arquivo é escrito por `rythme install`: apague-o e execute `rythme install` de novo"),
        ("unexpected line in `rythme.lock`", "linha inesperada em `rythme.lock`"),
        ("this entry of `rythme.lock` is not complete", "esta entrada de `rythme.lock` não está completa"),
        (
            r#"# The exact commit of each dependency from git, written by `rythme install`.
# Keep this file with the project, so that everyone gets the same code.
"#,
            r#"# O commit exato de cada dependência vinda do git, escrito por `rythme install`.
# Mantenha este arquivo com o projeto, para que todos recebam o mesmo código.
"#,
        ),
        // crates/rythme-syntax/src/parser.rs
        (
            r#"a `for` loop is written:
  for x in list do
    print(x)
  end"#,
            r#"um laço `for` se escreve:
  for x in lista do
    print(x)
  end"#,
        ),
        (
            r#"a `while` loop is written:
  while i < 10 do
    i += 1
  end"#,
            r#"um laço `while` se escreve:
  while i < 10 do
    i += 1
  end"#,
        ),
        ("a `for` loop needs no parentheses or braces: `for x in list do ... end`", "um laço `for` não precisa de parênteses nem de chaves: `for x in lista do ... end`"),
        ("a name after `for`", "um nome depois de `for`"),
        ("`in`", "`in`"),
        ("write the names without commas: `for [{a} {b}] in` for a list of pairs, like `enumerate(xs)`, or `for {a} {b} in` for a dict (its key and its value)", "escreva os nomes sem vírgulas: `for [{a} {b}] in` para uma lista de pares, como `enumerate(xs)`, ou `for {a} {b} in` para um dicionário (a chave e o valor)"),
        ("`do`", "`do`"),
        ("the body of a loop starts with `do` and ends with `end`, not with `:` or braces", "o corpo de um laço começa com `do` e termina com `end`, não com `:` nem com chaves"),
        ("a case of `match` gives one expression; for a result on several lines, write `do` after `->`, then the lines, then `end`:\n  Ok(x) -> do\n    y = x + 1\n    y * 2\n  end\nor move the lines into a function: `Ok(x) -> handle(x)`", "um caso de `match` dá uma única expressão; para um resultado em várias linhas, escreva `do` depois de `->`, depois as linhas, depois `end`:\n  Ok(x) -> do\n    y = x + 1\n    y * 2\n  end\nou coloque as linhas em uma função: `Ok(x) -> tratar(x)`"),
        ("`{name}` is read as a value here, not called, because the code gives it a value (line {line}): to call it, put its argument in parentheses, like `{name}([1 2])`", "`{name}` é lido aqui como um valor, não é chamado, porque o código lhe dá um valor (linha {line}): para chamá-lo, coloque o argumento entre parênteses, como `{name}([1 2])`"),
        ("Rythme has no `condition ? a : b`", "Rythme não tem `condição ? a : b`"),
        ("`?` does not choose between two values", "`?` não escolhe entre dois valores"),
        ("write `if condition then a else b`, like `if x > 2 then \"big\" else \"small\"`", "escreva `if condição then a else b`, como `if x > 2 then \"grande\" else \"pequeno\"`"),
        ("after a value, `?` takes it out of `Some(x)` or `Ok(x)` and stops on `None` or `Err(e)`; at the end of a name, it is part of the name (`even?`)", "depois de um valor, `?` o tira de `Some(x)` ou `Ok(x)` e para em `None` ou `Err(e)`; no fim de um nome, faz parte do nome (`even?`)"),
        ("all the definitions of `{name}` must have the same number of parameters", "todas as definições de `{name}` devem ter o mesmo número de parâmetros"),
        ("{} parameter(s) here", "{} parâmetro(s) aqui"),
        ("expected {expected}, found {found}", "esperava {expected}, encontrou {found}"),
        ("expected {expected} here", "esperava {expected} aqui"),
        ("to compare two values, use `==`", "para comparar dois valores, use `==`"),
        ("use `->` in `match` cases; a dict is built with `dict([[key value] ...])`", "use `->` nos casos de `match`; um dicionário é criado com `dict([[key value] ...])`"),
        ("use `and` to combine conditions", "use `and` para combinar condições"),
        ("use `or` to combine conditions", "use `or` para combinar condições"),
        ("use `not` to negate a condition: `not done`", "use `not` para negar uma condição: `not done`"),
        ("Rythme does not use braces for blocks: write `do` ... `end`, or put a function body on the following lines and finish with `end`", "o Rythme não usa chaves para blocos: escreva `do` ... `end`, ou coloque o corpo de uma função nas linhas seguintes e termine com `end`"),
        ("Rythme does not use `:` to start a block; see `rythme help syntax`", "o Rythme não usa `:` para começar um bloco; veja `rythme help syntax`"),
        ("`{word}` is not used in Rythme", "`{word}` não é usado no Rythme"),
        ("comes from another language", "vem de outra linguagem"),
        ("unexpected here: {found}", "inesperado aqui: {found}"),
        ("the statement should end before this", "a instrução deveria terminar antes disto"),
        ("to call a function, use parentheses: `{call}`", "para chamar uma função, use parênteses: `{call}`"),
        (
            "to go through a list, write `for name in names do print(name) end`; to give a function, `fn(x) = ...`",
            "para percorrer uma lista, escreva `for name in names do print(name) end`; para dar uma função, `fn(x) = ...`",
        ),
        ("`else` must follow `if condition then value`; on several lines, an `if` is closed by `end`, after its `else`", "`else` deve vir depois de `if condição then valor`; em várias linhas, um `if` é fechado com `end`, depois do seu `else`"),
        (
            r#"this `end` closes nothing. A loop or an `if` whose body follows on the same line is complete without `end`:
  for x in xs do print(x)
To give it several lines, start them on the line after `do` (or `then`):
  for x in xs do
    print(x)
  end"#,
            r#"este `end` não fecha nada. Um laço ou um `if` cujo corpo vem na mesma linha está completo sem `end`:
  for x in xs do print(x)
Para dar a ele várias linhas, comece-as na linha depois de `do` (ou `then`):
  for x in xs do
    print(x)
  end"#,
        ),
        ("put each statement on its own line", "coloque cada instrução na sua própria linha"),
        ("`{word}` can only be used at the top level of a file", "`{word}` só pode ser usado no nível mais alto de um arquivo"),
        ("move it outside of the function or block", "mova-o para fora da função ou do bloco"),
        ("an `async fn` can only be defined at the top level of a file", "uma `async fn` só pode ser definida no nível mais alto de um arquivo"),
        ("move it outside of the function or block: its task runs on its own, apart from the values around it", "mova-a para fora da função ou do bloco: a sua tarefa roda sozinha, separada dos valores ao seu redor"),
        ("before `=` comes a name or a pattern, like `[first ..rest]`, `{{name ..}}` or `Some(x)`", "antes de `=` vem um nome ou um padrão, como `[first ..rest]`, `{{name ..}}` ou `Some(x)`"),
        ("`=`", "`=`"),
        ("`{sign}=` changes a name, and this is not a name", "`{sign}=` muda um nome, e isto não é um nome"),
        ("not a name", "não é um nome"),
        ("a record pattern cannot give a name to the other fields", "um padrão de registro não pode dar nome aos outros campos"),
        ("write `{{name ..}}` to ignore the other fields; for a record without some fields, use `remove(record \"name\")`", "escreva `{{name ..}}` para ignorar os outros campos; para um registro sem alguns campos, use `remove(record \"name\")`"),
        ("only a function can have a name that ends with `?`", "só uma função pode ter um nome que termina com `?`"),
        ("define it with `fn`: `fn {s}(x) = ...`; for a value, use a name without `?`", "defina-a com `fn`: `fn {s}(x) = ...`; para um valor, use um nome sem `?`"),
        ("invalid `..` in this pattern", "`..` inválido neste padrão"),
        ("`..name` must be last: `[first ..rest]`", "`..name` deve vir por último: `[first ..rest]`"),
        ("cannot give a value to this", "não é possível dar um valor a isto"),
        ("this is not a name", "isto não é um nome"),
        ("`=` gives a name to a value", "`=` dá um nome a um valor"),
        ("to define a function, write `fn name(x) = ...`", "para definir uma função, escreva `fn name(x) = ...`"),
        ("a function name", "um nome de função"),
        ("`(` and the parameters", "`(` e os parâmetros"),
        ("even without parameters, write the parentheses: `fn greet() = print(\"hi\")`", "mesmo sem parâmetros, escreva os parênteses: `fn greet() = print(\"hi\")`"),
        ("functions use `=`, not `{arrow}`", "as funções usam `=`, não `{arrow}`"),
        ("write `fn(x) = x * 2`", "escreva `fn(x) = x * 2`"),
        ("`=` or a new line", "`=` ou uma nova linha"),
        (
            r#"a function is written `fn name(x) = expression`,
or with its body on the following lines, finished by `end`"#,
            r#"uma função se escreve `fn name(x) = expressão`,
ou com o corpo nas linhas seguintes, terminado por `end`"#,
        ),
        ("type names start with an uppercase letter", "os nomes de tipo começam com letra maiúscula"),
        ("write `type {cap} = ...`", "escreva `type {cap} = ...`"),
        ("a type name", "um nome de tipo"),
        ("example: `type Shape = Circle(radius) | Square(side)`", "exemplo: `type Shape = Circle(radius) | Square(side)`"),
        ("variant names start with an uppercase letter", "os nomes de variante começam com letra maiúscula"),
        ("write `{cap}`", "escreva `{cap}`"),
        ("a variant name, like `Circle`", "um nome de variante, como `Circle`"),
        ("a field name", "um nome de campo"),
        ("fields are named in lowercase: `Circle(radius)`", "os campos têm nomes em minúsculas: `Circle(radius)`"),
        ("the name of the test, as a text", "o nome do teste, como texto"),
        ("example: `test \"addition works\" = assert_eq(1 + 1 2)`", "exemplo: `test \"a soma funciona\" = assert_eq(1 + 1 2)`"),
        ("write the name of the file without `.ry`", "escreva o nome do arquivo sem `.ry`"),
        ("example: `use {path}`", "exemplo: `use {path}`"),
        ("a name for the file, in lowercase", "um nome para o arquivo, em minúsculas"),
        ("example: `use geometry as geo`, then `geo.area(2)`", "exemplo: `use geometry as geo`, depois `geo.area(2)`"),
        ("the name of a file", "o nome de um arquivo"),
        ("example: `use geometry` for the file `geometry.ry`, then `geometry.area(2)`", "exemplo: `use geometry` para o arquivo `geometry.ry`, depois `geometry.area(2)`"),
        ("for a file whose name starts with an uppercase letter, write its path as a text: `use \"Shapes.ry\" as shapes`", "para um arquivo cujo nome começa com letra maiúscula, escreva o caminho como texto: `use \"Shapes.ry\" as shapes`"),
        ("the end of the expression", "o fim da expressão"),
        ("comparisons cannot be chained", "as comparações não podem ser encadeadas"),
        ("combine them with `and`: `a < b and b < c`", "combine-as com `and`: `a < b and b < c`"),
        ("`{sym}` cannot follow a `|>` step directly", "`{sym}` não pode vir logo depois de uma etapa `|>`"),
        (
            r#"`|>` comes after the calculations: put the pipeline in parentheses,
like `(x |> f) {sym} 1`, or continue it with a function: `x |> f |> fn(v) = v {sym} 1`"#,
            r#"`|>` vem depois dos cálculos: coloque o pipeline entre parênteses,
como `(x |> f) {sym} 1`, ou continue-o com uma função: `x |> f |> fn(v) = v {sym} 1`"#,
        ),
        ("a block must follow a call", "um bloco deve vir depois de uma chamada"),
        ("not given to a function", "não foi dado a uma função"),
        ("a function without a name is written `fn(x) = x * 2`: `xs |> map(fn(x) = x * 2)`", "uma função sem nome se escreve `fn(x) = x * 2`: `xs |> map(fn(x) = x * 2)`"),
        ("`unless` was removed in Rythme 3.0", "`unless` foi removido no Rythme 3.0"),
        ("write `if not`", "escreva `if not`"),
        (r#"write the opposite with `not`: `if not ready then "wait" else "go"`"#, r#"escreva o contrário com `not`: `if not pronto then "esperar" else "ir"`"#),
        ("Replace with `if not`", "Substituir por `if not`"),
        ("a call without parentheses was removed in Rythme 3.0", "uma chamada sem parênteses foi removida no Rythme 3.0"),
        ("write `{name}(...)`", "escreva `{name}(...)`"),
        (r#"a call always puts its arguments between parentheses: `print("Hello")`, `print(x y)`"#, r#"uma chamada sempre põe os argumentos entre parênteses: `print("Olá")`, `print(x y)`"#),
        ("Write `{name}(...)`", "Escrever `{name}(...)`"),
        ("a block `{{ |x| ... }}` was removed in Rythme 3.0", "um bloco `{{ |x| ... }}` foi removido no Rythme 3.0"),
        ("a block", "um bloco"),
        ("a block `do |x| ... end` was removed in Rythme 3.0", "um bloco `do |x| ... end` foi removido no Rythme 3.0"),
        ("give the function inside the parentheses of the call: `xs.map(fn(x) = x * 2)`", "dê a função entre os parênteses da chamada: `xs.map(fn(x) = x * 2)`"),
        ("Write the block as `fn(...)`", "Escrever o bloco com `fn(...)`"),
        ("`,` or `|`", "`,` ou `|`"),
        ("the parameters of a block go between bars: `do |name, age| ... end`", "os parâmetros de um bloco ficam entre barras: `do |name, age| ... end`"),
        ("`}}`", "`}}`"),
        ("the block starts here", "o bloco começa aqui"),
        ("a field or function name after `.`", "um nome de campo ou de função depois de `.`"),
        ("an expression", "uma expressão"),
        ("`]`", "`]`"),
        ("`,` or `{closing}`", "`,` ou `{closing}`"),
        ("this code is nested too deeply (more than {MAX_NESTING} levels)", "este código está aninhado fundo demais (mais de {MAX_NESTING} níveis)"),
        ("split it into several named values or functions", "divida-o em vários valores ou funções com nome"),
        ("this expression is too long or nested too deeply (more than {MAX_DEPTH} levels)", "esta expressão é longa demais ou está aninhada fundo demais (mais de {MAX_DEPTH} níveis)"),
        (
            r#"split it into several named values or functions;
to combine many values, put them in a list: `sum([a b c])`, `join([x y z])`"#,
            r#"divida-a em vários valores ou funções com nome;
para combinar muitos valores, coloque-os em uma lista: `sum([a b c])`, `join([x y z])`"#,
        ),
        ("Rythme has no tuples", "o Rythme não tem tuplas"),
        ("group values in a list `[a b]` or a record `{{x: a y: b}}`", "agrupe os valores em uma lista `[a b]` ou em um registro `{{x: a y: b}}`"),
        ("`)`", "`)`"),
        ("a named function cannot be used inside an expression", "uma função com nome não pode ser usada dentro de uma expressão"),
        ("define it on its own line, or use an anonymous function: `fn(x) = x * 2`", "defina-a em uma linha própria, ou use uma função anônima: `fn(x) = x * 2`"),
        ("comments start with `#`", "os comentários começam com `#`"),
        ("a record is written `{{name: \"Ada\" age: 36}}`; for a block of code, use `do ... end`", "um registro se escreve `{{name: \"Ada\" age: 36}}`; para um bloco de código, use `do ... end`"),
        ("`:` and a value", "`:` e um valor"),
        ("`then`", "`then`"),
        ("an `{word}` is written: `{word} condition then value else other_value`", "um `{word}` se escreve: `{word} condição then valor else outro_valor`"),
        ("`end`", "`end`"),
        ("its next case is not read", "seu próximo caso não é lido"),
        ("its value is used: it needs both cases", "seu valor é usado: ele precisa dos dois casos"),
        ("expected `else` here", "esperava `else` aqui"),
        ("write `else if`", "escreva `else if`"),
        (
            r#"on several lines, an `if` is closed by `end`:
  if age >= 18 then
    print("adult")
  end"#,
            r#"em várias linhas, um `if` é fechado com `end`:
  if age >= 18 then
    print("adulto")
  end"#,
        ),
        ("a new line", "uma nova linha"),
        (
            r#"write each case on its own line, then `end`:
  match x
    0 -> "zero"
    _ -> "other"
  end"#,
            r#"escreva cada caso na sua própria linha, depois `end`:
  match x
    0 -> "zero"
    _ -> "outro"
  end"#,
        ),
        ("no `|` is needed before a case", "não é preciso `|` antes de um caso"),
        ("write each case as `pattern -> result`", "escreva cada caso como `padrão -> resultado`"),
        ("`->`", "`->`"),
        ("each case is written `pattern -> result`", "cada caso se escreve `padrão -> resultado`"),
        ("put each case on its own line", "coloque cada caso na sua própria linha"),
        ("a `match` needs at least one case", "um `match` precisa de pelo menos um caso"),
        ("a number after `..`", "um número depois de `..`"),
        ("only a text can come before `+` in a pattern", "só um texto pode vir antes de `+` em um padrão"),
        ("to look at the end of a text, use a guard: `s if ends_with(s \"!\") -> ...`", "para olhar o fim de um texto, use uma condição de guarda: `s if ends_with(s \"!\") -> ...`"),
        ("after `+`, a pattern takes a name or `_`", "depois de `+`, um padrão recebe um nome ou `_`"),
        ("a pattern cannot contain `{{...}}`", "um padrão não pode conter `{{...}}`"),
        ("use a guard instead: `s if s == \"...\" -> ...`", "use uma condição de guarda em vez disso: `s if s == \"...\" -> ...`"),
        ("`..rest` must be the last element: `[first ..rest]`", "`..rest` deve ser o último elemento: `[first ..rest]`"),
        ("`:` and a pattern", "`:` e um padrão"),
        ("a pattern", "um padrão"),
        ("patterns look like: `x`, `_`, `0`, `\"text\"`, `:ok`, `Some(x)`, `[first ..rest]`, `{{name}}`", "os padrões são assim: `x`, `_`, `0`, `\"text\"`, `:ok`, `Some(x)`, `[first ..rest]`, `{{name}}`"),
        ("the ends of a range in a pattern are whole numbers of 64 bits at most", "as pontas de um intervalo em um padrão são números inteiros de no máximo 64 bits"),
        ("too large for a range", "grande demais para um intervalo"),
        ("compare with a guard instead: `n if n >= low and n <= high -> ...`; a range still matches large numbers between its ends, and a decimal end like `1.0e30` works too", "compare com uma condição de guarda em vez disso: `n if n >= low and n <= high -> ...`; um intervalo ainda corresponde a números grandes entre as suas pontas, e uma ponta decimal como `1.0e30` também funciona"),
        ("a range in a pattern goes from a number to a number", "um intervalo em um padrão vai de um número a um número"),
        ("not a number", "não é um número"),
        ("the arguments of a call without parentheses follow its name, on its line: `print a b` (or `print a, b`)", "os argumentos de uma chamada sem parênteses seguem o seu nome, na mesma linha: `print a b` (ou `print a, b`)"),
        ("write the numbers themselves, like `1..9` or `0.0..0.5`; to compare with names, use a guard: `n if n >= low and n <= high -> ...`", "escreva os próprios números, como `1..9` ou `0.0..0.5`; para comparar com nomes, use uma condição de guarda: `n if n >= low and n <= high -> ...`"),
        ("a text that starts with a text is written `\"Mr \" + name`: `name` is the rest of the text", "um texto que começa com um texto se escreve `\"Sr. \" + name`: `name` é o resto do texto"),
        ("missing `end` to close this `{what}`", "falta `end` para fechar este `{what}`"),
        ("this `{what}` is never closed", "este `{what}` nunca é fechado"),
        ("the code ends here", "o código termina aqui"),
        ("add `end` on its own line after the last line of the block", "adicione `end` em uma linha própria depois da última linha do bloco"),
        ("to keep both, give one of them another name", "para manter as duas, dê outro nome a uma delas"),
        (
            r#"a record needs no type: write it directly, like `{{name: "Ada" age: 36}}`;
to make a type of your own, give it a constructor: `type {name} = {name}({fields})`"#,
            r#"um registro não precisa de tipo: escreva-o diretamente, como `{{nome: "Ada" idade: 36}}`;
para criar o seu próprio tipo, dê a ele um construtor: `type {name} = {name}({fields})`"#,
        ),
        ("`a..b` includes `b`: `0..2` is `[0 1 2]`; to stop before `n`, write `0..n - 1`", "`a..b` inclui `b`: `0..2` é `[0 1 2]`; para parar antes de `n`, escreva `0..n - 1`"),
        ("for a default value, write `unwrap_or({left} {default})`", "para um valor padrão, escreva `unwrap_or({left} {default})`"),
        ("`??` is not an operator in Rythme: this is `?` twice, then another value", "`??` não é um operador do Rythme: isto é `?` duas vezes, depois outro valor"),
        ("`??` is not an operator in Rythme", "`??` não é um operador do Rythme"),
        ("the fields of a record are names; for any other key, use a dict: `dict([[{key} \"a\"]])`", "os campos de um registro são nomes; para qualquer outra chave, use um dicionário: `dict([[{key} \"a\"]])`"),
        ("for a field whose name is in `{key}`, write `put(record {key} value)`, or `from_entries([[{key} value]])`", "para um campo cujo nome está em `{key}`, escreva `put(registro {key} valor)`, ou `from_entries([[{key} valor]])`"),
        (
            r#"on several lines, write `then`, then `end` after the last line:
  {word} {cond} then
    ...
  end"#,
            r#"em várias linhas, escreva `then`, depois `end` após a última linha:
  {word} {cond} then
    ...
  end"#,
        ),
        // src/project.rs
        ("no folder to keep the packages in", "nenhuma pasta para guardar os pacotes"),
        ("set the variable RYTHME_HOME to a folder, like `RYTHME_HOME=~/.rythme`", "defina a variável RYTHME_HOME com uma pasta, como `RYTHME_HOME=~/.rythme`"),
        ("the folder `{p}`", "a pasta `{p}`"),
        ("run `rythme install` here, in the folder of the project", "execute `rythme install` aqui, na pasta do projeto"),
        ("run `rythme install` in `{root}`, the folder of the project", "execute `rythme install` em `{root}`, a pasta do projeto"),
        ("the folder `{p}` of the package `{name}` does not exist", "a pasta `{p}` do pacote `{name}` não existe"),
        ("fix its `path` in `rythme.toml`", "corrija o `path` dele em `rythme.toml`"),
        ("the package `{name}` is not installed", "o pacote `{name}` não está instalado"),
        ("`rythme.toml` asks for it from {}", "`rythme.toml` pede esse pacote de {}"),
        ("`{shown_dir}` is not a Rythme package: it has no `rythme.toml`", "`{shown_dir}` não é um pacote do Rythme: não tem `rythme.toml`"),
        ("use one of its files: `use {package}/file`", "use um dos arquivos dele: `use {package}/file`"),
        ("the package `{package}` has no file `{entry}`", "o pacote `{package}` não tem o arquivo `{entry}`"),
        ("the package `{package}` has no file `{wanted}`", "o pacote `{package}` não tem o arquivo `{wanted}`"),
        ("did you mean `use {prefix}{best}`?", "você quis dizer `use {prefix}{best}`?"),
        ("its files there are: {}", "os arquivos dele lá são: {}"),
        ("did you mean `use {best}/{rest}`?", "você quis dizer `use {best}/{rest}`?"),
        ("in this project, `use` also reaches the files of the packages {}", "neste projeto, `use` também alcança os arquivos dos pacotes {}"),
        ("the program `git` was not found", "o programa `git` não foi encontrado"),
        ("Rythme uses git to download the dependencies that come from git", "o Rythme usa o git para baixar as dependências que vêm do git"),
        ("install Git (https://git-scm.com), then run `rythme install` again; dependencies with `path` do not need it", "instale o Git (https://git-scm.com) e depois execute `rythme install` de novo; as dependências com `path` não precisam dele"),
        ("git says: {said}", "o git diz: {said}"),
        ("the tag `{t}` of `{name}` does not exist in `{url}`", "a tag `{t}` de `{name}` não existe em `{url}`"),
        ("the commit `{c}` of `{name}` does not exist in `{url}`", "o commit `{c}` de `{name}` não existe em `{url}`"),
        ("did you mean `tag = \"{best}\"`?", "você quis dizer `tag = \"{best}\"`?"),
        ("its tags are: {}", "as tags dele são: {}"),
        ("it has no tags: give a `commit` instead", "ele não tem tags: dê um `commit` em vez disso"),
        ("cannot write in `{}`: {e}", "não é possível escrever em `{}`: {e}"),
        ("cannot download `{name}` from `{url}`", "não é possível baixar `{name}` de `{url}`"),
        ("cannot take the commit `{commit}` of `{name}`", "não é possível pegar o commit `{commit}` de `{name}`"),
        ("no `rythme.toml` in this folder or above it", "nenhum `rythme.toml` nesta pasta nem acima dela"),
        ("go to the folder of a project, or create one with `rythme new NAME`", "vá para a pasta de um projeto, ou crie um com `rythme new NOME`"),
        ("`{name}` has no dependencies: add them under `[dependencies]` in `rythme.toml`", "`{name}` não tem dependências: adicione-as em `[dependencies]` no `rythme.toml`"),
        ("Installing the dependencies of `{name}`", "Instalando as dependências de `{name}`"),
        ("the folder `{p}` of the package `{dep_name}` does not exist", "a pasta `{p}` do pacote `{dep_name}` não existe"),
        ("folder {p}", "pasta {p}"),
        ("downloaded", "baixado"),
        ("already there", "já estava lá"),
        ("`{dep_name}` is not a Rythme package: `{shown_dir}` has no `rythme.toml`", "`{dep_name}` não é um pacote do Rythme: `{shown_dir}` não tem `rythme.toml`"),
        ("a package is a project made by `rythme new`: its `rythme.toml`, and its files in `src/`", "um pacote é um projeto criado por `rythme new`: o seu `rythme.toml`, e os seus arquivos em `src/`"),
        ("  ✓ {dep_name} {version}: {line}", "  ✓ {dep_name} {version}: {line}"),
        ("cannot write `{}`: {e}", "não é possível escrever `{}`: {e}"),
        ("{count} package(s) ready", "{count} pacote(s) pronto(s)"),
        ("{count} package(s) ready ({more} needed by the other ones)", "{count} pacote(s) pronto(s) ({more} necessário(s) para os outros)"),
        ("which name? Example: rythme new hello", "qual nome? Exemplo: rythme new ola"),
        ("`rythme new` takes one name, like `rythme new hello`", "`rythme new` recebe um nome, como `rythme new ola`"),
        ("try `rythme new {b}`", "tente `rythme new {b}`"),
        ("`{shown_dir}` already exists", "`{shown_dir}` já existe"),
        ("choose another name, or another folder", "escolha outro nome, ou outra pasta"),
        ("Created the project `{name}`:", "Projeto `{name}` criado:"),
        ("Next: `cd {shown_dir}`, then `rythme run` to run it and `rythme test` to test it (see `rythme help projects`)", "Próximo passo: `cd {shown_dir}`, depois `rythme run` para executá-lo e `rythme test` para testá-lo (veja `rythme help projects`)"),
        ("greeting", "saudacao"),
        ("hello", "ola"),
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
            r#"# O projeto: `rythme run`, `rythme test` e `rythme check` nesta pasta.
name = "{name}"
version = "0.1.0"
entry = "src/main.ry"

[dependencies]
# Do git, em uma tag ou em um commit, depois `rythme install`:
# mathlib = {{ git = "https://github.com/alguem/mathlib", tag = "v1.0.0" }}
# De uma pasta:
# ferramentas = {{ path = "../ferramentas" }}
"#,
        ),
        (
            r#"# The program: `rythme run` in the folder of the project.
use {module}

print({module}.{func}("World"))
"#,
            r#"# O programa: `rythme run` na pasta do projeto.
use {module}

print({module}.{func}("mundo"))
"#,
        ),
        (
            r#"## A greeting for `name`.
fn {func}(name) = "Hello, {{name}}!"
"#,
            r#"## Uma saudação para `nome`.
fn {func}(nome) = "Olá, {{nome}}!"
"#,
        ),
        (
            r#"# The tests: `rythme test` in the folder of the project.
use {name}/{module}

test "{func}" = assert_eq({module}.{func}("Ada") "Hello, Ada!")
"#,
            r#"# Os testes: `rythme test` na pasta do projeto.
use {name}/{module}

test "{func}" = assert_eq({module}.{func}("Ada") "Olá, Ada!")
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

Um projeto [Rythme](https://github.com/maxlestage/Rythme).

```sh
rythme run        # executar o programa (src/main.ry)
rythme test       # executar os testes (tests/)
rythme check      # encontrar problemas sem executar
rythme fmt        # dar ao código o seu layout oficial
rythme build      # criar um programa para distribuir
rythme install    # baixar as dependências do rythme.toml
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
            r#"# Os arquivos que o git não guarda (mantenha o rythme.lock).
.DS_Store
Thumbs.db
*.swp
*~
"#,
        ),
        ("src/greeting.ry", "src/saudacao.ry"),
        ("tests/greeting_test.ry", "tests/saudacao_test.ry"),
        ("if `{first}` is a package, add it to [dependencies] of rythme.toml: `rythme add {first}`", "se `{first}` for um pacote, adicione-o às [dependencies] do rythme.toml: `rythme add {first}`"),
        ("it is the project of the current folder: `rythme run` runs it, without a name", "é o projeto da pasta atual: `rythme run` o executa, sem nome"),
        ("it is a project: `cd {folder}`, then `rythme run` (or `rythme test`, `rythme build`)", "é um projeto: `cd {folder}`, depois `rythme run` (ou `rythme test`, `rythme build`)"),
        ("to give arguments to the program of the project: `rythme run -- {words}`", "para passar argumentos ao programa do projeto: `rythme run -- {words}`"),
        ("it is the program of the project: write this file, or name another one in rythme.toml, like `entry = \"{other}\"`", "é o programa do projeto: escreva esse arquivo, ou indique outro no rythme.toml, como `entry = \"{other}\"`"),
        ("the program of the project", "o programa do projeto"),
        ("write this file, or correct its name here", "escreva esse arquivo, ou corrija o nome dele aqui"),
        ("`rythme new` creates the folder of the project: give its name", "`rythme new` cria a pasta do projeto: dê o nome dela"),
        ("like `rythme new hello`", "como `rythme new ola`"),
        ("this folder is already a project: it has a `rythme.toml`", "esta pasta já é um projeto: ela tem um `rythme.toml`"),
        (
            r#"to turn an existing folder into a project, write a file `rythme.toml` in it, with your names:
name = "{name}"
version = "0.1.0"
entry = "{entry}""#,
            r#"para transformar em projeto uma pasta que já existe, escreva nela um arquivo `rythme.toml`, com os seus nomes:
name = "{name}"
version = "0.1.0"
entry = "{entry}""#,
        ),
        ("# The program made by `rythme build` (a folder {name}/ is kept).", "# O programa criado por `rythme build` (uma pasta {name}/ é mantida)."),
        // crates/rythme-syntax/src/removed.rs
        ("Rythme 3.0 has one way to write each thing; `rythme fix` rewrites this for you", "o Rythme 3.0 tem uma só forma de escrever cada coisa; `rythme fix` reescreve isto para você"),
        // src/repl.rs
        ("usage: :explain CODE, like :explain E003   (codes: {})", "uso: :explain CÓDIGO, como :explain E003   (códigos: {})"),
        (":help for help, :quit to leave", ":help para ajuda, :quit para sair"),
        ("(type :quit to leave)", "(digite :quit para sair)"),
        ("(cancelled)", "(cancelado)"),
        ("cannot read what is typed: {e}", "não é possível ler o que foi digitado: {e}"),
        ("usage: :doc NAME (a function, a topic...)", "uso: :doc NOME (uma função, um tema...)"),
        ("usage: :load file.ry", "uso: :load arquivo.ry"),
        ("{} loaded", "{} carregado"),
        ("Everything was forgotten.", "Tudo foi esquecido."),
        ("Messages are now in English.", "As mensagens agora estão em português."),
        ("usage: :lang fr  (or another of {codes})", "uso: :lang pt  (ou outro de {codes})"),
        ("usage: :steps EXPRESSION, like :steps fib(4)", "uso: :steps EXPRESSÃO, como :steps fib(4)"),
        ("Nothing defined yet.", "Nada definido ainda."),
        ("unknown command `{other}`", "comando desconhecido `{other}`"),
        (" — did you mean `{best}`?", " — você quis dizer `{best}`?"),
        (":help lists the commands", ":help lista os comandos"),
        ("you are already in Rythme: type :quit to go back to the terminal, then `{line}`", "você já está no Rythme: digite :quit para voltar ao terminal, depois `{line}`"),
        ("you are already in Rythme: type some code, or :quit to go back to the terminal", "você já está no Rythme: digite código, ou :quit para voltar ao terminal"),
        ("you are already in Rythme: type {here}, or :quit to go back to the terminal", "você já está no Rythme: digite {here}, ou :quit para voltar ao terminal"),
        // src/steps.rs
        ("unknown option `{flag}` for `rythme steps`", "opção desconhecida `{flag}` para `rythme steps`"),
        ("\nthe options are: --max N, --width N (see `rythme help steps`)", "\nas opções são: --max N, --width N (veja `rythme help steps`)"),
        ("... (more steps, not shown: {n} are shown at most, change it with --max)", "... (mais etapas, não mostradas: no máximo {n} são mostradas, mude isso com --max)"),
        ("this code changes names as it runs, and cannot be shown step by step", "este código muda nomes enquanto é executado, e não pode ser mostrado passo a passo"),
        ("this calculation became too deep to be shown step by step (more than {MAX_DEPTH} operations inside each other)", "este cálculo ficou fundo demais para ser mostrado passo a passo (mais de {MAX_DEPTH} operações umas dentro das outras)"),
        ("try it with smaller values, or run the program normally: `rythme file.ry`", "tente com valores menores, ou execute o programa normalmente: `rythme arquivo.ry`"),
        ("the evaluation was stopped after {limit} steps: does it ever end?", "a avaliação foi parada depois de {limit} etapas: ela chega a terminar?"),
        ("a function that calls itself must always reach a case where it stops", "uma função que chama a si mesma deve sempre chegar a um caso em que para"),
        ("Nothing to show: this file only has definitions. Give an expression to compute, like: rythme steps file.ry \"fib(5)\"", "Nada para mostrar: este arquivo só tem definições. Dê uma expressão para calcular, como: rythme steps arquivo.ry \"fib(5)\""),
        ("`{flag}` needs a number, like `--max 50` or `--width 80` (20 at least)", "`{flag}` precisa de um número, como `--max 50` ou `--width 80` (no mínimo 20)"),
        (
            r#"usage: rythme steps file.ry [expression] [--max N] [--width N]
example: rythme steps fibonacci.ry "fib(4)""#,
            r#"uso: rythme steps arquivo.ry [expressão] [--max N] [--width N]
exemplo: rythme steps fibonacci.ry "fib(4)""#,
        ),
        ("a `while` stops when its condition becomes false: its body must change what the condition reads", "um `while` para quando a sua condição se torna falsa: o seu corpo deve mudar o que a condição lê"),
        ("... (1 more turn, not shown: {n} steps are shown at most, change it with --max)", "... (mais 1 volta, não mostrada: no máximo {n} etapas são mostradas, mude com --max)"),
        ("... ({turns} more turns, not shown: {n} steps are shown at most, change it with --max)", "... (mais {turns} voltas, não mostradas: no máximo {n} etapas são mostradas, mude com --max)"),
        // crates/rythme-syntax/src/suggest.rs
        ("Rythme has no `pass`: take it away; where a value is needed, `()` does nothing", "Rythme não tem `pass`: tire-o; onde é preciso um valor, `()` não faz nada"),
        ("Rythme has no `del`: take this line away, a name you no longer need can stay. To take an element out of a list: `xs = remove_at(xs 0)`; a key out of a dict: `d = remove(d key)`", "Rythme não tem `del`: tire esta linha, um nome de que você não precisa mais pode ficar. Para tirar um elemento de uma lista: `xs = remove_at(xs 0)`; uma chave de um dicionário: `d = remove(d key)`"),
        ("Rythme has no `{word}`: take this line away. A function can read the names of the file, but not change them: it gives the new value back, like `total = add(total 5)`", "Rythme não tem `{word}`: tire esta linha. Uma função pode ler os nomes do arquivo, mas não mudá-los: ela devolve o novo valor, como `total = add(total 5)`"),
        ("go through a list with `for x in list do ... end` (`for i in 1..10 do ... end`), work on the whole list (`map`, `filter`, `fold`), or write a recursive function. See `rythme help functional`.", "percorra uma lista com `for x in lista do ... end` (`for i in 1..10 do ... end`), trabalhe com a lista inteira (`map`, `filter`, `fold`), ou escreva uma função recursiva. Veja `rythme help functional`."),
        ("a loop is written `while condition do ... end`, or `for x in list do ... end` to go through a list", "um laço se escreve `while condição do ... end`, ou `for x in lista do ... end` para percorrer uma lista"),
        ("to join two lists or two texts, use `+`: `[1 2] + [3]`; for a list of lists, use `flatten`", "para juntar duas listas ou dois textos, use `+`: `[1 2] + [3]`; para uma lista de listas, use `flatten`"),
        ("in Rythme, this is called `{rythme}`", "no Rythme, isto se chama `{rythme}`"),
        ("booleans are written in lowercase: `true`", "os booleanos se escrevem em minúsculas: `true`"),
        ("booleans are written in lowercase: `false`", "os booleanos se escrevem em minúsculas: `false`"),
        ("Rythme has no null: use `None` for \"no value\" and `Some(x)` for a value", "o Rythme não tem null: use `None` para \"nenhum valor\" e `Some(x)` para um valor"),
        ("in Rythme, this is called `Some`", "no Rythme, isto se chama `Some`"),
        ("in Rythme, an error value is written `Err(...)`", "no Rythme, um valor de erro se escreve `Err(...)`"),
        ("in Rythme, a success value is written `Ok(...)`", "no Rythme, um valor de sucesso se escreve `Ok(...)`"),
        ("Rythme has no objects: functions receive their data as arguments, like `area(shape)` or `shape.area()`", "o Rythme não tem objetos: as funções recebem os seus dados como argumentos, como `area(shape)` ou `shape.area()`"),
        ("write a range with `..`: `1..10` is the list from 1 to 10 (included), and `0..10 |> step_by(2)` counts by 2", "escreva um intervalo com `..`: `1..10` é a lista de 1 a 10 (incluído), e `0..10 |> step_by(2)` conta de 2 em 2"),
        ("use the operator `//` for a whole division: `7 // 2` is 3", "use o operador `//` para uma divisão inteira: `7 // 2` é 3"),
        ("use the operator `%` for the remainder: `7 % 3` is 1", "use o operador `%` para o resto: `7 % 3` é 1"),
        ("to put values in a text, use braces: \"total: {{x}}\"; to write a number with 2 decimals: `text(x 2)`", "para colocar valores em um texto, use chaves: \"total: {{x}}\"; para escrever um número com 2 casas decimais: `text(x 2)`"),
        ("read the whole file with `read_file(path)`, then cut it with `lines(text)`; the lines of the standard input are `input_lines()`", "leia o arquivo inteiro com `read_file(path)`, depois corte-o com `lines(text)`; as linhas da entrada padrão são `input_lines()`"),
        ("to merge two records, write `{{..a ..b}}`: the fields of `b` replace those of `a`; for two dicts or two sets, `union(a b)`", "para juntar dois registros, escreva `{{..a ..b}}`: os campos de `b` substituem os de `a`; para dois dicionários ou dois conjuntos, `union(a b)`"),
        ("write `unwrap_or(get(x key) default)`: the value, or the default if it is missing", "escreva `unwrap_or(get(x key) default)`: o valor, ou o valor padrão se ele faltar"),
        ("compute the average with `sum(list) / len(list)`", "calcule a média com `sum(list) / len(list)`"),
        ("`n.times do |i| ... end` is written `for i in 0..n - 1 do ... end`", "`n.times do |i| ... end` se escreve `for i in 0..n - 1 do ... end`"),
        ("to use another file, write `use other_file`, then `other_file.name`", "para usar outro arquivo, escreva `use other_file`, depois `other_file.name`"),
        ("there is no `new`: build values directly, like `{{name: \"Ada\"}}` or `Circle(2.0)`", "não existe `new`: crie os valores diretamente, como `{{name: \"Ada\"}}` ou `Circle(2.0)`"),
        ("just write `name = value`: no keyword is needed, and `name = other` changes it later", "escreva simplesmente `name = value`: nenhuma palavra-chave é necessária, e `name = other` o muda depois"),
        ("functions are written `fn name(x) = x * 2`, and anonymous ones `fn(x) = x * 2`", "as funções se escrevem `fn name(x) = x * 2`, e as anônimas `fn(x) = x * 2`"),
        (
            r#"Rythme has no classes. Describe your data with `type`:
  type Shape = Circle(radius) | Square(side)
or use a record: {{name: "Ada" age: 36}}"#,
            r#"o Rythme não tem classes. Descreva os seus dados com `type`:
  type Shape = Circle(radius) | Square(side)
ou use um registro: {{name: "Ada" age: 36}}"#,
        ),
        (
            r#"use `match`:
  match value
    0 -> "zero"
    _ -> "other"
  end"#,
            r#"use `match`:
  match value
    0 -> "zero"
    _ -> "outro"
  end"#,
        ),
        (
            r#"errors are values in Rythme: return `Ok(value)` or `Err(message)`,
then handle them with `match` or pass them on with `?`. `fail(message)` stops the program."#,
            r#"os erros são valores no Rythme: devolva `Ok(value)` ou `Err(message)`,
depois trate-os com `match` ou repasse-os com `?`. `fail(message)` para o programa."#,
        ),
        ("for a list of Results, `all_ok(list)` gives one Result", "para uma lista de Results, `all_ok(lista)` dá um só Result"),
        ("; to count down: `reverse(1..10)`", "; para contar de trás para a frente: `reverse(1..10)`"),
        ("to read a web page, write `http_get(url)`; for a value or its default, `unwrap_or(get(x key) default)`", "para ler uma página da web, escreva `http_get(url)`; para um valor ou o seu valor padrão, `unwrap_or(get(x chave) padrao)`"),
        ("in Rythme, write `parse_json(text)` to read JSON, and `to_json(value)` to write it", "no Rythme, escreva `parse_json(texto)` para ler JSON, e `to_json(valor)` para escrevê-lo"),
        ("an `async fn` gives a task: `await task` gives its result, and `await_all(tasks)` those of a list", "uma `async fn` dá uma tarefa: `await tarefa` dá o resultado dela, e `await_all(tarefas)` os de uma lista"),
        ("the functions of records are built in: write `keys(x)`, `values(x)`, `entries(x)`... without `Object.`", "as funções dos registros são embutidas: escreva `keys(x)`, `values(x)`, `entries(x)`... sem `Object.`"),
        ("`async fn` needs a name, at the top level of the file: `async fn load(x) = ...`, then `await load(1)`", "`async fn` precisa de um nome, no nível mais alto do arquivo: `async fn carregar(x) = ...`, depois `await carregar(1)`"),
        ("to use the result of a task, write `await`: `result = await task`", "para usar o resultado de uma tarefa, escreva `await`: `resultado = await tarefa`"),
        ("to look for a pattern in a text, use `find_first(text pattern)`, `find_all` or `captures`: `rythme help regex`", "para procurar um padrão em um texto, use `find_first(texto padrao)`, `find_all` ou `captures`: `rythme help regex`"),
        ("a date is a record: `{{year: 2026 month: 12 day: 25}}`; `today()` and `now()` give the current one (`rythme help dates`)", "uma data é um registro: `{{year: 2026 month: 12 day: 25}}`; `today()` e `now()` dão a data atual (`rythme help dates`)"),
        ("JSON is built in: `parse_json(text)` and `to_json(value)`", "o JSON é embutido: `parse_json(texto)` e `to_json(valor)`"),
        ("there is no race and no time limit for tasks: `await task` waits until it is done (`http_get` gives an `Err` after 30 seconds)", "as tarefas não têm corrida nem tempo limite: `await tarefa` espera até ela terminar (`http_get` dá um `Err` depois de 30 segundos)"),
        ("{functions}... are built in: no `import`, no `use` (see `rythme help {topic}`)", "{functions}... são embutidas: sem `import`, sem `use` (veja `rythme help {topic}`)"),
        ("the built-in functions need no import: `rythme help builtins`", "as funções embutidas não precisam de import: `rythme help builtins`"),
        ("coming from Python? `rythme help python`", "vindo do Python? `rythme help python`"),
        ("describe your data with `type`: `type Point = Point(x y)`, or write a record: `{{x: 1 y: 2}}`", "descreva os seus dados com `type`: `type Ponto = Ponto(x y)`, ou escreva um registro: `{{x: 1 y: 2}}`"),
        // crates/rythme-vm/src/tasks.rs
        ("`{f}` expects a Task, the result of a call to an `async fn`, not {shown}", "`{f}` espera uma Task, o resultado da chamada de uma `async fn`, não {shown}"),
        ("define the function with `async fn`, then `await` what its call gives", "defina a função com `async fn` e depois faça `await` no que a chamada dela dá"),
        ("in the task awaited here", "na tarefa esperada aqui"),
        ("`{f}` expects a list of tasks, not {shown}", "`{f}` espera uma lista de tarefas, não {shown}"),
        ("the task was not finished after 1 second", "a tarefa não tinha terminado depois de 1 segundo"),
        ("the task was not finished after {seconds} seconds", "a tarefa não tinha terminado depois de {seconds} segundos"),
        ("this task was cancelled", "esta tarefa foi cancelada"),
        ("a cancelled task has no result; `await_for(task seconds)` gives an `Err` instead of an error", "uma tarefa cancelada não tem resultado; `await_for(tarefa segundos)` dá um `Err` em vez de um erro"),
        ("The call of an `async fn`; `await` gives its result, of this type.", "A chamada de uma `async fn`; `await` dá o seu resultado, deste tipo."),
        ("What `channel()` makes: values of this type go through it, from a task to another.", "O que `channel()` cria: por ele passam valores deste tipo, de uma tarefa para outra."),
        ("`{f}` expects a Channel, not {shown}", "`{f}` espera um Channel, não {shown}"),
        ("make it with `messages = channel()`, and give it to the tasks that use it", "crie-o com `mensagens = channel()`, e dê-o às tarefas que o usam"),
        ("`channel` expects how many values may wait in it, at least 1, not {shown}", "`channel` espera quantos valores podem esperar nele, pelo menos 1, não {shown}"),
        ("without a limit: `channel()`", "sem limite: `channel()`"),
        ("a function cannot go in a channel", "uma função não pode passar por um canal"),
        ("a task that still runs cannot go in a channel", "uma tarefa em curso não pode passar por um canal"),
        ("this value has too many values inside each other to go in a channel", "este valor tem demasiados valores uns dentro dos outros para passar por um canal"),
        ("send its result: `send(channel await task)`", "envie o seu resultado: `send(canal await tarefa)`"),
        ("this channel is closed", "este canal está fechado"),
        ("nothing more can be sent in it", "já não se pode enviar nada nele"),
        ("call `close` after the last `send`", "chame `close` depois do último `send`"),
        ("nothing can receive from it any more", "já nada pode receber dele"),
        ("start the task that receives before this `send`, or make the channel without a limit: `channel()`", "lance a tarefa que recebe antes deste `send`, ou crie o canal sem limite: `channel()`"),
        ("this waits forever: the channel is empty", "isto espera para sempre: o canal está vazio"),
        ("this waits forever: the channel is full", "isto espera para sempre: o canal está cheio"),
        ("a task stopped with an error:", "uma tarefa parou com um erro:"),
        ("nothing can send in it any more", "já nada pode enviar nele"),
        (r#"the task that sends calls `close(channel)` when it has finished;
it is started before this line, with `async fn`"#, r#"a tarefa que envia chama `close(canal)` quando terminou;
é lançada antes desta linha, com `async fn`"#),
        ("A channel: values go through it from a task to another while both run. `send` puts one in, `for x in channel` takes them one after the other, `close` says that no more will come. With a number, at most this many values wait in it: `send` then waits for some room.", "Um canal: por ele passam valores de uma tarefa para outra enquanto as duas correm. `send` põe um, `for x in canal` tira-os um após outro, `close` diz que não virão mais. Com um número, esperam nele no máximo tantos valores: `send` espera então que haja lugar."),
        ("Puts a copy of a value in a channel, for the task that receives from it. When the channel has a limit and is full, waits for some room. A function or a task that still runs cannot be sent, and nothing can be sent in a closed channel.", "Põe uma cópia de um valor num canal, para a tarefa que recebe dele. Quando o canal tem um limite e está cheio, espera que haja lugar. Não se pode enviar uma função nem uma tarefa em curso, e nada num canal fechado."),
        ("Takes the oldest value of a channel: `Some(value)`, or `None` when the channel is closed and empty. Waits when there is none yet. Each value is received once, by one task. To take them all, use `for x in channel`.", "Tira o valor mais antigo de um canal: `Some(valor)`, ou `None` quando o canal está fechado e vazio. Espera quando ainda não há nenhum. Cada valor é recebido uma vez, por uma só tarefa. Para os tirar todos, use `for x in canal`."),
        ("Says that no more value will be sent in a channel: those in it can still be received, then `for x in channel` ends and `receive` gives `None`. Closing it again does nothing.", "Diz que não será enviado mais nenhum valor num canal: os que lá estão ainda podem ser recebidos, depois `for x in canal` termina e `receive` dá `None`. Fechá-lo outra vez não faz nada."),
        ("`await_first` needs at least one task: the list is empty", "`await_first` precisa de pelo menos uma tarefa: a lista está vazia"),
        ("the answer is longer than {mb} MB", "a resposta tem mais de {mb} MB"),
        ("the program could not be loaded to run the task", "não foi possível carregar o programa para executar a tarefa"),
        ("an `async fn` cannot give a function as its result", "uma `async fn` não pode dar uma função como resultado"),
        // src/testing.rs
        (".", ","),
        ("the test returned `false`", "o teste devolveu `false`"),
        ("use `assert_eq(actual expected)` to see the values", "use `assert_eq(actual expected)` para ver os valores"),
        ("the test ended with {}", "o teste terminou com {}"),
        ("a test passes when it ends without error, and its value is not `false`, `Err(...)` or `None`", "um teste passa quando termina sem erro, e o valor dele não é `false`, `Err(...)` nem `None`"),
        (
            r#"No tests found. Write one like this:
  test "addition" = assert_eq(1 + 1 2)"#,
            r#"Nenhum teste encontrado. Escreva um assim:
  test "soma" = assert_eq(1 + 1 2)"#,
        ),
        ("Running {n} test(s)", "Executando {n} teste(s)"),
        ("Running {n} of {total} test(s)", "Executando {n} de {total} teste(s)"),
        ("Running {n} test(s) of {file}", "Executando {n} teste(s) de {file}"),
        ("Running {n} of {total} test(s) of {file}", "Executando {n} de {total} teste(s) de {file}"),
        ("{f} file(s), ", "{f} arquivo(s), "),
        ("{total} test(s): {passed} passed, {failed} failed", "{total} teste(s): {passed} passaram, {failed} falharam"),
        (", {left_out} left out by the filter", ", {left_out} deixado(s) de fora pelo filtro"),
        (", {broken} file(s) with errors", ", {broken} arquivo(s) com erros"),
        ("No test name contains {}.", "Nenhum nome de teste contém {}."),
        (" or ", " ou "),
        ("{red}✗{reset} {}: the file has errors, so its tests could not run", "{red}✗{reset} {}: o arquivo tem erros, então os testes dele não puderam rodar"),
        (
            r#"No file with tests in {}. Write a test in a `.ry` file like this:
  test "addition" = assert_eq(1 + 1 2)"#,
            r#"Nenhum arquivo com testes em {}. Escreva um teste em um arquivo `.ry` assim:
  test "soma" = assert_eq(1 + 1 2)"#,
        ),
        ("Failed tests:", "Testes que falharam:"),
        ("`{name}` needs {what}", "`{name}` precisa de {what}"),
        ("a part of the name of a test", "uma parte do nome de um teste"),
        ("a number, or `random`", "um número, ou `random`"),
        ("the seed must be a whole number of 0 or more, or `random`, not `{v}`", "a semente deve ser um número inteiro igual ou maior que 0, ou `random`, não `{v}`"),
        ("unknown option `{name}` for `rythme test`", "opção desconhecida `{name}` para `rythme test`"),
        (
            r#"
the options are: --filter NAME, --seed N, --watch, --sandbox, --format json (see `rythme help tests`)"#,
            r#"
as opções são: --filter NOME, --seed N, --watch, --sandbox, --format json (veja `rythme help tests`)"#,
        ),
        ("which file or folder? Example: rythme test my_tests.ry, or rythme test . for the files of this folder", "qual arquivo ou pasta? Exemplo: rythme test meus_testes.ry, ou rythme test . para os arquivos desta pasta"),
        ("Seed: {}", "Semente: {}"),
        (
            r#"
Watching {} file(s): the tests run again when one changes (Ctrl+C to stop)."#,
            r#"
Observando {} arquivo(s): os testes rodam de novo quando um deles muda (Ctrl+C para parar)."#,
        ),
        (
            r#"
{} changed: running the tests again
"#,
            r#"
{} mudou: executando os testes de novo
"#,
        ),
        // crates/rythme-vm/src/value.rs
        ("constructor", "construtor"),
        // playground/src/lib.rs
        ("✓ no problems found", "✓ nenhum problema encontrado"),
        ("✓ no errors, {n} warning(s)", "✓ nenhum erro, {n} aviso(s)"),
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
            r#"RYTHME EM UM MINUTO

O Rythme é uma linguagem simples, feita para ser lida: nomes para os
valores, funções, e mensagens que dizem como corrigir um erro. Os programas
são arquivos que terminam em .ry.

  # Um comentário
  nome = "mundo"                 # um nome para um valor
  print("Olá, {nome}!")          # {...} insere um valor em um texto
  nome = input("Nome? ")         # pergunta, e espera a resposta: um texto
  idade = int(input("Idade? "))  # um número: int o lê

  fn quadrado(x) = x * x         # uma função
  print(quadrado(4))             # 16

  total = 0
  for x in [1 2 3] do total += x # um laço: `total` muda a cada volta
  print(total)                   # 6

  [1 2 3 4]
    |> filter(is_even)           # ficar com os números pares
    |> map(quadrado)             # elevar cada um ao quadrado
    |> sum                       # somá-los
    |> print                     # 20

Execute:          rythme ola.ry
Verifique:        rythme check ola.ry
Teste código:     rythme          (modo interativo)

O Rythme ajuda você o tempo todo: cada erro diz onde está, por quê, e como
corrigi-lo. `rythme explain E003` explica um código de erro em detalhe."#,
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
            r#"SINTAXE

Valores
  42   -7   1_000_000            números inteiros (Int), de qualquer tamanho
  3.14   2.0                     números decimais (Float)
  "olá"   "total: {x}"           textos (Text); {...} insere um valor
  true   false                   booleanos (Bool)
  :ok   :error                   símbolos (Symbol): um nome usado como valor
  [1 2 3]                        listas; as vírgulas são opcionais, como no REBOL
  [1 -2]   [x - 1]               um espaço separa os valores: dois números, uma subtração
  {name: "Ada" age: 36}          registros
  Some(3)   None                 um valor que pode faltar (Option)
  Ok(3)   Err("ops")             um resultado que pode falhar (Result)
  1..5                           a lista [1 2 3 4 5]

Nomes
  x = 5                          um nome para um valor
  x = x + 1   x += 1             o nome recebe um novo valor (também -= *= /=)
  xs[0] = 9   p.age += 1         o mesmo para uma parte: outro nome guarda o seu valor
  [a b] = [1 2]                  desmontar um valor
  {name age} = person

Operadores
  + - * /   // (divisão inteira)   % (resto)   ** (potência)
  == != < <= > >=   and   or   not
  x |> f(y)                      o mesmo que f(x y): etapas da esquerda para a direita
  xs                             as etapas podem continuar, cada linha
    |> filter(is_even)           começando com |>
    |> sum
  person.name                    o campo name de um registro
  x.f(y)                         também o mesmo que f(x y), se x não tem campo f:
  xs.filter(is_even).len         chamadas encadeadas, da esquerda para a direita

Funções
  fn dobro(x) = x * 2            em uma linha, com =
  fn saudar(nome)                em várias linhas, terminada por `end`
    mensagem = "Olá {nome}"
    print(mensagem)              a última linha dá o resultado
  end
  fn price(p rate = 0.2) = ...   os últimos parâmetros podem ter um valor padrão
  fn(x) = x + 1                  uma função sem nome
  xs |> map(fn(x) = x * 2)       dada a outra função
  fn(x)                          em várias linhas, terminada por `end`
    print(x)
  end
  fn adult?(p) = p.age >= 18     um nome pode terminar com ?

Condições
  if x > 0 then print("positivo")          para fazer algo, ou nada
  if x > best then best = x                ou para dar um novo valor a um nome
  if x > 0 then "positivo" else if x == 0 then "zero" else "negativo"
  if x > 0 then                            em várias linhas, fechado com `end`
    print("positivo")
  else
    print("não positivo")
  end
  if not pronto then "esperar" else "ir"

Escolher pela forma
  match list
    [] -> "vazia"
    [x] -> "um elemento: {x}"
    [x ..rest] -> "{x}, e mais {len(rest)}"
  end

Percorrer uma lista
  for x in [1 2 3] do            para cada elemento
    print(x)
  end
  for [i x] in enumerate(xs) do print("{i}: {x}")   # em uma linha: sem `end`

Repetir enquanto uma condição é verdadeira
  while n > 0 do
    n -= 1
  end
  if n == 5 then break           sai do laço (de um for também)
  if n == 5 then continue        passa para a volta seguinte

Sair de uma função antes do fim
  return valor                   de todo modo, a última linha dá o resultado

Várias etapas dentro de uma expressão
  do
    a = 1
    a + 1
  end

Os seus próprios tipos
  type Shape = Circle(radius) | Rect(width height)

Tipos escritos no código (opcionais, verificados pelo rythme check)
  fn area(w: Int h: Int) -> Int = w * h
  total: Float = 0.0
  type Box(a) = Box(value: a)    um tipo que recebe um tipo: Box(Int), Box(Text)

Testes e outros arquivos
  test "dobro funciona" = assert_eq(dobro(2) 4)
  use geometry                   depois geometry.area(2)

Comentários
  # um comentário comum
  ## um comentário de documentação, acima de uma função ou de um tipo, mostrado por help(...)"#,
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
            r#"FUNÇÕES

Definir e chamar
  fn somar(a b) = a + b
  somar(2 3)                    # 5

Em várias linhas: a última expressão é o resultado
  fn descrever(n)
    tipo = if n % 2 == 0 then "par" else "ímpar"
    "{n} é {tipo}"
  end

Uma definição por caso (testadas em ordem)
  fn fib(0) = 0
  fn fib(1) = 1
  fn fib(n) = fib(n - 1) + fib(n - 2)

Um valor padrão para os últimos parâmetros
  fn greet(name greeting = "Hello") = "{greeting} {name}"
  greet("Ada")                   # "Hello Ada"
  greet("Ada" "Hi")              # "Hi Ada"
  fn box(w h = w) = w * h        # calculado em cada chamada que precisa dele

Com uma condição (uma guarda)
  fn sinal(n) if n < 0 = "negativo"
  fn sinal(0) = "zero"
  fn sinal(_) = "positivo"

As funções são valores
  dobro = fn(x) = x * 2
  [1 2 3] |> map(dobro)        # [2 4 6]
  [1 2 3] |> map(fn(x) = x + 1)

Os pipes se leem da esquerda para a direita
  "  Olá  " |> trim |> upper     # "OLÁ"
  x |> f(a b)    significa    f(x a b)

Estilo de método
  "olá".upper()                  # o mesmo que upper("olá")

Documentação
  ## Soma dois números.
  fn somar(a b) = a + b
  help(somar)                    # mostra "Soma dois números."

Recursão sem limite
  Quando a chamada recursiva é a última coisa que uma função faz, ela pode
  se repetir milhões de vezes:
  fn contagem(0) = print("Decolar!")
  fn contagem(n)
    print(n)
    contagem(n - 1)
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
            r#"LISTAS

  numbers = [3 1 2]
  numbers[0]                     # 3 (o primeiro; -1 é o último)
  len(numbers)                   # 3
  1..5                           # [1 2 3 4 5]
  [0 ..numbers]                 # [0 3 1 2]   (.. insere uma lista inteira)
  numbers + [9]                  # [3 1 2 9]
  [1 -2 numbers[0]]              # [1 -2 3]: um espaço separa os valores; x - 1 subtrai

Trabalhe com a lista inteira (sem precisar de laços)
  map(numbers fn(x) = x * 10)            # [30 10 20]
  filter(numbers fn(x) = x > 1)          # [3 2]
  fold(numbers 0 fn(acc x) = acc + x)  # 6
  sort(numbers)                           # [1 2 3]
  numbers |> each(fn(x) = print(x))       # mostra cada elemento

Percorrer uma lista, um elemento de cada vez
  for x in numbers do                     # o corpo é executado para cada elemento
    print(x)
  end
  for [i x] in enumerate(numbers) do print("{i}: {x}")

Acesso seguro (nunca um erro)
  first([])                      # None
  get(numbers 10)               # None

"Mudar" uma lista: você recebe uma lista nova, a antiga continua igual
  set_at(numbers 0 9)          # [9 1 2]
  insert_at(numbers 1 7)       # [3 7 1 2]
  remove_at(numbers -1)          # [3 1]
  copy = numbers
  copy[0] = 9                    # copy = set_at(copy 0 9)
  numbers                        # [3 1 2]

Pedaços de uma lista
  take_while(numbers fn(x) = x > 2)      # [3]
  chunks([1 2 3 4 5] 2)              # [[1 2] [3 4] [5]]
  windows([1 2 3] 2)                   # [[1 2] [2 3]]
  0..10 |> step_by(5)                     # [0 5 10]

Desmontar uma lista com padrões
  match numbers
    [] -> "empty"
    [first ..rest] -> "{first}, then {len(rest)} more"
  end

Todas as funções: rythme help builtins"#,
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
            r#"TEXTO

  name = "Ada"
  "Hello, {name}!"               # "Hello, Ada!"  ({...} insere qualquer expressão)
  "2 + 2 = {2 + 2}"              # "2 + 2 = 4"
  "a" + "b"   "age: " + 36       # "ab"   "age: 36"  (texto + número dá um texto)
  len("été")                     # 3 (caracteres, acentos incluídos)
  upper("abc")   lower("ABC")   trim("  x  ")
  split("a,b,c" ",")            # ["a" "b" "c"]
  join(["a" "b"] "-")          # "a-b"
  replace("2024" "4" "5")      # "2025"
  contains("hello" "ell")       # true
  text(42)                       # "42"
  text(3.14159 2)               # "3.14" (um número com 2 casas decimais)
  pad_left("7" 3 "0")          # "007"  (e pad_right: para alinhar colunas)
  char_code("A")   char(66)      # 65 e "B"
  int("42")                      # 42
  parse_int("x42")               # Err(...): uma conversão que não pode quebrar
  trim_start("  x")   trim_end("x  ")
  words("Hi, you!")              # ["Hi" "you"]
  equals_ignore_case("Ada" "ADA")          # true
  format_number(1234.5 2)       # "1,234.50"   (com "pt": "1.234,50")
  find_all("3 cats, 12 dogs" "[0-9]+")     # ["3" "12"]  (regex: rythme help regex)

Caracteres especiais: \n (nova linha), \t (tabulação), \r (retorno de carro),
\0 (caractere nulo), \" (aspas), \\ (barra invertida), \{ e \} (chaves, porque
{ começa uma inserção), \u{e9} (qualquer caractere pelo seu número Unicode: é)."#,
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
            r#"REGISTROS

Um registro agrupa valores com nome:
  ada = {name: "Ada" born: 1815}
  ada.name                       # "Ada"
  ada["name"]                    # "Ada"

Os registros nunca mudam: crie um novo a partir de um antigo
  older = {..ada born: 1816}    # os mesmos campos, `born` substituído
  older.born = 1817              # older = {..older born: 1817}

Desmontar
  {name born} = ada
  fn greet({name}) = "Hello {name}"

Funções úteis
  keys(ada)   values(ada)   contains(ada "name")   get(ada "x")   put(ada "x" 1)
  entries(ada)                   # [["name" "Ada"] ["born" 1815]]
  from_entries([["x" 1]])       # {x: 1}

Registros como dicionários
  counts = {apple: 2}
  put(counts "pear" 5)         # {apple: 2 pear: 5}
  map_values(counts fn(n) = n * 10)      # {apple: 20}
  group_by(["a" "b" "a"] fn(x) = x) |> map_values(len)   # {a: 2 b: 1}
  Para chaves que não são nomes (números, listas...), use um dicionário: rythme help dicts

JSON, o formato de dados da web
  parse_json(text)               # Ok(...): os objetos viram registros, os arrays listas
  to_json(value)                 # o texto, pronto para salvar com write_file"#,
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
            r#"DICIONÁRIOS E CONJUNTOS

Um dict (dicionário) dá um valor para cada chave. As chaves podem ser qualquer
valor, menos funções: números, textos, listas, registros... Elas ficam
sempre ordenadas, seja qual for a ordem em que foram adicionadas (já um registro
fica na ordem em que é escrito).
  ages = dict([["Alan" 41] ["Ada" 36]])
  ages                           # dict("Ada" => 36 "Alan" => 41)
  ages["Ada"]                    # 36 (um erro se a chave faltar)
  get(ages "Bob")               # None: uma Option, nunca um erro
  grid = dict([[[0 0] "start"]])   # uma lista como chave
  dict({x: 1})                   # a partir de um registro: dict("x" => 1)

Os dicionários nunca mudam: as funções dão um novo, rapidamente (em O(log n))
  put(ages "Bob" 20)           # adicionado (ou substituído)
  ages["Bob"] = 20               # ages = put(ages "Bob" 20)
  remove(ages "Ada")            # sem esta chave
  contains(ages "Ada")   len(ages)   keys(ages)   values(ages)   entries(ages)
  map_values(ages fn(n) = n + 1)
  filter(ages fn(name age) = age > 40)   # f recebe a chave e o valor
  for name age in ages do print(name age) end   # filter e reject também
  union(a b)                    # os dois; para uma chave nos dois, ganha o valor de b

Um conjunto guarda valores sem repetição, em ordem.
  s = set([3 1 3])             # set(1 3)
  contains(s 3)   push(s 5)   remove(s 1)   len(s)   values(s)   # values: uma lista
  union(a b)   intersection(a b)   difference(a b)   is_subset(a b)
  filter(s is_odd)   map(s fn(x) = x * 10)

Dicionários e conjuntos se comparam com == e <, e aparecem como dict(k => v ...)
e set(a b ...). `to_json` escreve um dicionário cujas chaves são todas textos
(ou todas símbolos) como um objeto, e um conjunto como um array;
`dict(parse_json(text)?)` lê um objeto de volta."#,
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
            r#"OS SEUS PRÓPRIOS TIPOS

Um tipo lista as formas possíveis de um valor:
  type Shape = Circle(radius) | Rect(width height) | Empty

  c = Circle(2.0)
  c.radius                       # 2.0

Trate cada forma com match
  fn area(shape) = match shape
    Circle(r) -> pi * r * r
    Rect(w h) -> w * h
    Empty -> 0
  end

Ou com uma definição por forma
  fn perimeter(Circle(r)) = 2 * pi * r
  fn perimeter(Rect(w h)) = 2 * (w + h)
  fn perimeter(Empty) = 0

Se você esquecer uma forma, `rythme check` diz qual.

Um tipo pode conter a si mesmo (árvores...):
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
            r#"MATCH E PADRÕES

`match` compara um valor com padrões, em ordem, e dá o resultado do primeiro
que serve:

  fn describe(x) = match x
    0 -> "zero"
    1 | 2 | 3 -> "small"
    n if n < 0 -> "negative"
    _ -> "big"
  end

Padrões
  42   "text"   true             exatamente este valor
  1..9   -5..-1   0.0..0.5       um número do primeiro ao segundo, os dois incluídos
  "Mr " + name                   um texto que começa com "Mr "; name é o resto
  x                              qualquer coisa, chamada x
  _                              qualquer coisa, ignorada
  Some(x)   Circle(r)            um construtor e o que ele contém
  []   [a b]    [first ..rest]  listas, pela forma
  {name age}                     um registro com estes campos
  p if condition                 um padrão e uma condição (guarda)
  a | b                          um padrão ou o outro

Os padrões funcionam em todo lugar em que se dá um nome:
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
            r#"OS ERROS SÃO VALORES (Option, Result, ?)

O Rythme não tem null nem exceções. Um valor que pode faltar é uma Option:
Some(value) ou None. Uma operação que pode falhar dá um Result: Ok(value) ou
Err(message). `rythme check` avisa quando um erro se perde.

  fn divide(a b) = if b == 0 then Err("division by zero") else Ok(a / b)

  match divide(10 2)
    Ok(x) -> print("result: {x}")
    Err(e) -> print("error: {e}")
  end

O operador ?: pegar o valor, ou parar e repassar o erro
  fn average(a b)
    x = parse_float(a)?          # se isto for Err(...), average o devolve
    y = parse_float(b)?
    Ok((x + y) / 2)            # o seu próprio valor vai em Ok(...)
  end
  print(unwrap(average("4" "8")))   # 6.0, ou para dizendo o motivo

Ferramentas rápidas
  unwrap_or(get(list 5) 0)     # o valor, ou um padrão
  unwrap(Some(3))                # 3 (para o programa com None ou Err)
  is_some(x)   is_none(x)   is_ok(x)   is_err(x)
  map(Some(2) fn(x) = x * 10)   # Some(20)
  ok_or(get(person "age") "no age")   # Err("no age") se faltar: pronto para ?
  and_then(x f)                 # mais uma etapa que pode falhar
  map_err(r fn(e) = "config: {e}")     # explicar melhor um erro

Para parar o programa inteiro: fail("message")."#,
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
            r#"LAÇOS, E AS FUNÇÕES QUE OS SUBSTITUEM

Um valor nunca muda no Rythme: `push(list 4)` dá uma lista nova, e a antiga
continua como está. Já um nome pode receber um novo valor, e um laço faz
isso uma vez depois da outra:

  total = 0
  for x in numbers do total += x * x    # total = total + x * x

  n = 27
  steps = 0
  while n != 1 do                       # enquanto a condição é verdadeira
    n = if n % 2 == 0 then n // 2 else 3 * n + 1
    steps += 1
  end

  fn first_negative(xs)
    for [i x] in enumerate(xs) do
      if x < 0 then return i            # sai da função na hora
    end
    -1
  end

Um laço cujo corpo vem depois de `do` na mesma linha está completo sem `end`.
Em uma linha, um ramo de um `if` também pode dar um valor a um nome:

  best = 0
  for x in numbers do
    if x > best then best = x
  end

`break` sai do laço mais próximo, e `continue` passa para a volta seguinte:

  for x in numbers do
    if x < 0 then continue
    if x > 100 then break
    print(x)
  end

Uma parte de um valor muda por um nome, e só esse nome muda:

  scores[0] = 9                         # scores = set_at(scores 0 9)
  game.player.score += 1
  ages["Ada"] = 36                      # ages = put(ages "Ada" 36)

Muitos laços são uma só função da biblioteca, que diz o que é feito em vez
de como é feito:

Um laço que transforma:   map(list f)
Um laço que seleciona:    filter(list f)
Um laço que acumula:      fold(list start f)   ou sum, product
Totais parciais:          scan(list start f)
Um laço que procura:      find, any, all, index_of, min_by, max_by
Um laço que para antes:   take_while(list f)

  total = numbers |> map(fn(x) = x * x) |> sum

O que continua valendo em todo lugar: uma função não pode mudar os nomes do
código que a chama. Ela devolve um valor, e quem a chamou o guarda. Uma
função que só usa os argumentos dela sempre dá o mesmo resultado para os
mesmos, o que torna os programas fáceis de ler, de testar, e confiáveis:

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
            r#"TESTES

Escreva os testes ao lado do seu código:
  fn double(x) = x * 2

  test "double of 2 is 4" = assert_eq(double(2) 4)

  test "several checks"
    assert_eq(double(0) 0)
    assert(double(-1) < 0 "should stay negative")
  end

Para executá-los:
  rythme test my_file.ry            os testes de um arquivo
  rythme test .                     de todos os arquivos .ry de uma pasta (e abaixo)
  rythme test . --filter double     só os testes cujo nome contém "double"
  rythme test . --watch             de novo a cada vez que um arquivo muda (Ctrl+C para)
  rythme test my_file.ry -- a b     com `args()` dando ["a" "b"]
  rythme test                       em um projeto: os arquivos dele com testes

Durante os testes, as expressões do nível mais alto como print(...) não são
executadas: as definições são carregadas, depois cada teste roda. (Um laço ou um
`if` que muda um nome é executado, sem mostrar nada, a não ser que use `input`,
`sleep`, `exit`, arquivos ou a web.) Um teste passa se termina
sem erro e o valor dele não é false, Err(...) nem None. O resumo dá as contagens
e o tempo; o código de saída é 0 quando todos os testes passam.

Testes de propriedades: verifique que algo vale para muitos valores
  test "reversing twice gives the list back" =
    check_all(fn(l) = reverse(reverse(l)) == l lists_of(ints()))

Geradores: ints(min max), floats(min max), texts(max_length), bools(),
lists_of(generator max_length), one_of(list), records_of({x: ints() y: texts()}).
`sample(generator)` mostra o que um deles dá. Quando um valor torna a
propriedade falsa, ele é simplificado (shrinking) e mostrado com a semente que
o gerou: os mesmos valores voltam a cada execução, e `--seed N` testa outros
(`--seed random` escolhe uma)."#,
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
            r#"EXERCÍCIOS

O Rythme vem com 36 exercícios graduados para um primeiro curso, dos primeiros
valores até recursão, listas, registros, tipos, Option, Result e testes, e
depois seis sobre inteligência artificial (31 a 36: vetores, estatística, um
neurônio, descida do gradiente, vizinhos mais próximos, minimax). Cada um é um
arquivo com um enunciado, dicas, as funções a escrever e os testes delas.

  rythme exercise list              os exercícios, de ★☆☆ (fácil) a ★★★
  rythme exercise start 7           copia o exercício 7 para a pasta atual
  rythme exercise check 07-recursao.ry
                                    roda os testes dele, e diz o que fazer em seguida

No arquivo, substitua cada fail("a fazer") pelo seu código; não mude os testes.
`rythme test arquivo.ry` também roda os testes. Os exercícios seguem o idioma
das mensagens (`rythme --lang pt exercise start 7`); a pasta docs/exercises do
repositório do Rythme os tem em inglês e em francês."#,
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
            r#"VÁRIOS ARQUIVOS

Para ler e escrever arquivos a partir de um programa: rythme help system.

  # geometry.ry
  ## Area of a rectangle.
  fn area(w h) = w * h
  fn _check(x) = x >= 0          # privado: começa com `_`

  # main.ry
  use geometry                    # o arquivo geometry.ry, ao lado de main.ry
  print(geometry.area(2 3))      # 6

`use geometry` dá as definições de geometry.ry pelo nome dele:
`geometry.area`, `geometry.Circle(1)`, e em um `match`, `geometry.Circle(r)`.
Assim você sempre vê de onde vem um nome. Um arquivo em uma pasta:
`use shapes/circle`, depois `circle.perimeter(1)`. Outro nome:
`use geometry as geo`, depois `geo.area(2 3)`. Os nomes que começam com `_` ficam
privados no próprio arquivo.

O caminho é relativo à pasta do arquivo que contém `use`. Cada arquivo roda uma
só vez. O Rythme diz qual arquivo define um nome que você esqueceu de usar.

Forma antiga: `use "geometry.ry"` (com aspas) dá as definições dele diretamente,
como `area(2 3)`; prefira `use geometry`."#,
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
            r#"ARQUIVOS E O SISTEMA

Toda função que mexe com o sistema devolve um Result: Ok(...), ou
Err(message) com uma mensagem que diz o que deu errado.

Arquivos e pastas (os caminhos relativos começam na pasta atual)
  read_file("notes.txt")         # Ok("...") ou Err("arquivo não encontrado: notes.txt")
  unwrap(write_file("out.txt" "hi"))       # substitui o conteúdo
  unwrap(append_file("log.txt" "done\n"))  # acrescenta no fim
  file_exists("notes.txt")       # true ou false
  file_info("notes.txt")         # Ok({is_folder: false size: 11}), em bytes
  list_folder(".")               # Ok(["notes.txt" "photos"]), em ordem
  unwrap(create_folder("backup/2024"))     # com as pastas que faltam em volta
  delete_file("old.txt")         # Ok(()); nunca uma pasta
  copy_file("a.txt" "b.txt")     # ou uma pasta; move_file a move ou renomeia
  find_files("." "*.txt")        # Ok(["a.txt" "2024/b.txt"]), em todos os níveis
  read_bytes("cat.png")          # Ok([137 80 ...]); write_bytes os escreve
  current_folder()               # Ok("/home/ada"); temp_folder() cria uma nova

Outros programas (rythme help other_languages)
  run("git log -3")              # Ok(o que ele escreveu) ou Err(mensagem)
  ask("mean.py" [1 2 3])         # envia e recebe valores em JSON

Caminhos que funcionam no Linux, no macOS e no Windows
  join_path(["data" "notes.txt"])       # "data/notes.txt"
  split_path("/home/ada/notes.txt")      # ["/" "home" "ada" "notes.txt"]
  split_path("C:\\Users\\ada")           # ["C:\\" "Users" "ada"]

A linha de comando: rythme tool.ry --verbose --name=Ada notes.txt
  args()                         # ["--verbose" "--name=Ada" "notes.txt"]
  options()                      # Ok({args: ["notes.txt"] verbose: true name: "Ada"})
  opts = unwrap(options())
  name = unwrap_or(get(opts "name") "World")   # uma opção que pode faltar
  env("HOME")                    # Some("/home/ada") ou None

A entrada padrão: rythme count.ry < names.txt
  input("Name? ")                # uma linha
  input_lines()                  # Ok(["Ada" "Alan"]): todas as linhas até o fim

Códigos de saída, para os scripts que executam o seu programa
  0    tudo correu bem (também no fim do programa)
  1    um erro no programa: sintaxe, verificação, durante a execução, teste que falhou
  2    um uso errado do comando (comando ou opção desconhecida)
  101  um erro interno do Rythme (um bug, para informar)
  exit(code)                     # para agora com este código, de 0 a 255

No playground, no navegador, não há arquivos nem entrada: estas funções
dão Err("... is not available in the browser ...")."#,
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
            r#"PROJETOS E PACOTES

  rythme new hello        # uma pasta hello/ com um projeto novo:
                          #   rythme.toml, src/main.ry, src/saudacao.ry,
                          #   tests/saudacao_test.ry, README.md, .gitignore,
                          #   AGENTS.md (para os assistentes de IA)
  cd hello
  rythme run              # executa o programa: o `entry` do rythme.toml
  rythme run -- a b       # o mesmo, com os argumentos a e b
  rythme test             # executa os arquivos com testes de src/ e tests/
  rythme check            # verifica todos os arquivos; também `rythme fmt`, `rythme doc`
  rythme build            # cria um programa para distribuir

O rythme.toml descreve o projeto:

  name = "hello"
  version = "0.1.0"
  entry = "src/main.ry"
  rythme = "4.1"          # o Rythme mais antigo que pode rodá-lo (opcional)

  [dependencies]
  mathlib = { git = "https://github.com/someone/mathlib", tag = "v1.0.0" }
  tools = { path = "../tools" }
  plot = { version = "^1.2.0" }

Uma dependência vem do git, em uma `tag` ou em um `commit`, de uma pasta,
ou de um registro (uma faixa de versões: `rythme help packages`).
`rythme install` baixa as dependências e escreve o rythme.lock, o commit ou a
versão exata de cada uma: mantenha-o com o projeto, para que todos recebam o
mesmo código. Depois:

  use mathlib/vectors       # o arquivo src/vectors.ry de mathlib
  use mathlib               # o programa dele, o `entry` do rythme.toml dele
  use hello/saudacao        # um arquivo do próprio projeto, a partir de tests/

Um arquivo ao lado daquele que contém `use` vem primeiro. Os pacotes baixados
ficam guardados em ~/.rythme/packages (ou RYTHME_HOME/packages). Encontrar pacotes
pelo nome e compartilhar os seus: `rythme help packages`."#,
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
            r#"DATAS E HORAS

Uma data é um registro: {year month day}, com hour, minute e second para um
momento do dia, e offset (minutos à frente do UTC) quando ele é conhecido.
  today()                        # {year: 2026 month: 10 day: 18}
  now()                          # {year: 2026 ... hour: 14 minute: 5 second: 9 offset: 120}
  birthday = {year: 1815 month: 12 day: 10}
  birthday.year                  # 1815

Para texto e de volta, no formato ISO 8601
  parse_date("2024-02-29")       # Ok({year: 2024 month: 2 day: 29})
  parse_date("2024-02-30")       # Err("... fevereiro de 2024 ...")
  parse_date("2024-02-29T13:05:00+01:00")    # com hora e deslocamento
  format_date({year: 2024 month: 2 day: 29 hour: 9})   # "2024-02-29T09:00:00"

Cálculos de calendário (anos bissextos e tamanhos dos meses incluídos)
  add_days({year: 2024 month: 2 day: 28} 1)     # {year: 2024 month: 2 day: 29}
  add_seconds(now() 3600)       # daqui a uma hora
  days_between(today() {year: 2027 month: 1 day: 1})   # dias que faltam
  seconds_between(a b)          # negativo quando b vem antes de a
  day_of_week(today())           # 1 = segunda-feira ... 7 = domingo
  days_in_month(2023 2)         # 28
  is_leap_year(2000)             # true
  is_date({year: 2023 month: 2 day: 29})   # false

Uma data que não existe para as funções com E023, que diz por quê.
O deslocamento local vem do sistema (UTC quando ele não informa); time()
dá os segundos desde 1970 como Float, para medir durações."#,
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
            r#"REGEX: BUSCAR COM UM PADRÃO

Uma regex (expressão regular) descreve pedaços de texto: "[0-9]+" quer dizer
"um algarismo ou mais". O Rythme lê as regex comuns, e uma busca nunca leva
mais que (tamanho do texto) × (tamanho da regex).

  matches("2024" "[0-9]+")                  # true: o texto INTEIRO corresponde
  find_first("tel: 06 12" "[0-9]+")         # Some("06"): o primeiro pedaço
  find_all("3 cats, 12 dogs" "[0-9]+")      # ["3" "12"]
  split_by("a, b;c" "[,;] *")               # ["a" "b" "c"]
  replace_all("a cat" "\\b\\w" upper)      # "A Cat" (uma função para cada pedaço)
  replace_all("29/02/2024" "(\\d+)/(\\d+)/(\\d+)" "$3-$2-$1")   # "2024-02-29"
  captures("2024-02" "([0-9]+)-([0-9]+)")   # Some(["2024-02" "2024" "02"])
  named_captures("2024-02" "(?<year>[0-9]+)-(?<month>[0-9]+)")
                                             # Some({year: "2024" month: "02"})

O que uma regex pode dizer
  abc          estes caracteres, nesta ordem
  .            qualquer caractere, menos uma quebra de linha
  [abc]        um destes caracteres; [a-z] um de a a z; [^0-9] qualquer outro
  \d \w \s     um algarismo (0-9); uma letra (acentos incluídos), um algarismo ou _; um espaço
  \D \W \S     qualquer outra coisa
  \b           a borda de uma palavra
  ^  $         o início e o fim do texto
  x|y          x ou y
  (...)        um grupo: para repeti-lo, ou para capturar o texto dele ($1, `captures`)
  (?:...)      um grupo que não captura nada; (?<name>...) um grupo com nome
  x*  x+  x?   x zero vezes ou mais, uma vez ou mais, zero ou uma vez (o mais longo)
  x{3}  x{2,5}  x{2,}    3 vezes, de 2 a 5 vezes, 2 vezes ou mais
  x*?  x+?     o mais curto em vez do mais longo
  (?i)         no início: letras maiúsculas e minúsculas contam como iguais

Escrever uma regex em um texto do Rythme
  A barra invertida se escreve duas vezes: "\\d+" é a regex \d+. As chaves se
  escrevem \{ e \}: "[0-9]\{4\}" é a regex [0-9]{4}. Para o próprio sinal,
  coloque-o entre colchetes: "[.]" é um ponto, "[(]" um parêntese, "[$]" um cifrão.

Um erro em uma regex para o programa com E026, que mostra onde ele está;
quando a regex está escrita no código, `rythme check` o encontra antes."#,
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
            r#"O MODO INTERATIVO

Execute `rythme` sem arquivo. Digite uma expressão e veja o valor dela:
  ry> 1 + 2
  3
As definições são mantidas de uma linha para a outra. Se uma linha não estiver
terminada (parêntese aberto, bloco sem `end`...), ela continua na linha seguinte.

Comandos
  :help           esta ajuda             :quit          sair (ou Ctrl-D)
  :doc map        ajuda sobre um nome    :load f.ry     carregar um arquivo
  :reset          esquecer tudo          :lang pt       mudar o idioma (en, fr, es, de, pt, zh, it, ja)
  :learn          visita guiada          :explain E003  explicar um erro
  :steps fib(4)   mostrar o cálculo passo a passo
  :names          os nomes definidos até agora
Depois de uma mudança em geometry.ry, digite `use geometry` de novo: ele é lido
outra vez.
A tecla Tab completa os nomes."#,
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
            r#"FORMATAÇÃO: rythme fmt

`rythme fmt` dá ao código o layout oficial do Rythme: todo programa fica com a
mesma cara, e ninguém precisa discutir sobre espaços.

  rythme fmt hello.ry            formatar um arquivo (ele é reescrito)
  rythme fmt .                   todos os arquivos .ry de uma pasta e das subpastas
  rythme fmt --check .           só verificar: lista os arquivos a formatar e
                                 falha (código de saída 1) se houver algum, para CI
  rythme fmt - < hello.ry        lê o código, escreve o resultado

O estilo
  - 2 espaços por nível de indentação
  - espaços em volta dos operadores: x = a + b * 2   xs |> map(f)   n -> n * 2
  - nenhum dentro de parênteses ou em volta de ..: f(x)   [1 2]   {name: "Ada"}   1..10
  - um pipeline escrito em várias linhas: uma etapa por linha
      total = prices
        |> filter(fn(p) = p > 10)
        |> sum
  - um tipo escrito em várias linhas: uma variante por linha
      type Shape =
        | Circle(radius)
        | Rect(width height)
  - sem vírgulas entre os elementos, como no REBOL: [1 2]   f(a b)   print(x y);
    um espaço os separa: [x -1] são dois valores, [x - 1] um só
  - uma função escrita em uma linha fica em uma linha:
      xs |> map(fn(x) = x * 2)
    em várias linhas, as instruções dela vão um nível mais fundo que `fn`
  - uma instrução por linha (sem `;`), e `end` em uma linha própria
  - uma linha em branco em volta de uma definição escrita em várias linhas;
    nunca duas linhas em branco seguidas
  - todo comentário é mantido; os comentários no fim de linhas consecutivas
    são alinhados

As quebras de linha são mantidas onde a linguagem permite escolher, e as linhas
longas ficam como foram escritas. O formatador nunca muda o que um programa faz:
um arquivo com um erro de sintaxe é deixado como está, e o erro é mostrado."#,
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
            r#"DOCUMENTAÇÃO: rythme doc

`rythme doc` escreve a documentação do seu código a partir dos comentários `##`,
dos tipos e das definições das funções.

  rythme doc geometry.ry         Markdown na tela
  rythme doc .                   todos os arquivos .ry de uma pasta e das subpastas
  rythme doc --html geometry.ry  uma página web, que não precisa de mais nada
  rythme doc . --out doc.html    escrito em um arquivo (.html dá a página web)

Escreva um comentário `##` logo acima do que ele documenta:

  ## Shapes and their areas.      <- no topo, seguido de uma linha em branco:
                                     descreve o arquivo inteiro
  ## A shape to draw.
  type Shape = Circle(radius) | Rect(width height)

  ## The area of a shape. See `len` and `area`.
  fn area(Circle(r)) = pi * r * r
  fn area(Rect(w h)) = w * h

O que é escrito
  - para cada arquivo: a descrição, os arquivos que ele usa (documentados
    também), os tipos, as funções (a primeira linha de cada definição), os
    valores e os nomes dos testes
  - os nomes que começam com `_` ficam de fora: eles ficam dentro do arquivo
  - um nome entre crases em um comentário, como `area` ou `len(list)`, vira um
    link para a documentação dele; depois de `use geometry`, `geometry.area`
    leva a `area` em geometry.ry; as funções embutidas citadas assim são
    explicadas no fim
  - os títulos ficam no idioma das mensagens (`--lang pt`)

Em um comentário, uma linha `##` vazia começa um novo parágrafo, e as linhas que
começam com `- ` formam uma lista."#,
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
            r#"PASSO A PASSO: rythme steps

`rythme steps` mostra como um programa calcula os seus valores, uma etapa de
cada vez: cada chamada é substituída pelo corpo da sua função, com os valores
dos argumentos no lugar, até sobrar só o resultado.

  rythme steps fib.ry              cada definição e expressão do arquivo
  rythme steps fib.ry "fib(4)"     uma expressão, depois das definições do arquivo
  rythme steps fib.ry --max 50     mostrar no máximo 50 etapas de cada expressão
  rythme steps fib.ry --width 80   cortar as linhas com mais de 80 caracteres

Com  fn fib(n) = if n < 2 then n else fib(n - 1) + fib(n - 2)

  fib(3)
    → fib(2) + fib(1)
    → fib(1) + fib(0) + fib(1)
    → 1 + fib(0) + fib(1)
    → 1 + 0 + fib(1)
    → 1 + fib(1)
    → 1 + 1
    → 2

Uma etapa é uma chamada ou uma operação. O corpo de uma função chamada é
mostrado já simplificado o máximo possível sem chamar outra função. As funções
embutidas (e as funções de outros arquivos) dão o resultado em uma etapa. O que
o programa mostra aparece entre as etapas. Depois das etapas mostradas (200 por
padrão), o resto é calculado sem ser mostrado.

O código que repete, muda nomes ou usa `return` é seguido linha por linha:
depois de `•`, cada volta de um laço (ou uma chamada); abaixo, o que fazem as
suas linhas, com os valores do momento. Em um `while`, `•` mostra a condição.

  for x in [1 2] do total += x
    • x = 1
      → total = 1
    • x = 2
      → total = 3
    → ()

No modo interativo: :steps fib(4). No playground: o botão Steps.
Em francês: rythme etapes."#,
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
            r#"O RYTHME NO SEU EDITOR

O Rythme ajuda também dentro do editor: problemas enquanto você digita, a
documentação de uma função sob o mouse (com a assinatura deduzida do código,
como `fn area(side: Int|Float) -> Int|Float`), autocompletar, os parâmetros de
uma chamada, ir para a definição, referências, renomear, correções rápidas de
erros de digitação, formatação como `rythme fmt`, os tipos dos nomes quando são
certos (e as assinaturas das funções), cores que seguem o que cada nome é,
"Run" e "Run test" acima do código, os nomes de todo o espaço de trabalho,
dobra de código. Isso é o servidor de linguagem, que o editor inicia sozinho:
  rythme lsp

VS Code
  a extensão em editors/vscode: cores, snippets e o servidor de linguagem.
  Configurações: rythme.path (o programa), rythme.language (en, fr, es, de, pt, zh, it, ja ou auto).

Neovim, Helix, Zed, Emacs, Sublime Text, Kate...
  todo editor que fala o Language Server Protocol: diga a ele para iniciar
  `rythme lsp` para os arquivos .ry. Configurações prontas: editors/README.md
  ("Run" e "Run test" nomeiam os comandos rythme.runFile, rythme.testFile e
  rythme.runTest, que o editor executa: veja editors/README.md)

Zed
  a extensão em editors/zed: cores e o servidor de linguagem.

Cores no Neovim, no Helix e no Zed
  a gramática Tree-sitter em editors/tree-sitter-rythme (veja editors/README.md).

O idioma das mensagens segue o do editor, a não ser que `--lang` (en, fr, es, de, pt, zh, it, ja)
ou RYTHME_LANG o escolha: rythme --lang pt lsp"#,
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
            r#"VINDO DO RUBY

O Rythme mantém a facilidade do Ruby, com uma só forma de escrever cada
coisa, e valores que nunca mudam (`xs << 4` é `xs = push(xs 4)`): sem nil,
sem exceções.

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

Igual ao Ruby
  métodos         xs.sum   name.upper   xs.first(2)   xs.filter(is_even).len
  nomes com ?     fn adult?(p) = ...   adult?(ada)
  símbolos        :ok   :error (comparados com ==, usados em match)
  for             for x in xs do ... end
  textos          "Hello {name}"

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
  a[0] = 9, a[0] += 1                 o mesmo; b, dado antes por b = a, guarda o seu valor
  xs << 4                             xs = push(xs 4)
  return x                            return x, ou só x na última linha
  nil                                 None, e Some(x) para um valor
  raise / rescue                      Err(message) e Ok(x), repassados com ?
  case x when ... end                 match x ... end, um caso por linha
  class                               registros {name: "Ada"} e tipos
  { ada: 36 }                         dict([[:ada 36]]) ou {ada: 36}

O Rythme 3.0 removeu as formas do Ruby que aceitava até então e que faziam
o que outra forma já faz (blocos, chamadas sem parênteses, unless, #{}):
cada uma é um erro (E028) que mostra o que escrever, e `rythme fix` as
reescreve.

Como x.name funciona
  x.name lê o campo `name` de um registro; quando x não tem esse campo, ele
  chama a função `name` com x: xs.sum é sum(xs), xs.first(2) é
  first(xs 2), o mesmo que xs |> first(2). Uma cadeia pode continuar por
  várias linhas, cada uma começando com `.`.

Os nomes Ruby removidos no Rythme 2.0 (rythme fix escreve os novos)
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

Quando ? faz parte de um nome
  adult?(ada), fn adult?(p): logo depois de um nome, antes de `(`. adult? sem
  `(`: quando uma função assim está definida com fn no arquivo. Senão, value?
  é o ? que para em None ou Err, e (value)? sempre é."#,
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
            r#"VINDO DO PYTHON

Muita coisa continua igual: for, while, as listas, input, len, sum. Quatro
diferenças:

  - um bloco termina com `end`, e não com a sua indentação;
  - nenhuma função muda um valor: xs = push(xs 4), e não xs.append(4);
  - 1..5 inclui o 5, ao contrário de range(1, 5);
  - sem exceções: o que pode falhar dá Ok(valor) ou Err(mensagem).

  fn cumprimentar(nome)          # def cumprimentar(nome):
    if nome == "" then
      print("Quem é você?")
    else
      print("Olá, {nome}!")      # print(f"Olá, {nome}!")
    end
  end
  for nome in ["Ada" ""] do cumprimentar(nome)

A linguagem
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
  x is None                      x == None (um valor presente é Some(x))
  True, False                    true, false
  try/except, raise              match com Ok(x) e Err(e), e ? para repassar
  break, continue                o mesmo, em um for ou um while
  class                          registros {nome: "Ada"} e tipos
  import math, csv, json         nada: as funções deles são embutidas
  import loja                    use loja, depois loja.f(x)
  if __name__ == "__main__":     nada: um programa roda desde a primeira linha
  """docstring"""                ## comentário, acima da função

Valores e funções
  f"{x:.2f}", f"{n:>8}"          text(x 2), format(n ">8")
  str(n), int(s), float(s)       text(n), int(s), float(s); parse_int(s)
                                 dá Ok(42) ou Err(mensagem)
  print(x, end="")               print escreve uma linha: monte o texto antes
  s.upper(), s.strip()           upper(s), trim(s)
  s.split(","), ", ".join(xs)    split(s ","), join(xs ", ")
  xs[-1], xs[1:3]                xs[-1], slice(xs 1 3)
  xs[0] = 9, d[k] = v            o mesmo (p.x = 3 e += também), com uma diferença:
  ys = xs, depois xs[0] = 9      ys guarda o seu valor: só o nome xs muda
  for p in ps: p.hp -= 1         for [i p] in enumerate(ps) do ps[i].hp -= 1
  sorted(xs), sorted(xs, key=f)  sort(xs), sort_by(xs f)
  {}, {"Ada": 36}                dict(), dict([["Ada" 36]])
  del d[k]                       d = remove(d k)
  d.get(k, 0), k in d            unwrap_or(get(d k) 0), contains(d k)
  for k, v in d.items():         for k v in d do ... end
  random.randint(1, 6)           random(1 6)
  json.loads, json.dumps         parse_json (um Result), to_json
  open(p).read()                 read_file(p) (um Result)
  subprocess.run(["ls"])         run(["ls"]) (um Result)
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
            r#"VINDO DO JAVASCRIPT

O Rythme parece JavaScript moderno sem as suas armadilhas: nenhuma função
muda um valor (`push` dá um novo array), não há null, nem
undefined, nem exceções, e == nunca converte. O que você escreve todo dia
tem um equivalente curto:

  names = ["Ada" "Grace" "Alan"]
  names.each(fn(n) = print("Hi {n}!"))

  [3 1 2]
    .filter(fn(x) = x > 1)
    .map(fn(x) = x * 10)
    .sort()                      # [20 30]

  person = {name: "Ada" langs: ["fr"]}
  older = {..person age: 36}    # {...person, age: 36}

A linguagem
  let x = 1, const x = 1         x = 1 (sem palavra-chave; x = 2 o muda depois)
  x => x * 2                     fn(x) = x * 2
  `Hi ${name}!`                  "Hi {name}!" (sem `$`)
  a === b                        a == b (nunca converte: 1 == "1" é false)
  c ? a : b, if/else             if c then a else b (else é opcional)
  switch                         match value ... end, um caso por linha
  null, undefined                None, ou Some(x)
  try/catch, throw               Ok(x) ou Err(message), e ? para repassá-lo
  async function, await          async fn, await (tarefas em outros núcleos)
  Promise.all(ps)                await_all(tasks)
  Promise.race(ps)               await_first(tarefas)
  um limite, AbortController     await_for(tarefa segundos), cancel(tarefa)
  [...xs, 3], {...a, b: 2}       [..xs 3], {..a b: 2}
  a?.b?.c                        dig(a ["b" "c"])
  a.b ?? 0                       unwrap_or(get(a "b") 0)
  function f(x, y = 2)           fn f(x y = 2) = ...
  {...a, [k]: v}                 put(a k v)
  a[0] = 9, p.age += 1           o mesmo; b, dado antes por b = a, guarda o seu valor
  s.replace(/[0-9]+/g, "")       replace_all(s "[0-9]+" "") (veja rythme help regex)
  import { f } from "./geo.js"   use geo, depois geo.f(x)
  class, new, this               registros {name: "Ada"} e tipos:
                                 type Shape = Circle(r) | Square(s)
  for (const x of xs) { ... }    for x in xs do ... end
  while (c) { ... }              while c do ... end
  x += 1                         x += 1
  xs.push(x), xs.sort()          xs = push(xs x), xs = sort(xs): valores novos
  return x                       return x, ou só x na última linha
  break, continue                o mesmo, em um for ou um while

Métodos são funções
  xs.map(f) é map(xs f), e as duas formas se escrevem em Rythme: x.name(...)
  chama a função `name` com x primeiro. Os nomes do Rythme estão em
  snake_case, e um nome JavaScript leva ao nome Rythme: findLast responde
  "você quis dizer `find_last`?". Os mais usados:

  Math.floor, ceil, round, trunc floor, ceil, round, int
  Math.max(...xs), Math.min      max(xs), min(xs)
  Math.random()                  random(), random(1 6), random_seed(n)
  Math.atan2(y, x), Math.log2(x) atan(y x), log(x 2)
  parseInt, parseFloat           parse_int, parse_float (um Result, nunca NaN)
  n.toFixed(2)                   text(n 2)
  s.length, a.length             len(s), len(a)
  s.toUpperCase(), s.trim()      upper(s), trim(s)
  s.includes(x), startsWith      contains, starts_with
  s.padStart(3, "0")             pad_left(s 3 "0")
  s.replace, s.replaceAll        replace_first, replace
  s.split(","), a.join(", ")     split(s ","), join(a ", ")
  a.find, findIndex, findLast    find, find_index, find_last (uma Option)
  a.some(f), a.every(f)          any, all
  a.reduce(f, init)              fold(a init f)
  a.flat(), a.flatMap(f)         flatten, flat_map
  a.toSorted(), a.toReversed()   sort, reverse
  a.at(-1)                       get(a -1) (uma Option), last(a)
  Object.keys, values, entries   keys, values, entries
  new Map(), get, set            dict(), get(d k), put(d k v)
  new Set(a), s.has(x)           set(a), contains(s x)
  JSON.parse, JSON.stringify     parse_json (um Result), to_json
  new URL(s)                     parse_url(s) (um Result)
  new URLSearchParams(s)         parse_query(s), format_query(record)
  crypto.randomUUID()            uuid()
  setTimeout                     sleep(seconds)
  fetch(url)                     http_get(url), http_post(url body)
  fetch(url, {method: "PUT"})    http_request("PUT" url)
  execFileSync("ls", ["-l"])     run(["ls" "-l"])
  console.log, console.error     print, print_error

Toda a biblioteca padrão do JavaScript, com o que falta de propósito e por
quê: docs/javascript.md no código-fonte do Rythme; no site do Rythme, a
página de cada função diz o que o JavaScript escreve para ela."#,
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
            r#"E001 — Erro de sintaxe

O código não segue a gramática do Rythme neste lugar. A mensagem diz o que era
esperado. Causas frequentes:
  - falta um `)`, um `]` ou uma `}`
  - falta `then` ou `else` em um `if`, ou o `end` de um bloco
  - chaves { } usadas para um bloco (o Rythme usa uma nova linha e `end`)
  - uma palavra-chave de outra linguagem (let, def, elif, null...)

Errado:  if x > 0 { print(x) }
Certo:   if x > 0 then print(x) else print("not positive")"#,
        ),
        (
            r#"E002 — Text never closed

A text starts with " and must end with " on the same text. A `{` inside a
text starts an insertion and must be closed by `}`.

Wrong:   print("hello)
Right:   print("hello")
To write a brace in a text: "\{not inserted\}""#,
            r#"E002 — Texto nunca fechado

Um texto começa com " e deve terminar com " no mesmo texto. Uma `{` dentro de
um texto começa uma inserção e deve ser fechada por `}`.

Errado:  print("hello)
Certo:   print("hello")
Para escrever uma chave em um texto: "\{não inserido\}""#,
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
            r#"E003 — Nome desconhecido

Este nome não está definido neste lugar. Verifique a grafia (letras maiúsculas
e minúsculas são diferentes), e se o nome está definido antes de ser usado.
Dentro de uma função, os parâmetros e os nomes definidos acima são visíveis, e
as funções locais escritas uma logo depois da outra se enxergam; no nível mais
alto, todas as funções são visíveis em todo lugar.

Errado:  print(lenght([1 2]))
Certo:   print(len([1 2]))

Um texto fica entre aspas, e o nome de um valor começa com letra minúscula: as
maiúsculas são para os tipos e os seus casos.

Errado:  print(Zoe)              MAX = 3
Certo:   print("Zoe")            max_size = 3

O Rythme sugere o nome existente mais parecido, quando há um, e o arquivo que o
define, quando é outro arquivo da pasta:

  use geometry                   # depois
  print(geometry.area(2))        # e não area(2)

Um nome que começa com `_` é privado do seu arquivo: outros arquivos não podem usá-lo."#,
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
            r#"E004 — Número errado de argumentos

A função é chamada com mais ou menos valores do que ela recebe. Lembre-se de que
com `|>` o valor da esquerda é o primeiro argumento.

Errado:  fn add(a b) = a + b
         add(1)
Certo:   add(1 2)
Também certo:  1 |> add(2)

Um parâmetro com um valor padrão pode faltar:
  fn add(a b = 10) = a + b
  add(1)                         # 11

`rythme help NOME` mostra como chamar uma função embutida."#,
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
            r#"E005 — Tipo de valor errado

A operação não funciona com este tipo de valor.

Errado:  "3" * 2                  ("3" é um texto)
Certo:   int("3") * 2             (convertê-lo primeiro)
Errado:  "adult: " + true
Certo:   "adult: {true}"          (inserir o valor no texto)

Só `+` junta um texto e um número, em um texto: "age: " + 36 é "age: 36",
e "1" + 1 é "11". Por isso, "Total: " + a + b cola a, depois b: para somá-los
primeiro, escreva "Total: {a + b}".

As condições devem ser true ou false:
Errado:  if len(list) then ... else ...
Certo:   if len(list) > 0 then ... else ...

Quando os tipos dos valores são certos, `rythme check` encontra este erro antes de
o programa rodar, mesmo em código que não roda toda vez, e nas chamadas que dão
a uma função o que ela não consegue usar: `area("big")` quando `area(side)`
calcula `side * side`."#,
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
            r#"E006 — Nenhum caso corresponde

Nenhum dos casos de um `match` (ou das definições de uma função, ou o padrão de
uma definição como `[a b] = list`) aceita este valor.

Errado:  fn name(1) = "one"
         name(2)
Certo:   fn name(1) = "one"
         fn name(_) = "another number"

`rythme check` avisa sobre casos esquecidos antes de executar (W002). Quando o
tipo do valor é certo, ele também aponta, antes de executar, um caso que nunca
pode servir: `[first ..rest]` para um Text, `Circle(r)` para um número."#,
        ),
        (
            r#"E007 — Index out of range

Positions in a list or a text go from 0 to length - 1 (and -1 is the last).

Wrong:   [10 20][2]
Right:   [10 20][1]               # 20
Safe:    get([10 20] 2)         # None, never an error"#,
            r#"E007 — Índice fora do intervalo

As posições em uma lista ou em um texto vão de 0 a comprimento - 1 (e -1 é a última).

Errado:  [10 20][2]
Certo:   [10 20][1]               # 20
Seguro:  get([10 20] 2)         # None, nunca um erro"#,
        ),
        (
            r#"E008 — Division by zero

Dividing by zero has no meaning. Check the divisor before, or return a Result.

  fn divide(a b) = if b == 0 then Err("division by zero") else Ok(a / b)"#,
            r#"E008 — Divisão por zero

Dividir por zero não tem sentido. Verifique o divisor antes, ou devolva um Result.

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
            r#"E009 — Não é uma função

Parênteses depois de um valor o chamam, mas só funções podem ser chamadas.

Errado:  x = 5
         x(3)
Errado:  None()                   (None é um valor)
Certo:   None
Para multiplicar, escreva:  2 * (x + 1)"#,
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
            r#"E010 — Campo desconhecido

O registro (ou o construtor) não tem nenhum campo com este nome; ou o dicionário
não tem essa chave (`dict[key]`).

Errado:  {name: "Ada"}.nmae
Certo:   {name: "Ada"}.name
Seguro:  get(record "name")     # uma Option, nunca um erro
         get(dict key)          # o mesmo para um dicionário

Quando os campos do registro são certos, `rythme check` encontra este erro antes
de o programa rodar, e sugere o campo mais parecido."#,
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
            r#"E011 — Já definido, ou mudado de dentro de uma função

Um nome pode receber um novo valor (`x = x + 1`, `x += 1`), com dois limites:

  - uma função, um tipo ou um arquivo usado mantém o seu nome: nada mais pode
    ficar com ele;
  - uma função não pode mudar um nome definido fora dela. Ela devolve o novo
    valor, e o código que a chama o guarda.

Errado:  score = 0
         fn hit()
           score = score + 1     # `score` está fora de `hit`
         end
Certo:   fn hit(score) = score + 1
         score = hit(score)

Uma função não guarda nada de uma chamada para a outra: um contador fica no
código que a chama.
  fn next(n) = n + 1
  n = next(0)
  n = next(n)                    # 2

Um laço não é uma função: `for` e `while` mudam, sim, os nomes do código em
que estão.
  total = 0
  for x in [1 2 3] do total += x

Para uma função com vários casos, escreva as definições uma logo depois da
outra:
  fn fib(0) = 0
  fn fib(1) = 1
  fn fib(n) = fib(n - 1) + fib(n - 2)

O nome dado a um arquivo usado (`use geometry`, `use ... as geo`) não pode
nomear mais nada no arquivo; e dois arquivos usados com aspas (`use "a.ry"`)
não podem definir o mesmo nome: use-os pelos nomes em vez disso
(`use a`, depois `a.area`)."#,
        ),
        (
            r#"E012 — Number too large (no longer given)

Whole numbers (Int) have no limit any more: they grow as needed, and stay
exact. Earlier versions of Rythme stopped with this error beyond 64 bits.

  2 ** 100        # 1267650600228229401496703205376
  2.0 ** 100      # 1.2676506002282294e30 (a Float is approximate)

Only a whole number of more than 100000 digits stops the program, with
E023: it is usually a calculation that grows without end."#,
            r#"E012 — Número grande demais (não acontece mais)

Os números inteiros (Int) não têm mais limite: eles crescem conforme necessário,
e continuam exatos. Versões antigas do Rythme paravam com este erro além de 64 bits.

  2 ** 100        # 1267650600228229401496703205376
  2.0 ** 100      # 1.2676506002282294e30 (um Float é aproximado)

Só um número inteiro com mais de 100000 algarismos para o programa, com
E023: em geral é um cálculo que cresce sem parar."#,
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
            r#"E013 — unwrap não encontrou nenhum valor

`unwrap(x)` tira o valor de dentro de Some(...) ou Ok(...), e para o
programa com None ou Err(...). Trate o caso ausente em vez disso:

  match get(list 5)
    Some(x) -> x
    None -> 0
  end
ou simplesmente:  unwrap_or(get(list 5) 0)"#,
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
            r#"E014 — Chamadas aninhadas demais

Uma função chama a si mesma (ou outras) vezes demais sem terminar. Ou ela nunca
chega ao seu caso base, ou percorre valores demais: use um laço, ou faça da
chamada recursiva a última coisa que a função faz (uma chamada de cauda).
Nenhum dos dois tem limite.

Limitado:    fn add([]) = 0
             fn add([x ..rest]) = x + add(rest)       # o + acontece depois
Sem limite:  total = 0
             for x in xs do total += x
Sem limite:  fn add([] acc) = acc
             fn add([x ..rest] acc) = add(rest acc + x)
Simples:     sum(xs)  ou  fold(xs 0 fn(a x) = a + x)"#,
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
            r#"E015 — Asserção falhou

`assert(condition)` ou `assert_eq(actual expected)` descobriu que algo não está
como esperado. Em um teste, isso quer dizer que o teste falha: a mensagem mostra
os valores a comparar.

`rythme check` encontra antes de executar um `assert_eq` que nunca pode passar,
porque os seus dois valores são de tipos que nunca são iguais:
Errado:  assert_eq(parse_int("3") 3)      # um Result nunca é um Int
Certo:   assert_eq(parse_int("3") Ok(3))

`check_all(property generator)` também aponta E015 quando um valor torna a
propriedade falsa: ele mostra o valor mais simples encontrado, e a semente que o
gerou (os mesmos valores voltam a cada execução; `rythme test --seed N` testa outros)."#,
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
            r#"E016 — Uso errado de ?, return, break ou continue

`x?` tira o valor de dentro de Some(...) ou Ok(...); com None ou Err(...), ele faz
a função atual devolvê-lo imediatamente. Então só funciona dentro de uma
função, com uma Option ou um Result.

  fn total(a b)
    x = parse_int(a)?
    y = parse_int(b)?
    Ok(x + y)
  end

`return valor` também sai de uma função, então só se escreve dentro de uma.
Fora de uma função, o código é executado até a última linha: coloque em um
`if` o que não deve ser executado sempre.

`break` e `continue` são do laço em volta deles, `for` ou `while`. Uma função
não é um laço: a função dada a `each` ou `map` não pode sair deles.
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
            r#"E017 — Problema com um arquivo

Um arquivo não pôde ser lido, ou um arquivo dado a `use` não foi encontrado, ou
arquivos usam uns aos outros em círculo. Os caminhos em `use` são relativos à
pasta do arquivo que contém o `use`. Os programas são arquivos de texto salvos
em UTF-8 (a escolha comum dos editores).

`input()` também para com este erro quando não há mais nada para ler: a entrada
do teclado foi fechada (Ctrl-D), ou o texto enviado ao programa
(`rythme prog.ry < respostas.txt`) não tem mais linhas."#,
        ),
        (
            r#"E018 — Unexpected character

This character has no meaning in Rythme here. Texts use straight double
quotes "...", powers use **, and comments start with #."#,
            r#"E018 — Caractere inesperado

Este caractere não tem sentido aqui no Rythme. Os textos usam aspas duplas retas
"...", as potências usam **, e os comentários começam com #."#,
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
            r#"E019 — if sem else

Um `if` sem `else` serve para fazer algo, ou nada:

  if x > 0 then print("positive")

Quando seu valor é usado, ele precisa dos dois casos, para que sempre haja um:

Errado:  sign = if x > 0 then "positive"
Certo:   sign = if x > 0 then "positive" else "negative"

A última linha de uma função também é o valor dela:

Errado:  fn sign(x)
           if x > 0 then "positive"
         end
Certo:   fn sign(x)
           if x > 0 then "positive" else "negative"
         end

Em várias linhas, um `if` é fechado com `end`:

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
            r#"E020 — Falta end

Uma função escrita em várias linhas, um `match`, um bloco `do`, ou um laço ou
um `if` cujo corpo está nas linhas seguintes deve terminar com `end` em uma
linha própria.

  fn greet(name)
    print("Hello {name}")
  end

  for x in [1 2 3] do
    print(x)
  end

Em uma linha, um laço ou um `if` está completo sem ele:
  for x in [1 2 3] do print(x)"#,
        ),
        (
            r#"E021 — Program stopped by fail

The program called `fail(message)`, which stops everything. For errors that
the caller could handle, return Err(message) instead."#,
            r#"E021 — Programa parado por fail

O programa chamou `fail(message)`, que para tudo. Para erros que quem chamou
poderia tratar, devolva Err(message) em vez disso."#,
        ),
        (
            r#"E022 — Impossible conversion

The text does not contain a number. When the text comes from a user or a
file, use the safe versions, which give a Result:

  match parse_int(input("Age? "))
    Ok(age) -> print("Next year: {age + 1}")
    Err(e) -> print(e)
  end"#,
            r#"E022 — Conversão impossível

O texto não contém um número. Quando o texto vem de um usuário ou de um arquivo,
use as versões seguras, que dão um Result:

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
it has finished."#, r#"E023 — Valor inválido

A função recebeu um valor do tipo certo, mas fora do que ela aceita: uma
contagem negativa, o mínimo de uma lista vazia, a raiz quadrada de um número
negativo, uma data que não existe (30 de fevereiro), um intervalo, uma lista ou
um texto grande demais, um número inteiro com mais de 100000 algarismos... A
mensagem explica o limite.

As tarefas também o têm: uma tarefa cancelada não tem resultado, um canal fechado
não recebe nada, e uma espera que nada pode terminar é um erro, não um programa
que nunca responde. A tarefa que envia num canal chama `close(canal)` quando
terminou."#,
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
            r#"E024 — Um valor se perde

Uma linha calcula um valor, mas nada o usa: só a última linha de um bloco dá o
seu valor, então o resultado simplesmente se perde.

Errado:  total = price
         - discount              # uma nova linha: isto é uma instrução separada
Certo:   total = price -
           discount              # termine a linha com o operador para continuar
Errado:  x + 1                   # não muda x
Certo:   x = x + 1               # ou x += 1
Para mostrar um valor, mostre-o com print:  print(x + 1)"#,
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
            r#"E025 — Problema de projeto ou de pacote

O `rythme.toml` do projeto (ou o `rythme.lock` escrito por `rythme install`) não
pode ser lido, uma dependência não está instalada, `rythme install` não
consegue baixar uma, ou o índice de pacotes (`rythme search`, `add`,
`publish`) não pode ser lido ou não tem o que foi pedido. Por enquanto
não há um registro público: uma dependência com `version` precisa de um
registro ou de um índice que você escolhe. Um `rythme.toml` é assim:

  name = "hello"                 # um nome do Rythme em minúsculas
  version = "0.1.0"              # três números
  entry = "src/main.ry"          # o programa (este, por padrão)

  [dependencies]
  mathlib = { git = "https://github.com/someone/mathlib", tag = "v1.0.0" }
  tools = { path = "../tools" }
  geometry = { version = "^1.2.0" }   # de um registro

Cada valor é um texto, entre aspas. Uma dependência do git precisa de uma versão
fixa, uma `tag` ou um `commit`, e do programa `git` (https://git-scm.com).
Depois de mudar `[dependencies]`, execute `rythme install` na pasta do projeto.
Mais: `rythme help projects` e `rythme help packages`."#,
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
            r#"E026 — Regex inválida

Uma regex (uma expressão regular, dada a `matches`, `find_all`, `split_by`,
`replace_all`...) quebra uma das suas regras, ou a substituição de
`replace_all` usa um grupo que não existe. A mensagem mostra onde.

Errado:  find_all(text "([0-9]+")       # o `(` nunca é fechado
Certo:   find_all(text "([0-9]+)")
Errado:  split_by(text "*")             # `*` não repete nada
Certo:   split_by(text "[*]")           # o próprio sinal *, entre colchetes
Errado:  replace_all(date "(\\d+)-(\\d+)" "$3")    # só 2 grupos
Certo:   replace_all(date "(\\d+)-(\\d+)" "$2/$1")

Em um texto do Rythme, a barra invertida se escreve duas vezes ("\\d") e as
chaves se escrevem \{ e \} ("[0-9]\{4\}"). `rythme help regex` mostra tudo o
que uma regex pode dizer. Quando a regex está escrita no código, `rythme check`
encontra o erro antes de executar."#,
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
            r#"W001 — Nome não usado

Um nome é definido mas nunca usado. Muitas vezes é um erro de digitação ou uma
etapa esquecida. Se for de propósito, comece o nome com `_`: `_unused = ...`.

Uma função não pode mudar um nome de fora: ela devolve o novo valor.

Errado:  fn add_one(n)
           n = n + 1             # se perde no fim da função
         end
Certo:   fn add_one(n) = n + 1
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
            r#"W002 — Caso esquecido

Um `match` (ou uma função com várias definições) não trata todos os valores
possíveis. A mensagem lista o que falta. Se esse valor aparecer, o programa
vai parar com E006.

  type Light = Red | Orange | Green
  fn next(Red) = Green
  fn next(Green) = Orange
  # W002: `next` não trata `Orange`. Adicione a definição que falta:
  fn next(Orange) = Red"#,
        ),
        (
            r#"W003 — Built-in function hidden

You defined a name that already belongs to a built-in function. In your file,
the name now means your definition. Choose another name to keep both."#,
            r#"W003 — Função embutida escondida

Você definiu um nome que já pertence a uma função embutida. No seu arquivo, o
nome agora significa a sua definição. Escolha outro nome para manter os dois."#,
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
            r#"W004 — Caso nunca alcançado

Os casos são testados em ordem, e um valor vai para o primeiro que serve. Um
caso (ou uma definição de uma função) nunca pode ser usado quando:
  - um caso anterior aceita tudo (`_`, ou um nome simples): coloque esse
    por último;
  - um caso anterior já trata os mesmos valores: `1 -> ...` duas vezes;
  - o valor nunca pode ter essa forma: um Text nunca corresponde a um padrão
    de lista como `[first ..rest]`, um número nunca corresponde a `Some(x)`;
  - um intervalo está vazio: `9..1` não contém nenhum número, escreva `1..9`.

  match name                     # `name` é um Text
    [first ..] -> first         # W004: um Text não é uma lista
    _ -> "?"
  end
Para olhar os caracteres de um texto, use `chars(name)`."#,
        ),
        (
            r#"W005 — Unknown function after a dot

`value.name(args)` calls the function `name(value args)`, or the field `name`
of a record. No function has this name, and no record of the file has such a
field: it is probably a typo.

Wrong:   fn size(xs) = xs.lenght()
Right:   fn size(xs) = xs.len()"#,
            r#"W005 — Função desconhecida depois de um ponto

`value.name(args)` chama a função `name(value args)`, ou o campo `name` de um
registro. Nenhuma função tem este nome, e nenhum registro do arquivo tem esse
campo: provavelmente é um erro de digitação.

Errado:  fn size(xs) = xs.lenght()
Certo:   fn size(xs) = xs.len()"#,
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
            r#"W006 — Comparação sempre falsa

Valores de tipos diferentes nunca são iguais: o Rythme nunca os converte sem
avisar. Quando `x` é um número, `x == "1"` é sempre falso e `x != "1"` sempre
verdadeiro. Muitas vezes é uma conversão esquecida, ou um valor dentro de uma
Option comparado como se estivesse fora.

Errado:  if age == "3" then ...              (um número e um texto)
Certo:   if age == 3 then ...
Errado:  get(scores "ada") == 19            (uma Option e um número)
Certo:   get(scores "ada") == Some(19)
Certo:   unwrap_or(get(scores "ada") 0) == 19"#,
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
            r#"W007 — Teste que nunca pode falhar

Um teste só falha quando para com um erro, ou quando termina com `false`,
`None` ou `Err(...)`. Um teste que só calcula ou mostra um valor com funções
que nunca param, e nunca o compara com o que é esperado, nunca pode falhar:
ele não verifica nada.

Errado:  test "length" = len([1 2])
Errado:  test "length" = print(len([1 2]))
Certo:   test "length" = assert_eq(len([1 2]) 2)
Certo:   test "length" = len([1 2]) == 2"#,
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
            r#"W008 — Resultado perdido

Os valores nunca mudam no Rythme: `push(list 4)` não adiciona 4 a `list`, ele
dá uma lista nova. Uma linha que só chama uma função assim, e não faz nada com
o que ela dá, não faz nada.

Errado:  push(numbers 4)               # `numbers` continua igual
Certo:   numbers = push(numbers 4)     # o nome recebe a lista nova
Errado:  name.upper()
Certo:   print(name.upper())

Um erro também pode se perder: `write_file` dá `Err(message)` quando falha, e
não para o programa. O mesmo vale para o erro de uma tarefa (`async fn`)
que ninguém espera.

Errado:  write_file("a.txt" "hi")            # nada avisa que ela falhou
Certo:   unwrap(write_file("a.txt" "hi"))    # para, e diz por quê
De propósito: _ = write_file("a.txt" "hi")"#,
        ),
        (
            r#"W009 — A function shown instead of its value

A function shown in a text or printed appears as `<fn name>`. To show what
it gives, call it, with parentheses, even when it takes no argument.

  fn greeting() = "hello"
Wrong:   print("{greeting}")          # shows <fn greeting>
Right:   print("{greeting()}")        # shows hello"#,
            r#"W009 — Uma função mostrada em vez do seu valor

Uma função mostrada em um texto ou impressa aparece como `<fn name>`. Para
mostrar o que ela dá, chame-a, com parênteses, mesmo quando ela não recebe
nenhum argumento.

  fn greeting() = "hello"
Errado:  print("{greeting}")          # mostra <fn greeting>
Certo:   print("{greeting()}")        # mostra hello"#,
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
            r#"W010 — Intervalos que se sobrepõem

Um padrão de intervalo `a..b` corresponde aos números de `a` a `b`, os dois
incluídos. Quando dois intervalos de um `match` (ou das definições de uma
função) têm números em comum, esses números sempre vão para o primeiro: o
segundo nunca os vê. Muitas vezes é uma ponta escrita duas vezes.

Errado:  match age
           0..18 -> "young"
           18..65 -> "adult"         # W010: 18 vai para "young"
           _ -> "senior"
         end
Certo:   0..17 -> "young"
         18..64 -> "adult"
Para números decimais, que ficam entre 17 e 18, compare em vez disso:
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
            r#"W011 — Índice ou subtração em vez de uma chamada

Uma chamada sempre tem parênteses. Quando o arquivo dá um valor a `show` em
algum lugar (com `=`, como parâmetro de uma função, ou em um padrão),
`show [1]` é um índice e `show -1` uma subtração, em todo o arquivo, mesmo
onde `show` é uma função. O valor pode ser dado longe, a um parâmetro de
outra função.

Errado:  fn show(xs) = print(xs)
         fn twice(show) = show * 2
         fn one() = show [1]         # W011: um índice da função
Certo:   fn one() = show([1])
Ou dê outro nome ao parâmetro: fn twice(n) = n * 2"#,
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
            r#"W012 — Um espaço entre valores

Em uma lista, um registro ou os argumentos de uma chamada, um espaço separa os
valores, com ou sem vírgulas: um espaço antes de `-x`, `[` ou `(` começa um
novo valor. `[1 -2]` são dois números, `[[1] [2]]` duas listas, `[f (x)]` uma
função e um valor. Sem o espaço, ou com espaços dos dois lados de `-`, é um só
valor: `x - 1`, `x-1`, `xs[0]`, `f(x)`.

Em outros lugares há um só valor: `y = x -1` subtrai, `xs [0]` é um índice e
`f (x)` uma chamada, mas parecem dois valores. `rythme fix` os escreve
`x - 1`, `xs[0]` e `f(x)`.

Em uma lista ou uma chamada, o aviso aponta uma função seguida de um valor
entre parênteses, com certeza uma chamada escrita com um espaço, e um espaço
que separa dois valores onde os outros são separados por vírgulas: antes do
Rythme 2.2, `[x -1, 2]` subtraía.

Errado:  y = x -1                    # W012: subtrai, parecem dois valores
         print([f (2)])              # W012: f não é chamada
         total = sum([a -b, c])      # W012: três valores
Certo:   y = x - 1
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
            r#"W013 — Uma linha fora do `else`

Em várias linhas, é `end` que fecha um `if`. Sem ele, cada ramo contém uma só
expressão: uma segunda linha embaixo do `else` não faz parte dele, e é
executada em todos os casos, mesmo quando a condição é verdadeira.

Errado:  if idade >= 18 then
           print("adulto")
         else
           print("menor de idade")
           print("entrada proibida")  # W013: também aparece para os adultos
Certo:   if idade >= 18 then
           print("adulto")
         else
           print("menor de idade")
           print("entrada proibida")
         end

Se a linha realmente vem depois do `if`, alinhe-a com o `if`."#,
        ),
        ("Defines a function: `fn name(x) = expression`, or with its body on the following lines, finished by `end`. Without a name, `fn(x) = x * 2` is an anonymous function.", "Define uma função: `fn name(x) = expression`, ou com o corpo nas linhas seguintes, terminado por `end`. Sem nome, `fn(x) = x * 2` é uma função anônima."),
        ("Before `fn`, at the top level of a file: `async fn name(x) = ...` defines a function whose call starts it at once and gives a Task; `await task` gives its result. Tasks run at the same time, on other cores: start several, then await them. `async` is a keyword only before `fn`; elsewhere it is a name like any other.", "Antes de `fn`, no nível mais alto de um arquivo: `async fn name(x) = ...` define uma função cuja chamada a inicia na hora e dá uma Task; `await task` dá o seu resultado. As tarefas rodam ao mesmo tempo, em outros núcleos: inicie várias e depois espere por elas. `async` só é uma palavra-chave antes de `fn`; em outros lugares é um nome como qualquer outro."),
        ("Before a value: `await task` waits for a task (the call of an `async fn`) and gives its result, like `await(task)`. An error in the task stops the program at the `await`. `await_all(tasks)` waits for a list of tasks. `await_for(task seconds)` waits no longer than that time. A channel (`channel()`, `send`, `close`) gives values while the task runs.", "Antes de um valor: `await task` espera uma tarefa (a chamada de uma `async fn`) e dá o seu resultado, como `await(task)`. Um erro na tarefa para o programa no `await`. `await_all(tasks)` espera uma lista de tarefas. `await_for(tarefa segundos)` espera só esse tempo. Um canal (`channel()`, `send`, `close`) dá valores enquanto a tarefa corre."),
        ("Chooses between two values, `if condition then value else other`, or does something only when a condition is true, without `else`. On several lines, it is closed by `end`.", "Escolhe entre dois valores, `if condition then value else other`, ou faz algo só quando uma condição é verdadeira, sem `else`. Em várias linhas, é fechado com `end`."),
        ("Separates the condition of an `if` from the value it gives when the condition is true.", "Separa a condição de um `if` do valor que ele dá quando a condição é verdadeira."),
        ("Gives the value of an `if` when the condition is false; `else if` chains several conditions. An `if` that only does something (`if ready then print(x)`) needs no `else`.", "Dá o valor de um `if` quando a condição é falsa; `else if` encadeia várias condições. Um `if` que só faz algo (`if pronto then print(x)`) não precisa de `else`."),
        (
            "Removed in Rythme 3.0: write the opposite with `not`, `if not condition then a else b`. `rythme fix` rewrites it.",
            "Removido no Rythme 3.0: escreva o contrário com `not`, `if not condition then a else b`. `rythme fix` o reescreve.",
        ),
        ("Chooses according to the shape of a value: one case per line, `pattern -> result`, finished by `end`. Cases are tried in order, and `rythme check` warns about forgotten cases.", "Escolhe de acordo com a forma de um valor: um caso por linha, `pattern -> result`, terminado por `end`. Os casos são testados em ordem, e `rythme check` avisa sobre casos esquecidos."),
        ("Closes a block: a function written on several lines, a `match`, a `for` or a `while`, an `if` on several lines, a `do` or a `test`.", "Fecha um bloco: uma função escrita em várias linhas, um `match`, um `for` ou um `while`, um `if` em várias linhas, um `do` ou um `test`."),
        ("Goes through a list, one element at a time: `for x in list do ... end` runs the body for each element, and gives `()`. The body may give new values to the names of the code around the loop (`total += x`). When the body follows `do` on the same line, the loop is complete without `end`: `for x in list do print(x)`. The name may be a pattern (`for [i x] in enumerate(xs)`); a dict gives two names, its key and its value; a set works too. The next turn always gives the name its next element, even if the body changed it: to skip some, use a `while`. A change of this name does not change the list: for that, write `for [i x] in enumerate(xs) do xs[i].hp -= 1`.", "Percorre uma lista, um elemento de cada vez: `for x in lista do ... end` executa o corpo para cada elemento, e dá `()`. O corpo pode dar novos valores aos nomes do código em volta do laço (`total += x`). Quando o corpo vem depois de `do` na mesma linha, o laço está completo sem `end`: `for x in lista do print(x)`. O nome pode ser um padrão (`for [i x] in enumerate(xs)`); um dicionário dá dois nomes, a chave e o valor; um conjunto também serve. A volta seguinte sempre dá ao nome o próximo elemento, mesmo que o corpo o tenha mudado: para pular alguns, use um `while`. Mudar esse nome não muda a lista: para isso, escreva `for [i x] in enumerate(xs) do xs[i].hp -= 1`."),
        ("Repeats its body while a condition is true: `while condition do ... end`. The body gives a new value to a name the condition reads, or the loop never ends. When the body follows `do` on the same line, the loop is complete without `end`. It gives `()`.", "Repete o seu corpo enquanto uma condição é verdadeira: `while condição do ... end`. O corpo dá um novo valor a um nome que a condição lê, senão o laço nunca termina. Quando o corpo vem depois de `do` na mesma linha, o laço está completo sem `end`. Dá `()`."),
        ("Leaves the function at once, with a value: `return value` (`return` alone gives `()`). The last line of a function already gives its value: `return` is for leaving earlier, from an `if` or a loop. In a `fn(x) ... end` given to `each`, it leaves only that `fn`: to leave the whole function, use a `for` loop.", "Sai da função na hora, com um valor: `return valor` (`return` sozinho dá `()`). A última linha de uma função já dá o seu valor: `return` serve para sair antes, de dentro de um `if` ou de um laço. Em uma `fn(x) ... end` dada a `each`, ele só sai dessa `fn`: para sair da função inteira, use um laço `for`."),
        ("In a `for` loop, separates the names from what the loop goes through: `for x in list do ... end`. Elsewhere, `in` is a name like any other: to know if a list, a text or a dict contains a value, write `contains(xs x)`.", "Num laço `for`, separa os nomes daquilo que o laço percorre: `for x in lista do ... end`. Fora disso, `in` é um nome como qualquer outro: para saber se uma lista, um texto ou um dicionário contém um valor, escreva `contains(xs x)`."),
        (
            "Groups several steps inside an expression, up to `end`. The last line gives the value. It also opens the body of a `for` loop.",
            "Agrupa várias etapas dentro de uma expressão, até `end`. A última linha dá o valor. Também abre o corpo de um laço `for`.",
        ),
        ("Defines your own type and its variants. Each variant is a constructor, with or without fields.", "Define o seu próprio tipo e as suas variantes. Cada variante é um construtor, com ou sem campos."),
        ("Defines a test, next to the code. `rythme test file.ry` runs the tests of the file.", "Define um teste, ao lado do código. `rythme test arquivo.ry` executa os testes do arquivo."),
        ("Uses another file through its name: `use geometry`, then `geometry.area(2)`. The path is relative to the folder of the file that contains `use`.", "Usa outro arquivo pelo nome dele: `use geometry`, depois `geometry.area(2)`. O caminho é relativo à pasta do arquivo que contém `use`."),
        ("True when both conditions are true. The second one is computed only if the first one is true.", "Verdadeiro quando as duas condições são verdadeiras. A segunda só é calculada se a primeira for verdadeira."),
        ("True when at least one of the conditions is true. The second one is computed only if the first one is false.", "Verdadeiro quando pelo menos uma das condições é verdadeira. A segunda só é calculada se a primeira for falsa."),
        ("Inverts a condition: `not true` is `false`.", "Inverte uma condição: `not true` é `false`."),
        ("One of the two values of the type Bool.", "Um dos dois valores do tipo Bool."),
        ("Shows values on the screen, separated by spaces, then always goes to the next line. To write a line piece by piece, build it in a text first, then print it.", "Mostra valores na tela, separados por espaços, e depois sempre passa para a linha seguinte. Para escrever uma linha aos poucos, monte-a primeiro em um texto, depois mostre-a."),
        ("Shows a value with its position in the code (on the error output) and returns it unchanged. Handy in the middle of a pipeline.", "Mostra um valor com a sua posição no código (na saída de erros) e o devolve sem mudança. Útil no meio de um pipeline."),
        ("Converts any value to text. With a number of decimals, writes a number with exactly that many digits after the point.", "Converte qualquer valor em texto. Com um número de casas decimais, escreve um número com exatamente essa quantidade de algarismos depois do ponto."),
        ("Shows the prompt, then reads a line typed on the keyboard and returns it as text. For a number, convert it: `age = int(input(\"Your age? \"))`.", "Mostra o prompt, depois lê uma linha digitada no teclado e a devolve como texto. Para um número, converta-a: `idade = int(input(\"Sua idade? \"))`."),
        ("Reads all the lines of the standard input, until its end: `Ok(list of texts)`, or `Err(message)` if it cannot be read. For `rythme count.ry < names.txt`, or text typed until Ctrl-D (Ctrl-Z then Enter on Windows).", "Lê todas as linhas da entrada padrão, até o fim: `Ok(list of texts)`, ou `Err(message)` se ela não puder ser lida. Para `rythme count.ry < names.txt`, ou texto digitado até Ctrl-D (Ctrl-Z e depois Enter no Windows)."),
        ("Returns the name of the type of a value: \"Int\", \"Float\", \"Text\", \"Bool\", \"List\", \"Record\", \"Function\", \"Unit\" (for `()`), \"Symbol\" (for `:ok`), \"Option\", \"Result\", or the name of your own type.", "Devolve o nome do tipo de um valor: \"Int\", \"Float\", \"Text\", \"Bool\", \"List\", \"Record\", \"Function\", \"Unit\" (para `()`), \"Symbol\" (para `:ok`), \"Option\", \"Result\", ou o nome do seu próprio tipo."),
        ("Shows help: about a function (`help(map)`), a topic (`help(\"lists\")`), or what you can do with a value (`help([1 2])`).", "Mostra ajuda: sobre uma função (`help(map)`), um tema (`help(\"lists\")`), ou o que você pode fazer com um valor (`help([1 2])`)."),
        ("Stops with an error if the condition is false. Mostly used in tests.", "Para com um erro se a condição for falsa. Usado principalmente em testes."),
        ("Stops with an error showing both values if they are different. Mostly used in tests.", "Para com um erro que mostra os dois valores se eles forem diferentes. Usado principalmente em testes."),
        ("Stops the program with an error message. Prefer returning `Err(...)` for errors that can be handled.", "Para o programa com uma mensagem de erro. Prefira devolver `Err(...)` para erros que podem ser tratados."),
        ("Returns the list of the words given after the file name on the command line.", "Devolve a lista das palavras dadas depois do nome do arquivo na linha de comando."),
        ("Reads the options of the command line (the words of `args()`, or the list given) into a record, in a Result: `--name=value` gives the text `value`, `--name` and `-n` give `true`, a `-` in a name becomes `_`, and the other words are in the field `args` (all of them after `--`). An option given twice, or a word like `-abc`, gives `Err(message)`. Use `get(opts \"name\")` or `contains(opts \"name\")` for an option that may be missing.", "Lê as opções da linha de comando (as palavras de `args()`, ou a lista dada) para um registro, em um Result: `--name=value` dá o texto `value`, `--name` e `-n` dão `true`, um `-` em um nome vira `_`, e as outras palavras ficam no campo `args` (todas as que vêm depois de `--`). Uma opção dada duas vezes, ou uma palavra como `-abc`, dá `Err(message)`. Use `get(opts \"name\")` ou `contains(opts \"name\")` para uma opção que pode faltar."),
        ("The value of an environment variable of the system, as an Option: `Some(text)`, or `None` if it is not set.", "O valor de uma variável de ambiente do sistema, como Option: `Some(text)`, ou `None` se ela não estiver definida."),
        ("Stops the program immediately. The code (0 by default) tells the system if everything went well (0) or not; Rythme itself exits with 1 after an error in the program (see `rythme help system`).", "Para o programa imediatamente. O código (0 por padrão) diz ao sistema se tudo correu bem (0) ou não; o próprio Rythme sai com 1 depois de um erro no programa (veja `rythme help system`)."),
        ("Returns the current time in seconds (a Float), counted from 1 January 1970. Subtract two times to measure a duration.", "Devolve a hora atual em segundos (um Float), contados a partir de 1º de janeiro de 1970. Subtraia dois tempos para medir uma duração."),
        ("random() gives a decimal number between 0 and 1; random(a b) a whole number from a to b (included); random(list) a random element.", "random() dá um número decimal entre 0 e 1; random(a b) um número inteiro de a a b (incluídos); random(list) um elemento aleatório."),
        ("Absolute value: the number without its sign.", "Valor absoluto: o número sem o sinal."),
        ("The smallest of the values, or of the elements of a list.", "O menor dos valores, ou dos elementos de uma lista."),
        ("The largest of the values, or of the elements of a list.", "O maior dos valores, ou dos elementos de uma lista."),
        ("Square root.", "Raiz quadrada."),
        ("x to the power n (same as `x ** n`).", "x elevado a n (o mesmo que `x ** n`)."),
        ("Rounds down to a whole number.", "Arredonda para baixo, para um número inteiro."),
        ("Rounds up to a whole number.", "Arredonda para cima, para um número inteiro."),
        ("Rounds to the nearest whole number, or to the given number of decimal digits. To always show 2 decimals, as in a price: `text(x 2)`.", "Arredonda para o número inteiro mais próximo, ou para o número de casas decimais dado. Para mostrar sempre 2 casas decimais, como em um preço: `text(x 2)`."),
        ("Converts to a whole number (Int): decimals are cut, texts are read. To keep the decimals, as in a price: `float`.", "Converte em número inteiro (Int): as casas decimais são cortadas, os textos são lidos. Para manter as casas decimais, como em um preço: `float`."),
        ("Converts to a decimal number (Float).", "Converte em número decimal (Float)."),
        ("Sine (x in radians).", "Seno (x em radianos)."),
        ("Cosine (x in radians).", "Cosseno (x em radianos)."),
        ("Tangent (x in radians).", "Tangente (x em radianos)."),
        ("Arc sine: the angle (in radians) whose sine is x, for x from -1 to 1.", "Arco seno: o ângulo (em radianos) cujo seno é x, para x de -1 a 1."),
        ("Arc cosine: the angle (in radians) whose cosine is x, for x from -1 to 1.", "Arco cosseno: o ângulo (em radianos) cujo cosseno é x, para x de -1 a 1."),
        ("Arc tangent: the angle (in radians) whose tangent is y. With two numbers, the angle of the point (x, y), from -pi to pi.", "Arco tangente: o ângulo (em radianos) cuja tangente é y. Com dois números, o ângulo do ponto (x, y), de -pi a pi."),
        ("Logarithm: natural (base e) by default, or in the given base.", "Logaritmo: natural (base e) por padrão, ou na base dada."),
        ("e to the power x.", "e elevado a x."),
        ("Is the whole number even?", "O número inteiro é par?"),
        ("Is the whole number odd?", "O número inteiro é ímpar?"),
        ("Greatest common divisor of two whole numbers: the largest number that divides both.", "Máximo divisor comum de dois números inteiros: o maior número que divide os dois."),
        ("Least common multiple of two whole numbers: the smallest number divisible by both.", "Mínimo múltiplo comum de dois números inteiros: o menor número divisível pelos dois."),
        ("Length of a text (in characters), a list, a record, a dict or a set.", "Comprimento de um texto (em caracteres), de uma lista, de um registro, de um dicionário ou de um conjunto."),
        ("The text in uppercase.", "O texto em maiúsculas."),
        ("The text in lowercase.", "O texto em minúsculas."),
        ("The text with its first character in uppercase (the rest is unchanged).", "O texto com o primeiro caractere em maiúscula (o resto fica igual)."),
        ("The text without spaces and line breaks at the start and the end.", "O texto sem espaços e quebras de linha no início e no fim."),
        ("Adds `fill` (a space by default) before the text until it is `width` characters long: numbers line up in columns. A value that is not a text is first shown as `print` shows it.", "Adiciona `fill` (um espaço por padrão) antes do texto até ele ter `width` caracteres: os números se alinham em colunas. Um valor que não é texto é primeiro mostrado como `print` o mostra."),
        ("Adds `fill` (a space by default) after the text until it is `width` characters long.", "Adiciona `fill` (um espaço por padrão) depois do texto até ele ter `width` caracteres."),
        ("Cuts a text into a list of texts. Without separator, cuts at spaces.", "Corta um texto em uma lista de textos. Sem separador, corta nos espaços."),
        ("Glues the elements of a list into one text, with the separator between them.", "Cola os elementos de uma lista em um único texto, com o separador entre eles."),
        ("Does the text contain this piece of text? Does the list (or the set) contain this element? Does the record have this field, or the dict this key?", "O texto contém este pedaço de texto? A lista (ou o conjunto) contém este elemento? O registro tem este campo, ou o dicionário esta chave?"),
        ("Does the text start with this piece of text?", "O texto começa com este pedaço de texto?"),
        ("Does the text end with this piece of text?", "O texto termina com este pedaço de texto?"),
        ("Replaces every occurrence of `old` by `new`.", "Substitui cada ocorrência de `old` por `new`."),
        ("The list of the characters of a text.", "A lista dos caracteres de um texto."),
        ("The list of the lines of a text.", "A lista das linhas de um texto."),
        ("The number of a character (its Unicode code point).", "O número de um caractere (o seu ponto de código Unicode)."),
        ("The character with this number (Unicode code point): the opposite of `char_code`.", "O caractere com este número (ponto de código Unicode): o contrário de `char_code`."),
        ("Is the text made only of digits from 0 to 9 (and not empty)?", "O texto é feito só de algarismos de 0 a 9 (e não está vazio)?"),
        ("Is the text made only of letters, accented ones included (and not empty)?", "O texto é feito só de letras, incluindo as acentuadas (e não está vazio)?"),
        ("Is the text made only of spaces, tabs and line breaks (and not empty)?", "O texto é feito só de espaços, tabulações e quebras de linha (e não está vazio)?"),
        ("A text or a list repeated n times.", "Um texto ou uma lista repetidos n vezes."),
        ("Reads a whole number from a text: `Ok(number)`, or `Err(message)` if the text is not a number.", "Lê um número inteiro de um texto: `Ok(number)`, ou `Err(message)` se o texto não for um número."),
        ("Reads a decimal number from a text: `Ok(number)` or `Err(message)`.", "Lê um número decimal de um texto: `Ok(number)` ou `Err(message)`."),
        ("Reads a JSON text: `Ok(value)`, or `Err(message)` if the text is not valid JSON. Objects become records, arrays lists, and null `None`: a field that is null gives `Some(None)` with `get` and `dig` (what to do with it: `rythme help json`).", "Lê um texto JSON: `Ok(value)`, ou `Err(message)` se o texto não for JSON válido. Os objetos viram registros, os arrays listas, e null vira `None`: um campo que é null dá `Some(None)` com `get` e `dig` (o que fazer com ele: `rythme help json`)."),
        ("Writes a value as JSON text: records become objects, lists arrays, and `None` null. With `indent`, one element per line, shifted by that many spaces.", "Escreve um valor como texto JSON: os registros viram objetos, as listas arrays, e `None` vira null. Com `indent`, um elemento por linha, deslocado de tantos espaços."),
        ("The text without spaces and line breaks at the start.", "O texto sem espaços e quebras de linha no início."),
        ("The text without spaces and line breaks at the end.", "O texto sem espaços e quebras de linha no fim."),
        ("The list of the words of a text: letters and digits, accents included, with `'` or `-` inside a word. Punctuation and spaces separate them.", "A lista das palavras de um texto: letras e algarismos, acentos incluídos, com `'` ou `-` dentro de uma palavra. A pontuação e os espaços as separam."),
        ("Are the two texts the same when uppercase and lowercase letters count as equal?", "Os dois textos são iguais quando letras maiúsculas e minúsculas contam como iguais?"),
        ("Writes a number for people: thousands separated, with exactly `decimals` decimals if given, in the style of a language: \"en\" (1,234.5, by default), \"fr\" (1 234,5), \"de\", \"es\", \"it\", \"nl\" or \"pt\" (1.234,5). To line it up in a column, use `pad_left`.", "Escreve um número para pessoas: milhares separados, com exatamente `decimals` casas decimais se dado, no estilo de um idioma: \"en\" (1,234.5, por padrão), \"fr\" (1 234,5), \"de\", \"es\", \"it\", \"nl\" ou \"pt\" (1.234,5). Para alinhá-lo em uma coluna, use `pad_left`."),
        ("Does the whole text match the regex (a regular expression: see `rythme help regex`)? To look for the regex anywhere in the text, use `find_first`.", "O texto inteiro corresponde à regex (uma expressão regular: veja `rythme help regex`)? Para procurar a regex em qualquer lugar do texto, use `find_first`."),
        ("The first piece of the text that matches the regex, as an Option: `Some(piece)`, or `None` if there is none.", "O primeiro pedaço do texto que corresponde à regex, como Option: `Some(piece)`, ou `None` se não houver nenhum."),
        ("Every piece of the text that matches the regex, from left to right.", "Cada pedaço do texto que corresponde à regex, da esquerda para a direita."),
        ("The first match of the regex, as an Option of a list: the whole piece, then the text of each group `(...)`, in order (\"\" for a group that matched nothing).", "A primeira correspondência da regex, como Option de uma lista: o pedaço inteiro, depois o texto de cada grupo `(...)`, em ordem (\"\" para um grupo que não correspondeu a nada)."),
        ("Like `captures`, for every match: a list of lists.", "Como `captures`, para cada correspondência: uma lista de listas."),
        ("The first match of a regex with named groups `(?<name>...)`, as an Option of a record: one field for each name.", "A primeira correspondência de uma regex com grupos com nome `(?<name>...)`, como Option de um registro: um campo para cada nome."),
        ("Cuts a text at every piece that matches the regex.", "Corta um texto em cada pedaço que corresponde à regex."),
        ("Replaces every piece that matches the regex. `new` is a text, where `$1` stands for the text of group 1 (`$<name>` for a named group, `$0` for the whole piece, `$$` for a `$`), or a function that receives each piece and gives its replacement.", "Substitui cada pedaço que corresponde à regex. `new` é um texto, em que `$1` representa o texto do grupo 1 (`$<name>` para um grupo com nome, `$0` para o pedaço inteiro, `$$` para um `$`), ou uma função que recebe cada pedaço e dá a substituição dele."),
        ("Applies the function f to each element and returns the list of the results. Also works on Option and Result, and on a set (giving the set of the results).", "Aplica a função f a cada elemento e devolve a lista dos resultados. Também funciona com Option e Result, e com um conjunto (dando o conjunto dos resultados)."),
        ("Keeps only the elements for which f returns true. Also works on a set, and on a dict, where f receives each key and its value.", "Mantém só os elementos para os quais f devolve true. Também funciona com um conjunto, e com um dicionário, em que f recebe cada chave e o seu valor."),
        ("Combines all the elements into one value: starts with `start`, then computes f(result element) for each element.", "Combina todos os elementos em um só valor: começa com `start`, depois calcula f(result element) para cada elemento."),
        ("Like fold, but gives the list of every intermediate result: running totals, for example.", "Como fold, mas dá a lista de cada resultado intermediário: totais parciais, por exemplo."),
        ("Calls f on each element, for its effect (like printing). Returns (). Also works on a set, and on a dict, where f receives each key and its value.", "Chama f para cada elemento, pelo seu efeito (como mostrar algo). Devolve (). Também funciona com um conjunto, e com um dicionário, em que f recebe cada chave e o seu valor."),
        ("The sum of the numbers of a list; with f, the sum of f(x) for each element.", "A soma dos números de uma lista; com f, a soma de f(x) para cada elemento."),
        ("The product of the numbers of a list.", "O produto dos números de uma lista."),
        ("The first element of a list (or character of a text), as an Option: `Some(x)`, or `None` if there is none. With n, the first n elements (like `take`).", "O primeiro elemento de uma lista (ou caractere de um texto), como Option: `Some(x)`, ou `None` se não houver nenhum. Com n, os n primeiros elementos (como `take`)."),
        ("The last element of a list (or character of a text), as an Option. With n, the last n elements.", "O último elemento de uma lista (ou caractere de um texto), como Option. Com n, os n últimos elementos."),
        ("The element at a position of a list or text, the field of a record, or the value of a key of a dict, as an Option (never an error). Negative positions count from the end.", "O elemento em uma posição de uma lista ou de um texto, o campo de um registro, ou o valor de uma chave de um dicionário, como Option (nunca um erro). As posições negativas contam a partir do fim."),
        ("A new list with x added at the end; or a new set with x added.", "Uma lista nova com x adicionado no fim; ou um conjunto novo com x adicionado."),
        ("A new list where the element at position i is replaced by x. Negative positions count from the end.", "Uma lista nova em que o elemento na posição i é substituído por x. As posições negativas contam a partir do fim."),
        ("A new list with x inserted so that it is at position i (-1 adds it at the end).", "Uma lista nova com x inserido de modo a ficar na posição i (-1 o adiciona no fim)."),
        ("A new list without the element at position i. Negative positions count from the end.", "Uma lista nova sem o elemento na posição i. As posições negativas contam a partir do fim."),
        ("The list or text in reverse order.", "A lista ou o texto em ordem inversa."),
        ("The list sorted from smallest to largest (numbers; texts letter by letter: capitals first, accented letters after z). For the largest first: `sort(list) |> reverse`.", "A lista ordenada do menor para o maior (números; textos letra por letra: primeiro as maiúsculas, e as letras acentuadas depois do z). Para o maior primeiro: `sort(list) |> reverse`."),
        ("Sorts the list by the value that the function `key` gives for each element. Elements with the same value keep their order.", "Ordena a lista pelo valor que a função `key` dá para cada elemento. Os elementos com o mesmo valor mantêm a sua ordem."),
        ("The list without duplicates (the first occurrence is kept).", "A lista sem repetições (a primeira ocorrência é mantida)."),
        ("The elements of the list in a random order.", "Os elementos da lista em uma ordem aleatória."),
        ("The part of a list or text from position `start` (included) to `end` (excluded). Negative positions count from the end.", "A parte de uma lista ou de um texto da posição `start` (incluída) até `end` (excluída). As posições negativas contam a partir do fim."),
        ("The first n elements of a list or text.", "Os n primeiros elementos de uma lista ou de um texto."),
        ("The list or text without its first n elements.", "A lista ou o texto sem os seus n primeiros elementos."),
        ("The first elements of a list (or characters of a text), as long as f is true for them.", "Os primeiros elementos de uma lista (ou caracteres de um texto), enquanto f for verdadeira para eles."),
        ("The list (or text) without its first elements for which f is true.", "A lista (ou o texto) sem os seus primeiros elementos para os quais f é verdadeira."),
        ("One element out of n of a list (or text), starting with the first. On a range: the numbers with a step.", "Um elemento a cada n de uma lista (ou de um texto), começando pelo primeiro. Em um intervalo: os números com um passo."),
        ("Cuts a list (or text) into pieces of n elements; the last piece may be shorter.", "Corta uma lista (ou um texto) em pedaços de n elementos; o último pedaço pode ser mais curto."),
        ("Every group of n neighbouring elements of a list (or text), in order: handy to compare each element with the next one.", "Cada grupo de n elementos vizinhos de uma lista (ou de um texto), em ordem: útil para comparar cada elemento com o seguinte."),
        ("Pairs each element with its position: [[0 x0] [1 x1] ...].", "Junta cada elemento com a sua posição: [[0 x0] [1 x1] ...]."),
        ("Is f true for at least one element?", "f é verdadeira para pelo menos um elemento?"),
        ("Is f true for every element?", "f é verdadeira para todos os elementos?"),
        ("The first element for which f is true, as an Option.", "O primeiro elemento para o qual f é verdadeira, como Option."),
        ("How many elements make f true; without f, how many elements there are.", "Quantos elementos tornam f verdadeira; sem f, quantos elementos existem."),
        ("The elements for which f is false: the opposite of `filter`. Also works on a set and on a dict, like `filter`.", "Os elementos para os quais f é falsa: o contrário de `filter`. Também funciona com um conjunto e com um dicionário, como `filter`."),
        ("The position of an element in a list (or of a piece of text in a text), as an Option.", "A posição de um elemento em uma lista (ou de um pedaço de texto em um texto), como Option."),
        ("The element for which the function `key` gives the smallest value (the first one if there are several).", "O elemento para o qual a função `key` dá o menor valor (o primeiro, se houver vários)."),
        ("The element for which the function `key` gives the largest value (the first one if there are several).", "O elemento para o qual a função `key` dá o maior valor (o primeiro, se houver vários)."),
        ("Joins a list of lists into one list.", "Junta uma lista de listas em uma só lista."),
        ("Like map, when f returns a list: the lists are joined.", "Como map, quando f devolve uma lista: as listas são juntadas."),
        ("Splits a list in two: [elements where f is true, elements where f is false].", "Divide uma lista em duas: [elementos em que f é verdadeira, elementos em que f é falsa]."),
        ("Groups the elements in a record: the key is the text of what `key` returns, the value the list of matching elements.", "Agrupa os elementos em um registro: a chave é o texto do que `key` devolve, o valor é a lista dos elementos correspondentes."),
        ("Is the list, text, record, dict or set empty?", "A lista, o texto, o registro, o dicionário ou o conjunto está vazio?"),
        ("The list of the field names of a record, or of the keys of a dict (in order).", "A lista dos nomes dos campos de um registro, ou das chaves de um dicionário (em ordem)."),
        ("The list of the values of a record or of a dict (in the order of its keys), or of the elements of a set (in order).", "A lista dos valores de um registro ou de um dicionário (na ordem das suas chaves), ou dos elementos de um conjunto (em ordem)."),
        ("The list of the [name value] pairs of a record, or of the [key value] pairs of a dict.", "A lista dos pares [nome valor] de um registro, ou dos pares [chave valor] de um dicionário."),
        ("Builds a record from a list of [name value] pairs: the opposite of `entries`.", "Cria um registro a partir de uma lista de pares [nome valor]: o contrário de `entries`."),
        ("A new record with the field set to the value (added or replaced); or a new dict with the key set to the value.", "Um registro novo com o campo definido com o valor (adicionado ou substituído); ou um dicionário novo com a chave definida com o valor."),
        ("A new record without this field; or a new dict without this key, or a new set without this element.", "Um registro novo sem este campo; ou um dicionário novo sem esta chave, ou um conjunto novo sem este elemento."),
        ("A new record (or dict) where f is applied to every value; the names (or keys) stay the same.", "Um registro (ou dicionário) novo em que f é aplicada a cada valor; os nomes (ou chaves) continuam os mesmos."),
        ("A dictionary: keys of any kind (but functions), each with a value, kept in the order of the keys. Made from a list of [key value] pairs (the last value of a key wins), from a record, or empty with `dict()`. Use it with get, put, contains, remove, keys, values, entries, len, map_values, filter, union...", "Um dicionário: chaves de qualquer tipo (menos funções), cada uma com um valor, mantidas na ordem das chaves. Criado a partir de uma lista de pares [chave valor] (o último valor de uma chave ganha), de um registro, ou vazio com `dict()`. Use-o com get, put, contains, remove, keys, values, entries, len, map_values, filter, union..."),
        ("A set: values (but functions) without repetition, kept in order. Made from a list, or empty with `set()`. Use it with contains, push, remove, len, values, filter, map, union, intersection, difference, is_subset.", "Um conjunto: valores (menos funções) sem repetição, mantidos em ordem. Criado a partir de uma lista, ou vazio com `set()`. Use-o com contains, push, remove, len, values, filter, map, union, intersection, difference, is_subset."),
        ("The elements of two sets together; or the pairs of two dicts, where the value of b wins for a key in both.", "Os elementos de dois conjuntos juntos; ou os pares de dois dicionários, em que o valor de b ganha para uma chave presente nos dois."),
        ("The elements of the set a that are also in b; or the pairs of the dict a whose key is in b.", "Os elementos do conjunto a que também estão em b; ou os pares do dicionário a cuja chave está em b."),
        ("The elements of the set a that are not in b; or the pairs of the dict a whose key is not in b.", "Os elementos do conjunto a que não estão em b; ou os pares do dicionário a cuja chave não está em b."),
        ("Is every element of the set a also in the set b?", "Todo elemento do conjunto a também está no conjunto b?"),
        ("The value inside `Some(x)` or `Ok(x)`. Stops the program with an error for `None` or `Err(e)`.", "O valor dentro de `Some(x)` ou `Ok(x)`. Para o programa com um erro para `None` ou `Err(e)`."),
        ("The value inside `Some(x)` or `Ok(x)`, or the default value for `None` or `Err(e)`.", "O valor dentro de `Some(x)` ou `Ok(x)`, ou o valor padrão para `None` ou `Err(e)`."),
        ("Is it `Some(...)`?", "É `Some(...)`?"),
        ("Is it `None`?", "É `None`?"),
        ("Is it `Ok(...)`?", "É `Ok(...)`?"),
        ("Is it `Err(...)`?", "É `Err(...)`?"),
        ("Chains steps that may fail: for `Some(x)` or `Ok(x)`, gives f(x), which must be an Option or a Result; `None` and `Err(e)` stay as they are.", "Encadeia etapas que podem falhar: para `Some(x)` ou `Ok(x)`, dá f(x), que deve ser uma Option ou um Result; `None` e `Err(e)` ficam como estão."),
        ("Turns an Option into a Result: `Some(x)` gives `Ok(x)`, and `None` gives `Err(error)`. Handy before `?`.", "Transforma uma Option em um Result: `Some(x)` dá `Ok(x)`, e `None` dá `Err(error)`. Útil antes de `?`."),
        ("For `Err(e)`, gives `Err(f(e))`; `Ok(x)` stays as it is. Handy to explain an error better.", "Para `Err(e)`, dá `Err(f(e))`; `Ok(x)` fica como está. Útil para explicar melhor um erro."),
        ("Reads a whole text file: `Ok(text)`, or `Err(message)` if it cannot be read.", "Lê um arquivo de texto inteiro: `Ok(text)`, ou `Err(message)` se ele não puder ser lido."),
        ("Writes a text in a file (replacing its content): `Ok(())` or `Err(message)`.", "Escreve um texto em um arquivo (substituindo o conteúdo): `Ok(())` ou `Err(message)`."),
        ("Adds a text at the end of a file, creating the file if needed: `Ok(())` or `Err(message)`.", "Adiciona um texto no fim de um arquivo, criando o arquivo se necessário: `Ok(())` ou `Err(message)`."),
        ("Does this file (or folder) exist? Always `false` in the browser.", "Este arquivo (ou pasta) existe? Sempre `false` no navegador."),
        ("What is known about a file or a folder: `Ok({is_folder size})`, with its size in bytes (0 for a folder), or `Err(message)` if it does not exist or cannot be read.", "O que se sabe sobre um arquivo ou uma pasta: `Ok({is_folder size})`, com o tamanho em bytes (0 para uma pasta), ou `Err(message)` se ele não existir ou não puder ser lido."),
        ("The names of the files and folders inside a folder, in alphabetical order: `Ok(list of texts)`, or `Err(message)`. `list_folder(\".\")` lists the current folder.", "Os nomes dos arquivos e pastas dentro de uma pasta, em ordem alfabética: `Ok(list of texts)`, ou `Err(message)`. `list_folder(\".\")` lista a pasta atual."),
        ("Creates a folder, and the folders around it that are missing: `Ok(())`, also when it already exists, or `Err(message)`.", "Cria uma pasta, e as pastas em volta dela que estiverem faltando: `Ok(())`, também quando ela já existe, ou `Err(message)`."),
        ("Deletes one file (never a folder: that is an error): `Ok(())` or `Err(message)`. A deleted file cannot be brought back.", "Apaga um arquivo (nunca uma pasta: isso é um erro): `Ok(())` ou `Err(message)`. Um arquivo apagado não pode ser recuperado."),
        ("Joins the parts of a path with `/`, which works on Linux, macOS and Windows (with `\\` if the parts already use only `\\`). Only the first part can start at a root (`/`, `C:`): a part like \"/etc\" after another one is an error.", "Junta as partes de um caminho com `/`, que funciona no Linux, no macOS e no Windows (com `\\` se as partes já usam só `\\`). Só a primeira parte pode começar em uma raiz (`/`, `C:`): uma parte como \"/etc\" depois de outra é um erro."),
        ("The parts of a path, split at each `/` or `\\`; the first part of an absolute path is its root (`/`, `C:\\`...). `join_path` puts them back together.", "As partes de um caminho, separadas em cada `/` ou `\\`; a primeira parte de um caminho absoluto é a raiz dele (`/`, `C:\\`...). `join_path` as junta de novo."),
        ("The date and time now, where the program runs: a record {year month day hour minute second offset}, where `offset` is the number of minutes the local time is ahead of UTC (0 when the system does not tell).", "A data e a hora de agora, onde o programa roda: um registro {year month day hour minute second offset}, em que `offset` é o número de minutos que a hora local está à frente do UTC (0 quando o sistema não informa)."),
        ("The date of today, where the program runs: a record {year month day}.", "A data de hoje, onde o programa roda: um registro {year month day}."),
        ("Is the value a valid date: a record {year month day} (with `hour`, `minute`, `second`, `offset` if needed) for a day that exists?", "O valor é uma data válida: um registro {year month day} (com `hour`, `minute`, `second`, `offset` se necessário) de um dia que existe?"),
        ("The date n days later (or earlier, when n is negative), at the same time of day.", "A data n dias depois (ou antes, quando n é negativo), na mesma hora do dia."),
        ("The date and time n seconds later (or earlier, when n is negative). Add `60 * minutes` or `3600 * hours` the same way.", "A data e a hora n segundos depois (ou antes, quando n é negativo). Some `60 * minutes` ou `3600 * hours` do mesmo jeito."),
        ("The number of whole days from date a to date b: negative when b is before a.", "O número de dias inteiros da data a até a data b: negativo quando b vem antes de a."),
        ("The number of seconds from date a to date b, taking their offsets into account: negative when b is before a.", "O número de segundos da data a até a data b, levando em conta os deslocamentos: negativo quando b vem antes de a."),
        ("The day of the week of a date, from 1 (Monday) to 7 (Sunday), as in ISO 8601.", "O dia da semana de uma data, de 1 (segunda-feira) a 7 (domingo), como na ISO 8601."),
        ("The number of days of a month (from 1 to 12) of a year: 28 to 31.", "O número de dias de um mês (de 1 a 12) de um ano: de 28 a 31."),
        ("Does the year have a 29 February? Every 4 years, except every 100 years, except every 400 years.", "O ano tem um 29 de fevereiro? A cada 4 anos, exceto a cada 100 anos, exceto a cada 400 anos."),
        (
            "Checks that a property holds for many values made by a generator (100, or `cases`): the function is called with each value and must give `true` (or `()`, `Some(...)`, `Ok(...)`). When a value makes it false or stops it with an error, that value is simplified as much as possible (shrinking) and shown, with the seed that made it: the same values come back on every run. The property may also come last: `check_all(ints() fn(x) = x + 0 == x)`.",
            "Verifica que uma propriedade vale para muitos valores criados por um gerador (100, ou `cases`): a função é chamada com cada valor e deve dar `true` (ou `()`, `Some(...)`, `Ok(...)`). Quando um valor a torna falsa ou a para com um erro, esse valor é simplificado o máximo possível (shrinking) e mostrado, com a semente que o gerou: os mesmos valores voltam a cada execução. A propriedade também pode vir por último: `check_all(ints() fn(x) = x + 0 == x)`.",
        ),
        ("A list of `n` values (10 if not given) made by a generator, to see what `check_all` will try.", "Uma lista de `n` valores (10 se não for dado) criados por um gerador, para ver o que `check_all` vai testar."),
        ("A generator of whole numbers from `min` to `max` (from -1000 to 1000 if not given), often near 0 and at the edges. A failing number is simplified towards 0.", "Um gerador de números inteiros de `min` a `max` (de -1000 a 1000 se não forem dados), muitas vezes perto de 0 e nas bordas. Um número que falha é simplificado em direção a 0."),
        ("A generator of decimal numbers from `min` to `max` (from -1000.0 to 1000.0 if not given).", "Um gerador de números decimais de `min` a `max` (de -1000.0 a 1000.0 se não forem dados)."),
        ("A generator of texts of at most `max_length` characters (20 if not given): letters mostly, with digits, spaces, punctuation and accents. A failing text is made shorter and simpler.", "Um gerador de textos de no máximo `max_length` caracteres (20 se não for dado): principalmente letras, com algarismos, espaços, pontuação e acentos. Um texto que falha é deixado mais curto e mais simples."),
        ("A generator of `true` and `false`.", "Um gerador de `true` e `false`."),
        ("A generator of lists of at most `max_length` elements (10 if not given), each made by `generator`. A failing list is made shorter, then its elements simpler.", "Um gerador de listas de no máximo `max_length` elementos (10 se não for dado), cada um criado por `generator`. Uma lista que falha é deixada mais curta, e depois os elementos dela mais simples."),
        ("A generator that picks one of the values of a list. A failing value is replaced by one written before it.", "Um gerador que escolhe um dos valores de uma lista. Um valor que falha é substituído por um escrito antes dele."),
        ("A generator of records, with a generator for each field: `records_of({name: texts() age: ints(0 120)})`. Handy to give several values to `check_all`.", "Um gerador de registros, com um gerador para cada campo: `records_of({name: texts() age: ints(0 120)})`. Útil para dar vários valores a `check_all`."),
        ("January", "janeiro"),
        ("February", "fevereiro"),
        ("March", "março"),
        ("April", "abril"),
        ("May", "maio"),
        ("June", "junho"),
        ("July", "julho"),
        ("August", "agosto"),
        ("September", "setembro"),
        ("October", "outubro"),
        ("November", "novembro"),
        ("December", "dezembro"),
        // docs/exercises: the exercises of `rythme exercise` (see src/exercise.rs)
        ("# --- Tests (do not change them) ---", "# --- Testes (não os altere) ---"),
        ("to do", "a fazer"),
        ("01-values", "01-valores"),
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
            r#"# Exercício 01 · Primeiros valores  ★☆☆
#
# Um nome recebe um valor com `=`, e fica com esse valor até receber
# outro.
#
# Enunciado
#   `segundos_por_minuto` já está dado. Substitua cada `0` (e o texto
#   vazio) abaixo por uma expressão que use os nomes definidos antes:
#   - `segundos_por_hora`: o número de segundos em uma hora;
#   - `segundos_por_dia`: o número de segundos em um dia;
#   - `segundos_por_semana`: o número de segundos em uma semana;
#   - `resumo`: o texto "Uma semana tem 604800 segundos.", em que o número
#     vem de `segundos_por_semana` (não o digite você mesmo).
#
# Dicas
#   1. Uma hora tem 60 minutos: `60 * segundos_por_minuto`.
#   2. Um dia tem 24 horas, uma semana tem 7 dias.
#   3. Dentro de um texto, `{nome}` é substituído pelo valor de `nome`:
#      "Eu tenho {quantidade} maçãs".
#
# Confira seu trabalho:  rythme exercise check 01-valores.ry
#                   ou:  rythme test 01-valores.ry

segundos_por_minuto = 60
segundos_por_hora = 0
segundos_por_dia = 0
segundos_por_semana = 0
resumo = ""

# --- Testes (não os altere) ---

test "segundos em uma hora" = assert_eq(segundos_por_hora 3600)

test "segundos em um dia" = assert_eq(segundos_por_dia 86400)

test "segundos em uma semana" = assert_eq(segundos_por_semana 604800)

test "o resumo" = assert_eq(resumo "Uma semana tem 604800 segundos.")
"#,
        ),
        ("02-texts", "02-textos"),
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
            r#"# Exercício 02 · Textos  ★☆☆
#
# Uma função recebe valores e devolve um valor novo:
#   fn dobro(x) = x * 2
#
# Enunciado
#   Escreva as quatro funções abaixo para que os testes delas passem:
#   - `cumprimentar(nome)` dá "Olá, Ada!" para "Ada";
#   - `gritar(texto)` dá o texto em maiúsculas seguido de "!";
#   - `iniciais(nome sobrenome)` dá "A.L." para "Ada" e "Lovelace";
#   - `apresentar(nome idade)` dá "Ada tem 36 anos.".
#
# Dicas
#   1. "Olá, {nome}!" insere o valor de `nome` no texto.
#   2. `upper("oi")` é "OI", e `+` junta dois textos: "OI" + "!".
#   3. `palavra[0]` é o primeiro caractere de `palavra`; ele também pode ir
#      entre chaves: "{palavra[0]}.".
#
# Confira seu trabalho:  rythme exercise check 02-textos.ry
#                   ou:  rythme test 02-textos.ry

## Um cumprimento para `nome`.
fn cumprimentar(nome) = fail("a fazer")

## O texto em maiúsculas, seguido de "!".
fn gritar(texto) = fail("a fazer")

## As iniciais de uma pessoa, cada uma seguida de um ponto.
fn iniciais(nome sobrenome) = fail("a fazer")

## Uma frase que apresenta uma pessoa.
fn apresentar(nome idade) = fail("a fazer")

# --- Testes (não os altere) ---

test "cumprimentar" = assert_eq(cumprimentar("Ada") "Olá, Ada!")

test "cumprimentar outra pessoa" = assert_eq(cumprimentar("Alan") "Olá, Alan!")

test "gritar"
  assert_eq(gritar("olá") "OLÁ!")
  assert_eq(gritar("Pare") "PARE!")
end

test "iniciais"
  assert_eq(iniciais("Ada" "Lovelace") "A.L.")
  assert_eq(iniciais("grace" "hopper") "g.h.")
end

test "apresentar" = assert_eq(apresentar("Ada" 36) "Ada tem 36 anos.")
"#,
        ),
        ("03-arithmetic", "03-aritmetica"),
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
            r#"# Exercício 03 · Aritmética  ★☆☆
#
# Os números são inteiros (Int: 3) ou decimais (Float: 3.5). `/` sempre dá
# um Float (`7 / 2` é 3.5); `//` divide e arredonda para baixo (`7 // 2` é
# 3) e `%` dá o resto (`7 % 2` é 1).
#
# Enunciado
#   - `quadrado(x)`: x vezes x;
#   - `media(a b)`: a média de dois números;
#   - `fahrenheit(celsius)`: a temperatura em graus Fahrenheit
#     (multiplique por 9, divida por 5, some 32);
#   - `hipotenusa(a b)`: o lado maior de um triângulo retângulo cujos
#     outros dois lados são a e b (a raiz quadrada de a² + b²);
#   - `minutos_e_segundos(total)`: para um número de segundos, um texto
#     como "2 min 5 s" (para 125).
#
# Dicas
#   1. `sqrt(16)` é 4.0.
#   2. `125 // 60` é 2 e `125 % 60` é 5.
#   3. `3 == 3.0` é verdadeiro: um Int e um Float com o mesmo valor são
#      iguais.
#
# Confira seu trabalho:  rythme exercise check 03-aritmetica.ry
#                   ou:  rythme test 03-aritmetica.ry

fn quadrado(x) = fail("a fazer")

fn media(a b) = fail("a fazer")

fn fahrenheit(celsius) = fail("a fazer")

fn hipotenusa(a b) = fail("a fazer")

fn minutos_e_segundos(total) = fail("a fazer")

# --- Testes (não os altere) ---

test "quadrado"
  assert_eq(quadrado(3) 9)
  assert_eq(quadrado(-4) 16)
  assert_eq(quadrado(1.5) 2.25)
end

test "média"
  assert_eq(media(2 4) 3)
  assert_eq(media(1 2) 1.5)
end

test "fahrenheit"
  assert_eq(fahrenheit(0) 32)
  assert_eq(fahrenheit(100) 212)
  assert_eq(fahrenheit(-40) -40)
end

test "hipotenusa"
  assert_eq(hipotenusa(3 4) 5)
  assert_eq(hipotenusa(5 12) 13)
end

test "minutos e segundos"
  assert_eq(minutos_e_segundos(125) "2 min 5 s")
  assert_eq(minutos_e_segundos(59) "0 min 59 s")
  assert_eq(minutos_e_segundos(600) "10 min 0 s")
end
"#,
        ),
        ("04-choosing", "04-escolher"),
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
            r#"# Exercício 04 · Escolher com `if`  ★☆☆
#
# `if condicao then valor else outro_valor` é uma expressão: dá um valor,
# então o `else` é sempre necessário. `else if` encadeia várias condições.
#
# Enunciado
#   Sem usar as funções embutidas `abs`, `min` e `max`:
#   - `absoluto(n)`: n sem o sinal (`absoluto(-5)` é 5);
#   - `maior(a b)`: o maior de dois números;
#   - `conceito(nota)`: para uma nota de 0 a 100, "A" a partir de 90, "B" a
#     partir de 80, "C" a partir de 70, "D" a partir de 60, e "F" abaixo de
#     60;
#   - `preco_ingresso(idade)`: 0 abaixo de 4 anos, 5 abaixo de 12, 12 a
#     partir de 65, e 10 nos outros casos.
#
# Dicas
#   1. `if n < 0 then -n else n`
#   2. Teste primeiro o conceito mais alto:
#      `if nota >= 90 then "A" else if ...`.
#   3. Um `if` longo pode continuar nas linhas seguintes, cada uma começando
#      com `else if`.
#
# Confira seu trabalho:  rythme exercise check 04-escolher.ry
#                   ou:  rythme test 04-escolher.ry

fn absoluto(n) = fail("a fazer")

fn maior(a b) = fail("a fazer")

fn conceito(nota) = fail("a fazer")

fn preco_ingresso(idade) = fail("a fazer")

# --- Testes (não os altere) ---

test "absoluto"
  assert_eq(absoluto(-5) 5)
  assert_eq(absoluto(7) 7)
  assert_eq(absoluto(0) 0)
end

test "maior"
  assert_eq(maior(3 8) 8)
  assert_eq(maior(8 3) 8)
  assert_eq(maior(-1 -2) -1)
end

test "conceito"
  assert_eq(conceito(95) "A")
  assert_eq(conceito(90) "A")
  assert_eq(conceito(85) "B")
  assert_eq(conceito(70) "C")
  assert_eq(conceito(61) "D")
  assert_eq(conceito(12) "F")
end

test "preço do ingresso"
  assert_eq(preco_ingresso(2) 0)
  assert_eq(preco_ingresso(4) 5)
  assert_eq(preco_ingresso(11) 5)
  assert_eq(preco_ingresso(30) 10)
  assert_eq(preco_ingresso(65) 12)
end
"#,
        ),
        ("05-logic", "05-logica"),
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
            r#"# Exercício 05 · Verdadeiro ou falso  ★☆☆
#
# As comparações (`==`, `!=`, `<`, `<=`, `>`, `>=`) dão um Bool: `true` ou
# `false`. `and`, `or` e `not` combinam Bools.
#
# Enunciado
#   Cada função dá um Bool, e nenhuma precisa de `if`:
#   - `e_multiplo(n d)`: n é múltiplo de d?
#   - `esta_entre(x baixo alto)`: x está entre baixo e alto (os dois
#     incluídos)?
#   - `e_bissexto(ano)`: um ano é bissexto quando é múltiplo de 4, exceto
#     os múltiplos de 100 que não são múltiplos de 400 (2000 é bissexto,
#     1900 não); a biblioteca também tem isso, como `is_leap_year`, mas
#     aqui você escreve a regra você mesmo;
#   - `ou_exclusivo(a b)`: exatamente um de a e b é verdadeiro?
#
# Dicas
#   1. n é múltiplo de d quando o resto `n % d` é 0.
#   2. `x >= baixo and x <= alto`
#   3. Escreva a regra dos anos bissextos com a primeira função:
#      `e_multiplo(ano 4) and (...)`.
#   4. Dois Bools também podem ser comparados com `!=`.
#
# Confira seu trabalho:  rythme exercise check 05-logica.ry
#                   ou:  rythme test 05-logica.ry

fn e_multiplo(n d) = fail("a fazer")

fn esta_entre(x baixo alto) = fail("a fazer")

fn e_bissexto(ano) = fail("a fazer")

fn ou_exclusivo(a b) = fail("a fazer")

# --- Testes (não os altere) ---

test "múltiplos"
  assert(e_multiplo(12 3) "12 é múltiplo de 3")
  assert(not e_multiplo(12 5) "12 não é múltiplo de 5")
  assert(e_multiplo(0 7) "0 é múltiplo de todos os números")
end

test "entre"
  assert(esta_entre(5 1 10) "5 está entre 1 e 10")
  assert(esta_entre(1 1 10) "os limites estão incluídos")
  assert(esta_entre(10 1 10) "os limites estão incluídos")
  assert(not esta_entre(11 1 10) "11 é grande demais")
  assert(not esta_entre(0 1 10) "0 é pequeno demais")
end

test "anos bissextos"
  assert_eq(e_bissexto(2024) true)
  assert_eq(e_bissexto(2023) false)
  assert_eq(e_bissexto(1900) false)
  assert_eq(e_bissexto(2000) true)
end

test "ou exclusivo"
  assert_eq(ou_exclusivo(true false) true)
  assert_eq(ou_exclusivo(false true) true)
  assert_eq(ou_exclusivo(true true) false)
  assert_eq(ou_exclusivo(false false) false)
end
"#,
        ),
        ("06-cases", "06-casos"),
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
            r#"# Exercício 06 · Uma definição por caso  ★☆☆
#
# Uma função pode ser escrita em várias definições, tentadas em ordem. Um
# parâmetro pode ser um valor (`fn f(0) = ...`), e uma guarda (`if ...`
# antes do `=`) acrescenta uma condição:
#   fn descrever(0) = "zero"
#   fn descrever(n) if n < 0 = "negativo"
#   fn descrever(_) = "positivo"
#
# Enunciado
#   - `plural(n palavra)`: "1 gato" para 1, mas "0 gatos", "2 gatos"...
#   - `fizzbuzz(n)`: "FizzBuzz" se n é múltiplo de 3 e de 5, "Fizz" para os
#     outros múltiplos de 3, "Buzz" para os outros múltiplos de 5, e o
#     número como texto nos outros casos;
#   - `tipo_de_dia(dia)`: "fim de semana" para "sábado" e "domingo",
#     "dia útil" para qualquer outro texto.
#
# Dicas
#   1. Comece pelo caso particular: `fn plural(1 palavra) = ...`, e depois
#      o caso geral na linha seguinte.
#   2. A ordem importa: teste "FizzBuzz" antes de "Fizz" e "Buzz".
#   3. `text(15)` é "15".
#   4. `_` aceita qualquer coisa, e costuma ser o último caso.
#
# Confira seu trabalho:  rythme exercise check 06-casos.ry
#                   ou:  rythme test 06-casos.ry

fn plural(n palavra) = fail("a fazer")

fn fizzbuzz(n) = fail("a fazer")

fn tipo_de_dia(dia) = fail("a fazer")

# --- Testes (não os altere) ---

test "plural"
  assert_eq(plural(1 "gato") "1 gato")
  assert_eq(plural(2 "gato") "2 gatos")
  assert_eq(plural(0 "cachorro") "0 cachorros")
end

test "fizzbuzz"
  assert_eq(fizzbuzz(1) "1")
  assert_eq(fizzbuzz(3) "Fizz")
  assert_eq(fizzbuzz(10) "Buzz")
  assert_eq(fizzbuzz(30) "FizzBuzz")
  assert_eq(fizzbuzz(31) "31")
end

test "os quinze primeiros" = assert_eq(1..15 |> map(fizzbuzz) |> join(" ") "1 2 Fizz 4 Buzz Fizz 7 8 Fizz Buzz 11 Fizz 13 14 FizzBuzz")

test "tipo de dia"
  assert_eq(tipo_de_dia("sábado") "fim de semana")
  assert_eq(tipo_de_dia("domingo") "fim de semana")
  assert_eq(tipo_de_dia("segunda") "dia útil")
end
"#,
        ),
        ("07-recursion", "07-recursao"),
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
            r#"# Exercício 07 · Recursão  ★★☆
#
# Para repetir sem um laço, uma função chama a si mesma. Toda função
# recursiva precisa de um caso base, que para, e de um caso recursivo,
# que aproxima o problema do caso base:
#   fn contagem(0) = "decolar!"
#   fn contagem(n) = "{n} " + contagem(n - 1)
#
# Enunciado
#   - `fatorial(n)`: 1 × 2 × ... × n, e `fatorial(0)` é 1;
#   - `soma_ate(n)`: 1 + 2 + ... + n, e `soma_ate(0)` é 0;
#   - `potencia(x n)`: x elevado a n, para n ≥ 0, sem `**` nem `pow`.
#
# Dicas
#   1. `fatorial(5)` é `5 * fatorial(4)`.
#   2. Quanto é `potencia(x 0)`? E `potencia(x n)` comparado com
#      `potencia(x n - 1)`?
#   3. Uma função que nunca chega ao caso base para com o erro E014:
#      verifique se n diminui a cada chamada.
#
# Confira seu trabalho:  rythme exercise check 07-recursao.ry
#                   ou:  rythme test 07-recursao.ry

fn fatorial(n) = fail("a fazer")

fn soma_ate(n) = fail("a fazer")

fn potencia(x n) = fail("a fazer")

# --- Testes (não os altere) ---

test "fatorial"
  assert_eq(fatorial(0) 1)
  assert_eq(fatorial(1) 1)
  assert_eq(fatorial(5) 120)
  assert_eq(fatorial(10) 3628800)
end

test "soma até"
  assert_eq(soma_ate(0) 0)
  assert_eq(soma_ate(1) 1)
  assert_eq(soma_ate(10) 55)
  assert_eq(soma_ate(100) 5050)
end

test "potência"
  assert_eq(potencia(2 0) 1)
  assert_eq(potencia(2 10) 1024)
  assert_eq(potencia(3 4) 81)
  assert_eq(potencia(1.5 2) 2.25)
end
"#,
        ),
        ("08-digits", "08-digitos"),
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
            r#"# Exercício 08 · Os dígitos de um número  ★★☆
#
# `n % 10` é o último dígito de n, e `n // 10` é n sem o último dígito:
# para 472, são 2 e 47.
#
# Enunciado
#   Para números inteiros n ≥ 0, e com recursão (sem transformar o número
#   em texto):
#   - `quantidade_de_digitos(n)`: quantos dígitos n tem (0 tem um dígito);
#   - `soma_dos_digitos(n)`: a soma dos dígitos de n;
#   - `inverter_numero(n)`: os dígitos na ordem inversa (1230 dá 321).
#
# Dicas
#   1. Um número menor que 10 tem um único dígito: esse é o caso base.
#   2. `soma_dos_digitos(472)` é `2 + soma_dos_digitos(47)`.
#   3. Para `inverter_numero`, escreva uma função auxiliar com um parâmetro
#      a mais, o número construído até agora:
#      `inverter_a_partir(n construido)`, com
#      `inverter_a_partir(0 construido) = construido`. Cada passo leva o
#      último dígito de n para o fim de `construido`:
#      `construido * 10 + n % 10`.
#   4. Ou sem função auxiliar: com `fn inverter_numero(n construido = 0)`,
#      `construido` é 0 para as chamadas que não o dão.
#
# Confira seu trabalho:  rythme exercise check 08-digitos.ry
#                   ou:  rythme test 08-digitos.ry

fn quantidade_de_digitos(n) = fail("a fazer")

fn soma_dos_digitos(n) = fail("a fazer")

fn inverter_numero(n) = fail("a fazer")

# --- Testes (não os altere) ---

test "quantidade de dígitos"
  assert_eq(quantidade_de_digitos(0) 1)
  assert_eq(quantidade_de_digitos(7) 1)
  assert_eq(quantidade_de_digitos(472) 3)
  assert_eq(quantidade_de_digitos(1000000) 7)
end

test "soma dos dígitos"
  assert_eq(soma_dos_digitos(0) 0)
  assert_eq(soma_dos_digitos(472) 13)
  assert_eq(soma_dos_digitos(99999) 45)
end

test "inverter um número"
  assert_eq(inverter_numero(472) 274)
  assert_eq(inverter_numero(1230) 321)
  assert_eq(inverter_numero(5) 5)
end
"#,
        ),
        ("09-accumulators", "09-acumuladores"),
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
            r#"# Exercício 09 · Acumuladores e chamadas de cauda  ★★☆
#
# Em `n + soma_ate(n - 1)`, a adição espera a chamada terminar: um milhão
# de chamadas aninhadas para com o erro E014 ("chamadas aninhadas
# demais"). Quando a chamada recursiva é a última coisa que a função faz
# (uma chamada de cauda), nada espera, e não há limite. Um parâmetro extra,
# o acumulador, carrega o resultado construído até agora:
#   fn soma_a_partir(0 total) = total
#   fn soma_a_partir(n total) = soma_a_partir(n - 1 total + n)
#
# Enunciado
#   - `soma_grande(n)`: 1 + 2 + ... + n, que precisa funcionar para
#     n = 1000000;
#   - `passos_collatz(n)`: para n ≥ 1, o número de passos para chegar a 1,
#     em que um passo divide um número par por 2 e transforma um número
#     ímpar em 3 × n + 1 (6 → 3 → 10 → 5 → 16 → 8 → 4 → 2 → 1 leva 8
#     passos);
#   - `fib(n)`: o n-ésimo número de Fibonacci (0, 1, 1, 2, 3, 5, 8...: cada
#     um é a soma dos dois anteriores), rápido mesmo para n = 90.
#
# Dicas
#   1. `soma_grande(n)` pode simplesmente chamar uma função auxiliar:
#      `soma_a_partir(n 0)`.
#   2. `collatz_a_partir(n passos)`: quando n é 1, a resposta é `passos`.
#   3. `fib(n) = fib(n - 1) + fib(n - 2)` está correto, mas é muito lento,
#      porque calcula os mesmos números várias e várias vezes. Em vez
#      disso, carregue os dois últimos números: `fib_a_partir(n a b)`, em
#      que a e b são dois números de Fibonacci vizinhos, começando com
#      `fib_a_partir(n 0 1)`.
#
# Confira seu trabalho:  rythme exercise check 09-acumuladores.ry
#                   ou:  rythme test 09-acumuladores.ry

fn soma_grande(n) = fail("a fazer")

fn passos_collatz(n) = fail("a fazer")

fn fib(n) = fail("a fazer")

# --- Testes (não os altere) ---

test "soma grande"
  assert_eq(soma_grande(10) 55)
  assert_eq(soma_grande(1000000) 500000500000)
end

test "passos de collatz"
  assert_eq(passos_collatz(1) 0)
  assert_eq(passos_collatz(6) 8)
  assert_eq(passos_collatz(27) 111)
end

test "fibonacci"
  assert_eq(0..10 |> map(fib) [0 1 1 2 3 5 8 13 21 34 55])
  assert_eq(fib(90) 2880067194370816120)
end
"#,
        ),
        ("10-divisors", "10-divisores"),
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
            r#"# Exercício 10 · Divisores e números primos  ★★☆
#
# A recursão também pode testar cada candidato, um depois do outro, até
# encontrar uma resposta.
#
# Enunciado
#   - `meu_mdc(a b)`: o máximo divisor comum de dois números inteiros
#     ≥ 0, com o método de Euclides: o mdc de a e 0 é a, e o mdc de a e b é
#     o mdc de b e `a % b` (sem a função embutida `gcd`);
#   - `e_primo(n)`: n é um número primo (um número ≥ 2 cujos únicos
#     divisores são 1 e ele mesmo)?
#   - `proximo_primo(n)`: o menor número primo estritamente maior que n.
#
# Dicas
#   1. O método de Euclides já está escrito como dois casos: traduza-o.
#   2. Para `e_primo`, escreva uma função auxiliar
#      `sem_divisor_a_partir(n d)` que testa d, depois d + 1... Ela pode
#      parar assim que `d * d > n`.
#   3. `proximo_primo(n)` testa n + 1: se for primo, essa é a resposta;
#      senão, a resposta é `proximo_primo(n + 1)`.
#   4. Um laço também serve: em `while true do ... end`, some 1 a n, e saia
#      com `break` assim que n for primo.
#
# Confira seu trabalho:  rythme exercise check 10-divisores.ry
#                   ou:  rythme test 10-divisores.ry

fn meu_mdc(a b) = fail("a fazer")

fn e_primo(n) = fail("a fazer")

fn proximo_primo(n) = fail("a fazer")

# --- Testes (não os altere) ---

test "mdc"
  assert_eq(meu_mdc(12 18) 6)
  assert_eq(meu_mdc(17 5) 1)
  assert_eq(meu_mdc(7 0) 7)
  assert_eq(meu_mdc(0 9) 9)
end

test "números primos"
  assert_eq(1..30 |> filter(e_primo) [2 3 5 7 11 13 17 19 23 29])
  assert_eq(e_primo(0) false)
  assert_eq(e_primo(7919) true)
  assert_eq(e_primo(7917) false)
end

test "próximo primo"
  assert_eq(proximo_primo(1) 2)
  assert_eq(proximo_primo(13) 17)
  assert_eq(proximo_primo(100) 101)
end
"#,
        ),
        ("11-list-patterns", "11-padroes-de-listas"),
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
            r#"# Exercício 11 · Desmontar listas  ★★☆
#
# Uma lista é ou vazia, `[]`, ou um primeiro elemento seguido do resto da
# lista, `[primeiro ..resto]`. Uma função sobre listas costuma ter uma
# definição para cada um desses dois casos:
#   fn contar_elementos([]) = 0
#   fn contar_elementos([_ ..resto]) = 1 + contar_elementos(resto)
#
# Enunciado
#   Com recursão, e sem as funções embutidas `len`, `sum`, `max` e
#   `contains`:
#   - `total(lista)`: a soma dos números da lista;
#   - `o_maior(lista)`: o maior elemento de uma lista não vazia;
#   - `tem_valor(lista x)`: x é um elemento da lista?
#   - `o_ultimo(lista)`: o último elemento de uma lista não vazia.
#
# Dicas
#   1. O total de uma lista vazia é 0.
#   2. Uma lista de um elemento, `[x]`, é um bom caso base para `o_maior` e
#      `o_ultimo`.
#   3. O maior de `[x ..resto]` é o maior entre x e o maior de resto.
#   4. `tem_valor`: uma lista vazia não contém nada; senão, ou o primeiro
#      elemento é x, ou x está no resto (`or`).
#   5. `rythme check` avisa (W002) sobre um caso esquecido, aqui a lista
#      vazia. Ela não tem maior elemento: diga isso com
#      `fn o_maior([]) = fail("a lista está vazia")`.
#
# Confira seu trabalho:  rythme exercise check 11-padroes-de-listas.ry
#                   ou:  rythme test 11-padroes-de-listas.ry

fn total(lista) = fail("a fazer")

fn o_maior(lista) = fail("a fazer")

fn tem_valor(lista x) = fail("a fazer")

fn o_ultimo(lista) = fail("a fazer")

# --- Testes (não os altere) ---

test "total"
  assert_eq(total([]) 0)
  assert_eq(total([4]) 4)
  assert_eq(total([1 2 3 4]) 10)
end

test "o maior"
  assert_eq(o_maior([7]) 7)
  assert_eq(o_maior([3 9 2]) 9)
  assert_eq(o_maior([-3 -1 -2]) -1)
end

test "tem o valor"
  assert_eq(tem_valor([1 2 3] 2) true)
  assert_eq(tem_valor([1 2 3] 5) false)
  assert_eq(tem_valor([] 1) false)
  assert_eq(tem_valor(["a" "b"] "b") true)
end

test "o último"
  assert_eq(o_ultimo([1 2 3]) 3)
  assert_eq(o_ultimo(["único"]) "único")
end
"#,
        ),
        ("12-building-lists", "12-construir-listas"),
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
            r#"# Exercício 12 · Construir listas  ★★☆
#
# `[x ..resto]` também constrói uma lista: x seguido dos elementos de
# resto. As listas nunca mudam: uma função devolve uma lista nova.
#   fn zeros(0) = []
#   fn zeros(n) = [0 ..zeros(n - 1)]
#
# Enunciado
#   Com recursão, e sem `map`, `reverse` nem intervalos (`1..n`):
#   - `contagem_regressiva(n)`: a lista [n, n - 1, ..., 1, 0];
#   - `repetir_valor(x n)`: uma lista com n vezes o valor x;
#   - `dobrar_todos(lista)`: cada número da lista multiplicado por 2;
#   - `invertida(lista)`: os elementos na ordem inversa.
#
# Dicas
#   1. `contagem_regressiva(0)` é `[0]`.
#   2. `dobrar_todos([x ..resto])` começa com `x * 2`.
#   3. Para `invertida`, use um acumulador: `inverter_sobre(lista feito)`
#      passa o primeiro elemento de lista para a frente de feito, até lista
#      ficar vazia.
#      `inverter_sobre([1 2 3] [])` → `inverter_sobre([2 3] [1])` →
#      `inverter_sobre([3] [2 1])`.
#
# Confira seu trabalho:  rythme exercise check 12-construir-listas.ry
#                   ou:  rythme test 12-construir-listas.ry

fn contagem_regressiva(n) = fail("a fazer")

fn repetir_valor(x n) = fail("a fazer")

fn dobrar_todos(lista) = fail("a fazer")

fn invertida(lista) = fail("a fazer")

# --- Testes (não os altere) ---

test "contagem regressiva"
  assert_eq(contagem_regressiva(0) [0])
  assert_eq(contagem_regressiva(3) [3 2 1 0])
end

test "repetir um valor"
  assert_eq(repetir_valor("a" 3) ["a" "a" "a"])
  assert_eq(repetir_valor(1 0) [])
end

test "dobrar todos"
  assert_eq(dobrar_todos([1 2 3]) [2 4 6])
  assert_eq(dobrar_todos([]) [])
end

test "invertida"
  assert_eq(invertida([1 2 3]) [3 2 1])
  assert_eq(invertida([]) [])
  assert_eq(invertida(["x"]) ["x"])
end

test "a lista original não muda"
  numeros = [1 2 3]
  invertida(numeros)
  assert_eq(numeros [1 2 3])
end
"#,
        ),
        ("13-library", "13-biblioteca"),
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
            r#"# Exercício 13 · As funções de listas  ★★☆
#
# A maior parte do trabalho com listas não precisa de recursão: as funções
# embutidas fazem isso. `1..5` é a lista [1 2 3 4 5]; `map(lista f)`
# aplica f a cada elemento; `filter(lista f)` mantém os elementos para os
# quais f dá true; `sum`, `len`, `sort`, `reverse`, `take`...
# `rythme help lists` mostra todas.
#
# Enunciado
#   - `quadrados(n)`: a lista [1, 4, 9, ..., n × n];
#   - `pares(lista)`: os números pares da lista, na mesma ordem;
#   - `soma_dos_multiplos(limite)`: a soma dos números de 1 a limite - 1
#     que são múltiplos de 3 ou de 5;
#   - `media_de(lista)`: a média dos números de uma lista não vazia;
#   - `os_tres_menores(lista)`: os três menores números, do menor para o
#     maior.
#
# Dicas
#   1. `map(1..n quadrado)` com uma função `quadrado` escrita por você, ou
#      `map(1..n fn(x) = x * x)` (uma função anônima, veja o
#      exercício 14).
#   2. `is_even` é uma função embutida: `filter(lista is_even)`.
#   3. `1..0` é a lista vazia `[]`.
#   4. `sort` e depois `take`.
#
# Confira seu trabalho:  rythme exercise check 13-biblioteca.ry
#                   ou:  rythme test 13-biblioteca.ry

fn quadrados(n) = fail("a fazer")

fn pares(lista) = fail("a fazer")

fn soma_dos_multiplos(limite) = fail("a fazer")

fn media_de(lista) = fail("a fazer")

fn os_tres_menores(lista) = fail("a fazer")

# --- Testes (não os altere) ---

test "quadrados"
  assert_eq(quadrados(5) [1 4 9 16 25])
  assert_eq(quadrados(0) [])
end

test "pares" = assert_eq(pares([5 2 8 1 4]) [2 8 4])

test "soma dos múltiplos"
  assert_eq(soma_dos_multiplos(10) 23)
  assert_eq(soma_dos_multiplos(1000) 233168)
end

test "média"
  assert_eq(media_de([1 2 3 4]) 2.5)
  assert_eq(media_de([7]) 7)
end

test "os três menores"
  assert_eq(os_tres_menores([5 1 4 2 3]) [1 2 3])
  assert_eq(os_tres_menores([9 8]) [8 9])
end
"#,
        ),
        ("14-anonymous-functions", "14-funcoes-anonimas"),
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
            r#"# Exercício 14 · Funções anônimas  ★★☆
#
# `fn(x) = x * 2` é uma função sem nome, escrita bem onde é necessária.
# Ela pode usar os nomes ao seu redor:
#   fn somar_a_todos(lista n) = map(lista fn(x) = x + n)
#
# Enunciado
#   - `com_imposto(precos porcentagem)`: cada preço aumentado em
#     `porcentagem` %;
#   - `palavras_longas(palavras n)`: as palavras que têm mais de n
#     caracteres;
#   - `comprimentos(palavras)`: o comprimento de cada palavra;
#   - `todos_positivos(lista)`: todos os números são maiores que 0?
#   - `quantos_acima(lista limite)`: quantos números são maiores que
#     limite.
#
# Dicas
#   1. Um preço p aumentado em 20 % é `p + p * 20 / 100`.
#   2. `len("casa")` é 4.
#   3. `all(lista f)` é true quando f dá true para todos os elementos, e
#      `count(lista f)` conta os elementos para os quais f dá true.
#
# Confira seu trabalho:  rythme exercise check 14-funcoes-anonimas.ry
#                   ou:  rythme test 14-funcoes-anonimas.ry

fn com_imposto(precos porcentagem) = fail("a fazer")

fn palavras_longas(palavras n) = fail("a fazer")

fn comprimentos(palavras) = fail("a fazer")

fn todos_positivos(lista) = fail("a fazer")

fn quantos_acima(lista limite) = fail("a fazer")

# --- Testes (não os altere) ---

test "com imposto"
  assert_eq(com_imposto([100 50] 20) [120 60])
  assert_eq(com_imposto([10] 0) [10])
end

test "palavras longas" = assert_eq(palavras_longas(["a" "árvore" "é" "verde"] 3) ["árvore" "verde"])

test "comprimentos" = assert_eq(comprimentos(["a" "casa" "é"]) [1 4 1])

test "todos positivos"
  assert_eq(todos_positivos([1 5 3]) true)
  assert_eq(todos_positivos([1 -5 3]) false)
  assert_eq(todos_positivos([]) true)
end

test "quantos acima" = assert_eq(quantos_acima([3 10 7 12] 5) 3)
"#,
        ),
        ("15-functions-as-values", "15-funcoes-como-valores"),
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
            r#"# Exercício 15 · Funções são valores  ★★☆
#
# Uma função pode ser passada para outra função, e uma função pode devolver
# uma função nova:
#   fn duas_vezes(f) = fn(x) = f(f(x))
#   somar_dois = duas_vezes(fn(x) = x + 1)      # somar_dois(5) é 7
#
# Enunciado
#   - `aplicar_duas_vezes(f x)`: f aplicada a x, e depois f aplicada ao
#     resultado;
#   - `compor(f g)`: uma função nova que aplica g, e depois f;
#   - `somador(n)`: uma função nova que soma n ao seu argumento;
#   - `meu_map(lista f)` e `meu_filter(lista f)`: suas próprias versões
#     de `map` e `filter`, com recursão.
#
# Dicas
#   1. `compor(f g)` dá `fn(x) = ...`.
#   2. `meu_map([x ..resto] f)` começa com `f(x)`.
#   3. `meu_filter([x ..resto] f)`: mantenha x só se `f(x)` for true, e
#      depois continue com resto.
#
# Confira seu trabalho:  rythme exercise check 15-funcoes-como-valores.ry
#                   ou:  rythme test 15-funcoes-como-valores.ry

fn aplicar_duas_vezes(f x) = fail("a fazer")

fn compor(f g) = fail("a fazer")

fn somador(n) = fail("a fazer")

fn meu_map(lista f) = fail("a fazer")

fn meu_filter(lista f) = fail("a fazer")

# --- Testes (não os altere) ---

test "aplicar duas vezes"
  assert_eq(aplicar_duas_vezes(fn(x) = x * 3 2) 18)
  assert_eq(aplicar_duas_vezes(upper "oi") "OI")
end

test "compor"
  mais_um_e_dobro = compor(fn(x) = x * 2 fn(x) = x + 1)
  assert_eq(mais_um_e_dobro(4) 10)
  assert_eq(compor(len trim)("  abc  ") 3)
end

test "somador"
  somar10 = somador(10)
  assert_eq(somar10(5) 15)
  assert_eq(map([1 2 3] somador(100)) [101 102 103])
end

test "meu map"
  assert_eq(meu_map([1 2 3] fn(x) = x * x) [1 4 9])
  assert_eq(meu_map([] fn(x) = x) [])
end

test "meu filter"
  assert_eq(meu_filter([1 2 3 4 5 6] is_even) [2 4 6])
  assert_eq(meu_filter(["a" "bb" "ccc"] fn(p) = len(p) > 1) ["bb" "ccc"])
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
            r#"# Exercício 16 · Dobrar uma lista em um só valor  ★★☆
#
# `fold(lista inicio f)` combina todos os elementos em um só valor: começa
# com `inicio`, e depois calcula `f(resultado elemento)` para cada
# elemento.
#   fold([1 2 3] 0 fn(total x) = total + x)     # 6
#
# Enunciado
#   Com `fold`, e sem recursão:
#   - `produto_de(lista)`: o produto dos números (1 para uma lista vazia);
#   - `palavra_mais_longa(palavras)`: a palavra mais longa (a primeira se
#     várias têm o mesmo comprimento; "" para uma lista vazia);
#   - `para_numero(digitos)`: o número escrito com esses dígitos
#     ([1 2 3] dá 123);
#   - `contar_se(lista f)`: quantos elementos dão true com f (sem `count`
#     nem `filter`).
#
# Dicas
#   1. Escolha bem `inicio`: é a resposta para a lista vazia.
#   2. Para `palavra_mais_longa`, o resultado até agora é a palavra mais
#      longa vista até agora: mantenha-a, ou pegue a nova palavra se ela
#      for estritamente mais longa.
#   3. `para_numero`: com 12 até agora e o dígito 3, o novo resultado é
#      12 * 10 + 3.
#
# Confira seu trabalho:  rythme exercise check 16-fold.ry
#                   ou:  rythme test 16-fold.ry

fn produto_de(lista) = fail("a fazer")

fn palavra_mais_longa(palavras) = fail("a fazer")

fn para_numero(digitos) = fail("a fazer")

fn contar_se(lista f) = fail("a fazer")

# --- Testes (não os altere) ---

test "produto"
  assert_eq(produto_de([2 3 4]) 24)
  assert_eq(produto_de([]) 1)
end

test "palavra mais longa"
  assert_eq(palavra_mais_longa(["a" "árvore" "é" "verde"]) "árvore")
  assert_eq(palavra_mais_longa(["um" "ou"]) "um")
  assert_eq(palavra_mais_longa([]) "")
end

test "para número"
  assert_eq(para_numero([1 2 3]) 123)
  assert_eq(para_numero([0 7]) 7)
  assert_eq(para_numero([]) 0)
end

test "contar se"
  assert_eq(contar_se([1 2 3 4 5] is_odd) 3)
  assert_eq(contar_se(["a" "bb"] fn(p) = len(p) > 5) 0)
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
            r#"# Exercício 17 · Pipelines  ★★☆
#
# `x |> f(a)` significa `f(x a)`: o valor da esquerda vira o primeiro
# argumento. Os passos são lidos da esquerda para a direita, na ordem em
# que acontecem:
#   [3 1 2] |> sort |> map(fn(x) = x * 10)        # [10 20 30]
# Uma linha que começa com `|>` continua a linha anterior.
#
# Enunciado
#   Escreva cada função como um único pipeline:
#   - `soma_dos_quadrados_impares(n)`: a soma dos quadrados dos números
#     ímpares de 1 a n;
#   - `os_tres_melhores(notas)`: as três melhores notas, a melhor primeiro;
#   - `gritar_palavras(frase)`: cada palavra em maiúsculas, separadas por
#     um espaço ("olá  mundo" dá "OLÁ MUNDO");
#   - `iniciais_de(frase)`: a primeira letra de cada palavra, em
#     maiúsculas ("portable network graphics" dá "PNG").
#
# Dicas
#   1. `filter`, depois `map`, depois `sum`.
#   2. `sort`, `reverse`, `take(3)`.
#   3. `split(texto)` corta um texto nos espaços (vários espaços contam
#      como um); `join(palavras " ")` junta as palavras de novo.
#   4. `palavra[0]` é o primeiro caractere de `palavra`.
#
# Confira seu trabalho:  rythme exercise check 17-pipelines.ry
#                   ou:  rythme test 17-pipelines.ry

fn soma_dos_quadrados_impares(n) = fail("a fazer")

fn os_tres_melhores(notas) = fail("a fazer")

fn gritar_palavras(frase) = fail("a fazer")

fn iniciais_de(frase) = fail("a fazer")

# --- Testes (não os altere) ---

test "soma dos quadrados ímpares"
  assert_eq(soma_dos_quadrados_impares(5) 35)
  assert_eq(soma_dos_quadrados_impares(1) 1)
end

test "os três melhores"
  assert_eq(os_tres_melhores([12 18 9 15 20]) [20 18 15])
  assert_eq(os_tres_melhores([4]) [4])
end

test "gritar palavras" = assert_eq(gritar_palavras("olá  mundo") "OLÁ MUNDO")

test "iniciais de"
  assert_eq(iniciais_de("portable network graphics") "PNG")
  assert_eq(iniciais_de("Rythme") "R")
end
"#,
        ),
        ("18-text-processing", "18-processar-textos"),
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
            r#"# Exercício 18 · Trabalhar com textos  ★★☆
#
# Um texto pode virar a lista dos seus caracteres com `chars`, e as funções
# de listas fazem o resto. `lower`, `upper`, `replace`, `split`, `join`,
# `contains`... são descritas por `rythme help text`.
#
# Enunciado
#   - `e_palindromo(texto)`: o texto é lido igual dos dois lados, sem
#     contar maiúsculas e espaços? ("Socorram me subi no onibus em
#     Marrocos" é.)
#   - `contar_vogais(texto)`: quantos caracteres são vogais (a, e, i, o ou
#     u, em minúscula ou em maiúscula)?
#   - `estilo_titulo(texto)`: cada palavra começa com maiúscula, e o resto
#     fica em minúsculas ("o SENHOR dos anéis" dá "O Senhor Dos Anéis").
#
# Dicas
#   1. `replace(texto " " "")` tira os espaços, e `reverse` também
#      funciona com textos.
#   2. `contains("aeiou" c)` diz se o caractere c é uma vogal.
#   3. `capitalize("senhor")` é "Senhor".
#
# Confira seu trabalho:  rythme exercise check 18-processar-textos.ry
#                   ou:  rythme test 18-processar-textos.ry

fn e_palindromo(texto) = fail("a fazer")

fn contar_vogais(texto) = fail("a fazer")

fn estilo_titulo(texto) = fail("a fazer")

# --- Testes (não os altere) ---

test "palíndromos"
  assert_eq(e_palindromo("arara") true)
  assert_eq(e_palindromo("Socorram me subi no onibus em Marrocos") true)
  assert_eq(e_palindromo("rythme") false)
end

test "vogais"
  assert_eq(contar_vogais("Rythme") 1)
  assert_eq(contar_vogais("AEIOU") 5)
  assert_eq(contar_vogais("xkcd") 0)
end

test "estilo título" = assert_eq(estilo_titulo("o SENHOR dos anéis") "O Senhor Dos Anéis")
"#,
        ),
        ("19-sorting", "19-ordenacao"),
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
            r#"# Exercício 19 · Ordenação  ★★★
#
# Duas formas clássicas de ordenar uma lista, escritas com recursão (sem a
# função embutida `sort`).
#
# Enunciado
#   - `inserir(ordenada x)`: x colocado no seu lugar em uma lista que já
#     está ordenada;
#   - `ordenar_por_insercao(lista)`: ordena a lista inserindo cada
#     elemento, um depois do outro, em uma lista ordenada que começa vazia;
#   - `intercalar(a b)`: uma lista ordenada a partir de duas listas
#     ordenadas;
#   - `ordenar_por_intercalacao(lista)`: corta a lista em duas metades,
#     ordena cada metade, e as intercala.
#
# Dicas
#   1. `inserir([] x)` é `[x]`. Para `inserir([primeiro ..resto] x)`: se
#      x <= primeiro, x vai na frente; senão, primeiro continua primeiro.
#   2. `ordenar_por_insercao([x ..resto])` é
#      `inserir(ordenar_por_insercao(resto) x)` (ou use `fold` com
#      `inserir`).
#   3. `intercalar` compara os primeiros elementos das duas listas: o menor
#      vem primeiro, seguido da intercalação do que sobra.
#   4. `take(lista n)` e `drop(lista n)` dão as duas metades, com
#      `n = len(lista) // 2`. Uma lista de 0 ou 1 elemento já está
#      ordenada.
#
# Confira seu trabalho:  rythme exercise check 19-ordenacao.ry
#                   ou:  rythme test 19-ordenacao.ry

fn inserir(ordenada x) = fail("a fazer")

fn ordenar_por_insercao(lista) = fail("a fazer")

fn intercalar(a b) = fail("a fazer")

fn ordenar_por_intercalacao(lista) = fail("a fazer")

# --- Testes (não os altere) ---

test "inserir"
  assert_eq(inserir([1 3 5] 4) [1 3 4 5])
  assert_eq(inserir([] 2) [2])
  assert_eq(inserir([1 2] 9) [1 2 9])
end

test "ordenar por inserção"
  assert_eq(ordenar_por_insercao([5 2 9 1 5 6]) [1 2 5 5 6 9])
  assert_eq(ordenar_por_insercao([]) [])
end

test "intercalar"
  assert_eq(intercalar([1 4 6] [2 3 7]) [1 2 3 4 6 7])
  assert_eq(intercalar([] [1]) [1])
  assert_eq(intercalar([1] []) [1])
end

test "ordenar por intercalação"
  assert_eq(ordenar_por_intercalacao([5 2 9 1 5 6]) [1 2 5 5 6 9])
  assert_eq(ordenar_por_intercalacao(["pera" "maçã" "figo"]) ["figo" "maçã" "pera"])
  assert_eq(ordenar_por_intercalacao(reverse(1..100)) 1..100)
end
"#,
        ),
        ("20-records", "20-registros"),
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
            r#"# Exercício 20 · Registros  ★★☆
#
# Um registro agrupa valores com nome: `{nome: "Ada" nascimento: 1815}`.
# `ada.nome` lê um campo. `{..ada nascimento: 1816}` é um registro novo, uma
# cópia de ada com outro `nascimento`; `ada.nascimento = 1816` dá esse
# registro novo ao nome `ada`. Um parâmetro pode desmontar um registro:
# `fn ola({nome}) = "Olá, {nome}"`.
#
# Enunciado
#   Uma pessoa é um registro `{nome nascimento}`; um ponto é um registro
#   `{x y}`.
#   - `idade_em(pessoa ano)`: a idade da pessoa no fim do ano;
#   - `etiqueta(pessoa)`: um texto como "Ada (1815)";
#   - `renomeada(pessoa nome)`: a mesma pessoa com outro nome;
#   - `deslocado(ponto dx dy)`: o ponto deslocado dx na horizontal e dy
#     na vertical;
#   - `distancia(a b)`: a distância entre dois pontos.
#
# Dicas
#   1. `pessoa.nascimento`, ou um parâmetro `{nascimento}`.
#   2. `{..pessoa nome: nome}`, que pode ser escrito `{..pessoa nome}`.
#   3. Em `deslocado`, `ponto.x += dx` só muda o nome `ponto` da função; a
#      última linha dela dá `ponto`.
#   4. A distância é a raiz quadrada de (xb - xa)² + (yb - ya)².
#
# Confira seu trabalho:  rythme exercise check 20-registros.ry
#                   ou:  rythme test 20-registros.ry

fn idade_em(pessoa ano) = fail("a fazer")

fn etiqueta(pessoa) = fail("a fazer")

fn renomeada(pessoa nome) = fail("a fazer")

fn deslocado(ponto dx dy) = fail("a fazer")

fn distancia(a b) = fail("a fazer")

# --- Testes (não os altere) ---

ada = {nome: "Ada" nascimento: 1815}

test "idade" = assert_eq(idade_em(ada 1852) 37)

test "etiqueta" = assert_eq(etiqueta(ada) "Ada (1815)")

test "renomeada"
  assert_eq(renomeada(ada "Augusta") {nome: "Augusta" nascimento: 1815})
  assert_eq(ada.nome "Ada")
end

test "deslocado"
  assert_eq(deslocado({x: 1 y: 2} 3 -1) {x: 4 y: 1})
  assert_eq(deslocado({x: 0 y: 0} 0 0) {x: 0 y: 0})
end

test "distância"
  assert_eq(distancia({x: 0 y: 0} {x: 3 y: 4}) 5)
  assert_eq(distancia({x: 1 y: 1} {x: 1 y: 1}) 0)
end
"#,
        ),
        ("21-lists-of-records", "21-listas-de-registros"),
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
            r#"# Exercício 21 · Listas de registros  ★★☆
#
# Os dados reais costumam ser uma lista de registros: uma turma de alunos,
# uma lista de pedidos... `map`, `filter`, `sort_by`, `max_by`, `group_by` e
# `sum` funcionam com eles como com qualquer lista.
#
# Enunciado
#   Um aluno é um registro `{nome nota grupo}` (uma nota de 0 a 100).
#   - `nomes_dos_aprovados(alunos)`: os nomes dos alunos cuja nota é pelo
#     menos 50, na mesma ordem;
#   - `nota_media(alunos)`: a média das notas;
#   - `melhor(alunos)`: o nome do aluno com a melhor nota;
#   - `classificacao(alunos)`: os nomes, da melhor nota para a mais baixa;
#   - `tamanhos_dos_grupos(alunos)`: um registro que dá, para cada grupo,
#     quantos alunos há nele (`{A: 2 B: 1}`).
#
# Dicas
#   1. `filter` e depois `map(fn(a) = a.nome)`.
#   2. `max_by(lista chave)` dá o elemento cuja chave é a maior.
#   3. `sort_by(lista fn(a) = -a.nota)` ordena a partir da melhor nota.
#   4. `group_by(lista chave)` dá um registro de listas, e
#      `map_values(registro f)` aplica f a cada um dos seus valores.
#
# Confira seu trabalho:  rythme exercise check 21-listas-de-registros.ry
#                   ou:  rythme test 21-listas-de-registros.ry

fn nomes_dos_aprovados(alunos) = fail("a fazer")

fn nota_media(alunos) = fail("a fazer")

fn melhor(alunos) = fail("a fazer")

fn classificacao(alunos) = fail("a fazer")

fn tamanhos_dos_grupos(alunos) = fail("a fazer")

# --- Testes (não os altere) ---

turma = [
  {nome: "Ada" nota: 92 grupo: "A"}
  {nome: "Alan" nota: 45 grupo: "B"}
  {nome: "Grace" nota: 78 grupo: "A"}
  {nome: "Edsger" nota: 50 grupo: "B"}
  {nome: "Barbara" nota: 85 grupo: "A"}
]

test "aprovados" = assert_eq(nomes_dos_aprovados(turma) ["Ada" "Grace" "Edsger" "Barbara"])

test "média" = assert_eq(nota_media(turma) 70)

test "melhor" = assert_eq(melhor(turma) "Ada")

test "classificação" = assert_eq(classificacao(turma) ["Ada" "Barbara" "Grace" "Edsger" "Alan"])

test "tamanhos dos grupos" = assert_eq(tamanhos_dos_grupos(turma) {A: 3 B: 2})
"#,
        ),
        ("22-own-types", "22-tipos-proprios"),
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
            r#"# Exercício 22 · Seus próprios tipos  ★★☆
#
# `type` define um novo tipo de valor, com um construtor para cada forma
# possível:
#   type Bicho = Cachorro(nome) | Gato(nome vidas) | Peixe
# Uma função pode ter uma definição por construtor:
#   fn som(Cachorro(_)) = "au au"
#
# Enunciado
#   O tipo `Forma` abaixo tem três formas.
#   - `area(forma)`: a área da forma;
#   - `perimetro(forma)`: o comprimento da sua borda;
#   - `nome_de(forma)`: "círculo", "retângulo" ou "quadrado";
#   - `area_total(formas)`: a soma das áreas de uma lista de formas.
#
# Dicas
#   1. `fn area(Circulo(r)) = pi * r * r`, e depois uma definição para cada
#      um dos outros construtores.
#   2. O perímetro de um círculo é 2 × π × r.
#   3. Se você esquecer um construtor, `rythme check` diz qual (aviso
#      W002).
#
# Confira seu trabalho:  rythme exercise check 22-tipos-proprios.ry
#                   ou:  rythme test 22-tipos-proprios.ry

type Forma = Circulo(raio) | Retangulo(largura altura) | Quadrado(lado)

fn area(forma) = fail("a fazer")

fn perimetro(forma) = fail("a fazer")

fn nome_de(forma) = fail("a fazer")

fn area_total(formas) = fail("a fazer")

# --- Testes (não os altere) ---

test "área"
  assert_eq(area(Retangulo(2 3)) 6)
  assert_eq(area(Quadrado(4)) 16)
  assert_eq(round(area(Circulo(1)) 2) 3.14)
end

test "perímetro"
  assert_eq(perimetro(Retangulo(2 3)) 10)
  assert_eq(perimetro(Quadrado(4)) 16)
  assert_eq(round(perimetro(Circulo(1)) 2) 6.28)
end

test "nome" = assert_eq([Circulo(1) Retangulo(1 2) Quadrado(3)] |> map(nome_de) ["círculo" "retângulo" "quadrado"])

test "área total" = assert_eq(area_total([Retangulo(2 3) Quadrado(2) Retangulo(1 1)]) 11)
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
            r#"# Exercício 23 · Escolher com `match`  ★★☆
#
# `match` compara um valor com padrões, em ordem, e dá o resultado do
# primeiro que serve:
#   fn descrever(n) = match n
#     0 -> "zero"
#     n if n < 0 -> "negativo"
#     _ -> "positivo"
#   end
# Os padrões podem ser números, textos, construtores, listas (`[]`, `[x]`,
# `[x ..resto]`) ou registros (`{nome}`).
#
# Enunciado
#   - `proxima_luz(luz)`: a luz que vem depois: Verde, depois Amarelo,
#     depois Vermelho, e depois Verde de novo;
#   - `pode_passar(luz)`: true só para Verde;
#   - `descrever(lista)`: "vazia" para [], "um: 7" para [7], "dois: 1 e 2"
#     para [1 2], e "vários, começando por 5" para listas mais longas;
#   - `saudacao(pessoa)`: para um registro com um campo `titulo`,
#     "Olá, Dra. Hopper"; senão, só com `nome`, "Olá, Grace".
#
# Dicas
#   1. Cada uma das três luzes é um caso do `match`.
#   2. `[a b]` combina com listas de exatamente dois elementos,
#      `[primeiro ..]` com listas de pelo menos um elemento: coloque os
#      padrões mais precisos primeiro.
#   3. `{titulo sobrenome}` combina com os registros que têm pelo menos
#      esses campos.
#
# Confira seu trabalho:  rythme exercise check 23-match.ry
#                   ou:  rythme test 23-match.ry

type Luz = Verde | Amarelo | Vermelho

fn proxima_luz(luz) = fail("a fazer")

fn pode_passar(luz) = fail("a fazer")

fn descrever(lista) = fail("a fazer")

fn saudacao(pessoa) = fail("a fazer")

# --- Testes (não os altere) ---

test "próxima luz"
  assert_eq(proxima_luz(Verde) Amarelo)
  assert_eq(proxima_luz(Amarelo) Vermelho)
  assert_eq(proxima_luz(Vermelho) Verde)
end

test "pode passar"
  assert_eq(pode_passar(Verde) true)
  assert_eq(pode_passar(Amarelo) false)
  assert_eq(pode_passar(Vermelho) false)
end

test "descrever"
  assert_eq(descrever([]) "vazia")
  assert_eq(descrever([7]) "um: 7")
  assert_eq(descrever([1 2]) "dois: 1 e 2")
  assert_eq(descrever([5 6 7]) "vários, começando por 5")
end

test "saudação"
  assert_eq(saudacao({titulo: "Dra." sobrenome: "Hopper" nome: "Grace"}) "Olá, Dra. Hopper")
  assert_eq(saudacao({nome: "Grace"}) "Olá, Grace")
end
"#,
        ),
        ("24-trees", "24-arvores"),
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
            r#"# Exercício 24 · Árvores  ★★★
#
# Um tipo pode conter a si mesmo. Uma árvore binária é ou vazia (`Folha`),
# ou um nó com um valor e duas árvores menores, à sua esquerda e à sua
# direita. As funções sobre árvores seguem a forma do tipo: um caso para
# `Folha`, outro para `No`, que chama a si mesmo dos dois lados.
#
# Enunciado
#   - `tamanho(arvore)`: quantos valores a árvore contém;
#   - `total(arvore)`: a soma dos seus valores;
#   - `profundidade(arvore)`: o número de níveis (0 para uma Folha);
#   - `inserir(arvore x)`: uma árvore de busca é uma árvore em que os
#     valores à esquerda de um nó são menores que o seu valor, e os outros
#     ficam à direita; dê a árvore de busca com x acrescentado (um No novo
#     no lugar de uma Folha);
#   - `para_lista(arvore)`: os valores, da esquerda para a direita.
#
# Dicas
#   1. `fn tamanho(Folha) = 0` e `fn tamanho(No(esquerda _ direita)) = ...`.
#   2. `max(a b)` dá o maior de dois números.
#   3. `inserir` dá uma árvore nova: `No(inserir(esquerda x) valor direita)`
#      quando x vai para a esquerda.
#   4. `para_lista` de um nó é: a lista da esquerda, depois o valor, depois
#      a lista da direita (`+` junta listas).
#
# Confira seu trabalho:  rythme exercise check 24-arvores.ry
#                   ou:  rythme test 24-arvores.ry

type Arvore = Folha | No(esquerda valor direita)

fn tamanho(arvore) = fail("a fazer")

fn total(arvore) = fail("a fazer")

fn profundidade(arvore) = fail("a fazer")

fn inserir(arvore x) = fail("a fazer")

fn para_lista(arvore) = fail("a fazer")

# --- Testes (não os altere) ---

#       5
#      / \
#     3   8
#    /
#   1
pequena = No(No(No(Folha 1 Folha) 3 Folha) 5 No(Folha 8 Folha))

test "tamanho"
  assert_eq(tamanho(Folha) 0)
  assert_eq(tamanho(pequena) 4)
end

test "total" = assert_eq(total(pequena) 17)

test "profundidade"
  assert_eq(profundidade(Folha) 0)
  assert_eq(profundidade(pequena) 3)
end

test "inserir"
  assert_eq(inserir(Folha 4) No(Folha 4 Folha))
  assert_eq(inserir(No(Folha 4 Folha) 2) No(No(Folha 2 Folha) 4 Folha))
end

test "para lista" = assert_eq(para_lista(pequena) [1 3 5 8])

test "ordenar com uma árvore" = assert_eq([7 2 9 4 1] |> fold(Folha inserir) |> para_lista [1 2 4 7 9])
"#,
        ),
        ("25-expressions", "25-expressoes"),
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
            r#"# Exercício 25 · Uma pequena calculadora  ★★★
#
# Um cálculo como (1 + 2) × 3 é uma árvore: a multiplicação tem duas
# partes, a adição e 3. Com um tipo, um programa pode guardar cálculos,
# calculá-los e mostrá-los.
#
# Enunciado
#   - `avaliar(expr)`: o valor do cálculo;
#   - `mostrar(expr)`: o cálculo como texto, com parênteses em volta de
#     cada adição e multiplicação: "((1 + 2) * 3)", e uma negação escrita
#     "-x" ("-4", "-(1 + 2)");
#   - `quantidade_de_numeros(expr)`: quantos números o cálculo contém;
#   - `simplificar(expr)`: o mesmo cálculo, em que `Soma(e Num(0))` e
#     `Produto(e Num(1))` (e o mesmo com o número à esquerda) são
#     substituídos por e, em todos os níveis.
#
# Dicas
#   1. Um caso por construtor: `fn avaliar(Num(n)) = n`,
#      `fn avaliar(Soma(a b)) = avaliar(a) + avaliar(b)`...
#   2. `mostrar(Oposto(e))` é "-" seguido de `mostrar(e)`.
#   3. Em `simplificar`, simplifique primeiro as duas partes, e depois olhe
#      o resultado com um `match`.
#
# Confira seu trabalho:  rythme exercise check 25-expressoes.ry
#                   ou:  rythme test 25-expressoes.ry

type Expr = Num(valor) | Soma(esquerda direita) | Produto(esquerda direita) | Oposto(interior)

fn avaliar(expr) = fail("a fazer")

fn mostrar(expr) = fail("a fazer")

fn quantidade_de_numeros(expr) = fail("a fazer")

fn simplificar(expr) = fail("a fazer")

# --- Testes (não os altere) ---

calculo = Produto(Soma(Num(1) Num(2)) Num(3))

test "avaliar"
  assert_eq(avaliar(Num(4)) 4)
  assert_eq(avaliar(calculo) 9)
  assert_eq(avaliar(Oposto(calculo)) -9)
end

test "mostrar"
  assert_eq(mostrar(calculo) "((1 + 2) * 3)")
  assert_eq(mostrar(Oposto(Num(4))) "-4")
  assert_eq(mostrar(Oposto(Soma(Num(1) Num(2)))) "-(1 + 2)")
end

test "quantidade de números" = assert_eq(quantidade_de_numeros(Soma(calculo Oposto(Num(5)))) 4)

test "simplificar"
  assert_eq(simplificar(Soma(Num(7) Num(0))) Num(7))
  assert_eq(simplificar(Produto(Num(1) Soma(Num(0) Num(2)))) Num(2))
  assert_eq(simplificar(calculo) calculo)
  assert_eq(simplificar(Oposto(Produto(Num(3) Num(1)))) Oposto(Num(3)))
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
            r#"# Exercício 26 · Um valor que pode faltar: Option  ★★☆
#
# O Rythme não tem `null`. Uma função que pode não encontrar nada devolve
# um Option: `Some(valor)` quando há um valor, `None` caso contrário.
# `match` trata os dois casos, e `unwrap_or(opcao padrao)` dá o valor ou
# um valor padrão.
#   fn primeiro_de([]) = None
#   fn primeiro_de([x ..]) = Some(x)
#
# Enunciado
#   - `divisao_segura(a b)`: `Some(a / b)`, ou `None` quando b é 0;
#   - `achar_idade(pessoas nome)`: a idade da pessoa com esse nome, como
#     Option (pessoas é uma lista de registros `{nome idade}`);
#   - `idade_ou_desconhecida(pessoas nome)`: um texto, "36" para uma
#     pessoa conhecida e "desconhecida" caso contrário;
#   - `primeira_palavra_longa(palavras)`: a primeira palavra com mais de 5
#     caracteres, como Option;
#   - `somar_opcoes(a b)`: `Some(x + y)` quando a é `Some(x)` e b é
#     `Some(y)`, `None` caso contrário.
#
# Dicas
#   1. `find(lista f)` dá o primeiro elemento para o qual f é true, como
#      Option; `map(opcao f)` aplica f ao valor de dentro, se houver.
#   2. `match achar_idade(pessoas nome)` com os casos `Some(idade)` e
#      `None`.
#   3. `match [a b]` com um caso `[Some(x) Some(y)]` e um caso `_`.
#
# Confira seu trabalho:  rythme exercise check 26-option.ry
#                   ou:  rythme test 26-option.ry

fn divisao_segura(a b) = fail("a fazer")

fn achar_idade(pessoas nome) = fail("a fazer")

fn idade_ou_desconhecida(pessoas nome) = fail("a fazer")

fn primeira_palavra_longa(palavras) = fail("a fazer")

fn somar_opcoes(a b) = fail("a fazer")

# --- Testes (não os altere) ---

pessoas = [{nome: "Ada" idade: 36} {nome: "Alan" idade: 41}]

test "divisão segura"
  assert_eq(divisao_segura(10 4) Some(2.5))
  assert_eq(divisao_segura(1 0) None)
end

test "achar a idade"
  assert_eq(achar_idade(pessoas "Alan") Some(41))
  assert_eq(achar_idade(pessoas "Grace") None)
end

test "idade ou desconhecida"
  assert_eq(idade_ou_desconhecida(pessoas "Ada") "36")
  assert_eq(idade_ou_desconhecida(pessoas "Grace") "desconhecida")
end

test "primeira palavra longa"
  assert_eq(primeira_palavra_longa(["uma" "linguagem" "funcional"]) Some("linguagem"))
  assert_eq(primeira_palavra_longa(["sem" "nada"]) None)
end

test "somar opções"
  assert_eq(somar_opcoes(Some(2) Some(3)) Some(5))
  assert_eq(somar_opcoes(Some(2) None) None)
  assert_eq(somar_opcoes(None None) None)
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
            r#"# Exercício 27 · Uma operação que pode falhar: Result  ★★☆
#
# O Rythme não tem exceções. Uma função que pode falhar devolve um Result:
# `Ok(valor)` quando deu certo, `Err(mensagem)` caso contrário. Quem a
# chama precisa olhar os dois casos: nenhum erro pode ser esquecido.
#   parse_int("42")          # Ok(42)
#   parse_int("quarenta")    # Err("\"quarenta\" is not a whole number")
#
# Enunciado
#   - `divisao_verificada(a b)`: `Ok(a / b)`, ou
#     `Err("divisão por zero")`;
#   - `ler_idade(texto)`: a idade escrita no texto, como Result:
#     `Err("não é um número")` se o texto não for um número inteiro,
#     `Err("uma idade não pode ser negativa")` abaixo de 0,
#     `Err("velho demais")` acima de 150, e `Ok(idade)` caso contrário;
#   - `descrever(resultado)`: "ok: 42" para `Ok(42)` e
#     "erro: velho demais" para `Err("velho demais")`;
#   - `verificar_codigo(codigo)`: `Ok(codigo)` se ele tiver pelo menos 8
#     caracteres e contiver um dígito; senão, um Err com o primeiro
#     problema encontrado: "curto demais" ou "nenhum dígito".
#
# Dicas
#   1. `match parse_int(texto)` com os casos `Err(_)`, `Ok(n) if n < 0`,
#      `Ok(n) if n > 150` e `Ok(n)`.
#   2. `any(chars(codigo) is_digit)` diz se há um dígito.
#
# Confira seu trabalho:  rythme exercise check 27-result.ry
#                   ou:  rythme test 27-result.ry

fn divisao_verificada(a b) = fail("a fazer")

fn ler_idade(texto) = fail("a fazer")

fn descrever(resultado) = fail("a fazer")

fn verificar_codigo(codigo) = fail("a fazer")

# --- Testes (não os altere) ---

test "divisão verificada"
  assert_eq(divisao_verificada(9 3) Ok(3))
  assert_eq(divisao_verificada(1 0) Err("divisão por zero"))
end

test "ler a idade"
  assert_eq(ler_idade("36") Ok(36))
  assert_eq(ler_idade(" 7 ") Ok(7))
  assert_eq(ler_idade("sete") Err("não é um número"))
  assert_eq(ler_idade("-1") Err("uma idade não pode ser negativa"))
  assert_eq(ler_idade("200") Err("velho demais"))
end

test "descrever"
  assert_eq(descrever(Ok(42)) "ok: 42")
  assert_eq(descrever(Err("velho demais")) "erro: velho demais")
  assert_eq(descrever(ler_idade("-5")) "erro: uma idade não pode ser negativa")
end

test "verificar o código"
  assert_eq(verificar_codigo("rythme2024") Ok("rythme2024"))
  assert_eq(verificar_codigo("abc1") Err("curto demais"))
  assert_eq(verificar_codigo("funcional") Err("nenhum dígito"))
end
"#,
        ),
        ("28-question-mark", "28-ponto-de-interrogacao"),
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
            r#"# Exercício 28 · Repassar os erros com `?`  ★★★
#
# Escrever um `match` depois de cada passo que pode falhar é longo. `?`
# depois de um Result (ou de um Option) tira o valor de `Ok(...)` (ou de
# `Some(...)`), ou para a função na hora e devolve o `Err(...)` (ou
# `None`):
#   fn dobrar_texto(t)
#     n = parse_int(t)?          # para aqui se t não for um número
#     Ok(n * 2)
#   end
#
# Enunciado
#   - `somar_textos(a b)`: a soma dos dois números escritos em a e b, como
#     `Ok(soma)`, ou o erro de `parse_int`;
#   - `ler_ponto(texto)`: para "3,4", `Ok({x: 3 y: 4})`; o erro
#     `Err("esperado x,y")` se o texto não tiver exatamente duas partes
#     separadas por uma vírgula, ou o erro de `parse_int` para uma parte
#     que não é um número;
#   - `soma_dos_textos(textos)`: a soma dos números escritos em uma lista
#     de textos, ou o primeiro erro;
#   - `razao_dos_textos(a b)`: a / b para dois números escritos em textos,
#     ou o primeiro erro, com `Err("divisão por zero")` quando b é 0.
#
# Dicas
#   1. `Ok(parse_int(a)? + parse_int(b)?)`
#   2. `match split(texto ",")` com os casos `[x y]` e `_`.
#   3. Para uma lista, use recursão: `soma_dos_textos([])` é `Ok(0)`; para
#      `[t ..resto]`, pegue o número de t e a soma de resto, os dois com
#      `?`.
#   4. `?` pode ser usado com qualquer função que dê um Result, inclusive as
#      suas.
#
# Confira seu trabalho:  rythme exercise check 28-ponto-de-interrogacao.ry
#                   ou:  rythme test 28-ponto-de-interrogacao.ry

fn somar_textos(a b) = fail("a fazer")

fn ler_ponto(texto) = fail("a fazer")

fn soma_dos_textos(textos) = fail("a fazer")

fn razao_dos_textos(a b) = fail("a fazer")

# --- Testes (não os altere) ---

test "somar textos"
  assert_eq(somar_textos("2" "40") Ok(42))
  assert(is_err(somar_textos("2" "quarenta")) "quarenta não é um número")
end

test "ler um ponto"
  assert_eq(ler_ponto("3,4") Ok({x: 3 y: 4}))
  assert_eq(ler_ponto("3") Err("esperado x,y"))
  assert_eq(ler_ponto("1,2,3") Err("esperado x,y"))
  assert(is_err(ler_ponto("3,quatro")) "quatro não é um número")
end

test "soma dos textos"
  assert_eq(soma_dos_textos(["1" "2" "3"]) Ok(6))
  assert_eq(soma_dos_textos([]) Ok(0))
  assert_eq(soma_dos_textos(["1" "x" "y"]) parse_int("x"))
end

test "razão dos textos"
  assert_eq(razao_dos_textos("9" "2") Ok(4.5))
  assert_eq(razao_dos_textos("9" "0") Err("divisão por zero"))
  assert(is_err(razao_dos_textos("nove" "0")) "nove não é um número")
end
"#,
        ),
        ("29-word-counts", "29-contar-palavras"),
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
            r#"# Exercício 29 · Um pequeno projeto: contar palavras  ★★★
#
# Tudo junto: textos, listas, registros, pipelines e Options, para um
# programa que analisa um texto.
#
# Enunciado
#   - `palavras_de(texto)`: as palavras do texto, em minúsculas, sem a
#     pontuação `.`, `,`, `!` e `?`;
#   - `frequencias(texto)`: uma lista de pares `[palavra quantidade]`, da
#     palavra mais frequente para a menos frequente, e em ordem alfabética
#     para as palavras que aparecem o mesmo número de vezes;
#   - `a_mais_frequente(texto)`: a palavra mais frequente, como Option
#     (`None` para um texto sem palavras);
#   - `relatorio(texto n)`: as n palavras mais frequentes, uma por linha,
#     cada uma como "palavra: quantidade".
#
# Dicas
#   1. `replace` quatro vezes (ou `fold` sobre a lista
#      ["." "," "!" "?"]), e depois `lower` e `split`.
#   2. `group_by(palavras fn(p) = p)` dá um registro
#      `{palavra: [palavra palavra]}`, e `entries(registro)` a lista dos
#      seus pares `[nome valor]`.
#   3. `sort_by` é estável: ordene primeiro pela palavra, e depois pela
#      quantidade (a maior primeiro, com `fn([_ n]) = -n`).
#   4. `first(lista)` dá um Option, e `map(opcao f)` muda o valor de
#      dentro.
#   5. `join(linhas "\n")` põe cada elemento na sua própria linha.
#
# Confira seu trabalho:  rythme exercise check 29-contar-palavras.ry
#                   ou:  rythme test 29-contar-palavras.ry

fn palavras_de(texto) = fail("a fazer")

fn frequencias(texto) = fail("a fazer")

fn a_mais_frequente(texto) = fail("a fazer")

fn relatorio(texto n) = fail("a fazer")

# --- Testes (não os altere) ---

poema = "O gato viu o cão. O cão viu o gato! E o gato? O gato dorme."

test "palavras" = assert_eq(palavras_de("Olá, Mundo! Olá?") ["olá" "mundo" "olá"])

test "frequências"
  assert_eq(frequencias("b a b c a b") [["b" 3] ["a" 2] ["c" 1]])
  assert_eq(frequencias(poema) |> take(3) [["o" 6] ["gato" 4] ["cão" 2]])
end

test "a mais frequente"
  assert_eq(a_mais_frequente(poema) Some("o"))
  assert_eq(a_mais_frequente(" ... ") None)
end

test "relatório" = assert_eq(relatorio(poema 3) "o: 6\ngato: 4\ncão: 2")
"#,
        ),
        ("30-testing", "30-testes"),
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
            r#"# Exercício 30 · Os testes encontram bugs  ★★★
#
# Um teste verifica um pedaço de código: `test "nome" = assert_eq(obtido
# esperado)`. Quando ele falha, `rythme test` mostra os dois valores: o bug
# está em algum lugar entre eles.
#
# Enunciado
#   As funções abaixo já estão escritas, mas cada uma tem um bug.
#   1. Rode os testes e leia o que falha.
#   2. Corrija as funções (não os testes!) até que todos os testes passem.
#   3. Depois escreva um teste seu para `limitar`, no fim do arquivo: o que
#      `limitar(5 5 5)` deveria dar?
#
#   - `limitar(x baixo alto)`: x trazido de volta para entre baixo e
#     alto;
#   - `mediana(lista)`: o valor do meio da lista ordenada, ou a média dos
#     dois valores do meio quando a lista tem um comprimento par;
#   - `contar_palavras(texto)`: quantas palavras o texto tem.
#
# Dicas
#   1. Leia as linhas `obtido:` e `esperado:` da primeira falha, e calcule
#      à mão o que a função faz com esses argumentos.
#   2. `debug(valor)` mostra um valor enquanto o programa roda, e o devolve
#      sem mudança: `debug(ordenada)`.
#   3. O que `split` sem separador faz com vários espaços?
#
# Confira seu trabalho:  rythme exercise check 30-testes.ry
#                   ou:  rythme test 30-testes.ry

fn limitar(x baixo alto) = max(alto min(x baixo))

fn mediana(lista)
  meio = len(lista) // 2
  if is_even(len(lista)) then (lista[meio - 1] + lista[meio]) / 2 else lista[meio]
end

fn contar_palavras(texto) = len(split(texto " "))

# --- Testes (não os altere) ---

test "limitar"
  assert_eq(limitar(15 0 10) 10)
  assert_eq(limitar(-5 0 10) 0)
  assert_eq(limitar(5 0 10) 5)
end

test "mediana de um número ímpar de valores"
  assert_eq(mediana([1 2 3]) 2)
  assert_eq(mediana([3 1 2]) 2)
end

test "mediana de um número par de valores" = assert_eq(mediana([4 1 3 2]) 2.5)

test "contar palavras"
  assert_eq(contar_palavras("um dois três") 3)
  assert_eq(contar_palavras("  um   dois ") 2)
end

# Seu teste:
"#,
        ),
        // ----- CSV and seeded random (crates/rythme-vm/src/builtins/csv.rs, crates/rythme-vm/src/builtins.rs, src/main.rs, crates/rythme-vm/src/help.rs)
        // crates/rythme-vm/src/builtins/csv.rs
        ("line {line}, column {column}: the quote that starts this field is never closed (a quote inside a field is written twice: \"\")", "linha {line}, coluna {column}: as aspas que abrem este campo nunca são fechadas (aspas dentro de um campo escrevem-se duas vezes: \"\")"),
        ("line {line}, column {column}: a quote in the middle of a field: put the whole field between quotes, and write each quote inside it twice (\"5\"\" screen\")", "linha {line}, coluna {column}: aspas no meio de um campo: coloque o campo inteiro entre aspas, e escreva duas vezes cada aspa que ele contém (\"tela 5\"\"\")"),
        ("line {line}, column {column}: after the quote that closes a field comes {sep} or the end of the line, not {c}", "linha {line}, coluna {column}: depois das aspas que fecham um campo vem {sep} ou o fim da linha, não {c}"),
        ("line {line}: the header names the column \"{name}\" twice", "linha {line}: o cabeçalho nomeia duas vezes a coluna \"{name}\""),
        ("line {line}: {got} field(s), but the header has {wanted} column(s)", "linha {line}: {got} campo(s), mas o cabeçalho tem {wanted} coluna(s)"),
        ("line {line}: this table has too many rows or fields (more than {MAX_LIST})", "linha {line}: esta tabela tem linhas ou campos demais (mais de {MAX_LIST})"),
        ("a tab", "uma tabulação"),
        ("a space", "um espaço"),
        ("`{f}` cannot use {c} as separator: it has another meaning in CSV", "`{f}` não pode usar {c} como separador: tem outro sentido em CSV"),
        ("the separator of `{f}` is one character, not \"{s}\"", "o separador de `{f}` é um único caractere, não \"{s}\""),
        ("the usual separators: \",\" (by default), \";\" (French spreadsheets), \"\\t\" (a tab)", "os separadores habituais: \",\" (por padrão), \";\" (planilhas em francês ou em português), \"\\t\" (uma tabulação)"),
        ("`csv_format`: the field {column} of row {row} must be a text, a number or a Bool, but it is {got}", "`csv_format`: o campo {column} da linha {row} deve ser um texto, um número ou um Bool, mas é {got}"),
        ("turn it into a text first, with `text(x)` or `unwrap_or(x \"\")`", "transforme-o primeiro em texto, com `text(x)` ou `unwrap_or(x \"\")`"),
        ("`csv_format`: record {number} has the fields {{{these}}}, but the first one has {{{wanted}}}: every record must have the same fields", "`csv_format`: o registro {number} tem os campos {{{these}}}, mas o primeiro tem {{{wanted}}}: todos os registros devem ter os mesmos campos"),
        ("a record, like the first row", "um registro, como a primeira linha"),
        ("a list of fields", "uma lista de campos"),
        ("`csv_format`: row {number} must be {wanted}, but it is {got}", "`csv_format`: a linha {number} deve ser {wanted}, mas é {got}"),
        ("`csv_format` takes a list of rows: lists of fields ([[\"name\" \"age\"] [\"Ada\" 36]]) or records ([{{name: \"Ada\" age: 36}}])", "`csv_format` recebe uma lista de linhas: listas de campos ([[\"nome\" \"idade\"] [\"Ada\" 36]]) ou registros ([{{nome: \"Ada\" idade: 36}}])"),
        // src/main.rs
        ("the seed must be a whole number, like `rythme run --seed 42 game.ry`, not `{v}`", "a semente deve ser um número inteiro, como `rythme run --seed 42 jogo.ry`, não `{v}`"),
        ("`--seed` needs a whole number, like `rythme run --seed 42 game.ry`", "`--seed` espera um número inteiro, como `rythme run --seed 42 jogo.ry`"),
        // crates/rythme-vm/src/builtins.rs
        ("Makes the draws of `random` and `shuffle` that follow the same on every run: the same seed (a whole number) gives the same draws, with the same version of Rythme. For tests and classes; `rythme run --seed N file.ry` does the same from the command line.", "Torna iguais a cada execução os sorteios de `random` e `shuffle` que vêm depois: a mesma semente (um número inteiro) dá os mesmos sorteios, com a mesma versão de Rythme. Para os testes e as aulas; `rythme run --seed N arquivo.ry` faz o mesmo pela linha de comando."),
        ("Reads a CSV table (a spreadsheet saved as text): `Ok(list of rows)`, each row a list of texts, or `Err(message)` saying at which line and column the text is not valid CSV. A field between quotes may hold separators, line breaks and quotes (written twice). The separator is \",\" unless given: \";\" for French spreadsheets, \"\\t\" for tabs. See `rythme help csv`.", "Lê uma tabela CSV (uma planilha salva como texto): `Ok(lista de linhas)`, cada linha uma lista de textos, ou `Err(mensagem)` dizendo em que linha e coluna o texto não é CSV válido. Um campo entre aspas pode conter separadores, quebras de linha e aspas (escritas duas vezes). O separador é \",\" se nenhum for dado: \";\" para as planilhas em francês ou em português, \"\\t\" para as tabulações. Veja `rythme help csv`."),
        ("Reads a CSV table whose first line names the columns: `Ok(list of records)`, one record for each other line, with one field for each column, in their order, holding a text. `Err(message)` when the text is not valid CSV, when a line does not have as many fields as the header, or when two columns have the same name. To get numbers, use `parse_int` or `parse_float` on the fields.", "Lê uma tabela CSV cuja primeira linha nomeia as colunas: `Ok(lista de registros)`, um registro para cada outra linha, com um campo para cada coluna, na sua ordem, contendo um texto. `Err(mensagem)` quando o texto não é CSV válido, quando uma linha não tem tantos campos quanto o cabeçalho, ou quando duas colunas têm o mesmo nome. Para obter números, use `parse_int` ou `parse_float` nos campos."),
        ("Writes rows as a CSV text, each one on its line, ended by a line break. The rows are lists of fields, or records: then a first line names their fields. A field is a text, a number or a Bool, put between quotes only when it needs them (a separator, a quote or a line break inside). The separator is \",\" unless given.", "Escreve linhas como texto CSV, cada uma na sua linha, terminada por uma quebra de linha. As linhas são listas de campos, ou registros: então uma primeira linha nomeia os seus campos. Um campo é um texto, um número ou um Bool, posto entre aspas só quando precisa (um separador, aspas ou uma quebra de linha dentro). O separador é \",\" se nenhum for dado."),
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
  csv_parse("a,b\"c")   # Err("line 1, column 4: a quote in the middle of a field: ...")"#, r#"CSV: AS TABELAS DAS PLANILHAS

Um texto CSV é uma tabela: uma linha da tabela por linha de texto, os seus
campos separados por vírgulas. Todas as planilhas (LibreOffice, Excel,
Google Sheets...) o abrem e o salvam.

  csv_parse("nome,idade\nAda,36")            # Ok([["nome" "idade"] ["Ada" "36"]])
  csv_records("nome,idade\nAda,36")          # Ok([{nome: "Ada" idade: "36"}])
  csv_format([["nome" "idade"] ["Ada" 36]])   # "nome,idade\nAda,36\n"
  csv_format([{nome: "Ada" idade: 36}])     # o mesmo texto: os registros dão um cabeçalho

Com arquivos
  match read_file("notas.csv").and_then(csv_records)
    Ok(linhas) -> print(len(linhas) "alunos")
    Err(e) -> print("Erro: {e}")
  end
  unwrap(write_file("copia.csv" csv_format(linhas)))

As regras (RFC 4180)
  Um campo entre aspas pode conter vírgulas, quebras de linha e aspas,
  escritas duas vezes: "diz ""olá""" é o campo  diz "olá"  ; csv_format põe
  aspas só onde são necessárias.
  As linhas terminam com \n ou \r\n (Windows); a última pode não ter quebra
  de linha.
  As linhas vazias são puladas; os espaços ficam como estão no arquivo.
  Cada campo é um texto: parse_int(r.idade) ou parse_float(r.preco) dão números.
  csv_records: a primeira linha nomeia as colunas, que se tornam os campos
  dos registros (r.nome; get(r "nome do meio") para um nome com espaços);
  cada linha deve ter tantos campos quanto o cabeçalho.

Outro separador: o último argumento
  ";" (as planilhas em francês ou em português, onde a vírgula é a das
  casas decimais), "\t" (as tabulações), "|"...
  csv_parse("a;b" ";")                      # Ok([["a" "b"]])
  csv_format(linhas ";")

Um texto que não é CSV válido dá Err, que diz onde (linha e coluna):
  csv_parse("a,b\"c")   # Err("linha 1, coluna 4: aspas no meio de um campo: ...")"#),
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
rythme test --seed N (see rythme help tests)."#, r#"RANDOM: O ACASO, E O MESMO ACASO DE NOVO

  random()                   # um número decimal de 0 (incluído) a 1 (excluído)
  random(1 6)               # um número inteiro de 1 a 6, ambos incluídos
  random(["a" "b" "c"])    # um elemento da lista
  shuffle([1 2 3])         # a lista numa ordem ao acaso

Cada execução sorteia outros valores. Para obter de novo os mesmos sorteios
(um teste, uma aula em que todos veem a mesma partida, um erro a reencontrar),
dê uma semente:

  random_seed(42)                  # no programa: os sorteios que vêm depois
  rythme run --seed 42 jogo.ry     # pela linha de comando: a execução inteira

A mesma semente dá os mesmos sorteios, na mesma ordem, com a mesma versão de
Rythme (outra versão pode sortear outros valores). Sem semente, nada muda:
cada execução é diferente.

Num teste, chame random_seed no início: os seus sorteios deixam então de
depender dos testes anteriores.
  test "um lançamento de dado fica entre 1 e 6"
    random_seed(7)
    assert(all(map(1..100 fn(_) = random(1 6)) fn(d) = d >= 1 and d <= 6))
  end

Os testes de propriedades (check_all, sample) têm a sua própria semente:
rythme test --seed N (veja rythme help tests)."#),

        // ----- the debugger (src/debug/, crates/rythme-vm/src/help.rs)
        ("this file is not part of the program being debugged", "este arquivo não faz parte do programa sendo depurado"),
        ("top level", "nível principal"),
        (" [tail call, replaced {by}]", " [chamada final, substituiu {by}]"),
        ("`{name}` gave {}", "`{name}` deu {}"),
        ("error: {}", "erro: {}"),
        ("Locals", "Locais"),
        ("Globals", "Globais"),
        ("result of {name}", "resultado de {name}"),
        ("no source to give: the files are on the disk", "não há fonte para dar: os arquivos estão no disco"),
        ("unknown request `{cmd}`", "requisição desconhecida `{cmd}`"),
        ("the program is running: pause it first", "o programa está rodando: pause-o primeiro"),
        ("which program? Give its path in `program`, like \"${{file}}\"", r#"qual programa? Informe o caminho dele em `program`, como "${{file}}""#),
        ("the program has errors: see the debug console", "o programa tem erros: veja o console de depuração"),
        ("the program is not running: `{cmd}` has nothing to show", "o programa não está rodando: `{cmd}` não tem nada para mostrar"),
        ("the program has ended: `{cmd}` has nothing to show", "o programa terminou: `{cmd}` não tem nada para mostrar"),
        ("`print` shows the value of one expression, like `print n * 2` or `print len(xs)`", "`print` mostra o valor de uma expressão, como `print n * 2` ou `print len(xs)`"),
        ("`{name}` has an effect: the debugger only computes values, without changing anything", "`{name}` tem um efeito: o depurador só calcula valores, sem mudar nada"),
        ("no code where the program can pause on line {line} of {name} or after it", "não há código onde o programa possa pausar na linha {line} de {name} nem depois"),
        ("no function named `{name}` in the program", "nenhuma função chamada `{name}` no programa"),
        (": did you mean `{best}`?", ": você quis dizer `{best}`?"),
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
An empty line repeats next, step, finish or continue."#, r#"Comandos (formas curtas entre parênteses):
  break 12         pausar na linha 12 do programa (b)
  break file.ry:3  pausar na linha 3 de outro arquivo do programa
  break fact       pausar cada vez que a função fact começa
  delete 2         remover o ponto de parada 2; delete sozinho remove todos (d)
  breakpoints      listar os pontos de parada
  run              iniciar o programa (r)
  continue         continuar até o próximo ponto de parada (c)
  next             ir para a linha seguinte, sem entrar nas funções chamadas (n)
  step             ir para a linha seguinte, entrando nas funções chamadas (s)
  finish           continuar até esta função dar o seu resultado (f)
  where            as chamadas em andamento, com os seus argumentos (w)
  frame 2          olhar a chamada número 2 de where (print e locals a usam)
  print n * 2      o valor de uma expressão, calculado na chamada atual (p)
  locals           os nomes da chamada atual e os seus valores (l)
  list             as linhas em volta da atual
  help             esta lista (h)
  quit             parar o programa e o depurador (q)
Uma linha vazia repete next, step, finish ou continue."#),
        ("unknown command `{word}`", "comando desconhecido `{word}`"),
        (" (`help` lists the commands)", " (`help` lista os comandos)"),
        ("break where? A line (`break 12`), a file and a line (`break geometry.ry:3`) or a function (`break fact`)", "break onde? Uma linha (`break 12`), um arquivo e uma linha (`break geometria.ry:3`) ou uma função (`break fact`)"),
        ("no file `{name}` in the program (its files: {})", "não há arquivo `{name}` no programa (os arquivos dele: {})"),
        ("breakpoint {n} at {shown_at}", "ponto de parada {n} em {shown_at}"),
        ("breakpoint {n} at {shown_at} (line {line} has no code where the program can pause)", "ponto de parada {n} em {shown_at} (a linha {line} não tem código onde o programa possa pausar)"),
        ("breakpoint {n} at the start of `{arg}`", "ponto de parada {n} no início de `{arg}`"),
        ("`{arg}` is not a line number", "`{arg}` não é um número de linha"),
        ("no breakpoints: add one with `break 12` or `break fact`", "nenhum ponto de parada: adicione um com `break 12` ou `break fact`"),
        ("start of `{name}`", "início de `{name}`"),
        ("all breakpoints removed", "todos os pontos de parada removidos"),
        ("breakpoint {n} removed", "ponto de parada {n} removido"),
        ("there is no breakpoint {n} (see `breakpoints`)", "não há ponto de parada {n} (veja `breakpoints`)"),
        ("delete which breakpoint? Give its number, like `delete 1`", "remover qual ponto de parada? Informe o número dele, como `delete 1`"),
        ("● breakpoint {}", "● ponto de parada {}"),
        ("● breakpoint {n}: `{name}` starts", "● ponto de parada {n}: `{name}` começa"),
        ("✗ the program stops on an error: {msg}", "✗ o programa para por causa de um erro: {msg}"),
        ("  look at the values with where, locals and print; continue shows the whole message", "  olhe os valores com where, locals e print; continue mostra a mensagem completa"),
        (" · depth {depth}", " · profundidade {depth}"),
        (" ({rec} calls of `{name}` in progress)", " ({rec} chamadas de `{name}` em andamento)"),
        ("  (a call in tail position: it took the place of the frame of `{by}`)", "  (uma chamada em posição final: tomou o lugar do quadro de `{by}`)"),
        ("the program is already running: continue goes on, quit stops it", "o programa já está rodando: continue segue, quit o para"),
        (" (replaced `{by}`: tail call)", " (substituiu `{by}`: chamada final)"),
        ("`{name}` calls itself: {rec} calls in progress", "`{name}` chama a si mesma: {rec} chamadas em andamento"),
        ("which call? A number from 0 to {}, as `where` shows them", "qual chamada? Um número de 0 a {}, como `where` as mostra"),
        ("no names here yet", "ainda não há nomes aqui"),
        ("print what? An expression, like `print n` or `print len(xs) * 2`", "print o quê? Uma expressão, como `print n` ou `print len(xs) * 2`"),
        ("debugger stopped", "depurador encerrado"),
        ("the program is not running: `run` starts it (`step` pauses at its first line)", "o programa não está rodando: `run` o inicia (`step` pausa na sua primeira linha)"),
        ("which file? Example: rythme debug factorial.ry (see `rythme help debug`)", "qual arquivo? Exemplo: rythme debug fatorial.ry (veja `rythme help debug`)"),
        ("Debugging {shown}. Pause somewhere with `break 12` or `break function`, then `run`; `help` lists the commands.", "Depurando {shown}. Pause em algum lugar com `break 12` ou `break função`, depois `run`; `help` lista os comandos."),
        ("The program finished. `run` starts it again, `quit` leaves.", "O programa terminou. `run` o inicia de novo, `quit` sai."),
        ("The program stopped on an error. `run` starts it again, `quit` leaves.", "O programa parou por causa de um erro. `run` o inicia de novo, `quit` sai."),
        // src/profile.rs: rythme profile
        ("which file? Example: rythme profile hello.ry", "que ficheiro? Exemplo: rythme profile ola.ry"),
        ("run a program and show where it spends its time", "executar um programa e mostrar onde passa o seu tempo"),
        ("`rythme profile` follows one run of a program: it has no `--watch`", "`rythme profile` segue uma execução de um programa: não tem `--watch`"),
        ("\nTime of the program: {}", "\nTempo do programa: {}"),
        ("function", "função"),
        ("calls", "chamadas"),
        ("its own time", "tempo próprio"),
        ("with its calls", "com as suas chamadas"),
        ("line", "linha"),
        ("time", "tempo"),
        ("(outside of any function)", "(fora de qualquer função)"),
        ("of Rythme", "do Rythme"),
        (r#"  --seed N        the same draws of random on every run
  --sandbox       no files, folders, environment variables, network
                  nor other programs
  --format json   the report as JSON, with every function and every line
  The program runs as with `rythme run`, more slowly: each call is followed.
  The report comes at the end, on the error output. Exit code: the program's."#, r#"  --seed N        os mesmos números ao acaso em cada execução
  --sandbox       sem ficheiros, pastas, variáveis de ambiente, rede nem
                  outros programas
  --format json   o relatório em JSON, com cada função e cada linha
  O programa é executado como com `rythme run`, mais devagar: cada chamada é
  seguida. O relatório vem no fim, na saída de erro. Código de saída: o do
  programa."#),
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
measure first, change after."#, r#"ONDE UM PROGRAMA PASSA O SEU TEMPO: rythme profile

`rythme profile` executa um programa e depois diz para onde foi o seu tempo:

  rythme profile scores.ry

  função     cham.  tempo próprio  com as suas chamadas
  sort          10      61.20 ms  58 %        61.20 ms  58 %  do Rythme
  best          10      40.02 ms  38 %       101.22 ms  96 %  scores.ry:3

  linha        cham.      tempo
  scores.ry:5     10   61.20 ms  58 %  sorted = sort(scores)

  chamadas                quantas vezes foi chamada: contado, não estimado
  tempo próprio           o tempo passado na própria função
  com as suas chamadas    o mesmo, com tudo o que ela chama

As funções vêm na ordem do seu tempo próprio: a primeira é a que se deve
melhorar. Uma linha mostra o tempo de tudo o que parte dela: as chamadas
escritas ali, ou as voltas do seu ciclo. O que leva menos de meio por cento do
tempo não é mostrado.

As palavras depois do ficheiro são os argumentos do programa, como com
`rythme run`. O programa corre mais devagar, porque cada chamada é seguida: o
tempo desse trabalho não é contado. O que as funções `async` fazem nas suas
tarefas não é seguido: o tempo de esperar por elas é o de `await`.

O que muitas vezes torna um programa mais rápido:
  - uma chamada fora de um ciclo, quando o resultado é igual em cada volta;
  - `xs[i] = v` e `d = put(d chave v)`, que mudam um valor onde ele está;
  - um conjunto ou um dicionário para procurar um valor, em vez de `contains`
    numa lista.

`rythme profile --format json scores.ry` dá cada função e cada linha aos
programas. O lugar onde um programa é lento raramente é o que se pensa:
primeiro medir, depois mudar."#),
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
The function `debug(value)` is something else: it prints a value and gives it back."#, r#"O DEPURADOR: rythme debug

`rythme debug` executa um programa e o pausa onde você pedir, para olhar os
valores dos seus nomes enquanto ele roda:

  rythme debug fatorial.ry           depois digite comandos no prompt (debug)

  break 12         pausar na linha 12 (ou na próxima linha com código)
  break geo.ry:3   pausar na linha 3 de um arquivo que o programa usa
  break fact       pausar cada vez que a função fact começa
  run              iniciar o programa (step: pausar na sua primeira linha)
  next             ir para a linha seguinte, sem entrar nas funções chamadas
  step             ir para a linha seguinte, entrando nas funções chamadas
  finish           continuar até esta função dar o seu resultado, e mostrá-lo
  continue         continuar até o próximo ponto de parada
  where            as chamadas em andamento, com os seus argumentos
  frame 1          olhar outra chamada de where (print e locals a usam)
  print n * 2      o valor de uma expressão, calculado onde o programa está
  locals           os nomes visíveis aqui e os seus valores
  list             as linhas em volta da atual
  delete 1         remover um ponto de parada (breakpoints os lista)
  quit             parar

Uma linha vazia repete next, step, finish ou continue.

Cada pausa mostra a linha, a chamada (fact(n = 2)) e a profundidade:
quantas chamadas estão em andamento, e quantas da mesma função quando ela
chama a si mesma. Uma chamada em posição final (a última coisa que uma
função faz) toma o lugar do quadro de quem a chamou: o depurador diz isso, e
where mostra.

print só calcula valores: as funções que escrevem na tela, leem, escrevem
arquivos ou sorteiam números são recusadas ali, para que olhar nunca mude o
programa. Quando um erro para o programa, o depurador pausa onde ele
aconteceu, para que você possa olhar os valores antes da mensagem.

No VS Code: a extensão do Rythme adiciona o depurador (Executar > Iniciar
depuração, ou F5 num arquivo .ry): pontos de parada na margem, os valores dos
nomes, passo por cima, passo para dentro, passo para fora. Outros editores
podem iniciar `rythme dap`, que fala o Debug Adapter Protocol.
A função `debug(valor)` é outra coisa: ela mostra um valor e o devolve."#),
        // crates/rythme-vm/src/check/annot.rs, crates/rythme-syntax/src/parser.rs: types written in the code
        ("a whole number is an Int, not a Float: write it with a decimal point (`2.0`), or convert it with `float(...)`", "um número inteiro é um Int, não um Float: escreva-o com ponto decimal (`2.0`), ou converta-o com `float(...)`"),
        ("a decimal number is a Float, not an Int: convert it with `int(...)`, `round(...)` or `floor(...)`", "um número decimal é um Float, não um Int: converta-o com `int(...)`, `round(...)` ou `floor(...)`"),
        ("change the value, or the type written for it; types written in the code are checked before running, and are never needed (see `rythme help types`)", "mude o valor, ou o tipo escrito para ele; os tipos escritos no código são verificados antes de executar, e nunca são obrigatórios (veja `rythme help types`)"),
        ("`{name}` is written `{w}`, but its value is {what}", "`{name}` está escrito `{w}`, mas seu valor é {what}"),
        ("the type written for `{name}`", "o tipo escrito para `{name}`"),
        ("this value is {what}, but the type written for it is `{w}`", "este valor é {what}, mas o tipo escrito para ele é `{w}`"),
        ("the type written here", "o tipo escrito aqui"),
        ("not `{w}`", "não é `{w}`"),
        ("`{v}` cannot be both {a} and {b} in this call to `{f}`", "`{v}` não pode ser ao mesmo tempo {a} e {b} nesta chamada a `{f}`"),
        ("`{v}` is {b} here", "`{v}` é {b} aqui"),
        ("`{v}` is {a} here", "`{v}` é {a} aqui"),
        ("a type variable like `{v}` stands for the same type everywhere in the types written for `{f}`", "uma variável de tipo como `{v}` representa o mesmo tipo em todos os tipos escritos para `{f}`"),
        ("`{f}` expects `{ws}` for `{param}`, but receives {what}", "`{f}` espera `{ws}` para `{param}`, mas recebe {what}"),
        ("not `{ws}`", "não é `{ws}`"),
        ("the type written for `{param}`", "o tipo escrito para `{param}`"),
        ("this function receives {what}, but `{param}` is written `{w}`", "esta função recebe {what}, mas `{param}` está escrito `{w}`"),
        ("`{f}` is written to give `{w}`, but gives {what}", "`{f}` está escrita para dar `{w}`, mas dá {what}"),
        ("the type written for the result of `{f}`", "o tipo escrito para o resultado de `{f}`"),
        ("`{f}` is written to give `{w}`, but its `?` may give back {what}", "`{f}` está escrita para dar `{w}`, mas seu `?` pode devolver {what}"),
        ("`?` gives back the `None` or `Err(...)` it stops on: write the result as an Option or a Result, like `-> Option(Int)`", "`?` devolve o `None` ou o `Err(...)` em que para: escreva o resultado como um Option ou um Result, como `-> Option(Int)`"),
        ("unknown type `{name}`", "tipo desconhecido `{name}`"),
        ("in Rythme, write `{best}`", "em Rythme, escreva `{best}`"),
        ("the names of types start with an uppercase letter; a type variable, which stands for any type, is one lowercase letter, like `a`", "os nomes dos tipos começam com letra maiúscula; uma variável de tipo, que representa qualquer tipo, é uma única letra minúscula, como `a`"),
        ("`{name}` takes no type between parentheses", "`{name}` não leva nenhum tipo entre parênteses"),
        ("write `{name}` alone", "escreva `{name}` sozinho"),
        ("a type is one of Rythme's (`Int`, `Float`, `Text`, `Bool`, `List`, `Dict`...) or one defined with `type`", "um tipo é um dos de Rythme (`Int`, `Float`, `Text`, `Bool`, `List`, `Dict`...) ou um definido com `type`"),
        ("`{name}` takes one type: `{example}`", "`{name}` leva um só tipo: `{example}`"),
        ("`{name}` takes two types: `{example}`", "`{name}` leva dois tipos: `{example}`"),
        ("to write the type of `{name}`, put a space after `:`: `{name}: {ty} = ...`", "para escrever o tipo de `{name}`, coloque um espaço depois de `:`: `{name}: {ty} = ...`"),
        ("`=` and a value", "`=` e um valor"),
        ("a name with a written type is given its value right away: `total: Float = 0.0`", "um nome com um tipo escrito recebe seu valor na hora: `total: Float = 0.0`"),
        ("`,`", "`,`"),
        ("to write the type of a parameter, put `:` right after its name, then a space: `x: {s}`", "para escrever o tipo de um parâmetro, coloque `:` logo depois do nome dele, e depois um espaço: `x: {s}`"),
        ("`:` and the type of the field", "`:` e o tipo do campo"),
        ("`(`", "`(`"),
        ("`->` and the type of the result", "`->` e o tipo do resultado"),
        ("a type", "um tipo"),
        ("to write the type of a field, write its name first: `Circle(radius: Float)`", "para escrever o tipo de um campo, escreva primeiro o nome dele: `Circulo(raio: Float)`"),
        ("a type is written like `Int`, `Text`, `List(Int)`, `[Int]`, `{{name: Text}}`, `fn(Int) -> Int` or `Shape`; see `rythme help types`", "um tipo se escreve como `Int`, `Text`, `List(Int)`, `[Int]`, `{{nome: Text}}`, `fn(Int) -> Int` ou `Forma`; veja `rythme help types`"),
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
            r#"E027 — Um tipo escrito no código não corresponde

Um tipo escrito no código, depois de `:` ou `->`, é uma promessa que
`rythme check` verifica antes de executar: um valor que com certeza tem
outro tipo é apontado onde ele é dado. O tipo também precisa existir.

Errado:  total: Float = 0              # 0 é um Int
Certo:   total: Float = 0.0
Errado:  fn area(l: Int a: Int) -> Int = l * a
         area(2 "3")                  # "3" é um Text
Certo:   area(2 3)
Errado:  fn rotulo(n: Int) -> Text = n      # dá um Int
Certo:   fn rotulo(n: Int) -> Text = text(n)
Errado:  fn dobro(x: int) = x * 2      # os nomes de tipos começam com maiúscula
Certo:   fn dobro(x: Int) = x * 2
Errado:  fn profundidade(t: Arvore(Int Text))  # type Arvore(a) recebe um só tipo
Certo:   fn profundidade(t: Arvore(Int))

Os tipos escritos são opcionais: tirar um nunca muda o que um programa faz.
Mais: `rythme help types`."#,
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
            r#"E028 — Uma forma de escrever removida no Rythme 3.0

O Rythme 3.0 tem uma só forma de escrever cada coisa. As outras, vindas do
Ruby, foram removidas; cada uma dá este erro, que mostra o que escrever, e
`rythme fix arquivo.ry` reescreve todas.

Removido:  "Olá #{nome}"                  Escreva:  "Olá {nome}"
Removido:  unless feito then a else b     Escreva:  if not feito then a else b
Removido:  print "oi"   print x y         Escreva:  print("oi")   print(x y)
Removido:  xs.map do |x| x * 2 end        Escreva:  xs.map(fn(x) = x * 2)
Removido:  xs.filter { |x| x > 2 }        Escreva:  xs.filter(fn(x) = x > 2)
Removido:  xs.each do |x| ... end         Escreva:  for x in xs do ... end

Uma função sem nome é sempre `fn(x) = ...` (ou `fn(x)`, as linhas dela,
depois `end`), dada entre os parênteses da chamada; uma chamada sempre tem
parênteses. As cadeias ficam: `xs.filter(is_even).sum` e
`xs |> filter(is_even) |> sum` são a mesma coisa.

Mais: `rythme help syntax`."#,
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
            r#"TIPOS ESCRITOS NO CÓDIGO (opcionais)

Rythme encontra os tipos sozinho. Você também pode escrevê-los onde eles
ajudam a ler o código; `rythme check` então os verifica (E027):
  fn area(largura: Int altura: Int) -> Int = largura * altura
  total: Float = 0.0
  type Forma = Circulo(raio: Float) | Ret(largura: Float altura: Float)
  [1 2] |> map(fn(n: Int) = n * 2)

Os tipos
  Int  Float  Text  Bool  Unit  Symbol
  List(Int) ou [Int]   Set(Text)   Dict(Text Int)
  Option(Int)   Result(Int Text)
  {nome: Text idade: Int}      um registro com pelo menos estes campos
  fn(Int Int) -> Int           uma função
  Forma                        um tipo definido com `type` (geometria.Forma
                               para um tipo de `use geometria`)
  Arvore(Int)                  um tipo definido com parâmetros, com seus tipos
  a                            qualquer tipo: uma letra minúscula, o mesmo
                               tipo em toda uma definição
  List, Dict, Set, Option, Result, Record, Function sozinhos: qualquer conteúdo
  (Arvore sozinho também)

  fn primeiro(xs: List(a)) -> a = xs[0]
  primeiro([1 2]) + 1         # o verificador sabe que é um Int

Tipos com parâmetros: um tipo pode receber tipos, como List(Int)
  type Arvore(a) = Folha | No(esquerda: Arvore(a) valor: a direita: Arvore(a))
  type Par(a b) = Par(primeiro: a segundo: b)

  fn profundidade(t: Arvore(a)) -> Int = ...   uma Arvore de qualquer coisa
  fn total(t: Arvore(Int)) -> Int = ...        uma Arvore de números inteiros
  total(No(Folha "dois" Folha))              E027: isto é uma Arvore(Text)

Uma variável de tipo é uma letra: uma palavra em minúsculas, como `int` ou
`string`, é tomada por um tipo nomeado como em outra linguagem, e
`rythme check` dá o nome dele em Rythme.

Os tipos escritos nunca são obrigatórios e não mudam nada quando o programa
roda; os editores e `rythme doc` os mostram."#,
        ),
        // crates/rythme-syntax/src/fix.rs, src/machine.rs: fixes and output for programs
        ("`{f}` is not available in the sandbox: a program run by a tool (`--sandbox`) cannot touch files or folders. Run it yourself: rythme file.ry", "`{f}` não está disponível na sandbox: um programa executado por uma ferramenta (`--sandbox`) não pode mexer em arquivos nem pastas. Execute-o você mesmo: rythme arquivo.ry"),
        ("Remove `{}`", "Remover `{}`"),
        (r#""not equal" is written `!=`: `a != b`"#, r#""diferente de" se escreve `!=`: `a != b`"#),
        ("an anonymous function is written `fn(x) = x * 2`", "uma função anônima se escreve `fn(x) = x * 2`"),
        (
            r#"on several lines, `if` is written:
  if x > 0 then
    "positive"
  else if x == 0 then
    "zero"
  else
    "negative"
  end"#,
            r#"em várias linhas, `if` se escreve:
  if x > 0 then
    "positivo"
  else if x == 0 then
    "zero"
  else
    "negativo"
  end"#,
        ),
        (r#"Rythme texts put values in by themselves: write `"total: {{x}}"`, without `f` in front"#, r#"os textos de Rythme inserem os valores sozinhos: escreva `"total: {{x}}"`, sem `f` na frente"#),
        ("`--format` takes `json` or `text`, not `{v}`: `rythme check --format json file.ry`", "`--format` aceita `json` ou `text`, não `{v}`: `rythme check --format json arquivo.ry`"),
        ("`--watch` does not go with `--format json`: run `rythme test --format json` again after each change", "`--watch` não combina com `--format json`: execute `rythme test --format json` de novo após cada mudança"),
        ("unknown option `{bad}` for `rythme fix`; the options are: --dry-run, --all, --format json", "opção desconhecida `{bad}` para `rythme fix`; as opções são: --dry-run, --all, --format json"),
        ("which file? Example: rythme fix hello.ry (or rythme fix --dry-run hello.ry to see the changes first)", "qual arquivo? Exemplo: rythme fix ola.ry (ou rythme fix --dry-run ola.ry para ver as mudanças antes)"),
        ("cannot write `{shown}`: {e}", "não é possível escrever `{shown}`: {e}"),
        ("{shown}: nothing to fix", "{shown}: nada a corrigir"),
        ("{shown}: {n} fix(es) to apply", "{shown}: {n} correção(ões) a aplicar"),
        ("{shown}: {n} fix(es) applied", "{shown}: {n} correção(ões) aplicada(s)"),
        ("; {errors} error(s) and {warnings} warning(s) left: `rythme check {shown}`", "; restam {errors} erro(s) e {warnings} aviso(s): `rythme check {shown}`"),
        // src/mcp.rs: the server for AI assistants
        ("`rythme mcp` takes no argument, not `{bad}`", "`rythme mcp` não aceita argumentos, nem `{bad}`"),
        (
            r#"rythme mcp: a Model Context Protocol server for AI assistants, on the standard input and output.
Its tools run (in a sandbox), check, test, format and fix Rythme code, and explain errors and functions.
Cursor and others: see the manual, section 7.10."#,
            r#"rythme mcp: um servidor Model Context Protocol para assistentes de IA, na entrada e na saída padrão.
Suas ferramentas executam (em uma sandbox), verificam, testam, formatam e corrigem código Rythme, e explicam erros e funções.
Cursor e outros: veja o manual, seção 7.10."#,
        ),
        ("the program was stopped after {seconds} seconds: it may never end (a recursion without a base case?)", "o programa foi interrompido após {seconds} segundos: talvez ele nunca termine (uma recursão sem caso base?)"),
        ("the program was stopped: it took more than {mb} MB of memory", "o programa foi interrompido: ocupava mais de {mb} MB de memória"),
        // crates/rythme-syntax/src/fix.rs, crates/rythme-syntax/src/suggest.rs: habits from other languages
        ("to add up a list, write `sum(xs)`; to combine its elements, `fold(xs 0 fn(acc x) = acc + x)`", "para somar uma lista, escreva `sum(xs)`; para combinar seus elementos, `fold(xs 0 fn(acc x) = acc + x)`"),
        ("a part of a list or a text is taken with a function: `slice(xs 1 3)`, `drop(xs 1)` (all but the first), `take(xs 2)` (the first two)", "uma parte de uma lista ou de um texto se pega com uma função: `slice(xs 1 3)`, `drop(xs 1)` (tudo menos o primeiro), `take(xs 2)` (os dois primeiros)"),
        ("the fields of a record are written with `:`: `{{{field}: value}}`", "os campos de um registro se escrevem com `:`: `{{{field}: valor}}`"),
        ("Rythme has no named arguments (`name=value`): give the values in order, like `round(x 2)` (`rythme help NAME` shows the order)", "Rythme não tem argumentos nomeados (`nome=valor`): dê os valores na ordem, como `round(x 2)` (`rythme help NOME` mostra a ordem)"),
        ("the functions of numbers are built in: write `sqrt(x)`, `abs(x)`, `floor(x)`, `pi`... without `Math.`", "as funções dos números são integradas: escreva `sqrt(x)`, `abs(x)`, `floor(x)`, `pi`... sem `Math.`"),
        ("Rythme has no generators: build the whole list (`map`, `filter`, `1..n`), or give a function to call", "Rythme não tem geradores: construa a lista inteira (`map`, `filter`, `1..n`), ou passe uma função para chamar"),
        // crates/rythme-vm/src/builtins/ml.rs: vectors, matrices, statistics, chance
        (
            "`{f}` expects a list of numbers as argument {pos}, but its element {k} is {got}",
            "`{f}` espera uma lista de números como argumento {pos}, mas o seu elemento {k} é {got}",
        ),
        (
            "a text is not a number: `parse_float(text)` reads one",
            "um texto não é um número: `parse_float(texto)` lê um",
        ),
        (
            "`{f}` expects a matrix (a list of rows, each a list of numbers) as argument {pos}, but its row {r} is {got}",
            "`{f}` espera uma matriz (uma lista de linhas, cada uma uma lista de números) como argumento {pos}, mas a sua linha {r} é {got}",
        ),
        (
            "a matrix of 2 rows and 3 columns: [[1 2 3] [4 5 6]]",
            "uma matriz de 2 linhas e 3 colunas: [[1 2 3] [4 5 6]]",
        ),
        (
            "`{f}`: argument {pos} is not a matrix: its row 0 has {cols} number(s), but its row {r} has {n}",
            "`{f}`: o argumento {pos} não é uma matriz: a sua linha 0 tem {cols} número(s), mas a sua linha {r} tem {n}",
        ),
        ("every row of a matrix has the same length", "todas as linhas de uma matriz têm o mesmo comprimento"),
        (
            "`{f}` expects a matrix of numbers as argument {pos}, but its row {r} holds {got} at position {k}",
            "`{f}` espera uma matriz de números como argumento {pos}, mas a sua linha {r} contém {got} na posição {k}",
        ),
        ("a vector of {n} number(s)", "um vetor de {n} número(s)"),
        ("a {n}×{c} matrix", "uma matriz {n}×{c}"),
        ("a list of {n} element(s)", "uma lista de {n} elemento(s)"),
        (
            "`{f}` needs two values of the same shape, but got {a} and {b}",
            "`{f}` precisa de dois valores com a mesma forma, mas recebeu {a} e {b}",
        ),
        (
            "`shape(x)` gives the shape of a vector or a matrix: [3] or [2 3]",
            "`shape(x)` dá a forma de um vetor ou de uma matriz: [3] ou [2 3]",
        ),
        (
            "`{f}`: these lists are nested more than {MAX_NESTING} levels deep: they are not a vector nor a matrix",
            "`{f}`: estas listas estão aninhadas em mais de {MAX_NESTING} níveis: não são nem um vetor nem uma matriz",
        ),
        (
            "`{f}` works on vectors and matrices of numbers, but found {got} in them",
            "`{f}` trabalha com vetores e matrizes de números, mas encontrou {got} neles",
        ),
        (
            "`{f}` needs two vectors of the same length, but got a vector of {n} number(s) and a vector of {m}",
            "`{f}` precisa de dois vetores com o mesmo comprimento, mas recebeu um vetor de {n} número(s) e um vetor de {m}",
        ),
        (
            "`zip_with` needs two lists of the same length, but got {n} and {m} element(s)",
            "`zip_with` precisa de duas listas com o mesmo comprimento, mas recebeu {n} e {m} elemento(s)",
        ),
        ("a {r}×{c} matrix", "uma matriz {r}×{c}"),
        ("a vector of {nr} number(s)", "um vetor de {nr} número(s)"),
        ("a {nr}×{nc} matrix", "uma matriz {nr}×{nc}"),
        (
            "`matmul` cannot multiply {first} by {second}: the first one has {c} column(s), so the second one needs {c} row(s), not {nr}",
            "`matmul` não pode multiplicar {first} por {second}: a matriz da esquerda tem {c} coluna(s), então a da direita precisa de {c} linha(s), não {nr}",
        ),
        (
            "`shape(x)` gives the shape of each one; `transpose(m)` swaps rows and columns",
            "`shape(x)` dá a forma de cada um; `transpose(m)` troca linhas e colunas",
        ),
        (
            "`matmul`: these matrices are too large to multiply here (more than {} multiplications)",
            "`matmul`: estas matrizes são grandes demais para serem multiplicadas aqui (mais de {} multiplicações)",
        ),
        (
            "`shape`: the elements of this list do not all have the same shape: element 0 is {a}, element {i} is {b}",
            "`shape`: os elementos desta lista não têm todos a mesma forma: o elemento 0 é {a}, o elemento {i} é {b}",
        ),
        ("`{f}` of an empty list", "`{f}` de uma lista vazia"),
        (
            "`percentile` needs a percentage from 0 to 100, not {p}",
            "`percentile` precisa de uma porcentagem de 0 a 100, não {p}",
        ),
        (
            "`random_normal` needs a standard deviation of 0 or more, not {sd}",
            "`random_normal` precisa de um desvio padrão de 0 ou mais, não {sd}",
        ),
        (
            "`random_choice_weighted` needs one weight per element: {n} element(s), but {m} weight(s)",
            "`random_choice_weighted` precisa de um peso por elemento: {n} elemento(s), mas {m} peso(s)",
        ),
        (
            "`random_choice_weighted`: the weight {i} is {w}; a weight is a number of 0 or more",
            "`random_choice_weighted`: o peso {i} vale {w}; um peso é um número de 0 ou mais",
        ),
        (
            "`random_choice_weighted` needs at least one weight above 0",
            "`random_choice_weighted` precisa de pelo menos um peso maior que 0",
        ),
        (
            "`train_test_split` needs a share from 0 to 1 for the training part (like 0.8), not {ratio}",
            "`train_test_split` precisa de uma proporção de 0 a 1 para a parte de treino (como 0.8), não {ratio}",
        ),
        (
            "Machine learning: vectors, matrices, statistics",
            "Aprendizado de máquina: vetores, matrizes, estatística",
        ),
        (
            "Hyperbolic tangent: a smooth step from -1 to 1, used as the activation of neurons.",
            "Tangente hiperbólica: um degrau suave de -1 a 1, usado como ativação dos neurônios.",
        ),
        (
            "The logistic function 1 / (1 + e^-x): a smooth step from 0 to 1, read as a probability. Its slope is `sigmoid(x) * (1 - sigmoid(x))`.",
            "A função logística 1 / (1 + e^-x): um degrau suave de 0 a 1, lido como uma probabilidade. A sua inclinação é `sigmoid(x) * (1 - sigmoid(x))`.",
        ),
        (
            "The rectifier: x when it is positive, 0.0 otherwise. The usual activation of deep networks.",
            "O retificador: x quando é positivo, 0.0 caso contrário. A ativação habitual das redes profundas.",
        ),
        (
            "Dot product of two vectors (lists of numbers) of the same length: the sum of the products of their numbers, one by one.",
            "Produto escalar de dois vetores (listas de números) com o mesmo comprimento: a soma dos produtos dos seus números, um a um.",
        ),
        (
            "Length of a vector: the square root of the sum of the squares of its numbers.",
            "Comprimento de um vetor: a raiz quadrada da soma dos quadrados dos seus números.",
        ),
        (
            "Adds two vectors, or two matrices, of the same shape, number by number.",
            "Soma dois vetores, ou duas matrizes, com a mesma forma, número a número.",
        ),
        (
            "Subtracts two vectors, or two matrices, of the same shape, number by number.",
            "Subtrai dois vetores, ou duas matrizes, com a mesma forma, número a número.",
        ),
        (
            "Multiplies two vectors, or two matrices, of the same shape, number by number (not the product of matrices: that is `matmul`).",
            "Multiplica dois vetores, ou duas matrizes, com a mesma forma, número a número (não é o produto de matrizes: esse é `matmul`).",
        ),
        (
            "Multiplies every number of a vector, or of a matrix, by the number k.",
            "Multiplica cada número de um vetor, ou de uma matriz, pelo número k.",
        ),
        (
            "Calls f with the elements of two lists of the same length, one pair at a time, and gives the list of the results.",
            "Chama f com os elementos de duas listas com o mesmo comprimento, um par de cada vez, e dá a lista dos resultados.",
        ),
        ("Product of two matrices (lists of rows): a matrix of r rows and n columns times a matrix of n rows and c columns gives r rows and c columns. With a vector as `b`, gives a vector. The result is always made of Floats.", "Produto de duas matrizes (listas de linhas): uma matriz de r linhas e n colunas vezes uma matriz de n linhas e c colunas dá r linhas e c colunas. Com um vetor como `b`, dá um vetor. O resultado é sempre feito de Floats."),
        ("Swaps the rows and the columns of a matrix of numbers. The result is always made of Floats.", "Troca as linhas e as colunas de uma matriz de números. O resultado é sempre feito de Floats."),
        (
            "A vector of `rows` zeros, or with `columns`, a matrix full of zeros.",
            "Um vetor de `rows` zeros, ou com `columns`, uma matriz cheia de zeros.",
        ),
        (
            "A vector of `rows` ones, or with `columns`, a matrix full of ones.",
            "Um vetor de `rows` uns, ou com `columns`, uma matriz cheia de uns.",
        ),
        (
            "The identity matrix of n rows and n columns: ones on the diagonal, zeros elsewhere.",
            "A matriz identidade de n linhas e n colunas: uns na diagonal, zeros no resto.",
        ),
        (
            "The shape of a vector or a matrix (of lists nested in lists): its length at each level, `[3]` for a vector of 3 numbers, `[2 3]` for 2 rows of 3 numbers.",
            "A forma de um vetor ou de uma matriz (de listas aninhadas em listas): o seu comprimento em cada nível, `[3]` para um vetor de 3 números, `[2 3]` para 2 linhas de 3 números.",
        ),
        (
            "A summary of a list of numbers, as a record: `count`, `mean` (the average), `median` (the middle value), `std_dev`, `min` and `max`. `stats(xs).mean` is the mean.",
            "Um resumo de uma lista de números, como registro: `count`, `mean` (a média), `median` (o valor do meio), `std_dev`, `min` e `max`. `stats(xs).mean` é a média.",
        ),
        (
            "The variance of a list of numbers: the mean of the squares of their distances to their mean (of the whole population: divided by n).",
            "A variância de uma lista de números: a média dos quadrados das suas distâncias à média (de toda a população: dividida por n).",
        ),
        (
            "The number below which p percent of the numbers of the list are (p from 0 to 100), between the two closest ones when needed. `percentile(xs 50)` is the median, the middle value.",
            "O número abaixo do qual estão p por cento dos números da lista (p de 0 a 100), entre os dois mais próximos se necessário. `percentile(xs 50)` é a mediana, o valor do meio.",
        ),
        (
            "The position of the largest number of a list (the first one if several are equal).",
            "A posição do maior número de uma lista (o primeiro se vários forem iguais).",
        ),
        (
            "The position of the smallest number of a list (the first one if several are equal).",
            "A posição do menor número de uma lista (o primeiro se vários forem iguais).",
        ),
        (
            "Turns a list of scores into probabilities: each one becomes e^x divided by the sum of them all, so that they are between 0 and 1 and add up to 1, the largest score keeping the largest share.",
            "Transforma uma lista de pontuações em probabilidades: cada uma vira e^x dividido pela soma de todas, de modo que fiquem entre 0 e 1 e somem 1, e a maior pontuação fique com a maior parte.",
        ),
        (
            "Rescales a list of numbers from 0.0 (the smallest) to 1.0 (the largest), keeping their proportions. When they are all equal, gives zeros.",
            "Reescala uma lista de números de 0.0 (o menor) a 1.0 (o maior), mantendo as suas proporções. Quando são todos iguais, dá zeros.",
        ),
        (
            "A random decimal number drawn from the normal distribution (the bell curve) of this mean and standard deviation. Follows `random_seed`.",
            "Um número decimal aleatório, tirado da distribuição normal (a curva em sino) com esta média e este desvio padrão. Segue `random_seed`.",
        ),
        (
            "An element of the list chosen at random, each one with a chance in proportion to its weight (numbers of 0 or more, one per element). Follows `random_seed`.",
            "Um elemento da lista escolhido ao acaso, cada um com uma chance proporcional ao seu peso (números de 0 ou mais, um por elemento). Segue `random_seed`.",
        ),
        (
            "Shuffles a list, then cuts it in two: a record `{train test}`, where `train` holds this share of the elements (0.8: 80 percent) and `test` the rest. To learn on some examples and check on others. Follows `random_seed`.",
            "Embaralha uma lista e depois a corta em duas: um registro `{train test}`, em que `train` contém esta proporção dos elementos (0.8: 80 por cento) e `test` o resto. Para aprender com alguns exemplos e verificar com outros. Segue `random_seed`.",
        ),
        // crates/rythme-vm/src/builtins/grad.rs: slopes
        (
            "the function given to `{f}` must return a number, but it returned {got}",
            "a função dada a `{f}` deve devolver um número, mas devolveu {got}",
        ),
        (
            "The slope of the function f at x (its derivative), computed from f(x + h) and f(x - h) for a tiny h: precise to about 9 significant digits for a smooth function. f takes one number and gives one.",
            "A inclinação da função f em x (a sua derivada), calculada a partir de f(x + h) e f(x - h) para um h minúsculo: precisa a cerca de 9 algarismos significativos para uma função suave. f recebe um número e dá um.",
        ),
        (
            "The gradient of f at the point xs: the list of the slopes of f along each number of xs (see `derivative`). f takes a list of numbers and gives one number. Going against it lowers f: the heart of gradient descent.",
            "O gradiente de f no ponto xs: a lista das inclinações de f ao longo de cada número de xs (veja `derivative`). f recebe uma lista de números e dá um número. Ir no sentido contrário faz f baixar: o coração da descida do gradiente.",
        ),
        // crates/rythme-vm/src/builtins/plot.rs: charts as text
        (
            "`{f}` has nothing to draw: the list is empty, or holds no finite number",
            "`{f}` não tem nada para desenhar: a lista está vazia, ou não contém nenhum número finito",
        ),
        ("`histogram` draws at most 100 bars, not {bins}", "`histogram` desenha no máximo 100 barras, não {bins}"),
        (
            "Draws the points (x, y) as a chart in text, 50 columns wide and 11 lines high, with the smallest and largest values on the axes; with one list, draws its numbers at the positions 0, 1, 2... Gives a text: `print(plot(losses))`.",
            "Desenha os pontos (x, y) como um gráfico de texto, com 50 colunas de largura e 11 linhas de altura, com os menores e os maiores valores nos eixos; com uma só lista, desenha os seus números nas posições 0, 1, 2... Dá um texto: `print(plot(perdas))`.",
        ),
        (
            "Counts how many numbers fall in each of `bars` intervals of the same width (10 if not given) and draws them as horizontal bars of text, with the interval and the count of each. Gives a text: `print(histogram(heights))`.",
            "Conta quantos números caem em cada um dos `bars` intervalos de mesma largura (10 se não for dado) e os desenha como barras horizontais de texto, com o intervalo e a contagem de cada uma. Dá um texto: `print(histogram(alturas))`.",
        ),
        // crates/rythme-vm/src/builtins/http.rs: HTTP requests
        (
            "`{f}`: the names and the values of the headers are texts, not {got}",
            "`{f}`: os nomes e os valores dos cabeçalhos são textos, não {got}",
        ),
        (
            r#"for example: {{"content-type": "application/json" "x-api-key": key}}"#,
            r#"por exemplo: {{"content-type": "application/json" "x-api-key": chave}}"#,
        ),
        (
            "`{f}` is not available in the browser: the playground cannot make requests. Run the program on your computer: rythme file.ry",
            "`{f}` não está disponível no navegador: o playground não pode fazer requisições. Execute o programa no seu computador: rythme arquivo.ry",
        ),
        (
            r#"a web address starts with http:// or https://, not "{url}""#,
            r#"um endereço web começa com http:// ou https://, não "{url}""#,
        ),
        (
            "an address or a header cannot hold a line break or a control character, and a header name is a word without `:` or space",
            "um endereço ou um cabeçalho não pode conter quebra de linha nem caractere de controle, e o nome de um cabeçalho é uma palavra sem `:` nem espaço",
        ),
        ("the server answered {code}: {shown}{more}", "o servidor respondeu {code}: {shown}{more}"),
        (
            "`{f}` needs the program `curl`, which comes with Windows 10, macOS and most Linux systems: install it (on Debian or Ubuntu: sudo apt install curl)",
            "`{f}` precisa do programa `curl`, que vem com o Windows 10, o macOS e a maioria dos sistemas Linux: instale-o (no Debian ou Ubuntu: sudo apt install curl)",
        ),
        (
            "server not found: {host} (no connection to the Internet, or a mistake in the address?)",
            "servidor não encontrado: {host} (sem conexão com a Internet, ou um erro no endereço?)",
        ),
        ("could not connect to {host}: {said}", "não foi possível conectar a {host}: {said}"),
        ("no answer from {host} in time (30 seconds)", "sem resposta de {host} a tempo (30 segundos)"),
        ("the secure connection (TLS) to {host} failed: {said}", "a conexão segura (TLS) com {host} falhou: {said}"),
        ("the request to {host} failed: {said}", "a requisição para {host} falhou: {said}"),
        ("The web: HTTP requests and servers", "A web: requisições e servidores HTTP"),
        (
            r#"Fetches a web address (http:// or https://): `Ok(text of the answer)`, or `Err(message)` when there is no network, the address is wrong, the server answers with an error (404...) or does not answer within 30 seconds. `headers` is a record of texts, like `{"accept": "application/json"}`. Uses the program curl; not available in the playground."#,
            r#"Busca um endereço web (http:// ou https://): `Ok(texto da resposta)`, ou `Err(mensagem)` quando não há rede, o endereço está errado, o servidor responde com um erro (404...) ou não responde em 30 segundos. `headers` é um registro de textos, como `{"accept": "application/json"}`. Usa o programa curl; não está disponível no playground."#,
        ),
        (
            r#"Sends a text (often JSON, made with `to_json`) to a web address and gives `Ok(text of the answer)` or `Err(message)`, like `http_get`. To call a web service or a language model: `http_post(url to_json(request) {"content-type": "application/json"})`. Keep keys out of your code: read them with `env`."#,
            r#"Envia um texto (muitas vezes JSON, feito com `to_json`) a um endereço web e dá `Ok(texto da resposta)` ou `Err(mensagem)`, como `http_get`. Para chamar um serviço web ou um modelo de linguagem: `http_post(url to_json(pedido) {"content-type": "application/json"})`. Mantenha as chaves fora do seu código: leia-as com `env`."#,
        ),
        ("The result of a task: the call of an `async fn` starts the function and gives a Task at once; `await` waits until it is done and gives what it returned (an error in the task stops the program here). Tasks run at the same time, on other cores: start several, then await them. A task can be awaited again: it gives the same result.", "O resultado de uma tarefa: a chamada de uma `async fn` inicia a função e dá na hora uma Task; `await` espera até ela terminar e dá o que ela retornou (um erro na tarefa para o programa aqui). As tarefas rodam ao mesmo tempo, em outros núcleos: inicie várias e depois espere por elas. Uma tarefa pode ser esperada de novo: ela dá o mesmo resultado."),
        ("The results of a list of tasks (calls of `async fn`), in the order of the list, once all are done: the tasks run at the same time, so the whole takes about as long as the slowest one.", "Os resultados de uma lista de tarefas (chamadas de `async fn`), na ordem da lista, depois que todas terminam: as tarefas rodam ao mesmo tempo, então o conjunto leva mais ou menos o tempo da mais lenta."),
        ("Waits for a task, but no longer than this number of seconds: `Ok(result)`, or `Err(message)` when the task is not finished in time; it is then cancelled. An error in the task stops the program here, like `await`.", "Espera uma tarefa, mas não mais que este número de segundos: `Ok(resultado)`, ou `Err(mensagem)` quando a tarefa não terminou a tempo; ela é então cancelada. Um erro na tarefa para o programa aqui, como `await`."),
        ("The result of the first task of a list that is finished; the others are cancelled. To ask the same thing to several servers and keep the quickest answer. When several are finished, the first in the list.", "O resultado da primeira tarefa terminada de uma lista; as outras são canceladas. Para pedir a mesma coisa a vários servidores e ficar com a resposta mais rápida. Quando várias terminaram, a primeira da lista."),
        ("Asks a task to stop, with the tasks it started: it stops at its next call or turn of a loop, and what it waits for (`sleep`, a request, a program) is stopped at once. Nothing happens when it is finished. A cancelled task has no result: `await` on it is an error, `await_for` gives an `Err`.", "Pede a uma tarefa que pare, com as tarefas que ela iniciou: ela para na próxima chamada ou volta de laço, e o que ela espera (`sleep`, uma requisição, um programa) é parado na hora. Nada acontece se ela já terminou. Uma tarefa cancelada não tem resultado: `await` é então um erro, `await_for` dá um `Err`."),
        // docs/exercises: the exercises about artificial intelligence (31 to 36)
        ("31-vectors", "31-vetores"),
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
            r#"# Exercício 31 · Pontos como vetores  ★☆☆
#
# Em aprendizado de máquina, um exemplo é uma lista de números: um vetor. As
# funções embutidas `vector_add`, `vector_sub`, `vector_scale`, `dot` e
# `norm` trabalham com eles, e sempre dão Floats.
#   vector_sub([5 5] [1 2])     # [4.0 3.0]
#   norm([3 4])                   # 5.0
#
# Enunciado
#   - `distancia(a b)`: a distância entre os pontos a e b (o comprimento
#     do vetor que vai de um ao outro);
#   - `ponto_medio(a b)`: o ponto a meio caminho entre a e b;
#   - `o_mais_proximo(pontos p)`: o ponto da lista mais próximo de p.
#
# Dicas
#   1. `distancia` é a `norm` de uma diferença.
#   2. A meio caminho: some os dois pontos e multiplique por 0.5.
#   3. `min_by(lista f)` dá o elemento para o qual f é o menor.
#
# Confira seu trabalho:  rythme exercise check 31-vetores.ry
#                   ou:  rythme test 31-vetores.ry

fn distancia(a b) = fail("a fazer")

fn ponto_medio(a b) = fail("a fazer")

fn o_mais_proximo(pontos p) = fail("a fazer")

# --- Testes (não os altere) ---

test "distância"
  assert_eq(distancia([0 0] [3 4]) 5.0)
  assert_eq(distancia([1 1 1] [1 1 1]) 0.0)
end

test "ponto médio"
  assert_eq(ponto_medio([0 0] [4 2]) [2.0 1.0])
  assert_eq(ponto_medio([-1 3] [1 3]) [0.0 3.0])
end

test "o mais próximo"
  assert_eq(o_mais_proximo([[0 0] [5 5] [9 1]] [6 4]) [5 5])
  assert_eq(o_mais_proximo([[2 2]] [100 -100]) [2 2])
end
"#,
        ),
        ("32-statistics", "32-estatistica"),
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
            r#"# Exercício 32 · Estatística sobre dados  ★★☆
#
# Antes de aprender com os dados, olhe para eles. `stats(xs)` dá um registro
# com a quantidade, a média, a mediana, o desvio padrão, o mínimo e o
# máximo:
#   stats([2 4 4 4 5 5 7 9]).mean       # 5.0
#   stats([2 4 4 4 5 5 7 9]).std_dev    # 2.0
#
# Enunciado
#   - `padronizar(xs)`: cada número vira a sua distância à média, contada
#     em desvios padrão: (x - média) / desvio padrão;
#   - `atipicos(xs)`: os números a mais de 2 desvios padrão da média, na
#     sua ordem;
#   - `acuracia(previsoes respostas)`: a proporção (de 0.0 a 1.0) das
#     previsões iguais à resposta na mesma posição.
#
# Dicas
#   1. Calcule `stats(xs)` uma vez, dê um nome a ele, e depois `map`.
#   2. `abs` dá a distância seja qual for o lado.
#   3. `zip(a b)` junta os elementos em pares; `count` conta os acertos.
#
# Confira seu trabalho:  rythme exercise check 32-estatistica.ry
#                   ou:  rythme test 32-estatistica.ry

fn padronizar(xs) = fail("a fazer")

fn atipicos(xs) = fail("a fazer")

fn acuracia(previsoes respostas) = fail("a fazer")

# --- Testes (não os altere) ---

test "padronizar"
  assert_eq(padronizar([2 4 4 4 5 5 7 9]) [-1.5 -0.5 -0.5 -0.5 0.0 0.0 1.0 2.0])
end

test "valores atípicos"
  assert_eq(atipicos([10 11 9 10 10 12 10 9 11 10 50]) [50])
  assert_eq(atipicos([1 2 3]) [])
end

test "acurácia"
  assert_eq(acuracia(["gato" "cachorro" "gato" "gato"] ["gato" "cachorro" "cachorro" "gato"]) 0.75)
  assert_eq(acuracia([1 0] [0 1]) 0.0)
end
"#,
        ),
        ("33-neurons", "33-neuronios"),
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
            r#"# Exercício 33 · Um neurônio artificial  ★★☆
#
# Um neurônio multiplica cada entrada por um peso, soma tudo com um viés, e
# passa a soma por uma função de ativação como `sigmoid`, que dá um número
# entre 0 e 1.
#   sigmoid(0)                     # 0.5
#   dot([1 2] [3 4])            # 11.0
#
# Enunciado
#   - `neuronio(pesos vies entradas)`: sigmoid(pesos · entradas + vies);
#   - `dispara(pesos vies entradas)`: true quando o neurônio dá 0.5 ou
#     mais;
#   - `camada(matriz vieses entradas)`: uma camada de neurônios, um por
#     linha da matriz (seus pesos) e por viés: a lista das suas saídas.
#
# Dicas
#   1. `dot` dá a soma ponderada.
#   2. `matmul(matriz entradas)` calcula de uma vez todas as somas
#      ponderadas de uma camada; `vector_add` soma os vieses; `map` aplica
#      `sigmoid`.
#
# Confira seu trabalho:  rythme exercise check 33-neuronios.ry
#                   ou:  rythme test 33-neuronios.ry

fn neuronio(pesos vies entradas) = fail("a fazer")

fn dispara(pesos vies entradas) = fail("a fazer")

fn camada(matriz vieses entradas) = fail("a fazer")

# --- Testes (não os altere) ---

test "neurônio"
  assert_eq(neuronio([1 -1] 0 [2 2]) 0.5)
  assert_eq(round(neuronio([2 1] -1 [1 1]) 3) 0.881)
end

test "um neurônio que calcula E"
  assert(dispara([10 10] -15 [1 1]))
  assert(not dispara([10 10] -15 [1 0]))
  assert(not dispara([10 10] -15 [0 0]))
end

test "camada"
  saidas = camada([[1 -1] [1 1]] [0 1] [2 2])
  assert_eq(map(saidas fn(x) = round(x 3)) [0.5 0.993])
end
"#,
        ),
        ("34-gradient-descent", "34-descida-do-gradiente"),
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
            r#"# Exercício 34 · Descer a ladeira  ★★☆
#
# Um modelo aprende tornando o seu erro menor: segue a inclinação do erro
# para baixo, um pequeno passo de cada vez. É a descida do gradiente.
#   derivative(fn(x) = x * x 3)                      # 6.0, a inclinação em 3
#   gradient(fn([x y]) = x * x + y * y [1 2])      # [2.0 4.0]
#
# Enunciado
#   - `passo(f x taxa)`: um passo para baixo a partir de x:
#     x - taxa × (inclinação de f em x);
#   - `descer(f x taxa passos)`: tantos passos a partir de x, um depois
#     do outro; o ponto alcançado;
#   - `descer_tudo(f xs taxa passos)`: o mesmo com vários números: cada
#     passo dá xs - taxa × (gradiente de f em xs).
#
# Dicas
#   1. `descer` chama a si mesma com um passo a menos, até 0 (ou use `fold`
#      sobre `1..passos`).
#   2. `vector_sub` e `vector_scale` trabalham com a lista de números.
#
# Confira seu trabalho:  rythme exercise check 34-descida-do-gradiente.ry
#                   ou:  rythme test 34-descida-do-gradiente.ry

fn passo(f x taxa) = fail("a fazer")

fn descer(f x taxa passos) = fail("a fazer")

fn descer_tudo(f xs taxa passos) = fail("a fazer")

# --- Testes (não os altere) ---

fn parabola(x) = (x - 3) ** 2

test "um passo"
  assert_eq(passo(parabola 0 0.5) 3.0)
  assert_eq(passo(parabola 1 0.25) 2.0)
end

test "até o fundo"
  assert_eq(round(descer(parabola 0 0.1 100) 4) 3.0)
  assert_eq(descer(parabola 10 0.1 0) 10)
end

test "vários números"
  tigela = fn([x y]) = (x - 1) ** 2 + (y + 2) ** 2
  assert_eq(map(descer_tudo(tigela [0 0] 0.1 100) fn(v) = round(v 4)) [1.0 -2.0])
end
"#,
        ),
        ("35-nearest-neighbours", "35-vizinhos-mais-proximos"),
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
            r#"# Exercício 35 · Os vizinhos mais próximos  ★★★
#
# Para adivinhar o rótulo de um ponto novo, olhe os k exemplos conhecidos
# mais próximos, e pegue o rótulo que a maioria tem. Cada exemplo é um
# registro:
#   {ponto: [1.0 2.0] rotulo: "vermelho"}
#
# Enunciado
#   - `vizinhos(exemplos ponto k)`: os k exemplos mais próximos do ponto,
#     do mais próximo ao menos próximo;
#   - `maioria(rotulos)`: o rótulo que mais aparece (o primeiro a chegar a
#     essa quantidade, na ordem da lista, em caso de empate);
#   - `classificar(exemplos ponto k)`: o rótulo que a maioria dos k
#     vizinhos mais próximos tem.
#
# Dicas
#   1. `sort_by` com a distância (`norm(vector_sub(a b))`), e depois `take`.
#   2. `count(rotulos fn(l) = l == rotulo)` conta um rótulo; `max_by` fica
#      com o primeiro dos maiores.
#
# Confira seu trabalho:  rythme exercise check 35-vizinhos-mais-proximos.ry
#                   ou:  rythme test 35-vizinhos-mais-proximos.ry

fn vizinhos(exemplos ponto k) = fail("a fazer")

fn maioria(rotulos) = fail("a fazer")

fn classificar(exemplos ponto k) = fail("a fazer")

# --- Testes (não os altere) ---

jardim = [
  {ponto: [1 1] rotulo: "vermelho"}
  {ponto: [1 2] rotulo: "vermelho"}
  {ponto: [2 1] rotulo: "vermelho"}
  {ponto: [8 8] rotulo: "azul"}
  {ponto: [9 8] rotulo: "azul"}
  {ponto: [5 5] rotulo: "azul"}
]

test "vizinhos"
  assert_eq(vizinhos(jardim [0 0] 2) |> map(fn(e) = e.ponto) [[1 1] [1 2]])
  assert_eq(len(vizinhos(jardim [0 0] 10)) 6)
end

test "maioria"
  assert_eq(maioria(["a" "b" "b" "c"]) "b")
  assert_eq(maioria(["x" "y"]) "x")
end

test "classificar"
  assert_eq(classificar(jardim [2 2] 3) "vermelho")
  assert_eq(classificar(jardim [7 7] 3) "azul")
  assert_eq(classificar(jardim [4 4] 1) "azul")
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
            r#"# Exercício 36 · Jogar perfeitamente: o minimax  ★★★
#
# Uma partida de Nim: há n palitos na mesa; cada jogador, na sua vez, tira
# 1, 2 ou 3, e quem tira o último palito ganha. O minimax decide quem ganha
# jogando perfeitamente imaginando todas as jogadas: o jogador da vez ganha
# se uma das suas jogadas deixa o outro numa posição perdedora.
#
# Enunciado
#   - `jogadas(n)`: as quantidades de palitos que se pode tirar (1, 2 ou 3,
#     mas não mais que n);
#   - `ganha(n)`: true quando o jogador da vez sempre pode ganhar com n
#     palitos (sem palitos, o jogador da vez já perdeu);
#   - `melhor_jogada(n)`: `Some(m)`, onde m é a menor jogada que ganha, ou
#     `None` quando todas as jogadas perdem.
#
# Dicas
#   1. `filter(1..3 ...)` fica com as jogadas permitidas.
#   2. `ganha(n)`: existe alguma jogada (`any`) depois da qual o outro
#      jogador não ganha?
#   3. `find` dá o primeiro elemento que serve, como Option.
#
# Confira seu trabalho:  rythme exercise check 36-minimax.ry
#                   ou:  rythme test 36-minimax.ry

fn jogadas(n) = fail("a fazer")

fn ganha(n) = fail("a fazer")

fn melhor_jogada(n) = fail("a fazer")

# --- Testes (não os altere) ---

test "jogadas"
  assert_eq(jogadas(10) [1 2 3])
  assert_eq(jogadas(2) [1 2])
  assert_eq(jogadas(0) [])
end

test "quem ganha"
  assert_eq(map(0..8 ganha) [false true true true false true true true false])
end

test "melhor jogada"
  assert_eq(melhor_jogada(5) Some(1))
  assert_eq(melhor_jogada(7) Some(3))
  assert_eq(melhor_jogada(8) None)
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
            r#"APRENDIZADO DE MÁQUINA E IA

Um vetor é uma lista de números, uma matriz uma lista de linhas com o mesmo
comprimento. Estas funções nunca os alteram: dão listas novas, sempre de
Floats.

Vetores e matrizes
  dot([1 2] [3 4])            # 11.0
  norm([3 4])                   # 5.0, o comprimento
  vector_add(a b)  vector_sub(a b)  vector_mul(a b)   # número a número
  vector_scale([1 2] 3)        # [3.0 6.0]
  matmul(m n)  matmul(m v)     # produto de matrizes, ou matriz por vetor
  transpose(m)  shape(m)  zeros(2 3)  ones(2)  identity_matrix(3)
  zip_with(xs ys f)            # f nos pares, para todo o resto

Neurônios
  sigmoid(x)  tanh(x)  relu(x)   softmax(pontuacoes)   # em probabilidades

Estatística
  stats(xs)                      # {count mean median std_dev min max}
  variance(xs)  percentile(xs 90)  argmax(xs)  argmin(xs)
  normalize(xs)                  # de 0.0 (o menor) a 1.0 (o maior)

O acaso, o mesmo em cada execução depois de random_seed(n)
  random_normal(0 1)  random_choice_weighted(xs pesos)
  train_test_split(exemplos 0.8)    # {train test}

Inclinações, para a descida do gradiente (diferenças centrais, cerca de 9 algarismos)
  derivative(fn(x) = x * x 3)               # 6.0
  gradient(fn([x y]) = x * x + y [2 5])   # [4.0 1.0]

Gráficos de texto
  print(plot(perdas))  print(plot(xs ys))  print(histogram(alturas))

A web e os modelos de linguagem
  http_get(url)  http_post(url corpo cabecalhos)   # Ok(texto) ou Err(mensagem)
  http_request("PUT" url {body: "..."})        # qualquer método
  Mantenha as chaves de API fora do código: env("API_KEY").

Um erro de forma nomeia as duas formas ("não pode multiplicar uma matriz
2×3 por uma matriz 2×2"). Programas para ler: os exemplos linear_regression,
perceptron, xor_network, kmeans, knn, naive_bayes, markov, tictactoe,
pathfinding e genetic; os exercícios 31 a 36 (rythme exercise list)."#,
        ),
        // Types with parameters: crates/rythme-vm/src/check/annot.rs, crates/rythme-vm/src/help.rs, src/lsp/features.rs, crates/rythme-syntax/src/parser.rs
        ("the type variable `{name}` appears twice in `{ty}`", "a variável de tipo `{name}` aparece duas vezes em `{ty}`"),
        ("give each one its own letter: `type Pair(a b)`", "dê a cada uma a sua própria letra: `type Par(a b)`"),
        ("`{name}` cannot be a type variable: a type variable is one lowercase letter", "`{name}` não pode ser uma variável de tipo: uma variável de tipo é uma só letra minúscula"),
        ("write one letter, like `{letter}`, here and in the fields", "escreva uma letra, como `{letter}`, aqui e nos campos"),
        ("`{v}` is not a parameter of `{ty}`", "`{v}` não é um parâmetro de `{ty}`"),
        ("not among `{header}`", "não está entre `{header}`"),
        ("add it to the parameters of the type: `type {with} = ...`", "acrescente-a aos parâmetros do tipo: `type {with} = ...`"),
        ("`{name}` takes {count} types: `{example}`", "`{name}` recebe {count} tipos: `{example}`"),
        ("A whole number, as large as needed: `42`, `-7`.", "Um número inteiro, tão grande quanto for preciso: `42`, `-7`."),
        ("A decimal number: `3.14`, `2.0`.", "Um número decimal: `3.14`, `2.0`."),
        ("A text: `\"hello\"`.", "Um texto: `\"olá\"`."),
        ("`true` or `false`.", "`true` ou `false`."),
        ("`()`: what a function gives when it gives nothing, like `print`.", "`()`: o que uma função dá quando não dá nada, como `print`."),
        ("A value that is only its name: `:ok`, `:error`.", "Um valor que é só o seu nome: `:ok`, `:error`."),
        ("A list whose elements all have the type between parentheses; `List` alone: any list.", "Uma lista cujos elementos têm todos o tipo entre parênteses; `List` sozinho: qualquer lista."),
        ("A set of values of this type: `set([1 2])`.", "Um conjunto de valores deste tipo: `set([1 2])`."),
        ("A dictionary: keys of the first type, values of the second.", "Um dicionário: chaves do primeiro tipo, valores do segundo."),
        ("`Some(value)` or `None`: a value that may be missing.", "`Some(valor)` ou `None`: um valor que pode faltar."),
        ("`Ok(value)` or `Err(error)`: the result of what may fail.", "`Ok(valor)` ou `Err(erro)`: o resultado do que pode falhar."),
        ("Any record; `{{name: Text}}` is a record with at least these fields.", "Qualquer registro; `{{name: Text}}` é um registro com pelo menos estes campos."),
        ("Any function; `fn(Int) -> Int` is a function with these types.", "Qualquer função; `fn(Int) -> Int` é uma função com estes tipos."),
        ("A type of Rythme: `rythme help types`", "Um tipo do Rythme: `rythme help types`"),
        ("type variable", "variável de tipo"),
        ("used file", "arquivo usado"),
        ("a type variable, like `a`", "uma variável de tipo, como `a`"),
        ("a type without parameters is written without parentheses: `type {name} = ...`", "um tipo sem parâmetros se escreve sem parênteses: `type {name} = ...`"),
        ("the parameters of a type are type variables, one lowercase letter each: `type Box(a) = Box(value: a)`", "os parâmetros de um tipo são variáveis de tipo, de uma letra minúscula cada: `type Caixa(a) = Caixa(valor: a)`"),
        // src/index.rs, src/packages.rs, src/project.rs, src/manifest.rs, crates/rythme-vm/src/help.rs: the package index
        ("the address is empty", "o endereço está vazio"),
        ("`{a}` is not an address that Rythme accepts: no spaces, and no `-` at the start", "`{a}` não é um endereço que o Rythme aceite: sem espaços, e sem `-` no começo"),
        ("Rythme downloads packages only with `https://`, `ssh://` or from this computer (`file://`), not with `{other}`", "O Rythme só baixa pacotes com `https://`, `ssh://` ou deste computador (`file://`), não com `{other}`"),
        ("`{a}` is not the address of a repository: write `https://...`, `ssh://...` or `file://...`", "`{a}` não é o endereço de um repositório: escreva `https://...`, `ssh://...` ou `file://...`"),
        ("there is no public registry of packages for now", "por enquanto não há um registro público de pacotes"),
        ("neither `rythme.toml` nor the variable RYTHME_REGISTRY chooses a registry", "nem o `rythme.toml` nem a variável RYTHME_REGISTRY escolhem um registro"),
        ("without a registry, a package comes from git or from a folder, in `rythme.toml`:\n[dependencies]\nmathlib = {{ git = \"https://github.com/someone/mathlib\", tag = \"v1.0.0\" }}\ntools = {{ path = \"../tools\" }}", "sem registro, um pacote vem do git ou de uma pasta, no `rythme.toml`:\n[dependencies]\nmathlib = {{ git = \"https://github.com/someone/mathlib\", tag = \"v1.0.0\" }}\ntools = {{ path = \"../tools\" }}"),
        ("to use a registry, write `registry = \"https://packages.example.org\"` at the top of `rythme.toml`, with its address, or set the variable RYTHME_REGISTRY (see `rythme help packages`)", "para usar um registro, escreva `registry = \"https://packages.example.org\"` no início do `rythme.toml`, com o endereço dele, ou defina a variável RYTHME_REGISTRY (veja `rythme help packages`)"),
        ("set by `index` in `rythme.toml`", "definido por `index` no `rythme.toml`"),
        ("set by the variable RYTHME_INDEX", "definido pela variável RYTHME_INDEX"),
        ("`{url}` is not a package index: it has no folder `packages`", "`{url}` não é um índice de pacotes: não tem a pasta `packages`"),
        ("an index holds one file per package, like `packages/mathlib.toml` (see `rythme help packages`)", "um índice tem um arquivo por pacote, como `packages/mathlib.toml` (veja `rythme help packages`)"),
        ("an unknown day", "um dia desconhecido"),
        ("cannot update the package index from `{url}`: using the copy of {date}", "não é possível atualizar o índice de pacotes a partir de `{url}`: a cópia de {date} é usada"),
        ("cannot download the package index from `{url}`", "não é possível baixar o índice de pacotes de `{url}`"),
        ("check the connection to the network, or give another index with the variable RYTHME_INDEX (an address or a folder); dependencies from git or from a folder work without the index", "verifique a conexão com a rede, ou indique outro índice com a variável RYTHME_INDEX (um endereço ou uma pasta); as dependências do git ou de uma pasta funcionam sem o índice"),
        ("no package `{name}` in the package index", "nenhum pacote `{name}` no índice de pacotes"),
        ("`rythme search WORDS` finds packages by the words of their name and description", "`rythme search PALAVRAS` encontra pacotes pelas palavras do nome e da descrição"),
        ("the index: {place}", "o índice: {place}"),
        ("{url} (copy of {date})", "{url} (cópia de {date})"),
        ("{} (withdrawn)", "{} (retirada)"),
        ("none", "nenhuma"),
        ("no version of `{name}` in the package index fits `{range}`", "nenhuma versão de `{name}` do índice de pacotes cabe em `{range}`"),
        ("its versions: {}", "as versões dele: {}"),
        ("for the newest one, write `{name} = {{ version = \"^{v}\" }}`", "para a mais recente, escreva `{name} = {{ version = \"^{v}\" }}`"),
        ("every version of `{name}` was withdrawn", "todas as versões de `{name}` foram retiradas"),
        ("`{shown}` is too large for an entry of the package index", "`{shown}` é grande demais para uma entrada do índice de pacotes"),
        ("`{key}` is a list of texts", "`{key}` é uma lista de textos"),
        ("this entry of the package index is for `{found}`, but its file is named for `{name}`", "esta entrada do índice de pacotes é para `{found}`, mas o arquivo dela tem o nome de `{name}`"),
        ("the entry of `{name}` has no `repository`", "a entrada de `{name}` não tem `repository`"),
        ("the entry of `{name}` has no `{key}`", "a entrada de `{name}` não tem `{key}`"),
        ("each version is written under `[[version]]`", "cada versão é escrita sob `[[version]]`"),
        ("this version of `{name}` has no `{k}`", "esta versão de `{name}` não tem `{k}`"),
        ("`{commit}` is not a full commit: 40 hexadecimal digits in lower case", "`{commit}` não é um commit completo: 40 dígitos hexadecimais em minúsculas"),
        ("`{checksum}` is not a checksum: `sha256:` and 64 hexadecimal digits, as `rythme publish` writes it", "`{checksum}` não é uma soma de verificação: `sha256:` e 64 dígitos hexadecimais, como `rythme publish` a escreve"),
        ("`{t}` is not a tag", "`{t}` não é uma tag"),
        ("the version {v} is written twice", "a versão {v} está escrita duas vezes"),
        ("the entry of `{name}` has no version", "a entrada de `{name}` não tem nenhuma versão"),
        ("expected `,` or `]` here", "era esperado `,` ou `]` aqui"),
        ("a list is written on one line: `[\"math\", \"vectors\"]`", "uma lista é escrita em uma linha: `[\"matematica\", \"vetores\"]`"),
        ("like `{key} = {example}`", "como `{key} = {example}`"),
        ("write `\"^1.2.0\"` (1.2.0 or a newer compatible version, below 2.0.0), `\"~1.2.0\"` (1.2.x), `\"=1.2.0\"` (exactly this one) or `\">=1.2.0, <1.5.0\"`", "escreva `\"^1.2.0\"` (1.2.0 ou uma versão compatível mais recente, abaixo de 2.0.0), `\"~1.2.0\"` (1.2.x), `\"=1.2.0\"` (exatamente esta) ou `\">=1.2.0, <1.5.0\"`"),
        ("for a version from the package index, write `{name} = {{ version = \"{v}\" }}`", "para uma versão do índice de pacotes, escreva `{name} = {{ version = \"{v}\" }}`"),
        ("a dependency comes from the package index (`version`), from git (`git`) or from a folder (`path`): give only one", "uma dependência vem do índice de pacotes (`version`), do git (`git`) ou de uma pasta (`path`): indique só um"),
        ("`{v}` is not a range of versions", "`{v}` não é um intervalo de versões"),
        (
            r#"unknown option `{bad}` for `rythme {command}`
see `rythme help packages`"#,
            r#"opção desconhecida `{bad}` para `rythme {command}`
veja `rythme help packages`"#,
        ),
        ("{bad} file(s) of the package index could not be read", "{bad} arquivo(s) do índice de pacotes não puderam ser lidos"),
        ("{n} package(s) in {place}", "{n} pacote(s) em {place}"),
        ("No package found for `{query}` in {place}", "Nenhum pacote encontrado para `{query}` em {place}"),
        ("{n} package(s) found for `{query}` in {place}", "{n} pacote(s) encontrado(s) para `{query}` em {place}"),
        ("More about one: `rythme info {name}`; add it to a project: `rythme add {name}`", "Mais sobre um deles: `rythme info {name}`; adicioná-lo a um projeto: `rythme add {name}`"),
        ("`rythme search --update{words}` searches the newest copy of the index", "`rythme search --update{words}` procura na cópia mais recente do índice"),
        ("which package? Example: rythme info mathlib", "qual pacote? Exemplo: rythme info mathlib"),
        ("repository", "repositório"),
        ("license", "licença"),
        ("keywords", "palavras-chave"),
        ("authors", "autores"),
        ("versions", "versões"),
        ("  {v} was withdrawn: {}", "  {v} foi retirada: {}"),
        ("Add it to a project: `rythme add {name}` (writes `{name} = {{ version = \"^{v}\" }}` in rythme.toml)", "Adicioná-lo a um projeto: `rythme add {name}` (escreve `{name} = {{ version = \"^{v}\" }}` no rythme.toml)"),
        ("Every version of this package was withdrawn.", "Todas as versões deste pacote foram retiradas."),
        ("which package? Example: rythme add mathlib (or rythme add mathlib@1.2)", "qual pacote? Exemplo: rythme add mathlib (ou rythme add mathlib@1.2)"),
        ("cannot read `{}`: {e}", "não é possível ler `{}`: {e}"),
        ("`{range_text}` is not a range of versions", "`{range_text}` não é um intervalo de versões"),
        ("`{name}` came from {from}: it now comes from the package index", "`{name}` vinha de {from}: agora vem do índice de pacotes"),
        ("`rythme.toml` was left as it was", "o `rythme.toml` foi deixado como estava"),
        ("Added `{line}` to rythme.toml ({version})", "Adicionado `{line}` ao rythme.toml ({version})"),
        ("  use it with `use {name}/FILE` (see `rythme info {name}`)", "  use-o com `use {name}/ARQUIVO` (veja `rythme info {name}`)"),
        ("which entries? Example: rythme publish --verify packages/mathlib.toml", "quais entradas? Exemplo: rythme publish --verify packages/mathlib.toml"),
        (
            r#"`rythme publish` takes no argument (`{a}`): it checks the package of the current folder
see `rythme help packages`"#,
            r#"`rythme publish` não recebe argumentos (`{a}`): ele verifica o pacote da pasta atual
veja `rythme help packages`"#,
        ),
        ("`rythme.toml` has no `{key}`", "o `rythme.toml` não tem `{key}`"),
        ("the package index shows it, and needs it", "o índice de pacotes mostra isso, e precisa disso"),
        ("add a line like `{example}` at the top", "adicione uma linha como `{example}` no começo"),
        ("Checking `{name}` {version} before it goes into the package index", "Verificando `{name}` {version} antes de entrar no índice de pacotes"),
        ("`{version}` is not a version of semantic versioning", "`{version}` não é uma versão do versionamento semântico"),
        ("like `version = \"1.2.0\"`, without zeros at the start of a number", "como `version = \"1.2.0\"`, sem zeros no começo de um número"),
        ("description = \"What `{name}` is for, in one sentence\"", "description = \"Para que serve `{name}`, em uma frase\""),
        ("the `description` is too long: one sentence, at most 200 characters", "a `description` é longa demais: uma frase, no máximo 200 caracteres"),
        ("YOU", "SEU-NOME"),
        ("`{k}` is not a keyword: a word in lower case, at most 24 characters", "`{k}` não é uma palavra-chave: uma palavra em minúsculas, no máximo 24 caracteres"),
        ("at most 5 keywords", "no máximo 5 palavras-chave"),
        ("a published package cannot use a folder of this computer: `{dep_name}` comes from `{p}`", "um pacote publicado não pode usar uma pasta deste computador: `{dep_name}` vem de `{p}`"),
        ("publish `{dep_name}` too, then write `{dep_name} = {{ version = \"^...\" }}`", "publique também `{dep_name}`, e depois escreva `{dep_name} = {{ version = \"^...\" }}`"),
        ("`{name}` is not in a git repository", "`{name}` não está em um repositório git"),
        ("the package index gives the commit of each version: a package is published from its git repository", "o índice de pacotes dá o commit de cada versão: um pacote é publicado a partir do repositório git dele"),
        ("`git init`, `git add .`, `git commit`, then push it to its `repository`", "`git init`, `git add .`, `git commit`, e depois envie para o `repository` dele"),
        ("`rythme.toml` must be at the root of its git repository", "o `rythme.toml` precisa estar na raiz do repositório git dele"),
        ("the root of the repository: {top}", "a raiz do repositório: {top}"),
        ("give the package a repository of its own", "dê ao pacote um repositório próprio"),
        ("some changes are not committed", "algumas mudanças não foram confirmadas (commit)"),
        ("for example: {}", "por exemplo: {}"),
        ("commit them (`git add`, `git commit`), or set them aside, then tag the commit", "confirme-as (`git add`, `git commit`), ou deixe-as de lado, e depois marque o commit com uma tag"),
        ("no tag `v{version}` for the version {version}", "nenhuma tag `v{version}` para a versão {version}"),
        ("tag the commit and push the tag: `git tag v{version}`, then `git push origin v{version}`", "marque o commit com a tag e envie a tag: `git tag v{version}`, depois `git push origin v{version}`"),
        ("the tag `{t}` is not the current commit", "a tag `{t}` não é o commit atual"),
        ("what is checked must be what is published", "o que é verificado precisa ser o que é publicado"),
        ("publish from the tag (`git checkout {t}`), or move the tag to this commit (`git tag --force {t}`) before pushing it", "publique a partir da tag (`git checkout {t}`), ou mova a tag para este commit (`git tag --force {t}`) antes de enviá-la"),
        ("Running `rythme check`", "Executando `rythme check`"),
        ("`rythme check` found errors", "`rythme check` encontrou erros"),
        ("fix them first: a package must pass `rythme check`", "corrija-os primeiro: um pacote precisa passar no `rythme check`"),
        ("Running `rythme test`", "Executando `rythme test`"),
        ("`rythme test` failed", "`rythme test` falhou"),
        ("fix them first: a package must pass its tests", "corrija-os primeiro: um pacote precisa passar nos testes dele"),
        ("the name `{name}` is already taken in the package index", "o nome `{name}` já está em uso no índice de pacotes"),
        ("by the repository {repo}", "pelo repositório {repo}"),
        ("choose another `name` for your package", "escolha outro `name` para o seu pacote"),
        ("the version {version} of `{name}` is already in the package index", "a versão {version} de `{name}` já está no índice de pacotes"),
        ("a published version never changes: raise `version` in `rythme.toml`, commit and tag again", "uma versão publicada nunca muda: aumente `version` no `rythme.toml`, confirme e marque com uma tag de novo"),
        ("cannot read the package index `{url}`: it will check the name and the version itself", "não é possível ler o índice de pacotes `{url}`: ele mesmo vai verificar o nome e a versão"),
        ("the tag `{t}` is not in {repo}", "a tag `{t}` não está em {repo}"),
        ("push it: `git push origin {t}`", "envie-a: `git push origin {t}`"),
        ("the tag `{t}` of {repo} is not this commit", "a tag `{t}` de {repo} não é este commit"),
        ("push the tag again: `git push --force origin {t}`", "envie a tag de novo: `git push --force origin {t}`"),
        ("cannot reach {repo} to check that the tag `{t}` is there", "não é possível acessar {repo} para verificar que a tag `{t}` está lá"),
        ("cannot read the files of the commit `{commit}`", "não é possível ler os arquivos do commit `{commit}`"),
        ("✓ `{name}` {version} is ready for the package index.", "✓ `{name}` {version} está pronto para o índice de pacotes."),
        ("Rythme never publishes anything by itself: a version goes into the index with a pull request on its repository, {}.", "O Rythme nunca publica nada sozinho: uma versão entra no índice com um pull request no repositório dele, {}."),
        ("1. Fork the repository of the index and clone your fork. Create the file {file} with:", "1. Faça um fork do repositório do índice e clone o seu fork. Crie o arquivo {file} com:"),
        ("1. Fork the repository of the index and clone your fork. Add at the end of {file}:", "1. Faça um fork do repositório do índice e clone o seu fork. Adicione no final de {file}:"),
        ("2. Commit it on a branch of your fork and push it:", "2. Confirme em um branch do seu fork e envie-o:"),
        ("3. Open a pull request on {}: its checks run `rythme publish --verify {file}`, then a maintainer merges it.", "3. Abra um pull request em {}: as verificações dele executam `rythme publish --verify {file}`, e depois um mantenedor faz o merge."),
        (
            r#"
{problems} problem(s) to fix before publishing: nothing was sent anywhere"#,
            r#"
{problems} problema(s) para corrigir antes de publicar: nada foi enviado para lugar nenhum"#,
        ),
        ("`{f}` is not an entry of the index: `packages/NAME.toml`", "`{f}` não é uma entrada do índice: `packages/NOME.toml`"),
        ("✓ {f}: `{stem}`, {count} version(s) verified", "✓ {f}: `{stem}`, {count} versão(ões) verificada(s)"),
        ("✗ {f}", "✗ {f}"),
        ("{v}: the commit `{commit}` is not in `{url}`", "{v}: o commit `{commit}` não está em `{url}`"),
        ("{v}: the tag `{tag}` of `{url}` is not the commit `{commit}`", "{v}: a tag `{tag}` de `{url}` não é o commit `{commit}`"),
        ("{v}: the files of the commit do not have the checksum of the entry", "{v}: os arquivos do commit não têm a soma de verificação da entrada"),
        (
            r#"expected: {}
found:    {found}"#,
            r#"esperada:   {}
encontrada: {found}"#,
        ),
        ("`rythme publish` in the package, at its tag, writes the right one", "`rythme publish` no pacote, na tag dele, escreve a correta"),
        ("{v}: the commit has no `rythme.toml` at its root", "{v}: o commit não tem `rythme.toml` na raiz"),
        ("{v}: the `rythme.toml` of the commit says `{found_name}` {found_version}", "{v}: o `rythme.toml` do commit diz `{found_name}` {found_version}"),
        ("{v}: the dependency `{dep_name}` is a folder of the computer of the author", "{v}: a dependência `{dep_name}` é uma pasta do computador do autor"),
        ("the package index, version {range}", "o índice de pacotes, versão {range}"),
        ("the commit `{commit}` of `{name}` {version} does not exist in `{url}`", "o commit `{commit}` de `{name}` {version} não existe em `{url}`"),
        ("the package index gives this commit for this version", "o índice de pacotes dá este commit para esta versão"),
        ("tell the authors of `{name}`: the history of their repository may have been rewritten", "avise os autores de `{name}`: o histórico do repositório deles pode ter sido reescrito"),
        ("cannot read the files of `{name}` {version}", "não é possível ler os arquivos de `{name}` {version}"),
        ("the files of `{name}` {version} do not match the checksum of the package index", "os arquivos de `{name}` {version} não correspondem à soma de verificação do índice de pacotes"),
        ("nothing was installed, and nothing of the package ran", "nada foi instalado, e nada do pacote foi executado"),
        ("do not use this version; tell the maintainers of the package index", "não use esta versão; avise os mantenedores do índice de pacotes"),
        ("Updating the dependencies of `{name}`", "Atualizando as dependências de `{name}`"),
        ("{range} from the index, commit {short} ({how})", "{range} do índice, commit {short} ({how})"),
        ("the package index gives `{dep_name}` {wanted}, but its `rythme.toml` says `{found}` {version}", "o índice de pacotes dá `{dep_name}` {wanted}, mas o `rythme.toml` dele diz `{found}` {version}"),
        ("tell the maintainers of the package index", "avise os mantenedores do índice de pacotes"),
        ("`rythme update` takes the names of dependencies, not `{bad}`: `rythme update` (all of them) or `rythme update mathlib`", "`rythme update` recebe nomes de dependências, não `{bad}`: `rythme update` (todas) ou `rythme update mathlib`"),
        ("`{a}` is not a dependency of `{}`", "`{a}` não é uma dependência de `{}`"),
        ("did you mean `rythme update {best}`?", "você quis dizer `rythme update {best}`?"),
        ("`rythme add {a}` adds it from the package index", "`rythme add {a}` o adiciona a partir do índice de pacotes"),
        ("Everything was already up to date", "Tudo já estava atualizado"),
        ("Updated:", "Atualizado:"),
        ("{} {} (new)", "{} {} (novo)"),
        ("The index is the folder {url}, where Rythme writes nothing.", "O índice é a pasta {url}, onde o Rythme não escreve nada."),
        ("Create its file {file} with:", "Crie o arquivo {file} dele com:"),
        ("Add at the end of its file {file}:", "Adicione no final do arquivo {file} dele:"),
        ("the pattern \"{pattern}\" has an unknown directive `%{c}`", "o padrão \"{pattern}\" tem uma diretiva desconhecida `%{c}`"),
        ("the directives are %Y (year), %m (month), %d (day), %H (hour), %M (minute), %S (second), %y (year in 2 digits), %B and %b (month name), %A and %a (day name), %I and %p (12-hour clock), %j (day of the year), %z (offset) and %% (a %)", "as diretivas são %Y (ano), %m (mês), %d (dia), %H (hora), %M (minuto), %S (segundo), %y (ano com 2 dígitos), %B e %b (nome do mês), %A e %a (nome do dia), %I e %p (relógio de 12 horas), %j (dia do ano), %z (deslocamento) e %% (um %)"),
        (r#""{text}" does not follow the pattern "{pattern}""#, r#""{text}" não segue o padrão "{pattern}""#),
        ("the hour must go from 1 to 12 with AM or PM, not {}", "a hora deve ir de 1 a 12 com AM ou PM, não {}"),
        ("the day of the year must go from 1 to {len}, not {n}", "o dia do ano deve ir de 1 a {len}, não {n}"),
        ("`{c}` is not a Base64 character", "`{c}` não é um caractere Base64"),
        ("this Base64 text is cut short", "este texto em Base64 está cortado"),
        ("the decoded bytes are not a text (UTF-8)", "os bytes decodificados não são um texto (UTF-8)"),
        ("a `%` must be followed by two hexadecimal digits, like `%20`", "um `%` deve ser seguido de dois dígitos hexadecimais, como `%20`"),
        ("`{f}` would give {count} lists: too many (at most {MAX_COMBINED} elements in all)", "`{f}` daria {count} listas: demais (no máximo {MAX_COMBINED} elementos no total)"),
        ("the number of combinations grows very fast: try with a shorter list, or fewer elements in each one", "o número de combinações cresce muito rápido: tente com uma lista mais curta, ou menos elementos em cada uma"),
        ("`unzip` needs a list of lists, but its element {k} is {}", "`unzip` precisa de uma lista de listas, mas o seu elemento {k} é {}"),
        ("the function given to `unfold` must return `Some([value next])` or `None`, but it returned Some({})", "a função dada a `unfold` deve retornar `Some([valor próximo])` ou `None`, mas retornou Some({})"),
        ("`{f}` needs at least two numbers in each list", "`{f}` precisa de pelo menos dois números em cada lista"),
        ("`correlation` needs numbers that vary: one of the lists has all its numbers equal", "`correlation` precisa de números que variem: uma das listas tem todos os números iguais"),
        ("`{f}` cannot compare {} and {}", "`{f}` não pode comparar {} e {}"),
        ("the value and its bounds must be of the same kind: all numbers, or all texts...", "o valor e os seus limites devem ser do mesmo tipo: todos números, ou todos textos..."),
        ("`constrain`: the lower bound {} is above the upper bound {}", "`constrain`: o limite inferior {} está acima do limite superior {}"),
        ("`binomial` needs a number of 0 or more, not {n}", "`binomial` precisa de um número maior ou igual a 0, não {n}"),
        ("`expect` found `None`: there is no value", "`expect` encontrou `None`: não há valor"),
        ("`expect` found an error: {}", "`expect` encontrou um erro: {}"),
        ("`all_ok` needs a list of Results (Ok or Err), but its element {k} is {}", "`all_ok` precisa de uma lista de Results (Ok ou Err), mas o seu elemento {k} é {}"),
        ("to keep the values of a list of Options, use `filter_map(list fn(x) = x)`", "para manter os valores de uma lista de Options, use `filter_map(lista fn(x) = x)`"),
        ("`format` cannot use \"{spec}\": {why}", "`format` não pode usar \"{spec}\": {why}"),
        (r#"a spec is written [[fill]align][sign][#][0][width][,][.precision][type]: ">8" (8 wide, on the right), "^8" (centered), "08.2f" (2 decimals, zeros before), ",d" (thousands), ".1%" (a percentage), "x" (hexadecimal), "b" (binary), "e" (exponent)"#, r#"uma especificação se escreve [[preenchimento]alinhamento][sinal][#][0][largura][,][.precisão][tipo]: ">8" (largura 8, à direita), "^8" (centralizado), "08.2f" (2 casas decimais, zeros na frente), ",d" (milhares), ".1%" (uma porcentagem), "x" (hexadecimal), "b" (binário), "e" (expoente)"#),
        ("the width is at most {MAX_WIDTH}", "a largura é no máximo {MAX_WIDTH}"),
        ("the precision is at most {MAX_PRECISION}", "a precisão é no máximo {MAX_PRECISION}"),
        ("a number must follow the `.`", "um número deve vir depois do `.`"),
        ("`{c}` is not a type of format", "`{c}` não é um tipo de formato"),
        ("this is not a format spec", "isto não é uma especificação de formato"),
        ("`{kind}` cannot write {what}", "`{kind}` não pode escrever {what}"),
        ("a whole number", "um número inteiro"),
        ("a whole number has no decimals: write a type like `f` for them", "um número inteiro não tem casas decimais: escreva um tipo como `f` para tê-las"),
        ("`,` groups decimal digits only: use `_`", "`,` só agrupa dígitos decimais: use `_`"),
        ("a decimal number", "um número decimal"),
        ("signs, `#`, `0` and `,` are for numbers", "os sinais, `#`, `0` e `,` são para números"),
        ("`{f}`: the base must go from 2 to 36, not {b}", "`{f}`: a base deve ir de 2 a 36, não {b}"),
        ("\"{s}\" is not a whole number in base {radix}", "\"{s}\" não é um número inteiro na base {radix}"),
        ("`digits` needs a number of 0 or more, not {}", "`digits` precisa de um número maior ou igual a 0, não {}"),
        ("`{f}`: the text to look for is empty", "`{f}`: o texto a procurar está vazio"),
        ("`{f}` cannot replace an empty text", "`{f}` não pode substituir um texto vazio"),
        ("`edit_distance` compares texts of at most {MAX_DISTANCE_WORK} pairs of characters, not {} by {}", "`edit_distance` compara textos de no máximo {MAX_DISTANCE_WORK} pares de caracteres, não {} por {}"),
        ("to count a piece of text in a text, use `occurrences(text piece)`", "para contar um trecho de texto em um texto, use `occurrences(texto trecho)`"),
        ("to count the elements equal to a value, use `occurrences(list x)`", "para contar os elementos iguais a um valor, use `occurrences(lista x)`"),
        ("the value comes first, then the spec: `format(42 \"05\")`; to put values in a text, use braces", "o valor vem primeiro, depois a especificação: `format(42 \"05\")`; para colocar valores em um texto, use chaves"),
        ("return `Some(x)` to keep x, or `None` to leave the element out", "retorne `Some(x)` para manter x, ou `None` para deixar o elemento de fora"),
        ("return `Some([value next])` to go on, or `None` to stop", "retorne `Some([valor próximo])` para continuar, ou `None` para parar"),
        ("Pairs the elements of two lists (or more: one element of each list in every group): [[a1 b1] [a2 b2] ...]. It stops at the end of the shortest list.", "Emparelha os elementos de duas listas (ou mais: um elemento de cada lista em cada grupo): [[a1 b1] [a2 b2] ...]. Para no fim da lista mais curta."),
        (r#"Reads a date written as ISO 8601 ("2024-02-29", "2024-02-29T13:05:00", with `Z` or an offset like `+01:00` if needed): `Ok(date)`, or `Err(message)` if it is not a valid date. With a pattern like "%d/%m/%Y" (the directives of `format_date`), reads a date written that way."#, r#"Lê uma data escrita em ISO 8601 ("2024-02-29", "2024-02-29T13:05:00", com `Z` ou um deslocamento como `+01:00` se necessário): `Ok(date)`, ou `Err(message)` se não for uma data válida. Com um padrão como "%d/%m/%Y" (as diretivas de `format_date`), lê uma data escrita dessa forma."#),
        ("Writes a date as ISO 8601: \"2024-02-29\", with the time if the date has one, and `Z` or the offset if it has one. With a pattern, writes it the way `strftime` does: %Y year, %m month, %d day, %H hour, %M minute, %S second, %y year in two digits, %B and %b the month, %A and %a the day of the week (in English), %I and %p the 12-hour clock, %j the day of the year, %z the offset, %% a %.", "Escreve uma data em ISO 8601: \"2024-02-29\", com a hora se a data tiver uma, e `Z` ou o deslocamento se tiver um. Com um padrão, escreve-a como `strftime`: %Y o ano, %m o mês, %d o dia, %H a hora, %M o minuto, %S o segundo, %y o ano com dois dígitos, %B e %b o mês, %A e %a o dia da semana (em inglês), %I e %p o relógio de 12 horas, %j o dia do ano, %z o deslocamento, %% um %."),
        ("The text that shows a value the way the REPL and `debug` show it: a text between quotes, with its special characters written as escapes. `text` gives a text as it is.", "O texto que mostra um valor como o REPL e `debug` o mostram: um texto entre aspas, com os seus caracteres especiais escritos como sequências de escape. `text` dá um texto tal como é."),
        ("Shows values on the error output (stderr), separated by spaces, then goes to the next line: for messages that must not mix with the results of a program, which go to the standard output.", "Mostra valores na saída de erro (stderr), separados por espaços, e passa para a próxima linha: para mensagens que não devem se misturar com os resultados de um programa, que vão para a saída padrão."),
        ("The value kept between two bounds: `low` if it is below, `high` if it is above, itself otherwise. For numbers, texts... any values that can be compared.", "O valor mantido entre dois limites: `low` se estiver abaixo, `high` se estiver acima, ele mesmo caso contrário. Para números, textos... quaisquer valores comparáveis."),
        ("The whole quotient and the remainder of a division at once: `[a // b a % b]`.", "O quociente inteiro e o resto de uma divisão de uma só vez: `[a // b a % b]`."),
        ("The binomial coefficient \"n choose k\": the number of ways to choose k elements among n, exact even when it is very large.", "O coeficiente binomial \"n escolhe k\": o número de maneiras de escolher k elementos entre n, exato mesmo quando é muito grande."),
        ("The digits of a whole number (0 or more), the most significant first, in base 10 or in the base given (from 2 to 36).", "Os dígitos de um número inteiro (maior ou igual a 0), o mais significativo primeiro, na base 10 ou na base dada (de 2 a 36)."),
        ("Writes a whole number in a base from 2 to 36, with the digits 0 to 9 then the letters a to z.", "Escreve um número inteiro em uma base de 2 a 36, com os dígitos 0 a 9 e depois as letras a a z."),
        ("Reads a whole number written in a base from 2 to 36: `Ok(number)`, or `Err(message)` if the text is not a number in this base. `0x`, `0o` and `0b` may come before a number in base 16, 8 and 2.", "Lê um número inteiro escrito em uma base de 2 a 36: `Ok(number)`, ou `Err(message)` se o texto não for um número nessa base. `0x`, `0o` e `0b` podem vir antes de um número na base 16, 8 e 2."),
        ("Is the decimal number `nan` (\"not a number\")? It is never equal to anything, not even to itself.", "O número decimal é `nan` (\"não é um número\")? Ele nunca é igual a nada, nem a si mesmo."),
        ("Is the number finite: neither an infinity nor `nan`? Whole numbers always are.", "O número é finito: nem um infinito nem `nan`? Os números inteiros sempre são."),
        ("Adds `fill` (a space by default) on both sides of the text until it is `width` characters long: titles and cells of tables stay centered. A character left over goes to the right.", "Adiciona `fill` (um espaço por padrão) dos dois lados do texto até ele ter `width` caracteres: os títulos e as células das tabelas ficam centralizados. Um caractere que sobra vai para a direita."),
        (r##"Writes a value following a format spec, like Python's `format`: ".2f" for 2 decimals, ">8" for a width of 8, aligned on the right ("<" on the left, "^" centered), "08.2f" with zeros before, "," with the thousands separated, "%" as a percentage, "x", "o" and "b" in hexadecimal, octal and binary ("#" adds 0x, 0o, 0b), "e" with an exponent. To put values in a text, use braces. To lay out code: `rythme help fmt`."##, r##"Escreve um valor seguindo uma especificação de formato, como `format` em Python: ".2f" para 2 casas decimais, ">8" para uma largura de 8, alinhado à direita ("<" à esquerda, "^" centralizado), "08.2f" com zeros na frente, "," com os milhares separados, "%" como porcentagem, "x", "o" e "b" em hexadecimal, octal e binário ("#" adiciona 0x, 0o, 0b), "e" com um expoente. Para colocar valores em um texto, use chaves. Para arrumar o layout do código: `rythme help fmt`."##),
        ("Replaces the first occurrence of `old` by `new`, and only that one.", "Substitui a primeira ocorrência de `old` por `new`, e só essa."),
        ("How many times an element is in a list, or a piece of text in a text (pieces that do not overlap).", "Quantas vezes um elemento está em uma lista, ou um trecho de texto em um texto (trechos que não se sobrepõem)."),
        ("The position of the last occurrence of an element in a list, or of a piece of text in a text: `Some(position)`, or `None` if it is not there.", "A posição da última ocorrência de um elemento em uma lista, ou de um trecho de texto em um texto: `Some(position)`, ou `None` se não estiver lá."),
        ("The text without this start, if it starts with it; otherwise the text unchanged.", "O texto sem este começo, se começar por ele; caso contrário, o texto inalterado."),
        ("The text without this end, if it ends with it; otherwise the text unchanged.", "O texto sem este final, se terminar com ele; caso contrário, o texto inalterado."),
        ("The text with the first character of each word in uppercase (the rest is unchanged). Words are separated by spaces.", "O texto com o primeiro caractere de cada palavra em maiúscula (o resto não muda). As palavras são separadas por espaços."),
        ("Writes a name in snake_case: its words in lowercase, joined by `_`. Reads names written in any style: camelCase, PascalCase, kebab-case, with spaces...", "Escreve um nome em snake_case: as suas palavras em minúsculas, unidas por `_`. Lê nomes escritos em qualquer estilo: camelCase, PascalCase, kebab-case, com espaços..."),
        ("Writes a name in camelCase: its words glued together, each with an uppercase first letter but the first word.", "Escreve um nome em camelCase: as suas palavras juntas, cada uma com a primeira letra maiúscula, menos a primeira palavra."),
        ("Writes a name in kebab-case: its words in lowercase, joined by `-`, as in web addresses.", "Escreve um nome em kebab-case: as suas palavras em minúsculas, unidas por `-`, como nos endereços web."),
        ("The text with its uppercase letters in lowercase, and its lowercase letters in uppercase.", "O texto com as suas maiúsculas em minúsculas, e as suas minúsculas em maiúsculas."),
        ("Has the text letters, all of them in uppercase? (The other characters do not count.)", "O texto tem letras, todas maiúsculas? (Os outros caracteres não contam.)"),
        ("Has the text letters, all of them in lowercase? (The other characters do not count.)", "O texto tem letras, todas minúsculas? (Os outros caracteres não contam.)"),
        ("The bytes of a text in UTF-8, as whole numbers from 0 to 255: an accented letter takes two of them, an emoji four.", "Os bytes de um texto em UTF-8, como números inteiros de 0 a 255: uma letra acentuada ocupa dois, um emoji quatro."),
        ("Cuts a text in two at the first separator: `Some([before after])`, or `None` if the separator is not there. For lines like `key=value`.", "Corta um texto em dois no primeiro separador: `Some([antes depois])`, ou `None` se o separador não estiver lá. Para linhas como `chave=valor`."),
        ("Cuts the lines of a text between words so that none is longer than `width` characters (a longer word stays whole on its own line).", "Quebra as linhas de um texto entre as palavras para que nenhuma passe de `width` caracteres (uma palavra mais longa fica inteira na sua linha)."),
        ("The edit distance (Levenshtein) between two texts: the fewest characters to add, remove or replace to go from one to the other. For spelling checkers, and to find the closest word.", "A distância de edição (Levenshtein) entre dois textos: o mínimo de caracteres a adicionar, remover ou substituir para passar de um ao outro. Para corretores ortográficos e para encontrar a palavra mais próxima."),
        ("The position of the first element for which f is true: `Some(position)`, or `None` if there is none.", "A posição do primeiro elemento para o qual f é verdadeira: `Some(position)`, ou `None` se não houver nenhum."),
        ("The list with the element at position i replaced by f(element). A negative position counts from the end.", "A lista com o elemento na posição i substituído por f(elemento). Uma posição negativa conta a partir do fim."),
        ("The list or text turned by n places to the left (1 by default): the first elements go to the end. A negative n turns it to the right.", "A lista ou o texto girado n posições para a esquerda (1 por padrão): os primeiros elementos vão para o fim. Um n negativo gira para a direita."),
        ("The list with `x` between every two elements.", "A lista com `x` entre cada dois elementos."),
        ("The elements of two lists taken in turn, one from each; what is left of the longer list comes at the end.", "Os elementos de duas listas tomados alternadamente, um de cada; o que sobra da lista mais longa vai para o fim."),
        ("Counts how many times each value is in a list: a dict from each value to its count (like Python's `Counter`).", "Conta quantas vezes cada valor está em uma lista: um dicionário de cada valor para a sua contagem (como `Counter` em Python)."),
        ("The values that come most often, with their counts: a list of `[value count]` pairs, the most frequent first (on a tie, the one seen first). With n, only the first n.", "Os valores que aparecem com mais frequência, com as suas contagens: uma lista de pares `[valor contagem]`, o mais frequente primeiro (em caso de empate, o visto primeiro). Com n, só os n primeiros."),
        ("The list without the elements whose key (given by f) was already seen: the first element of each key stays.", "A lista sem os elementos cuja chave (dada por f) já foi vista: fica o primeiro elemento de cada chave."),
        ("The list sorted by the key that the function gives, from the largest key to the smallest; elements with the same key keep their order.", "A lista ordenada pela chave que a função dá, da maior chave para a menor; os elementos com a mesma chave mantêm a sua ordem."),
        ("Cuts a list into runs of neighbour elements that have the same key (given by f).", "Corta uma lista em sequências de elementos vizinhos que têm a mesma chave (dada por f)."),
        ("Cuts a list or a text in two at position i: `[before, from i on]`. A negative position counts from the end.", "Corta uma lista ou um texto em dois na posição i: `[antes, a partir de i]`. Uma posição negativa conta a partir do fim."),
        ("Every way to choose k elements of the list, each kept in the order of the list.", "Todas as maneiras de escolher k elementos da lista, cada uma na ordem da lista."),
        ("Every order of the elements of the list, or of k of them.", "Todas as ordens dos elementos da lista, ou de k deles."),
        ("Every way to take one element of each list: the cartesian product.", "Todas as maneiras de pegar um elemento de cada lista: o produto cartesiano."),
        ("The opposite of `zip`: a list of pairs (or of lists of the same length) becomes the list of the first elements, the list of the second ones...", "O contrário de `zip`: uma lista de pares (ou de listas do mesmo tamanho) se torna a lista dos primeiros elementos, a lista dos segundos..."),
        ("A list of n values: `start`, then f(start), then f of that... For sequences where each value comes from the one before.", "Uma lista de n valores: `start`, depois f(start), depois f desse... Para sequências em que cada valor vem do anterior."),
        ("Builds a list from a starting state: f receives the state and gives `Some([value, next state])` to add a value and go on, or `None` to stop.", "Constrói uma lista a partir de um estado inicial: f recebe o estado e dá `Some([valor, próximo estado])` para adicionar um valor e continuar, ou `None` para parar."),
        ("Applies f to each element and keeps the values of the `Some(...)` it gives, leaving out the `None`: filtering and transforming at once.", "Aplica f a cada elemento e mantém os valores dos `Some(...)` que ela dá, deixando de fora os `None`: filtrar e transformar ao mesmo tempo."),
        ("The value found by following a path of keys into records, dicts and lists nested in one another (names of fields, keys, positions): `Some(value)`, or `None` as soon as one is missing. For data read with `parse_json`.", "O valor encontrado seguindo um caminho de chaves por registros, dicionários e listas aninhados (nomes de campos, chaves, posições): `Some(valor)`, ou `None` assim que uma faltar. Para dados lidos com `parse_json`."),
        ("Merges two records or two dicts; for a key in both, f receives the two values and gives the one kept.", "Mescla dois registros ou dois dicionários; para uma chave presente nos dois, f recebe os dois valores e dá o que é mantido."),
        ("A dict where the values of a record or a dict have become the keys, and the keys the values. When a value comes several times, the last key wins.", "Um dicionário em que os valores de um registro ou de um dicionário se tornaram as chaves, e as chaves os valores. Quando um valor aparece várias vezes, a última chave vence."),
        ("The record or dict with only the keys given (in a list or a set); a key that is missing is ignored.", "O registro ou o dicionário só com as chaves dadas (em uma lista ou um conjunto); uma chave ausente é ignorada."),
        ("The record or dict without the keys given (in a list or a set).", "O registro ou o dicionário sem as chaves dadas (em uma lista ou um conjunto)."),
        ("The record or dict with each key replaced by f(key); for a record, f must give a text.", "O registro ou o dicionário com cada chave substituída por f(chave); para um registro, f deve dar um texto."),
        ("The record or dict where the value of `key` is replaced by f(value); when the key is missing, it is added with `default`. Handy to count: `update(counts word 1 fn(n) = n + 1)`.", "O registro ou o dicionário em que o valor de `key` é substituído por f(valor); quando a chave falta, ela é adicionada com `default`. Prático para contar: `update(contagens palavra 1 fn(n) = n + 1)`."),
        ("The elements that are in exactly one of the two sets.", "Os elementos que estão em exatamente um dos dois conjuntos."),
        ("Have the two sets no element in common?", "Os dois conjuntos não têm nenhum elemento em comum?"),
        ("The value inside `Some(x)` or `Ok(x)`; otherwise what f gives: f receives nothing for `None`, and the error for `Err(e)`. The default is computed only when it is needed.", "O valor dentro de `Some(x)` ou `Ok(x)`; caso contrário, o que f dá: f não recebe nada para `None`, e o erro para `Err(e)`. O valor padrão só é calculado quando é necessário."),
        ("The value inside `Some(x)` or `Ok(x)`, like `unwrap`; otherwise stops the program with your message, which says what was expected.", "O valor dentro de `Some(x)` ou `Ok(x)`, como `unwrap`; caso contrário, para o programa com a sua mensagem, que diz o que era esperado."),
        ("Makes one Result of a list of Results: `Ok(list of the values)` if they are all `Ok`, or else the first `Err`. When reading many values where one mistake must stop everything.", "Faz um único Result de uma lista de Results: `Ok(lista dos valores)` se todos forem `Ok`, ou senão o primeiro `Err`. Para ler muitos valores quando um único erro deve parar tudo."),
        ("The date n months later (earlier if n is negative). A day that the new month does not have becomes its last day: 31 January plus one month is the end of February.", "A data n meses depois (antes se n for negativo). Um dia que o novo mês não tem se torna o seu último dia: 31 de janeiro mais um mês é o fim de fevereiro."),
        ("The number of the day in its year, from 1 (1 January) to 365, or 366 in a leap year.", "O número do dia no seu ano, de 1 (1º de janeiro) a 365, ou 366 em um ano bissexto."),
        ("n decimal numbers evenly spaced from `start` to `end`, both included: to draw a function with `plot`, or to try values.", "n números decimais igualmente espaçados de `start` a `end`, ambos incluídos: para desenhar uma função com `plot`, ou testar valores."),
        ("The correlation (Pearson) of two lists of numbers of the same length: from -1 (they vary in opposite ways) to 1 (they vary together); about 0 when they are not linearly related.", "A correlação (de Pearson) de duas listas de números do mesmo tamanho: de -1 (variam em sentidos opostos) a 1 (variam juntas); perto de 0 quando não têm relação linear."),
        ("The covariance of two lists of numbers of the same length, divided by their length like `variance`.", "A covariância de duas listas de números do mesmo tamanho, dividida pelo seu tamanho como `variance`."),
        ("Encodes a text in Base64 (its UTF-8 bytes), as in emails, web pages and the headers of HTTP requests.", "Codifica um texto em Base64 (os seus bytes UTF-8), como em e-mails, páginas web e cabeçalhos de requisições HTTP."),
        ("Decodes a Base64 text: `Ok(text)`, or `Err(message)` if it is not valid Base64, or not a text once decoded.", "Decodifica um texto em Base64: `Ok(text)`, ou `Err(message)` se não for Base64 válido, ou não for um texto depois de decodificado."),
        ("Encodes a text to put it in a web address: every character but the letters, the digits and `-_.~` becomes `%` and two hexadecimal digits (a space is `%20`).", "Codifica um texto para colocá-lo em um endereço web: cada caractere, exceto as letras, os dígitos e `-_.~`, se torna `%` e dois dígitos hexadecimais (um espaço é `%20`)."),
        ("Decodes a text of a web address (`%20`...): `Ok(text)`, or `Err(message)` if a `%` is not followed by two hexadecimal digits.", "Decodifica um texto de um endereço web (`%20`...): `Ok(text)`, ou `Err(message)` se um `%` não for seguido de dois dígitos hexadecimais."),
        ("Cube root: the number whose cube is x, for negative numbers too.", "Raiz cúbica: o número cujo cubo é x, também para números negativos."),
        ("The length of the hypotenuse, or the distance from (0, 0) to the point (x, y): `sqrt(x * x + y * y)`, without overflow for very large numbers.", "O comprimento da hipotenusa, ou a distância de (0, 0) ao ponto (x, y): `sqrt(x * x + y * y)`, sem estouro para números muito grandes."),
        ("Hyperbolic sine.", "Seno hiperbólico."),
        ("Hyperbolic cosine.", "Cosseno hiperbólico."),
        ("Inverse hyperbolic sine: the number whose `sinh` is x.", "Seno hiperbólico inverso: o número cujo `sinh` é x."),
        ("Inverse hyperbolic cosine: the number (0 or more) whose `cosh` is x, for x of 1 or more.", "Cosseno hiperbólico inverso: o número (maior ou igual a 0) cujo `cosh` é x, para x maior ou igual a 1."),
        ("Inverse hyperbolic tangent: the number whose `tanh` is x, for x between -1 and 1 (both excluded).", "Tangente hiperbólica inversa: o número cuja `tanh` é x, para x entre -1 e 1 (ambos excluídos)."),
        ("The last element for which f is true: `Some(element)`, or `None` if there is none.", "O último elemento para o qual f é verdadeira: `Some(element)`, ou `None` se não houver nenhum."),
        ("The position of the last element for which f is true: `Some(position)`, or `None` if there is none.", "A posição do último elemento para o qual f é verdadeira: `Some(position)`, ou `None` se não houver nenhum."),
        ("Waits `seconds` seconds (0.5 for half a second), then the program goes on: between two requests to a web service, or to show something step by step.", "Espera `seconds` segundos (0.5 para meio segundo), e então o programa continua: entre duas requisições a um serviço web, ou para mostrar algo passo a passo."),
        ("A new random identifier (UUID version 4): a text of 36 characters, to name the records of a database or files. Its numbers come from `random` (`random_seed` makes them repeatable): it is not for secrets.", "Um novo identificador aleatório (UUID versão 4): um texto de 36 caracteres, para nomear os registros de um banco de dados ou arquivos. Os seus números vêm de `random` (`random_seed` os torna repetíveis): não serve para segredos."),
        ("The SHA-256 digest of a text (of its UTF-8 bytes), in 64 hexadecimal digits: to check that a text or a file did not change. Not for passwords, which need a slow hash.", "O resumo SHA-256 de um texto (dos seus bytes UTF-8), em 64 dígitos hexadecimais: para verificar que um texto ou um arquivo não mudou. Não serve para senhas, que precisam de um hash lento."),
        ("Cuts a web address into its parts: `Ok({scheme user password host port path query fragment})`, or `Err(message)` if it is not a web address. The parts are texts as written, still encoded (empty when absent: `url_decode` decodes them, `parse_query` reads the query), except `port`, an `Option`; the scheme and the host are in lower case.", "Divide um endereço web em suas partes: `Ok({scheme user password host port path query fragment})`, ou `Err(message)` se não for um endereço web. As partes são textos tal como foram escritos, ainda codificados (vazios quando ausentes: `url_decode` os decodifica, `parse_query` lê a consulta), exceto `port`, uma `Option`; o esquema e o host ficam em minúsculas."),
        ("Reads the query of a web address (what follows the `?`, like `q=caf%C3%A9&page=2`) into a dict of texts, decoded (`+` is a space). A name given several times keeps its last value. Never fails: what cannot be decoded stays as it is.", "Lê a consulta de um endereço web (o que vem depois do `?`, como `q=caf%C3%A9&page=2`) como um dicionário de textos, decodificados (`+` é um espaço). Um nome dado várias vezes fica com o seu último valor. Nunca falha: o que não pode ser decodificado fica como está."),
        ("Writes a record or a dict as the query of a web address: `name=value` joined by `&`, encoded like `url_encode`. A value that is not a text is shown as `print` shows it; a list gives the name once for each element.", "Escreve um registro ou um dicionário como a consulta de um endereço web: `name=value` unidos por `&`, codificados como em `url_encode`. Um valor que não é um texto é mostrado como `print` o mostra; uma lista dá o nome uma vez para cada elemento."),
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
  filter_map(xs f)   chunk_by(xs f)   unique_by(xs f)"#, r#"Mais funções sobre listas
  find_index([3 8 5] is_even)          # Some(1)
  sort_by_desc(["a" "ccc" "bb"] len)    # ["ccc" "bb" "a"]
  tally(["a" "b" "a"])                  # dict("a" => 2 "b" => 1)
  most_common(palavras 3)                # as 3 mais frequentes, com as suas contagens
  split_at([1 2 3] 1)                  # [[1] [2 3]]
  rotate_by([1 2 3] 1)                 # [2 3 1]
  combinations([1 2 3] 2)              # [[1 2] [1 3] [2 3]]
  iterate(1 5 fn(x) = x * 2)            # [1 2 4 8 16]
  permutations(xs)   cartesian_product(xs ys)   unzip(pares)   zip(xs ys zs)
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
  edit_distance("kitten" "sitting")        # 3"##, r##"Mais funções sobre textos
  format(3.14159 ".2f")         # "3.14"  (as especificações de formato de Python: ">8", ",d", ".1%", "#x"...)
  center("hi" 6 "*")           # "**hi**"
  replace_first("a-b-c" "-" "+")          # "a+b-c"
  occurrences("banana" "an")    # 2
  remove_prefix("Sr. Silva" "Sr. ")        # "Silva"  (e remove_suffix)
  split_once("chave=valor" "=") # Some(["chave" "valor"])
  snake_case("helloWorld")       # "hello_world"  (e camel_case, kebab_case)
  capitalize_words("ada lovelace")          # "Ada Lovelace"
  word_wrap(texto 40)           # linhas de no máximo 40 caracteres
  to_base(255 16)   from_base("ff" 16)    # "ff" e Ok(255)
  edit_distance("casa" "caso")             # 1"##),
        (r#"More functions on records and dicts
  dig(data ["user" "langs" 0])           # Some(...), or None: deep inside
  select_keys(person ["name" "age"])      # only these keys (reject_keys: without them)
  merge_with(a b fn(x y) = x + y)        # f decides for a key in both
  update(counts "apples" 1 fn(n) = n + 1)  # +1, or 1 when missing
  invert({a: 1 b: 2})                      # dict(1 => "a" 2 => "b")
  map_keys(r upper)   symmetric_difference(s t)   is_disjoint(s t)"#, r#"Mais funções sobre registros e dicionários
  dig(dados ["user" "langs" 0])          # Some(...), ou None: lá no fundo
  select_keys(pessoa ["nome" "idade"])    # só essas chaves (reject_keys: sem elas)
  merge_with(a b fn(x y) = x + y)        # f decide para uma chave presente nos dois
  update(contagens "macas" 1 fn(n) = n + 1)  # +1, ou 1 quando falta
  invert({a: 1 b: 2})                      # dict(1 => "a" 2 => "b")
  map_keys(r upper)   symmetric_difference(s t)   is_disjoint(s t)"#),
        (r#"More helpers
  unwrap_or_else(x, fn(e) = ...)   # the default, computed only when it is needed
  expect(x "a config file")       # like unwrap, with your message if it fails
  all_ok(map(texts parse_int))    # Ok([...]), or the first Err
  filter_map(xs f)                # the values of the Some(...) that f gives"#, r#"Mais ferramentas
  unwrap_or_else(x, fn(e) = ...)   # o valor padrão, calculado só quando é necessário
  expect(x "um arquivo de configuração")  # como unwrap, com a sua mensagem se falhar
  all_ok(map(textos parse_int))   # Ok([...]), ou o primeiro Err
  filter_map(xs f)                # os valores dos Some(...) que f dá"#),
        (r#"More on dates
  add_months(date 1)                       # 31 January + 1 month: the end of February
  day_of_year(date)                         # from 1 to 366
  format_date(date "%d/%m/%Y %H:%M")       # with a pattern: %Y %m %d %H %M %S %B %A...
  parse_date("29/02/2024" "%d/%m/%Y")      # Ok({year: 2024 month: 2 day: 29})"#, r#"Mais sobre datas
  add_months(data 1)                       # 31 de janeiro + 1 mês: o fim de fevereiro
  day_of_year(data)                         # de 1 a 366
  format_date(data "%d/%m/%Y %H:%M")       # com um padrão: %Y %m %d %H %M %S %B %A...
  parse_date("29/02/2024" "%d/%m/%Y")      # Ok({year: 2024 month: 2 day: 29})"#),
        // src/cli.rs
        ("run a program; the words after the file are its arguments", "executar um programa; as palavras depois do arquivo são os seus argumentos"),
        ("find problems without running the program", "encontrar os problemas sem executar o programa"),
        ("run the tests of a file or of a folder", "executar os testes de um arquivo ou de uma pasta"),
        ("give the code its official layout", "dar ao código a sua formatação oficial"),
        ("write the documentation of a file from its ## comments", "escrever a documentação de um arquivo a partir dos seus comentários ##"),
        ("apply the safe fixes of the problems that `rythme check` finds", "aplicar as correções seguras dos problemas que `rythme check` encontra"),
        ("show a calculation step by step", "mostrar um cálculo passo a passo"),
        ("pause a program where you want and look at its values", "pausar um programa onde você quiser e olhar os seus valores"),
        ("the debugger for editors (Debug Adapter Protocol)", "o depurador para os editores (Debug Adapter Protocol)"),
        ("exercises checked automatically", "exercícios verificados automaticamente"),
        ("create a project (rythme.toml, src/, tests/)", "criar um projeto (rythme.toml, src/, tests/)"),
        ("guided tour of the language, step by step", "visita guiada pela linguagem, passo a passo"),
        ("help on a topic, a function or an error code", "ajuda sobre um tópico, uma função ou um código de erro"),
        ("explain an error or warning code, like E003", "explicar um código de erro ou de aviso, como E003"),
        ("run a piece of code given on the command line", "executar um trecho de código dado na linha de comando"),
        ("interactive mode: try code line by line (also `rythme` alone)", "modo interativo: experimentar código linha por linha (também `rythme` sozinho)"),
        ("language server, for editors (VS Code, Neovim...)", "servidor de linguagem, para os editores (VS Code, Neovim...)"),
        ("server for AI assistants (Model Context Protocol)", "servidor para assistentes de IA (Model Context Protocol)"),
        ("the version of Rythme", "a versão do Rythme"),
        ("completion of the commands in a shell", "completação dos comandos em um shell"),
        ("the manual page of the command, to install with `man`", "a página de manual do comando, para instalar com `man`"),
        ("how to install the latest version of Rythme", "como instalar a versão mais recente do Rythme"),
        (r#"  --seed N        the same draws of random and shuffle on every run
  --watch         run the program again whenever one of its files changes
  --sandbox       no files, folders, environment variables, network
                  nor other programs
  --format json   the output and the errors as JSON, for tools
  FILE may be `-`: the program is read from the standard input.
  At the root of a project, `rythme run` runs its program."#, r#"  --seed N        os mesmos sorteios de random e shuffle a cada execução
  --watch         rodar o programa de novo quando um dos seus arquivos muda
  --sandbox       sem arquivos, pastas, variáveis de ambiente, rede
                  nem outros programas
  --format json   a saída e os erros em JSON, para as ferramentas
  ARQUIVO pode ser `-`: o programa é lido da entrada padrão.
  Na raiz de um projeto, `rythme run` executa o seu programa."#),
        (r#"  --format json   the problems as JSON, for tools and AI assistants
  A folder checks every .ry file inside it; at the root of a project,
  `rythme check` checks the files of the project.
  Exit code: 0 without errors (warnings allowed), 1 with errors."#, r#"  --format json   os problemas em JSON, para as ferramentas e os assistentes de IA
  Uma pasta verifica cada arquivo .ry dentro dela; na raiz de um projeto,
  `rythme check` verifica os arquivos do projeto.
  Código de saída: 0 sem erros (avisos permitidos), 1 com erros."#),
        (r#"  --filter NAME   only the tests whose name contains NAME
  --seed N        the same draws of random on every run
  --watch         run the tests again whenever a file changes
  --sandbox       no files, folders, environment variables, network
                  nor other programs
  --format json   the results as JSON
  Exit code: 0 when every test passes, 1 otherwise."#, r#"  --filter NOME   só os testes cujo nome contém NOME
  --seed N        os mesmos sorteios de random a cada execução
  --watch         executar os testes de novo sempre que um arquivo mudar
  --sandbox       sem arquivos, pastas, variáveis de ambiente, rede
                  nem outros programas
  --format json   os resultados em JSON
  Código de saída: 0 quando todos os testes passam, 1 caso contrário."#),
        (r#"  --check         only check, for continuous integration: exit code 1 when a
                  file must be formatted
  A folder formats all its .ry files; `-` reads the code from the standard
  input and writes it formatted."#, r#"  --check         só verificar, para a integração contínua: código de saída 1
                  quando um arquivo precisa ser formatado
  Uma pasta formata todos os seus arquivos .ry; `-` lê o código da entrada
  padrão e o escreve formatado."#),
        (r#"  --dry-run       only show the changes, as a diff
  --all           also apply the fixes that are only likely
  --format json   the fixes as JSON
  Exit code: 0 when no error is left, 1 otherwise (with --dry-run: 1 when
  something would change)."#, r#"  --dry-run       só mostrar as mudanças, como um diff
  --all           aplicar também as correções apenas prováveis
  --format json   as correções em JSON
  Código de saída: 0 quando não resta nenhum erro, 1 caso contrário (com
  --dry-run: 1 quando algo mudaria)."#),
        (r#"  --max N         show at most N steps
  --width N       cut the lines at N characters (20 at least)
  Without an expression, the steps of the whole file, line after line."#, r#"  --max N         mostrar no máximo N passos
  --width N       cortar as linhas em N caracteres (no mínimo 20)
  Sem expressão, os passos do arquivo inteiro, linha por linha."#),
        (r#"  In the debugger, `help` lists its commands: break, run, next, step,
  finish, where, print, locals, quit."#, r#"  No depurador, `help` lista os seus comandos: break, run, next, step,
  finish, where, print, locals, quit."#),
        ("  Your editor starts it: the VS Code extension does, for the debugger type `rythme`.", "  O seu editor o inicia: a extensão do VS Code faz isso, para o tipo de depurador `rythme`."),
        (r#"  list            the exercises, from the easiest
  start NAME      write the file of an exercise, to complete
  check FILE.ry   run its tests and give hints"#, r#"  list            os exercícios, do mais fácil ao mais difícil
  start NOME      escrever o arquivo de um exercício, para completar
  check ARQUIVO   executar os seus testes e dar dicas"#),
        (r#"  `rythme help` shows what a newcomer needs, `rythme help --all` every command
  and topic, `rythme help essentials` the functions most programs need,
  `rythme help builtins` every function, `rythme help llms` the whole language
  in one text (for AI assistants)."#, r#"  `rythme help` mostra o que é preciso para começar, `rythme help --all` cada
  comando e cada tema, `rythme help essentials` as funções de que a maioria dos
  programas precisa, `rythme help builtins` cada função, `rythme help llms` a
  linguagem inteira em um texto (para assistentes de IA)."#),
        ("  Without a code, the list of the codes; --format json gives them all.", "  Sem código, a lista dos códigos; --format json dá todos eles."),
        ("  The value of the last expression is shown, unless it is ().", "  O valor da última expressão é mostrado, a menos que seja ()."),
        ("  `:help` lists the commands of the interactive mode.", "  `:help` lista os comandos do modo interativo."),
        ("  --verbose       also the system, the languages, the functions and the formats", "  --verbose       também o sistema, os idiomas, as funções e os formatos"),
        ("Then open a new shell.", "Depois abra um novo shell."),
        (r#"  rythme man > rythme.1 && man ./rythme.1
  To install it: put rythme.1 in a folder of the manual pages, like
  ~/.local/share/man/man1."#, r#"  rythme man > rythme.1 && man ./rythme.1
  Para instalá-la: coloque rythme.1 em uma pasta das páginas de manual,
  como ~/.local/share/man/man1."#),
        (r#"
Options of every command: --lang CODE ({codes}), --no-color
"#, r#"
Opções de todos os comandos: --lang CÓDIGO ({codes}), --no-color
"#),
        (r#"See also `rythme help {topic}`.
"#, r#"Veja também `rythme help {topic}`.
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
Ferramentas
  rythme CMD --help         as opções de um comando, como rythme test --help
  rythme run -              executar o programa lido da entrada padrão
  rythme check PASTA        verificar cada arquivo .ry de uma pasta
  rythme build ARQUIVO.ry   um programa para distribuir, que roda sem Rythme
  rythme completions SHELL  completação dos comandos: bash, zsh, fish, powershell
  rythme man                a página de manual do comando (rythme man > rythme.1)
  rythme version --verbose  a versão, com o sistema e o que o Rythme contém
  rythme upgrade            como instalar a versão mais recente
"#),
        ("unknown option `{bad}` for `rythme version`: the option is --verbose", "opção desconhecida `{bad}` para `rythme version`: a opção é --verbose"),
        ("`rythme upgrade` takes no argument, not `{bad}`", "`rythme upgrade` não recebe argumento, não `{bad}`"),
        (r#"This is rythme {v} ({exe}).
To install the latest version, type:
  {how}
The versions and what changed: https://github.com/maxlestage/Rythme/blob/master/CHANGELOG.md
Within 5.x, a program that runs keeps running, with the same output.
"#, r#"Este é o rythme {v} ({exe}).
Para instalar a versão mais recente, digite:
  {how}
As versões e o que mudou: https://github.com/maxlestage/Rythme/blob/master/CHANGELOG.md
Nas versões 5.x, um programa que funciona continua funcionando, com a mesma saída.
"#),
        ("unknown shell `{s}`.", "shell desconhecido `{s}`."),
        ("which shell?", "qual shell?"),
        (r#"{what} Write one of bash, zsh, fish, powershell, like `rythme completions bash`
see `rythme completions --help`"#, r#"{what} Escreva um de bash, zsh, fish, powershell, como `rythme completions bash`
veja `rythme completions --help`"#),
        ("`rythme man` takes no argument, not `{bad}`", "`rythme man` não recebe argumento, não `{bad}`"),
        ("Name", "Nome"),
        ("rythme - a small programming language with help everywhere", "rythme - uma pequena linguagem de programação, com ajuda em todo lugar"),
        ("Synopsis", "Sinopse"),
        ("Description", "Descrição"),
        ("Rythme runs, checks, tests and formats programs written in Rythme. Without a command, `rythme` starts the interactive mode; `rythme file.ry` runs a program. Every message has a code explained by `rythme explain CODE`, and `rythme help` shows help on the language and its functions.", "O Rythme executa, verifica, testa e formata programas escritos em Rythme. Sem comando, `rythme` inicia o modo interativo; `rythme arquivo.ry` executa um programa. Cada mensagem tem um código explicado por `rythme explain CÓDIGO`, e `rythme help` mostra ajuda sobre a linguagem e as suas funções."),
        ("Commands", "Comandos"),
        ("Options", "Opções"),
        ("the language of the messages: {codes}", "o idioma das mensagens: {codes}"),
        ("messages without colors", "mensagens sem cores"),
        ("the help; after a command, its options", "a ajuda; depois de um comando, as suas opções"),
        ("Environment", "Ambiente"),
        ("the language of the messages, before LC_ALL, LC_MESSAGES and LANG", "o idioma das mensagens, antes de LC_ALL, LC_MESSAGES e LANG"),
        ("when set, messages without colors", "quando definida, mensagens sem cores"),
        ("Exit status", "Código de saída"),
        ("0 when everything went well; 1 after an error in the program, a failed test or a problem found; 2 for a command written wrongly. A program may choose its own code with exit(code).", "0 quando tudo correu bem; 1 depois de um erro no programa, um teste que falhou ou um problema encontrado; 2 para um comando escrito errado. Um programa pode escolher o seu próprio código com exit(código)."),
        ("See also", "Veja também"),
        ("no .ry file in `{a}`", "nenhum arquivo .ry em `{a}`"),
        ("the standard input cannot be read: {e}", "não é possível ler a entrada padrão: {e}"),
        ("  `rythme run -- ARGS...` gives arguments to this program.", "  `rythme run -- ARGS...` passa argumentos a este programa."),
        (
            r#"  Only the Rythme files (`use`) are inside. The files that the program reads
  (read_file...) are not: give them with it. They are looked for in the current
  folder, the one where the program is started."#,
            r#"  Só os arquivos do Rythme (`use`) ficam dentro dele. Os arquivos que o
  programa lê (read_file...) não ficam: entregue-os junto. Eles são procurados
  na pasta atual, aquela em que o programa é iniciado."#,
        ),
        // src/cli.rs: the commands of the package index
        ("take the newest versions that the ranges of rythme.toml allow", "usar as versões mais recentes que os intervalos de rythme.toml permitem"),
        (r#"  Without names, every dependency. rythme.toml does not change;
  rythme.lock gets the new versions."#, r#"  Sem nomes, todas as dependências. rythme.toml não muda;
  rythme.lock recebe as novas versões."#),
        (r#"the argument `{shown}` is not valid UTF-8: Rythme reads only names and words written in UTF-8; rename the file, or give the program its input another way"#, r#"o argumento `{shown}` não é UTF-8 válido: Rythme só lê nomes e palavras escritos em UTF-8; renomeie o ficheiro, ou dê a entrada ao programa de outra forma"#),
        // REBOL: its names, read, the help of its habits, rythme help rebol
        ("a word given as a value is a symbol, written with `:` before it: `:{word}` (REBOL writes `'{word}`); a text is written with double quotes: \"{word}\"", r#"uma palavra dada como valor é um símbolo, escrito com `:` na frente: `:{word}` (o REBOL escreve `'{word}`); um texto é escrito entre aspas duplas: "{word}""#),
        ("a file is named by a text: `read(\"notes.txt\")` (REBOL writes `%notes.txt`); `%` gives the remainder of a division: `7 % 3`", r#"um arquivo é nomeado por um texto: `read("notas.txt")` (o REBOL escreve `%notas.txt`); `%` dá o resto de uma divisão: `7 % 3`"#),
        ("to give `{name}` a value, write `{name} = ...`: `{name}: value` is how REBOL writes it, but in Rythme a `:` after a name starts its type, as in `total: Int = 10`", r#"para dar um valor a `{name}`, escreva `{name} = ...`: `{name}: valor` é como o REBOL escreve, mas em Rythme um `:` depois de um nome começa o seu tipo, como em `total: Int = 10`"#),
        ("`either condition [a] [b]` is written `if condition then a else b`", r#"`either condição [a] [b]` se escreve `if condição then a else b`"#),
        ("functions are written `fn name(x) = x * 2`, without parameters `fn hello() = print(\"hi\")`, and anonymous ones `fn(x) = x * 2`", r#"as funções se escrevem `fn nome(x) = x * 2`, sem parâmetros `fn oi() = print("oi")`, e as anônimas `fn(x) = x * 2`"#),
        ("errors are values in Rythme: an operation that may fail gives `Ok(value)` or `Err(message)`; `unwrap_or(result default)` keeps a default", r#"os erros são valores em Rythme: uma operação que pode falhar dá `Ok(valor)` ou `Err(mensagem)`; `unwrap_or(resultado padrao)` guarda um valor padrão"#),
        ("there is no `make`: write a record directly, like `{{name: \"Ada\" age: 36}}`, or a changed copy, `{{..person age: 37}}`", r#"não existe `make`: escreva diretamente um registro, como `{{nome: "Ada" idade: 36}}`, ou uma cópia alterada, `{{..pessoa idade: 37}}`"#),
        ("write `get(list i)`: an Option, with positions counted from 0 (`get(xs 1)` is the second element); `xs[1]` stops the program if it is missing", r#"escreva `get(lista i)`: uma Option, com as posições contadas a partir de 0 (`get(xs 1)` é o segundo elemento); `xs[1]` para o programa se ele faltar"#),
        ("`rythme help builtins` lists every built-in function, and `help(f)` explains one", r#"`rythme help builtins` lista todas as funções embutidas, e `help(f)` explica uma"#),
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
            r#"VINDO DO REBOL

O REBOL mostrou que uma linguagem pode ser pequena e fazer muito: poucas
palavras que dizem o que fazem, uma só palavra para ler um arquivo ou uma
página web, valores que podem ser mostrados e lidos de novo. Rythme mantém
esse espírito, com valores que nunca mudam e erros que são valores:

  page = read("https://example.com")                  # read http://example.com
  unwrap(write_file("copy.html" unwrap_or(page "")))  # write %copy.html page
  name = input("Seu nome? ")                          # name: ask "Seu nome? "
  print(join(["Olá, " name "!"]))                     # print rejoin ["Olá, " name "!"]
  [1 2 3] |> debug |> sum |> print                    # probe mostra [1 2 3], depois 6

Igual ao REBOL
  palavras claras               print debug input read write_file now random
  perguntas                     is_empty file_exists is_some is_none
                                is_even is_odd (uma pergunta dá true ou false)
  símbolos                      :ok, como 'ok no REBOL (uma palavra como valor)
  blocos sem vírgulas           [1 2 3], f(a b), print(a b), {nome: "Ada" idade: 36};
                                first, last, reverse, sort, unique (first e
                                last dão uma Option)
  a ajuda                       help(map), rythme help map; rythme help
                                builtins lista todas as funções, como what

Os nomes do REBOL do Rythme 1, removidos no Rythme 2.0 (rythme fix escreve os novos)
  probe → debug, ask → input, form → text, mold → inspect, rejoin → join,
  length? → len, uppercase → upper, lowercase → lower, foreach → each,
  map_each → map, remove_each → reject, found? → is_some, none? → is_none,
  write → write_file, exists? → file_exists, info? → file_info,
  delete → delete_file, make_dir → create_folder, enbase → base64_encode,
  debase → base64_decode, dehex → url_decode, wait → sleep, quit → exit.
  read dá o texto de um arquivo, ou de um endereço web.

O que se escreve de outro jeito
  x: 10                         x = 10 (x: Int = 10 dá também o seu tipo)
  %notes.txt                    "notes.txt": um arquivo é nomeado por um texto
  'ok                           :ok
  func [x] [x * 2]              fn(x) = x * 2, ou fn double(x) = x * 2
  does [print "oi"]             fn oi() = print("oi")
  either c [a] [b], if c [a]    if c then a else b, if c then a
  loop 3 [...], repeat i 3 [...]
                                for i in 1..3 do ... end
  foreach x xs [...]            for x in xs do ... end, ou each(xs f)
  f a b                         f(a b)
  ; um comentário               # um comentário
  obj/campo, make object! [...] obj.campo, e os registros
                                {nome: "Ada" idade: 36}
  append xs 4                   push(xs 4): uma lista nova, xs não muda
  pick xs 2                     get(xs 1): uma Option, posições a partir de 0
  attempt [...], try            Ok(x) ou Err(mensagem), e ? para repassar
  switch, case                  match valor ... end, um caso por linha
  parse                         split, find_all, captures: expressões
                                regulares (rythme help regex)

Os operadores seguem as regras da matemática, não a ordem da linha:
1 + 2 * 3 vale 7 (o REBOL dá 9). Escreva (1 + 2) * 3 para ter 9."#,
        ),
        ("Reads a whole text from a file or from a web address (http:// or https://), as REBOL does: `Ok(text)`, or `Err(message)`. The same as `read_file` for a file and `http_get` for a web address; `write_file` writes it back.", "Lê um texto inteiro de um arquivo ou de um endereço web (http:// ou https://), como o REBOL: `Ok(texto)`, ou `Err(mensagem)`. O mesmo que `read_file` para um arquivo e `http_get` para um endereço web; `write_file` o escreve de volta."),
        // src/tools.rs, src/project.rs, src/cli.rs: rythme install facile
        ("download the dependencies of the project; rythme install facile installs Facile, the web framework", "baixar as dependências do projeto; rythme install facile instala o Facile, o framework web"),
        (r#"`rythme install` installs the dependencies of `rythme.toml`, or Facile with `rythme install facile` (not `{a}`)
see `rythme help projects`"#, r#"`rythme install` instala as dependências de `rythme.toml`, ou o Facile com `rythme install facile` (não `{a}`)
veja `rythme help projects`"#),
        ("`{name}` needs a value", "`{name}` precisa de um valor"),
        ("unknown option `{other}`: `rythme install facile [--version v0.2.0] [--dir FOLDER]`", "opção desconhecida `{other}`: `rythme install facile [--version v0.2.0] [--dir PASTA]`"),
        ("Facile has no ready-to-use program for this system ({os} {arch}): it runs on Linux and macOS, and on Windows in WSL", "O Facile não tem um programa pronto para este sistema ({os} {arch}): funciona no Linux e no macOS, e no Windows dentro do WSL"),
        ("Downloading {asset} ({version})...", "Baixando {asset} ({version})..."),
        ("could not download {from}: {e}", "não foi possível baixar {from}: {e}"),
        ("{asset} is not listed in SHA256SUMS", "{asset} não está em SHA256SUMS"),
        ("the SHA-256 checksum of {asset} is wrong (expected {expected}, got {actual}); nothing was installed", "a soma SHA-256 de {asset} está errada (esperada {expected}, obtida {actual}); nada foi instalado"),
        ("Checksum verified (SHA-256).", "Soma de verificação confirmada (SHA-256)."),
        ("could not extract {asset}: {e}", "não foi possível extrair {asset}: {e}"),
        (r#"Facile {version} is installed: {shown}
Try it: facile new my-app, then facile dev my-app
"#, r#"O Facile {version} está instalado: {shown}
Experimente: facile new meu-app, depois facile dev meu-app
"#),
        // The registry of packages: src/registry.rs, src/packages.rs, src/project.rs, src/cli.rs
        ("search the registry of packages", "procurar no registro de pacotes"),
        ("what the registry says of a package: its versions, license and owners", "o que o registro diz de um pacote: suas versões, licença e proprietários"),
        ("add a package of the registry to the project, then install it", "adicionar um pacote do registro ao projeto, e depois instalá-lo"),
        ("check a package, then send it to the registry (--dry-run: only show what it sends)", "verificar um pacote, e depois enviá-lo ao registro (--dry-run: só mostrar o que ele envia)"),
        ("withdraw a version from the registry (--undo brings it back)", "retirar uma versão do registro (--undo a restabelece)"),
        ("keep an API token of the registry, read from the standard input", "guardar um token de API do registro, lido na entrada padrão"),
        ("forget the API token of the registry", "esquecer o token de API do registro"),
        (
            r#"  --format json   the packages found as JSON
  --update        with a package index: download its newest copy first
  Without words, every package (on a registry, the 100 newest)."#,
            r#"  --format json   os pacotes encontrados em JSON
  --update        com um índice de pacotes: baixar antes a cópia mais recente dele
  Sem palavras, todos os pacotes (num registro, os 100 mais recentes)."#,
        ),
        (
            r#"  --format json   the package and its versions as JSON
  --update        with a package index: download its newest copy first"#,
            r#"  --format json   o pacote e suas versões em JSON
  --update        com um índice de pacotes: baixar antes a cópia mais recente dele"#,
        ),
        (
            r#"  NAME@RANGE      a range of versions, like mathlib@1.2; without a range,
                  the newest version
  rythme.toml gets the range, rythme.lock the exact version and its checksum."#,
            r#"  NOME@FAIXA      uma faixa de versões, como mathlib@1.2; sem faixa,
                  a versão mais recente
  o rythme.toml recebe a faixa, o rythme.lock a versão exata e sua soma de verificação."#,
        ),
        (
            r#"  Checks rythme.toml, rythme check and rythme test, makes the archive
  (rythme.toml, the .ry files, README, LICENSE, CHANGELOG), shows its files,
  then sends it with the token of rythme login (or RYTHME_TOKEN).
  --dry-run         check and show, send nothing
  --verify FILE...  with a package index of git: its check of its entries"#,
            r#"  Verifica o rythme.toml, rythme check e rythme test, faz o arquivo
  (rythme.toml, os arquivos .ry, README, LICENSE, CHANGELOG), mostra os
  arquivos dele, e depois o envia com o token de rythme login (ou RYTHME_TOKEN).
  --dry-run         verificar e mostrar, não enviar nada
  --verify ARQUIVO...  com um índice de pacotes do git: a verificação das entradas dele"#,
        ),
        (
            r#"  A withdrawn version is never chosen again, but the projects whose
  rythme.lock has it still install it. --undo brings it back. Owners only."#,
            r#"  Uma versão retirada nunca mais é escolhida, mas os projetos cujo
  rythme.lock a tem continuam a instalá-la. --undo a restabelece. Só os proprietários."#,
        ),
        (
            r#"  Paste a token made on the account page of the registry; it is kept in
  RYTHME_HOME/credentials.toml, readable only by you. Also: rythme login < file."#,
            r#"  Cole um token criado na página da conta do registro; ele fica guardado em
  RYTHME_HOME/credentials.toml, legível só por você. Também: rythme login < arquivo."#,
        ),
        ("no version of `{name}` on the registry {url} fits `{range}`", "nenhuma versão de `{name}` do registro {url} combina com `{range}`"),
        ("give a `registry` or an `index`, not both", "indique um `registry` ou um `index`, não os dois"),
        ("`registry` is a registry of packages (https://...), `index` a package index of git or a folder", "`registry` é um registro de pacotes (https://...), `index` um índice de pacotes do git ou uma pasta"),
        ("owners", "proprietários"),
        ("Its page: {}", "A página dele: {}"),
        ("`{name}` came from {from}: it now comes from the registry", "`{name}` vinha de {from}: agora vem do registro"),
        ("the registry shows it, and needs it", "o registro mostra isso, e precisa disso"),
        ("no API token for the registry {url}", "nenhum token de API para o registro {url}"),
        ("Checking `{name}` {version} before publishing it on {url}", "Verificando `{name}` {version} antes de publicá-lo em {url}"),
        (r#"`{f}` cannot go into the archive: a path of at most 512 characters, without `\`, `:` or control characters"#, r#"`{f}` não pode ir no arquivo: um caminho de no máximo 512 caracteres, sem `\`, `:` nem caracteres de controle"#),
        ("{n} files: the registry takes at most {max}", "{n} arquivos: o registro aceita no máximo {max}"),
        ("The archive {name}-{version}.tar.gz: {n} file(s), {size} bytes", "O arquivo {name}-{version}.tar.gz: {n} arquivo(s), {size} bytes"),
        ("  {f} ({bytes} bytes)", "  {f} ({bytes} bytes)"),
        ("  checksum: {checksum}", "  soma de verificação: {checksum}"),
        ("the archive of `{name}` {version} is too large for the registry", "o arquivo de `{name}` {version} é grande demais para o registro"),
        ("at most 10 MB, and 64 MB once unpacked", "no máximo 10 MB, e 64 MB depois de descompactado"),
        ("Nothing was sent (--dry-run): `rythme publish` sends it to {url}", "Nada foi enviado (--dry-run): `rythme publish` o envia para {url}"),
        ("Sending it to {url}", "Enviando para {url}"),
        ("✓ Published `{name}` {version} on {url}: {page}", "✓ `{name}` {version} publicado em {url}: {page}"),
        ("Anyone can add it to a project with `rythme add {name}`; `rythme yank {name}@{version}` withdraws this version", "Qualquer um pode adicioná-lo a um projeto com `rythme add {name}`; `rythme yank {name}@{version}` retira esta versão"),
        ("which version? Example: rythme yank mathlib@1.2.0 (and rythme yank mathlib@1.2.0 --undo to bring it back)", "qual versão? Exemplo: rythme yank mathlib@1.2.0 (e rythme yank mathlib@1.2.0 --undo para restabelecê-la)"),
        ("like `rythme yank {name}@1.2.0`", "como `rythme yank {name}@1.2.0`"),
        ("`{name}` {version} is back on {url}: it can be chosen again", "`{name}` {version} voltou para {url}: pode ser escolhido de novo"),
        ("Withdrew `{name}` {version} on {url}: it is no longer chosen, but the projects whose `rythme.lock` has it still install it", "`{name}` {version} retirado de {url}: não é mais escolhido, mas os projetos cujo `rythme.lock` o tem continuam a instalá-lo"),
        (
            r#"`rythme login` reads the token from its standard input, never from the command line (`{a}`), which the shell keeps in its history
run `rythme login`, then paste the token"#,
            r#"`rythme login` lê o token na entrada padrão, nunca na linha de comando (`{a}`), que o shell guarda no histórico
execute `rythme login`, e depois cole o token"#,
        ),
        ("Paste an API token of {url} (made on {page}), then press Enter:", "Cole um token de API de {url} (criado em {page}), e depois aperte Enter:"),
        ("no token was given", "nenhum token foi dado"),
        ("this is not an API token: one word, without spaces or quotes", "isto não é um token de API: uma só palavra, sem espaços nem aspas"),
        ("Token kept for {url} in {shown} (readable only by you)", "Token guardado para {url} em {shown} (legível só por você)"),
        ("The variable RYTHME_TOKEN is set: it is used instead", "A variável RYTHME_TOKEN está definida: é ela que é usada"),
        ("`rythme logout` takes no argument (`{a}`)", "`rythme logout` não aceita argumentos (`{a}`)"),
        ("Logged out of {url}: its token was removed from {shown}", "Sessão encerrada em {url}: o token dele foi tirado de {shown}"),
        ("No token was kept for {url}", "Nenhum token estava guardado para {url}"),
        ("The variable RYTHME_TOKEN is still set", "A variável RYTHME_TOKEN ainda está definida"),
        ("the registry, version {range}", "o registro, versão {range}"),
        ("{range} from the registry ({how})", "{range} do registro ({how})"),
        ("the registry gives `{dep_name}` {wanted}, but its `rythme.toml` says `{found}` {version}", "o registro dá `{dep_name}` {wanted}, mas o `rythme.toml` dele diz `{found}` {version}"),
        ("tell the maintainers of the registry", "avise os mantenedores do registro"),
        ("`{u}` is not the address of a registry: write `https://...` (`http://` only for this computer: 127.0.0.1 or localhost)", "`{u}` não é o endereço de um registro: escreva `https://...` (`http://` só para este computador: 127.0.0.1 ou localhost)"),
        ("the program `tar` was not found", "o programa `tar` não foi encontrado"),
        ("Rythme uses tar to make and open the archives of packages", "o Rythme usa o tar para fazer e abrir os arquivos dos pacotes"),
        ("install it: it comes with Windows 10, macOS and Linux", "instale-o: ele vem com o Windows 10, o macOS e o Linux"),
        ("tar failed: {said}", "o tar falhou: {said}"),
        ("set by `registry` in `rythme.toml`", "definido por `registry` no `rythme.toml`"),
        ("set by the variable RYTHME_REGISTRY", "definido pela variável RYTHME_REGISTRY"),
        ("the program `curl` was not found", "o programa `curl` não foi encontrado"),
        ("Rythme uses curl to reach the registry of packages", "o Rythme usa o curl para chegar ao registro de pacotes"),
        ("install it: it comes with Windows 10, macOS and most Linux systems (on Debian or Ubuntu: sudo apt install curl)", "instale-o: ele vem com o Windows 10, o macOS e a maioria dos sistemas Linux (no Debian ou no Ubuntu: sudo apt install curl)"),
        ("cannot reach the registry {url}", "não é possível chegar ao registro {url}"),
        ("curl says: {said}", "o curl diz: {said}"),
        ("check the connection to the network; with `rythme.lock` and the packages already downloaded, `rythme install` needs no network", "verifique a conexão com a rede; com o `rythme.lock` e os pacotes já baixados, `rythme install` não precisa da rede"),
        ("the registry {url} refused the API token", "o registro {url} recusou o token de API"),
        ("you are not an owner of `{name}` on {url}", "você não é proprietário de `{name}` em {url}"),
        ("only its owners publish and withdraw its versions: choose another `name` in `rythme.toml`, or ask an owner", "só os proprietários publicam e retiram as versões dele: escolha outro `name` no `rythme.toml`, ou peça a um proprietário"),
        ("{what} is not on the registry {url}", "{what} não está no registro {url}"),
        ("{what} is already published on {url}", "{what} já está publicado em {url}"),
        ("a published version never changes: raise `version` in `rythme.toml`", "uma versão publicada nunca muda: aumente `version` no `rythme.toml`"),
        ("the archive of {what} is too large for the registry", "o arquivo de {what} é grande demais para o registro"),
        ("the registry {url} refused {what}", "o registro {url} recusou {what}"),
        ("fix `rythme.toml` as it says, then run `rythme publish` again", "corrija o `rythme.toml` como ele diz, e depois execute `rythme publish` de novo"),
        ("too many requests to the registry {url}", "pedidos demais ao registro {url}"),
        ("wait a minute, then try again", "espere um minuto, e depois tente de novo"),
        ("the registry {url} cannot reach its storage right now", "o registro {url} não consegue chegar ao armazenamento dele agora"),
        ("try again in a moment", "tente de novo daqui a pouco"),
        ("the registry {url} refused the request for {what}", "o registro {url} recusou o pedido para {what}"),
        ("the registry {url} answered {status} for {what}", "o registro {url} respondeu {status} para {what}"),
        ("the registry says: {said}", "o registro diz: {said}"),
        ("the registry {url} sent an answer that Rythme cannot read", "o registro {url} enviou uma resposta que o Rythme não sabe ler"),
        ("check the address of the registry (`registry` in `rythme.toml`, or the variable RYTHME_REGISTRY)", "verifique o endereço do registro (`registry` no `rythme.toml`, ou a variável RYTHME_REGISTRY)"),
        ("make an API token on {page}, then give it to `rythme login` (or to the variable RYTHME_TOKEN)", "crie um token de API em {page}, e depois dê-o a `rythme login` (ou à variável RYTHME_TOKEN)"),
        ("no package `{name}` on the registry {url}", "nenhum pacote `{name}` no registro {url}"),
        ("the registry gives another checksum for `{name}` {version} than `rythme.lock`", "o registro dá outra soma de verificação para `{name}` {version} que o `rythme.lock`"),
        (
            r#"expected: {checksum}
found:    {}"#,
            r#"esperada:   {checksum}
encontrada: {}"#,
        ),
        ("a published version never changes: do not use this version, and tell the maintainers of the registry", "uma versão publicada nunca muda: não use esta versão, e avise os mantenedores do registro"),
        ("the archive of `{name}` {version} does not have its checksum", "o arquivo de `{name}` {version} não tem a soma de verificação dele"),
        (
            r#"expected: {checksum}
found:    {found}"#,
            r#"esperada:   {checksum}
encontrada: {found}"#,
        ),
        ("do not use this version; tell the maintainers of the registry", "não use esta versão; avise os mantenedores do registro"),
        ("the archive of `{name}` {version} is refused: {why}", "o arquivo de `{name}` {version} foi recusado: {why}"),
        ("more than {MAX_FILES} files", "mais de {MAX_FILES} arquivos"),
        ("the path `{}` goes out of its folder", "o caminho `{}` sai da pasta dele"),
        ("`{}` is not a plain file", "`{}` não é um arquivo simples"),
        ("it has no `rythme.toml` at its root", "ele não tem `rythme.toml` na raiz"),
        ("`{shown}` cannot be read", "`{shown}` não pode ser lido"),
        ("delete it, then run `rythme login` again", "apague-o, e depois execute `rythme login` de novo"),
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
            r#"PACOTES E O REGISTRO

Por enquanto não há um registro público: um pacote vem do git ou de uma
pasta (`rythme help projects`), ou de um registro que você escolhe, com
`registry = "https://packages.example.org"` no rythme.toml ou a variável
RYTHME_REGISTRY. As contas e os tokens de API delas são criados nas páginas
dele. Um índice de pacotes do git ou uma pasta, como antes: `index = "..."`
no rythme.toml, ou RYTHME_INDEX.

Com um registro escolhido:

  rythme search vectors      # os pacotes cujo nome, descrição ou palavras-chave dizem isso
  rythme info mathlib        # a descrição, a licença, os proprietários e as versões dele
  rythme add mathlib         # adiciona `mathlib = { version = "^1.2.0" }` ao rythme.toml,
                             #   e depois o instala (o rythme.lock guarda a versão e a soma de verificação)
  rythme add mathlib@1.1     # uma faixa de versões à sua escolha
  rythme update              # a versão mais recente da faixa de cada dependência
  rythme login               # guarda um token de API, colado na entrada padrão
  rythme publish             # verifica o seu pacote, e depois o envia (--dry-run: só o mostra)
  rythme audit               # os pacotes instalados são os que foram assinados?
  rythme yank mathlib@1.2.0  # retira uma versão (--undo a restabelece)

Uma dependência do registro dá uma faixa de versões:

  [dependencies]
  mathlib = { version = "^1.2.0" }    # 1.2.0 ou mais recente, abaixo de 2.0.0 (o padrão)
  geometry = { version = "~0.3.1" }   # 0.3.x, a partir de 0.3.1
  tools = { version = "=1.0.0" }      # exatamente esta

`rythme install` pega a versão do rythme.lock enquanto ela estiver na faixa,
e `rythme update` a mais recente; uma versão retirada nunca é escolhida, mas
um projeto cujo rythme.lock a tem continua a instalá-la.

Segurança: os nomes são nomes Rythme (sem `/`, sem `..`), o registro é
acessado com https, cada arquivo deve ter a soma de verificação do registro
(e do rythme.lock), os arquivos dele devem ficar na pasta dele, e nada de um
pacote é executado quando ele é instalado.

Publicar: crie um token de API na página da conta do registro, dê-o a
`rythme login` (guardado em RYTHME_HOME/credentials.toml, legível só por
você; ou a variável RYTHME_TOKEN), e depois `rythme publish` verifica o
rythme.toml (descrição, licença), `rythme check` e `rythme test`, e envia o
rythme.toml, os arquivos .ry, README, LICENSE e CHANGELOG. Uma versão
publicada nunca muda.

`rythme publish` assina o pacote com a sua chave (RYTHME_HOME/signing.key,
criada na primeira vez, ou a variável RYTHME_SIGNING_KEY). O rythme.lock guarda
esta chave e recusa uma próxima versão assinada com outra: guarde uma cópia do
arquivo e não o mostre a ninguém."#,
        ),
        ("make one program to give away, which runs without Rythme", "fazer um programa para distribuir, que roda sem Rythme"),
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
  `codesign --force -s - PROGRAM` on the Mac."#, r#"  -o SAÍDA        o programa a escrever (por padrão o nome do arquivo sem
                  .ry, com .exe para Windows)
  --native        código de máquina: o mesmo programa, muitas vezes várias vezes
                  mais rápido (baixa o compilador na primeira vez)
  --for SISTEMA   para outro sistema: linux-x86_64, linux-arm64, macos-arm64,
                  macos-x86_64, windows-x86_64, windows-arm64, ou wasm
                  (WebAssembly: um só arquivo para todos); baixa o
                  rythme desse sistema
  O programa é verificado primeiro, e contém cada arquivo que usa. Seus
  argumentos são todos para args() e options(). Na raiz de um projeto,
  `rythme build` faz o programa dele. Feito para macOS em outro sistema, pode
  precisar de `codesign --force -s - PROGRAMA` no Mac."#),
        ("this program, made by `rythme build`, is damaged: build it again", "este programa, feito por `rythme build`, está danificado: construa-o de novo"),
        ("see `rythme build --help`", "veja `rythme build --help`"),
        ("unknown system `{value}` for `--for`: write one of {known}", "sistema desconhecido `{value}` para `--for`: escreva um de {known}"),
        ("unknown option `{a}`: `rythme build FILE.ry [-o OUTPUT] [--native] [--for SYSTEM]`", "opção desconhecida `{a}`: `rythme build ARQUIVO.ry [-o SAÍDA] [--native] [--for SISTEMA]`"),
        ("cannot run `{}`: {e}", "não é possível executar `{}`: {e}"),
        ("`--native` does not exist for {system} yet, only for {known}; without it, `rythme build` works here too", "`--native` ainda não existe para {system}, só para {known}; sem ela, `rythme build` também funciona aqui"),
        ("Kept in {} for the next times.", "Guardado em {} para as próximas vezes."),
        ("`--native` makes a program for this computer only: leave out `--for`, or `--native`", "`--native` faz um programa só para este computador: tire `--for`, ou `--native`"),
        (" (machine code)", " (código de máquina)"),
        ("code that holds this many values at once (make several functions of it)", "código que guarda tantos valores ao mesmo tempo (faça várias funções com ele)"),
        ("a constructor used as a value", "um construtor usado como valor"),
        ("a list used in this way", "uma lista usada desta maneira"),
        ("`{}`, a function whose name changes", "`{}`, uma função cujo nome muda"),
        ("a function used as a value in this way", "uma função usada como valor desta maneira"),
        ("`{}` used as a value", "`{}` usado como valor"),
        ("{at}: not supported in machine code yet: {what}", "{at}: ainda não é possível em código de máquina: {what}"),
        ("`{shown}` is a file of the program: choose another name with `-o`", "`{shown}` é um arquivo do programa: escolha outro nome com `-o`"),
        ("the program is too large", "o programa é grande demais"),
        ("nothing was built: without `--native`, `rythme build` makes a program of it", "nada foi construído: sem `--native`, `rythme build` faz um programa com ele"),
        ("two constructors named `{}`", "dois construtores chamados `{}`"),
        ("`rythme build` makes one program at a time, from one file (not also `{a}`)", "`rythme build` faz um programa de cada vez, a partir de um arquivo (não também `{a}`)"),
        ("which file? Example: rythme build hello.ry", "qual arquivo? Exemplo: rythme build ola.ry"),
        ("✗ {shown}: {n} error(s), nothing was built", "✗ {shown}: {n} erro(s), nada foi construído"),
        ("`{out_shown}` is a folder: give the name of the program to write, like `-o {out_shown}/program`", "`{out_shown}` é uma pasta: dê o nome do programa a escrever, como `-o {out_shown}/programa`"),
        ("the program cannot be written over `{out_shown}`: choose another name with `-o`", "o programa não pode substituir `{out_shown}`: escolha outro nome com `-o`"),
        ("cannot find the program rythme itself: {e}", "não é possível encontrar o próprio programa rythme: {e}"),
        (r#"Built {out_shown} for {target}{kind}: {count} Rythme file(s), {size} MB.
It runs without Rythme: {start}
"#, r#"{out_shown} foi construído para {target}{kind}: {count} arquivo(s) Rythme, {size} MB.
Roda sem Rythme: {start}
"#),
        ("warning: `codesign --force -s - {shown}` failed: {said}", "atenção: `codesign --force -s - {shown}` falhou: {said}"),
        ("On the Mac, if macOS refuses to start it, sign it again there: codesign --force -s - {shown}", "No Mac, se o macOS se recusar a executá-lo, assine-o de novo lá: codesign --force -s - {shown}"),
        ("the SHA-256 checksum of {asset} is wrong (expected {expected}, got {actual}); nothing was built", "a soma SHA-256 de {asset} está errada (esperada {expected}, obtida {actual}); nada foi construído"),
        ("it does not contain {name}", "ele não contém {name}"),
        ("the rythme {version} of {target} cannot run programs made by `rythme build` (it was made before them); nothing was built", "o rythme {version} de {target} não sabe executar os programas feitos por `rythme build` (é anterior a eles); nada foi construído"),
        ("a port goes from 0 to 65535, not {p}", "uma porta vai de 0 a 65535, não {p}"),
        ("`serve` needs a port, like 8080, or an address, like \"0.0.0.0:8080\", not {got}", "`serve` precisa de uma porta, como 8080, ou de um endereço, como \"0.0.0.0:8080\", não {got}"),
        ("Serving on http://{at} (Ctrl-C to stop)", "Servidor em http://{at} (Ctrl-C para parar)"),
        ("{address} is already used by another program: choose another port, or stop that program", "{address} já está sendo usado por outro programa: escolha outra porta, ou pare esse programa"),
        ("permission denied to listen on {address}: the ports below 1024 need special rights, choose one like 8080", "permissão negada para escutar em {address}: as portas abaixo de 1024 exigem direitos especiais, escolha uma como 8080"),
        ("cannot listen on {address}: {e}", "não é possível escutar em {address}: {e}"),
        ("the function given to `serve` must return a text or a record {{status headers body}}, but it returned {got}", "a função dada a `serve` deve retornar um texto ou um registro {{status headers body}}, mas retornou {got}"),
        ("the status of a response is a whole number from 100 to 599, like 200 or 404, not {got}", "o status de uma resposta é um número inteiro de 100 a 599, como 200 ou 404, não {got}"),
        ("a header of a response cannot hold a line break or a control character, and its name is a word without `:` or space", "um cabeçalho de resposta não pode conter quebra de linha nem caractere de controle, e seu nome é uma palavra sem `:` nem espaço"),
        ("the body of a response is a text, not {got}: `to_json(value)` or `text(value)` makes one", "o corpo de uma resposta é um texto, não {got}: `to_json(valor)` ou `text(valor)` cria um"),
        ("a response has the fields `status`, `headers` and `body`, not `{other}`", "uma resposta tem os campos `status`, `headers` e `body`, não `{other}`"),
        ("`move_cursor` counts rows and columns from 0 (the top left corner), so it needs numbers from 0 to 99999, not {row} and {column}", "`move_cursor` conta as linhas e as colunas a partir de 0 (o canto superior esquerdo), então precisa de números de 0 a 99999, não {row} e {column}"),
        ("the output of the program is not a terminal (but a file, another program or a test), so it has no size", "a saída do programa não é um terminal (mas um arquivo, outro programa ou um teste), então não tem tamanho"),
        ("the terminal does not tell its size (the variables COLUMNS and LINES can give it)", "o terminal não informa seu tamanho (as variáveis COLUMNS e LINES podem informá-lo)"),
        ("`style` needs a style like :red, or a list of styles like [:bold :green], not {got}", "`style` precisa de um estilo como :red, ou de uma lista de estilos como [:bold :green], não {got}"),
        ("unknown style `:{name}`: the styles are {styles}", "estilo desconhecido `:{name}`: os estilos são {styles}"),
        ("`{f}` reads the keys of a terminal, but this program does not run in one (its input or its output is a file, another program or a test): run it in a terminal, or read lines with `input`", "`{f}` lê as teclas de um terminal, mas este programa não roda em um (sua entrada ou sua saída é um arquivo, outro programa ou um teste): execute-o em um terminal, ou leia linhas com `input`"),
        ("`{f}` cannot read the keys one by one on this system: read lines with `input`", "`{f}` não consegue ler as teclas uma a uma neste sistema: leia linhas com `input`"),
        ("`{f}` is not available in the browser: the playground has no terminal and no network. Run the program on your computer: rythme file.ry", "`{f}` não está disponível no navegador: o playground não tem terminal nem rede. Execute o programa no seu computador: rythme arquivo.ry"),
        ("`{f}` is not available in `rythme.wasm`: a program in WebAssembly has files, but no network, no keys and no other programs. Run it with the Rythme of your computer: rythme file.ry", "`{f}` não está disponível em `rythme.wasm`: um programa em WebAssembly tem arquivos, mas não tem rede, teclas nem outros programas. Execute-o com o Rythme do seu computador: rythme arquivo.ry"),
        ("`{f}` is not available in the sandbox: a program run by a tool (`--sandbox`) has no keyboard and no network. Run it yourself: rythme file.ry", "`{f}` não está disponível na sandbox: um programa iniciado por uma ferramenta (`--sandbox`) não tem teclado nem rede. Execute-o você mesmo: rythme arquivo.ry"),
        ("the keyboard input was closed: no more keys to read", "a entrada do teclado foi fechada: não há mais teclas para ler"),
        ("`read_key_timeout` waits a number of milliseconds from 0 to 86400000 (a day), not {ms}", "`read_key_timeout` espera um número de milissegundos de 0 a 86400000 (um dia), não {ms}"),
        ("cannot use the terminal: {e}", "não é possível usar o terminal: {e}"),
        ("cannot read the keyboard: {e}", "não é possível ler o teclado: {e}"),
        ("The terminal: screen, colors, keys", "O terminal: tela, cores, teclas"),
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
Not available in the playground. A whole one: the example server."#, r#"UM PEQUENO SERVIDOR WEB

serve(port handler) responde a cada requisição feita a http://localhost:port
com o que a função handler dá para ela. Ele roda até Ctrl-C.

  fn answer(request) =
    match request.path
      "/" -> "Hello!"
      "/hello" -> "Hello, {unwrap_or(get(request.query "name") "you")}!"
      _ -> {status: 404 body: "Not found"}
    end
  serve(8080 answer)      # depois abra http://localhost:8080/hello?name=Ada

A requisição: um registro
  method    "GET", "POST"...
  path      "/hello" (decodificado: %20 é um espaço)
  query     dict("name" => "Ada"), de ?name=Ada
  headers   dict("user-agent" => "..."), os nomes em minúsculas
  body      o texto enviado (POST, PUT), "" caso contrário

A resposta: um texto (status 200), ou um registro cujos campos podem faltar
  {status: 404 headers: {"content-type": "text/css"} body: "..."}
  Sem content-type: HTML se o corpo começa com <, JSON com { ou [,
  texto caso contrário. to_json(valor) escreve JSON; parse_json lê um corpo.

serve dá Err(mensagem) quando não consegue escutar (a porta já está em uso).
serve(8080 answer) só responde a este computador; serve("0.0.0.0:8080" answer)
responde também aos outros. Cada requisição é escrita na saída de erro.

Uma requisição por vez. Uma requisição que não é HTTP válido recebe uma
resposta 400 (ou 408, 411, 413, 431, 505) e o servidor continua; um erro em
handler responde 500 e para o programa com sua mensagem. handler é uma
função comum: teste-a sem nenhum servidor.
  request = {method: "GET" path: "/" query: dict([]) headers: dict([]) body: ""}
  assert_eq(answer(request) "Hello!")
Não disponível no playground. Um servidor inteiro: o exemplo server."#),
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

A whole game to read: the example snake."#, r#"O TERMINAL: CORES, CURSOR, TECLAS

Para menus, jogos e ferramentas que usam o terminal inteiro.

Cores e estilos
  print(style("Game over" [:bold :red]))
  print(style("ok" :green) "all good")
  cores        :black :red :green :yellow :blue :magenta :cyan :white :gray
  fundos       :on_red, :on_blue... (as mesmas cores)
  estilos      :bold :dim :italic :underline :reverse

A tela
  clear_screen()               # uma tela vazia, o cursor no canto superior esquerdo
  move_cursor(row column)      # contadas a partir de 0: move_cursor(0 0) é o canto superior esquerdo
  hide_cursor()  show_cursor() # o fim do programa o mostra de novo
  terminal_size()              # Ok({columns: 80 rows: 24}), ou Err(mensagem)
  draw_screen(lines)           # uma imagem inteira de uma vez, sem piscar

As teclas, uma de cada vez, sem Enter
  read_key()                   # Ok("a"), Ok(:up)...: espera uma tecla
  read_key_timeout(100)        # Ok(Some(tecla)), ou Ok(None) após 100 ms
  Um caractere é um texto: "a", "A", " ", "é". As outras teclas são símbolos:
  :up :down :left :right :enter :escape :backspace :tab :delete :insert
  :home :end :page_up :page_down :f1 ... :f12 :ctrl_a ... :ctrl_z
  As teclas digitadas não aparecem. Ctrl-C continua parando o programa, e o
  terminal volta a ser como antes, como no fim do programa; `input` volta a
  ler linhas inteiras.

Um jogo: uma função que se chama com o estado seguinte
  fn play(game) =
    match read_key_timeout(150)
      Ok(Some("q")) -> game.score
      Ok(key) -> play(step(game key))   # key: Some(t), ou None a tempo
      Err(e) -> game.score
    end
  onde step move tudo um passo e desenha a imagem com draw_screen.

Fora de um terminal (um arquivo, outro programa, os testes, o playground):
style dá o texto sem mudança, clear_screen e move_cursor não escrevem nada,
draw_screen mostra as linhas, terminal_size e read_key dão Err. NO_COLOR tira as
cores; CLICOLOR_FORCE=1 as mantém em um arquivo.

Um jogo inteiro para ler: o exemplo snake."#),
        ("Starts a small web server on a port of this computer (with 8080: http://localhost:8080) and answers each request with what `handler` gives. It receives a record `{method path query headers body}` (`query` and `headers` are dicts of texts, the names of headers in lower case) and returns a text, or a record `{status headers body}` (each field may be left out). Runs until Ctrl-C, one request at a time; gives `Err(message)` if the port cannot be used. An address like \"0.0.0.0:8080\" also answers other computers. Not available in the playground.", "Inicia um pequeno servidor web em uma porta deste computador (com 8080: http://localhost:8080) e responde a cada requisição com o que `handler` dá. Ele recebe um registro `{method path query headers body}` (`query` e `headers` são dicionários de textos, os nomes dos cabeçalhos em minúsculas) e retorna um texto, ou um registro `{status headers body}` (cada campo pode faltar). Roda até Ctrl-C, uma requisição por vez; dá `Err(mensagem)` se a porta não puder ser usada. Um endereço como \"0.0.0.0:8080\" responde também a outros computadores. Não disponível no playground."),
        ("Clears the screen of the terminal and puts the cursor in the top left corner. Does nothing when the output is not a terminal (a file, another program).", "Limpa a tela do terminal e põe o cursor no canto superior esquerdo. Não faz nada quando a saída não é um terminal (um arquivo, outro programa)."),
        ("Puts the cursor of the terminal at a row and a column, counted from 0 from the top left corner: what is printed next starts there. Does nothing when the output is not a terminal.", "Põe o cursor do terminal em uma linha e uma coluna, contadas a partir de 0 desde o canto superior esquerdo: o que for mostrado em seguida começa ali. Não faz nada quando a saída não é um terminal."),
        ("Hides the cursor of the terminal, for a game or an animation. `show_cursor` shows it again, and so does the end of the program (Ctrl-C too).", "Esconde o cursor do terminal, para um jogo ou uma animação. `show_cursor` o mostra de novo, assim como o fim do programa (Ctrl-C também)."),
        ("Shows the cursor of the terminal again, after `hide_cursor`.", "Mostra de novo o cursor do terminal, depois de `hide_cursor`."),
        ("The text with a color or a style for the terminal: a style like `:red`, or a list like `[:bold :green]`. Colors: :black :red :green :yellow :blue :magenta :cyan :white :gray; backgrounds: :on_red, :on_blue... (the same colors); styles: :bold :dim :italic :underline :reverse. When the output is not a terminal, or `NO_COLOR` is set, gives the text unchanged.", "O texto com uma cor ou um estilo para o terminal: um estilo como `:red`, ou uma lista como `[:bold :green]`. Cores: :black :red :green :yellow :blue :magenta :cyan :white :gray; fundos: :on_red, :on_blue... (as mesmas cores); estilos: :bold :dim :italic :underline :reverse. Quando a saída não é um terminal, ou `NO_COLOR` está definida, dá o texto sem mudança."),
        ("The size of the terminal, in characters: `Ok({columns rows})`, or `Err(message)` when the output is not a terminal.", "O tamanho do terminal, em caracteres: `Ok({columns rows})`, ou `Err(mensagem)` quando a saída não é um terminal."),
        ("Waits for a key of the keyboard and gives it at once, without Enter and without showing it: `Ok(key)`. A key is a text for a character (\"a\", \"A\", \" \", \"é\") and a symbol for the others: :up :down :left :right :enter :escape :backspace :tab :delete :insert :home :end :page_up :page_down, :f1 to :f12, :ctrl_a to :ctrl_z. `Err(message)` when the program does not run in a terminal. Ctrl-C still stops the program.", "Espera uma tecla do teclado e a dá na hora, sem Enter e sem mostrá-la: `Ok(tecla)`. Uma tecla é um texto para um caractere (\"a\", \"A\", \" \", \"é\") e um símbolo para as outras: :up :down :left :right :enter :escape :backspace :tab :delete :insert :home :end :page_up :page_down, :f1 a :f12, :ctrl_a a :ctrl_z. `Err(mensagem)` quando o programa não roda em um terminal. Ctrl-C continua parando o programa."),
        ("Like `read_key`, but waits at most `ms` milliseconds: `Ok(Some(key))`, or `Ok(None)` when no key was pressed in time. For a game that goes on between the keys.", "Como `read_key`, mas espera no máximo `ms` milissegundos: `Ok(Some(tecla))`, ou `Ok(None)` quando nenhuma tecla foi apertada a tempo. Para um jogo que continua entre as teclas."),
        ("Draws a whole screen at once, from the top left corner of the terminal: each element of the list on its line (shown as `print` shows it), the rest of each line and of the screen cleared. A game draws each of its frames this way, without flicker. When the output is not a terminal, prints the lines.", "Desenha uma tela inteira de uma vez, a partir do canto superior esquerdo do terminal: cada elemento da lista na sua linha (mostrado como `print` o mostra), o resto de cada linha e da tela apagado. Um jogo desenha assim cada uma de suas imagens, sem piscar. Quando a saída não é um terminal, mostra as linhas."),
        // crates/rythme-vm/src/window/, crates/rythme-vm/src/builtins/window.rs, crates/rythme-vm/src/help/window.rs: windows, drawings, games and applications
        ("`{f}`: {} is not a color", "`{f}`: {} não é uma cor"),
        ("a color is a name (`:red`, `:light_blue`...), a text `\"#ff8800\"`, or a record `{{r: 255 g: 136 b: 0}}` (with `a` for the opacity, from 0 to 255)", "uma cor é um nome (`:red`, `:light_blue`...), um texto `\"#ff8800\"`, ou um registro `{{r: 255 g: 136 b: 0}}` (com `a` para a opacidade, de 0 a 255)"),
        ("the names of colors: {}", "os nomes das cores: {}"),
        ("`{f}` needs a list of points, each `[x y]` or `{{x y}}`: `[[0 0] [50 0] [25 40]]`", "`{f}` precisa de uma lista de pontos, cada um `[x y]` ou `{{x y}}`: `[[0 0] [50 0] [25 40]]`"),
        ("`{f}` draws shapes, but got {}", "`{f}` desenha formas, mas recebeu {}"),
        ("give a list of shapes made by `rect`, `circle`, `line`, `polygon` and `text_at`: `[rect(0 0 100 50 :blue) circle(50 25 10 :red)]`", "dê uma lista de formas feitas com `rect`, `circle`, `line`, `polygon` e `text_at`: `[rect(0 0 100 50 :blue) circle(50 25 10 :red)]`"),
        ("`{f}`: the field `{k}` of a shape is a number, not {}", "`{f}`: o campo `{k}` de uma forma é um número, não {}"),
        ("`{f}`: this shape has no field `{k}`: {}", "`{f}`: esta forma não tem o campo `{k}`: {}"),
        ("`list_box`: the selected item is a position (-1 or `None` for none), or `Some(position)`", "`list_box`: o item escolhido é uma posição (-1 ou `None` para nenhum), ou `Some(posição)`"),
        ("`{f}` shows widgets, but got {}", "`{f}` mostra widgets, mas recebeu {}"),
        ("give widgets made by `label`, `button`, `text_field`, `checkbox`, `list_box`, `row` and `column` (a list is a column)", "dê widgets feitos com `label`, `button`, `text_field`, `checkbox`, `list_box`, `row` e `column` (uma lista é uma coluna)"),
        ("`{f}`: the {what} is a whole number of pixels from 1 to {MAX_SIDE}, not {}", "`{f}`: a dimensão `{what}` é um número inteiro de pixels de 1 a {MAX_SIDE}, não {}"),
        ("`{f}` needs an image made by `render`, not {}", "`{f}` precisa de uma imagem feita com `render`, não {}"),
        ("`{f}` has no setting `{k}`: the settings are {}", "`{f}` não tem a configuração `{k}`: as configurações são {}"),
        ("`{f}`: `fps` is a number of frames per second from 1 to 240, not {}", "`{f}`: `fps` é um número de quadros por segundo de 1 a 240, não {}"),
        ("`{f}`: `events` is a list of events, not {}", "`{f}`: `events` é uma lista de eventos, não {}"),
        ("`{f}` is not available in the sandbox: a program run by a tool (`--sandbox`) cannot open a window. Give `events` to replay, or run it yourself: rythme file.ry", "`{f}` não está disponível no ambiente isolado: um programa iniciado por uma ferramenta (`--sandbox`) não pode abrir uma janela. Dê `events` para reproduzir, ou execute-o você mesmo: rythme arquivo.ry"),
        ("`{f}` cannot replay the event {}", "`{f}` não consegue reproduzir o evento {}"),
        ("the events of an app are `{{click: {{x: 10 y: 20}}}}`, `{{text: \"hello\"}}`, `{{key: :enter}}` and `{{move: {{x: 10 y: 20}}}}`", "os eventos de um app são `{{click: {{x: 10 y: 20}}}}`, `{{text: \"olá\"}}`, `{{key: :enter}}` e `{{move: {{x: 10 y: 20}}}}`"),
        ("Windows: drawings, games and applications", "Janelas: desenhos, jogos e aplicativos"),
        (r#"windows (play, app): yes
"#, r#"janelas (play, app): sim
"#),
        (r#"windows (play, app): no, built without the feature `window`
"#, r#"janelas (play, app): não, compilado sem o recurso `window`
"#),
        (r#"
More topics
  window      windows: drawings, games and desktop applications (play, app)
  other_languages
              programs in Python, Go, Rust, Shell, JavaScript: run and ask
"#, r#"
Outros tópicos
  window      janelas: desenhos, jogos e aplicativos de desktop (play, app)
  other_languages
              programas em Python, Go, Rust, Shell, JavaScript: run e ask
"#),
        ("a window is already open: show one window at a time", "já há uma janela aberta: mostre uma janela de cada vez"),
        ("this build of Rythme has no windows (it was built without the feature `window`, or runs in a browser): draw without a window with `render` and `save_png`, or give `events` to replay", "esta versão do Rythme não tem janelas (foi compilada sem o recurso `window`, ou roda em um navegador): desenhe sem janela com `render` e `save_png`, ou dê `events` para reproduzir"),
        ("windows open only in the `rythme` program: run the file with `rythme file.ry`", "as janelas só se abrem no programa `rythme`: execute o arquivo com `rythme arquivo.ry`"),
        ("the window could not be opened", "não foi possível abrir a janela"),
        ("the window could not be opened: {e} (is there a screen? on Linux, X11 or Wayland must be running)", "não foi possível abrir a janela: {e} (há uma tela? no Linux, X11 ou Wayland precisa estar rodando)"),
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
examples/window/todo.ry (an application)."##, r##"JANELAS: DESENHOS, JOGOS E APLICATIVOS

Um programa com uma janela se escreve como o resto do Rythme, com valores e
funções, no estilo do Elm: um primeiro estado, uma função que dá o estado
seguinte para cada evento, e uma função que dá o que mostrar. Nada muda no
lugar: `play` e `app` guardam o último estado.

Um jogo ou uma animação: play(settings init step draw)
  fn step(game event) = match event
    {key: :escape} -> :quit                  # para: play dá Ok(game)
    {key: :left} -> {..game x: game.x - 10}
    {tick keys} -> {..game y: game.y + 100 * tick}   # cada quadro
    {click} -> {..game x: click.x}
    _ -> game
  end
  fn draw(game) = [rect(0 0 640 480 :navy) circle(game.x game.y 20 :yellow)]
  play({width: 640 height: 480 title: "Ball"} {x: 320 y: 0} step draw)

  Eventos: {tick: segundos keys: [teclas pressionadas]}, {key: "a"} ou
  {key: :left}, {key_up: tecla}, {click: {x y}}, {release: {x y}},
  {move: {x y}}.
  Teclas: "a" a "z", "0" a "9", :left :right :up :down :space :enter
  :escape :backspace :tab :delete :shift :control :alt :f1 ... :f12.
  Configurações: width, height, title, fps (60), background, events.

Formas: registros, alterados com {..forma campo: valor}
  rect(x y width height color)      circle(x y radius color)
  line(x1 y1 x2 y2 color)           polygon([[x y] [x y] ...] color)
  text_at(x y text color size)      {..circle(50 50 9 :red) fill: false}
  Cores: :red, :light_blue, "#ff8800", {r: 255 g: 136 b: 0 a: 128}.
  Uma lista pode conter listas de formas; as últimas são desenhadas por cima.

Um aplicativo de desktop: app(settings init step view)
  type Msg = Edit(text) | Add | Toggle(position) | Choose(position)
  fn view(s) = [label("Shopping") row([text_field(s.draft Edit Add)
    button("Add" Add)]) checkbox("Urgent" s.urgent Toggle(0))
    list_box(s.items s.chosen Choose)]
  Um clique ou uma tecla envia a mensagem do seu widget para
  step(estado mensagem).
  text_field(value on_change on_enter): on_change(novo texto) a cada tecla.
  Uma lista de widgets é uma coluna; row([...]) os coloca lado a lado.

Sem janela: os testes, o playground, imagens para um documento
  play({events: [:tick {key: :left} :tick]} init step draw)  # Ok(state)
  app({events: [{click: {x: 30 y: 60}} {text: "milk"} {key: :enter}]}
    init step view)
  image = render(200 100 draw(state))   # {width height pixels checksum}
  pixel(image 10 10)                    # Some("#e62937")
  save_png(image "frame.png")
  RYTHME_SCREENSHOT=frame.png rythme game.ry    # um quadro, sem janela

Chame sua função de `step`, não `update`: `update` já é uma função do
Rythme, para dicionários. Exemplos: examples/window/pong.ry (um jogo) e
examples/window/todo.ry (um aplicativo)."##),
        ("Opens a window and runs a game or an animation. In the style of Elm, `init` is the first state; `update(state event)` gives the next state for each event; `draw(state)` gives the list of shapes to show. Events: `{tick: seconds keys: [...]}` at each frame (with the keys held down), `{key: \"a\"}` or `{key: :left}`, `{key_up: k}`, `{click: {x y}}`, `{release: {x y}}`, `{move: {x y}}`. Settings: `{width height title fps background}` (640 × 480, 60 frames per second if not given). Ends with `Ok(last state)` when the window is closed or `update` gives `:quit`, `Err(message)` if no window can be opened. With `events: [...]` in the settings (`:tick` for one frame), it runs them without a window: for tests.", "Abre uma janela e roda um jogo ou uma animação. No estilo do Elm, `init` é o primeiro estado; `update(estado evento)` dá o estado seguinte para cada evento; `draw(estado)` dá a lista de formas a mostrar. Eventos: `{tick: segundos keys: [...]}` a cada quadro (com as teclas pressionadas), `{key: \"a\"}` ou `{key: :left}`, `{key_up: k}`, `{click: {x y}}`, `{release: {x y}}`, `{move: {x y}}`. Configurações: `{width height title fps background}` (640 × 480, 60 quadros por segundo por padrão). Termina com `Ok(último estado)` quando a janela é fechada ou `update` dá `:quit`, `Err(mensagem)` se nenhuma janela puder ser aberta. Com `events: [...]` nas configurações (`:tick` para um quadro), executa-os sem janela: para os testes."),
        ("Opens a desktop application. In the style of Elm, `init` is the first state; `view(state)` gives its widgets (`label`, `button`, `text_field`, `checkbox`, `list_box`, `row`, `column`; a list is a column); a click or a key gives the message of its widget, and `update(state message)` gives the next state. Settings: `{width height title background}` (480 × 360 if not given). Ends with `Ok(last state)` when the window is closed or `update` gives `:quit`, `Err(message)` if no window can be opened. With `events: [...]` in the settings (`{click: {x y}}`, `{text: \"...\"}`, `{key: :enter}`), it runs them without a window: for tests.", "Abre um aplicativo de desktop. No estilo do Elm, `init` é o primeiro estado; `view(estado)` dá seus widgets (`label`, `button`, `text_field`, `checkbox`, `list_box`, `row`, `column`; uma lista é uma coluna); um clique ou uma tecla dá a mensagem do seu widget, e `update(estado mensagem)` dá o estado seguinte. Configurações: `{width height title background}` (480 × 360 por padrão). Termina com `Ok(último estado)` quando a janela é fechada ou `update` dá `:quit`, `Err(mensagem)` se nenhuma janela puder ser aberta. Com `events: [...]` nas configurações (`{click: {x y}}`, `{text: \"...\"}`, `{key: :enter}`), executa-os sem janela: para os testes."),
        ("A rectangle to draw, its top-left corner at (x, y): a record `{shape: :rect x y width height color fill thickness}`. The color is a name (`:red`), a text `\"#ff8800\"` or a record `{r g b}` (black if not given). For its outline only: `{..rect(...) fill: false thickness: 2}`.", "Um retângulo a desenhar, com o canto superior esquerdo em (x, y): um registro `{shape: :rect x y width height color fill thickness}`. A cor é um nome (`:red`), um texto `\"#ff8800\"` ou um registro `{r g b}` (preto por padrão). Só o contorno: `{..rect(...) fill: false thickness: 2}`."),
        ("A disc to draw, centered at (x, y): `{shape: :circle x y radius color fill thickness}`. For a circle only: `{..circle(...) fill: false}`.", "Um disco a desenhar, centrado em (x, y): `{shape: :circle x y radius color fill thickness}`. Só um círculo: `{..circle(...) fill: false}`."),
        ("A line to draw, from (x1, y1) to (x2, y2): `{shape: :line x1 y1 x2 y2 color thickness}`; `{..line(...) thickness: 4}` makes it thicker.", "Uma linha a desenhar, de (x1, y1) a (x2, y2): `{shape: :line x1 y1 x2 y2 color thickness}`; `{..line(...) thickness: 4}` a deixa mais grossa."),
        ("A polygon to draw, through a list of points `[x y]` (or `{x y}`), the last one joined to the first: `{shape: :polygon points color fill thickness}`.", "Um polígono a desenhar, passando por uma lista de pontos `[x y]` (ou `{x y}`), o último ligado ao primeiro: `{shape: :polygon points color fill thickness}`."),
        ("A text to draw, its top-left corner at (x, y), `size` pixels high (16 if not given; multiples of 8 are the sharpest), with the font built into Rythme: `{shape: :text x y text color size}`.", "Um texto a desenhar, com o canto superior esquerdo em (x, y), com `size` pixels de altura (16 por padrão; os múltiplos de 8 são os mais nítidos), com a fonte embutida no Rythme: `{shape: :text x y text color size}`."),
        ("Draws a picture without a window: shapes (a list of them), or widgets laid out as `app` shows them. Gives the image `{width height pixels checksum}`: `pixels` holds the color `0xRRGGBB` of each pixel, line after line, and `checksum` the SHA-256 of its pixels, to compare drawings in tests. `pixel` reads one; `save_png` writes it in a file.", "Desenha uma imagem sem janela: formas (uma lista delas), ou widgets dispostos como `app` os mostra. Dá a imagem `{width height pixels checksum}`: `pixels` contém a cor `0xRRGGBB` de cada pixel, linha após linha, e `checksum` o SHA-256 dos seus pixels, para comparar desenhos nos testes. `pixel` lê um; `save_png` a grava em um arquivo."),
        ("The color of the pixel (x, y) of an image made by `render`, as a text `\"#rrggbb\"`: `Some(color)`, or `None` outside of the image.", "A cor do pixel (x, y) de uma imagem feita com `render`, como texto `\"#rrggbb\"`: `Some(cor)`, ou `None` fora da imagem."),
        ("Writes an image made by `render` in a PNG file: `Ok(())`, or `Err(message)`. To show a drawing in a document, or a frame of a game: `RYTHME_SCREENSHOT=frame.png rythme game.ry` writes the first frame of `play` or `app` without a window.", "Grava uma imagem feita com `render` em um arquivo PNG: `Ok(())`, ou `Err(mensagem)`. Para mostrar um desenho em um documento, ou um quadro de um jogo: `RYTHME_SCREENSHOT=quadro.png rythme jogo.ry` grava o primeiro quadro de `play` ou de `app` sem janela."),
        ("A text shown by `app`: `{widget: :label text}`.", "Um texto mostrado por `app`: `{widget: :label text}`."),
        ("A button of `app`: a click on it sends `message` to `update`.", "Um botão de `app`: um clique nele envia `message` para `update`."),
        ("A text field of `app`, showing `value`. Each change sends the message `on_change(new text)` (a function, often a constructor), and the Enter key sends `on_enter` if given. `{..text_field(...) width: 300 placeholder: \"Name\"}` changes its width and its hint.", "Um campo de texto de `app`, que mostra `value`. Cada mudança envia a mensagem `on_change(novo texto)` (uma função, muitas vezes um construtor), e a tecla Enter envia `on_enter` se for dado. `{..text_field(...) width: 300 placeholder: \"Nome\"}` muda sua largura e sua dica."),
        ("A checkbox of `app`, checked or not as `checked` says: a click on it sends `message`, and `update` decides what changes.", "Uma caixa de seleção de `app`, marcada ou não conforme `checked`: um clique nela envia `message`, e `update` decide o que muda."),
        ("A list of `app` whose items can be chosen. `selected` is the position of the chosen one (-1 or `None` for none), and a click on an item sends the message `on_select(position)`.", "Uma lista de `app` cujos itens podem ser escolhidos. `selected` é a posição do escolhido (-1 ou `None` para nenhum), e um clique em um item envia a mensagem `on_select(posição)`."),
        ("Widgets of `app` side by side, from left to right.", "Widgets de `app` lado a lado, da esquerda para a direita."),
        ("Widgets of `app` one under the other (a list of widgets is a column too).", "Widgets de `app` um embaixo do outro (uma lista de widgets também é uma coluna)."),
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
            r#"Rythme {v} — ajuda
Uma linguagem de programação simples, onde cada erro se explica.

Começar
  rythme arquivo.ry         executar um programa
  rythme                    modo interativo (testar código linha por linha)
  rythme learn              visita guiada pela linguagem, passo a passo
  rythme new NOME           criar um projeto (rythme.toml, src/, tests/)
  rythme test arquivo.ry    executar os testes de um arquivo (ou de uma pasta)
  rythme help TEMA          ajuda sobre um tema ou uma função, como rythme help map

Temas para começar
  start       a linguagem em um minuto
  essentials  as noções e as funções de que a maioria dos programas precisa
  lists       listas e suas funções
  text        textos
  errors      Option, Result e ?

Todos os comandos, temas e ferramentas: rythme help --all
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
            r#"O ESSENCIAL: O QUE A MAIORIA DOS PROGRAMAS PRECISA

Algumas noções e cerca de trinta funções bastam para a maioria dos
programas. Todas as outras funções: rythme help builtins. Uma em detalhe:
rythme help map.

Noções
  name = "Ada"                   # um nome para um valor
  score = score + 1   score += 1 # o nome recebe um novo valor
  "Hello {name}!"                # um texto; {...} insere um valor
  [1 2 3]   1..5                 # listas; 1..5 é [1 2 3 4 5]
  [1 -2]   [x - 1]               # um espaço separa os valores: dois números, uma subtração
  {name: "Ada" age: 36}          # um registro; person.age lê um campo
  fn double(x) = x * 2           # uma função; seu último valor é seu resultado
  [1 2 3] |> map(double)         # |> passa um valor adiante: map([1 2 3] double)
  if n > 0 then print("+")       # else é opcional; em várias linhas, end o fecha
  while n > 0 do n -= 1          # repete enquanto a condição é verdadeira
  Some(1) None   Ok(1) Err("?")  # nem null, nem exceções (rythme help errors)
  test "double" = assert_eq(double(2) 4)   # um teste, executado por rythme test

Mostrar e ler
  print("Total:" 42)             # mostra Total: 42
  input("Name? ")                # a linha que o usuário digita: sempre um texto
  age = int(input("Age? "))      # um número: `int` o lê no texto
  read_file("notes.txt")         # Ok(seu texto), ou Err(por quê)

Números
  text(42)                       # "42"
  int("42")   int("45.50")       # 42   45: um número inteiro, as casas decimais se perdem
  float("45.50")                 # 45.5: um número decimal (um ponto, nunca uma vírgula)
  parse_int("42")                # Ok(42), ou Err(por quê) se não for um número
  round(2.567 2)                 # 2.57
  text(2.5 2)                    # "2.50": um texto com 2 casas decimais, para um preço

Textos
  len("hello")                   # 5
  upper("hi")   lower("HI")      # "HI"   "hi"
  trim("  hi  ")                 # "hi"
  split("a,b,c" ",")             # ["a" "b" "c"]
  join(["a" "b"] "-")            # "a-b"
  contains("hello" "ell")        # true
  replace("a-b" "-" "+")         # "a+b"

Listas
  map([1 2 3] double)            # [2 4 6]
  filter(1..6 is_even)           # [2 4 6]
  fold([1 2 3] 0 fn(acc x) = acc + x)   # 6
  sum([1 2 3])                   # 6
  each([1 2] print)              # mostra 1, depois 2
  for x in [1 2] do print(x)     # o mesmo, com um laço (em uma linha: sem end)
  sort([3 1 2])   reverse([1 2]) # [1 2 3]   [2 1]
  first([1 2])   get([1 2] 1)    # Some(1)   Some(2), ou None se faltar
  count([1 2 3] is_odd)          # 2
  find([1 2 3] is_even)          # Some(2)
  unwrap_or(first([]) 0)         # 0: o valor de dentro, ou este
  assert_eq(double(2) 4)         # num teste: falha se forem diferentes"#,
        ),
        (
            r##"Essentials (with an example each: rythme help essentials)"##,
            r##"O essencial (com um exemplo para cada uma: rythme help essentials)"##,
        ),
        // Rythme 2.0: one name for each function
        (
            r#"`{name}` was removed in Rythme 2.0: use `{new}`"#,
            r#"`{name}` foi removido no Rythme 2.0: use `{new}`"#,
        ),
        (
            r#"`exit()` stops the program"#,
            r#"`exit()` encerra o programa"#,
        ),
        (
            r#"`print` writes a whole line: build the text first, with `"{{a}}{{b}}"` or `join([a b] "")`"#,
            r#"`print` escreve uma linha inteira: monte o texto primeiro, com `"{{a}}{{b}}"` ou `join([a b] "")`"#,
        ),
        (
            r#"system: {os} {arch}
languages of the messages: {codes} (now: {now})
built-in functions: {functions}
codes: {errors} errors ({e_range}), {warnings} warnings ({w_range})
JSON output (--format json): version {json}
program: {exe}
"#,
            r#"sistema: {os} {arch}
idiomas das mensagens: {codes} (agora: {now})
funções embutidas: {functions}
códigos: {errors} erros ({e_range}), {warnings} avisos ({w_range})
saída JSON (--format json): versão {json}
programa: {exe}
"#,
        ),
        // Rythme 2.0: one way for each thing
        (
            r#"in Rythme, write `{new}`"#,
            r#"em Rythme, escreva `{new}`"#,
        ),
        // crates/rythme-vm/src/help/more.rs, crates/rythme-vm/src/help/notes.rs: the last lines of some pages
        (
            r#"A function keeps nothing from one call to the next, and cannot change the
names around it (an `if` or a loop can): the caller keeps the new value
  fn next(n) = n + 1
  n = next(0)
  n = next(n)                    # 2"#,
            r#"Uma função não guarda nada de uma chamada para a outra, e não pode mudar os
nomes em volta dela (um `if` ou um laço pode): quem a chama guarda o novo valor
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
            r#"JSON de um arquivo, e o que está lá no fundo
  read_file("dados.json")        # Ok(o texto para dar a parse_json), ou Err(motivo)
  dig(dados ["user" "age"])      # Some(36), ou None se faltar um deles

Um campo que pode faltar, ou ser null (null é lido como None)
  match get(dados "age")
    None | Some(None) -> 0
    Some(age) -> age
  end"#,
        ),
        ("A file of the folder above: `use ../model`, then `model.name`.", "Um arquivo da pasta de cima: `use ../modelo`, depois `modelo.nome`."),
        (
            r#"Change one field: a value of your type is built again, with its constructor
  type Item = Item(name qty)
  i = Item("pen" 1)
  i = Item(i.name 2)

Use a record for data whose fields change ({..item qty: 2}), and a type when
a value has several possible shapes."#,
            r#"Mudar um campo: um valor do seu tipo é criado de novo, com o seu construtor
  type Item = Item(name qty)
  i = Item("caneta" 1)
  i = Item(i.name 2)

Use um registro para dados cujos campos mudam ({..item qty: 2}), e um tipo
quando um valor pode ter várias formas."#,
        ),
        (
            r#"Start empty, then add
  counts = dict()                 # {} is an empty record, not a dict
  counts = put(counts "a" 1)
  unwrap_or(get(counts "b") 0)    # 0: the value, or this one if it is missing"#,
            r#"Começar do zero, depois adicionar
  contagens = dict()              # {} é um registro vazio, não um dicionário
  contagens = put(contagens "a" 1)
  unwrap_or(get(contagens "b") 0) # 0: o valor, ou este se ele faltar"#,
        ),
        (
            r#"Compare and sort
  days_between(a b) > 0           # b is after a
  sort_by(dates format_date)      # from the oldest to the newest"#,
            r#"Comparar e ordenar
  days_between(a b) > 0           # b vem depois de a
  sort_by(datas format_date)      # da mais antiga à mais recente"#,
        ),
        (
            r#"Sort records by one of their fields
  sort_by(people fn(p) = p.age)   # sort_by_desc: from the largest"#,
            r#"Ordenar registros por um dos seus campos
  sort_by(pessoas fn(p) = p.idade)  # sort_by_desc: a partir do maior"#,
        ),
        (
            r#"Divide
  7 / 2                          # 3.5: always a Float
  7 // 2   7 % 2                 # 3   1: in whole numbers, and what is left"#,
            r#"Dividir
  7 / 2                          # 3.5: sempre um Float
  7 // 2   7 % 2                 # 3   1: em números inteiros, e o resto"#,
        ),
        (
            r#"Sort with a function
  a.sort((x, y) => x.age - y.age)   sort_by(a fn(x) = x.age)"#,
            r#"Ordenar com uma função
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
            r#"Algumas funções dão uma Option, `Some(valor)` ou `None` (first, last, find, get,
index_of), ou um Result, `Ok(valor)` ou `Err(motivo)` (parse_int, read_file).
Tire o valor de dentro antes de usá-lo:
Errado:  parse_int("3") * 2
Certo:   unwrap_or(parse_int("3") 0) * 2     (0 depois de uma falha)
Certo:   match parse_int("3")                (os dois casos)
           Ok(n) -> print(n * 2)
           Err(motivo) -> print(motivo)
         end
Em uma função, `parse_int(t)?` pega o valor, ou devolve o Err na hora."#,
        ),
        (
            r#"A range includes its end, so `0..len(xs)` goes one position too far:
Wrong:   for i in 0..len(xs) do print(xs[i])
Right:   for i in 0..len(xs) - 1 do print(xs[i])
Simpler: for x in xs do print(x)"#,
            r#"Um intervalo inclui o seu fim, então `0..len(xs)` vai uma posição longe demais:
Errado:  for i in 0..len(xs) do print(xs[i])
Certo:   for i in 0..len(xs) - 1 do print(xs[i])
Mais simples: for x in xs do print(x)"#,
        ),
        (
            r#"To read every line until the end, use `input_lines()`: it gives
`Ok(list of lines)`."#,
            r#"Para ler todas as linhas até o fim, use `input_lines()`: ela dá
`Ok(lista das linhas)`."#,
        ),
        (
            r#"Decimal numbers are written with a point. To accept a comma too ("45,50"):
  float(replace(t "," "."))"#,
            r#"Os números decimais se escrevem com ponto. Para aceitar também a vírgula
("45,50"):
  float(replace(t "," "."))"#,
        ),
        // break, continue, default values, parts of values
        ("{} cannot be a key of a dict", "{} não pode ser uma chave de um dicionário"),
        ("this file uses `{s}` as a name: give that name another one, then `{s}` alone on its line is about the loop", "este arquivo usa `{s}` como nome: troque esse nome, e então `{s}` sozinho na sua linha vale para o laço"),
        ("write `{s}` on its own line, or after `then`: `if x > 3 then {s}`", "escreva `{s}` na sua própria linha, ou depois de `then`: `if x > 3 then {s}`"),
        ("`{s}` can only be used in a loop", "`{s}` só pode ser usado em um laço"),
        ("no loop around it", "nenhum laço em volta"),
        ("a function given to `each` or `map` cannot stop it: use a loop, which `break` leaves:\n  for x in xs do\n    if x > 3 then break\n    print(x)\n  end", "uma função dada a `each` ou a `map` não pode pará-lo: use um laço, do qual `break` sai:\n  for x in xs do\n    if x > 3 then break\n    print(x)\n  end"),
        ("in a function given to `each` or `map`, `return` goes on to the next element; or use a loop:\n  for x in xs do\n    if x > 3 then continue\n    print(x)\n  end", "em uma função dada a `each` ou a `map`, `return` passa para o próximo elemento; ou use um laço:\n  for x in xs do\n    if x > 3 then continue\n    print(x)\n  end"),
        ("to leave the function, use `return`", "para sair da função, use `return`"),
        ("write it in the body of a `for` or of a `while`; elsewhere, put what may not run in an `if`", "escreva-o no corpo de um `for` ou de um `while`; em outro lugar, coloque em um `if` o que pode não ser executado"),
        ("a part of a text cannot get a new value", "uma parte de um texto não pode receber um novo valor"),
        ("another user made it", "outro usuário a criou"),
        ("`{f}`: a HEAD request has no body: remove the option `body`, or use another method", "`{f}`: uma requisição HEAD não tem corpo: tire a opção `body`, ou use outro método"),
        ("{how}: {said}", "{how}: {said}"),
        ("`{name}` was not finished in time, but could not be stopped: it goes on (it became a program of another user)", "`{name}` não terminou a tempo, mas não pôde ser parado: ele continua (tornou-se um programa de outro usuário)"),
        ("`cd` is a command of the shell, not a program: to start a program in another folder, give the option `folder`: run(\"ls\" {{folder: \"/tmp\"}})", "`cd` é um comando do shell, não um programa: para iniciar um programa em outra pasta, dê a opção `folder`: run(\"ls\" {{folder: \"/tmp\"}})"),
        ("file not found: `{name}` in the folder {folder}: give its full path, or its folder with the option `folder`", "arquivo não encontrado: `{name}` na pasta {folder}: dê o seu caminho completo, ou a sua pasta com a opção `folder`"),
        (" (signal {n})", " (sinal {n})"),
        ("`{name}` changes while it is compiled: run it again", "`{name}` muda enquanto é compilado: execute-o de novo"),
        ("to write a text, use `write_file(path text)`", "para escrever um texto, use `write_file(caminho texto)`"),
        ("the new value of `{s}` is lost at the next turn of the loop", "o novo valor de `{s}` se perde na volta seguinte do laço"),
        ("`{s}` is a name of its own; to change `{xs}` itself, write:\n  {code}", "`{s}` é um nome à parte; para mudar `{xs}`, escreva:\n  {code}"),
        ("`{s}` is a name of its own: what the loop goes through stays as it is. Change it by its index, like `xs[i]{part}`, or build a new list with `map`", "`{s}` é um nome à parte: o que o laço percorre fica como está. Mude-o pelo índice, como `xs[i]{part}`, ou construa uma lista nova com `map`"),
        ("a function cannot change `{target}`, a name of its own: change the list, in a loop:\n  {code}", "uma função não pode mudar `{target}`, um nome dela: mude a lista, em um laço:\n  {code}"),
        ("a pattern gives new names, it changes no part of a value: change each part on its own line, like `xs[0] = 9`", "um padrão dá nomes novos, não muda uma parte de um valor: mude cada parte na sua própria linha, como `xs[0] = 9`"),
        ("for keys that are not texts, use a dict: start with `dict()`, not `{{}}` (an empty record)", "para chaves que não são textos, use um dicionário: comece com `dict()`, não com `{{}}` (um registro vazio)"),
        ("a part of a value of type `{ty}` cannot get a new value", "uma parte de um valor do tipo `{ty}` não pode receber um novo valor"),
        ("a part of {shown} cannot get a new value", "uma parte de {shown} não pode receber um novo valor"),
        ("no function changes a list: take the last element, then keep the rest:\n  {x} = {list}[-1]\n  {list} = remove_at({list} -1)", "nenhuma função muda uma lista: pegue o último elemento e depois guarde o resto:\n  {x} = {list}[-1]\n  {list} = remove_at({list} -1)"),
        ("no function changes a list: take the first element, then keep the rest:\n  {x} = {list}[0]\n  {list} = drop({list} 1)", "nenhuma função muda uma lista: pegue o primeiro elemento e depois guarde o resto:\n  {x} = {list}[0]\n  {list} = drop({list} 1)"),
        ("{min} or {max} arguments", "{min} ou {max} argumentos"),
        ("`{s}` is written alone: it gives no value", "`{s}` se escreve sozinho: não dá nenhum valor"),
        ("`{name}` has several definitions: none of them can give a parameter a default value", "`{name}` tem várias definições: nenhuma delas pode dar um valor padrão a um parâmetro"),
        ("a default value", "um valor padrão"),
        ("another definition of `{name}`", "outra definição de `{name}`"),
        ("keep one definition, and choose the case in it with `match`; or give the other definitions another name", "deixe uma só definição e escolha o caso dentro dela com `match`; ou dê outro nome às outras definições"),
        ("a name of another file", "um nome de outro arquivo"),
        ("only a part of a name can get a new value", "só uma parte de um nome pode receber um novo valor"),
        ("a part of a name gets a value alone, on its own line: `p.x = 3`", "uma parte de um nome recebe um valor sozinha, na sua própria linha: `p.x = 3`"),
        ("a parameter without a default value cannot follow one that has a default value", "um parâmetro sem valor padrão não pode vir depois de um que tem valor padrão"),
        ("every call must give this one", "cada chamada deve dar este"),
        ("write the parameters that every call gives first: `fn greet(name greeting = \"Hello\") = ...`", "escreva primeiro os parâmetros que cada chamada dá: `fn greet(name greeting = \"Olá\") = ...`"),
        ("only a name can have a default value", "só um nome pode ter um valor padrão"),
        ("give the parameter a name, then take it apart in the function:\n  fn first(xs = [1 2])\n    [x ..] = xs\n    x\n  end", "dê um nome ao parâmetro e depois decomponha-o na função:\n  fn first(xs = [1 2])\n    [x ..] = xs\n    x\n  end"),
        ("nothing can follow `{s}`", "nada pode vir depois de `{s}`"),
        ("write the condition first: `if {test} then {s}`", "escreva primeiro a condição: `if {test} then {s}`"),
        ("write the condition first: `if x > 3 then {s}`", "escreva primeiro a condição: `if x > 3 then {s}`"),
        ("to keep a value, give it to a name first, then write `{s}` alone on its line; to give the result of a function, use `return value`", "para guardar um valor, dê-o primeiro a um nome e depois escreva `{s}` sozinho na sua linha; para dar o resultado de uma função, use `return valor`"),
        ("`+=` changes a name or a part of one: `total += 1`, `scores[0] += 1`, `person.age += 1`", "`+=` muda um nome ou uma parte dele: `total += 1`, `scores[0] += 1`, `person.age += 1`"),
        ("a call or a value written in the code is not changed: give it a name first, then change this name:\n  x = {code}\n  x{part} {op}= ...", "uma chamada ou um valor escrito no código não muda: dê-lhe primeiro um nome e depois mude esse nome:\n  x = {code}\n  x{part} {op}= ..."),
        ("no function changes a list: take an element, then keep the rest:\n  x = xs[0], then xs = drop(xs 1)            for the first\n  x = xs[-1], then xs = remove_at(xs -1)     for the last", "nenhuma função muda uma lista: pegue um elemento e depois guarde o resto:\n  x = xs[0], depois xs = drop(xs 1)            para o primeiro\n  x = xs[-1], depois xs = remove_at(xs -1)     para o último"),
        ("to give a new value, write `=`: `x = 3` for a name, `p.age = 37` or `xs[0] = 9` for a part of its value", "para dar um novo valor, escreva `=`: `x = 3` para um nome, `p.age = 37` ou `xs[0] = 9` para uma parte do seu valor"),
        ("to add an element at the end of a list, use `{xs} += [x]`", "para acrescentar um elemento no fim de uma lista, use `{xs} += [x]`"),
        ("a text is changed as a whole, for example `s = replace(s \"old\" \"new\")`", "um texto muda por inteiro, por exemplo `s = replace(s \"velho\" \"novo\")`"),
        ("the parts that can get a new value are the elements of a list, the fields of a record and the keys of a dict", "as partes que podem receber um novo valor são os elementos de uma lista, os campos de um registro e as chaves de um dicionário"),
        ("a dict has no fields", "um dicionário não tem campos"),
        ("write its key in brackets: `{d}[\"{name}\"]`", "escreva a chave entre colchetes: `{d}[\"{name}\"]`"),
        ("Leaves the nearest loop at once: the program goes on after its `end`. Written alone, on its line or after `then`: `if x > 3 then break`. It gives no value. Outside of a loop, `break` is a name like any other.", "Sai na hora do laço mais próximo: o programa continua depois do seu `end`. Escreve-se sozinho, na sua linha ou depois de `then`: `if x > 3 then break`. Não dá nenhum valor. Fora de um laço, `break` é um nome como qualquer outro."),
        ("Goes on at once with the next turn of the nearest loop: the rest of the body does not run this time. Written alone, on its line or after `then`: `if x < 0 then continue`. It gives no value. Outside of a loop, `continue` is a name like any other.", "Passa na hora para a volta seguinte do laço mais próximo: o resto do corpo não é executado desta vez. Escreve-se sozinho, na sua linha ou depois de `then`: `if x < 0 then continue`. Não dá nenhum valor. Fora de um laço, `continue` é um nome como qualquer outro."),
        // Rythme 4.1: other programs, files, watching
        ("The command:", "O comando:"),
        ("the folder {to} already exists: give the name of a new folder", "a pasta {to} já existe: dê o nome de uma pasta nova"),
        ("{to} is a folder: write {inside}", "{to} é uma pasta: escreva {inside}"),
        ("{to} already exists, and it is a file, not a folder", "{to} já existe, e é um arquivo, não uma pasta"),
        ("{to} is inside the folder {from}: a folder cannot go into itself", "{to} está dentro da pasta {from}: uma pasta não pode ir para dentro de si mesma"),
        ("{shown} is neither a file nor a folder", "{shown} não é nem um arquivo nem uma pasta"),
        ("{from} and {to} are the same file: nothing was moved", "{from} e {to} são o mesmo arquivo: nada foi movido"),
        ("{from} was copied to {to}, but the old one could not be deleted", "{from} foi copiado para {to}, mas o antigo não pôde ser apagado"),
        ("{folder} is a file, not a folder", "{folder} é um arquivo, não uma pasta"),
        ("`write_bytes` needs a list of bytes, whole numbers from 0 to 255, but it holds {}", "`write_bytes` precisa de uma lista de bytes, números inteiros de 0 a 255, mas ela contém {}"),
        ("`{f}` needs a method, like \"PUT\", \"PATCH\" or \"DELETE\", not \"{method}\"", "`{f}` precisa de um método, como \"PUT\", \"PATCH\" ou \"DELETE\", não \"{method}\""),
        ("`{f}`: the option `body` is a text, not {got}", "`{f}`: a opção `body` é um texto, não {got}"),
        ("to send a value as JSON: `body: to_json(value)`", "para enviar um valor em JSON: `body: to_json(valor)`"),
        ("`{name}` answered nothing: it must print one value in JSON", "`{name}` não respondeu nada: ele deve mostrar um valor em JSON"),
        (
            r#"`{name}` did not answer in JSON: {why}
it printed: {got}"#,
            r#"`{name}` não respondeu em JSON: {why}
ele mostrou: {got}"#,
        ),
        ("`{f}` is not available in the browser: a program here cannot start another one. Run it on your computer: rythme file.ry", "`{f}` não está disponível no navegador: aqui um programa não pode iniciar outro. Execute-o no seu computador: rythme arquivo.ry"),
        ("`{f}` is not available in the sandbox: a program run by a tool (`--sandbox`) cannot start another one. Run it yourself: rythme file.ry", "`{f}` não está disponível na sandbox: um programa executado por uma ferramenta (`--sandbox`) não pode iniciar outro. Execute-o você mesmo: rythme arquivo.ry"),
        ("a quote is never closed in the command: {s}", "uma aspa nunca é fechada no comando: {s}"),
        ("`{f}`: the command is a list of texts, but it holds {}", "`{f}`: o comando é uma lista de textos, mas ela contém {}"),
        ("the program, then each of its arguments: [\"git\" \"log\" \"-3\"]", "o programa, depois cada um dos seus argumentos: [\"git\" \"log\" \"-3\"]"),
        ("`{f}` needs a command, a text or a list of texts, not {got}", "`{f}` precisa de um comando, um texto ou uma lista de textos, não {got}"),
        ("for example: `{f}(\"git log -3\")` or `{f}([\"git\" \"log\" \"-3\"])`", "por exemplo: `{f}(\"git log -3\")` ou `{f}([\"git\" \"log\" \"-3\"])`"),
        ("the command is empty: it starts with the name of a program", "o comando está vazio: ele começa com o nome de um programa"),
        ("a command cannot hold the character number 0", "um comando não pode conter o caractere número 0"),
        ("no shell reads the command, so `{word}` is plain text here; to use one, write: {write}", "nenhum shell lê o comando, então `{word}` é aqui um simples texto; para usar um, escreva: {write}"),
        ("`{f}`: the option `{name}` is {wanted}, not {got}", "`{f}`: a opção `{name}` é {wanted}, não {got}"),
        ("a number of seconds", "um número de segundos"),
        ("`{f}`: the option `seconds` is a number above 0, not {n}", "`{f}`: a opção `seconds` é um número acima de 0, não {n}"),
        ("a record or a dict of texts", "um registro ou um dicionário de textos"),
        ("`{f}`: `{k}` cannot be the name of an environment variable", "`{f}`: `{k}` não pode ser o nome de uma variável de ambiente"),
        ("`{f}` has no option `{name}`", "`{f}` não tem a opção `{name}`"),
        ("its options are: {list}", "as opções são: {list}"),
        ("`{name}` stopped with the code {code}", "`{name}` parou com o código {code}"),
        ("`{name}` was stopped by the system{}", "`{name}` foi parado pelo sistema{}"),
        ("what `{name}` wrote is not a text (UTF-8): make it write a file, then read it with `read_bytes`", "o que `{name}` escreveu não é um texto (UTF-8): faça-o escrever um arquivo e leia-o com `read_bytes`"),
        ("`{name}` was stopped: it wrote more than {mb} MB", "`{name}` foi parado: escreveu mais de {mb} MB"),
        ("`{name}` needs {lang}, which is not installed on this computer (program not found: `{program}`)", "`{name}` precisa de {lang}, que não está instalado neste computador (programa não encontrado: `{program}`)"),
        ("cannot start `{name}`: to run a program of this folder, write `./{name}`", "impossível iniciar `{name}`: para iniciar um programa desta pasta, escreva `./{name}`"),
        ("program not found: `{name}` (is it installed on this computer?)", "programa não encontrado: `{name}` (ele está instalado neste computador?)"),
        ("permission denied: `{name}` is not a program that can be started", "permissão negada: `{name}` não é um programa que se possa iniciar"),
        ("cannot start `{name}`: {e}", "impossível iniciar `{name}`: {e}"),
        ("`{name}` was stopped: it was not finished after {seconds} seconds", "`{name}` foi parado: não tinha terminado depois de {seconds} segundos"),
        ("no folder to keep the compiled `{name}`: the variable HOME is not set", "nenhuma pasta para guardar `{name}` compilado: a variável HOME não está definida"),
        ("cannot write the compiled `{name}` in `{shown}`: {e}", "impossível escrever `{name}` compilado em `{shown}`: {e}"),
        ("`{name}` does not compile: {said}", "`{name}` não compila: {said}"),
        ("`{name}` was stopped: the time was over before the end of its compilation", "`{name}` foi parado: o tempo acabou antes do fim da compilação"),
        ("`{word}` is plain text in a command", "`{word}` é um simples texto em um comando"),
        ("to ask something to the user, write `input(\"Your name? \")`; `ask` asks another program", "para perguntar algo ao usuário, escreva `input(\"Seu nome? \")`; `ask` pergunta a outro programa"),
        ("`--watch` cannot be used with `--format json`: the program runs again and again", "`--watch` não pode ser usado com `--format json`: o programa roda de novo e de novo"),
        ("`--watch` needs a file: the standard input cannot change", "`--watch` precisa de um arquivo: a entrada padrão não pode mudar"),
        ("cannot start the program: {e}", "impossível iniciar o programa: {e}"),
        (
            r#"
Watching {n} file(s): the program runs again when one changes (Ctrl+C to stop)."#,
            r#"
Observando {n} arquivo(s): o programa roda de novo quando um deles muda (Ctrl+C para parar)."#,
        ),
        (
            r#"
── {names} changed: running again ──
"#,
            r#"
── {names} mudou: nova execução ──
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
            r#"COM OUTRAS LINGUAGENS

Rythme inicia programas escritos em qualquer linguagem, e eles iniciam os de
Rythme.

run(comando opcoes) inicia um programa e espera: Ok(o que ele escreveu) ou
Err(mensagem). Um arquivo .py .go .rs .sh .js .rb ou .ry é iniciado com a sua
linguagem, que deve estar instalada (um arquivo Rust é compilado uma vez e
depois guardado).
  run("git log -3")                    # um texto, cortado nos espaços
  run(["python3" "plot.py" "my data.csv"])   # ou uma lista: cada argumento como está
  run("plot.py" {seconds: 10})         # parado depois de 10 segundos
  run("make" {folder: "site" env: {MODE: "test"} live: true})
  run(["sh" "-c" "ls | wc -l"])        # | > * $X precisam de um shell: diga qual

ask(comando valor opcoes) envia um valor em JSON ao programa, pela entrada
padrão dele, e lê o valor que ele mostra em JSON: Ok(valor) ou Err(por quê).
  ask("mean.py" [2 4 6])               # Ok(4.0)

O outro lado: o mesmo programinha, em cinco linguagens.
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

O programa só mostra a sua resposta na saída padrão; as mensagens dele vão para
a saída de erros, que você vê. Um código diferente de 0 dá um Err.

A partir de outra linguagem, um programa Rythme é um comando como outro qualquer:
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

Para trocar arquivos em vez disso: read_file, csv_parse, read_bytes (rythme
help system). No playground e na sandbox, run e ask dão um Err."#,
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
            r#"W014 — Um comando escrito para um shell

`run` e `ask` iniciam um programa eles mesmos, sem shell: `|`, `>`, `&&` ou
`$HOME` são então simples textos, dados ao programa como estão. Assim, um texto
que vem de outro lugar nunca pode iniciar nada sozinho.

Errado:  run("ls | wc -l")              # W014: `ls` procura um arquivo chamado `|`
Certo:   run(["sh" "-c" "ls | wc -l"])  # um shell lê o comando
Ou faça em Rythme:
         len(unwrap(list_folder(".")))
         unwrap(write_file("list.txt" unwrap(run("ls"))))

Para dar de propósito um caractere desses ao programa, coloque-o entre aspas,
ou escreva o comando como lista: run("grep '|' a.txt"), run(["grep" "|" "a.txt"])."#,
        ),
        ("Copies a file, or a folder with all that it holds: `Ok(())` or `Err(message)`. Onto a file that already exists, it replaces its content, as `write_file` does; a folder is only copied to a new place.", "Copia um arquivo, ou uma pasta com tudo o que ela contém: `Ok(())` ou `Err(message)`. Sobre um arquivo que já existe, substitui o conteúdo, como `write_file`; uma pasta só é copiada para um lugar novo."),
        ("Moves a file or a folder, or gives it another name, also from one disk to another: `Ok(())` or `Err(message)`. A file that already exists there is replaced, as with `write_file`; a folder only goes to a new place. When it fails, the file is still where it was.", "Move um arquivo ou uma pasta, ou lhe dá outro nome, também de um disco para outro: `Ok(())` ou `Err(message)`. Um arquivo que já existe lá é substituído, como com `write_file`; uma pasta só vai para um lugar novo. Quando falha, o arquivo continua onde estava."),
        ("The paths of the files of a folder, and of all the folders inside it, whose name fits the pattern, in alphabetical order: `Ok(list of texts)` or `Err(message)`. In the pattern, `*` stands for any characters and `?` for one. A pattern with `/` is about the whole path inside the folder, where `**` stands for any folders: `\"src/**/*.ry\"`. Links to folders are not followed.", "Os caminhos dos arquivos de uma pasta, e de todas as pastas dentro dela, cujo nome corresponde ao padrão, em ordem alfabética: `Ok(lista de textos)` ou `Err(message)`. No padrão, `*` representa quaisquer caracteres e `?` um só. Um padrão com `/` diz respeito ao caminho inteiro dentro da pasta, onde `**` representa quaisquer pastas: `\"src/**/*.ry\"`. Os links para pastas não são seguidos."),
        ("Reads any file, even one that is not a text (an image, a sound...), as its bytes: `Ok(list of whole numbers from 0 to 255)`, or `Err(message)`.", "Lê qualquer arquivo, mesmo um que não é um texto (uma imagem, um som...), como seus bytes: `Ok(lista de números inteiros de 0 a 255)`, ou `Err(message)`."),
        ("Writes a list of bytes (whole numbers from 0 to 255) in a file, replacing its content: `Ok(())` or `Err(message)`. `bytes(text)` gives the bytes of a text.", "Escreve uma lista de bytes (números inteiros de 0 a 255) em um arquivo, substituindo o conteúdo: `Ok(())` ou `Err(message)`. `bytes(texto)` dá os bytes de um texto."),
        ("The folder where the program was started, where relative paths begin: `Ok(path)` or `Err(message)`.", "A pasta onde o programa foi iniciado, onde começam os caminhos relativos: `Ok(caminho)` ou `Err(message)`."),
        ("Creates a new empty folder for temporary files, that only you can open: `Ok(path)` or `Err(message)`. It is in the temporary folder of the system, which empties it some day.", "Cria uma pasta nova e vazia para arquivos temporários, que só você pode abrir: `Ok(caminho)` ou `Err(message)`. Ela fica na pasta temporária do sistema, que a esvazia um dia."),
        ("Starts another program and waits for its end: `Ok(what it wrote)`, without the last line break, or `Err(message)` when it cannot start or fails (a code other than 0). The command is a text, cut at its spaces, or a list: the program, then each argument as it is. No shell reads it: `|`, `>` or `*` are plain text. A script in Python, Go, Rust, Shell, JavaScript, Ruby or Rythme is started by the name of its file. The options are a record: `input` (a text to read), `folder`, `env` (variables to add), `seconds` (stops it after this time) and `live: true` (it writes straight on the screen, and the result is `Ok(\"\")`). See `rythme help other_languages`.", "Inicia outro programa e espera o fim dele: `Ok(o que ele escreveu)`, sem a última quebra de linha, ou `Err(message)` quando ele não pode ser iniciado ou falha (um código diferente de 0). O comando é um texto, cortado nos espaços, ou uma lista: o programa, depois cada argumento como está. Nenhum shell o lê: `|`, `>` ou `*` são simples textos. Um script em Python, Go, Rust, Shell, JavaScript, Ruby ou Rythme é iniciado pelo nome do seu arquivo. As opções são um registro: `input` (um texto para ler), `folder`, `env` (variáveis a acrescentar), `seconds` (para-o depois desse tempo) e `live: true` (ele escreve direto na tela, e o resultado é `Ok(\"\")`). Veja `rythme help other_languages`."),
        ("Asks another program, in any language: starts it as `run` does, sends it the value in JSON on its standard input, and reads the value that it prints in JSON: `Ok(value)` or `Err(message)`. The options are a record: `folder`, `env` and `seconds`, as for `run`. `rythme help other_languages` shows the other side in Python, Go, Rust, Shell and JavaScript.", "Pergunta a outro programa, em qualquer linguagem: inicia-o como `run`, envia-lhe o valor em JSON pela entrada padrão e lê o valor que ele mostra em JSON: `Ok(valor)` ou `Err(message)`. As opções são um registro: `folder`, `env` e `seconds`, como em `run`. `rythme help other_languages` mostra o outro lado em Python, Go, Rust, Shell e JavaScript."),
        ("Sends a request with any method (PUT, PATCH, DELETE...) and gives `Ok(text of the answer)` or `Err(message)`, like `http_get`. The options are a record: `headers`, a record of texts, and `body`, a text. A redirection is followed only for GET, HEAD and POST.", "Envia uma requisição com qualquer método (PUT, PATCH, DELETE...) e dá `Ok(texto da resposta)` ou `Err(message)`, como `http_get`. As opções são um registro: `headers`, um registro de textos, e `body`, um texto. Um redirecionamento só é seguido com GET, HEAD e POST."),
        ("`{out_shown}` is not an ordinary file (it is a device, a pipe or a socket): choose another name with `-o`", "`{out_shown}` não é um arquivo comum (é um dispositivo, um pipe ou um socket): escolha outro nome com `-o`"),
        ("`{name}` was stopped: it was not finished after 1 second", "`{name}` foi parado: não tinha terminado depois de 1 segundo"),
        ("the program was stopped after 1 second: it may never end (a recursion without a base case?)", "o programa foi interrompido após 1 segundo: talvez ele nunca termine (uma recursão sem caso base?)"),
        (r#"  facile          install Facile, the web framework, beside rythme
  --version TAG   with facile: this version, like v0.2.0 (without it, the latest)
  --dir FOLDER    with facile: in this folder
  Alone, at the root of a project: what [dependencies] of rythme.toml asks for."#, r#"  facile          instalar o Facile, o framework web, ao lado do rythme
  --version TAG   com facile: esta versão, como v0.2.0 (sem ela, a mais recente)
  --dir PASTA     com facile: nesta pasta
  Sozinho, na raiz de um projeto: o que [dependencies] do rythme.toml pede."#),
        ("`{p}` is not a Rythme file: in the sandbox (`--sandbox`), `use` reads only files that end with `.ry`", "`{p}` não é um arquivo Rythme: no ambiente isolado (`--sandbox`), `use` só lê arquivos que terminam em `.ry`"),
        ("run the program yourself: rythme file.ry", "rode você mesmo o programa: rythme arquivo.ry"),
        ("`{wanted}` is not a version of Rythme", "`{wanted}` não é uma versão do Rythme"),
        ("`rythme` is the oldest version that can run the project: `rythme = \"4.1\"`", "`rythme` é a versão mais antiga que pode rodar o projeto: `rythme = \"4.1\"`"),
        ("this project needs Rythme {wanted} or newer, and this is Rythme {version}", "este projeto precisa do Rythme {wanted} ou mais recente, e este é o Rythme {version}"),
        ("`rythme upgrade` says how to install the latest version", "`rythme upgrade` diz como instalar a versão mais recente"),
        ("which file? Example: rythme verify hello.ry", "que ficheiro? Exemplo: rythme verify ola.ry"),
        ("the divisor is not 0", "o divisor não é 0"),
        ("there is a value", "há um valor"),
        ("the index or the key exists", "o índice ou a chave existe"),
        ("by the integer rules", "pelas regras dos inteiros"),
        ("by the rules of numbers", "pelas regras dos números"),
        ("the rules of numbers", "as regras dos números"),
        ("the integer rules", "as regras dos inteiros"),
        ("false with {v}", "falso com {v}"),
        ("false each time", "falso sempre"),
        ("the type of `{s}` is not written: `{s}: Int`?", "o tipo de `{s}` não está escrito: `{s}: Int`?"),
        ("no proof found", "nenhuma prova encontrada"),
        ("called through a value, with arguments not known here", "chamada através de um valor, com argumentos desconhecidos aqui"),
        ("this code is never reached, or too complex to follow", "este código nunca é alcançado, ou é demasiado complexo para seguir"),
        ("nothing uses it in this file", "nada a usa neste ficheiro"),
        ("it depends on a value not known here", "depende de um valor desconhecido aqui"),
        ("it uses other files", "usa outros ficheiros"),
        ("a `while` may never end", "um `while` pode nunca terminar"),
        ("what `{s}` does is not known here", "não se sabe aqui o que `{s}` faz"),
        ("it calls a function that is not known here", "chama uma função desconhecida aqui"),
        ("`{s}` calls itself", "`{s}` chama-se a si própria"),
        (
            r#"    relying on: {}
"#,
            r#"    com base em: {}
"#,
        ),
        (
            r#"    true in the {} cases tried
"#,
            r#"    verdadeiro nos {} casos experimentados
"#,
        ),
        (
            r#"
Relies on, not proved: {rules}, the compiler, the virtual machine (TESTED); the types written in the code
Leaves out: the other errors that stop a program, its time and its memory
"#,
            r#"
Baseia-se nisto, sem o ter provado: {rules}, o compilador, a máquina virtual (TESTED); os tipos escritos no código
Deixa de fora: os outros erros que param um programa, o seu tempo e a sua memória
"#,
        ),
        ("`{name}` has several definitions: a promise needs a function with only one", "`{name}` tem várias definições: uma promessa precisa de uma função com uma só"),
        ("a promise", "uma promessa"),
        ("keep one definition, and choose the case in it with `match`", "deixe uma só definição, e escolha o caso dentro dela com `match`"),
        ("`{word}` goes at the top of a loop", "`{word}` vai no início de um ciclo"),
        ("`{word}` goes at the top of a function", "`{word}` vai no início de uma função"),
        ("move this line up, before the others", "suba esta linha, antes das outras"),
        (
            r#"write it on the line after the name of the function:
  fn half(n)
    requires n % 2 == 0
    n // 2
  end"#,
            r#"escreva-a na linha a seguir ao nome da função:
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
            r#"escreva-a na linha a seguir ao nome da função:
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
            r#"escreva-a na linha a seguir a `do`:
  for x in xs do
    invariant total >= 0
    total += x * x
  end"#,
        ),
        ("in `ensures`, `result` is the result of the function: a parameter cannot have this name", "em `ensures`, `result` é o resultado da função: um parâmetro não pode ter este nome"),
        ("which `result` is it?", "qual `result` é?"),
        ("give the parameter another name", "dê outro nome ao parâmetro"),
        ("`where` needs a type with only one constructor: this one has {}", "`where` precisa de um tipo com um só construtor: este tem {}"),
        ("give this constructor a type of its own: `type Age = Age(value: Int) where value >= 0`", "dê a este construtor um tipo próprio: `type Age = Age(value: Int) where value >= 0`"),
        ("a constructor", "um construtor"),
        ("an `invariant` is also checked when the loop ends, where `{s}` has no value", "um `invariant` também é verificado quando o ciclo termina, onde `{s}` não tem valor"),
        ("speak of what the loop changes: a total, a list being built...", "fale do que o ciclo muda: um total, uma lista em construção..."),
        ("the condition of `{}` only computes a value: this cannot be in it", "a condição de `{}` só calcula um valor: isto não pode estar nela"),
        ("compute the value in the function, and write here a simple condition: `n > 0`, `len(xs) > 0`", "calcule o valor na função, e escreva aqui uma condição simples: `n > 0`, `len(xs) > 0`"),
        ("a condition gives no name a value: `if` and `match` are enough", "uma condição não dá um valor a nenhum nome: `if` e `match` chegam"),
        ("`{s}` checks this condition itself: speak of its fields", "`{s}` verifica ele próprio esta condição: fale dos seus campos"),
        ("the condition of a type only speaks of its fields, not of `{s}`", "a condição de um tipo só fala dos seus campos, não de `{s}`"),
        ("write the value itself in the condition", "escreva o próprio valor na condição"),
        ("the condition of `{word}` only computes a value: `{name}` does something else", "a condição de `{word}` só calcula um valor: `{name}` faz outra coisa"),
        ("a program does the same thing with and without its promises", "um programa faz a mesma coisa com e sem as suas promessas"),
        ("the condition of `{word}` only calls functions of the language: `{s}` is not one", "a condição de `{word}` só chama funções da linguagem: `{s}` não é uma delas"),
        ("write the condition itself here, with `and`, `or`, `len`, `all`...", "escreva aqui a própria condição, com `and`, `or`, `len`, `all`..."),
        ("say which promises of a program (requires, ensures...) are proved", "dizer que promessas de um programa (requires, ensures...) estão provadas"),
        (
            r#"  --format json   the report as JSON, for tools and AI assistants
  Nothing of the program is run, but its functions that only compute, on a few
  values. PROVED: true each time. CHECKED: looked at while the program runs,
  which stops when it is false. BROKEN: a case where it is false was found.
  Exit code: 1 when a promise is BROKEN, or when the file has errors."#,
            r#"  --format json   o relatório em JSON, para ferramentas e assistentes de IA
  Nada do programa é executado, exceto as suas funções que só calculam, com
  alguns valores. PROVED: verdadeira sempre. CHECKED: vista enquanto o programa
  corre, que para se ela for falsa. BROKEN: foi encontrado um caso falso.
  Código de saída: 1 se uma promessa for BROKEN, ou se o ficheiro tiver erros."#,
        ),
        (
            r#"{}{}
  A constructor of the type `{}`.
"#,
            r#"{}{}
  Um construtor do tipo `{}`.
"#,
        ),
        ("this promise is broken", "esta promessa não é cumprida"),
        ("called here, with {v}", "chamada aqui, com {v}"),
        ("`{name}` requires `{text}`", "`{name}` requer `{text}`"),
        ("change what this call gives, or the promise", "mude o que esta chamada dá, ou a promessa"),
        ("`{name}` ensures `{text}`", "`{name}` garante `{text}`"),
        ("false here, with {v}", "falso aqui, com {v}"),
        ("the mistake is in `{name}`, or in what it promises, not in the call", "o erro está em `{name}`, ou no que promete, não na chamada"),
        ("this loop does not keep `{text}`", "este ciclo não mantém `{text}`"),
        ("an `invariant` is true before each turn of the loop, and when it ends", "um `invariant` é verdadeiro antes de cada volta do ciclo, e quando ele termina"),
        ("made here, with {v}", "criado aqui, com {v}"),
        ("made here", "criado aqui"),
        ("the condition of the type", "a condição do tipo"),
        ("check the value before making it: `if {text} then {name}(...) else ...`", "verifique o valor antes de o criar: `if {text} then {name}(...) else ...`"),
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
            r#"PROMESSAS

O que uma função precisa e o que dá pode ser escrito no código, e verificado.
Nada disto é obrigatório: um programa sem promessas funciona da mesma maneira.

O que a função precisa, e como é o seu resultado: no início do seu corpo.
  fn half(n: Int) -> Int
    requires n % 2 == 0
    ensures result * 2 == n
    n // 2
  end
  print(half(4))         # 2
  # half(3) para com E029, e mostra a chamada que deu 3

`requires` fala dos parâmetros. `ensures` fala dos parâmetros, tal como a
chamada os deu, e de `result`, o que a função dá.

O que continua verdadeiro num ciclo: no início de um ciclo de várias linhas.
  fn sum_of_squares(xs)
    sum = 0
    for x in xs do
      invariant sum >= 0
      sum += x * x
    end
    sum
  end
É verificado no início de cada volta, e quando o ciclo termina por si.

O que é verdadeiro de cada valor de um tipo: depois do seu único construtor.
  type Age = Age(value: Int) where value >= 0
  ada = Age(36)          # Age(-1) para com E029

A condição
  É `true` ou `false`, e só calcula: não pode mostrar nada, ler um ficheiro
  nem mudar um nome. Chama funções da linguagem (len, all, contains...), não
  as do programa. Uma promessa por linha, tantas quantas forem precisas.

O que custa
  As promessas são sempre verificadas, e nunca desligadas. Uma função com
  `ensures` ainda tem trabalho depois da sua última chamada: uma recursão muito
  profunda (mais de cerca de 600 000 chamadas) precisa então de um ciclo.

O que se pode saber sem executar
  rythme verify ficheiro.ry  diz, de cada promessa, se é PROVED (verdadeira
  sempre), CHECKED (vista enquanto o programa corre) ou BROKEN.

requires, ensures, invariant, where e result continuam a ser nomes como os
outros noutros lugares: `result = 3` serve. Erro: rythme explain E029."#,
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
            r#"E029 — Uma promessa que não é cumprida

Uma função pode prometer algo: `requires` diz o que precisa, `ensures` como é
o seu resultado. Um ciclo mantém um `invariant`, e um tipo pode ter uma
condição, depois de `where`. O programa verifica estas promessas enquanto
corre, e para na primeira que é falsa.

`requires` é falso:   a chamada dá um valor errado: veja a chamada.
`ensures` é falso:    a função dá um resultado errado: veja a função.
`invariant` é falso:  o ciclo não faz o que se pensava.
`where` é falso:      este valor do tipo não pode existir.

fn half(n: Int) -> Int
  requires n % 2 == 0
  ensures result * 2 == n
  n // 2
end

Errado:  print(half(3))                # 3 não é par
Certo:   print(half(4))

Quando o valor vem de fora (escrito por uma pessoa, lido num ficheiro), veja-o
antes: `if n % 2 == 0 then half(n) else ...`

Mais: `rythme help promises`."#,
        ),
        ("At the top of a function, what it needs: `requires n > 0`. It is checked at each call; when it is false, the program stops (E029) and shows the call. Elsewhere, `requires` is a name like any other.", "No início de uma função, o que ela precisa: `requires n > 0`. É verificado em cada chamada; quando é falso, o programa para (E029) e mostra a chamada. Noutro lugar, `requires` é um nome como os outros."),
        ("At the top of a function, what its result is: `ensures result >= 0`. `result` is what the function gives, and the parameters are as the call gave them. It is checked each time the function gives a result. Elsewhere, `ensures` is a name like any other.", "No início de uma função, como é o seu resultado: `ensures result >= 0`. `result` é o que a função dá, e os parâmetros são os que a chamada deu. É verificado cada vez que a função dá um resultado. Noutro lugar, `ensures` é um nome como os outros."),
        ("At the top of a loop on several lines, what stays true: `invariant total >= 0`. It is checked at the start of each turn, and when the loop ends by itself. Elsewhere, `invariant` is a name like any other.", "No início de um ciclo de várias linhas, o que continua verdadeiro: `invariant total >= 0`. É verificado no início de cada volta, e quando o ciclo termina por si. Noutro lugar, `invariant` é um nome como os outros."),
        ("After the only constructor of a type, what is true of all its values: `type Age = Age(value: Int) where value >= 0`. It is checked each time a value is made. Elsewhere, `where` is a name like any other.", "Depois do único construtor de um tipo, o que é verdadeiro de todos os seus valores: `type Age = Age(value: Int) where value >= 0`. É verificado cada vez que um valor é criado. Noutro lugar, `where` é um nome como os outros."),
        // embed/src/lib.rs
        ("Rythme ran into an internal problem: this program cannot be called any more", "O Rythme encontrou um problema interno: este programa não pode mais ser chamado"),
        ("the program has no function `{function}`", "o programa não tem nenhuma função `{function}`"),
        ("the arguments must be a JSON array{why}", "os argumentos devem ser um array JSON{why}"),
        ("a whole number counted too far for the machine code", "um número inteiro contou longe demais para o código de máquina"),
        ("run this program with `rythme run`: its numbers have no limit", "execute este programa com `rythme run`: os números não têm limite"),
        // src/bench.rs: rythme bench
        ("\nOne run of each, start included: `--runs 10` says more.\n", "\nUma só execução de cada um, início incluído: `--runs 10` diz mais.\n"),
        ("`--runs` needs a number from 1 to {MOST_RUNS}: how many times to run each program", "`--runs` precisa de um número de 1 a {MOST_RUNS}: quantas vezes executar cada programa"),
        ("`--against` needs a file, written before by `rythme bench --format json`", "`--against` precisa de um arquivo, escrito antes por `rythme bench --format json`"),
        ("unknown option `{a}` for `rythme bench`: see rythme bench --help", "opção desconhecida `{a}` para `rythme bench`: ver rythme bench --help"),
        ("which file? Example: rythme bench hello.ry", "qual arquivo? Exemplo: rythme bench ola.ry"),
        ("cannot make a folder: {e}", "não é possível criar uma pasta: {e}"),
        ("`{name}` stops with an error: there is nothing to measure", "`{name}` para com um erro: não há nada para medir"),
        ("{} (machine code)", "{} (código de máquina)"),
        ("cannot read `{path}`: {e}", "não é possível ler `{path}`: {e}"),
        ("`{path}` was not written by `rythme bench --format json`", "`{path}` não foi escrito por `rythme bench --format json`"),
        ("{} % faster", "{} % mais rápido"),
        ("{} times as fast", "{} vezes mais rápido"),
        ("{} % slower", "{} % mais lento"),
        ("{} times slower", "{} vezes mais lento"),
        ("no clear difference", "sem diferença clara"),
        ("program", "programa"),
        ("between", "entre"),
        ("not measured before", "não medido antes"),
        ("before:", "antes:"),
        ("\n{n} runs of each, start included. The time is the median; 8 runs in 10 are in between.\n", "\n{n} execuções de cada um, início incluído. O tempo é a mediana; 8 em cada 10 execuções estão no intervalo.\n"),
        ("These programs do not print the same thing.\n", "Estes programas não mostram a mesma coisa.\n"),
        ("measure how long programs take, and compare them", "medir quanto tempo levam os programas, e compará-los"),
        (r#"  --runs N            run each program N times (without it: 5 to 30 times,
                      about 3 seconds for each program)
  --native            measure its machine code too (rythme build --native)
  --against OLD.json  compare with a report kept before
  --format json       the report as JSON: `> old.json` keeps it
  The words after `--` are the arguments of every program. What the programs
  print is not shown. Exit code: 1 when a program stops with an error, or is
  slower than in the report given to `--against`."#, r#"  --runs N            executar cada programa N vezes (sem ela: de 5 a 30 vezes,
                      cerca de 3 segundos por programa)
  --native            medir também o seu código de máquina (rythme build --native)
  --against OLD.json  comparar com um relatório guardado antes
  --format json       o relatório em JSON: `> antes.json` guarda-o
  As palavras depois de `--` são os argumentos de cada programa. O que os
  programas mostram não é exibido. Código de saída: 1 quando um programa para com
  um erro, ou é mais lento do que no relatório dado a `--against`."#),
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
To know why a program is slow: rythme help profile."#, r#"QUANTO TEMPO LEVAM OS PROGRAMAS: rythme bench

`rythme bench` executa um programa várias vezes e dá o seu tempo. Com dois
arquivos, diz qual é o mais rápido:

  rythme bench loop.ry fold.ry

  programa     tempo                entre
  loop.ry   41.20 ms  40.71 ms – 42.02 ms
  fold.ry   19.87 ms  19.50 ms – 20.66 ms  2.1 vezes mais rápido

  tempo   a mediana: metade das execuções é mais rápida, a outra metade mais
          lenta
  entre   onde estão 8 em cada 10 execuções

Quando esses tempos se cruzam, diz `sem diferença clara`: um computador nunca
leva duas vezes o mesmo tempo, e uma diferença menor não quereria dizer nada.

As palavras depois de `--` são os argumentos de cada programa:

  rythme bench sort.ry -- 1000

`--native` mede também o código de máquina de cada programa, ao lado.

Para saber se uma mudança torna um programa mais rápido, guarde o relatório de
antes e depois compare:

  rythme bench --format json sort.ry > old.json
  rythme bench --against old.json sort.ry

O código de saída é então 1 quando um programa é mais lento do que antes.
Para saber por que um programa é lento: rythme help profile."#),
        // src/signing.rs, src/project.rs, src/packages.rs: the signature of packages
        ("the variable RYTHME_SIGNING_KEY is not a key", "a variável RYTHME_SIGNING_KEY não é uma chave"),
        ("it holds the text of the file `signing.key`: `{SECRET}` and 64 digits", "ela contém o texto do arquivo `signing.key`: `{SECRET}` e 64 dígitos"),
        ("`{shown}` is not a key", "`{shown}` não é uma chave"),
        ("take the copy that you kept: with another key, the projects that use your packages refuse your next versions", "use a cópia que você guardou: com outra chave, os projetos que usam seus pacotes recusam suas próximas versões"),
        ("cannot read `{shown}`: {e}", "não é possível ler `{shown}`: {e}"),
        ("cannot read `{f}`: {e}", "não é possível ler `{f}`: {e}"),
        ("# The key that signs your packages. Keep this file private, and keep a copy of it.", "# A chave que assina seus pacotes. Mantenha este arquivo privado e guarde uma cópia."),
        ("`{SIGNATURE}` cannot be read", "`{SIGNATURE}` não pode ser lido"),
        ("its files are not those that its author signed", "seus arquivos não são os que foram assinados na publicação"),
        ("{how}, signed", "{how}, assinado"),
        ("the package `{name}` {version} is refused: {why}", "o pacote `{name}` {version} foi recusado: {why}"),
        ("delete the folder `{shown_dir}`, then run `rythme install` again", "apague a pasta `{shown_dir}` e execute `rythme install` de novo"),
        ("no signature", "nenhuma assinatura"),
        ("`{name}` {version} is not signed by the author of the version in `rythme.lock`", "`{name}` {version} não está assinado com a chave da versão em `rythme.lock`"),
        ("expected: {expected}\nfound:    {found}", "esperada:   {expected}\nencontrada: {found}"),
        ("`rythme.lock` did not change, and nothing of the package ran", "`rythme.lock` não mudou, e nada do pacote foi executado"),
        ("do not use this version, and tell the author. If the author says that the key changed, delete the entry of `{name}` in `rythme.lock`, then run `rythme install` again", "não use esta versão e avise quem a publica. Se a pessoa confirmar que a chave mudou, apague a entrada de `{name}` em `rythme.lock` e execute `rythme install` de novo"),
        ("  signed with your key: {public}", "  assinado com a sua chave: {public}"),
        ("The key that signs your packages was made: {shown}\nKeep a copy of this file in a safe place: without it, the projects that use your packages refuse your next versions", "A chave que assina seus pacotes foi criada: {shown}\nGuarde uma cópia deste arquivo em um lugar seguro: sem ela, os projetos que usam seus pacotes recusam suas próximas versões"),
        // src/packages.rs: rythme audit
        ("`rythme audit` takes no argument (not `{a}`)", "`rythme audit` não recebe argumentos (não `{a}`)"),
        ("1 package is not what `rythme.lock` says", "1 pacote não é o que diz `rythme.lock`"),
        ("{bad} packages are not what `rythme.lock` says", "{bad} pacotes não são o que diz `rythme.lock`"),
        ("delete the folder shown beside each one, then run `rythme install`: it downloads the package again and checks it", "apague a pasta mostrada ao lado de cada um e execute `rythme install`: ele baixa o pacote de novo e o verifica"),
        ("there is no `rythme.toml` here", "não há `rythme.toml` aqui"),
        ("run `rythme audit` in the folder of a project", "execute `rythme audit` na pasta de um projeto"),
        ("This project uses no package that was downloaded.", "Este projeto não usa nenhum pacote baixado."),
        ("not installed: run `rythme install`", "não instalado: execute `rythme install`"),
        ("its files changed since they were downloaded", "seus arquivos mudaram desde que foram baixados"),
        ("the commit {} of {}", "o commit {} de {}"),
        ("signed by its author, {found}", "assinado com a chave esperada, {found}"),
        ("signed with another key: {found} instead of {k}", "assinado com outra chave: {found} em vez de {k}"),
        ("signed by {found}, which `rythme.lock` does not have yet", "assinado com {found}, que `rythme.lock` ainda não tem"),
        ("not signed", "não assinado"),
        ("check that the installed packages are those that their authors signed", "verificar que os pacotes instalados são os que foram assinados na publicação"),
        ("  For each package of rythme.lock: is it signed with the key of its author,\n  and did a file change since? Nothing is downloaded, nothing runs. The code\n  of the command is 1 when a package is not what rythme.lock says.", "  Para cada pacote de rythme.lock: ele está assinado com a chave certa, e algum\n  arquivo mudou desde então? Nada é baixado, nada é executado. O código do\n  comando é 1 quando um pacote não é o que diz rythme.lock."),
        // src/standalone.rs: rythme targets
        ("`rythme targets` takes no argument (not `{a}`)", "`rythme targets` não recebe argumentos (não `{a}`)"),
        ("this computer: rythme build", "este computador: rythme build"),
        ("in machine code: rythme build --native", "em código de máquina: rythme build --native"),
        ("the systems for which rythme build makes programs, and what to write", "os sistemas para os quais rythme build cria programas, e o que escrever"),
    ],
}
