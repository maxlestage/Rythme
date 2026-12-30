// Italian: each English text of Rythme with its translation. How to add or
// update a language: CONTRIBUTING.md, "Messages in every language".
Language {
    code: "it",
    name: "italiano",
    texts: &[
        // src/main.rs
        ("unknown language `{v}`", "lingua sconosciuta `{v}`"),
        (
            r#"Rythme ran into an internal problem. This is a bug in Rythme, not in your program.
Please report it, with your program, at https://github.com/maxlestage/Rythme/issues"#,
            r#"Rythme ha incontrato un problema interno. È un errore di Rythme, non del tuo programma.
Segnalalo, insieme al tuo programma, su https://github.com/maxlestage/Rythme/issues"#,
        ),
        ("`--lang` needs a language", "`--lang` richiede una lingua"),
        ("{what}: write `--lang` and one of {codes}, like `rythme --lang fr hello.ry`", "{what}: scrivi `--lang` e uno tra {codes}, come `rythme --lang it hello.ry`"),
        ("usage: rythme explain CODE   (codes: {})", "uso: rythme explain CODICE   (codici: {})"),
        ("unknown code `{code}`. Known codes: {}", "codice sconosciuto `{code}`. Codici noti: {}"),
        ("no `rythme.toml` in this folder or above it: `rythme run --` runs the program of a project\nto run a file with arguments: rythme run hello.ry one two", "nessun `rythme.toml` in questa cartella o sopra: `rythme run --` esegue il programma di un progetto\nper eseguire un file con argomenti: rythme run hello.ry uno due"),
        ("which file? Example: rythme run hello.ry", "quale file? Esempio: rythme run hello.ry"),
        ("which file? Example: rythme check hello.ry", "quale file? Esempio: rythme check hello.ry"),
        ("which code? Example: rythme -e 'print(1 + 2)'", "quale codice? Esempio: rythme -e 'print(1 + 2)'"),
        ("unknown command or file `{cmd}`", "comando o file sconosciuto `{cmd}`"),
        (
            r#"
did you mean `rythme {best}`?"#,
            r#"
intendevi `rythme {best}`?"#,
        ),
        (
            r#"
see `rythme help`"#,
            r#"
vedi `rythme help`"#,
        ),
        ("current folder: {}", "cartella corrente: {}"),
        ("Rythme files usually end with `.ry` ({})", "i file Rythme di solito finiscono con `.ry` ({})"),
        ("✓ {shown}: no problems found", "✓ {shown}: nessun problema trovato"),
        ("✓ {shown}: no errors, {n} warning(s)", "✓ {shown}: nessun errore, {n} avviso/i"),
        ("✗ {shown}: {n} error(s)", "✗ {shown}: {n} errore/i"),
        ("which lesson? Example: rythme learn 3", "quale lezione? Esempio: rythme learn 3"),
        ("✗ {shown}: uses {other}, which has errors", "✗ {shown}: usa {other}, che ha degli errori"),
        // crates/rythme-syntax/src/bigint.rs
        ("this whole number would be too large (more than {MAX_DIGITS} digits)", "questo numero intero sarebbe troppo grande (più di {MAX_DIGITS} cifre)"),
        ("does it grow without end, in a function that calls itself? For an approximate value, use a decimal number (Float), like `2.0 ** 1000`", "cresce senza fine, in una funzione che chiama se stessa? Per un valore approssimato, usa un numero decimale (Float), come `2.0 ** 1000`"),
        // crates/rythme-vm/src/builtins/date.rs
        ("the year must go from 1 to 9999, not {year}", "l'anno deve andare da 1 a 9999, non {year}"),
        ("the month must go from 1 to 12, not {month}", "il mese deve andare da 1 a 12, non {month}"),
        ("the day must go from 1 to {len} in {name} {year}, not {day}", "il giorno deve andare da 1 a {len} a {name} {year}, non {day}"),
        (" ({year} is not a leap year)", " ({year} non è bisestile)"),
        ("the hour must go from 0 to 23, not {hour}", "l'ora deve andare da 0 a 23, non {hour}"),
        ("the minute must go from 0 to 59, not {minute}", "il minuto deve andare da 0 a 59, non {minute}"),
        ("the second must go from 0 to 59, not {second}", "il secondo deve andare da 0 a 59, non {second}"),
        ("the offset must go from -1080 to 1080 minutes (-18:00 to +18:00), not {offset}", "lo scarto deve andare da -1080 a 1080 minuti (da -18:00 a +18:00), non {offset}"),
        ("a date has no field `{k}`", "una data non ha il campo `{k}`"),
        (" (did you mean `{best}`?)", " (intendevi `{best}`?)"),
        ("the field `{k}` is too large for a date", "il campo `{k}` è troppo grande per una data"),
        ("the field `{k}` must be a whole number, not {}", "il campo `{k}` deve essere un numero intero, non {}"),
        ("the field `{k}` is missing", "manca il campo `{k}`"),
        ("\"{text}\" is not a date written as ISO 8601: write it like \"2024-02-29\" or \"2024-02-29T13:05:00\"", "\"{text}\" non è una data scritta in ISO 8601: scrivila come \"2024-02-29\" o \"2024-02-29T13:05:00\""),
        ("\"{text}\" is not a valid date: {why}", "\"{text}\" non è una data valida: {why}"),
        ("`{f}` needs a valid date: {why}", "`{f}` richiede una data valida: {why}"),
        ("not a valid date", "non è una data valida"),
        ("a date is a record like `{{year: 2024 month: 2 day: 29}}`, with `hour`, `minute`, `second` and `offset` (minutes ahead of UTC) if needed", "una data è un record come `{{year: 2024 month: 2 day: 29}}`, con `hour`, `minute`, `second` e `offset` (minuti in avanti rispetto a UTC) se servono"),
        ("`{f}` gives a date outside of the years 1 to 9999", "`{f}` dà una data fuori dagli anni da 1 a 9999"),
        ("the month must go from 1 to 12, not {m}", "il mese deve andare da 1 a 12, non {m}"),
        ("the clock of the system gives a date outside of the years 1 to 9999", "l'orologio del sistema dà una data fuori dagli anni da 1 a 9999"),
        // crates/rythme-vm/src/builtins/dicts.rs
        ("`{f}`: {} cannot be a key of a dict, nor an element of a set", "`{f}`: {} non può essere una chiave di un dizionario, né un elemento di un insieme"),
        ("it holds {}", "contiene {}"),
        ("keys and elements must be values that can be compared: anything but functions and `nan`", "chiavi ed elementi devono essere valori che si possono confrontare: tutto tranne le funzioni e `nan`"),
        ("`{f}` needs a list of [key value] pairs, but it contains {}", "`{f}` richiede una lista di coppie [chiave valore], ma contiene {}"),
        ("each pair is a list of two elements, like `dict([[\"Ada\" 36] [\"Alan\" 41]])`", "ogni coppia è una lista di due elementi, come `dict([[\"Ada\" 36] [\"Alan\" 41]])`"),
        // crates/rythme-vm/src/builtins/numbers.rs
        ("`acosh` needs a number of 1 or more, not {x}", "`acosh` richiede un numero da 1 in su, non {x}"),
        ("`atanh` needs a number between -1 and 1 (both excluded), not {x}", "`atanh` richiede un numero tra -1 e 1 (esclusi), non {x}"),
        // crates/rythme-vm/src/builtins/property.rs
        ("this is not a generator: {}", "questo non è un generatore: {}"),
        ("not a generator", "non è un generatore"),
        ("make one with `ints()`, `floats()`, `texts()`, `bools()`, `lists_of(g)`, `one_of(list)` or `records_of({{x: g}})`", "creane uno con `ints()`, `floats()`, `texts()`, `bools()`, `lists_of(g)`, `one_of(list)` o `records_of({{x: g}})`"),
        ("generators can be put inside each other {MAX_DEPTH} times at most", "i generatori si possono mettere uno dentro l'altro al massimo {MAX_DEPTH} volte"),
        ("its field `{what}` is missing or wrong", "il suo campo `{what}` manca o è sbagliato"),
        ("`{f}` takes no argument, or two: the smallest and the largest value, like `{f}(0 10)`", "`{f}` non prende argomenti, oppure due: il valore più piccolo e il più grande, come `{f}(0 10)`"),
        ("{f}({} {}): the minimum is larger than the maximum", "{f}({} {}): il minimo è più grande del massimo"),
        ("`floats` needs finite numbers, not {} and {}", "`floats` richiede numeri finiti, non {} e {}"),
        ("`{f}` needs a length from 0 to {MAX_LENGTH}, not {n}", "`{f}` richiede una lunghezza da 0 a {MAX_LENGTH}, non {n}"),
        ("`one_of` needs at least one value to choose from", "`one_of` richiede almeno un valore tra cui scegliere"),
        ("the field `{k}` given to `records_of` must be a generator, like `ints()`, not {}", "il campo `{k}` dato a `records_of` deve essere un generatore, come `ints()`, non {}"),
        ("`check_all` tries from 1 to {MAX_CASES} values, not {cases}", "`check_all` prova da 1 a {MAX_CASES} valori, non {cases}"),
        ("the property is false for {v}", "la proprietà è falsa per {v}"),
        ("false for {v}", "falsa per {v}"),
        ("the property gives {r} for {v}", "la proprietà dà {r} per {v}"),
        ("{r} for {v}", "{r} per {v}"),
        ("the property fails for {v}: {}", "la proprietà fallisce per {v}: {}"),
        ("checked here", "controllata qui"),
        ("found on try {case} of {cases}", "trovato al tentativo {case} di {cases}"),
        ("found on try {case} of {cases}, then simplified from {} in {steps} step(s)", "trovato al tentativo {case} di {cases}, poi semplificato da {} in {steps} passo/i"),
        ("seed {seed}: every run tries the same values; `rythme test --seed N` tries others", "seme {seed}: ogni esecuzione prova gli stessi valori; `rythme test --seed N` ne prova altri"),
        ("the function must hold for every value of the generator: fix the function, or give the generator a smaller range, like `ints(1 100)`", "la funzione deve valere per ogni valore del generatore: correggi la funzione, o dai al generatore un intervallo più piccolo, come `ints(1 100)`"),
        // crates/rythme-vm/src/builtins/regex.rs
        ("for the sign `{c}` itself, write `[{c}]` (in a Rythme text: \"[\\{c}]\")", "per il segno `{c}` stesso, scrivi `[{c}]` (in un testo Rythme: \"[\\{c}]\")"),
        ("for the sign `{c}` itself, write `[{c}]`", "per il segno `{c}` stesso, scrivi `[{c}]`"),
        ("`{q}` has nothing to repeat", "`{q}` non ha niente da ripetere"),
        ("nothing before it to repeat", "niente da ripetere prima"),
        ("put it after a character or a group, like `a{q}` or `(ab){q}`; {}", "mettilo dopo un carattere o un gruppo, come `a{q}` o `(ab){q}`; {}"),
        ("`{{` must start a count, like {{3}} or {{2,5}}", "`{{` deve iniziare un conteggio, come {{3}} o {{2,5}}"),
        ("not a count", "non è un conteggio"),
        ("{}; in a Rythme text, braces are written `\\{{` and `\\}}`, like \"[0-9]\\{{4\\}}\"", "{}; in un testo Rythme, le graffe si scrivono `\\{{` e `\\}}`, come \"[0-9]\\{{4\\}}\""),
        ("a count can be at most {MAX_COUNT}", "un conteggio può essere al massimo {MAX_COUNT}"),
        ("too large", "troppo grande"),
        ("for more, use `*` or `+`, or {{n,}} without a maximum", "per di più, usa `*` o `+`, o {{n,}} senza massimo"),
        ("the count goes backwards: {min} is more than {max}", "il conteggio va all'indietro: {min} è più di {max}"),
        ("smallest first", "prima il più piccolo"),
        ("write the smallest number first: {{{max},{min}}}", "scrivi prima il numero più piccolo: {{{max},{min}}}"),
        ("a repetition cannot be repeated again", "una ripetizione non può essere ripetuta di nuovo"),
        ("repeats a repetition", "ripete una ripetizione"),
        ("put the repeated part in parentheses, like `(a+)*`, or keep one sign, like `a*`; {}", "metti la parte ripetuta tra parentesi, come `(a+)*`, o tieni un solo segno, come `a*`; {}"),
        ("the groups are nested too deeply (more than {MAX_DEPTH})", "i gruppi sono annidati troppo in profondità (più di {MAX_DEPTH})"),
        ("too deep", "troppo profondo"),
        ("`(?<` must be followed by a name and `>`", "`(?<` deve essere seguito da un nome e da `>`"),
        ("not a group name", "non è un nome di gruppo"),
        ("a named group looks like `(?<year>[0-9]+)`: the name has letters, digits and `_`", "un gruppo con nome è come `(?<year>[0-9]+)`: il nome ha lettere, cifre e `_`"),
        ("two groups are named `{name}`", "due gruppi si chiamano `{name}`"),
        ("already used", "già usato"),
        ("give each group its own name", "dai a ogni gruppo il suo nome"),
        ("`(?i)` must be at the very start of the regex", "`(?i)` deve stare proprio all'inizio della regex"),
        ("not at the start", "non all'inizio"),
        ("`(?i)` ignores the case in the whole regex: write it first", "`(?i)` ignora maiuscole e minuscole in tutta la regex: scrivilo per primo"),
        ("unknown kind of group", "tipo di gruppo sconosciuto"),
        ("unknown", "sconosciuto"),
        ("the groups are `(...)`, `(?:...)` (a group that captures nothing) and `(?<name>...)` (a named group); `(?i)` at the start ignores the case", "i gruppi sono `(...)`, `(?:...)` (un gruppo che non cattura niente) e `(?<name>...)` (un gruppo con nome); `(?i)` all'inizio ignora maiuscole e minuscole"),
        ("this `(` is never closed", "questa `(` non viene mai chiusa"),
        ("opened here", "aperta qui"),
        ("add a `)` where the group ends; {}", "aggiungi una `)` dove finisce il gruppo; {}"),
        ("the regex ends with a lone `\\`", "la regex finisce con una `\\` isolata"),
        ("followed by nothing", "seguita da niente"),
        ("a `\\` comes before a letter like d, w, s or b, or before a sign for the sign itself, like `\\.`", "una `\\` va prima di una lettera come d, w, s o b, o prima di un segno per il segno stesso, come `\\.`"),
        ("`\\{c}` means nothing inside `[...]`", "`\\{c}` non significa niente dentro `[...]`"),
        ("not a character", "non è un carattere"),
        ("`\\b` is the edge of a word: write it outside of the brackets", "`\\b` è il bordo di una parola: scrivilo fuori dalle parentesi quadre"),
        ("`\\{c}` means nothing in a regex", "`\\{c}` non significa niente in una regex"),
        (
            r#"the known ones: \d (a digit), \w (a letter, a digit or _), \s (a space), \b (the edge of a word),
their opposites \D, \W, \S, \B, \n, \t, and `\` before a sign for the sign itself, like \. or \("#,
            r#"quelli noti: \d (una cifra), \w (una lettera, una cifra o _), \s (uno spazio), \b (il bordo di una parola),
i loro opposti \D, \W, \S, \B, \n, \t, e `\` prima di un segno per il segno stesso, come \. o \("#,
        ),
        ("this `[` is never closed", "questa `[` non viene mai chiusa"),
        ("add a `]` after the characters; for the sign `]` itself, put it first: `[]]`", "aggiungi una `]` dopo i caratteri; per il segno `]` stesso, mettilo per primo: `[]]`"),
        ("a range must end with one character", "un intervallo deve finire con un solo carattere"),
        ("not a range", "non è un intervallo"),
        ("for the sign `-` itself, put it last: `[a-]`", "per il segno `-` stesso, mettilo per ultimo: `[a-]`"),
        ("the range `{lo}-{hi}` goes backwards", "l'intervallo `{lo}-{hi}` va all'indietro"),
        ("backwards", "all'indietro"),
        ("write the first character first: `{hi}-{lo}`", "scrivi prima il primo carattere: `{hi}-{lo}`"),
        ("this `)` closes nothing", "questa `)` non chiude niente"),
        ("no `(` before it", "nessuna `(` prima"),
        ("the regex is too large once its repetitions are written out", "la regex è troppo grande una volta scritte per esteso le sue ripetizioni"),
        ("use smaller counts in {{n,m}}, or `*` and `+`, which cost nothing", "usa conteggi più piccoli in {{n,m}}, oppure `*` e `+`, che non costano niente"),
        ("`$1` is the text of group 1, `$<name>` of a named group, `$0` the whole match; for the sign `$` itself, write `$$`", "`$1` è il testo del gruppo 1, `$<name>` quello di un gruppo con nome, `$0` tutta la corrispondenza; per il segno `$` stesso, scrivi `$$`"),
        ("the regex has no group", "la regex non ha gruppi"),
        ("the regex has 1 group", "la regex ha 1 gruppo"),
        ("the regex has {g} groups", "la regex ha {g} gruppi"),
        ("there is no group {n}: {has}", "non esiste il gruppo {n}: {has}"),
        ("no such group", "gruppo inesistente"),
        ("`$<` must be followed by a group name and `>`", "`$<` deve essere seguito da un nome di gruppo e da `>`"),
        ("never closed", "mai chiuso"),
        ("the regex has no named group", "la regex non ha gruppi con nome"),
        ("its named groups are {}", "i suoi gruppi con nome sono {}"),
        ("the regex has no group named `{name}`: {has}", "la regex non ha un gruppo chiamato `{name}`: {has}"),
        ("unknown group", "gruppo sconosciuto"),
        ("`$` must be followed by a group number, `<name>` or `$`", "`$` deve essere seguito da un numero di gruppo, da `<name>` o da `$`"),
        ("a lone `$`", "un `$` isolato"),
        ("invalid replacement: {}", "sostituzione non valida: {}"),
        ("invalid regex: {}", "regex non valida: {}"),
        ("with this replacement", "con questa sostituzione"),
        ("with this regex", "con questa regex"),
        ("here in the replacement:", "qui nella sostituzione:"),
        ("here in the regex:", "qui nella regex:"),
        ("`named_captures` needs a regex with named groups", "`named_captures` richiede una regex con gruppi con nome"),
        ("name a group like this: `(?<year>[0-9]+)`; for groups without names, use `captures`", "dai un nome a un gruppo così: `(?<year>[0-9]+)`; per i gruppi senza nome, usa `captures`"),
        // crates/rythme-vm/src/builtins/system.rs
        ("`{f}` is not available in the browser: a program here has no input to read. Run it on your computer: rythme file.ry < lines.txt", "`{f}` non è disponibile nel browser: qui un programma non ha input da leggere. Eseguilo sul tuo computer: rythme file.ry < righe.txt"),
        ("`{f}` is not available in the browser: a program here has no files or folders. Run it on your computer: rythme file.ry", "`{f}` non è disponibile nel browser: qui un programma non ha file né cartelle. Eseguilo sul tuo computer: rythme file.ry"),
        ("the path is empty: write \".\" for the current folder", "il percorso è vuoto: scrivi \".\" per la cartella corrente"),
        ("folder not found: {path}", "cartella non trovata: {path}"),
        ("file not found: {path}", "file non trovato: {path}"),
        ("permission denied: {path}", "permesso negato: {path}"),
        ("cannot access {path}: {e}", "impossibile accedere a {path}: {e}"),
        ("{path} is a file, not a folder: `read_file` reads a file", "{path} è un file, non una cartella: `read_file` legge un file"),
        ("{path} already exists, and it is a file, not a folder", "{path} esiste già, ed è un file, non una cartella"),
        ("{path} is a folder: `delete_file` deletes only files, never folders", "{path} è una cartella: `delete_file` elimina solo file, mai cartelle"),
        ("cannot read the standard input: {e}", "impossibile leggere l'input standard: {e}"),
        ("`join_path` needs a list of texts, but it contains {}", "`join_path` richiede una lista di testi, ma contiene {}"),
        ("`text(value)` turns a value into a text", "`text(value)` trasforma un valore in testo"),
        ("`join_path` cannot add \"{part}\" after \"{out}\": only the first part of a path can start at a root (`/`, `\\` or a drive like `C:`)", "`join_path` non può aggiungere \"{part}\" dopo \"{out}\": solo la prima parte di un percorso può partire da una radice (`/`, `\\` o un'unità come `C:`)"),
        ("remove the separator at the start of \"{part}\", or put it first in the list", "togli il separatore all'inizio di \"{part}\", o mettilo per primo nella lista"),
        ("`{w}` is not a valid option: its name starts with a letter, followed by letters, digits, `-` or `_` (write `--` before words that start with `-`)", "`{w}` non è un'opzione valida: il suo nome inizia con una lettera, seguita da lettere, cifre, `-` o `_` (scrivi `--` prima delle parole che iniziano con `-`)"),
        ("`{w}` is not an option that Rythme understands: write `--{name}` for a long name, or `-a -b` for several one-letter options", "`{w}` non è un'opzione che Rythme capisce: scrivi `--{name}` per un nome lungo, o `-a -b` per più opzioni di una lettera"),
        ("`{w}` cannot be an option: the field `args` holds the words that are not options", "`{w}` non può essere un'opzione: il campo `args` contiene le parole che non sono opzioni"),
        ("the option `{name}` is given twice", "l'opzione `{name}` è data due volte"),
        ("`options` needs a list of texts, like the one of `args()`, but it contains {}", "`options` richiede una lista di testi, come quella di `args()`, ma contiene {}"),
        ("`{f}` needs a number of seconds of 0 or more, not {secs}", "`{f}` richiede un numero di secondi da 0 in su, non {secs}"),
        ("`sleep({secs})` would wait too long", "`sleep({secs})` aspetterebbe troppo a lungo"),
        // crates/rythme-vm/src/builtins/text_tools.rs
        ("`{f}` writes at most 100 decimals, not {d}", "`{f}` scrive al massimo 100 decimali, non {d}"),
        ("`{f}` does not know the language \"{l}\"", "`{f}` non conosce la lingua \"{l}\""),
        ("the languages: \"en\" (1,234.5), \"fr\" (1 234,5), \"de\", \"es\", \"it\", \"nl\" and \"pt\" (1.234,5)", "le lingue: \"en\" (1,234.5), \"fr\" (1 234,5), \"de\", \"es\", \"it\", \"nl\" e \"pt\" (1.234,5)"),
        // crates/rythme-vm/src/builtins/web.rs
        ("a web address cannot contain spaces, tabs or line breaks: write a space `%20`", "un indirizzo web non può contenere spazi, tabulazioni né a capo: scrivi uno spazio come `%20`"),
        ("this web address does not start with its scheme: write it like `https://example.com/page`", "questo indirizzo web non inizia con il suo schema: scrivilo come `https://example.com/page`"),
        ("the host `{host_port}` opens a `[` that no `]` closes", "l'host `{host_port}` apre una `[` che nessuna `]` chiude"),
        ("the host `{host}` cannot contain `{c}`", "l'host `{host}` non può contenere `{c}`"),
        ("an address `{scheme}:` names a host: write it like `{scheme}://example.com/page`", "un indirizzo `{scheme}:` indica un host: scrivilo come `{scheme}://example.com/page`"),
        ("the port `{port}` is not a number from 0 to 65535", "la porta `{port}` non è un numero da 0 a 65535"),
        // crates/rythme-vm/src/builtins.rs
        ("for a text of numbers like \"12 8 15\", make a list of them first: `{f}(map(split(text) int))`", "per un testo di numeri come \"12 8 15\", fanne prima una lista: `{f}(map(split(text) int))`"),
        ("the list comes first, then the separator: `join([\"a\" \"b\"] \" \")`", "la lista viene per prima, poi il separatore: `join([\"a\" \"b\"] \" \")`"),
        ("to look for a text inside another one, use `index_of(text part)`; for a character, `find(chars(text) f)`", "per cercare un testo dentro un altro, usa `index_of(text part)`; per un carattere, `find(chars(text) f)`"),
        ("`for` goes through {expected}, but got {got}", "`for` scorre {expected}, ma ha ricevuto {got}"),
        ("not a list", "non è una lista"),
        ("a loop is written `for x in list do ... end`; `for i in 1..5 do ... end` counts from 1 to 5", "un ciclo si scrive `for x in lista do ... end`; `for i in 1..5 do ... end` conta da 1 a 5"),
        ("this `for` goes through a dict: it gives a key and its value, but the loop has {given} name(s)", "questo `for` scorre un dizionario: dà una chiave e il suo valore, ma il ciclo ha {given} nome/i"),
        ("write two names: `for key value in ages do ... end`", "scrivi due nomi: `for chiave valore in eta do ... end`"),
        ("this `for` gives one element at a time, but the loop has {given} names", "questo `for` dà un elemento alla volta, ma il ciclo ha {given} nomi"),
        ("to take an element apart, write a pattern: `for [i x] in enumerate(xs) do ... end`; two names are for a dict", "per scomporre un elemento, scrivi un pattern: `for [i x] in enumerate(xs) do ... end`; due nomi sono per un dizionario"),
        ("the names of the loop", "i nomi del ciclo"),
        ("Basics", "Basi"),
        ("Numbers", "Numeri"),
        ("Text", "Testo"),
        ("Lists", "Liste"),
        ("Records", "Record"),
        ("Dictionaries and sets", "Dizionari e insiemi"),
        ("Option and Result", "Option e Result"),
        ("Files", "File"),
        ("Dates and times", "Date e orari"),
        ("Property tests", "Test di proprietà"),
        ("usage: `{}`", "uso: `{}`"),
        ("a list", "una lista"),
        ("a text", "un testo"),
        ("a whole number (Int)", "un numero intero (Int)"),
        ("a number", "un numero"),
        ("a function", "una funzione"),
        ("a record", "un record"),
        ("true or false", "true o false"),
        ("a list or a text", "una lista o un testo"),
        ("a text or a list", "un testo o una lista"),
        ("a text, a list, a record, a dict or a set", "un testo, una lista, un record, un dizionario o un insieme"),
        ("a list, a text, a record or a dict", "una lista, un testo, un record o un dizionario"),
        ("a record or a dict", "un record o un dizionario"),
        ("a record, a dict or a set", "un record, un dizionario o un insieme"),
        ("a list, a dict or a set", "una lista, un dizionario o un insieme"),
        ("a list or a set", "una lista o un insieme"),
        ("a dict or a set", "un dizionario o un insieme"),
        ("a dict", "un dizionario"),
        ("a set", "un insieme"),
        ("a list of [key value] pairs (or a record)", "una lista di coppie [chiave valore] (o un record)"),
        ("a list (or several values)", "una lista (o più valori)"),
        ("a number or a text", "un numero o un testo"),
        ("a list, a set, an Option or a Result", "una lista, un insieme, un Option o un Result"),
        ("an Option or a Result", "un Option o un Result"),
        ("an Option", "un Option"),
        ("a Result", "un Result"),
        ("a date (a record {{year month day}})", "una data (un record {{year month day}})"),
        ("a generator (like `ints()`)", "un generatore (come `ints()`)"),
        ("a text or a function", "un testo o una funzione"),
        ("`{f}` expects {expected} as argument {pos}, but got {got}", "`{f}` si aspetta {expected} come argomento {pos}, ma ha ricevuto {got}"),
        ("wrong kind of value", "tipo di valore sbagliato"),
        ("a text is not a list: `chars(text)` gives the list of its characters", "un testo non è una lista: `chars(text)` dà la lista dei suoi caratteri"),
        ("a record is not a list: `entries(record)`, `keys(record)` or `values(record)` give one", "un record non è una lista: `entries(record)`, `keys(record)` o `values(record)` ne danno una"),
        ("a dict is not a list: `entries(dict)`, `keys(dict)` or `values(dict)` give one", "un dizionario non è una lista: `entries(dict)`, `keys(dict)` o `values(dict)` ne danno una"),
        ("a set is not a list: `values(set)` gives the list of its elements, in order", "un insieme non è una lista: `values(set)` dà la lista dei suoi elementi, in ordine"),
        ("to change the values of a dict, use `map_values(dict f)`", "per cambiare i valori di un dizionario, usa `map_values(dict f)`"),
        ("for a list, use `{cousin}`", "per una lista, usa `{cousin}`"),
        ("to read a date from a text like \"2024-02-29\", use `parse_date(text)`", "per leggere una data da un testo come \"2024-02-29\", usa `parse_date(text)`"),
        ("for a list, use `find(list f)`", "per una lista, usa `find(list f)`"),
        ("for an Option or a Result, use `and_then(x f)`", "per un Option o un Result, usa `and_then(x f)`"),
        ("the function given to `{f}` must return a list, but it returned {got}", "la funzione data a `{f}` deve restituire una lista, ma ha restituito {got}"),
        ("the function given to `{f}` must return a text, but it returned {got}", "la funzione data a `{f}` deve restituire un testo, ma ha restituito {got}"),
        ("to make a text of any value, use `text(x)`", "per fare un testo da qualsiasi valore, usa `text(x)`"),
        ("an Option (Some or None)", "un Option (Some o None)"),
        ("a Result (Ok or Err)", "un Result (Ok o Err)"),
        ("the function given to `{f}` must return {expected}, but it returned {got}", "la funzione data a `{f}` deve restituire {expected}, ma ha restituito {got}"),
        ("to change the value inside without another check, use `map(x f)`", "per cambiare il valore dentro senza un altro controllo, usa `map(x f)`"),
        ("the function given to `{f}` must return true or false, but it returned {got}", "la funzione data a `{f}` deve restituire true o false, ma ha restituito {got}"),
        ("the number {n} is too large for `{f}`", "il numero {n} è troppo grande per `{f}`"),
        ("{digits} digits", "{digits} cifre"),
        ("`{f}` needs a number of 0 or more, not {n}", "`{f}` richiede un numero da 0 in su, non {n}"),
        ("`{f}` needs a number of 1 or more, not 0", "`{f}` richiede un numero da 1 in su, non 0"),
        ("the list is empty", "la lista è vuota"),
        ("the list has {len} element(s)", "la lista ha {len} elemento/i"),
        ("position {n} is out of range: {what}", "la posizione {n} è fuori dai limiti: {what}"),
        ("no element here", "nessun elemento qui"),
        ("valid positions go from 0 to {last} (or from -1 backwards, counting from the end)", "le posizioni valide vanno da 0 a {last} (o da -1 all'indietro, contando dalla fine)"),
        ("at least {min}", "almeno {min}"),
        ("{min} to {max}", "da {min} a {max}"),
        ("`{f}` gives {given} argument(s) to this function, but it takes {expected}", "`{f}` dà {given} argomento/i a questa funzione, ma ne prende {expected}"),
        ("takes {expected} argument(s)", "prende {expected} argomento/i"),
        ("`nan` (not a number) cannot be converted to a whole number", "`nan` (non un numero) non può essere convertito in un numero intero"),
        ("`nan` is the result of a calculation that has none, like `0.0 * inf`: check where this value comes from", "`nan` è il risultato di un calcolo che non ne ha uno, come `0.0 * inf`: controlla da dove viene questo valore"),
        ("`{}` (infinity) cannot be converted to a whole number", "`{}` (infinito) non può essere convertito in un numero intero"),
        ("an infinity comes from a calculation too large for decimal numbers, like `1e308 * 10.0`, or from a division by `0.0`", "un infinito viene da un calcolo troppo grande per i numeri decimali, come `1e308 * 10.0`, o da una divisione per `0.0`"),
        ("`text` writes at most 100 decimals, not {digits}", "`text` scrive al massimo 100 decimali, non {digits}"),
        ("`input` found the end of the input", "`input` ha trovato la fine dell'input"),
        ("no more lines to read", "non ci sono più righe da leggere"),
        ("the keyboard input was closed (Ctrl-D), or the text sent to the program has ended", "l'input da tastiera è stato chiuso (Ctrl-D), o il testo inviato al programma è finito"),
        ("assertion failed: {}", "asserzione fallita: {}"),
        ("assertion failed", "asserzione fallita"),
        ("this condition is false", "questa condizione è falsa"),
        (
            r#"got:      {got}
expected: {expected}"#,
            r#"ottenuto: {got}
atteso:   {expected}"#,
        ),
        ("first difference: character {at}", "prima differenza: carattere {at}"),
        ("assertion failed: the values are different", "asserzione fallita: i valori sono diversi"),
        (" at {path}", " in {path}"),
        ("the list{at} has {} element(s), {} expected", "la lista{at} ha {} elemento/i, attesi {}"),
        ("in excess", "in più"),
        ("missing", "mancanti"),
        ("{word} from [{from}]: {}{dots}", "{word} da [{from}]: {}{dots}"),
        ("missing field(s){at}: {}", "campo/i mancante/i{at}: {}"),
        ("field(s) not expected{at}: {}", "campo/i non atteso/i{at}: {}"),
        (", which are of different types: {} and {}", ", che sono di tipi diversi: {} e {}"),
        ("first difference at {path}: got {}, expected {}{kinds}", "prima differenza in {path}: ottenuto {}, atteso {}{kinds}"),
        ("the values are of different types: {} and {}", "i valori sono di tipi diversi: {} e {}"),
        ("(no line)", "(nessuna riga)"),
        (
            r#"first different line: line {}
  got:      {}
  expected: {}"#,
            r#"prima riga diversa: riga {}
  ottenuto: {}
  atteso:   {}"#,
        ),
        ("the program stopped with `fail`", "il programma si è fermato con `fail`"),
        ("the program stopped here", "il programma si è fermato qui"),
        ("an exit code goes from 0 to 255, not {code}", "un codice di uscita va da 0 a 255, non {code}"),
        ("the program stopped with exit({code})", "il programma si è fermato con exit({code})"),
        ("cannot pick a random element in an empty list", "impossibile scegliere un elemento a caso in una lista vuota"),
        ("random({lo} {hi}): the minimum is larger than the maximum", "random({lo} {hi}): il minimo è più grande del massimo"),
        ("`{name}` of an empty list", "`{name}` di una lista vuota"),
        ("`{name}` cannot compare {} and {}", "`{name}` non può confrontare {} e {}"),
        ("cannot take the square root of a negative number ({x})", "impossibile calcolare la radice quadrata di un numero negativo ({x})"),
        ("use `sqrt(abs(x))` if you want the root of its absolute value", "usa `sqrt(abs(x))` se vuoi la radice del suo valore assoluto"),
        ("cannot convert \"{s}\" to a whole number", "impossibile convertire \"{s}\" in un numero intero"),
        ("if the text may not be a number, use `parse_int(t)`: it gives `Ok(n)` or `Err(...)` that you can check", "se il testo potrebbe non essere un numero, usa `parse_int(t)`: dà `Ok(n)` o `Err(...)`, che puoi controllare"),
        ("cannot convert \"{s}\" to a decimal number", "impossibile convertire \"{s}\" in un numero decimale"),
        ("if the text may not be a number, use `parse_float(t)`, which gives `Ok(x)` or `Err(...)`", "se il testo potrebbe non essere un numero, usa `parse_float(t)`, che dà `Ok(x)` o `Err(...)`"),
        ("`{name}` needs a number from -1 to 1, not {x}", "`{name}` richiede un numero da -1 a 1, non {x}"),
        ("the logarithm only exists for positive numbers, not {x}", "il logaritmo esiste solo per i numeri positivi, non {x}"),
        ("invalid logarithm base: {base}", "base del logaritmo non valida: {base}"),
        ("`{f}` needs a single character, but \"{s}\" has {}", "`{f}` richiede un solo carattere, ma \"{s}\" ne ha {}"),
        ("`replace` cannot replace an empty text", "`replace` non può sostituire un testo vuoto"),
        ("{n} is not the number of a character", "{n} non è il numero di un carattere"),
        ("character numbers go from 0 to 1114111, except 55296 to 57343", "i numeri dei caratteri vanno da 0 a 1114111, tranne da 55296 a 57343"),
        ("the repeated text would be too large", "il testo ripetuto sarebbe troppo grande"),
        ("the repeated list would be too large", "la lista ripetuta sarebbe troppo grande"),
        ("this number has more than {} digits", "questo numero ha più di {} cifre"),
        ("\"{s}\" is not a whole number", "\"{s}\" non è un numero intero"),
        ("\"{s}\" is not a number", "\"{s}\" non è un numero"),
        ("JSON, line {line}, column {column}: {msg}", "JSON, riga {line}, colonna {column}: {msg}"),
        ("expected {what}, but found `{c}`", "atteso {what}, ma trovato `{c}`"),
        ("expected {what}, but the text ends", "atteso {what}, ma il testo finisce"),
        ("a value", "un valore"),
        ("the end of the text", "la fine del testo"),
        ("`,` or `]`", "`,` o `]`"),
        ("`,` or `}}`", "`,` o `}}`"),
        ("a name in quotes", "un nome tra virgolette"),
        ("invalid number: JSON writes numbers like 0, -12, 3.5 or 1e-3", "numero non valido: JSON scrive i numeri come 0, -12, 3.5 o 1e-3"),
        ("invalid escape: after `\\` comes one of \" \\ / b f n r t u", "sequenza di escape non valida: dopo `\\` viene uno tra \" \\ / b f n r t u"),
        ("a line break or a tab inside a text is written with `\\`: `\\n`, `\\t`", "un a capo o una tabulazione dentro un testo si scrive con `\\`: `\\n`, `\\t`"),
        ("a text is never closed: `\"` is missing", "un testo non viene mai chiuso: manca `\"`"),
        ("`\\u` must be followed by 4 hexadecimal digits", "`\\u` deve essere seguito da 4 cifre esadecimali"),
        ("invalid `\\u` escape: half of a character (a surrogate) without its other half", "escape `\\u` non valido: metà di un carattere (un surrogato) senza l'altra metà"),
        ("`to_json` indents by 16 spaces at most, not {n}", "`to_json` indenta al massimo di 16 spazi, non {n}"),
        ("the JSON text would be too large", "il testo JSON sarebbe troppo grande"),
        ("the values are nested too deeply to be indented: write them on one line, with `to_json(value)`", "i valori sono annidati troppo in profondità per essere indentati: scrivili su una riga, con `to_json(value)`"),
        ("`to_json` cannot write {} in JSON", "`to_json` non può scrivere {} in JSON"),
        ("JSON has no infinite numbers and no NaN", "JSON non ha numeri infiniti né NaN"),
        (
            r#"a dict is written as a JSON object only when its keys are all texts, or all symbols:
turn the keys into texts first, or write `entries(dict)`"#,
            r#"un dizionario si scrive come oggetto JSON solo quando le sue chiavi sono tutte testi, o tutte simboli:
trasforma prima le chiavi in testi, o scrivi `entries(dict)`"#,
        ),
        (
            r#"JSON only holds numbers, texts, true and false, lists, records and null (`None`):
turn your value into a record first, like {{kind: "Circle" radius: r}}"#,
            r#"JSON contiene solo numeri, testi, true e false, liste, record e null (`None`):
trasforma prima il tuo valore in un record, come {{kind: "Circle" radius: r}}"#,
        ),
        ("`sum` needs a list of numbers, but it contains {}", "`sum` richiede una lista di numeri, ma contiene {}"),
        ("`product` needs a list of numbers, but it contains {}", "`product` richiede una lista di numeri, ma contiene {}"),
        ("all the elements must be of the same kind: all numbers, or all texts...", "tutti gli elementi devono essere dello stesso tipo: tutti numeri, o tutti testi..."),
        ("the result of `windows` would be too large", "il risultato di `windows` sarebbe troppo grande"),
        ("the function `key` must give values of the same kind for every element: all numbers, or all texts...", "la funzione `key` deve dare valori dello stesso tipo per ogni elemento: tutti numeri, o tutti testi..."),
        ("`flatten` needs a list of lists, but it contains {}", "`flatten` richiede una lista di liste, ma contiene {}"),
        ("`from_entries` needs a list of [name value] pairs, but it contains {}", "`from_entries` richiede una lista di coppie [nome valore], ma contiene {}"),
        ("each pair is a list of two elements whose name is a text, like [\"age\" 36]", "ogni coppia è una lista di due elementi il cui nome è un testo, come [\"age\" 36]"),
        ("`unwrap` found `None`: there is no value", "`unwrap` ha trovato `None`: non c'è nessun valore"),
        ("handle the missing value with `match`, or give a default: `unwrap_or(x default)`", "gestisci il valore mancante con `match`, o dai un valore predefinito: `unwrap_or(x default)`"),
        ("`unwrap` found an error: {}", "`unwrap` ha trovato un errore: {}"),
        ("handle the error with `match`, pass it on with `?`, or give a default: `unwrap_or(x default)`", "gestisci l'errore con `match`, passalo avanti con `?`, o dai un valore predefinito: `unwrap_or(x default)`"),
        ("for a dict or a record, use `{cousin}`", "per un dizionario o un record, usa `{cousin}`"),
        ("to read every line until the end, use `input_lines()`: it gives `Ok(list of lines)`", "per leggere tutte le righe fino alla fine, usa `input_lines()`: dà `Ok(lista delle righe)`"),
        // crates/rythme-vm/src/check/indent.rs
        ("this line is not in the `else`", "questa riga non è dentro l'`else`"),
        ("runs in every case, after the `if`", "viene eseguita in ogni caso, dopo l'`if`"),
        ("this `if` has no `end`", "questo `if` non ha `end`"),
        ("to put it in the `else`, add `end` after the last line of the `if`; otherwise, align it with the `if`", "per metterla nell'`else`, aggiungi `end` dopo l'ultima riga dell'`if`; altrimenti, allineala con l'`if`"),
        // crates/rythme-vm/src/check/lost.rs
        ("to read a path that may be missing, write `dig({root} [{path}])`: it gives `Some(value)` or `None`", "per leggere un percorso che può mancare, scrivi `dig({root} [{path}])`: dà `Some(valore)` o `None`"),
        ("`main` is never called", "`main` non viene mai chiamata"),
        (
            r#"a program runs its lines from top to bottom, and does not call `main` by itself: add a last line
  {call}"#,
            r#"un programma esegue le sue righe dall'alto in basso, e non chiama `main` da solo: aggiungi un'ultima riga
  {call}"#,
        ),
        ("if `{s}` fails, nothing says so", "se `{s}` fallisce, niente lo segnala"),
        ("this may give an `Err(...)`, which is lost", "questo può dare un `Err(...)`, che va perso"),
        ("the error may come from here", "l'errore può venire da qui"),
        (
            r#"to stop the program with the reason, make the last line of `{s}` an `Ok(...)` (`Ok(())` if it has nothing to give), then write:
  unwrap({call})"#,
            r#"per fermare il programma dicendo il motivo, fai dell'ultima riga di `{s}` un `Ok(...)` (`Ok(())` se non ha niente da dare), poi scrivi:
  unwrap({call})"#,
        ),
        (
            r#"to stop the program with the reason, write:
  unwrap({call})
To go on, handle both cases with `match`; to ignore an error on purpose: `_ = {call}`"#,
            r#"per fermare il programma dicendo il motivo, scrivi:
  unwrap({call})
Per continuare, gestisci i due casi con `match`; per ignorare un errore apposta: `_ = {call}`"#,
        ),
        ("the task of `{s}` is never awaited", "il task di `{s}` non viene mai atteso"),
        ("stopped if the program ends first, and its error is lost", "viene fermato se il programma finisce prima, e il suo errore va perso"),
        (
            r#"to wait until it is done, write:
  {call}
To leave it alone on purpose: `_ = ...`"#,
            r#"per aspettare che finisca, scrivi:
  {call}
Per lasciarlo andare da solo, apposta: `_ = ...`"#,
        ),
        ("`{s}` is a function: to call it, write `{call}`", "`{s}` è una funzione: per chiamarla, scrivi `{call}`"),
        ("this line does nothing", "questa riga non fa niente"),
        (
            r#"a function cannot change a `{s}` defined outside of it: make the new value the last line of `{f}`, and keep it where you call it:
  {s} = {call}"#,
            r#"una funzione non può cambiare il nome `{s}` definito fuori: fai del nuovo valore l'ultima riga di `{f}`, e conservalo dove la chiami:
  {s} = {call}"#,
        ),
        ("this `{s}` is a new name of the function, and nothing uses it", "questo `{s}` è un nome nuovo, interno alla funzione, e niente lo usa"),
        ("this `{s}` stays as it is", "questo `{s}` resta com'è"),
        ("the new value of `{s}` is lost when the function ends", "il nuovo valore di `{s}` va perso quando la funzione finisce"),
        (
            r#"to give it back, add a last line to the function, just before its `end`:
  {s}"#,
            r#"per restituirlo, aggiungi un'ultima riga alla funzione, subito prima del suo `end`:
  {s}"#,
        ),
        ("`{s}` never gives `{wrap}(...)`", "`{s}` non dà mai `{wrap}(...)`"),
        ("this gives the value alone: {ty}", "questo dà il valore da solo: {ty}"),
        ("`{wrap}(...)` is expected here", "qui ci si aspetta `{wrap}(...)`"),
        (
            r#"a function that uses `?` gives its own value in `{wrap}(...)`:
  {wrap}({last})"#,
            r#"una funzione che usa `?` dà il proprio valore dentro `{wrap}(...)`:
  {wrap}({last})"#,
        ),
        ("this `return` leaves only this `fn`, and `each` ignores its value", "questo `return` esce solo da questa `fn`, e `each` ignora il suo valore"),
        ("in a loop, `return` leaves the whole function: `for {name} in {list} do ... end`", "in un ciclo, `return` esce dall'intera funzione: `for {name} in {list} do ... end`"),
        ("to go on to the next element, write `return` alone", "per passare all'elemento successivo, scrivi `return` da solo"),
        ("`{a}..{b}` is empty: this loop never runs", "`{a}..{b}` è vuoto: questo ciclo non viene mai eseguito"),
        ("{a} is more than {b}", "{a} è più grande di {b}"),
        ("to count down, write `for {name} in reverse({b}..{a}) do`", "per contare all'indietro, scrivi `for {name} in reverse({b}..{a}) do`"),
        ("in a text, `{{{n}}}` inserts the value {n}", "in un testo, `{{{n}}}` inserisce il valore {n}"),
        ("the regex gets `{n}`", "la regex riceve `{n}`"),
        ("to repeat {n} times in a regex, write `\\{{{n}\\}}`", "per ripetere {n} volte in una regex, scrivi `\\{{{n}\\}}`"),
        // crates/rythme-vm/src/check/needs.rs
        ("from how `{name}` uses `{p}`, it must be of type {kinds}", "da come `{name}` usa `{p}`, deve essere di tipo {kinds}"),
        ("`{name}` stops with this error, every time", "`{name}` si ferma con questo errore, ogni volta"),
        ("here", "qui"),
        ("in `{name}`: {label}", "in `{name}`: {label}"),
        ("`{name}` always fails with {}", "`{name}` fallisce sempre con {}"),
        ("fails every time", "fallisce ogni volta"),
        ("defined here", "definita qui"),
        ("from how `{name}` uses `{p}`, it needs: `{sig}`", "da come `{name}` usa `{p}`, richiede: `{sig}`"),
        // crates/rythme-vm/src/check/spaces.rs
        ("`{s} ({arg})` is two values here", "`{s} ({arg})` sono due valori qui"),
        ("`{s}` is not called", "`{s}` non viene chiamata"),
        ("to call `{s}`, write `{s}({arg})`, without a space", "per chiamare `{s}`, scrivi `{s}({arg})`, senza spazio"),
        ("to subtract, write `{one}`", "per sottrarre, scrivi `{one}`"),
        ("for an index, write `{one}`", "per un indice, scrivi `{one}`"),
        ("for a call, write `{one}`", "per una chiamata, scrivi `{one}`"),
        ("for a range, write `{one}`", "per un intervallo, scrivi `{one}`"),
        ("`{shown}` is two values here", "`{shown}` sono due valori qui"),
        ("a space before `{two}` separates them", "uno spazio prima di `{two}` li separa"),
        ("{one}; to keep two values, separate them with a comma, like the others", "{one}; per tenere due valori, separali con una virgola, come gli altri"),
        ("this `-` subtracts", "questo `-` sottrae"),
        ("written like a negative number", "scritto come un numero negativo"),
        ("write a space after `-` too: `{one}`; for two values, put them in a list: `[{two}]`", "scrivi anche uno spazio dopo `-`: `{one}`; per due valori, mettili in una lista: `[{two}]`"),
        ("Add a space after `-`", "Aggiungere uno spazio dopo `-`"),
        ("this `[` takes an element of the value before it", "questo `[` prende un elemento del valore che lo precede"),
        ("an index, written like a new list", "un indice, scritto come una nuova lista"),
        ("write the index without a space: `{one}`", "scrivi l'indice senza spazio: `{one}`"),
        ("Remove the space", "Togliere lo spazio"),
        ("this `(` calls `{name}`", "questo `(` chiama `{name}`"),
        ("a call, written like a new value", "una chiamata, scritta come un nuovo valore"),
        ("write the call without a space: `{name}(...)`", "scrivi la chiamata senza spazio: `{name}(...)`"),
        ("`{shown}` gives two arguments: a space before `-`, `[` or `(` starts a new value; for one, write `{one}`", "`{shown}` dà due argomenti: uno spazio prima di `-`, `[` o `(` inizia un nuovo valore; per uno solo, scrivi `{one}`"),
        ("in a list, a record or the arguments of a call, a space before `-x`, `[` or `(` starts a new value: `[1 -2]` is two numbers, `[x - 1]` one", "in una lista, un record o gli argomenti di una chiamata, uno spazio prima di `-x`, `[` o `(` inizia un nuovo valore: `[1 -2]` sono due numeri, `[x - 1]` uno solo"),
        // crates/rythme-syntax/src/parser.rs
        ("to call `{f}`, write `{f}(...)` without a space: in a list or the arguments of a call, a space before `(` starts a new value", "per chiamare `{f}`, scrivi `{f}(...)` senza spazio: in una lista o negli argomenti di una chiamata, uno spazio prima di `(` inizia un nuovo valore"),
        ("to keep both, give one of them another name", "per tenerle entrambe, dai un altro nome a una delle due"),
        (
            r#"a record needs no type: write it directly, like `{{name: "Ada" age: 36}}`;
to make a type of your own, give it a constructor: `type {name} = {name}({fields})`"#,
            r#"un record non ha bisogno di un tipo: scrivilo direttamente, come `{{nome: "Ada" anni: 36}}`;
per creare un tipo tuo, dagli un costruttore: `type {name} = {name}({fields})`"#,
        ),
        ("`a..b` includes `b`: `0..2` is `[0 1 2]`; to stop before `n`, write `0..n - 1`", "`a..b` include `b`: `0..2` è `[0 1 2]`; per fermarti prima di `n`, scrivi `0..n - 1`"),
        ("for a default value, write `unwrap_or({left} {default})`", "per un valore predefinito, scrivi `unwrap_or({left} {default})`"),
        ("`??` is not an operator in Rythme: this is `?` twice, then another value", "`??` non è un operatore in Rythme: è `?` due volte, poi un altro valore"),
        ("`??` is not an operator in Rythme", "`??` non è un operatore in Rythme"),
        ("the fields of a record are names; for any other key, use a dict: `dict([[{key} \"a\"]])`", "i campi di un record sono nomi; per qualsiasi altra chiave, usa un dizionario: `dict([[{key} \"a\"]])`"),
        ("for a field whose name is in `{key}`, write `put(record {key} value)`, or `from_entries([[{key} value]])`", "per un campo il cui nome è in `{key}`, scrivi `put(record {key} valore)`, o `from_entries([[{key} valore]])`"),
        (
            r#"on several lines, write `then`, then `end` after the last line:
  {word} {cond} then
    ...
  end"#,
            r#"su più righe, scrivi `then`, poi `end` dopo l'ultima riga:
  {word} {cond} then
    ...
  end"#,
        ),
        // crates/rythme-vm/src/check/assign.rs
        ("`{s}` is a function: it keeps its value", "`{s}` è una funzione: tiene il suo valore"),
        ("given another value here", "riceve un altro valore qui"),
        ("defined as a function here", "definita come funzione qui"),
        ("choose another name for this value", "scegli un altro nome per questo valore"),
        ("`{s}` is defined outside of this test, which cannot change it", "`{s}` è definito fuori da questo test, che non può cambiarlo"),
        ("`{s}` is defined outside of this function, which cannot change it", "`{s}` è definito fuori da questa funzione, che non può cambiarlo"),
        ("changed here", "cambiato qui"),
        (
            r#"a test has its own names, so that tests do not depend on each other: give this value another name, like
  new_{s} = ..."#,
            r#"un test ha i suoi nomi, così i test non dipendono l'uno dall'altro: dai un altro nome a questo valore, come
  new_{s} = ..."#,
        ),
        (
            r#"a function gives the new value back, and the code that calls it keeps it:
  {s} = f({s})
A loop (`for`, `while`) does change the names of the code it is in."#,
            r#"una funzione restituisce il nuovo valore, e il codice che la chiama lo tiene:
  {s} = f({s})
Un ciclo (`for`, `while`), invece, cambia i nomi del codice in cui si trova."#,
        ),
        // crates/rythme-vm/src/check.rs
        ("to change `{s}`, write `{s} {sign} {value}`", "per cambiare `{s}`, scrivi `{s} {sign} {value}`"),
        ("the `+` comes first here and gives a text: put the calculation between parentheses, `{a} + ({b} - {r})`", "qui il `+` viene per primo e dà un testo: metti il calcolo tra parentesi, `{a} + ({b} - {r})`"),
        ("`{builtin}` wants a function: `fn({param}) = {body}`", "`{builtin}` vuole una funzione: `fn({param}) = {body}`"),
        ("`{s} [...]` is read as an index, not as a call", "`{s} [...]` viene letto come un indice, non come una chiamata"),
        ("to call `{s}`, put its argument in parentheses: `{s}([...])`; for an index, write `{s}[...]` without a space", "per chiamare `{s}`, metti il suo argomento tra parentesi: `{s}([...])`; per un indice, scrivi `{s}[...]` senza spazio"),
        ("`{s} -...` is read as a subtraction, not as a call", "`{s} -...` viene letto come una sottrazione, non come una chiamata"),
        ("to call `{s}`, put its argument in parentheses: `{s}(-x)`; for a subtraction, write `{s} - x`", "per chiamare `{s}`, metti il suo argomento tra parentesi: `{s}(-x)`; per una sottrazione, scrivi `{s} - x`"),
        ("`{s}` is not a value here", "`{s}` qui non è un valore"),
        ("`{s}` is a function here", "`{s}` qui è una funzione"),
        ("because `{s}` is given a value here", "perché qui a `{s}` viene dato un valore"),
        ("a call without parentheses, like `{s} [1 2]` or `{s} -1`, is read so only when the file never gives `{s}` a value", "una chiamata senza parentesi, come `{s} [1 2]` o `{s} -1`, viene letta così solo quando il file non dà mai un valore a `{s}`"),
        ("the type `{name}` is part of Rythme", "il tipo `{name}` fa parte di Rythme"),
        ("give your type another name", "dai un altro nome al tuo tipo"),
        ("the type `{}` is already defined", "il tipo `{}` è già definito"),
        ("first defined here", "definito per la prima volta qui"),
        ("give it another name", "dagli un altro nome"),
        ("the field `{f}` appears twice in `{}`", "il campo `{f}` compare due volte in `{}`"),
        ("`{s}` is already the name of the file `{file}`", "`{s}` è già il nome del file `{file}`"),
        ("choose another name here, or give the file another one: `use ... as other_name`", "scegli un altro nome qui, o danne un altro al file: `use ... as other_name`"),
        ("`{s}` is already defined", "`{s}` è già definito"),
        ("defined again here", "definito di nuovo qui"),
        ("a constructor belongs to a single type: rename one of them", "un costruttore appartiene a un solo tipo: rinomina uno dei due"),
        ("to give several definitions to a function (one per case), write them one right after the other", "per dare più definizioni a una funzione (una per caso), scrivile una subito dopo l'altra"),
        ("`{s}` hides the built-in function `{s}`", "`{s}` nasconde la funzione predefinita `{s}`"),
        ("`{s}` hides the built-in value `{s}`", "`{s}` nasconde il valore predefinito `{s}`"),
        ("in this file, `{s}` will now mean your definition; choose another name to keep the built-in one", "in questo file, `{s}` ora indicherà la tua definizione; scegli un altro nome per tenere quella predefinita"),
        ("`{s}` is part of Rythme", "`{s}` fa parte di Rythme"),
        ("choose another name", "scegli un altro nome"),
        ("choose another name for one of them", "scegli un altro nome per uno dei due"),
        ("the result of `{name}` is lost", "il risultato di `{name}` va perso"),
        ("this value is lost", "questo valore va perso"),
        (
            r#"`{sig}` gives a new value, and changes nothing: `{name}` stays as it is.
To change `{name}`, give it the new value:
  {name} = {call}"#,
            r#"`{sig}` dà un nuovo valore, e non cambia niente: `{name}` resta com'è.
Per cambiare `{name}`, dagli il nuovo valore:
  {name} = {call}"#,
        ),
        (
            r#"`{sig}` gives a new value, and changes nothing.
To keep it, give it a name: `new = {sig}`"#,
            r#"`{sig}` dà un nuovo valore, e non cambia niente.
Per tenerlo, dagli un nome: `new = {sig}`"#,
        ),
        ("this test can never fail", "questo test non può mai fallire"),
        ("its result, {}, is never compared with what is expected", "il suo risultato, {}, non viene mai confrontato con quello atteso"),
        (
            r#"a test fails only when it stops with an error, or ends with `false`, `None` or `Err(...)`;
nothing in this one can"#,
            r#"un test fallisce solo quando si ferma con un errore, o finisce con `false`, `None` o `Err(...)`;
in questo, niente può farlo"#,
        ),
        ("compare the result with what you expect: `assert_eq(actual expected)`", "confronta il risultato con quello che ti aspetti: `assert_eq(actual expected)`"),
        ("remove `{name}` from the pattern, or write `{name}: _{name}` if this is on purpose", "togli `{name}` dal pattern, o scrivi `{name}: _{name}` se è voluto"),
        ("remove it, or name it `_{name}` if this is on purpose", "toglilo, o chiamalo `_{name}` se è voluto"),
        ("`{name}` is never used", "`{name}` non viene mai usato"),
        ("`{s}` appears twice in this pattern", "`{s}` compare due volte in questo pattern"),
        ("first here", "la prima volta qui"),
        ("use two different names, then compare them with `==` in a condition: `[a b] if a == b -> ...`", "usa due nomi diversi, poi confrontali con `==` in una condizione: `[a b] if a == b -> ...`"),
        ("`{s}` is used before being defined", "`{s}` viene usato prima di essere definito"),
        ("used here", "usato qui"),
        ("defined later, here", "definito dopo, qui"),
        ("move the definition above this line", "sposta la definizione sopra questa riga"),
        ("`{s}` is the name of the file `{file}`, not a value", "`{s}` è il nome del file `{file}`, non un valore"),
        ("write `{s}.` and the name of one of its definitions, like `{s}.{example}`", "scrivi `{s}.` e il nome di una delle sue definizioni, come `{s}.{example}`"),
        ("`{x}` is private to the file `{file}`", "`{x}` è privato del file `{file}`"),
        ("private", "privato"),
        ("a name starting with `_` can only be used in its own file", "un nome che inizia con `_` si può usare solo nel suo file"),
        ("to use it from other files, rename it without `_` in `{file}`", "per usarlo da altri file, rinominalo senza `_` in `{file}`"),
        ("the file `{file}` has no `{x}`", "il file `{file}` non ha `{x}`"),
        ("`{m}.{x}?` is a function of `{file}`, but without `(` right after it, `?` is the operator: call it, `{m}.{x}?(...)`, or give it as `fn(v) = {m}.{x}?(v)`", "`{m}.{x}?` è una funzione di `{file}`, ma senza `(` subito dopo, `?` è l'operatore: chiamala, `{m}.{x}?(...)`, o passala come `fn(v) = {m}.{x}?(v)`"),
        ("not in `{file}`", "non è in `{file}`"),
        ("did you mean `{m}.{best}`?", "intendevi `{m}.{best}`?"),
        ("`{file}` defines nothing that other files can use", "`{file}` non definisce niente che altri file possano usare"),
        ("`{file}` gives: {}{more}", "`{file}` offre: {}{more}"),
        ("`{name}` is private to the file `{file}`", "`{name}` è privato del file `{file}`"),
        ("unknown name `{name}`", "nome sconosciuto `{name}`"),
        ("not defined here", "non definito qui"),
        ("`{name}` is defined in `{file}`: write `{m}.{name}`", "`{name}` è definito in `{file}`: scrivi `{m}.{name}`"),
        ("`{name}` is defined in `{file}`: add `use {stem}` at the top of the file, then write `{stem}.{name}`", "`{name}` è definito in `{file}`: aggiungi `use {stem}` in cima al file, poi scrivi `{stem}.{name}`"),
        ("not defined", "non definito"),
        ("defined here, further down", "definito qui, più in basso"),
        ("in a block, a function can be used only after it, unless they are written one after the other with nothing between them: move `{name}` up, next to the function that uses it", "in un blocco, una funzione si può usare solo dopo di essa, a meno che non siano scritte una dopo l'altra senza niente in mezzo: sposta `{name}` più in alto, accanto alla funzione che la usa"),
        ("in a block, a name can be used only after the line that defines it: move `{name} = ...` up", "in un blocco, un nome si può usare solo dopo la riga che lo definisce: sposta `{name} = ...` più in alto"),
        ("did you mean `{best}`?", "intendevi `{best}`?"),
        ("to create your own kind of value, define a type: `type Name = {name}(field) | Other`", "per creare un tuo tipo di valore, definisci un tipo: `type Name = {name}(field) | Other`"),
        ("define it before using it: `{name} = ...` or `fn {name}(...) = ...`", "definiscilo prima di usarlo: `{name} = ...` o `fn {name}(...) = ...`"),
        ("this definition of `{name}` can never be used", "questa definizione di `{name}` non può mai essere usata"),
        ("this definition already accepts every argument", "questa definizione accetta già ogni argomento"),
        ("definitions are tried in order: put the most general one last", "le definizioni vengono provate in ordine: metti per ultima la più generale"),
        ("this definition already accepts these arguments", "questa definizione accetta già questi argomenti"),
        ("definitions are tried in order: remove this one, or change its patterns", "le definizioni vengono provate in ordine: togli questa, o cambia i suoi pattern"),
        ("this function receives {}, which never matches this pattern", "questa funzione riceve {}, che non corrisponde mai a questo pattern"),
        ("never matches", "non corrisponde mai"),
        ("`{name}` does not handle every possible argument", "`{name}` non gestisce ogni argomento possibile"),
        ("not handled: {}", "non gestito: {}"),
        ("add a definition for it, like `fn {name}({}) = ...`", "aggiungi una definizione per questo caso, come `fn {name}({}) = ...`"),
        ("the value {} does not match this pattern", "il valore {} non corrisponde a questo pattern"),
        ("a value of type {} never matches this pattern", "un valore di tipo {} non corrisponde mai a questo pattern"),
        ("`_` can only be used in patterns", "`_` si può usare solo nei pattern"),
        ("`_` means \"anything, ignored\"; give the value a real name to use it", "`_` significa \"qualsiasi cosa, ignorata\"; dai al valore un vero nome per usarlo"),
        ("`return` can only be used inside a function", "`return` si può usare solo dentro una funzione"),
        ("outside of a function, the code runs to its last line: put what follows in an `if`", "fuori da una funzione, il codice viene eseguito fino all'ultima riga: metti quello che segue in un `if`"),
        ("`?` can only be used inside a function", "`?` si può usare solo dentro una funzione"),
        ("outside of a function, handle the value with `match` or `unwrap_or`", "fuori da una funzione, gestisci il valore con `match` o `unwrap_or`"),
        ("`?` needs an Option or a Result, but got {}", "`?` richiede un Option o un Result, ma ha ricevuto {}"),
        ("`?` takes the value out of `Some(x)` / `Ok(x)`, and returns `None` / `Err(e)` from the current function", "`?` estrae il valore da `Some(x)` / `Ok(x)`, e restituisce `None` / `Err(e)` dalla funzione corrente"),
        ("the field `{k}` appears twice", "il campo `{k}` compare due volte"),
        ("`..` expects {expected} here, but got {}", "qui `..` si aspetta {expected}, ma ha ricevuto {}"),
        ("this value is not a function", "questo valore non è una funzione"),
        ("cannot be called", "non può essere chiamato"),
        ("to multiply, write `*` explicitly: `2 * (x + 1)`", "per moltiplicare, scrivi `*` esplicitamente: `2 * (x + 1)`"),
        ("to take one element, use brackets: `x[0]`; between two values, a `,` may be missing", "per prendere un elemento, usa le parentesi quadre: `x[0]`; tra due valori, forse manca una `,`"),
        ("to read a field, use a dot: `person.name`", "per leggere un campo, usa un punto: `person.name`"),
        ("`{s}` is not a function", "`{s}` non è una funzione"),
        ("`{s}` is {}", "`{s}` è {}"),
        ("returns {returned}", "restituisce {returned}"),
        ("this assertion always fails: {a} and {b} are never equal", "questa asserzione fallisce sempre: {a} e {b} non sono mai uguali"),
        (
            r#"one value is inside an Option or a Result: compare it with `Some(...)` or `Ok(...)`,
like `assert_eq(parse_int("3") Ok(3))`"#,
            r#"un valore è dentro un Option o un Result: confrontalo con `Some(...)` o `Ok(...)`,
come `assert_eq(parse_int("3") Ok(3))`"#,
        ),
        ("values of different kinds are never equal: Rythme never converts values to compare them", "valori di tipi diversi non sono mai uguali: Rythme non converte mai i valori per confrontarli"),
        ("these are two different types named `{name}`, defined in two files: their values are never equal", "sono due tipi diversi chiamati `{name}`, definiti in due file: i loro valori non sono mai uguali"),
        ("a constructor, shown as `<constructor ...>`", "un costruttore, mostrato come `<constructor ...>`"),
        ("a function, shown as `<fn ...>`", "una funzione, mostrata come `<fn ...>`"),
        ("this shows a function, not a value", "questo mostra una funzione, non un valore"),
        ("to show what it gives, call it: `{call}`", "per mostrare quello che dà, chiamala: `{call}`"),
        ("no definition of `{name}` accepts these arguments: {name}({})", "nessuna definizione di `{name}` accetta questi argomenti: {name}({})"),
        ("called here", "chiamata qui"),
        ("does not match", "non corrisponde"),
        ("add a definition that handles this case, for example one that ends with a plain name or `_`", "aggiungi una definizione che gestisca questo caso, per esempio una che finisce con un semplice nome o con `_`"),
        ("the field `{name}` is not a function", "il campo `{name}` non è una funzione"),
        ("`{name}` is {}", "`{name}` è {}"),
        ("to read the field, write it without parentheses: `.{name}`", "per leggere il campo, scrivilo senza parentesi: `.{name}`"),
        ("there is no function named `{shown}`", "non esiste una funzione chiamata `{shown}`"),
        ("`value.{shown}(...)` calls `{shown}(value ...)`, or the field `{shown}` of a record", "`value.{shown}(...)` chiama `{shown}(value ...)`, o il campo `{shown}` di un record"),
        ("`{name}` is a value, not a function", "`{name}` è un valore, non una funzione"),
        ("write `{name}` without parentheses", "scrivi `{name}` senza parentesi"),
        ("this record has no field `{name}`", "questo record non ha il campo `{name}`"),
        ("unknown field", "campo sconosciuto"),
        ("the record is empty: {{}}", "il record è vuoto: {{}}"),
        ("its fields are: {}", "i suoi campi sono: {}"),
        ("to get an Option instead of an error, use `get(record \"{name}\")`", "per ottenere un Option invece di un errore, usa `get(record \"{name}\")`"),
        ("{} has no fields", "{} non ha campi"),
        ("no field `{name}` here", "nessun campo `{name}` qui"),
        ("did you mean `.{best}`? (`value.{best}` calls `{best}(value)`)", "intendevi `.{best}`? (`value.{best}` chiama `{best}(value)`)"),
        ("did you mean `.{best}`? (a field of this record)", "intendevi `.{best}`? (un campo di questo record)"),
        ("`{c}` has no field `{name}`", "`{c}` non ha il campo `{name}`"),
        ("no variant of `{tn}` has a field `{name}`", "nessuna variante di `{tn}` ha un campo `{name}`"),
        ("`{c}` has no fields", "`{c}` non ha campi"),
        ("the fields of `{c}` are: {}", "i campi di `{c}` sono: {}"),
        ("the variants of `{tn}` have no fields", "le varianti di `{tn}` non hanno campi"),
        ("their fields are: {}", "i loro campi sono: {}"),
        ("a value of type `{tn}` may be another variant: use `match` to handle each case", "un valore di tipo `{tn}` può essere un'altra variante: usa `match` per gestire ogni caso"),
        ("cannot use `[...]` on {}", "impossibile usare `[...]` su {}"),
        ("`[...]` works on lists, texts, records and dicts", "`[...]` funziona su liste, testi, record e dizionari"),
        ("an index must be a whole number (Int), but got {}", "un indice deve essere un numero intero (Int), ma ha ricevuto {}"),
        ("the name of a field must be a text, but got {}", "il nome di un campo deve essere un testo, ma ha ricevuto {}"),
        ("read a field with `record[\"name\"]` or `record.name`", "leggi un campo con `record[\"name\"]` o `record.name`"),
        ("this record has no field `{k}`", "questo record non ha il campo `{k}`"),
        ("use `get(record key)` to receive an Option instead", "usa `get(record key)` per ricevere invece un Option"),
        ("{} and {}", "{} e {}"),
        ("a range needs whole numbers, but got {got}", "un intervallo richiede numeri interi, ma ha ricevuto {got}"),
        ("example: `1..10` is the list of the numbers from 1 to 10", "esempio: `1..10` è la lista dei numeri da 1 a 10"),
        ("cannot use `-` on {}", "impossibile usare `-` su {}"),
        ("a condition must be `true` or `false`, but this is {}", "una condizione deve essere `true` o `false`, ma questa è {}"),
        ("not a Bool", "non è un Bool"),
        ("compare it explicitly, for example `x != 0` or `x > 0`", "confrontala esplicitamente, per esempio `x != 0` o `x > 0`"),
        ("to test if it is empty, use `is_empty(x)` or `not is_empty(x)`", "per verificare se è vuoto, usa `is_empty(x)` o `not is_empty(x)`"),
        ("use `is_some(x)`, `is_ok(x)`, or `match` to look inside", "usa `is_some(x)`, `is_ok(x)`, o `match` per guardare dentro"),
        ("cannot use `{sym}` with {ln} and {rn}", "impossibile usare `{sym}` con {ln} e {rn}"),
        ("cannot use `{sym}` with {ln}", "impossibile usare `{sym}` con {ln}"),
        ("cannot use `{sym}` with {rn}", "impossibile usare `{sym}` con {rn}"),
        ("`{name} -x` subtracts here; to call `{name}`, write `{name}(-x)`", "`{name} -x` qui sottrae; per chiamare `{name}`, scrivi `{name}(-x)`"),
        ("to join two sets or two dicts, use `union(a b)`; to take one away from the other, `difference(a b)`", "per unire due insiemi o due dizionari, usa `union(a b)`; per togliere l'uno dall'altro, `difference(a b)`"),
        (
            r#"to build a text with a value inside, use braces: "total: {{x}}"
or convert the value first: text(x)"#,
            r#"per costruire un testo con dentro un valore, usa le graffe: "totale: {{x}}"
o converti prima il valore: text(x)"#,
        ),
        ("to add one element to a list, use `push(list x)` or `[..list x]`", "per aggiungere un elemento a una lista, usa `push(list x)` o `[..list x]`"),
        ("to repeat a text or a list, use `repeat(x n)`", "per ripetere un testo o una lista, usa `repeat(x n)`"),
        ("convert the text to a number first, with `int(t)` or `float(t)`", "converti prima il testo in un numero, con `int(t)` o `float(t)`"),
        ("only values of the same kind can be compared", "solo valori dello stesso tipo si possono confrontare"),
        ("this comparison is always false: {ln} and {rn} are never equal", "questo confronto è sempre falso: {ln} e {rn} non sono mai uguali"),
        ("this comparison is always true: {ln} and {rn} are never equal", "questo confronto è sempre vero: {ln} e {rn} non sono mai uguali"),
        ("to look inside an Option, use `match`, `unwrap_or(x default)` or `is_some(x)`", "per guardare dentro un Option, usa `match`, `unwrap_or(x default)` o `is_some(x)`"),
        ("Rythme never converts values to compare them: convert one side first, with `text(x)` or `int(t)`", "Rythme non converte mai i valori per confrontarli: converti prima un lato, con `text(x)` o `int(t)`"),
        ("this case can never be reached", "questo caso non può mai essere raggiunto"),
        ("this case already handles everything", "questo caso gestisce già tutto"),
        ("cases are tried in order: put `_` last", "i casi vengono provati in ordine: metti `_` per ultimo"),
        ("this case already handles these values", "questo caso gestisce già questi valori"),
        ("a value goes to the first case that fits: remove this case, or change it", "un valore va al primo caso che gli corrisponde: togli questo caso, o cambialo"),
        ("no case of this `match` handles {}", "nessun caso di questo `match` gestisce {}"),
        ("this value", "questo valore"),
        ("add a case for this value, or a last case `_ -> ...` that handles everything else", "aggiungi un caso per questo valore, o un ultimo caso `_ -> ...` che gestisca tutto il resto"),
        ("this `match` does not handle every case", "questo `match` non gestisce ogni caso"),
        ("add a last case `_ -> ...` for all the other values", "aggiungi un ultimo caso `_ -> ...` per tutti gli altri valori"),
        ("add the missing cases, like `{} -> ...`, or a last case `_ -> ...`", "aggiungi i casi mancanti, come `{} -> ...`, o un ultimo caso `_ -> ...`"),
        ("unknown constructor `{n}`", "costruttore sconosciuto `{n}`"),
        ("constructors are defined with `type`: `type Name = {n}(field) | Other`", "i costruttori si definiscono con `type`: `type Name = {n}(field) | Other`"),
        ("`{name}` has {} field(s), but this pattern gives {}", "`{name}` ha {} campo/i, ma questo pattern ne dà {}"),
        ("write it like `{example}`", "scrivilo come `{example}`"),
        ("this range never matches", "questo intervallo non corrisponde mai"),
        ("no number goes from {lo} up to {hi}", "nessun numero va da {lo} fino a {hi}"),
        ("a range goes from the smaller number to the larger one: `{hi}..{lo}`", "un intervallo va dal numero più piccolo al più grande: `{hi}..{lo}`"),
        ("patterns joined with `|` cannot give names (here `{s}`)", "i pattern uniti con `|` non possono dare nomi (qui `{s}`)"),
        ("write separate cases instead", "scrivi invece casi separati"),
        ("handles some of these numbers", "gestisce alcuni di questi numeri"),
        ("together, the cases before it already handle all its numbers: remove it, or change it", "insieme, i casi prima di questo gestiscono già tutti i suoi numeri: toglilo, o cambialo"),
        ("these ranges overlap", "questi intervalli si sovrappongono"),
        ("{both} is also here", "anche {both} è qui"),
        ("{both} goes here, the first that fits", "{both} va qui, il primo che corrisponde"),
        ("both ends of a range are included: make the ranges follow each other without overlapping, like `0..9` then `10..19`", "entrambi gli estremi di un intervallo sono inclusi: fai in modo che gli intervalli si seguano senza sovrapporsi, come `0..9` poi `10..19`"),
        ("use `match` to handle the different possible shapes of a value", "usa `match` per gestire le diverse forme possibili di un valore"),
        ("a value of type {}", "un valore di tipo {}"),
        ("this line computes a value but does nothing with it", "questa riga calcola un valore ma non ne fa niente"),
        (
            r#"a line that starts with `-` is a new statement. To continue the line above,
end that line with `-` instead:
  total = price -
    discount"#,
            r#"una riga che inizia con `-` è una nuova istruzione. Per continuare la riga sopra,
termina invece quella riga con `-`:
  total = price -
    discount"#,
        ),
        (
            r#"to keep the value, give it a name: `result = ...`; to show it: `print(...)`.
Alone on its line, `x + 1` computes a result that nothing keeps."#,
            r#"per tenere il valore, dagli un nome: `result = ...`; per mostrarlo: `print(...)`.
Da solo sulla sua riga, `x + 1` calcola un risultato che niente conserva."#,
        ),
        ("this is a task, the call of an `async fn`: write `await` before it to use its result, like `await total(x) + 1`", "questo è un task, la chiamata di una `async fn`: scrivi `await` davanti per usarne il risultato, come `await total(x) + 1`"),
        ("this `if` has no `else`", "questo `if` non ha `else`"),
        ("this value is only given in one case", "questo valore viene dato in un solo caso"),
        ("in this `if`", "in questo `if`"),
        (
            r#"to give a value, `if` needs both cases:
  if age >= 18 then "adult" else "minor""#,
            r#"per dare un valore, `if` richiede entrambi i casi:
  if age >= 18 then "maggiorenne" else "minorenne""#,
        ),
        ("add `use {s}` at the top of the file: `{x}` is defined in `{file}`, in this folder", "aggiungi `use {s}` in cima al file: `{x}` è definito in `{file}`, in questa cartella"),
        ("a name of this loop only", "un nome che vale solo in questo ciclo"),
        (
            r#"to keep the last `{name}`, give another name a first value before the loop, like `last_{name} = {first}`,
then write `last_{name} = {name}` in the loop"#,
            r#"per conservare l'ultimo `{name}`, dai un primo valore a un altro nome prima del ciclo, come `ultimo_{name} = {first}`,
poi scrivi `ultimo_{name} = {name}` nel ciclo"#,
        ),
        (
            r#"after the block, `{s}` is the built-in function again. To keep a value, give another name a first value before the block, like
  my_{s} = ..."#,
            r#"dopo il blocco, `{s}` è di nuovo la funzione predefinita. Per conservare un valore, dai un primo valore a un altro nome prima del blocco, come
  mio_{s} = ..."#,
        ),
        (
            r#"`{s}` is a built-in function: first give a value to a name of your own, like
  my_{s} = {first}"#,
            r#"`{s}` è una funzione predefinita: scegli un nome tuo e dagli un valore prima, come
  mio_{s} = {first}"#,
        ),
        ("here, it gets a value of type {}", "qui riceve un valore di tipo {}"),
        ("{low}_value", "valore_{low}"),
        ("`{shown}` cannot name a value: it starts with a capital letter", "`{shown}` non può essere il nome di un valore: inizia con una maiuscola"),
        ("a capital letter", "una maiuscola"),
        ("a name for a value starts with a small letter: `{low} = {value}` (capitals are for types and their cases)", "il nome di un valore inizia con una minuscola: `{low} = {value}` (le maiuscole sono per i tipi e i loro casi)"),
        ("did you mean `{best}`? (capital and small letters are different)", "intendevi `{best}`? (maiuscole e minuscole sono diverse)"),
        ("if it is a text, write it between quotes: `\"{name}\"`", "se è un testo, scrivilo tra virgolette: `\"{name}\"`"),
        // crates/rythme-base/src/diagnostic.rs
        ("error", "errore"),
        ("warning", "avviso"),
        ("help", "aiuto"),
        ("note", "nota"),
        ("call trace (most recent first):", "chiamate in corso (la più recente per prima):"),
        ("an anonymous function", "una funzione anonima"),
        ("in", "in"),
        ("called at", "chiamata in"),
        ("and {} more calls", "e altre {} chiamate"),
        ("more about this error: `rythme explain {}`", "altro su questo errore: `rythme explain {}`"),
        // src/doc.rs
        ("`{a}` needs a file name, like `rythme doc geometry.ry --out geometry.html`", "`{a}` richiede un nome di file, come `rythme doc geometry.ry --out geometry.html`"),
        ("unknown option `{o}` for `rythme doc`", "opzione sconosciuta `{o}` per `rythme doc`"),
        (
            r#"
did you mean `{best}`?"#,
            r#"
intendevi `{best}`?"#,
        ),
        (
            r#"
see `rythme help doc`"#,
            r#"
vedi `rythme help doc`"#,
        ),
        (
            r#"which files? Example: rythme doc geometry.ry
  a folder documents all its .ry files: rythme doc .
  --html writes one HTML page instead of Markdown
  --out FILE writes to a file (a name ending with .html gives HTML)
see `rythme help doc`"#,
            r#"quali file? Esempio: rythme doc geometry.ry
  una cartella documenta tutti i suoi file .ry: rythme doc .
  --html scrive una pagina HTML invece di Markdown
  --out FILE scrive in un file (un nome che finisce con .html dà HTML)
vedi `rythme help doc`"#,
        ),
        ("no .ry file in `{target}`", "nessun file .ry in `{target}`"),
        ("Documentation of {one}", "Documentazione di {one}"),
        ("Documentation", "Documentazione"),
        ("written: {file}", "scritto: {file}"),
        ("cannot write the file `{file}`: {e}", "impossibile scrivere il file `{file}`: {e}"),
        ("Types", "Tipi"),
        ("Functions", "Funzioni"),
        ("Values", "Valori"),
        ("Tests", "Test"),
        ("Uses", "Usa"),
        ("Contents", "Indice"),
        ("Built-in functions mentioned", "Funzioni predefinite citate"),
        ("Example", "Esempio"),
        ("Nothing public to document.", "Niente di pubblico da documentare."),
        ("Documentation written by `rythme doc`", "Documentazione scritta da `rythme doc`"),
        ("Example:", "Esempio:"),
        (" as {open}{n}{close}", " come {open}{n}{close}"),
        (": ", ": "),
        // src/driver.rs
        ("`{shown}` is a folder, not a file", "`{shown}` è una cartella, non un file"),
        ("give a file inside it, like {}", "indica un file al suo interno, come {}"),
        ("file `{shown}` not found", "file `{shown}` non trovato"),
        ("no permission to read the file `{shown}`", "nessun permesso di leggere il file `{shown}`"),
        ("cannot read the file `{shown}`: {e}", "impossibile leggere il file `{shown}`: {e}"),
        ("the file `{shown}` is not text in the UTF-8 encoding (unexpected byte on line {line})", "il file `{shown}` non è testo nella codifica UTF-8 (byte inatteso alla riga {line})"),
        ("it looks like it was saved in UTF-16", "sembra che sia stato salvato in UTF-16"),
        ("save it again with the UTF-8 encoding (most editors have it in \"Save as\" or in the status bar)", "salvalo di nuovo con la codifica UTF-8 (la maggior parte degli editor la offre in \"Salva con nome\" o nella barra di stato)"),
        ("(`{name}` now has {n} definitions, tried in order; :reset to start again)", "(`{name}` ora ha {n} definizioni, provate in ordine; :reset per ricominciare)"),
        ("file `{p}` not found", "file `{p}` non trovato"),
        ("looked for: {}", "cercato: {}"),
        ("the Rythme files there are: {}{more}", "i file Rythme lì sono: {}{more}"),
        ("the path is relative to the folder of the file that contains `use`", "il percorso è relativo alla cartella del file che contiene `use`"),
        ("`{p}` uses itself", "`{p}` usa se stesso"),
        ("`{last}` and `{first}` use each other", "`{last}` e `{first}` si usano a vicenda"),
        ("the circle: {}", "il cerchio: {}"),
        ("files cannot use each other: move what both need into a third file, used by both", "i file non possono usarsi a vicenda: sposta quello che serve a entrambi in un terzo file, usato da tutti e due"),
        ("the name `{n}` is given to two files: `{first}` and `{second}`", "il nome `{n}` è dato a due file: `{first}` e `{second}`"),
        ("give this one another name: `use ... as other_name`", "dai a questo un altro nome: `use ... as other_name`"),
        ("`{s}` is defined by two used files: `{first}` and `{second}`", "`{s}` è definito da due file usati: `{first}` e `{second}`"),
        ("use the files with their names, without quotes, and write which one you mean: `use geometry`, then `geometry.{s}`", "usa i file con i loro nomi, senza virgolette, e scrivi quale intendi: `use geometry`, poi `geometry.{s}`"),
        ("(read again after a change: {files})", "(riletto dopo una modifica: {files})"),
        ("(the old version is kept: {files})", "(resta la versione precedente: {files})"),
        ("this file is elsewhere: write `{right}`", "questo file si trova altrove: scrivi `{right}`"),
        // src/exercise.rs
        ("which exercise? Example: rythme exercise start 1   (`rythme exercise list` shows them all)", "quale esercizio? Esempio: rythme exercise start 1   (`rythme exercise list` li mostra tutti)"),
        ("which file? Example: rythme exercise check 01-values.ry", "quale file? Esempio: rythme exercise check 01-values.ry"),
        ("unknown action `{other}` for `rythme exercise`", "azione sconosciuta `{other}` per `rythme exercise`"),
        (
            r#"
did you mean `rythme exercise {best}`?"#,
            r#"
intendevi `rythme exercise {best}`?"#,
        ),
        (
            r#"
the actions are: list, start NAME, check FILE (see `rythme help exercises`)"#,
            r#"
le azioni sono: list, start NOME, check FILE (vedi `rythme help exercises`)"#,
        ),
        ("{} exercises for a first course, from the first values to tests, from ★☆☆ (easy) to ★★★.", "{} esercizi per un primo corso, dai primi valori ai test, da ★☆☆ (facile) a ★★★."),
        (
            r#"Start one:       rythme exercise start 1
Check your work: rythme exercise check {}.ry"#,
            r#"Inizia un esercizio:      rythme exercise start 1
Controlla il tuo lavoro:  rythme exercise check {}.ry"#,
        ),
        ("there is no exercise `{name}`", "non esiste l'esercizio `{name}`"),
        (
            r#"
the exercises are numbered from 1 to {}: `rythme exercise list` shows them"#,
            r#"
gli esercizi sono numerati da 1 a {}: `rythme exercise list` li mostra"#,
        ),
        ("`{file}` already exists here: open it to continue, or rename it to start again", "`{file}` esiste già qui: aprilo per continuare, o rinominalo per ricominciare"),
        ("cannot write `{file}`: {error}", "impossibile scrivere `{file}`: {error}"),
        (
            r#"Created {file}: exercise {} · {title}  {level}

Open it, read the statement and the hints at the top, and replace each
`fail("to do")` with your code. Then check your work:

  rythme exercise check {file}"#,
            r#"Creato {file}: esercizio {} · {title}  {level}

Aprilo, leggi la consegna e i suggerimenti in alto, e sostituisci ogni
`fail("da fare")` con il tuo codice. Poi controlla il tuo lavoro:

  rythme exercise check {file}"#,
        ),
        ("file `{name}` not found", "file `{name}` non trovato"),
        (
            r#"
to start this exercise: rythme exercise start {}"#,
            r#"
per iniziare questo esercizio: rythme exercise start {}"#,
        ),
        (
            r#"✗ The file has errors, so its tests could not run.
  Fix the first error above, then check again."#,
            r#"✗ Il file ha errori, quindi i suoi test non sono potuti partire.
  Correggi il primo errore qui sopra, poi controlla di nuovo."#,
        ),
        ("✗ This file has no tests. An exercise comes with its tests: is it the right file?", "✗ Questo file non ha test. Un esercizio arriva con i suoi test: è il file giusto?"),
        ("✓ Well done: all {total} tests pass!", "✓ Ben fatto: tutti i {total} test passano!"),
        (
            r#"  Next exercise: {title}  {level}
    rythme exercise start {}"#,
            r#"  Prossimo esercizio: {title}  {level}
    rythme exercise start {}"#,
        ),
        ("  That was the last exercise: you have finished them all. Congratulations!", "  Era l'ultimo esercizio: li hai finiti tutti. Complimenti!"),
        ("✗ All {total} tests pass, but...", "✗ Tutti i {total} test passano, ma..."),
        ("✗ {passed} of {total} tests pass. Keep going!", "✗ {passed} test su {total} passano. Continua così!"),
        (
            r#"  - The tests of the exercise were changed: the exercise is solved when its own tests
    pass. `rythme exercise start {number}` gives a fresh copy (rename your file first)."#,
            r#"  - I test dell'esercizio sono stati cambiati: l'esercizio è risolto quando passano
    i suoi test. `rythme exercise start {number}` dà una copia nuova (prima rinomina il tuo file)."#,
        ),
        ("  - Some functions are still to do: replace each `fail(\"to do\")` with your code.", "  - Alcune funzioni sono ancora da fare: sostituisci ogni `fail(\"da fare\")` con il tuo codice."),
        (
            r#"  - Start with the first failure above: compare what you got with what was expected.
  - Stuck? Read the hints at the top of the file, or `rythme help NAME` for a function."#,
            r#"  - Comincia dal primo fallimento qui sopra: confronta quello che hai ottenuto con quello atteso.
  - Bloccato? Leggi i suggerimenti in cima al file, o `rythme help NOME` per una funzione."#,
        ),
        // crates/rythme-syntax/src/format.rs
        ("`{name}` could not be formatted safely, so it was left as it is", "`{name}` non si poteva formattare in modo sicuro, quindi è stato lasciato com'è"),
        ("this is a bug in Rythme, not in your program: please report it, with the file, at https://github.com/maxlestage/Rythme/issues", "è un errore di Rythme, non del tuo programma: segnalalo, con il file, su https://github.com/maxlestage/Rythme/issues"),
        ("unknown option `{o}` for `rythme fmt`", "opzione sconosciuta `{o}` per `rythme fmt`"),
        (
            r#"
see `rythme help fmt`"#,
            r#"
vedi `rythme help fmt`"#,
        ),
        (
            r#"which files? Example: rythme fmt hello.ry
  a folder formats all its .ry files: rythme fmt .
  - reads the code from the standard input
  --check only checks, for continuous integration
see `rythme help fmt`"#,
            r#"quali file? Esempio: rythme fmt hello.ry
  una cartella formatta tutti i suoi file .ry: rythme fmt .
  - legge il codice dall'input standard
  --check controlla soltanto, per l'integrazione continua
vedi `rythme help fmt`"#,
        ),
        ("needs formatting: {shown}", "da formattare: {shown}"),
        ("cannot write the file `{shown}`: {e}", "impossibile scrivere il file `{shown}`: {e}"),
        ("formatted: {shown}", "formattato: {shown}"),
        ("needs formatting: <stdin>", "da formattare: <stdin>"),
        ("{changed} file(s) formatted, {unchanged} already formatted", "{changed} file formattati, {unchanged} già formattati"),
        ("✓ {unchanged} file(s) already formatted", "✓ {unchanged} file già formattati"),
        ("✗ {changed} file(s) to format, {unchanged} already formatted; `rythme fmt` (without --check) formats them", "✗ {changed} file da formattare, {unchanged} già formattati; `rythme fmt` (senza --check) li formatta"),
        ("✗ {errors} file(s) left as they are because of errors", "✗ {errors} file lasciati come sono a causa di errori"),
        ("file or folder `{shown}` not found", "file o cartella `{shown}` non trovato"),
        ("did you mean `{}`?", "intendevi `{}`?"),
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
            r#"Rythme {v} — aiuto

Comandi
  rythme                    modalità interattiva (prova il codice riga per riga)
  rythme file.ry            esegue un programma
  rythme run --seed 42 f.ry lo esegue ogni volta con le stesse estrazioni di random
  rythme check file.ry      trova i problemi senza eseguire il programma
  rythme verify file.ry     dire quali promesse sono provate (rythme help promises)
  rythme fix file.ry        applica le correzioni sicure di quei problemi (--dry-run: le mostra soltanto)
  rythme test file.ry       esegue i test di un file (o di una cartella)
  rythme fmt file.ry        dà al codice il suo formato ufficiale (--check: controlla soltanto)
  rythme doc file.ry        scrive la sua documentazione, in Markdown (--html: una pagina web)
  rythme steps file.ry      mostra il calcolo passo per passo (fib(3) → fib(2) + fib(1) → ...)
  rythme debug file.ry      mette in pausa il programma dove vuoi e ne guarda i valori
  rythme profile file.ry    mostra dove il programma passa il suo tempo
  rythme bench a.ry b.ry    dice quanto tempo impiegano i programmi e qual è il più veloce
  rythme exercise           esercizi corretti automaticamente (list, start, check)
  rythme new NOME           crea un progetto (rythme.toml, src/, tests/)
  rythme install            scarica le dipendenze del progetto
  rythme add NOME           aggiunge al progetto un pacchetto del registro (rythme search PAROLE li trova)
  rythme learn              visita guidata del linguaggio, passo per passo
  rythme help ARGOMENTO     aiuto su un argomento o una funzione
  rythme explain E003       spiega un codice di errore
  rythme help llms          tutto il linguaggio in un solo testo, per gli assistenti di IA
  rythme -e "codice"        esegue un pezzo di codice
  rythme lsp                server del linguaggio, per gli editor (VS Code, Neovim...)
  rythme mcp                server per gli assistenti di IA (Model Context Protocol)
  opzione --lang CODICE     lingua dei messaggi: en, fr, es, de, pt, zh, it, ja (o RYTHME_LANG)

Argomenti (rythme help ARGOMENTO)
  start       il linguaggio in un minuto
  essentials  le nozioni e le funzioni che servono alla maggior parte dei programmi
  syntax      tutta la sintassi in una pagina
  functions   funzioni, |>, ricorsione
  lists       le liste e le loro funzioni
  text        i testi
  records     i record {{nome: valore}}
  dicts       dizionari e insiemi: dict(...), set(...)
  types       i tuoi tipi, e i tipi scritti nel codice
  promises    ciò che serve a una funzione e ciò che dà, controllato: requires, ensures
  match       scegliere secondo la forma di un valore
  errors      Option, Result e ?
  functional  i cicli (for, while), e le funzioni che li sostituiscono
  tests       scrivere ed eseguire test
  exercises   esercizi per imparare, con i loro test
  modules     usare più file
  system      file, cartelle, percorsi, opzioni, input, codici di uscita
  projects    progetti e pacchetti: rythme new, rythme.toml, rythme install
  packages    il registro dei pacchetti: rythme search, add, publish, login
  dates       date e orari: now(), today(), calendario, ISO 8601
  regex       cercare, tagliare e sostituire con le espressioni regolari
  csv         le tabelle dei fogli di calcolo: csv_parse, csv_records, csv_format
  random      il caso, e di nuovo le stesse estrazioni con un seme
  ml          apprendimento automatico e IA: vettori, statistica, pendenze, grafici, HTTP
  server      un piccolo server web: serve(port handler)
  terminal    colori, il cursore, i tasti uno alla volta: menu e giochi
  repl        la modalità interattiva
  fmt         il formato ufficiale del codice (rythme fmt)
  doc         la documentazione dai commenti ## (rythme doc)
  steps       il calcolo mostrato passo per passo (rythme steps)
  debug       il debugger: punti di interruzione, riga per riga, valori (rythme debug)
  profile     dove un programma passa il suo tempo (rythme profile)
  bench       quanto tempo impiegano i programmi, a confronto (rythme bench)
  editors     Rythme nel tuo editor (VS Code, Neovim, Helix...)
  python      se vieni da Python: che cosa cambia, fianco a fianco
  ruby        se vieni da Ruby: blocchi, simboli, catene di metodi
  javascript  se vieni da JavaScript: la sua libreria standard in Rythme
  rebol       se vieni da REBOL: poche parole, read e write, probe
  builtins    tutte le funzioni predefinite

Una funzione precisa: rythme help map
"#,
        ),
        (
            r#"pi
  The number π = 3.141592653589793."#,
            r#"pi
  Il numero π = 3.141592653589793."#,
        ),
        ("The function:", "La funzione:"),
        ("No help found for `{name}`.", "Nessun aiuto trovato per `{name}`."),
        (
            r#"
Did you mean `{best}`?"#,
            r#"
Intendevi `{best}`?"#,
        ),
        (
            r#"
See the list of topics with `rythme help`."#,
            r#"
Vedi l'elenco degli argomenti con `rythme help`."#,
        ),
        ("keyword", "parola chiave"),
        (
            r#"  More: rythme help {topic}
"#,
            r#"  Altro: rythme help {topic}
"#,
        ),
        (
            r#"BUILT-IN FUNCTIONS
"#,
            r#"FUNZIONI PREDEFINITE
"#,
        ),
        ("the number π", "il numero π"),
        ("build an Option or a Result", "costruisce un Option o un Result"),
        (
            r#"
Details and example for one function: rythme help NAME (or help(NAME) in code)
Their names in Ruby, REBOL and JavaScript: rythme help ruby, rythme help rebol, rythme help javascript
"#,
            r#"
Dettagli ed esempio per una funzione: rythme help NOME (o help(NOME) nel codice)
I loro nomi in Ruby, REBOL e JavaScript: rythme help ruby, rythme help rebol, rythme help javascript
"#,
        ),
        (
            r#"help(x) explains x: a function (help(map)), a topic (help("lists")), or a value (help([1 2])).
Topics: start, syntax, functions, lists, text, records, types, match, errors, functional, tests, modules, builtins."#,
            r#"help(x) spiega x: una funzione (help(map)), un argomento (help("lists")) o un valore (help([1 2])).
Argomenti: start, syntax, functions, lists, text, records, types, match, errors, functional, tests, modules, builtins."#,
        ),
        (
            r#"  (no documentation: write `## description` on the line above `fn`)
"#,
            r#"  (nessuna documentazione: scrivi `## descrizione` sulla riga sopra `fn`)
"#,
        ),
        ("defined at", "definita in"),
        (
            r#"This is a value of type {ty}: {}
"#,
            r#"Questo è un valore di tipo {ty}: {}
"#,
        ),
        (
            r#"Useful functions: {}
"#,
            r#"Funzioni utili: {}
"#,
        ),
        (
            r#"Also: {also}
"#,
            r#"Vedi anche: {also}
"#,
        ),
        (
            r#"Use `match` to handle each variant of `{}`.
"#,
            r#"Usa `match` per gestire ogni variante di `{}`.
"#,
        ),
        (
            r#"
`main` is a name like any other: a program runs its lines from top to bottom.
If you write a function `main`, call it on the last line: `main()`"#,
            r#"
`main` è un nome come un altro: un programma esegue le sue righe dall'alto in basso.
Se scrivi una funzione `main`, chiamala nell'ultima riga: `main()`"#,
        ),
        (
            r#"
Functions with this word: {}"#,
            r#"
Funzioni con questa parola: {}"#,
        ),
        // crates/rythme-syntax/src/hints.rs
        ("inside a text, a quote is written `\\\"`: `{new}`", "dentro un testo, le virgolette si scrivono `\\\"`: `{new}`"),
        ("to put two texts together, write `+`: `{new}`", "per unire due testi, scrivi `+`: `{new}`"),
        ("a power is written with `**`: `{base} ** {n}`", "una potenza si scrive con `**`: `{base} ** {n}`"),
        ("a comment starts with `#`: `# {words}`", "un commento inizia con `#`: `# {words}`"),
        ("`//` is the whole division; a comment starts with `#`: `# {words}`", "`//` è la divisione intera; un commento inizia con `#`: `# {words}`"),
        ("the sign that multiplies is `*`: `{product}`", "il segno che moltiplica è `*`: `{product}`"),
        ("a regex is a text: write `{text}`, and give it to `matches`, `find_all` or `replace_all` (see `rythme help regex`)", "una regex è un testo: scrivi `{text}`, e dalla a `matches`, `find_all` o `replace_all` (vedi `rythme help regex`)"),
        ("`print` puts a space between the values; to put something else, join them first: `print(join([{values}] \"{sep}\"))`", "`print` mette uno spazio tra i valori; per mettere qualcos'altro, prima uniscili: `print(join([{values}] \"{sep}\"))`"),
        ("`print` already goes to the next line: write `print({values})`", "`print` va già a capo: scrivi `print({values})`"),
        (
            r#"`print` always goes to the next line: build the whole line first, then print it:
  line = ""
  for i in 1..3 do line += {piece}
  print(line)"#,
            r#"`print` va sempre a capo: costruisci prima tutta la riga, poi mostrala:
  riga = ""
  for i in 1..3 do riga += {piece}
  print(riga)"#,
        ),
        ("default", "predefinito"),
        ("Rythme has no named arguments (`name: value`): give only the values, in order: `{call}`", "Rythme non ha argomenti con nome (`nome: valore`): dai solo i valori, in ordine: `{call}`"),
        (
            r#"a function cannot change `{target}`: use a loop:
  for {x} in {list} do {target} {sign} {value}"#,
            r#"una funzione non può cambiare `{target}`: usa un ciclo:
  for {x} in {list} do {target} {sign} {value}"#,
        ),
        ("write the value again after `{word}`: `{left} {word} {value} {right}`", "ripeti il valore dopo `{word}`: `{left} {word} {value} {right}`"),
        ("a function is not written with `{sign}`", "una funzione non si scrive con `{sign}`"),
        ("write `{}`", "scrivi `{}`"),
        (
            r#"write the function on several lines, up to `end`:
  fn({params})
    ...
  end"#,
            r#"scrivi la funzione su più righe, fino a `end`:
  fn({params})
    ...
  end"#,
        ),
        ("to count, `update` also takes the value of a new key, here 1: `{dict} = update({dict} {key} 1 fn(n) = n + 1)`", "per contare, `update` prende anche il valore di una chiave nuova, qui 1: `{dict} = update({dict} {key} 1 fn(n) = n + 1)`"),
        ("`fold` takes the start before the function: `.{new}`", "`fold` prende il valore di partenza prima della funzione: `.{new}`"),
        ("write `.fold(0 {f})`: the value to start from (here `0`) comes before the function", "scrivi `.fold(0 {f})`: il valore di partenza (qui `0`) viene prima della funzione"),
        // crates/rythme-vm/src/interp.rs
        ("record", "record"),
        ("`:{field}` is a symbol, not a text: write `{r}.{field}` or `{r}[\"{field}\"]`, or `get({r} \"{field}\")` to receive an Option", "`:{field}` è un simbolo, non un testo: scrivi `{r}.{field}` o `{r}[\"{field}\"]`, o `get({r} \"{field}\")` per ricevere un Option"),
        ("the dict has the key {shown}, which is not the same key as {key}: write `[{shown}]`", "il dizionario ha la chiave {shown}, che non è la stessa chiave di {key}: scrivi `[{shown}]`"),
        ("this list would be too large (more than {MAX_LIST} elements)", "questa lista sarebbe troppo grande (più di {MAX_LIST} elementi)"),
        ("this text would be too large (more than {mb} MB)", "questo testo sarebbe troppo grande (più di {mb} MB)"),
        ("does it grow in a function that calls itself? Check that the function always reaches a case where it stops", "cresce in una funzione che chiama se stessa? Controlla che la funzione arrivi sempre a un caso in cui si ferma"),
        ("no function named `{}`", "nessuna funzione chiamata `{}`"),
        ("`value.{0}(...)` calls `{0}(value ...)`", "`value.{0}(...)` chiama `{0}(value ...)`"),
        ("`{name}` is not defined yet", "`{name}` non è ancora definito"),
        ("the file runs from top to bottom: move this definition above the line that uses it (directly or through a function)", "il file viene eseguito dall'alto in basso: sposta questa definizione sopra la riga che la usa (direttamente o tramite una funzione)"),
        ("`{ctor}` has no field `{name}`", "`{ctor}` non ha il campo `{name}`"),
        ("`{ctor}` has no fields", "`{ctor}` non ha campi"),
        ("the fields of `{ctor}` are: {}", "i campi di `{ctor}` sono: {}"),
        ("a value of type `{}` may be another variant: use `match` to handle each case", "un valore di tipo `{}` può essere un'altra variante: usa `match` per gestire ogni caso"),
        ("too many nested calls ({depth} calls in progress)", "troppe chiamate annidate ({depth} chiamate in corso)"),
        ("this call goes too deep", "questa chiamata va troppo in profondità"),
        (
            r#"a recursive function that never stops? Check that it always reaches a base case.
Otherwise, use a loop, which has no limit:
  total = 0
  for x in xs do total += x
or make the recursive call the last thing the function does, with an accumulator:
  fn add([] acc) = acc
  fn add([x ..rest] acc) = add(rest acc + x)"#,
            r#"una funzione ricorsiva che non si ferma mai? Controlla che arrivi sempre a un caso base.
Altrimenti, usa un ciclo, che non ha limiti:
  total = 0
  for x in xs do total += x
o fai della chiamata ricorsiva l'ultima cosa che la funzione fa, con un accumulatore:
  fn add([] acc) = acc
  fn add([x ..rest] acc) = add(rest acc + x)"#,
        ),
        ("`{s}` has no value yet", "`{s}` non ha ancora un valore"),
        ("give it a first value before this line, for example:\n  {s} = {first}", "dagli un primo valore prima di questa riga, per esempio:\n  {s} = {first}"),
        ("a branch of this `if` gives a value to a name, but the value of the `if` is used", "un ramo di questo `if` dà un valore a un nome, ma il valore dell'`if` viene usato"),
        ("write a value here", "scrivi un valore qui"),
        ("the value of this `if` is used", "il valore di questo `if` viene usato"),
        ("give the value of the `if` to the name:\n  x = if ready then 1 else 2\nor write the `if` alone on its line:\n  if ready then x = 1 else x = 2", "da' il valore dell'`if` al nome:\n  x = if ready then 1 else 2\no scrivi l'`if` da solo sulla sua riga:\n  if ready then x = 1 else x = 2"),
        ("`{name}` is a name of another file, which only that file changes: give the new value to a name of this file:\n  {name} = {new}", "`{name}` è un nome di un altro file, che solo quel file cambia: da' il nuovo valore a un nome di questo file:\n  {name} = {new}"),
        ("on this line, `{s}` is already the new name, which has no value yet", "in questa riga, `{s}` è già il nuovo nome, che non ha ancora un valore"),
        ("choose another name, so that `{s}` keeps its meaning, like\n  my_{s} = ...", "scegli un altro nome, perché `{s}` conservi il suo significato, come\n  mio_{s} = ..."),
        ("`{s}` is a new name of this block, which ends without using it", "`{s}` è un nome nuovo di questo blocco, che finisce senza usarlo"),
        ("a name of this block only", "un nome solo di questo blocco"),
        ("a name given for the first time in a block is gone after it. To keep it, give it a first value before the block:\n  {s} = ...", "un nome dato per la prima volta in un blocco sparisce dopo di esso. Per tenerlo, dagli un primo valore prima del blocco:\n  {s} = ..."),
        ("if you meant `{best}`, write that name instead", "se intendevi `{best}`, scrivi quel nome"),
        ("the result of an `async fn` has too many values inside each other", "il risultato di una `async fn` ha troppi valori uno dentro l'altro"),
        ("in `rythme test` and `rythme steps`, the loops and branches that use `input`, files... do not run: a name may miss the value they give it", "in `rythme test` e `rythme steps`, i cicli e i rami che usano `input`, file... non vengono eseguiti: a un nome può mancare il valore che gli danno"),
        ("the program was stopped: this loop goes on for longer than allowed for this run", "il programma è stato fermato: questo ciclo dura più di quanto permesso per questa esecuzione"),
        ("does something change in the loop, so that it ends? `while` repeats as long as its condition is true", "cambia qualcosa nel ciclo, perché finisca? `while` ripete finché la sua condizione è vera"),
        ("name of the `for` loop", "nome del ciclo `for`"),
        ("the program was stopped: it made more calls than allowed for this run", "il programma è stato fermato: ha fatto più chiamate di quelle permesse per questa esecuzione"),
        ("does it call itself, or repeat a `while`, forever? Check that it always reaches an end", "chiama se stessa, o ripete un `while`, all'infinito? Controlla che arrivi sempre a una fine"),
        ("{} is not a function", "{} non è una funzione"),
        ("`{0}` is a value, not a function: write `{0}` without parentheses", "`{0}` è un valore, non una funzione: scrivi `{0}` senza parentesi"),
        ("`..` expects {what} here, but got {}", "qui `..` si aspetta {what}, ma ha ricevuto {}"),
        ("division by zero", "divisione per zero"),
        (
            r#"check the divisor first: `if b == 0 then ... else a / b`,
or return a Result: `if b == 0 then Err("division by zero") else Ok(a / b)`"#,
            r#"controlla prima il divisore: `if b == 0 then ... else a / b`,
o restituisci un Result: `if b == 0 then Err("divisione per zero") else Ok(a / b)`"#,
        ),
        ("`0 ** -n` is `1 / 0 ** n`", "`0 ** -n` vale `1 / 0 ** n`"),
        ("{min} argument{s}", "{min} argomento/i"),
        ("at least {min} argument{s}", "almeno {min} argomento/i"),
        ("{min} to {max} arguments", "da {min} a {max} argomenti"),
        ("{got} {verb}", "{got}"),
        ("`{name}` takes {expected}, but {given}", "`{name}` prende {expected}, ma ne ha ricevuti {given}"),
        ("{got} argument(s) here", "{got} argomento/i qui"),
        ("usage: `{sig}`", "uso: `{sig}`"),
        ("cannot use `{sym}` with {lt} and {rt}", "impossibile usare `{sym}` con {lt} e {rt}"),
        ("`nan` (not a number) cannot be compared", "`nan` (non un numero) non si può confrontare"),
        ("a negative number ({}) to a fractional power ({}) has no value among real numbers", "un numero negativo ({}) elevato a una potenza frazionaria ({}) non ha valore tra i numeri reali"),
        ("use `abs(x) ** p` for the power of its absolute value", "usa `abs(x) ** p` per la potenza del suo valore assoluto"),
        ("this range is too large ({} elements)", "questo intervallo è troppo grande ({} elementi)"),
        ("ranges are lists: keep them under {MAX_RANGE} elements", "gli intervalli sono liste: tienili sotto i {MAX_RANGE} elementi"),
        ("a range needs whole numbers, but got {} and {}", "un intervallo richiede numeri interi, ma ha ricevuto {} e {}"),
        ("index {n} is out of range: {what}", "l'indice {n} è fuori dai limiti: {what}"),
        ("valid indices go from 0 to {} (or -1 for the last element)", "gli indici validi vanno da 0 a {} (o -1 per l'ultimo elemento)"),
        ("to get an Option instead of an error, use `get(x {n})`", "per ottenere un Option invece di un errore, usa `get(x {n})`"),
        ("the text is empty", "il testo è vuoto"),
        ("the text has {len} character(s)", "il testo ha {len} carattere/i"),
        ("the list has {} element(s)", "la lista ha {} elemento/i"),
        ("this dict has no key {}", "questo dizionario non ha la chiave {}"),
        ("use `get(dict key)` to receive an Option instead, or `contains(dict key)` to check first", "usa `get(dict key)` per ricevere invece un Option, o `contains(dict key)` per controllare prima"),
        ("to add an element to a list: `{name} = push({name} {x})`", "per aggiungere un elemento a una lista: `{name} = push({name} {x})`"),
        // crates/rythme-vm/src/kinds.rs
        ("write the whole comparison again: `{new}`", "riscrivi tutto il confronto: `{new}`"),
        ("a Result is `Ok(value)` or `Err(why)`: `unwrap_or({x} {or})` takes the value, or `{or}` after a failure (`match` handles both cases)", "un Result è `Ok(valore)` o `Err(perché)`: `unwrap_or({x} {or})` prende il valore, o `{or}` dopo un fallimento (`match` gestisce i due casi)"),
        ("an Option is `Some(value)` or `None`: `unwrap_or({x} {or})` takes the value, or `{or}` if there is none (`match` handles both cases)", "un Option è `Some(valore)` o `None`: `unwrap_or({x} {or})` prende il valore, o `{or}` se non c'è (`match` gestisce i due casi)"),
        (
            r#"a Result is `Ok(text)` or `Err(why)`; for each line of the text (no line after a failure):
  for line in lines(unwrap_or({x} "")) do ... end"#,
            r#"un Result è `Ok(testo)` o `Err(perché)`; per ogni riga del testo (nessuna dopo un fallimento):
  for riga in lines(unwrap_or({x} "")) do ... end"#,
        ),
        ("`{xs}[{i}]` gives the element itself (an error if there is none)", "`{xs}[{i}]` dà l'elemento stesso (un errore se non c'è)"),
        ("between two dates, use `{f}`: `{f}({b} {a})`", "tra due date, usa `{f}`: `{f}({b} {a})`"),
        ("to compare two dates: `{f}({b} {a}) {sym} 0`", "per confrontare due date: `{f}({b} {a}) {sym} 0`"),
        ("`/` always gives a Float: `{text}` divides in whole numbers", "`/` dà sempre un Float: `{text}` fa una divisione intera"),
        ("`/` always gives a Float: for a whole number, divide with `//`, like `(a + b) // 2`, or cut the decimals: `int({x})`", "`/` dà sempre un Float: per un numero intero, dividi con `//`, come `(a + b) // 2`, o taglia i decimali: `int({x})`"),
        ("if `{i}` comes from a range: it includes its end, so write `0..len({xs}) - 1`", "se `{i}` viene da un intervallo: la fine è inclusa, quindi scrivi `0..len({xs}) - 1`"),
        ("write the whole comparison again: `{whole} {word} {a} {cmp} {r}`", "riscrivi tutto il confronto: `{whole} {word} {a} {cmp} {r}`"),
        ("a value of type `{ty}` is not a record: build it again, with its constructor: `{call}`", "un valore di tipo `{ty}` non è un record: costruiscilo di nuovo, con il suo costruttore: `{call}`"),
        ("a date is a record, without an order: give a text instead, with `format_date(date)`", "una data è un record, e i record non hanno un ordine: dai invece un testo, con `format_date(data)`"),
        ("for dates: `{key}(list format_date)`", "per delle date: `{key}(lista format_date)`"),
        ("records have no order: choose a field, like `{key}(list fn(x) = x.{field})`", "i record non hanno un ordine: scegli un campo, come `{key}(lista fn(x) = x.{field})`"),
        ("dict", "dizionario"),
        ("key", "chiave"),
        ("with a default value: `unwrap_or(get({d} {key}) {or})`", "con un valore predefinito: `unwrap_or(get({d} {key}) {or})`"),
        ("to choose what to sort by, give a function of one element: `{by}({xs} fn({param}) = {key})`", "per scegliere in base a cosa ordinare, dai una funzione di un elemento: `{by}({xs} fn({param}) = {key})`"),
        ("for keys that are data, use a dict: start with `dict()`, not `{{}}` (an empty record), or write `for key value in dict(record) do`", "se le chiavi sono dati, usa un dizionario: parti da `dict()`, non da `{{}}` (un record vuoto), o scrivi `for chiave valore in dict(record) do`"),
        ("decimal numbers are written with a point: `{point}`; to accept a comma too: `{f}(replace(t \",\" \".\"))`", "i numeri decimali si scrivono con un punto: `{point}`; per accettare anche una virgola: `{f}(replace(t \",\" \".\"))`"),
        // src/learn.rs
        ("Show something", "Mostrare qualcosa"),
        ("`print` shows a value. A text goes between quotes.", "`print` mostra un valore. Un testo va tra virgolette."),
        ("show your first name", "mostra il tuo nome"),
        ("Calculate", "Calcolare"),
        ("The signs are `+`, `-`, `*` (times) and `/` (divided by).", "I segni sono `+`, `-`, `*` (per) e `/` (diviso)."),
        ("show 12 times 12", "mostra 12 per 12"),
        ("Give a name", "Dare un nome"),
        ("`=` gives a name to a value. The name is then used in its place.", "`=` dà un nome a un valore. Poi si usa il nome al suo posto."),
        ("show 3 times `price`", "mostra 3 volte `prezzo`"),
        ("Change a value", "Cambiare un valore"),
        ("`=` again gives the name a new value. `+=` adds to it, `-=` takes away from it.", "Usato di nuovo, `=` dà al nome un nuovo valore. `+=` gli aggiunge qualcosa, `-=` gli toglie qualcosa."),
        ("take 1 away from `lives`, then show it", "togli 1 a `vite`, poi mostra quante ne restano"),
        ("Join texts", "Unire dei testi"),
        ("`+` joins a text with another text or a number. Inside a text, braces insert a value.", "`+` unisce un testo a un altro testo o a un numero. Dentro un testo, le graffe inseriscono un valore."),
        ("with `name`, show `Hello Ada!`", "con `nome`, mostra `Ciao Ada!`"),
        ("Choose", "Scegliere"),
        ("`if` does something only when a condition is true, and `else` says what to do otherwise. On several lines, close it with `end`.", "`if` fa qualcosa solo quando una condizione è vera, e `else` dice cosa fare altrimenti. Su più righe, chiudilo con `end`."),
        ("show `big` if `n` is greater than 5, and `small` otherwise", "mostra `grande` se `n` è maggiore di 5, e `piccolo` altrimenti"),
        ("Make a list", "Fare una lista"),
        ("A list goes between brackets, with spaces between its values. After a value, a dot gives it to a function.", "Una lista va tra parentesi quadre, con spazi tra i suoi valori. Dopo un valore, un punto lo dà a una funzione."),
        ("show the sum of `marks` (the function is called `sum`)", "mostra la somma di `voti` (la funzione si chiama `sum`)"),
        ("Repeat", "Ripetere"),
        ("`for` does the same thing for each value of a list. `1..3` is the list `[1 2 3]`. On several lines, close it with `end`.", "`for` fa la stessa cosa per ogni valore di una lista. La lista `[1 2 3]` si scrive anche `1..3`. Su più righe, chiudilo con `end`."),
        ("show the numbers from 1 to 5, one per line", "mostra i numeri da 1 a 5, uno per riga"),
        ("Repeat while", "Ripetere finché"),
        ("`while` repeats as long as a condition is true. Something must change in the loop, or it never stops. `break` leaves the loop at once.", "`while` ripete finché una condizione è vera. Qualcosa deve cambiare nel ciclo, altrimenti non si ferma mai. `break` esce subito dal ciclo."),
        ("double `n` while it is less than 100, then show it", "raddoppia `n` finché è minore di 100, poi mostralo"),
        ("Write a function", "Scrivere una funzione"),
        ("`fn` gives a name to a calculation, to use it again. Between its parentheses, `n = 2` is the value of `n` for the calls that leave it out.", "`fn` dà un nome a un calcolo, per usarlo di nuovo. Tra le sue parentesi, `n = 2` è il valore di `n` per le chiamate che non lo danno."),
        ("write a function `triple`, and show `triple(7)`", "scrivi una funzione `triple`, e mostra `triple(7)`"),
        ("Change a whole list", "Cambiare una lista intera"),
        ("`map` makes a new list by giving each value to a function; `filter` keeps some of the values.", "`map` fa una nuova lista dando ogni valore a una funzione; `filter` tiene alcuni dei valori."),
        ("show the list of `xs` with 10 added to each value", "mostra la lista `xs` con 10 aggiunto a ogni valore"),
        ("Describe a thing", "Descrivere una cosa"),
        ("A record holds values with a name. A dot reads one of them, or gives it a new value.", "Un record contiene valori che hanno un nome. Un punto ne legge uno, o gli dà un nuovo valore."),
        ("add 5 to the score of `game`, then show it", "aggiungi 5 ai punti di `gioco`, poi mostrali"),
        ("When there is nothing", "Quando non c'è niente"),
        ("The first value of an empty list does not exist: `first` gives `None`, or `Some(value)`. `unwrap_or` takes the value inside, or another one.", "Il primo valore di una lista vuota non esiste: `first` dà `None`, o `Some(valore)`. `unwrap_or` prende il valore che c'è dentro, o un altro."),
        ("show the first value of `xs`, or 0 if there is none", "mostra il primo valore di `xs`, o 0 se non ce n'è nessuno"),
        ("All together", "Tutto insieme"),
        ("You know enough to write a real program.", "Ne sai abbastanza per scrivere un vero programma."),
        ("show the name of each person older than 30, one per line", "mostra il nome di ogni persona con più di 30 anni, uno per riga"),
        ("This is already written:", "Questo è già scritto:"),
        ("Your turn: {}.", "Tocca a te: {}."),
        ("Type your code, then [Enter]. [Enter] alone shows the answer, `q` stops: `rythme learn 5` starts again at lesson 5.", "Scrivi il tuo codice, poi [Invio]. [Invio] da solo mostra la risposta, `q` esce: `rythme learn 5` riparte dalla lezione 5."),
        ("One answer:", "Una risposta:"),
        ("Well done!", "Ben fatto!"),
        ("Nothing is shown: use `print(...)`. Try again.", "Non viene mostrato niente: usa `print(...)`. Riprova."),
        ("Not yet: it should show `{wanted}`. Try again.", "Non ancora: dovrebbe mostrare `{wanted}`. Riprova."),
        ("Try again.", "Riprova."),
        (
            r#"That is the whole base of Rythme. Now:
  write a program in a file, hello.ry, and run it: rythme hello.ry
  ask a question in it:                            name = input("Your name? ")
  ask for a number:                                age = int(input("Your age? "))
  try code line by line:                           rythme
  practice with exercises:                         rythme exercise list
  go further:                                      rythme help essentials"#,
            r#"Questa è tutta la base di Rythme. Adesso:
  scrivi un programma in un file, hello.ry, e avvialo: rythme hello.ry
  fai una domanda nel programma:                       nome = input("Come ti chiami? ")
  chiedi un numero:                                    anni = int(input("Quanti anni hai? "))
  prova del codice riga per riga:                      rythme
  esercitati con gli esercizi:                         rythme exercise list
  vai oltre:                                           rythme help essentials"#,
        ),
        ("print(\"Hello\")            # Hello", "print(\"Ciao\")             # Ciao"),
        ("price = 5", "prezzo = 5"),
        ("print(price * 3)", "print(prezzo * 3)"),
        ("lives = 3", "vite = 3"),
        (
            r#"lives -= 1
print(lives)"#,
            r#"vite -= 1
print(vite)"#,
        ),
        (
            r#"age = 20
print("Age: " + age)       # Age: 20
print("Age: {age}")        # Age: 20
print("Total: {2 + 3}")    # Total: 5"#,
            r#"anni = 20
print("Anni: " + anni)     # Anni: 20
print("Anni: {anni}")      # Anni: 20
print("Totale: {2 + 3}")   # Totale: 5"#,
        ),
        ("name = \"Ada\"", "nome = \"Ada\""),
        ("Hello Ada!", "Ciao Ada!"),
        ("print(\"Hello {name}!\")", "print(\"Ciao {nome}!\")"),
        (
            r#"age = 20
if age >= 18 then print("adult")     # adult

if age >= 65 then
  print("senior")
else
  print("not yet")                   # not yet
end"#,
            r#"anni = 20
if anni >= 18 then print("maggiorenne")   # maggiorenne

if anni >= 65 then
  print("senior")
else
  print("non ancora")                     # non ancora
end"#,
        ),
        ("big", "grande"),
        ("if n > 5 then print(\"big\") else print(\"small\")", "if n > 5 then print(\"grande\") else print(\"piccolo\")"),
        ("marks = [12 8 15]", "voti = [12 8 15]"),
        ("print(marks.sum)", "print(voti.sum)"),
        (
            r#"for x in [1 2] do print(x * 10)     # 10, then 20

total = 0
for x in [1 2 3] do
  total += x
end
print(total)                        # 6"#,
            r#"for x in [1 2] do print(x * 10)     # 10, poi 20

totale = 0
for x in [1 2 3] do
  totale += x
end
print(totale)                       # 6"#,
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
  print(n)                # 3, poi 2, poi 1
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
            r#"ada = {nome: "Ada" anni: 36}
ada.anni += 1
print(ada.anni)           # 37"#,
        ),
        ("game = {lives: 3 score: 10}", "gioco = {vite: 3 punti: 10}"),
        ("game.score += 5\nprint(game.score)", "gioco.punti += 5\nprint(gioco.punti)"),
        (
            r#"fn double(x) = x * 2
print(double(4))          # 8

fn times(x n = 2) = x * n
print(times(4))           # 8
print(times(4 10))        # 40"#,
            r#"fn double(x) = x * 2
print(double(4))          # 8

fn volte(x n = 2) = x * n
print(volte(4))           # 8
print(volte(4 10))        # 40"#,
        ),
        (
            r#"people = [{name: "Ada" age: 36} {name: "Tom" age: 9}]
for p in people do
  if p.age < 18 then print(p.name)  # Tom
end"#,
            r#"persone = [{nome: "Ada" anni: 36} {nome: "Tom" anni: 9}]
for p in persone do
  if p.anni < 18 then print(p.nome)  # Tom
end"#,
        ),
        ("people = [{name: \"Ada\" age: 36} {name: \"Tom\" age: 9} {name: \"Zoe\" age: 41}]", "persone = [{nome: \"Ada\" anni: 36} {nome: \"Tom\" anni: 9} {nome: \"Zoe\" anni: 41}]"),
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
            r#"for p in persone do
  if p.anni > 30 then print(p.nome)
end"#,
        ),
        ("(this is not finished: go on, or type [Enter] alone to try it as it is)", "(non è finito: continua, o premi solo [Invio] per provarlo così com'è)"),
        // crates/rythme-syntax/src/lexer.rs
        ("`...` is not an operator in Rythme", "`...` non è un operatore in Rythme"),
        ("write `1..10` for a range (10 included), or `[first ..rest]` in a list", "scrivi `1..10` per un intervallo (10 incluso), o `[first ..rest]` in una lista"),
        ("in a text, the braces of a regex are written `{shown}`: `{new}`", "in un testo, le graffe di una regex si scrivono `{shown}`: `{new}`"),
        ("to add an element to a list, write `{new}`", "per aggiungere un elemento a una lista, scrivi `{new}`"),
        (r#"a loop gives no value: to keep the value of each turn, add it to a list:
  {new}"#, r#"un ciclo non dà nessun valore: per conservare quello di ogni giro, aggiungilo a una lista:
  {new}"#),
        (r#"a `for` gives no list; `map` gives the list of the results:
  {new}"#, r#"un `for` non dà una lista; `map` dà la lista dei risultati:
  {new}"#),
        ("for the symbol `:{name}`, write a comma before it: `{new}`", "per il simbolo `:{name}`, scrivi una virgola prima: `{new}`"),
        ("`++` is not an operator in Rythme", "`++` non è un operatore in Rythme"),
        (
            r#"to add one, write `x += 1`;
to join two lists or two texts, use `+`: `[1] + [2]`"#,
            r#"per aggiungere uno, scrivi `x += 1`;
per unire due liste o due testi, usa `+`: `[1] + [2]`"#,
        ),
        ("unexpected character `&`", "carattere inatteso `&`"),
        ("use `and` to combine two conditions", "usa `and` per combinare due condizioni"),
        ("this `{{` in a text is never closed", "questa `{{` in un testo non viene mai chiusa"),
        ("starts a value inserted in the text", "inizia un valore inserito nel testo"),
        ("close it with `}}`, or write `\\{{` to get a literal brace: \"\\{{\"", "chiudila con `}}`, o scrivi `\\{{` per avere una graffa letterale: \"\\{{\""),
        ("unexpected invisible character {code}", "carattere invisibile inatteso {code}"),
        ("this is a special space (often copied from a document or a web page): replace it with a normal space", "questo è uno spazio speciale (spesso copiato da un documento o da una pagina web): sostituiscilo con uno spazio normale"),
        ("this character cannot be seen (it is often copied from a document or a web page): delete it", "questo carattere non si vede (spesso è copiato da un documento o da una pagina web): cancellalo"),
        ("unexpected character `{c}`", "carattere inatteso `{c}`"),
        ("write `{s}` instead", "scrivi invece `{s}`"),
        ("texts use double quotes: \"hello\"", "i testi usano le virgolette doppie: \"ciao\""),
        ("use `**` for powers: `2 ** 10`", "usa `**` per le potenze: `2 ** 10`"),
        ("use straight double quotes `\"` for texts", "usa le virgolette doppie dritte `\"` per i testi"),
        ("to insert a value in a text, use braces: \"total: {{x}}\"", "per inserire un valore in un testo, usa le graffe: \"totale: {{x}}\""),
        ("invalid number `{text}`", "numero non valido `{text}`"),
        ("hexadecimal numbers use the digits 0 to 9 and a to f, like `0xff`; binary numbers use 0 and 1, like `0b101`", "i numeri esadecimali usano le cifre da 0 a 9 e da a a f, come `0xff`; i numeri binari usano 0 e 1, come `0b101`"),
        ("a name cannot start with a digit: `{}`", "un nome non può iniziare con una cifra: `{}`"),
        ("to multiply, write it explicitly: `{num} * {word}`", "per moltiplicare, scrivilo esplicitamente: `{num} * {word}`"),
        ("texts are nested too deeply inside `{{...}}`", "i testi sono annidati troppo in profondità dentro `{{...}}`"),
        ("this text is never closed", "questo testo non viene mai chiuso"),
        ("the text starts here", "il testo inizia qui"),
        ("add a `\"` at the end of the text", "aggiungi una `\"` alla fine del testo"),
        ("remove this `\"`, which opens another text", "togli questa `\"`, che apre un altro testo"),
        ("put a space before `{word}`: `{num} {word}`", "metti uno spazio prima di `{word}`: `{num} {word}`"),
        ("in the path of a file, write `/` instead of `\\`: \"{path}\"", "nel percorso di un file, scrivi `/` invece di `\\`: \"{path}\""),
        ("invalid unicode escape", "escape unicode non valido"),
        ("write it like `\\u{{e9}}` for é", "scrivilo come `\\u{{e9}}` per é"),
        ("unknown escape sequence in text", "sequenza di escape sconosciuta nel testo"),
        ("in a regex, write the backslash twice: \"\\\\{c}\" is the text \\{c}", "in una regex, scrivi la barra rovesciata due volte: \"\\\\{c}\" è il testo \\{c}"),
        (
            r#"valid escapes: \n (new line), \t (tab), \r (carriage return), \0 (null character), \\ (backslash),
\" (quote), \{{ and \}} (braces), \# (a `#` before a brace), \u{{e9}} (a character by its Unicode number: é)"#,
            r#"escape validi: \n (a capo), \t (tabulazione), \r (ritorno carrello), \0 (carattere nullo), \\ (barra rovesciata),
\" (virgolette), \{{ e \}} (graffe), \# (un `#` prima di una graffa), \u{{e9}} (un carattere dal suo numero Unicode: é)"#,
        ),
        ("inside it, this text is never closed", "al suo interno, questo testo non viene mai chiuso"),
        ("empty `{{}}` in a text", "`{{}}` vuote in un testo"),
        ("put a value inside, like \"{{name}}\", or write `\\{{` for a literal brace", "mettici dentro un valore, come \"{{name}}\", o scrivi `\\{{` per una graffa letterale"),
        ("inside a text, `{{` starts an inserted value: to write braces, use `\\{{` and `\\}}`, like \"\\{{\\\"a\\\": 1\\}}\"", "dentro un testo, `{{` inizia un valore inserito: per scrivere le graffe, usa `\\{{` e `\\}}`, come \"\\{{\\\"a\\\": 1\\}}\""),
        ("the number `{n}`", "il numero `{n}`"),
        ("the number `{f}`", "il numero `{f}`"),
        ("the name `{s}`", "il nome `{s}`"),
        ("the symbol `:{s}`", "il simbolo `:{s}`"),
        ("the end of the line", "la fine della riga"),
        ("the end of the code", "la fine del codice"),
        ("the keyword `{k}`", "la parola chiave `{k}`"),
        ("`#{{...}}` was removed in Rythme 3.0", "`#{{...}}` è stato rimosso in Rythme 3.0"),
        ("write the braces alone", "scrivi solo le graffe"),
        (r#"a value goes inside a text between braces: "Hello {{name}}""#, r#"un valore va dentro un testo tra graffe: "Ciao {{nome}}""#),
        ("this text is not closed on its line", "questo testo non è chiuso sulla sua riga"),
        ("add a `\"` at the end of the text, on line {line}", "aggiungi una `\"` alla fine del testo, alla riga {line}"),
        ("a text is written between double quotes, and a value in it between braces, without `$`: \"{text}\"", "un testo si scrive tra virgolette doppie, e un valore al suo interno tra graffe, senza `$`: \"{text}\""),
        ("write the number alone, and put `{sign}` in a text to show it: `\"{{price}} {sign}\"`", "scrivi il numero da solo, e metti `{sign}` in un testo per mostrarlo: `\"{{prezzo}} {sign}\"`"),
        // src/lsp/analysis.rs
        ("cannot read the file `{shown}`", "impossibile leggere il file `{shown}`"),
        ("the file `{p}` has {n} error(s)", "il file `{p}` ha {n} errore/i"),
        ("first: {}{place}", "il primo: {}{place}"),
        ("open `{p}` to see and fix them", "apri `{p}` per vederli e correggerli"),
        // src/lsp/extras.rs
        ("▶ Run", "▶ Esegui"),
        ("▶ Run the {n} tests", "▶ Esegui i {n} test"),
        ("▶ Run test", "▶ Esegui il test"),
        // src/lsp/features.rs
        ("list", "lista"),
        ("go through a list, a dict or a set", "scorrere una lista, un dizionario o un insieme"),
        (
            r#"
more: `rythme explain {}`"#,
            r#"
altro: `rythme explain {}`"#,
        ),
        ("A value that is there, in an `Option`. The other case is `None`.", "Un valore che c'è, in un `Option`. L'altro caso è `None`."),
        ("No value, in an `Option`: what `find`, `first` or `get` give when there is nothing. Handle it with `match` or `unwrap_or`.", "Nessun valore, in un `Option`: quello che danno `find`, `first` o `get` quando non c'è niente. Gestiscilo con `match` o `unwrap_or`."),
        ("The result of an operation that succeeded, in a `Result`. The other case is `Err(error)`.", "Il risultato di un'operazione riuscita, in un `Result`. L'altro caso è `Err(error)`."),
        ("The result of an operation that failed, in a `Result`. Inside a function, `?` stops and passes it on.", "Il risultato di un'operazione fallita, in un `Result`. Dentro una funzione, `?` si ferma e lo passa avanti."),
        ("**{word}** is not used in Rythme.", "**{word}** non si usa in Rythme."),
        ("{} more definitions", "altre {} definizioni"),
        ("Inferred from its code:", "Dedotto dal suo codice:"),
        ("local function", "funzione locale"),
        ("parameter of `{f}`", "parametro di `{f}`"),
        ("parameter of an anonymous function", "parametro di una funzione anonima"),
        ("local value", "valore locale"),
        ("given by the case `{pattern}` of a `match`", "dato dal caso `{pattern}` di un `match`"),
        ("constructor of the type `{t}`", "costruttore del tipo `{t}`"),
        ("*defined in `{name}`*", "*definito in `{name}`*"),
        ("The number π.", "Il numero π."),
        (
            r#"

`value.{n}(...)` calls `{n}(value ...)`, or the field `{n}` of a record; `value.{n}` reads the field `{n}`, or calls `{n}(value)`"#,
            r#"

`value.{n}(...)` chiama `{n}(value ...)`, o il campo `{n}` di un record; `value.{n}` legge il campo `{n}`, o chiama `{n}(value)`"#,
        ),
        ("the file `{p}` is not found", "il file `{p}` non è stato trovato"),
        (
            r#"

Its definitions are used through the name `{n}`: `{n}.name`"#,
            r#"

Le sue definizioni si usano tramite il nome `{n}`: `{n}.nome`"#,
        ),
        ("Defines:", "Definisce:"),
        ("name", "nome"),
        ("value", "valore"),
        ("other", "altro"),
        ("pattern", "pattern"),
        ("result", "risultato"),
        ("what it checks", "cosa controlla"),
        ("actual", "ottenuto"),
        ("expected", "atteso"),
        ("condition", "condizione"),
        ("file", "file"),
        ("a function on several lines", "una funzione su più righe"),
        ("a function on one line", "una funzione su una riga"),
        ("choose according to the shape of a value", "scegliere secondo la forma di un valore"),
        ("a test, run by `rythme test`", "un test, eseguito da `rythme test`"),
        ("a test on several lines", "un test su più righe"),
        ("choose between two values", "scegliere tra due valori"),
        ("type ${{1:Name}} = ${{2:First}}(${{3:field}}) | ${{0:Second}}", "type ${{1:Name}} = ${{2:First}}(${{3:field}}) | ${{0:Second}}"),
        ("your own type", "il tuo tipo"),
        ("several steps inside an expression", "più passi dentro un'espressione"),
        ("use another file: `use geometry`, then `geometry.area(2)`", "usa un altro file: `use geometry`, poi `geometry.area(2)`"),
        ("field", "campo"),
        ("package", "pacchetto"),
        ("folder", "cartella"),
        ("Add `use {file}` and write `{stem}.{written}`", "Aggiungi `use {file}` e scrivi `{stem}.{written}`"),
        ("Replace with `{new}`", "Sostituisci con `{new}`"),
        ("repeat while a condition is true", "ripetere finché una condizione è vera"),
        ("do something when a condition is true", "fare qualcosa quando una condizione è vera"),
        // src/lsp/mod.rs
        ("rythme lsp: unknown option `{other}` (ignored)", "rythme lsp: opzione sconosciuta `{other}` (ignorata)"),
        ("rythme lsp is the language server: your editor starts it and talks to it. See `rythme help editors`. (Ctrl-C to quit)", "rythme lsp è il server del linguaggio: il tuo editor lo avvia e gli parla. Vedi `rythme help editors`. (Ctrl-C per uscire)"),
        ("the server is not initialized yet", "il server non è ancora inizializzato"),
        ("the server is shutting down", "il server si sta spegnendo"),
        ("internal error in Rythme (please report it): {}", "errore interno di Rythme (segnalalo, per favore): {}"),
        ("not formatted: the code has an error ({first})", "non formattato: il codice ha un errore ({first})"),
        // src/lsp/refs.rs
        ("there is no name here", "qui non c'è nessun nome"),
        ("the name of a test is a text: edit it directly", "il nome di un test è un testo: modificalo direttamente"),
        ("`{name}` cannot be found", "`{name}` non si trova"),
        ("`{name}` is a built-in function: it cannot be renamed", "`{name}` è una funzione predefinita: non si può rinominare"),
        ("`{name}` is part of Rythme: it cannot be renamed", "`{name}` fa parte di Rythme: non si può rinominare"),
        ("`{name}` is not defined: there is nothing to rename", "`{name}` non è definito: non c'è niente da rinominare"),
        ("`{new}` is not a valid name", "`{new}` non è un nome valido"),
        ("`{new}` is a keyword", "`{new}` è una parola chiave"),
        ("the names of types and constructors start with an uppercase letter", "i nomi di tipi e costruttori iniziano con una lettera maiuscola"),
        ("names start with a lowercase letter (uppercase is for types and constructors)", "i nomi iniziano con una lettera minuscola (la maiuscola è per tipi e costruttori)"),
        ("`{new}` is a built-in function: choose another name", "`{new}` è una funzione predefinita: scegli un altro nome"),
        ("`{shown}` has a syntax error: fix it before renaming", "`{shown}` ha un errore di sintassi: correggilo prima di rinominare"),
        ("`{old_name}` is also the name of a record field, and `value.{old_name}(...)` may call that field: rename it by hand", "`{old_name}` è anche il nome di un campo di un record, e `value.{old_name}(...)` potrebbe chiamare quel campo: rinominalo a mano"),
        ("cannot rename `{old_name}` to `{new_name}`: {why}", "impossibile rinominare `{old_name}` in `{new_name}`: {why}"),
        ("some names would then refer to something else", "alcuni nomi indicherebbero poi qualcos'altro"),
        ("the code would not be valid", "il codice non sarebbe valido"),
        // src/manifest.rs
        ("the section `[{name}]` is written twice", "la sezione `[{name}]` è scritta due volte"),
        ("put all the lines of `[{name}]` under one `[{name}]`", "metti tutte le righe di `[{name}]` sotto un solo `[{name}]`"),
        ("`{name}` is written both as `[{name}]` and as `[[{name}]]`", "`{name}` è scritto sia come `[{name}]` sia come `[[{name}]]`"),
        ("expected a name here", "qui ci vuole un nome"),
        ("each line is `name = \"value\"`, like `version = \"0.1.0\"`", "ogni riga è `name = \"value\"`, come `version = \"0.1.0\"`"),
        ("this text is not closed", "questo testo non è chiuso"),
        ("add `{quote}` at the end of the text", "aggiungi `{quote}` alla fine del testo"),
        ("unknown escape in a text", "escape sconosciuto in un testo"),
        ("write `\\\\` for a backslash, or use `/` in paths: they work on every system", "scrivi `\\\\` per una barra rovesciata, o usa `/` nei percorsi: funzionano su ogni sistema"),
        ("expected `=` after `{key}`", "dopo `{key}` ci vuole `=`"),
        ("`{key}` is written twice", "`{key}` è scritto due volte"),
        ("expected `,` or `}}` here", "qui ci vuole `,` o `}}`"),
        ("a table is written on one line: `{{ git = \"...\", tag = \"...\" }}`", "una tabella si scrive su una riga: `{{ git = \"...\", tag = \"...\" }}`"),
        ("a value is a text, written in quotes", "un valore è un testo, scritto tra virgolette"),
        ("write `\"{example}\"`", "scrivi `\"{example}\"`"),
        ("expected `{close}` here", "qui ci vuole `{close}`"),
        ("write `{key} = \"...\"`", "scrivi `{key} = \"...\"`"),
        ("first written here", "scritto per la prima volta qui"),
        ("unexpected text after the value", "testo inatteso dopo il valore"),
        ("write one value per line; a comment starts with `#`", "scrivi un valore per riga; un commento inizia con `#`"),
        ("`{name}` cannot be the name of a package: it is used in `use {name}/file`, so it must be a Rythme name in lower case (letters, digits, `_`)", "`{name}` non può essere il nome di un pacchetto: si usa in `use {name}/file`, quindi deve essere un nome Rythme in minuscolo (lettere, cifre, `_`)"),
        ("`{key}` is {what}, written in quotes", "`{key}` è {what}, scritto tra virgolette"),
        ("unknown key `{key}`", "chiave sconosciuta `{key}`"),
        ("the keys here are {}", "le chiavi qui sono {}"),
        ("write `name = \"{b}\"`", "scrivi `name = \"{b}\"`"),
        ("`{v}` is not a version", "`{v}` non è una versione"),
        ("a version is three numbers: `version = \"1.0.0\"` (major.minor.patch)", "una versione è fatta di tre numeri: `version = \"1.0.0\"` (major.minor.patch)"),
        ("`entry` is the path of a `.ry` file in the project", "`entry` è il percorso di un file `.ry` del progetto"),
        ("like `entry = \"src/main.ry\"`", "come `entry = \"src/main.ry\"`"),
        ("unknown section `{n}`", "sezione sconosciuta `{n}`"),
        ("write `name`, `version` and `entry` at the top of the file, without a section", "scrivi `name`, `version` ed `entry` in cima al file, senza sezione"),
        ("the only section is `[dependencies]`", "l'unica sezione è `[dependencies]`"),
        ("`{shown}` has no `name`", "`{shown}` non ha `name`"),
        ("add a line like `name = \"hello\"` at the top", "aggiungi in cima una riga come `name = \"hello\"`"),
        ("`{shown}` has no `version`", "`{shown}` non ha `version`"),
        ("add a line like `version = \"0.1.0\"` at the top", "aggiungi in cima una riga come `version = \"0.1.0\"`"),
        ("write `{name} = {{ version = \"^1.0.0\" }}` (from the package index), `{name} = {{ git = \"https://...\", tag = \"v1.0.0\" }}` (or `commit = \"...\"`), or `{name} = {{ path = \"../folder\" }}`", "scrivi `{name} = {{ version = \"^1.0.0\" }}` (dall'indice dei pacchetti), `{name} = {{ git = \"https://...\", tag = \"v1.0.0\" }}` (o `commit = \"...\"`), o `{name} = {{ path = \"../folder\" }}`"),
        ("call it `{b}`", "chiamalo `{b}`"),
        ("the project `{own}` cannot depend on itself", "il progetto `{own}` non può dipendere da se stesso"),
        ("`use {own}/file` already reaches its own files", "`use {own}/file` raggiunge già i suoi file"),
        ("the dependency `{name}` is written as a table", "la dipendenza `{name}` è scritta come una tabella"),
        ("the dependency `{name}` has both `git` and `path`", "la dipendenza `{name}` ha sia `git` sia `path`"),
        ("the dependency `{name}` needs `version`, `git` or `path`", "la dipendenza `{name}` richiede `version`, `git` o `path`"),
        ("`tag` and `commit` are for a dependency from git, not from a folder", "`tag` e `commit` sono per una dipendenza da git, non da una cartella"),
        ("`{c}` is not a commit", "`{c}` non è un commit"),
        ("give a `tag` or a `commit`, not both", "dai un `tag` o un `commit`, non entrambi"),
        ("the dependency `{name}` needs a fixed version: a `tag` or a `commit`", "la dipendenza `{name}` richiede una versione fissa: un `tag` o un `commit`"),
        ("the `git` address of `{name}` is empty", "l'indirizzo `git` di `{name}` è vuoto"),
        ("this file is written by `rythme install`: delete it and run `rythme install` again", "questo file è scritto da `rythme install`: cancellalo ed esegui di nuovo `rythme install`"),
        ("unexpected line in `rythme.lock`", "riga inattesa in `rythme.lock`"),
        ("this entry of `rythme.lock` is not complete", "questa voce di `rythme.lock` non è completa"),
        (
            r#"# The exact commit of each dependency from git, written by `rythme install`.
# Keep this file with the project, so that everyone gets the same code.
"#,
            r#"# Il commit esatto di ogni dipendenza da git, scritto da `rythme install`.
# Tieni questo file con il progetto, perché tutti abbiano lo stesso codice.
"#,
        ),
        // crates/rythme-syntax/src/mistakes.rs
        ("missing `{close}`", "manca `{close}`"),
        ("this `{bracket}` is never closed", "questa `{bracket}` non viene mai chiusa"),
        ("add `{close}` before `{next}`", "aggiungi `{close}` prima di `{next}`"),
        ("add `{close}` at the end of line {line}", "aggiungi `{close}` alla fine della riga {line}"),
        ("Add `{close}`", "Aggiungi `{close}`"),
        ("add `{close}` after its last element", "aggiungi `{close}` dopo il suo ultimo elemento"),
        ("`{word}` is written `{new}`", "`{word}` si scrive `{new}`"),
        ("write `{new}`", "scrivi `{new}`"),
        ("the keywords of Rythme are in English", "le parole chiave di Rythme sono in inglese"),
        ("write `if condition then ... else ... end`", "scrivi `if condizione then ... else ... end`"),
        ("write `for x in list do ... end`", "scrivi `for x in lista do ... end`"),
        ("write `while condition do ... end`", "scrivi `while condizione do ... end`"),
        ("a function starts with `fn`, not with `{word}`", "una funzione inizia con `fn`, non con `{word}`"),
        ("write `{new}`, then its lines, then `end`", "scrivi `{new}`, poi le sue righe, poi `end`"),
        ("to know if a list, a text or a dict contains a value, write `{new}`", "per sapere se una lista, un testo o un dizionario contiene un valore, scrivi `{new}`"),
        ("to compare two values, write `{new}`", "per confrontare due valori, scrivi `{new}`"),
        ("write `{name} {sign} {value}`, without `{ty}`", "scrivi `{name} {sign} {value}`, senza `{ty}`"),
        ("a name is written in one word: `{name} {sign} {value}`", "un nome si scrive in una sola parola: `{name} {sign} {value}`"),
        ("add `end` on its own line, after line {line}", "aggiungi `end` su una riga a sé, dopo la riga {line}"),
        ("after `=`, a function has only one expression", "dopo `=`, una funzione ha una sola espressione"),
        ("remove this `=` to write several lines", "togli questo `=` per scrivere più righe"),
        ("write `{first}`, then `{second}`", "scrivi `{first}`, poi `{second}`"),
        ("remove this `{sign}`", "togli questo `{sign}`"),
        ("nothing opens this `{sign}`: remove it, or write the missing `{opening}` before it", "niente apre questa `{sign}`: toglila, oppure scrivi prima la `{opening}` che manca"),
        ("`{word}` is a word of the language, not a name", "`{word}` è una parola del linguaggio, non un nome"),
        ("choose another name, like `{word}_`", "scegli un altro nome, come `{word}_`"),
        ("the sign that divides is `/`: `{a} / {b}`", "il segno che divide è `/`: `{a} / {b}`"),
        ("a number is written without commas: `{new}`", "un numero si scrive senza virgole: `{new}`"),
        ("a decimal number is written with a point: `{whole}.{digits}`; thousands are written without a comma: `{new}`", "un numero decimale si scrive con un punto: `{whole}.{digits}`; le migliaia si scrivono senza virgola: `{new}`"),
        ("a decimal number is written with a point: `{whole}.{digits}`", "un numero decimale si scrive con un punto: `{whole}.{digits}`"),
        ("several values go in a list, between `[` and `]`: `{new}`", "più valori vanno in una lista, tra `[` e `]`: `{new}`"),
        ("to change two elements, give the name a new list: `{xs} = {set}({set}({xs} {at_a} {v}) {at_b} {w})`", "per cambiare due elementi, dai al nome una nuova lista: `{xs} = {set}({set}({xs} {at_a} {v}) {at_b} {w})`"),
        ("if condition then value else other_value", "if condizione then valore else altro_valore"),
        ("the condition comes first: `{new}`", "la condizione viene per prima: `{new}`"),
        ("comments start with `#`, and the documentation of a function with `##`, on the line above its `fn`", "i commenti iniziano con `#`, e la documentazione di una funzione con `##`, sulla riga sopra la sua `fn`"),
        ("a text starts and ends with one `\"`, even on several lines", "un testo inizia e finisce con una sola `\"`, anche su più righe"),
        ("a function gives the new value back: `fn {name}({given}) = {total} {op} {added}`", "una funzione restituisce il nuovo valore: `fn {name}({given}) = {total} {op} {added}`"),
        ("a function cannot change `{total}`, it gives the new value back: `fn {name}({all}) = {total} {op} {added}`, then `{total} = {call}`", "una funzione non può cambiare `{total}`, ma restituisce il nuovo valore: `fn {name}({all}) = {total} {op} {added}`, poi `{total} = {call}`"),
        ("`{n}%` is written `{n} / 100`: `%` gives the remainder of a division", "`{n}%` si scrive `{n} / 100`: `%` dà il resto di una divisione"),
        ("a value is missing after `{sign}`", "manca un valore dopo `{sign}`"),
        ("write the rest here", "scrivi qui il resto"),
        ("a `for` cannot build a list or a dict", "un `for` non può costruire una lista né un dizionario"),
        ("use `map` and `filter`: `map(xs fn(x) = x * 2)`, `filter(xs fn(x) = x > 1)`", "usa `map` e `filter`: `map(xs fn(x) = x * 2)`, `filter(xs fn(x) = x > 1)`"),
        ("to count, write `for {i} in 1..10 do` (10 is included), or `for {i} in 0..10 |> step_by(2) do` to count by 2; for another condition, use `while`", "per contare, scrivi `for {i} in 1..10 do` (10 è incluso), o `for {i} in 0..10 |> step_by(2) do` per contare di 2 in 2; per un'altra condizione, usa `while`"),
        ("a type does not end with `?`", "un tipo non finisce con `?`"),
        ("a value that may be missing is an `Option`: write `Option({ty})`", "un valore che può mancare è un `Option`: scrivi `Option({ty})`"),
        ("the types inside a type go between parentheses", "i tipi dentro un tipo vanno tra parentesi"),
        ("write `List(Text)`", "scrivi `List(Text)`"),
        ("the type of a parameter comes after a colon, and may be left out: `a: {ty}`, or just `a`", "il tipo di un parametro viene dopo i due punti, e non è obbligatorio: `a: {ty}`, o solo `a`"),
        // crates/rythme-syntax/src/parser.rs
        (
            r#"a `for` loop is written:
  for x in list do
    print(x)
  end"#,
            r#"un ciclo `for` si scrive:
  for x in lista do
    print(x)
  end"#,
        ),
        ("a `for` loop needs no parentheses or braces: `for x in list do ... end`", "un ciclo `for` non ha bisogno di parentesi né di graffe: `for x in lista do ... end`"),
        ("a name after `for`", "un nome dopo `for`"),
        ("`in`", "`in`"),
        ("write the names without commas: `for [{a} {b}] in` for a list of pairs, like `enumerate(xs)`, or `for {a} {b} in` for a dict (its key and its value)", "scrivi i nomi senza virgole: `for [{a} {b}] in` per una lista di coppie, come `enumerate(xs)`, o `for {a} {b} in` per un dizionario (la chiave e il valore)"),
        ("`do`", "`do`"),
        ("the body of a loop starts with `do` and ends with `end`, not with `:` or braces", "il corpo di un ciclo comincia con `do` e finisce con `end`, non con `:` né con graffe"),
        (
            r#"a case of `match` gives one expression; for a result on several lines, write `do` after `->`, then the lines, then `end`:
  Ok(x) -> do
    y = x + 1
    y * 2
  end
or move the lines into a function: `Ok(x) -> handle(x)`"#,
            r#"un caso di `match` dà un'espressione; per un risultato su più righe, scrivi `do` dopo `->`, poi le righe, poi `end`:
  Ok(x) -> do
    y = x + 1
    y * 2
  end
o sposta le righe in una funzione: `Ok(x) -> handle(x)`"#,
        ),
        ("`{name}` is read as a value here, not called, because the code gives it a value (line {line}): to call it, put its argument in parentheses, like `{name}([1 2])`", "qui `{name}` viene letto come un valore, non chiamato, perché il codice gli dà un valore (riga {line}): per chiamarlo, metti il suo argomento tra parentesi, come `{name}([1 2])`"),
        ("Rythme has no `condition ? a : b`", "Rythme non ha `condition ? a : b`"),
        ("`?` does not choose between two values", "`?` non sceglie tra due valori"),
        ("write `if condition then a else b`, like `if x > 2 then \"big\" else \"small\"`", "scrivi `if condition then a else b`, come `if x > 2 then \"grande\" else \"piccolo\"`"),
        ("after a value, `?` takes it out of `Some(x)` or `Ok(x)` and stops on `None` or `Err(e)`; at the end of a name, it is part of the name (`even?`)", "dopo un valore, `?` lo estrae da `Some(x)` o `Ok(x)` e si ferma su `None` o `Err(e)`; alla fine di un nome, fa parte del nome (`even?`)"),
        ("all the definitions of `{name}` must have the same number of parameters", "tutte le definizioni di `{name}` devono avere lo stesso numero di parametri"),
        ("{} parameter(s) here", "{} parametro/i qui"),
        ("expected {expected}, found {found}", "atteso {expected}, trovato {found}"),
        ("expected {expected} here", "qui ci vuole {expected}"),
        ("to compare two values, use `==`", "per confrontare due valori, usa `==`"),
        ("use `->` in `match` cases; a dict is built with `dict([[key value] ...])`", "usa `->` nei casi di `match`; un dizionario si costruisce con `dict([[key value] ...])`"),
        ("use `and` to combine conditions", "usa `and` per combinare condizioni"),
        ("use `or` to combine conditions", "usa `or` per combinare condizioni"),
        ("use `not` to negate a condition: `not done`", "usa `not` per negare una condizione: `not done`"),
        (
            r#"this `end` closes nothing. A loop or an `if` whose body follows on the same line is complete without `end`:
  for x in xs do print(x)
To give it several lines, start them on the line after `do` (or `then`):
  for x in xs do
    print(x)
  end"#,
            r#"questo `end` non chiude niente. Un ciclo o un `if` il cui corpo segue sulla stessa riga è completo senza `end`:
  for x in xs do print(x)
Per dargli più righe, falle iniziare sulla riga dopo `do` (o `then`):
  for x in xs do
    print(x)
  end"#,
        ),
        ("Rythme does not use braces for blocks: write `do` ... `end`, or put a function body on the following lines and finish with `end`", "Rythme non usa le graffe per i blocchi: scrivi `do` ... `end`, o metti il corpo di una funzione sulle righe seguenti e finisci con `end`"),
        ("Rythme does not use `:` to start a block; see `rythme help syntax`", "Rythme non usa `:` per iniziare un blocco; vedi `rythme help syntax`"),
        ("`{word}` is not used in Rythme", "`{word}` non si usa in Rythme"),
        ("comes from another language", "viene da un altro linguaggio"),
        ("unexpected here: {found}", "inatteso qui: {found}"),
        ("the statement should end before this", "l'istruzione dovrebbe finire prima di questo"),
        ("to call a function, use parentheses: `{call}`", "per chiamare una funzione, usa le parentesi: `{call}`"),
        (
            "to go through a list, write `for name in names do print(name) end`; to give a function, `fn(x) = ...`",
            "per scorrere una lista, scrivi `for name in names do print(name) end`; per dare una funzione, `fn(x) = ...`",
        ),
        ("`else` must follow `if condition then value`; on several lines, an `if` is closed by `end`, after its `else`", "`else` deve seguire `if condition then value`; su più righe, un `if` si chiude con `end`, dopo il suo `else`"),
        ("put each statement on its own line", "metti ogni istruzione sulla sua riga"),
        ("`{word}` can only be used at the top level of a file", "`{word}` si può usare solo al livello principale di un file"),
        ("move it outside of the function or block", "spostalo fuori dalla funzione o dal blocco"),
        ("an `async fn` can only be defined at the top level of a file", "una `async fn` si può definire solo al livello principale di un file"),
        ("move it outside of the function or block: its task runs on its own, apart from the values around it", "spostala fuori dalla funzione o dal blocco: il suo task gira da solo, separato dai valori che la circondano"),
        ("before `=` comes a name or a pattern, like `[first ..rest]`, `{{name ..}}` or `Some(x)`", "prima di `=` viene un nome o un pattern, come `[first ..rest]`, `{{name ..}}` o `Some(x)`"),
        ("`=`", "`=`"),
        ("`{sign}=` changes a name, and this is not a name", "`{sign}=` cambia un nome, e questo non è un nome"),
        ("not a name", "non è un nome"),
        ("a record pattern cannot give a name to the other fields", "un pattern di record non può dare un nome agli altri campi"),
        ("write `{{name ..}}` to ignore the other fields; for a record without some fields, use `remove(record \"name\")`", "scrivi `{{name ..}}` per ignorare gli altri campi; per un record senza alcuni campi, usa `remove(record \"name\")`"),
        ("only a function can have a name that ends with `?`", "solo una funzione può avere un nome che finisce con `?`"),
        ("define it with `fn`: `fn {s}(x) = ...`; for a value, use a name without `?`", "definiscila con `fn`: `fn {s}(x) = ...`; per un valore, usa un nome senza `?`"),
        ("invalid `..` in this pattern", "`..` non valido in questo pattern"),
        ("`..name` must be last: `[first ..rest]`", "`..nome` deve stare per ultimo: `[first ..rest]`"),
        ("cannot give a value to this", "impossibile dare un valore a questo"),
        ("this is not a name", "questo non è un nome"),
        ("`=` gives a name to a value", "`=` dà un nome a un valore"),
        ("to define a function, write `fn name(x) = ...`", "per definire una funzione, scrivi `fn name(x) = ...`"),
        ("a function name", "un nome di funzione"),
        ("`(` and the parameters", "`(` e i parametri"),
        ("even without parameters, write the parentheses: `fn greet() = print(\"hi\")`", "anche senza parametri, scrivi le parentesi: `fn greet() = print(\"ciao\")`"),
        ("functions use `=`, not `{arrow}`", "le funzioni usano `=`, non `{arrow}`"),
        ("write `fn(x) = x * 2`", "scrivi `fn(x) = x * 2`"),
        ("`=` or a new line", "`=` o una nuova riga"),
        (
            r#"a function is written `fn name(x) = expression`,
or with its body on the following lines, finished by `end`"#,
            r#"una funzione si scrive `fn name(x) = expression`,
o con il corpo sulle righe seguenti, chiuso da `end`"#,
        ),
        ("type names start with an uppercase letter", "i nomi dei tipi iniziano con una lettera maiuscola"),
        ("write `type {cap} = ...`", "scrivi `type {cap} = ...`"),
        ("a type name", "un nome di tipo"),
        ("example: `type Shape = Circle(radius) | Square(side)`", "esempio: `type Shape = Circle(radius) | Square(side)`"),
        ("variant names start with an uppercase letter", "i nomi delle varianti iniziano con una lettera maiuscola"),
        ("write `{cap}`", "scrivi `{cap}`"),
        ("a variant name, like `Circle`", "un nome di variante, come `Circle`"),
        ("a field name", "un nome di campo"),
        ("fields are named in lowercase: `Circle(radius)`", "i campi hanno nomi in minuscolo: `Circle(radius)`"),
        ("the name of the test, as a text", "il nome del test, come testo"),
        ("example: `test \"addition works\" = assert_eq(1 + 1 2)`", "esempio: `test \"l'addizione funziona\" = assert_eq(1 + 1 2)`"),
        ("write the name of the file without `.ry`", "scrivi il nome del file senza `.ry`"),
        ("example: `use {path}`", "esempio: `use {path}`"),
        ("a name for the file, in lowercase", "un nome per il file, in minuscolo"),
        ("example: `use geometry as geo`, then `geo.area(2)`", "esempio: `use geometry as geo`, poi `geo.area(2)`"),
        ("the name of a file", "il nome di un file"),
        ("example: `use geometry` for the file `geometry.ry`, then `geometry.area(2)`", "esempio: `use geometry` per il file `geometry.ry`, poi `geometry.area(2)`"),
        ("for a file whose name starts with an uppercase letter, write its path as a text: `use \"Shapes.ry\" as shapes`", "per un file il cui nome inizia con una lettera maiuscola, scrivi il suo percorso come testo: `use \"Shapes.ry\" as shapes`"),
        ("the end of the expression", "la fine dell'espressione"),
        ("comparisons cannot be chained", "i confronti non si possono concatenare"),
        ("combine them with `and`: `a < b and b < c`", "combinali con `and`: `a < b and b < c`"),
        ("`{sym}` cannot follow a `|>` step directly", "`{sym}` non può seguire direttamente un passo `|>`"),
        (
            r#"`|>` comes after the calculations: put the pipeline in parentheses,
like `(x |> f) {sym} 1`, or continue it with a function: `x |> f |> fn(v) = v {sym} 1`"#,
            r#"`|>` viene dopo i calcoli: metti la pipeline tra parentesi,
come `(x |> f) {sym} 1`, o continuala con una funzione: `x |> f |> fn(v) = v {sym} 1`"#,
        ),
        ("a block must follow a call", "un blocco deve seguire una chiamata"),
        ("not given to a function", "non dato a una funzione"),
        ("a function without a name is written `fn(x) = x * 2`: `xs |> map(fn(x) = x * 2)`", "una funzione senza nome si scrive `fn(x) = x * 2`: `xs |> map(fn(x) = x * 2)`"),
        ("`unless` was removed in Rythme 3.0", "`unless` è stato rimosso in Rythme 3.0"),
        ("write `if not`", "scrivi `if not`"),
        (r#"write the opposite with `not`: `if not ready then "wait" else "go"`"#, r#"scrivi il contrario con `not`: `if not ready then "wait" else "go"`"#),
        ("Replace with `if not`", "Sostituire con `if not`"),
        ("a call without parentheses was removed in Rythme 3.0", "la chiamata senza parentesi è stata rimossa in Rythme 3.0"),
        ("write `{name}(...)`", "scrivi `{name}(...)`"),
        (r#"a call always puts its arguments between parentheses: `print("Hello")`, `print(x y)`"#, r#"una chiamata mette sempre i suoi argomenti tra parentesi: `print("Ciao")`, `print(x y)`"#),
        ("Write `{name}(...)`", "Scrivere `{name}(...)`"),
        ("a block `{{ |x| ... }}` was removed in Rythme 3.0", "il blocco `{{ |x| ... }}` è stato rimosso in Rythme 3.0"),
        ("a block", "un blocco"),
        ("a block `do |x| ... end` was removed in Rythme 3.0", "il blocco `do |x| ... end` è stato rimosso in Rythme 3.0"),
        ("give the function inside the parentheses of the call: `xs.map(fn(x) = x * 2)`", "dai la funzione tra le parentesi della chiamata: `xs.map(fn(x) = x * 2)`"),
        ("Write the block as `fn(...)`", "Scrivere il blocco con `fn(...)`"),
        ("`,` or `|`", "`,` o `|`"),
        ("the parameters of a block go between bars: `do |name, age| ... end`", "i parametri di un blocco vanno tra barre: `do |name, age| ... end`"),
        ("`}}`", "`}}`"),
        ("the block starts here", "il blocco inizia qui"),
        ("a field or function name after `.`", "un nome di campo o di funzione dopo `.`"),
        ("an expression", "un'espressione"),
        ("`]`", "`]`"),
        ("`,` or `{closing}`", "`,` o `{closing}`"),
        ("this code is nested too deeply (more than {MAX_NESTING} levels)", "questo codice è annidato troppo in profondità (più di {MAX_NESTING} livelli)"),
        ("split it into several named values or functions", "dividilo in più valori o funzioni con un nome"),
        ("this expression is too long or nested too deeply (more than {MAX_DEPTH} levels)", "questa espressione è troppo lunga o annidata troppo in profondità (più di {MAX_DEPTH} livelli)"),
        (
            r#"split it into several named values or functions;
to combine many values, put them in a list: `sum([a b c])`, `join([x y z])`"#,
            r#"dividila in più valori o funzioni con un nome;
per combinare molti valori, mettili in una lista: `sum([a b c])`, `join([x y z])`"#,
        ),
        ("Rythme has no tuples", "Rythme non ha tuple"),
        ("group values in a list `[a b]` or a record `{{x: a y: b}}`", "raggruppa i valori in una lista `[a b]` o in un record `{{x: a y: b}}`"),
        ("`)`", "`)`"),
        ("a named function cannot be used inside an expression", "una funzione con nome non si può usare dentro un'espressione"),
        ("define it on its own line, or use an anonymous function: `fn(x) = x * 2`", "definiscila sulla sua riga, o usa una funzione anonima: `fn(x) = x * 2`"),
        ("comments start with `#`", "i commenti iniziano con `#`"),
        ("a record is written `{{name: \"Ada\" age: 36}}`; for a block of code, use `do ... end`", "un record si scrive `{{name: \"Ada\" age: 36}}`; per un blocco di codice, usa `do ... end`"),
        ("`:` and a value", "`:` e un valore"),
        ("`then`", "`then`"),
        ("an `{word}` is written: `{word} condition then value else other_value`", "un `{word}` si scrive: `{word} condition then value else other_value`"),
        ("`end`", "`end`"),
        ("its next case is not read", "il suo caso successivo non viene letto"),
        ("its value is used: it needs both cases", "il suo valore viene usato: richiede entrambi i casi"),
        ("expected `else` here", "qui ci vuole `else`"),
        ("write `else if`", "scrivi `else if`"),
        (
            r#"on several lines, an `if` is closed by `end`:
  if age >= 18 then
    print("adult")
  end"#,
            r#"su più righe, un `if` si chiude con `end`:
  if age >= 18 then
    print("maggiorenne")
  end"#,
        ),
        ("a new line", "una nuova riga"),
        (
            r#"write each case on its own line, then `end`:
  match x
    0 -> "zero"
    _ -> "other"
  end"#,
            r#"scrivi ogni caso sulla sua riga, poi `end`:
  match x
    0 -> "zero"
    _ -> "altro"
  end"#,
        ),
        ("no `|` is needed before a case", "non serve nessun `|` prima di un caso"),
        ("write each case as `pattern -> result`", "scrivi ogni caso come `pattern -> risultato`"),
        ("`->`", "`->`"),
        ("each case is written `pattern -> result`", "ogni caso si scrive `pattern -> risultato`"),
        ("put each case on its own line", "metti ogni caso sulla sua riga"),
        ("a `match` needs at least one case", "un `match` richiede almeno un caso"),
        ("a number after `..`", "un numero dopo `..`"),
        ("only a text can come before `+` in a pattern", "in un pattern, prima di `+` può venire solo un testo"),
        ("to look at the end of a text, use a guard: `s if ends_with(s \"!\") -> ...`", "per guardare la fine di un testo, usa una guardia: `s if ends_with(s \"!\") -> ...`"),
        ("after `+`, a pattern takes a name or `_`", "dopo `+`, un pattern prende un nome o `_`"),
        ("a pattern cannot contain `{{...}}`", "un pattern non può contenere `{{...}}`"),
        ("use a guard instead: `s if s == \"...\" -> ...`", "usa invece una guardia: `s if s == \"...\" -> ...`"),
        ("`..rest` must be the last element: `[first ..rest]`", "`..rest` deve essere l'ultimo elemento: `[first ..rest]`"),
        ("`:` and a pattern", "`:` e un pattern"),
        ("a pattern", "un pattern"),
        ("patterns look like: `x`, `_`, `0`, `\"text\"`, `:ok`, `Some(x)`, `[first ..rest]`, `{{name}}`", "i pattern sono così: `x`, `_`, `0`, `\"testo\"`, `:ok`, `Some(x)`, `[first ..rest]`, `{{name}}`"),
        ("the ends of a range in a pattern are whole numbers of 64 bits at most", "gli estremi di un intervallo in un pattern sono numeri interi di 64 bit al massimo"),
        ("too large for a range", "troppo grande per un intervallo"),
        ("compare with a guard instead: `n if n >= low and n <= high -> ...`; a range still matches large numbers between its ends, and a decimal end like `1.0e30` works too", "confronta invece con una guardia: `n if n >= low and n <= high -> ...`; un intervallo corrisponde comunque ai numeri grandi tra i suoi estremi, e funziona anche un estremo decimale come `1.0e30`"),
        ("a range in a pattern goes from a number to a number", "un intervallo in un pattern va da un numero a un numero"),
        ("not a number", "non è un numero"),
        ("the arguments of a call without parentheses follow its name, on its line: `print a b` (or `print a, b`)", "gli argomenti di una chiamata senza parentesi seguono il suo nome, sulla sua riga: `print a b` (o `print a, b`)"),
        ("write the numbers themselves, like `1..9` or `0.0..0.5`; to compare with names, use a guard: `n if n >= low and n <= high -> ...`", "scrivi i numeri stessi, come `1..9` o `0.0..0.5`; per confrontare con dei nomi, usa una guardia: `n if n >= low and n <= high -> ...`"),
        ("a text that starts with a text is written `\"Mr \" + name`: `name` is the rest of the text", "un testo che inizia con un testo si scrive `\"Sig. \" + name`: `name` è il resto del testo"),
        ("missing `end` to close this `{what}`", "manca `end` per chiudere questo `{what}`"),
        ("this `{what}` is never closed", "questo `{what}` non viene mai chiuso"),
        ("the code ends here", "il codice finisce qui"),
        ("add `end` on its own line after the last line of the block", "aggiungi `end` su una riga a sé dopo l'ultima riga del blocco"),
        (
            r#"a `while` loop is written:
  while i < 10 do
    i += 1
  end"#,
            r#"un ciclo `while` si scrive:
  while i < 10 do
    i += 1
  end"#,
        ),
        // src/project.rs
        ("no folder to keep the packages in", "nessuna cartella dove tenere i pacchetti"),
        ("set the variable RYTHME_HOME to a folder, like `RYTHME_HOME=~/.rythme`", "imposta la variabile RYTHME_HOME a una cartella, come `RYTHME_HOME=~/.rythme`"),
        ("the folder `{p}`", "la cartella `{p}`"),
        ("run `rythme install` here, in the folder of the project", "esegui `rythme install` qui, nella cartella del progetto"),
        ("run `rythme install` in `{root}`, the folder of the project", "esegui `rythme install` in `{root}`, la cartella del progetto"),
        ("the folder `{p}` of the package `{name}` does not exist", "la cartella `{p}` del pacchetto `{name}` non esiste"),
        ("fix its `path` in `rythme.toml`", "correggi il suo `path` in `rythme.toml`"),
        ("the package `{name}` is not installed", "il pacchetto `{name}` non è installato"),
        ("`rythme.toml` asks for it from {}", "`rythme.toml` lo chiede da {}"),
        ("`{shown_dir}` is not a Rythme package: it has no `rythme.toml`", "`{shown_dir}` non è un pacchetto Rythme: non ha `rythme.toml`"),
        ("use one of its files: `use {package}/file`", "usa uno dei suoi file: `use {package}/file`"),
        ("the package `{package}` has no file `{entry}`", "il pacchetto `{package}` non ha il file `{entry}`"),
        ("the package `{package}` has no file `{wanted}`", "il pacchetto `{package}` non ha il file `{wanted}`"),
        ("did you mean `use {prefix}{best}`?", "intendevi `use {prefix}{best}`?"),
        ("its files there are: {}", "i suoi file lì sono: {}"),
        ("did you mean `use {best}/{rest}`?", "intendevi `use {best}/{rest}`?"),
        ("in this project, `use` also reaches the files of the packages {}", "in questo progetto, `use` raggiunge anche i file dei pacchetti {}"),
        ("the program `git` was not found", "il programma `git` non è stato trovato"),
        ("Rythme uses git to download the dependencies that come from git", "Rythme usa git per scaricare le dipendenze che vengono da git"),
        ("install Git (https://git-scm.com), then run `rythme install` again; dependencies with `path` do not need it", "installa Git (https://git-scm.com), poi esegui di nuovo `rythme install`; le dipendenze con `path` non ne hanno bisogno"),
        ("git says: {said}", "git dice: {said}"),
        ("the tag `{t}` of `{name}` does not exist in `{url}`", "il tag `{t}` di `{name}` non esiste in `{url}`"),
        ("the commit `{c}` of `{name}` does not exist in `{url}`", "il commit `{c}` di `{name}` non esiste in `{url}`"),
        ("did you mean `tag = \"{best}\"`?", "intendevi `tag = \"{best}\"`?"),
        ("its tags are: {}", "i suoi tag sono: {}"),
        ("it has no tags: give a `commit` instead", "non ha tag: dai invece un `commit`"),
        ("cannot write in `{}`: {e}", "impossibile scrivere in `{}`: {e}"),
        ("cannot download `{name}` from `{url}`", "impossibile scaricare `{name}` da `{url}`"),
        ("cannot take the commit `{commit}` of `{name}`", "impossibile prendere il commit `{commit}` di `{name}`"),
        ("no `rythme.toml` in this folder or above it", "nessun `rythme.toml` in questa cartella o sopra"),
        ("go to the folder of a project, or create one with `rythme new NAME`", "vai nella cartella di un progetto, o creane uno con `rythme new NOME`"),
        ("`{name}` has no dependencies: add them under `[dependencies]` in `rythme.toml`", "`{name}` non ha dipendenze: aggiungile sotto `[dependencies]` in `rythme.toml`"),
        ("Installing the dependencies of `{name}`", "Installazione delle dipendenze di `{name}`"),
        ("the folder `{p}` of the package `{dep_name}` does not exist", "la cartella `{p}` del pacchetto `{dep_name}` non esiste"),
        ("folder {p}", "cartella {p}"),
        ("downloaded", "scaricato"),
        ("already there", "già presente"),
        ("`{dep_name}` is not a Rythme package: `{shown_dir}` has no `rythme.toml`", "`{dep_name}` non è un pacchetto Rythme: `{shown_dir}` non ha `rythme.toml`"),
        ("a package is a project made by `rythme new`: its `rythme.toml`, and its files in `src/`", "un pacchetto è un progetto creato da `rythme new`: il suo `rythme.toml`, e i suoi file in `src/`"),
        ("  ✓ {dep_name} {version}: {line}", "  ✓ {dep_name} {version}: {line}"),
        ("cannot write `{}`: {e}", "impossibile scrivere `{}`: {e}"),
        ("{count} package(s) ready", "{count} pacchetto/i pronto/i"),
        ("{count} package(s) ready ({more} needed by the other ones)", "{count} pacchetto/i pronto/i ({more} richiesti dagli altri)"),
        ("which name? Example: rythme new hello", "quale nome? Esempio: rythme new hello"),
        ("`rythme new` takes one name, like `rythme new hello`", "`rythme new` prende un nome, come `rythme new hello`"),
        ("try `rythme new {b}`", "prova `rythme new {b}`"),
        ("`{shown_dir}` already exists", "`{shown_dir}` esiste già"),
        ("choose another name, or another folder", "scegli un altro nome, o un'altra cartella"),
        ("Created the project `{name}`:", "Creato il progetto `{name}`:"),
        ("Next: `cd {shown_dir}`, then `rythme run` to run it and `rythme test` to test it (see `rythme help projects`)", "Poi: `cd {shown_dir}`, quindi `rythme run` per eseguirlo e `rythme test` per testarlo (vedi `rythme help projects`)"),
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
            r#"# Il progetto: `rythme run`, `rythme test` e `rythme check` in questa cartella.
name = "{name}"
version = "0.1.0"
entry = "src/main.ry"

[dependencies]
# Da git, a un tag o a un commit, poi `rythme install`:
# mathlib = {{ git = "https://github.com/someone/mathlib", tag = "v1.0.0" }}
# Da una cartella:
# tools = {{ path = "../tools" }}
"#,
        ),
        (
            r#"# The program: `rythme run` in the folder of the project.
use {module}

print({module}.{func}("World"))
"#,
            r#"# Il programma: `rythme run` nella cartella del progetto.
use {module}

print({module}.{func}("mondo"))
"#,
        ),
        (
            r#"## A greeting for `name`.
fn {func}(name) = "Hello, {{name}}!"
"#,
            r#"## Un saluto per `name`.
fn {func}(name) = "Ciao, {{name}}!"
"#,
        ),
        (
            r#"# The tests: `rythme test` in the folder of the project.
use {name}/{module}

test "{func}" = assert_eq({module}.{func}("Ada") "Hello, Ada!")
"#,
            r#"# I test: `rythme test` nella cartella del progetto.
use {name}/{module}

test "{func}" = assert_eq({module}.{func}("Ada") "Ciao, Ada!")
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

Un progetto [Rythme](https://github.com/maxlestage/Rythme).

```sh
rythme run        # esegue il programma (src/main.ry)
rythme test       # esegue i test (tests/)
rythme check      # trova i problemi senza eseguire
rythme fmt        # dà al codice il suo formato ufficiale
rythme build      # fa un solo programma da distribuire
rythme install    # scarica le dipendenze di rythme.toml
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
            r#"# File che git non conserva (conserva rythme.lock).
.DS_Store
Thumbs.db
*.swp
*~
"#,
        ),
        ("src/greeting.ry", "src/greeting.ry"),
        ("tests/greeting_test.ry", "tests/greeting_test.ry"),
        ("if `{first}` is a package, add it to [dependencies] of rythme.toml: `rythme add {first}`", "se `{first}` è un pacchetto, aggiungilo nella sezione [dependencies] di rythme.toml: `rythme add {first}`"),
        ("it is the project of the current folder: `rythme run` runs it, without a name", "è il progetto della cartella corrente: `rythme run` lo esegue, senza nome"),
        ("it is a project: `cd {folder}`, then `rythme run` (or `rythme test`, `rythme build`)", "è un progetto: `cd {folder}`, poi `rythme run` (o `rythme test`, `rythme build`)"),
        ("to give arguments to the program of the project: `rythme run -- {words}`", "per dare argomenti al programma del progetto: `rythme run -- {words}`"),
        ("it is the program of the project: write this file, or name another one in rythme.toml, like `entry = \"{other}\"`", "è il programma del progetto: scrivi questo file, o indicane un altro in rythme.toml, come `entry = \"{other}\"`"),
        ("the program of the project", "il programma del progetto"),
        ("write this file, or correct its name here", "scrivi questo file, o correggi qui il suo nome"),
        ("`rythme new` creates the folder of the project: give its name", "`rythme new` crea la cartella del progetto: dai il suo nome"),
        ("like `rythme new hello`", "come `rythme new hello`"),
        ("this folder is already a project: it has a `rythme.toml`", "questa cartella è già un progetto: ha un `rythme.toml`"),
        (
            r#"to turn an existing folder into a project, write a file `rythme.toml` in it, with your names:
name = "{name}"
version = "0.1.0"
entry = "{entry}""#,
            r#"per fare un progetto di una cartella che esiste già, scrivici un file `rythme.toml`, con i tuoi nomi:
name = "{name}"
version = "0.1.0"
entry = "{entry}""#,
        ),
        ("# The program made by `rythme build` (a folder {name}/ is kept).", "# Il programma fatto da `rythme build` (una cartella {name}/ non viene ignorata)."),
        // crates/rythme-syntax/src/removed.rs
        ("Rythme 3.0 has one way to write each thing; `rythme fix` rewrites this for you", "Rythme 3.0 ha un solo modo di scrivere ogni cosa; `rythme fix` lo riscrive per te"),
        // src/repl.rs
        ("usage: :explain CODE, like :explain E003   (codes: {})", "uso: :explain CODICE, come :explain E003   (codici: {})"),
        (":help for help, :quit to leave", ":help per l'aiuto, :quit per uscire"),
        ("(type :quit to leave)", "(scrivi :quit per uscire)"),
        ("(cancelled)", "(annullato)"),
        ("cannot read what is typed: {e}", "impossibile leggere quello che viene scritto: {e}"),
        ("usage: :doc NAME (a function, a topic...)", "uso: :doc NOME (una funzione, un argomento...)"),
        ("usage: :load file.ry", "uso: :load file.ry"),
        ("{} loaded", "{} caricato"),
        ("Everything was forgotten.", "È stato dimenticato tutto."),
        ("Messages are now in English.", "Ora i messaggi sono in italiano."),
        ("usage: :lang fr  (or another of {codes})", "uso: :lang it  (o un altro tra {codes})"),
        ("usage: :steps EXPRESSION, like :steps fib(4)", "uso: :steps ESPRESSIONE, come :steps fib(4)"),
        ("Nothing defined yet.", "Ancora niente di definito."),
        ("unknown command `{other}`", "comando sconosciuto `{other}`"),
        (" — did you mean `{best}`?", " — intendevi `{best}`?"),
        (":help lists the commands", ":help elenca i comandi"),
        ("you are already in Rythme: type :quit to go back to the terminal, then `{line}`", "sei già in Rythme: scrivi :quit per tornare al terminale, poi `{line}`"),
        ("you are already in Rythme: type some code, or :quit to go back to the terminal", "sei già in Rythme: scrivi del codice, o :quit per tornare al terminale"),
        ("you are already in Rythme: type {here}, or :quit to go back to the terminal", "sei già in Rythme: scrivi {here}, o :quit per tornare al terminale"),
        // src/steps.rs
        ("unknown option `{flag}` for `rythme steps`", "opzione sconosciuta `{flag}` per `rythme steps`"),
        (
            r#"
the options are: --max N, --width N (see `rythme help steps`)"#,
            r#"
le opzioni sono: --max N, --width N (vedi `rythme help steps`)"#,
        ),
        ("... (more steps, not shown: {n} are shown at most, change it with --max)", "... (altri passi, non mostrati: se ne mostrano al massimo {n}, cambialo con --max)"),
        ("this calculation became too deep to be shown step by step (more than {MAX_DEPTH} operations inside each other)", "questo calcolo è diventato troppo profondo per essere mostrato passo per passo (più di {MAX_DEPTH} operazioni una dentro l'altra)"),
        ("try it with smaller values, or run the program normally: `rythme file.ry`", "provalo con valori più piccoli, o esegui il programma normalmente: `rythme file.ry`"),
        ("the evaluation was stopped after {limit} steps: does it ever end?", "la valutazione è stata fermata dopo {limit} passi: finisce mai?"),
        ("a function that calls itself must always reach a case where it stops", "una funzione che chiama se stessa deve arrivare sempre a un caso in cui si ferma"),
        ("Nothing to show: this file only has definitions. Give an expression to compute, like: rythme steps file.ry \"fib(5)\"", "Niente da mostrare: questo file ha solo definizioni. Dai un'espressione da calcolare, come: rythme steps file.ry \"fib(5)\""),
        ("`{flag}` needs a number, like `--max 50` or `--width 80` (20 at least)", "`{flag}` richiede un numero, come `--max 50` o `--width 80` (almeno 20)"),
        (
            r#"usage: rythme steps file.ry [expression] [--max N] [--width N]
example: rythme steps fibonacci.ry "fib(4)""#,
            r#"uso: rythme steps file.ry [espressione] [--max N] [--width N]
esempio: rythme steps fibonacci.ry "fib(4)""#,
        ),
        ("a `while` stops when its condition becomes false: its body must change what the condition reads", "un `while` si ferma quando la sua condizione diventa falsa: il suo corpo deve cambiare ciò che la condizione legge"),
        ("... (1 more turn, not shown: {n} steps are shown at most, change it with --max)", "... (ancora 1 giro, non mostrato: al massimo {n} passi sono mostrati, si cambia con --max)"),
        ("... ({turns} more turns, not shown: {n} steps are shown at most, change it with --max)", "... (ancora {turns} giri, non mostrati: al massimo {n} passi sono mostrati, si cambia con --max)"),
        ("this code changes names as it runs, and cannot be shown step by step", "questo codice cambia dei nomi mentre viene eseguito, e non può essere mostrato passo per passo"),
        // crates/rythme-syntax/src/suggest.rs
        ("Rythme has no `pass`: take it away; where a value is needed, `()` does nothing", "Rythme non ha `pass`: toglilo; dove serve un valore, `()` non fa niente"),
        ("Rythme has no `del`: take this line away, a name you no longer need can stay. To take an element out of a list: `xs = remove_at(xs 0)`; a key out of a dict: `d = remove(d key)`", "Rythme non ha `del`: togli questa riga, un nome che non serve più può restare. Per togliere un elemento da una lista: `xs = remove_at(xs 0)`; una chiave da un dizionario: `d = remove(d key)`"),
        ("Rythme has no `{word}`: take this line away. A function can read the names of the file, but not change them: it gives the new value back, like `total = add(total 5)`", "Rythme non ha `{word}`: togli questa riga. Una funzione può leggere i nomi del file, ma non cambiarli: restituisce il nuovo valore, come `total = add(total 5)`"),
        ("go through a list with `for x in list do ... end` (`for i in 1..10 do ... end`), work on the whole list (`map`, `filter`, `fold`), or write a recursive function. See `rythme help functional`.", "scorri una lista con `for x in lista do ... end` (`for i in 1..10 do ... end`), lavora sull'intera lista (`map`, `filter`, `fold`), o scrivi una funzione ricorsiva. Vedi `rythme help functional`."),
        ("a loop is written `while condition do ... end`, or `for x in list do ... end` to go through a list", "un ciclo si scrive `while condizione do ... end`, o `for x in lista do ... end` per scorrere una lista"),
        ("to join two lists or two texts, use `+`: `[1 2] + [3]`; for a list of lists, use `flatten`", "per unire due liste o due testi, usa `+`: `[1 2] + [3]`; per una lista di liste, usa `flatten`"),
        ("in Rythme, this is called `{rythme}`", "in Rythme, questo si chiama `{rythme}`"),
        ("booleans are written in lowercase: `true`", "i booleani si scrivono in minuscolo: `true`"),
        ("booleans are written in lowercase: `false`", "i booleani si scrivono in minuscolo: `false`"),
        ("Rythme has no null: use `None` for \"no value\" and `Some(x)` for a value", "Rythme non ha null: usa `None` per \"nessun valore\" e `Some(x)` per un valore"),
        ("in Rythme, this is called `Some`", "in Rythme, questo si chiama `Some`"),
        ("in Rythme, an error value is written `Err(...)`", "in Rythme, un valore di errore si scrive `Err(...)`"),
        ("in Rythme, a success value is written `Ok(...)`", "in Rythme, un valore di successo si scrive `Ok(...)`"),
        ("Rythme has no objects: functions receive their data as arguments, like `area(shape)` or `shape.area()`", "Rythme non ha oggetti: le funzioni ricevono i loro dati come argomenti, come `area(shape)` o `shape.area()`"),
        ("write a range with `..`: `1..10` is the list from 1 to 10 (included), and `0..10 |> step_by(2)` counts by 2", "scrivi un intervallo con `..`: `1..10` è la lista da 1 a 10 (incluso), e `0..10 |> step_by(2)` conta di 2 in 2"),
        ("use the operator `//` for a whole division: `7 // 2` is 3", "usa l'operatore `//` per una divisione intera: `7 // 2` vale 3"),
        ("use the operator `%` for the remainder: `7 % 3` is 1", "usa l'operatore `%` per il resto: `7 % 3` vale 1"),
        ("to put values in a text, use braces: \"total: {{x}}\"; to write a number with 2 decimals: `text(x 2)`", "per mettere valori in un testo, usa le graffe: \"totale: {{x}}\"; per scrivere un numero con 2 decimali: `text(x 2)`"),
        ("read the whole file with `read_file(path)`, then cut it with `lines(text)`; the lines of the standard input are `input_lines()`", "leggi tutto il file con `read_file(path)`, poi taglialo con `lines(text)`; le righe dell'input standard sono `input_lines()`"),
        ("to merge two records, write `{{..a ..b}}`: the fields of `b` replace those of `a`; for two dicts or two sets, `union(a b)`", "per unire due record, scrivi `{{..a ..b}}`: i campi di `b` sostituiscono quelli di `a`; per due dizionari o due insiemi, `union(a b)`"),
        ("write `unwrap_or(get(x key) default)`: the value, or the default if it is missing", "scrivi `unwrap_or(get(x key) default)`: il valore, o quello predefinito se manca"),
        ("compute the average with `sum(list) / len(list)`", "calcola la media con `sum(list) / len(list)`"),
        ("`n.times do |i| ... end` is written `for i in 0..n - 1 do ... end`", "`n.times do |i| ... end` si scrive `for i in 0..n - 1 do ... end`"),
        ("to use another file, write `use other_file`, then `other_file.name`", "per usare un altro file, scrivi `use other_file`, poi `other_file.name`"),
        ("there is no `new`: build values directly, like `{{name: \"Ada\"}}` or `Circle(2.0)`", "non esiste `new`: costruisci direttamente i valori, come `{{name: \"Ada\"}}` o `Circle(2.0)`"),
        ("just write `name = value`: no keyword is needed, and `name = other` changes it later", "scrivi semplicemente `name = value`: non serve nessuna parola chiave, e `name = other` lo cambia più tardi"),
        ("functions are written `fn name(x) = x * 2`, and anonymous ones `fn(x) = x * 2`", "le funzioni si scrivono `fn name(x) = x * 2`, e quelle anonime `fn(x) = x * 2`"),
        (
            r#"Rythme has no classes. Describe your data with `type`:
  type Shape = Circle(radius) | Square(side)
or use a record: {{name: "Ada" age: 36}}"#,
            r#"Rythme non ha classi. Descrivi i tuoi dati con `type`:
  type Shape = Circle(radius) | Square(side)
o usa un record: {{name: "Ada" age: 36}}"#,
        ),
        (
            r#"use `match`:
  match value
    0 -> "zero"
    _ -> "other"
  end"#,
            r#"usa `match`:
  match value
    0 -> "zero"
    _ -> "altro"
  end"#,
        ),
        (
            r#"errors are values in Rythme: return `Ok(value)` or `Err(message)`,
then handle them with `match` or pass them on with `?`. `fail(message)` stops the program."#,
            r#"in Rythme gli errori sono valori: restituisci `Ok(value)` o `Err(message)`,
poi gestiscili con `match` o passali avanti con `?`. `fail(message)` ferma il programma."#,
        ),
        ("for a list of Results, `all_ok(list)` gives one Result", "per una lista di Result, `all_ok(lista)` dà un solo Result"),
        ("; to count down: `reverse(1..10)`", "; per contare all'indietro: `reverse(1..10)`"),
        ("to read a web page, write `http_get(url)`; for a value or its default, `unwrap_or(get(x key) default)`", "per leggere una pagina web, scrivi `http_get(url)`; per un valore o quello predefinito, `unwrap_or(get(x chiave) predefinito)`"),
        ("in Rythme, write `parse_json(text)` to read JSON, and `to_json(value)` to write it", "in Rythme, scrivi `parse_json(testo)` per leggere del JSON, e `to_json(valore)` per scriverlo"),
        ("an `async fn` gives a task: `await task` gives its result, and `await_all(tasks)` those of a list", "una `async fn` dà un task: `await task` dà il suo risultato, e `await_all(tasks)` quelli di una lista"),
        ("the functions of records are built in: write `keys(x)`, `values(x)`, `entries(x)`... without `Object.`", "le funzioni dei record sono predefinite: scrivi `keys(x)`, `values(x)`, `entries(x)`... senza `Object.`"),
        ("`async fn` needs a name, at the top level of the file: `async fn load(x) = ...`, then `await load(1)`", "`async fn` richiede un nome, al livello principale del file: `async fn carica(x) = ...`, poi `await carica(1)`"),
        ("to use the result of a task, write `await`: `result = await task`", "per usare il risultato di un task, scrivi `await`: `risultato = await task`"),
        ("to look for a pattern in a text, use `find_first(text pattern)`, `find_all` or `captures`: `rythme help regex`", "per cercare un modello in un testo, usa `find_first(testo regex)`, `find_all` o `captures`: `rythme help regex`"),
        ("a date is a record: `{{year: 2026 month: 12 day: 25}}`; `today()` and `now()` give the current one (`rythme help dates`)", "una data è un record: `{{year: 2026 month: 12 day: 25}}`; `today()` e `now()` danno quella attuale (`rythme help dates`)"),
        ("JSON is built in: `parse_json(text)` and `to_json(value)`", "JSON è già incluso: `parse_json(testo)` e `to_json(valore)`"),
        ("there is no race and no time limit for tasks: `await task` waits until it is done (`http_get` gives an `Err` after 30 seconds)", "per i task non ci sono gare né limiti di tempo: `await task` aspetta che finisca (`http_get` dà un `Err` dopo 30 secondi)"),
        ("{functions}... are built in: no `import`, no `use` (see `rythme help {topic}`)", "{functions}... sono predefinite: niente `import`, niente `use` (vedi `rythme help {topic}`)"),
        ("the built-in functions need no import: `rythme help builtins`", "le funzioni predefinite non hanno bisogno di import: `rythme help builtins`"),
        ("coming from Python? `rythme help python`", "vieni da Python? `rythme help python`"),
        ("describe your data with `type`: `type Point = Point(x y)`, or write a record: `{{x: 1 y: 2}}`", "descrivi i tuoi dati con `type`: `type Point = Point(x y)`, o scrivi un record: `{{x: 1 y: 2}}`"),
        // crates/rythme-vm/src/tasks.rs
        ("`{f}` expects a Task, the result of a call to an `async fn`, not {shown}", "`{f}` si aspetta un Task, il risultato della chiamata di una `async fn`, non {shown}"),
        ("define the function with `async fn`, then `await` what its call gives", "definisci la funzione con `async fn`, poi fai `await` su ciò che dà la sua chiamata"),
        ("in the task awaited here", "nel task atteso qui"),
        ("`{f}` expects a list of tasks, not {shown}", "`{f}` si aspetta una lista di task, non {shown}"),
        ("the task was not finished after 1 second", "il task non era finito dopo 1 secondo"),
        ("the task was not finished after {seconds} seconds", "il task non era finito dopo {seconds} secondi"),
        ("this task was cancelled", "questo task è stato annullato"),
        ("a cancelled task has no result; `await_for(task seconds)` gives an `Err` instead of an error", "un task annullato non ha risultato; `await_for(task secondi)` dà un `Err` invece di un errore"),
        ("The call of an `async fn`; `await` gives its result, of this type.", "La chiamata di una `async fn`; `await` dà il suo risultato, di questo tipo."),
        ("What `channel()` makes: values of this type go through it, from a task to another.", "Ciò che crea `channel()`: ci passano valori di questo tipo, da un task a un altro."),
        ("`{f}` expects a Channel, not {shown}", "`{f}` si aspetta un Channel, non {shown}"),
        ("make it with `messages = channel()`, and give it to the tasks that use it", "crealo con `messaggi = channel()`, e dallo ai task che lo usano"),
        ("`channel` expects how many values may wait in it, at least 1, not {shown}", "`channel` si aspetta quanti valori possono attendervi, almeno 1, non {shown}"),
        ("without a limit: `channel()`", "senza limite: `channel()`"),
        ("a function cannot go in a channel", "una funzione non può passare per un canale"),
        ("a task that still runs cannot go in a channel", "un task in corso non può passare per un canale"),
        ("this value has too many values inside each other to go in a channel", "questo valore ha troppi valori uno dentro l'altro per passare per un canale"),
        ("send its result: `send(channel await task)`", "invia il suo risultato: `send(canale await task)`"),
        ("this channel is closed", "questo canale è chiuso"),
        ("nothing more can be sent in it", "non vi si può più inviare nulla"),
        ("call `close` after the last `send`", "chiama `close` dopo l'ultimo `send`"),
        ("nothing can receive from it any more", "più nulla può riceverne"),
        ("start the task that receives before this `send`, or make the channel without a limit: `channel()`", "avvia il task che riceve prima di questo `send`, o crea il canale senza limite: `channel()`"),
        ("this waits forever: the channel is empty", "questo attende per sempre: il canale è vuoto"),
        ("this waits forever: the channel is full", "questo attende per sempre: il canale è pieno"),
        ("a task stopped with an error:", "un task si è fermato con un errore:"),
        ("nothing can send in it any more", "più nulla può inviarvi"),
        (r#"the task that sends calls `close(channel)` when it has finished;
it is started before this line, with `async fn`"#, r#"il task che invia chiama `close(canale)` quando ha finito;
è avviato prima di questa riga, con `async fn`"#),
        ("A channel: values go through it from a task to another while both run. `send` puts one in, `for x in channel` takes them one after the other, `close` says that no more will come. With a number, at most this many values wait in it: `send` then waits for some room.", "Un canale: ci passano valori da un task a un altro mentre entrambi sono in corso. `send` ne mette uno, `for x in canale` li prende uno dopo l'altro, `close` dice che non ne verranno altri. Con un numero, vi attendono al massimo tanti valori: `send` attende allora che ci sia posto."),
        ("Puts a copy of a value in a channel, for the task that receives from it. When the channel has a limit and is full, waits for some room. A function or a task that still runs cannot be sent, and nothing can be sent in a closed channel.", "Mette una copia di un valore in un canale, per il task che ne riceve. Quando il canale ha un limite ed è pieno, attende che ci sia posto. Non si può inviare una funzione né un task in corso, e nulla in un canale chiuso."),
        ("Takes the oldest value of a channel: `Some(value)`, or `None` when the channel is closed and empty. Waits when there is none yet. Each value is received once, by one task. To take them all, use `for x in channel`.", "Prende il valore più vecchio di un canale: `Some(valore)`, o `None` quando il canale è chiuso e vuoto. Attende quando non ce n'è ancora. Ogni valore è ricevuto una volta, da un solo task. Per prenderli tutti, usa `for x in canale`."),
        ("Says that no more value will be sent in a channel: those in it can still be received, then `for x in channel` ends and `receive` gives `None`. Closing it again does nothing.", "Dice che non si invierà più nessun valore in un canale: quelli che contiene possono ancora essere ricevuti, poi `for x in canale` finisce e `receive` dà `None`. Chiuderlo di nuovo non fa nulla."),
        ("`await_first` needs at least one task: the list is empty", "`await_first` ha bisogno di almeno un task: la lista è vuota"),
        ("the answer is longer than {mb} MB", "la risposta supera {mb} MB"),
        ("the program could not be loaded to run the task", "non è stato possibile caricare il programma per eseguire il task"),
        ("an `async fn` cannot give a function as its result", "una `async fn` non può dare una funzione come risultato"),
        // src/testing.rs
        (".", ","),
        ("the test returned `false`", "il test ha restituito `false`"),
        ("use `assert_eq(actual expected)` to see the values", "usa `assert_eq(actual expected)` per vedere i valori"),
        ("the test ended with {}", "il test è finito con {}"),
        ("a test passes when it ends without error, and its value is not `false`, `Err(...)` or `None`", "un test passa quando finisce senza errori, e il suo valore non è `false`, `Err(...)` o `None`"),
        (
            r#"No tests found. Write one like this:
  test "addition" = assert_eq(1 + 1 2)"#,
            r#"Nessun test trovato. Scrivine uno così:
  test "addizione" = assert_eq(1 + 1 2)"#,
        ),
        ("Running {n} test(s)", "Esecuzione di {n} test"),
        ("Running {n} of {total} test(s)", "Esecuzione di {n} test su {total}"),
        ("Running {n} test(s) of {file}", "Esecuzione di {n} test di {file}"),
        ("Running {n} of {total} test(s) of {file}", "Esecuzione di {n} test su {total} di {file}"),
        ("{f} file(s), ", "{f} file, "),
        ("{total} test(s): {passed} passed, {failed} failed", "{total} test: {passed} superati, {failed} falliti"),
        (", {left_out} left out by the filter", ", {left_out} esclusi dal filtro"),
        (", {broken} file(s) with errors", ", {broken} file con errori"),
        ("No test name contains {}.", "Nessun nome di test contiene {}."),
        (" or ", " o "),
        ("{red}✗{reset} {}: the file has errors, so its tests could not run", "{red}✗{reset} {}: il file ha errori, quindi i suoi test non sono potuti partire"),
        (
            r#"No file with tests in {}. Write a test in a `.ry` file like this:
  test "addition" = assert_eq(1 + 1 2)"#,
            r#"Nessun file con test in {}. Scrivi un test in un file `.ry` così:
  test "addizione" = assert_eq(1 + 1 2)"#,
        ),
        ("Failed tests:", "Test falliti:"),
        ("`{name}` needs {what}", "`{name}` richiede {what}"),
        ("a part of the name of a test", "una parte del nome di un test"),
        ("a number, or `random`", "un numero, o `random`"),
        ("the seed must be a whole number of 0 or more, or `random`, not `{v}`", "il seme deve essere un numero intero da 0 in su, o `random`, non `{v}`"),
        ("unknown option `{name}` for `rythme test`", "opzione sconosciuta `{name}` per `rythme test`"),
        (
            r#"
the options are: --filter NAME, --seed N, --watch, --sandbox, --format json (see `rythme help tests`)"#,
            r#"
le opzioni sono: --filter NOME, --seed N, --watch, --sandbox, --format json (vedi `rythme help tests`)"#,
        ),
        ("which file or folder? Example: rythme test my_tests.ry, or rythme test . for the files of this folder", "quale file o cartella? Esempio: rythme test my_tests.ry, o rythme test . per i file di questa cartella"),
        ("Seed: {}", "Seme: {}"),
        (
            r#"
Watching {} file(s): the tests run again when one changes (Ctrl+C to stop)."#,
            r#"
Osservo {} file: i test ripartono quando uno cambia (Ctrl+C per fermare)."#,
        ),
        (
            r#"
{} changed: running the tests again
"#,
            r#"
{} è cambiato: i test ripartono
"#,
        ),
        // crates/rythme-vm/src/value.rs
        ("constructor", "costruttore"),
        // playground/src/lib.rs
        ("✓ no problems found", "✓ nessun problema trovato"),
        ("✓ no errors, {n} warning(s)", "✓ nessun errore, {n} avviso/i"),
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
            r#"RYTHME IN UN MINUTO

Rythme è un linguaggio semplice, fatto per essere letto: nomi per i valori,
funzioni, e messaggi che dicono come correggere un errore. I programmi sono
file che finiscono con .ry.

  # Un commento
  name = "World"                 # un nome per un valore
  print("Hello, {name}!")        # {...} inserisce un valore in un testo
  name = input("Nome? ")         # chiede, e aspetta la risposta: un testo
  age = int(input("Età? "))      # un numero: int lo legge nel testo

  fn square(x) = x * x           # una funzione
  print(square(4))               # 16

  total = 0
  for x in [1 2 3] do total += x # un ciclo; `total` cambia valore ogni volta
  print(total)                   # 6

  [1 2 3 4]
    |> filter(is_even)           # tieni i numeri pari
    |> map(square)               # eleva ognuno al quadrato
    |> sum                       # sommali
    |> print                     # 20

Eseguilo:          rythme hello.ry
Controllalo:       rythme check hello.ry
Prova il codice:   rythme          (modalità interattiva)

Rythme ti aiuta sempre: ogni errore dice dov'è, perché, e come
correggerlo. `rythme explain E003` spiega in dettaglio un codice di errore."#,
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
            r#"SINTASSI

Valori
  42   -7   1_000_000            numeri interi (Int), di qualsiasi grandezza
  3.14   2.0                     numeri decimali (Float)
  "hello"   "total: {x}"         testi (Text); {...} inserisce un valore
  true   false                   booleani (Bool)
  :ok   :error                   simboli (Symbol): un nome usato come valore
  [1 2 3]                        liste; le virgole sono facoltative, come in REBOL
  [1 -2]   [x - 1]               uno spazio separa i valori: due numeri, una sottrazione
  {name: "Ada" age: 36}          record
  Some(3)   None                 un valore che può mancare (Option)
  Ok(3)   Err("oops")            un risultato che può fallire (Result)
  1..5                           la lista [1 2 3 4 5]

Nomi
  x = 5                          un nome per un valore
  x = x + 1   x += 1             il nome riceve un nuovo valore (anche -= *= /=)
  xs[0] = 9   p.age += 1         lo stesso per una parte: un altro nome conserva il suo valore
  [a b] = [1 2]                  scomporre un valore
  {name age} = person

Operatori
  + - * /   // (divisione intera)   % (resto)   ** (potenza)
  == != < <= > >=   and   or   not
  x |> f(y)                      uguale a f(x y): passi da sinistra a destra
  xs                             i passi possono continuare, ogni riga
    |> filter(is_even)           inizia con |>
    |> sum
  person.name                    il campo name di un record
  x.f(y)                         anche uguale a f(x y), se x non ha un campo f:
  xs.filter(is_even).len         una catena di chiamate, da sinistra a destra

Funzioni
  fn double(x) = x * 2           su una riga, con =
  fn greet(name)                 su più righe, chiusa da `end`
    message = "Hello {name}"
    print(message)               l'ultima riga dà il risultato
  end
  fn price(p rate = 0.2) = ...   gli ultimi parametri possono avere un valore predefinito
  fn(x) = x + 1                  una funzione senza nome
  xs |> map(fn(x) = x * 2)       data a un'altra funzione
  fn(x)                          su più righe, chiusa da `end`
    print(x)
  end
  fn adult?(p) = p.age >= 18     un nome può finire con ?

Condizioni
  if x > 0 then print("positive")          per fare qualcosa, o niente
  if x > best then best = x                o per dare a un nome un nuovo valore
  if x > 0 then "positive" else if x == 0 then "zero" else "negative"
  if x > 0 then                            su più righe, chiuso da `end`
    print("positive")
  else
    print("not positive")
  end
  if not ready then "wait" else "go"

Scegliere secondo la forma
  match list
    [] -> "empty"
    [x] -> "one element: {x}"
    [x ..rest] -> "{x}, then {len(rest)} more"
  end

Scorrere una lista
  for x in [1 2 3] do            per ogni elemento
    print(x)
  end
  for [i x] in enumerate(xs) do print("{i}: {x}")   # su una riga: senza `end`

Ripetere finché una condizione è vera
  while n > 0 do
    n -= 1
  end
  if n == 5 then break           esce dal ciclo (anche da un for)
  if n == 5 then continue        passa al giro successivo

Uscire prima da una funzione
  return value                   l'ultima riga dà comunque il risultato

Più passi dentro un'espressione
  do
    a = 1
    a + 1
  end

I tuoi tipi
  type Shape = Circle(radius) | Rect(width height)

Tipi scritti nel codice (facoltativi, controllati da rythme check)
  fn area(w: Int h: Int) -> Int = w * h
  total: Float = 0.0
  type Box(a) = Box(value: a)    un tipo che prende un tipo: Box(Int), Box(Text)

Test e altri file
  test "double works" = assert_eq(double(2) 4)
  use geometry                   poi geometry.area(2)

Commenti
  # un commento normale
  ## un commento di documentazione, sopra una funzione o un tipo, mostrato da help(...)"#,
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
            r#"FUNZIONI

Definire e chiamare
  fn add(a b) = a + b
  add(2 3)                      # 5

Su più righe: l'ultima espressione è il risultato
  fn describe(n)
    kind = if n % 2 == 0 then "even" else "odd"
    "{n} is {kind}"
  end

Una definizione per caso (provate in ordine)
  fn fib(0) = 0
  fn fib(1) = 1
  fn fib(n) = fib(n - 1) + fib(n - 2)

Un valore predefinito per gli ultimi parametri
  fn greet(name greeting = "Hello") = "{greeting} {name}"
  greet("Ada")                   # "Hello Ada"
  greet("Ada" "Hi")              # "Hi Ada"
  fn box(w h = w) = w * h        # calcolato a ogni chiamata che ne ha bisogno

Con una condizione (una guardia)
  fn sign(n) if n < 0 = "negative"
  fn sign(0) = "zero"
  fn sign(_) = "positive"

Le funzioni sono valori
  double = fn(x) = x * 2
  [1 2 3] |> map(double)       # [2 4 6]
  [1 2 3] |> map(fn(x) = x + 1)

Le pipe si leggono da sinistra a destra
  "  Hello  " |> trim |> upper   # "HELLO"
  x |> f(a b)    significa    f(x a b)

Stile a metodi
  "hello".upper()                # uguale a upper("hello")

Documentazione
  ## Somma due numeri.
  fn add(a b) = a + b
  help(add)                      # mostra "Somma due numeri."

Ricorsione senza limiti
  Quando la chiamata ricorsiva è l'ultimissima cosa che una funzione fa, può
  ripetersi milioni di volte:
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
            r#"LISTE

  numbers = [3 1 2]
  numbers[0]                     # 3 (il primo; -1 è l'ultimo)
  len(numbers)                   # 3
  1..5                           # [1 2 3 4 5]
  [0 ..numbers]                 # [0 3 1 2]   (.. inserisce un'intera lista)
  numbers + [9]                  # [3 1 2 9]
  [1 -2 numbers[0]]              # [1 -2 3]: uno spazio separa i valori; x - 1 sottrae

Lavorare sull'intera lista (non servono cicli)
  map(numbers fn(x) = x * 10)            # [30 10 20]
  filter(numbers fn(x) = x > 1)          # [3 2]
  fold(numbers 0 fn(acc x) = acc + x)  # 6
  sort(numbers)                           # [1 2 3]
  numbers |> each(fn(x) = print(x))       # stampa ogni elemento

Scorrere una lista, un elemento alla volta
  for x in numbers do                     # il corpo viene eseguito per ogni elemento
    print(x)
  end
  for [i x] in enumerate(numbers) do print("{i}: {x}")

Accesso sicuro (mai un errore)
  first([])                      # None
  get(numbers 10)               # None

"Cambiare" una lista: ottieni una nuova lista, quella vecchia resta uguale
  set_at(numbers 0 9)          # [9 1 2]
  insert_at(numbers 1 7)       # [3 7 1 2]
  remove_at(numbers -1)          # [3 1]
  copy = numbers
  copy[0] = 9                    # copy = set_at(copy 0 9)
  numbers                        # [3 1 2]

Pezzi di una lista
  take_while(numbers fn(x) = x > 2)      # [3]
  chunks([1 2 3 4 5] 2)              # [[1 2] [3 4] [5]]
  windows([1 2 3] 2)                   # [[1 2] [2 3]]
  0..10 |> step_by(5)                     # [0 5 10]

Scomporre una lista con i pattern
  match numbers
    [] -> "empty"
    [first ..rest] -> "{first}, poi altri {len(rest)}"
  end

Tutte le funzioni: rythme help builtins"#,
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
            r#"TESTO

  name = "Ada"
  "Hello, {name}!"               # "Hello, Ada!"  ({...} inserisce qualsiasi espressione)
  "2 + 2 = {2 + 2}"              # "2 + 2 = 4"
  "a" + "b"   "age: " + 36       # "ab"   "age: 36"  (testo + numero dà un testo)
  len("été")                     # 3 (caratteri, accenti compresi)
  upper("abc")   lower("ABC")   trim("  x  ")
  split("a,b,c" ",")            # ["a" "b" "c"]
  join(["a" "b"] "-")          # "a-b"
  replace("2024" "4" "5")      # "2025"
  contains("hello" "ell")       # true
  text(42)                       # "42"
  text(3.14159 2)               # "3.14" (un numero con 2 decimali)
  pad_left("7" 3 "0")          # "007"  (e pad_right: per allineare le colonne)
  char_code("A")   char(66)      # 65 e "B"
  int("42")                      # 42
  parse_int("x42")               # Err(...): una conversione che non può andare in crash
  trim_start("  x")   trim_end("x  ")
  words("Hi, you!")              # ["Hi" "you"]
  equals_ignore_case("Ada" "ADA")          # true
  format_number(1234.5 2)       # "1,234.50"   (con "fr": "1 234,50")
  find_all("3 cats, 12 dogs" "[0-9]+")     # ["3" "12"]  (regex: rythme help regex)

Caratteri speciali: \n (a capo), \t (tabulazione), \r (ritorno carrello),
\0 (carattere nullo), \" (virgolette), \\ (barra rovesciata), \{ e \} (graffe,
perché { inizia un inserimento), \u{e9} (qualsiasi carattere dal suo numero
Unicode: é)."#,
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
            r#"RECORD

Un record raggruppa valori con un nome:
  ada = {name: "Ada" born: 1815}
  ada.name                       # "Ada"
  ada["name"]                    # "Ada"

I record non cambiano mai: costruiscine uno nuovo da uno vecchio
  older = {..ada born: 1816}    # stessi campi, `born` sostituito
  older.born = 1817              # older = {..older born: 1817}

Scomporre
  {name born} = ada
  fn greet({name}) = "Hello {name}"

Funzioni utili
  keys(ada)   values(ada)   contains(ada "name")   get(ada "x")   put(ada "x" 1)
  entries(ada)                   # [["name" "Ada"] ["born" 1815]]
  from_entries([["x" 1]])       # {x: 1}

Record come dizionari
  counts = {apple: 2}
  put(counts "pear" 5)         # {apple: 2 pear: 5}
  map_values(counts fn(n) = n * 10)      # {apple: 20}
  group_by(["a" "b" "a"] fn(x) = x) |> map_values(len)   # {a: 2 b: 1}
  Per chiavi che non sono nomi (numeri, liste...), usa un dizionario: rythme help dicts

JSON, il formato dei dati sul web
  parse_json(text)               # Ok(...): gli oggetti diventano record, gli array liste
  to_json(value)                 # il testo, pronto da salvare con write_file"#,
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
            r#"DIZIONARI E INSIEMI

Un dizionario (dict) dà un valore per ogni chiave. Le chiavi possono essere
qualsiasi valore tranne le funzioni: numeri, testi, liste, record... Sono
sempre ordinate, qualunque sia l'ordine in cui sono state aggiunte (un record
invece tiene l'ordine in cui è scritto).
  ages = dict([["Alan" 41] ["Ada" 36]])
  ages                           # dict("Ada" => 36 "Alan" => 41)
  ages["Ada"]                    # 36 (un errore se la chiave manca)
  get(ages "Bob")               # None: un Option, mai un errore
  grid = dict([[[0 0] "start"]])   # una lista come chiave
  dict({x: 1})                   # da un record: dict("x" => 1)

I dizionari non cambiano mai: le funzioni ne danno uno nuovo, velocemente (in O(log n))
  put(ages "Bob" 20)           # aggiunto (o sostituito)
  ages["Bob"] = 20               # ages = put(ages "Bob" 20)
  remove(ages "Ada")            # senza questa chiave
  contains(ages "Ada")   len(ages)   keys(ages)   values(ages)   entries(ages)
  map_values(ages fn(n) = n + 1)
  filter(ages fn(name age) = age > 40)   # f riceve la chiave e il valore
  for name age in ages do print(name age) end   # anche filter e reject
  union(a b)                    # entrambi; per una chiave in tutti e due, vince il valore di b

Un insieme contiene valori senza ripetizioni, in ordine.
  s = set([3 1 3])             # set(1 3)
  contains(s 3)   push(s 5)   remove(s 1)   len(s)   values(s)   # values: una lista
  union(a b)   intersection(a b)   difference(a b)   is_subset(a b)
  filter(s is_odd)   map(s fn(x) = x * 10)

Dizionari e insiemi si confrontano con == e <, e si stampano come
dict(k => v ...) e set(a b ...). `to_json` scrive un dizionario le cui chiavi
sono tutte testi (o tutte simboli) come oggetto, un insieme come array;
`dict(parse_json(text)?)` rilegge un oggetto."#,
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
            r#"I TUOI TIPI

Un tipo elenca le forme possibili di un valore:
  type Shape = Circle(radius) | Rect(width height) | Empty

  c = Circle(2.0)
  c.radius                       # 2.0

Gestisci ogni forma con match
  fn area(shape) = match shape
    Circle(r) -> pi * r * r
    Rect(w h) -> w * h
    Empty -> 0
  end

Oppure con una definizione per forma
  fn perimeter(Circle(r)) = 2 * pi * r
  fn perimeter(Rect(w h)) = 2 * (w + h)
  fn perimeter(Empty) = 0

Se dimentichi una forma, `rythme check` ti dice quale.

Un tipo può contenere se stesso (alberi...):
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
            r#"MATCH E PATTERN

`match` confronta un valore con dei pattern, in ordine, e dà il risultato del
primo che corrisponde:

  fn describe(x) = match x
    0 -> "zero"
    1 | 2 | 3 -> "small"
    n if n < 0 -> "negative"
    _ -> "big"
  end

Pattern
  42   "text"   true             esattamente questo valore
  1..9   -5..-1   0.0..0.5       un numero dal primo al secondo, entrambi inclusi
  "Mr " + name                   un testo che inizia con "Mr "; name è il resto
  x                              qualsiasi cosa, chiamata x
  _                              qualsiasi cosa, ignorata
  Some(x)   Circle(r)            un costruttore e quello che contiene
  []   [a b]    [first ..rest]  liste, secondo la forma
  {name age}                     un record con questi campi
  p if condition                 un pattern e una condizione (guardia)
  a | b                          un pattern o l'altro

I pattern funzionano ovunque si dia un nome:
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
            r#"GLI ERRORI SONO VALORI (Option, Result, ?)

Rythme non ha null né eccezioni. Un valore che può mancare è un
Option: Some(valore) o None. Un'operazione che può fallire dà un Result:
Ok(valore) o Err(messaggio). `rythme check` avvisa quando un errore
va perso.

  fn divide(a b) = if b == 0 then Err("divisione per zero") else Ok(a / b)

  match divide(10 2)
    Ok(x) -> print("risultato: {x}")
    Err(e) -> print("errore: {e}")
  end

L'operatore ?: prende il valore, oppure si ferma e passa avanti l'errore
  fn average(a b)
    x = parse_float(a)?          # se questo è Err(...), average lo restituisce
    y = parse_float(b)?
    Ok((x + y) / 2)              # il suo valore va dentro Ok(...)
  end
  print(unwrap(average("4" "8")))   # 6.0, o si ferma dicendo il motivo

Strumenti rapidi
  unwrap_or(get(list 5) 0)     # il valore, o uno predefinito
  unwrap(Some(3))                # 3 (ferma il programma su None o Err)
  is_some(x)   is_none(x)   is_ok(x)   is_err(x)
  map(Some(2) fn(x) = x * 10)   # Some(20)
  ok_or(get(person "age") "no age")   # Err("no age") se manca: pronto per ?
  and_then(x f)                 # un passo in più che può fallire
  map_err(r fn(e) = "config: {e}")     # spiega meglio un errore

Per fermare tutto il programma: fail("messaggio")."#,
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
            r#"I CICLI, E LE FUNZIONI CHE LI SOSTITUISCONO

In Rythme un valore non cambia mai: `push(list 4)` dà una nuova lista, e
quella vecchia resta com'è. Un nome, invece, può ricevere un nuovo valore, e
un ciclo lo fa ancora e ancora:

  total = 0
  for x in numbers do total += x * x    # total = total + x * x

  n = 27
  steps = 0
  while n != 1 do                       # finché la condizione è vera
    n = if n % 2 == 0 then n // 2 else 3 * n + 1
    steps += 1
  end

  fn first_negative(xs)
    for [i x] in enumerate(xs) do
      if x < 0 then return i            # esce subito dalla funzione
    end
    -1
  end

Un ciclo il cui corpo segue `do` sulla stessa riga è completo senza `end`.
Su una riga, anche un ramo di un `if` può dare un valore a un nome:

  best = 0
  for x in numbers do
    if x > best then best = x
  end

`break` esce dal ciclo più vicino, e `continue` passa al giro successivo:

  for x in numbers do
    if x < 0 then continue
    if x > 100 then break
    print(x)
  end

Una parte di un valore si cambia con un nome, e cambia solo questo nome:

  scores[0] = 9                         # scores = set_at(scores 0 9)
  game.player.score += 1
  ages["Ada"] = 36                      # ages = put(ages "Ada" 36)

Molti cicli sono una sola funzione della libreria, che dice che cosa si fa
invece di come:

Un ciclo che trasforma:       map(list f)
Un ciclo che seleziona:       filter(list f)
Un ciclo che accumula:        fold(list start f)   o sum, product
Totali progressivi:           scan(list start f)
Un ciclo che cerca:           find, any, all, index_of, min_by, max_by
Un ciclo che si ferma prima:  take_while(list f)

  total = numbers |> map(fn(x) = x * x) |> sum

Ciò che resta vero ovunque: una funzione non può cambiare i nomi del codice
che la chiama. Restituisce un valore, e chi la chiama lo tiene. Una
funzione che usa solo i suoi argomenti dà sempre lo stesso risultato per gli
stessi, e questo rende i programmi facili da leggere e da testare, e degni di
fiducia:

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
            r#"TEST

Scrivi i test accanto al tuo codice:
  fn double(x) = x * 2

  test "il doppio di 2 è 4" = assert_eq(double(2) 4)

  test "più controlli"
    assert_eq(double(0) 0)
    assert(double(-1) < 0 "dovrebbe restare negativo")
  end

Eseguili:
  rythme test my_file.ry            i test di un file
  rythme test .                     di ogni file .ry di una cartella (e sottocartelle)
  rythme test . --filter double     solo i test il cui nome contiene "double"
  rythme test . --watch             di nuovo ogni volta che un file cambia (Ctrl+C ferma)
  rythme test my_file.ry -- a b     con `args()` che dà ["a" "b"]
  rythme test                       in un progetto: i suoi file con test

Durante i test, le espressioni al livello principale come print(...) non
vengono eseguite: si caricano le definizioni, poi parte ogni test. (Un ciclo o
un `if` che cambia un nome viene eseguito, senza mostrare nulla, a meno che usi
`input`, `sleep`, `exit`, file o il web.) Un test passa se finisce senza errori, e il suo valore non è false, Err(...) o None.
Il riepilogo dà i conteggi e il tempo; il codice di uscita è 0 quando ogni
test passa.

Test di proprietà: controllare che qualcosa valga per molti valori
  test "invertire due volte ridà la lista" =
    check_all(fn(l) = reverse(reverse(l)) == l lists_of(ints()))

Generatori: ints(min max), floats(min max), texts(max_length), bools(),
lists_of(generator max_length), one_of(list), records_of({x: ints() y: texts()}).
`sample(generator)` mostra cosa ne esce. Quando un valore rende falsa la
proprietà, viene semplificato (shrinking) e mostrato con il seme che l'ha
prodotto: gli stessi valori tornano a ogni esecuzione, e `--seed N` ne prova
altri (`--seed random` ne sceglie uno)."#,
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
            r#"ESERCIZI

Rythme include 36 esercizi graduati per un primo corso, dai primi valori
alla ricorsione, alle liste, ai record, ai tipi, a Option, Result e ai test,
poi sei sull'intelligenza artificiale (da 31 a 36: vettori, statistica, un
neurone, discesa del gradiente, vicini più prossimi, minimax). Ognuno è un
file con una consegna, dei suggerimenti, le funzioni da scrivere e i loro test.

  rythme exercise list              gli esercizi, da ★☆☆ (facile) a ★★★
  rythme exercise start 7           copia l'esercizio 7 nella cartella corrente
  rythme exercise check 07-recursion.ry
                                    esegue i suoi test, e dice cosa fare dopo

Nel file, sostituisci ogni fail("da fare") con il tuo codice; non cambiare i
test. Anche `rythme test file.ry` esegue i test. Gli esercizi seguono la
lingua dei messaggi (`rythme --lang it exercise start 7`); la cartella
docs/exercises del repository di Rythme li contiene in inglese e in francese."#,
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
            r#"PIÙ FILE

Per leggere e scrivere file da un programma: rythme help system.

  # geometry.ry
  ## Area di un rettangolo.
  fn area(w h) = w * h
  fn _check(x) = x >= 0          # privata: inizia con `_`

  # main.ry
  use geometry                    # il file geometry.ry, accanto a main.ry
  print(geometry.area(2 3))      # 6

`use geometry` dà le definizioni di geometry.ry tramite il suo nome:
`geometry.area`, `geometry.Circle(1)`, e in un `match`, `geometry.Circle(r)`.
Così vedi sempre da dove viene un nome. Un file in una cartella:
`use shapes/circle`, poi `circle.perimeter(1)`. Un altro nome:
`use geometry as geo`, poi `geo.area(2 3)`. I nomi che iniziano con `_` restano
privati del loro file.

Il percorso è relativo alla cartella del file che contiene `use`. Ogni file
viene eseguito una sola volta. Rythme dice quale file definisce un nome che
hai dimenticato di usare.

Forma più vecchia: `use "geometry.ry"` (con le virgolette) dà direttamente le
sue definizioni, come `area(2 3)`; preferisci `use geometry`."#,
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
            r#"FILE E SISTEMA

Ogni funzione che tocca il sistema restituisce un Result: Ok(...), oppure
Err(messaggio) con un messaggio che dice cosa è andato storto.

File e cartelle (i percorsi relativi partono dalla cartella corrente)
  read_file("notes.txt")         # Ok("...") o Err("file non trovato: notes.txt")
  unwrap(write_file("out.txt" "hi"))       # sostituisce il contenuto
  unwrap(append_file("log.txt" "done\n"))  # aggiunge alla fine
  file_exists("notes.txt")       # true o false
  file_info("notes.txt")         # Ok({is_folder: false size: 11}), in byte
  list_folder(".")               # Ok(["notes.txt" "photos"]), in ordine
  unwrap(create_folder("backup/2024"))     # con le cartelle mancanti intorno
  delete_file("old.txt")         # Ok(()); mai una cartella
  copy_file("a.txt" "b.txt")     # o una cartella; move_file la sposta o la rinomina
  find_files("." "*.txt")        # Ok(["a.txt" "2024/b.txt"]), a tutti i livelli
  read_bytes("cat.png")          # Ok([137 80 ...]); write_bytes li scrive
  current_folder()               # Ok("/home/ada"); temp_folder() ne crea una nuova

Altri programmi (rythme help other_languages)
  run("git log -3")              # Ok(ciò che ha scritto) o Err(messaggio)
  ask("mean.py" [1 2 3])         # invia e riceve valori in JSON

Percorsi che funzionano su Linux, macOS e Windows
  join_path(["data" "notes.txt"])       # "data/notes.txt"
  split_path("/home/ada/notes.txt")      # ["/" "home" "ada" "notes.txt"]
  split_path("C:\\Users\\ada")           # ["C:\\" "Users" "ada"]

La riga di comando: rythme tool.ry --verbose --name=Ada notes.txt
  args()                         # ["--verbose" "--name=Ada" "notes.txt"]
  options()                      # Ok({args: ["notes.txt"] verbose: true name: "Ada"})
  opts = unwrap(options())
  name = unwrap_or(get(opts "name") "World")   # un'opzione che può mancare
  env("HOME")                    # Some("/home/ada") o None

L'input standard: rythme count.ry < names.txt
  input("Name? ")                # una riga
  input_lines()                  # Ok(["Ada" "Alan"]): tutte le righe fino alla fine

Codici di uscita, per gli script che eseguono il tuo programma
  0    è andato tutto bene (anche alla fine del programma)
  1    un errore nel programma: sintassi, controllo, durante l'esecuzione, test fallito
  2    un uso sbagliato del comando (comando o opzione sconosciuti)
  101  un errore interno di Rythme (un bug, da segnalare)
  exit(code)                     # si ferma subito con questo codice, da 0 a 255

Nel playground, nel browser, non ci sono file né input: queste
funzioni danno Err("... non è disponibile nel browser ...")."#,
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
            r#"PROGETTI E PACCHETTI

  rythme new hello        # una cartella hello/ con un nuovo progetto:
                          #   rythme.toml, src/main.ry, src/greeting.ry,
                          #   tests/greeting_test.ry, README.md, .gitignore,
                          #   AGENTS.md (per gli assistenti IA)
  cd hello
  rythme run              # esegue il programma: `entry` di rythme.toml
  rythme run -- a b       # lo stesso, con gli argomenti a e b
  rythme test             # esegue i file con test di src/ e tests/
  rythme check            # controlla ogni file; anche `rythme fmt`, `rythme doc`
  rythme build            # fa un solo programma da distribuire

rythme.toml descrive il progetto:

  name = "hello"
  version = "0.1.0"
  entry = "src/main.ry"
  rythme = "4.1"          # il Rythme più vecchio che può eseguirlo (facoltativo)

  [dependencies]
  mathlib = { git = "https://github.com/someone/mathlib", tag = "v1.0.0" }
  tools = { path = "../tools" }
  plot = { version = "^1.2.0" }

Una dipendenza viene da git, a un `tag` o a un `commit`, da una cartella, o
da un registro (un intervallo di versioni: `rythme help packages`).
`rythme install` le scarica e scrive rythme.lock, il commit o la versione
esatta di ciascuna: tienilo con il progetto, perché tutti abbiano lo stesso
codice. Poi:

  use mathlib/vectors       # il file src/vectors.ry di mathlib
  use mathlib               # il suo programma, l'`entry` del suo rythme.toml
  use hello/greeting        # un file del progetto stesso, da tests/

Un file accanto a quello che contiene `use` viene per primo. I pacchetti
scaricati sono tenuti in ~/.rythme/packages (o RYTHME_HOME/packages). Trovare
pacchetti per nome e condividere i tuoi: `rythme help packages`."#,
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
            r#"DATE E ORARI

Una data è un record: {year month day}, con hour, minute e second per un
momento della giornata, e offset (minuti in avanti rispetto a UTC) quando è noto.
  today()                        # {year: 2026 month: 10 day: 18}
  now()                          # {year: 2026 ... hour: 14 minute: 5 second: 9 offset: 120}
  birthday = {year: 1815 month: 12 day: 10}
  birthday.year                  # 1815

Testo e ritorno, nel formato ISO 8601
  parse_date("2024-02-29")       # Ok({year: 2024 month: 2 day: 29})
  parse_date("2024-02-30")       # Err("... febbraio 2024 ...")
  parse_date("2024-02-29T13:05:00+01:00")    # con un orario e uno scarto
  format_date({year: 2024 month: 2 day: 29 hour: 9})   # "2024-02-29T09:00:00"

Aritmetica del calendario (anni bisestili e lunghezze dei mesi compresi)
  add_days({year: 2024 month: 2 day: 28} 1)     # {year: 2024 month: 2 day: 29}
  add_seconds(now() 3600)       # tra un'ora
  days_between(today() {year: 2027 month: 1 day: 1})   # giorni che mancano
  seconds_between(a b)          # negativo quando b è prima di a
  day_of_week(today())           # 1 = lunedì ... 7 = domenica
  days_in_month(2023 2)         # 28
  is_leap_year(2000)             # true
  is_date({year: 2023 month: 2 day: 29})   # false

Una data che non esiste ferma le funzioni con E023, che dice perché.
Lo scarto locale viene dal sistema (UTC quando non lo dice); time() dà i
secondi dal 1970 come Float, per misurare le durate."#,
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
            r#"REGEX: CERCARE CON UN MODELLO

Una regex (espressione regolare) descrive pezzi di testo: "[0-9]+" significa
"una cifra o più". Rythme legge le regex abituali, e una ricerca non richiede
mai più di (lunghezza del testo) × (dimensione della regex).

  matches("2024" "[0-9]+")                  # true: TUTTO il testo corrisponde
  find_first("tel: 06 12" "[0-9]+")         # Some("06"): il primo pezzo
  find_all("3 cats, 12 dogs" "[0-9]+")      # ["3" "12"]
  split_by("a, b;c" "[,;] *")               # ["a" "b" "c"]
  replace_all("a cat" "\\b\\w" upper)      # "A Cat" (una funzione per ogni pezzo)
  replace_all("29/02/2024" "(\\d+)/(\\d+)/(\\d+)" "$3-$2-$1")   # "2024-02-29"
  captures("2024-02" "([0-9]+)-([0-9]+)")   # Some(["2024-02" "2024" "02"])
  named_captures("2024-02" "(?<year>[0-9]+)-(?<month>[0-9]+)")
                                             # Some({year: "2024" month: "02"})

Cosa può dire una regex
  abc          questi caratteri, in quest'ordine
  .            qualsiasi carattere tranne un a capo
  [abc]        uno di questi caratteri; [a-z] uno da a a z; [^0-9] qualsiasi altro
  \d \w \s     una cifra (0-9); una lettera (accenti compresi), una cifra o _; uno spazio
  \D \W \S     tutto il resto
  \b           il bordo di una parola
  ^  $         l'inizio e la fine del testo
  x|y          x o y
  (...)        un gruppo: per ripeterlo, o per catturarne il testo ($1, `captures`)
  (?:...)      un gruppo che non cattura niente; (?<name>...) un gruppo con un nome
  x*  x+  x?   x zero o più volte, una o più volte, zero o una volta (il più lungo)
  x{3}  x{2,5}  x{2,}    3 volte, da 2 a 5 volte, 2 volte o più
  x*?  x+?     il più corto invece del più lungo
  (?i)         all'inizio: lettere maiuscole e minuscole contano come uguali

Scrivere una regex in un testo Rythme
  La barra rovesciata si scrive due volte: "\\d+" è la regex \d+. Le graffe si
  scrivono \{ e \}: "[0-9]\{4\}" è la regex [0-9]{4}. Per un segno stesso,
  mettilo tra parentesi quadre: "[.]" è un punto, "[(]" una parentesi, "[$]"
  un dollaro.

Un errore in una regex ferma il programma con E026, che mostra dov'è;
quando la regex è scritta nel codice, `rythme check` lo trova prima."#,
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
            r#"LA MODALITÀ INTERATTIVA

Avvia `rythme` senza file. Scrivi un'espressione e guarda il suo valore:
  ry> 1 + 2
  3
Le definizioni restano da una riga all'altra. Se una riga non è finita
(parentesi aperta, blocco senza `end`...), continua sulla riga seguente.

Comandi
  :help           questo aiuto           :quit          esci (o Ctrl-D)
  :doc map        aiuto su un nome       :load f.ry     carica un file
  :reset          dimentica tutto        :lang it       cambia lingua (en, fr, es, de, pt, zh, it, ja)
  :learn          visita guidata         :explain E003  spiega un errore
  :steps fib(4)   mostra il calcolo passo per passo
  :names          i nomi definiti finora
Dopo una modifica in geometry.ry, scrivi di nuovo `use geometry`: viene riletto.
Il tasto Tab completa i nomi."#,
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
            r#"FORMATTAZIONE: rythme fmt

`rythme fmt` dà al codice il formato ufficiale di Rythme: ogni programma ha
lo stesso aspetto, e nessuno deve discutere sugli spazi.

  rythme fmt hello.ry            formatta un file (viene riscritto)
  rythme fmt .                   ogni file .ry di una cartella e delle sue sottocartelle
  rythme fmt --check .           controlla soltanto: elenca i file da formattare e
                                 fallisce (codice di uscita 1) se ce ne sono, per la CI
  rythme fmt - < hello.ry        legge il codice, scrive il risultato

Lo stile
  - 2 spazi per livello di indentazione
  - spazi intorno agli operatori: x = a + b * 2   xs |> map(f)   n -> n * 2
  - nessuno dentro le parentesi o intorno a ..: f(x)   [1 2]   {name: "Ada"}   1..10
  - una pipeline scritta su più righe: un passo per riga
      total = prices
        |> filter(fn(p) = p > 10)
        |> sum
  - un tipo scritto su più righe: una variante per riga
      type Shape =
        | Circle(radius)
        | Rect(width height)
  - nessuna virgola tra gli elementi, come in REBOL: [1 2]   f(a b)   print(x y);
    uno spazio li separa: [x -1] sono due valori, [x - 1] uno solo
  - una funzione scritta su una riga resta su una riga:
      xs |> map(fn(x) = x * 2)
    su più righe, le sue istruzioni vanno un livello più in profondità di `fn`
  - un'istruzione per riga (niente `;`), e `end` su una riga a sé
  - una riga vuota intorno a una definizione scritta su più righe; mai due
    righe vuote di fila
  - ogni commento viene tenuto; i commenti alla fine di righe consecutive
    sono allineati

Gli a capo vengono tenuti dove il linguaggio permette una scelta, e le righe
lunghe restano come sono scritte. Il formattatore non cambia mai quello che
un programma fa: un file con un errore di sintassi viene lasciato com'è, e
l'errore viene mostrato."#,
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
            r#"DOCUMENTAZIONE: rythme doc

`rythme doc` scrive la documentazione del tuo codice a partire dai suoi
commenti `##`, dai suoi tipi e dalle definizioni delle sue funzioni.

  rythme doc geometry.ry         Markdown sullo schermo
  rythme doc .                   ogni file .ry di una cartella e delle sue sottocartelle
  rythme doc --html geometry.ry  una pagina web, che non richiede nient'altro
  rythme doc . --out doc.html    scritta in un file (.html dà la pagina web)

Scrivi un commento `##` subito sopra quello che documenta:

  ## Forme e le loro aree.        <- in cima, seguito da una riga vuota:
                                     descrive tutto il file
  ## Una forma da disegnare.
  type Shape = Circle(radius) | Rect(width height)

  ## L'area di una forma. Vedi `len` e `area`.
  fn area(Circle(r)) = pi * r * r
  fn area(Rect(w h)) = w * h

Cosa viene scritto
  - per ogni file: la sua descrizione, i file che usa (documentati anche loro),
    i suoi tipi, le sue funzioni (la prima riga di ogni definizione), i suoi
    valori e i nomi dei suoi test
  - i nomi che iniziano con `_` vengono esclusi: restano dentro il loro file
  - un nome tra apici inversi in un commento, come `area` o `len(list)`,
    diventa un link alla sua documentazione; dopo `use geometry`,
    `geometry.area` porta ad `area` in geometry.ry; le funzioni predefinite
    citate così vengono spiegate alla fine
  - i titoli sono nella lingua dei messaggi (`--lang fr`)

In un commento, una riga `##` vuota inizia un nuovo paragrafo, e le righe che
iniziano con `- ` formano un elenco."#,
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
            r#"PASSO PER PASSO: rythme steps

`rythme steps` mostra come un programma calcola i suoi valori, un passo alla
volta: ogni chiamata viene sostituita dal corpo della sua funzione, con i
valori degli argomenti al loro posto, finché resta solo il risultato.

  rythme steps fib.ry              ogni definizione ed espressione del file
  rythme steps fib.ry "fib(4)"     un'espressione, dopo le definizioni del file
  rythme steps fib.ry --max 50     mostra al massimo 50 passi per espressione
  rythme steps fib.ry --width 80   taglia le righe più lunghe di 80 caratteri

Con  fn fib(n) = if n < 2 then n else fib(n - 1) + fib(n - 2)

  fib(3)
    → fib(2) + fib(1)
    → fib(1) + fib(0) + fib(1)
    → 1 + fib(0) + fib(1)
    → 1 + 0 + fib(1)
    → 1 + fib(1)
    → 1 + 1
    → 2

Un passo è una chiamata o un'operazione. Il corpo di una funzione chiamata è
mostrato già semplificato quanto possibile senza chiamare un'altra funzione.
Le funzioni predefinite (e le funzioni di altri file) danno il loro risultato
in un passo. Quello che il programma stampa appare tra i passi. Dopo i passi
mostrati (200 per impostazione predefinita), il resto viene calcolato senza
essere mostrato.

Il codice che ripete, cambia dei nomi o usa `return` è seguito riga per riga:
dopo `•`, ogni giro di un ciclo (o una chiamata); sotto, quello che fanno le
sue righe, con i valori del momento. Per un `while`, `•` mostra la condizione.

  for x in [1 2] do total += x
    • x = 1
      → total = 1
    • x = 2
      → total = 3
    → ()

Nella modalità interattiva: :steps fib(4). Nel playground: il pulsante Passi.
In francese: rythme etapes."#,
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
            r#"RYTHME NEL TUO EDITOR

Rythme aiuta anche nell'editor: i problemi mentre scrivi, la documentazione
di una funzione sotto il mouse (con la firma dedotta dal suo codice, come
`fn area(side: Int|Float) -> Int|Float`), il completamento, i parametri di
una chiamata, vai alla definizione, i riferimenti, rinomina, correzioni rapide
degli errori di battitura, la formattazione come `rythme fmt`, i tipi dei nomi
quando sono certi (e le firme delle funzioni), colori che seguono quello che è
ogni nome, "Run" e "Run test" sopra il codice, i nomi di tutto lo spazio di
lavoro, la riduzione del codice. È il server del linguaggio, che l'editor
avvia da solo:
  rythme lsp

VS Code
  l'estensione in editors/vscode: colori, snippet e il server del linguaggio.
  Impostazioni: rythme.path (il programma), rythme.language (en, fr, es, de, pt, zh, it, ja o auto).

Neovim, Helix, Zed, Emacs, Sublime Text, Kate...
  ogni editor che parla il Language Server Protocol: digli di avviare
  `rythme lsp` per i file .ry. Configurazioni pronte: editors/README.md
  ("Run" e "Run test" indicano i comandi rythme.runFile, rythme.testFile e
  rythme.runTest, che l'editor esegue: vedi editors/README.md)

Zed
  l'estensione in editors/zed: colori e il server del linguaggio.

Colori in Neovim, Helix e Zed
  la grammatica Tree-sitter in editors/tree-sitter-rythme (vedi editors/README.md).

La lingua dei messaggi segue l'editor, a meno che `--lang` (en, fr, es, de, pt, zh, it, ja) o
RYTHME_LANG non la scelga: rythme --lang fr lsp"#,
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
            r#"SE VIENI DA RUBY

Rythme mantiene la semplicità di Ruby, con un solo modo di scrivere ogni
cosa, e valori che non cambiano mai (`xs << 4` è `xs = push(xs 4)`): niente
nil, niente eccezioni.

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

Come in Ruby
  metodi          xs.sum   name.upper   xs.first(2)   xs.filter(is_even).len
  nomi con ?      fn adult?(p) = ...   adult?(ada)
  simboli         :ok   :error (confrontati con ==, usati in match)
  for             for x in xs do ... end
  testi           "Hello {name}"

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
  a[0] = 9, a[0] += 1                 lo stesso; b, dato prima da b = a, conserva il suo valore
  xs << 4                             xs = push(xs 4)
  return x                            return x, o solo x sull'ultima riga
  nil                                 None, e Some(x) per un valore
  raise / rescue                      Err(message) e Ok(x), passati con ?
  case x when ... end                 match x ... end, un caso per riga
  class                               record {name: "Ada"} e tipi
  { ada: 36 }                         dict([[:ada 36]]) o {ada: 36}

Rythme 3.0 ha rimosso i modi di Ruby che accettava fino ad allora e che
facevano ciò che un altro modo fa già (blocchi, chiamate senza parentesi,
unless, #{}): ognuno è un errore (E028) che mostra cosa scrivere, e
`rythme fix` li riscrive.

Come funziona x.name
  x.name legge il campo `name` di un record; quando x non ha questo campo,
  chiama la funzione `name` con x: xs.sum è sum(xs), xs.first(2) è
  first(xs 2), come xs |> first(2). Una catena può continuare su più righe,
  ognuna che inizia con `.`.

I nomi Ruby rimossi in Rythme 2.0 (rythme fix scrive quelli nuovi)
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

Quando ? fa parte di un nome
  adult?(ada), fn adult?(p): subito dopo un nome, prima di `(`. adult? senza
  `(`: quando una tale funzione è definita con fn nel file. Altrimenti valore?
  è il ? che si ferma su None o Err, e (valore)? lo è sempre."#,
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
            r#"SE VIENI DA JAVASCRIPT

Rythme somiglia al JavaScript moderno senza le sue trappole: nessuna funzione
cambia un valore (`push` dà un nuovo array), non ci sono null,
né undefined, né eccezioni, e == non converte mai. Quello che scrivi ogni
giorno ha un equivalente breve:

  names = ["Ada" "Grace" "Alan"]
  names.each(fn(n) = print("Hi {n}!"))

  [3 1 2]
    .filter(fn(x) = x > 1)
    .map(fn(x) = x * 10)
    .sort()                      # [20 30]

  person = {name: "Ada" langs: ["fr"]}
  older = {..person age: 36}    # {...person, age: 36}

Il linguaggio
  let x = 1, const x = 1         x = 1 (senza parola chiave; x = 2 lo cambia)
  x => x * 2                     fn(x) = x * 2
  `Hi ${name}!`                  "Hi {name}!" (senza `$`)
  a === b                        a == b (non converte mai: 1 == "1" è false)
  c ? a : b, if/else             if c then a else b (else è facoltativo)
  switch                         match value ... end, un caso per riga
  null, undefined                None, o Some(x)
  try/catch, throw               Ok(x) o Err(message), e ? per passarlo oltre
  async function, await          async fn, await (task su altri core)
  Promise.all(ps)                await_all(tasks)
  Promise.race(ps)               await_first(tasks)
  un timeout, AbortController    await_for(task secondi), cancel(task)
  [...xs, 3], {...a, b: 2}       [..xs 3], {..a b: 2}
  a?.b?.c                        dig(a ["b" "c"])
  a.b ?? 0                       unwrap_or(get(a "b") 0)
  function f(x, y = 2)           fn f(x y = 2) = ...
  {...a, [k]: v}                 put(a k v)
  a[0] = 9, p.age += 1           lo stesso; b, dato prima da b = a, conserva il suo valore
  s.replace(/[0-9]+/g, "")       replace_all(s "[0-9]+" "") (vedi rythme help regex)
  import { f } from "./geo.js"   use geo, poi geo.f(x)
  class, new, this               record {name: "Ada"} e tipi:
                                 type Shape = Circle(r) | Square(s)
  for (const x of xs) { ... }    for x in xs do ... end
  while (c) { ... }              while c do ... end
  x += 1                         x += 1
  xs.push(x), xs.sort()          xs = push(xs x), xs = sort(xs): valori nuovi
  return x                       return x, o solo x sull'ultima riga
  break, continue                lo stesso, in un for o un while

I metodi sono funzioni
  xs.map(f) è map(xs f), ed entrambe le forme si scrivono in Rythme:
  x.name(...) chiama la funzione `name` con x per primo. I suoi nomi sono in
  snake_case, e un nome JavaScript porta a quello di Rythme: findLast
  risponde "intendevi `find_last`?". I più usati:

  Math.floor, ceil, round, trunc floor, ceil, round, int
  Math.max(...xs), Math.min      max(xs), min(xs)
  Math.random()                  random(), random(1 6), random_seed(n)
  Math.atan2(y, x), Math.log2(x) atan(y x), log(x 2)
  parseInt, parseFloat           parse_int, parse_float (un Result, mai NaN)
  n.toFixed(2)                   text(n 2)
  s.length, a.length             len(s), len(a)
  s.toUpperCase(), s.trim()      upper(s), trim(s)
  s.includes(x), startsWith      contains, starts_with
  s.padStart(3, "0")             pad_left(s 3 "0")
  s.replace, s.replaceAll        replace_first, replace
  s.split(","), a.join(", ")     split(s ","), join(a ", ")
  a.find, findIndex, findLast    find, find_index, find_last (un Option)
  a.some(f), a.every(f)          any, all
  a.reduce(f, init)              fold(a init f)
  a.flat(), a.flatMap(f)         flatten, flat_map
  a.toSorted(), a.toReversed()   sort, reverse
  a.at(-1)                       get(a -1) (un Option), last(a)
  Object.keys, values, entries   keys, values, entries
  new Map(), get, set            dict(), get(d k), put(d k v)
  new Set(a), s.has(x)           set(a), contains(s x)
  JSON.parse, JSON.stringify     parse_json (un Result), to_json
  new URL(s)                     parse_url(s) (un Result)
  new URLSearchParams(s)         parse_query(s), format_query(record)
  crypto.randomUUID()            uuid()
  setTimeout                     sleep(seconds)
  fetch(url)                     http_get(url), http_post(url body)
  fetch(url, {method: "PUT"})    http_request("PUT" url)
  execFileSync("ls", ["-l"])     run(["ls" "-l"])
  console.log, console.error     print, print_error

Tutta la libreria standard di JavaScript, con quello che manca apposta e
perché: docs/javascript.md nei sorgenti di Rythme; sul suo sito, la pagina
di ogni funzione dice che cosa scrive JavaScript al suo posto."#,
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
            r#"SE VIENI DA PYTHON

Molto resta uguale: for, while, liste, input, len, sum. Quattro differenze:

  - un blocco finisce con `end`, non con la sua indentazione;
  - nessuna funzione cambia un valore: xs = push(xs 4), non xs.append(4);
  - 1..5 include 5, a differenza di range(1, 5);
  - niente eccezioni: ciò che può fallire dà Ok(valore) o Err(messaggio).

  fn greet(name)                 # def greet(name):
    if name == "" then
      print("Chi sei?")
    else
      print("Ciao {name}!")      # print(f"Ciao {name}!")
    end
  end
  for name in ["Ada" ""] do greet(name)

Il linguaggio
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
  x is None                      x == None (un valore che c'è è Some(x))
  True, False                    true, false
  try/except, raise              match su Ok(x) ed Err(e), e ? per passarlo oltre
  break, continue                lo stesso, in un for o un while
  class                          record {name: "Ada"} e tipi
  import math, csv, json         niente: le loro funzioni sono predefinite
  import shop                    use shop, poi shop.f(x)
  if __name__ == "__main__":     niente: un programma parte dalla prima riga
  """docstring"""                ## commento, sopra la funzione

Valori e funzioni
  f"{x:.2f}", f"{n:>8}"          text(x 2), format(n ">8")
  str(n), int(s), float(s)       text(n), int(s), float(s); parse_int(s)
                                 dà Ok(42) o Err(messaggio)
  print(x, end="")               print scrive una riga: costruisci prima il testo
  s.upper(), s.strip()           upper(s), trim(s)
  s.split(","), ", ".join(xs)    split(s ","), join(xs ", ")
  xs[-1], xs[1:3]                xs[-1], slice(xs 1 3)
  xs[0] = 9, d[k] = v            lo stesso (anche p.x = 3 e +=), con una differenza:
  ys = xs, poi xs[0] = 9         ys conserva il suo valore: cambia solo il nome xs
  for p in ps: p.hp -= 1         for [i p] in enumerate(ps) do ps[i].hp -= 1
  sorted(xs), sorted(xs, key=f)  sort(xs), sort_by(xs f)
  {}, {"Ada": 36}                dict(), dict([["Ada" 36]])
  del d[k]                       d = remove(d k)
  d.get(k, 0), k in d            unwrap_or(get(d k) 0), contains(d k)
  for k, v in d.items():         for k v in d do ... end
  random.randint(1, 6)           random(1 6)
  json.loads, json.dumps         parse_json (un Result), to_json
  open(p).read()                 read_file(p) (un Result)
  subprocess.run(["ls"])         run(["ls"]) (un Result)
  datetime.now(), sys.argv       now(), args()"#,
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
            r#"E001 — Errore di sintassi

Il codice non segue la grammatica di Rythme in questo punto. Il messaggio
dice cosa ci si aspettava. Cause frequenti:
  - una `)`, una `]` o una `}` mancante
  - manca `then` o `else` in un `if`, o l'`end` di un blocco
  - graffe { } usate per un blocco (Rythme usa un a capo e `end`)
  - una parola chiave di un altro linguaggio (let, def, elif, null...)

Errato:  if x > 0 { print(x) }
Giusto:  if x > 0 then print(x) else print("non positivo")"#,
        ),
        (
            r#"E002 — Text never closed

A text starts with " and must end with " on the same text. A `{` inside a
text starts an insertion and must be closed by `}`.

Wrong:   print("hello)
Right:   print("hello")
To write a brace in a text: "\{not inserted\}""#,
            r#"E002 — Testo mai chiuso

Un testo inizia con " e deve finire con " nello stesso testo. Una `{` dentro
un testo inizia un inserimento e deve essere chiusa da `}`.

Errato:  print("hello)
Giusto:  print("hello")
Per scrivere una graffa in un testo: "\{non inserito\}""#,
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
            r#"E003 — Nome sconosciuto

Questo nome non è definito in questo punto. Controlla come è scritto (le
lettere maiuscole e minuscole sono diverse), e che il nome sia definito prima
di essere usato. Dentro una funzione, i parametri e i nomi definiti sopra
sono visibili, e le funzioni locali scritte una subito dopo l'altra si vedono
a vicenda; al livello principale, tutte le funzioni sono visibili ovunque.

Errato:  print(lenght([1 2]))
Giusto:  print(len([1 2]))

Un testo va tra virgolette, e il nome di un valore inizia con una minuscola:
le maiuscole sono per i tipi e i loro casi.

Errato:  print(Zoe)              MAX = 3
Giusto:  print("Zoe")            max_size = 3

Rythme suggerisce il nome esistente più vicino quando ce n'è uno, e il file
che lo definisce quando è un altro file della cartella:

  use geometry                   # poi
  print(geometry.area(2))        # non area(2)

Un nome che inizia con `_` è privato del suo file: gli altri file non possono usarlo."#,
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
            r#"E004 — Numero di argomenti sbagliato

La funzione viene chiamata con più o meno valori di quanti ne prende. Ricorda
che con `|>`, il valore a sinistra è il primo argomento.

Errato:  fn add(a b) = a + b
         add(1)
Giusto:  add(1 2)
Giusto anche:  1 |> add(2)

Un parametro con un valore predefinito può mancare:
  fn add(a b = 10) = a + b
  add(1)                         # 11

`rythme help NOME` mostra come chiamare una funzione predefinita."#,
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
            r#"E005 — Tipo di valore sbagliato

L'operazione non funziona con questo tipo di valore.

Errato:  "3" * 2                  ("3" è un testo)
Giusto:  int("3") * 2             (convertilo prima)
Errato:  "adult: " + true
Giusto:  "adult: {true}"          (inserisci il valore nel testo)

Solo `+` unisce un testo e un numero, in un testo: "age: " + 36 è "age: 36",
e "1" + 1 è "11". Quindi "Totale: " + a + b attacca prima `a`, poi `b`:
per sommarli prima, scrivi "Totale: {a + b}".

Le condizioni devono essere true o false:
Errato:  if len(list) then ... else ...
Giusto:  if len(list) > 0 then ... else ...

Quando i tipi dei valori sono certi, `rythme check` trova questo errore prima
che il programma parta, anche nel codice che non viene eseguito ogni volta, e
nelle chiamate che danno a una funzione quello che non può usare: `area("big")`
quando `area(side)` calcola `side * side`."#,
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
            r#"E006 — Nessun caso corrisponde

Nessuno dei casi di un `match` (o delle definizioni di una funzione, o il
pattern di una definizione come `[a b] = list`) accetta questo valore.

Errato:  fn name(1) = "uno"
         name(2)
Giusto:  fn name(1) = "uno"
         fn name(_) = "un altro numero"

`rythme check` avvisa dei casi dimenticati prima dell'esecuzione (W002).
Quando il tipo del valore è certo, segnala anche, prima dell'esecuzione, un
caso che non può mai corrispondere: `[first ..rest]` per un Text,
`Circle(r)` per un numero."#,
        ),
        (
            r#"E007 — Index out of range

Positions in a list or a text go from 0 to length - 1 (and -1 is the last).

Wrong:   [10 20][2]
Right:   [10 20][1]               # 20
Safe:    get([10 20] 2)         # None, never an error"#,
            r#"E007 — Indice fuori dai limiti

Le posizioni in una lista o in un testo vanno da 0 a lunghezza - 1 (e -1 è l'ultima).

Errato:  [10 20][2]
Giusto:  [10 20][1]               # 20
Sicuro:  get([10 20] 2)         # None, mai un errore"#,
        ),
        (
            r#"E008 — Division by zero

Dividing by zero has no meaning. Check the divisor before, or return a Result.

  fn divide(a b) = if b == 0 then Err("division by zero") else Ok(a / b)"#,
            r#"E008 — Divisione per zero

Dividere per zero non ha senso. Controlla prima il divisore, o restituisci un Result.

  fn divide(a b) = if b == 0 then Err("divisione per zero") else Ok(a / b)"#,
        ),
        (
            r#"E009 — Not a function

Parentheses after a value call it, but only functions can be called.

Wrong:   x = 5
         x(3)
Wrong:   None()                   (None is a value)
Right:   None
To multiply, write it:  2 * (x + 1)"#,
            r#"E009 — Non è una funzione

Le parentesi dopo un valore lo chiamano, ma si possono chiamare solo le funzioni.

Errato:  x = 5
         x(3)
Errato:  None()                   (None è un valore)
Giusto:  None
Per moltiplicare, scrivilo:  2 * (x + 1)"#,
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
            r#"E010 — Campo sconosciuto

Il record (o il costruttore) non ha un campo con questo nome; oppure il
dizionario non ha questa chiave (`dict[key]`).

Errato:  {name: "Ada"}.nmae
Giusto:  {name: "Ada"}.name
Sicuro:  get(record "name")     # un Option, mai un errore
         get(dict key)          # lo stesso per un dizionario

Quando i campi del record sono certi, `rythme check` trova questo errore
prima che il programma parta, e suggerisce il campo più vicino."#,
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
            r#"E011 — Già definito, o cambiato da una funzione

Un nome può ricevere un nuovo valore (`x = x + 1`, `x += 1`), con due limiti:

  - una funzione, un tipo o un file usato tiene il suo nome: nient'altro può
    prenderlo;
  - una funzione non può cambiare un nome definito fuori da essa. Restituisce
    il nuovo valore, e il codice che la chiama lo tiene.

Errato:  score = 0
         fn hit()
           score = score + 1     # `score` è fuori da `hit`
         end
Giusto:  fn hit(score) = score + 1
         score = hit(score)

Un ciclo non è una funzione: `for` e `while` cambiano davvero i nomi del
codice in cui si trovano.
  total = 0
  for x in [1 2 3] do total += x

Una funzione non conserva niente da una chiamata all'altra: un contatore resta
nel codice che la chiama.
  fn next(n) = n + 1
  n = next(0)
  n = next(n)                    # 2

Per una funzione con più casi, scrivi le definizioni una subito dopo
l'altra:
  fn fib(0) = 0
  fn fib(1) = 1
  fn fib(n) = fib(n - 1) + fib(n - 2)

Il nome dato a un file usato (`use geometry`, `use ... as geo`) non può
indicare nient'altro nel file; e due file usati con le virgolette
(`use "a.ry"`) non possono definire lo stesso nome: usali invece con i loro
nomi (`use a`, poi `a.area`)."#,
        ),
        (
            r#"E012 — Number too large (no longer given)

Whole numbers (Int) have no limit any more: they grow as needed, and stay
exact. Earlier versions of Rythme stopped with this error beyond 64 bits.

  2 ** 100        # 1267650600228229401496703205376
  2.0 ** 100      # 1.2676506002282294e30 (a Float is approximate)

Only a whole number of more than 100000 digits stops the program, with
E023: it is usually a calculation that grows without end."#,
            r#"E012 — Numero troppo grande (non più dato)

I numeri interi (Int) non hanno più limiti: crescono quanto serve, e restano
esatti. Le versioni precedenti di Rythme si fermavano con questo errore oltre i 64 bit.

  2 ** 100        # 1267650600228229401496703205376
  2.0 ** 100      # 1.2676506002282294e30 (un Float è approssimato)

Solo un numero intero di più di 100000 cifre ferma il programma, con
E023: di solito è un calcolo che cresce senza fine."#,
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
            r#"E013 — unwrap non ha trovato nessun valore

`unwrap(x)` estrae il valore da Some(...) o Ok(...), e ferma il programma
su None o Err(...). Gestisci invece il caso mancante:

  match get(list 5)
    Some(x) -> x
    None -> 0
  end
o semplicemente:  unwrap_or(get(list 5) 0)"#,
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
            r#"E014 — Troppe chiamate annidate

Una funzione chiama se stessa (o altre) troppe volte senza finire. O non
arriva mai al suo caso base, oppure percorre troppi valori: usa un ciclo, o
fai della chiamata ricorsiva l'ultimissima cosa che la funzione fa (una
chiamata in coda). Nessuno dei due ha limiti.

Limitata:    fn add([]) = 0
             fn add([x ..rest]) = x + add(rest)       # il + avviene dopo
Illimitata:  total = 0
             for x in xs do total += x
Illimitata:  fn add([] acc) = acc
             fn add([x ..rest] acc) = add(rest acc + x)
Semplice:    sum(xs)  o  fold(xs 0 fn(a x) = a + x)"#,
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
            r#"E015 — Asserzione fallita

`assert(condition)` o `assert_eq(actual expected)` ha trovato che qualcosa non
è come atteso. In un test, significa che il test fallisce: il messaggio mostra
i valori da confrontare.

`rythme check` trova prima dell'esecuzione un `assert_eq` che non può mai
passare, perché i suoi due valori sono di tipi che non sono mai uguali:
Errato:  assert_eq(parse_int("3") 3)      # un Result non è mai un Int
Giusto:  assert_eq(parse_int("3") Ok(3))

`check_all(property generator)` segnala E015 anche quando un valore rende
falsa la proprietà: mostra il valore più semplice trovato, e il seme che l'ha
dato (gli stessi valori tornano a ogni esecuzione; `rythme test --seed N` ne
prova altri)."#,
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
            r#"E016 — Uso sbagliato di ?, return, break o continue

`x?` estrae il valore da Some(...) o Ok(...); su None o Err(...), fa
restituire subito quel valore alla funzione corrente. Quindi funziona solo
dentro una funzione, su un Option o un Result.

  fn total(a b)
    x = parse_int(a)?
    y = parse_int(b)?
    Ok(x + y)
  end

Anche `return value` esce da una funzione, quindi si scrive solo dentro una
funzione. Fuori da una funzione, il codice viene eseguito fino all'ultima
riga: metti in un `if` quello che non deve essere eseguito sempre.

`break` e `continue` riguardano il ciclo che li contiene, `for` o `while`. Una
funzione non lo è: la funzione data a `each` o `map` non può uscirne.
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
            r#"E017 — Problema con un file

Un file non si è potuto leggere, o un file dato a `use` non è stato trovato,
o dei file si usano a vicenda in cerchio. I percorsi in `use` sono relativi
alla cartella del file che contiene `use`. I programmi sono file di testo
salvati in UTF-8 (la scelta abituale degli editor).

Anche `input()` si ferma con questo errore quando non c'è più niente da
leggere: l'input da tastiera è stato chiuso (Ctrl-D), o il testo inviato al
programma (`rythme prog.ry < answers.txt`) non ha più righe."#,
        ),
        (
            r#"E018 — Unexpected character

This character has no meaning in Rythme here. Texts use straight double
quotes "...", powers use **, and comments start with #."#,
            r#"E018 — Carattere inatteso

Questo carattere qui non ha significato in Rythme. I testi usano le virgolette
doppie dritte "...", le potenze usano **, e i commenti iniziano con #."#,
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
            r#"E019 — if senza else

Un `if` senza `else` serve a fare qualcosa, o niente:

  if x > 0 then print("positivo")

Quando si usa il suo valore, servono entrambi i casi, così ce n'è sempre uno:

Errato:  segno = if x > 0 then "positivo"
Giusto:  segno = if x > 0 then "positivo" else "negativo"

Anche l'ultima riga di una funzione è il suo valore:

Errato:  fn segno(x)
           if x > 0 then "positivo"
         end
Giusto:  fn segno(x)
           if x > 0 then "positivo" else "negativo"
         end

Su più righe, un `if` si chiude con `end`:

  if x > 0 then
    print("positivo")
  else if x == 0 then
    print("zero")
  else
    print("negativo")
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
            r#"E020 — Manca end

Una funzione scritta su più righe, un `match`, un blocco `do`, o un ciclo o
un `if` il cui corpo è sulle righe seguenti deve finire con `end` su una
riga a sé.

  fn greet(name)
    print("Ciao {name}")
  end

  for x in [1 2 3] do
    print(x)
  end

Su una riga, un ciclo o un `if` è completo senza `end`:
  for x in [1 2 3] do print(x)"#,
        ),
        (
            r#"E021 — Program stopped by fail

The program called `fail(message)`, which stops everything. For errors that
the caller could handle, return Err(message) instead."#,
            r#"E021 — Programma fermato da fail

Il programma ha chiamato `fail(message)`, che ferma tutto. Per gli errori che
chi chiama potrebbe gestire, restituisci invece Err(message)."#,
        ),
        (
            r#"E022 — Impossible conversion

The text does not contain a number. When the text comes from a user or a
file, use the safe versions, which give a Result:

  match parse_int(input("Age? "))
    Ok(age) -> print("Next year: {age + 1}")
    Err(e) -> print(e)
  end"#,
            r#"E022 — Conversione impossibile

Il testo non contiene un numero. Quando il testo viene da un utente o da un
file, usa le versioni sicure, che danno un Result:

  match parse_int(input("Età? "))
    Ok(age) -> print("L'anno prossimo: {age + 1}")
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
it has finished."#, r#"E023 — Valore non valido

La funzione ha ricevuto un valore del tipo giusto, ma fuori da quello che
accetta: un conteggio negativo, il minimo di una lista vuota, la radice
quadrata di un numero negativo, una data che non esiste (30 febbraio), un
intervallo, una lista o un testo troppo grandi, un numero intero di più di
100000 cifre... Il messaggio spiega il limite.

Vale anche per i task: un task annullato non ha risultato, un canale chiuso non
riceve nulla, e un'attesa che nulla può finire è un errore, non un programma che
non risponde mai. Il task che invia in un canale chiama `close(canale)` quando
ha finito."#,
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
            r#"E024 — Un valore va perso

Una riga calcola un valore, ma niente lo usa: solo l'ultima riga di un blocco
dà il suo valore, quindi il risultato va semplicemente perso.

Errato:  total = price
         - discount              # una nuova riga: è un'istruzione separata
Giusto:  total = price -
           discount              # finisci la riga con l'operatore per continuare
Errato:  x + 1                   # non cambia x
Giusto:  x = x + 1               # o x += 1
Per mostrare un valore, stampalo:  print(x + 1)"#,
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
            r#"E025 — Problema di progetto o di pacchetto

Il `rythme.toml` del progetto (o il `rythme.lock` scritto da
`rythme install`) non si può leggere, una dipendenza non è installata,
`rythme install` non riesce a scaricarne una, oppure l'indice dei pacchetti
(`rythme search`, `add`, `publish`) non si può leggere o non ha quello che è
stato chiesto. Per ora non c'è un registro pubblico: una dipendenza con
`version` ha bisogno di un registro o di un indice che scegli tu. Un
`rythme.toml` è fatto così:

  name = "hello"                 # un nome Rythme in minuscolo
  version = "0.1.0"              # tre numeri
  entry = "src/main.ry"          # il programma (questo per impostazione predefinita)

  [dependencies]
  mathlib = { git = "https://github.com/someone/mathlib", tag = "v1.0.0" }
  tools = { path = "../tools" }
  geometry = { version = "^1.2.0" }   # da un registro

Ogni valore è un testo, tra virgolette. Una dipendenza da git richiede una
versione fissa, un `tag` o un `commit`, e il programma `git`
(https://git-scm.com). Dopo una modifica di `[dependencies]`, esegui
`rythme install` nella cartella del progetto. Altro: `rythme help projects`
e `rythme help packages`."#,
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
            r#"E026 — Regex non valida

Una regex (un'espressione regolare, data a `matches`, `find_all`, `split_by`,
`replace_all`...) viola una delle sue regole, oppure la sostituzione di
`replace_all` usa un gruppo che non esiste. Il messaggio mostra dove.

Errato:  find_all(text "([0-9]+")       # la `(` non viene mai chiusa
Giusto:  find_all(text "([0-9]+)")
Errato:  split_by(text "*")             # `*` non ripete niente
Giusto:  split_by(text "[*]")           # il segno * stesso, tra parentesi quadre
Errato:  replace_all(date "(\\d+)-(\\d+)" "$3")    # solo 2 gruppi
Giusto:  replace_all(date "(\\d+)-(\\d+)" "$2/$1")

In un testo Rythme, la barra rovesciata si scrive due volte ("\\d") e le
graffe si scrivono \{ e \} ("[0-9]\{4\}"). `rythme help regex` mostra tutto
quello che una regex può dire. Quando la regex è scritta nel codice,
`rythme check` trova l'errore prima dell'esecuzione."#,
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
            r#"W001 — Nome non usato

Un nome è definito ma non viene mai usato. Spesso è un errore di battitura o
un passo dimenticato. Se è voluto, fai iniziare il nome con `_`: `_unused = ...`.

Una funzione non può cambiare un nome definito fuori: restituisce il nuovo
valore.

Errato:  fn add_one(n)
           n = n + 1             # va perso quando la funzione finisce
         end
Giusto:  fn add_one(n) = n + 1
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
            r#"W002 — Caso dimenticato

Un `match` (o una funzione con più definizioni) non gestisce ogni valore
possibile. Il messaggio elenca cosa manca. Se arriva quel valore, il programma
si fermerà con E006.

  type Light = Red | Orange | Green
  fn next(Red) = Green
  fn next(Green) = Orange
  # W002: `next` non gestisce `Orange`. Aggiungi la definizione mancante:
  fn next(Orange) = Red"#,
        ),
        (
            r#"W003 — Built-in function hidden

You defined a name that already belongs to a built-in function. In your file,
the name now means your definition. Choose another name to keep both."#,
            r#"W003 — Funzione predefinita nascosta

Hai definito un nome che appartiene già a una funzione predefinita. Nel tuo
file, il nome ora indica la tua definizione. Scegli un altro nome per tenerli
entrambi."#,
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
            r#"W004 — Caso mai raggiunto

I casi vengono provati in ordine, e un valore va al primo che corrisponde. Un
caso (o una definizione di una funzione) non può mai essere usato quando:
  - un caso prima di esso accetta tutto (`_`, o un semplice nome): mettilo
    per ultimo;
  - un caso prima di esso gestisce già gli stessi valori: `1 -> ...` due volte;
  - il valore non può mai avere questa forma: un Text non corrisponde mai a un
    pattern di lista come `[first ..rest]`, un numero non corrisponde mai a
    `Some(x)`;
  - un intervallo è vuoto: `9..1` non contiene numeri, scrivi `1..9`.

  match name                     # `name` è un Text
    [first ..] -> first         # W004: un Text non è una lista
    _ -> "?"
  end
Per guardare i caratteri di un testo, usa `chars(name)`."#,
        ),
        (
            r#"W005 — Unknown function after a dot

`value.name(args)` calls the function `name(value args)`, or the field `name`
of a record. No function has this name, and no record of the file has such a
field: it is probably a typo.

Wrong:   fn size(xs) = xs.lenght()
Right:   fn size(xs) = xs.len()"#,
            r#"W005 — Funzione sconosciuta dopo un punto

`value.name(args)` chiama la funzione `name(value args)`, o il campo `name` di
un record. Nessuna funzione ha questo nome, e nessun record del file ha un tale
campo: probabilmente è un errore di battitura.

Errato:  fn size(xs) = xs.lenght()
Giusto:  fn size(xs) = xs.len()"#,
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
            r#"W006 — Confronto sempre falso

Valori di tipi diversi non sono mai uguali: Rythme non li converte mai di
nascosto. Quando `x` è un numero, `x == "1"` è sempre falso e `x != "1"` sempre
vero. Spesso è una conversione dimenticata, o un valore dentro un Option
confrontato come se fosse fuori.

Errato:  if age == "3" then ...              (un numero e un testo)
Giusto:  if age == 3 then ...
Errato:  get(scores "ada") == 19            (un Option e un numero)
Giusto:  get(scores "ada") == Some(19)
Giusto:  unwrap_or(get(scores "ada") 0) == 19"#,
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
            r#"W007 — Test che non può mai fallire

Un test fallisce solo quando si ferma con un errore, o quando finisce con
`false`, `None` o `Err(...)`. Un test che si limita a calcolare o stampare un
valore con funzioni che non si fermano mai, e non lo confronta mai con quello
atteso, non può mai fallire: non controlla niente.

Errato:  test "lunghezza" = len([1 2])
Errato:  test "lunghezza" = print(len([1 2]))
Giusto:  test "lunghezza" = assert_eq(len([1 2]) 2)
Giusto:  test "lunghezza" = len([1 2]) == 2"#,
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
            r#"W008 — Risultato perso

In Rythme i valori non cambiano mai: `push(list 4)` non aggiunge 4 a `list`,
dà una nuova lista. Una riga che si limita a chiamare una tale funzione, e non
fa niente con quello che dà, non fa proprio niente.

Errato:  push(numbers 4)               # `numbers` non cambia
Giusto:  numbers = push(numbers 4)     # il nome riceve la nuova lista
Errato:  name.upper()
Giusto:  print(name.upper())

Anche un errore può andare perso: `write_file` dà `Err(messaggio)` quando
fallisce, e non ferma il programma. Lo stesso vale per l'errore di un task
(`async fn`) che nessuno aspetta.

Errato:  write_file("a.txt" "hi")            # niente dice che è fallito
Giusto:  unwrap(write_file("a.txt" "hi"))    # si ferma, e dice perché
Apposta:      _ = write_file("a.txt" "hi")"#,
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
            r#"W013 — Una riga fuori dall'`else`

Su più righe, `end` chiude un `if`. Senza `end`, ogni ramo contiene una sola
espressione: una seconda riga sotto l'`else` non ne fa parte, e viene eseguita
in ogni caso, anche quando la condizione è vera.

Errato:  if age >= 18 then
           print("maggiorenne")
         else
           print("minorenne")
           print("ingresso vietato")   # W013: mostrato anche ai maggiorenni
Giusto:  if age >= 18 then
           print("maggiorenne")
         else
           print("minorenne")
           print("ingresso vietato")
         end

Se la riga viene davvero dopo l'`if`, allineala con l'`if`."#,
        ),
        (
            r#"W009 — A function shown instead of its value

A function shown in a text or printed appears as `<fn name>`. To show what
it gives, call it, with parentheses, even when it takes no argument.

  fn greeting() = "hello"
Wrong:   print("{greeting}")          # shows <fn greeting>
Right:   print("{greeting()}")        # shows hello"#,
            r#"W009 — Una funzione mostrata invece del suo valore

Una funzione mostrata in un testo o stampata appare come `<fn name>`. Per
mostrare quello che dà, chiamala, con le parentesi, anche quando non prende
argomenti.

  fn greeting() = "ciao"
Errato:  print("{greeting}")          # mostra <fn greeting>
Giusto:  print("{greeting()}")        # mostra ciao"#,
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
            r#"W010 — Intervalli che si sovrappongono

Un pattern di intervallo `a..b` corrisponde ai numeri da `a` a `b`, entrambi
inclusi. Quando due intervalli di un `match` (o delle definizioni di una
funzione) hanno numeri in comune, questi numeri vanno sempre al primo: il
secondo non li vede mai. Spesso è un estremo scritto due volte.

Errato:  match age
           0..18 -> "giovane"
           18..65 -> "adulto"        # W010: 18 va a "giovane"
           _ -> "anziano"
         end
Giusto:  0..17 -> "giovane"
         18..64 -> "adulto"
Per i numeri decimali, che cadono tra 17 e 18, confronta invece:
  a if a < 18 -> "giovane""#,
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
            r#"W011 — Indice o sottrazione invece di una chiamata

Una chiamata ha sempre le parentesi. Quando il file dà un valore a `show` da
qualche parte (con `=`, come parametro di una funzione, o in un pattern),
`show [1]` è un indice e `show -1` una sottrazione, ovunque nel file, anche
dove `show` è una funzione. Il valore può essere dato lontano, a un parametro
di un'altra funzione.

Errato:  fn show(xs) = print(xs)
         fn twice(show) = show * 2
         fn one() = show [1]         # W011: un indice della funzione
Giusto:  fn one() = show([1])
Oppure dai al parametro un altro nome: fn twice(n) = n * 2"#,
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
            r#"W012 — Uno spazio tra valori

In una lista, un record o gli argomenti di una chiamata, uno spazio separa i
valori, con o senza virgole: uno spazio prima di `-x`, `[` o `(` inizia un
nuovo valore. `[1 -2]` sono due numeri, `[[1] [2]]` due liste, `[f (x)]` una
funzione e un valore. Senza lo spazio, o con spazi da entrambi i lati di `-`,
è un solo valore: `x - 1`, `x-1`, `xs[0]`, `f(x)`.

Altrove c'è un solo valore: `y = x -1` sottrae, `xs [0]` è un indice e
`f (x)` una chiamata, ma sembrano due valori. `rythme fix` li scrive
`x - 1`, `xs[0]` e `f(x)`.

In una lista o una chiamata, l'avviso indica una funzione seguita da un
valore tra parentesi, di sicuro una chiamata scritta con uno spazio, e uno
spazio che separa due valori dove gli altri sono separati da virgole: prima
di Rythme 2.2, `[x -1, 2]` sottraeva.

Sbagliato: y = x -1                  # W012: sottrae, sembrano due valori
         print([f (2)])              # W012: f non viene chiamata
         total = sum([a -b, c])      # W012: tre valori
Giusto:  y = x - 1
         print([f(2)])
         total = sum([a - b, c])"#,
        ),
        ("Defines a function: `fn name(x) = expression`, or with its body on the following lines, finished by `end`. Without a name, `fn(x) = x * 2` is an anonymous function.", "Definisce una funzione: `fn name(x) = expression`, o con il corpo sulle righe seguenti, chiuso da `end`. Senza nome, `fn(x) = x * 2` è una funzione anonima."),
        ("Before `fn`, at the top level of a file: `async fn name(x) = ...` defines a function whose call starts it at once and gives a Task; `await task` gives its result. Tasks run at the same time, on other cores: start several, then await them. `async` is a keyword only before `fn`; elsewhere it is a name like any other.", "Davanti a `fn`, al livello principale di un file: `async fn name(x) = ...` definisce una funzione la cui chiamata la avvia subito e dà un Task; `await task` ne dà il risultato. I task girano nello stesso momento, su altri core: avviane diversi, poi attendili. `async` è una parola chiave solo davanti a `fn`; altrove è un nome come un altro."),
        ("Before a value: `await task` waits for a task (the call of an `async fn`) and gives its result, like `await(task)`. An error in the task stops the program at the `await`. `await_all(tasks)` waits for a list of tasks. `await_for(task seconds)` waits no longer than that time. A channel (`channel()`, `send`, `close`) gives values while the task runs.", "Davanti a un valore: `await task` attende un task (la chiamata di una `async fn`) e ne dà il risultato, come `await(task)`. Un errore nel task ferma il programma all'`await`. `await_all(tasks)` attende una lista di task. `await_for(task secondi)` attende solo quel tempo. Un canale (`channel()`, `send`, `close`) dà valori mentre il task è in corso."),
        ("Chooses between two values, `if condition then value else other`, or does something only when a condition is true, without `else`. On several lines, it is closed by `end`.", "Sceglie tra due valori, `if condition then value else other`, o fa qualcosa solo quando una condizione è vera, senza `else`. Su più righe, si chiude con `end`."),
        ("Separates the condition of an `if` from the value it gives when the condition is true.", "Separa la condizione di un `if` dal valore che dà quando la condizione è vera."),
        ("Gives the value of an `if` when the condition is false; `else if` chains several conditions. An `if` that only does something (`if ready then print(x)`) needs no `else`.", "Dà il valore di un `if` quando la condizione è falsa; `else if` concatena più condizioni. Un `if` che fa soltanto qualcosa (`if ready then print(x)`) non ha bisogno di `else`."),
        (
            "Removed in Rythme 3.0: write the opposite with `not`, `if not condition then a else b`. `rythme fix` rewrites it.",
            "Rimosso in Rythme 3.0: scrivi il contrario con `not`, `if not condition then a else b`. `rythme fix` lo riscrive.",
        ),
        ("Chooses according to the shape of a value: one case per line, `pattern -> result`, finished by `end`. Cases are tried in order, and `rythme check` warns about forgotten cases.", "Sceglie secondo la forma di un valore: un caso per riga, `pattern -> result`, chiuso da `end`. I casi vengono provati in ordine, e `rythme check` avvisa dei casi dimenticati."),
        ("Closes a block: a function written on several lines, a `match`, a `for` or a `while`, an `if` on several lines, a `do` or a `test`.", "Chiude un blocco: una funzione scritta su più righe, un `match`, un `for` o un `while`, un `if` su più righe, un `do` o un `test`."),
        ("Goes through a list, one element at a time: `for x in list do ... end` runs the body for each element, and gives `()`. The body may give new values to the names of the code around the loop (`total += x`). When the body follows `do` on the same line, the loop is complete without `end`: `for x in list do print(x)`. The name may be a pattern (`for [i x] in enumerate(xs)`); a dict gives two names, its key and its value; a set works too. The next turn always gives the name its next element, even if the body changed it: to skip some, use a `while`. A change of this name does not change the list: for that, write `for [i x] in enumerate(xs) do xs[i].hp -= 1`.", "Scorre una lista, un elemento alla volta: `for x in lista do ... end` esegue il corpo per ogni elemento, e dà `()`. Il corpo può dare nuovi valori ai nomi del codice intorno al ciclo (`total += x`). Quando il corpo segue `do` sulla stessa riga, il ciclo è completo senza `end`: `for x in lista do print(x)`. Il nome può essere un pattern (`for [i x] in enumerate(xs)`); un dizionario dà due nomi, la chiave e il valore; anche un insieme va bene. Il giro successivo dà sempre al nome il suo prossimo elemento, anche se il corpo l'ha cambiato: per saltarne alcuni, usa un `while`. Cambiare questo nome non cambia la lista: per farlo, scrivi `for [i x] in enumerate(xs) do xs[i].hp -= 1`."),
        ("Repeats its body while a condition is true: `while condition do ... end`. The body gives a new value to a name the condition reads, or the loop never ends. When the body follows `do` on the same line, the loop is complete without `end`. It gives `()`.", "Ripete il suo corpo finché una condizione è vera: `while condizione do ... end`. Il corpo dà un nuovo valore a un nome che la condizione legge, altrimenti il ciclo non finisce mai. Quando il corpo segue `do` sulla stessa riga, il ciclo è completo senza `end`. Dà `()`."),
        ("Leaves the function at once, with a value: `return value` (`return` alone gives `()`). The last line of a function already gives its value: `return` is for leaving earlier, from an `if` or a loop. In a `fn(x) ... end` given to `each`, it leaves only that `fn`: to leave the whole function, use a `for` loop.", "Esce subito dalla funzione, con un valore: `return valore` (`return` da solo dà `()`). L'ultima riga di una funzione dà già il suo valore: `return` serve per uscire prima, da un `if` o da un ciclo. In una `fn(x) ... end` data a `each`, esce solo da quella `fn`: per uscire dall'intera funzione, usa un ciclo `for`."),
        ("In a `for` loop, separates the names from what the loop goes through: `for x in list do ... end`. Elsewhere, `in` is a name like any other: to know if a list, a text or a dict contains a value, write `contains(xs x)`.", "In un ciclo `for`, separa i nomi da ciò che il ciclo scorre: `for x in lista do ... end`. Altrove, `in` è un nome come un altro: per sapere se una lista, un testo o un dizionario contiene un valore, scrivi `contains(xs x)`."),
        (
            "Groups several steps inside an expression, up to `end`. The last line gives the value. It also opens the body of a `for` loop.",
            "Raggruppa più passi dentro un'espressione, fino a `end`. L'ultima riga dà il valore. Apre anche il corpo di un ciclo `for`.",
        ),
        ("Defines your own type and its variants. Each variant is a constructor, with or without fields.", "Definisce un tuo tipo e le sue varianti. Ogni variante è un costruttore, con o senza campi."),
        ("Defines a test, next to the code. `rythme test file.ry` runs the tests of the file.", "Definisce un test, accanto al codice. `rythme test file.ry` esegue i test del file."),
        ("Uses another file through its name: `use geometry`, then `geometry.area(2)`. The path is relative to the folder of the file that contains `use`.", "Usa un altro file tramite il suo nome: `use geometry`, poi `geometry.area(2)`. Il percorso è relativo alla cartella del file che contiene `use`."),
        ("True when both conditions are true. The second one is computed only if the first one is true.", "Vero quando entrambe le condizioni sono vere. La seconda viene calcolata solo se la prima è vera."),
        ("True when at least one of the conditions is true. The second one is computed only if the first one is false.", "Vero quando almeno una delle condizioni è vera. La seconda viene calcolata solo se la prima è falsa."),
        ("Inverts a condition: `not true` is `false`.", "Inverte una condizione: `not true` è `false`."),
        ("One of the two values of the type Bool.", "Uno dei due valori del tipo Bool."),
        ("Shows values on the screen, separated by spaces, then always goes to the next line. To write a line piece by piece, build it in a text first, then print it.", "Mostra dei valori sullo schermo, separati da spazi, poi va sempre a capo. Per scrivere una riga un pezzo alla volta, costruiscila prima in un testo, poi mostrala."),
        ("Shows a value with its position in the code (on the error output) and returns it unchanged. Handy in the middle of a pipeline.", "Mostra un valore con la sua posizione nel codice (sull'output degli errori) e lo restituisce invariato. Comodo in mezzo a una pipeline."),
        ("Converts any value to text. With a number of decimals, writes a number with exactly that many digits after the point.", "Converte qualsiasi valore in testo. Con un numero di decimali, scrive un numero con esattamente quel numero di cifre dopo il punto."),
        ("Shows the prompt, then reads a line typed on the keyboard and returns it as text. For a number, convert it: `age = int(input(\"Your age? \"))`.", "Mostra il messaggio, poi legge una riga scritta sulla tastiera e la restituisce come testo. Per un numero, convertila: `anni = int(input(\"Quanti anni hai? \"))`."),
        ("Reads all the lines of the standard input, until its end: `Ok(list of texts)`, or `Err(message)` if it cannot be read. For `rythme count.ry < names.txt`, or text typed until Ctrl-D (Ctrl-Z then Enter on Windows).", "Legge tutte le righe dell'input standard, fino alla fine: `Ok(lista di testi)`, o `Err(messaggio)` se non si può leggere. Per `rythme count.ry < names.txt`, o per testo scritto fino a Ctrl-D (Ctrl-Z poi Invio su Windows)."),
        ("Returns the name of the type of a value: \"Int\", \"Float\", \"Text\", \"Bool\", \"List\", \"Record\", \"Function\", \"Unit\" (for `()`), \"Symbol\" (for `:ok`), \"Option\", \"Result\", or the name of your own type.", "Restituisce il nome del tipo di un valore: \"Int\", \"Float\", \"Text\", \"Bool\", \"List\", \"Record\", \"Function\", \"Unit\" (per `()`), \"Symbol\" (per `:ok`), \"Option\", \"Result\", o il nome di un tuo tipo."),
        ("Shows help: about a function (`help(map)`), a topic (`help(\"lists\")`), or what you can do with a value (`help([1 2])`).", "Mostra l'aiuto: su una funzione (`help(map)`), un argomento (`help(\"lists\")`), o su cosa puoi fare con un valore (`help([1 2])`)."),
        ("Stops with an error if the condition is false. Mostly used in tests.", "Si ferma con un errore se la condizione è falsa. Usato soprattutto nei test."),
        ("Stops with an error showing both values if they are different. Mostly used in tests.", "Si ferma con un errore che mostra entrambi i valori se sono diversi. Usato soprattutto nei test."),
        ("Stops the program with an error message. Prefer returning `Err(...)` for errors that can be handled.", "Ferma il programma con un messaggio di errore. Per gli errori che si possono gestire, meglio restituire `Err(...)`."),
        ("Returns the list of the words given after the file name on the command line.", "Restituisce la lista delle parole date dopo il nome del file sulla riga di comando."),
        ("Reads the options of the command line (the words of `args()`, or the list given) into a record, in a Result: `--name=value` gives the text `value`, `--name` and `-n` give `true`, a `-` in a name becomes `_`, and the other words are in the field `args` (all of them after `--`). An option given twice, or a word like `-abc`, gives `Err(message)`. Use `get(opts \"name\")` or `contains(opts \"name\")` for an option that may be missing.", "Legge le opzioni della riga di comando (le parole di `args()`, o la lista data) in un record, in un Result: `--name=value` dà il testo `value`, `--name` e `-n` danno `true`, un `-` in un nome diventa `_`, e le altre parole sono nel campo `args` (tutte quelle dopo `--`). Un'opzione data due volte, o una parola come `-abc`, dà `Err(messaggio)`. Usa `get(opts \"name\")` o `contains(opts \"name\")` per un'opzione che può mancare."),
        ("The value of an environment variable of the system, as an Option: `Some(text)`, or `None` if it is not set.", "Il valore di una variabile d'ambiente del sistema, come Option: `Some(text)`, o `None` se non è impostata."),
        ("Stops the program immediately. The code (0 by default) tells the system if everything went well (0) or not; Rythme itself exits with 1 after an error in the program (see `rythme help system`).", "Ferma subito il programma. Il codice (0 per impostazione predefinita) dice al sistema se è andato tutto bene (0) o no; Rythme stesso esce con 1 dopo un errore nel programma (vedi `rythme help system`)."),
        ("Returns the current time in seconds (a Float), counted from 1 January 1970. Subtract two times to measure a duration.", "Restituisce l'ora corrente in secondi (un Float), contati dal 1° gennaio 1970. Sottrai due tempi per misurare una durata."),
        ("random() gives a decimal number between 0 and 1; random(a b) a whole number from a to b (included); random(list) a random element.", "random() dà un numero decimale tra 0 e 1; random(a b) un numero intero da a a b (inclusi); random(list) un elemento a caso."),
        ("Absolute value: the number without its sign.", "Valore assoluto: il numero senza il suo segno."),
        ("The smallest of the values, or of the elements of a list.", "Il più piccolo dei valori, o degli elementi di una lista."),
        ("The largest of the values, or of the elements of a list.", "Il più grande dei valori, o degli elementi di una lista."),
        ("Square root.", "Radice quadrata."),
        ("x to the power n (same as `x ** n`).", "x elevato alla n (uguale a `x ** n`)."),
        ("Rounds down to a whole number.", "Arrotonda per difetto a un numero intero."),
        ("Rounds up to a whole number.", "Arrotonda per eccesso a un numero intero."),
        ("Rounds to the nearest whole number, or to the given number of decimal digits. To always show 2 decimals, as in a price: `text(x 2)`.", "Arrotonda al numero intero più vicino, o al numero di decimali dato. Per mostrare sempre 2 decimali, come in un prezzo: `text(x 2)`."),
        ("Converts to a whole number (Int): decimals are cut, texts are read. To keep the decimals, as in a price: `float`.", "Converte in un numero intero (Int): i decimali vengono tagliati, i testi letti. Per tenere i decimali, come in un prezzo: `float`."),
        ("Converts to a decimal number (Float).", "Converte in un numero decimale (Float)."),
        ("Sine (x in radians).", "Seno (x in radianti)."),
        ("Cosine (x in radians).", "Coseno (x in radianti)."),
        ("Tangent (x in radians).", "Tangente (x in radianti)."),
        ("Arc sine: the angle (in radians) whose sine is x, for x from -1 to 1.", "Arcoseno: l'angolo (in radianti) il cui seno è x, per x da -1 a 1."),
        ("Arc cosine: the angle (in radians) whose cosine is x, for x from -1 to 1.", "Arcocoseno: l'angolo (in radianti) il cui coseno è x, per x da -1 a 1."),
        ("Arc tangent: the angle (in radians) whose tangent is y. With two numbers, the angle of the point (x, y), from -pi to pi.", "Arcotangente: l'angolo (in radianti) la cui tangente è y. Con due numeri, l'angolo del punto (x, y), da -pi a pi."),
        ("Logarithm: natural (base e) by default, or in the given base.", "Logaritmo: naturale (base e) per impostazione predefinita, o nella base data."),
        ("e to the power x.", "e elevato alla x."),
        ("Is the whole number even?", "Il numero intero è pari?"),
        ("Is the whole number odd?", "Il numero intero è dispari?"),
        ("Greatest common divisor of two whole numbers: the largest number that divides both.", "Massimo comune divisore di due numeri interi: il numero più grande che li divide entrambi."),
        ("Least common multiple of two whole numbers: the smallest number divisible by both.", "Minimo comune multiplo di due numeri interi: il numero più piccolo divisibile per entrambi."),
        ("Length of a text (in characters), a list, a record, a dict or a set.", "Lunghezza di un testo (in caratteri), di una lista, di un record, di un dizionario o di un insieme."),
        ("The text in uppercase.", "Il testo in maiuscolo."),
        ("The text in lowercase.", "Il testo in minuscolo."),
        ("The text with its first character in uppercase (the rest is unchanged).", "Il testo con il primo carattere in maiuscolo (il resto non cambia)."),
        ("The text without spaces and line breaks at the start and the end.", "Il testo senza spazi e a capo all'inizio e alla fine."),
        ("Adds `fill` (a space by default) before the text until it is `width` characters long: numbers line up in columns. A value that is not a text is first shown as `print` shows it.", "Aggiunge `fill` (uno spazio per impostazione predefinita) prima del testo finché è lungo `width` caratteri: i numeri si allineano in colonne. Un valore che non è un testo viene prima mostrato come lo mostra `print`."),
        ("Adds `fill` (a space by default) after the text until it is `width` characters long.", "Aggiunge `fill` (uno spazio per impostazione predefinita) dopo il testo finché è lungo `width` caratteri."),
        ("Cuts a text into a list of texts. Without separator, cuts at spaces.", "Taglia un testo in una lista di testi. Senza separatore, taglia agli spazi."),
        ("Glues the elements of a list into one text, with the separator between them.", "Incolla gli elementi di una lista in un solo testo, con il separatore tra di loro."),
        ("Does the text contain this piece of text? Does the list (or the set) contain this element? Does the record have this field, or the dict this key?", "Il testo contiene questo pezzo di testo? La lista (o l'insieme) contiene questo elemento? Il record ha questo campo, o il dizionario questa chiave?"),
        ("Does the text start with this piece of text?", "Il testo inizia con questo pezzo di testo?"),
        ("Does the text end with this piece of text?", "Il testo finisce con questo pezzo di testo?"),
        ("Replaces every occurrence of `old` by `new`.", "Sostituisce ogni occorrenza di `old` con `new`."),
        ("The list of the characters of a text.", "La lista dei caratteri di un testo."),
        ("The list of the lines of a text.", "La lista delle righe di un testo."),
        ("The number of a character (its Unicode code point).", "Il numero di un carattere (il suo code point Unicode)."),
        ("The character with this number (Unicode code point): the opposite of `char_code`.", "Il carattere con questo numero (code point Unicode): il contrario di `char_code`."),
        ("Is the text made only of digits from 0 to 9 (and not empty)?", "Il testo è fatto solo di cifre da 0 a 9 (e non è vuoto)?"),
        ("Is the text made only of letters, accented ones included (and not empty)?", "Il testo è fatto solo di lettere, accentate comprese (e non è vuoto)?"),
        ("Is the text made only of spaces, tabs and line breaks (and not empty)?", "Il testo è fatto solo di spazi, tabulazioni e a capo (e non è vuoto)?"),
        ("A text or a list repeated n times.", "Un testo o una lista ripetuti n volte."),
        ("Reads a whole number from a text: `Ok(number)`, or `Err(message)` if the text is not a number.", "Legge un numero intero da un testo: `Ok(numero)`, o `Err(messaggio)` se il testo non è un numero."),
        ("Reads a decimal number from a text: `Ok(number)` or `Err(message)`.", "Legge un numero decimale da un testo: `Ok(numero)` o `Err(messaggio)`."),
        ("Reads a JSON text: `Ok(value)`, or `Err(message)` if the text is not valid JSON. Objects become records, arrays lists, and null `None`: a field that is null gives `Some(None)` with `get` and `dig` (what to do with it: `rythme help json`).", "Legge un testo JSON: `Ok(valore)`, o `Err(messaggio)` se il testo non è JSON valido. Gli oggetti diventano record, gli array liste, e null `None`: un campo che è null dà `Some(None)` con `get` e `dig` (che cosa farne: `rythme help json`)."),
        ("Writes a value as JSON text: records become objects, lists arrays, and `None` null. With `indent`, one element per line, shifted by that many spaces.", "Scrive un valore come testo JSON: i record diventano oggetti, le liste array, e `None` null. Con `indent`, un elemento per riga, spostato di quel numero di spazi."),
        ("The text without spaces and line breaks at the start.", "Il testo senza spazi e a capo all'inizio."),
        ("The text without spaces and line breaks at the end.", "Il testo senza spazi e a capo alla fine."),
        ("The list of the words of a text: letters and digits, accents included, with `'` or `-` inside a word. Punctuation and spaces separate them.", "La lista delle parole di un testo: lettere e cifre, accenti compresi, con `'` o `-` dentro una parola. La punteggiatura e gli spazi le separano."),
        ("Are the two texts the same when uppercase and lowercase letters count as equal?", "I due testi sono uguali quando lettere maiuscole e minuscole contano come uguali?"),
        ("Writes a number for people: thousands separated, with exactly `decimals` decimals if given, in the style of a language: \"en\" (1,234.5, by default), \"fr\" (1 234,5), \"de\", \"es\", \"it\", \"nl\" or \"pt\" (1.234,5). To line it up in a column, use `pad_left`.", "Scrive un numero per le persone: migliaia separate, con esattamente `decimals` decimali se dato, nello stile di una lingua: \"en\" (1,234.5, per impostazione predefinita), \"fr\" (1 234,5), \"de\", \"es\", \"it\", \"nl\" o \"pt\" (1.234,5). Per allinearlo in una colonna, usa `pad_left`."),
        ("Does the whole text match the regex (a regular expression: see `rythme help regex`)? To look for the regex anywhere in the text, use `find_first`.", "Tutto il testo corrisponde alla regex (un'espressione regolare: vedi `rythme help regex`)? Per cercare la regex in qualsiasi punto del testo, usa `find_first`."),
        ("The first piece of the text that matches the regex, as an Option: `Some(piece)`, or `None` if there is none.", "Il primo pezzo del testo che corrisponde alla regex, come Option: `Some(pezzo)`, o `None` se non ce n'è."),
        ("Every piece of the text that matches the regex, from left to right.", "Ogni pezzo del testo che corrisponde alla regex, da sinistra a destra."),
        ("The first match of the regex, as an Option of a list: the whole piece, then the text of each group `(...)`, in order (\"\" for a group that matched nothing).", "La prima corrispondenza della regex, come Option di una lista: il pezzo intero, poi il testo di ogni gruppo `(...)`, in ordine (\"\" per un gruppo che non ha trovato niente)."),
        ("Like `captures`, for every match: a list of lists.", "Come `captures`, per ogni corrispondenza: una lista di liste."),
        ("The first match of a regex with named groups `(?<name>...)`, as an Option of a record: one field for each name.", "La prima corrispondenza di una regex con gruppi con nome `(?<name>...)`, come Option di un record: un campo per ogni nome."),
        ("Cuts a text at every piece that matches the regex.", "Taglia un testo a ogni pezzo che corrisponde alla regex."),
        ("Replaces every piece that matches the regex. `new` is a text, where `$1` stands for the text of group 1 (`$<name>` for a named group, `$0` for the whole piece, `$$` for a `$`), or a function that receives each piece and gives its replacement.", "Sostituisce ogni pezzo che corrisponde alla regex. `new` è un testo, dove `$1` sta per il testo del gruppo 1 (`$<name>` per un gruppo con nome, `$0` per il pezzo intero, `$$` per un `$`), oppure una funzione che riceve ogni pezzo e dà la sua sostituzione."),
        ("Applies the function f to each element and returns the list of the results. Also works on Option and Result, and on a set (giving the set of the results).", "Applica la funzione f a ogni elemento e restituisce la lista dei risultati. Funziona anche su Option e Result, e su un insieme (dando l'insieme dei risultati)."),
        ("Keeps only the elements for which f returns true. Also works on a set, and on a dict, where f receives each key and its value.", "Tiene solo gli elementi per cui f restituisce true. Funziona anche su un insieme, e su un dizionario, dove f riceve ogni chiave e il suo valore."),
        ("Combines all the elements into one value: starts with `start`, then computes f(result element) for each element.", "Combina tutti gli elementi in un solo valore: parte da `start`, poi calcola f(risultato elemento) per ogni elemento."),
        ("Like fold, but gives the list of every intermediate result: running totals, for example.", "Come fold, ma dà la lista di ogni risultato intermedio: i totali progressivi, per esempio."),
        ("Calls f on each element, for its effect (like printing). Returns (). Also works on a set, and on a dict, where f receives each key and its value.", "Chiama f su ogni elemento, per il suo effetto (come stampare). Restituisce (). Funziona anche su un insieme, e su un dizionario, dove f riceve ogni chiave e il suo valore."),
        ("The sum of the numbers of a list; with f, the sum of f(x) for each element.", "La somma dei numeri di una lista; con f, la somma di f(x) per ogni elemento."),
        ("The product of the numbers of a list.", "Il prodotto dei numeri di una lista."),
        ("The first element of a list (or character of a text), as an Option: `Some(x)`, or `None` if there is none. With n, the first n elements (like `take`).", "Il primo elemento di una lista (o carattere di un testo), come Option: `Some(x)`, o `None` se non c'è. Con n, i primi n elementi (come `take`)."),
        ("The last element of a list (or character of a text), as an Option. With n, the last n elements.", "L'ultimo elemento di una lista (o carattere di un testo), come Option. Con n, gli ultimi n elementi."),
        ("The element at a position of a list or text, the field of a record, or the value of a key of a dict, as an Option (never an error). Negative positions count from the end.", "L'elemento in una posizione di una lista o di un testo, il campo di un record, o il valore di una chiave di un dizionario, come Option (mai un errore). Le posizioni negative contano dalla fine."),
        ("A new list with x added at the end; or a new set with x added.", "Una nuova lista con x aggiunto alla fine; o un nuovo insieme con x aggiunto."),
        ("A new list where the element at position i is replaced by x. Negative positions count from the end.", "Una nuova lista in cui l'elemento in posizione i è sostituito da x. Le posizioni negative contano dalla fine."),
        ("A new list with x inserted so that it is at position i (-1 adds it at the end).", "Una nuova lista con x inserito in modo che sia in posizione i (-1 lo aggiunge alla fine)."),
        ("A new list without the element at position i. Negative positions count from the end.", "Una nuova lista senza l'elemento in posizione i. Le posizioni negative contano dalla fine."),
        ("The list or text in reverse order.", "La lista o il testo in ordine inverso."),
        ("The list sorted from smallest to largest (numbers; texts letter by letter: capitals first, accented letters after z). For the largest first: `sort(list) |> reverse`.", "La lista ordinata dal più piccolo al più grande (numeri; testi lettera per lettera: prima le maiuscole, le lettere accentate dopo la z). Per il più grande per primo: `sort(list) |> reverse`."),
        ("Sorts the list by the value that the function `key` gives for each element. Elements with the same value keep their order.", "Ordina la lista secondo il valore che la funzione `key` dà per ogni elemento. Gli elementi con lo stesso valore mantengono il loro ordine."),
        ("The list without duplicates (the first occurrence is kept).", "La lista senza duplicati (viene tenuta la prima occorrenza)."),
        ("The elements of the list in a random order.", "Gli elementi della lista in un ordine casuale."),
        ("The part of a list or text from position `start` (included) to `end` (excluded). Negative positions count from the end.", "La parte di una lista o di un testo dalla posizione `start` (inclusa) a `end` (esclusa). Le posizioni negative contano dalla fine."),
        ("The first n elements of a list or text.", "I primi n elementi di una lista o di un testo."),
        ("The list or text without its first n elements.", "La lista o il testo senza i primi n elementi."),
        ("The first elements of a list (or characters of a text), as long as f is true for them.", "I primi elementi di una lista (o caratteri di un testo), finché f è vera per loro."),
        ("The list (or text) without its first elements for which f is true.", "La lista (o il testo) senza i primi elementi per cui f è vera."),
        ("One element out of n of a list (or text), starting with the first. On a range: the numbers with a step.", "Un elemento ogni n di una lista (o di un testo), a partire dal primo. Su un intervallo: i numeri con un passo."),
        ("Cuts a list (or text) into pieces of n elements; the last piece may be shorter.", "Taglia una lista (o un testo) in pezzi di n elementi; l'ultimo pezzo può essere più corto."),
        ("Every group of n neighbouring elements of a list (or text), in order: handy to compare each element with the next one.", "Ogni gruppo di n elementi vicini di una lista (o di un testo), in ordine: comodo per confrontare ogni elemento con il successivo."),
        ("Pairs each element with its position: [[0 x0] [1 x1] ...].", "Accoppia ogni elemento con la sua posizione: [[0 x0] [1 x1] ...]."),
        ("Is f true for at least one element?", "f è vera per almeno un elemento?"),
        ("Is f true for every element?", "f è vera per ogni elemento?"),
        ("The first element for which f is true, as an Option.", "Il primo elemento per cui f è vera, come Option."),
        ("How many elements make f true; without f, how many elements there are.", "Quanti elementi rendono vera f; senza f, quanti elementi ci sono."),
        ("The elements for which f is false: the opposite of `filter`. Also works on a set and on a dict, like `filter`.", "Gli elementi per cui f è falsa: il contrario di `filter`. Funziona anche su un insieme e su un dizionario, come `filter`."),
        ("The position of an element in a list (or of a piece of text in a text), as an Option.", "La posizione di un elemento in una lista (o di un pezzo di testo in un testo), come Option."),
        ("The element for which the function `key` gives the smallest value (the first one if there are several).", "L'elemento per cui la funzione `key` dà il valore più piccolo (il primo se ce ne sono più di uno)."),
        ("The element for which the function `key` gives the largest value (the first one if there are several).", "L'elemento per cui la funzione `key` dà il valore più grande (il primo se ce ne sono più di uno)."),
        ("Joins a list of lists into one list.", "Unisce una lista di liste in una sola lista."),
        ("Like map, when f returns a list: the lists are joined.", "Come map, quando f restituisce una lista: le liste vengono unite."),
        ("Splits a list in two: [elements where f is true, elements where f is false].", "Divide una lista in due: [elementi per cui f è vera, elementi per cui f è falsa]."),
        ("Groups the elements in a record: the key is the text of what `key` returns, the value the list of matching elements.", "Raggruppa gli elementi in un record: la chiave è il testo di quello che restituisce `key`, il valore la lista degli elementi corrispondenti."),
        ("Is the list, text, record, dict or set empty?", "La lista, il testo, il record, il dizionario o l'insieme è vuoto?"),
        ("The list of the field names of a record, or of the keys of a dict (in order).", "La lista dei nomi dei campi di un record, o delle chiavi di un dizionario (in ordine)."),
        ("The list of the values of a record or of a dict (in the order of its keys), or of the elements of a set (in order).", "La lista dei valori di un record o di un dizionario (nell'ordine delle sue chiavi), o degli elementi di un insieme (in ordine)."),
        ("The list of the [name value] pairs of a record, or of the [key value] pairs of a dict.", "La lista delle coppie [nome valore] di un record, o delle coppie [chiave valore] di un dizionario."),
        ("Builds a record from a list of [name value] pairs: the opposite of `entries`.", "Costruisce un record da una lista di coppie [nome valore]: il contrario di `entries`."),
        ("A new record with the field set to the value (added or replaced); or a new dict with the key set to the value.", "Un nuovo record con il campo impostato al valore (aggiunto o sostituito); o un nuovo dizionario con la chiave impostata al valore."),
        ("A new record without this field; or a new dict without this key, or a new set without this element.", "Un nuovo record senza questo campo; o un nuovo dizionario senza questa chiave, o un nuovo insieme senza questo elemento."),
        ("A new record (or dict) where f is applied to every value; the names (or keys) stay the same.", "Un nuovo record (o dizionario) in cui f viene applicata a ogni valore; i nomi (o le chiavi) restano gli stessi."),
        ("A dictionary: keys of any kind (but functions), each with a value, kept in the order of the keys. Made from a list of [key value] pairs (the last value of a key wins), from a record, or empty with `dict()`. Use it with get, put, contains, remove, keys, values, entries, len, map_values, filter, union...", "Un dizionario: chiavi di ogni tipo (tranne le funzioni), ognuna con un valore, tenute nell'ordine delle chiavi. Si crea da una lista di coppie [chiave valore] (vince l'ultimo valore di una chiave), da un record, o vuoto con `dict()`. Usalo con get, put, contains, remove, keys, values, entries, len, map_values, filter, union..."),
        ("A set: values (but functions) without repetition, kept in order. Made from a list, or empty with `set()`. Use it with contains, push, remove, len, values, filter, map, union, intersection, difference, is_subset.", "Un insieme: valori (tranne le funzioni) senza ripetizioni, tenuti in ordine. Si crea da una lista, o vuoto con `set()`. Usalo con contains, push, remove, len, values, filter, map, union, intersection, difference, is_subset."),
        ("The elements of two sets together; or the pairs of two dicts, where the value of b wins for a key in both.", "Gli elementi di due insiemi insieme; o le coppie di due dizionari, dove vince il valore di b per una chiave presente in entrambi."),
        ("The elements of the set a that are also in b; or the pairs of the dict a whose key is in b.", "Gli elementi dell'insieme a che sono anche in b; o le coppie del dizionario a la cui chiave è in b."),
        ("The elements of the set a that are not in b; or the pairs of the dict a whose key is not in b.", "Gli elementi dell'insieme a che non sono in b; o le coppie del dizionario a la cui chiave non è in b."),
        ("Is every element of the set a also in the set b?", "Ogni elemento dell'insieme a è anche nell'insieme b?"),
        ("The value inside `Some(x)` or `Ok(x)`. Stops the program with an error for `None` or `Err(e)`.", "Il valore dentro `Some(x)` o `Ok(x)`. Ferma il programma con un errore per `None` o `Err(e)`."),
        ("The value inside `Some(x)` or `Ok(x)`, or the default value for `None` or `Err(e)`.", "Il valore dentro `Some(x)` o `Ok(x)`, o il valore predefinito per `None` o `Err(e)`."),
        ("Is it `Some(...)`?", "È `Some(...)`?"),
        ("Is it `None`?", "È `None`?"),
        ("Is it `Ok(...)`?", "È `Ok(...)`?"),
        ("Is it `Err(...)`?", "È `Err(...)`?"),
        ("Chains steps that may fail: for `Some(x)` or `Ok(x)`, gives f(x), which must be an Option or a Result; `None` and `Err(e)` stay as they are.", "Concatena passi che possono fallire: per `Some(x)` o `Ok(x)`, dà f(x), che deve essere un Option o un Result; `None` ed `Err(e)` restano come sono."),
        ("Turns an Option into a Result: `Some(x)` gives `Ok(x)`, and `None` gives `Err(error)`. Handy before `?`.", "Trasforma un Option in un Result: `Some(x)` dà `Ok(x)`, e `None` dà `Err(error)`. Comodo prima di `?`."),
        ("For `Err(e)`, gives `Err(f(e))`; `Ok(x)` stays as it is. Handy to explain an error better.", "Per `Err(e)`, dà `Err(f(e))`; `Ok(x)` resta com'è. Comodo per spiegare meglio un errore."),
        ("Reads a whole text file: `Ok(text)`, or `Err(message)` if it cannot be read.", "Legge un intero file di testo: `Ok(testo)`, o `Err(messaggio)` se non si può leggere."),
        ("Writes a text in a file (replacing its content): `Ok(())` or `Err(message)`.", "Scrive un testo in un file (sostituendone il contenuto): `Ok(())` o `Err(messaggio)`."),
        ("Adds a text at the end of a file, creating the file if needed: `Ok(())` or `Err(message)`.", "Aggiunge un testo alla fine di un file, creando il file se serve: `Ok(())` o `Err(messaggio)`."),
        ("Does this file (or folder) exist? Always `false` in the browser.", "Questo file (o cartella) esiste? Sempre `false` nel browser."),
        ("What is known about a file or a folder: `Ok({is_folder size})`, with its size in bytes (0 for a folder), or `Err(message)` if it does not exist or cannot be read.", "Cosa si sa di un file o di una cartella: `Ok({is_folder size})`, con la sua dimensione in byte (0 per una cartella), o `Err(messaggio)` se non esiste o non si può leggere."),
        ("The names of the files and folders inside a folder, in alphabetical order: `Ok(list of texts)`, or `Err(message)`. `list_folder(\".\")` lists the current folder.", "I nomi dei file e delle cartelle dentro una cartella, in ordine alfabetico: `Ok(lista di testi)`, o `Err(messaggio)`. `list_folder(\".\")` elenca la cartella corrente."),
        ("Creates a folder, and the folders around it that are missing: `Ok(())`, also when it already exists, or `Err(message)`.", "Crea una cartella, e le cartelle intorno che mancano: `Ok(())`, anche quando esiste già, o `Err(messaggio)`."),
        ("Deletes one file (never a folder: that is an error): `Ok(())` or `Err(message)`. A deleted file cannot be brought back.", "Elimina un file (mai una cartella: è un errore): `Ok(())` o `Err(messaggio)`. Un file eliminato non si può recuperare."),
        ("Joins the parts of a path with `/`, which works on Linux, macOS and Windows (with `\\` if the parts already use only `\\`). Only the first part can start at a root (`/`, `C:`): a part like \"/etc\" after another one is an error.", "Unisce le parti di un percorso con `/`, che funziona su Linux, macOS e Windows (con `\\` se le parti usano già solo `\\`). Solo la prima parte può partire da una radice (`/`, `C:`): una parte come \"/etc\" dopo un'altra è un errore."),
        ("The parts of a path, split at each `/` or `\\`; the first part of an absolute path is its root (`/`, `C:\\`...). `join_path` puts them back together.", "Le parti di un percorso, divise a ogni `/` o `\\`; la prima parte di un percorso assoluto è la sua radice (`/`, `C:\\`...). `join_path` le rimette insieme."),
        ("The date and time now, where the program runs: a record {year month day hour minute second offset}, where `offset` is the number of minutes the local time is ahead of UTC (0 when the system does not tell).", "La data e l'ora adesso, dove gira il programma: un record {year month day hour minute second offset}, dove `offset` è il numero di minuti di cui l'ora locale è avanti rispetto a UTC (0 quando il sistema non lo dice)."),
        ("The date of today, where the program runs: a record {year month day}.", "La data di oggi, dove gira il programma: un record {year month day}."),
        ("Is the value a valid date: a record {year month day} (with `hour`, `minute`, `second`, `offset` if needed) for a day that exists?", "Il valore è una data valida: un record {year month day} (con `hour`, `minute`, `second`, `offset` se servono) per un giorno che esiste?"),
        ("The date n days later (or earlier, when n is negative), at the same time of day.", "La data n giorni dopo (o prima, quando n è negativo), alla stessa ora del giorno."),
        ("The date and time n seconds later (or earlier, when n is negative). Add `60 * minutes` or `3600 * hours` the same way.", "La data e l'ora n secondi dopo (o prima, quando n è negativo). Aggiungi allo stesso modo `60 * minutes` o `3600 * hours`."),
        ("The number of whole days from date a to date b: negative when b is before a.", "Il numero di giorni interi dalla data a alla data b: negativo quando b è prima di a."),
        ("The number of seconds from date a to date b, taking their offsets into account: negative when b is before a.", "Il numero di secondi dalla data a alla data b, tenendo conto dei loro scarti: negativo quando b è prima di a."),
        ("The day of the week of a date, from 1 (Monday) to 7 (Sunday), as in ISO 8601.", "Il giorno della settimana di una data, da 1 (lunedì) a 7 (domenica), come in ISO 8601."),
        ("The number of days of a month (from 1 to 12) of a year: 28 to 31.", "Il numero di giorni di un mese (da 1 a 12) di un anno: da 28 a 31."),
        ("Does the year have a 29 February? Every 4 years, except every 100 years, except every 400 years.", "L'anno ha un 29 febbraio? Ogni 4 anni, tranne ogni 100 anni, tranne ogni 400 anni."),
        (
            "Checks that a property holds for many values made by a generator (100, or `cases`): the function is called with each value and must give `true` (or `()`, `Some(...)`, `Ok(...)`). When a value makes it false or stops it with an error, that value is simplified as much as possible (shrinking) and shown, with the seed that made it: the same values come back on every run. The property may also come last: `check_all(ints() fn(x) = x + 0 == x)`.",
            "Controlla che una proprietà valga per molti valori prodotti da un generatore (100, o `cases`): la funzione viene chiamata con ogni valore e deve dare `true` (o `()`, `Some(...)`, `Ok(...)`). Quando un valore la rende falsa o la ferma con un errore, quel valore viene semplificato il più possibile (shrinking) e mostrato, con il seme che l'ha prodotto: gli stessi valori tornano a ogni esecuzione. La proprietà può anche venire per ultima: `check_all(ints() fn(x) = x + 0 == x)`.",
        ),
        ("A list of `n` values (10 if not given) made by a generator, to see what `check_all` will try.", "Una lista di `n` valori (10 se non indicato) prodotti da un generatore, per vedere cosa proverà `check_all`."),
        ("A generator of whole numbers from `min` to `max` (from -1000 to 1000 if not given), often near 0 and at the edges. A failing number is simplified towards 0.", "Un generatore di numeri interi da `min` a `max` (da -1000 a 1000 se non indicati), spesso vicino a 0 e agli estremi. Un numero che fallisce viene semplificato verso 0."),
        ("A generator of decimal numbers from `min` to `max` (from -1000.0 to 1000.0 if not given).", "Un generatore di numeri decimali da `min` a `max` (da -1000.0 a 1000.0 se non indicati)."),
        ("A generator of texts of at most `max_length` characters (20 if not given): letters mostly, with digits, spaces, punctuation and accents. A failing text is made shorter and simpler.", "Un generatore di testi di al massimo `max_length` caratteri (20 se non indicato): soprattutto lettere, con cifre, spazi, punteggiatura e accenti. Un testo che fallisce viene reso più corto e più semplice."),
        ("A generator of `true` and `false`.", "Un generatore di `true` e `false`."),
        ("A generator of lists of at most `max_length` elements (10 if not given), each made by `generator`. A failing list is made shorter, then its elements simpler.", "Un generatore di liste di al massimo `max_length` elementi (10 se non indicato), ognuno prodotto da `generator`. Una lista che fallisce viene resa più corta, poi i suoi elementi più semplici."),
        ("A generator that picks one of the values of a list. A failing value is replaced by one written before it.", "Un generatore che sceglie uno dei valori di una lista. Un valore che fallisce viene sostituito da uno scritto prima di esso."),
        ("A generator of records, with a generator for each field: `records_of({name: texts() age: ints(0 120)})`. Handy to give several values to `check_all`.", "Un generatore di record, con un generatore per ogni campo: `records_of({name: texts() age: ints(0 120)})`. Comodo per dare più valori a `check_all`."),
        ("January", "gennaio"),
        ("February", "febbraio"),
        ("March", "marzo"),
        ("April", "aprile"),
        ("May", "maggio"),
        ("June", "giugno"),
        ("July", "luglio"),
        ("August", "agosto"),
        ("September", "settembre"),
        ("October", "ottobre"),
        ("November", "novembre"),
        ("December", "dicembre"),
        // crates/rythme-vm/src/help.rs: what `rythme help` and `rythme explain` add
        (
            r#"A function keeps nothing from one call to the next, and cannot change the
names around it (an `if` or a loop can): the caller keeps the new value
  fn next(n) = n + 1
  n = next(0)
  n = next(n)                    # 2"#,
            r#"Una funzione non conserva niente da una chiamata all'altra, e non può cambiare
i nomi intorno a lei (un `if` o un ciclo sì): chi la chiama tiene il nuovo
valore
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
            r#"JSON da un file, e ciò che sta in profondità
  read_file("data.json")         # Ok(il testo da dare a parse_json), o Err(perché)
  dig(data ["user" "age"])       # Some(36), o None se manca uno dei due

Un campo che può mancare, o essere null (null viene letto come None)
  match get(data "age")
    None | Some(None) -> 0
    Some(age) -> age
  end"#,
        ),
        ("A file of the folder above: `use ../model`, then `model.name`.", "Un file della cartella superiore: `use ../model`, poi `model.name`."),
        (
            r#"Change one field: a value of your type is built again, with its constructor
  type Item = Item(name qty)
  i = Item("pen" 1)
  i = Item(i.name 2)

Use a record for data whose fields change ({..item qty: 2}), and a type when
a value has several possible shapes."#,
            r#"Cambiare un campo: un valore di un tuo tipo si costruisce di nuovo, con il suo
costruttore
  type Item = Item(name qty)
  i = Item("penna" 1)
  i = Item(i.name 2)

Usa un record per dati i cui campi cambiano ({..item qty: 2}), e un tipo quando
un valore ha più forme possibili."#,
        ),
        (
            r#"Start empty, then add
  counts = dict()                 # {} is an empty record, not a dict
  counts = put(counts "a" 1)
  unwrap_or(get(counts "b") 0)    # 0: the value, or this one if it is missing"#,
            r#"Partire da vuoto, poi aggiungere
  counts = dict()                 # {} è un record vuoto, non un dizionario
  counts = put(counts "a" 1)
  unwrap_or(get(counts "b") 0)    # 0: il valore, o questo se manca"#,
        ),
        (
            r#"Compare and sort
  days_between(a b) > 0           # b is after a
  sort_by(dates format_date)      # from the oldest to the newest"#,
            r#"Confrontare e ordinare
  days_between(a b) > 0           # b viene dopo a
  sort_by(dates format_date)      # dalla più vecchia alla più recente"#,
        ),
        (
            r#"Sort records by one of their fields
  sort_by(people fn(p) = p.age)   # sort_by_desc: from the largest"#,
            r#"Ordinare dei record in base a un loro campo
  sort_by(people fn(p) = p.age)   # sort_by_desc: dal più grande"#,
        ),
        (
            r#"Divide
  7 / 2                          # 3.5: always a Float
  7 // 2   7 % 2                 # 3   1: in whole numbers, and what is left"#,
            r#"Dividere
  7 / 2                          # 3.5: sempre un Float
  7 // 2   7 % 2                 # 3   1: in numeri interi, e ciò che resta"#,
        ),
        (
            r#"Sort with a function
  a.sort((x, y) => x.age - y.age)   sort_by(a fn(x) = x.age)"#,
            r#"Ordinare con una funzione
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
            r#"Alcune funzioni danno un Option, `Some(valore)` o `None` (first, last, find, get,
index_of), o un Result, `Ok(valore)` o `Err(perché)` (parse_int, read_file).
Prendi il valore che c'è dentro prima di usarlo:
Errato:  parse_int("3") * 2
Giusto:  unwrap_or(parse_int("3") 0) * 2     (0 dopo un fallimento)
Giusto:  match parse_int("3")                (i due casi)
           Ok(n) -> print(n * 2)
           Err(why) -> print(why)
         end
In una funzione, `parse_int(t)?` prende il valore, o restituisce subito l'Err."#,
        ),
        (
            r#"A range includes its end, so `0..len(xs)` goes one position too far:
Wrong:   for i in 0..len(xs) do print(xs[i])
Right:   for i in 0..len(xs) - 1 do print(xs[i])
Simpler: for x in xs do print(x)"#,
            r#"La fine di un intervallo è inclusa: `0..len(xs)` va una posizione troppo in là:
Errato:  for i in 0..len(xs) do print(xs[i])
Giusto:  for i in 0..len(xs) - 1 do print(xs[i])
Meglio:  for x in xs do print(x)"#,
        ),
        (
            r#"To read every line until the end, use `input_lines()`: it gives
`Ok(list of lines)`."#,
            r#"Per leggere tutte le righe fino alla fine, usa `input_lines()`: dà
`Ok(lista delle righe)`."#,
        ),
        (
            r#"Decimal numbers are written with a point. To accept a comma too ("45,50"):
  float(replace(t "," "."))"#,
            r#"I numeri decimali si scrivono con un punto. Per accettare anche una virgola
("45,50"):
  float(replace(t "," "."))"#,
        ),
        // docs/exercises: the exercises of `rythme exercise` (see src/exercise.rs)
        ("# --- Tests (do not change them) ---", "# --- Test (non cambiarli) ---"),
        ("to do", "da fare"),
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
            r#"# Esercizio 01 · Primi valori  ★☆☆
#
# Un nome riceve un valore con `=`, e lo tiene finché non ne riceve un
# altro.
#
# Consegna
#   `seconds_per_minute` è dato. Sostituisci ogni `0` (e il testo vuoto)
#   qui sotto con un'espressione che usa i nomi definiti prima:
#   - `seconds_per_hour`: il numero di secondi in un'ora;
#   - `seconds_per_day`: il numero di secondi in un giorno;
#   - `seconds_per_week`: il numero di secondi in una settimana;
#   - `summary`: il testo "Una settimana ha 604800 secondi.", dove il numero
#     viene da `seconds_per_week` (non scriverlo tu).
#
# Suggerimenti
#   1. Un'ora ha 60 minuti: `60 * seconds_per_minute`.
#   2. Un giorno ha 24 ore, una settimana ha 7 giorni.
#   3. Dentro un testo, `{name}` viene sostituito dal valore di `name`:
#      "Ho {count} mele".
#
# Controlla il tuo lavoro:  rythme exercise check 01-values.ry
#                       o:  rythme test 01-values.ry

seconds_per_minute = 60
seconds_per_hour = 0
seconds_per_day = 0
seconds_per_week = 0
summary = ""

# --- Test (non cambiarli) ---

test "secondi in un'ora" = assert_eq(seconds_per_hour 3600)

test "secondi in un giorno" = assert_eq(seconds_per_day 86400)

test "secondi in una settimana" = assert_eq(seconds_per_week 604800)

test "il riepilogo" = assert_eq(summary "Una settimana ha 604800 secondi.")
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
            r#"# Esercizio 02 · Testi  ★☆☆
#
# Una funzione prende dei valori e restituisce un nuovo valore:
#   fn double(x) = x * 2
#
# Consegna
#   Scrivi le quattro funzioni qui sotto in modo che i loro test passino:
#   - `greet(name)` dà "Ciao, Ada!" per "Ada";
#   - `shout(text)` dà il testo in maiuscolo seguito da "!";
#   - `initials(first last)` dà "A.L." per "Ada" e "Lovelace";
#   - `introduce(name age)` dà "Ada ha 36 anni.".
#
# Suggerimenti
#   1. "Ciao, {name}!" inserisce il valore di `name` nel testo.
#   2. `upper("hi")` è "HI", e `+` unisce due testi: "HI" + "!".
#   3. `word[0]` è il primo carattere di `word`; può andare anche dentro le
#      graffe: "{word[0]}.".
#
# Controlla il tuo lavoro:  rythme exercise check 02-texts.ry
#                       o:  rythme test 02-texts.ry

## Un saluto per `name`.
fn greet(name) = fail("da fare")

## Il testo in maiuscolo, seguito da "!".
fn shout(text) = fail("da fare")

## Le iniziali di una persona, ognuna seguita da un punto.
fn initials(first last) = fail("da fare")

## Una frase che presenta una persona.
fn introduce(name age) = fail("da fare")

# --- Test (non cambiarli) ---

test "saluta" = assert_eq(greet("Ada") "Ciao, Ada!")

test "saluta un'altra persona" = assert_eq(greet("Alan") "Ciao, Alan!")

test "grida"
  assert_eq(shout("ciao") "CIAO!")
  assert_eq(shout("Stop") "STOP!")
end

test "iniziali"
  assert_eq(initials("Ada" "Lovelace") "A.L.")
  assert_eq(initials("grace" "hopper") "g.h.")
end

test "presenta" = assert_eq(introduce("Ada" 36) "Ada ha 36 anni.")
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
            r#"# Esercizio 03 · Aritmetica  ★☆☆
#
# I numeri sono interi (Int: 3) o decimali (Float: 3.5). `/` dà sempre un
# Float (`7 / 2` è 3.5); `//` divide e arrotonda per difetto (`7 // 2` è 3) e
# `%` dà il resto (`7 % 2` è 1).
#
# Consegna
#   - `square(x)`: x per x;
#   - `average(a b)`: la media di due numeri;
#   - `fahrenheit(celsius)`: la temperatura in gradi Fahrenheit
#     (moltiplica per 9, dividi per 5, aggiungi 32);
#   - `hypotenuse(a b)`: il lato lungo di un triangolo rettangolo i cui altri
#     due lati sono a e b (la radice quadrata di a² + b²);
#   - `minutes_and_seconds(total)`: per un numero di secondi, un testo come
#     "2 min 5 s" (per 125).
#
# Suggerimenti
#   1. `sqrt(16)` è 4.0.
#   2. `125 // 60` è 2 e `125 % 60` è 5.
#   3. `3 == 3.0` è vero: un Int e un Float con lo stesso valore sono uguali.
#
# Controlla il tuo lavoro:  rythme exercise check 03-arithmetic.ry
#                       o:  rythme test 03-arithmetic.ry

fn square(x) = fail("da fare")

fn average(a b) = fail("da fare")

fn fahrenheit(celsius) = fail("da fare")

fn hypotenuse(a b) = fail("da fare")

fn minutes_and_seconds(total) = fail("da fare")

# --- Test (non cambiarli) ---

test "quadrato"
  assert_eq(square(3) 9)
  assert_eq(square(-4) 16)
  assert_eq(square(1.5) 2.25)
end

test "media"
  assert_eq(average(2 4) 3)
  assert_eq(average(1 2) 1.5)
end

test "fahrenheit"
  assert_eq(fahrenheit(0) 32)
  assert_eq(fahrenheit(100) 212)
  assert_eq(fahrenheit(-40) -40)
end

test "ipotenusa"
  assert_eq(hypotenuse(3 4) 5)
  assert_eq(hypotenuse(5 12) 13)
end

test "minuti e secondi"
  assert_eq(minutes_and_seconds(125) "2 min 5 s")
  assert_eq(minutes_and_seconds(59) "0 min 59 s")
  assert_eq(minutes_and_seconds(600) "10 min 0 s")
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
            r#"# Esercizio 04 · Scegliere con `if`  ★☆☆
#
# `if condition then value else other_value` è un'espressione: dà un
# valore, quindi `else` serve sempre. `else if` concatena più condizioni.
#
# Consegna
#   Senza usare le funzioni predefinite `abs`, `min` e `max`:
#   - `absolute(n)`: n senza il suo segno (`absolute(-5)` è 5);
#   - `larger(a b)`: il più grande di due numeri;
#   - `grade(score)`: per un punteggio da 0 a 100, "A" da 90, "B" da 80,
#     "C" da 70, "D" da 60, e "F" sotto 60;
#   - `ticket_price(age)`: 0 sotto i 4 anni, 5 sotto i 12, 12 dai 65, e 10
#     altrimenti.
#
# Suggerimenti
#   1. `if n < 0 then -n else n`
#   2. Verifica prima il voto più alto: `if score >= 90 then "A" else if ...`.
#   3. Un `if` lungo può continuare sulle righe seguenti, ognuna che inizia
#      con `else if`.
#
# Controlla il tuo lavoro:  rythme exercise check 04-choosing.ry
#                       o:  rythme test 04-choosing.ry

fn absolute(n) = fail("da fare")

fn larger(a b) = fail("da fare")

fn grade(score) = fail("da fare")

fn ticket_price(age) = fail("da fare")

# --- Test (non cambiarli) ---

test "valore assoluto"
  assert_eq(absolute(-5) 5)
  assert_eq(absolute(7) 7)
  assert_eq(absolute(0) 0)
end

test "il più grande"
  assert_eq(larger(3 8) 8)
  assert_eq(larger(8 3) 8)
  assert_eq(larger(-1 -2) -1)
end

test "voto"
  assert_eq(grade(95) "A")
  assert_eq(grade(90) "A")
  assert_eq(grade(85) "B")
  assert_eq(grade(70) "C")
  assert_eq(grade(61) "D")
  assert_eq(grade(12) "F")
end

test "prezzo del biglietto"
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
            r#"# Esercizio 05 · Vero o falso  ★☆☆
#
# I confronti (`==`, `!=`, `<`, `<=`, `>`, `>=`) danno un Bool: `true` o
# `false`. `and`, `or` e `not` combinano i Bool.
#
# Consegna
#   Ogni funzione dà un Bool, e nessuna ha bisogno di `if`:
#   - `is_multiple(n d)`: n è un multiplo di d?
#   - `is_between(x low high)`: x è tra low e high (entrambi inclusi)?
#   - `is_leap(year)`: un anno è bisestile quando è un multiplo di 4,
#     tranne i multipli di 100 che non sono multipli di 400 (il 2000 è
#     bisestile, il 1900 no); la libreria ce l'ha già, come
#     `is_leap_year`, ma qui scrivi tu la regola;
#   - `exclusive_or(a b)`: esattamente uno tra a e b è vero?
#
# Suggerimenti
#   1. n è un multiplo di d quando il resto `n % d` è 0.
#   2. `x >= low and x <= high`
#   3. Scrivi la regola degli anni bisestili con la prima funzione:
#      `is_multiple(year 4) and (...)`.
#   4. Anche due Bool si possono confrontare con `!=`.
#
# Controlla il tuo lavoro:  rythme exercise check 05-logic.ry
#                       o:  rythme test 05-logic.ry

fn is_multiple(n d) = fail("da fare")

fn is_between(x low high) = fail("da fare")

fn is_leap(year) = fail("da fare")

fn exclusive_or(a b) = fail("da fare")

# --- Test (non cambiarli) ---

test "multipli"
  assert(is_multiple(12 3) "12 è un multiplo di 3")
  assert(not is_multiple(12 5) "12 non è un multiplo di 5")
  assert(is_multiple(0 7) "0 è un multiplo di ogni numero")
end

test "compreso tra"
  assert(is_between(5 1 10) "5 è tra 1 e 10")
  assert(is_between(1 1 10) "gli estremi sono inclusi")
  assert(is_between(10 1 10) "gli estremi sono inclusi")
  assert(not is_between(11 1 10) "11 è troppo grande")
  assert(not is_between(0 1 10) "0 è troppo piccolo")
end

test "anni bisestili"
  assert_eq(is_leap(2024) true)
  assert_eq(is_leap(2023) false)
  assert_eq(is_leap(1900) false)
  assert_eq(is_leap(2000) true)
end

test "o esclusivo"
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
            r#"# Esercizio 06 · Una definizione per caso  ★☆☆
#
# Una funzione si può scrivere come più definizioni, provate in ordine. Un
# parametro può essere un valore (`fn f(0) = ...`), e una guardia (`if ...`
# prima dell'`=`) aggiunge una condizione:
#   fn describe(0) = "zero"
#   fn describe(n) if n < 0 = "negativo"
#   fn describe(_) = "positivo"
#
# Consegna
#   - `plural(n word)`: il plurale inglese, "1 cat" per 1, ma "0 cats",
#     "2 cats"...
#   - `fizzbuzz(n)`: "FizzBuzz" se n è un multiplo di 3 e di 5, "Fizz"
#     per gli altri multipli di 3, "Buzz" per gli altri multipli di 5,
#     e il numero come testo altrimenti;
#   - `day_kind(day)`: "fine settimana" per "sabato" e "domenica", "feriale"
#     per qualsiasi altro testo.
#
# Suggerimenti
#   1. Comincia dal caso particolare: `fn plural(1 word) = ...`, poi il
#      caso generale sulla riga seguente.
#   2. L'ordine conta: verifica "FizzBuzz" prima di "Fizz" e "Buzz".
#   3. `text(15)` è "15".
#   4. `_` accetta qualsiasi cosa, e di solito è l'ultimo caso.
#
# Controlla il tuo lavoro:  rythme exercise check 06-cases.ry
#                       o:  rythme test 06-cases.ry

fn plural(n word) = fail("da fare")

fn fizzbuzz(n) = fail("da fare")

fn day_kind(day) = fail("da fare")

# --- Test (non cambiarli) ---

test "plurale"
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

test "i primi quindici" = assert_eq(1..15 |> map(fizzbuzz) |> join(" ") "1 2 Fizz 4 Buzz Fizz 7 8 Fizz Buzz 11 Fizz 13 14 FizzBuzz")

test "tipo di giorno"
  assert_eq(day_kind("sabato") "fine settimana")
  assert_eq(day_kind("domenica") "fine settimana")
  assert_eq(day_kind("lunedì") "feriale")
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
            r#"# Esercizio 07 · Ricorsione  ★★☆
#
# Per ripetere senza un ciclo, una funzione chiama se stessa. Ogni funzione
# ricorsiva ha bisogno di un caso base, che si ferma, e di un caso
# ricorsivo, che avvicina il problema al caso base:
#   fn countdown(0) = "decollo!"
#   fn countdown(n) = "{n} " + countdown(n - 1)
#
# Consegna
#   - `factorial(n)`: 1 × 2 × ... × n, e `factorial(0)` è 1;
#   - `sum_to(n)`: 1 + 2 + ... + n, e `sum_to(0)` è 0;
#   - `power(x n)`: x elevato alla n, per n ≥ 0, senza `**` né `pow`.
#
# Suggerimenti
#   1. `factorial(5)` è `5 * factorial(4)`.
#   2. Quanto vale `power(x 0)`? E `power(x n)` rispetto a
#      `power(x n - 1)`?
#   3. Una funzione che non arriva mai al suo caso base si ferma con
#      l'errore E014: controlla che n diventi più piccolo a ogni chiamata.
#
# Controlla il tuo lavoro:  rythme exercise check 07-recursion.ry
#                       o:  rythme test 07-recursion.ry

fn factorial(n) = fail("da fare")

fn sum_to(n) = fail("da fare")

fn power(x n) = fail("da fare")

# --- Test (non cambiarli) ---

test "fattoriale"
  assert_eq(factorial(0) 1)
  assert_eq(factorial(1) 1)
  assert_eq(factorial(5) 120)
  assert_eq(factorial(10) 3628800)
end

test "somma fino a"
  assert_eq(sum_to(0) 0)
  assert_eq(sum_to(1) 1)
  assert_eq(sum_to(10) 55)
  assert_eq(sum_to(100) 5050)
end

test "potenza"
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
            r#"# Esercizio 08 · Le cifre di un numero  ★★☆
#
# `n % 10` è l'ultima cifra di n, e `n // 10` è n senza la sua ultima
# cifra: per 472, sono 2 e 47.
#
# Consegna
#   Per numeri interi n ≥ 0, e con la ricorsione (senza trasformare il
#   numero in un testo):
#   - `digit_count(n)`: quante cifre ha n (0 ha una cifra);
#   - `digit_sum(n)`: la somma delle cifre di n;
#   - `reverse_number(n)`: le cifre in ordine inverso (1230 dà 321).
#
# Suggerimenti
#   1. Un numero sotto 10 ha una sola cifra: è il caso base.
#   2. `digit_sum(472)` è `2 + digit_sum(47)`.
#   3. Per `reverse_number`, scrivi una funzione d'aiuto con un parametro in
#      più, il numero costruito finora: `reverse_from(n built)`, con
#      `reverse_from(0 built) = built`. Ogni passo sposta l'ultima cifra di n
#      alla fine di `built`: `built * 10 + n % 10`.
#   4. O senza funzione d'aiuto: con `fn reverse_number(n built = 0)`,
#      `built` è 0 per le chiamate che non lo danno.
#
# Controlla il tuo lavoro:  rythme exercise check 08-digits.ry
#                       o:  rythme test 08-digits.ry

fn digit_count(n) = fail("da fare")

fn digit_sum(n) = fail("da fare")

fn reverse_number(n) = fail("da fare")

# --- Test (non cambiarli) ---

test "numero di cifre"
  assert_eq(digit_count(0) 1)
  assert_eq(digit_count(7) 1)
  assert_eq(digit_count(472) 3)
  assert_eq(digit_count(1000000) 7)
end

test "somma delle cifre"
  assert_eq(digit_sum(0) 0)
  assert_eq(digit_sum(472) 13)
  assert_eq(digit_sum(99999) 45)
end

test "numero rovesciato"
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
            r#"# Esercizio 09 · Accumulatori e chiamate in coda  ★★☆
#
# In `n + sum_to(n - 1)`, l'addizione aspetta che la chiamata finisca: un
# milione di chiamate annidate si ferma con l'errore E014 ("troppe chiamate
# annidate"). Quando la chiamata ricorsiva è l'ultimissima cosa che la
# funzione fa (una chiamata in coda), niente aspetta, e non c'è limite. Un
# parametro in più, l'accumulatore, porta il risultato costruito finora:
#   fn sum_from(0 total) = total
#   fn sum_from(n total) = sum_from(n - 1 total + n)
#
# Consegna
#   - `big_sum(n)`: 1 + 2 + ... + n, che deve funzionare per n = 1000000;
#   - `collatz_steps(n)`: per n ≥ 1, il numero di passi per arrivare a 1,
#     dove un passo divide un numero pari per 2 e trasforma un numero
#     dispari in 3 × n + 1 (6 → 3 → 10 → 5 → 16 → 8 → 4 → 2 → 1 richiede
#     8 passi);
#   - `fib(n)`: l'n-esimo numero di Fibonacci (0, 1, 1, 2, 3, 5, 8...: ognuno
#     è la somma dei due precedenti), veloce anche per n = 90.
#
# Suggerimenti
#   1. `big_sum(n)` può semplicemente chiamare una funzione d'aiuto:
#      `sum_from(n 0)`.
#   2. `collatz_from(n steps)`: quando n è 1, la risposta è `steps`.
#   3. `fib(n) = fib(n - 1) + fib(n - 2)` è corretto ma molto lento, perché
#      calcola gli stessi numeri ancora e ancora. Porta invece gli ultimi due
#      numeri: `fib_from(n a b)`, dove a e b sono due numeri di Fibonacci
#      vicini, partendo da `fib_from(n 0 1)`.
#
# Controlla il tuo lavoro:  rythme exercise check 09-accumulators.ry
#                       o:  rythme test 09-accumulators.ry

fn big_sum(n) = fail("da fare")

fn collatz_steps(n) = fail("da fare")

fn fib(n) = fail("da fare")

# --- Test (non cambiarli) ---

test "grande somma"
  assert_eq(big_sum(10) 55)
  assert_eq(big_sum(1000000) 500000500000)
end

test "passi di Collatz"
  assert_eq(collatz_steps(1) 0)
  assert_eq(collatz_steps(6) 8)
  assert_eq(collatz_steps(27) 111)
end

test "fibonacci"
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
            r#"# Esercizio 10 · Divisori e numeri primi  ★★☆
#
# La ricorsione può anche provare ogni candidato, uno dopo l'altro, finché
# non trova una risposta.
#
# Consegna
#   - `my_gcd(a b)`: il massimo comune divisore di due numeri interi ≥ 0,
#     con il metodo di Euclide: il MCD di a e 0 è a, e il MCD di a e b è il
#     MCD di b e `a % b` (senza la funzione predefinita `gcd`);
#   - `is_prime(n)`: n è un numero primo (un numero ≥ 2 i cui unici divisori
#     sono 1 e se stesso)?
#   - `next_prime(n)`: il più piccolo numero primo strettamente maggiore di n.
#
# Suggerimenti
#   1. Il metodo di Euclide è già scritto come due casi: traducilo.
#   2. Per `is_prime`, scrivi una funzione d'aiuto `no_divisor_from(n d)` che
#      prova d, poi d + 1... Può fermarsi appena `d * d > n`.
#   3. `next_prime(n)` prova n + 1: se è primo, è la risposta; altrimenti, la
#      risposta è `next_prime(n + 1)`.
#   4. Va bene anche un ciclo: in `while true do ... end`, aggiungi 1 a n,
#      ed esci con `break` appena n è primo.
#
# Controlla il tuo lavoro:  rythme exercise check 10-divisors.ry
#                       o:  rythme test 10-divisors.ry

fn my_gcd(a b) = fail("da fare")

fn is_prime(n) = fail("da fare")

fn next_prime(n) = fail("da fare")

# --- Test (non cambiarli) ---

test "MCD"
  assert_eq(my_gcd(12 18) 6)
  assert_eq(my_gcd(17 5) 1)
  assert_eq(my_gcd(7 0) 7)
  assert_eq(my_gcd(0 9) 9)
end

test "numeri primi"
  assert_eq(1..30 |> filter(is_prime) [2 3 5 7 11 13 17 19 23 29])
  assert_eq(is_prime(0) false)
  assert_eq(is_prime(7919) true)
  assert_eq(is_prime(7917) false)
end

test "primo successivo"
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
            r#"# Esercizio 11 · Scomporre le liste  ★★☆
#
# Una lista è o vuota, `[]`, o un primo elemento seguito dal resto della
# lista, `[first ..rest]`. Una funzione sulle liste di solito ha una
# definizione per ciascuno di questi due casi:
#   fn count_items([]) = 0
#   fn count_items([_ ..rest]) = 1 + count_items(rest)
#
# Consegna
#   Con la ricorsione, e senza le funzioni predefinite `len`, `sum`, `max`
#   e `contains`:
#   - `total(list)`: la somma dei numeri della lista;
#   - `largest(list)`: l'elemento più grande di una lista non vuota;
#   - `has_value(list x)`: x è un elemento della lista?
#   - `last_one(list)`: l'ultimo elemento di una lista non vuota.
#
# Suggerimenti
#   1. Il totale di una lista vuota è 0.
#   2. Una lista di un elemento, `[x]`, è un buon caso base per `largest` e
#      `last_one`.
#   3. Il più grande di `[x ..rest]` è il maggiore tra x e il più grande di
#      rest.
#   4. `has_value`: una lista vuota non contiene niente; altrimenti, o il
#      primo elemento è x, o x è nel resto (`or`).
#   5. `rythme check` avvisa (W002) di un caso dimenticato, qui la lista
#      vuota. Non ha un elemento più grande: dillo con
#      `fn largest([]) = fail("la lista è vuota")`.
#
# Controlla il tuo lavoro:  rythme exercise check 11-list-patterns.ry
#                       o:  rythme test 11-list-patterns.ry

fn total(list) = fail("da fare")

fn largest(list) = fail("da fare")

fn has_value(list x) = fail("da fare")

fn last_one(list) = fail("da fare")

# --- Test (non cambiarli) ---

test "totale"
  assert_eq(total([]) 0)
  assert_eq(total([4]) 4)
  assert_eq(total([1 2 3 4]) 10)
end

test "il più grande"
  assert_eq(largest([7]) 7)
  assert_eq(largest([3 9 2]) 9)
  assert_eq(largest([-3 -1 -2]) -1)
end

test "contiene il valore"
  assert_eq(has_value([1 2 3] 2) true)
  assert_eq(has_value([1 2 3] 5) false)
  assert_eq(has_value([] 1) false)
  assert_eq(has_value(["a" "b"] "b") true)
end

test "l'ultimo"
  assert_eq(last_one([1 2 3]) 3)
  assert_eq(last_one(["unico"]) "unico")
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
            r#"# Esercizio 12 · Costruire liste  ★★☆
#
# Anche `[x ..rest]` costruisce una lista: x seguito dagli elementi di rest.
# Le liste non cambiano mai: una funzione restituisce una nuova lista.
#   fn zeros(0) = []
#   fn zeros(n) = [0 ..zeros(n - 1)]
#
# Consegna
#   Con la ricorsione, e senza `map`, `reverse` né intervalli (`1..n`):
#   - `countdown(n)`: la lista [n, n - 1, ..., 1, 0];
#   - `repeat_value(x n)`: una lista con n volte il valore x;
#   - `double_all(list)`: ogni numero della lista raddoppiato;
#   - `reversed(list)`: gli elementi in ordine inverso.
#
# Suggerimenti
#   1. `countdown(0)` è `[0]`.
#   2. `double_all([x ..rest])` inizia con `x * 2`.
#   3. Per `reversed`, usa un accumulatore: `reversed_onto(list done)` sposta
#      il primo elemento di list in testa a done, finché list è vuota.
#      `reversed_onto([1 2 3] [])` → `reversed_onto([2 3] [1])` →
#      `reversed_onto([3] [2 1])`.
#
# Controlla il tuo lavoro:  rythme exercise check 12-building-lists.ry
#                       o:  rythme test 12-building-lists.ry

fn countdown(n) = fail("da fare")

fn repeat_value(x n) = fail("da fare")

fn double_all(list) = fail("da fare")

fn reversed(list) = fail("da fare")

# --- Test (non cambiarli) ---

test "conto alla rovescia"
  assert_eq(countdown(0) [0])
  assert_eq(countdown(3) [3 2 1 0])
end

test "ripeti il valore"
  assert_eq(repeat_value("a" 3) ["a" "a" "a"])
  assert_eq(repeat_value(1 0) [])
end

test "raddoppia tutto"
  assert_eq(double_all([1 2 3]) [2 4 6])
  assert_eq(double_all([]) [])
end

test "rovesciata"
  assert_eq(reversed([1 2 3]) [3 2 1])
  assert_eq(reversed([]) [])
  assert_eq(reversed(["x"]) ["x"])
end

test "la lista originale non cambia"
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
            r#"# Esercizio 13 · Le funzioni delle liste  ★★☆
#
# La maggior parte del lavoro sulle liste non richiede ricorsione: lo fanno
# le funzioni predefinite. `1..5` è la lista [1 2 3 4 5]; `map(list f)`
# applica f a ogni elemento; `filter(list f)` tiene gli elementi per cui f dà
# true; `sum`, `len`, `sort`, `reverse`, `take`... `rythme help lists` le mostra.
#
# Consegna
#   - `squares(n)`: la lista [1, 4, 9, ..., n × n];
#   - `evens(list)`: i numeri pari della lista, nello stesso ordine;
#   - `sum_of_multiples(limit)`: la somma dei numeri da 1 a limit - 1 che
#     sono multipli di 3 o di 5;
#   - `mean(list)`: la media dei numeri di una lista non vuota;
#   - `smallest_three(list)`: i tre numeri più piccoli, dal più piccolo.
#
# Suggerimenti
#   1. `map(1..n square)` con una funzione `square` scritta da te, oppure
#      `map(1..n fn(x) = x * x)` (una funzione anonima, vedi l'esercizio 14).
#   2. `is_even` è una funzione predefinita: `filter(list is_even)`.
#   3. `1..0` è la lista vuota `[]`.
#   4. `sort` poi `take`.
#
# Controlla il tuo lavoro:  rythme exercise check 13-library.ry
#                       o:  rythme test 13-library.ry

fn squares(n) = fail("da fare")

fn evens(list) = fail("da fare")

fn sum_of_multiples(limit) = fail("da fare")

fn mean(list) = fail("da fare")

fn smallest_three(list) = fail("da fare")

# --- Test (non cambiarli) ---

test "quadrati"
  assert_eq(squares(5) [1 4 9 16 25])
  assert_eq(squares(0) [])
end

test "pari" = assert_eq(evens([5 2 8 1 4]) [2 8 4])

test "somma dei multipli"
  assert_eq(sum_of_multiples(10) 23)
  assert_eq(sum_of_multiples(1000) 233168)
end

test "media"
  assert_eq(mean([1 2 3 4]) 2.5)
  assert_eq(mean([7]) 7)
end

test "i tre più piccoli"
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
            r#"# Esercizio 14 · Funzioni anonime  ★★☆
#
# `fn(x) = x * 2` è una funzione senza nome, scritta proprio dove serve.
# Può usare i nomi che ha intorno:
#   fn add_to_all(list n) = map(list fn(x) = x + n)
#
# Consegna
#   - `with_tax(prices percent)`: ogni prezzo aumentato del `percent` %;
#   - `long_words(words n)`: le parole che hanno più di n caratteri;
#   - `lengths(words)`: la lunghezza di ogni parola;
#   - `all_positive(list)`: tutti i numeri sono maggiori di 0?
#   - `count_above(list limit)`: quanti numeri sono maggiori di limit.
#
# Suggerimenti
#   1. Un prezzo p aumentato del 20 % è `p + p * 20 / 100`.
#   2. `len("word")` è 4.
#   3. `all(list f)` è vero quando f dà true per ogni elemento, e
#      `count(list f)` conta gli elementi per cui f dà true.
#
# Controlla il tuo lavoro:  rythme exercise check 14-anonymous-functions.ry
#                       o:  rythme test 14-anonymous-functions.ry

fn with_tax(prices percent) = fail("da fare")

fn long_words(words n) = fail("da fare")

fn lengths(words) = fail("da fare")

fn all_positive(list) = fail("da fare")

fn count_above(list limit) = fail("da fare")

# --- Test (non cambiarli) ---

test "con la tassa"
  assert_eq(with_tax([100 50] 20) [120 60])
  assert_eq(with_tax([10] 0) [10])
end

test "parole lunghe" = assert_eq(long_words(["a" "tree" "is" "green"] 3) ["tree" "green"])

test "lunghezze" = assert_eq(lengths(["a" "tree" "is"]) [1 4 2])

test "tutti positivi"
  assert_eq(all_positive([1 5 3]) true)
  assert_eq(all_positive([1 -5 3]) false)
  assert_eq(all_positive([]) true)
end

test "quanti sopra" = assert_eq(count_above([3 10 7 12] 5) 3)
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
            r#"# Esercizio 15 · Le funzioni sono valori  ★★☆
#
# Una funzione si può dare a un'altra funzione, e una funzione può
# restituire una nuova funzione:
#   fn twice(f) = fn(x) = f(f(x))
#   add_two = twice(fn(x) = x + 1)      # add_two(5) è 7
#
# Consegna
#   - `apply_twice(f x)`: f applicata a x, poi f applicata al risultato;
#   - `compose(f g)`: una nuova funzione che applica g, poi f;
#   - `adder(n)`: una nuova funzione che aggiunge n al suo argomento;
#   - `my_map(list f)` e `my_filter(list f)`: le tue versioni di `map` e
#     `filter`, con la ricorsione.
#
# Suggerimenti
#   1. `compose(f g)` dà `fn(x) = ...`.
#   2. `my_map([x ..rest] f)` inizia con `f(x)`.
#   3. `my_filter([x ..rest] f)`: tieni x solo se `f(x)` è vero, poi
#      continua con rest.
#
# Controlla il tuo lavoro:  rythme exercise check 15-functions-as-values.ry
#                       o:  rythme test 15-functions-as-values.ry

fn apply_twice(f x) = fail("da fare")

fn compose(f g) = fail("da fare")

fn adder(n) = fail("da fare")

fn my_map(list f) = fail("da fare")

fn my_filter(list f) = fail("da fare")

# --- Test (non cambiarli) ---

test "applica due volte"
  assert_eq(apply_twice(fn(x) = x * 3 2) 18)
  assert_eq(apply_twice(upper "hi") "HI")
end

test "componi"
  plus_one_then_double = compose(fn(x) = x * 2 fn(x) = x + 1)
  assert_eq(plus_one_then_double(4) 10)
  assert_eq(compose(len trim)("  abc  ") 3)
end

test "sommatore"
  add10 = adder(10)
  assert_eq(add10(5) 15)
  assert_eq(map([1 2 3] adder(100)) [101 102 103])
end

test "la mia map"
  assert_eq(my_map([1 2 3] fn(x) = x * x) [1 4 9])
  assert_eq(my_map([] fn(x) = x) [])
end

test "il mio filter"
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
            r#"# Esercizio 16 · Ridurre una lista a un solo valore  ★★☆
#
# `fold(list start f)` combina tutti gli elementi in un solo valore: parte
# da `start`, poi calcola `f(result element)` per ogni elemento.
#   fold([1 2 3] 0 fn(total x) = total + x)     # 6
#
# Consegna
#   Con `fold`, e senza ricorsione:
#   - `product_of(list)`: il prodotto dei numeri (1 per una lista vuota);
#   - `longest_word(words)`: la parola più lunga (la prima se più parole
#     hanno la stessa lunghezza; "" per una lista vuota);
#   - `to_number(digits)`: il numero scritto con queste cifre
#     ([1 2 3] dà 123);
#   - `count_where(list f)`: quanti elementi danno true con f (senza
#     `count` né `filter`).
#
# Suggerimenti
#   1. Scegli bene `start`: è la risposta per la lista vuota.
#   2. Per `longest_word`, il risultato finora è la parola più lunga vista
#      finora: tienila, o prendi la nuova parola se è strettamente più lunga.
#   3. `to_number`: con 12 finora e la cifra 3, il nuovo risultato è
#      12 * 10 + 3.
#
# Controlla il tuo lavoro:  rythme exercise check 16-fold.ry
#                       o:  rythme test 16-fold.ry

fn product_of(list) = fail("da fare")

fn longest_word(words) = fail("da fare")

fn to_number(digits) = fail("da fare")

fn count_where(list f) = fail("da fare")

# --- Test (non cambiarli) ---

test "prodotto"
  assert_eq(product_of([2 3 4]) 24)
  assert_eq(product_of([]) 1)
end

test "parola più lunga"
  assert_eq(longest_word(["a" "tree" "is" "green"]) "green")
  assert_eq(longest_word(["one" "two"]) "one")
  assert_eq(longest_word([]) "")
end

test "in numero"
  assert_eq(to_number([1 2 3]) 123)
  assert_eq(to_number([0 7]) 7)
  assert_eq(to_number([]) 0)
end

test "conta dove"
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
            r#"# Esercizio 17 · Pipeline  ★★☆
#
# `x |> f(a)` significa `f(x a)`: il valore a sinistra diventa il primo
# argomento. I passi si leggono da sinistra a destra, nell'ordine in cui
# avvengono:
#   [3 1 2] |> sort |> map(fn(x) = x * 10)        # [10 20 30]
# Una riga che inizia con `|>` continua la riga precedente.
#
# Consegna
#   Scrivi ogni funzione come una sola pipeline:
#   - `sum_of_odd_squares(n)`: la somma dei quadrati dei numeri dispari
#     da 1 a n;
#   - `top_three(scores)`: i tre punteggi migliori, il migliore per primo;
#   - `shout_words(sentence)`: ogni parola in maiuscolo, separate da un
#     solo spazio ("hello  world" dà "HELLO WORLD");
#   - `initials_of(sentence)`: la prima lettera di ogni parola, in maiuscolo
#     ("portable network graphics" dà "PNG").
#
# Suggerimenti
#   1. `filter`, poi `map`, poi `sum`.
#   2. `sort`, `reverse`, `take(3)`.
#   3. `split(text)` taglia un testo agli spazi (più spazi contano come
#      uno); `join(words " ")` rincolla le parole.
#   4. `word[0]` è il primo carattere di `word`.
#
# Controlla il tuo lavoro:  rythme exercise check 17-pipelines.ry
#                       o:  rythme test 17-pipelines.ry

fn sum_of_odd_squares(n) = fail("da fare")

fn top_three(scores) = fail("da fare")

fn shout_words(sentence) = fail("da fare")

fn initials_of(sentence) = fail("da fare")

# --- Test (non cambiarli) ---

test "somma dei quadrati dispari"
  assert_eq(sum_of_odd_squares(5) 35)
  assert_eq(sum_of_odd_squares(1) 1)
end

test "i tre migliori"
  assert_eq(top_three([12 18 9 15 20]) [20 18 15])
  assert_eq(top_three([4]) [4])
end

test "parole gridate" = assert_eq(shout_words("hello  world") "HELLO WORLD")

test "iniziali"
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
            r#"# Esercizio 18 · Lavorare con i testi  ★★☆
#
# Un testo si può trasformare nella lista dei suoi caratteri con `chars`, e
# le funzioni delle liste fanno il resto. `lower`, `upper`, `replace`,
# `split`, `join`, `contains`... sono descritte da `rythme help text`.
#
# Consegna
#   - `is_palindrome(text)`: il testo si legge allo stesso modo dai due
#     lati, ignorando maiuscole e spazi? ("Never odd or even" sì.)
#   - `count_vowels(text)`: quanti caratteri sono vocali (a, e, i, o, u
#     o y, in minuscolo o in maiuscolo)?
#   - `title_case(text)`: ogni parola inizia con una lettera maiuscola, il
#     resto in minuscolo ("the LORD of the rings" dà
#     "The Lord Of The Rings").
#
# Suggerimenti
#   1. `replace(text " " "")` toglie gli spazi, e `reverse` funziona anche
#      sui testi.
#   2. `contains("aeiouy" c)` dice se il carattere c è una vocale.
#   3. `capitalize("lord")` è "Lord".
#
# Controlla il tuo lavoro:  rythme exercise check 18-text-processing.ry
#                       o:  rythme test 18-text-processing.ry

fn is_palindrome(text) = fail("da fare")

fn count_vowels(text) = fail("da fare")

fn title_case(text) = fail("da fare")

# --- Test (non cambiarli) ---

test "palindromi"
  assert_eq(is_palindrome("kayak") true)
  assert_eq(is_palindrome("Never odd or even") true)
  assert_eq(is_palindrome("rythme") false)
end

test "vocali"
  assert_eq(count_vowels("Rythme") 2)
  assert_eq(count_vowels("AEIOU") 5)
  assert_eq(count_vowels("xkcd") 0)
end

test "maiuscole iniziali" = assert_eq(title_case("the LORD of the rings") "The Lord Of The Rings")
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
            r#"# Esercizio 19 · Ordinare  ★★★
#
# Due modi classici di ordinare una lista, scritti con la ricorsione (senza
# la funzione predefinita `sort`).
#
# Consegna
#   - `insert(sorted x)`: x messo al suo posto in una lista già ordinata;
#   - `insertion_sort(list)`: ordina la lista inserendo ogni elemento, uno
#     dopo l'altro, in una lista ordinata che parte vuota;
#   - `merge(a b)`: una lista ordinata da due liste ordinate;
#   - `merge_sort(list)`: taglia la lista in due metà, ordina ogni metà,
#     e le fonde.
#
# Suggerimenti
#   1. `insert([] x)` è `[x]`. Per `insert([first ..rest] x)`: se
#      x <= first, x va davanti; altrimenti first resta primo.
#   2. `insertion_sort([x ..rest])` è `insert(insertion_sort(rest) x)`
#      (oppure usa `fold` con `insert`).
#   3. `merge` confronta i primi elementi delle due liste: il più piccolo
#      viene per primo, seguito dalla fusione di quello che resta.
#   4. `take(list n)` e `drop(list n)` danno le due metà, con
#      `n = len(list) // 2`. Una lista di 0 o 1 elemento è già ordinata.
#
# Controlla il tuo lavoro:  rythme exercise check 19-sorting.ry
#                       o:  rythme test 19-sorting.ry

fn insert(sorted x) = fail("da fare")

fn insertion_sort(list) = fail("da fare")

fn merge(a b) = fail("da fare")

fn merge_sort(list) = fail("da fare")

# --- Test (non cambiarli) ---

test "inserisci"
  assert_eq(insert([1 3 5] 4) [1 3 4 5])
  assert_eq(insert([] 2) [2])
  assert_eq(insert([1 2] 9) [1 2 9])
end

test "ordinamento per inserimento"
  assert_eq(insertion_sort([5 2 9 1 5 6]) [1 2 5 5 6 9])
  assert_eq(insertion_sort([]) [])
end

test "fusione"
  assert_eq(merge([1 4 6] [2 3 7]) [1 2 3 4 6 7])
  assert_eq(merge([] [1]) [1])
  assert_eq(merge([1] []) [1])
end

test "ordinamento per fusione"
  assert_eq(merge_sort([5 2 9 1 5 6]) [1 2 5 5 6 9])
  assert_eq(merge_sort(["pera" "mela" "fico"]) ["fico" "mela" "pera"])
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
            r#"# Esercizio 20 · Record  ★★☆
#
# Un record raggruppa valori con un nome: `{name: "Ada" born: 1815}`.
# `ada.name` legge un campo. `{..ada born: 1816}` è un nuovo record, una
# copia di ada con un altro `born`; `ada.born = 1816` dà questo nuovo record
# al nome `ada`. Un parametro può scomporre un record:
# `fn hello({name}) = "Ciao, {name}"`.
#
# Consegna
#   Una persona è un record `{name born}`; un punto è un record `{x y}`.
#   - `age_in(person year)`: l'età della persona alla fine dell'anno;
#   - `label(person)`: un testo come "Ada (1815)";
#   - `renamed(person name)`: la stessa persona con un altro nome;
#   - `moved(point dx dy)`: il punto spostato di dx in orizzontale e di
#     dy in verticale;
#   - `distance(a b)`: la distanza tra due punti.
#
# Suggerimenti
#   1. `person.born`, o un parametro `{born}`.
#   2. `{..person name: name}`, che si può scrivere `{..person name}`.
#   3. In `moved`, `point.x += dx` cambia solo il nome `point` della
#      funzione; la sua ultima riga dà `point`.
#   4. La distanza è la radice quadrata di (xb - xa)² + (yb - ya)².
#
# Controlla il tuo lavoro:  rythme exercise check 20-records.ry
#                       o:  rythme test 20-records.ry

fn age_in(person year) = fail("da fare")

fn label(person) = fail("da fare")

fn renamed(person name) = fail("da fare")

fn moved(point dx dy) = fail("da fare")

fn distance(a b) = fail("da fare")

# --- Test (non cambiarli) ---

ada = {name: "Ada" born: 1815}

test "età" = assert_eq(age_in(ada 1852) 37)

test "etichetta" = assert_eq(label(ada) "Ada (1815)")

test "rinominata"
  assert_eq(renamed(ada "Augusta") {name: "Augusta" born: 1815})
  assert_eq(ada.name "Ada")
end

test "spostato"
  assert_eq(moved({x: 1 y: 2} 3 -1) {x: 4 y: 1})
  assert_eq(moved({x: 0 y: 0} 0 0) {x: 0 y: 0})
end

test "distanza"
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
            r#"# Esercizio 21 · Liste di record  ★★☆
#
# I dati reali sono spesso una lista di record: una classe di studenti, una
# lista di ordini... `map`, `filter`, `sort_by`, `max_by`, `group_by` e `sum`
# funzionano su di essi come su qualsiasi lista.
#
# Consegna
#   Uno studente è un record `{name score group}` (un punteggio da 0 a 100).
#   - `names_of_passed(students)`: i nomi degli studenti con un punteggio di
#     almeno 50, nello stesso ordine;
#   - `average_score(students)`: la media dei punteggi;
#   - `best(students)`: il nome dello studente con il punteggio migliore;
#   - `ranking(students)`: i nomi, dal punteggio migliore al più basso;
#   - `group_sizes(students)`: un record che dà, per ogni gruppo, quanti
#     studenti ci sono (`{A: 2 B: 1}`).
#
# Suggerimenti
#   1. `filter` poi `map(fn(s) = s.name)`.
#   2. `max_by(list key)` dà l'elemento la cui chiave è la più grande.
#   3. `sort_by(list fn(s) = -s.score)` ordina dal punteggio migliore.
#   4. `group_by(list key)` dà un record di liste, e
#      `map_values(record f)` applica f a ognuno dei suoi valori.
#
# Controlla il tuo lavoro:  rythme exercise check 21-lists-of-records.ry
#                       o:  rythme test 21-lists-of-records.ry

fn names_of_passed(students) = fail("da fare")

fn average_score(students) = fail("da fare")

fn best(students) = fail("da fare")

fn ranking(students) = fail("da fare")

fn group_sizes(students) = fail("da fare")

# --- Test (non cambiarli) ---

classroom = [
  {name: "Ada" score: 92 group: "A"}
  {name: "Alan" score: 45 group: "B"}
  {name: "Grace" score: 78 group: "A"}
  {name: "Edsger" score: 50 group: "B"}
  {name: "Barbara" score: 85 group: "A"}
]

test "promossi" = assert_eq(names_of_passed(classroom) ["Ada" "Grace" "Edsger" "Barbara"])

test "media" = assert_eq(average_score(classroom) 70)

test "migliore" = assert_eq(best(classroom) "Ada")

test "classifica" = assert_eq(ranking(classroom) ["Ada" "Barbara" "Grace" "Edsger" "Alan"])

test "dimensioni dei gruppi" = assert_eq(group_sizes(classroom) {A: 3 B: 2})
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
            r#"# Esercizio 22 · I tuoi tipi  ★★☆
#
# `type` definisce un nuovo tipo di valore, con un costruttore per ogni
# forma possibile:
#   type Pet = Dog(name) | Cat(name lives) | Fish
# Una funzione può avere una definizione per costruttore:
#   fn sound(Dog(_)) = "bau"
#
# Consegna
#   Il tipo `Shape` qui sotto ha tre forme.
#   - `area(shape)`: l'area della forma;
#   - `perimeter(shape)`: la lunghezza del suo bordo;
#   - `name_of(shape)`: "cerchio", "rettangolo" o "quadrato";
#   - `total_area(shapes)`: la somma delle aree di una lista di forme.
#
# Suggerimenti
#   1. `fn area(Circle(r)) = pi * r * r`, poi una definizione per ogni altro
#      costruttore.
#   2. Il perimetro di un cerchio è 2 × π × r.
#   3. Se dimentichi un costruttore, `rythme check` ti dice quale
#      (avviso W002).
#
# Controlla il tuo lavoro:  rythme exercise check 22-own-types.ry
#                       o:  rythme test 22-own-types.ry

type Shape = Circle(radius) | Rect(width height) | Square(side)

fn area(shape) = fail("da fare")

fn perimeter(shape) = fail("da fare")

fn name_of(shape) = fail("da fare")

fn total_area(shapes) = fail("da fare")

# --- Test (non cambiarli) ---

test "area"
  assert_eq(area(Rect(2 3)) 6)
  assert_eq(area(Square(4)) 16)
  assert_eq(round(area(Circle(1)) 2) 3.14)
end

test "perimetro"
  assert_eq(perimeter(Rect(2 3)) 10)
  assert_eq(perimeter(Square(4)) 16)
  assert_eq(round(perimeter(Circle(1)) 2) 6.28)
end

test "nome" = assert_eq([Circle(1) Rect(1 2) Square(3)] |> map(name_of) ["cerchio" "rettangolo" "quadrato"])

test "area totale" = assert_eq(total_area([Rect(2 3) Square(2) Rect(1 1)]) 11)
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
            r#"# Esercizio 23 · Scegliere con `match`  ★★☆
#
# `match` confronta un valore con dei pattern, in ordine, e dà il risultato
# del primo che corrisponde:
#   fn describe(n) = match n
#     0 -> "zero"
#     n if n < 0 -> "negativo"
#     _ -> "positivo"
#   end
# I pattern possono essere numeri, testi, costruttori, liste (`[]`, `[x]`,
# `[x ..rest]`) o record (`{name}`).
#
# Consegna
#   - `next_light(light)`: la luce che viene dopo: Green, poi Orange, poi
#     Red, poi di nuovo Green;
#   - `can_go(light)`: true solo per Green;
#   - `describe(list)`: "vuota" per [], "uno: 7" per [7], "due: 1 e 2"
#     per [1 2], e "molti, a partire da 5" per le liste più lunghe;
#   - `greeting(person)`: per un record con un campo `title`,
#     "Ciao, Dr Hopper"; altrimenti, con solo `name`, "Ciao, Grace".
#
# Suggerimenti
#   1. Ognuna delle tre luci è un caso del `match`.
#   2. `[a b]` corrisponde alle liste di esattamente due elementi,
#      `[first ..]` alle liste di almeno un elemento: metti per primi i
#      pattern più precisi.
#   3. `{title last}` corrisponde ai record che hanno almeno questi campi.
#
# Controlla il tuo lavoro:  rythme exercise check 23-match.ry
#                       o:  rythme test 23-match.ry

type Light = Green | Orange | Red

fn next_light(light) = fail("da fare")

fn can_go(light) = fail("da fare")

fn describe(list) = fail("da fare")

fn greeting(person) = fail("da fare")

# --- Test (non cambiarli) ---

test "luce successiva"
  assert_eq(next_light(Green) Orange)
  assert_eq(next_light(Orange) Red)
  assert_eq(next_light(Red) Green)
end

test "si può passare"
  assert_eq(can_go(Green) true)
  assert_eq(can_go(Orange) false)
  assert_eq(can_go(Red) false)
end

test "descrivi"
  assert_eq(describe([]) "vuota")
  assert_eq(describe([7]) "uno: 7")
  assert_eq(describe([1 2]) "due: 1 e 2")
  assert_eq(describe([5 6 7]) "molti, a partire da 5")
end

test "saluto"
  assert_eq(greeting({title: "Dr" last: "Hopper" name: "Grace"}) "Ciao, Dr Hopper")
  assert_eq(greeting({name: "Grace"}) "Ciao, Grace")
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
            r#"# Esercizio 24 · Alberi  ★★★
#
# Un tipo può contenere se stesso. Un albero binario è o vuoto (`Leaf`), o
# un nodo con un valore e due alberi più piccoli, alla sua sinistra e alla sua
# destra. Le funzioni sugli alberi seguono la forma del tipo: un caso per
# `Leaf`, uno per `Node`, che chiama se stessa sui due lati.
#
# Consegna
#   - `size(tree)`: quanti valori contiene l'albero;
#   - `total(tree)`: la somma dei suoi valori;
#   - `depth(tree)`: il numero di livelli (0 per una Leaf);
#   - `insert(tree x)`: un albero di ricerca è un albero in cui i valori a
#     sinistra di un nodo sono più piccoli del suo valore, e gli altri a
#     destra; dai l'albero di ricerca con x aggiunto (un nuovo Node al posto
#     di una Leaf);
#   - `to_list(tree)`: i valori, da sinistra a destra.
#
# Suggerimenti
#   1. `fn size(Leaf) = 0` e `fn size(Node(left _ right)) = ...`.
#   2. `max(a b)` dà il più grande di due numeri.
#   3. `insert` dà un nuovo albero: `Node(insert(left x) value right)`
#      quando x va a sinistra.
#   4. `to_list` di un nodo è: la lista della sinistra, poi il valore, poi
#      la lista della destra (`+` unisce le liste).
#
# Controlla il tuo lavoro:  rythme exercise check 24-trees.ry
#                       o:  rythme test 24-trees.ry

type Tree = Leaf | Node(left value right)

fn size(tree) = fail("da fare")

fn total(tree) = fail("da fare")

fn depth(tree) = fail("da fare")

fn insert(tree x) = fail("da fare")

fn to_list(tree) = fail("da fare")

# --- Test (non cambiarli) ---

#       5
#      / \
#     3   8
#    /
#   1
small = Node(Node(Node(Leaf 1 Leaf) 3 Leaf) 5 Node(Leaf 8 Leaf))

test "dimensione"
  assert_eq(size(Leaf) 0)
  assert_eq(size(small) 4)
end

test "totale" = assert_eq(total(small) 17)

test "profondità"
  assert_eq(depth(Leaf) 0)
  assert_eq(depth(small) 3)
end

test "inserisci"
  assert_eq(insert(Leaf 4) Node(Leaf 4 Leaf))
  assert_eq(insert(Node(Leaf 4 Leaf) 2) Node(Node(Leaf 2 Leaf) 4 Leaf))
end

test "in lista" = assert_eq(to_list(small) [1 3 5 8])

test "ordinare con un albero" = assert_eq([7 2 9 4 1] |> fold(Leaf insert) |> to_list [1 2 4 7 9])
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
            r#"# Esercizio 25 · Una piccola calcolatrice  ★★★
#
# Un calcolo come (1 + 2) × 3 è un albero: la moltiplicazione ha due parti,
# l'addizione e 3. Con un tipo, un programma può contenere dei calcoli,
# calcolarli e mostrarli.
#
# Consegna
#   - `evaluate(expr)`: il valore del calcolo;
#   - `show(expr)`: il calcolo come testo, con le parentesi intorno a ogni
#     addizione e moltiplicazione: "((1 + 2) * 3)", e una negazione scritta
#     "-x" ("-4", "-(1 + 2)");
#   - `count_numbers(expr)`: quanti numeri contiene il calcolo;
#   - `simplify(expr)`: lo stesso calcolo, in cui `Add(e Num(0))`,
#     `Mul(e Num(1))` (e lo stesso con il numero a sinistra) sono sostituiti
#     da e, a ogni livello.
#
# Suggerimenti
#   1. Un caso per costruttore: `fn evaluate(Num(n)) = n`,
#      `fn evaluate(Add(a b)) = evaluate(a) + evaluate(b)`...
#   2. `show(Neg(e))` è "-" seguito da `show(e)`.
#   3. In `simplify`, semplifica prima entrambe le parti, poi guarda il
#      risultato con un `match`.
#
# Controlla il tuo lavoro:  rythme exercise check 25-expressions.ry
#                       o:  rythme test 25-expressions.ry

type Expr = Num(value) | Add(left right) | Mul(left right) | Neg(inner)

fn evaluate(expr) = fail("da fare")

fn show(expr) = fail("da fare")

fn count_numbers(expr) = fail("da fare")

fn simplify(expr) = fail("da fare")

# --- Test (non cambiarli) ---

calculation = Mul(Add(Num(1) Num(2)) Num(3))

test "valuta"
  assert_eq(evaluate(Num(4)) 4)
  assert_eq(evaluate(calculation) 9)
  assert_eq(evaluate(Neg(calculation)) -9)
end

test "mostra"
  assert_eq(show(calculation) "((1 + 2) * 3)")
  assert_eq(show(Neg(Num(4))) "-4")
  assert_eq(show(Neg(Add(Num(1) Num(2)))) "-(1 + 2)")
end

test "conta i numeri" = assert_eq(count_numbers(Add(calculation Neg(Num(5)))) 4)

test "semplifica"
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
            r#"# Esercizio 26 · Un valore che può mancare: Option  ★★☆
#
# Rythme non ha `null`. Una funzione che può non trovare niente restituisce
# un Option: `Some(value)` quando c'è un valore, `None` altrimenti. `match`
# gestisce i due casi, e `unwrap_or(option default)` dà il valore o uno
# predefinito.
#   fn first_of([]) = None
#   fn first_of([x ..]) = Some(x)
#
# Consegna
#   - `safe_divide(a b)`: `Some(a / b)`, o `None` quando b è 0;
#   - `find_age(people name)`: l'età della persona con questo nome, come
#     Option (people è una lista di record `{name age}`);
#   - `age_or_unknown(people name)`: un testo, "36" per una persona nota e
#     "sconosciuta" altrimenti;
#   - `first_long_word(words)`: la prima parola con più di 5 caratteri,
#     come Option;
#   - `add_options(a b)`: `Some(x + y)` quando a è `Some(x)` e b è
#     `Some(y)`, `None` altrimenti.
#
# Suggerimenti
#   1. `find(list f)` dà il primo elemento per cui f è vera, come Option;
#      `map(option f)` applica f al valore dentro, se c'è.
#   2. `match find_age(people name)` con i casi `Some(age)` e `None`.
#   3. `match [a b]` con un caso `[Some(x) Some(y)]` e un caso `_`.
#
# Controlla il tuo lavoro:  rythme exercise check 26-option.ry
#                       o:  rythme test 26-option.ry

fn safe_divide(a b) = fail("da fare")

fn find_age(people name) = fail("da fare")

fn age_or_unknown(people name) = fail("da fare")

fn first_long_word(words) = fail("da fare")

fn add_options(a b) = fail("da fare")

# --- Test (non cambiarli) ---

people = [{name: "Ada" age: 36} {name: "Alan" age: 41}]

test "divisione sicura"
  assert_eq(safe_divide(10 4) Some(2.5))
  assert_eq(safe_divide(1 0) None)
end

test "trova l'età"
  assert_eq(find_age(people "Alan") Some(41))
  assert_eq(find_age(people "Grace") None)
end

test "età o sconosciuta"
  assert_eq(age_or_unknown(people "Ada") "36")
  assert_eq(age_or_unknown(people "Grace") "sconosciuta")
end

test "prima parola lunga"
  assert_eq(first_long_word(["a" "functional" "language"]) Some("functional"))
  assert_eq(first_long_word(["short" "words"]) None)
end

test "somma di Option"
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
            r#"# Esercizio 27 · Un'operazione che può fallire: Result  ★★☆
#
# Rythme non ha eccezioni. Una funzione che può fallire restituisce un
# Result: `Ok(value)` quando ha funzionato, `Err(message)` altrimenti. Chi
# chiama deve guardare i due casi: nessun errore può essere dimenticato.
#   parse_int("42")       # Ok(42)
#   parse_int("forty")    # Err("\"forty\" non è un numero intero")
#
# Consegna
#   - `checked_divide(a b)`: `Ok(a / b)`, o `Err("divisione per zero")`;
#   - `parse_age(text)`: l'età scritta nel testo, come Result:
#     `Err("non è un numero")` se il testo non è un numero intero,
#     `Err("un'età non può essere negativa")` sotto 0,
#     `Err("troppo vecchio")` sopra 150, e `Ok(age)` altrimenti;
#   - `describe(result)`: "ok: 42" per `Ok(42)` e "errore: troppo vecchio"
#     per `Err("troppo vecchio")`;
#   - `check_code(code)`: `Ok(code)` se ha almeno 8 caratteri e contiene
#     una cifra; altrimenti un Err con il primo problema trovato:
#     "troppo corto" o "nessuna cifra".
#
# Suggerimenti
#   1. `match parse_int(text)` con i casi `Err(_)`, `Ok(n) if n < 0`,
#      `Ok(n) if n > 150` e `Ok(n)`.
#   2. `any(chars(code) is_digit)` dice se c'è una cifra.
#
# Controlla il tuo lavoro:  rythme exercise check 27-result.ry
#                       o:  rythme test 27-result.ry

fn checked_divide(a b) = fail("da fare")

fn parse_age(text) = fail("da fare")

fn describe(result) = fail("da fare")

fn check_code(code) = fail("da fare")

# --- Test (non cambiarli) ---

test "divisione controllata"
  assert_eq(checked_divide(9 3) Ok(3))
  assert_eq(checked_divide(1 0) Err("divisione per zero"))
end

test "leggi l'età"
  assert_eq(parse_age("36") Ok(36))
  assert_eq(parse_age(" 7 ") Ok(7))
  assert_eq(parse_age("sette") Err("non è un numero"))
  assert_eq(parse_age("-1") Err("un'età non può essere negativa"))
  assert_eq(parse_age("200") Err("troppo vecchio"))
end

test "descrivi"
  assert_eq(describe(Ok(42)) "ok: 42")
  assert_eq(describe(Err("troppo vecchio")) "errore: troppo vecchio")
  assert_eq(describe(parse_age("-5")) "errore: un'età non può essere negativa")
end

test "controlla il codice"
  assert_eq(check_code("rythme2024") Ok("rythme2024"))
  assert_eq(check_code("abc1") Err("troppo corto"))
  assert_eq(check_code("funzionale") Err("nessuna cifra"))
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
            r#"# Esercizio 28 · Passare gli errori con `?`  ★★★
#
# Scrivere un `match` dopo ogni passo che può fallire è lungo. `?` dopo un
# Result (o un Option) estrae il valore da `Ok(...)` (o `Some(...)`), oppure
# ferma subito la funzione e restituisce l'`Err(...)` (o `None`):
#   fn double_text(t)
#     n = parse_int(t)?          # si ferma qui se t non è un numero
#     Ok(n * 2)
#   end
#
# Consegna
#   - `add_texts(a b)`: la somma dei due numeri scritti in a e b, come
#     `Ok(sum)`, o l'errore di `parse_int`;
#   - `parse_point(text)`: per "3,4", `Ok({x: 3 y: 4})`; l'errore
#     `Err("atteso x,y")` se il testo non ha esattamente due parti separate
#     da una virgola, o l'errore di `parse_int` per una parte che non è un
#     numero;
#   - `sum_of_texts(texts)`: la somma dei numeri scritti in una lista di
#     testi, o il primo errore;
#   - `ratio_of_texts(a b)`: a / b per due numeri scritti in testi, o il
#     primo errore, con `Err("divisione per zero")` quando b è 0.
#
# Suggerimenti
#   1. `Ok(parse_int(a)? + parse_int(b)?)`
#   2. `match split(text ",")` con i casi `[x y]` e `_`.
#   3. Per una lista, usa la ricorsione: `sum_of_texts([])` è `Ok(0)`; per
#      `[t ..rest]`, prendi il numero di t e la somma di rest, entrambi con
#      `?`.
#   4. `?` si può usare su qualsiasi funzione che dà un Result, anche sulle
#      tue.
#
# Controlla il tuo lavoro:  rythme exercise check 28-question-mark.ry
#                       o:  rythme test 28-question-mark.ry

fn add_texts(a b) = fail("da fare")

fn parse_point(text) = fail("da fare")

fn sum_of_texts(texts) = fail("da fare")

fn ratio_of_texts(a b) = fail("da fare")

# --- Test (non cambiarli) ---

test "somma di testi"
  assert_eq(add_texts("2" "40") Ok(42))
  assert(is_err(add_texts("2" "quaranta")) "quaranta non è un numero")
end

test "leggi un punto"
  assert_eq(parse_point("3,4") Ok({x: 3 y: 4}))
  assert_eq(parse_point("3") Err("atteso x,y"))
  assert_eq(parse_point("1,2,3") Err("atteso x,y"))
  assert(is_err(parse_point("3,quattro")) "quattro non è un numero")
end

test "somma dei testi"
  assert_eq(sum_of_texts(["1" "2" "3"]) Ok(6))
  assert_eq(sum_of_texts([]) Ok(0))
  assert_eq(sum_of_texts(["1" "x" "y"]) parse_int("x"))
end

test "rapporto di testi"
  assert_eq(ratio_of_texts("9" "2") Ok(4.5))
  assert_eq(ratio_of_texts("9" "0") Err("divisione per zero"))
  assert(is_err(ratio_of_texts("nove" "0")) "nove non è un numero")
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
            r#"# Esercizio 29 · Un piccolo progetto: contare le parole  ★★★
#
# Tutto insieme: testi, liste, record, pipeline e Option, per un programma
# che analizza un testo.
#
# Consegna
#   - `words_of(text)`: le parole del testo, in minuscolo, senza la
#     punteggiatura `.`, `,`, `!` e `?`;
#   - `frequencies(text)`: una lista di coppie `[word count]`, dalla parola
#     più frequente alla meno frequente, e in ordine alfabetico per le
#     parole che compaiono lo stesso numero di volte;
#   - `most_frequent(text)`: la parola più frequente, come Option (`None`
#     per un testo senza parole);
#   - `report(text n)`: le n parole più frequenti, una per riga, ognuna
#     come "parola: conteggio".
#
# Suggerimenti
#   1. `replace` quattro volte (o `fold` sulla lista ["." "," "!" "?"]),
#      poi `lower` e `split`.
#   2. `group_by(words fn(w) = w)` dà un record `{word: [word word]}`,
#      e `entries(record)` la lista delle sue coppie `[name value]`.
#   3. `sort_by` è stabile: ordina prima per parola, poi per conteggio (il
#      più grande per primo, con `fn([_ n]) = -n`).
#   4. `first(list)` dà un Option, e `map(option f)` cambia il valore
#      dentro.
#   5. `join(lines "\n")` mette ogni elemento su una riga a sé.
#
# Controlla il tuo lavoro:  rythme exercise check 29-word-counts.ry
#                       o:  rythme test 29-word-counts.ry

fn words_of(text) = fail("da fare")

fn frequencies(text) = fail("da fare")

fn most_frequent(text) = fail("da fare")

fn report(text n) = fail("da fare")

# --- Test (non cambiarli) ---

poem = "The cat sat. The dog sat! Did the cat see the dog?"

test "parole" = assert_eq(words_of("Hello, World! Hello?") ["hello" "world" "hello"])

test "frequenze"
  assert_eq(frequencies("b a b c a b") [["b" 3] ["a" 2] ["c" 1]])
  assert_eq(frequencies(poem) |> take(3) [["the" 4] ["cat" 2] ["dog" 2]])
end

test "la più frequente"
  assert_eq(most_frequent(poem) Some("the"))
  assert_eq(most_frequent(" ... ") None)
end

test "resoconto" = assert_eq(report(poem 3) "the: 4\ncat: 2\ndog: 2")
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
            r#"# Esercizio 30 · I test trovano i bug  ★★★
#
# Un test controlla un pezzo di codice: `test "nome" = assert_eq(actual
# expected)`. Quando fallisce, `rythme test` mostra i due valori: il bug è da
# qualche parte tra di loro.
#
# Consegna
#   Le funzioni qui sotto sono già scritte, ma ognuna ha un bug.
#   1. Esegui i test e leggi cosa fallisce.
#   2. Correggi le funzioni (non i test!) finché ogni test passa.
#   3. Poi scrivi un tuo test per `clamp`, alla fine del file: cosa
#      dovrebbe dare `clamp(5 5 5)`?
#
#   - `clamp(x low high)`: x riportato tra low e high;
#   - `median(list)`: il valore centrale della lista ordinata, o la media dei
#     due valori centrali quando la lista ha una lunghezza pari;
#   - `count_words(text)`: quante parole ha il testo.
#
# Suggerimenti
#   1. Leggi le righe `ottenuto:` e `atteso:` del primo fallimento, e
#      calcola a mano cosa fa la funzione con questi argomenti.
#   2. `debug(value)` mostra un valore mentre il programma gira, e lo
#      restituisce invariato: `debug(sorted)`.
#   3. Cosa fa `split` senza separatore con più spazi?
#
# Controlla il tuo lavoro:  rythme exercise check 30-testing.ry
#                       o:  rythme test 30-testing.ry

fn clamp(x low high) = max(high min(x low))

fn median(list)
  middle = len(list) // 2
  if is_even(len(list)) then (list[middle - 1] + list[middle]) / 2 else list[middle]
end

fn count_words(text) = len(split(text " "))

# --- Test (non cambiarli) ---

test "clamp"
  assert_eq(clamp(15 0 10) 10)
  assert_eq(clamp(-5 0 10) 0)
  assert_eq(clamp(5 0 10) 5)
end

test "mediana di un numero dispari di valori"
  assert_eq(median([1 2 3]) 2)
  assert_eq(median([3 1 2]) 2)
end

test "mediana di un numero pari di valori" = assert_eq(median([4 1 3 2]) 2.5)

test "conta le parole"
  assert_eq(count_words("one two three") 3)
  assert_eq(count_words("  one   two ") 2)
end

# Il tuo test:
"#,
        ),
        // ----- CSV and seeded random (crates/rythme-vm/src/builtins/csv.rs, crates/rythme-vm/src/builtins.rs, src/main.rs, crates/rythme-vm/src/help.rs)
        // crates/rythme-vm/src/builtins/csv.rs
        ("line {line}, column {column}: the quote that starts this field is never closed (a quote inside a field is written twice: \"\")", "riga {line}, colonna {column}: le virgolette che aprono questo campo non vengono mai chiuse (le virgolette dentro un campo si scrivono due volte: \"\")"),
        ("line {line}, column {column}: a quote in the middle of a field: put the whole field between quotes, and write each quote inside it twice (\"5\"\" screen\")", "riga {line}, colonna {column}: virgolette in mezzo a un campo: metti tutto il campo tra virgolette, e scrivi due volte ogni virgoletta al suo interno (\"5\"\" schermo\")"),
        ("line {line}, column {column}: after the quote that closes a field comes {sep} or the end of the line, not {c}", "riga {line}, colonna {column}: dopo le virgolette che chiudono un campo viene {sep} o la fine della riga, non {c}"),
        ("line {line}: the header names the column \"{name}\" twice", "riga {line}: l'intestazione nomina due volte la colonna \"{name}\""),
        ("line {line}: {got} field(s), but the header has {wanted} column(s)", "riga {line}: {got} campo/i, ma l'intestazione ha {wanted} colonna/e"),
        ("line {line}: this table has too many rows or fields (more than {MAX_LIST})", "riga {line}: questa tabella ha troppe righe o troppi campi (più di {MAX_LIST})"),
        ("a tab", "una tabulazione"),
        ("a space", "uno spazio"),
        ("`{f}` cannot use {c} as separator: it has another meaning in CSV", "`{f}` non può usare {c} come separatore: in CSV ha un altro significato"),
        ("the separator of `{f}` is one character, not \"{s}\"", "il separatore di `{f}` è un solo carattere, non \"{s}\""),
        ("the usual separators: \",\" (by default), \";\" (French spreadsheets), \"\\t\" (a tab)", "i separatori abituali: \",\" (predefinito), \";\" (fogli di calcolo francesi), \"\\t\" (una tabulazione)"),
        ("`csv_format`: the field {column} of row {row} must be a text, a number or a Bool, but it is {got}", "`csv_format`: il campo {column} della riga {row} deve essere un testo, un numero o un Bool, ma è {got}"),
        ("turn it into a text first, with `text(x)` or `unwrap_or(x \"\")`", "trasformalo prima in testo, con `text(x)` o `unwrap_or(x \"\")`"),
        ("`csv_format`: record {number} has the fields {{{these}}}, but the first one has {{{wanted}}}: every record must have the same fields", "`csv_format`: il record {number} ha i campi {{{these}}}, ma il primo ha {{{wanted}}}: ogni record deve avere gli stessi campi"),
        ("a record, like the first row", "un record, come la prima riga"),
        ("a list of fields", "una lista di campi"),
        ("`csv_format`: row {number} must be {wanted}, but it is {got}", "`csv_format`: la riga {number} deve essere {wanted}, ma è {got}"),
        ("`csv_format` takes a list of rows: lists of fields ([[\"name\" \"age\"] [\"Ada\" 36]]) or records ([{{name: \"Ada\" age: 36}}])", "`csv_format` prende una lista di righe: liste di campi ([[\"name\" \"age\"] [\"Ada\" 36]]) o record ([{{name: \"Ada\" age: 36}}])"),
        // src/main.rs
        ("the seed must be a whole number, like `rythme run --seed 42 game.ry`, not `{v}`", "il seme deve essere un numero intero, come `rythme run --seed 42 game.ry`, non `{v}`"),
        ("`--seed` needs a whole number, like `rythme run --seed 42 game.ry`", "`--seed` richiede un numero intero, come `rythme run --seed 42 game.ry`"),
        // crates/rythme-vm/src/builtins.rs
        ("Makes the draws of `random` and `shuffle` that follow the same on every run: the same seed (a whole number) gives the same draws, with the same version of Rythme. For tests and classes; `rythme run --seed N file.ry` does the same from the command line.", "Rende uguali a ogni esecuzione le estrazioni di `random` e `shuffle` che seguono: lo stesso seme (un numero intero) dà le stesse estrazioni, con la stessa versione di Rythme. Per i test e le lezioni; `rythme run --seed N file.ry` fa lo stesso dalla riga di comando."),
        ("Reads a CSV table (a spreadsheet saved as text): `Ok(list of rows)`, each row a list of texts, or `Err(message)` saying at which line and column the text is not valid CSV. A field between quotes may hold separators, line breaks and quotes (written twice). The separator is \",\" unless given: \";\" for French spreadsheets, \"\\t\" for tabs. See `rythme help csv`.", "Legge una tabella CSV (un foglio di calcolo salvato come testo): `Ok(lista di righe)`, ogni riga una lista di testi, o `Err(messaggio)` che dice a quale riga e colonna il testo non è CSV valido. Un campo tra virgolette può contenere separatori, a capo e virgolette (scritte due volte). Il separatore è \",\" se non indicato: \";\" per i fogli di calcolo francesi, \"\\t\" per le tabulazioni. Vedi `rythme help csv`."),
        ("Reads a CSV table whose first line names the columns: `Ok(list of records)`, one record for each other line, with one field for each column, in their order, holding a text. `Err(message)` when the text is not valid CSV, when a line does not have as many fields as the header, or when two columns have the same name. To get numbers, use `parse_int` or `parse_float` on the fields.", "Legge una tabella CSV la cui prima riga nomina le colonne: `Ok(lista di record)`, un record per ogni altra riga, con un campo per ogni colonna, nel loro ordine, che contiene un testo. `Err(messaggio)` quando il testo non è CSV valido, quando una riga non ha tanti campi quanti l'intestazione, o quando due colonne hanno lo stesso nome. Per ottenere numeri, usa `parse_int` o `parse_float` sui campi."),
        ("Writes rows as a CSV text, each one on its line, ended by a line break. The rows are lists of fields, or records: then a first line names their fields. A field is a text, a number or a Bool, put between quotes only when it needs them (a separator, a quote or a line break inside). The separator is \",\" unless given.", "Scrive delle righe come testo CSV, ognuna sulla sua riga, terminata da un a capo. Le righe sono liste di campi, o record: allora una prima riga nomina i loro campi. Un campo è un testo, un numero o un Bool, messo tra virgolette solo quando ne ha bisogno (un separatore, delle virgolette o un a capo al suo interno). Il separatore è \",\" se non indicato."),
        // crates/rythme-vm/src/help.rs
        (
            r#"CSV: THE TABLES OF SPREADSHEETS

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
  csv_parse("a,b\"c")   # Err("line 1, column 4: a quote in the middle of a field: ...")"#,
            r#"CSV: LE TABELLE DEI FOGLI DI CALCOLO

Un testo CSV è una tabella: una riga per riga di testo, i campi separati da
virgole. Ogni foglio di calcolo (LibreOffice, Excel, Google Sheets...) lo
apre e lo salva.

  csv_parse("name,age\nAda,36")              # Ok([["name" "age"] ["Ada" "36"]])
  csv_records("name,age\nAda,36")            # Ok([{name: "Ada" age: "36"}])
  csv_format([["name" "age"] ["Ada" 36]]) # "name,age\nAda,36\n"
  csv_format([{name: "Ada" age: 36}])       # lo stesso testo: i record danno un'intestazione

Con i file
  match read_file("grades.csv").and_then(csv_records)
    Ok(rows) -> print(len(rows) "studenti")
    Err(e) -> print("Errore: {e}")
  end
  unwrap(write_file("copy.csv" csv_format(rows)))

Le regole (RFC 4180)
  Un campo tra virgolette può contenere virgole, a capo e virgolette, scritte
  due volte: "say ""hi""" è il campo  say "hi"  ; csv_format aggiunge le
  virgolette solo dove servono.
  Le righe finiscono con \n o \r\n (Windows); l'ultima può non avere l'a capo.
  Le righe vuote vengono saltate; gli spazi restano come sono nel file.
  Ogni campo è un testo: parse_int(r.age) o parse_float(r.price) danno numeri.
  csv_records: la prima riga nomina le colonne, che diventano i campi dei
  record (r.name; get(r "first name") per un nome con spazi); ogni riga deve
  avere tanti campi quanti l'intestazione.

Un altro separatore: l'ultimo argomento
  ";" (fogli di calcolo in francese, dove la virgola è il separatore
  decimale), "\t" (tabulazioni), "|"...
  csv_parse("a;b" ";")                      # Ok([["a" "b"]])
  csv_format(rows ";")

Un testo che non è CSV valido dà Err, che dice dove (riga e colonna):
  csv_parse("a,b\"c")   # Err("riga 1, colonna 4: virgolette in mezzo a un campo: ...")"#,
        ),
        (
            r#"RANDOM: CHANCE, AND THE SAME CHANCE AGAIN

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
rythme test --seed N (see rythme help tests)."#,
            r#"RANDOM: IL CASO, E DI NUOVO LO STESSO CASO

  random()                   # un numero decimale da 0 (incluso) a 1 (escluso)
  random(1 6)               # un numero intero da 1 a 6, entrambi inclusi
  random(["a" "b" "c"])    # un elemento della lista
  shuffle([1 2 3])         # la lista in un ordine casuale

Ogni esecuzione estrae altri valori. Per avere di nuovo le stesse estrazioni
(un test, una lezione in cui tutti vedono la stessa partita, un errore da
ritrovare), dai un seme:

  random_seed(42)                  # nel programma: le estrazioni che seguono
  rythme run --seed 42 game.ry     # dalla riga di comando: tutta l'esecuzione

Lo stesso seme dà le stesse estrazioni, nello stesso ordine, con la stessa
versione di Rythme (un'altra versione può estrarre altri valori). Senza seme,
non cambia niente: ogni esecuzione è diversa.

In un test, chiama random_seed all'inizio: le sue estrazioni allora non
dipendono dai test precedenti.
  test "un lancio di dado resta tra 1 e 6"
    random_seed(7)
    assert(all(map(1..100 fn(_) = random(1 6)) fn(d) = d >= 1 and d <= 6))
  end

I test di proprietà (check_all, sample) hanno il loro seme:
rythme test --seed N (vedi rythme help tests)."#,
        ),
        // ----- the debugger (src/debug/, crates/rythme-vm/src/help.rs)
        ("this file is not part of the program being debugged", "questo file non fa parte del programma in debug"),
        ("top level", "livello principale"),
        (" [tail call, replaced {by}]", " [chiamata in coda, ha sostituito {by}]"),
        ("`{name}` gave {}", "`{name}` ha dato {}"),
        ("error: {}", "errore: {}"),
        ("Locals", "Locali"),
        ("Globals", "Globali"),
        ("result of {name}", "risultato di {name}"),
        ("no source to give: the files are on the disk", "nessun sorgente da dare: i file sono sul disco"),
        ("unknown request `{cmd}`", "richiesta sconosciuta `{cmd}`"),
        ("the program is running: pause it first", "il programma è in esecuzione: prima mettilo in pausa"),
        ("which program? Give its path in `program`, like \"${{file}}\"", "quale programma? Indica il suo percorso in `program`, come \"${{file}}\""),
        ("the program has errors: see the debug console", "il programma ha errori: vedi la console di debug"),
        ("the program is not running: `{cmd}` has nothing to show", "il programma non è in esecuzione: `{cmd}` non ha niente da mostrare"),
        ("the program has ended: `{cmd}` has nothing to show", "il programma è finito: `{cmd}` non ha niente da mostrare"),
        ("`print` shows the value of one expression, like `print n * 2` or `print len(xs)`", "`print` mostra il valore di un'espressione, come `print n * 2` o `print len(xs)`"),
        ("`{name}` has an effect: the debugger only computes values, without changing anything", "`{name}` ha un effetto: il debugger calcola solo valori, senza cambiare niente"),
        ("no code where the program can pause on line {line} of {name} or after it", "nessun codice dove il programma possa fermarsi alla riga {line} di {name} o dopo"),
        ("no function named `{name}` in the program", "nessuna funzione chiamata `{name}` nel programma"),
        (": did you mean `{best}`?", ": intendevi `{best}`?"),
        (
            r#"Commands (short forms in parentheses):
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
An empty line repeats next, step, finish or continue."#,
            r#"Comandi (forme brevi tra parentesi):
  break 12         fermati alla riga 12 del programma (b)
  break file.ry:3  fermati alla riga 3 di un altro file del programma
  break fact       fermati ogni volta che inizia la funzione fact
  delete 2         togli il punto di interruzione 2; delete da solo li toglie tutti (d)
  breakpoints      elenca i punti di interruzione
  run              avvia il programma (r)
  continue         vai avanti fino al prossimo punto di interruzione (c)
  next             vai alla riga seguente, senza entrare nelle funzioni chiamate (n)
  step             vai alla riga seguente, entrando nelle funzioni chiamate (s)
  finish           vai avanti finché questa funzione dà il suo risultato (f)
  where            le chiamate in corso, con i loro argomenti (w)
  frame 2          guarda la chiamata numero 2 di where (print e locals la usano)
  print n * 2      il valore di un'espressione, calcolato nella chiamata corrente (p)
  locals           i nomi della chiamata corrente e i loro valori (l)
  list             le righe intorno a quella corrente
  help             questo elenco (h)
  quit             ferma il programma e il debugger (q)
Una riga vuota ripete next, step, finish o continue."#,
        ),
        ("unknown command `{word}`", "comando sconosciuto `{word}`"),
        (" (`help` lists the commands)", " (`help` elenca i comandi)"),
        ("break where? A line (`break 12`), a file and a line (`break geometry.ry:3`) or a function (`break fact`)", "fermarsi dove? Una riga (`break 12`), un file e una riga (`break geometry.ry:3`) o una funzione (`break fact`)"),
        ("no file `{name}` in the program (its files: {})", "nessun file `{name}` nel programma (i suoi file: {})"),
        ("breakpoint {n} at {shown_at}", "punto di interruzione {n} in {shown_at}"),
        ("breakpoint {n} at {shown_at} (line {line} has no code where the program can pause)", "punto di interruzione {n} in {shown_at} (la riga {line} non ha codice dove il programma possa fermarsi)"),
        ("breakpoint {n} at the start of `{arg}`", "punto di interruzione {n} all'inizio di `{arg}`"),
        ("`{arg}` is not a line number", "`{arg}` non è un numero di riga"),
        ("no breakpoints: add one with `break 12` or `break fact`", "nessun punto di interruzione: aggiungine uno con `break 12` o `break fact`"),
        ("start of `{name}`", "inizio di `{name}`"),
        ("all breakpoints removed", "tutti i punti di interruzione tolti"),
        ("breakpoint {n} removed", "punto di interruzione {n} tolto"),
        ("there is no breakpoint {n} (see `breakpoints`)", "non esiste il punto di interruzione {n} (vedi `breakpoints`)"),
        ("delete which breakpoint? Give its number, like `delete 1`", "quale punto di interruzione togliere? Indica il suo numero, come `delete 1`"),
        ("● breakpoint {}", "● punto di interruzione {}"),
        ("● breakpoint {n}: `{name}` starts", "● punto di interruzione {n}: inizia `{name}`"),
        ("✗ the program stops on an error: {msg}", "✗ il programma si ferma su un errore: {msg}"),
        ("  look at the values with where, locals and print; continue shows the whole message", "  guarda i valori con where, locals e print; continue mostra tutto il messaggio"),
        (" · depth {depth}", " · profondità {depth}"),
        (" ({rec} calls of `{name}` in progress)", " ({rec} chiamate di `{name}` in corso)"),
        ("  (a call in tail position: it took the place of the frame of `{by}`)", "  (una chiamata in coda: ha preso il posto della chiamata di `{by}`)"),
        ("the program is already running: continue goes on, quit stops it", "il programma è già in esecuzione: continue va avanti, quit lo ferma"),
        (" (replaced `{by}`: tail call)", " (ha sostituito `{by}`: chiamata in coda)"),
        ("`{name}` calls itself: {rec} calls in progress", "`{name}` chiama se stessa: {rec} chiamate in corso"),
        ("which call? A number from 0 to {}, as `where` shows them", "quale chiamata? Un numero da 0 a {}, come li mostra `where`"),
        ("no names here yet", "ancora nessun nome qui"),
        ("print what? An expression, like `print n` or `print len(xs) * 2`", "stampare cosa? Un'espressione, come `print n` o `print len(xs) * 2`"),
        ("debugger stopped", "debugger fermato"),
        ("the program is not running: `run` starts it (`step` pauses at its first line)", "il programma non è in esecuzione: `run` lo avvia (`step` si ferma alla sua prima riga)"),
        ("which file? Example: rythme debug factorial.ry (see `rythme help debug`)", "quale file? Esempio: rythme debug factorial.ry (vedi `rythme help debug`)"),
        ("Debugging {shown}. Pause somewhere with `break 12` or `break function`, then `run`; `help` lists the commands.", "Debug di {shown}. Fermati da qualche parte con `break 12` o `break funzione`, poi `run`; `help` elenca i comandi."),
        ("The program finished. `run` starts it again, `quit` leaves.", "Il programma è finito. `run` lo riavvia, `quit` esce."),
        ("The program stopped on an error. `run` starts it again, `quit` leaves.", "Il programma si è fermato su un errore. `run` lo riavvia, `quit` esce."),
        // src/profile.rs: rythme profile
        ("which file? Example: rythme profile hello.ry", "quale file? Esempio: rythme profile ciao.ry"),
        ("run a program and show where it spends its time", "esegue un programma e mostra dove passa il suo tempo"),
        ("`rythme profile` follows one run of a program: it has no `--watch`", "`rythme profile` segue una esecuzione di un programma: non ha `--watch`"),
        ("\nTime of the program: {}", "\nTempo del programma: {}"),
        ("function", "funzione"),
        ("calls", "chiamate"),
        ("its own time", "tempo proprio"),
        ("with its calls", "con le sue chiamate"),
        ("line", "riga"),
        ("time", "tempo"),
        ("(outside of any function)", "(fuori da ogni funzione)"),
        ("of Rythme", "di Rythme"),
        (r#"  --seed N        the same draws of random on every run
  --sandbox       no files, folders, environment variables, network
                  nor other programs
  --format json   the report as JSON, with every function and every line
  The program runs as with `rythme run`, more slowly: each call is followed.
  The report comes at the end, on the error output. Exit code: the program's."#, r#"  --seed N        gli stessi numeri a caso a ogni esecuzione
  --sandbox       niente file, cartelle, variabili d'ambiente, rete né altri
                  programmi
  --format json   il resoconto in JSON, con ogni funzione e ogni riga
  Il programma viene eseguito come con `rythme run`, più lentamente: ogni
  chiamata è seguita. Il resoconto arriva alla fine, sull'uscita di errore.
  Codice di uscita: quello del programma."#),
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
measure first, change after."#, r#"DOVE UN PROGRAMMA PASSA IL SUO TEMPO: rythme profile

`rythme profile` esegue un programma, poi dice dove è andato il suo tempo:

  rythme profile scores.ry

  funzione   chiam. tempo proprio    con le sue chiamate
  sort          10      61.20 ms  58 %        61.20 ms  58 %  di Rythme
  best          10      40.02 ms  38 %       101.22 ms  96 %  scores.ry:3

  riga         chiam.     tempo
  scores.ry:5     10   61.20 ms  58 %  sorted = sort(scores)

  chiamate              quante volte è stata chiamata: contato, non stimato
  tempo proprio         il tempo passato nella funzione stessa
  con le sue chiamate   lo stesso, con tutto ciò che chiama

Le funzioni sono nell'ordine del loro tempo proprio: la prima è quella da
migliorare. Una riga mostra il tempo di tutto ciò che parte da lei: le chiamate
scritte lì, o i giri del suo ciclo. Ciò che prende meno di mezzo per cento del
tempo non viene mostrato.

Le parole dopo il file sono gli argomenti del programma, come con
`rythme run`. Il programma va più piano, perché ogni chiamata è seguita: il
tempo di questo lavoro non è contato. Ciò che le funzioni `async` fanno nei
loro compiti non è seguito: il tempo di aspettarle è quello di `await`.

Ciò che spesso rende un programma più veloce:
  - una chiamata tolta da un ciclo, quando il risultato è uguale a ogni giro;
  - `xs[i] = v` e `d = put(d chiave v)`, che cambiano un valore dove si trova;
  - un insieme o un dizionario per cercare un valore, invece di `contains` su
    una lista.

`rythme profile --format json scores.ry` dà ogni funzione e ogni riga ai
programmi. Il punto in cui un programma è lento è raramente quello che si
crede: prima misura, poi cambia."#),
        (
            r#"THE DEBUGGER: rythme debug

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
The function `debug(value)` is something else: it prints a value and gives it back."#,
            r#"IL DEBUGGER: rythme debug

`rythme debug` esegue un programma e lo mette in pausa dove chiedi, per
guardare i valori dei suoi nomi mentre gira:

  rythme debug factorial.ry          poi scrivi i comandi al prompt (debug)

  break 12         fermati alla riga 12 (o alla riga seguente con del codice)
  break geo.ry:3   fermati alla riga 3 di un file che il programma usa
  break fact       fermati ogni volta che inizia la funzione fact
  run              avvia il programma (step: fermati alla sua prima riga)
  next             vai alla riga seguente, senza entrare nelle funzioni chiamate
  step             vai alla riga seguente, entrando nelle funzioni chiamate
  finish           vai avanti finché questa funzione dà il suo risultato, e mostralo
  continue         vai avanti fino al prossimo punto di interruzione
  where            le chiamate in corso, con i loro argomenti
  frame 1          guarda un'altra chiamata di where (print e locals la usano)
  print n * 2      il valore di un'espressione, calcolato dove si trova il programma
  locals           i nomi visibili qui e i loro valori
  list             le righe intorno a quella corrente
  delete 1         togli un punto di interruzione (breakpoints li elenca)
  quit             ferma

Una riga vuota ripete next, step, finish o continue.

Ogni pausa mostra la riga, la chiamata (fact(n = 2)) e la profondità:
quante chiamate sono in corso, e quante della stessa funzione quando chiama
se stessa. Una chiamata in coda (l'ultima cosa che una funzione fa) prende il
posto della chiamata di chi l'ha chiamata: il debugger lo dice, e where lo
mostra.

print calcola solo valori: le funzioni che stampano, leggono, scrivono file o
estraggono numeri a caso lì vengono rifiutate, così guardare non cambia mai
il programma. Quando un errore ferma il programma, il debugger si ferma dove
è successo, così puoi guardare i valori prima del messaggio.

In VS Code: l'estensione Rythme aggiunge il debugger (Esegui > Avvia debug,
o F5 su un file .ry): punti di interruzione nel margine, i valori dei nomi,
esegui istruzione/routine, esci da istruzione/routine. Altri editor possono
avviare `rythme dap`, che parla il Debug Adapter Protocol.
La funzione `debug(value)` è un'altra cosa: stampa un valore e lo restituisce."#,
        ),
        // crates/rythme-vm/src/check/annot.rs, crates/rythme-syntax/src/parser.rs: types written in the code
        ("a whole number is an Int, not a Float: write it with a decimal point (`2.0`), or convert it with `float(...)`", "un numero intero è un Int, non un Float: scrivilo con il punto decimale (`2.0`), o convertilo con `float(...)`"),
        ("a decimal number is a Float, not an Int: convert it with `int(...)`, `round(...)` or `floor(...)`", "un numero decimale è un Float, non un Int: convertilo con `int(...)`, `round(...)` o `floor(...)`"),
        ("change the value, or the type written for it; types written in the code are checked before running, and are never needed (see `rythme help types`)", "cambia il valore, o il tipo scritto per esso; i tipi scritti nel codice vengono controllati prima dell'esecuzione, e non sono mai obbligatori (vedi `rythme help types`)"),
        ("`{name}` is written `{w}`, but its value is {what}", "`{name}` è scritto `{w}`, ma il suo valore è {what}"),
        ("the type written for `{name}`", "il tipo scritto per `{name}`"),
        ("this value is {what}, but the type written for it is `{w}`", "questo valore è {what}, ma il tipo scritto per esso è `{w}`"),
        ("the type written here", "il tipo scritto qui"),
        ("not `{w}`", "non `{w}`"),
        ("`{v}` cannot be both {a} and {b} in this call to `{f}`", "`{v}` non può essere sia {a} sia {b} in questa chiamata a `{f}`"),
        ("`{v}` is {b} here", "qui `{v}` è {b}"),
        ("`{v}` is {a} here", "qui `{v}` è {a}"),
        ("a type variable like `{v}` stands for the same type everywhere in the types written for `{f}`", "una variabile di tipo come `{v}` indica lo stesso tipo ovunque nei tipi scritti per `{f}`"),
        ("`{f}` expects `{ws}` for `{param}`, but receives {what}", "`{f}` si aspetta `{ws}` per `{param}`, ma riceve {what}"),
        ("not `{ws}`", "non `{ws}`"),
        ("the type written for `{param}`", "il tipo scritto per `{param}`"),
        ("this function receives {what}, but `{param}` is written `{w}`", "questa funzione riceve {what}, ma `{param}` è scritto `{w}`"),
        ("`{f}` is written to give `{w}`, but gives {what}", "`{f}` è scritta per dare `{w}`, ma dà {what}"),
        ("the type written for the result of `{f}`", "il tipo scritto per il risultato di `{f}`"),
        ("`{f}` is written to give `{w}`, but its `?` may give back {what}", "`{f}` è scritta per dare `{w}`, ma il suo `?` può restituire {what}"),
        ("`?` gives back the `None` or `Err(...)` it stops on: write the result as an Option or a Result, like `-> Option(Int)`", "`?` restituisce il `None` o l'`Err(...)` su cui si ferma: scrivi il risultato come Option o Result, come `-> Option(Int)`"),
        ("unknown type `{name}`", "tipo sconosciuto `{name}`"),
        ("in Rythme, write `{best}`", "in Rythme, scrivi `{best}`"),
        ("the names of types start with an uppercase letter; a type variable, which stands for any type, is one lowercase letter, like `a`", "i nomi dei tipi iniziano con una lettera maiuscola; una variabile di tipo, che indica un tipo qualsiasi, è una sola lettera minuscola, come `a`"),
        ("`{name}` takes no type between parentheses", "`{name}` non prende nessun tipo tra parentesi"),
        ("write `{name}` alone", "scrivi `{name}` da solo"),
        ("a type is one of Rythme's (`Int`, `Float`, `Text`, `Bool`, `List`, `Dict`...) or one defined with `type`", "un tipo è uno di quelli di Rythme (`Int`, `Float`, `Text`, `Bool`, `List`, `Dict`...) o uno definito con `type`"),
        ("`{name}` takes one type: `{example}`", "`{name}` prende un tipo: `{example}`"),
        ("`{name}` takes two types: `{example}`", "`{name}` prende due tipi: `{example}`"),
        ("to write the type of `{name}`, put a space after `:`: `{name}: {ty} = ...`", "per scrivere il tipo di `{name}`, metti uno spazio dopo `:`: `{name}: {ty} = ...`"),
        ("`=` and a value", "`=` e un valore"),
        ("a name with a written type is given its value right away: `total: Float = 0.0`", "a un nome con un tipo scritto viene dato subito il suo valore: `total: Float = 0.0`"),
        ("`,`", "`,`"),
        ("to write the type of a parameter, put `:` right after its name, then a space: `x: {s}`", "per scrivere il tipo di un parametro, metti `:` subito dopo il suo nome, poi uno spazio: `x: {s}`"),
        ("`:` and the type of the field", "`:` e il tipo del campo"),
        ("`(`", "`(`"),
        ("`->` and the type of the result", "`->` e il tipo del risultato"),
        ("a type", "un tipo"),
        ("to write the type of a field, write its name first: `Circle(radius: Float)`", "per scrivere il tipo di un campo, scrivi prima il suo nome: `Circle(radius: Float)`"),
        ("a type is written like `Int`, `Text`, `List(Int)`, `[Int]`, `{{name: Text}}`, `fn(Int) -> Int` or `Shape`; see `rythme help types`", "un tipo si scrive come `Int`, `Text`, `List(Int)`, `[Int]`, `{{name: Text}}`, `fn(Int) -> Int` o `Shape`; vedi `rythme help types`"),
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
            r#"E027 — Un tipo scritto nel codice non corrisponde

Un tipo scritto nel codice, dopo `:` o `->`, è una promessa che `rythme check`
verifica prima dell'esecuzione: un valore che ha sicuramente un altro tipo
viene segnalato dove viene dato. Il tipo deve anche esistere.

Errato:  total: Float = 0              # 0 è un Int
Giusto:  total: Float = 0.0
Errato:  fn area(w: Int h: Int) -> Int = w * h
         area(2 "3")                  # "3" è un Text
Giusto:  area(2 3)
Errato:  fn label(n: Int) -> Text = n  # dà un Int
Giusto:  fn label(n: Int) -> Text = text(n)
Errato:  fn twice(x: int) = x * 2      # i nomi dei tipi iniziano con una maiuscola
Giusto:  fn twice(x: Int) = x * 2
Errato:  fn depth(t: Tree(Int Text))  # type Tree(a) prende un tipo
Giusto:  fn depth(t: Tree(Int))

I tipi scritti sono facoltativi: toglierne uno non cambia mai quello che un
programma fa. Altro: `rythme help types`."#,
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
            r#"E028 — Un modo di scrivere rimosso in Rythme 3.0

Rythme 3.0 ha un solo modo di scrivere ogni cosa. Gli altri, presi da Ruby,
sono stati rimossi; ognuno dà questo errore, che mostra cosa scrivere, e
`rythme fix file.ry` li riscrive tutti.

Rimosso:  "Hello #{name}"                Scrivi:  "Hello {name}"
Rimosso:  unless done then a else b      Scrivi:  if not done then a else b
Rimosso:  print "hi"   print x y         Scrivi:  print("hi")   print(x y)
Rimosso:  xs.map do |x| x * 2 end        Scrivi:  xs.map(fn(x) = x * 2)
Rimosso:  xs.filter { |x| x > 2 }        Scrivi:  xs.filter(fn(x) = x > 2)
Rimosso:  xs.each do |x| ... end         Scrivi:  for x in xs do ... end

Una funzione senza nome è sempre `fn(x) = ...` (o `fn(x)`, le sue righe,
poi `end`), data tra le parentesi della chiamata; una chiamata ha sempre le
parentesi. Le catene restano: `xs.filter(is_even).sum` e
`xs |> filter(is_even) |> sum` sono la stessa cosa.

Altro: `rythme help syntax`."#,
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
            r#"TIPI SCRITTI NEL CODICE (facoltativi)

Rythme trova i tipi da solo. Puoi anche scriverli dove aiutano a leggere il
codice; `rythme check` allora li verifica (E027):
  fn area(width: Int height: Int) -> Int = width * height
  total: Float = 0.0
  type Shape = Circle(radius: Float) | Rect(width: Float height: Float)
  [1 2] |> map(fn(n: Int) = n * 2)

I tipi
  Int  Float  Text  Bool  Unit  Symbol
  List(Int) or [Int]   Set(Text)   Dict(Text Int)
  Option(Int)   Result(Int Text)
  {name: Text age: Int}        un record con almeno questi campi
  fn(Int Int) -> Int           una funzione
  Shape                        un tipo definito con `type` (geometry.Shape
                               per un tipo di `use geometry`)
  Tree(Int)                    un tipo definito con parametri, con i suoi tipi
  a                            un tipo qualsiasi: una lettera minuscola, lo
                               stesso tipo ovunque in una definizione
  List, Dict, Set, Option, Result, Record, Function da soli: contenuto qualsiasi
  (anche Tree da solo)

  fn first_of(xs: List(a)) -> a = xs[0]
  first_of([1 2]) + 1         # il controllo sa che è un Int

Tipi con parametri: un tipo può prendere dei tipi, come List(Int)
  type Tree(a) = Leaf | Node(left: Tree(a) value: a right: Tree(a))
  type Pair(a b) = Pair(first: a second: b)

  fn depth(t: Tree(a)) -> Int = ...      un Tree di qualsiasi cosa
  fn total(t: Tree(Int)) -> Int = ...    un Tree di numeri interi
  total(Node(Leaf "two" Leaf))         E027: questo è un Tree(Text)

Una variabile di tipo è una lettera: una parola minuscola, come `int` o
`string`, viene presa per un tipo chiamato come in un altro linguaggio, e
`rythme check` dà il suo nome in Rythme.

I tipi scritti non sono mai obbligatori e non cambiano niente quando il
programma gira; gli editor e `rythme doc` li mostrano."#,
        ),
        ("`type {name} = {only}` does not give another name to `{only}`: it makes a new value, called `{only}`. Write `{only}` instead of `{name}`", "`type {name} = {only}` non dà un altro nome a `{only}`: crea un nuovo valore, chiamato `{only}`. Scrivi `{only}` al posto di `{name}`"),
        // crates/rythme-syntax/src/fix.rs, src/machine.rs: fixes and output for programs
        ("`{f}` is not available in the sandbox: a program run by a tool (`--sandbox`) cannot touch files or folders. Run it yourself: rythme file.ry", "`{f}` non è disponibile nella sandbox: un programma eseguito da uno strumento (`--sandbox`) non può toccare file né cartelle. Eseguilo tu: rythme file.ry"),
        ("Remove `{}`", "Togli `{}`"),
        ("\"not equal\" is written `!=`: `a != b`", "\"diverso da\" si scrive `!=`: `a != b`"),
        ("an anonymous function is written `fn(x) = x * 2`", "una funzione anonima si scrive `fn(x) = x * 2`"),
        (
            r#"on several lines, `if` is written:
  if x > 0 then
    "positive"
  else if x == 0 then
    "zero"
  else
    "negative"
  end"#,
            r#"su più righe, `if` si scrive:
  if x > 0 then
    "positivo"
  else if x == 0 then
    "zero"
  else
    "negativo"
  end"#,
        ),
        ("Rythme texts put values in by themselves: write `\"total: {{x}}\"`, without `f` in front", "i testi Rythme inseriscono i valori da soli: scrivi `\"total: {{x}}\"`, senza `f` davanti"),
        ("`--format` takes `json` or `text`, not `{v}`: `rythme check --format json file.ry`", "`--format` prende `json` o `text`, non `{v}`: `rythme check --format json file.ry`"),
        ("`--watch` does not go with `--format json`: run `rythme test --format json` again after each change", "`--watch` non va con `--format json`: esegui di nuovo `rythme test --format json` dopo ogni modifica"),
        ("unknown option `{bad}` for `rythme fix`; the options are: --dry-run, --all, --format json", "opzione sconosciuta `{bad}` per `rythme fix`; le opzioni sono: --dry-run, --all, --format json"),
        ("which file? Example: rythme fix hello.ry (or rythme fix --dry-run hello.ry to see the changes first)", "quale file? Esempio: rythme fix hello.ry (o rythme fix --dry-run hello.ry per vedere prima le modifiche)"),
        ("cannot write `{shown}`: {e}", "impossibile scrivere `{shown}`: {e}"),
        ("{shown}: nothing to fix", "{shown}: niente da correggere"),
        ("{shown}: {n} fix(es) to apply", "{shown}: {n} correzione/i da applicare"),
        ("{shown}: {n} fix(es) applied", "{shown}: {n} correzione/i applicata/e"),
        ("; {errors} error(s) and {warnings} warning(s) left: `rythme check {shown}`", "; restano {errors} errore/i e {warnings} avviso/i: `rythme check {shown}`"),
        // src/mcp.rs: the server for AI assistants
        ("`rythme mcp` takes no argument, not `{bad}`", "`rythme mcp` non prende argomenti, non `{bad}`"),
        (
            r#"rythme mcp: a Model Context Protocol server for AI assistants, on the standard input and output.
Its tools run (in a sandbox), check, test, format and fix Rythme code, and explain errors and functions.
Cursor and others: see the manual, section 7.10."#,
            r#"rythme mcp: un server Model Context Protocol per gli assistenti di IA, sull'input e sull'output standard.
I suoi strumenti eseguono (in una sandbox), controllano, testano, formattano e correggono codice Rythme, e spiegano errori e funzioni.
Cursor e gli altri: vedi il manuale, sezione 7.10."#,
        ),
        ("the program was stopped after {seconds} seconds: it may never end (a recursion without a base case?)", "il programma è stato fermato dopo {seconds} secondi: potrebbe non finire mai (una ricorsione senza caso base?)"),
        ("the program was stopped: it took more than {mb} MB of memory", "il programma è stato fermato: ha usato più di {mb} MB di memoria"),
        // crates/rythme-syntax/src/fix.rs, crates/rythme-syntax/src/suggest.rs: habits from other languages
        ("to add up a list, write `sum(xs)`; to combine its elements, `fold(xs 0 fn(acc x) = acc + x)`", "per sommare una lista, scrivi `sum(xs)`; per combinarne gli elementi, `fold(xs 0 fn(acc x) = acc + x)`"),
        ("a part of a list or a text is taken with a function: `slice(xs 1 3)`, `drop(xs 1)` (all but the first), `take(xs 2)` (the first two)", "una parte di una lista o di un testo si prende con una funzione: `slice(xs 1 3)`, `drop(xs 1)` (tutti tranne il primo), `take(xs 2)` (i primi due)"),
        ("the fields of a record are written with `:`: `{{{field}: value}}`", "i campi di un record si scrivono con `:`: `{{{field}: value}}`"),
        ("Rythme has no named arguments (`name=value`): give the values in order, like `round(x 2)` (`rythme help NAME` shows the order)", "Rythme non ha argomenti con nome (`name=value`): dai i valori in ordine, come `round(x 2)` (`rythme help NOME` mostra l'ordine)"),
        ("to choose how a value is written in a text, use a function: `{new}`", "per scegliere come si scrive un valore in un testo, usa una funzione: `{new}`"),
        ("the functions of numbers are built in: write `sqrt(x)`, `abs(x)`, `floor(x)`, `pi`... without `Math.`", "le funzioni dei numeri sono predefinite: scrivi `sqrt(x)`, `abs(x)`, `floor(x)`, `pi`... senza `Math.`"),
        ("Rythme has no generators: build the whole list (`map`, `filter`, `1..n`), or give a function to call", "Rythme non ha generatori di questo tipo: costruisci tutta la lista (`map`, `filter`, `1..n`), o dai una funzione da chiamare"),
        ("Add `use {stem}`", "Aggiungi `use {stem}`"),
        // crates/rythme-vm/src/builtins/ml.rs: vectors, matrices, statistics, chance
        ("`{f}` expects a list of numbers as argument {pos}, but its element {k} is {got}", "`{f}` si aspetta una lista di numeri come argomento {pos}, ma il suo elemento {k} è {got}"),
        ("a text is not a number: `parse_float(text)` reads one", "un testo non è un numero: `parse_float(text)` ne legge uno"),
        ("`{f}` expects a matrix (a list of rows, each a list of numbers) as argument {pos}, but its row {r} is {got}", "`{f}` si aspetta una matrice (una lista di righe, ognuna una lista di numeri) come argomento {pos}, ma la sua riga {r} è {got}"),
        ("a matrix of 2 rows and 3 columns: [[1 2 3] [4 5 6]]", "una matrice di 2 righe e 3 colonne: [[1 2 3] [4 5 6]]"),
        ("`{f}`: argument {pos} is not a matrix: its row 0 has {cols} number(s), but its row {r} has {n}", "`{f}`: l'argomento {pos} non è una matrice: la sua riga 0 ha {cols} numero/i, ma la sua riga {r} ne ha {n}"),
        ("every row of a matrix has the same length", "ogni riga di una matrice ha la stessa lunghezza"),
        ("`{f}` expects a matrix of numbers as argument {pos}, but its row {r} holds {got} at position {k}", "`{f}` si aspetta una matrice di numeri come argomento {pos}, ma la sua riga {r} contiene {got} in posizione {k}"),
        ("a vector of {n} number(s)", "un vettore di {n} numero/i"),
        ("a {n}×{c} matrix", "una matrice {n}×{c}"),
        ("a list of {n} element(s)", "una lista di {n} elemento/i"),
        ("`{f}` needs two values of the same shape, but got {a} and {b}", "`{f}` richiede due valori della stessa forma, ma ha ricevuto {a} e {b}"),
        ("`shape(x)` gives the shape of a vector or a matrix: [3] or [2 3]", "`shape(x)` dà la forma di un vettore o di una matrice: [3] o [2 3]"),
        ("`{f}`: these lists are nested more than {MAX_NESTING} levels deep: they are not a vector nor a matrix", "`{f}`: queste liste sono annidate più di {MAX_NESTING} livelli: non sono né un vettore né una matrice"),
        ("`{f}` works on vectors and matrices of numbers, but found {got} in them", "`{f}` funziona su vettori e matrici di numeri, ma ci ha trovato {got}"),
        ("`{f}` needs two vectors of the same length, but got a vector of {n} number(s) and a vector of {m}", "`{f}` richiede due vettori della stessa lunghezza, ma ha ricevuto un vettore di {n} numero/i e un vettore di {m}"),
        ("`zip_with` needs two lists of the same length, but got {n} and {m} element(s)", "`zip_with` richiede due liste della stessa lunghezza, ma ha ricevuto {n} e {m} elemento/i"),
        ("a {r}×{c} matrix", "una matrice {r}×{c}"),
        ("a vector of {nr} number(s)", "un vettore di {nr} numero/i"),
        ("a {nr}×{nc} matrix", "una matrice {nr}×{nc}"),
        ("`matmul` cannot multiply {first} by {second}: the first one has {c} column(s), so the second one needs {c} row(s), not {nr}", "`matmul` non può moltiplicare {first} per {second}: la prima ha {c} colonna/e, quindi la seconda richiede {c} riga/e, non {nr}"),
        ("`shape(x)` gives the shape of each one; `transpose(m)` swaps rows and columns", "`shape(x)` dà la forma di ciascuna; `transpose(m)` scambia righe e colonne"),
        ("`matmul`: these matrices are too large to multiply here (more than {} multiplications)", "`matmul`: queste matrici sono troppo grandi da moltiplicare qui (più di {} moltiplicazioni)"),
        ("`shape`: the elements of this list do not all have the same shape: element 0 is {a}, element {i} is {b}", "`shape`: gli elementi di questa lista non hanno tutti la stessa forma: l'elemento 0 è {a}, l'elemento {i} è {b}"),
        ("`{f}` of an empty list", "`{f}` di una lista vuota"),
        ("`percentile` needs a percentage from 0 to 100, not {p}", "`percentile` richiede una percentuale da 0 a 100, non {p}"),
        ("`random_normal` needs a standard deviation of 0 or more, not {sd}", "`random_normal` richiede una deviazione standard da 0 in su, non {sd}"),
        ("`random_choice_weighted` needs one weight per element: {n} element(s), but {m} weight(s)", "`random_choice_weighted` richiede un peso per elemento: {n} elemento/i, ma {m} peso/i"),
        ("`random_choice_weighted`: the weight {i} is {w}; a weight is a number of 0 or more", "`random_choice_weighted`: il peso {i} è {w}; un peso è un numero da 0 in su"),
        ("`random_choice_weighted` needs at least one weight above 0", "`random_choice_weighted` richiede almeno un peso sopra 0"),
        ("`train_test_split` needs a share from 0 to 1 for the training part (like 0.8), not {ratio}", "`train_test_split` richiede una quota da 0 a 1 per la parte di addestramento (come 0.8), non {ratio}"),
        ("Machine learning: vectors, matrices, statistics", "Apprendimento automatico: vettori, matrici, statistica"),
        ("Hyperbolic tangent: a smooth step from -1 to 1, used as the activation of neurons.", "Tangente iperbolica: un gradino morbido da -1 a 1, usato come attivazione dei neuroni."),
        ("The logistic function 1 / (1 + e^-x): a smooth step from 0 to 1, read as a probability. Its slope is `sigmoid(x) * (1 - sigmoid(x))`.", "La funzione logistica 1 / (1 + e^-x): un gradino morbido da 0 a 1, letto come una probabilità. La sua pendenza è `sigmoid(x) * (1 - sigmoid(x))`."),
        ("The rectifier: x when it is positive, 0.0 otherwise. The usual activation of deep networks.", "Il raddrizzatore: x quando è positivo, 0.0 altrimenti. L'attivazione abituale delle reti profonde."),
        ("Dot product of two vectors (lists of numbers) of the same length: the sum of the products of their numbers, one by one.", "Prodotto scalare di due vettori (liste di numeri) della stessa lunghezza: la somma dei prodotti dei loro numeri, uno per uno."),
        ("Length of a vector: the square root of the sum of the squares of its numbers.", "Lunghezza di un vettore: la radice quadrata della somma dei quadrati dei suoi numeri."),
        ("Adds two vectors, or two matrices, of the same shape, number by number.", "Somma due vettori, o due matrici, della stessa forma, numero per numero."),
        ("Subtracts two vectors, or two matrices, of the same shape, number by number.", "Sottrae due vettori, o due matrici, della stessa forma, numero per numero."),
        ("Multiplies two vectors, or two matrices, of the same shape, number by number (not the product of matrices: that is `matmul`).", "Moltiplica due vettori, o due matrici, della stessa forma, numero per numero (non è il prodotto di matrici: quello è `matmul`)."),
        ("Multiplies every number of a vector, or of a matrix, by the number k.", "Moltiplica ogni numero di un vettore, o di una matrice, per il numero k."),
        ("Calls f with the elements of two lists of the same length, one pair at a time, and gives the list of the results.", "Chiama f con gli elementi di due liste della stessa lunghezza, una coppia alla volta, e dà la lista dei risultati."),
        ("Product of two matrices (lists of rows): a matrix of r rows and n columns times a matrix of n rows and c columns gives r rows and c columns. With a vector as `b`, gives a vector. The result is always made of Floats.", "Prodotto di due matrici (liste di righe): una matrice di r righe e n colonne per una matrice di n righe e c colonne dà r righe e c colonne. Con un vettore come `b`, dà un vettore. Il risultato è sempre fatto di Float."),
        ("Swaps the rows and the columns of a matrix of numbers. The result is always made of Floats.", "Scambia le righe e le colonne di una matrice di numeri. Il risultato è sempre fatto di Float."),
        ("A vector of `rows` zeros, or with `columns`, a matrix full of zeros.", "Un vettore di `rows` zeri, o con `columns`, una matrice piena di zeri."),
        ("A vector of `rows` ones, or with `columns`, a matrix full of ones.", "Un vettore di `rows` uni, o con `columns`, una matrice piena di uni."),
        ("The identity matrix of n rows and n columns: ones on the diagonal, zeros elsewhere.", "La matrice identità di n righe e n colonne: uni sulla diagonale, zeri altrove."),
        ("The shape of a vector or a matrix (of lists nested in lists): its length at each level, `[3]` for a vector of 3 numbers, `[2 3]` for 2 rows of 3 numbers.", "La forma di un vettore o di una matrice (di liste annidate in liste): la sua lunghezza a ogni livello, `[3]` per un vettore di 3 numeri, `[2 3]` per 2 righe di 3 numeri."),
        ("A summary of a list of numbers, as a record: `count`, `mean` (the average), `median` (the middle value), `std_dev`, `min` and `max`. `stats(xs).mean` is the mean.", "Un riepilogo di una lista di numeri, come record: `count`, `mean` (la media), `median` (il valore centrale), `std_dev`, `min` e `max`. `stats(xs).mean` è la media."),
        ("The variance of a list of numbers: the mean of the squares of their distances to their mean (of the whole population: divided by n).", "La varianza di una lista di numeri: la media dei quadrati delle loro distanze dalla loro media (di tutta la popolazione: divisa per n)."),
        ("The number below which p percent of the numbers of the list are (p from 0 to 100), between the two closest ones when needed. `percentile(xs 50)` is the median, the middle value.", "Il numero sotto il quale si trova il p percento dei numeri della lista (p da 0 a 100), tra i due più vicini quando serve. `percentile(xs 50)` è la mediana, il valore centrale."),
        ("The position of the largest number of a list (the first one if several are equal).", "La posizione del numero più grande di una lista (il primo se più numeri sono uguali)."),
        ("The position of the smallest number of a list (the first one if several are equal).", "La posizione del numero più piccolo di una lista (il primo se più numeri sono uguali)."),
        ("Turns a list of scores into probabilities: each one becomes e^x divided by the sum of them all, so that they are between 0 and 1 and add up to 1, the largest score keeping the largest share.", "Trasforma una lista di punteggi in probabilità: ognuno diventa e^x diviso per la somma di tutti, così sono tra 0 e 1 e la loro somma è 1, con il punteggio più grande che tiene la quota più grande."),
        ("Rescales a list of numbers from 0.0 (the smallest) to 1.0 (the largest), keeping their proportions. When they are all equal, gives zeros.", "Riporta una lista di numeri da 0.0 (il più piccolo) a 1.0 (il più grande), mantenendo le loro proporzioni. Quando sono tutti uguali, dà zeri."),
        ("A random decimal number drawn from the normal distribution (the bell curve) of this mean and standard deviation. Follows `random_seed`.", "Un numero decimale casuale estratto dalla distribuzione normale (la curva a campana) con questa media e questa deviazione standard. Segue `random_seed`."),
        ("An element of the list chosen at random, each one with a chance in proportion to its weight (numbers of 0 or more, one per element). Follows `random_seed`.", "Un elemento della lista scelto a caso, ognuno con una probabilità proporzionale al suo peso (numeri da 0 in su, uno per elemento). Segue `random_seed`."),
        ("Shuffles a list, then cuts it in two: a record `{train test}`, where `train` holds this share of the elements (0.8: 80 percent) and `test` the rest. To learn on some examples and check on others. Follows `random_seed`.", "Mescola una lista, poi la taglia in due: un record `{train test}`, dove `train` contiene questa quota degli elementi (0.8: l'80 percento) e `test` il resto. Per imparare su alcuni esempi e controllare su altri. Segue `random_seed`."),
        // crates/rythme-vm/src/builtins/grad.rs: slopes
        ("the function given to `{f}` must return a number, but it returned {got}", "la funzione data a `{f}` deve restituire un numero, ma ha restituito {got}"),
        ("The slope of the function f at x (its derivative), computed from f(x + h) and f(x - h) for a tiny h: precise to about 9 significant digits for a smooth function. f takes one number and gives one.", "La pendenza della funzione f in x (la sua derivata), calcolata da f(x + h) e f(x - h) per un h piccolissimo: precisa a circa 9 cifre significative per una funzione regolare. f prende un numero e ne dà uno."),
        ("The gradient of f at the point xs: the list of the slopes of f along each number of xs (see `derivative`). f takes a list of numbers and gives one number. Going against it lowers f: the heart of gradient descent.", "Il gradiente di f nel punto xs: la lista delle pendenze di f lungo ogni numero di xs (vedi `derivative`). f prende una lista di numeri e dà un numero. Andare contro il gradiente fa scendere f: il cuore della discesa del gradiente."),
        // crates/rythme-vm/src/builtins/plot.rs: charts as text
        ("`{f}` has nothing to draw: the list is empty, or holds no finite number", "`{f}` non ha niente da disegnare: la lista è vuota, o non contiene nessun numero finito"),
        ("`histogram` draws at most 100 bars, not {bins}", "`histogram` disegna al massimo 100 barre, non {bins}"),
        ("Draws the points (x, y) as a chart in text, 50 columns wide and 11 lines high, with the smallest and largest values on the axes; with one list, draws its numbers at the positions 0, 1, 2... Gives a text: `print(plot(losses))`.", "Disegna i punti (x, y) come grafico in testo, largo 50 colonne e alto 11 righe, con i valori più piccoli e più grandi sugli assi; con una sola lista, disegna i suoi numeri alle posizioni 0, 1, 2... Dà un testo: `print(plot(losses))`."),
        ("Counts how many numbers fall in each of `bars` intervals of the same width (10 if not given) and draws them as horizontal bars of text, with the interval and the count of each. Gives a text: `print(histogram(heights))`.", "Conta quanti numeri cadono in ciascuno dei `bars` intervalli della stessa ampiezza (10 se non indicato) e li disegna come barre orizzontali di testo, con l'intervallo e il conteggio di ciascuna. Dà un testo: `print(histogram(heights))`."),
        // crates/rythme-vm/src/builtins/http.rs: HTTP requests
        ("`{f}`: the names and the values of the headers are texts, not {got}", "`{f}`: i nomi e i valori delle intestazioni sono testi, non {got}"),
        ("for example: {{\"content-type\": \"application/json\" \"x-api-key\": key}}", "per esempio: {{\"content-type\": \"application/json\" \"x-api-key\": key}}"),
        ("`{f}` is not available in the browser: the playground cannot make requests. Run the program on your computer: rythme file.ry", "`{f}` non è disponibile nel browser: il playground non può fare richieste. Esegui il programma sul tuo computer: rythme file.ry"),
        ("a web address starts with http:// or https://, not \"{url}\"", "un indirizzo web inizia con http:// o https://, non \"{url}\""),
        ("an address or a header cannot hold a line break or a control character, and a header name is a word without `:` or space", "un indirizzo o un'intestazione non può contenere un a capo o un carattere di controllo, e il nome di un'intestazione è una parola senza `:` né spazi"),
        ("the server answered {code}: {shown}{more}", "il server ha risposto {code}: {shown}{more}"),
        ("`{f}` needs the program `curl`, which comes with Windows 10, macOS and most Linux systems: install it (on Debian or Ubuntu: sudo apt install curl)", "`{f}` richiede il programma `curl`, che è incluso in Windows 10, macOS e nella maggior parte dei sistemi Linux: installalo (su Debian o Ubuntu: sudo apt install curl)"),
        ("server not found: {host} (no connection to the Internet, or a mistake in the address?)", "server non trovato: {host} (nessuna connessione a Internet, o un errore nell'indirizzo?)"),
        ("could not connect to {host}: {said}", "impossibile connettersi a {host}: {said}"),
        ("no answer from {host} in time (30 seconds)", "nessuna risposta da {host} in tempo (30 secondi)"),
        ("the secure connection (TLS) to {host} failed: {said}", "la connessione sicura (TLS) a {host} è fallita: {said}"),
        ("the request to {host} failed: {said}", "la richiesta a {host} è fallita: {said}"),
        ("The web: HTTP requests and servers", "Il web: richieste e server HTTP"),
        ("Fetches a web address (http:// or https://): `Ok(text of the answer)`, or `Err(message)` when there is no network, the address is wrong, the server answers with an error (404...) or does not answer within 30 seconds. `headers` is a record of texts, like `{\"accept\": \"application/json\"}`. Uses the program curl; not available in the playground.", "Scarica un indirizzo web (http:// o https://): `Ok(testo della risposta)`, o `Err(messaggio)` quando non c'è rete, l'indirizzo è sbagliato, il server risponde con un errore (404...) o non risponde entro 30 secondi. `headers` è un record di testi, come `{\"accept\": \"application/json\"}`. Usa il programma curl; non disponibile nel playground."),
        ("Sends a text (often JSON, made with `to_json`) to a web address and gives `Ok(text of the answer)` or `Err(message)`, like `http_get`. To call a web service or a language model: `http_post(url to_json(request) {\"content-type\": \"application/json\"})`. Keep keys out of your code: read them with `env`.", "Invia un testo (spesso JSON, fatto con `to_json`) a un indirizzo web e dà `Ok(testo della risposta)` o `Err(messaggio)`, come `http_get`. Per chiamare un servizio web o un modello linguistico: `http_post(url to_json(request) {\"content-type\": \"application/json\"})`. Tieni le chiavi fuori dal tuo codice: leggile con `env`."),
        ("The result of a task: the call of an `async fn` starts the function and gives a Task at once; `await` waits until it is done and gives what it returned (an error in the task stops the program here). Tasks run at the same time, on other cores: start several, then await them. A task can be awaited again: it gives the same result.", "Il risultato di un task: la chiamata di una `async fn` avvia la funzione e dà subito un Task; `await` attende che abbia finito e dà ciò che ha restituito (un errore nel task ferma il programma qui). I task girano nello stesso momento, su altri core: avviane diversi, poi attendili. Un task può essere atteso di nuovo: dà lo stesso risultato."),
        ("The results of a list of tasks (calls of `async fn`), in the order of the list, once all are done: the tasks run at the same time, so the whole takes about as long as the slowest one.", "I risultati di una lista di task (chiamate di `async fn`), nell'ordine della lista, una volta finiti tutti: i task girano nello stesso momento, quindi il tutto dura più o meno quanto il più lento."),
        ("Waits for a task, but no longer than this number of seconds: `Ok(result)`, or `Err(message)` when the task is not finished in time; it is then cancelled. An error in the task stops the program here, like `await`.", "Attende un task, ma non più di questo numero di secondi: `Ok(risultato)`, o `Err(messaggio)` quando il task non è finito in tempo; viene allora annullato. Un errore nel task ferma il programma qui, come `await`."),
        ("The result of the first task of a list that is finished; the others are cancelled. To ask the same thing to several servers and keep the quickest answer. When several are finished, the first in the list.", "Il risultato del primo task finito di una lista; gli altri vengono annullati. Per chiedere la stessa cosa a più server e tenere la risposta più veloce. Quando più task sono finiti, il primo della lista."),
        ("Asks a task to stop, with the tasks it started: it stops at its next call or turn of a loop, and what it waits for (`sleep`, a request, a program) is stopped at once. Nothing happens when it is finished. A cancelled task has no result: `await` on it is an error, `await_for` gives an `Err`.", "Chiede a un task di fermarsi, con i task che ha avviato: si ferma alla prossima chiamata o al prossimo giro di ciclo, e ciò che attende (`sleep`, una richiesta, un programma) viene fermato subito. Se è già finito non succede niente. Un task annullato non ha risultato: `await` è allora un errore, `await_for` dà un `Err`."),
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
            r#"# Esercizio 31 · Punti come vettori  ★☆☆
#
# Nell'apprendimento automatico, un esempio è una lista di numeri: un
# vettore. Le funzioni predefinite `vector_add`, `vector_sub`,
# `vector_scale`, `dot` e `norm` lavorano su di essi, e danno sempre Float.
#   vector_sub([5 5] [1 2])     # [4.0 3.0]
#   norm([3 4])                   # 5.0
#
# Consegna
#   - `distance(a b)`: la distanza tra i punti a e b (la lunghezza del
#     vettore dall'uno all'altro);
#   - `midpoint(a b)`: il punto a metà strada tra a e b;
#   - `closest(points p)`: il punto della lista più vicino a p.
#
# Suggerimenti
#   1. `distance` è la `norm` di una differenza.
#   2. A metà strada: somma i due punti, poi moltiplica per 0.5.
#   3. `min_by(list f)` dà l'elemento per cui f è più piccola.
#
# Controlla il tuo lavoro:  rythme exercise check 31-vectors.ry
#                       o:  rythme test 31-vectors.ry

fn distance(a b) = fail("da fare")

fn midpoint(a b) = fail("da fare")

fn closest(points p) = fail("da fare")

# --- Test (non cambiarli) ---

test "distanza"
  assert_eq(distance([0 0] [3 4]) 5.0)
  assert_eq(distance([1 1 1] [1 1 1]) 0.0)
end

test "punto medio"
  assert_eq(midpoint([0 0] [4 2]) [2.0 1.0])
  assert_eq(midpoint([-1 3] [1 3]) [0.0 3.0])
end

test "il più vicino"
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
            r#"# Esercizio 32 · Statistiche sui dati  ★★☆
#
# Prima di imparare dai dati, guardali. `stats(xs)` dà un record con il
# conteggio, la media, la mediana, la deviazione standard, il minimo e il
# massimo:
#   stats([2 4 4 4 5 5 7 9]).mean       # 5.0
#   stats([2 4 4 4 5 5 7 9]).std_dev    # 2.0
#
# Consegna
#   - `standardize(xs)`: ogni numero diventa la sua distanza dalla media,
#     contata in deviazioni standard: (x - mean) / std_dev;
#   - `outliers(xs)`: i numeri a più di 2 deviazioni standard dalla media,
#     nel loro ordine;
#   - `accuracy(predictions answers)`: la quota (da 0.0 a 1.0) delle
#     previsioni uguali alla risposta nella stessa posizione.
#
# Suggerimenti
#   1. Calcola `stats(xs)` una volta, dagli un nome, poi `map`.
#   2. `abs` dà la distanza da qualsiasi lato.
#   3. `zip(a b)` accoppia gli elementi; `count` conta quelli giusti.
#
# Controlla il tuo lavoro:  rythme exercise check 32-statistics.ry
#                       o:  rythme test 32-statistics.ry

fn standardize(xs) = fail("da fare")

fn outliers(xs) = fail("da fare")

fn accuracy(predictions answers) = fail("da fare")

# --- Test (non cambiarli) ---

test "standardizza"
  assert_eq(standardize([2 4 4 4 5 5 7 9]) [-1.5 -0.5 -0.5 -0.5 0.0 0.0 1.0 2.0])
end

test "valori anomali"
  assert_eq(outliers([10 11 9 10 10 12 10 9 11 10 50]) [50])
  assert_eq(outliers([1 2 3]) [])
end

test "accuratezza"
  assert_eq(accuracy(["cat" "dog" "cat" "cat"] ["cat" "dog" "dog" "cat"]) 0.75)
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
            r#"# Esercizio 33 · Un neurone artificiale  ★★☆
#
# Un neurone moltiplica ogni ingresso per un peso, li somma con un bias, e
# fa passare la somma attraverso una funzione di attivazione come `sigmoid`,
# che dà un numero tra 0 e 1.
#   sigmoid(0)                     # 0.5
#   dot([1 2] [3 4])            # 11.0
#
# Consegna
#   - `neuron(weights bias inputs)`: sigmoid(weights · inputs + bias);
#   - `fires(weights bias inputs)`: true quando il neurone dà 0.5 o più;
#   - `layer(matrix biases inputs)`: uno strato di neuroni, uno per riga
#     della matrice (i suoi pesi) e per bias: la lista delle loro uscite.
#
# Suggerimenti
#   1. `dot` dà la somma pesata.
#   2. `matmul(matrix inputs)` calcola tutte le somme pesate di uno strato
#      in una volta; `vector_add` aggiunge i bias; `map` applica `sigmoid`.
#
# Controlla il tuo lavoro:  rythme exercise check 33-neurons.ry
#                       o:  rythme test 33-neurons.ry

fn neuron(weights bias inputs) = fail("da fare")

fn fires(weights bias inputs) = fail("da fare")

fn layer(matrix biases inputs) = fail("da fare")

# --- Test (non cambiarli) ---

test "neurone"
  assert_eq(neuron([1 -1] 0 [2 2]) 0.5)
  assert_eq(round(neuron([2 1] -1 [1 1]) 3) 0.881)
end

test "un neurone che calcola AND"
  assert(fires([10 10] -15 [1 1]))
  assert(not fires([10 10] -15 [1 0]))
  assert(not fires([10 10] -15 [0 0]))
end

test "strato"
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
            r#"# Esercizio 34 · Scendere lungo la pendenza  ★★☆
#
# Un modello impara riducendo il suo errore: segue la pendenza dell'errore
# verso il basso, un piccolo passo alla volta. È la discesa del gradiente.
#   derivative(fn(x) = x * x 3)                      # 6.0, la pendenza in 3
#   gradient(fn([x y]) = x * x + y * y [1 2])      # [2.0 4.0]
#
# Consegna
#   - `step(f x rate)`: un passo in giù da x: x - rate × (pendenza di f in x);
#   - `descend(f x rate steps)`: quel numero di passi da x, uno dopo
#     l'altro; il punto raggiunto;
#   - `descend_all(f xs rate steps)`: lo stesso con più numeri: ogni passo
#     è xs - rate × (gradiente di f in xs).
#
# Suggerimenti
#   1. `descend` chiama se stessa con un passo in meno, fino a 0 (oppure usa
#      `fold` su `1..steps`).
#   2. `vector_sub` e `vector_scale` lavorano sulla lista di numeri.
#
# Controlla il tuo lavoro:  rythme exercise check 34-gradient-descent.ry
#                       o:  rythme test 34-gradient-descent.ry

fn step(f x rate) = fail("da fare")

fn descend(f x rate steps) = fail("da fare")

fn descend_all(f xs rate steps) = fail("da fare")

# --- Test (non cambiarli) ---

fn parabola(x) = (x - 3) ** 2

test "un passo"
  assert_eq(step(parabola 0 0.5) 3.0)
  assert_eq(step(parabola 1 0.25) 2.0)
end

test "fino in fondo"
  assert_eq(round(descend(parabola 0 0.1 100) 4) 3.0)
  assert_eq(descend(parabola 10 0.1 0) 10)
end

test "più numeri"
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
            r#"# Esercizio 35 · I vicini più prossimi  ★★★
#
# Per indovinare l'etichetta di un nuovo punto, guarda i k esempi noti più
# vicini, e prendi l'etichetta che ha la maggior parte di loro. Ogni esempio
# è un record:
#   {point: [1.0 2.0] label: "red"}
#
# Consegna
#   - `neighbours(examples point k)`: i k esempi più vicini al punto, dal
#     più vicino;
#   - `majority(labels)`: l'etichetta che compare più spesso (la prima a
#     raggiungere quel conteggio, nell'ordine della lista, in caso di parità);
#   - `classify(examples point k)`: l'etichetta che ha la maggior parte dei
#     k vicini più prossimi.
#
# Suggerimenti
#   1. `sort_by` con la distanza (`norm(vector_sub(a b))`), poi `take`.
#   2. `count(labels fn(l) = l == label)` conta un'etichetta; `max_by` tiene
#      la prima delle più grandi.
#
# Controlla il tuo lavoro:  rythme exercise check 35-nearest-neighbours.ry
#                       o:  rythme test 35-nearest-neighbours.ry

fn neighbours(examples point k) = fail("da fare")

fn majority(labels) = fail("da fare")

fn classify(examples point k) = fail("da fare")

# --- Test (non cambiarli) ---

garden = [
  {point: [1 1] label: "red"}
  {point: [1 2] label: "red"}
  {point: [2 1] label: "red"}
  {point: [8 8] label: "blue"}
  {point: [9 8] label: "blue"}
  {point: [5 5] label: "blue"}
]

test "vicini"
  assert_eq(neighbours(garden [0 0] 2) |> map(fn(e) = e.point) [[1 1] [1 2]])
  assert_eq(len(neighbours(garden [0 0] 10)) 6)
end

test "maggioranza"
  assert_eq(majority(["a" "b" "b" "c"]) "b")
  assert_eq(majority(["x" "y"]) "x")
end

test "classifica"
  assert_eq(classify(garden [2 2] 3) "red")
  assert_eq(classify(garden [7 7] 3) "blue")
  assert_eq(classify(garden [4 4] 1) "blue")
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
            r#"# Esercizio 36 · Giocare alla perfezione: minimax  ★★★
#
# Una partita di Nim: ci sono n fiammiferi sul tavolo; ogni giocatore a turno
# ne prende 1, 2 o 3, e chi prende l'ultimo fiammifero vince. Minimax decide
# chi vince giocando alla perfezione immaginando ogni mossa: il giocatore di
# turno vince se una delle sue mosse lascia l'altro in una posizione perdente.
#
# Consegna
#   - `moves(n)`: i numeri possibili di fiammiferi da prendere (1, 2 o 3, ma
#     non più di n);
#   - `wins(n)`: true quando il giocatore di turno può sempre vincere da n
#     fiammiferi (con 0 fiammiferi rimasti, il giocatore di turno ha già perso);
#   - `best_move(n)`: `Some(m)`, dove m è la mossa vincente più piccola, o
#     `None` quando ogni mossa perde.
#
# Suggerimenti
#   1. `filter(1..3 ...)` tiene le mosse permesse.
#   2. `wins(n)`: c'è qualche mossa (`any`) dopo la quale l'altro giocatore
#      non vince?
#   3. `find` dà il primo elemento che va bene, come Option.
#
# Controlla il tuo lavoro:  rythme exercise check 36-minimax.ry
#                       o:  rythme test 36-minimax.ry

fn moves(n) = fail("da fare")

fn wins(n) = fail("da fare")

fn best_move(n) = fail("da fare")

# --- Test (non cambiarli) ---

test "mosse"
  assert_eq(moves(10) [1 2 3])
  assert_eq(moves(2) [1 2])
  assert_eq(moves(0) [])
end

test "chi vince"
  assert_eq(map(0..8 wins) [false true true true false true true true false])
end

test "mossa migliore"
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
            r#"APPRENDIMENTO AUTOMATICO E IA

Un vettore è una lista di numeri, una matrice una lista di righe della stessa
lunghezza. Queste funzioni non li cambiano mai: danno nuove liste, sempre di Float.

Vettori e matrici
  dot([1 2] [3 4])            # 11.0
  norm([3 4])                   # 5.0, la lunghezza
  vector_add(a b)  vector_sub(a b)  vector_mul(a b)   # numero per numero
  vector_scale([1 2] 3)        # [3.0 6.0]
  matmul(m n)  matmul(m v)     # prodotto di matrici, o matrice per vettore
  transpose(m)  shape(m)  zeros(2 3)  ones(2)  identity_matrix(3)
  zip_with(xs ys f)            # f sulle coppie, per tutto il resto

Neuroni
  sigmoid(x)  tanh(x)  relu(x)   softmax(scores)   # punteggi in probabilità

Statistica
  stats(xs)                      # {count mean median std_dev min max}
  variance(xs)  percentile(xs 90)  argmax(xs)  argmin(xs)
  normalize(xs)                  # da 0.0 (il più piccolo) a 1.0 (il più grande)

Caso, uguale a ogni esecuzione dopo random_seed(n)
  random_normal(0 1)  random_choice_weighted(xs weights)
  train_test_split(examples 0.8)    # {train test}

Pendenze, per la discesa del gradiente (differenze centrali, circa 9 cifre)
  derivative(fn(x) = x * x 3)               # 6.0
  gradient(fn([x y]) = x * x + y [2 5])   # [4.0 1.0]

Grafici in testo
  print(plot(losses))  print(plot(xs ys))  print(histogram(heights))

Il web e i modelli linguistici
  http_get(url)  http_post(url body headers)   # Ok(testo) o Err(messaggio)
  http_request("PUT" url {body: "..."})        # qualsiasi metodo
  Tieni le chiavi API fuori dal codice: env("API_KEY").

Un errore di forma nomina entrambe le forme ("impossibile moltiplicare una
matrice 2×3 per una matrice 2×2"). Programmi da leggere: gli esempi
linear_regression, perceptron, xor_network, kmeans, knn, naive_bayes, markov,
tictactoe, pathfinding e genetic; gli esercizi da 31 a 36 (rythme exercise list)."#,
        ),
        // Types with parameters: crates/rythme-vm/src/check/annot.rs, crates/rythme-vm/src/help.rs, src/lsp/features.rs, crates/rythme-syntax/src/parser.rs
        ("the type variable `{name}` appears twice in `{ty}`", "la variabile di tipo `{name}` compare due volte in `{ty}`"),
        ("give each one its own letter: `type Pair(a b)`", "dai a ognuna la sua lettera: `type Pair(a b)`"),
        ("`{name}` cannot be a type variable: a type variable is one lowercase letter", "`{name}` non può essere una variabile di tipo: una variabile di tipo è una sola lettera minuscola"),
        ("write one letter, like `{letter}`, here and in the fields", "scrivi una lettera, come `{letter}`, qui e nei campi"),
        ("`{v}` is not a parameter of `{ty}`", "`{v}` non è un parametro di `{ty}`"),
        ("not among `{header}`", "non è tra `{header}`"),
        ("add it to the parameters of the type: `type {with} = ...`", "aggiungilo ai parametri del tipo: `type {with} = ...`"),
        ("`{name}` takes {count} types: `{example}`", "`{name}` prende {count} tipi: `{example}`"),
        ("A whole number, as large as needed: `42`, `-7`.", "Un numero intero, grande quanto serve: `42`, `-7`."),
        ("A decimal number: `3.14`, `2.0`.", "Un numero decimale: `3.14`, `2.0`."),
        ("A text: `\"hello\"`.", "Un testo: `\"hello\"`."),
        ("`true` or `false`.", "`true` o `false`."),
        ("`()`: what a function gives when it gives nothing, like `print`.", "`()`: quello che una funzione dà quando non dà niente, come `print`."),
        ("A value that is only its name: `:ok`, `:error`.", "Un valore che è solo il suo nome: `:ok`, `:error`."),
        ("A list whose elements all have the type between parentheses; `List` alone: any list.", "Una lista i cui elementi hanno tutti il tipo tra parentesi; `List` da solo: una lista qualsiasi."),
        ("A set of values of this type: `set([1 2])`.", "Un insieme di valori di questo tipo: `set([1 2])`."),
        ("A dictionary: keys of the first type, values of the second.", "Un dizionario: chiavi del primo tipo, valori del secondo."),
        ("`Some(value)` or `None`: a value that may be missing.", "`Some(value)` o `None`: un valore che può mancare."),
        ("`Ok(value)` or `Err(error)`: the result of what may fail.", "`Ok(value)` o `Err(error)`: il risultato di quello che può fallire."),
        ("Any record; `{{name: Text}}` is a record with at least these fields.", "Un record qualsiasi; `{{name: Text}}` è un record con almeno questi campi."),
        ("Any function; `fn(Int) -> Int` is a function with these types.", "Una funzione qualsiasi; `fn(Int) -> Int` è una funzione con questi tipi."),
        ("A type of Rythme: `rythme help types`", "Un tipo di Rythme: `rythme help types`"),
        ("type variable", "variabile di tipo"),
        ("used file", "file usato"),
        ("a type variable, like `a`", "una variabile di tipo, come `a`"),
        ("a type without parameters is written without parentheses: `type {name} = ...`", "un tipo senza parametri si scrive senza parentesi: `type {name} = ...`"),
        ("the parameters of a type are type variables, one lowercase letter each: `type Box(a) = Box(value: a)`", "i parametri di un tipo sono variabili di tipo, una lettera minuscola ciascuna: `type Box(a) = Box(value: a)`"),
        // src/index.rs, src/packages.rs, src/project.rs, src/manifest.rs, crates/rythme-vm/src/help.rs: the package index
        ("the address is empty", "l'indirizzo è vuoto"),
        ("`{a}` is not an address that Rythme accepts: no spaces, and no `-` at the start", "`{a}` non è un indirizzo che Rythme accetta: niente spazi, e nessun `-` all'inizio"),
        ("Rythme downloads packages only with `https://`, `ssh://` or from this computer (`file://`), not with `{other}`", "Rythme scarica i pacchetti solo con `https://`, `ssh://` o da questo computer (`file://`), non con `{other}`"),
        ("`{a}` is not the address of a repository: write `https://...`, `ssh://...` or `file://...`", "`{a}` non è l'indirizzo di un repository: scrivi `https://...`, `ssh://...` o `file://...`"),
        ("there is no public registry of packages for now", "per ora non c'è un registro pubblico dei pacchetti"),
        ("neither `rythme.toml` nor the variable RYTHME_REGISTRY chooses a registry", "né `rythme.toml` né la variabile RYTHME_REGISTRY scelgono un registro"),
        ("without a registry, a package comes from git or from a folder, in `rythme.toml`:\n[dependencies]\nmathlib = {{ git = \"https://github.com/someone/mathlib\", tag = \"v1.0.0\" }}\ntools = {{ path = \"../tools\" }}", "senza registro, un pacchetto viene da git o da una cartella, in `rythme.toml`:\n[dependencies]\nmathlib = {{ git = \"https://github.com/someone/mathlib\", tag = \"v1.0.0\" }}\ntools = {{ path = \"../tools\" }}"),
        ("to use a registry, write `registry = \"https://packages.example.org\"` at the top of `rythme.toml`, with its address, or set the variable RYTHME_REGISTRY (see `rythme help packages`)", "per usare un registro, scrivi `registry = \"https://packages.example.org\"` all'inizio di `rythme.toml`, con il suo indirizzo, o imposta la variabile RYTHME_REGISTRY (vedi `rythme help packages`)"),
        ("set by `index` in `rythme.toml`", "impostato da `index` in `rythme.toml`"),
        ("set by the variable RYTHME_INDEX", "impostato dalla variabile RYTHME_INDEX"),
        ("`{url}` is not a package index: it has no folder `packages`", "`{url}` non è un indice dei pacchetti: non ha una cartella `packages`"),
        ("an index holds one file per package, like `packages/mathlib.toml` (see `rythme help packages`)", "un indice contiene un file per pacchetto, come `packages/mathlib.toml` (vedi `rythme help packages`)"),
        ("an unknown day", "un giorno sconosciuto"),
        ("cannot update the package index from `{url}`: using the copy of {date}", "impossibile aggiornare l'indice dei pacchetti da `{url}`: uso la copia del {date}"),
        ("cannot download the package index from `{url}`", "impossibile scaricare l'indice dei pacchetti da `{url}`"),
        ("check the connection to the network, or give another index with the variable RYTHME_INDEX (an address or a folder); dependencies from git or from a folder work without the index", "controlla la connessione alla rete, o indica un altro indice con la variabile RYTHME_INDEX (un indirizzo o una cartella); le dipendenze da git o da una cartella funzionano senza l'indice"),
        ("no package `{name}` in the package index", "nessun pacchetto `{name}` nell'indice dei pacchetti"),
        ("`rythme search WORDS` finds packages by the words of their name and description", "`rythme search PAROLE` trova i pacchetti dalle parole del loro nome e della loro descrizione"),
        ("the index: {place}", "l'indice: {place}"),
        ("{url} (copy of {date})", "{url} (copia del {date})"),
        ("{} (withdrawn)", "{} (ritirata)"),
        ("none", "nessuno"),
        ("no version of `{name}` in the package index fits `{range}`", "nessuna versione di `{name}` nell'indice dei pacchetti corrisponde a `{range}`"),
        ("its versions: {}", "le sue versioni: {}"),
        ("for the newest one, write `{name} = {{ version = \"^{v}\" }}`", "per la più recente, scrivi `{name} = {{ version = \"^{v}\" }}`"),
        ("every version of `{name}` was withdrawn", "ogni versione di `{name}` è stata ritirata"),
        ("`{shown}` is too large for an entry of the package index", "`{shown}` è troppo grande per una voce dell'indice dei pacchetti"),
        ("`{key}` is a list of texts", "`{key}` è una lista di testi"),
        ("this entry of the package index is for `{found}`, but its file is named for `{name}`", "questa voce dell'indice dei pacchetti è per `{found}`, ma il suo file ha il nome di `{name}`"),
        ("the entry of `{name}` has no `repository`", "la voce di `{name}` non ha `repository`"),
        ("the entry of `{name}` has no `{key}`", "la voce di `{name}` non ha `{key}`"),
        ("each version is written under `[[version]]`", "ogni versione si scrive sotto `[[version]]`"),
        ("this version of `{name}` has no `{k}`", "questa versione di `{name}` non ha `{k}`"),
        ("`{commit}` is not a full commit: 40 hexadecimal digits in lower case", "`{commit}` non è un commit completo: 40 cifre esadecimali in minuscolo"),
        ("`{checksum}` is not a checksum: `sha256:` and 64 hexadecimal digits, as `rythme publish` writes it", "`{checksum}` non è un checksum: `sha256:` e 64 cifre esadecimali, come lo scrive `rythme publish`"),
        ("`{t}` is not a tag", "`{t}` non è un tag"),
        ("the version {v} is written twice", "la versione {v} è scritta due volte"),
        ("the entry of `{name}` has no version", "la voce di `{name}` non ha versioni"),
        ("expected `,` or `]` here", "qui ci vuole `,` o `]`"),
        ("a list is written on one line: `[\"math\", \"vectors\"]`", "una lista si scrive su una riga: `[\"math\", \"vectors\"]`"),
        ("like `{key} = {example}`", "come `{key} = {example}`"),
        ("write `\"^1.2.0\"` (1.2.0 or a newer compatible version, below 2.0.0), `\"~1.2.0\"` (1.2.x), `\"=1.2.0\"` (exactly this one) or `\">=1.2.0, <1.5.0\"`", "scrivi `\"^1.2.0\"` (1.2.0 o una versione compatibile più recente, sotto la 2.0.0), `\"~1.2.0\"` (1.2.x), `\"=1.2.0\"` (esattamente questa) o `\">=1.2.0, <1.5.0\"`"),
        ("for a version from the package index, write `{name} = {{ version = \"{v}\" }}`", "per una versione dall'indice dei pacchetti, scrivi `{name} = {{ version = \"{v}\" }}`"),
        ("a dependency comes from the package index (`version`), from git (`git`) or from a folder (`path`): give only one", "una dipendenza viene dall'indice dei pacchetti (`version`), da git (`git`) o da una cartella (`path`): indicane una sola"),
        ("`{v}` is not a range of versions", "`{v}` non è un intervallo di versioni"),
        (
            r#"unknown option `{bad}` for `rythme {command}`
see `rythme help packages`"#,
            r#"opzione sconosciuta `{bad}` per `rythme {command}`
vedi `rythme help packages`"#,
        ),
        ("{bad} file(s) of the package index could not be read", "{bad} file dell'indice dei pacchetti non si sono potuti leggere"),
        ("{n} package(s) in {place}", "{n} pacchetto/i in {place}"),
        ("No package found for `{query}` in {place}", "Nessun pacchetto trovato per `{query}` in {place}"),
        ("{n} package(s) found for `{query}` in {place}", "{n} pacchetto/i trovato/i per `{query}` in {place}"),
        ("More about one: `rythme info {name}`; add it to a project: `rythme add {name}`", "Altro su uno di essi: `rythme info {name}`; aggiungilo a un progetto: `rythme add {name}`"),
        ("`rythme search --update{words}` searches the newest copy of the index", "`rythme search --update{words}` cerca nella copia più recente dell'indice"),
        ("which package? Example: rythme info mathlib", "quale pacchetto? Esempio: rythme info mathlib"),
        ("repository", "repository"),
        ("license", "licenza"),
        ("keywords", "parole chiave"),
        ("authors", "autori"),
        ("versions", "versioni"),
        ("  {v} was withdrawn: {}", "  {v} è stata ritirata: {}"),
        ("Add it to a project: `rythme add {name}` (writes `{name} = {{ version = \"^{v}\" }}` in rythme.toml)", "Aggiungilo a un progetto: `rythme add {name}` (scrive `{name} = {{ version = \"^{v}\" }}` in rythme.toml)"),
        ("Every version of this package was withdrawn.", "Ogni versione di questo pacchetto è stata ritirata."),
        ("which package? Example: rythme add mathlib (or rythme add mathlib@1.2)", "quale pacchetto? Esempio: rythme add mathlib (o rythme add mathlib@1.2)"),
        ("cannot read `{}`: {e}", "impossibile leggere `{}`: {e}"),
        ("`{range_text}` is not a range of versions", "`{range_text}` non è un intervallo di versioni"),
        ("`{name}` came from {from}: it now comes from the package index", "`{name}` veniva da {from}: ora viene dall'indice dei pacchetti"),
        ("`rythme.toml` was left as it was", "`rythme.toml` è stato lasciato com'era"),
        ("Added `{line}` to rythme.toml ({version})", "Aggiunto `{line}` a rythme.toml ({version})"),
        ("  use it with `use {name}/FILE` (see `rythme info {name}`)", "  usalo con `use {name}/FILE` (vedi `rythme info {name}`)"),
        ("which entries? Example: rythme publish --verify packages/mathlib.toml", "quali voci? Esempio: rythme publish --verify packages/mathlib.toml"),
        (
            r#"`rythme publish` takes no argument (`{a}`): it checks the package of the current folder
see `rythme help packages`"#,
            r#"`rythme publish` non prende argomenti (`{a}`): controlla il pacchetto della cartella corrente
vedi `rythme help packages`"#,
        ),
        ("`rythme.toml` has no `{key}`", "`rythme.toml` non ha `{key}`"),
        ("the package index shows it, and needs it", "l'indice dei pacchetti lo mostra, e ne ha bisogno"),
        ("add a line like `{example}` at the top", "aggiungi in cima una riga come `{example}`"),
        ("Checking `{name}` {version} before it goes into the package index", "Controllo di `{name}` {version} prima che entri nell'indice dei pacchetti"),
        ("`{version}` is not a version of semantic versioning", "`{version}` non è una versione del versionamento semantico"),
        ("like `version = \"1.2.0\"`, without zeros at the start of a number", "come `version = \"1.2.0\"`, senza zeri all'inizio di un numero"),
        ("description = \"What `{name}` is for, in one sentence\"", "description = \"A cosa serve `{name}`, in una frase\""),
        ("the `description` is too long: one sentence, at most 200 characters", "la `description` è troppo lunga: una frase, al massimo 200 caratteri"),
        ("YOU", "TU"),
        ("`{k}` is not a keyword: a word in lower case, at most 24 characters", "`{k}` non è una parola chiave: una parola in minuscolo, al massimo 24 caratteri"),
        ("at most 5 keywords", "al massimo 5 parole chiave"),
        ("a published package cannot use a folder of this computer: `{dep_name}` comes from `{p}`", "un pacchetto pubblicato non può usare una cartella di questo computer: `{dep_name}` viene da `{p}`"),
        ("publish `{dep_name}` too, then write `{dep_name} = {{ version = \"^...\" }}`", "pubblica anche `{dep_name}`, poi scrivi `{dep_name} = {{ version = \"^...\" }}`"),
        ("`{name}` is not in a git repository", "`{name}` non è in un repository git"),
        ("the package index gives the commit of each version: a package is published from its git repository", "l'indice dei pacchetti dà il commit di ogni versione: un pacchetto si pubblica dal suo repository git"),
        ("`git init`, `git add .`, `git commit`, then push it to its `repository`", "`git init`, `git add .`, `git commit`, poi fai il push sul suo `repository`"),
        ("`rythme.toml` must be at the root of its git repository", "`rythme.toml` deve stare alla radice del suo repository git"),
        ("the root of the repository: {top}", "la radice del repository: {top}"),
        ("give the package a repository of its own", "dai al pacchetto un repository tutto suo"),
        ("some changes are not committed", "alcune modifiche non sono nel commit"),
        ("for example: {}", "per esempio: {}"),
        ("commit them (`git add`, `git commit`), or set them aside, then tag the commit", "fai il commit (`git add`, `git commit`), o mettile da parte, poi metti il tag al commit"),
        ("no tag `v{version}` for the version {version}", "nessun tag `v{version}` per la versione {version}"),
        ("tag the commit and push the tag: `git tag v{version}`, then `git push origin v{version}`", "metti il tag al commit e fai il push del tag: `git tag v{version}`, poi `git push origin v{version}`"),
        ("the tag `{t}` is not the current commit", "il tag `{t}` non è il commit corrente"),
        ("what is checked must be what is published", "quello che viene controllato deve essere quello che viene pubblicato"),
        ("publish from the tag (`git checkout {t}`), or move the tag to this commit (`git tag --force {t}`) before pushing it", "pubblica dal tag (`git checkout {t}`), o sposta il tag su questo commit (`git tag --force {t}`) prima di fare il push"),
        ("Running `rythme check`", "Esecuzione di `rythme check`"),
        ("`rythme check` found errors", "`rythme check` ha trovato errori"),
        ("fix them first: a package must pass `rythme check`", "correggili prima: un pacchetto deve passare `rythme check`"),
        ("Running `rythme test`", "Esecuzione di `rythme test`"),
        ("`rythme test` failed", "`rythme test` è fallito"),
        ("fix them first: a package must pass its tests", "correggili prima: un pacchetto deve passare i suoi test"),
        ("the name `{name}` is already taken in the package index", "il nome `{name}` è già preso nell'indice dei pacchetti"),
        ("by the repository {repo}", "dal repository {repo}"),
        ("choose another `name` for your package", "scegli un altro `name` per il tuo pacchetto"),
        ("the version {version} of `{name}` is already in the package index", "la versione {version} di `{name}` è già nell'indice dei pacchetti"),
        ("a published version never changes: raise `version` in `rythme.toml`, commit and tag again", "una versione pubblicata non cambia mai: aumenta `version` in `rythme.toml`, fai di nuovo il commit e il tag"),
        ("cannot read the package index `{url}`: it will check the name and the version itself", "impossibile leggere l'indice dei pacchetti `{url}`: controllerà da sé il nome e la versione"),
        ("the tag `{t}` is not in {repo}", "il tag `{t}` non è in {repo}"),
        ("push it: `git push origin {t}`", "fai il push: `git push origin {t}`"),
        ("the tag `{t}` of {repo} is not this commit", "il tag `{t}` di {repo} non è questo commit"),
        ("push the tag again: `git push --force origin {t}`", "fai di nuovo il push del tag: `git push --force origin {t}`"),
        ("cannot reach {repo} to check that the tag `{t}` is there", "impossibile raggiungere {repo} per controllare che il tag `{t}` ci sia"),
        ("cannot read the files of the commit `{commit}`", "impossibile leggere i file del commit `{commit}`"),
        ("✓ `{name}` {version} is ready for the package index.", "✓ `{name}` {version} è pronto per l'indice dei pacchetti."),
        ("Rythme never publishes anything by itself: a version goes into the index with a pull request on its repository, {}.", "Rythme non pubblica mai niente da solo: una versione entra nell'indice con una pull request sul suo repository, {}."),
        ("1. Fork the repository of the index and clone your fork. Create the file {file} with:", "1. Fai un fork del repository dell'indice e clona il tuo fork. Crea il file {file} con:"),
        ("1. Fork the repository of the index and clone your fork. Add at the end of {file}:", "1. Fai un fork del repository dell'indice e clona il tuo fork. Aggiungi alla fine di {file}:"),
        ("2. Commit it on a branch of your fork and push it:", "2. Fai il commit su un ramo del tuo fork e il push:"),
        ("3. Open a pull request on {}: its checks run `rythme publish --verify {file}`, then a maintainer merges it.", "3. Apri una pull request su {}: i suoi controlli eseguono `rythme publish --verify {file}`, poi un manutentore la unisce."),
        (
            r#"
{problems} problem(s) to fix before publishing: nothing was sent anywhere"#,
            r#"
{problems} problema/i da risolvere prima di pubblicare: non è stato inviato niente da nessuna parte"#,
        ),
        ("`{f}` is not an entry of the index: `packages/NAME.toml`", "`{f}` non è una voce dell'indice: `packages/NOME.toml`"),
        ("✓ {f}: `{stem}`, {count} version(s) verified", "✓ {f}: `{stem}`, {count} versione/i verificata/e"),
        ("✗ {f}", "✗ {f}"),
        ("{v}: the commit `{commit}` is not in `{url}`", "{v}: il commit `{commit}` non è in `{url}`"),
        ("{v}: the tag `{tag}` of `{url}` is not the commit `{commit}`", "{v}: il tag `{tag}` di `{url}` non è il commit `{commit}`"),
        ("{v}: the files of the commit do not have the checksum of the entry", "{v}: i file del commit non hanno il checksum della voce"),
        (
            r#"expected: {}
found:    {found}"#,
            r#"atteso:  {}
trovato: {found}"#,
        ),
        ("`rythme publish` in the package, at its tag, writes the right one", "`rythme publish` nel pacchetto, al suo tag, scrive quello giusto"),
        ("{v}: the commit has no `rythme.toml` at its root", "{v}: il commit non ha `rythme.toml` alla radice"),
        ("{v}: the `rythme.toml` of the commit says `{found_name}` {found_version}", "{v}: il `rythme.toml` del commit dice `{found_name}` {found_version}"),
        ("{v}: the dependency `{dep_name}` is a folder of the computer of the author", "{v}: la dipendenza `{dep_name}` è una cartella del computer dell'autore"),
        ("the package index, version {range}", "l'indice dei pacchetti, versione {range}"),
        ("the commit `{commit}` of `{name}` {version} does not exist in `{url}`", "il commit `{commit}` di `{name}` {version} non esiste in `{url}`"),
        ("the package index gives this commit for this version", "l'indice dei pacchetti dà questo commit per questa versione"),
        ("tell the authors of `{name}`: the history of their repository may have been rewritten", "avvisa gli autori di `{name}`: la storia del loro repository potrebbe essere stata riscritta"),
        ("cannot read the files of `{name}` {version}", "impossibile leggere i file di `{name}` {version}"),
        ("the files of `{name}` {version} do not match the checksum of the package index", "i file di `{name}` {version} non corrispondono al checksum dell'indice dei pacchetti"),
        ("nothing was installed, and nothing of the package ran", "non è stato installato niente, e niente del pacchetto è stato eseguito"),
        ("do not use this version; tell the maintainers of the package index", "non usare questa versione; avvisa i manutentori dell'indice dei pacchetti"),
        ("Updating the dependencies of `{name}`", "Aggiornamento delle dipendenze di `{name}`"),
        ("{range} from the index, commit {short} ({how})", "{range} dall'indice, commit {short} ({how})"),
        ("the package index gives `{dep_name}` {wanted}, but its `rythme.toml` says `{found}` {version}", "l'indice dei pacchetti dà `{dep_name}` {wanted}, ma il suo `rythme.toml` dice `{found}` {version}"),
        ("tell the maintainers of the package index", "avvisa i manutentori dell'indice dei pacchetti"),
        ("`rythme update` takes the names of dependencies, not `{bad}`: `rythme update` (all of them) or `rythme update mathlib`", "`rythme update` prende i nomi delle dipendenze, non `{bad}`: `rythme update` (tutte) o `rythme update mathlib`"),
        ("`{a}` is not a dependency of `{}`", "`{a}` non è una dipendenza di `{}`"),
        ("did you mean `rythme update {best}`?", "intendevi `rythme update {best}`?"),
        ("`rythme add {a}` adds it from the package index", "`rythme add {a}` la aggiunge dall'indice dei pacchetti"),
        ("Everything was already up to date", "Era già tutto aggiornato"),
        ("Updated:", "Aggiornati:"),
        ("{} {} (new)", "{} {} (nuovo)"),
        ("The index is the folder {url}, where Rythme writes nothing.", "L'indice è la cartella {url}, dove Rythme non scrive niente."),
        ("Create its file {file} with:", "Crea il suo file {file} con:"),
        ("Add at the end of its file {file}:", "Aggiungi alla fine del suo file {file}:"),
        ("the pattern \"{pattern}\" has an unknown directive `%{c}`", "il modello \"{pattern}\" ha una direttiva sconosciuta `%{c}`"),
        ("the directives are %Y (year), %m (month), %d (day), %H (hour), %M (minute), %S (second), %y (year in 2 digits), %B and %b (month name), %A and %a (day name), %I and %p (12-hour clock), %j (day of the year), %z (offset) and %% (a %)", "le direttive sono %Y (anno), %m (mese), %d (giorno), %H (ora), %M (minuto), %S (secondo), %y (anno in 2 cifre), %B e %b (nome del mese), %A e %a (nome del giorno), %I e %p (orologio a 12 ore), %j (giorno dell'anno), %z (scarto) e %% (un %)"),
        ("\"{text}\" does not follow the pattern \"{pattern}\"", "\"{text}\" non segue il modello \"{pattern}\""),
        ("the hour must go from 1 to 12 with AM or PM, not {}", "l'ora deve andare da 1 a 12 con AM o PM, non {}"),
        ("the day of the year must go from 1 to {len}, not {n}", "il giorno dell'anno deve andare da 1 a {len}, non {n}"),
        ("`{c}` is not a Base64 character", "`{c}` non è un carattere Base64"),
        ("this Base64 text is cut short", "questo testo Base64 è troncato"),
        ("the decoded bytes are not a text (UTF-8)", "i byte decodificati non sono un testo (UTF-8)"),
        ("a `%` must be followed by two hexadecimal digits, like `%20`", "un `%` deve essere seguito da due cifre esadecimali, come `%20`"),
        ("`{f}` would give {count} lists: too many (at most {MAX_COMBINED} elements in all)", "`{f}` darebbe {count} liste: troppe (al massimo {MAX_COMBINED} elementi in tutto)"),
        ("the number of combinations grows very fast: try with a shorter list, or fewer elements in each one", "il numero di combinazioni cresce molto in fretta: prova con una lista più corta, o con meno elementi in ognuna"),
        ("`unzip` needs a list of lists, but its element {k} is {}", "`unzip` richiede una lista di liste, ma il suo elemento {k} è {}"),
        ("the function given to `unfold` must return `Some([value next])` or `None`, but it returned Some({})", "la funzione data a `unfold` deve restituire `Some([value next])` o `None`, ma ha restituito Some({})"),
        ("`{f}` needs at least two numbers in each list", "`{f}` richiede almeno due numeri in ogni lista"),
        ("`correlation` needs numbers that vary: one of the lists has all its numbers equal", "`correlation` richiede numeri che variano: una delle liste ha tutti i numeri uguali"),
        ("`{f}` cannot compare {} and {}", "`{f}` non può confrontare {} e {}"),
        ("the value and its bounds must be of the same kind: all numbers, or all texts...", "il valore e i suoi limiti devono essere dello stesso tipo: tutti numeri, o tutti testi..."),
        ("`constrain`: the lower bound {} is above the upper bound {}", "`constrain`: il limite inferiore {} è sopra il limite superiore {}"),
        ("`binomial` needs a number of 0 or more, not {n}", "`binomial` richiede un numero da 0 in su, non {n}"),
        ("`expect` found `None`: there is no value", "`expect` ha trovato `None`: non c'è nessun valore"),
        ("`expect` found an error: {}", "`expect` ha trovato un errore: {}"),
        ("`all_ok` needs a list of Results (Ok or Err), but its element {k} is {}", "`all_ok` richiede una lista di Result (Ok o Err), ma il suo elemento {k} è {}"),
        ("to keep the values of a list of Options, use `filter_map(list fn(x) = x)`", "per tenere i valori di una lista di Option, usa `filter_map(list fn(x) = x)`"),
        ("`format` cannot use \"{spec}\": {why}", "`format` non può usare \"{spec}\": {why}"),
        ("a spec is written [[fill]align][sign][#][0][width][,][.precision][type]: \">8\" (8 wide, on the right), \"^8\" (centered), \"08.2f\" (2 decimals, zeros before), \",d\" (thousands), \".1%\" (a percentage), \"x\" (hexadecimal), \"b\" (binary), \"e\" (exponent)", "una specifica si scrive [[riempimento]allineamento][segno][#][0][larghezza][,][.precisione][tipo]: \">8\" (largo 8, a destra), \"^8\" (centrato), \"08.2f\" (2 decimali, zeri davanti), \",d\" (migliaia), \".1%\" (una percentuale), \"x\" (esadecimale), \"b\" (binario), \"e\" (esponente)"),
        ("the width is at most {MAX_WIDTH}", "la larghezza è al massimo {MAX_WIDTH}"),
        ("the precision is at most {MAX_PRECISION}", "la precisione è al massimo {MAX_PRECISION}"),
        ("a number must follow the `.`", "dopo il `.` ci vuole un numero"),
        ("`{c}` is not a type of format", "`{c}` non è un tipo di formato"),
        ("this is not a format spec", "questa non è una specifica di formato"),
        ("`{kind}` cannot write {what}", "`{kind}` non può scrivere {what}"),
        ("a whole number", "un numero intero"),
        ("a whole number has no decimals: write a type like `f` for them", "un numero intero non ha decimali: per loro scrivi un tipo come `f`"),
        ("`,` groups decimal digits only: use `_`", "`,` raggruppa solo cifre decimali: usa `_`"),
        ("a decimal number", "un numero decimale"),
        ("signs, `#`, `0` and `,` are for numbers", "segni, `#`, `0` e `,` sono per i numeri"),
        ("`{f}`: the base must go from 2 to 36, not {b}", "`{f}`: la base deve andare da 2 a 36, non {b}"),
        ("\"{s}\" is not a whole number in base {radix}", "\"{s}\" non è un numero intero in base {radix}"),
        ("`digits` needs a number of 0 or more, not {}", "`digits` richiede un numero da 0 in su, non {}"),
        ("`{f}`: the text to look for is empty", "`{f}`: il testo da cercare è vuoto"),
        ("`{f}` cannot replace an empty text", "`{f}` non può sostituire un testo vuoto"),
        ("`edit_distance` compares texts of at most {MAX_DISTANCE_WORK} pairs of characters, not {} by {}", "`edit_distance` confronta testi di al massimo {MAX_DISTANCE_WORK} coppie di caratteri, non {} per {}"),
        ("to count a piece of text in a text, use `occurrences(text piece)`", "per contare un pezzo di testo in un testo, usa `occurrences(text piece)`"),
        ("to count the elements equal to a value, use `occurrences(list x)`", "per contare gli elementi uguali a un valore, usa `occurrences(list x)`"),
        ("the value comes first, then the spec: `format(42 \"05\")`; to put values in a text, use braces", "prima viene il valore, poi la specifica: `format(42 \"05\")`; per mettere valori in un testo, usa le graffe"),
        ("return `Some(x)` to keep x, or `None` to leave the element out", "restituisci `Some(x)` per tenere x, o `None` per escludere l'elemento"),
        ("return `Some([value next])` to go on, or `None` to stop", "restituisci `Some([value next])` per continuare, o `None` per fermarti"),
        ("Pairs the elements of two lists (or more: one element of each list in every group): [[a1 b1] [a2 b2] ...]. It stops at the end of the shortest list.", "Accoppia gli elementi di due liste (o più: un elemento di ogni lista in ogni gruppo): [[a1 b1] [a2 b2] ...]. Si ferma alla fine della lista più corta."),
        ("Reads a date written as ISO 8601 (\"2024-02-29\", \"2024-02-29T13:05:00\", with `Z` or an offset like `+01:00` if needed): `Ok(date)`, or `Err(message)` if it is not a valid date. With a pattern like \"%d/%m/%Y\" (the directives of `format_date`), reads a date written that way.", "Legge una data scritta in ISO 8601 (\"2024-02-29\", \"2024-02-29T13:05:00\", con `Z` o uno scarto come `+01:00` se serve): `Ok(data)`, o `Err(messaggio)` se non è una data valida. Con un modello come \"%d/%m/%Y\" (le direttive di `format_date`), legge una data scritta in quel modo."),
        ("Writes a date as ISO 8601: \"2024-02-29\", with the time if the date has one, and `Z` or the offset if it has one. With a pattern, writes it the way `strftime` does: %Y year, %m month, %d day, %H hour, %M minute, %S second, %y year in two digits, %B and %b the month, %A and %a the day of the week (in English), %I and %p the 12-hour clock, %j the day of the year, %z the offset, %% a %.", "Scrive una data in ISO 8601: \"2024-02-29\", con l'ora se la data ce l'ha, e `Z` o lo scarto se ce l'ha. Con un modello, la scrive come fa `strftime`: %Y anno, %m mese, %d giorno, %H ora, %M minuto, %S secondo, %y anno in due cifre, %B e %b il mese, %A e %a il giorno della settimana (in inglese), %I e %p l'orologio a 12 ore, %j il giorno dell'anno, %z lo scarto, %% un %."),
        ("The text that shows a value the way the REPL and `debug` show it: a text between quotes, with its special characters written as escapes. `text` gives a text as it is.", "Il testo che mostra un valore come lo mostrano la REPL e `debug`: un testo tra virgolette, con i caratteri speciali scritti come escape. `text` dà un testo così com'è."),
        ("Shows values on the error output (stderr), separated by spaces, then goes to the next line: for messages that must not mix with the results of a program, which go to the standard output.", "Mostra dei valori sull'output degli errori (stderr), separati da spazi, poi va a capo: per i messaggi che non devono mescolarsi con i risultati di un programma, che vanno sull'output standard."),
        ("The value kept between two bounds: `low` if it is below, `high` if it is above, itself otherwise. For numbers, texts... any values that can be compared.", "Il valore tenuto tra due limiti: `low` se è sotto, `high` se è sopra, se stesso altrimenti. Per numeri, testi... qualsiasi valore che si possa confrontare."),
        ("The whole quotient and the remainder of a division at once: `[a // b a % b]`.", "Il quoziente intero e il resto di una divisione in una volta: `[a // b a % b]`."),
        ("The binomial coefficient \"n choose k\": the number of ways to choose k elements among n, exact even when it is very large.", "Il coefficiente binomiale \"n su k\": il numero di modi di scegliere k elementi tra n, esatto anche quando è molto grande."),
        ("The digits of a whole number (0 or more), the most significant first, in base 10 or in the base given (from 2 to 36).", "Le cifre di un numero intero (da 0 in su), la più significativa per prima, in base 10 o nella base data (da 2 a 36)."),
        ("Writes a whole number in a base from 2 to 36, with the digits 0 to 9 then the letters a to z.", "Scrive un numero intero in una base da 2 a 36, con le cifre da 0 a 9 poi le lettere da a a z."),
        ("Reads a whole number written in a base from 2 to 36: `Ok(number)`, or `Err(message)` if the text is not a number in this base. `0x`, `0o` and `0b` may come before a number in base 16, 8 and 2.", "Legge un numero intero scritto in una base da 2 a 36: `Ok(numero)`, o `Err(messaggio)` se il testo non è un numero in questa base. `0x`, `0o` e `0b` possono precedere un numero in base 16, 8 e 2."),
        ("Is the decimal number `nan` (\"not a number\")? It is never equal to anything, not even to itself.", "Il numero decimale è `nan` (\"non un numero\")? Non è mai uguale a niente, nemmeno a se stesso."),
        ("Is the number finite: neither an infinity nor `nan`? Whole numbers always are.", "Il numero è finito: né un infinito né `nan`? I numeri interi lo sono sempre."),
        ("Adds `fill` (a space by default) on both sides of the text until it is `width` characters long: titles and cells of tables stay centered. A character left over goes to the right.", "Aggiunge `fill` (uno spazio per impostazione predefinita) ai due lati del testo finché è lungo `width` caratteri: titoli e celle delle tabelle restano centrati. Un carattere in più va a destra."),
        ("Writes a value following a format spec, like Python's `format`: \".2f\" for 2 decimals, \">8\" for a width of 8, aligned on the right (\"<\" on the left, \"^\" centered), \"08.2f\" with zeros before, \",\" with the thousands separated, \"%\" as a percentage, \"x\", \"o\" and \"b\" in hexadecimal, octal and binary (\"#\" adds 0x, 0o, 0b), \"e\" with an exponent. To put values in a text, use braces. To lay out code: `rythme help fmt`.", "Scrive un valore secondo una specifica di formato, come il `format` di Python: \".2f\" per 2 decimali, \">8\" per una larghezza di 8, allineato a destra (\"<\" a sinistra, \"^\" al centro), \"08.2f\" con zeri davanti, \",\" con le migliaia separate, \"%\" come percentuale, \"x\", \"o\" e \"b\" in esadecimale, ottale e binario (\"#\" aggiunge 0x, 0o, 0b), \"e\" con un esponente. Per mettere valori in un testo, usa le graffe. Per impaginare il codice: `rythme help fmt`."),
        ("Replaces the first occurrence of `old` by `new`, and only that one.", "Sostituisce la prima occorrenza di `old` con `new`, e solo quella."),
        ("How many times an element is in a list, or a piece of text in a text (pieces that do not overlap).", "Quante volte un elemento è in una lista, o un pezzo di testo in un testo (pezzi che non si sovrappongono)."),
        ("The position of the last occurrence of an element in a list, or of a piece of text in a text: `Some(position)`, or `None` if it is not there.", "La posizione dell'ultima occorrenza di un elemento in una lista, o di un pezzo di testo in un testo: `Some(posizione)`, o `None` se non c'è."),
        ("The text without this start, if it starts with it; otherwise the text unchanged.", "Il testo senza questo inizio, se inizia così; altrimenti il testo invariato."),
        ("The text without this end, if it ends with it; otherwise the text unchanged.", "Il testo senza questa fine, se finisce così; altrimenti il testo invariato."),
        ("The text with the first character of each word in uppercase (the rest is unchanged). Words are separated by spaces.", "Il testo con il primo carattere di ogni parola in maiuscolo (il resto non cambia). Le parole sono separate da spazi."),
        ("Writes a name in snake_case: its words in lowercase, joined by `_`. Reads names written in any style: camelCase, PascalCase, kebab-case, with spaces...", "Scrive un nome in snake_case: le sue parole in minuscolo, unite da `_`. Legge nomi scritti in qualsiasi stile: camelCase, PascalCase, kebab-case, con spazi..."),
        ("Writes a name in camelCase: its words glued together, each with an uppercase first letter but the first word.", "Scrive un nome in camelCase: le sue parole incollate, ognuna con l'iniziale maiuscola tranne la prima."),
        ("Writes a name in kebab-case: its words in lowercase, joined by `-`, as in web addresses.", "Scrive un nome in kebab-case: le sue parole in minuscolo, unite da `-`, come negli indirizzi web."),
        ("The text with its uppercase letters in lowercase, and its lowercase letters in uppercase.", "Il testo con le maiuscole in minuscolo, e le minuscole in maiuscolo."),
        ("Has the text letters, all of them in uppercase? (The other characters do not count.)", "Il testo ha lettere, tutte in maiuscolo? (Gli altri caratteri non contano.)"),
        ("Has the text letters, all of them in lowercase? (The other characters do not count.)", "Il testo ha lettere, tutte in minuscolo? (Gli altri caratteri non contano.)"),
        ("The bytes of a text in UTF-8, as whole numbers from 0 to 255: an accented letter takes two of them, an emoji four.", "I byte di un testo in UTF-8, come numeri interi da 0 a 255: una lettera accentata ne occupa due, un'emoji quattro."),
        ("Cuts a text in two at the first separator: `Some([before after])`, or `None` if the separator is not there. For lines like `key=value`.", "Taglia un testo in due al primo separatore: `Some([prima dopo])`, o `None` se il separatore non c'è. Per righe come `chiave=valore`."),
        ("Cuts the lines of a text between words so that none is longer than `width` characters (a longer word stays whole on its own line).", "Taglia le righe di un testo tra le parole in modo che nessuna sia più lunga di `width` caratteri (una parola più lunga resta intera su una riga a sé)."),
        ("The edit distance (Levenshtein) between two texts: the fewest characters to add, remove or replace to go from one to the other. For spelling checkers, and to find the closest word.", "La distanza di modifica (Levenshtein) tra due testi: il minor numero di caratteri da aggiungere, togliere o sostituire per passare dall'uno all'altro. Per i correttori ortografici, e per trovare la parola più vicina."),
        ("The position of the first element for which f is true: `Some(position)`, or `None` if there is none.", "La posizione del primo elemento per cui f è vera: `Some(posizione)`, o `None` se non c'è."),
        ("The list with the element at position i replaced by f(element). A negative position counts from the end.", "La lista con l'elemento in posizione i sostituito da f(elemento). Una posizione negativa conta dalla fine."),
        ("The list or text turned by n places to the left (1 by default): the first elements go to the end. A negative n turns it to the right.", "La lista o il testo ruotati di n posti a sinistra (1 per impostazione predefinita): i primi elementi vanno alla fine. Un n negativo ruota a destra."),
        ("The list with `x` between every two elements.", "La lista con `x` tra ogni coppia di elementi."),
        ("The elements of two lists taken in turn, one from each; what is left of the longer list comes at the end.", "Gli elementi di due liste presi a turno, uno da ciascuna; quello che resta della lista più lunga viene alla fine."),
        ("Counts how many times each value is in a list: a dict from each value to its count (like Python's `Counter`).", "Conta quante volte ogni valore è in una lista: un dizionario da ogni valore al suo conteggio (come il `Counter` di Python)."),
        ("The values that come most often, with their counts: a list of `[value count]` pairs, the most frequent first (on a tie, the one seen first). With n, only the first n.", "I valori che compaiono più spesso, con i loro conteggi: una lista di coppie `[valore conteggio]`, il più frequente per primo (in caso di parità, quello visto per primo). Con n, solo i primi n."),
        ("The list without the elements whose key (given by f) was already seen: the first element of each key stays.", "La lista senza gli elementi la cui chiave (data da f) è già stata vista: resta il primo elemento di ogni chiave."),
        ("The list sorted by the key that the function gives, from the largest key to the smallest; elements with the same key keep their order.", "La lista ordinata secondo la chiave che la funzione dà, dalla chiave più grande alla più piccola; gli elementi con la stessa chiave mantengono il loro ordine."),
        ("Cuts a list into runs of neighbour elements that have the same key (given by f).", "Taglia una lista in sequenze di elementi vicini che hanno la stessa chiave (data da f)."),
        ("Cuts a list or a text in two at position i: `[before, from i on]`. A negative position counts from the end.", "Taglia una lista o un testo in due in posizione i: `[prima, da i in poi]`. Una posizione negativa conta dalla fine."),
        ("Every way to choose k elements of the list, each kept in the order of the list.", "Ogni modo di scegliere k elementi della lista, ognuno tenuto nell'ordine della lista."),
        ("Every order of the elements of the list, or of k of them.", "Ogni ordine degli elementi della lista, o di k di essi."),
        ("Every way to take one element of each list: the cartesian product.", "Ogni modo di prendere un elemento da ogni lista: il prodotto cartesiano."),
        ("The opposite of `zip`: a list of pairs (or of lists of the same length) becomes the list of the first elements, the list of the second ones...", "Il contrario di `zip`: una lista di coppie (o di liste della stessa lunghezza) diventa la lista dei primi elementi, la lista dei secondi..."),
        ("A list of n values: `start`, then f(start), then f of that... For sequences where each value comes from the one before.", "Una lista di n valori: `start`, poi f(start), poi f di quello... Per le successioni in cui ogni valore viene dal precedente."),
        ("Builds a list from a starting state: f receives the state and gives `Some([value, next state])` to add a value and go on, or `None` to stop.", "Costruisce una lista da uno stato iniziale: f riceve lo stato e dà `Some([valore, stato successivo])` per aggiungere un valore e continuare, o `None` per fermarsi."),
        ("Applies f to each element and keeps the values of the `Some(...)` it gives, leaving out the `None`: filtering and transforming at once.", "Applica f a ogni elemento e tiene i valori dei `Some(...)` che dà, escludendo i `None`: filtrare e trasformare in una volta."),
        ("The value found by following a path of keys into records, dicts and lists nested in one another (names of fields, keys, positions): `Some(value)`, or `None` as soon as one is missing. For data read with `parse_json`.", "Il valore trovato seguendo un percorso di chiavi dentro record, dizionari e liste annidati gli uni negli altri (nomi di campi, chiavi, posizioni): `Some(valore)`, o `None` appena ne manca uno. Per i dati letti con `parse_json`."),
        ("Merges two records or two dicts; for a key in both, f receives the two values and gives the one kept.", "Unisce due record o due dizionari; per una chiave presente in entrambi, f riceve i due valori e dà quello da tenere."),
        ("A dict where the values of a record or a dict have become the keys, and the keys the values. When a value comes several times, the last key wins.", "Un dizionario in cui i valori di un record o di un dizionario sono diventati le chiavi, e le chiavi i valori. Quando un valore compare più volte, vince l'ultima chiave."),
        ("The record or dict with only the keys given (in a list or a set); a key that is missing is ignored.", "Il record o il dizionario con solo le chiavi date (in una lista o in un insieme); una chiave che manca viene ignorata."),
        ("The record or dict without the keys given (in a list or a set).", "Il record o il dizionario senza le chiavi date (in una lista o in un insieme)."),
        ("The record or dict with each key replaced by f(key); for a record, f must give a text.", "Il record o il dizionario con ogni chiave sostituita da f(chiave); per un record, f deve dare un testo."),
        ("The record or dict where the value of `key` is replaced by f(value); when the key is missing, it is added with `default`. Handy to count: `update(counts word 1 fn(n) = n + 1)`.", "Il record o il dizionario in cui il valore di `key` è sostituito da f(valore); quando la chiave manca, viene aggiunta con `default`. Comodo per contare: `update(counts word 1 fn(n) = n + 1)`."),
        ("The elements that are in exactly one of the two sets.", "Gli elementi che sono in esattamente uno dei due insiemi."),
        ("Have the two sets no element in common?", "I due insiemi non hanno nessun elemento in comune?"),
        ("The value inside `Some(x)` or `Ok(x)`; otherwise what f gives: f receives nothing for `None`, and the error for `Err(e)`. The default is computed only when it is needed.", "Il valore dentro `Some(x)` o `Ok(x)`; altrimenti quello che dà f: f non riceve niente per `None`, e l'errore per `Err(e)`. Il valore predefinito viene calcolato solo quando serve."),
        ("The value inside `Some(x)` or `Ok(x)`, like `unwrap`; otherwise stops the program with your message, which says what was expected.", "Il valore dentro `Some(x)` o `Ok(x)`, come `unwrap`; altrimenti ferma il programma con il tuo messaggio, che dice cosa ci si aspettava."),
        ("Makes one Result of a list of Results: `Ok(list of the values)` if they are all `Ok`, or else the first `Err`. When reading many values where one mistake must stop everything.", "Fa un solo Result da una lista di Result: `Ok(lista dei valori)` se sono tutti `Ok`, altrimenti il primo `Err`. Quando si leggono molti valori e un solo errore deve fermare tutto."),
        ("The date n months later (earlier if n is negative). A day that the new month does not have becomes its last day: 31 January plus one month is the end of February.", "La data n mesi dopo (prima se n è negativo). Un giorno che il nuovo mese non ha diventa il suo ultimo giorno: il 31 gennaio più un mese è la fine di febbraio."),
        ("The number of the day in its year, from 1 (1 January) to 365, or 366 in a leap year.", "Il numero del giorno nel suo anno, da 1 (1° gennaio) a 365, o 366 in un anno bisestile."),
        ("n decimal numbers evenly spaced from `start` to `end`, both included: to draw a function with `plot`, or to try values.", "n numeri decimali equidistanti da `start` a `end`, entrambi inclusi: per disegnare una funzione con `plot`, o per provare dei valori."),
        ("The correlation (Pearson) of two lists of numbers of the same length: from -1 (they vary in opposite ways) to 1 (they vary together); about 0 when they are not linearly related.", "La correlazione (di Pearson) di due liste di numeri della stessa lunghezza: da -1 (variano in modo opposto) a 1 (variano insieme); circa 0 quando non sono legate linearmente."),
        ("The covariance of two lists of numbers of the same length, divided by their length like `variance`.", "La covarianza di due liste di numeri della stessa lunghezza, divisa per la loro lunghezza come `variance`."),
        ("Encodes a text in Base64 (its UTF-8 bytes), as in emails, web pages and the headers of HTTP requests.", "Codifica un testo in Base64 (i suoi byte UTF-8), come nelle email, nelle pagine web e nelle intestazioni delle richieste HTTP."),
        ("Decodes a Base64 text: `Ok(text)`, or `Err(message)` if it is not valid Base64, or not a text once decoded.", "Decodifica un testo Base64: `Ok(testo)`, o `Err(messaggio)` se non è Base64 valido, o non è un testo una volta decodificato."),
        ("Encodes a text to put it in a web address: every character but the letters, the digits and `-_.~` becomes `%` and two hexadecimal digits (a space is `%20`).", "Codifica un testo per metterlo in un indirizzo web: ogni carattere tranne le lettere, le cifre e `-_.~` diventa `%` e due cifre esadecimali (uno spazio è `%20`)."),
        ("Decodes a text of a web address (`%20`...): `Ok(text)`, or `Err(message)` if a `%` is not followed by two hexadecimal digits.", "Decodifica un testo di un indirizzo web (`%20`...): `Ok(testo)`, o `Err(messaggio)` se un `%` non è seguito da due cifre esadecimali."),
        ("Cube root: the number whose cube is x, for negative numbers too.", "Radice cubica: il numero il cui cubo è x, anche per i numeri negativi."),
        ("The length of the hypotenuse, or the distance from (0, 0) to the point (x, y): `sqrt(x * x + y * y)`, without overflow for very large numbers.", "La lunghezza dell'ipotenusa, o la distanza da (0, 0) al punto (x, y): `sqrt(x * x + y * y)`, senza overflow per i numeri molto grandi."),
        ("Hyperbolic sine.", "Seno iperbolico."),
        ("Hyperbolic cosine.", "Coseno iperbolico."),
        ("Inverse hyperbolic sine: the number whose `sinh` is x.", "Seno iperbolico inverso: il numero il cui `sinh` è x."),
        ("Inverse hyperbolic cosine: the number (0 or more) whose `cosh` is x, for x of 1 or more.", "Coseno iperbolico inverso: il numero (da 0 in su) il cui `cosh` è x, per x da 1 in su."),
        ("Inverse hyperbolic tangent: the number whose `tanh` is x, for x between -1 and 1 (both excluded).", "Tangente iperbolica inversa: il numero la cui `tanh` è x, per x tra -1 e 1 (esclusi)."),
        ("The last element for which f is true: `Some(element)`, or `None` if there is none.", "L'ultimo elemento per cui f è vera: `Some(elemento)`, o `None` se non c'è."),
        ("The position of the last element for which f is true: `Some(position)`, or `None` if there is none.", "La posizione dell'ultimo elemento per cui f è vera: `Some(posizione)`, o `None` se non c'è."),
        ("Waits `seconds` seconds (0.5 for half a second), then the program goes on: between two requests to a web service, or to show something step by step.", "Aspetta `seconds` secondi (0.5 per mezzo secondo), poi il programma continua: tra due richieste a un servizio web, o per mostrare qualcosa passo per passo."),
        ("A new random identifier (UUID version 4): a text of 36 characters, to name the records of a database or files. Its numbers come from `random` (`random_seed` makes them repeatable): it is not for secrets.", "Un nuovo identificatore casuale (UUID versione 4): un testo di 36 caratteri, per dare un nome ai record di un database o a dei file. I suoi numeri vengono da `random` (`random_seed` li rende ripetibili): non è fatto per i segreti."),
        ("The SHA-256 digest of a text (of its UTF-8 bytes), in 64 hexadecimal digits: to check that a text or a file did not change. Not for passwords, which need a slow hash.", "L'impronta SHA-256 di un testo (dei suoi byte UTF-8), in 64 cifre esadecimali: per controllare che un testo o un file non sia cambiato. Non per le password, che richiedono un hash lento."),
        ("Cuts a web address into its parts: `Ok({scheme user password host port path query fragment})`, or `Err(message)` if it is not a web address. The parts are texts as written, still encoded (empty when absent: `url_decode` decodes them, `parse_query` reads the query), except `port`, an `Option`; the scheme and the host are in lower case.", "Divide un indirizzo web nelle sue parti: `Ok({scheme user password host port path query fragment})`, o `Err(messaggio)` se non è un indirizzo web. Le parti sono testi così come sono scritti, ancora codificati (vuoti se mancano: `url_decode` li decodifica, `parse_query` legge la query), tranne `port`, un `Option`; lo schema e l'host sono in minuscolo."),
        ("Reads the query of a web address (what follows the `?`, like `q=caf%C3%A9&page=2`) into a dict of texts, decoded (`+` is a space). A name given several times keeps its last value. Never fails: what cannot be decoded stays as it is.", "Legge la query di un indirizzo web (quello che segue il `?`, come `q=caf%C3%A9&page=2`) in un dizionario di testi, decodificati (`+` è uno spazio). Un nome dato più volte tiene il suo ultimo valore. Non fallisce mai: quello che non si può decodificare resta com'è."),
        ("Writes a record or a dict as the query of a web address: `name=value` joined by `&`, encoded like `url_encode`. A value that is not a text is shown as `print` shows it; a list gives the name once for each element.", "Scrive un record o un dizionario come query di un indirizzo web: dei `nome=valore` uniti da `&`, codificati come con `url_encode`. Un valore che non è un testo viene mostrato come lo mostra `print`; una lista dà il nome una volta per ogni elemento."),
        (
            r#"More functions on lists
  find_index([3 8 5] is_even)          # Some(1)
  sort_by_desc(["a" "ccc" "bb"] len)    # ["ccc" "bb" "a"]
  tally(["a" "b" "a"])                  # dict("a" => 2 "b" => 1)
  most_common(words 3)                   # the 3 most frequent, with their counts
  split_at([1 2 3] 1)                  # [[1] [2 3]]
  rotate_by([1 2 3] 1)                 # [2 3 1]
  combinations([1 2 3] 2)              # [[1 2] [1 3] [2 3]]
  iterate(1 5 fn(x) = x * 2)            # [1 2 4 8 16]
  permutations(xs)   cartesian_product(xs ys)   unzip(pairs)   zip(xs ys zs)
  filter_map(xs f)   chunk_by(xs f)   unique_by(xs f)"#,
            r#"Altre funzioni sulle liste
  find_index([3 8 5] is_even)          # Some(1)
  sort_by_desc(["a" "ccc" "bb"] len)    # ["ccc" "bb" "a"]
  tally(["a" "b" "a"])                  # dict("a" => 2 "b" => 1)
  most_common(words 3)                   # i 3 più frequenti, con i loro conteggi
  split_at([1 2 3] 1)                  # [[1] [2 3]]
  rotate_by([1 2 3] 1)                 # [2 3 1]
  combinations([1 2 3] 2)              # [[1 2] [1 3] [2 3]]
  iterate(1 5 fn(x) = x * 2)            # [1 2 4 8 16]
  permutations(xs)   cartesian_product(xs ys)   unzip(pairs)   zip(xs ys zs)
  filter_map(xs f)   chunk_by(xs f)   unique_by(xs f)"#,
        ),
        (
            r##"More functions on texts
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
  edit_distance("kitten" "sitting")        # 3"##,
            r##"Altre funzioni sui testi
  format(3.14159 ".2f")         # "3.14"  (le specifiche di formato di Python: ">8", ",d", ".1%", "#x"...)
  center("hi" 6 "*")           # "**hi**"
  replace_first("a-b-c" "-" "+")          # "a+b-c"
  occurrences("banana" "an")    # 2
  remove_prefix("Mr Smith" "Mr ")          # "Smith"  (e remove_suffix)
  split_once("key=value" "=")   # Some(["key" "value"])
  snake_case("helloWorld")       # "hello_world"  (e camel_case, kebab_case)
  capitalize_words("ada lovelace")          # "Ada Lovelace"
  word_wrap(text 40)            # righe di al massimo 40 caratteri
  to_base(255 16)   from_base("ff" 16)    # "ff" e Ok(255)
  edit_distance("kitten" "sitting")        # 3"##,
        ),
        (
            r#"More functions on records and dicts
  dig(data ["user" "langs" 0])           # Some(...), or None: deep inside
  select_keys(person ["name" "age"])      # only these keys (reject_keys: without them)
  merge_with(a b fn(x y) = x + y)        # f decides for a key in both
  update(counts "apples" 1 fn(n) = n + 1)  # +1, or 1 when missing
  invert({a: 1 b: 2})                      # dict(1 => "a" 2 => "b")
  map_keys(r upper)   symmetric_difference(s t)   is_disjoint(s t)"#,
            r#"Altre funzioni su record e dizionari
  dig(data ["user" "langs" 0])           # Some(...), o None: in profondità
  select_keys(person ["name" "age"])      # solo queste chiavi (reject_keys: senza di esse)
  merge_with(a b fn(x y) = x + y)        # f decide per una chiave presente in entrambi
  update(counts "apples" 1 fn(n) = n + 1)  # +1, o 1 quando manca
  invert({a: 1 b: 2})                      # dict(1 => "a" 2 => "b")
  map_keys(r upper)   symmetric_difference(s t)   is_disjoint(s t)"#,
        ),
        (
            r#"More helpers
  unwrap_or_else(x, fn(e) = ...)   # the default, computed only when it is needed
  expect(x "a config file")       # like unwrap, with your message if it fails
  all_ok(map(texts parse_int))    # Ok([...]), or the first Err
  filter_map(xs f)                # the values of the Some(...) that f gives"#,
            r#"Altri aiuti
  unwrap_or_else(x, fn(e) = ...)   # il valore predefinito, calcolato solo quando serve
  expect(x "a config file")       # come unwrap, con il tuo messaggio se fallisce
  all_ok(map(texts parse_int))    # Ok([...]), o il primo Err
  filter_map(xs f)                # i valori dei Some(...) che f dà"#,
        ),
        (
            r#"More on dates
  add_months(date 1)                       # 31 January + 1 month: the end of February
  day_of_year(date)                         # from 1 to 366
  format_date(date "%d/%m/%Y %H:%M")       # with a pattern: %Y %m %d %H %M %S %B %A...
  parse_date("29/02/2024" "%d/%m/%Y")      # Ok({year: 2024 month: 2 day: 29})"#,
            r#"Altro sulle date
  add_months(date 1)                       # 31 gennaio + 1 mese: la fine di febbraio
  day_of_year(date)                         # da 1 a 366
  format_date(date "%d/%m/%Y %H:%M")       # con un modello: %Y %m %d %H %M %S %B %A...
  parse_date("29/02/2024" "%d/%m/%Y")      # Ok({year: 2024 month: 2 day: 29})"#,
        ),
        // src/cli.rs
        ("run a program; the words after the file are its arguments", "esegue un programma; le parole dopo il file sono i suoi argomenti"),
        ("find problems without running the program", "trova i problemi senza eseguire il programma"),
        ("run the tests of a file or of a folder", "esegue i test di un file o di una cartella"),
        ("give the code its official layout", "dà al codice il suo formato ufficiale"),
        ("write the documentation of a file from its ## comments", "scrive la documentazione di un file dai suoi commenti ##"),
        ("apply the safe fixes of the problems that `rythme check` finds", "applica le correzioni sicure dei problemi che trova `rythme check`"),
        ("show a calculation step by step", "mostra un calcolo passo per passo"),
        ("pause a program where you want and look at its values", "mette in pausa un programma dove vuoi e ne guarda i valori"),
        ("the debugger for editors (Debug Adapter Protocol)", "il debugger per gli editor (Debug Adapter Protocol)"),
        ("exercises checked automatically", "esercizi corretti automaticamente"),
        ("create a project (rythme.toml, src/, tests/)", "crea un progetto (rythme.toml, src/, tests/)"),
        ("guided tour of the language, step by step", "visita guidata del linguaggio, passo per passo"),
        ("help on a topic, a function or an error code", "aiuto su un argomento, una funzione o un codice di errore"),
        ("explain an error or warning code, like E003", "spiega un codice di errore o di avviso, come E003"),
        ("run a piece of code given on the command line", "esegue un pezzo di codice dato sulla riga di comando"),
        ("interactive mode: try code line by line (also `rythme` alone)", "modalità interattiva: prova il codice riga per riga (anche `rythme` da solo)"),
        ("language server, for editors (VS Code, Neovim...)", "server del linguaggio, per gli editor (VS Code, Neovim...)"),
        ("server for AI assistants (Model Context Protocol)", "server per gli assistenti di IA (Model Context Protocol)"),
        ("the version of Rythme", "la versione di Rythme"),
        ("completion of the commands in a shell", "completamento dei comandi in una shell"),
        ("the manual page of the command, to install with `man`", "la pagina di manuale del comando, da installare con `man`"),
        ("how to install the latest version of Rythme", "come installare l'ultima versione di Rythme"),
        (
            r#"  --seed N        the same draws of random and shuffle on every run
  --watch         run the program again whenever one of its files changes
  --sandbox       no files, folders, environment variables, network
                  nor other programs
  --format json   the output and the errors as JSON, for tools
  FILE may be `-`: the program is read from the standard input.
  At the root of a project, `rythme run` runs its program."#,
            r#"  --seed N        le stesse estrazioni di random e shuffle a ogni esecuzione
  --watch         rieseguire il programma quando uno dei suoi file cambia
  --sandbox       niente file, cartelle, variabili d'ambiente, rete
                  né altri programmi
  --format json   l'output e gli errori in JSON, per gli strumenti
  FILE può essere `-`: il programma viene letto dall'input standard.
  Alla radice di un progetto, `rythme run` esegue il suo programma."#,
        ),
        (
            r#"  --format json   the problems as JSON, for tools and AI assistants
  A folder checks every .ry file inside it; at the root of a project,
  `rythme check` checks the files of the project.
  Exit code: 0 without errors (warnings allowed), 1 with errors."#,
            r#"  --format json   i problemi in JSON, per gli strumenti e gli assistenti di IA
  Una cartella controlla ogni file .ry al suo interno; alla radice di un
  progetto, `rythme check` controlla i file del progetto.
  Codice di uscita: 0 senza errori (avvisi ammessi), 1 con errori."#,
        ),
        (
            r#"  --filter NAME   only the tests whose name contains NAME
  --seed N        the same draws of random on every run
  --watch         run the tests again whenever a file changes
  --sandbox       no files, folders, environment variables, network
                  nor other programs
  --format json   the results as JSON
  Exit code: 0 when every test passes, 1 otherwise."#,
            r#"  --filter NOME   solo i test il cui nome contiene NOME
  --seed N        le stesse estrazioni di random a ogni esecuzione
  --watch         riesegue i test ogni volta che un file cambia
  --sandbox       niente file, cartelle, variabili d'ambiente, rete
                  né altri programmi
  --format json   i risultati in JSON
  Codice di uscita: 0 quando ogni test passa, 1 altrimenti."#,
        ),
        (
            r#"  --check         only check, for continuous integration: exit code 1 when a
                  file must be formatted
  A folder formats all its .ry files; `-` reads the code from the standard
  input and writes it formatted."#,
            r#"  --check         controlla soltanto, per l'integrazione continua: codice di
                  uscita 1 quando un file va formattato
  Una cartella formatta tutti i suoi file .ry; `-` legge il codice dall'input
  standard e lo scrive formattato."#,
        ),
        (
            r#"  --dry-run       only show the changes, as a diff
  --all           also apply the fixes that are only likely
  --format json   the fixes as JSON
  Exit code: 0 when no error is left, 1 otherwise (with --dry-run: 1 when
  something would change)."#,
            r#"  --dry-run       mostra soltanto le modifiche, come diff
  --all           applica anche le correzioni soltanto probabili
  --format json   le correzioni in JSON
  Codice di uscita: 0 quando non resta nessun errore, 1 altrimenti (con
  --dry-run: 1 quando qualcosa cambierebbe)."#,
        ),
        (
            r#"  --max N         show at most N steps
  --width N       cut the lines at N characters (20 at least)
  Without an expression, the steps of the whole file, line after line."#,
            r#"  --max N         mostra al massimo N passi
  --width N       taglia le righe a N caratteri (almeno 20)
  Senza espressione, i passi di tutto il file, riga per riga."#,
        ),
        (
            r#"  In the debugger, `help` lists its commands: break, run, next, step,
  finish, where, print, locals, quit."#,
            r#"  Nel debugger, `help` elenca i suoi comandi: break, run, next, step,
  finish, where, print, locals, quit."#,
        ),
        ("  Your editor starts it: the VS Code extension does, for the debugger type `rythme`.", "  Lo avvia il tuo editor: lo fa l'estensione VS Code, per il tipo di debugger `rythme`."),
        (
            r#"  list            the exercises, from the easiest
  start NAME      write the file of an exercise, to complete
  check FILE.ry   run its tests and give hints"#,
            r#"  list            gli esercizi, dal più facile
  start NOME      scrive il file di un esercizio, da completare
  check FILE.ry   esegue i suoi test e dà suggerimenti"#,
        ),
        (
            r#"  `rythme help` shows what a newcomer needs, `rythme help --all` every command
  and topic, `rythme help essentials` the functions most programs need,
  `rythme help builtins` every function, `rythme help llms` the whole language
  in one text (for AI assistants)."#,
            r#"  `rythme help` mostra ciò che serve per iniziare, `rythme help --all` ogni
  comando e argomento, `rythme help essentials` le funzioni che servono alla
  maggior parte dei programmi, `rythme help builtins` tutte le funzioni,
  `rythme help llms` tutto il linguaggio in un solo testo (per gli assistenti di IA)."#,
        ),
        ("  Without a code, the list of the codes; --format json gives them all.", "  Senza codice, l'elenco dei codici; --format json li dà tutti."),
        ("  The value of the last expression is shown, unless it is ().", "  Viene mostrato il valore dell'ultima espressione, a meno che non sia ()."),
        ("  `:help` lists the commands of the interactive mode.", "  `:help` elenca i comandi della modalità interattiva."),
        ("  --verbose       also the system, the languages, the functions and the formats", "  --verbose       anche il sistema, le lingue, le funzioni e i formati"),
        ("Then open a new shell.", "Poi apri una nuova shell."),
        (
            r#"  rythme man > rythme.1 && man ./rythme.1
  To install it: put rythme.1 in a folder of the manual pages, like
  ~/.local/share/man/man1."#,
            r#"  rythme man > rythme.1 && man ./rythme.1
  Per installarla: metti rythme.1 in una cartella delle pagine di manuale, come
  ~/.local/share/man/man1."#,
        ),
        (
            r#"
Options of every command: --lang CODE ({codes}), --no-color
"#,
            r#"
Opzioni di ogni comando: --lang CODICE ({codes}), --no-color
"#,
        ),
        (
            r#"See also `rythme help {topic}`.
"#,
            r#"Vedi anche `rythme help {topic}`.
"#,
        ),
        (
            r#"
Tools
  rythme CMD --help         the options of a command, like rythme test --help
  rythme run -              run the program read from the standard input
  rythme check FOLDER       check every .ry file of a folder
  rythme build FILE.ry      one program to give away, which runs without Rythme
  rythme completions SHELL  completion of the commands: bash, zsh, fish, powershell
  rythme man                the manual page of the command (rythme man > rythme.1)
  rythme version --verbose  the version, with the system and what Rythme contains
  rythme upgrade            how to install the latest version
"#,
            r#"
Strumenti
  rythme CMD --help         le opzioni di un comando, come rythme test --help
  rythme run -              esegue il programma letto dall'input standard
  rythme check CARTELLA     controlla ogni file .ry di una cartella
  rythme build FILE.ry      un programma da distribuire, che funziona senza Rythme
  rythme completions SHELL  completamento dei comandi: bash, zsh, fish, powershell
  rythme man                la pagina di manuale del comando (rythme man > rythme.1)
  rythme version --verbose  la versione, con il sistema e quello che contiene Rythme
  rythme upgrade            come installare l'ultima versione
"#,
        ),
        ("unknown option `{bad}` for `rythme version`: the option is --verbose", "opzione sconosciuta `{bad}` per `rythme version`: l'opzione è --verbose"),
        ("`rythme upgrade` takes no argument, not `{bad}`", "`rythme upgrade` non prende argomenti, non `{bad}`"),
        (
            r#"This is rythme {v} ({exe}).
To install the latest version, type:
  {how}
The versions and what changed: https://github.com/maxlestage/Rythme/blob/master/CHANGELOG.md
Within 5.x, a program that runs keeps running, with the same output.
"#,
            r#"Questo è rythme {v} ({exe}).
Per installare l'ultima versione, scrivi:
  {how}
Le versioni e cosa è cambiato: https://github.com/maxlestage/Rythme/blob/master/CHANGELOG.md
Nella 5.x, un programma che funziona continua a funzionare, con lo stesso output.
"#,
        ),
        ("unknown shell `{s}`.", "shell sconosciuta `{s}`."),
        ("which shell?", "quale shell?"),
        (
            r#"{what} Write one of bash, zsh, fish, powershell, like `rythme completions bash`
see `rythme completions --help`"#,
            r#"{what} Scrivi una tra bash, zsh, fish, powershell, come `rythme completions bash`
vedi `rythme completions --help`"#,
        ),
        ("`rythme man` takes no argument, not `{bad}`", "`rythme man` non prende argomenti, non `{bad}`"),
        ("Name", "Nome"),
        ("rythme - a small programming language with help everywhere", "rythme - un piccolo linguaggio di programmazione con aiuto ovunque"),
        ("Synopsis", "Sinossi"),
        ("Description", "Descrizione"),
        ("Rythme runs, checks, tests and formats programs written in Rythme. Without a command, `rythme` starts the interactive mode; `rythme file.ry` runs a program. Every message has a code explained by `rythme explain CODE`, and `rythme help` shows help on the language and its functions.", "Rythme esegue, controlla, testa e formatta programmi scritti in Rythme. Senza comando, `rythme` avvia la modalità interattiva; `rythme file.ry` esegue un programma. Ogni messaggio ha un codice spiegato da `rythme explain CODICE`, e `rythme help` mostra l'aiuto sul linguaggio e sulle sue funzioni."),
        ("Commands", "Comandi"),
        ("Options", "Opzioni"),
        ("the language of the messages: {codes}", "la lingua dei messaggi: {codes}"),
        ("messages without colors", "messaggi senza colori"),
        ("the help; after a command, its options", "l'aiuto; dopo un comando, le sue opzioni"),
        ("Environment", "Ambiente"),
        ("the language of the messages, before LC_ALL, LC_MESSAGES and LANG", "la lingua dei messaggi, prima di LC_ALL, LC_MESSAGES e LANG"),
        ("when set, messages without colors", "se impostata, messaggi senza colori"),
        ("Exit status", "Stato di uscita"),
        ("0 when everything went well; 1 after an error in the program, a failed test or a problem found; 2 for a command written wrongly. A program may choose its own code with exit(code).", "0 quando è andato tutto bene; 1 dopo un errore nel programma, un test fallito o un problema trovato; 2 per un comando scritto male. Un programma può scegliere il proprio codice con exit(code)."),
        ("See also", "Vedi anche"),
        ("no .ry file in `{a}`", "nessun file .ry in `{a}`"),
        ("the standard input cannot be read: {e}", "impossibile leggere l'input standard: {e}"),
        ("  `rythme run -- ARGS...` gives arguments to this program.", "  `rythme run -- ARGS...` dà argomenti a questo programma."),
        (
            r#"  Only the Rythme files (`use`) are inside. The files that the program reads
  (read_file...) are not: give them with it. They are looked for in the current
  folder, the one where the program is started."#,
            r#"  Dentro ci sono solo i file Rythme (`use`). I file che il programma legge
  (read_file...) non ci sono: distribuiscili insieme a lui. Vengono cercati
  nella cartella corrente, quella da cui si avvia il programma."#,
        ),
        // src/cli.rs: the commands of the package index
        ("take the newest versions that the ranges of rythme.toml allow", "prende le versioni più recenti che gli intervalli di rythme.toml permettono"),
        (
            r#"  Without names, every dependency. rythme.toml does not change;
  rythme.lock gets the new versions."#,
            r#"  Senza nomi, ogni dipendenza. rythme.toml non cambia;
  rythme.lock riceve le nuove versioni."#,
        ),
        ("the argument `{shown}` is not valid UTF-8: Rythme reads only names and words written in UTF-8; rename the file, or give the program its input another way", "l'argomento `{shown}` non è UTF-8 valido: Rythme legge solo nomi e parole scritti in UTF-8; rinomina il file, oppure dai al programma il suo input in un altro modo"),
        // REBOL: its names, read, the help of its habits, rythme help rebol
        ("a word given as a value is a symbol, written with `:` before it: `:{word}` (REBOL writes `'{word}`); a text is written with double quotes: \"{word}\"", r#"una parola data come valore è un simbolo, scritto con `:` davanti: `:{word}` (REBOL scrive `'{word}`); un testo si scrive tra virgolette doppie: "{word}""#),
        ("a file is named by a text: `read(\"notes.txt\")` (REBOL writes `%notes.txt`); `%` gives the remainder of a division: `7 % 3`", r#"un file si indica con un testo: `read("note.txt")` (REBOL scrive `%note.txt`); `%` dà il resto di una divisione: `7 % 3`"#),
        ("to give `{name}` a value, write `{name} = ...`: `{name}: value` is how REBOL writes it, but in Rythme a `:` after a name starts its type, as in `total: Int = 10`", r#"per dare un valore a `{name}`, scrivi `{name} = ...`: `{name}: valore` è come lo scrive REBOL, ma in Rythme un `:` dopo un nome inizia il suo tipo, come in `total: Int = 10`"#),
        ("`either condition [a] [b]` is written `if condition then a else b`", r#"`either condizione [a] [b]` si scrive `if condizione then a else b`"#),
        ("functions are written `fn name(x) = x * 2`, without parameters `fn hello() = print(\"hi\")`, and anonymous ones `fn(x) = x * 2`", r#"le funzioni si scrivono `fn nome(x) = x * 2`, senza parametri `fn ciao() = print("ciao")`, e quelle anonime `fn(x) = x * 2`"#),
        ("errors are values in Rythme: an operation that may fail gives `Ok(value)` or `Err(message)`; `unwrap_or(result default)` keeps a default", r#"gli errori sono valori in Rythme: un'operazione che può fallire dà `Ok(valore)` o `Err(messaggio)`; `unwrap_or(risultato predefinito)` tiene un valore predefinito"#),
        ("there is no `make`: write a record directly, like `{{name: \"Ada\" age: 36}}`, or a changed copy, `{{..person age: 37}}`", r#"non esiste `make`: scrivi direttamente un record, come `{{nome: "Ada" eta: 36}}`, o una copia modificata, `{{..persona eta: 37}}`"#),
        ("write `get(list i)`: an Option, with positions counted from 0 (`get(xs 1)` is the second element); `xs[1]` stops the program if it is missing", r#"scrivi `get(lista i)`: un Option, con le posizioni contate da 0 (`get(xs 1)` è il secondo elemento); `xs[1]` ferma il programma se manca"#),
        ("`rythme help builtins` lists every built-in function, and `help(f)` explains one", r#"`rythme help builtins` elenca tutte le funzioni predefinite, e `help(f)` ne spiega una"#),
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
            r#"SE VIENI DA REBOL

REBOL ha mostrato che un linguaggio può essere piccolo e fare molto: poche
parole che dicono quello che fanno, una sola parola per leggere un file o
una pagina web, valori che si possono stampare e rileggere. Rythme ne
conserva lo spirito, con valori che non cambiano mai ed errori che sono
valori:

  page = read("https://example.com")                  # read http://example.com
  unwrap(write_file("copy.html" unwrap_or(page "")))  # write %copy.html page
  name = input("Il tuo nome? ")                       # name: ask "Il tuo nome? "
  print(join(["Ciao, " name "!"]))                    # print rejoin ["Ciao, " name "!"]
  [1 2 3] |> debug |> sum |> print                    # probe mostra [1 2 3], poi 6

Come in REBOL
  parole chiare                 print debug input read write_file now random
  domande                       is_empty file_exists is_some is_none
                                is_even is_odd (una domanda dà true o false)
  simboli                       :ok, come 'ok in REBOL (una parola come valore)
  blocchi senza virgole         [1 2 3], f(a b), print(a b), {nome: "Ada" eta: 36};
                                first, last, reverse, sort, unique (first e
                                last danno un Option)
  l'aiuto                       help(map), rythme help map; rythme help
                                builtins elenca tutte le funzioni, come what

I nomi di REBOL di Rythme 1, rimossi in Rythme 2.0 (rythme fix scrive quelli nuovi)
  probe → debug, ask → input, form → text, mold → inspect, rejoin → join,
  length? → len, uppercase → upper, lowercase → lower, foreach → each,
  map_each → map, remove_each → reject, found? → is_some, none? → is_none,
  write → write_file, exists? → file_exists, info? → file_info,
  delete → delete_file, make_dir → create_folder, enbase → base64_encode,
  debase → base64_decode, dehex → url_decode, wait → sleep, quit → exit.
  read dà il testo di un file, o di un indirizzo web.

Ciò che si scrive in un altro modo
  x: 10                         x = 10 (x: Int = 10 dà anche il suo tipo)
  %notes.txt                    "notes.txt": un file si indica con un testo
  'ok                           :ok
  func [x] [x * 2]              fn(x) = x * 2, o fn double(x) = x * 2
  does [print "ciao"]           fn ciao() = print("ciao")
  either c [a] [b], if c [a]    if c then a else b, if c then a
  loop 3 [...], repeat i 3 [...]
                                for i in 1..3 do ... end
  foreach x xs [...]            for x in xs do ... end, o each(xs f)
  f a b                         f(a b)
  ; un commento                 # un commento
  obj/campo, make object! [...] obj.campo, e i record {nome: "Ada" eta: 36}
  append xs 4                   push(xs 4): una lista nuova, xs resta com'è
  pick xs 2                     get(xs 1): un Option, posizioni da 0
  attempt [...], try            Ok(x) o Err(messaggio), e ? per passarlo
  switch, case                  match valore ... end, un caso per riga
  parse                         split, find_all, captures: espressioni
                                regolari (rythme help regex)

Gli operatori seguono le regole della matematica, non l'ordine della riga:
1 + 2 * 3 fa 7 (REBOL dà 9). Scrivi (1 + 2) * 3 per avere 9."#,
        ),
        ("Reads a whole text from a file or from a web address (http:// or https://), as REBOL does: `Ok(text)`, or `Err(message)`. The same as `read_file` for a file and `http_get` for a web address; `write_file` writes it back.", "Legge un intero testo da un file o da un indirizzo web (http:// o https://), come fa REBOL: `Ok(testo)`, o `Err(messaggio)`. Lo stesso di `read_file` per un file e di `http_get` per un indirizzo web; `write_file` lo riscrive."),
        // src/tools.rs, src/project.rs, src/cli.rs: rythme install facile
        ("download the dependencies of the project; rythme install facile installs Facile, the web framework", "scaricare le dipendenze del progetto; rythme install facile installa Facile, il framework web"),
        (r#"`rythme install` installs the dependencies of `rythme.toml`, or Facile with `rythme install facile` (not `{a}`)
see `rythme help projects`"#, r#"`rythme install` installa le dipendenze di `rythme.toml`, oppure Facile con `rythme install facile` (non `{a}`)
vedi `rythme help projects`"#),
        ("`{name}` needs a value", "`{name}` ha bisogno di un valore"),
        ("unknown option `{other}`: `rythme install facile [--version v0.2.0] [--dir FOLDER]`", "opzione sconosciuta `{other}`: `rythme install facile [--version v0.2.0] [--dir CARTELLA]`"),
        ("Facile has no ready-to-use program for this system ({os} {arch}): it runs on Linux and macOS, and on Windows in WSL", "Facile non ha un programma pronto per questo sistema ({os} {arch}): funziona su Linux e macOS, e su Windows dentro WSL"),
        ("Downloading {asset} ({version})...", "Download di {asset} ({version})..."),
        ("could not download {from}: {e}", "impossibile scaricare {from}: {e}"),
        ("{asset} is not listed in SHA256SUMS", "{asset} non è in SHA256SUMS"),
        ("the SHA-256 checksum of {asset} is wrong (expected {expected}, got {actual}); nothing was installed", "la somma SHA-256 di {asset} è sbagliata (attesa {expected}, ottenuta {actual}); non è stato installato nulla"),
        ("Checksum verified (SHA-256).", "Somma di controllo verificata (SHA-256)."),
        ("could not extract {asset}: {e}", "impossibile estrarre {asset}: {e}"),
        (r#"Facile {version} is installed: {shown}
Try it: facile new my-app, then facile dev my-app
"#, r#"Facile {version} è installato: {shown}
Provalo: facile new mia-app, poi facile dev mia-app
"#),
        // The registry of packages: src/registry.rs, src/packages.rs, src/project.rs, src/cli.rs
        ("search the registry of packages", "cercare nel registro dei pacchetti"),
        ("what the registry says of a package: its versions, license and owners", "cosa dice il registro di un pacchetto: le sue versioni, la licenza e i proprietari"),
        ("add a package of the registry to the project, then install it", "aggiunge al progetto un pacchetto del registro, poi lo installa"),
        ("check a package, then send it to the registry (--dry-run: only show what it sends)", "controlla un pacchetto, poi lo invia al registro (--dry-run: mostra solo cosa invia)"),
        ("withdraw a version from the registry (--undo brings it back)", "ritira una versione dal registro (--undo la ripristina)"),
        ("keep an API token of the registry, read from the standard input", "conserva un token API del registro, letto dall'input standard"),
        ("forget the API token of the registry", "dimentica il token API del registro"),
        (
            r#"  --format json   the packages found as JSON
  --update        with a package index: download its newest copy first
  Without words, every package (on a registry, the 100 newest)."#,
            r#"  --format json   i pacchetti trovati in JSON
  --update        con un indice dei pacchetti: scarica prima la sua copia più recente
  Senza parole, tutti i pacchetti (su un registro, i 100 più recenti)."#,
        ),
        (
            r#"  --format json   the package and its versions as JSON
  --update        with a package index: download its newest copy first"#,
            r#"  --format json   il pacchetto e le sue versioni in JSON
  --update        con un indice dei pacchetti: scarica prima la sua copia più recente"#,
        ),
        (
            r#"  NAME@RANGE      a range of versions, like mathlib@1.2; without a range,
                  the newest version
  rythme.toml gets the range, rythme.lock the exact version and its checksum."#,
            r#"  NOME@INTERVALLO un intervallo di versioni, come mathlib@1.2; senza intervallo,
                  la versione più recente
  rythme.toml riceve l'intervallo, rythme.lock la versione esatta e il suo checksum."#,
        ),
        (
            r#"  Checks rythme.toml, rythme check and rythme test, makes the archive
  (rythme.toml, the .ry files, README, LICENSE, CHANGELOG), shows its files,
  then sends it with the token of rythme login (or RYTHME_TOKEN).
  --dry-run         check and show, send nothing
  --verify FILE...  with a package index of git: its check of its entries"#,
            r#"  Controlla rythme.toml, rythme check e rythme test, crea l'archivio
  (rythme.toml, i file .ry, README, LICENSE, CHANGELOG), mostra i suoi file,
  poi lo invia con il token di rythme login (o RYTHME_TOKEN).
  --dry-run         controlla e mostra, non invia niente
  --verify FILE...  con un indice dei pacchetti di git: il controllo delle sue voci"#,
        ),
        (
            r#"  A withdrawn version is never chosen again, but the projects whose
  rythme.lock has it still install it. --undo brings it back. Owners only."#,
            r#"  Una versione ritirata non viene mai più scelta, ma i progetti il cui
  rythme.lock la contiene continuano a installarla. --undo la ripristina. Solo i proprietari."#,
        ),
        (
            r#"  Paste a token made on the account page of the registry; it is kept in
  RYTHME_HOME/credentials.toml, readable only by you. Also: rythme login < file."#,
            r#"  Incolla un token creato nella pagina dell'account del registro; viene conservato in
  RYTHME_HOME/credentials.toml, leggibile solo da te. Anche: rythme login < file."#,
        ),
        ("no version of `{name}` on the registry {url} fits `{range}`", "nessuna versione di `{name}` del registro {url} va bene con `{range}`"),
        ("give a `registry` or an `index`, not both", "indica un `registry` o un `index`, non entrambi"),
        ("`registry` is a registry of packages (https://...), `index` a package index of git or a folder", "`registry` è un registro di pacchetti (https://...), `index` un indice dei pacchetti di git o una cartella"),
        ("owners", "proprietari"),
        ("Its page: {}", "La sua pagina: {}"),
        ("`{name}` came from {from}: it now comes from the registry", "`{name}` veniva da {from}: ora viene dal registro"),
        ("the registry shows it, and needs it", "il registro lo mostra, e ne ha bisogno"),
        ("no API token for the registry {url}", "nessun token API per il registro {url}"),
        ("Checking `{name}` {version} before publishing it on {url}", "Controllo di `{name}` {version} prima di pubblicarlo su {url}"),
        (r#"`{f}` cannot go into the archive: a path of at most 512 characters, without `\`, `:` or control characters"#, r#"`{f}` non può andare nell'archivio: un percorso di al massimo 512 caratteri, senza `\`, `:` né caratteri di controllo"#),
        ("{n} files: the registry takes at most {max}", "{n} file: il registro ne accetta al massimo {max}"),
        ("The archive {name}-{version}.tar.gz: {n} file(s), {size} bytes", "L'archivio {name}-{version}.tar.gz: {n} file, {size} byte"),
        ("  {f} ({bytes} bytes)", "  {f} ({bytes} byte)"),
        ("  checksum: {checksum}", "  checksum: {checksum}"),
        ("the archive of `{name}` {version} is too large for the registry", "l'archivio di `{name}` {version} è troppo grande per il registro"),
        ("at most 10 MB, and 64 MB once unpacked", "al massimo 10 MB, e 64 MB una volta estratto"),
        ("Nothing was sent (--dry-run): `rythme publish` sends it to {url}", "Non è stato inviato niente (--dry-run): `rythme publish` lo invia a {url}"),
        ("Sending it to {url}", "Invio a {url}"),
        ("✓ Published `{name}` {version} on {url}: {page}", "✓ `{name}` {version} pubblicato su {url}: {page}"),
        ("Anyone can add it to a project with `rythme add {name}`; `rythme yank {name}@{version}` withdraws this version", "Chiunque può aggiungerlo a un progetto con `rythme add {name}`; `rythme yank {name}@{version}` ritira questa versione"),
        ("which version? Example: rythme yank mathlib@1.2.0 (and rythme yank mathlib@1.2.0 --undo to bring it back)", "quale versione? Esempio: rythme yank mathlib@1.2.0 (e rythme yank mathlib@1.2.0 --undo per ripristinarla)"),
        ("like `rythme yank {name}@1.2.0`", "come `rythme yank {name}@1.2.0`"),
        ("`{name}` {version} is back on {url}: it can be chosen again", "`{name}` {version} è di nuovo su {url}: può essere scelto di nuovo"),
        ("Withdrew `{name}` {version} on {url}: it is no longer chosen, but the projects whose `rythme.lock` has it still install it", "`{name}` {version} ritirato da {url}: non viene più scelto, ma i progetti il cui `rythme.lock` lo contiene continuano a installarlo"),
        (
            r#"`rythme login` reads the token from its standard input, never from the command line (`{a}`), which the shell keeps in its history
run `rythme login`, then paste the token"#,
            r#"`rythme login` legge il token dal suo input standard, mai dalla riga di comando (`{a}`), che la shell conserva nella sua cronologia
esegui `rythme login`, poi incolla il token"#,
        ),
        ("Paste an API token of {url} (made on {page}), then press Enter:", "Incolla un token API di {url} (creato su {page}), poi premi Invio:"),
        ("no token was given", "non è stato dato nessun token"),
        ("this is not an API token: one word, without spaces or quotes", "questo non è un token API: una sola parola, senza spazi né virgolette"),
        ("Token kept for {url} in {shown} (readable only by you)", "Token conservato per {url} in {shown} (leggibile solo da te)"),
        ("The variable RYTHME_TOKEN is set: it is used instead", "La variabile RYTHME_TOKEN è impostata: viene usata lei"),
        ("`rythme logout` takes no argument (`{a}`)", "`rythme logout` non accetta argomenti (`{a}`)"),
        ("Logged out of {url}: its token was removed from {shown}", "Disconnesso da {url}: il suo token è stato tolto da {shown}"),
        ("No token was kept for {url}", "Nessun token era conservato per {url}"),
        ("The variable RYTHME_TOKEN is still set", "La variabile RYTHME_TOKEN è ancora impostata"),
        ("the registry, version {range}", "il registro, versione {range}"),
        ("{range} from the registry ({how})", "{range} dal registro ({how})"),
        ("the registry gives `{dep_name}` {wanted}, but its `rythme.toml` says `{found}` {version}", "il registro dà `{dep_name}` {wanted}, ma il suo `rythme.toml` dice `{found}` {version}"),
        ("tell the maintainers of the registry", "avvisa i manutentori del registro"),
        ("`{u}` is not the address of a registry: write `https://...` (`http://` only for this computer: 127.0.0.1 or localhost)", "`{u}` non è l'indirizzo di un registro: scrivi `https://...` (`http://` solo per questo computer: 127.0.0.1 o localhost)"),
        ("the program `tar` was not found", "il programma `tar` non è stato trovato"),
        ("Rythme uses tar to make and open the archives of packages", "Rythme usa tar per creare e aprire gli archivi dei pacchetti"),
        ("install it: it comes with Windows 10, macOS and Linux", "installalo: è incluso in Windows 10, macOS e Linux"),
        ("tar failed: {said}", "tar non è riuscito: {said}"),
        ("set by `registry` in `rythme.toml`", "impostato da `registry` in `rythme.toml`"),
        ("set by the variable RYTHME_REGISTRY", "impostato dalla variabile RYTHME_REGISTRY"),
        ("the program `curl` was not found", "il programma `curl` non è stato trovato"),
        ("Rythme uses curl to reach the registry of packages", "Rythme usa curl per raggiungere il registro dei pacchetti"),
        ("install it: it comes with Windows 10, macOS and most Linux systems (on Debian or Ubuntu: sudo apt install curl)", "installalo: è incluso in Windows 10, macOS e nella maggior parte dei sistemi Linux (su Debian o Ubuntu: sudo apt install curl)"),
        ("cannot reach the registry {url}", "impossibile raggiungere il registro {url}"),
        ("curl says: {said}", "curl dice: {said}"),
        ("check the connection to the network; with `rythme.lock` and the packages already downloaded, `rythme install` needs no network", "controlla la connessione alla rete; con `rythme.lock` e i pacchetti già scaricati, `rythme install` non ha bisogno della rete"),
        ("the registry {url} refused the API token", "il registro {url} ha rifiutato il token API"),
        ("you are not an owner of `{name}` on {url}", "non sei un proprietario di `{name}` su {url}"),
        ("only its owners publish and withdraw its versions: choose another `name` in `rythme.toml`, or ask an owner", "solo i suoi proprietari pubblicano e ritirano le sue versioni: scegli un altro `name` in `rythme.toml`, o chiedi a un proprietario"),
        ("{what} is not on the registry {url}", "{what} non è nel registro {url}"),
        ("{what} is already published on {url}", "{what} è già pubblicato su {url}"),
        ("a published version never changes: raise `version` in `rythme.toml`", "una versione pubblicata non cambia mai: aumenta `version` in `rythme.toml`"),
        ("the archive of {what} is too large for the registry", "l'archivio di {what} è troppo grande per il registro"),
        ("the registry {url} refused {what}", "il registro {url} ha rifiutato {what}"),
        ("fix `rythme.toml` as it says, then run `rythme publish` again", "correggi `rythme.toml` come dice, poi esegui di nuovo `rythme publish`"),
        ("too many requests to the registry {url}", "troppe richieste al registro {url}"),
        ("wait a minute, then try again", "aspetta un minuto, poi riprova"),
        ("the registry {url} cannot reach its storage right now", "il registro {url} non riesce a raggiungere il suo archivio in questo momento"),
        ("try again in a moment", "riprova tra un momento"),
        ("the registry {url} refused the request for {what}", "il registro {url} ha rifiutato la richiesta per {what}"),
        ("the registry {url} answered {status} for {what}", "il registro {url} ha risposto {status} per {what}"),
        ("the registry says: {said}", "il registro dice: {said}"),
        ("the registry {url} sent an answer that Rythme cannot read", "il registro {url} ha inviato una risposta che Rythme non sa leggere"),
        ("check the address of the registry (`registry` in `rythme.toml`, or the variable RYTHME_REGISTRY)", "controlla l'indirizzo del registro (`registry` in `rythme.toml`, o la variabile RYTHME_REGISTRY)"),
        ("make an API token on {page}, then give it to `rythme login` (or to the variable RYTHME_TOKEN)", "crea un token API su {page}, poi dallo a `rythme login` (o alla variabile RYTHME_TOKEN)"),
        ("no package `{name}` on the registry {url}", "nessun pacchetto `{name}` nel registro {url}"),
        ("the registry gives another checksum for `{name}` {version} than `rythme.lock`", "il registro dà per `{name}` {version} un checksum diverso da quello di `rythme.lock`"),
        (
            r#"expected: {checksum}
found:    {}"#,
            r#"atteso:  {checksum}
trovato: {}"#,
        ),
        ("a published version never changes: do not use this version, and tell the maintainers of the registry", "una versione pubblicata non cambia mai: non usare questa versione, e avvisa i manutentori del registro"),
        ("the archive of `{name}` {version} does not have its checksum", "l'archivio di `{name}` {version} non ha il suo checksum"),
        (
            r#"expected: {checksum}
found:    {found}"#,
            r#"atteso:  {checksum}
trovato: {found}"#,
        ),
        ("do not use this version; tell the maintainers of the registry", "non usare questa versione; avvisa i manutentori del registro"),
        ("the archive of `{name}` {version} is refused: {why}", "l'archivio di `{name}` {version} viene rifiutato: {why}"),
        ("more than {MAX_FILES} files", "più di {MAX_FILES} file"),
        ("the path `{}` goes out of its folder", "il percorso `{}` esce dalla sua cartella"),
        ("`{}` is not a plain file", "`{}` non è un file semplice"),
        ("it has no `rythme.toml` at its root", "non ha un `rythme.toml` nella sua radice"),
        ("`{shown}` cannot be read", "`{shown}` non può essere letto"),
        ("delete it, then run `rythme login` again", "cancellalo, poi esegui di nuovo `rythme login`"),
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
            r#"I PACCHETTI E IL REGISTRO

Per ora non c'è un registro pubblico: un pacchetto viene da git o da una
cartella (`rythme help projects`), o da un registro che scegli tu, con
`registry = "https://packages.example.org"` in rythme.toml o la variabile
RYTHME_REGISTRY. Gli account e i loro token API si creano sulle sue pagine.
Un indice dei pacchetti di git o una cartella, come prima: `index = "..."` in
rythme.toml, o RYTHME_INDEX.

Con un registro scelto:

  rythme search vectors      # i pacchetti il cui nome, descrizione o parole chiave lo dicono
  rythme info mathlib        # la sua descrizione, licenza, proprietari, versioni
  rythme add mathlib         # aggiunge `mathlib = { version = "^1.2.0" }` a rythme.toml,
                             #   poi lo installa (rythme.lock conserva la versione e il suo checksum)
  rythme add mathlib@1.1     # un intervallo di versioni a tua scelta
  rythme update              # la versione più recente nell'intervallo di ogni dipendenza
  rythme login               # conserva un token API, incollato sull'input standard
  rythme publish             # controlla il tuo pacchetto, poi lo invia (--dry-run: lo mostra soltanto)
  rythme audit               # i pacchetti installati sono quelli firmati?
  rythme yank mathlib@1.2.0  # ritira una versione (--undo la ripristina)

Una dipendenza dal registro indica un intervallo di versioni:

  [dependencies]
  mathlib = { version = "^1.2.0" }    # 1.2.0 o più recente, sotto 2.0.0 (il predefinito)
  geometry = { version = "~0.3.1" }   # 0.3.x, da 0.3.1
  tools = { version = "=1.0.0" }      # esattamente questa

`rythme install` prende la versione di rythme.lock finché è nell'intervallo,
e `rythme update` la più recente; una versione ritirata non viene mai scelta,
ma un progetto il cui rythme.lock la contiene continua a installarla.

Sicurezza: i nomi sono nomi Rythme (niente `/`, niente `..`), il registro si
raggiunge con https, ogni archivio deve avere il checksum del registro (e di
rythme.lock), i suoi file devono restare nella loro cartella, e niente di un
pacchetto viene eseguito quando lo si installa.

Pubblicare: crea un token API nella pagina dell'account del registro, dallo a
`rythme login` (conservato in RYTHME_HOME/credentials.toml, leggibile solo da
te; o la variabile RYTHME_TOKEN), poi `rythme publish` controlla rythme.toml
(descrizione, licenza), `rythme check` e `rythme test`, e invia rythme.toml,
i file .ry, README, LICENSE e CHANGELOG. Una versione pubblicata non cambia
mai.

`rythme publish` firma il pacchetto con la tua chiave (RYTHME_HOME/signing.key,
creata la prima volta, o la variabile RYTHME_SIGNING_KEY). rythme.lock conserva
questa chiave e rifiuta una versione successiva firmata con un'altra: conserva
una copia del file e non mostrarlo a nessuno."#,
        ),
        ("make one program to give away, which runs without Rythme", "fare un programma da distribuire, che funziona senza Rythme"),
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
  `codesign --force -s - PROGRAM` on the Mac."#, r#"  -o USCITA       il programma da scrivere (per default il nome del file
                  senza .ry, con .exe per Windows)
  --native        codice macchina: lo stesso programma, spesso più volte più
                  veloce (scarica il suo compilatore la prima volta)
  --for SISTEMA   per un altro sistema: linux-x86_64, linux-arm64, macos-arm64,
                  macos-x86_64, windows-x86_64, windows-arm64, o wasm
                  (WebAssembly: un solo file per tutti); scarica il
                  rythme di quel sistema
  Il programma viene prima controllato, e contiene ogni file che usa. I suoi
  argomenti sono tutti per args() e options(). Nella radice di un progetto,
  `rythme build` fa il suo programma. Costruito per macOS su un altro
  sistema, può richiedere `codesign --force -s - PROGRAMMA` sul Mac."#),
        ("this program, made by `rythme build`, is damaged: build it again", "questo programma, fatto da `rythme build`, è danneggiato: costruiscilo di nuovo"),
        ("see `rythme build --help`", "vedi `rythme build --help`"),
        ("unknown system `{value}` for `--for`: write one of {known}", "sistema sconosciuto `{value}` per `--for`: scrivi uno di {known}"),
        ("unknown option `{a}`: `rythme build FILE.ry [-o OUTPUT] [--native] [--for SYSTEM]`", "opzione sconosciuta `{a}`: `rythme build FILE.ry [-o USCITA] [--native] [--for SISTEMA]`"),
        ("cannot run `{}`: {e}", "impossibile avviare `{}`: {e}"),
        ("`--native` does not exist for {system} yet, only for {known}; without it, `rythme build` works here too", "`--native` non esiste ancora per {system}, solo per {known}; senza, `rythme build` funziona anche qui"),
        ("Kept in {} for the next times.", "Conservato in {} per le prossime volte."),
        ("`--native` makes a program for this computer only: leave out `--for`, or `--native`", "`--native` fa un programma solo per questo computer: togli `--for`, o `--native`"),
        (" (machine code)", " (codice macchina)"),
        ("code that holds this many values at once (make several functions of it)", "codice che tiene così tanti valori insieme (fanne più funzioni)"),
        ("a constructor used as a value", "un costruttore usato come valore"),
        ("a list used in this way", "una lista usata in questo modo"),
        ("`{}`, a function whose name changes", "`{}`, una funzione il cui nome cambia"),
        ("a function used as a value in this way", "una funzione usata come valore in questo modo"),
        ("`{}` used as a value", "`{}` usato come valore"),
        ("{at}: not supported in machine code yet: {what}", "{at}: non ancora possibile in codice macchina: {what}"),
        ("`{shown}` is a file of the program: choose another name with `-o`", "`{shown}` è un file del programma: scegli un altro nome con `-o`"),
        ("the program is too large", "il programma è troppo grande"),
        ("nothing was built: without `--native`, `rythme build` makes a program of it", "non è stato costruito nulla: senza `--native`, `rythme build` ne fa un programma"),
        ("two constructors named `{}`", "due costruttori chiamati `{}`"),
        ("`rythme build` makes one program at a time, from one file (not also `{a}`)", "`rythme build` fa un programma alla volta, da un file (non anche `{a}`)"),
        ("which file? Example: rythme build hello.ry", "quale file? Esempio: rythme build hello.ry"),
        ("✗ {shown}: {n} error(s), nothing was built", "✗ {shown}: {n} errore/i, non è stato costruito nulla"),
        ("`{out_shown}` is a folder: give the name of the program to write, like `-o {out_shown}/program`", "`{out_shown}` è una cartella: dai il nome del programma da scrivere, come `-o {out_shown}/programma`"),
        ("the program cannot be written over `{out_shown}`: choose another name with `-o`", "il programma non può sostituire `{out_shown}`: scegli un altro nome con `-o`"),
        ("cannot find the program rythme itself: {e}", "impossibile trovare il programma rythme stesso: {e}"),
        (r#"Built {out_shown} for {target}{kind}: {count} Rythme file(s), {size} MB.
It runs without Rythme: {start}
"#, r#"{out_shown} è costruito per {target}{kind}: {count} file Rythme, {size} MB.
Funziona senza Rythme: {start}
"#),
        ("warning: `codesign --force -s - {shown}` failed: {said}", "attenzione: `codesign --force -s - {shown}` non è riuscito: {said}"),
        ("On the Mac, if macOS refuses to start it, sign it again there: codesign --force -s - {shown}", "Sul Mac, se macOS rifiuta di avviarlo, firmalo di nuovo lì: codesign --force -s - {shown}"),
        ("the SHA-256 checksum of {asset} is wrong (expected {expected}, got {actual}); nothing was built", "la somma SHA-256 di {asset} è sbagliata (attesa {expected}, ottenuta {actual}); non è stato costruito nulla"),
        ("it does not contain {name}", "non contiene {name}"),
        ("the rythme {version} of {target} cannot run programs made by `rythme build` (it was made before them); nothing was built", "il rythme {version} di {target} non sa eseguire i programmi fatti da `rythme build` (è più vecchio di loro); non è stato costruito nulla"),
        ("a port goes from 0 to 65535, not {p}", "una porta va da 0 a 65535, non {p}"),
        ("`serve` needs a port, like 8080, or an address, like \"0.0.0.0:8080\", not {got}", "`serve` ha bisogno di una porta, come 8080, o di un indirizzo, come \"0.0.0.0:8080\", non {got}"),
        ("Serving on http://{at} (Ctrl-C to stop)", "Server su http://{at} (Ctrl-C per fermarlo)"),
        ("{address} is already used by another program: choose another port, or stop that program", "{address} è già usato da un altro programma: scegli un'altra porta, o ferma quel programma"),
        ("permission denied to listen on {address}: the ports below 1024 need special rights, choose one like 8080", "permesso negato per ascoltare su {address}: le porte sotto 1024 richiedono diritti speciali, scegline una come 8080"),
        ("cannot listen on {address}: {e}", "impossibile ascoltare su {address}: {e}"),
        ("the function given to `serve` must return a text or a record {{status headers body}}, but it returned {got}", "la funzione data a `serve` deve restituire un testo o un record {{status headers body}}, ma ha restituito {got}"),
        ("the status of a response is a whole number from 100 to 599, like 200 or 404, not {got}", "lo stato di una risposta è un numero intero da 100 a 599, come 200 o 404, non {got}"),
        ("a header of a response cannot hold a line break or a control character, and its name is a word without `:` or space", "un'intestazione di risposta non può contenere un a capo né un carattere di controllo, e il suo nome è una parola senza `:` né spazi"),
        ("the body of a response is a text, not {got}: `to_json(value)` or `text(value)` makes one", "il corpo di una risposta è un testo, non {got}: `to_json(valore)` o `text(valore)` ne crea uno"),
        ("a response has the fields `status`, `headers` and `body`, not `{other}`", "una risposta ha i campi `status`, `headers` e `body`, non `{other}`"),
        ("`move_cursor` counts rows and columns from 0 (the top left corner), so it needs numbers from 0 to 99999, not {row} and {column}", "`move_cursor` conta righe e colonne da 0 (l'angolo in alto a sinistra), quindi ha bisogno di numeri da 0 a 99999, non {row} e {column}"),
        ("the output of the program is not a terminal (but a file, another program or a test), so it has no size", "l'output del programma non è un terminale (ma un file, un altro programma o un test), quindi non ha dimensioni"),
        ("the terminal does not tell its size (the variables COLUMNS and LINES can give it)", "il terminale non indica le sue dimensioni (le variabili COLUMNS e LINES possono darle)"),
        ("`style` needs a style like :red, or a list of styles like [:bold :green], not {got}", "`style` ha bisogno di uno stile come :red, o di una lista di stili come [:bold :green], non {got}"),
        ("unknown style `:{name}`: the styles are {styles}", "stile sconosciuto `:{name}`: gli stili sono {styles}"),
        ("`{f}` reads the keys of a terminal, but this program does not run in one (its input or its output is a file, another program or a test): run it in a terminal, or read lines with `input`", "`{f}` legge i tasti di un terminale, ma questo programma non gira in un terminale (il suo input o il suo output è un file, un altro programma o un test): eseguilo in un terminale, o leggi righe con `input`"),
        ("`{f}` cannot read the keys one by one on this system: read lines with `input`", "`{f}` non può leggere i tasti uno alla volta su questo sistema: leggi righe con `input`"),
        ("`{f}` is not available in the browser: the playground has no terminal and no network. Run the program on your computer: rythme file.ry", "`{f}` non è disponibile nel browser: il playground non ha né terminale né rete. Esegui il programma sul tuo computer: rythme file.ry"),
        ("`{f}` is not available in `rythme.wasm`: a program in WebAssembly has files, but no network, no keys and no other programs. Run it with the Rythme of your computer: rythme file.ry", "`{f}` non è disponibile in `rythme.wasm`: un programma in WebAssembly ha dei file, ma né rete, né tasti, né altri programmi. Avvialo con il Rythme del tuo computer: rythme file.ry"),
        ("`{f}` is not available in the sandbox: a program run by a tool (`--sandbox`) has no keyboard and no network. Run it yourself: rythme file.ry", "`{f}` non è disponibile nella sandbox: un programma avviato da uno strumento (`--sandbox`) non ha né tastiera né rete. Eseguilo tu stesso: rythme file.ry"),
        ("the keyboard input was closed: no more keys to read", "l'input della tastiera è stato chiuso: non ci sono più tasti da leggere"),
        ("`read_key_timeout` waits a number of milliseconds from 0 to 86400000 (a day), not {ms}", "`read_key_timeout` attende un numero di millisecondi da 0 a 86400000 (un giorno), non {ms}"),
        ("cannot use the terminal: {e}", "impossibile usare il terminale: {e}"),
        ("cannot read the keyboard: {e}", "impossibile leggere la tastiera: {e}"),
        ("The terminal: screen, colors, keys", "Il terminale: schermo, colori, tasti"),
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
Not available in the playground. A whole one: the example server."#, r#"UN PICCOLO SERVER WEB

serve(port handler) risponde a ogni richiesta fatta a http://localhost:port
con ciò che la funzione handler dà per essa. Gira fino a Ctrl-C.

  fn answer(request) =
    match request.path
      "/" -> "Hello!"
      "/hello" -> "Hello, {unwrap_or(get(request.query "name") "you")}!"
      _ -> {status: 404 body: "Not found"}
    end
  serve(8080 answer)      # poi apri http://localhost:8080/hello?name=Ada

La richiesta: un record
  method    "GET", "POST"...
  path      "/hello" (decodificato: %20 è uno spazio)
  query     dict("name" => "Ada"), da ?name=Ada
  headers   dict("user-agent" => "..."), i nomi in minuscolo
  body      il testo inviato (POST, PUT), "" altrimenti

La risposta: un testo (stato 200), o un record i cui campi possono mancare
  {status: 404 headers: {"content-type": "text/css"} body: "..."}
  Senza content-type: HTML se il corpo inizia con <, JSON con { o [,
  testo altrimenti. to_json(valore) scrive JSON; parse_json legge un corpo.

serve dà Err(messaggio) quando non può ascoltare (la porta è già in uso).
serve(8080 answer) risponde solo a questo computer; serve("0.0.0.0:8080" answer)
risponde anche agli altri. Ogni richiesta viene scritta sull'output di errore.

Una richiesta alla volta. Una richiesta che non è HTTP valido riceve una
risposta 400 (o 408, 411, 413, 431, 505) e il server continua; un errore in
handler risponde 500 e ferma il programma con il suo messaggio. handler è una
funzione normale: provala senza alcun server.
  request = {method: "GET" path: "/" query: dict([]) headers: dict([]) body: ""}
  assert_eq(answer(request) "Hello!")
Non disponibile nel playground. Un server completo: l'esempio server."#),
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

A whole game to read: the example snake."#, r#"IL TERMINALE: COLORI, CURSORE, TASTI

Per menu, giochi e strumenti che usano tutto il terminale.

Colori e stili
  print(style("Game over" [:bold :red]))
  print(style("ok" :green) "all good")
  colori       :black :red :green :yellow :blue :magenta :cyan :white :gray
  sfondi       :on_red, :on_blue... (gli stessi colori)
  stili        :bold :dim :italic :underline :reverse

Lo schermo
  clear_screen()               # uno schermo vuoto, il cursore in alto a sinistra
  move_cursor(row column)      # contate da 0: move_cursor(0 0) è in alto a sinistra
  hide_cursor()  show_cursor() # la fine del programma lo mostra di nuovo
  terminal_size()              # Ok({columns: 80 rows: 24}), o Err(messaggio)
  draw_screen(lines)           # un'immagine intera in una volta, senza sfarfallio

I tasti, uno alla volta, senza Invio
  read_key()                   # Ok("a"), Ok(:up)...: attende un tasto
  read_key_timeout(100)        # Ok(Some(tasto)), o Ok(None) dopo 100 ms
  Un carattere è un testo: "a", "A", " ", "é". Gli altri tasti sono simboli:
  :up :down :left :right :enter :escape :backspace :tab :delete :insert
  :home :end :page_up :page_down :f1 ... :f12 :ctrl_a ... :ctrl_z
  I tasti premuti non si vedono. Ctrl-C ferma sempre il programma, e il
  terminale torna com'era, come alla fine del programma; `input` legge di
  nuovo righe intere.

Un gioco: una funzione che si chiama con lo stato seguente
  fn play(game) =
    match read_key_timeout(150)
      Ok(Some("q")) -> game.score
      Ok(key) -> play(step(game key))   # key: Some(t), o None in tempo
      Err(e) -> game.score
    end
  dove step fa avanzare tutto di un passo e disegna l'immagine con draw_screen.

Fuori da un terminale (un file, un altro programma, i test, il playground):
style dà il testo invariato, clear_screen e move_cursor non scrivono nulla,
draw_screen mostra le righe, terminal_size e read_key danno Err. NO_COLOR toglie i
colori; CLICOLOR_FORCE=1 li mantiene in un file.

Un gioco completo da leggere: l'esempio snake."#),
        ("Starts a small web server on a port of this computer (with 8080: http://localhost:8080) and answers each request with what `handler` gives. It receives a record `{method path query headers body}` (`query` and `headers` are dicts of texts, the names of headers in lower case) and returns a text, or a record `{status headers body}` (each field may be left out). Runs until Ctrl-C, one request at a time; gives `Err(message)` if the port cannot be used. An address like \"0.0.0.0:8080\" also answers other computers. Not available in the playground.", "Avvia un piccolo server web su una porta di questo computer (con 8080: http://localhost:8080) e risponde a ogni richiesta con ciò che dà `handler`. Riceve un record `{method path query headers body}` (`query` e `headers` sono dizionari di testi, i nomi delle intestazioni in minuscolo) e restituisce un testo, o un record `{status headers body}` (ogni campo può mancare). Gira fino a Ctrl-C, una richiesta alla volta; dà `Err(messaggio)` se la porta non può essere usata. Un indirizzo come \"0.0.0.0:8080\" risponde anche ad altri computer. Non disponibile nel playground."),
        ("Clears the screen of the terminal and puts the cursor in the top left corner. Does nothing when the output is not a terminal (a file, another program).", "Cancella lo schermo del terminale e mette il cursore nell'angolo in alto a sinistra. Non fa nulla quando l'output non è un terminale (un file, un altro programma)."),
        ("Puts the cursor of the terminal at a row and a column, counted from 0 from the top left corner: what is printed next starts there. Does nothing when the output is not a terminal.", "Mette il cursore del terminale a una riga e una colonna, contate da 0 dall'angolo in alto a sinistra: ciò che viene mostrato dopo comincia lì. Non fa nulla quando l'output non è un terminale."),
        ("Hides the cursor of the terminal, for a game or an animation. `show_cursor` shows it again, and so does the end of the program (Ctrl-C too).", "Nasconde il cursore del terminale, per un gioco o un'animazione. `show_cursor` lo mostra di nuovo, e così la fine del programma (anche Ctrl-C)."),
        ("Shows the cursor of the terminal again, after `hide_cursor`.", "Mostra di nuovo il cursore del terminale, dopo `hide_cursor`."),
        ("The text with a color or a style for the terminal: a style like `:red`, or a list like `[:bold :green]`. Colors: :black :red :green :yellow :blue :magenta :cyan :white :gray; backgrounds: :on_red, :on_blue... (the same colors); styles: :bold :dim :italic :underline :reverse. When the output is not a terminal, or `NO_COLOR` is set, gives the text unchanged.", "Il testo con un colore o uno stile per il terminale: uno stile come `:red`, o una lista come `[:bold :green]`. Colori: :black :red :green :yellow :blue :magenta :cyan :white :gray; sfondi: :on_red, :on_blue... (gli stessi colori); stili: :bold :dim :italic :underline :reverse. Quando l'output non è un terminale, o `NO_COLOR` è impostata, dà il testo invariato."),
        ("The size of the terminal, in characters: `Ok({columns rows})`, or `Err(message)` when the output is not a terminal.", "Le dimensioni del terminale, in caratteri: `Ok({columns rows})`, o `Err(messaggio)` quando l'output non è un terminale."),
        ("Waits for a key of the keyboard and gives it at once, without Enter and without showing it: `Ok(key)`. A key is a text for a character (\"a\", \"A\", \" \", \"é\") and a symbol for the others: :up :down :left :right :enter :escape :backspace :tab :delete :insert :home :end :page_up :page_down, :f1 to :f12, :ctrl_a to :ctrl_z. `Err(message)` when the program does not run in a terminal. Ctrl-C still stops the program.", "Attende un tasto della tastiera e lo dà subito, senza Invio e senza mostrarlo: `Ok(tasto)`. Un tasto è un testo per un carattere (\"a\", \"A\", \" \", \"é\") e un simbolo per gli altri: :up :down :left :right :enter :escape :backspace :tab :delete :insert :home :end :page_up :page_down, da :f1 a :f12, da :ctrl_a a :ctrl_z. `Err(messaggio)` quando il programma non gira in un terminale. Ctrl-C ferma sempre il programma."),
        ("Like `read_key`, but waits at most `ms` milliseconds: `Ok(Some(key))`, or `Ok(None)` when no key was pressed in time. For a game that goes on between the keys.", "Come `read_key`, ma attende al massimo `ms` millisecondi: `Ok(Some(tasto))`, o `Ok(None)` quando nessun tasto è stato premuto in tempo. Per un gioco che va avanti tra un tasto e l'altro."),
        ("Draws a whole screen at once, from the top left corner of the terminal: each element of the list on its line (shown as `print` shows it), the rest of each line and of the screen cleared. A game draws each of its frames this way, without flicker. When the output is not a terminal, prints the lines.", "Disegna uno schermo intero in una volta, dall'angolo in alto a sinistra del terminale: ogni elemento della lista sulla sua riga (mostrato come lo mostra `print`), il resto di ogni riga e dello schermo cancellato. Un gioco disegna così ognuna delle sue immagini, senza sfarfallio. Quando l'output non è un terminale, mostra le righe."),
        // crates/rythme-vm/src/window/, crates/rythme-vm/src/builtins/window.rs, crates/rythme-vm/src/help/window.rs: windows, drawings, games and applications
        ("`{f}`: {} is not a color", "`{f}`: {} non è un colore"),
        ("a color is a name (`:red`, `:light_blue`...), a text `\"#ff8800\"`, or a record `{{r: 255 g: 136 b: 0}}` (with `a` for the opacity, from 0 to 255)", "un colore è un nome (`:red`, `:light_blue`...), un testo `\"#ff8800\"`, o un record `{{r: 255 g: 136 b: 0}}` (con `a` per l'opacità, da 0 a 255)"),
        ("the names of colors: {}", "i nomi dei colori: {}"),
        ("`{f}` needs a list of points, each `[x y]` or `{{x y}}`: `[[0 0] [50 0] [25 40]]`", "`{f}` ha bisogno di una lista di punti, ognuno `[x y]` o `{{x y}}`: `[[0 0] [50 0] [25 40]]`"),
        ("`{f}` draws shapes, but got {}", "`{f}` disegna forme, ma ha ricevuto {}"),
        ("give a list of shapes made by `rect`, `circle`, `line`, `polygon` and `text_at`: `[rect(0 0 100 50 :blue) circle(50 25 10 :red)]`", "dai una lista di forme fatte con `rect`, `circle`, `line`, `polygon` e `text_at`: `[rect(0 0 100 50 :blue) circle(50 25 10 :red)]`"),
        ("`{f}`: the field `{k}` of a shape is a number, not {}", "`{f}`: il campo `{k}` di una forma è un numero, non {}"),
        ("`{f}`: this shape has no field `{k}`: {}", "`{f}`: questa forma non ha il campo `{k}`: {}"),
        ("`list_box`: the selected item is a position (-1 or `None` for none), or `Some(position)`", "`list_box`: l'elemento scelto è una posizione (-1 o `None` per nessuno), o `Some(posizione)`"),
        ("`{f}` shows widgets, but got {}", "`{f}` mostra widget, ma ha ricevuto {}"),
        ("give widgets made by `label`, `button`, `text_field`, `checkbox`, `list_box`, `row` and `column` (a list is a column)", "dai widget fatti con `label`, `button`, `text_field`, `checkbox`, `list_box`, `row` e `column` (una lista è una colonna)"),
        ("`{f}`: the {what} is a whole number of pixels from 1 to {MAX_SIDE}, not {}", "`{f}`: la dimensione `{what}` è un numero intero di pixel da 1 a {MAX_SIDE}, non {}"),
        ("`{f}` needs an image made by `render`, not {}", "`{f}` ha bisogno di un'immagine fatta con `render`, non {}"),
        ("`{f}` has no setting `{k}`: the settings are {}", "`{f}` non ha l'impostazione `{k}`: le impostazioni sono {}"),
        ("`{f}`: `fps` is a number of frames per second from 1 to 240, not {}", "`{f}`: `fps` è un numero di fotogrammi al secondo da 1 a 240, non {}"),
        ("`{f}`: `events` is a list of events, not {}", "`{f}`: `events` è una lista di eventi, non {}"),
        ("`{f}` is not available in the sandbox: a program run by a tool (`--sandbox`) cannot open a window. Give `events` to replay, or run it yourself: rythme file.ry", "`{f}` non è disponibile nella sandbox: un programma avviato da uno strumento (`--sandbox`) non può aprire una finestra. Dai `events` da riprodurre, o avvialo tu stesso: rythme file.ry"),
        ("`{f}` cannot replay the event {}", "`{f}` non può riprodurre l'evento {}"),
        ("the events of an app are `{{click: {{x: 10 y: 20}}}}`, `{{text: \"hello\"}}`, `{{key: :enter}}` and `{{move: {{x: 10 y: 20}}}}`", "gli eventi di un'app sono `{{click: {{x: 10 y: 20}}}}`, `{{text: \"ciao\"}}`, `{{key: :enter}}` e `{{move: {{x: 10 y: 20}}}}`"),
        ("Windows: drawings, games and applications", "Finestre: disegni, giochi e applicazioni"),
        (r#"windows (play, app): yes
"#, r#"finestre (play, app): sì
"#),
        (r#"windows (play, app): no, built without the feature `window`
"#, r#"finestre (play, app): no, compilato senza la funzionalità `window`
"#),
        (r#"
More topics
  window      windows: drawings, games and desktop applications (play, app)
  other_languages
              programs in Python, Go, Rust, Shell, JavaScript: run and ask
"#, r#"
Altri argomenti
  window      finestre: disegni, giochi e applicazioni desktop (play, app)
  other_languages
              programmi in Python, Go, Rust, Shell, JavaScript: run e ask
"#),
        ("a window is already open: show one window at a time", "c'è già una finestra aperta: mostra una finestra alla volta"),
        ("this build of Rythme has no windows (it was built without the feature `window`, or runs in a browser): draw without a window with `render` and `save_png`, or give `events` to replay", "questa versione di Rythme non ha finestre (è stata compilata senza la funzionalità `window`, o gira in un browser): disegna senza finestra con `render` e `save_png`, o dai `events` da riprodurre"),
        ("windows open only in the `rythme` program: run the file with `rythme file.ry`", "le finestre si aprono solo nel programma `rythme`: avvia il file con `rythme file.ry`"),
        ("the window could not be opened", "impossibile aprire la finestra"),
        ("the window could not be opened: {e} (is there a screen? on Linux, X11 or Wayland must be running)", "impossibile aprire la finestra: {e} (c'è uno schermo? su Linux, deve essere attivo X11 o Wayland)"),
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
examples/window/todo.ry (an application)."##, r##"FINESTRE: DISEGNI, GIOCHI E APPLICAZIONI

Un programma con una finestra si scrive come il resto di Rythme, con valori
e funzioni, nello stile di Elm: un primo stato, una funzione che dà lo stato
seguente per ogni evento, e una funzione che dà cosa mostrare. Niente cambia
sul posto: `play` e `app` tengono l'ultimo stato.

Un gioco o un'animazione: play(settings init step draw)
  fn step(game event) = match event
    {key: :escape} -> :quit                  # si ferma: play dà Ok(game)
    {key: :left} -> {..game x: game.x - 10}
    {tick keys} -> {..game y: game.y + 100 * tick}   # ogni fotogramma
    {click} -> {..game x: click.x}
    _ -> game
  end
  fn draw(game) = [rect(0 0 640 480 :navy) circle(game.x game.y 20 :yellow)]
  play({width: 640 height: 480 title: "Ball"} {x: 320 y: 0} step draw)

  Eventi: {tick: secondi keys: [tasti premuti]}, {key: "a"} o {key: :left},
  {key_up: tasto}, {click: {x y}}, {release: {x y}}, {move: {x y}}.
  Tasti: da "a" a "z", da "0" a "9", :left :right :up :down :space :enter
  :escape :backspace :tab :delete :shift :control :alt :f1 ... :f12.
  Impostazioni: width, height, title, fps (60), background, events.

Forme: record, cambiati con {..forma campo: valore}
  rect(x y width height color)      circle(x y radius color)
  line(x1 y1 x2 y2 color)           polygon([[x y] [x y] ...] color)
  text_at(x y text color size)      {..circle(50 50 9 :red) fill: false}
  Colori: :red, :light_blue, "#ff8800", {r: 255 g: 136 b: 0 a: 128}.
  Una lista può contenere liste di forme; le ultime sono disegnate sopra.

Un'applicazione desktop: app(settings init step view)
  type Msg = Edit(text) | Add | Toggle(position) | Choose(position)
  fn view(s) = [label("Shopping") row([text_field(s.draft Edit Add)
    button("Add" Add)]) checkbox("Urgent" s.urgent Toggle(0))
    list_box(s.items s.chosen Choose)]
  Un clic o un tasto manda il messaggio del suo widget a
  step(stato messaggio).
  text_field(value on_change on_enter): on_change(nuovo testo) a ogni tasto.
  Una lista di widget è una colonna; row([...]) li mette uno accanto all'altro.

Senza finestra: i test, il playground, immagini per un documento
  play({events: [:tick {key: :left} :tick]} init step draw)  # Ok(state)
  app({events: [{click: {x: 30 y: 60}} {text: "milk"} {key: :enter}]}
    init step view)
  image = render(200 100 draw(state))   # {width height pixels checksum}
  pixel(image 10 10)                    # Some("#e62937")
  save_png(image "frame.png")
  RYTHME_SCREENSHOT=frame.png rythme game.ry    # un fotogramma, senza finestra

Chiama la tua funzione `step`, non `update`: `update` è già una funzione di
Rythme, per i dizionari. Esempi: examples/window/pong.ry (un gioco) e
examples/window/todo.ry (un'applicazione)."##),
        ("Opens a window and runs a game or an animation. In the style of Elm, `init` is the first state; `update(state event)` gives the next state for each event; `draw(state)` gives the list of shapes to show. Events: `{tick: seconds keys: [...]}` at each frame (with the keys held down), `{key: \"a\"}` or `{key: :left}`, `{key_up: k}`, `{click: {x y}}`, `{release: {x y}}`, `{move: {x y}}`. Settings: `{width height title fps background}` (640 × 480, 60 frames per second if not given). Ends with `Ok(last state)` when the window is closed or `update` gives `:quit`, `Err(message)` if no window can be opened. With `events: [...]` in the settings (`:tick` for one frame), it runs them without a window: for tests.", "Apre una finestra ed esegue un gioco o un'animazione. Nello stile di Elm, `init` è il primo stato; `update(stato evento)` dà lo stato seguente per ogni evento; `draw(stato)` dà la lista delle forme da mostrare. Eventi: `{tick: secondi keys: [...]}` a ogni fotogramma (con i tasti premuti), `{key: \"a\"}` o `{key: :left}`, `{key_up: k}`, `{click: {x y}}`, `{release: {x y}}`, `{move: {x y}}`. Impostazioni: `{width height title fps background}` (640 × 480, 60 fotogrammi al secondo se non indicati). Finisce con `Ok(ultimo stato)` quando la finestra viene chiusa o `update` dà `:quit`, `Err(messaggio)` se non si può aprire nessuna finestra. Con `events: [...]` nelle impostazioni (`:tick` per un fotogramma), li esegue senza finestra: per i test."),
        ("Opens a desktop application. In the style of Elm, `init` is the first state; `view(state)` gives its widgets (`label`, `button`, `text_field`, `checkbox`, `list_box`, `row`, `column`; a list is a column); a click or a key gives the message of its widget, and `update(state message)` gives the next state. Settings: `{width height title background}` (480 × 360 if not given). Ends with `Ok(last state)` when the window is closed or `update` gives `:quit`, `Err(message)` if no window can be opened. With `events: [...]` in the settings (`{click: {x y}}`, `{text: \"...\"}`, `{key: :enter}`), it runs them without a window: for tests.", "Apre un'applicazione desktop. Nello stile di Elm, `init` è il primo stato; `view(stato)` dà i suoi widget (`label`, `button`, `text_field`, `checkbox`, `list_box`, `row`, `column`; una lista è una colonna); un clic o un tasto dà il messaggio del suo widget, e `update(stato messaggio)` dà lo stato seguente. Impostazioni: `{width height title background}` (480 × 360 se non indicati). Finisce con `Ok(ultimo stato)` quando la finestra viene chiusa o `update` dà `:quit`, `Err(messaggio)` se non si può aprire nessuna finestra. Con `events: [...]` nelle impostazioni (`{click: {x y}}`, `{text: \"...\"}`, `{key: :enter}`), li esegue senza finestra: per i test."),
        ("A rectangle to draw, its top-left corner at (x, y): a record `{shape: :rect x y width height color fill thickness}`. The color is a name (`:red`), a text `\"#ff8800\"` or a record `{r g b}` (black if not given). For its outline only: `{..rect(...) fill: false thickness: 2}`.", "Un rettangolo da disegnare, con l'angolo in alto a sinistra in (x, y): un record `{shape: :rect x y width height color fill thickness}`. Il colore è un nome (`:red`), un testo `\"#ff8800\"` o un record `{r g b}` (nero se non indicato). Solo il contorno: `{..rect(...) fill: false thickness: 2}`."),
        ("A disc to draw, centered at (x, y): `{shape: :circle x y radius color fill thickness}`. For a circle only: `{..circle(...) fill: false}`.", "Un disco da disegnare, centrato in (x, y): `{shape: :circle x y radius color fill thickness}`. Solo un cerchio: `{..circle(...) fill: false}`."),
        ("A line to draw, from (x1, y1) to (x2, y2): `{shape: :line x1 y1 x2 y2 color thickness}`; `{..line(...) thickness: 4}` makes it thicker.", "Una linea da disegnare, da (x1, y1) a (x2, y2): `{shape: :line x1 y1 x2 y2 color thickness}`; `{..line(...) thickness: 4}` la rende più spessa."),
        ("A polygon to draw, through a list of points `[x y]` (or `{x y}`), the last one joined to the first: `{shape: :polygon points color fill thickness}`.", "Un poligono da disegnare, che passa per una lista di punti `[x y]` (o `{x y}`), l'ultimo unito al primo: `{shape: :polygon points color fill thickness}`."),
        ("A text to draw, its top-left corner at (x, y), `size` pixels high (16 if not given; multiples of 8 are the sharpest), with the font built into Rythme: `{shape: :text x y text color size}`.", "Un testo da disegnare, con l'angolo in alto a sinistra in (x, y), alto `size` pixel (16 se non indicato; i multipli di 8 sono i più nitidi), con il carattere integrato in Rythme: `{shape: :text x y text color size}`."),
        ("Draws a picture without a window: shapes (a list of them), or widgets laid out as `app` shows them. Gives the image `{width height pixels checksum}`: `pixels` holds the color `0xRRGGBB` of each pixel, line after line, and `checksum` the SHA-256 of its pixels, to compare drawings in tests. `pixel` reads one; `save_png` writes it in a file.", "Disegna un'immagine senza finestra: forme (una lista), o widget disposti come li mostra `app`. Dà l'immagine `{width height pixels checksum}`: `pixels` contiene il colore `0xRRGGBB` di ogni pixel, riga dopo riga, e `checksum` lo SHA-256 dei suoi pixel, per confrontare disegni nei test. `pixel` ne legge uno; `save_png` la scrive in un file."),
        ("The color of the pixel (x, y) of an image made by `render`, as a text `\"#rrggbb\"`: `Some(color)`, or `None` outside of the image.", "Il colore del pixel (x, y) di un'immagine fatta con `render`, come testo `\"#rrggbb\"`: `Some(colore)`, o `None` fuori dall'immagine."),
        ("Writes an image made by `render` in a PNG file: `Ok(())`, or `Err(message)`. To show a drawing in a document, or a frame of a game: `RYTHME_SCREENSHOT=frame.png rythme game.ry` writes the first frame of `play` or `app` without a window.", "Scrive un'immagine fatta con `render` in un file PNG: `Ok(())`, o `Err(messaggio)`. Per mostrare un disegno in un documento, o un fotogramma di un gioco: `RYTHME_SCREENSHOT=fotogramma.png rythme gioco.ry` scrive il primo fotogramma di `play` o di `app` senza finestra."),
        ("A text shown by `app`: `{widget: :label text}`.", "Un testo mostrato da `app`: `{widget: :label text}`."),
        ("A button of `app`: a click on it sends `message` to `update`.", "Un pulsante di `app`: un clic su di esso manda `message` a `update`."),
        ("A text field of `app`, showing `value`. Each change sends the message `on_change(new text)` (a function, often a constructor), and the Enter key sends `on_enter` if given. `{..text_field(...) width: 300 placeholder: \"Name\"}` changes its width and its hint.", "Un campo di testo di `app`, che mostra `value`. Ogni modifica manda il messaggio `on_change(nuovo testo)` (una funzione, spesso un costruttore), e il tasto Invio manda `on_enter` se indicato. `{..text_field(...) width: 300 placeholder: \"Nome\"}` cambia la sua larghezza e il suo suggerimento."),
        ("A checkbox of `app`, checked or not as `checked` says: a click on it sends `message`, and `update` decides what changes.", "Una casella di spunta di `app`, spuntata o no secondo `checked`: un clic su di essa manda `message`, e `update` decide cosa cambia."),
        ("A list of `app` whose items can be chosen. `selected` is the position of the chosen one (-1 or `None` for none), and a click on an item sends the message `on_select(position)`.", "Una lista di `app` i cui elementi si possono scegliere. `selected` è la posizione di quello scelto (-1 o `None` per nessuno), e un clic su un elemento manda il messaggio `on_select(posizione)`."),
        ("Widgets of `app` side by side, from left to right.", "Widget di `app` uno accanto all'altro, da sinistra a destra."),
        ("Widgets of `app` one under the other (a list of widgets is a column too).", "Widget di `app` uno sotto l'altro (anche una lista di widget è una colonna)."),
        // rythme help: the short overview, the essentials
        (
            r##"Rythme {v} — help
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
"##,
            r##"Rythme {v} — aiuto
Un linguaggio di programmazione semplice, dove ogni errore si spiega da sé.

Per iniziare
  rythme file.ry            esegue un programma
  rythme                    modalità interattiva (prova il codice riga per riga)
  rythme learn              visita guidata del linguaggio, passo per passo
  rythme new NOME           crea un progetto (rythme.toml, src/, tests/)
  rythme test file.ry       esegue i test di un file (o di una cartella)
  rythme help ARGOMENTO     aiuto su un argomento o una funzione, come rythme help map

Argomenti per iniziare
  start       il linguaggio in un minuto
  essentials  le nozioni e le funzioni che servono alla maggior parte dei programmi
  lists       le liste e le loro funzioni
  text        i testi
  errors      Option, Result e ?

Tutti i comandi, gli argomenti e gli strumenti: rythme help --all
"##,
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
            r#"L'ESSENZIALE: CIÒ CHE SERVE ALLA MAGGIOR PARTE DEI PROGRAMMI

Poche nozioni e una trentina di funzioni bastano alla maggior parte dei
programmi. Tutte le altre funzioni: rythme help builtins. Una in dettaglio:
rythme help map.

Nozioni
  name = "Ada"                   # un nome per un valore
  score = score + 1   score += 1 # il nome riceve un nuovo valore
  "Hello {name}!"                # un testo; {...} inserisce un valore
  [1 2 3]   1..5                 # liste; 1..5 è [1 2 3 4 5]
  [1 -2]   [x - 1]               # uno spazio separa i valori: due numeri, una sottrazione
  {name: "Ada" age: 36}          # un record; person.age legge un campo
  fn double(x) = x * 2           # una funzione; il suo ultimo valore è il risultato
  [1 2 3] |> map(double)         # |> passa un valore: map([1 2 3] double)
  if n > 0 then print("+")       # else è facoltativo; su più righe, end lo chiude
  while n > 0 do n -= 1          # ripete finché la condizione è vera
  Some(1) None   Ok(1) Err("?")  # niente null, niente eccezioni (rythme help errors)
  test "double" = assert_eq(double(2) 4)   # un test, eseguito da rythme test

Mostrare e leggere
  print("Total:" 42)             # mostra Total: 42
  input("Nome? ")                # la riga che l'utente scrive: sempre un testo
  age = int(input("Età? "))      # un numero: `int` lo legge nel testo
  read_file("notes.txt")         # Ok(il suo testo), o Err(perché)

Numeri
  text(42)                       # "42"
  int("42")   int("45.50")       # 42   45: un numero intero, i decimali vanno persi
  float("45.50")                 # 45.5: un numero decimale (un punto, mai una virgola)
  parse_int("42")                # Ok(42), o Err(perché) se non è un numero
  round(2.567 2)                 # 2.57
  text(2.5 2)                    # "2.50": un testo con 2 decimali, per un prezzo

Testi
  len("hello")                   # 5
  upper("hi")   lower("HI")      # "HI"   "hi"
  trim("  hi  ")                 # "hi"
  split("a,b,c" ",")             # ["a" "b" "c"]
  join(["a" "b"] "-")            # "a-b"
  contains("hello" "ell")        # true
  replace("a-b" "-" "+")         # "a+b"

Liste
  map([1 2 3] double)            # [2 4 6]
  filter(1..6 is_even)           # [2 4 6]
  fold([1 2 3] 0 fn(acc x) = acc + x)   # 6
  sum([1 2 3])                   # 6
  each([1 2] print)              # mostra 1, poi 2
  for x in [1 2] do print(x)     # lo stesso, con un ciclo (una riga: senza end)
  sort([3 1 2])   reverse([1 2]) # [1 2 3]   [2 1]
  first([1 2])   get([1 2] 1)    # Some(1)   Some(2), o None se manca
  count([1 2 3] is_odd)          # 2
  find([1 2 3] is_even)          # Some(2)
  unwrap_or(first([]) 0)         # 0: il valore dentro, o questo
  assert_eq(double(2) 4)         # in un test: fallisce se sono diversi"#,
        ),
        (
            r##"Essentials (with an example each: rythme help essentials)"##,
            r##"L'essenziale (con un esempio per ciascuna: rythme help essentials)"##,
        ),
        // Rythme 2.0: one name for each function
        (
            r#"`{name}` was removed in Rythme 2.0: use `{new}`"#,
            r#"`{name}` è stato rimosso in Rythme 2.0: usa `{new}`"#,
        ),
        (
            r#"`exit()` stops the program"#,
            r#"`exit()` ferma il programma"#,
        ),
        (
            r#"`print` writes a whole line: build the text first, with `"{{a}}{{b}}"` or `join([a b] "")`"#,
            r#"`print` scrive una riga intera: costruisci prima il testo, con `"{{a}}{{b}}"` o `join([a b] "")`"#,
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
lingue dei messaggi: {codes} (ora: {now})
funzioni predefinite: {functions}
codici: {errors} errori ({e_range}), {warnings} avvisi ({w_range})
output JSON (--format json): versione {json}
programma: {exe}
"#,
        ),
        // Rythme 2.0: one way for each thing
        (
            r#"in Rythme, write `{new}`"#,
            r#"in Rythme, scrivi `{new}`"#,
        ),
        // crates/rythme-vm/src/check/annot.rs
        ("a number is an `Int` (whole) or a `Float` (with decimals); for both, write no type", "un numero è un `Int` (intero) o un `Float` (con i decimali); per entrambi, non scrivere il tipo"),
        // break, continue, default values, parts of values
        ("{} cannot be a key of a dict", "{} non può essere una chiave di un dizionario"),
        ("this file uses `{s}` as a name: give that name another one, then `{s}` alone on its line is about the loop", "questo file usa `{s}` come nome: cambia quel nome, poi `{s}` da solo sulla sua riga riguarderà il ciclo"),
        ("write `{s}` on its own line, or after `then`: `if x > 3 then {s}`", "scrivi `{s}` su una riga sua, o dopo `then`: `if x > 3 then {s}`"),
        ("`{s}` can only be used in a loop", "`{s}` si può usare solo in un ciclo"),
        ("no loop around it", "nessun ciclo intorno"),
        ("a function given to `each` or `map` cannot stop it: use a loop, which `break` leaves:\n  for x in xs do\n    if x > 3 then break\n    print(x)\n  end", "una funzione data a `each` o a `map` non può fermarlo: usa un ciclo, da cui `break` esce:\n  for x in xs do\n    if x > 3 then break\n    print(x)\n  end"),
        ("in a function given to `each` or `map`, `return` goes on to the next element; or use a loop:\n  for x in xs do\n    if x > 3 then continue\n    print(x)\n  end", "in una funzione data a `each` o a `map`, `return` passa all'elemento successivo; oppure usa un ciclo:\n  for x in xs do\n    if x > 3 then continue\n    print(x)\n  end"),
        ("to leave the function, use `return`", "per uscire dalla funzione, usa `return`"),
        ("write it in the body of a `for` or of a `while`; elsewhere, put what may not run in an `if`", "scrivilo nel corpo di un `for` o di un `while`; altrove, metti in un `if` quello che può non essere eseguito"),
        ("a part of a text cannot get a new value", "una parte di un testo non può ricevere un nuovo valore"),
        ("another user made it", "l'ha creata un altro utente"),
        ("`{f}`: a HEAD request has no body: remove the option `body`, or use another method", "`{f}`: una richiesta HEAD non ha corpo: togli l'opzione `body`, o usa un altro metodo"),
        ("{how}: {said}", "{how}: {said}"),
        ("`{name}` was not finished in time, but could not be stopped: it goes on (it became a program of another user)", "`{name}` non era finito in tempo, ma non è stato possibile fermarlo: continua (è diventato un programma di un altro utente)"),
        ("`cd` is a command of the shell, not a program: to start a program in another folder, give the option `folder`: run(\"ls\" {{folder: \"/tmp\"}})", "`cd` è un comando della shell, non un programma: per avviare un programma in un'altra cartella, dai l'opzione `folder`: run(\"ls\" {{folder: \"/tmp\"}})"),
        ("file not found: `{name}` in the folder {folder}: give its full path, or its folder with the option `folder`", "file non trovato: `{name}` nella cartella {folder}: dai il suo percorso completo, o la sua cartella con l'opzione `folder`"),
        (" (signal {n})", " (segnale {n})"),
        ("`{name}` changes while it is compiled: run it again", "`{name}` cambia mentre viene compilato: avvialo di nuovo"),
        ("to write a text, use `write_file(path text)`", "per scrivere un testo, usa `write_file(percorso testo)`"),
        ("the new value of `{s}` is lost at the next turn of the loop", "il nuovo valore di `{s}` si perde al giro successivo del ciclo"),
        ("`{s}` is a name of its own; to change `{xs}` itself, write:\n  {code}", "`{s}` è un nome a parte; per cambiare `{xs}`, scrivi:\n  {code}"),
        ("`{s}` is a name of its own: what the loop goes through stays as it is. Change it by its index, like `xs[i]{part}`, or build a new list with `map`", "`{s}` è un nome a parte: ciò che il ciclo scorre resta com'è. Cambialo con il suo indice, come `xs[i]{part}`, o costruisci una nuova lista con `map`"),
        ("a function cannot change `{target}`, a name of its own: change the list, in a loop:\n  {code}", "una funzione non può cambiare `{target}`, un nome tutto suo: cambia la lista, in un ciclo:\n  {code}"),
        ("a pattern gives new names, it changes no part of a value: change each part on its own line, like `xs[0] = 9`", "un pattern dà nuovi nomi, non cambia una parte di un valore: cambia ogni parte su una riga a sé, come `xs[0] = 9`"),
        ("for keys that are not texts, use a dict: start with `dict()`, not `{{}}` (an empty record)", "per chiavi che non sono testi, usa un dizionario: parti da `dict()`, non da `{{}}` (un record vuoto)"),
        ("a part of a value of type `{ty}` cannot get a new value", "una parte di un valore di tipo `{ty}` non può ricevere un nuovo valore"),
        ("a part of {shown} cannot get a new value", "una parte di {shown} non può ricevere un nuovo valore"),
        ("no function changes a list: take the last element, then keep the rest:\n  {x} = {list}[-1]\n  {list} = remove_at({list} -1)", "nessuna funzione cambia una lista: prendi l'ultimo elemento, poi tieni il resto:\n  {x} = {list}[-1]\n  {list} = remove_at({list} -1)"),
        ("no function changes a list: take the first element, then keep the rest:\n  {x} = {list}[0]\n  {list} = drop({list} 1)", "nessuna funzione cambia una lista: prendi il primo elemento, poi tieni il resto:\n  {x} = {list}[0]\n  {list} = drop({list} 1)"),
        ("{min} or {max} arguments", "{min} o {max} argomenti"),
        ("`{s}` is written alone: it gives no value", "`{s}` si scrive da solo: non dà nessun valore"),
        ("`{name}` has several definitions: none of them can give a parameter a default value", "`{name}` ha più definizioni: nessuna può dare un valore predefinito a un parametro"),
        ("a default value", "un valore predefinito"),
        ("another definition of `{name}`", "un'altra definizione di `{name}`"),
        ("keep one definition, and choose the case in it with `match`; or give the other definitions another name", "tieni una sola definizione e scegli il caso al suo interno con `match`; oppure dai un altro nome alle altre definizioni"),
        ("a name of another file", "un nome di un altro file"),
        ("only a part of a name can get a new value", "solo una parte di un nome può ricevere un nuovo valore"),
        ("a part of a name gets a value alone, on its own line: `p.x = 3`", "una parte di un nome riceve un valore da sola, su una riga sua: `p.x = 3`"),
        ("a parameter without a default value cannot follow one that has a default value", "un parametro senza valore predefinito non può seguirne uno che ce l'ha"),
        ("every call must give this one", "ogni chiamata deve dare questo"),
        ("write the parameters that every call gives first: `fn greet(name greeting = \"Hello\") = ...`", "scrivi prima i parametri che ogni chiamata dà: `fn greet(name greeting = \"Ciao\") = ...`"),
        ("only a name can have a default value", "solo un nome può avere un valore predefinito"),
        ("give the parameter a name, then take it apart in the function:\n  fn first(xs = [1 2])\n    [x ..] = xs\n    x\n  end", "dai un nome al parametro, poi scomponilo nella funzione:\n  fn first(xs = [1 2])\n    [x ..] = xs\n    x\n  end"),
        ("nothing can follow `{s}`", "niente può seguire `{s}`"),
        ("write the condition first: `if {test} then {s}`", "scrivi prima la condizione: `if {test} then {s}`"),
        ("write the condition first: `if x > 3 then {s}`", "scrivi prima la condizione: `if x > 3 then {s}`"),
        ("to keep a value, give it to a name first, then write `{s}` alone on its line; to give the result of a function, use `return value`", "per tenere un valore, dallo prima a un nome, poi scrivi `{s}` da solo sulla sua riga; per dare il risultato di una funzione, usa `return valore`"),
        ("`+=` changes a name or a part of one: `total += 1`, `scores[0] += 1`, `person.age += 1`", "`+=` cambia un nome o una sua parte: `total += 1`, `scores[0] += 1`, `person.age += 1`"),
        ("a call or a value written in the code is not changed: give it a name first, then change this name:\n  x = {code}\n  x{part} {op}= ...", "una chiamata o un valore scritto nel codice non si cambia: dagli prima un nome, poi cambia questo nome:\n  x = {code}\n  x{part} {op}= ..."),
        ("no function changes a list: take an element, then keep the rest:\n  x = xs[0], then xs = drop(xs 1)            for the first\n  x = xs[-1], then xs = remove_at(xs -1)     for the last", "nessuna funzione cambia una lista: prendi un elemento, poi tieni il resto:\n  x = xs[0], poi xs = drop(xs 1)            per il primo\n  x = xs[-1], poi xs = remove_at(xs -1)     per l'ultimo"),
        ("to give a new value, write `=`: `x = 3` for a name, `p.age = 37` or `xs[0] = 9` for a part of its value", "per dare un nuovo valore, scrivi `=`: `x = 3` per un nome, `p.age = 37` o `xs[0] = 9` per una parte del suo valore"),
        ("to add an element at the end of a list, use `{xs} += [x]`", "per aggiungere un elemento alla fine di una lista, usa `{xs} += [x]`"),
        ("a text is changed as a whole, for example `s = replace(s \"old\" \"new\")`", "un testo si cambia per intero, per esempio `s = replace(s \"vecchio\" \"nuovo\")`"),
        ("the parts that can get a new value are the elements of a list, the fields of a record and the keys of a dict", "le parti che possono ricevere un nuovo valore sono gli elementi di una lista, i campi di un record e le chiavi di un dizionario"),
        ("a dict has no fields", "un dizionario non ha campi"),
        ("write its key in brackets: `{d}[\"{name}\"]`", "scrivi la sua chiave tra parentesi quadre: `{d}[\"{name}\"]`"),
        ("Leaves the nearest loop at once: the program goes on after its `end`. Written alone, on its line or after `then`: `if x > 3 then break`. It gives no value. Outside of a loop, `break` is a name like any other.", "Esce subito dal ciclo più vicino: il programma continua dopo il suo `end`. Si scrive da solo, sulla sua riga o dopo `then`: `if x > 3 then break`. Non dà nessun valore. Fuori da un ciclo, `break` è un nome come un altro."),
        ("Goes on at once with the next turn of the nearest loop: the rest of the body does not run this time. Written alone, on its line or after `then`: `if x < 0 then continue`. It gives no value. Outside of a loop, `continue` is a name like any other.", "Passa subito al giro successivo del ciclo più vicino: il resto del corpo questa volta non viene eseguito. Si scrive da solo, sulla sua riga o dopo `then`: `if x < 0 then continue`. Non dà nessun valore. Fuori da un ciclo, `continue` è un nome come un altro."),
        // Rythme 4.1: other programs, files, watching
        ("The command:", "Il comando:"),
        ("the folder {to} already exists: give the name of a new folder", "la cartella {to} esiste già: dai il nome di una cartella nuova"),
        ("{to} is a folder: write {inside}", "{to} è una cartella: scrivi {inside}"),
        ("{to} already exists, and it is a file, not a folder", "{to} esiste già, ed è un file, non una cartella"),
        ("{to} is inside the folder {from}: a folder cannot go into itself", "{to} è dentro la cartella {from}: una cartella non può andare dentro se stessa"),
        ("{shown} is neither a file nor a folder", "{shown} non è né un file né una cartella"),
        ("{from} and {to} are the same file: nothing was moved", "{from} e {to} sono lo stesso file: niente è stato spostato"),
        ("{from} was copied to {to}, but the old one could not be deleted", "{from} è stato copiato in {to}, ma il vecchio non si è potuto eliminare"),
        ("{folder} is a file, not a folder", "{folder} è un file, non una cartella"),
        ("`write_bytes` needs a list of bytes, whole numbers from 0 to 255, but it holds {}", "`write_bytes` ha bisogno di una lista di byte, numeri interi da 0 a 255, ma contiene {}"),
        ("`{f}` needs a method, like \"PUT\", \"PATCH\" or \"DELETE\", not \"{method}\"", "`{f}` ha bisogno di un metodo, come \"PUT\", \"PATCH\" o \"DELETE\", non \"{method}\""),
        ("`{f}`: the option `body` is a text, not {got}", "`{f}`: l'opzione `body` è un testo, non {got}"),
        ("to send a value as JSON: `body: to_json(value)`", "per inviare un valore in JSON: `body: to_json(valore)`"),
        ("`{name}` answered nothing: it must print one value in JSON", "`{name}` non ha risposto niente: deve mostrare un valore in JSON"),
        (
            r#"`{name}` did not answer in JSON: {why}
it printed: {got}"#,
            r#"`{name}` non ha risposto in JSON: {why}
ha mostrato: {got}"#,
        ),
        ("`{f}` is not available in the browser: a program here cannot start another one. Run it on your computer: rythme file.ry", "`{f}` non è disponibile nel browser: qui un programma non può avviarne un altro. Eseguilo sul tuo computer: rythme file.ry"),
        ("`{f}` is not available in the sandbox: a program run by a tool (`--sandbox`) cannot start another one. Run it yourself: rythme file.ry", "`{f}` non è disponibile nella sandbox: un programma eseguito da uno strumento (`--sandbox`) non può avviarne un altro. Eseguilo tu: rythme file.ry"),
        ("a quote is never closed in the command: {s}", "una virgoletta non viene mai chiusa nel comando: {s}"),
        ("`{f}`: the command is a list of texts, but it holds {}", "`{f}`: il comando è una lista di testi, ma contiene {}"),
        ("the program, then each of its arguments: [\"git\" \"log\" \"-3\"]", "il programma, poi ciascuno dei suoi argomenti: [\"git\" \"log\" \"-3\"]"),
        ("`{f}` needs a command, a text or a list of texts, not {got}", "`{f}` ha bisogno di un comando, un testo o una lista di testi, non {got}"),
        ("for example: `{f}(\"git log -3\")` or `{f}([\"git\" \"log\" \"-3\"])`", "per esempio: `{f}(\"git log -3\")` o `{f}([\"git\" \"log\" \"-3\"])`"),
        ("the command is empty: it starts with the name of a program", "il comando è vuoto: comincia con il nome di un programma"),
        ("a command cannot hold the character number 0", "un comando non può contenere il carattere numero 0"),
        ("no shell reads the command, so `{word}` is plain text here; to use one, write: {write}", "nessuna shell legge il comando, quindi `{word}` qui è semplice testo; per usarne una, scrivi: {write}"),
        ("`{f}`: the option `{name}` is {wanted}, not {got}", "`{f}`: l'opzione `{name}` è {wanted}, non {got}"),
        ("a number of seconds", "un numero di secondi"),
        ("`{f}`: the option `seconds` is a number above 0, not {n}", "`{f}`: l'opzione `seconds` è un numero sopra 0, non {n}"),
        ("a record or a dict of texts", "un record o un dizionario di testi"),
        ("`{f}`: `{k}` cannot be the name of an environment variable", "`{f}`: `{k}` non può essere il nome di una variabile d'ambiente"),
        ("`{f}` has no option `{name}`", "`{f}` non ha l'opzione `{name}`"),
        ("its options are: {list}", "le opzioni sono: {list}"),
        ("`{name}` stopped with the code {code}", "`{name}` è terminato con il codice {code}"),
        ("`{name}` was stopped by the system{}", "`{name}` è stato fermato dal sistema{}"),
        ("what `{name}` wrote is not a text (UTF-8): make it write a file, then read it with `read_bytes`", "ciò che ha scritto `{name}` non è un testo (UTF-8): fagli scrivere un file, poi leggilo con `read_bytes`"),
        ("`{name}` was stopped: it wrote more than {mb} MB", "`{name}` è stato fermato: ha scritto più di {mb} MB"),
        ("`{name}` needs {lang}, which is not installed on this computer (program not found: `{program}`)", "`{name}` ha bisogno di {lang}, che non è installato su questo computer (programma non trovato: `{program}`)"),
        ("cannot start `{name}`: to run a program of this folder, write `./{name}`", "impossibile avviare `{name}`: per avviare un programma di questa cartella, scrivi `./{name}`"),
        ("program not found: `{name}` (is it installed on this computer?)", "programma non trovato: `{name}` (è installato su questo computer?)"),
        ("permission denied: `{name}` is not a program that can be started", "permesso negato: `{name}` non è un programma che si può avviare"),
        ("cannot start `{name}`: {e}", "impossibile avviare `{name}`: {e}"),
        ("`{name}` was stopped: it was not finished after {seconds} seconds", "`{name}` è stato fermato: non aveva finito dopo {seconds} secondi"),
        ("no folder to keep the compiled `{name}`: the variable HOME is not set", "nessuna cartella dove tenere `{name}` compilato: la variabile HOME non è definita"),
        ("cannot write the compiled `{name}` in `{shown}`: {e}", "impossibile scrivere `{name}` compilato in `{shown}`: {e}"),
        ("`{name}` does not compile: {said}", "`{name}` non si compila: {said}"),
        ("`{name}` was stopped: the time was over before the end of its compilation", "`{name}` è stato fermato: il tempo è finito prima della fine della compilazione"),
        ("`{word}` is plain text in a command", "`{word}` è semplice testo in un comando"),
        ("to ask something to the user, write `input(\"Your name? \")`; `ask` asks another program", "per chiedere qualcosa all'utente, scrivi `input(\"Il tuo nome? \")`; `ask` chiede a un altro programma"),
        ("`--watch` cannot be used with `--format json`: the program runs again and again", "`--watch` non si usa con `--format json`: il programma viene eseguito ancora e ancora"),
        ("`--watch` needs a file: the standard input cannot change", "`--watch` ha bisogno di un file: l'input standard non può cambiare"),
        ("cannot start the program: {e}", "impossibile avviare il programma: {e}"),
        (
            r#"
Watching {n} file(s): the program runs again when one changes (Ctrl+C to stop)."#,
            r#"
Osservo {n} file: il programma riparte quando uno cambia (Ctrl+C per fermare)."#,
        ),
        (
            r#"
── {names} changed: running again ──
"#,
            r#"
── {names} è cambiato: nuova esecuzione ──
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
            r#"CON ALTRI LINGUAGGI

Rythme avvia programmi scritti in qualsiasi linguaggio, e loro avviano quelli
di Rythme.

run(comando opzioni) avvia un programma e aspetta: Ok(ciò che ha scritto) o
Err(messaggio). Un file .py .go .rs .sh .js .rb o .ry viene avviato con il suo
linguaggio, che deve essere installato (un file Rust viene compilato una volta,
poi conservato).
  run("git log -3")                    # un testo, tagliato agli spazi
  run(["python3" "plot.py" "my data.csv"])   # o una lista: ogni argomento così com'è
  run("plot.py" {seconds: 10})         # fermato dopo 10 secondi
  run("make" {folder: "site" env: {MODE: "test"} live: true})
  run(["sh" "-c" "ls | wc -l"])        # | > * $X vogliono una shell: nominala

ask(comando valore opzioni) invia un valore in JSON al programma, sul suo input
standard, e legge il valore che mostra in JSON: Ok(valore) o Err(perché).
  ask("mean.py" [2 4 6])               # Ok(4.0)

L'altro lato: lo stesso piccolo programma, in cinque linguaggi.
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

Il programma mostra solo la sua risposta sull'output standard; i suoi messaggi
vanno sull'output degli errori, che tu vedi. Un codice diverso da 0 dà un Err.

Da un altro linguaggio, un programma Rythme è un comando come gli altri:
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

Per scambiare invece dei file: read_file, csv_parse, read_bytes (rythme help
system). Nel playground e nella sandbox, run e ask danno un Err."#,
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
            r#"W014 — Un comando scritto per una shell

`run` e `ask` avviano un programma da soli, senza shell: `|`, `>`, `&&` o
`$HOME` sono allora semplice testo, dato al programma così com'è. Un testo che
viene da altrove non può quindi mai avviare niente da solo.

Errato:  run("ls | wc -l")              # W014: `ls` cerca un file di nome `|`
Giusto:  run(["sh" "-c" "ls | wc -l"])  # una shell legge il comando
O fallo in Rythme:
         len(unwrap(list_folder(".")))
         unwrap(write_file("list.txt" unwrap(run("ls"))))

Per dare apposta un carattere simile al programma, mettilo tra virgolette, o
scrivi il comando come lista: run("grep '|' a.txt"), run(["grep" "|" "a.txt"])."#,
        ),
        ("Copies a file, or a folder with all that it holds: `Ok(())` or `Err(message)`. Onto a file that already exists, it replaces its content, as `write_file` does; a folder is only copied to a new place.", "Copia un file, o una cartella con tutto ciò che contiene: `Ok(())` o `Err(messaggio)`. Su un file che esiste già, ne sostituisce il contenuto, come `write_file`; una cartella si copia solo in un posto nuovo."),
        ("Moves a file or a folder, or gives it another name, also from one disk to another: `Ok(())` or `Err(message)`. A file that already exists there is replaced, as with `write_file`; a folder only goes to a new place. When it fails, the file is still where it was.", "Sposta un file o una cartella, o gli dà un altro nome, anche da un disco a un altro: `Ok(())` o `Err(messaggio)`. Un file che lì esiste già viene sostituito, come con `write_file`; una cartella va solo in un posto nuovo. Quando fallisce, il file è ancora dov'era."),
        ("The paths of the files of a folder, and of all the folders inside it, whose name fits the pattern, in alphabetical order: `Ok(list of texts)` or `Err(message)`. In the pattern, `*` stands for any characters and `?` for one. A pattern with `/` is about the whole path inside the folder, where `**` stands for any folders: `\"src/**/*.ry\"`. Links to folders are not followed.", "I percorsi dei file di una cartella, e di tutte le cartelle al suo interno, il cui nome corrisponde al modello, in ordine alfabetico: `Ok(lista di testi)` o `Err(messaggio)`. Nel modello, `*` sta per qualsiasi serie di caratteri e `?` per uno solo. Un modello con `/` riguarda l'intero percorso dentro la cartella, dove `**` sta per qualsiasi serie di cartelle: `\"src/**/*.ry\"`. I collegamenti a cartelle non vengono seguiti."),
        ("Reads any file, even one that is not a text (an image, a sound...), as its bytes: `Ok(list of whole numbers from 0 to 255)`, or `Err(message)`.", "Legge qualsiasi file, anche uno che non è un testo (un'immagine, un suono...), come i suoi byte: `Ok(lista di numeri interi da 0 a 255)`, o `Err(messaggio)`."),
        ("Writes a list of bytes (whole numbers from 0 to 255) in a file, replacing its content: `Ok(())` or `Err(message)`. `bytes(text)` gives the bytes of a text.", "Scrive una lista di byte (numeri interi da 0 a 255) in un file, sostituendone il contenuto: `Ok(())` o `Err(messaggio)`. `bytes(testo)` dà i byte di un testo."),
        ("The folder where the program was started, where relative paths begin: `Ok(path)` or `Err(message)`.", "La cartella dove il programma è stato avviato, dove cominciano i percorsi relativi: `Ok(percorso)` o `Err(messaggio)`."),
        ("Creates a new empty folder for temporary files, that only you can open: `Ok(path)` or `Err(message)`. It is in the temporary folder of the system, which empties it some day.", "Crea una cartella nuova e vuota per i file temporanei, che solo tu puoi aprire: `Ok(percorso)` o `Err(messaggio)`. È nella cartella temporanea del sistema, che un giorno la svuota."),
        ("Starts another program and waits for its end: `Ok(what it wrote)`, without the last line break, or `Err(message)` when it cannot start or fails (a code other than 0). The command is a text, cut at its spaces, or a list: the program, then each argument as it is. No shell reads it: `|`, `>` or `*` are plain text. A script in Python, Go, Rust, Shell, JavaScript, Ruby or Rythme is started by the name of its file. The options are a record: `input` (a text to read), `folder`, `env` (variables to add), `seconds` (stops it after this time) and `live: true` (it writes straight on the screen, and the result is `Ok(\"\")`). See `rythme help other_languages`.", "Avvia un altro programma e ne aspetta la fine: `Ok(ciò che ha scritto)`, senza l'ultimo a capo, o `Err(messaggio)` quando non può partire o fallisce (un codice diverso da 0). Il comando è un testo, tagliato agli spazi, o una lista: il programma, poi ogni argomento così com'è. Nessuna shell lo legge: `|`, `>` o `*` sono semplice testo. Uno script in Python, Go, Rust, Shell, JavaScript, Ruby o Rythme si avvia con il nome del suo file. Le opzioni sono un record: `input` (un testo da leggere), `folder`, `env` (variabili da aggiungere), `seconds` (lo ferma dopo questo tempo) e `live: true` (scrive direttamente sullo schermo, e il risultato è `Ok(\"\")`). Vedi `rythme help other_languages`."),
        ("Asks another program, in any language: starts it as `run` does, sends it the value in JSON on its standard input, and reads the value that it prints in JSON: `Ok(value)` or `Err(message)`. The options are a record: `folder`, `env` and `seconds`, as for `run`. `rythme help other_languages` shows the other side in Python, Go, Rust, Shell and JavaScript.", "Chiede a un altro programma, in qualsiasi linguaggio: lo avvia come `run`, gli invia il valore in JSON sull'input standard e legge il valore che mostra in JSON: `Ok(valore)` o `Err(messaggio)`. Le opzioni sono un record: `folder`, `env` e `seconds`, come per `run`. `rythme help other_languages` mostra l'altro lato in Python, Go, Rust, Shell e JavaScript."),
        ("Sends a request with any method (PUT, PATCH, DELETE...) and gives `Ok(text of the answer)` or `Err(message)`, like `http_get`. The options are a record: `headers`, a record of texts, and `body`, a text. A redirection is followed only for GET, HEAD and POST.", "Invia una richiesta con qualsiasi metodo (PUT, PATCH, DELETE...) e dà `Ok(testo della risposta)` o `Err(messaggio)`, come `http_get`. Le opzioni sono un record: `headers`, un record di testi, e `body`, un testo. Un reindirizzamento si segue solo con GET, HEAD e POST."),
        ("`{out_shown}` is not an ordinary file (it is a device, a pipe or a socket): choose another name with `-o`", "`{out_shown}` non è un file normale (è un dispositivo, una pipe o un socket): scegli un altro nome con `-o`"),
        ("`{name}` was stopped: it was not finished after 1 second", "`{name}` è stato fermato: non aveva finito dopo 1 secondo"),
        ("the program was stopped after 1 second: it may never end (a recursion without a base case?)", "il programma è stato fermato dopo 1 secondo: potrebbe non finire mai (una ricorsione senza caso base?)"),
        (r#"  facile          install Facile, the web framework, beside rythme
  --version TAG   with facile: this version, like v0.2.0 (without it, the latest)
  --dir FOLDER    with facile: in this folder
  Alone, at the root of a project: what [dependencies] of rythme.toml asks for."#, r#"  facile          installare Facile, il framework web, accanto a rythme
  --version TAG   con facile: questa versione, come v0.2.0 (senza, l'ultima)
  --dir CARTELLA  con facile: in questa cartella
  Da solo, nella radice di un progetto: quello che chiede [dependencies] di rythme.toml."#),
        ("`{p}` is not a Rythme file: in the sandbox (`--sandbox`), `use` reads only files that end with `.ry`", "`{p}` non è un file Rythme: nella sandbox (`--sandbox`), `use` legge solo i file che finiscono per `.ry`"),
        ("run the program yourself: rythme file.ry", "avvia tu il programma: rythme file.ry"),
        ("`{wanted}` is not a version of Rythme", "`{wanted}` non è una versione di Rythme"),
        ("`rythme` is the oldest version that can run the project: `rythme = \"4.1\"`", "`rythme` è la versione più vecchia che può eseguire il progetto: `rythme = \"4.1\"`"),
        ("this project needs Rythme {wanted} or newer, and this is Rythme {version}", "questo progetto ha bisogno di Rythme {wanted} o più recente, e questo è Rythme {version}"),
        ("`rythme upgrade` says how to install the latest version", "`rythme upgrade` dice come installare l'ultima versione"),
        ("which file? Example: rythme verify hello.ry", "quale file? Esempio: rythme verify ciao.ry"),
        ("the divisor is not 0", "il divisore non è 0"),
        ("there is a value", "c'è un valore"),
        ("the index or the key exists", "l'indice o la chiave esiste"),
        ("by the integer rules", "per le regole degli interi"),
        ("by the rules of numbers", "per le regole dei numeri"),
        ("the rules of numbers", "le regole dei numeri"),
        ("the integer rules", "le regole degli interi"),
        ("false with {v}", "falso con {v}"),
        ("false each time", "falso ogni volta"),
        ("the type of `{s}` is not written: `{s}: Int`?", "il tipo di `{s}` non è scritto: `{s}: Int`?"),
        ("no proof found", "nessuna prova trovata"),
        ("called through a value, with arguments not known here", "chiamata attraverso un valore, con argomenti sconosciuti qui"),
        ("this code is never reached, or too complex to follow", "questo codice non viene mai raggiunto, o è troppo complesso da seguire"),
        ("nothing uses it in this file", "niente la usa in questo file"),
        ("it depends on a value not known here", "dipende da un valore sconosciuto qui"),
        ("it uses other files", "usa altri file"),
        ("a `while` may never end", "un `while` può non finire mai"),
        ("what `{s}` does is not known here", "qui non si sa che cosa fa `{s}`"),
        ("it calls a function that is not known here", "chiama una funzione sconosciuta qui"),
        ("`{s}` calls itself", "`{s}` chiama sé stessa"),
        (
            r#"    relying on: {}
"#,
            r#"    basandosi su: {}
"#,
        ),
        (
            r#"    true in the {} cases tried
"#,
            r#"    vero nei {} casi provati
"#,
        ),
        (
            r#"
Relies on, not proved: {rules}, the compiler, the virtual machine (TESTED); the types written in the code
Leaves out: the other errors that stop a program, its time and its memory
"#,
            r#"
Si basa su questo, senza averlo provato: {rules}, il compilatore, la macchina virtuale (TESTED); i tipi scritti nel codice
Lascia fuori: gli altri errori che fermano un programma, il suo tempo e la sua memoria
"#,
        ),
        ("`{name}` has several definitions: a promise needs a function with only one", "`{name}` ha più definizioni: una promessa vuole una funzione che ne ha una sola"),
        ("a promise", "una promessa"),
        ("keep one definition, and choose the case in it with `match`", "tieni una sola definizione, e scegli il caso al suo interno con `match`"),
        ("`{word}` goes at the top of a loop", "`{word}` va all'inizio di un ciclo"),
        ("`{word}` goes at the top of a function", "`{word}` va all'inizio di una funzione"),
        ("move this line up, before the others", "sposta questa riga più in alto, prima delle altre"),
        (
            r#"write it on the line after the name of the function:
  fn half(n)
    requires n % 2 == 0
    n // 2
  end"#,
            r#"scrivila sulla riga dopo il nome della funzione:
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
            r#"scrivila sulla riga dopo il nome della funzione:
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
            r#"scrivila sulla riga dopo `do`:
  for x in xs do
    invariant total >= 0
    total += x * x
  end"#,
        ),
        ("in `ensures`, `result` is the result of the function: a parameter cannot have this name", "in `ensures`, `result` è il risultato della funzione: un parametro non può avere questo nome"),
        ("which `result` is it?", "quale `result` è?"),
        ("give the parameter another name", "dai un altro nome al parametro"),
        ("`where` needs a type with only one constructor: this one has {}", "`where` vuole un tipo con un solo costruttore: questo ne ha {}"),
        ("give this constructor a type of its own: `type Age = Age(value: Int) where value >= 0`", "dai a questo costruttore un tipo tutto suo: `type Age = Age(value: Int) where value >= 0`"),
        ("a constructor", "un costruttore"),
        ("an `invariant` is also checked when the loop ends, where `{s}` has no value", "un `invariant` è controllato anche quando il ciclo finisce, dove `{s}` non ha valore"),
        ("speak of what the loop changes: a total, a list being built...", "parla di ciò che il ciclo cambia: un totale, una lista che si costruisce..."),
        ("the condition of `{}` only computes a value: this cannot be in it", "la condizione di `{}` calcola solo un valore: questo non può starci"),
        ("compute the value in the function, and write here a simple condition: `n > 0`, `len(xs) > 0`", "calcola il valore nella funzione, e scrivi qui una condizione semplice: `n > 0`, `len(xs) > 0`"),
        ("a condition gives no name a value: `if` and `match` are enough", "una condizione non dà un valore a nessun nome: `if` e `match` bastano"),
        ("`{s}` checks this condition itself: speak of its fields", "`{s}` controlla da sé questa condizione: parla dei suoi campi"),
        ("the condition of a type only speaks of its fields, not of `{s}`", "la condizione di un tipo parla solo dei suoi campi, non di `{s}`"),
        ("write the value itself in the condition", "scrivi il valore stesso nella condizione"),
        ("the condition of `{word}` only computes a value: `{name}` does something else", "la condizione di `{word}` calcola solo un valore: `{name}` fa altro"),
        ("a program does the same thing with and without its promises", "un programma fa la stessa cosa con e senza le sue promesse"),
        ("the condition of `{word}` only calls functions of the language: `{s}` is not one", "la condizione di `{word}` chiama solo funzioni del linguaggio: `{s}` non lo è"),
        ("write the condition itself here, with `and`, `or`, `len`, `all`...", "scrivi qui la condizione stessa, con `and`, `or`, `len`, `all`..."),
        ("say which promises of a program (requires, ensures...) are proved", "dire quali promesse di un programma (requires, ensures...) sono provate"),
        (
            r#"  --format json   the report as JSON, for tools and AI assistants
  Nothing of the program is run, but its functions that only compute, on a few
  values. PROVED: true each time. CHECKED: looked at while the program runs,
  which stops when it is false. BROKEN: a case where it is false was found.
  Exit code: 1 when a promise is BROKEN, or when the file has errors."#,
            r#"  --format json   il rapporto in JSON, per gli strumenti e gli assistenti di IA
  Niente del programma viene eseguito, tranne le sue funzioni che calcolano e
  basta, su pochi valori. PROVED: vera ogni volta. CHECKED: guardata mentre il
  programma gira, e che si ferma se è falsa. BROKEN: trovato un caso falso.
  Codice di uscita: 1 se una promessa è BROKEN, o se il file ha errori."#,
        ),
        (
            r#"{}{}
  A constructor of the type `{}`.
"#,
            r#"{}{}
  Un costruttore del tipo `{}`.
"#,
        ),
        ("this promise is broken", "questa promessa non è mantenuta"),
        ("called here, with {v}", "chiamata qui, con {v}"),
        ("`{name}` requires `{text}`", "`{name}` richiede `{text}`"),
        ("change what this call gives, or the promise", "cambia ciò che dà questa chiamata, o la promessa"),
        ("`{name}` ensures `{text}`", "`{name}` garantisce `{text}`"),
        ("false here, with {v}", "falso qui, con {v}"),
        ("the mistake is in `{name}`, or in what it promises, not in the call", "l'errore è in `{name}`, o in ciò che promette, non nella chiamata"),
        ("this loop does not keep `{text}`", "questo ciclo non mantiene `{text}`"),
        ("an `invariant` is true before each turn of the loop, and when it ends", "un `invariant` è vero prima di ogni giro del ciclo, e quando finisce"),
        ("made here, with {v}", "creato qui, con {v}"),
        ("made here", "creato qui"),
        ("the condition of the type", "la condizione del tipo"),
        ("check the value before making it: `if {text} then {name}(...) else ...`", "controlla il valore prima di crearlo: `if {text} then {name}(...) else ...`"),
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
            r#"PROMESSE

Ciò che serve a una funzione e ciò che dà si può scrivere nel codice, e
controllare. Niente di questo è obbligatorio: un programma senza promesse
funziona allo stesso modo.

Ciò che serve alla funzione, e com'è il suo risultato: all'inizio del suo corpo.
  fn half(n: Int) -> Int
    requires n % 2 == 0
    ensures result * 2 == n
    n // 2
  end
  print(half(4))         # 2
  # half(3) si ferma con E029, e mostra la chiamata che ha dato 3

`requires` parla dei parametri. `ensures` parla dei parametri, come li ha dati
la chiamata, e di `result`, ciò che dà la funzione.

Ciò che resta vero in un ciclo: all'inizio di un ciclo su più righe.
  fn sum_of_squares(xs)
    sum = 0
    for x in xs do
      invariant sum >= 0
      sum += x * x
    end
    sum
  end
È controllato all'inizio di ogni giro, e quando il ciclo finisce da sé.

Ciò che è vero di ogni valore di un tipo: dopo il suo unico costruttore.
  type Age = Age(value: Int) where value >= 0
  ada = Age(36)          # Age(-1) si ferma con E029

La condizione
  È `true` o `false`, e calcola soltanto: non può mostrare nulla, leggere un
  file o cambiare un nome. Chiama funzioni del linguaggio (len, all,
  contains...), non quelle del programma. Una promessa per riga, quante servono.

Quanto costa
  Le promesse sono controllate ogni volta, e mai spente. Una funzione con
  `ensures` ha ancora da fare dopo la sua ultima chiamata: una ricorsione molto
  profonda (più di circa 600 000 chiamate) ha allora bisogno di un ciclo.

Che cosa si può sapere senza eseguire
  rythme verify file.ry  dice, di ogni promessa, se è PROVED (vera ogni
  volta), CHECKED (guardata mentre il programma gira) o BROKEN.

requires, ensures, invariant, where e result restano nomi come gli altri
altrove: `result = 3` va bene. Errore: rythme explain E029."#,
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
            r#"E029 — Una promessa non mantenuta

Una funzione può promettere qualcosa: `requires` dice che cosa le serve,
`ensures` com'è il suo risultato. Un ciclo mantiene un `invariant`, e un tipo
può avere una condizione, dopo `where`. Il programma controlla queste promesse
mentre gira, e si ferma alla prima che è falsa.

`requires` è falso:   la chiamata dà un valore sbagliato: guarda la chiamata.
`ensures` è falso:    la funzione dà un risultato sbagliato: guarda la funzione.
`invariant` è falso:  il ciclo non fa ciò che si pensava.
`where` è falso:      questo valore del tipo non può esistere.

fn half(n: Int) -> Int
  requires n % 2 == 0
  ensures result * 2 == n
  n // 2
end

Sbagliato:  print(half(3))                # 3 non è pari
Giusto:     print(half(4))

Quando il valore viene da fuori (scritto da una persona, letto in un file),
guardalo prima: `if n % 2 == 0 then half(n) else ...`

Altro: `rythme help promises`."#,
        ),
        ("At the top of a function, what it needs: `requires n > 0`. It is checked at each call; when it is false, the program stops (E029) and shows the call. Elsewhere, `requires` is a name like any other.", "All'inizio di una funzione, ciò che le serve: `requires n > 0`. È controllato a ogni chiamata; quando è falso, il programma si ferma (E029) e mostra la chiamata. Altrove, `requires` è un nome come gli altri."),
        ("At the top of a function, what its result is: `ensures result >= 0`. `result` is what the function gives, and the parameters are as the call gave them. It is checked each time the function gives a result. Elsewhere, `ensures` is a name like any other.", "All'inizio di una funzione, com'è il suo risultato: `ensures result >= 0`. `result` è ciò che dà la funzione, e i parametri sono come li ha dati la chiamata. È controllato ogni volta che la funzione dà un risultato. Altrove, `ensures` è un nome come gli altri."),
        ("At the top of a loop on several lines, what stays true: `invariant total >= 0`. It is checked at the start of each turn, and when the loop ends by itself. Elsewhere, `invariant` is a name like any other.", "All'inizio di un ciclo su più righe, ciò che resta vero: `invariant total >= 0`. È controllato all'inizio di ogni giro, e quando il ciclo finisce da sé. Altrove, `invariant` è un nome come gli altri."),
        ("After the only constructor of a type, what is true of all its values: `type Age = Age(value: Int) where value >= 0`. It is checked each time a value is made. Elsewhere, `where` is a name like any other.", "Dopo l'unico costruttore di un tipo, ciò che è vero di tutti i suoi valori: `type Age = Age(value: Int) where value >= 0`. È controllato ogni volta che si crea un valore. Altrove, `where` è un nome come gli altri."),
        // embed/src/lib.rs
        ("Rythme ran into an internal problem: this program cannot be called any more", "Rythme ha incontrato un problema interno: questo programma non può più essere chiamato"),
        ("the program has no function `{function}`", "il programma non ha nessuna funzione `{function}`"),
        ("the arguments must be a JSON array{why}", "gli argomenti devono essere un array JSON{why}"),
        ("a whole number counted too far for the machine code", "un numero intero ha contato troppo lontano per il codice macchina"),
        ("run this program with `rythme run`: its numbers have no limit", "esegui questo programma con `rythme run`: i suoi numeri non hanno limiti"),
        // src/bench.rs: rythme bench
        ("\nOne run of each, start included: `--runs 10` says more.\n", "\nUna sola esecuzione di ognuno, avvio compreso: `--runs 10` dice di più.\n"),
        ("`--runs` needs a number from 1 to {MOST_RUNS}: how many times to run each program", "`--runs` ha bisogno di un numero da 1 a {MOST_RUNS}: quante volte eseguire ogni programma"),
        ("`--against` needs a file, written before by `rythme bench --format json`", "`--against` ha bisogno di un file, scritto prima da `rythme bench --format json`"),
        ("unknown option `{a}` for `rythme bench`: see rythme bench --help", "opzione sconosciuta `{a}` per `rythme bench`: vedi rythme bench --help"),
        ("which file? Example: rythme bench hello.ry", "quale file? Esempio: rythme bench ciao.ry"),
        ("cannot make a folder: {e}", "impossibile creare una cartella: {e}"),
        ("`{name}` stops with an error: there is nothing to measure", "`{name}` si ferma con un errore: non c'è nulla da misurare"),
        ("{} (machine code)", "{} (codice macchina)"),
        ("cannot read `{path}`: {e}", "impossibile leggere `{path}`: {e}"),
        ("`{path}` was not written by `rythme bench --format json`", "`{path}` non è stato scritto da `rythme bench --format json`"),
        ("{} % faster", "{} % più veloce"),
        ("{} times as fast", "{} volte più veloce"),
        ("{} % slower", "{} % più lento"),
        ("{} times slower", "{} volte più lento"),
        ("no clear difference", "nessuna differenza netta"),
        ("program", "programma"),
        ("between", "tra"),
        ("not measured before", "non misurato prima"),
        ("before:", "prima:"),
        ("\n{n} runs of each, start included. The time is the median; 8 runs in 10 are in between.\n", "\n{n} esecuzioni di ognuno, avvio compreso. Il tempo è la mediana; 8 esecuzioni su 10 sono nell'intervallo.\n"),
        ("These programs do not print the same thing.\n", "Questi programmi non mostrano la stessa cosa.\n"),
        ("measure how long programs take, and compare them", "misurare quanto tempo impiegano i programmi, e confrontarli"),
        (r#"  --runs N            run each program N times (without it: 5 to 30 times,
                      about 3 seconds for each program)
  --native            measure its machine code too (rythme build --native)
  --against OLD.json  compare with a report kept before
  --format json       the report as JSON: `> old.json` keeps it
  The words after `--` are the arguments of every program. What the programs
  print is not shown. Exit code: 1 when a program stops with an error, or is
  slower than in the report given to `--against`."#, r#"  --runs N            esegue ogni programma N volte (senza: da 5 a 30 volte,
                      circa 3 secondi per programma)
  --native            misura anche il suo codice macchina (rythme build --native)
  --against OLD.json  confronta con un rapporto conservato prima
  --format json       il rapporto in JSON: `> prima.json` lo conserva
  Le parole dopo `--` sono gli argomenti di ogni programma. Ciò che i programmi
  mostrano non si vede. Codice di uscita: 1 quando un programma si ferma con un
  errore, o è più lento che nel rapporto dato a `--against`."#),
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
To know why a program is slow: rythme help profile."#, r#"QUANTO TEMPO IMPIEGANO I PROGRAMMI: rythme bench

`rythme bench` esegue un programma più volte e dà il suo tempo. Con due file,
dice qual è il più veloce:

  rythme bench loop.ry fold.ry

  programma     tempo                  tra
  loop.ry    41.20 ms  40.71 ms – 42.02 ms
  fold.ry    19.87 ms  19.50 ms – 20.66 ms  2.1 volte più veloce

  tempo   la mediana: metà delle esecuzioni è più veloce, l'altra metà più lenta
  tra     dove si trovano 8 esecuzioni su 10

Quando questi tempi si incrociano, dice `nessuna differenza netta`: un computer
non impiega mai due volte lo stesso tempo, e una differenza più piccola non
vorrebbe dire nulla.

Le parole dopo `--` sono gli argomenti di ogni programma:

  rythme bench sort.ry -- 1000

`--native` misura anche il codice macchina di ogni programma, accanto.

Per sapere se una modifica rende un programma più veloce, conserva il rapporto
di prima, poi confronta:

  rythme bench --format json sort.ry > old.json
  rythme bench --against old.json sort.ry

Il codice di uscita è allora 1 quando un programma è più lento di prima.
Per sapere perché un programma è lento: rythme help profile."#),
        // src/signing.rs, src/project.rs, src/packages.rs: the signature of packages
        ("the variable RYTHME_SIGNING_KEY is not a key", "la variabile RYTHME_SIGNING_KEY non è una chiave"),
        ("it holds the text of the file `signing.key`: `{SECRET}` and 64 digits", "contiene il testo del file `signing.key`: `{SECRET}` e 64 cifre"),
        ("`{shown}` is not a key", "`{shown}` non è una chiave"),
        ("take the copy that you kept: with another key, the projects that use your packages refuse your next versions", "prendi la copia che hai conservato: con un'altra chiave, i progetti che usano i tuoi pacchetti rifiutano le tue prossime versioni"),
        ("cannot read `{shown}`: {e}", "impossibile leggere `{shown}`: {e}"),
        ("cannot read `{f}`: {e}", "impossibile leggere `{f}`: {e}"),
        ("# The key that signs your packages. Keep this file private, and keep a copy of it.", "# La chiave che firma i tuoi pacchetti. Tieni privato questo file e conservane una copia."),
        ("`{SIGNATURE}` cannot be read", "`{SIGNATURE}` non può essere letto"),
        ("its files are not those that its author signed", "i suoi file non sono quelli firmati da chi l'ha creato"),
        ("{how}, signed", "{how}, firmato"),
        ("the package `{name}` {version} is refused: {why}", "il pacchetto `{name}` {version} è rifiutato: {why}"),
        ("delete the folder `{shown_dir}`, then run `rythme install` again", "elimina la cartella `{shown_dir}`, poi esegui di nuovo `rythme install`"),
        ("no signature", "nessuna firma"),
        ("`{name}` {version} is not signed by the author of the version in `rythme.lock`", "`{name}` {version} non è firmato con la chiave della versione in `rythme.lock`"),
        ("expected: {expected}\nfound:    {found}", "attesa:  {expected}\ntrovata: {found}"),
        ("`rythme.lock` did not change, and nothing of the package ran", "`rythme.lock` non è cambiato, e nulla del pacchetto è stato eseguito"),
        ("do not use this version, and tell the author. If the author says that the key changed, delete the entry of `{name}` in `rythme.lock`, then run `rythme install` again", "non usare questa versione e avvisa chi la pubblica. Se ti conferma che la chiave è cambiata, elimina la voce di `{name}` in `rythme.lock`, poi esegui di nuovo `rythme install`"),
        ("  signed with your key: {public}", "  firmato con la tua chiave: {public}"),
        ("The key that signs your packages was made: {shown}\nKeep a copy of this file in a safe place: without it, the projects that use your packages refuse your next versions", "È stata creata la chiave che firma i tuoi pacchetti: {shown}\nConserva una copia di questo file in un posto sicuro: senza, i progetti che usano i tuoi pacchetti rifiutano le tue prossime versioni"),
        // src/packages.rs: rythme audit
        ("`rythme audit` takes no argument (not `{a}`)", "`rythme audit` non prende argomenti (non `{a}`)"),
        ("1 package is not what `rythme.lock` says", "1 pacchetto non è quello che dice `rythme.lock`"),
        ("{bad} packages are not what `rythme.lock` says", "{bad} pacchetti non sono quello che dice `rythme.lock`"),
        ("delete the folder shown beside each one, then run `rythme install`: it downloads the package again and checks it", "elimina la cartella mostrata accanto a ciascuno, poi esegui `rythme install`: scarica di nuovo il pacchetto e lo controlla"),
        ("there is no `rythme.toml` here", "qui non c'è nessun `rythme.toml`"),
        ("run `rythme audit` in the folder of a project", "esegui `rythme audit` nella cartella di un progetto"),
        ("This project uses no package that was downloaded.", "Questo progetto non usa nessun pacchetto scaricato."),
        ("not installed: run `rythme install`", "non installato: esegui `rythme install`"),
        ("its files changed since they were downloaded", "i suoi file sono cambiati da quando sono stati scaricati"),
        ("the commit {} of {}", "il commit {} di {}"),
        ("signed by its author, {found}", "firmato con la chiave attesa, {found}"),
        ("signed with another key: {found} instead of {k}", "firmato con un'altra chiave: {found} invece di {k}"),
        ("signed by {found}, which `rythme.lock` does not have yet", "firmato con {found}, che `rythme.lock` non ha ancora"),
        ("not signed", "non firmato"),
        ("check that the installed packages are those that their authors signed", "controllare che i pacchetti installati siano quelli firmati alla pubblicazione"),
        ("  For each package of rythme.lock: is it signed with the key of its author,\n  and did a file change since? Nothing is downloaded, nothing runs. The code\n  of the command is 1 when a package is not what rythme.lock says.", "  Per ogni pacchetto di rythme.lock: è firmato con la chiave giusta, e un file\n  è cambiato da allora? Niente viene scaricato, niente viene eseguito. Il codice\n  del comando è 1 quando un pacchetto non è quello che dice rythme.lock."),
        // src/standalone.rs: rythme targets
        ("`rythme targets` takes no argument (not `{a}`)", "`rythme targets` non prende argomenti (non `{a}`)"),
        ("this computer: rythme build", "questo computer: rythme build"),
        ("in machine code: rythme build --native", "in codice macchina: rythme build --native"),
        ("the systems for which rythme build makes programs, and what to write", "i sistemi per cui rythme build crea programmi, e cosa scrivere"),
    ],
}
