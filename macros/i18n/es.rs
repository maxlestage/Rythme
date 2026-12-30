// Spanish: each English text of Rythme with its translation. How to add or
// update a language: CONTRIBUTING.md, "Messages in every language".
Language {
    code: "es",
    name: "español",
    texts: &[
        // src/main.rs
        ("unknown language `{v}`", "idioma desconocido `{v}`"),
        (
            r#"Rythme ran into an internal problem. This is a bug in Rythme, not in your program.
Please report it, with your program, at https://github.com/maxlestage/Rythme/issues"#,
            r#"Rythme se encontró con un problema interno. Es un fallo de Rythme, no de tu programa.
Por favor, avísanos, con tu programa, en https://github.com/maxlestage/Rythme/issues"#,
        ),
        ("`--lang` needs a language", "`--lang` necesita un idioma"),
        ("{what}: write `--lang` and one of {codes}, like `rythme --lang fr hello.ry`", "{what}: escribe `--lang` y uno de {codes}, como `rythme --lang es hola.ry`"),
        ("usage: rythme explain CODE   (codes: {})", "uso: rythme explain CÓDIGO   (códigos: {})"),
        ("unknown code `{code}`. Known codes: {}", "código desconocido `{code}`. Códigos conocidos: {}"),
        ("no `rythme.toml` in this folder or above it: `rythme run --` runs the program of a project\nto run a file with arguments: rythme run hello.ry one two", "no hay ningún `rythme.toml` en esta carpeta ni en las de encima: `rythme run --` ejecuta el programa de un proyecto\npara ejecutar un archivo con argumentos: rythme run hola.ry uno dos"),
        ("which file? Example: rythme run hello.ry", "¿qué archivo? Ejemplo: rythme run hola.ry"),
        ("which file? Example: rythme check hello.ry", "¿qué archivo? Ejemplo: rythme check hola.ry"),
        ("which code? Example: rythme -e 'print(1 + 2)'", "¿qué código? Ejemplo: rythme -e 'print(1 + 2)'"),
        ("unknown command or file `{cmd}`", "comando o archivo desconocido `{cmd}`"),
        (
            r#"
did you mean `rythme {best}`?"#,
            r#"
¿quisiste decir `rythme {best}`?"#,
        ),
        (
            r#"
see `rythme help`"#,
            r#"
consulta `rythme help`"#,
        ),
        ("current folder: {}", "carpeta actual: {}"),
        ("Rythme files usually end with `.ry` ({})", "los archivos de Rythme suelen terminar en `.ry` ({})"),
        ("✓ {shown}: no problems found", "✓ {shown}: no se encontró ningún problema"),
        ("✓ {shown}: no errors, {n} warning(s)", "✓ {shown}: sin errores, {n} advertencia(s)"),
        ("✗ {shown}: {n} error(s)", "✗ {shown}: {n} error(es)"),
        ("which lesson? Example: rythme learn 3", "¿qué lección? Ejemplo: rythme learn 3"),
        ("✗ {shown}: uses {other}, which has errors", "✗ {shown}: usa {other}, que tiene errores"),
        // crates/rythme-syntax/src/bigint.rs
        ("this whole number would be too large (more than {MAX_DIGITS} digits)", "este número entero sería demasiado grande (más de {MAX_DIGITS} cifras)"),
        ("does it grow without end, in a function that calls itself? For an approximate value, use a decimal number (Float), like `2.0 ** 1000`", "¿crece sin fin, en una función que se llama a sí misma? Para un valor aproximado, usa un número decimal (Float), como `2.0 ** 1000`"),
        // crates/rythme-vm/src/builtins/date.rs
        ("the year must go from 1 to 9999, not {year}", "el año debe ir de 1 a 9999, no {year}"),
        ("the month must go from 1 to 12, not {month}", "el mes debe ir de 1 a 12, no {month}"),
        ("the day must go from 1 to {len} in {name} {year}, not {day}", "el día debe ir de 1 a {len} en {name} de {year}, no {day}"),
        (" ({year} is not a leap year)", " ({year} no es un año bisiesto)"),
        ("the hour must go from 0 to 23, not {hour}", "la hora debe ir de 0 a 23, no {hour}"),
        ("the minute must go from 0 to 59, not {minute}", "el minuto debe ir de 0 a 59, no {minute}"),
        ("the second must go from 0 to 59, not {second}", "el segundo debe ir de 0 a 59, no {second}"),
        ("the offset must go from -1080 to 1080 minutes (-18:00 to +18:00), not {offset}", "el desfase debe ir de -1080 a 1080 minutos (-18:00 a +18:00), no {offset}"),
        ("a date has no field `{k}`", "una fecha no tiene el campo `{k}`"),
        (" (did you mean `{best}`?)", " (¿quisiste decir `{best}`?)"),
        ("the field `{k}` is too large for a date", "el campo `{k}` es demasiado grande para una fecha"),
        ("the field `{k}` must be a whole number, not {}", "el campo `{k}` debe ser un número entero, no {}"),
        ("the field `{k}` is missing", "falta el campo `{k}`"),
        ("\"{text}\" is not a date written as ISO 8601: write it like \"2024-02-29\" or \"2024-02-29T13:05:00\"", "\"{text}\" no es una fecha escrita en ISO 8601: escríbela como \"2024-02-29\" o \"2024-02-29T13:05:00\""),
        ("\"{text}\" is not a valid date: {why}", "\"{text}\" no es una fecha válida: {why}"),
        ("`{f}` needs a valid date: {why}", "`{f}` necesita una fecha válida: {why}"),
        ("not a valid date", "no es una fecha válida"),
        ("a date is a record like `{{year: 2024 month: 2 day: 29}}`, with `hour`, `minute`, `second` and `offset` (minutes ahead of UTC) if needed", "una fecha es un registro como `{{year: 2024 month: 2 day: 29}}`, con `hour`, `minute`, `second` y `offset` (minutos de adelanto sobre UTC) si hace falta"),
        ("`{f}` gives a date outside of the years 1 to 9999", "`{f}` da una fecha fuera de los años 1 a 9999"),
        ("the month must go from 1 to 12, not {m}", "el mes debe ir de 1 a 12, no {m}"),
        ("the clock of the system gives a date outside of the years 1 to 9999", "el reloj del sistema da una fecha fuera de los años 1 a 9999"),
        // crates/rythme-vm/src/builtins/dicts.rs
        ("`{f}`: {} cannot be a key of a dict, nor an element of a set", "`{f}`: {} no puede ser una clave de diccionario, ni un elemento de conjunto"),
        ("it holds {}", "contiene {}"),
        ("keys and elements must be values that can be compared: anything but functions and `nan`", "las claves y los elementos deben ser valores comparables: todo menos las funciones y `nan`"),
        ("`{f}` needs a list of [key value] pairs, but it contains {}", "`{f}` necesita una lista de pares [clave valor], pero contiene {}"),
        ("each pair is a list of two elements, like `dict([[\"Ada\" 36] [\"Alan\" 41]])`", "cada par es una lista de dos elementos, como `dict([[\"Ada\" 36] [\"Alan\" 41]])`"),
        // crates/rythme-vm/src/builtins/numbers.rs
        ("`acosh` needs a number of 1 or more, not {x}", "`acosh` necesita un número mayor o igual que 1, no {x}"),
        ("`atanh` needs a number between -1 and 1 (both excluded), not {x}", "`atanh` necesita un número entre -1 y 1 (ambos excluidos), no {x}"),
        // crates/rythme-vm/src/builtins/property.rs
        ("this is not a generator: {}", "esto no es un generador: {}"),
        ("not a generator", "no es un generador"),
        ("make one with `ints()`, `floats()`, `texts()`, `bools()`, `lists_of(g)`, `one_of(list)` or `records_of({{x: g}})`", "crea uno con `ints()`, `floats()`, `texts()`, `bools()`, `lists_of(g)`, `one_of(lista)` o `records_of({{x: g}})`"),
        ("generators can be put inside each other {MAX_DEPTH} times at most", "los generadores se pueden anidar {MAX_DEPTH} veces como máximo"),
        ("its field `{what}` is missing or wrong", "su campo `{what}` falta o es incorrecto"),
        ("`{f}` takes no argument, or two: the smallest and the largest value, like `{f}(0 10)`", "`{f}` no recibe ningún argumento, o dos: el valor más pequeño y el más grande, como `{f}(0 10)`"),
        ("{f}({} {}): the minimum is larger than the maximum", "{f}({} {}): el mínimo es mayor que el máximo"),
        ("`floats` needs finite numbers, not {} and {}", "`floats` necesita números finitos, no {} y {}"),
        ("`{f}` needs a length from 0 to {MAX_LENGTH}, not {n}", "`{f}` necesita una longitud de 0 a {MAX_LENGTH}, no {n}"),
        ("`one_of` needs at least one value to choose from", "`one_of` necesita al menos un valor entre el que elegir"),
        ("the field `{k}` given to `records_of` must be a generator, like `ints()`, not {}", "el campo `{k}` dado a `records_of` debe ser un generador, como `ints()`, no {}"),
        ("`check_all` tries from 1 to {MAX_CASES} values, not {cases}", "`check_all` prueba de 1 a {MAX_CASES} valores, no {cases}"),
        ("the property is false for {v}", "la propiedad es falsa para {v}"),
        ("false for {v}", "falsa para {v}"),
        ("the property gives {r} for {v}", "la propiedad da {r} para {v}"),
        ("{r} for {v}", "{r} para {v}"),
        ("the property fails for {v}: {}", "la propiedad falla para {v}: {}"),
        ("checked here", "comprobada aquí"),
        ("found on try {case} of {cases}", "encontrado en el intento {case} de {cases}"),
        ("found on try {case} of {cases}, then simplified from {} in {steps} step(s)", "encontrado en el intento {case} de {cases}, y luego simplificado desde {} en {steps} paso(s)"),
        ("seed {seed}: every run tries the same values; `rythme test --seed N` tries others", "semilla {seed}: cada ejecución prueba los mismos valores; `rythme test --seed N` prueba otros"),
        ("the function must hold for every value of the generator: fix the function, or give the generator a smaller range, like `ints(1 100)`", "la función debe cumplirse para cada valor del generador: corrige la función, o da al generador un intervalo más pequeño, como `ints(1 100)`"),
        // crates/rythme-vm/src/builtins/regex.rs
        ("for the sign `{c}` itself, write `[{c}]` (in a Rythme text: \"[\\{c}]\")", "para el signo `{c}` en sí, escribe `[{c}]` (en un texto de Rythme: \"[\\{c}]\")"),
        ("for the sign `{c}` itself, write `[{c}]`", "para el signo `{c}` en sí, escribe `[{c}]`"),
        ("`{q}` has nothing to repeat", "`{q}` no tiene nada que repetir"),
        ("nothing before it to repeat", "nada que repetir antes"),
        ("put it after a character or a group, like `a{q}` or `(ab){q}`; {}", "ponlo después de un carácter o de un grupo, como `a{q}` o `(ab){q}`; {}"),
        ("`{{` must start a count, like {{3}} or {{2,5}}", "`{{` debe empezar un número de veces, como {{3}} o {{2,5}}"),
        ("not a count", "no es un número de veces"),
        ("{}; in a Rythme text, braces are written `\\{{` and `\\}}`, like \"[0-9]\\{{4\\}}\"", "{}; en un texto de Rythme, las llaves se escriben `\\{{` y `\\}}`, como \"[0-9]\\{{4\\}}\""),
        ("a count can be at most {MAX_COUNT}", "un número de veces puede valer como máximo {MAX_COUNT}"),
        ("too large", "demasiado grande"),
        ("for more, use `*` or `+`, or {{n,}} without a maximum", "para más, usa `*` o `+`, o {{n,}} sin máximo"),
        ("the count goes backwards: {min} is more than {max}", "el número de veces va al revés: {min} es mayor que {max}"),
        ("smallest first", "el más pequeño primero"),
        ("write the smallest number first: {{{max},{min}}}", "escribe primero el número más pequeño: {{{max},{min}}}"),
        ("a repetition cannot be repeated again", "una repetición no se puede volver a repetir"),
        ("repeats a repetition", "repite una repetición"),
        ("put the repeated part in parentheses, like `(a+)*`, or keep one sign, like `a*`; {}", "pon la parte repetida entre paréntesis, como `(a+)*`, o deja un solo signo, como `a*`; {}"),
        ("the groups are nested too deeply (more than {MAX_DEPTH})", "los grupos están anidados demasiado (más de {MAX_DEPTH})"),
        ("too deep", "demasiado profundo"),
        ("`(?<` must be followed by a name and `>`", "`(?<` debe ir seguido de un nombre y de `>`"),
        ("not a group name", "no es un nombre de grupo"),
        ("a named group looks like `(?<year>[0-9]+)`: the name has letters, digits and `_`", "un grupo con nombre se escribe así: `(?<anio>[0-9]+)`: el nombre tiene letras, cifras y `_`"),
        ("two groups are named `{name}`", "dos grupos se llaman `{name}`"),
        ("already used", "ya usado"),
        ("give each group its own name", "da a cada grupo su propio nombre"),
        ("`(?i)` must be at the very start of the regex", "`(?i)` debe estar justo al principio de la regex"),
        ("not at the start", "no está al principio"),
        ("`(?i)` ignores the case in the whole regex: write it first", "`(?i)` ignora mayúsculas y minúsculas en toda la regex: escríbelo primero"),
        ("unknown kind of group", "tipo de grupo desconocido"),
        ("unknown", "desconocido"),
        ("the groups are `(...)`, `(?:...)` (a group that captures nothing) and `(?<name>...)` (a named group); `(?i)` at the start ignores the case", "los grupos son `(...)`, `(?:...)` (un grupo que no captura nada) y `(?<nombre>...)` (un grupo con nombre); `(?i)` al principio ignora mayúsculas y minúsculas"),
        ("this `(` is never closed", "este `(` nunca se cierra"),
        ("opened here", "abierto aquí"),
        ("add a `)` where the group ends; {}", "añade un `)` donde termina el grupo; {}"),
        ("the regex ends with a lone `\\`", "la regex termina con un `\\` solo"),
        ("followed by nothing", "seguido de nada"),
        ("a `\\` comes before a letter like d, w, s or b, or before a sign for the sign itself, like `\\.`", "un `\\` va delante de una letra como d, w, s o b, o delante de un signo para el signo en sí, como `\\.`"),
        ("`\\{c}` means nothing inside `[...]`", "`\\{c}` no significa nada dentro de `[...]`"),
        ("not a character", "no es un carácter"),
        ("`\\b` is the edge of a word: write it outside of the brackets", "`\\b` es el borde de una palabra: escríbelo fuera de los corchetes"),
        ("`\\{c}` means nothing in a regex", "`\\{c}` no significa nada en una regex"),
        (
            r#"the known ones: \d (a digit), \w (a letter, a digit or _), \s (a space), \b (the edge of a word),
their opposites \D, \W, \S, \B, \n, \t, and `\` before a sign for the sign itself, like \. or \("#,
            r#"los que existen: \d (una cifra), \w (una letra, una cifra o _), \s (un espacio), \b (el borde de una palabra),
sus contrarios \D, \W, \S, \B, \n, \t, y `\` delante de un signo para el signo en sí, como \. o \("#,
        ),
        ("this `[` is never closed", "este `[` nunca se cierra"),
        ("add a `]` after the characters; for the sign `]` itself, put it first: `[]]`", "añade un `]` después de los caracteres; para el signo `]` en sí, ponlo primero: `[]]`"),
        ("a range must end with one character", "un intervalo debe terminar con un carácter"),
        ("not a range", "no es un intervalo"),
        ("for the sign `-` itself, put it last: `[a-]`", "para el signo `-` en sí, ponlo al final: `[a-]`"),
        ("the range `{lo}-{hi}` goes backwards", "el intervalo `{lo}-{hi}` va al revés"),
        ("backwards", "al revés"),
        ("write the first character first: `{hi}-{lo}`", "escribe primero el primer carácter: `{hi}-{lo}`"),
        ("this `)` closes nothing", "este `)` no cierra nada"),
        ("no `(` before it", "no hay `(` antes"),
        ("the regex is too large once its repetitions are written out", "la regex es demasiado grande una vez escritas sus repeticiones"),
        ("use smaller counts in {{n,m}}, or `*` and `+`, which cost nothing", "usa números más pequeños en {{n,m}}, o `*` y `+`, que no cuestan nada"),
        ("`$1` is the text of group 1, `$<name>` of a named group, `$0` the whole match; for the sign `$` itself, write `$$`", "`$1` es el texto del grupo 1, `$<nombre>` el de un grupo con nombre, `$0` todo el fragmento encontrado; para el signo `$` en sí, escribe `$$`"),
        ("the regex has no group", "la regex no tiene ningún grupo"),
        ("the regex has 1 group", "la regex tiene 1 grupo"),
        ("the regex has {g} groups", "la regex tiene {g} grupos"),
        ("there is no group {n}: {has}", "no hay grupo {n}: {has}"),
        ("no such group", "no existe ese grupo"),
        ("`$<` must be followed by a group name and `>`", "`$<` debe ir seguido de un nombre de grupo y de `>`"),
        ("never closed", "nunca se cierra"),
        ("the regex has no named group", "la regex no tiene ningún grupo con nombre"),
        ("its named groups are {}", "sus grupos con nombre son {}"),
        ("the regex has no group named `{name}`: {has}", "la regex no tiene ningún grupo llamado `{name}`: {has}"),
        ("unknown group", "grupo desconocido"),
        ("`$` must be followed by a group number, `<name>` or `$`", "`$` debe ir seguido de un número de grupo, de `<nombre>` o de `$`"),
        ("a lone `$`", "un `$` solo"),
        ("invalid replacement: {}", "reemplazo no válido: {}"),
        ("invalid regex: {}", "regex no válida: {}"),
        ("with this replacement", "con este reemplazo"),
        ("with this regex", "con esta regex"),
        ("here in the replacement:", "aquí en el reemplazo:"),
        ("here in the regex:", "aquí en la regex:"),
        ("`named_captures` needs a regex with named groups", "`named_captures` necesita una regex con grupos con nombre"),
        ("name a group like this: `(?<year>[0-9]+)`; for groups without names, use `captures`", "da nombre a un grupo así: `(?<anio>[0-9]+)`; para grupos sin nombre, usa `captures`"),
        // crates/rythme-vm/src/builtins/system.rs
        ("`{f}` is not available in the browser: a program here has no input to read. Run it on your computer: rythme file.ry < lines.txt", "`{f}` no está disponible en el navegador: aquí un programa no tiene entrada que leer. Ejecútalo en tu ordenador: rythme archivo.ry < lineas.txt"),
        ("`{f}` is not available in the browser: a program here has no files or folders. Run it on your computer: rythme file.ry", "`{f}` no está disponible en el navegador: aquí un programa no tiene archivos ni carpetas. Ejecútalo en tu ordenador: rythme archivo.ry"),
        ("the path is empty: write \".\" for the current folder", "la ruta está vacía: escribe \".\" para la carpeta actual"),
        ("folder not found: {path}", "carpeta no encontrada: {path}"),
        ("file not found: {path}", "archivo no encontrado: {path}"),
        ("permission denied: {path}", "permiso denegado: {path}"),
        ("cannot access {path}: {e}", "no se puede acceder a {path}: {e}"),
        ("{path} is a file, not a folder: `read_file` reads a file", "{path} es un archivo, no una carpeta: `read_file` lee un archivo"),
        ("{path} already exists, and it is a file, not a folder", "{path} ya existe, y es un archivo, no una carpeta"),
        ("{path} is a folder: `delete_file` deletes only files, never folders", "{path} es una carpeta: `delete_file` solo borra archivos, nunca carpetas"),
        ("cannot read the standard input: {e}", "no se puede leer la entrada estándar: {e}"),
        ("`join_path` needs a list of texts, but it contains {}", "`join_path` necesita una lista de textos, pero contiene {}"),
        ("`text(value)` turns a value into a text", "`text(valor)` convierte un valor en texto"),
        ("`join_path` cannot add \"{part}\" after \"{out}\": only the first part of a path can start at a root (`/`, `\\` or a drive like `C:`)", "`join_path` no puede añadir \"{part}\" después de \"{out}\": solo la primera parte de una ruta puede empezar en una raíz (`/`, `\\` o una unidad como `C:`)"),
        ("remove the separator at the start of \"{part}\", or put it first in the list", "quita el separador al principio de \"{part}\", o ponlo primero en la lista"),
        ("`{w}` is not a valid option: its name starts with a letter, followed by letters, digits, `-` or `_` (write `--` before words that start with `-`)", "`{w}` no es una opción válida: su nombre empieza por una letra, seguida de letras, cifras, `-` o `_` (escribe `--` antes de las palabras que empiezan por `-`)"),
        ("`{w}` is not an option that Rythme understands: write `--{name}` for a long name, or `-a -b` for several one-letter options", "`{w}` no es una opción que Rythme entienda: escribe `--{name}` para un nombre largo, o `-a -b` para varias opciones de una letra"),
        ("`{w}` cannot be an option: the field `args` holds the words that are not options", "`{w}` no puede ser una opción: el campo `args` contiene las palabras que no son opciones"),
        ("the option `{name}` is given twice", "la opción `{name}` se da dos veces"),
        ("`options` needs a list of texts, like the one of `args()`, but it contains {}", "`options` necesita una lista de textos, como la de `args()`, pero contiene {}"),
        ("`{f}` needs a number of seconds of 0 or more, not {secs}", "`{f}` necesita un número de segundos mayor o igual que 0, no {secs}"),
        ("`sleep({secs})` would wait too long", "`sleep({secs})` esperaría demasiado tiempo"),
        // crates/rythme-vm/src/builtins/text_tools.rs
        ("`{f}` writes at most 100 decimals, not {d}", "`{f}` escribe 100 decimales como máximo, no {d}"),
        ("`{f}` does not know the language \"{l}\"", "`{f}` no conoce el idioma \"{l}\""),
        ("the languages: \"en\" (1,234.5), \"fr\" (1 234,5), \"de\", \"es\", \"it\", \"nl\" and \"pt\" (1.234,5)", "los idiomas: \"en\" (1,234.5), \"fr\" (1 234,5), \"de\", \"es\", \"it\", \"nl\" y \"pt\" (1.234,5)"),
        // crates/rythme-vm/src/builtins/web.rs
        ("a web address cannot contain spaces, tabs or line breaks: write a space `%20`", "una dirección web no puede contener espacios, tabulaciones ni saltos de línea: escribe un espacio como `%20`"),
        ("this web address does not start with its scheme: write it like `https://example.com/page`", "esta dirección web no empieza por su esquema: escríbela como `https://example.com/page`"),
        ("the host `{host_port}` opens a `[` that no `]` closes", "el host `{host_port}` abre un `[` que ningún `]` cierra"),
        ("the host `{host}` cannot contain `{c}`", "el host `{host}` no puede contener `{c}`"),
        ("an address `{scheme}:` names a host: write it like `{scheme}://example.com/page`", "una dirección `{scheme}:` nombra un host: escríbela como `{scheme}://example.com/page`"),
        ("the port `{port}` is not a number from 0 to 65535", "el puerto `{port}` no es un número de 0 a 65535"),
        // crates/rythme-vm/src/builtins.rs
        ("for a text of numbers like \"12 8 15\", make a list of them first: `{f}(map(split(text) int))`", "para un texto de números como \"12 8 15\", haz primero una lista con ellos: `{f}(map(split(texto) int))`"),
        ("the list comes first, then the separator: `join([\"a\" \"b\"] \" \")`", "primero va la lista y luego el separador: `join([\"a\" \"b\"] \" \")`"),
        ("to look for a text inside another one, use `index_of(text part)`; for a character, `find(chars(text) f)`", "para buscar un texto dentro de otro, usa `index_of(texto parte)`; para un carácter, `find(chars(texto) f)`"),
        ("`for` goes through {expected}, but got {got}", "`for` recorre {expected}, pero recibió {got}"),
        ("not a list", "no es una lista"),
        ("a loop is written `for x in list do ... end`; `for i in 1..5 do ... end` counts from 1 to 5", "un bucle se escribe `for x in lista do ... end`; `for i in 1..5 do ... end` cuenta de 1 a 5"),
        ("this `for` goes through a dict: it gives a key and its value, but the loop has {given} name(s)", "este `for` recorre un diccionario: da una clave y su valor, pero el bucle tiene {given} nombre(s)"),
        ("write two names: `for key value in ages do ... end`", "escribe dos nombres: `for clave valor in edades do ... end`"),
        ("this `for` gives one element at a time, but the loop has {given} names", "este `for` da un elemento cada vez, pero el bucle tiene {given} nombres"),
        ("to take an element apart, write a pattern: `for [i x] in enumerate(xs) do ... end`; two names are for a dict", "para descomponer un elemento, escribe un patrón: `for [i x] in enumerate(xs) do ... end`; dos nombres son para un diccionario"),
        ("the names of the loop", "los nombres del bucle"),
        ("Basics", "Lo básico"),
        ("Numbers", "Números"),
        ("Text", "Texto"),
        ("Lists", "Listas"),
        ("Records", "Registros"),
        ("Dictionaries and sets", "Diccionarios y conjuntos"),
        ("Option and Result", "Option y Result"),
        ("Files", "Archivos"),
        ("Dates and times", "Fechas y horas"),
        ("Property tests", "Pruebas de propiedades"),
        ("usage: `{}`", "uso: `{}`"),
        ("a list", "una lista"),
        ("a text", "un texto"),
        ("a whole number (Int)", "un número entero (Int)"),
        ("a number", "un número"),
        ("a function", "una función"),
        ("a record", "un registro"),
        ("true or false", "true o false"),
        ("a list or a text", "una lista o un texto"),
        ("a text or a list", "un texto o una lista"),
        ("a text, a list, a record, a dict or a set", "un texto, una lista, un registro, un diccionario o un conjunto"),
        ("a list, a text, a record or a dict", "una lista, un texto, un registro o un diccionario"),
        ("a record or a dict", "un registro o un diccionario"),
        ("a record, a dict or a set", "un registro, un diccionario o un conjunto"),
        ("a list, a dict or a set", "una lista, un diccionario o un conjunto"),
        ("a list or a set", "una lista o un conjunto"),
        ("a dict or a set", "un diccionario o un conjunto"),
        ("a dict", "un diccionario"),
        ("a set", "un conjunto"),
        ("a list of [key value] pairs (or a record)", "una lista de pares [clave valor] (o un registro)"),
        ("a list (or several values)", "una lista (o varios valores)"),
        ("a number or a text", "un número o un texto"),
        ("a list, a set, an Option or a Result", "una lista, un conjunto, una Option o un Result"),
        ("an Option or a Result", "una Option o un Result"),
        ("an Option", "una Option"),
        ("a Result", "un Result"),
        ("a date (a record {{year month day}})", "una fecha (un registro {{year month day}})"),
        ("a generator (like `ints()`)", "un generador (como `ints()`)"),
        ("a text or a function", "un texto o una función"),
        ("`{f}` expects {expected} as argument {pos}, but got {got}", "`{f}` espera {expected} como argumento {pos}, pero recibió {got}"),
        ("wrong kind of value", "tipo de valor incorrecto"),
        ("a text is not a list: `chars(text)` gives the list of its characters", "un texto no es una lista: `chars(texto)` da la lista de sus caracteres"),
        ("a record is not a list: `entries(record)`, `keys(record)` or `values(record)` give one", "un registro no es una lista: `entries(registro)`, `keys(registro)` o `values(registro)` dan una"),
        ("a dict is not a list: `entries(dict)`, `keys(dict)` or `values(dict)` give one", "un diccionario no es una lista: `entries(dic)`, `keys(dic)` o `values(dic)` dan una"),
        ("a set is not a list: `values(set)` gives the list of its elements, in order", "un conjunto no es una lista: `values(conjunto)` da la lista de sus elementos, en orden"),
        ("to change the values of a dict, use `map_values(dict f)`", "para cambiar los valores de un diccionario, usa `map_values(dic f)`"),
        ("for a list, use `{cousin}`", "para una lista, usa `{cousin}`"),
        ("to read a date from a text like \"2024-02-29\", use `parse_date(text)`", "para leer una fecha de un texto como \"2024-02-29\", usa `parse_date(texto)`"),
        ("for a list, use `find(list f)`", "para una lista, usa `find(lista f)`"),
        ("for an Option or a Result, use `and_then(x f)`", "para una Option o un Result, usa `and_then(x f)`"),
        ("the function given to `{f}` must return a list, but it returned {got}", "la función dada a `{f}` debe devolver una lista, pero devolvió {got}"),
        ("the function given to `{f}` must return a text, but it returned {got}", "la función dada a `{f}` debe devolver un texto, pero devolvió {got}"),
        ("to make a text of any value, use `text(x)`", "para hacer un texto con cualquier valor, usa `text(x)`"),
        ("an Option (Some or None)", "una Option (Some o None)"),
        ("a Result (Ok or Err)", "un Result (Ok o Err)"),
        ("the function given to `{f}` must return {expected}, but it returned {got}", "la función dada a `{f}` debe devolver {expected}, pero devolvió {got}"),
        ("to change the value inside without another check, use `map(x f)`", "para cambiar el valor de dentro sin otra comprobación, usa `map(x f)`"),
        ("the function given to `{f}` must return true or false, but it returned {got}", "la función dada a `{f}` debe devolver true o false, pero devolvió {got}"),
        ("the number {n} is too large for `{f}`", "el número {n} es demasiado grande para `{f}`"),
        ("{digits} digits", "{digits} cifras"),
        ("`{f}` needs a number of 0 or more, not {n}", "`{f}` necesita un número igual o mayor que 0, no {n}"),
        ("`{f}` needs a number of 1 or more, not 0", "`{f}` necesita un número igual o mayor que 1, no 0"),
        ("the list is empty", "la lista está vacía"),
        ("the list has {len} element(s)", "la lista tiene {len} elemento(s)"),
        ("position {n} is out of range: {what}", "la posición {n} está fuera de rango: {what}"),
        ("no element here", "no hay ningún elemento aquí"),
        ("valid positions go from 0 to {last} (or from -1 backwards, counting from the end)", "las posiciones válidas van de 0 a {last} (o de -1 hacia atrás, contando desde el final)"),
        ("at least {min}", "al menos {min}"),
        ("{min} to {max}", "de {min} a {max}"),
        ("`{f}` gives {given} argument(s) to this function, but it takes {expected}", "`{f}` da {given} argumento(s) a esta función, pero espera {expected}"),
        ("takes {expected} argument(s)", "espera {expected} argumento(s)"),
        ("`nan` (not a number) cannot be converted to a whole number", "`nan` (no es un número) no se puede convertir en un número entero"),
        ("`nan` is the result of a calculation that has none, like `0.0 * inf`: check where this value comes from", "`nan` es el resultado de un cálculo que no tiene resultado, como `0.0 * inf`: comprueba de dónde viene este valor"),
        ("`{}` (infinity) cannot be converted to a whole number", "`{}` (el infinito) no se puede convertir en un número entero"),
        ("an infinity comes from a calculation too large for decimal numbers, like `1e308 * 10.0`, or from a division by `0.0`", "un infinito viene de un cálculo demasiado grande para los números decimales, como `1e308 * 10.0`, o de una división entre `0.0`"),
        ("`text` writes at most 100 decimals, not {digits}", "`text` escribe 100 decimales como máximo, no {digits}"),
        ("`input` found the end of the input", "`input` llegó al final de la entrada"),
        ("no more lines to read", "no quedan líneas que leer"),
        ("the keyboard input was closed (Ctrl-D), or the text sent to the program has ended", "la entrada del teclado se cerró (Ctrl-D), o el texto enviado al programa se terminó"),
        ("assertion failed: {}", "aserción fallida: {}"),
        ("assertion failed", "aserción fallida"),
        ("this condition is false", "esta condición es falsa"),
        (
            r#"got:      {got}
expected: {expected}"#,
            r#"obtenido: {got}
esperado: {expected}"#,
        ),
        ("first difference: character {at}", "primera diferencia: carácter {at}"),
        ("assertion failed: the values are different", "aserción fallida: los valores son distintos"),
        (" at {path}", " en {path}"),
        ("the list{at} has {} element(s), {} expected", "la lista{at} tiene {} elemento(s), se esperaban {}"),
        ("in excess", "de más"),
        ("missing", "que faltan"),
        ("{word} from [{from}]: {}{dots}", "{word} desde [{from}]: {}{dots}"),
        ("missing field(s){at}: {}", "campo(s) que faltan{at}: {}"),
        ("field(s) not expected{at}: {}", "campo(s) inesperado(s){at}: {}"),
        (", which are of different types: {} and {}", ", que son de tipos distintos: {} y {}"),
        ("first difference at {path}: got {}, expected {}{kinds}", "primera diferencia en {path}: se obtuvo {}, se esperaba {}{kinds}"),
        ("the values are of different types: {} and {}", "los valores son de tipos distintos: {} y {}"),
        ("(no line)", "(sin línea)"),
        (
            r#"first different line: line {}
  got:      {}
  expected: {}"#,
            r#"primera línea distinta: línea {}
  obtenido: {}
  esperado: {}"#,
        ),
        ("the program stopped with `fail`", "el programa se detuvo con `fail`"),
        ("the program stopped here", "el programa se detuvo aquí"),
        ("an exit code goes from 0 to 255, not {code}", "un código de salida va de 0 a 255, no {code}"),
        ("the program stopped with exit({code})", "el programa se detuvo con exit({code})"),
        ("cannot pick a random element in an empty list", "no se puede elegir un elemento al azar en una lista vacía"),
        ("random({lo} {hi}): the minimum is larger than the maximum", "random({lo} {hi}): el mínimo es mayor que el máximo"),
        ("`{name}` of an empty list", "`{name}` de una lista vacía"),
        ("`{name}` cannot compare {} and {}", "`{name}` no puede comparar {} y {}"),
        ("cannot take the square root of a negative number ({x})", "no se puede sacar la raíz cuadrada de un número negativo ({x})"),
        ("use `sqrt(abs(x))` if you want the root of its absolute value", "usa `sqrt(abs(x))` si quieres la raíz de su valor absoluto"),
        ("cannot convert \"{s}\" to a whole number", "no se puede convertir \"{s}\" en un número entero"),
        ("if the text may not be a number, use `parse_int(t)`: it gives `Ok(n)` or `Err(...)` that you can check", "si el texto puede no ser un número, usa `parse_int(t)`: da `Ok(n)` o `Err(...)`, que puedes comprobar"),
        ("cannot convert \"{s}\" to a decimal number", "no se puede convertir \"{s}\" en un número decimal"),
        ("if the text may not be a number, use `parse_float(t)`, which gives `Ok(x)` or `Err(...)`", "si el texto puede no ser un número, usa `parse_float(t)`, que da `Ok(x)` o `Err(...)`"),
        ("`{name}` needs a number from -1 to 1, not {x}", "`{name}` necesita un número de -1 a 1, no {x}"),
        ("the logarithm only exists for positive numbers, not {x}", "el logaritmo solo existe para los números positivos, no {x}"),
        ("invalid logarithm base: {base}", "base de logaritmo no válida: {base}"),
        ("`{f}` needs a single character, but \"{s}\" has {}", "`{f}` necesita un solo carácter, pero \"{s}\" tiene {}"),
        ("`replace` cannot replace an empty text", "`replace` no puede reemplazar un texto vacío"),
        ("{n} is not the number of a character", "{n} no es el número de un carácter"),
        ("character numbers go from 0 to 1114111, except 55296 to 57343", "los números de carácter van de 0 a 1114111, salvo de 55296 a 57343"),
        ("the repeated text would be too large", "el texto repetido sería demasiado grande"),
        ("the repeated list would be too large", "la lista repetida sería demasiado grande"),
        ("this number has more than {} digits", "este número tiene más de {} cifras"),
        ("\"{s}\" is not a whole number", "\"{s}\" no es un número entero"),
        ("\"{s}\" is not a number", "\"{s}\" no es un número"),
        ("JSON, line {line}, column {column}: {msg}", "JSON, línea {line}, columna {column}: {msg}"),
        ("expected {what}, but found `{c}`", "se esperaba {what}, pero se encontró `{c}`"),
        ("expected {what}, but the text ends", "se esperaba {what}, pero el texto termina"),
        ("a value", "un valor"),
        ("the end of the text", "el final del texto"),
        ("`,` or `]`", "`,` o `]`"),
        ("`,` or `}}`", "`,` o `}}`"),
        ("a name in quotes", "un nombre entre comillas"),
        ("invalid number: JSON writes numbers like 0, -12, 3.5 or 1e-3", "número no válido: JSON escribe los números como 0, -12, 3.5 o 1e-3"),
        ("invalid escape: after `\\` comes one of \" \\ / b f n r t u", "escape no válido: después de `\\` va uno de \" \\ / b f n r t u"),
        ("a line break or a tab inside a text is written with `\\`: `\\n`, `\\t`", "un salto de línea o un tabulador dentro de un texto se escribe con `\\`: `\\n`, `\\t`"),
        ("a text is never closed: `\"` is missing", "un texto nunca se cierra: falta `\"`"),
        ("`\\u` must be followed by 4 hexadecimal digits", "`\\u` debe ir seguido de 4 cifras hexadecimales"),
        ("invalid `\\u` escape: half of a character (a surrogate) without its other half", "escape `\\u` no válido: la mitad de un carácter (un surrogate) sin su otra mitad"),
        ("`to_json` indents by 16 spaces at most, not {n}", "`to_json` sangra 16 espacios como máximo, no {n}"),
        ("the JSON text would be too large", "el texto JSON sería demasiado grande"),
        ("the values are nested too deeply to be indented: write them on one line, with `to_json(value)`", "los valores están anidados demasiado para sangrarlos: escríbelos en una línea, con `to_json(valor)`"),
        ("`to_json` cannot write {} in JSON", "`to_json` no puede escribir {} en JSON"),
        ("JSON has no infinite numbers and no NaN", "JSON no tiene números infinitos ni NaN"),
        (
            r#"a dict is written as a JSON object only when its keys are all texts, or all symbols:
turn the keys into texts first, or write `entries(dict)`"#,
            r#"un diccionario se escribe como un objeto JSON solo cuando sus claves son todas textos, o todas símbolos:
convierte primero las claves en textos, o escribe `entries(dic)`"#,
        ),
        (
            r#"JSON only holds numbers, texts, true and false, lists, records and null (`None`):
turn your value into a record first, like {{kind: "Circle" radius: r}}"#,
            r#"JSON solo contiene números, textos, true y false, listas, registros y null (`None`):
convierte primero tu valor en un registro, como {{tipo: "Circulo" radio: r}}"#,
        ),
        ("`sum` needs a list of numbers, but it contains {}", "`sum` necesita una lista de números, pero contiene {}"),
        ("`product` needs a list of numbers, but it contains {}", "`product` necesita una lista de números, pero contiene {}"),
        ("all the elements must be of the same kind: all numbers, or all texts...", "todos los elementos deben ser del mismo tipo: todos números, o todos textos..."),
        ("the result of `windows` would be too large", "el resultado de `windows` sería demasiado grande"),
        ("the function `key` must give values of the same kind for every element: all numbers, or all texts...", "la función `key` debe dar valores del mismo tipo para cada elemento: todos números, o todos textos..."),
        ("`flatten` needs a list of lists, but it contains {}", "`flatten` necesita una lista de listas, pero contiene {}"),
        ("`from_entries` needs a list of [name value] pairs, but it contains {}", "`from_entries` necesita una lista de pares [nombre valor], pero contiene {}"),
        ("each pair is a list of two elements whose name is a text, like [\"age\" 36]", "cada par es una lista de dos elementos cuyo nombre es un texto, como [\"edad\" 36]"),
        ("`unwrap` found `None`: there is no value", "`unwrap` encontró `None`: no hay ningún valor"),
        ("handle the missing value with `match`, or give a default: `unwrap_or(x default)`", "trata la falta de valor con `match`, o da un valor por defecto: `unwrap_or(x por_defecto)`"),
        ("`unwrap` found an error: {}", "`unwrap` encontró un error: {}"),
        ("handle the error with `match`, pass it on with `?`, or give a default: `unwrap_or(x default)`", "trata el error con `match`, pásalo con `?`, o da un valor por defecto: `unwrap_or(x por_defecto)`"),
        ("for a dict or a record, use `{cousin}`", "para un diccionario o un registro, usa `{cousin}`"),
        ("to read every line until the end, use `input_lines()`: it gives `Ok(list of lines)`", "para leer todas las líneas hasta el final, usa `input_lines()`: da `Ok(lista de líneas)`"),
        // crates/rythme-vm/src/check/needs.rs
        ("from how `{name}` uses `{p}`, it must be of type {kinds}", "por cómo `{name}` usa `{p}`, debe ser de tipo {kinds}"),
        ("`{name}` stops with this error, every time", "`{name}` se detiene con este error, cada vez"),
        ("here", "aquí"),
        ("in `{name}`: {label}", "en `{name}`: {label}"),
        ("`{name}` always fails with {}", "`{name}` siempre falla con {}"),
        ("fails every time", "falla cada vez"),
        ("defined here", "definida aquí"),
        ("from how `{name}` uses `{p}`, it needs: `{sig}`", "por cómo `{name}` usa `{p}`, necesita: `{sig}`"),
        // crates/rythme-vm/src/check/spaces.rs
        ("`{s} ({arg})` is two values here", "`{s} ({arg})` son dos valores aquí"),
        ("`{s}` is not called", "`{s}` no se llama"),
        ("to call `{s}`, write `{s}({arg})`, without a space", "para llamar a `{s}`, escribe `{s}({arg})`, sin espacio"),
        ("to subtract, write `{one}`", "para restar, escribe `{one}`"),
        ("for an index, write `{one}`", "para un índice, escribe `{one}`"),
        ("for a call, write `{one}`", "para una llamada, escribe `{one}`"),
        ("for a range, write `{one}`", "para un intervalo, escribe `{one}`"),
        ("`{shown}` is two values here", "`{shown}` son dos valores aquí"),
        ("a space before `{two}` separates them", "un espacio antes de `{two}` los separa"),
        ("{one}; to keep two values, separate them with a comma, like the others", "{one}; para mantener dos valores, sepáralos con una coma, como los demás"),
        ("this `-` subtracts", "este `-` resta"),
        ("written like a negative number", "escrito como un número negativo"),
        ("write a space after `-` too: `{one}`; for two values, put them in a list: `[{two}]`", "escribe también un espacio después de `-`: `{one}`; para dos valores, ponlos en una lista: `[{two}]`"),
        ("Add a space after `-`", "Añadir un espacio después de `-`"),
        ("this `[` takes an element of the value before it", "este `[` toma un elemento del valor que lo precede"),
        ("an index, written like a new list", "un índice, escrito como una lista nueva"),
        ("write the index without a space: `{one}`", "escribe el índice sin espacio: `{one}`"),
        ("Remove the space", "Quitar el espacio"),
        ("this `(` calls `{name}`", "este `(` llama a `{name}`"),
        ("a call, written like a new value", "una llamada, escrita como un valor nuevo"),
        ("write the call without a space: `{name}(...)`", "escribe la llamada sin espacio: `{name}(...)`"),
        ("`{shown}` gives two arguments: a space before `-`, `[` or `(` starts a new value; for one, write `{one}`", "`{shown}` da dos argumentos: un espacio antes de `-`, `[` o `(` empieza un valor nuevo; para uno solo, escribe `{one}`"),
        ("in a list, a record or the arguments of a call, a space before `-x`, `[` or `(` starts a new value: `[1 -2]` is two numbers, `[x - 1]` one", "en una lista, un registro o los argumentos de una llamada, un espacio antes de `-x`, `[` o `(` empieza un valor nuevo: `[1 -2]` son dos números, `[x - 1]` uno solo"),
        // crates/rythme-syntax/src/parser.rs
        ("to call `{f}`, write `{f}(...)` without a space: in a list or the arguments of a call, a space before `(` starts a new value", "para llamar a `{f}`, escribe `{f}(...)` sin espacio: en una lista o los argumentos de una llamada, un espacio antes de `(` empieza un valor nuevo"),
        // crates/rythme-vm/src/check/assign.rs
        ("`{s}` is a function: it keeps its value", "`{s}` es una función: conserva su valor"),
        ("given another value here", "recibe otro valor aquí"),
        ("defined as a function here", "definida como función aquí"),
        ("choose another name for this value", "elige otro nombre para este valor"),
        ("`{s}` is defined outside of this test, which cannot change it", "`{s}` está definido fuera de esta prueba, que no puede cambiarlo"),
        ("`{s}` is defined outside of this function, which cannot change it", "`{s}` está definido fuera de esta función, que no puede cambiarlo"),
        ("changed here", "cambiado aquí"),
        (
            r#"a test has its own names, so that tests do not depend on each other: give this value another name, like
  new_{s} = ..."#,
            r#"una prueba tiene sus propios nombres, para que las pruebas no dependan unas de otras: da otro nombre a este valor, como
  nuevo_{s} = ..."#,
        ),
        (
            r#"a function gives the new value back, and the code that calls it keeps it:
  {s} = f({s})
A loop (`for`, `while`) does change the names of the code it is in."#,
            r#"una función devuelve el valor nuevo, y el código que la llama lo conserva:
  {s} = f({s})
Un bucle (`for`, `while`) sí cambia los nombres del código en el que está."#,
        ),
        // crates/rythme-vm/src/check/indent.rs
        ("this line is not in the `else`", "esta línea no está en el `else`"),
        ("runs in every case, after the `if`", "se ejecuta en todos los casos, después del `if`"),
        ("this `if` has no `end`", "este `if` no tiene `end`"),
        ("to put it in the `else`, add `end` after the last line of the `if`; otherwise, align it with the `if`", "para ponerla en el `else`, añade `end` después de la última línea del `if`; si no, alinéala con el `if`"),
        // crates/rythme-vm/src/check/lost.rs
        ("to read a path that may be missing, write `dig({root} [{path}])`: it gives `Some(value)` or `None`", "para leer una ruta que puede faltar, escribe `dig({root} [{path}])`: da `Some(valor)` o `None`"),
        ("`main` is never called", "nunca se llama a `main`"),
        (
            r#"a program runs its lines from top to bottom, and does not call `main` by itself: add a last line
  {call}"#,
            r#"un programa ejecuta sus líneas de arriba abajo, y no llama a `main` por sí solo: añade una última línea
  {call}"#,
        ),
        ("if `{s}` fails, nothing says so", "si `{s}` falla, no te enterarás"),
        ("this may give an `Err(...)`, which is lost", "esto puede dar un `Err(...)`, que se pierde"),
        ("the error may come from here", "el error puede venir de aquí"),
        (
            r#"to stop the program with the reason, make the last line of `{s}` an `Ok(...)` (`Ok(())` if it has nothing to give), then write:
  unwrap({call})"#,
            r#"para detener el programa diciendo por qué, haz que la última línea de `{s}` sea un `Ok(...)` (`Ok(())` si no tiene nada que dar), y luego escribe:
  unwrap({call})"#,
        ),
        (
            r#"to stop the program with the reason, write:
  unwrap({call})
To go on, handle both cases with `match`; to ignore an error on purpose: `_ = {call}`"#,
            r#"para detener el programa diciendo por qué, escribe:
  unwrap({call})
Para continuar, trata los dos casos con `match`; para ignorar un error a propósito: `_ = {call}`"#,
        ),
        ("the task of `{s}` is never awaited", "nunca se espera la tarea de `{s}`"),
        ("stopped if the program ends first, and its error is lost", "se detiene si el programa termina antes, y su error se pierde"),
        (
            r#"to wait until it is done, write:
  {call}
To leave it alone on purpose: `_ = ...`"#,
            r#"para esperar a que termine, escribe:
  {call}
Para dejarla sola a propósito: `_ = ...`"#,
        ),
        ("`{s}` is a function: to call it, write `{call}`", "`{s}` es una función: para llamarla, escribe `{call}`"),
        ("this line does nothing", "esta línea no hace nada"),
        (
            r#"a function cannot change a `{s}` defined outside of it: make the new value the last line of `{f}`, and keep it where you call it:
  {s} = {call}"#,
            r#"una función no puede cambiar el `{s}` de fuera: haz que el valor nuevo sea la última línea de `{f}`, y guárdalo donde la llamas:
  {s} = {call}"#,
        ),
        ("this `{s}` is a new name of the function, and nothing uses it", "este `{s}` es un nombre nuevo, propio de la función, y nada lo usa"),
        ("this `{s}` stays as it is", "este `{s}` se queda como está"),
        ("the new value of `{s}` is lost when the function ends", "el valor nuevo de `{s}` se pierde cuando termina la función"),
        (
            r#"to give it back, add a last line to the function, just before its `end`:
  {s}"#,
            r#"para devolverlo, añade una última línea a la función, justo antes de su `end`:
  {s}"#,
        ),
        ("`{s}` never gives `{wrap}(...)`", "`{s}` nunca da `{wrap}(...)`"),
        ("this gives the value alone: {ty}", "esto da el valor a secas: {ty}"),
        ("`{wrap}(...)` is expected here", "aquí se espera `{wrap}(...)`"),
        (
            r#"a function that uses `?` gives its own value in `{wrap}(...)`:
  {wrap}({last})"#,
            r#"una función que usa `?` da su propio valor dentro de `{wrap}(...)`:
  {wrap}({last})"#,
        ),
        ("this `return` leaves only this `fn`, and `each` ignores its value", "este `return` solo sale de esta `fn`, y `each` ignora su valor"),
        ("in a loop, `return` leaves the whole function: `for {name} in {list} do ... end`", "en un bucle, `return` sale de toda la función: `for {name} in {list} do ... end`"),
        ("to go on to the next element, write `return` alone", "para pasar al elemento siguiente, escribe `return` a solas"),
        ("`{a}..{b}` is empty: this loop never runs", "`{a}..{b}` está vacío: este bucle nunca se ejecuta"),
        ("{a} is more than {b}", "{a} es mayor que {b}"),
        ("to count down, write `for {name} in reverse({b}..{a}) do`", "para contar hacia atrás, escribe `for {name} in reverse({b}..{a}) do`"),
        ("in a text, `{{{n}}}` inserts the value {n}", "en un texto, `{{{n}}}` inserta el valor {n}"),
        ("the regex gets `{n}`", "la regex recibe `{n}`"),
        ("to repeat {n} times in a regex, write `\\{{{n}\\}}`", "para repetir {n} veces en una regex, escribe `\\{{{n}\\}}`"),
        // crates/rythme-vm/src/check.rs
        ("to change `{s}`, write `{s} {sign} {value}`", "para cambiar `{s}`, escribe `{s} {sign} {value}`"),
        ("the `+` comes first here and gives a text: put the calculation between parentheses, `{a} + ({b} - {r})`", "aquí el `+` se hace primero y da un texto: pon el cálculo entre paréntesis, `{a} + ({b} - {r})`"),
        ("`{builtin}` wants a function: `fn({param}) = {body}`", "`{builtin}` quiere una función: `fn({param}) = {body}`"),
        ("`{s} [...]` is read as an index, not as a call", "`{s} [...]` se lee como un índice, no como una llamada"),
        ("to call `{s}`, put its argument in parentheses: `{s}([...])`; for an index, write `{s}[...]` without a space", "para llamar a `{s}`, pon su argumento entre paréntesis: `{s}([...])`; para un índice, escribe `{s}[...]` sin espacio"),
        ("`{s} -...` is read as a subtraction, not as a call", "`{s} -...` se lee como una resta, no como una llamada"),
        ("to call `{s}`, put its argument in parentheses: `{s}(-x)`; for a subtraction, write `{s} - x`", "para llamar a `{s}`, pon su argumento entre paréntesis: `{s}(-x)`; para una resta, escribe `{s} - x`"),
        ("`{s}` is not a value here", "`{s}` no es un valor aquí"),
        ("`{s}` is a function here", "`{s}` es una función aquí"),
        ("because `{s}` is given a value here", "porque `{s}` recibe un valor aquí"),
        ("a call without parentheses, like `{s} [1 2]` or `{s} -1`, is read so only when the file never gives `{s}` a value", "una llamada sin paréntesis, como `{s} [1 2]` o `{s} -1`, solo se lee así cuando el archivo nunca da un valor a `{s}`"),
        ("the type `{name}` is part of Rythme", "el tipo `{name}` forma parte de Rythme"),
        ("give your type another name", "da otro nombre a tu tipo"),
        ("the type `{}` is already defined", "el tipo `{}` ya está definido"),
        ("first defined here", "definido por primera vez aquí"),
        ("give it another name", "dale otro nombre"),
        ("the field `{f}` appears twice in `{}`", "el campo `{f}` aparece dos veces en `{}`"),
        ("`{s}` is already the name of the file `{file}`", "`{s}` ya es el nombre del archivo `{file}`"),
        ("choose another name here, or give the file another one: `use ... as other_name`", "elige otro nombre aquí, o da otro al archivo: `use ... as otro_nombre`"),
        ("`{s}` is already defined", "`{s}` ya está definido"),
        ("defined again here", "definido de nuevo aquí"),
        ("a constructor belongs to a single type: rename one of them", "un constructor pertenece a un solo tipo: cambia el nombre de uno de los dos"),
        ("choose another name for one of them", "elige otro nombre para uno de los dos"),
        ("to give several definitions to a function (one per case), write them one right after the other", "para dar varias definiciones a una función (una por caso), escríbelas una justo después de la otra"),
        ("`{s}` hides the built-in function `{s}`", "`{s}` oculta la función integrada `{s}`"),
        ("`{s}` hides the built-in value `{s}`", "`{s}` oculta el valor integrado `{s}`"),
        ("in this file, `{s}` will now mean your definition; choose another name to keep the built-in one", "en este archivo, `{s}` significará ahora tu definición; elige otro nombre para conservar la integrada"),
        ("`{s}` is part of Rythme", "`{s}` forma parte de Rythme"),
        ("choose another name", "elige otro nombre"),
        ("the result of `{name}` is lost", "el resultado de `{name}` se pierde"),
        ("this value is lost", "este valor se pierde"),
        (
            r#"`{sig}` gives a new value, and changes nothing: `{name}` stays as it is.
To change `{name}`, give it the new value:
  {name} = {call}"#,
            r#"`{sig}` da un valor nuevo, y no cambia nada: `{name}` se queda como está.
Para cambiar `{name}`, dale el valor nuevo:
  {name} = {call}"#,
        ),
        (
            r#"`{sig}` gives a new value, and changes nothing.
To keep it, give it a name: `new = {sig}`"#,
            r#"`{sig}` da un valor nuevo, y no cambia nada.
Para conservarlo, dale un nombre: `nuevo = {sig}`"#,
        ),
        ("this test can never fail", "esta prueba nunca puede fallar"),
        ("its result, {}, is never compared with what is expected", "su resultado, {}, nunca se compara con lo esperado"),
        (
            r#"a test fails only when it stops with an error, or ends with `false`, `None` or `Err(...)`;
nothing in this one can"#,
            r#"una prueba solo falla cuando se detiene con un error, o termina con `false`, `None` o `Err(...)`;
nada en esta puede hacerlo"#,
        ),
        ("compare the result with what you expect: `assert_eq(actual expected)`", "compara el resultado con lo que esperas: `assert_eq(obtenido esperado)`"),
        ("remove `{name}` from the pattern, or write `{name}: _{name}` if this is on purpose", "quita `{name}` del patrón, o escribe `{name}: _{name}` si es a propósito"),
        ("remove it, or name it `_{name}` if this is on purpose", "quítalo, o llámalo `_{name}` si es a propósito"),
        ("`{name}` is never used", "`{name}` nunca se usa"),
        ("`{s}` appears twice in this pattern", "`{s}` aparece dos veces en este patrón"),
        ("first here", "la primera vez aquí"),
        ("use two different names, then compare them with `==` in a condition: `[a b] if a == b -> ...`", "usa dos nombres distintos, y luego compáralos con `==` en una condición: `[a b] if a == b -> ...`"),
        ("`{s}` is used before being defined", "`{s}` se usa antes de definirse"),
        ("used here", "usado aquí"),
        ("defined later, here", "definido más adelante, aquí"),
        ("move the definition above this line", "mueve la definición por encima de esta línea"),
        ("`{s}` is the name of the file `{file}`, not a value", "`{s}` es el nombre del archivo `{file}`, no un valor"),
        ("write `{s}.` and the name of one of its definitions, like `{s}.{example}`", "escribe `{s}.` y el nombre de una de sus definiciones, como `{s}.{example}`"),
        ("`{x}` is private to the file `{file}`", "`{x}` es privado del archivo `{file}`"),
        ("private", "privado"),
        ("a name starting with `_` can only be used in its own file", "un nombre que empieza por `_` solo se puede usar en su propio archivo"),
        ("to use it from other files, rename it without `_` in `{file}`", "para usarlo desde otros archivos, quítale el `_` en `{file}`"),
        ("the file `{file}` has no `{x}`", "el archivo `{file}` no tiene `{x}`"),
        ("`{m}.{x}?` is a function of `{file}`, but without `(` right after it, `?` is the operator: call it, `{m}.{x}?(...)`, or give it as `fn(v) = {m}.{x}?(v)`", "`{m}.{x}?` es una función de `{file}`, pero sin `(` justo después, `?` es el operador: llámala, `{m}.{x}?(...)`, o pásala como `fn(v) = {m}.{x}?(v)`"),
        ("not in `{file}`", "no está en `{file}`"),
        ("did you mean `{m}.{best}`?", "¿quisiste decir `{m}.{best}`?"),
        ("`{file}` defines nothing that other files can use", "`{file}` no define nada que otros archivos puedan usar"),
        ("`{file}` gives: {}{more}", "`{file}` da: {}{more}"),
        ("`{name}` is private to the file `{file}`", "`{name}` es privado del archivo `{file}`"),
        ("unknown name `{name}`", "nombre desconocido `{name}`"),
        ("not defined here", "no definido aquí"),
        ("`{name}` is defined in `{file}`: write `{m}.{name}`", "`{name}` está definido en `{file}`: escribe `{m}.{name}`"),
        ("`{name}` is defined in `{file}`: add `use {stem}` at the top of the file, then write `{stem}.{name}`", "`{name}` está definido en `{file}`: añade `use {stem}` al principio del archivo, y luego escribe `{stem}.{name}`"),
        ("not defined", "no definido"),
        ("defined here, further down", "definido aquí, más abajo"),
        ("in a block, a function can be used only after it, unless they are written one after the other with nothing between them: move `{name}` up, next to the function that uses it", "en un bloque, una función solo se puede usar después de ella, salvo si están escritas una tras otra sin nada entre ellas: sube `{name}`, junto a la función que la usa"),
        ("in a block, a name can be used only after the line that defines it: move `{name} = ...` up", "en un bloque, un nombre solo se puede usar después de la línea que lo define: sube `{name} = ...`"),
        ("did you mean `{best}`?", "¿quisiste decir `{best}`?"),
        ("to create your own kind of value, define a type: `type Name = {name}(field) | Other`", "para crear tu propio tipo de valor, define un tipo: `type Nombre = {name}(campo) | Otro`"),
        ("define it before using it: `{name} = ...` or `fn {name}(...) = ...`", "defínelo antes de usarlo: `{name} = ...` o `fn {name}(...) = ...`"),
        ("this definition of `{name}` can never be used", "esta definición de `{name}` nunca se puede usar"),
        ("this definition already accepts every argument", "esta definición ya acepta cualquier argumento"),
        ("definitions are tried in order: put the most general one last", "las definiciones se prueban en orden: pon la más general al final"),
        ("this definition already accepts these arguments", "esta definición ya acepta estos argumentos"),
        ("definitions are tried in order: remove this one, or change its patterns", "las definiciones se prueban en orden: quita esta, o cambia sus patrones"),
        ("this function receives {}, which never matches this pattern", "esta función recibe {}, que nunca encaja con este patrón"),
        ("never matches", "nunca encaja"),
        ("`{name}` does not handle every possible argument", "`{name}` no trata todos los argumentos posibles"),
        ("not handled: {}", "sin tratar: {}"),
        ("add a definition for it, like `fn {name}({}) = ...`", "añade una definición para ese caso, como `fn {name}({}) = ...`"),
        ("the value {} does not match this pattern", "el valor {} no encaja con este patrón"),
        ("a value of type {} never matches this pattern", "un valor de tipo {} nunca encaja con este patrón"),
        ("`_` can only be used in patterns", "`_` solo se puede usar en los patrones"),
        ("`_` means \"anything, ignored\"; give the value a real name to use it", "`_` significa «cualquier cosa, ignorada»; da un nombre de verdad al valor para usarlo"),
        ("`?` can only be used inside a function", "`?` solo se puede usar dentro de una función"),
        ("outside of a function, handle the value with `match` or `unwrap_or`", "fuera de una función, trata el valor con `match` o `unwrap_or`"),
        ("`?` needs an Option or a Result, but got {}", "`?` necesita una Option o un Result, pero recibió {}"),
        ("`?` takes the value out of `Some(x)` / `Ok(x)`, and returns `None` / `Err(e)` from the current function", "`?` saca el valor de `Some(x)` / `Ok(x)`, y devuelve `None` / `Err(e)` desde la función actual"),
        ("the field `{k}` appears twice", "el campo `{k}` aparece dos veces"),
        ("`..` expects {expected} here, but got {}", "`..` espera {expected} aquí, pero recibió {}"),
        ("this value is not a function", "este valor no es una función"),
        ("cannot be called", "no se puede llamar"),
        ("to multiply, write `*` explicitly: `2 * (x + 1)`", "para multiplicar, escribe `*` explícitamente: `2 * (x + 1)`"),
        ("to take one element, use brackets: `x[0]`; between two values, a `,` may be missing", "para tomar un elemento, usa corchetes: `x[0]`; entre dos valores, quizá falte una `,`"),
        ("to read a field, use a dot: `person.name`", "para leer un campo, usa un punto: `persona.nombre`"),
        ("`{s}` is not a function", "`{s}` no es una función"),
        ("`{s}` is {}", "`{s}` es {}"),
        ("returns {returned}", "devuelve {returned}"),
        ("this assertion always fails: {a} and {b} are never equal", "esta aserción siempre falla: {a} y {b} nunca son iguales"),
        (
            r#"one value is inside an Option or a Result: compare it with `Some(...)` or `Ok(...)`,
like `assert_eq(parse_int("3") Ok(3))`"#,
            r#"uno de los valores está dentro de una Option o un Result: compáralo con `Some(...)` u `Ok(...)`,
como `assert_eq(parse_int("3") Ok(3))`"#,
        ),
        ("values of different kinds are never equal: Rythme never converts values to compare them", "los valores de tipos distintos nunca son iguales: Rythme nunca convierte los valores para compararlos"),
        ("these are two different types named `{name}`, defined in two files: their values are never equal", "son dos tipos diferentes llamados `{name}`, definidos en dos archivos: sus valores nunca son iguales"),
        ("a constructor, shown as `<constructor ...>`", "un constructor, mostrado como `<constructor ...>`"),
        ("a function, shown as `<fn ...>`", "una función, mostrada como `<fn ...>`"),
        ("this shows a function, not a value", "esto muestra una función, no un valor"),
        ("to show what it gives, call it: `{call}`", "para mostrar lo que da, llámala: `{call}`"),
        ("no definition of `{name}` accepts these arguments: {name}({})", "ninguna definición de `{name}` acepta estos argumentos: {name}({})"),
        ("called here", "llamada aquí"),
        ("does not match", "no encaja"),
        ("add a definition that handles this case, for example one that ends with a plain name or `_`", "añade una definición que trate este caso, por ejemplo una que termine con un simple nombre o `_`"),
        ("the field `{name}` is not a function", "el campo `{name}` no es una función"),
        ("`{name}` is {}", "`{name}` es {}"),
        ("to read the field, write it without parentheses: `.{name}`", "para leer el campo, escríbelo sin paréntesis: `.{name}`"),
        ("there is no function named `{shown}`", "no existe ninguna función llamada `{shown}`"),
        ("`value.{shown}(...)` calls `{shown}(value ...)`, or the field `{shown}` of a record", "`valor.{shown}(...)` llama a `{shown}(valor ...)`, o al campo `{shown}` de un registro"),
        ("`{name}` is a value, not a function", "`{name}` es un valor, no una función"),
        ("write `{name}` without parentheses", "escribe `{name}` sin paréntesis"),
        ("this record has no field `{name}`", "este registro no tiene el campo `{name}`"),
        ("unknown field", "campo desconocido"),
        ("the record is empty: {{}}", "el registro está vacío: {{}}"),
        ("its fields are: {}", "sus campos son: {}"),
        ("to get an Option instead of an error, use `get(record \"{name}\")`", "para obtener una Option en vez de un error, usa `get(registro \"{name}\")`"),
        ("{} has no fields", "{} no tiene campos"),
        ("no field `{name}` here", "no hay ningún campo `{name}` aquí"),
        ("did you mean `.{best}`? (`value.{best}` calls `{best}(value)`)", "¿quisiste decir `.{best}`? (`valor.{best}` llama a `{best}(valor)`)"),
        ("did you mean `.{best}`? (a field of this record)", "¿quisiste decir `.{best}`? (un campo de este registro)"),
        ("`{c}` has no field `{name}`", "`{c}` no tiene el campo `{name}`"),
        ("no variant of `{tn}` has a field `{name}`", "ninguna variante de `{tn}` tiene el campo `{name}`"),
        ("`{c}` has no fields", "`{c}` no tiene campos"),
        ("the fields of `{c}` are: {}", "los campos de `{c}` son: {}"),
        ("the variants of `{tn}` have no fields", "las variantes de `{tn}` no tienen campos"),
        ("their fields are: {}", "sus campos son: {}"),
        ("a value of type `{tn}` may be another variant: use `match` to handle each case", "un valor del tipo `{tn}` puede ser otra variante: usa `match` para tratar cada caso"),
        ("cannot use `[...]` on {}", "no se puede usar `[...]` con {}"),
        ("`[...]` works on lists, texts, records and dicts", "`[...]` funciona con las listas, los textos, los registros y los diccionarios"),
        ("an index must be a whole number (Int), but got {}", "un índice debe ser un número entero (Int), pero recibió {}"),
        ("the name of a field must be a text, but got {}", "el nombre de un campo debe ser un texto, pero recibió {}"),
        ("read a field with `record[\"name\"]` or `record.name`", "lee un campo con `registro[\"nombre\"]` o `registro.nombre`"),
        ("this record has no field `{k}`", "este registro no tiene el campo `{k}`"),
        ("use `get(record key)` to receive an Option instead", "usa `get(registro clave)` para recibir una Option en su lugar"),
        ("{} and {}", "{} y {}"),
        ("a range needs whole numbers, but got {got}", "un intervalo necesita números enteros, pero recibió {got}"),
        ("example: `1..10` is the list of the numbers from 1 to 10", "ejemplo: `1..10` es la lista de los números del 1 al 10"),
        ("cannot use `-` on {}", "no se puede usar `-` con {}"),
        ("a condition must be `true` or `false`, but this is {}", "una condición debe ser `true` o `false`, pero esto es {}"),
        ("not a Bool", "no es un Bool"),
        ("compare it explicitly, for example `x != 0` or `x > 0`", "compáralo explícitamente, por ejemplo `x != 0` o `x > 0`"),
        ("to test if it is empty, use `is_empty(x)` or `not is_empty(x)`", "para comprobar si está vacío, usa `is_empty(x)` o `not is_empty(x)`"),
        ("use `is_some(x)`, `is_ok(x)`, or `match` to look inside", "usa `is_some(x)`, `is_ok(x)`, o `match` para mirar dentro"),
        ("cannot use `{sym}` with {ln} and {rn}", "no se puede usar `{sym}` con {ln} y {rn}"),
        ("cannot use `{sym}` with {ln}", "no se puede usar `{sym}` con {ln}"),
        ("cannot use `{sym}` with {rn}", "no se puede usar `{sym}` con {rn}"),
        ("`{name} -x` subtracts here; to call `{name}`, write `{name}(-x)`", "`{name} -x` resta aquí; para llamar a `{name}`, escribe `{name}(-x)`"),
        ("to join two sets or two dicts, use `union(a b)`; to take one away from the other, `difference(a b)`", "para unir dos conjuntos o dos diccionarios, usa `union(a b)`; para quitar uno del otro, `difference(a b)`"),
        (
            r#"to build a text with a value inside, use braces: "total: {{x}}"
or convert the value first: text(x)"#,
            r#"para construir un texto con un valor dentro, usa llaves: "total: {{x}}"
o convierte antes el valor: text(x)"#,
        ),
        ("to add one element to a list, use `push(list x)` or `[..list x]`", "para añadir un elemento a una lista, usa `push(lista x)` o `[..lista x]`"),
        ("to repeat a text or a list, use `repeat(x n)`", "para repetir un texto o una lista, usa `repeat(x n)`"),
        ("convert the text to a number first, with `int(t)` or `float(t)`", "convierte antes el texto en número, con `int(t)` o `float(t)`"),
        ("only values of the same kind can be compared", "solo se pueden comparar valores del mismo tipo"),
        ("this comparison is always false: {ln} and {rn} are never equal", "esta comparación siempre es falsa: {ln} y {rn} nunca son iguales"),
        ("this comparison is always true: {ln} and {rn} are never equal", "esta comparación siempre es verdadera: {ln} y {rn} nunca son iguales"),
        ("to look inside an Option, use `match`, `unwrap_or(x default)` or `is_some(x)`", "para mirar dentro de una Option, usa `match`, `unwrap_or(x por_defecto)` o `is_some(x)`"),
        ("Rythme never converts values to compare them: convert one side first, with `text(x)` or `int(t)`", "Rythme nunca convierte los valores para compararlos: convierte antes uno de los lados, con `text(x)` o `int(t)`"),
        ("this case can never be reached", "este caso nunca se puede alcanzar"),
        ("this case already handles everything", "este caso ya lo trata todo"),
        ("cases are tried in order: put `_` last", "los casos se prueban en orden: pon `_` al final"),
        ("this case already handles these values", "este caso ya trata estos valores"),
        ("a value goes to the first case that fits: remove this case, or change it", "un valor va al primer caso que le encaja: quita este caso, o cámbialo"),
        ("no case of this `match` handles {}", "ningún caso de este `match` trata {}"),
        ("this value", "este valor"),
        ("add a case for this value, or a last case `_ -> ...` that handles everything else", "añade un caso para este valor, o un último caso `_ -> ...` que trate todo lo demás"),
        ("this `match` does not handle every case", "este `match` no trata todos los casos"),
        ("add a last case `_ -> ...` for all the other values", "añade un último caso `_ -> ...` para todos los demás valores"),
        ("add the missing cases, like `{} -> ...`, or a last case `_ -> ...`", "añade los casos que faltan, como `{} -> ...`, o un último caso `_ -> ...`"),
        ("unknown constructor `{n}`", "constructor desconocido `{n}`"),
        ("constructors are defined with `type`: `type Name = {n}(field) | Other`", "los constructores se definen con `type`: `type Nombre = {n}(campo) | Otro`"),
        ("`{name}` has {} field(s), but this pattern gives {}", "`{name}` tiene {} campo(s), pero este patrón da {}"),
        ("write it like `{example}`", "escríbelo como `{example}`"),
        ("this range never matches", "este intervalo nunca encaja"),
        ("no number goes from {lo} up to {hi}", "ningún número va de {lo} hasta {hi}"),
        ("a range goes from the smaller number to the larger one: `{hi}..{lo}`", "un intervalo va del número más pequeño al más grande: `{hi}..{lo}`"),
        ("patterns joined with `|` cannot give names (here `{s}`)", "los patrones unidos con `|` no pueden dar nombres (aquí `{s}`)"),
        ("write separate cases instead", "escribe casos separados en su lugar"),
        ("handles some of these numbers", "trata una parte de estos números"),
        ("together, the cases before it already handle all its numbers: remove it, or change it", "juntos, los casos anteriores ya tratan todos sus números: quítalo, o cámbialo"),
        ("these ranges overlap", "estos intervalos se solapan"),
        ("{both} is also here", "{both} también está aquí"),
        ("{both} goes here, the first that fits", "{both} va aquí, al primero que encaja"),
        ("both ends of a range are included: make the ranges follow each other without overlapping, like `0..9` then `10..19`", "los dos extremos de un intervalo están incluidos: haz que los intervalos se sigan sin solaparse, como `0..9` y luego `10..19`"),
        ("use `match` to handle the different possible shapes of a value", "usa `match` para tratar las distintas formas posibles de un valor"),
        ("a value of type {}", "un valor de tipo {}"),
        ("this line computes a value but does nothing with it", "esta línea calcula un valor pero no hace nada con él"),
        (
            r#"a line that starts with `-` is a new statement. To continue the line above,
end that line with `-` instead:
  total = price -
    discount"#,
            r#"una línea que empieza por `-` es una instrucción nueva. Para continuar la línea de arriba,
termina mejor esa línea con `-`:
  total = precio -
    descuento"#,
        ),
        (
            r#"to keep the value, give it a name: `result = ...`; to show it: `print(...)`.
Alone on its line, `x + 1` computes a result that nothing keeps."#,
            r#"para conservar el valor, dale un nombre: `resultado = ...`; para mostrarlo: `print(...)`.
Por sí sola, la línea `x + 1` calcula un resultado que nada conserva."#,
        ),
        ("this is a task, the call of an `async fn`: write `await` before it to use its result, like `await total(x) + 1`", "esto es una tarea, la llamada de una `async fn`: escribe `await` delante para usar su resultado, como `await total(x) + 1`"),
        ("this `if` has no `else`", "este `if` no tiene `else`"),
        ("this value is only given in one case", "este valor solo se da en un caso"),
        ("in this `if`", "en este `if`"),
        (
            r#"to give a value, `if` needs both cases:
  if age >= 18 then "adult" else "minor""#,
            r#"para dar un valor, `if` necesita los dos casos:
  if edad >= 18 then "adulto" else "menor""#,
        ),
        ("`return` can only be used inside a function", "`return` solo se puede usar dentro de una función"),
        ("outside of a function, the code runs to its last line: put what follows in an `if`", "fuera de una función, el código se ejecuta hasta su última línea: pon lo que sigue en un `if`"),
        ("add `use {s}` at the top of the file: `{x}` is defined in `{file}`, in this folder", "añade `use {s}` al principio del archivo: `{x}` está definido en `{file}`, en esta carpeta"),
        ("a name of this loop only", "un nombre solo de este bucle"),
        (
            r#"to keep the last `{name}`, give another name a first value before the loop, like `last_{name} = {first}`,
then write `last_{name} = {name}` in the loop"#,
            r#"para conservar el último `{name}`, da un primer valor a otro nombre antes del bucle, como `ultimo_{name} = {first}`,
y luego escribe `ultimo_{name} = {name}` en el bucle"#,
        ),
        (
            r#"after the block, `{s}` is the built-in function again. To keep a value, give another name a first value before the block, like
  my_{s} = ..."#,
            r#"después del bloque, `{s}` vuelve a ser la función integrada. Para conservar un valor, da un primer valor a otro nombre antes del bloque, como
  mi_{s} = ..."#,
        ),
        (
            r#"`{s}` is a built-in function: first give a value to a name of your own, like
  my_{s} = {first}"#,
            r#"`{s}` es una función integrada: da antes un primer valor a un nombre tuyo, como
  mi_{s} = {first}"#,
        ),
        ("here, it gets a value of type {}", "esto le da un valor de tipo {}"),
        ("{low}_value", "valor_{low}"),
        ("`{shown}` cannot name a value: it starts with a capital letter", "`{shown}` no puede ser el nombre de un valor: empieza por mayúscula"),
        ("a capital letter", "una mayúscula"),
        ("a name for a value starts with a small letter: `{low} = {value}` (capitals are for types and their cases)", "el nombre de un valor empieza por minúscula: `{low} = {value}` (las mayúsculas son para los tipos y sus casos)"),
        ("did you mean `{best}`? (capital and small letters are different)", "¿quisiste decir `{best}`? (las mayúsculas y las minúsculas son distintas)"),
        ("if it is a text, write it between quotes: `\"{name}\"`", "si es un texto, escríbelo entre comillas: `\"{name}\"`"),
        // crates/rythme-base/src/diagnostic.rs
        ("error", "error"),
        ("warning", "advertencia"),
        ("help", "ayuda"),
        ("note", "nota"),
        ("call trace (most recent first):", "llamadas en curso (la más reciente primero):"),
        ("an anonymous function", "una función anónima"),
        ("in", "en"),
        ("called at", "llamada en"),
        ("and {} more calls", "y {} llamadas más"),
        ("more about this error: `rythme explain {}`", "más sobre este error: `rythme explain {}`"),
        // src/doc.rs
        ("`{a}` needs a file name, like `rythme doc geometry.ry --out geometry.html`", "`{a}` necesita un nombre de archivo, como `rythme doc geometria.ry --out geometria.html`"),
        ("unknown option `{o}` for `rythme doc`", "opción desconocida `{o}` para `rythme doc`"),
        (
            r#"
did you mean `{best}`?"#,
            r#"
¿quisiste decir `{best}`?"#,
        ),
        (
            r#"
see `rythme help doc`"#,
            r#"
consulta `rythme help doc`"#,
        ),
        (
            r#"which files? Example: rythme doc geometry.ry
  a folder documents all its .ry files: rythme doc .
  --html writes one HTML page instead of Markdown
  --out FILE writes to a file (a name ending with .html gives HTML)
see `rythme help doc`"#,
            r#"¿qué archivos? Ejemplo: rythme doc geometria.ry
  una carpeta documenta todos sus archivos .ry: rythme doc .
  --html escribe una página HTML en vez de Markdown
  --out ARCHIVO escribe en un archivo (un nombre que termina en .html da HTML)
consulta `rythme help doc`"#,
        ),
        ("no .ry file in `{target}`", "ningún archivo .ry en `{target}`"),
        ("Documentation of {one}", "Documentación de {one}"),
        ("Documentation", "Documentación"),
        ("written: {file}", "escrito: {file}"),
        ("cannot write the file `{file}`: {e}", "no se puede escribir el archivo `{file}`: {e}"),
        ("Types", "Tipos"),
        ("Functions", "Funciones"),
        ("Values", "Valores"),
        ("Tests", "Pruebas"),
        ("Uses", "Usa"),
        ("Contents", "Índice"),
        ("Built-in functions mentioned", "Funciones integradas citadas"),
        ("Example", "Ejemplo"),
        ("Nothing public to document.", "Nada público que documentar."),
        ("Documentation written by `rythme doc`", "Documentación escrita por `rythme doc`"),
        ("Example:", "Ejemplo:"),
        (" as {open}{n}{close}", " con el nombre {open}{n}{close}"),
        (": ", ": "),
        // src/driver.rs
        ("`{shown}` is a folder, not a file", "`{shown}` es una carpeta, no un archivo"),
        ("give a file inside it, like {}", "da un archivo que esté dentro, como {}"),
        ("file `{shown}` not found", "archivo `{shown}` no encontrado"),
        ("no permission to read the file `{shown}`", "no hay permiso para leer el archivo `{shown}`"),
        ("cannot read the file `{shown}`: {e}", "no se puede leer el archivo `{shown}`: {e}"),
        ("the file `{shown}` is not text in the UTF-8 encoding (unexpected byte on line {line})", "el archivo `{shown}` no es texto en la codificación UTF-8 (byte inesperado en la línea {line})"),
        ("it looks like it was saved in UTF-16", "parece que se guardó en UTF-16"),
        ("save it again with the UTF-8 encoding (most editors have it in \"Save as\" or in the status bar)", "guárdalo de nuevo con la codificación UTF-8 (la mayoría de los editores lo ofrecen en «Guardar como» o en la barra de estado)"),
        ("(`{name}` now has {n} definitions, tried in order; :reset to start again)", "(`{name}` tiene ahora {n} definiciones, probadas en orden; :reset para empezar de nuevo)"),
        ("file `{p}` not found", "archivo `{p}` no encontrado"),
        ("looked for: {}", "se buscó: {}"),
        ("the Rythme files there are: {}{more}", "los archivos de Rythme de esa carpeta son: {}{more}"),
        ("the path is relative to the folder of the file that contains `use`", "la ruta es relativa a la carpeta del archivo que contiene `use`"),
        ("`{p}` uses itself", "`{p}` se usa a sí mismo"),
        ("`{last}` and `{first}` use each other", "`{last}` y `{first}` se usan el uno al otro"),
        ("the circle: {}", "el círculo: {}"),
        ("files cannot use each other: move what both need into a third file, used by both", "los archivos no pueden usarse el uno al otro: mueve lo que ambos necesitan a un tercer archivo, usado por los dos"),
        ("the name `{n}` is given to two files: `{first}` and `{second}`", "el nombre `{n}` se da a dos archivos: `{first}` y `{second}`"),
        ("give this one another name: `use ... as other_name`", "da otro nombre a este: `use ... as otro_nombre`"),
        ("`{s}` is defined by two used files: `{first}` and `{second}`", "`{s}` está definido en dos archivos usados: `{first}` y `{second}`"),
        ("use the files with their names, without quotes, and write which one you mean: `use geometry`, then `geometry.{s}`", "usa los archivos por su nombre, sin comillas, y escribe a cuál te refieres: `use geometria`, y luego `geometria.{s}`"),
        ("(read again after a change: {files})", "(leído de nuevo después de un cambio: {files})"),
        ("(the old version is kept: {files})", "(se conserva la versión anterior: {files})"),
        ("this file is elsewhere: write `{right}`", "este archivo está en otro sitio: escribe `{right}`"),
        // src/exercise.rs
        ("which exercise? Example: rythme exercise start 1   (`rythme exercise list` shows them all)", "¿qué ejercicio? Ejemplo: rythme exercise start 1   (`rythme exercise list` los muestra todos)"),
        ("which file? Example: rythme exercise check 01-values.ry", "¿qué archivo? Ejemplo: rythme exercise check 01-valores.ry"),
        ("unknown action `{other}` for `rythme exercise`", "acción desconocida `{other}` para `rythme exercise`"),
        (
            r#"
did you mean `rythme exercise {best}`?"#,
            r#"
¿quisiste decir `rythme exercise {best}`?"#,
        ),
        (
            r#"
the actions are: list, start NAME, check FILE (see `rythme help exercises`)"#,
            r#"
las acciones son: list, start NOMBRE, check ARCHIVO (consulta `rythme help exercises`)"#,
        ),
        ("{} exercises for a first course, from the first values to tests, from ★☆☆ (easy) to ★★★.", "{} ejercicios para un primer curso, de los primeros valores a las pruebas, de ★☆☆ (fácil) a ★★★."),
        (
            r#"Start one:       rythme exercise start 1
Check your work: rythme exercise check {}.ry"#,
            r#"Empezar uno:      rythme exercise start 1
Comprobar:        rythme exercise check {}.ry"#,
        ),
        ("there is no exercise `{name}`", "no hay ningún ejercicio `{name}`"),
        (
            r#"
the exercises are numbered from 1 to {}: `rythme exercise list` shows them"#,
            r#"
los ejercicios están numerados del 1 al {}: `rythme exercise list` los muestra"#,
        ),
        ("`{file}` already exists here: open it to continue, or rename it to start again", "`{file}` ya existe aquí: ábrelo para continuar, o cámbiale el nombre para empezar de nuevo"),
        ("cannot write `{file}`: {error}", "no se puede escribir `{file}`: {error}"),
        (
            r#"Created {file}: exercise {} · {title}  {level}

Open it, read the statement and the hints at the top, and replace each
`fail("to do")` with your code. Then check your work:

  rythme exercise check {file}"#,
            r#"Creado {file}: ejercicio {} · {title}  {level}

Ábrelo, lee el enunciado y las pistas de arriba, y reemplaza cada
`fail("por hacer")` por tu código. Después comprueba tu trabajo:

  rythme exercise check {file}"#,
        ),
        ("file `{name}` not found", "archivo `{name}` no encontrado"),
        (
            r#"
to start this exercise: rythme exercise start {}"#,
            r#"
para empezar este ejercicio: rythme exercise start {}"#,
        ),
        (
            r#"✗ The file has errors, so its tests could not run.
  Fix the first error above, then check again."#,
            r#"✗ El archivo tiene errores, así que sus pruebas no se pudieron ejecutar.
  Corrige el primer error de arriba, y vuelve a comprobar."#,
        ),
        ("✗ This file has no tests. An exercise comes with its tests: is it the right file?", "✗ Este archivo no tiene pruebas. Un ejercicio viene con sus pruebas: ¿es el archivo correcto?"),
        ("✓ Well done: all {total} tests pass!", "✓ ¡Bien hecho: las {total} pruebas pasan!"),
        (
            r#"  Next exercise: {title}  {level}
    rythme exercise start {}"#,
            r#"  Siguiente ejercicio: {title}  {level}
    rythme exercise start {}"#,
        ),
        ("  That was the last exercise: you have finished them all. Congratulations!", "  Era el último ejercicio: los has terminado todos. ¡Enhorabuena!"),
        ("✗ All {total} tests pass, but...", "✗ Las {total} pruebas pasan, pero..."),
        ("✗ {passed} of {total} tests pass. Keep going!", "✗ Pasan {passed} de {total} pruebas. ¡Sigue así!"),
        (
            r#"  - The tests of the exercise were changed: the exercise is solved when its own tests
    pass. `rythme exercise start {number}` gives a fresh copy (rename your file first)."#,
            r#"  - Las pruebas del ejercicio se cambiaron: el ejercicio está resuelto cuando pasan sus propias
    pruebas. `rythme exercise start {number}` da una copia nueva (cambia antes el nombre de tu archivo)."#,
        ),
        ("  - Some functions are still to do: replace each `fail(\"to do\")` with your code.", "  - Aún quedan funciones por hacer: reemplaza cada `fail(\"por hacer\")` por tu código."),
        (
            r#"  - Start with the first failure above: compare what you got with what was expected.
  - Stuck? Read the hints at the top of the file, or `rythme help NAME` for a function."#,
            r#"  - Empieza por el primer fallo de arriba: compara lo que obtuviste con lo que se esperaba.
  - ¿Atascado? Lee las pistas al principio del archivo, o `rythme help NOMBRE` para una función."#,
        ),
        // crates/rythme-syntax/src/format.rs
        ("`{name}` could not be formatted safely, so it was left as it is", "`{name}` no se pudo formatear sin riesgo, así que se dejó tal cual"),
        ("this is a bug in Rythme, not in your program: please report it, with the file, at https://github.com/maxlestage/Rythme/issues", "es un fallo de Rythme, no de tu programa: por favor, avísanos, con el archivo, en https://github.com/maxlestage/Rythme/issues"),
        ("unknown option `{o}` for `rythme fmt`", "opción desconocida `{o}` para `rythme fmt`"),
        (
            r#"
see `rythme help fmt`"#,
            r#"
consulta `rythme help fmt`"#,
        ),
        (
            r#"which files? Example: rythme fmt hello.ry
  a folder formats all its .ry files: rythme fmt .
  - reads the code from the standard input
  --check only checks, for continuous integration
see `rythme help fmt`"#,
            r#"¿qué archivos? Ejemplo: rythme fmt hola.ry
  una carpeta formatea todos sus archivos .ry: rythme fmt .
  - lee el código de la entrada estándar
  --check solo comprueba, para la integración continua
consulta `rythme help fmt`"#,
        ),
        ("needs formatting: {shown}", "necesita formato: {shown}"),
        ("cannot write the file `{shown}`: {e}", "no se puede escribir el archivo `{shown}`: {e}"),
        ("formatted: {shown}", "formateado: {shown}"),
        ("needs formatting: <stdin>", "necesita formato: <stdin>"),
        ("{changed} file(s) formatted, {unchanged} already formatted", "{changed} archivo(s) formateado(s), {unchanged} ya con formato"),
        ("✓ {unchanged} file(s) already formatted", "✓ {unchanged} archivo(s) ya con formato"),
        ("✗ {changed} file(s) to format, {unchanged} already formatted; `rythme fmt` (without --check) formats them", "✗ {changed} archivo(s) por formatear, {unchanged} ya con formato; `rythme fmt` (sin --check) los formatea"),
        ("✗ {errors} file(s) left as they are because of errors", "✗ {errors} archivo(s) dejado(s) tal cual por culpa de errores"),
        ("file or folder `{shown}` not found", "archivo o carpeta `{shown}` no encontrado"),
        ("did you mean `{}`?", "¿quisiste decir `{}`?"),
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
            r#"Rythme {v} — ayuda

Comandos
  rythme                    modo interactivo (probar código línea a línea)
  rythme archivo.ry         ejecutar un programa
  rythme run --seed 42 f.ry ejecutarlo con los mismos sorteos de random cada vez
  rythme check archivo.ry   encontrar problemas sin ejecutar el programa
  rythme verify archivo.ry  decir qué promesas están probadas (rythme help promises)
  rythme fix archivo.ry     aplicar las correcciones seguras de esos problemas (--dry-run: solo mostrarlas)
  rythme test archivo.ry    ejecutar las pruebas de un archivo (o de una carpeta)
  rythme fmt archivo.ry     dar al código su formato oficial (--check: solo comprobar)
  rythme doc archivo.ry     escribir su documentación, en Markdown (--html: una página web)
  rythme steps archivo.ry   mostrar el cálculo paso a paso (fib(3) → fib(2) + fib(1) → ...)
  rythme debug archivo.ry   pausar el programa donde quieras y mirar sus valores
  rythme profile file.ry    muestra dónde pasa el tiempo el programa
  rythme bench a.ry b.ry    dice cuánto tardan los programas y cuál es más rápido
  rythme exercise           ejercicios corregidos automáticamente (list, start, check)
  rythme new NOMBRE         crear un proyecto (rythme.toml, src/, tests/)
  rythme install            descargar las dependencias del proyecto
  rythme add NOMBRE         añadir un paquete del registro al proyecto (rythme search PALABRAS los encuentra)
  rythme learn              visita guiada del lenguaje, paso a paso
  rythme help TEMA          ayuda sobre un tema o una función
  rythme explain E003       explicar un código de error
  rythme help llms          todo el lenguaje en un texto, para los asistentes de IA
  rythme -e "código"        ejecutar un trozo de código
  rythme lsp                servidor de lenguaje, para los editores (VS Code, Neovim...)
  rythme mcp                servidor para los asistentes de IA (Model Context Protocol)
  opción --lang CÓDIGO      idioma de los mensajes: en, fr, es, de, pt, zh, it, ja (o variable RYTHME_LANG)

Temas (rythme help TEMA)
  start       el lenguaje en un minuto
  essentials  las nociones y las funciones que necesitan la mayoría de los programas
  syntax      toda la sintaxis en una página
  functions   funciones, |>, recursión
  lists       las listas y sus funciones
  text        textos
  records     registros {{nombre: valor}}
  dicts       diccionarios y conjuntos: dict(...), set(...)
  types       tus propios tipos, y los tipos escritos en el código
  promises    lo que necesita y da una función, comprobado: requires, ensures
  match       elegir según la forma de un valor
  errors      Option, Result y ?
  functional  los bucles (for, while), y las funciones que los reemplazan
  tests       escribir y ejecutar pruebas
  exercises   ejercicios para aprender, con sus pruebas
  modules     usar varios archivos
  system      archivos, carpetas, rutas, opciones, entrada, códigos de salida
  projects    proyectos y paquetes: rythme new, rythme.toml, rythme install
  packages    el registro de paquetes: rythme search, add, publish, login
  dates       fechas y horas: now(), today(), calendario, ISO 8601
  regex       buscar, cortar y reemplazar con expresiones regulares
  csv         las tablas de las hojas de cálculo: csv_parse, csv_records, csv_format
  random      el azar, y los mismos sorteos otra vez con una semilla
  ml          aprendizaje automático e IA: vectores, estadística, pendientes, gráficos, HTTP
  server      un pequeño servidor web: serve(port handler)
  terminal    colores, el cursor, las teclas una a una: menús y juegos
  repl        el modo interactivo
  fmt         el formato oficial del código (rythme fmt)
  doc         la documentación sacada de los comentarios ## (rythme doc)
  steps       el cálculo mostrado paso a paso (rythme steps)
  debug       el depurador: puntos de interrupción, línea a línea, valores (rythme debug)
  profile     dónde pasa el tiempo un programa (rythme profile)
  bench       cuánto tardan los programas, comparados (rythme bench)
  editors     Rythme en tu editor (VS Code, Neovim, Helix...)
  python      si vienes de Python: lo que cambia, lado a lado
  ruby        si vienes de Ruby: bloques, símbolos, cadenas de métodos
  javascript  si vienes de JavaScript: su biblioteca estándar en Rythme
  rebol       si vienes de REBOL: pocas palabras, read y write, probe
  builtins    todas las funciones integradas

Una función concreta: rythme help map
"#,
        ),
        (
            r#"pi
  The number π = 3.141592653589793."#,
            r#"pi
  El número π = 3.141592653589793."#,
        ),
        ("The function:", "La función:"),
        ("No help found for `{name}`.", "No se encontró ayuda para `{name}`."),
        (
            r#"
Did you mean `{best}`?"#,
            r#"
¿Quisiste decir `{best}`?"#,
        ),
        (
            r#"
See the list of topics with `rythme help`."#,
            r#"
Consulta la lista de temas con `rythme help`."#,
        ),
        ("keyword", "palabra clave"),
        (
            r#"  More: rythme help {topic}
"#,
            r#"  Más: rythme help {topic}
"#,
        ),
        (
            r#"BUILT-IN FUNCTIONS
"#,
            r#"FUNCIONES INTEGRADAS
"#,
        ),
        ("the number π", "el número π"),
        ("build an Option or a Result", "construir una Option o un Result"),
        (
            r#"
Details and example for one function: rythme help NAME (or help(NAME) in code)
Their names in Ruby, REBOL and JavaScript: rythme help ruby, rythme help rebol, rythme help javascript
"#,
            r#"
Detalles y ejemplo de una función: rythme help NOMBRE (o help(NOMBRE) en el código)
Sus nombres en Ruby, REBOL y JavaScript: rythme help ruby, rythme help rebol, rythme help javascript
"#,
        ),
        (
            r#"help(x) explains x: a function (help(map)), a topic (help("lists")), or a value (help([1 2])).
Topics: start, syntax, functions, lists, text, records, types, match, errors, functional, tests, modules, builtins."#,
            r#"help(x) explica x: una función (help(map)), un tema (help("lists")), o un valor (help([1 2])).
Temas: start, syntax, functions, lists, text, records, types, match, errors, functional, tests, modules, builtins."#,
        ),
        (
            r#"  (no documentation: write `## description` on the line above `fn`)
"#,
            r#"  (sin documentación: escribe `## descripción` en la línea de encima de `fn`)
"#,
        ),
        ("defined at", "definida en"),
        (
            r#"This is a value of type {ty}: {}
"#,
            r#"Esto es un valor de tipo {ty}: {}
"#,
        ),
        (
            r#"Useful functions: {}
"#,
            r#"Funciones útiles: {}
"#,
        ),
        (
            r#"Also: {also}
"#,
            r#"También: {also}
"#,
        ),
        (
            r#"Use `match` to handle each variant of `{}`.
"#,
            r#"Usa `match` para tratar cada variante de `{}`.
"#,
        ),
        (
            r#"
`main` is a name like any other: a program runs its lines from top to bottom.
If you write a function `main`, call it on the last line: `main()`"#,
            r#"
`main` es un nombre como cualquier otro: un programa ejecuta sus líneas de arriba abajo.
Si escribes una función `main`, llámala en la última línea: `main()`"#,
        ),
        (
            r#"
Functions with this word: {}"#,
            r#"
Funciones con esta palabra: {}"#,
        ),
        // crates/rythme-syntax/src/hints.rs
        ("inside a text, a quote is written `\\\"`: `{new}`", "dentro de un texto, una comilla se escribe `\\\"`: `{new}`"),
        ("to put two texts together, write `+`: `{new}`", "para unir dos textos, escribe `+`: `{new}`"),
        ("a power is written with `**`: `{base} ** {n}`", "una potencia se escribe con `**`: `{base} ** {n}`"),
        ("a comment starts with `#`: `# {words}`", "un comentario empieza por `#`: `# {words}`"),
        ("`//` is the whole division; a comment starts with `#`: `# {words}`", "`//` es la división entera; un comentario empieza por `#`: `# {words}`"),
        ("the sign that multiplies is `*`: `{product}`", "el signo que multiplica es `*`: `{product}`"),
        ("a regex is a text: write `{text}`, and give it to `matches`, `find_all` or `replace_all` (see `rythme help regex`)", "una regex es un texto: escribe `{text}`, y dásela a `matches`, `find_all` o `replace_all` (consulta `rythme help regex`)"),
        ("`print` puts a space between the values; to put something else, join them first: `print(join([{values}] \"{sep}\"))`", "`print` pone un espacio entre los valores; para poner otra cosa, únelos antes: `print(join([{values}] \"{sep}\"))`"),
        ("`print` already goes to the next line: write `print({values})`", "`print` ya pasa a la línea siguiente: escribe `print({values})`"),
        (
            r#"`print` always goes to the next line: build the whole line first, then print it:
  line = ""
  for i in 1..3 do line += {piece}
  print(line)"#,
            r#"`print` siempre pasa a la línea siguiente: construye antes toda la línea, y luego muéstrala:
  linea = ""
  for i in 1..3 do linea += {piece}
  print(linea)"#,
        ),
        ("default", "por_defecto"),
        ("Rythme has no named arguments (`name: value`): give only the values, in order: `{call}`", "Rythme no tiene argumentos con nombre (`nombre: valor`): da solo los valores, en orden: `{call}`"),
        (
            r#"a function cannot change `{target}`: use a loop:
  for {x} in {list} do {target} {sign} {value}"#,
            r#"una función no puede cambiar `{target}`: usa un bucle:
  for {x} in {list} do {target} {sign} {value}"#,
        ),
        ("write the value again after `{word}`: `{left} {word} {value} {right}`", "escribe otra vez el valor después de `{word}`: `{left} {word} {value} {right}`"),
        ("a function is not written with `{sign}`", "una función no se escribe con `{sign}`"),
        ("write `{}`", "escribe `{}`"),
        (
            r#"write the function on several lines, up to `end`:
  fn({params})
    ...
  end"#,
            r#"escribe la función en varias líneas, hasta `end`:
  fn({params})
    ...
  end"#,
        ),
        ("to count, `update` also takes the value of a new key, here 1: `{dict} = update({dict} {key} 1 fn(n) = n + 1)`", "para contar, `update` también recibe el valor de una clave nueva, aquí 1: `{dict} = update({dict} {key} 1 fn(n) = n + 1)`"),
        ("`fold` takes the start before the function: `.{new}`", "`fold` recibe el valor inicial antes de la función: `.{new}`"),
        ("write `.fold(0 {f})`: the value to start from (here `0`) comes before the function", "escribe `.fold(0 {f})`: el valor inicial (aquí `0`) va antes de la función"),
        // crates/rythme-vm/src/interp.rs
        ("record", "registro"),
        ("`:{field}` is a symbol, not a text: write `{r}.{field}` or `{r}[\"{field}\"]`, or `get({r} \"{field}\")` to receive an Option", "`:{field}` es un símbolo, no un texto: escribe `{r}.{field}` o `{r}[\"{field}\"]`, o `get({r} \"{field}\")` para recibir una Option"),
        ("the dict has the key {shown}, which is not the same key as {key}: write `[{shown}]`", "el diccionario tiene la clave {shown}, que no es la misma clave que {key}: escribe `[{shown}]`"),
        ("this list would be too large (more than {MAX_LIST} elements)", "esta lista sería demasiado grande (más de {MAX_LIST} elementos)"),
        ("this text would be too large (more than {mb} MB)", "este texto sería demasiado grande (más de {mb} MB)"),
        ("does it grow in a function that calls itself? Check that the function always reaches a case where it stops", "¿crece en una función que se llama a sí misma? Comprueba que la función siempre llega a un caso en el que se detiene"),
        ("no function named `{}`", "ninguna función se llama `{}`"),
        ("`value.{0}(...)` calls `{0}(value ...)`", "`valor.{0}(...)` llama a `{0}(valor ...)`"),
        ("`{name}` is not defined yet", "`{name}` aún no está definido"),
        ("the file runs from top to bottom: move this definition above the line that uses it (directly or through a function)", "el archivo se ejecuta de arriba abajo: mueve esta definición por encima de la línea que la usa (directamente o a través de una función)"),
        ("`{ctor}` has no field `{name}`", "`{ctor}` no tiene el campo `{name}`"),
        ("`{ctor}` has no fields", "`{ctor}` no tiene campos"),
        ("the fields of `{ctor}` are: {}", "los campos de `{ctor}` son: {}"),
        ("a value of type `{}` may be another variant: use `match` to handle each case", "un valor del tipo `{}` puede ser otra variante: usa `match` para tratar cada caso"),
        ("too many nested calls ({depth} calls in progress)", "demasiadas llamadas anidadas ({depth} llamadas en curso)"),
        ("this call goes too deep", "esta llamada va demasiado lejos"),
        (
            r#"a recursive function that never stops? Check that it always reaches a base case.
Otherwise, use a loop, which has no limit:
  total = 0
  for x in xs do total += x
or make the recursive call the last thing the function does, with an accumulator:
  fn add([] acc) = acc
  fn add([x ..rest] acc) = add(rest acc + x)"#,
            r#"¿una función recursiva que nunca se detiene? Comprueba que siempre llega a un caso base.
Si no, usa un bucle, que no tiene límite:
  total = 0
  for x in xs do total += x
o haz que la llamada recursiva sea lo último que hace la función, con un acumulador:
  fn suma([] acc) = acc
  fn suma([x ..resto] acc) = suma(resto acc + x)"#,
        ),
        ("`{s}` has no value yet", "`{s}` todavía no tiene valor"),
        ("give it a first value before this line, for example:\n  {s} = {first}", "dale un primer valor antes de esta línea, por ejemplo:\n  {s} = {first}"),
        ("a branch of this `if` gives a value to a name, but the value of the `if` is used", "una rama de este `if` da un valor a un nombre, pero el valor del `if` se usa"),
        ("write a value here", "escribe un valor aquí"),
        ("the value of this `if` is used", "el valor de este `if` se usa"),
        ("give the value of the `if` to the name:\n  x = if ready then 1 else 2\nor write the `if` alone on its line:\n  if ready then x = 1 else x = 2", "da el valor del `if` al nombre:\n  x = if ready then 1 else 2\no escribe el `if` solo en su línea:\n  if ready then x = 1 else x = 2"),
        ("`{name}` is a name of another file, which only that file changes: give the new value to a name of this file:\n  {name} = {new}", "`{name}` es un nombre de otro archivo, que solo ese archivo cambia: da el nuevo valor a un nombre de este archivo:\n  {name} = {new}"),
        ("on this line, `{s}` is already the new name, which has no value yet", "en esta línea, `{s}` ya es el nuevo nombre, que todavía no tiene valor"),
        ("choose another name, so that `{s}` keeps its meaning, like\n  my_{s} = ...", "elige otro nombre, para que `{s}` conserve su significado, como\n  mi_{s} = ..."),
        ("`{s}` is a new name of this block, which ends without using it", "`{s}` es un nombre nuevo de este bloque, que termina sin usarlo"),
        ("a name of this block only", "un nombre solo de este bloque"),
        ("a name given for the first time in a block is gone after it. To keep it, give it a first value before the block:\n  {s} = ...", "un nombre dado por primera vez en un bloque desaparece después de él. Para conservarlo, dale un primer valor antes del bloque:\n  {s} = ..."),
        ("if you meant `{best}`, write that name instead", "si querías decir `{best}`, escribe ese nombre"),
        ("the result of an `async fn` has too many values inside each other", "el resultado de una `async fn` tiene demasiados valores unos dentro de otros"),
        ("in `rythme test` and `rythme steps`, the loops and branches that use `input`, files... do not run: a name may miss the value they give it", "en `rythme test` y `rythme steps`, los bucles y las ramas que usan `input`, archivos... no se ejecutan: a un nombre puede faltarle el valor que le dan"),
        ("the program was stopped: this loop goes on for longer than allowed for this run", "el programa se detuvo: este bucle dura más de lo permitido para esta ejecución"),
        ("does something change in the loop, so that it ends? `while` repeats as long as its condition is true", "¿cambia algo en el bucle, para que termine? `while` repite mientras su condición sea verdadera"),
        ("name of the `for` loop", "nombre del bucle `for`"),
        ("the program was stopped: it made more calls than allowed for this run", "el programa se detuvo: hizo más llamadas de las permitidas para esta ejecución"),
        ("does it call itself, or repeat a `while`, forever? Check that it always reaches an end", "¿se llama a sí misma, o repite un `while`, sin fin? Comprueba que siempre llega a un final"),
        ("{} is not a function", "{} no es una función"),
        ("`{0}` is a value, not a function: write `{0}` without parentheses", "`{0}` es un valor, no una función: escribe `{0}` sin paréntesis"),
        ("`..` expects {what} here, but got {}", "`..` espera {what} aquí, pero recibió {}"),
        ("division by zero", "división entre cero"),
        (
            r#"check the divisor first: `if b == 0 then ... else a / b`,
or return a Result: `if b == 0 then Err("division by zero") else Ok(a / b)`"#,
            r#"comprueba antes el divisor: `if b == 0 then ... else a / b`,
o devuelve un Result: `if b == 0 then Err("división entre cero") else Ok(a / b)`"#,
        ),
        ("`0 ** -n` is `1 / 0 ** n`", "`0 ** -n` es `1 / 0 ** n`"),
        ("{min} argument{s}", "{min} argumento{s}"),
        ("at least {min} argument{s}", "al menos {min} argumento{s}"),
        ("{min} to {max} arguments", "de {min} a {max} argumentos"),
        ("{got} {verb}", "{got}"),
        ("`{name}` takes {expected}, but {given}", "`{name}` espera {expected}, pero recibió {given}"),
        ("{got} argument(s) here", "{got} argumento(s) aquí"),
        ("usage: `{sig}`", "uso: `{sig}`"),
        ("cannot use `{sym}` with {lt} and {rt}", "no se puede usar `{sym}` con {lt} y {rt}"),
        ("`nan` (not a number) cannot be compared", "`nan` (no es un número) no se puede comparar"),
        ("a negative number ({}) to a fractional power ({}) has no value among real numbers", "un número negativo ({}) elevado a una potencia no entera ({}) no tiene valor entre los números reales"),
        ("use `abs(x) ** p` for the power of its absolute value", "usa `abs(x) ** p` para la potencia de su valor absoluto"),
        ("this range is too large ({} elements)", "este intervalo es demasiado grande ({} elementos)"),
        ("ranges are lists: keep them under {MAX_RANGE} elements", "los intervalos son listas: mantenlos por debajo de {MAX_RANGE} elementos"),
        ("a range needs whole numbers, but got {} and {}", "un intervalo necesita números enteros, pero recibió {} y {}"),
        ("index {n} is out of range: {what}", "el índice {n} está fuera de rango: {what}"),
        ("valid indices go from 0 to {} (or -1 for the last element)", "los índices válidos van de 0 a {} (o -1 para el último elemento)"),
        ("to get an Option instead of an error, use `get(x {n})`", "para obtener una Option en vez de un error, usa `get(x {n})`"),
        ("the text is empty", "el texto está vacío"),
        ("the text has {len} character(s)", "el texto tiene {len} carácter(es)"),
        ("the list has {} element(s)", "la lista tiene {} elemento(s)"),
        ("this dict has no key {}", "este diccionario no tiene la clave {}"),
        ("use `get(dict key)` to receive an Option instead, or `contains(dict key)` to check first", "usa `get(dic clave)` para recibir una Option en su lugar, o `contains(dic clave)` para comprobarlo antes"),
        ("to add an element to a list: `{name} = push({name} {x})`", "para añadir un elemento a una lista: `{name} = push({name} {x})`"),
        // crates/rythme-vm/src/kinds.rs
        ("write the whole comparison again: `{new}`", "escribe otra vez toda la comparación: `{new}`"),
        ("a Result is `Ok(value)` or `Err(why)`: `unwrap_or({x} {or})` takes the value, or `{or}` after a failure (`match` handles both cases)", "un Result es `Ok(valor)` o `Err(motivo)`: `unwrap_or({x} {or})` toma el valor, o `{or}` si algo falló (`match` trata los dos casos)"),
        ("an Option is `Some(value)` or `None`: `unwrap_or({x} {or})` takes the value, or `{or}` if there is none (`match` handles both cases)", "una Option es `Some(valor)` o `None`: `unwrap_or({x} {or})` toma el valor, o `{or}` si no hay ninguno (`match` trata los dos casos)"),
        (
            r#"a Result is `Ok(text)` or `Err(why)`; for each line of the text (no line after a failure):
  for line in lines(unwrap_or({x} "")) do ... end"#,
            r#"un Result es `Ok(texto)` o `Err(motivo)`; para cada línea del texto (ninguna si algo falló):
  for linea in lines(unwrap_or({x} "")) do ... end"#,
        ),
        ("`{xs}[{i}]` gives the element itself (an error if there is none)", "`{xs}[{i}]` da el propio elemento (un error si no hay ninguno)"),
        ("between two dates, use `{f}`: `{f}({b} {a})`", "entre dos fechas, usa `{f}`: `{f}({b} {a})`"),
        ("to compare two dates: `{f}({b} {a}) {sym} 0`", "para comparar dos fechas: `{f}({b} {a}) {sym} 0`"),
        ("`/` always gives a Float: `{text}` divides in whole numbers", "`/` siempre da un Float: `{text}` divide en números enteros"),
        ("`/` always gives a Float: for a whole number, divide with `//`, like `(a + b) // 2`, or cut the decimals: `int({x})`", "`/` siempre da un Float: para un número entero, divide con `//`, como `(a + b) // 2`, o corta los decimales: `int({x})`"),
        ("if `{i}` comes from a range: it includes its end, so write `0..len({xs}) - 1`", "si `{i}` viene de un intervalo: el intervalo incluye su final, así que escribe `0..len({xs}) - 1`"),
        ("write the whole comparison again: `{whole} {word} {a} {cmp} {r}`", "escribe otra vez toda la comparación: `{whole} {word} {a} {cmp} {r}`"),
        ("a value of type `{ty}` is not a record: build it again, with its constructor: `{call}`", "un valor de tipo `{ty}` no es un registro: constrúyelo de nuevo, con su constructor: `{call}`"),
        ("a date is a record, without an order: give a text instead, with `format_date(date)`", "una fecha es un registro, sin orden: da mejor un texto, con `format_date(fecha)`"),
        ("for dates: `{key}(list format_date)`", "para fechas: `{key}(lista format_date)`"),
        ("records have no order: choose a field, like `{key}(list fn(x) = x.{field})`", "los registros no tienen orden: elige un campo, como `{key}(lista fn(x) = x.{field})`"),
        ("dict", "dic"),
        ("key", "clave"),
        ("with a default value: `unwrap_or(get({d} {key}) {or})`", "con un valor por defecto: `unwrap_or(get({d} {key}) {or})`"),
        ("to choose what to sort by, give a function of one element: `{by}({xs} fn({param}) = {key})`", "para elegir según qué se ordena, da una función de un elemento: `{by}({xs} fn({param}) = {key})`"),
        ("for keys that are data, use a dict: start with `dict()`, not `{{}}` (an empty record), or write `for key value in dict(record) do`", "para claves que son datos, usa un diccionario: empieza con `dict()`, no con `{{}}` (un registro vacío), o escribe `for clave valor in dict(registro) do`"),
        ("decimal numbers are written with a point: `{point}`; to accept a comma too: `{f}(replace(t \",\" \".\"))`", "los números decimales se escriben con un punto: `{point}`; para aceptar también la coma: `{f}(replace(t \",\" \".\"))`"),
        // src/learn.rs
        ("Show something", "Mostrar algo"),
        ("`print` shows a value. A text goes between quotes.", "`print` muestra un valor. Un texto va entre comillas."),
        ("show your first name", "muestra tu nombre"),
        ("Calculate", "Calcular"),
        ("The signs are `+`, `-`, `*` (times) and `/` (divided by).", "Los signos son `+`, `-`, `*` (por) y `/` (dividido entre)."),
        ("show 12 times 12", "muestra 12 por 12"),
        ("Give a name", "Dar un nombre"),
        ("`=` gives a name to a value. The name is then used in its place.", "`=` da un nombre a un valor. Después, el nombre se usa en su lugar."),
        ("show 3 times `price`", "muestra 3 veces `precio`"),
        ("Change a value", "Cambiar un valor"),
        ("`=` again gives the name a new value. `+=` adds to it, `-=` takes away from it.", "Usar `=` otra vez da al nombre un valor nuevo. `+=` le suma, `-=` le resta."),
        ("take 1 away from `lives`, then show it", "resta 1 a `vidas`, y luego muéstralo"),
        ("Join texts", "Unir textos"),
        ("`+` joins a text with another text or a number. Inside a text, braces insert a value.", "`+` une un texto con otro texto o con un número. Dentro de un texto, las llaves insertan un valor."),
        ("with `name`, show `Hello Ada!`", "con `nombre`, muestra `Hola, Ada`"),
        ("Choose", "Elegir"),
        ("`if` does something only when a condition is true, and `else` says what to do otherwise. On several lines, close it with `end`.", "`if` hace algo solo cuando una condición es verdadera, y `else` dice qué hacer si no. En varias líneas, ciérralo con `end`."),
        ("show `big` if `n` is greater than 5, and `small` otherwise", "muestra `grande` si `n` es mayor que 5, y `pequeño` si no"),
        ("Make a list", "Hacer una lista"),
        ("A list goes between brackets, with spaces between its values. After a value, a dot gives it to a function.", "Una lista va entre corchetes, con espacios entre sus valores. Después de un valor, un punto se lo da a una función."),
        ("show the sum of `marks` (the function is called `sum`)", "muestra la suma de `notas` (la función se llama `sum`)"),
        ("Repeat", "Repetir"),
        ("`for` does the same thing for each value of a list. `1..3` is the list `[1 2 3]`. On several lines, close it with `end`.", "`for` hace lo mismo con cada valor de una lista. La lista `[1 2 3]` también se escribe `1..3`. En varias líneas, ciérralo con `end`."),
        ("show the numbers from 1 to 5, one per line", "muestra los números del 1 al 5, uno por línea"),
        ("Repeat while", "Repetir mientras"),
        ("`while` repeats as long as a condition is true. Something must change in the loop, or it never stops. `break` leaves the loop at once.", "`while` repite mientras una condición sea verdadera. Algo debe cambiar en el bucle, o nunca se detiene. `break` sale del bucle enseguida."),
        ("double `n` while it is less than 100, then show it", "duplica `n` mientras sea menor que 100, y luego muéstralo"),
        ("Write a function", "Escribir una función"),
        ("`fn` gives a name to a calculation, to use it again. Between its parentheses, `n = 2` is the value of `n` for the calls that leave it out.", "`fn` da un nombre a un cálculo, para volver a usarlo. Entre sus paréntesis, `n = 2` es el valor de `n` para las llamadas que no lo dan."),
        ("write a function `triple`, and show `triple(7)`", "escribe una función `triple`, y muestra `triple(7)`"),
        ("Change a whole list", "Cambiar toda una lista"),
        ("`map` makes a new list by giving each value to a function; `filter` keeps some of the values.", "`map` hace una lista nueva dando cada valor a una función; `filter` se queda con algunos de los valores."),
        ("show the list of `xs` with 10 added to each value", "muestra la lista `xs` con 10 sumado a cada valor"),
        ("Describe a thing", "Describir una cosa"),
        ("A record holds values with a name. A dot reads one of them, or gives it a new value.", "Un registro contiene valores que tienen un nombre. Un punto lee uno de ellos, o le da un valor nuevo."),
        ("add 5 to the score of `game`, then show it", "suma 5 a los puntos de `juego`, y luego muéstralos"),
        ("When there is nothing", "Cuando no hay nada"),
        ("The first value of an empty list does not exist: `first` gives `None`, or `Some(value)`. `unwrap_or` takes the value inside, or another one.", "El primer valor de una lista vacía no existe: `first` da `None`, o `Some(valor)`. `unwrap_or` toma el valor que hay dentro, u otro."),
        ("show the first value of `xs`, or 0 if there is none", "muestra el primer valor de `xs`, o 0 si no hay ninguno"),
        ("All together", "Todo junto"),
        ("You know enough to write a real program.", "Ya sabes lo suficiente para escribir un programa de verdad."),
        ("show the name of each person older than 30, one per line", "muestra el nombre de cada persona de más de 30 años, uno por línea"),
        ("This is already written:", "Esto ya está escrito:"),
        ("Your turn: {}.", "Te toca: {}."),
        ("Type your code, then [Enter]. [Enter] alone shows the answer, `q` stops: `rythme learn 5` starts again at lesson 5.", "Escribe tu código y pulsa [Intro]. [Intro] a solas muestra la respuesta, `q` termina: `rythme learn 5` vuelve a empezar en la lección 5."),
        ("One answer:", "Una respuesta:"),
        ("Well done!", "¡Muy bien!"),
        ("Nothing is shown: use `print(...)`. Try again.", "No se muestra nada: usa `print(...)`. Inténtalo de nuevo."),
        ("Not yet: it should show `{wanted}`. Try again.", "Todavía no: debería mostrar `{wanted}`. Inténtalo de nuevo."),
        ("Try again.", "Inténtalo de nuevo."),
        (
            r#"That is the whole base of Rythme. Now:
  write a program in a file, hello.ry, and run it: rythme hello.ry
  ask a question in it:                            name = input("Your name? ")
  ask for a number:                                age = int(input("Your age? "))
  try code line by line:                           rythme
  practice with exercises:                         rythme exercise list
  go further:                                      rythme help essentials"#,
            r#"Esta es toda la base de Rythme. Ahora:
  escribe un programa en un archivo, hola.ry, y ejecútalo: rythme hola.ry
  haz una pregunta en él:                                  nombre = input("¿Tu nombre? ")
  pide un número:                                          edad = int(input("¿Tu edad? "))
  prueba código línea por línea:                           rythme
  practica con ejercicios:                                 rythme exercise list
  ve más lejos:                                            rythme help essentials"#,
        ),
        ("print(\"Hello\")            # Hello", "print(\"Hola\")             # Hola"),
        ("price = 5", "precio = 5"),
        ("print(price * 3)", "print(precio * 3)"),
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
            r#"edad = 20
print("Edad: " + edad)     # Edad: 20
print("Edad: {edad}")      # Edad: 20
print("Total: {2 + 3}")    # Total: 5"#,
        ),
        ("name = \"Ada\"", "nombre = \"Ada\""),
        ("Hello Ada!", "Hola, Ada"),
        ("print(\"Hello {name}!\")", "print(\"Hola, {nombre}\")"),
        (
            r#"age = 20
if age >= 18 then print("adult")     # adult

if age >= 65 then
  print("senior")
else
  print("not yet")                   # not yet
end"#,
            r#"edad = 20
if edad >= 18 then print("adulto")   # adulto

if edad >= 65 then
  print("jubilado")
else
  print("todavía no")                # todavía no
end"#,
        ),
        ("big", "grande"),
        ("if n > 5 then print(\"big\") else print(\"small\")", "if n > 5 then print(\"grande\") else print(\"pequeño\")"),
        ("marks = [12 8 15]", "notas = [12 8 15]"),
        ("print(marks.sum)", "print(notas.sum)"),
        (
            r#"for x in [1 2] do print(x * 10)     # 10, then 20

total = 0
for x in [1 2 3] do
  total += x
end
print(total)                        # 6"#,
            r#"for x in [1 2] do print(x * 10)     # 10, luego 20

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
  print(n)                # 3, luego 2, luego 1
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
            r#"ada = {nombre: "Ada" edad: 36}
ada.edad += 1
print(ada.edad)           # 37"#,
        ),
        ("game = {lives: 3 score: 10}", "juego = {vidas: 3 puntos: 10}"),
        ("game.score += 5\nprint(game.score)", "juego.puntos += 5\nprint(juego.puntos)"),
        (
            r#"fn double(x) = x * 2
print(double(4))          # 8

fn times(x n = 2) = x * n
print(times(4))           # 8
print(times(4 10))        # 40"#,
            r#"fn double(x) = x * 2
print(double(4))          # 8

fn veces(x n = 2) = x * n
print(veces(4))           # 8
print(veces(4 10))        # 40"#,
        ),
        (
            r#"people = [{name: "Ada" age: 36} {name: "Tom" age: 9}]
for p in people do
  if p.age < 18 then print(p.name)  # Tom
end"#,
            r#"personas = [{nombre: "Ada" edad: 36} {nombre: "Tom" edad: 9}]
for p in personas do
  if p.edad < 18 then print(p.nombre)  # Tom
end"#,
        ),
        ("people = [{name: \"Ada\" age: 36} {name: \"Tom\" age: 9} {name: \"Zoe\" age: 41}]", "personas = [{nombre: \"Ada\" edad: 36} {nombre: \"Tom\" edad: 9} {nombre: \"Zoe\" edad: 41}]"),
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
            r#"for p in personas do
  if p.edad > 30 then print(p.nombre)
end"#,
        ),
        ("(this is not finished: go on, or type [Enter] alone to try it as it is)", "(todavía no está terminado: sigue, o pulsa [Intro] a solas para probarlo tal cual)"),
        // crates/rythme-syntax/src/lexer.rs
        ("`...` is not an operator in Rythme", "`...` no es un operador en Rythme"),
        ("write `1..10` for a range (10 included), or `[first ..rest]` in a list", "escribe `1..10` para un intervalo (10 incluido), o `[primero ..resto]` en una lista"),
        ("in a text, the braces of a regex are written `{shown}`: `{new}`", "en un texto, las llaves de una expresión regular se escriben `{shown}`: `{new}`"),
        ("to add an element to a list, write `{new}`", "para añadir un elemento a una lista, escribe `{new}`"),
        (r#"a loop gives no value: to keep the value of each turn, add it to a list:
  {new}"#, r#"un bucle no da ningún valor: para conservar el de cada vuelta, añádelo a una lista:
  {new}"#),
        (r#"a `for` gives no list; `map` gives the list of the results:
  {new}"#, r#"un `for` no da una lista; `map` da la lista de los resultados:
  {new}"#),
        ("for the symbol `:{name}`, write a comma before it: `{new}`", "para el símbolo `:{name}`, escribe una coma antes: `{new}`"),
        ("`++` is not an operator in Rythme", "`++` no es un operador en Rythme"),
        (
            r#"to add one, write `x += 1`;
to join two lists or two texts, use `+`: `[1] + [2]`"#,
            r#"para sumar uno, escribe `x += 1`;
para juntar dos listas o dos textos, usa `+`: `[1] + [2]`"#,
        ),
        ("unexpected character `&`", "carácter inesperado `&`"),
        ("use `and` to combine two conditions", "usa `and` para combinar dos condiciones"),
        ("this `{{` in a text is never closed", "esta `{{` en un texto nunca se cierra"),
        ("starts a value inserted in the text", "empieza un valor insertado en el texto"),
        ("close it with `}}`, or write `\\{{` to get a literal brace: \"\\{{\"", "ciérrala con `}}`, o escribe `\\{{` para obtener una llave tal cual: \"\\{{\""),
        ("unexpected invisible character {code}", "carácter invisible inesperado {code}"),
        ("this is a special space (often copied from a document or a web page): replace it with a normal space", "es un espacio especial (a menudo copiado de un documento o de una página web): reemplázalo por un espacio normal"),
        ("this character cannot be seen (it is often copied from a document or a web page): delete it", "este carácter no se ve (a menudo se copia de un documento o de una página web): bórralo"),
        ("unexpected character `{c}`", "carácter inesperado `{c}`"),
        ("write `{s}` instead", "escribe `{s}` en su lugar"),
        ("texts use double quotes: \"hello\"", "los textos van entre comillas dobles: \"hola\""),
        ("use `**` for powers: `2 ** 10`", "usa `**` para las potencias: `2 ** 10`"),
        ("use straight double quotes `\"` for texts", "usa comillas dobles rectas `\"` para los textos"),
        ("to insert a value in a text, use braces: \"total: {{x}}\"", "para insertar un valor en un texto, usa llaves: \"total: {{x}}\""),
        ("invalid number `{text}`", "número no válido `{text}`"),
        ("hexadecimal numbers use the digits 0 to 9 and a to f, like `0xff`; binary numbers use 0 and 1, like `0b101`", "los números hexadecimales usan las cifras 0 a 9 y a a f, como `0xff`; los binarios usan 0 y 1, como `0b101`"),
        ("a name cannot start with a digit: `{}`", "un nombre no puede empezar por una cifra: `{}`"),
        ("to multiply, write it explicitly: `{num} * {word}`", "para multiplicar, escríbelo explícitamente: `{num} * {word}`"),
        ("texts are nested too deeply inside `{{...}}`", "los textos están anidados demasiado dentro de `{{...}}`"),
        ("this text is never closed", "este texto nunca se cierra"),
        ("the text starts here", "el texto empieza aquí"),
        ("add a `\"` at the end of the text", "añade un `\"` al final del texto"),
        ("remove this `\"`, which opens another text", "quita este `\"`, que abre otro texto"),
        ("put a space before `{word}`: `{num} {word}`", "pon un espacio antes de `{word}`: `{num} {word}`"),
        ("in the path of a file, write `/` instead of `\\`: \"{path}\"", "en la ruta de un archivo, escribe `/` en lugar de `\\`: \"{path}\""),
        ("invalid unicode escape", "escape unicode no válido"),
        ("write it like `\\u{{e9}}` for é", "escríbelo como `\\u{{e9}}` para é"),
        ("unknown escape sequence in text", "secuencia de escape desconocida en el texto"),
        ("in a regex, write the backslash twice: \"\\\\{c}\" is the text \\{c}", "en una regex, escribe la barra invertida dos veces: \"\\\\{c}\" es el texto \\{c}"),
        (
            r#"valid escapes: \n (new line), \t (tab), \r (carriage return), \0 (null character), \\ (backslash),
\" (quote), \{{ and \}} (braces), \# (a `#` before a brace), \u{{e9}} (a character by its Unicode number: é)"#,
            r#"escapes válidos: \n (nueva línea), \t (tabulador), \r (retorno de carro), \0 (carácter nulo), \\ (barra invertida),
\" (comilla), \{{ y \}} (llaves), \# (un `#` delante de una llave), \u{{e9}} (un carácter por su número Unicode: é)"#,
        ),
        ("inside it, this text is never closed", "dentro, este texto nunca se cierra"),
        ("empty `{{}}` in a text", "`{{}}` vacío en un texto"),
        ("put a value inside, like \"{{name}}\", or write `\\{{` for a literal brace", "pon un valor dentro, como \"{{nombre}}\", o escribe `\\{{` para una llave tal cual"),
        ("inside a text, `{{` starts an inserted value: to write braces, use `\\{{` and `\\}}`, like \"\\{{\\\"a\\\": 1\\}}\"", "dentro de un texto, `{{` empieza un valor insertado: para escribir llaves, usa `\\{{` y `\\}}`, como \"\\{{\\\"a\\\": 1\\}}\""),
        ("the number `{n}`", "el número `{n}`"),
        ("the number `{f}`", "el número `{f}`"),
        ("the name `{s}`", "el nombre `{s}`"),
        ("the symbol `:{s}`", "el símbolo `:{s}`"),
        ("the end of the line", "el final de la línea"),
        ("the end of the code", "el final del código"),
        ("the keyword `{k}`", "la palabra clave `{k}`"),
        ("`#{{...}}` was removed in Rythme 3.0", "`#{{...}}` se retiró en Rythme 3.0"),
        ("write the braces alone", "escribe solo las llaves"),
        (r#"a value goes inside a text between braces: "Hello {{name}}""#, r#"un valor va dentro de un texto entre llaves: "Hola {{nombre}}""#),
        ("this text is not closed on its line", "este texto no se cierra en su línea"),
        ("add a `\"` at the end of the text, on line {line}", "añade un `\"` al final del texto, en la línea {line}"),
        ("a text is written between double quotes, and a value in it between braces, without `$`: \"{text}\"", "un texto se escribe entre comillas dobles, y un valor dentro de él entre llaves, sin `$`: \"{text}\""),
        ("write the number alone, and put `{sign}` in a text to show it: `\"{{price}} {sign}\"`", "escribe el número solo, y pon `{sign}` en un texto para mostrarlo: `\"{{precio}} {sign}\"`"),
        // src/lsp/analysis.rs
        ("cannot read the file `{shown}`", "no se puede leer el archivo `{shown}`"),
        ("the file `{p}` has {n} error(s)", "el archivo `{p}` tiene {n} error(es)"),
        ("first: {}{place}", "el primero: {}{place}"),
        ("open `{p}` to see and fix them", "abre `{p}` para verlos y corregirlos"),
        // src/lsp/extras.rs
        ("▶ Run", "▶ Ejecutar"),
        ("▶ Run the {n} tests", "▶ Ejecutar las {n} pruebas"),
        ("▶ Run test", "▶ Ejecutar la prueba"),
        // src/lsp/features.rs
        ("list", "lista"),
        ("go through a list, a dict or a set", "recorrer una lista, un diccionario o un conjunto"),
        ("repeat while a condition is true", "repetir mientras una condición sea verdadera"),
        (
            r#"
more: `rythme explain {}`"#,
            r#"
más: `rythme explain {}`"#,
        ),
        ("A value that is there, in an `Option`. The other case is `None`.", "Un valor que está ahí, en una `Option`. El otro caso es `None`."),
        ("No value, in an `Option`: what `find`, `first` or `get` give when there is nothing. Handle it with `match` or `unwrap_or`.", "Ningún valor, en una `Option`: lo que dan `find`, `first` o `get` cuando no hay nada. Trátalo con `match` o `unwrap_or`."),
        ("The result of an operation that succeeded, in a `Result`. The other case is `Err(error)`.", "El resultado de una operación que salió bien, en un `Result`. El otro caso es `Err(error)`."),
        ("The result of an operation that failed, in a `Result`. Inside a function, `?` stops and passes it on.", "El resultado de una operación que falló, en un `Result`. Dentro de una función, `?` se detiene y lo pasa hacia arriba."),
        ("**{word}** is not used in Rythme.", "**{word}** no se usa en Rythme."),
        ("{} more definitions", "{} definiciones más"),
        ("Inferred from its code:", "Deducido de su código:"),
        ("local function", "función local"),
        ("parameter of `{f}`", "parámetro de `{f}`"),
        ("parameter of an anonymous function", "parámetro de una función anónima"),
        ("local value", "valor local"),
        ("given by the case `{pattern}` of a `match`", "dado por el caso `{pattern}` de un `match`"),
        ("constructor of the type `{t}`", "constructor del tipo `{t}`"),
        ("*defined in `{name}`*", "*definido en `{name}`*"),
        ("The number π.", "El número π."),
        (
            r#"

`value.{n}(...)` calls `{n}(value ...)`, or the field `{n}` of a record; `value.{n}` reads the field `{n}`, or calls `{n}(value)`"#,
            r#"

`valor.{n}(...)` llama a `{n}(valor ...)`, o al campo `{n}` de un registro; `valor.{n}` lee el campo `{n}`, o llama a `{n}(valor)`"#,
        ),
        ("the file `{p}` is not found", "el archivo `{p}` no se encuentra"),
        (
            r#"

Its definitions are used through the name `{n}`: `{n}.name`"#,
            r#"

Sus definiciones se usan con el nombre `{n}`: `{n}.nombre`"#,
        ),
        ("Defines:", "Define:"),
        ("name", "nombre"),
        ("value", "valor"),
        ("other", "otro"),
        ("pattern", "patrón"),
        ("result", "resultado"),
        ("what it checks", "qué comprueba"),
        ("actual", "obtenido"),
        ("expected", "esperado"),
        ("condition", "condición"),
        ("file", "archivo"),
        ("a function on several lines", "una función en varias líneas"),
        ("a function on one line", "una función en una línea"),
        ("choose according to the shape of a value", "elegir según la forma de un valor"),
        ("a test, run by `rythme test`", "una prueba, ejecutada por `rythme test`"),
        ("a test on several lines", "una prueba en varias líneas"),
        ("choose between two values", "elegir entre dos valores"),
        ("type ${{1:Name}} = ${{2:First}}(${{3:field}}) | ${{0:Second}}", "type ${{1:Nombre}} = ${{2:Primero}}(${{3:campo}}) | ${{0:Segundo}}"),
        ("your own type", "tu propio tipo"),
        ("several steps inside an expression", "varios pasos dentro de una expresión"),
        ("use another file: `use geometry`, then `geometry.area(2)`", "usar otro archivo: `use geometria`, y luego `geometria.area(2)`"),
        ("field", "campo"),
        ("package", "paquete"),
        ("folder", "carpeta"),
        ("Add `use {file}` and write `{stem}.{written}`", "Añadir `use {file}` y escribir `{stem}.{written}`"),
        ("Replace with `{new}`", "Reemplazar por `{new}`"),
        ("do something when a condition is true", "hacer algo cuando una condición es verdadera"),
        // src/lsp/mod.rs
        ("rythme lsp: unknown option `{other}` (ignored)", "rythme lsp: opción desconocida `{other}` (ignorada)"),
        ("rythme lsp is the language server: your editor starts it and talks to it. See `rythme help editors`. (Ctrl-C to quit)", "rythme lsp es el servidor de lenguaje: tu editor lo inicia y habla con él. Consulta `rythme help editors`. (Ctrl-C para salir)"),
        ("the server is not initialized yet", "el servidor aún no está inicializado"),
        ("the server is shutting down", "el servidor se está cerrando"),
        ("internal error in Rythme (please report it): {}", "error interno de Rythme (por favor, avísanos): {}"),
        ("not formatted: the code has an error ({first})", "sin formatear: el código tiene un error ({first})"),
        // src/lsp/refs.rs
        ("there is no name here", "aquí no hay ningún nombre"),
        ("the name of a test is a text: edit it directly", "el nombre de una prueba es un texto: edítalo directamente"),
        ("`{name}` cannot be found", "no se encuentra `{name}`"),
        ("`{name}` is a built-in function: it cannot be renamed", "`{name}` es una función integrada: no se puede renombrar"),
        ("`{name}` is part of Rythme: it cannot be renamed", "`{name}` forma parte de Rythme: no se puede renombrar"),
        ("`{name}` is not defined: there is nothing to rename", "`{name}` no está definido: no hay nada que renombrar"),
        ("`{new}` is not a valid name", "`{new}` no es un nombre válido"),
        ("`{new}` is a keyword", "`{new}` es una palabra clave"),
        ("the names of types and constructors start with an uppercase letter", "los nombres de tipos y de constructores empiezan por mayúscula"),
        ("names start with a lowercase letter (uppercase is for types and constructors)", "los nombres empiezan por minúscula (las mayúsculas son para los tipos y los constructores)"),
        ("`{new}` is a built-in function: choose another name", "`{new}` es una función integrada: elige otro nombre"),
        ("`{shown}` has a syntax error: fix it before renaming", "`{shown}` tiene un error de sintaxis: corrígelo antes de renombrar"),
        ("`{old_name}` is also the name of a record field, and `value.{old_name}(...)` may call that field: rename it by hand", "`{old_name}` también es el nombre de un campo de registro, y `valor.{old_name}(...)` puede llamar a ese campo: renómbralo a mano"),
        ("cannot rename `{old_name}` to `{new_name}`: {why}", "no se puede renombrar `{old_name}` a `{new_name}`: {why}"),
        ("some names would then refer to something else", "algunos nombres se referirían entonces a otra cosa"),
        ("the code would not be valid", "el código no sería válido"),
        // src/manifest.rs
        ("the section `[{name}]` is written twice", "la sección `[{name}]` está escrita dos veces"),
        ("put all the lines of `[{name}]` under one `[{name}]`", "pon todas las líneas de `[{name}]` bajo un solo `[{name}]`"),
        ("`{name}` is written both as `[{name}]` and as `[[{name}]]`", "`{name}` está escrito a la vez como `[{name}]` y como `[[{name}]]`"),
        ("expected a name here", "se esperaba un nombre aquí"),
        ("each line is `name = \"value\"`, like `version = \"0.1.0\"`", "cada línea es `nombre = \"valor\"`, como `version = \"0.1.0\"`"),
        ("this text is not closed", "este texto no está cerrado"),
        ("add `{quote}` at the end of the text", "añade `{quote}` al final del texto"),
        ("unknown escape in a text", "escape desconocido en un texto"),
        ("write `\\\\` for a backslash, or use `/` in paths: they work on every system", "escribe `\\\\` para una barra invertida, o usa `/` en las rutas: funcionan en todos los sistemas"),
        ("expected `=` after `{key}`", "se esperaba `=` después de `{key}`"),
        ("`{key}` is written twice", "`{key}` está escrito dos veces"),
        ("expected `,` or `}}` here", "se esperaba `,` o `}}` aquí"),
        ("a table is written on one line: `{{ git = \"...\", tag = \"...\" }}`", "una tabla se escribe en una línea: `{{ git = \"...\", tag = \"...\" }}`"),
        ("a value is a text, written in quotes", "un valor es un texto, escrito entre comillas"),
        ("write `\"{example}\"`", "escribe `\"{example}\"`"),
        ("expected `{close}` here", "se esperaba `{close}` aquí"),
        ("write `{key} = \"...\"`", "escribe `{key} = \"...\"`"),
        ("first written here", "escrito por primera vez aquí"),
        ("unexpected text after the value", "texto inesperado después del valor"),
        ("write one value per line; a comment starts with `#`", "escribe un valor por línea; un comentario empieza por `#`"),
        ("`{name}` cannot be the name of a package: it is used in `use {name}/file`, so it must be a Rythme name in lower case (letters, digits, `_`)", "`{name}` no puede ser el nombre de un paquete: se usa en `use {name}/archivo`, así que debe ser un nombre de Rythme en minúsculas (letras, cifras, `_`)"),
        ("`{key}` is {what}, written in quotes", "`{key}` es {what}, escrito entre comillas"),
        ("unknown key `{key}`", "clave desconocida `{key}`"),
        ("the keys here are {}", "las claves aquí son {}"),
        ("write `name = \"{b}\"`", "escribe `name = \"{b}\"`"),
        ("`{v}` is not a version", "`{v}` no es una versión"),
        ("a version is three numbers: `version = \"1.0.0\"` (major.minor.patch)", "una versión son tres números: `version = \"1.0.0\"` (mayor.menor.parche)"),
        ("`entry` is the path of a `.ry` file in the project", "`entry` es la ruta de un archivo `.ry` del proyecto"),
        ("like `entry = \"src/main.ry\"`", "como `entry = \"src/main.ry\"`"),
        ("unknown section `{n}`", "sección desconocida `{n}`"),
        ("write `name`, `version` and `entry` at the top of the file, without a section", "escribe `name`, `version` y `entry` al principio del archivo, sin sección"),
        ("the only section is `[dependencies]`", "la única sección es `[dependencies]`"),
        ("`{shown}` has no `name`", "`{shown}` no tiene `name`"),
        ("add a line like `name = \"hello\"` at the top", "añade una línea como `name = \"hola\"` al principio"),
        ("`{shown}` has no `version`", "`{shown}` no tiene `version`"),
        ("add a line like `version = \"0.1.0\"` at the top", "añade una línea como `version = \"0.1.0\"` al principio"),
        ("write `{name} = {{ version = \"^1.0.0\" }}` (from the package index), `{name} = {{ git = \"https://...\", tag = \"v1.0.0\" }}` (or `commit = \"...\"`), or `{name} = {{ path = \"../folder\" }}`", "escribe `{name} = {{ version = \"^1.0.0\" }}` (del índice de paquetes), `{name} = {{ git = \"https://...\", tag = \"v1.0.0\" }}` (o `commit = \"...\"`), o `{name} = {{ path = \"../carpeta\" }}`"),
        ("call it `{b}`", "llámala `{b}`"),
        ("the project `{own}` cannot depend on itself", "el proyecto `{own}` no puede depender de sí mismo"),
        ("`use {own}/file` already reaches its own files", "`use {own}/archivo` ya llega a sus propios archivos"),
        ("the dependency `{name}` is written as a table", "la dependencia `{name}` se escribe como una tabla"),
        ("the dependency `{name}` has both `git` and `path`", "la dependencia `{name}` tiene a la vez `git` y `path`"),
        ("the dependency `{name}` needs `version`, `git` or `path`", "la dependencia `{name}` necesita `version`, `git` o `path`"),
        ("`tag` and `commit` are for a dependency from git, not from a folder", "`tag` y `commit` son para una dependencia que viene de git, no de una carpeta"),
        ("`{c}` is not a commit", "`{c}` no es un commit"),
        ("give a `tag` or a `commit`, not both", "da un `tag` o un `commit`, no los dos"),
        ("the dependency `{name}` needs a fixed version: a `tag` or a `commit`", "la dependencia `{name}` necesita una versión fija: un `tag` o un `commit`"),
        ("the `git` address of `{name}` is empty", "la dirección `git` de `{name}` está vacía"),
        ("this file is written by `rythme install`: delete it and run `rythme install` again", "este archivo lo escribe `rythme install`: bórralo y vuelve a ejecutar `rythme install`"),
        ("unexpected line in `rythme.lock`", "línea inesperada en `rythme.lock`"),
        ("this entry of `rythme.lock` is not complete", "esta entrada de `rythme.lock` no está completa"),
        (
            r#"# The exact commit of each dependency from git, written by `rythme install`.
# Keep this file with the project, so that everyone gets the same code.
"#,
            r#"# El commit exacto de cada dependencia que viene de git, escrito por `rythme install`.
# Guarda este archivo con el proyecto, para que todo el mundo tenga el mismo código.
"#,
        ),
        // crates/rythme-syntax/src/mistakes.rs
        ("missing `{close}`", "falta `{close}`"),
        ("this `{bracket}` is never closed", "este `{bracket}` nunca se cierra"),
        ("add `{close}` before `{next}`", "añade `{close}` antes de `{next}`"),
        ("add `{close}` at the end of line {line}", "añade `{close}` al final de la línea {line}"),
        ("Add `{close}`", "Añadir `{close}`"),
        ("add `{close}` after its last element", "añade `{close}` después de su último elemento"),
        ("`{word}` is written `{new}`", "`{word}` se escribe `{new}`"),
        ("write `{new}`", "escribe `{new}`"),
        ("the keywords of Rythme are in English", "las palabras clave de Rythme están en inglés"),
        ("write `if condition then ... else ... end`", "escribe `if condición then ... else ... end`"),
        ("write `for x in list do ... end`", "escribe `for x in lista do ... end`"),
        ("write `while condition do ... end`", "escribe `while condición do ... end`"),
        ("a function starts with `fn`, not with `{word}`", "una función empieza por `fn`, no por `{word}`"),
        ("write `{new}`, then its lines, then `end`", "escribe `{new}`, luego sus líneas, luego `end`"),
        ("to know if a list, a text or a dict contains a value, write `{new}`", "para saber si una lista, un texto o un diccionario contiene un valor, escribe `{new}`"),
        ("to compare two values, write `{new}`", "para comparar dos valores, escribe `{new}`"),
        ("write `{name} {sign} {value}`, without `{ty}`", "escribe `{name} {sign} {value}`, sin `{ty}`"),
        ("a name is written in one word: `{name} {sign} {value}`", "un nombre se escribe en una sola palabra: `{name} {sign} {value}`"),
        ("add `end` on its own line, after line {line}", "añade `end` en su propia línea, después de la línea {line}"),
        ("after `=`, a function has only one expression", "después de `=`, una función tiene una sola expresión"),
        ("remove this `=` to write several lines", "quita este `=` para escribir varias líneas"),
        ("write `{first}`, then `{second}`", "escribe `{first}`, y luego `{second}`"),
        ("remove this `{sign}`", "quita este `{sign}`"),
        ("nothing opens this `{sign}`: remove it, or write the missing `{opening}` before it", "nada abre este `{sign}`: quítalo, o escribe antes el `{opening}` que falta"),
        ("`{word}` is a word of the language, not a name", "`{word}` es una palabra del lenguaje, no un nombre"),
        ("choose another name, like `{word}_`", "elige otro nombre, como `{word}_`"),
        ("the sign that divides is `/`: `{a} / {b}`", "el signo que divide es `/`: `{a} / {b}`"),
        ("a number is written without commas: `{new}`", "un número se escribe sin comas: `{new}`"),
        ("a decimal number is written with a point: `{whole}.{digits}`; thousands are written without a comma: `{new}`", "un número decimal se escribe con un punto: `{whole}.{digits}`; los miles se escriben sin coma: `{new}`"),
        ("a decimal number is written with a point: `{whole}.{digits}`", "un número decimal se escribe con un punto: `{whole}.{digits}`"),
        ("several values go in a list, between `[` and `]`: `{new}`", "varios valores van en una lista, entre `[` y `]`: `{new}`"),
        ("to change two elements, give the name a new list: `{xs} = {set}({set}({xs} {at_a} {v}) {at_b} {w})`", "para cambiar dos elementos, da al nombre una lista nueva: `{xs} = {set}({set}({xs} {at_a} {v}) {at_b} {w})`"),
        ("if condition then value else other_value", "if condición then valor else otro_valor"),
        ("the condition comes first: `{new}`", "la condición va primero: `{new}`"),
        ("comments start with `#`, and the documentation of a function with `##`, on the line above its `fn`", "los comentarios empiezan por `#`, y la documentación de una función por `##`, en la línea de encima de su `fn`"),
        ("a text starts and ends with one `\"`, even on several lines", "un texto empieza y termina con una sola `\"`, incluso en varias líneas"),
        ("a function gives the new value back: `fn {name}({given}) = {total} {op} {added}`", "una función devuelve el valor nuevo: `fn {name}({given}) = {total} {op} {added}`"),
        ("a function cannot change `{total}`, it gives the new value back: `fn {name}({all}) = {total} {op} {added}`, then `{total} = {call}`", "una función no puede cambiar `{total}`, devuelve el valor nuevo: `fn {name}({all}) = {total} {op} {added}`, y luego `{total} = {call}`"),
        ("`{n}%` is written `{n} / 100`: `%` gives the remainder of a division", "`{n}%` se escribe `{n} / 100`: `%` da el resto de una división"),
        ("a value is missing after `{sign}`", "falta un valor después de `{sign}`"),
        ("write the rest here", "escribe aquí lo que falta"),
        ("a `for` cannot build a list or a dict", "un `for` no puede construir una lista ni un diccionario"),
        ("use `map` and `filter`: `map(xs fn(x) = x * 2)`, `filter(xs fn(x) = x > 1)`", "usa `map` y `filter`: `map(xs fn(x) = x * 2)`, `filter(xs fn(x) = x > 1)`"),
        ("to count, write `for {i} in 1..10 do` (10 is included), or `for {i} in 0..10 |> step_by(2) do` to count by 2; for another condition, use `while`", "para contar, escribe `for {i} in 1..10 do` (10 incluido), o `for {i} in 0..10 |> step_by(2) do` para contar de 2 en 2; para otra condición, usa `while`"),
        ("a type does not end with `?`", "un tipo no termina en `?`"),
        ("a value that may be missing is an `Option`: write `Option({ty})`", "un valor que puede faltar es una `Option`: escribe `Option({ty})`"),
        ("the types inside a type go between parentheses", "los tipos dentro de un tipo van entre paréntesis"),
        ("write `List(Text)`", "escribe `List(Text)`"),
        ("the type of a parameter comes after a colon, and may be left out: `a: {ty}`, or just `a`", "el tipo de un parámetro va después de dos puntos, y es opcional: `a: {ty}`, o solo `a`"),
        // crates/rythme-syntax/src/parser.rs
        (
            r#"a `for` loop is written:
  for x in list do
    print(x)
  end"#,
            r#"un bucle `for` se escribe:
  for x in lista do
    print(x)
  end"#,
        ),
        ("a `for` loop needs no parentheses or braces: `for x in list do ... end`", "un bucle `for` no necesita paréntesis ni llaves: `for x in lista do ... end`"),
        ("a name after `for`", "un nombre después de `for`"),
        ("`in`", "`in`"),
        ("write the names without commas: `for [{a} {b}] in` for a list of pairs, like `enumerate(xs)`, or `for {a} {b} in` for a dict (its key and its value)", "escribe los nombres sin comas: `for [{a} {b}] in` para una lista de pares, como `enumerate(xs)`, o `for {a} {b} in` para un diccionario (su clave y su valor)"),
        ("`do`", "`do`"),
        ("the body of a loop starts with `do` and ends with `end`, not with `:` or braces", "el cuerpo de un bucle empieza con `do` y termina con `end`, no con `:` ni con llaves"),
        ("a case of `match` gives one expression; for a result on several lines, write `do` after `->`, then the lines, then `end`:\n  Ok(x) -> do\n    y = x + 1\n    y * 2\n  end\nor move the lines into a function: `Ok(x) -> handle(x)`", "un caso de `match` da una sola expresión; para un resultado en varias líneas, escribe `do` después de `->`, luego las líneas, luego `end`:\n  Ok(x) -> do\n    y = x + 1\n    y * 2\n  end\no pon las líneas en una función: `Ok(x) -> tratar(x)`"),
        ("`{name}` is read as a value here, not called, because the code gives it a value (line {line}): to call it, put its argument in parentheses, like `{name}([1 2])`", "`{name}` se lee aquí como un valor, no se llama, porque el código le da un valor (línea {line}): para llamarla, pon su argumento entre paréntesis, como `{name}([1 2])`"),
        ("Rythme has no `condition ? a : b`", "Rythme no tiene `condición ? a : b`"),
        ("`?` does not choose between two values", "`?` no elige entre dos valores"),
        ("write `if condition then a else b`, like `if x > 2 then \"big\" else \"small\"`", "escribe `if condición then a else b`, como `if x > 2 then \"grande\" else \"pequeño\"`"),
        ("after a value, `?` takes it out of `Some(x)` or `Ok(x)` and stops on `None` or `Err(e)`; at the end of a name, it is part of the name (`even?`)", "después de un valor, `?` lo saca de `Some(x)` u `Ok(x)` y se detiene en `None` o `Err(e)`; al final de un nombre, forma parte del nombre (`even?`)"),
        ("all the definitions of `{name}` must have the same number of parameters", "todas las definiciones de `{name}` deben tener el mismo número de parámetros"),
        ("{} parameter(s) here", "{} parámetro(s) aquí"),
        ("expected {expected}, found {found}", "se esperaba {expected}, pero se encontró {found}"),
        ("expected {expected} here", "se esperaba {expected} aquí"),
        ("to compare two values, use `==`", "para comparar dos valores, usa `==`"),
        ("use `->` in `match` cases; a dict is built with `dict([[key value] ...])`", "usa `->` en los casos de un `match`; un diccionario se construye con `dict([[clave valor] ...])`"),
        ("use `and` to combine conditions", "usa `and` para combinar condiciones"),
        ("use `or` to combine conditions", "usa `or` para combinar condiciones"),
        ("use `not` to negate a condition: `not done`", "usa `not` para negar una condición: `not hecho`"),
        ("Rythme does not use braces for blocks: write `do` ... `end`, or put a function body on the following lines and finish with `end`", "Rythme no usa llaves para los bloques: escribe `do` ... `end`, o pon el cuerpo de una función en las líneas siguientes y termina con `end`"),
        ("Rythme does not use `:` to start a block; see `rythme help syntax`", "Rythme no usa `:` para empezar un bloque; consulta `rythme help syntax`"),
        ("`{word}` is not used in Rythme", "`{word}` no se usa en Rythme"),
        ("comes from another language", "viene de otro lenguaje"),
        ("unexpected here: {found}", "inesperado aquí: {found}"),
        ("the statement should end before this", "la instrucción debería terminar antes de esto"),
        ("to call a function, use parentheses: `{call}`", "para llamar a una función, usa paréntesis: `{call}`"),
        (
            "to go through a list, write `for name in names do print(name) end`; to give a function, `fn(x) = ...`",
            "para recorrer una lista, escribe `for nombre in nombres do print(nombre) end`; para dar una función, `fn(x) = ...`",
        ),
        ("`else` must follow `if condition then value`; on several lines, an `if` is closed by `end`, after its `else`", "`else` debe seguir a `if condición then valor`; en varias líneas, un `if` se cierra con `end`, después de su `else`"),
        ("put each statement on its own line", "pon cada instrucción en su propia línea"),
        ("`{word}` can only be used at the top level of a file", "`{word}` solo se puede usar en el nivel superior de un archivo"),
        ("move it outside of the function or block", "sácalo de la función o del bloque"),
        ("an `async fn` can only be defined at the top level of a file", "una `async fn` solo se puede definir en el nivel superior de un archivo"),
        ("move it outside of the function or block: its task runs on its own, apart from the values around it", "sácala de la función o del bloque: su tarea se ejecuta sola, aparte de los valores que la rodean"),
        ("before `=` comes a name or a pattern, like `[first ..rest]`, `{{name ..}}` or `Some(x)`", "antes de `=` va un nombre o un patrón, como `[primero ..resto]`, `{{nombre ..}}` o `Some(x)`"),
        ("`=`", "`=`"),
        ("`{sign}=` changes a name, and this is not a name", "`{sign}=` cambia un nombre, y esto no es un nombre"),
        ("not a name", "no es un nombre"),
        ("a record pattern cannot give a name to the other fields", "un patrón de registro no puede dar nombre a los demás campos"),
        ("write `{{name ..}}` to ignore the other fields; for a record without some fields, use `remove(record \"name\")`", "escribe `{{nombre ..}}` para ignorar los demás campos; para un registro sin algunos campos, usa `remove(registro \"nombre\")`"),
        ("only a function can have a name that ends with `?`", "solo una función puede tener un nombre que termine en `?`"),
        ("define it with `fn`: `fn {s}(x) = ...`; for a value, use a name without `?`", "defínela con `fn`: `fn {s}(x) = ...`; para un valor, usa un nombre sin `?`"),
        ("invalid `..` in this pattern", "`..` no válido en este patrón"),
        ("`..name` must be last: `[first ..rest]`", "`..nombre` debe ir al final: `[primero ..resto]`"),
        ("cannot give a value to this", "no se puede dar un valor a esto"),
        ("this is not a name", "esto no es un nombre"),
        ("`=` gives a name to a value", "`=` da un nombre a un valor"),
        ("to define a function, write `fn name(x) = ...`", "para definir una función, escribe `fn nombre(x) = ...`"),
        ("a function name", "un nombre de función"),
        ("`(` and the parameters", "`(` y los parámetros"),
        ("even without parameters, write the parentheses: `fn greet() = print(\"hi\")`", "incluso sin parámetros, escribe los paréntesis: `fn saludar() = print(\"hola\")`"),
        ("functions use `=`, not `{arrow}`", "las funciones usan `=`, no `{arrow}`"),
        ("write `fn(x) = x * 2`", "escribe `fn(x) = x * 2`"),
        ("`=` or a new line", "`=` o una línea nueva"),
        (
            r#"a function is written `fn name(x) = expression`,
or with its body on the following lines, finished by `end`"#,
            r#"una función se escribe `fn nombre(x) = expresión`,
o con su cuerpo en las líneas siguientes, terminado con `end`"#,
        ),
        ("type names start with an uppercase letter", "los nombres de tipo empiezan por mayúscula"),
        ("write `type {cap} = ...`", "escribe `type {cap} = ...`"),
        ("a type name", "un nombre de tipo"),
        ("example: `type Shape = Circle(radius) | Square(side)`", "ejemplo: `type Forma = Circulo(radio) | Cuadrado(lado)`"),
        ("variant names start with an uppercase letter", "los nombres de variante empiezan por mayúscula"),
        ("write `{cap}`", "escribe `{cap}`"),
        ("a variant name, like `Circle`", "un nombre de variante, como `Circulo`"),
        ("a field name", "un nombre de campo"),
        ("fields are named in lowercase: `Circle(radius)`", "los campos se nombran en minúsculas: `Circulo(radio)`"),
        ("the name of the test, as a text", "el nombre de la prueba, como texto"),
        ("example: `test \"addition works\" = assert_eq(1 + 1 2)`", "ejemplo: `test \"la suma funciona\" = assert_eq(1 + 1 2)`"),
        ("write the name of the file without `.ry`", "escribe el nombre del archivo sin `.ry`"),
        ("example: `use {path}`", "ejemplo: `use {path}`"),
        ("a name for the file, in lowercase", "un nombre para el archivo, en minúsculas"),
        ("example: `use geometry as geo`, then `geo.area(2)`", "ejemplo: `use geometria as geo`, y luego `geo.area(2)`"),
        ("the name of a file", "el nombre de un archivo"),
        ("example: `use geometry` for the file `geometry.ry`, then `geometry.area(2)`", "ejemplo: `use geometria` para el archivo `geometria.ry`, y luego `geometria.area(2)`"),
        ("for a file whose name starts with an uppercase letter, write its path as a text: `use \"Shapes.ry\" as shapes`", "para un archivo cuyo nombre empieza por mayúscula, escribe su ruta como texto: `use \"Formas.ry\" as formas`"),
        ("the end of the expression", "el final de la expresión"),
        ("comparisons cannot be chained", "las comparaciones no se pueden encadenar"),
        ("combine them with `and`: `a < b and b < c`", "combínalas con `and`: `a < b and b < c`"),
        ("`{sym}` cannot follow a `|>` step directly", "`{sym}` no puede seguir directamente a un paso `|>`"),
        (
            r#"`|>` comes after the calculations: put the pipeline in parentheses,
like `(x |> f) {sym} 1`, or continue it with a function: `x |> f |> fn(v) = v {sym} 1`"#,
            r#"`|>` va después de los cálculos: pon la cadena entre paréntesis,
como `(x |> f) {sym} 1`, o continúala con una función: `x |> f |> fn(v) = v {sym} 1`"#,
        ),
        ("a block must follow a call", "un bloque debe seguir a una llamada"),
        ("not given to a function", "no se da a ninguna función"),
        ("a function without a name is written `fn(x) = x * 2`: `xs |> map(fn(x) = x * 2)`", "una función sin nombre se escribe `fn(x) = x * 2`: `xs |> map(fn(x) = x * 2)`"),
        ("`unless` was removed in Rythme 3.0", "`unless` se retiró en Rythme 3.0"),
        ("write `if not`", "escribe `if not`"),
        (r#"write the opposite with `not`: `if not ready then "wait" else "go"`"#, r#"escribe lo contrario con `not`: `if not listo then "esperar" else "salir"`"#),
        ("Replace with `if not`", "Reemplazar por `if not`"),
        ("a call without parentheses was removed in Rythme 3.0", "una llamada sin paréntesis se retiró en Rythme 3.0"),
        ("write `{name}(...)`", "escribe `{name}(...)`"),
        (r#"a call always puts its arguments between parentheses: `print("Hello")`, `print(x y)`"#, r#"una llamada siempre pone sus argumentos entre paréntesis: `print("Hola")`, `print(x y)`"#),
        ("Write `{name}(...)`", "Escribir `{name}(...)`"),
        ("a block `{{ |x| ... }}` was removed in Rythme 3.0", "un bloque `{{ |x| ... }}` se retiró en Rythme 3.0"),
        ("a block", "un bloque"),
        ("a block `do |x| ... end` was removed in Rythme 3.0", "un bloque `do |x| ... end` se retiró en Rythme 3.0"),
        ("give the function inside the parentheses of the call: `xs.map(fn(x) = x * 2)`", "da la función entre los paréntesis de la llamada: `xs.map(fn(x) = x * 2)`"),
        ("Write the block as `fn(...)`", "Escribir el bloque con `fn(...)`"),
        ("`,` or `|`", "`,` o `|`"),
        ("the parameters of a block go between bars: `do |name, age| ... end`", "los parámetros de un bloque van entre barras: `do |nombre, edad| ... end`"),
        ("`}}`", "`}}`"),
        ("the block starts here", "el bloque empieza aquí"),
        ("a field or function name after `.`", "un nombre de campo o de función después de `.`"),
        ("an expression", "una expresión"),
        ("`]`", "`]`"),
        ("`,` or `{closing}`", "`,` o `{closing}`"),
        ("this code is nested too deeply (more than {MAX_NESTING} levels)", "este código está anidado demasiado (más de {MAX_NESTING} niveles)"),
        ("split it into several named values or functions", "divídelo en varios valores o funciones con nombre"),
        ("this expression is too long or nested too deeply (more than {MAX_DEPTH} levels)", "esta expresión es demasiado larga o está anidada demasiado (más de {MAX_DEPTH} niveles)"),
        (
            r#"split it into several named values or functions;
to combine many values, put them in a list: `sum([a b c])`, `join([x y z])`"#,
            r#"divídela en varios valores o funciones con nombre;
para combinar muchos valores, ponlos en una lista: `sum([a b c])`, `join([x y z])`"#,
        ),
        ("Rythme has no tuples", "Rythme no tiene tuplas"),
        ("group values in a list `[a b]` or a record `{{x: a y: b}}`", "agrupa los valores en una lista `[a b]` o un registro `{{x: a y: b}}`"),
        ("`)`", "`)`"),
        ("a named function cannot be used inside an expression", "una función con nombre no se puede usar dentro de una expresión"),
        ("define it on its own line, or use an anonymous function: `fn(x) = x * 2`", "defínela en su propia línea, o usa una función anónima: `fn(x) = x * 2`"),
        ("comments start with `#`", "los comentarios empiezan por `#`"),
        ("a record is written `{{name: \"Ada\" age: 36}}`; for a block of code, use `do ... end`", "un registro se escribe `{{nombre: \"Ada\" edad: 36}}`; para un bloque de código, usa `do ... end`"),
        ("`:` and a value", "`:` y un valor"),
        ("`then`", "`then`"),
        ("an `{word}` is written: `{word} condition then value else other_value`", "un `{word}` se escribe: `{word} condición then valor else otro_valor`"),
        ("`end`", "`end`"),
        ("its next case is not read", "su caso siguiente no se lee"),
        ("its value is used: it needs both cases", "su valor se usa: necesita los dos casos"),
        ("expected `else` here", "se esperaba `else` aquí"),
        ("write `else if`", "escribe `else if`"),
        (
            r#"on several lines, an `if` is closed by `end`:
  if age >= 18 then
    print("adult")
  end"#,
            r#"en varias líneas, un `if` se cierra con `end`:
  if edad >= 18 then
    print("adulto")
  end"#,
        ),
        ("a new line", "una línea nueva"),
        (
            r#"write each case on its own line, then `end`:
  match x
    0 -> "zero"
    _ -> "other"
  end"#,
            r#"escribe cada caso en su propia línea, y luego `end`:
  match x
    0 -> "cero"
    _ -> "otro"
  end"#,
        ),
        ("no `|` is needed before a case", "no hace falta `|` antes de un caso"),
        ("write each case as `pattern -> result`", "escribe cada caso como `patrón -> resultado`"),
        ("`->`", "`->`"),
        ("each case is written `pattern -> result`", "cada caso se escribe `patrón -> resultado`"),
        ("put each case on its own line", "pon cada caso en su propia línea"),
        ("a `match` needs at least one case", "un `match` necesita al menos un caso"),
        ("a number after `..`", "un número después de `..`"),
        ("only a text can come before `+` in a pattern", "solo un texto puede ir antes de `+` en un patrón"),
        ("to look at the end of a text, use a guard: `s if ends_with(s \"!\") -> ...`", "para mirar el final de un texto, usa una condición: `s if ends_with(s \"!\") -> ...`"),
        ("after `+`, a pattern takes a name or `_`", "después de `+`, un patrón lleva un nombre o `_`"),
        ("a pattern cannot contain `{{...}}`", "un patrón no puede contener `{{...}}`"),
        ("use a guard instead: `s if s == \"...\" -> ...`", "usa una condición en su lugar: `s if s == \"...\" -> ...`"),
        ("`..rest` must be the last element: `[first ..rest]`", "`..resto` debe ser el último elemento: `[primero ..resto]`"),
        ("`:` and a pattern", "`:` y un patrón"),
        ("a pattern", "un patrón"),
        ("patterns look like: `x`, `_`, `0`, `\"text\"`, `:ok`, `Some(x)`, `[first ..rest]`, `{{name}}`", "los patrones son como: `x`, `_`, `0`, `\"texto\"`, `:ok`, `Some(x)`, `[primero ..resto]`, `{{nombre}}`"),
        ("the ends of a range in a pattern are whole numbers of 64 bits at most", "los extremos de un intervalo en un patrón son números enteros de 64 bits como máximo"),
        ("too large for a range", "demasiado grande para un intervalo"),
        ("compare with a guard instead: `n if n >= low and n <= high -> ...`; a range still matches large numbers between its ends, and a decimal end like `1.0e30` works too", "compara mejor con una condición: `n if n >= bajo and n <= alto -> ...`; un intervalo sigue aceptando los números grandes entre sus extremos, y un extremo decimal como `1.0e30` también funciona"),
        ("a range in a pattern goes from a number to a number", "un intervalo en un patrón va de un número a un número"),
        ("not a number", "no es un número"),
        ("the arguments of a call without parentheses follow its name, on its line: `print a b` (or `print a, b`)", "los argumentos de una llamada sin paréntesis siguen a su nombre, en su línea: `print a b` (o `print a, b`)"),
        ("write the numbers themselves, like `1..9` or `0.0..0.5`; to compare with names, use a guard: `n if n >= low and n <= high -> ...`", "escribe los números mismos, como `1..9` o `0.0..0.5`; para comparar con nombres, usa una condición: `n if n >= bajo and n <= alto -> ...`"),
        ("a text that starts with a text is written `\"Mr \" + name`: `name` is the rest of the text", "un texto que empieza por un texto se escribe `\"Sr. \" + nombre`: `nombre` es el resto del texto"),
        ("missing `end` to close this `{what}`", "falta `end` para cerrar este `{what}`"),
        ("this `{what}` is never closed", "este `{what}` nunca se cierra"),
        ("the code ends here", "el código termina aquí"),
        ("add `end` on its own line after the last line of the block", "añade `end` en su propia línea después de la última línea del bloque"),
        (
            r#"this `end` closes nothing. A loop or an `if` whose body follows on the same line is complete without `end`:
  for x in xs do print(x)
To give it several lines, start them on the line after `do` (or `then`):
  for x in xs do
    print(x)
  end"#,
            r#"este `end` no cierra nada. Un bucle o un `if` cuyo cuerpo sigue en la misma línea está completo sin `end`:
  for x in xs do print(x)
Para darle varias líneas, empiézalas en la línea que sigue a `do` (o a `then`):
  for x in xs do
    print(x)
  end"#,
        ),
        (
            r#"a `while` loop is written:
  while i < 10 do
    i += 1
  end"#,
            r#"un bucle `while` se escribe:
  while i < 10 do
    i += 1
  end"#,
        ),
        ("to keep both, give one of them another name", "para conservar las dos, da otro nombre a una de ellas"),
        (
            r#"a record needs no type: write it directly, like `{{name: "Ada" age: 36}}`;
to make a type of your own, give it a constructor: `type {name} = {name}({fields})`"#,
            r#"un registro no necesita un tipo: escríbelo directamente, como `{{nombre: "Ada" edad: 36}}`;
para crear tu propio tipo, dale un constructor: `type {name} = {name}({fields})`"#,
        ),
        ("`a..b` includes `b`: `0..2` is `[0 1 2]`; to stop before `n`, write `0..n - 1`", "`a..b` incluye `b`: `0..2` es `[0 1 2]`; para parar antes de `n`, escribe `0..n - 1`"),
        ("for a default value, write `unwrap_or({left} {default})`", "para un valor por defecto, escribe `unwrap_or({left} {default})`"),
        ("`??` is not an operator in Rythme: this is `?` twice, then another value", "`??` no es un operador en Rythme: aquí es `?` dos veces, y luego otro valor"),
        ("`??` is not an operator in Rythme", "`??` no es un operador en Rythme"),
        ("the fields of a record are names; for any other key, use a dict: `dict([[{key} \"a\"]])`", "los campos de un registro son nombres; para cualquier otra clave, usa un diccionario: `dict([[{key} \"a\"]])`"),
        ("for a field whose name is in `{key}`, write `put(record {key} value)`, or `from_entries([[{key} value]])`", "para un campo cuyo nombre está en `{key}`, escribe `put(registro {key} valor)`, o `from_entries([[{key} valor]])`"),
        (
            r#"on several lines, write `then`, then `end` after the last line:
  {word} {cond} then
    ...
  end"#,
            r#"en varias líneas, escribe `then`, y luego `end` después de la última línea:
  {word} {cond} then
    ...
  end"#,
        ),
        // src/project.rs
        ("no folder to keep the packages in", "no hay ninguna carpeta donde guardar los paquetes"),
        ("set the variable RYTHME_HOME to a folder, like `RYTHME_HOME=~/.rythme`", "da una carpeta a la variable RYTHME_HOME, como `RYTHME_HOME=~/.rythme`"),
        ("the folder `{p}`", "la carpeta `{p}`"),
        ("run `rythme install` here, in the folder of the project", "ejecuta `rythme install` aquí, en la carpeta del proyecto"),
        ("run `rythme install` in `{root}`, the folder of the project", "ejecuta `rythme install` en `{root}`, la carpeta del proyecto"),
        ("the folder `{p}` of the package `{name}` does not exist", "la carpeta `{p}` del paquete `{name}` no existe"),
        ("fix its `path` in `rythme.toml`", "corrige su `path` en `rythme.toml`"),
        ("the package `{name}` is not installed", "el paquete `{name}` no está instalado"),
        ("`rythme.toml` asks for it from {}", "`rythme.toml` lo pide desde {}"),
        ("`{shown_dir}` is not a Rythme package: it has no `rythme.toml`", "`{shown_dir}` no es un paquete de Rythme: no tiene `rythme.toml`"),
        ("use one of its files: `use {package}/file`", "usa uno de sus archivos: `use {package}/archivo`"),
        ("the package `{package}` has no file `{entry}`", "el paquete `{package}` no tiene el archivo `{entry}`"),
        ("the package `{package}` has no file `{wanted}`", "el paquete `{package}` no tiene el archivo `{wanted}`"),
        ("did you mean `use {prefix}{best}`?", "¿quisiste decir `use {prefix}{best}`?"),
        ("its files there are: {}", "sus archivos ahí son: {}"),
        ("did you mean `use {best}/{rest}`?", "¿quisiste decir `use {best}/{rest}`?"),
        ("in this project, `use` also reaches the files of the packages {}", "en este proyecto, `use` también llega a los archivos de los paquetes {}"),
        ("the program `git` was not found", "no se encontró el programa `git`"),
        ("Rythme uses git to download the dependencies that come from git", "Rythme usa git para descargar las dependencias que vienen de git"),
        ("install Git (https://git-scm.com), then run `rythme install` again; dependencies with `path` do not need it", "instala Git (https://git-scm.com), y luego vuelve a ejecutar `rythme install`; las dependencias con `path` no lo necesitan"),
        ("git says: {said}", "git dice: {said}"),
        ("the tag `{t}` of `{name}` does not exist in `{url}`", "el tag `{t}` de `{name}` no existe en `{url}`"),
        ("the commit `{c}` of `{name}` does not exist in `{url}`", "el commit `{c}` de `{name}` no existe en `{url}`"),
        ("did you mean `tag = \"{best}\"`?", "¿quisiste decir `tag = \"{best}\"`?"),
        ("its tags are: {}", "sus tags son: {}"),
        ("it has no tags: give a `commit` instead", "no tiene tags: da un `commit` en su lugar"),
        ("cannot write in `{}`: {e}", "no se puede escribir en `{}`: {e}"),
        ("cannot download `{name}` from `{url}`", "no se puede descargar `{name}` desde `{url}`"),
        ("cannot take the commit `{commit}` of `{name}`", "no se puede tomar el commit `{commit}` de `{name}`"),
        ("no `rythme.toml` in this folder or above it", "no hay ningún `rythme.toml` en esta carpeta ni en las de encima"),
        ("go to the folder of a project, or create one with `rythme new NAME`", "ve a la carpeta de un proyecto, o crea uno con `rythme new NOMBRE`"),
        ("`{name}` has no dependencies: add them under `[dependencies]` in `rythme.toml`", "`{name}` no tiene dependencias: añádelas bajo `[dependencies]` en `rythme.toml`"),
        ("Installing the dependencies of `{name}`", "Instalando las dependencias de `{name}`"),
        ("the folder `{p}` of the package `{dep_name}` does not exist", "la carpeta `{p}` del paquete `{dep_name}` no existe"),
        ("folder {p}", "carpeta {p}"),
        ("downloaded", "descargado"),
        ("already there", "ya estaba"),
        ("`{dep_name}` is not a Rythme package: `{shown_dir}` has no `rythme.toml`", "`{dep_name}` no es un paquete de Rythme: `{shown_dir}` no tiene `rythme.toml`"),
        ("a package is a project made by `rythme new`: its `rythme.toml`, and its files in `src/`", "un paquete es un proyecto creado con `rythme new`: su `rythme.toml`, y sus archivos en `src/`"),
        ("  ✓ {dep_name} {version}: {line}", "  ✓ {dep_name} {version}: {line}"),
        ("cannot write `{}`: {e}", "no se puede escribir `{}`: {e}"),
        ("{count} package(s) ready", "{count} paquete(s) listo(s)"),
        ("{count} package(s) ready ({more} needed by the other ones)", "{count} paquete(s) listo(s) ({more} pedido(s) por los demás)"),
        ("which name? Example: rythme new hello", "¿qué nombre? Ejemplo: rythme new hola"),
        ("`rythme new` takes one name, like `rythme new hello`", "`rythme new` recibe un solo nombre, como `rythme new hola`"),
        ("try `rythme new {b}`", "prueba `rythme new {b}`"),
        ("`{shown_dir}` already exists", "`{shown_dir}` ya existe"),
        ("choose another name, or another folder", "elige otro nombre, u otra carpeta"),
        ("Created the project `{name}`:", "Proyecto `{name}` creado:"),
        ("Next: `cd {shown_dir}`, then `rythme run` to run it and `rythme test` to test it (see `rythme help projects`)", "Siguiente paso: `cd {shown_dir}`, y luego `rythme run` para ejecutarlo y `rythme test` para probarlo (consulta `rythme help projects`)"),
        ("greeting", "saludo"),
        ("hello", "hola"),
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
            r#"# El proyecto: `rythme run`, `rythme test` y `rythme check` en esta carpeta.
name = "{name}"
version = "0.1.0"
entry = "src/main.ry"

[dependencies]
# Desde git, en un tag o un commit, y luego `rythme install`:
# mathlib = {{ git = "https://github.com/alguien/mathlib", tag = "v1.0.0" }}
# Desde una carpeta:
# herramientas = {{ path = "../herramientas" }}
"#,
        ),
        (
            r#"# The program: `rythme run` in the folder of the project.
use {module}

print({module}.{func}("World"))
"#,
            r#"# El programa: `rythme run` en la carpeta del proyecto.
use {module}

print({module}.{func}("mundo"))
"#,
        ),
        (
            r#"## A greeting for `name`.
fn {func}(name) = "Hello, {{name}}!"
"#,
            r#"## Un saludo para `nombre`.
fn {func}(nombre) = "¡Hola, {{nombre}}!"
"#,
        ),
        (
            r#"# The tests: `rythme test` in the folder of the project.
use {name}/{module}

test "{func}" = assert_eq({module}.{func}("Ada") "Hello, Ada!")
"#,
            r#"# Las pruebas: `rythme test` en la carpeta del proyecto.
use {name}/{module}

test "{func}" = assert_eq({module}.{func}("Ada") "¡Hola, Ada!")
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

Un proyecto [Rythme](https://github.com/maxlestage/Rythme).

```sh
rythme run        # ejecutar el programa (src/main.ry)
rythme test       # ejecutar las pruebas (tests/)
rythme check      # encontrar problemas sin ejecutar
rythme fmt        # dar al código su formato oficial
rythme build      # hacer un programa para regalar
rythme install    # descargar las dependencias de rythme.toml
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
            r#"# Los archivos que git no guarda (guarda rythme.lock).
.DS_Store
Thumbs.db
*.swp
*~
"#,
        ),
        ("src/greeting.ry", "src/saludo.ry"),
        ("tests/greeting_test.ry", "tests/saludo_test.ry"),
        ("if `{first}` is a package, add it to [dependencies] of rythme.toml: `rythme add {first}`", "si `{first}` es un paquete, añádelo a las [dependencies] de rythme.toml: `rythme add {first}`"),
        ("it is the project of the current folder: `rythme run` runs it, without a name", "es el proyecto de la carpeta actual: `rythme run` lo ejecuta, sin nombre"),
        ("it is a project: `cd {folder}`, then `rythme run` (or `rythme test`, `rythme build`)", "es un proyecto: `cd {folder}`, y luego `rythme run` (o `rythme test`, `rythme build`)"),
        ("to give arguments to the program of the project: `rythme run -- {words}`", "para dar argumentos al programa del proyecto: `rythme run -- {words}`"),
        ("it is the program of the project: write this file, or name another one in rythme.toml, like `entry = \"{other}\"`", "es el programa del proyecto: escribe este archivo, o nombra otro en rythme.toml, como `entry = \"{other}\"`"),
        ("the program of the project", "el programa del proyecto"),
        ("write this file, or correct its name here", "escribe este archivo, o corrige su nombre aquí"),
        ("`rythme new` creates the folder of the project: give its name", "`rythme new` crea la carpeta del proyecto: da su nombre"),
        ("like `rythme new hello`", "como `rythme new hola`"),
        ("this folder is already a project: it has a `rythme.toml`", "esta carpeta ya es un proyecto: tiene un `rythme.toml`"),
        (
            r#"to turn an existing folder into a project, write a file `rythme.toml` in it, with your names:
name = "{name}"
version = "0.1.0"
entry = "{entry}""#,
            r#"para convertir en proyecto una carpeta que ya existe, escribe en ella un archivo `rythme.toml`, con tus nombres:
name = "{name}"
version = "0.1.0"
entry = "{entry}""#,
        ),
        ("# The program made by `rythme build` (a folder {name}/ is kept).", "# El programa hecho por `rythme build` (una carpeta {name}/ se conserva)."),
        // crates/rythme-syntax/src/removed.rs
        ("Rythme 3.0 has one way to write each thing; `rythme fix` rewrites this for you", "Rythme 3.0 tiene una sola forma de escribir cada cosa; `rythme fix` te lo reescribe"),
        // src/repl.rs
        ("usage: :explain CODE, like :explain E003   (codes: {})", "uso: :explain CÓDIGO, como :explain E003   (códigos: {})"),
        (":help for help, :quit to leave", ":help para la ayuda, :quit para salir"),
        ("(type :quit to leave)", "(escribe :quit para salir)"),
        ("(cancelled)", "(cancelado)"),
        ("cannot read what is typed: {e}", "no se puede leer lo que se escribe: {e}"),
        ("usage: :doc NAME (a function, a topic...)", "uso: :doc NOMBRE (una función, un tema...)"),
        ("usage: :load file.ry", "uso: :load archivo.ry"),
        ("{} loaded", "{} cargado"),
        ("Everything was forgotten.", "Todo se ha olvidado."),
        ("Messages are now in English.", "Los mensajes ahora están en español."),
        ("usage: :lang fr  (or another of {codes})", "uso: :lang es  (u otro de {codes})"),
        ("usage: :steps EXPRESSION, like :steps fib(4)", "uso: :steps EXPRESIÓN, como :steps fib(4)"),
        ("Nothing defined yet.", "Aún no hay nada definido."),
        ("unknown command `{other}`", "comando desconocido `{other}`"),
        (" — did you mean `{best}`?", " — ¿quisiste decir `{best}`?"),
        (":help lists the commands", ":help lista los comandos"),
        ("you are already in Rythme: type :quit to go back to the terminal, then `{line}`", "ya estás en Rythme: escribe :quit para volver a la terminal, y luego `{line}`"),
        ("you are already in Rythme: type some code, or :quit to go back to the terminal", "ya estás en Rythme: escribe código, o :quit para volver a la terminal"),
        ("you are already in Rythme: type {here}, or :quit to go back to the terminal", "ya estás en Rythme: escribe {here}, o :quit para volver a la terminal"),
        // src/steps.rs
        ("unknown option `{flag}` for `rythme steps`", "opción desconocida `{flag}` para `rythme steps`"),
        ("\nthe options are: --max N, --width N (see `rythme help steps`)", "\nlas opciones son: --max N, --width N (ver `rythme help steps`)"),
        ("... (more steps, not shown: {n} are shown at most, change it with --max)", "... (más pasos, no mostrados: se muestran {n} como máximo, cámbialo con --max)"),
        ("this calculation became too deep to be shown step by step (more than {MAX_DEPTH} operations inside each other)", "este cálculo se volvió demasiado profundo para mostrarlo paso a paso (más de {MAX_DEPTH} operaciones unas dentro de otras)"),
        ("try it with smaller values, or run the program normally: `rythme file.ry`", "pruébalo con valores más pequeños, o ejecuta el programa normalmente: `rythme archivo.ry`"),
        ("the evaluation was stopped after {limit} steps: does it ever end?", "la evaluación se detuvo tras {limit} pasos: ¿termina alguna vez?"),
        ("a function that calls itself must always reach a case where it stops", "una función que se llama a sí misma siempre debe llegar a un caso en el que se detiene"),
        ("Nothing to show: this file only has definitions. Give an expression to compute, like: rythme steps file.ry \"fib(5)\"", "Nada que mostrar: este archivo solo tiene definiciones. Da una expresión que calcular, como: rythme steps archivo.ry \"fib(5)\""),
        ("`{flag}` needs a number, like `--max 50` or `--width 80` (20 at least)", "`{flag}` necesita un número, como `--max 50` o `--width 80` (20 como mínimo)"),
        (
            r#"usage: rythme steps file.ry [expression] [--max N] [--width N]
example: rythme steps fibonacci.ry "fib(4)""#,
            r#"uso: rythme steps archivo.ry [expresión] [--max N] [--width N]
ejemplo: rythme steps fibonacci.ry "fib(4)""#,
        ),
        ("a `while` stops when its condition becomes false: its body must change what the condition reads", "un `while` se detiene cuando su condición se vuelve falsa: su cuerpo debe cambiar lo que lee la condición"),
        ("... (1 more turn, not shown: {n} steps are shown at most, change it with --max)", "... (1 vuelta más, no mostrada: se muestran {n} pasos como máximo, cámbialo con --max)"),
        ("... ({turns} more turns, not shown: {n} steps are shown at most, change it with --max)", "... ({turns} vueltas más, no mostradas: se muestran {n} pasos como máximo, cámbialo con --max)"),
        ("this code changes names as it runs, and cannot be shown step by step", "este código cambia nombres al ejecutarse, y no se puede mostrar paso a paso"),
        // crates/rythme-syntax/src/suggest.rs
        ("Rythme has no `pass`: take it away; where a value is needed, `()` does nothing", "Rythme no tiene `pass`: quítalo; donde hace falta un valor, `()` no hace nada"),
        ("Rythme has no `del`: take this line away, a name you no longer need can stay. To take an element out of a list: `xs = remove_at(xs 0)`; a key out of a dict: `d = remove(d key)`", "Rythme no tiene `del`: quita esta línea, un nombre que ya no necesitas puede quedarse. Para quitar un elemento de una lista: `xs = remove_at(xs 0)`; una clave de un diccionario: `d = remove(d clave)`"),
        ("Rythme has no `{word}`: take this line away. A function can read the names of the file, but not change them: it gives the new value back, like `total = add(total 5)`", "Rythme no tiene `{word}`: quita esta línea. Una función puede leer los nombres del archivo, pero no cambiarlos: devuelve el valor nuevo, como `total = sumar(total 5)`"),
        ("go through a list with `for x in list do ... end` (`for i in 1..10 do ... end`), work on the whole list (`map`, `filter`, `fold`), or write a recursive function. See `rythme help functional`.", "recorre una lista con `for x in lista do ... end` (`for i in 1..10 do ... end`), trabaja con toda la lista (`map`, `filter`, `fold`), o escribe una función recursiva. Consulta `rythme help functional`."),
        ("a loop is written `while condition do ... end`, or `for x in list do ... end` to go through a list", "un bucle se escribe `while condición do ... end`, o `for x in lista do ... end` para recorrer una lista"),
        ("to join two lists or two texts, use `+`: `[1 2] + [3]`; for a list of lists, use `flatten`", "para juntar dos listas o dos textos, usa `+`: `[1 2] + [3]`; para una lista de listas, usa `flatten`"),
        ("in Rythme, this is called `{rythme}`", "en Rythme, esto se llama `{rythme}`"),
        ("booleans are written in lowercase: `true`", "los booleanos se escriben en minúsculas: `true`"),
        ("booleans are written in lowercase: `false`", "los booleanos se escriben en minúsculas: `false`"),
        ("Rythme has no null: use `None` for \"no value\" and `Some(x)` for a value", "Rythme no tiene null: usa `None` para «ningún valor» y `Some(x)` para un valor"),
        ("in Rythme, this is called `Some`", "en Rythme, esto se llama `Some`"),
        ("in Rythme, an error value is written `Err(...)`", "en Rythme, un valor de error se escribe `Err(...)`"),
        ("in Rythme, a success value is written `Ok(...)`", "en Rythme, un valor de éxito se escribe `Ok(...)`"),
        ("Rythme has no objects: functions receive their data as arguments, like `area(shape)` or `shape.area()`", "Rythme no tiene objetos: las funciones reciben sus datos como argumentos, como `area(forma)` o `forma.area()`"),
        ("write a range with `..`: `1..10` is the list from 1 to 10 (included), and `0..10 |> step_by(2)` counts by 2", "escribe un intervalo con `..`: `1..10` es la lista del 1 al 10 (incluido), y `0..10 |> step_by(2)` cuenta de 2 en 2"),
        ("use the operator `//` for a whole division: `7 // 2` is 3", "usa el operador `//` para una división entera: `7 // 2` es 3"),
        ("use the operator `%` for the remainder: `7 % 3` is 1", "usa el operador `%` para el resto: `7 % 3` es 1"),
        ("to put values in a text, use braces: \"total: {{x}}\"; to write a number with 2 decimals: `text(x 2)`", "para poner valores en un texto, usa llaves: \"total: {{x}}\"; para escribir un número con 2 decimales: `text(x 2)`"),
        ("read the whole file with `read_file(path)`, then cut it with `lines(text)`; the lines of the standard input are `input_lines()`", "lee el archivo entero con `read_file(ruta)`, y luego córtalo con `lines(texto)`; las líneas de la entrada estándar son `input_lines()`"),
        ("to merge two records, write `{{..a ..b}}`: the fields of `b` replace those of `a`; for two dicts or two sets, `union(a b)`", "para fusionar dos registros, escribe `{{..a ..b}}`: los campos de `b` reemplazan a los de `a`; para dos diccionarios o dos conjuntos, `union(a b)`"),
        ("write `unwrap_or(get(x key) default)`: the value, or the default if it is missing", "escribe `unwrap_or(get(x clave) por_defecto)`: el valor, o el valor por defecto si falta"),
        ("compute the average with `sum(list) / len(list)`", "calcula la media con `sum(lista) / len(lista)`"),
        ("`n.times do |i| ... end` is written `for i in 0..n - 1 do ... end`", "`n.times do |i| ... end` se escribe `for i in 0..n - 1 do ... end`"),
        ("to use another file, write `use other_file`, then `other_file.name`", "para usar otro archivo, escribe `use otro_archivo`, y luego `otro_archivo.nombre`"),
        ("there is no `new`: build values directly, like `{{name: \"Ada\"}}` or `Circle(2.0)`", "no hay `new`: construye los valores directamente, como `{{nombre: \"Ada\"}}` o `Circulo(2.0)`"),
        ("just write `name = value`: no keyword is needed, and `name = other` changes it later", "escribe simplemente `nombre = valor`: no hace falta ninguna palabra clave, y `nombre = otro` lo cambia más tarde"),
        ("functions are written `fn name(x) = x * 2`, and anonymous ones `fn(x) = x * 2`", "las funciones se escriben `fn nombre(x) = x * 2`, y las anónimas `fn(x) = x * 2`"),
        (
            r#"Rythme has no classes. Describe your data with `type`:
  type Shape = Circle(radius) | Square(side)
or use a record: {{name: "Ada" age: 36}}"#,
            r#"Rythme no tiene clases. Describe tus datos con `type`:
  type Forma = Circulo(radio) | Cuadrado(lado)
o usa un registro: {{nombre: "Ada" edad: 36}}"#,
        ),
        (
            r#"use `match`:
  match value
    0 -> "zero"
    _ -> "other"
  end"#,
            r#"usa `match`:
  match valor
    0 -> "cero"
    _ -> "otro"
  end"#,
        ),
        (
            r#"errors are values in Rythme: return `Ok(value)` or `Err(message)`,
then handle them with `match` or pass them on with `?`. `fail(message)` stops the program."#,
            r#"los errores son valores en Rythme: devuelve `Ok(valor)` o `Err(mensaje)`,
y luego trátalos con `match` o pásalos hacia arriba con `?`. `fail(mensaje)` detiene el programa."#,
        ),
        ("for a list of Results, `all_ok(list)` gives one Result", "para una lista de Results, `all_ok(lista)` da un solo Result"),
        ("; to count down: `reverse(1..10)`", "; para contar hacia atrás: `reverse(1..10)`"),
        ("to read a web page, write `http_get(url)`; for a value or its default, `unwrap_or(get(x key) default)`", "para leer una página web, escribe `http_get(url)`; para un valor o uno por defecto, `unwrap_or(get(x clave) por_defecto)`"),
        ("in Rythme, write `parse_json(text)` to read JSON, and `to_json(value)` to write it", "en Rythme, escribe `parse_json(texto)` para leer JSON, y `to_json(valor)` para escribirlo"),
        ("an `async fn` gives a task: `await task` gives its result, and `await_all(tasks)` those of a list", "una `async fn` da una tarea: `await tarea` da su resultado, y `await_all(tareas)` los de una lista"),
        ("the functions of records are built in: write `keys(x)`, `values(x)`, `entries(x)`... without `Object.`", "las funciones de los registros están integradas: escribe `keys(x)`, `values(x)`, `entries(x)`... sin `Object.`"),
        ("`async fn` needs a name, at the top level of the file: `async fn load(x) = ...`, then `await load(1)`", "`async fn` necesita un nombre, en el nivel superior del archivo: `async fn cargar(x) = ...`, y luego `await cargar(1)`"),
        ("to use the result of a task, write `await`: `result = await task`", "para usar el resultado de una tarea, escribe `await`: `resultado = await tarea`"),
        ("to look for a pattern in a text, use `find_first(text pattern)`, `find_all` or `captures`: `rythme help regex`", "para buscar un patrón en un texto, usa `find_first(texto patron)`, `find_all` o `captures`: `rythme help regex`"),
        ("a date is a record: `{{year: 2026 month: 12 day: 25}}`; `today()` and `now()` give the current one (`rythme help dates`)", "una fecha es un registro: `{{year: 2026 month: 12 day: 25}}`; `today()` y `now()` dan la de este momento (`rythme help dates`)"),
        ("JSON is built in: `parse_json(text)` and `to_json(value)`", "JSON está integrado: `parse_json(texto)` y `to_json(valor)`"),
        ("there is no race and no time limit for tasks: `await task` waits until it is done (`http_get` gives an `Err` after 30 seconds)", "las tareas no tienen carrera ni límite de tiempo: `await tarea` espera a que termine (`http_get` da un `Err` después de 30 segundos)"),
        ("{functions}... are built in: no `import`, no `use` (see `rythme help {topic}`)", "{functions}... están integradas: ni `import` ni `use` (consulta `rythme help {topic}`)"),
        ("the built-in functions need no import: `rythme help builtins`", "las funciones integradas no necesitan ningún import: `rythme help builtins`"),
        ("coming from Python? `rythme help python`", "¿vienes de Python? `rythme help python`"),
        ("describe your data with `type`: `type Point = Point(x y)`, or write a record: `{{x: 1 y: 2}}`", "describe tus datos con `type`: `type Punto = Punto(x y)`, o escribe un registro: `{{x: 1 y: 2}}`"),
        // crates/rythme-vm/src/tasks.rs
        ("`{f}` expects a Task, the result of a call to an `async fn`, not {shown}", "`{f}` espera una Task, el resultado de la llamada a una `async fn`, no {shown}"),
        ("define the function with `async fn`, then `await` what its call gives", "define la función con `async fn` y luego haz `await` sobre lo que da su llamada"),
        ("in the task awaited here", "en la tarea esperada aquí"),
        ("`{f}` expects a list of tasks, not {shown}", "`{f}` espera una lista de tareas, no {shown}"),
        ("the task was not finished after 1 second", "la tarea no había terminado después de 1 segundo"),
        ("the task was not finished after {seconds} seconds", "la tarea no había terminado después de {seconds} segundos"),
        ("this task was cancelled", "esta tarea fue cancelada"),
        ("a cancelled task has no result; `await_for(task seconds)` gives an `Err` instead of an error", "una tarea cancelada no tiene resultado; `await_for(tarea segundos)` da un `Err` en lugar de un error"),
        ("The call of an `async fn`; `await` gives its result, of this type.", "La llamada de una `async fn`; `await` da su resultado, de este tipo."),
        ("What `channel()` makes: values of this type go through it, from a task to another.", "Lo que crea `channel()`: por él pasan valores de este tipo, de una tarea a otra."),
        ("`{f}` expects a Channel, not {shown}", "`{f}` espera un Channel, no {shown}"),
        ("make it with `messages = channel()`, and give it to the tasks that use it", "créelo con `mensajes = channel()`, y déselo a las tareas que lo usan"),
        ("`channel` expects how many values may wait in it, at least 1, not {shown}", "`channel` espera cuántos valores pueden esperar en él, al menos 1, no {shown}"),
        ("without a limit: `channel()`", "sin límite: `channel()`"),
        ("a function cannot go in a channel", "una función no puede pasar por un canal"),
        ("a task that still runs cannot go in a channel", "una tarea en curso no puede pasar por un canal"),
        ("this value has too many values inside each other to go in a channel", "este valor tiene demasiados valores unos dentro de otros para pasar por un canal"),
        ("send its result: `send(channel await task)`", "envíe su resultado: `send(canal await tarea)`"),
        ("this channel is closed", "este canal está cerrado"),
        ("nothing more can be sent in it", "ya no se puede enviar nada en él"),
        ("call `close` after the last `send`", "llame a `close` después del último `send`"),
        ("nothing can receive from it any more", "ya nada puede recibir de él"),
        ("start the task that receives before this `send`, or make the channel without a limit: `channel()`", "lance la tarea que recibe antes de este `send`, o cree el canal sin límite: `channel()`"),
        ("this waits forever: the channel is empty", "esto espera para siempre: el canal está vacío"),
        ("this waits forever: the channel is full", "esto espera para siempre: el canal está lleno"),
        ("a task stopped with an error:", "una tarea se detuvo con un error:"),
        ("nothing can send in it any more", "ya nada puede enviar en él"),
        (r#"the task that sends calls `close(channel)` when it has finished;
it is started before this line, with `async fn`"#, r#"la tarea que envía llama a `close(canal)` cuando ha terminado;
se lanza antes de esta línea, con `async fn`"#),
        ("A channel: values go through it from a task to another while both run. `send` puts one in, `for x in channel` takes them one after the other, `close` says that no more will come. With a number, at most this many values wait in it: `send` then waits for some room.", "Un canal: por él pasan valores de una tarea a otra mientras las dos se ejecutan. `send` pone uno, `for x in canal` los toma uno tras otro, `close` dice que no vendrán más. Con un número, como mucho esperan en él esa cantidad de valores: `send` espera entonces a que haya sitio."),
        ("Puts a copy of a value in a channel, for the task that receives from it. When the channel has a limit and is full, waits for some room. A function or a task that still runs cannot be sent, and nothing can be sent in a closed channel.", "Pone una copia de un valor en un canal, para la tarea que recibe de él. Cuando el canal tiene un límite y está lleno, espera a que haya sitio. No se puede enviar una función ni una tarea en curso, y nada en un canal cerrado."),
        ("Takes the oldest value of a channel: `Some(value)`, or `None` when the channel is closed and empty. Waits when there is none yet. Each value is received once, by one task. To take them all, use `for x in channel`.", "Toma el valor más antiguo de un canal: `Some(valor)`, o `None` cuando el canal está cerrado y vacío. Espera cuando aún no hay ninguno. Cada valor se recibe una vez, por una sola tarea. Para tomarlos todos, use `for x in canal`."),
        ("Says that no more value will be sent in a channel: those in it can still be received, then `for x in channel` ends and `receive` gives `None`. Closing it again does nothing.", "Dice que no se enviará ningún valor más en un canal: los que contiene aún se pueden recibir, luego `for x in canal` termina y `receive` da `None`. Cerrarlo otra vez no hace nada."),
        ("`await_first` needs at least one task: the list is empty", "`await_first` necesita al menos una tarea: la lista está vacía"),
        ("the answer is longer than {mb} MB", "la respuesta tiene más de {mb} MB"),
        ("the program could not be loaded to run the task", "no se pudo cargar el programa para ejecutar la tarea"),
        ("an `async fn` cannot give a function as its result", "una `async fn` no puede dar una función como resultado"),
        // src/testing.rs
        (".", ","),
        ("the test returned `false`", "la prueba devolvió `false`"),
        ("use `assert_eq(actual expected)` to see the values", "usa `assert_eq(obtenido esperado)` para ver los valores"),
        ("the test ended with {}", "la prueba terminó con {}"),
        ("a test passes when it ends without error, and its value is not `false`, `Err(...)` or `None`", "una prueba pasa cuando termina sin error, y su valor no es `false`, `Err(...)` ni `None`"),
        (
            r#"No tests found. Write one like this:
  test "addition" = assert_eq(1 + 1 2)"#,
            r#"No se encontró ninguna prueba. Escribe una así:
  test "suma" = assert_eq(1 + 1 2)"#,
        ),
        ("Running {n} test(s)", "Ejecutando {n} prueba(s)"),
        ("Running {n} of {total} test(s)", "Ejecutando {n} de {total} prueba(s)"),
        ("Running {n} test(s) of {file}", "Ejecutando {n} prueba(s) de {file}"),
        ("Running {n} of {total} test(s) of {file}", "Ejecutando {n} de {total} prueba(s) de {file}"),
        ("{f} file(s), ", "{f} archivo(s), "),
        ("{total} test(s): {passed} passed, {failed} failed", "{total} prueba(s): {passed} pasada(s), {failed} fallida(s)"),
        (", {left_out} left out by the filter", ", {left_out} descartada(s) por el filtro"),
        (", {broken} file(s) with errors", ", {broken} archivo(s) con errores"),
        ("No test name contains {}.", "Ningún nombre de prueba contiene {}."),
        (" or ", " o "),
        ("{red}✗{reset} {}: the file has errors, so its tests could not run", "{red}✗{reset} {}: el archivo tiene errores, así que sus pruebas no se pudieron ejecutar"),
        (
            r#"No file with tests in {}. Write a test in a `.ry` file like this:
  test "addition" = assert_eq(1 + 1 2)"#,
            r#"No hay ningún archivo con pruebas en {}. Escribe una prueba en un archivo `.ry` así:
  test "suma" = assert_eq(1 + 1 2)"#,
        ),
        ("Failed tests:", "Pruebas fallidas:"),
        ("`{name}` needs {what}", "`{name}` necesita {what}"),
        ("a part of the name of a test", "una parte del nombre de una prueba"),
        ("a number, or `random`", "un número, o `random`"),
        ("the seed must be a whole number of 0 or more, or `random`, not `{v}`", "la semilla debe ser un número entero igual o mayor que 0, o `random`, no `{v}`"),
        ("unknown option `{name}` for `rythme test`", "opción desconocida `{name}` para `rythme test`"),
        (
            r#"
the options are: --filter NAME, --seed N, --watch, --sandbox, --format json (see `rythme help tests`)"#,
            r#"
las opciones son: --filter NOMBRE, --seed N, --watch, --sandbox, --format json (consulta `rythme help tests`)"#,
        ),
        ("which file or folder? Example: rythme test my_tests.ry, or rythme test . for the files of this folder", "¿qué archivo o carpeta? Ejemplo: rythme test mis_pruebas.ry, o rythme test . para los archivos de esta carpeta"),
        ("Seed: {}", "Semilla: {}"),
        (
            r#"
Watching {} file(s): the tests run again when one changes (Ctrl+C to stop)."#,
            r#"
Vigilando {} archivo(s): las pruebas se vuelven a ejecutar cuando uno cambia (Ctrl+C para parar)."#,
        ),
        (
            r#"
{} changed: running the tests again
"#,
            r#"
{} cambió: ejecutando de nuevo las pruebas
"#,
        ),
        // crates/rythme-vm/src/value.rs
        ("constructor", "constructor"),
        // playground/src/lib.rs
        ("✓ no problems found", "✓ no se encontró ningún problema"),
        ("✓ no errors, {n} warning(s)", "✓ sin errores, {n} advertencia(s)"),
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
            r#"RYTHME EN UN MINUTO

Rythme es un lenguaje sencillo, hecho para ser leído: nombres para los
valores, funciones, y mensajes que dicen cómo corregir un error. Los
programas son archivos que terminan en .ry.

  # Un comentario
  nombre = "mundo"               # un nombre para un valor
  print("¡Hola, {nombre}!")      # {...} inserta un valor en un texto
  nombre = input("¿Nombre? ")    # pregunta, y espera la respuesta: un texto
  edad = int(input("¿Edad? "))   # un número: int lo lee

  fn cuadrado(x) = x * x         # una función
  print(cuadrado(4))             # 16

  total = 0
  for x in [1 2 3] do total += x # un bucle; `total` recibe otro valor cada vez
  print(total)                   # 6

  [1 2 3 4]
    |> filter(is_even)           # quedarse con los números pares
    |> map(cuadrado)             # elevar cada uno al cuadrado
    |> sum                       # sumarlos
    |> print                     # 20

Ejecútalo:      rythme hola.ry
Compruébalo:    rythme check hola.ry
Prueba código:  rythme          (modo interactivo)

Rythme te ayuda en todo momento: cada error dice dónde está, por qué, y cómo
corregirlo. `rythme explain E003` explica un código de error en detalle."#,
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
            r#"SINTAXIS

Valores
  42   -7   1_000_000            números enteros (Int), de cualquier tamaño
  3.14   2.0                     números decimales (Float)
  "hola"   "total: {x}"          textos (Text); {...} inserta un valor
  true   false                   booleanos (Bool)
  :ok   :error                   símbolos (Symbol): un nombre usado como valor
  [1 2 3]                        listas; las comas son opcionales, como en REBOL
  [1 -2]   [x - 1]               un espacio separa los valores: dos números, una resta
  {nombre: "Ada" edad: 36}       registros
  Some(3)   None                 un valor que puede faltar (Option)
  Ok(3)   Err("vaya")            un resultado que puede fallar (Result)
  1..5                           la lista [1 2 3 4 5]

Nombres
  x = 5                          un nombre para un valor
  x = x + 1   x += 1             el nombre recibe otro valor (también -= *= /=)
  xs[0] = 9   p.age += 1         lo mismo para una parte: otro nombre conserva su valor
  [a b] = [1 2]                  descomponer un valor
  {nombre edad} = persona

Operadores
  + - * /   // (división entera)   % (resto)   ** (potencia)
  == != < <= > >=   and   or   not
  x |> f(y)                      igual que f(x y): pasos de izquierda a derecha
  xs                             los pasos pueden seguir, cada línea
    |> filter(is_even)           empezando por |>
    |> sum
  persona.nombre                 el campo nombre de un registro
  x.f(y)                         también igual que f(x y), si x no tiene campo f:
  xs.filter(is_even).len         una cadena de llamadas, de izquierda a derecha

Funciones
  fn doble(x) = x * 2            en una línea, con =
  fn saludar(nombre)             en varias líneas, terminadas con `end`
    mensaje = "Hola {nombre}"
    print(mensaje)               la última línea da el resultado
  end
  fn price(p rate = 0.2) = ...   los últimos parámetros pueden tener un valor por defecto
  fn(x) = x + 1                  una función sin nombre
  xs |> map(fn(x) = x * 2)       dada a otra función
  fn(x)                          en varias líneas, terminadas con `end`
    print(x)
  end
  fn adulto?(p) = p.edad >= 18   un nombre puede terminar en ?

Condiciones
  if x > 0 then print("positivo")          para hacer algo, o nada
  if x > mejor then mejor = x              o para dar un valor nuevo a un nombre
  if x > 0 then "positivo" else if x == 0 then "cero" else "negativo"
  if x > 0 then                            en varias líneas, cerrado con `end`
    print("positivo")
  else
    print("no positivo")
  end
  if not listo then "esperar" else "salir"

Elegir según la forma
  match lista
    [] -> "vacía"
    [x] -> "un elemento: {x}"
    [x ..resto] -> "{x}, y {len(resto)} más"
  end

Recorrer una lista
  for x in [1 2 3] do            para cada elemento
    print(x)
  end
  for [i x] in enumerate(xs) do print("{i}: {x}")   # en una línea: sin `end`

Repetir mientras una condición sea verdadera
  while n > 0 do
    n -= 1
  end
  if n == 5 then break           sale del bucle (también de un for)
  if n == 5 then continue        pasa a la vuelta siguiente

Salir de una función antes del final
  return valor                   la última línea ya da el resultado

Varios pasos dentro de una expresión
  do
    a = 1
    a + 1
  end

Tus propios tipos
  type Forma = Circulo(radio) | Rect(ancho alto)

Tipos escritos en el código (opcionales, comprobados por rythme check)
  fn area(an: Int al: Int) -> Int = an * al
  total: Float = 0.0
  type Caja(a) = Caja(valor: a)  un tipo que toma un tipo: Caja(Int), Caja(Text)

Pruebas y otros archivos
  test "doble funciona" = assert_eq(doble(2) 4)
  use geometria                  y luego geometria.area(2)

Comentarios
  # un comentario normal
  ## un comentario de documentación, encima de una función o de un tipo, que muestra help(...)"#,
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
            r#"FUNCIONES

Definir y llamar
  fn sumar(a b) = a + b
  sumar(2 3)                    # 5

En varias líneas: la última expresión es el resultado
  fn describir(n)
    tipo = if n % 2 == 0 then "par" else "impar"
    "{n} es {tipo}"
  end

Una definición por caso (probadas en orden)
  fn fib(0) = 0
  fn fib(1) = 1
  fn fib(n) = fib(n - 1) + fib(n - 2)

Un valor por defecto para los últimos parámetros
  fn greet(name greeting = "Hello") = "{greeting} {name}"
  greet("Ada")                   # "Hello Ada"
  greet("Ada" "Hi")              # "Hi Ada"
  fn box(w h = w) = w * h        # calculado en cada llamada que lo necesita

Con una condición (una guarda)
  fn signo(n) if n < 0 = "negativo"
  fn signo(0) = "cero"
  fn signo(_) = "positivo"

Las funciones son valores
  doble = fn(x) = x * 2
  [1 2 3] |> map(doble)        # [2 4 6]
  [1 2 3] |> map(fn(x) = x + 1)

Las tuberías se leen de izquierda a derecha
  "  Hola  " |> trim |> upper    # "HOLA"
  x |> f(a b)    significa    f(x a b)

Estilo de método
  "hola".upper()                 # igual que upper("hola")

Documentación
  ## Suma dos números.
  fn sumar(a b) = a + b
  help(sumar)                    # muestra "Suma dos números."

Recursión sin límite
  Cuando la llamada recursiva es lo último que hace una función, puede
  repetirse millones de veces:
  fn cuenta_atras(0) = print("¡Despegue!")
  fn cuenta_atras(n)
    print(n)
    cuenta_atras(n - 1)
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

  numeros = [3 1 2]
  numeros[0]                     # 3 (el primero; -1 es el último)
  len(numeros)                   # 3
  1..5                           # [1 2 3 4 5]
  [0 ..numeros]                 # [0 3 1 2]   (.. inserta una lista entera)
  numeros + [9]                  # [3 1 2 9]
  [1 -2 numeros[0]]              # [1 -2 3]: un espacio separa los valores; x - 1 resta

Trabajar con la lista entera (sin bucles)
  map(numeros fn(x) = x * 10)            # [30 10 20]
  filter(numeros fn(x) = x > 1)          # [3 2]
  fold(numeros 0 fn(acc x) = acc + x)  # 6
  sort(numeros)                           # [1 2 3]
  numeros |> each(fn(x) = print(x))       # muestra cada elemento

Recorrer una lista, un elemento cada vez
  for x in numeros do                     # el cuerpo se ejecuta para cada elemento
    print(x)
  end
  for [i x] in enumerate(numeros) do print("{i}: {x}")

Acceso seguro (nunca un error)
  first([])                      # None
  get(numeros 10)               # None

"Cambiar" una lista: obtienes una lista nueva, la antigua sigue igual
  set_at(numeros 0 9)          # [9 1 2]
  insert_at(numeros 1 7)       # [3 7 1 2]
  remove_at(numeros -1)          # [3 1]
  copia = numeros
  copia[0] = 9                   # copia = set_at(copia 0 9)
  numeros                        # [3 1 2]

Trozos de una lista
  take_while(numeros fn(x) = x > 2)      # [3]
  chunks([1 2 3 4 5] 2)              # [[1 2] [3 4] [5]]
  windows([1 2 3] 2)                   # [[1 2] [2 3]]
  0..10 |> step_by(5)                     # [0 5 10]

Descomponer una lista con patrones
  match numeros
    [] -> "vacía"
    [primero ..resto] -> "{primero}, y {len(resto)} más"
  end

Todas las funciones: rythme help builtins"#,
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

  nombre = "Ada"
  "Hola, {nombre}!"              # "Hola, Ada!"  ({...} inserta cualquier expresión)
  "2 + 2 = {2 + 2}"              # "2 + 2 = 4"
  "a" + "b"   "edad: " + 36      # "ab"   "edad: 36"  (texto + número da un texto)
  len("año")                     # 3 (caracteres, tildes incluidas)
  upper("abc")   lower("ABC")   trim("  x  ")
  split("a,b,c" ",")            # ["a" "b" "c"]
  join(["a" "b"] "-")          # "a-b"
  replace("2024" "4" "5")      # "2025"
  contains("hola" "ol")         # true
  text(42)                       # "42"
  text(3.14159 2)               # "3.14" (un número con 2 decimales)
  pad_left("7" 3 "0")          # "007"  (y pad_right: para alinear columnas)
  char_code("A")   char(66)      # 65 y "B"
  int("42")                      # 42
  parse_int("x42")               # Err(...): una conversión que no puede romperse
  trim_start("  x")   trim_end("x  ")
  words("¡Hola, tú!")            # ["Hola" "tú"]
  equals_ignore_case("Ada" "ADA")          # true
  format_number(1234.5 2)       # "1,234.50"   (con "es": "1.234,50")
  find_all("3 gatos, 12 perros" "[0-9]+")  # ["3" "12"]  (regex: rythme help regex)

Caracteres especiales: \n (nueva línea), \t (tabulador), \r (retorno de carro),
\0 (carácter nulo), \" (comilla), \\ (barra invertida), \{ y \} (llaves, porque
{ empieza una inserción), \u{e9} (cualquier carácter por su número Unicode: é)."#,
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

Un registro agrupa valores con nombre:
  ada = {nombre: "Ada" nacida: 1815}
  ada.nombre                     # "Ada"
  ada["nombre"]                  # "Ada"

Los registros nunca cambian: construye uno nuevo a partir de uno viejo
  otra = {..ada nacida: 1816}   # los mismos campos, `nacida` reemplazado
  otra.nacida = 1817             # otra = {..otra nacida: 1817}

Descomponer
  {nombre nacida} = ada
  fn saludar({nombre}) = "Hola {nombre}"

Funciones útiles
  keys(ada)   values(ada)   contains(ada "nombre")   get(ada "x")   put(ada "x" 1)
  entries(ada)                   # [["nombre" "Ada"] ["nacida" 1815]]
  from_entries([["x" 1]])       # {x: 1}

Registros como diccionarios
  cuentas = {manzana: 2}
  put(cuentas "pera" 5)        # {manzana: 2 pera: 5}
  map_values(cuentas fn(n) = n * 10)     # {manzana: 20}
  group_by(["a" "b" "a"] fn(x) = x) |> map_values(len)   # {a: 2 b: 1}
  Para claves que no son nombres (números, listas...), usa un dict: rythme help dicts

JSON, el formato de los datos en la web
  parse_json(texto)              # Ok(...): los objetos se vuelven registros, los arrays listas
  to_json(valor)                 # el texto, listo para guardar con write_file"#,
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
            r#"DICCIONARIOS Y CONJUNTOS

Un dict (diccionario) da un valor para cada clave. Las claves pueden ser
cualquier valor salvo funciones: números, textos, listas, registros... Siempre
están ordenadas, sea cual sea el orden en que se añadieron (un registro
conserva el orden en que está escrito).
  edades = dict([["Alan" 41] ["Ada" 36]])
  edades                         # dict("Ada" => 36 "Alan" => 41)
  edades["Ada"]                  # 36 (un error si falta la clave)
  get(edades "Bob")             # None: una Option, nunca un error
  rejilla = dict([[[0 0] "inicio"]])   # una lista como clave
  dict({x: 1})                   # a partir de un registro: dict("x" => 1)

Los dicts nunca cambian: las funciones dan uno nuevo, rápido (en O(log n))
  put(edades "Bob" 20)         # añadido (o reemplazado)
  edades["Bob"] = 20             # edades = put(edades "Bob" 20)
  remove(edades "Ada")          # sin esta clave
  contains(edades "Ada")   len(edades)   keys(edades)   values(edades)   entries(edades)
  map_values(edades fn(n) = n + 1)
  filter(edades fn(nombre edad) = edad > 40)   # f recibe la clave y el valor
  for nombre edad in edades do print(nombre edad) end   # también filter y reject
  union(a b)                    # los dos; para una clave en ambos, gana el valor de b

Un conjunto (set) guarda valores sin repetición, en orden.
  s = set([3 1 3])             # set(1 3)
  contains(s 3)   push(s 5)   remove(s 1)   len(s)   values(s)   # values: una lista
  union(a b)   intersection(a b)   difference(a b)   is_subset(a b)
  filter(s is_odd)   map(s fn(x) = x * 10)

Los dicts y los conjuntos se comparan con == y <, y se muestran como
dict(k => v ...) y set(a b ...). `to_json` escribe un dict cuyas claves son
todas textos (o todas símbolos) como un objeto, y un conjunto como un array;
`dict(parse_json(texto)?)` vuelve a leer un objeto."#,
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
            r#"TUS PROPIOS TIPOS

Un tipo enumera las formas posibles de un valor:
  type Forma = Circulo(radio) | Rect(ancho alto) | Vacia

  c = Circulo(2.0)
  c.radio                        # 2.0

Trata cada forma con match
  fn area(forma) = match forma
    Circulo(r) -> pi * r * r
    Rect(w h) -> w * h
    Vacia -> 0
  end

O con una definición por forma
  fn perimetro(Circulo(r)) = 2 * pi * r
  fn perimetro(Rect(w h)) = 2 * (w + h)
  fn perimetro(Vacia) = 0

Si olvidas una forma, `rythme check` te dice cuál.

Un tipo puede contenerse a sí mismo (árboles...):
  type Arbol = Hoja | Nodo(izquierda valor derecha)"#,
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
            r#"MATCH Y PATRONES

`match` compara un valor con patrones, en orden, y da el resultado del
primero que encaja:

  fn describir(x) = match x
    0 -> "cero"
    1 | 2 | 3 -> "pequeño"
    n if n < 0 -> "negativo"
    _ -> "grande"
  end

Patrones
  42   "texto"   true            exactamente este valor
  1..9   -5..-1   0.0..0.5       un número del primero al segundo, ambos incluidos
  "Sr. " + nombre                un texto que empieza por "Sr. "; nombre es el resto
  x                              cualquier cosa, llamada x
  _                              cualquier cosa, ignorada
  Some(x)   Circulo(r)           un constructor y lo que contiene
  []   [a b]    [primero ..resto]   listas, según su forma
  {nombre edad}                  un registro con estos campos
  p if condición                 un patrón y una condición (guarda)
  a | b                          un patrón o el otro

Los patrones funcionan en todos los sitios donde se da un nombre:
  [x y] = [1 2]
  fn cabeza_o_cero([]) = 0
  fn cabeza_o_cero([x ..]) = x"#,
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
            r#"LOS ERRORES SON VALORES (Option, Result, ?)

Rythme no tiene null ni excepciones. Un valor que puede faltar es una
Option: Some(valor) o None. Una operación que puede fallar da un Result:
Ok(valor) o Err(mensaje). `rythme check` avisa cuando un error se pierde.

  fn dividir(a b) = if b == 0 then Err("división entre cero") else Ok(a / b)

  match dividir(10 2)
    Ok(x) -> print("resultado: {x}")
    Err(e) -> print("error: {e}")
  end

El operador ?: toma el valor, o se detiene y pasa el error hacia arriba
  fn media(a b)
    x = parse_float(a)?          # si es Err(...), media lo devuelve
    y = parse_float(b)?
    Ok((x + y) / 2)            # su propio valor va dentro de Ok(...)
  end
  print(unwrap(media("4" "8")))   # 6.0, o se detiene diciendo por qué

Herramientas rápidas
  unwrap_or(get(lista 5) 0)    # el valor, o uno por defecto
  unwrap(Some(3))                # 3 (detiene el programa con None o Err)
  is_some(x)   is_none(x)   is_ok(x)   is_err(x)
  map(Some(2) fn(x) = x * 10)   # Some(20)
  ok_or(get(persona "edad") "sin edad")   # Err("sin edad") si falta: listo para ?
  and_then(x f)                 # un paso más que puede fallar
  map_err(r fn(e) = "config: {e}")     # explicar mejor un error

Para detener todo el programa: fail("mensaje")."#,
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
            r#"LOS BUCLES, Y LAS FUNCIONES QUE LOS REEMPLAZAN

Un valor nunca cambia en Rythme: `push(lista 4)` da una lista nueva, y la
antigua se queda como está. Un nombre, en cambio, puede recibir un valor
nuevo, y un bucle lo hace una y otra vez:

  total = 0
  for x in numeros do total += x * x    # total = total + x * x

  n = 27
  pasos = 0
  while n != 1 do                       # mientras la condición sea verdadera
    n = if n % 2 == 0 then n // 2 else 3 * n + 1
    pasos += 1
  end

  fn primer_negativo(xs)
    for [i x] in enumerate(xs) do
      if x < 0 then return i            # sale de la función enseguida
    end
    -1
  end

Un bucle cuyo cuerpo sigue a `do` en la misma línea está completo sin `end`.
En una línea, una rama de un `if` también puede dar un valor a un nombre:

  mejor = 0
  for x in numeros do
    if x > mejor then mejor = x
  end

`break` sale del bucle más cercano, y `continue` pasa a la vuelta siguiente:

  for x in numeros do
    if x < 0 then continue
    if x > 100 then break
    print(x)
  end

Una parte de un valor se cambia con un nombre, y solo cambia ese nombre:

  notas[0] = 9                          # notas = set_at(notas 0 9)
  juego.jugador.puntos += 1
  edades["Ada"] = 36                    # edades = put(edades "Ada" 36)

Muchos bucles son una función de la biblioteca, que dice qué se hace en vez
de cómo:

Un bucle que transforma:   map(lista f)
Un bucle que selecciona:   filter(lista f)
Un bucle que acumula:      fold(lista inicio f)   o sum, product
Totales parciales:         scan(lista inicio f)
Un bucle que busca:        find, any, all, index_of, min_by, max_by
Un bucle que para antes:   take_while(lista f)

  total = numeros |> map(fn(x) = x * x) |> sum

Lo que sigue siendo cierto en todas partes: una función no puede cambiar los
nombres del código que la llama. Devuelve un valor, y quien la llama lo
conserva. Una función que solo usa sus argumentos siempre da el mismo
resultado para los mismos, y los programas son fáciles de leer, de probar y
de entender:

  fn envejecer(persona) = {..persona edad: persona.edad + 1}
  ada = envejecer(ada)
  lista = push(lista 4)"#,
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
            r#"PRUEBAS

Escribe las pruebas junto a tu código:
  fn doble(x) = x * 2

  test "el doble de 2 es 4" = assert_eq(doble(2) 4)

  test "varias comprobaciones"
    assert_eq(doble(0) 0)
    assert(doble(-1) < 0 "debería seguir siendo negativo")
  end

Ejecútalas:
  rythme test mi_archivo.ry         las pruebas de un archivo
  rythme test .                     las de cada archivo .ry de una carpeta (y de las de dentro)
  rythme test . --filter doble      solo las pruebas cuyo nombre contiene "doble"
  rythme test . --watch             otra vez cada vez que cambia un archivo (Ctrl+C para parar)
  rythme test mi_archivo.ry -- a b  con `args()` dando ["a" "b"]
  rythme test                       en un proyecto: sus archivos con pruebas

Al probar, las expresiones del nivel superior como print(...) no se ejecutan:
se cargan las definiciones, y luego se ejecuta cada prueba. (Un bucle o un `if`
que cambia un nombre sí se ejecuta, sin mostrar nada, salvo si usa `input`,
`sleep`, `exit`, archivos o la web.) Una prueba pasa si
termina sin error, y su valor no es false, Err(...) ni None. El resumen da las
cuentas y el tiempo; el código de salida es 0 cuando pasan todas las pruebas.

Pruebas de propiedades: comprobar que algo se cumple para muchos valores
  test "invertir dos veces devuelve la lista" =
    check_all(fn(l) = reverse(reverse(l)) == l lists_of(ints()))

Generadores: ints(min max), floats(min max), texts(max_longitud), bools(),
lists_of(generador max_longitud), one_of(lista), records_of({x: ints() y: texts()}).
`sample(generador)` muestra lo que da uno. Cuando un valor hace falsa la
propiedad, se simplifica (shrinking) y se muestra con la semilla que lo
produjo: los mismos valores vuelven en cada ejecución, y `--seed N` prueba
otros (`--seed random` elige una)."#,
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
            r#"EJERCICIOS

Rythme trae 36 ejercicios graduados para un primer curso, de los primeros
valores a la recursión, las listas, los registros, los tipos, Option, Result y
las pruebas, y luego seis sobre inteligencia artificial (31 a 36: vectores,
estadística, una neurona, descenso de gradiente, vecinos más cercanos,
minimax). Cada uno es un archivo con un enunciado, pistas, las funciones que
escribir y sus pruebas.

  rythme exercise list              los ejercicios, de ★☆☆ (fácil) a ★★★
  rythme exercise start 7           copia el ejercicio 7 en la carpeta actual
  rythme exercise check 07-recursion.ry
                                    ejecuta sus pruebas, y dice qué hacer después

En el archivo, reemplaza cada fail("por hacer") por tu código; no cambies las
pruebas. `rythme test archivo.ry` también ejecuta las pruebas. Los ejercicios
siguen el idioma de los mensajes (`rythme --lang es exercise start 7`); la
carpeta docs/exercises del repositorio de Rythme los tiene en inglés y en
francés."#,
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
            r#"VARIOS ARCHIVOS

Para leer y escribir archivos desde un programa: rythme help system.

  # geometria.ry
  ## Área de un rectángulo.
  fn area(w h) = w * h
  fn _comprobar(x) = x >= 0       # privada: empieza por `_`

  # main.ry
  use geometria                   # el archivo geometria.ry, junto a main.ry
  print(geometria.area(2 3))     # 6

`use geometria` da las definiciones de geometria.ry a través de su nombre:
`geometria.area`, `geometria.Circulo(1)`, y en un `match`, `geometria.Circulo(r)`.
Así siempre ves de dónde viene un nombre. Un archivo en una carpeta:
`use formas/circulo`, y luego `circulo.perimetro(1)`. Otro nombre:
`use geometria as geo`, y luego `geo.area(2 3)`. Los nombres que empiezan por `_`
son privados de su archivo.

La ruta es relativa a la carpeta del archivo que contiene `use`. Cada archivo
se ejecuta una sola vez. Rythme dice qué archivo define un nombre que olvidaste
usar.

Forma antigua: `use "geometria.ry"` (con comillas) da sus definiciones
directamente, como `area(2 3)`; mejor usa `use geometria`."#,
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
            r#"ARCHIVOS Y SISTEMA

Toda función que toca el sistema devuelve un Result: Ok(...), o
Err(mensaje) con un mensaje que dice qué salió mal.

Archivos y carpetas (las rutas relativas empiezan en la carpeta actual)
  read_file("notas.txt")         # Ok("...") o Err("archivo no encontrado: notas.txt")
  unwrap(write_file("salida.txt" "hola"))        # reemplaza el contenido
  unwrap(append_file("registro.txt" "hecho\n"))  # añade al final
  file_exists("notas.txt")       # true o false
  file_info("notas.txt")         # Ok({is_folder: false size: 11}), en bytes
  list_folder(".")               # Ok(["notas.txt" "fotos"]), en orden
  unwrap(create_folder("copia/2024"))            # con las carpetas que falten alrededor
  delete_file("viejo.txt")       # Ok(()); nunca una carpeta
  copy_file("a.txt" "b.txt")     # o una carpeta; move_file la mueve o le da otro nombre
  find_files("." "*.txt")        # Ok(["a.txt" "2024/b.txt"]), a todos los niveles
  read_bytes("cat.png")          # Ok([137 80 ...]); write_bytes los escribe
  current_folder()               # Ok("/home/ada"); temp_folder() crea una nueva

Otros programas (rythme help other_languages)
  run("git log -3")              # Ok(lo que escribió) o Err(mensaje)
  ask("mean.py" [1 2 3])         # envía y recibe valores en JSON

Rutas que funcionan en Linux, macOS y Windows
  join_path(["datos" "notas.txt"])      # "datos/notas.txt"
  split_path("/home/ada/notas.txt")      # ["/" "home" "ada" "notas.txt"]
  split_path("C:\\Users\\ada")           # ["C:\\" "Users" "ada"]

La línea de comandos: rythme herramienta.ry --verbose --name=Ada notas.txt
  args()                         # ["--verbose" "--name=Ada" "notas.txt"]
  options()                      # Ok({args: ["notas.txt"] verbose: true name: "Ada"})
  opts = unwrap(options())
  nombre = unwrap_or(get(opts "name") "mundo")   # una opción que puede faltar
  env("HOME")                    # Some("/home/ada") o None

La entrada estándar: rythme contar.ry < nombres.txt
  input("¿Nombre? ")             # una línea
  input_lines()                  # Ok(["Ada" "Alan"]): todas las líneas hasta el final

Códigos de salida, para los scripts que ejecutan tu programa
  0    todo fue bien (también al final del programa)
  1    un error en el programa: sintaxis, comprobación, durante la ejecución, prueba fallida
  2    un mal uso del comando (comando u opción desconocidos)
  101  un error interno de Rythme (un fallo, que hay que avisar)
  exit(código)                   # se detiene ya con este código, de 0 a 255

En el playground, en el navegador, no hay archivos ni entrada: estas
funciones dan Err("... no está disponible en el navegador ...")."#,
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
            r#"PROYECTOS Y PAQUETES

  rythme new hola         # una carpeta hola/ con un proyecto nuevo:
                          #   rythme.toml, src/main.ry, src/saludo.ry,
                          #   tests/saludo_test.ry, README.md, .gitignore,
                          #   AGENTS.md (para los asistentes de IA)
  cd hola
  rythme run              # ejecuta el programa: `entry` de rythme.toml
  rythme run -- a b       # lo mismo, con los argumentos a y b
  rythme test             # ejecuta los archivos con pruebas de src/ y tests/
  rythme check            # comprueba cada archivo; también `rythme fmt`, `rythme doc`
  rythme build            # hace un programa para regalar

rythme.toml describe el proyecto:

  name = "hola"
  version = "0.1.0"
  entry = "src/main.ry"
  rythme = "4.1"          # el Rythme más antiguo que puede ejecutarlo (opcional)

  [dependencies]
  mathlib = { git = "https://github.com/alguien/mathlib", tag = "v1.0.0" }
  herramientas = { path = "../herramientas" }
  graficos = { version = "^1.2.0" }

Una dependencia viene de git, en un `tag` o un `commit`, de una carpeta, o
de un registro (un rango de versiones: `rythme help packages`).
`rythme install` las descarga y escribe rythme.lock, el commit o la versión
exacta de cada una: guárdalo con el proyecto, para que todo el mundo tenga
el mismo código. Después:

  use mathlib/vectores      # el archivo src/vectores.ry de mathlib
  use mathlib               # su programa, el `entry` de su rythme.toml
  use hola/saludo           # un archivo del propio proyecto, desde tests/

Un archivo junto al que contiene `use` va primero. Los paquetes descargados
se guardan en ~/.rythme/packages (o RYTHME_HOME/packages). Encontrar paquetes
por su nombre y compartir los tuyos: `rythme help packages`."#,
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
            r#"FECHAS Y HORAS

Una fecha es un registro: {year month day}, con hour, minute y second para un
momento del día, y offset (minutos de adelanto sobre UTC) cuando se conoce.
  today()                        # {year: 2026 month: 10 day: 18}
  now()                          # {year: 2026 ... hour: 14 minute: 5 second: 9 offset: 120}
  cumple = {year: 1815 month: 12 day: 10}
  cumple.year                    # 1815

De texto y vuelta, en la forma ISO 8601
  parse_date("2024-02-29")       # Ok({year: 2024 month: 2 day: 29})
  parse_date("2024-02-30")       # Err("... febrero de 2024 ...")
  parse_date("2024-02-29T13:05:00+01:00")    # con una hora y un desfase
  format_date({year: 2024 month: 2 day: 29 hour: 9})   # "2024-02-29T09:00:00"

Aritmética del calendario (años bisiestos y largos de mes incluidos)
  add_days({year: 2024 month: 2 day: 28} 1)     # {year: 2024 month: 2 day: 29}
  add_seconds(now() 3600)       # dentro de una hora
  days_between(today() {year: 2027 month: 1 day: 1})   # días que quedan
  seconds_between(a b)          # negativo cuando b es anterior a a
  day_of_week(today())           # 1 = lunes ... 7 = domingo
  days_in_month(2023 2)         # 28
  is_leap_year(2000)             # true
  is_date({year: 2023 month: 2 day: 29})   # false

Una fecha que no existe detiene las funciones con E023, que dice por qué.
El desfase local viene del sistema (UTC cuando no lo dice); time() da los
segundos desde 1970 como un Float, para medir duraciones."#,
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
            r#"REGEX: BUSCAR CON UN PATRÓN

Una regex (expresión regular) describe trozos de texto: "[0-9]+" significa
"una cifra o más". Rythme lee las regex habituales, y una búsqueda nunca tarda
más que (longitud del texto) × (tamaño de la regex).

  matches("2024" "[0-9]+")                  # true: el texto ENTERO encaja
  find_first("tel: 06 12" "[0-9]+")         # Some("06"): el primer trozo
  find_all("3 gatos, 12 perros" "[0-9]+")   # ["3" "12"]
  split_by("a, b;c" "[,;] *")               # ["a" "b" "c"]
  replace_all("un gato" "\\b\\w" upper)    # "Un Gato" (una función para cada trozo)
  replace_all("29/02/2024" "(\\d+)/(\\d+)/(\\d+)" "$3-$2-$1")   # "2024-02-29"
  captures("2024-02" "([0-9]+)-([0-9]+)")   # Some(["2024-02" "2024" "02"])
  named_captures("2024-02" "(?<anio>[0-9]+)-(?<mes>[0-9]+)")
                                             # Some({anio: "2024" mes: "02"})

Lo que puede decir una regex
  abc          estos caracteres, en este orden
  .            cualquier carácter salvo un salto de línea
  [abc]        uno de estos caracteres; [a-z] uno de a a z; [^0-9] cualquier otro
  \d \w \s     una cifra (0-9); una letra (con tildes), una cifra o _; un espacio
  \D \W \S     cualquier otra cosa
  \b           el borde de una palabra
  ^  $         el principio y el final del texto
  x|y          x o y
  (...)        un grupo: para repetirlo, o para capturar su texto ($1, `captures`)
  (?:...)      un grupo que no captura nada; (?<nombre>...) un grupo con nombre
  x*  x+  x?   x cero veces o más, una vez o más, cero o una vez (lo más largo)
  x{3}  x{2,5}  x{2,}    3 veces, de 2 a 5 veces, 2 veces o más
  x*?  x+?     lo más corto en vez de lo más largo
  (?i)         al principio: mayúsculas y minúsculas cuentan como iguales

Escribir una regex en un texto de Rythme
  La barra invertida se escribe dos veces: "\\d+" es la regex \d+. Las llaves
  se escriben \{ y \}: "[0-9]\{4\}" es la regex [0-9]{4}. Para un signo en sí,
  ponlo entre corchetes: "[.]" es un punto, "[(]" un paréntesis, "[$]" un dólar.

Un error en una regex detiene el programa con E026, que muestra dónde está;
cuando la regex está escrita en el código, `rythme check` lo encuentra antes."#,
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
            r#"EL MODO INTERACTIVO

Ejecuta `rythme` sin archivo. Escribe una expresión y mira su valor:
  ry> 1 + 2
  3
Las definiciones se conservan de una línea a otra. Si una línea no está
terminada (paréntesis abierto, bloque sin `end`...), sigue en la línea
siguiente.

Comandos
  :help           esta ayuda             :quit          salir (o Ctrl-D)
  :doc map        ayuda sobre un nombre  :load f.ry     cargar un archivo
  :reset          olvidarlo todo         :lang es       cambiar el idioma (en, fr, es, de, pt, zh, it, ja)
  :learn          visita guiada          :explain E003  explicar un error
  :steps fib(4)   mostrar el cálculo paso a paso
  :names          los nombres definidos hasta ahora
Después de un cambio en geometria.ry, escribe `use geometria` otra vez: se
vuelve a leer.
La tecla Tab completa los nombres."#,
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
            r#"FORMATO: rythme fmt

`rythme fmt` da al código el formato oficial de Rythme: todos los programas se
ven igual, y nadie tiene que discutir sobre los espacios.

  rythme fmt hola.ry             formatear un archivo (se reescribe)
  rythme fmt .                   cada archivo .ry de una carpeta y de sus subcarpetas
  rythme fmt --check .           solo comprobar: lista los archivos por formatear y
                                 falla (código de salida 1) si hay alguno, para la CI
  rythme fmt - < hola.ry         lee el código, escribe el resultado

El estilo
  - 2 espacios por nivel de sangría
  - espacios alrededor de los operadores: x = a + b * 2   xs |> map(f)   n -> n * 2
  - ninguno dentro de los paréntesis ni alrededor de ..: f(x)   [1 2]   {nombre: "Ada"}   1..10
  - una cadena escrita en varias líneas: un paso por línea
      total = precios
        |> filter(fn(p) = p > 10)
        |> sum
  - un tipo escrito en varias líneas: una variante por línea
      type Forma =
        | Circulo(radio)
        | Rect(ancho alto)
  - sin comas entre los elementos, como en REBOL: [1 2]   f(a b)   print(x y);
    un espacio los separa: [x -1] son dos valores, [x - 1] uno solo
  - una función escrita en una línea se queda en una línea:
      xs |> map(fn(x) = x * 2)
    en varias líneas, sus instrucciones van un nivel más adentro que `fn`
  - una instrucción por línea (sin `;`), y `end` en su propia línea
  - una línea en blanco alrededor de una definición escrita en varias líneas;
    nunca dos líneas en blanco seguidas
  - se conservan todos los comentarios; los comentarios al final de líneas
    seguidas se alinean

Los saltos de línea se conservan donde el lenguaje permite elegir, y las
líneas largas se dejan como están escritas. El formateador nunca cambia lo que
hace un programa: un archivo con un error de sintaxis se deja tal cual, y se
muestra el error."#,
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
            r#"DOCUMENTACIÓN: rythme doc

`rythme doc` escribe la documentación de tu código a partir de sus comentarios
`##`, sus tipos y las definiciones de sus funciones.

  rythme doc geometria.ry        Markdown en la pantalla
  rythme doc .                   cada archivo .ry de una carpeta y de sus subcarpetas
  rythme doc --html geometria.ry una página web, que no necesita nada más
  rythme doc . --out doc.html    escrita en un archivo (.html da la página web)

Escribe un comentario `##` justo encima de lo que documenta:

  ## Formas y sus áreas.          <- al principio, seguido de una línea en blanco:
                                     describe todo el archivo
  ## Una forma que dibujar.
  type Forma = Circulo(radio) | Rect(ancho alto)

  ## El área de una forma. Consulta `len` y `area`.
  fn area(Circulo(r)) = pi * r * r
  fn area(Rect(w h)) = w * h

Lo que se escribe
  - para cada archivo: su descripción, los archivos que usa (documentados
    también), sus tipos, sus funciones (la primera línea de cada definición),
    sus valores y los nombres de sus pruebas
  - los nombres que empiezan por `_` se omiten: se quedan dentro de su archivo
  - un nombre entre comillas invertidas en un comentario, como `area` o
    `len(lista)`, se convierte en un enlace a su documentación; tras
    `use geometria`, `geometria.area` lleva a `area` en geometria.ry; las
    funciones integradas citadas así se explican al final
  - los títulos están en el idioma de los mensajes (`--lang es`)

En un comentario, una línea `##` vacía empieza un párrafo nuevo, y las líneas
que empiezan por `- ` forman una lista."#,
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
            r#"PASO A PASO: rythme steps

`rythme steps` muestra cómo calcula un programa sus valores, paso a paso:
cada llamada se reemplaza por el cuerpo de su función, con los valores de los
argumentos en su lugar, hasta que solo queda el resultado.

  rythme steps fib.ry              cada definición y expresión del archivo
  rythme steps fib.ry "fib(4)"     una expresión, tras las definiciones del archivo
  rythme steps fib.ry --max 50     mostrar como máximo 50 pasos de cada expresión
  rythme steps fib.ry --width 80   cortar las líneas de más de 80 caracteres

Con  fn fib(n) = if n < 2 then n else fib(n - 1) + fib(n - 2)

  fib(3)
    → fib(2) + fib(1)
    → fib(1) + fib(0) + fib(1)
    → 1 + fib(0) + fib(1)
    → 1 + 0 + fib(1)
    → 1 + fib(1)
    → 1 + 1
    → 2

Un paso es una llamada o una operación. El cuerpo de una función llamada se
muestra ya simplificado todo lo posible sin llamar a otra función. Las
funciones integradas (y las funciones de otros archivos) dan su resultado en
un paso. Lo que el programa muestra aparece entre los pasos. Después de los
pasos mostrados (200 por defecto), el resto se calcula sin mostrarse.

El código que repite, cambia nombres o usa `return` se sigue línea a línea:
después de `•`, cada vuelta de un bucle (o una llamada); debajo, lo que hacen
sus líneas, con los valores del momento. En un `while`, `•` muestra su
condición.

  for x in [1 2] do total += x
    • x = 1
      → total = 1
    • x = 2
      → total = 3
    → ()

En el modo interactivo: :steps fib(4). En el playground: el botón Steps.
En francés: rythme etapes."#,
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
            r#"RYTHME EN TU EDITOR

Rythme también ayuda dentro del editor: los problemas mientras escribes, la
documentación de una función bajo el ratón (con la firma deducida de su
código, como `fn area(lado: Int|Float) -> Int|Float`), el autocompletado, los
parámetros de una llamada, ir a la definición, las referencias, renombrar,
correcciones rápidas de erratas, el formato como `rythme fmt`, los tipos de
los nombres cuando son seguros (y las firmas de las funciones), colores que
siguen lo que es cada nombre, "Run" y "Run test" encima del código, los
nombres de todo el espacio de trabajo, el plegado. Es el servidor de lenguaje,
que el editor inicia solo:
  rythme lsp

VS Code
  la extensión de editors/vscode: colores, fragmentos y el servidor de lenguaje.
  Ajustes: rythme.path (el programa), rythme.language (en, fr, es, de, pt, zh, it, ja o auto).

Neovim, Helix, Zed, Emacs, Sublime Text, Kate...
  todo editor que hable el Language Server Protocol: dile que inicie
  `rythme lsp` para los archivos .ry. Configuraciones listas: editors/README.md
  ("Run" y "Run test" nombran los comandos rythme.runFile, rythme.testFile y
  rythme.runTest, que el editor ejecuta: consulta editors/README.md)

Zed
  la extensión de editors/zed: colores y el servidor de lenguaje.

Colores en Neovim, Helix y Zed
  la gramática Tree-sitter de editors/tree-sitter-rythme (consulta editors/README.md).

El idioma de los mensajes sigue al del editor, salvo si `--lang` (en, fr, es, de, pt, zh, it, ja) o
RYTHME_LANG lo eligen: rythme --lang es lsp"#,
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
            r#"SI VIENES DE RUBY

Rythme conserva la sencillez de Ruby, con una sola forma de escribir cada
cosa, y valores que nunca cambian (`xs << 4` es `xs = push(xs 4)`): sin nil,
sin excepciones.

  nombres = ["Ada" "Grace" "Alan"]
  for nombre in nombres do
    print("Hola, {nombre}!")
  end

  [1 2 3 4 5 6]
    .filter(is_even)
    .map(fn(x) = x * x)
    .sum                         # 56

  fn adulto?(persona) = persona.edad >= 18
  tipo = if adulto?(ada) then :adulto else :menor

Igual que en Ruby
  métodos         xs.sum   nombre.upper   xs.first(2)   xs.filter(is_even).len
  nombres con ?   fn adulto?(p) = ...   adulto?(ada)
  símbolos        :ok   :error (comparados con ==, usados en match)
  for             for x in xs do ... end
  textos          "Hola {nombre}"

Ruby                                Rythme
  puts "hola"                         print("hola")
  xs.map do |x| x * 2 end             xs.map(fn(x) = x * 2)
  xs.select { |x| x > 2 }             xs.filter(fn(x) = x > 2)
  xs.each do |x| ... end              for x in xs do ... end
  "Hola #{nombre}"                    "Hola {nombre}"
  unless hecho then a else b          if not hecho then a else b
  x += 1                              x += 1
  while c do ... end                  while c do ... end
  break, next                         break, continue
  def f(x, n = 2) ... end             fn f(x n = 2) = ...
  a[0] = 9, a[0] += 1                 lo mismo; b, dado antes por b = a, conserva su valor
  xs << 4                             xs = push(xs 4)
  return x                            return x, o solo x en la última línea
  nil                                 None, y Some(x) para un valor
  raise / rescue                      Err(mensaje) y Ok(x), que se pasan con ?
  case x when ... end                 match x ... end, un caso por línea
  class                               registros {nombre: "Ada"} y tipos
  { ada: 36 }                         dict([[:ada 36]]) o {ada: 36}

Rythme 3.0 retiró las formas de Ruby que aceptaba hasta entonces y que
hacían lo que otra forma ya hace (bloques, llamadas sin paréntesis, unless,
#{}): cada una es un error (E028) que muestra qué escribir, y `rythme fix`
las reescribe.

Cómo funciona x.nombre
  x.nombre lee el campo `nombre` de un registro; cuando x no tiene ese campo,
  llama a la función `nombre` con x: xs.sum es sum(xs), xs.first(2) es
  first(xs 2), lo mismo que xs |> first(2). Una cadena puede seguir en varias
  líneas, cada una empezando por `.`.

Los nombres de Ruby retirados en Rythme 2.0 (rythme fix escribe los nuevos)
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

Cuándo ? forma parte de un nombre
  adulto?(ada), fn adulto?(p): justo después de un nombre, antes de `(`.
  adulto? sin `(`: cuando una función así está definida con fn en el archivo.
  Si no, valor? es el ? que se detiene con None o Err, y (valor)? siempre lo es."#,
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
            r#"SI VIENES DE PYTHON

Muchas cosas siguen igual: for, while, las listas, input, len, sum. Cuatro
diferencias:

  - un bloque termina con `end`, no con su sangría;
  - ninguna función cambia un valor: xs = push(xs 4), no xs.append(4);
  - 1..5 incluye el 5, a diferencia de range(1, 5);
  - no hay excepciones: lo que puede fallar da Ok(valor) o Err(mensaje).

  fn saludar(nombre)             # def saludar(nombre):
    if nombre == "" then
      print("¿Quién eres?")
    else
      print("¡Hola, {nombre}!")  # print(f"¡Hola, {nombre}!")
    end
  end
  for nombre in ["Ada" ""] do saludar(nombre)

El lenguaje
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
  x is None                      x == None (un valor presente es Some(x))
  True, False                    true, false
  try/except, raise              match con Ok(x) y Err(e), y ? para transmitirlo
  break, continue                lo mismo, en un for o un while
  class                          registros {nombre: "Ada"} y tipos
  import math, csv, json         nada: sus funciones están integradas
  import tienda                  use tienda, y luego tienda.f(x)
  if __name__ == "__main__":     nada: un programa empieza en su primera línea
  """docstring"""                ## comentario, encima de la función

Valores y funciones
  f"{x:.2f}", f"{n:>8}"          text(x 2), format(n ">8")
  str(n), int(s), float(s)       text(n), int(s), float(s); parse_int(s)
                                 da Ok(42) o Err(mensaje)
  print(x, end="")               print escribe una línea: haz antes el texto
  s.upper(), s.strip()           upper(s), trim(s)
  s.split(","), ", ".join(xs)    split(s ","), join(xs ", ")
  xs[-1], xs[1:3]                xs[-1], slice(xs 1 3)
  xs[0] = 9, d[k] = v            lo mismo (p.x = 3 y += también), con una diferencia:
  ys = xs, luego xs[0] = 9       ys conserva su valor: solo cambia el nombre xs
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
            r#"SI VIENES DE JAVASCRIPT

Rythme se parece al JavaScript moderno sin sus trampas: ninguna función
cambia un valor (`push` da un array nuevo), no hay null, ni
undefined, ni excepciones, y == nunca convierte. Lo que escribes todos los
días tiene un equivalente corto:

  names = ["Ada" "Grace" "Alan"]
  names.each(fn(n) = print("Hi {n}!"))

  [3 1 2]
    .filter(fn(x) = x > 1)
    .map(fn(x) = x * 10)
    .sort()                      # [20 30]

  person = {name: "Ada" langs: ["fr"]}
  older = {..person age: 36}    # {...person, age: 36}

El lenguaje
  let x = 1, const x = 1         x = 1 (sin palabra clave; x = 2 lo cambia luego)
  x => x * 2                     fn(x) = x * 2
  `Hi ${name}!`                  "Hi {name}!" (sin `$`)
  a === b                        a == b (nunca convierte: 1 == "1" es false)
  c ? a : b, if/else             if c then a else b (else es opcional)
  switch                         match value ... end, un caso por línea
  null, undefined                None, o Some(x)
  try/catch, throw               Ok(x) o Err(message), y ? para transmitirlo
  async function, await          async fn, await (tareas en otros núcleos)
  Promise.all(ps)                await_all(tasks)
  Promise.race(ps)               await_first(tareas)
  un límite, AbortController     await_for(tarea segundos), cancel(tarea)
  [...xs, 3], {...a, b: 2}       [..xs 3], {..a b: 2}
  a?.b?.c                        dig(a ["b" "c"])
  a.b ?? 0                       unwrap_or(get(a "b") 0)
  function f(x, y = 2)           fn f(x y = 2) = ...
  {...a, [k]: v}                 put(a k v)
  a[0] = 9, p.age += 1           lo mismo; b, dado antes por b = a, conserva su valor
  s.replace(/[0-9]+/g, "")       replace_all(s "[0-9]+" "") (ver rythme help regex)
  import { f } from "./geo.js"   use geo, y luego geo.f(x)
  class, new, this               registros {name: "Ada"} y tipos:
                                 type Shape = Circle(r) | Square(s)
  for (const x of xs) { ... }    for x in xs do ... end
  while (c) { ... }              while c do ... end
  x += 1                         x += 1
  xs.push(x), xs.sort()          xs = push(xs x), xs = sort(xs): valores nuevos
  return x                       return x, o solo x en la última línea
  break, continue                lo mismo, en un for o un while

Los métodos son funciones
  xs.map(f) es map(xs f), y las dos formas se escriben en Rythme: x.name(...)
  llama a la función `name` con x primero. Sus nombres están en snake_case,
  y un nombre de JavaScript lleva al de Rythme: findLast responde «¿quisiste
  decir `find_last`?». Los más usados:

  Math.floor, ceil, round, trunc floor, ceil, round, int
  Math.max(...xs), Math.min      max(xs), min(xs)
  Math.random()                  random(), random(1 6), random_seed(n)
  Math.atan2(y, x), Math.log2(x) atan(y x), log(x 2)
  parseInt, parseFloat           parse_int, parse_float (un Result, nunca NaN)
  n.toFixed(2)                   text(n 2)
  s.length, a.length             len(s), len(a)
  s.toUpperCase(), s.trim()      upper(s), trim(s)
  s.includes(x), startsWith      contains, starts_with
  s.padStart(3, "0")             pad_left(s 3 "0")
  s.replace, s.replaceAll        replace_first, replace
  s.split(","), a.join(", ")     split(s ","), join(a ", ")
  a.find, findIndex, findLast    find, find_index, find_last (una Option)
  a.some(f), a.every(f)          any, all
  a.reduce(f, init)              fold(a init f)
  a.flat(), a.flatMap(f)         flatten, flat_map
  a.toSorted(), a.toReversed()   sort, reverse
  a.at(-1)                       get(a -1) (una Option), last(a)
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

Toda la biblioteca estándar de JavaScript, con lo que falta a propósito y
por qué: docs/javascript.md en el código fuente de Rythme; en su sitio web,
la página de cada función dice lo que JavaScript escribe para ella."#,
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
            r#"E001 — Error de sintaxis

El código no sigue la gramática de Rythme en este punto. El mensaje dice lo
que se esperaba. Causas frecuentes:
  - falta un `)`, un `]` o una `}`
  - falta `then` o `else` en un `if`, o el `end` de un bloque
  - llaves { } usadas para un bloque (Rythme usa una línea nueva y `end`)
  - una palabra clave de otro lenguaje (let, def, elif, null...)

Mal:     if x > 0 { print(x) }
Bien:    if x > 0 then print(x) else print("no es positivo")"#,
        ),
        (
            r#"E002 — Text never closed

A text starts with " and must end with " on the same text. A `{` inside a
text starts an insertion and must be closed by `}`.

Wrong:   print("hello)
Right:   print("hello")
To write a brace in a text: "\{not inserted\}""#,
            r#"E002 — Texto sin cerrar

Un texto empieza con " y debe terminar con " en el mismo texto. Una `{` dentro
de un texto empieza una inserción y debe cerrarse con `}`.

Mal:     print("hola)
Bien:    print("hola")
Para escribir una llave en un texto: "\{no insertado\}""#,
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
            r#"E003 — Nombre desconocido

Este nombre no está definido en este punto. Comprueba cómo está escrito (las
mayúsculas y las minúsculas son distintas), y que el nombre se define antes de
usarse. Dentro de una función se ven los parámetros y los nombres definidos
arriba, y las funciones locales escritas una justo después de la otra se ven
entre sí; en el nivel superior, todas las funciones se ven en todas partes.

Mal:     print(lenght([1 2]))
Bien:    print(len([1 2]))

Un texto va entre comillas, y el nombre de un valor empieza por minúscula: las
mayúsculas son para los tipos y sus casos.

Mal:     print(Zoe)              MAX = 3
Bien:    print("Zoe")            maximo = 3

Rythme propone el nombre existente más parecido cuando lo hay, y el archivo
que lo define cuando es otro archivo de la carpeta:

  use geometria                  # y luego
  print(geometria.area(2))       # no area(2)

Un nombre que empieza por `_` es privado de su archivo: los demás archivos no
pueden usarlo."#,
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
            r#"E004 — Número de argumentos incorrecto

La función se llama con más o menos valores de los que recibe. Recuerda que
con `|>`, el valor de la izquierda es el primer argumento.

Mal:     fn sumar(a b) = a + b
         sumar(1)
Bien:    sumar(1 2)
También bien:  1 |> sumar(2)

Un parámetro con un valor por defecto puede faltar:
  fn add(a b = 10) = a + b
  add(1)                         # 11

`rythme help NOMBRE` muestra cómo llamar a una función integrada."#,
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
            r#"E005 — Tipo de valor incorrecto

La operación no funciona con este tipo de valor.

Mal:     "3" * 2                  ("3" es un texto)
Bien:    int("3") * 2             (convertirlo antes)
Mal:     "adulto: " + true
Bien:    "adulto: {true}"         (insertar el valor en el texto)

Solo `+` une un texto y un número, en un texto: "edad: " + 36 es "edad: 36",
y "1" + 1 es "11". Así que "Total: " + a + b pega a, y luego b: para sumarlos
antes, escribe "Total: {a + b}".

Las condiciones deben ser true o false:
Mal:     if len(lista) then ... else ...
Bien:    if len(lista) > 0 then ... else ...

Cuando los tipos de los valores son seguros, `rythme check` encuentra este
error antes de que se ejecute el programa, incluso en código que no se ejecuta
siempre, y en las llamadas que dan a una función lo que no puede usar:
`area("grande")` cuando `area(lado)` calcula `lado * lado`."#,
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
            r#"E006 — Ningún caso encaja

Ninguno de los casos de un `match` (ni de las definiciones de una función, ni
el patrón de una definición como `[a b] = lista`) acepta este valor.

Mal:     fn nombre(1) = "uno"
         nombre(2)
Bien:    fn nombre(1) = "uno"
         fn nombre(_) = "otro número"

`rythme check` avisa de los casos olvidados antes de ejecutar (W002). Cuando
el tipo del valor es seguro, también señala, antes de ejecutar, un caso que
nunca puede encajar: `[primero ..resto]` para un Text, `Circulo(r)` para un
número."#,
        ),
        (
            r#"E007 — Index out of range

Positions in a list or a text go from 0 to length - 1 (and -1 is the last).

Wrong:   [10 20][2]
Right:   [10 20][1]               # 20
Safe:    get([10 20] 2)         # None, never an error"#,
            r#"E007 — Índice fuera de rango

Las posiciones en una lista o un texto van de 0 a longitud - 1 (y -1 es la última).

Mal:     [10 20][2]
Bien:    [10 20][1]               # 20
Seguro:  get([10 20] 2)         # None, nunca un error"#,
        ),
        (
            r#"E008 — Division by zero

Dividing by zero has no meaning. Check the divisor before, or return a Result.

  fn divide(a b) = if b == 0 then Err("division by zero") else Ok(a / b)"#,
            r#"E008 — División entre cero

Dividir entre cero no tiene sentido. Comprueba antes el divisor, o devuelve un Result.

  fn dividir(a b) = if b == 0 then Err("división entre cero") else Ok(a / b)"#,
        ),
        (
            r#"E009 — Not a function

Parentheses after a value call it, but only functions can be called.

Wrong:   x = 5
         x(3)
Wrong:   None()                   (None is a value)
Right:   None
To multiply, write it:  2 * (x + 1)"#,
            r#"E009 — No es una función

Unos paréntesis después de un valor lo llaman, pero solo se pueden llamar las
funciones.

Mal:     x = 5
         x(3)
Mal:     None()                   (None es un valor)
Bien:    None
Para multiplicar, escríbelo:  2 * (x + 1)"#,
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
            r#"E010 — Campo desconocido

El registro (o el constructor) no tiene ningún campo con este nombre; o el
dict no tiene esa clave (`dict[clave]`).

Mal:     {nombre: "Ada"}.nombe
Bien:    {nombre: "Ada"}.nombre
Seguro:  get(registro "nombre") # una Option, nunca un error
         get(dic clave)         # lo mismo para un dict

Cuando los campos del registro son seguros, `rythme check` encuentra este
error antes de que se ejecute el programa, y propone el campo más parecido."#,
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
            r#"E011 — Ya definido, o cambiado desde una función

Un nombre puede recibir un valor nuevo (`x = x + 1`, `x += 1`), con dos límites:

  - una función, un tipo o un archivo usado conserva su nombre: nada más
    puede tomarlo;
  - una función no puede cambiar un nombre definido fuera de ella. Devuelve
    el valor nuevo, y el código que la llama lo conserva.

Mal:     cuenta = 0
         fn tocar()
           cuenta = cuenta + 1   # `cuenta` está fuera de `tocar`
         end
Bien:    fn tocar(cuenta) = cuenta + 1
         cuenta = tocar(cuenta)

Una función no recuerda nada de una llamada a otra: un contador se queda en
el código que la llama.
  fn siguiente(n) = n + 1
  n = siguiente(0)
  n = siguiente(n)               # 2

Un bucle no es una función: `for` y `while` sí cambian los nombres del código
en el que están.
  total = 0
  for x in [1 2 3] do total += x

Para una función con varios casos, escribe las definiciones una justo después
de la otra:
  fn fib(0) = 0
  fn fib(1) = 1
  fn fib(n) = fib(n - 1) + fib(n - 2)

El nombre dado a un archivo usado (`use geometria`, `use ... as geo`) no puede
nombrar nada más en el archivo; y dos archivos usados con comillas
(`use "a.ry"`) no pueden definir el mismo nombre: úsalos mejor por su nombre
(`use a`, y luego `a.area`)."#,
        ),
        (
            r#"E012 — Number too large (no longer given)

Whole numbers (Int) have no limit any more: they grow as needed, and stay
exact. Earlier versions of Rythme stopped with this error beyond 64 bits.

  2 ** 100        # 1267650600228229401496703205376
  2.0 ** 100      # 1.2676506002282294e30 (a Float is approximate)

Only a whole number of more than 100000 digits stops the program, with
E023: it is usually a calculation that grows without end."#,
            r#"E012 — Número demasiado grande (ya no se da)

Los números enteros (Int) ya no tienen límite: crecen lo que haga falta, y
siguen siendo exactos. Las versiones anteriores de Rythme se detenían con este
error más allá de 64 bits.

  2 ** 100        # 1267650600228229401496703205376
  2.0 ** 100      # 1.2676506002282294e30 (un Float es aproximado)

Solo un número entero de más de 100000 cifras detiene el programa, con
E023: suele ser un cálculo que crece sin fin."#,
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
            r#"E013 — unwrap no encontró ningún valor

`unwrap(x)` saca el valor de Some(...) u Ok(...), y detiene el programa con
None o Err(...). Trata mejor el caso en que falta:

  match get(lista 5)
    Some(x) -> x
    None -> 0
  end
o simplemente:  unwrap_or(get(lista 5) 0)"#,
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
            r#"E014 — Demasiadas llamadas anidadas

Una función se llama a sí misma (o a otras) demasiadas veces sin terminar.
O nunca llega a su caso base, o recorre demasiados valores: usa un bucle, o
haz que la llamada recursiva sea lo último que hace la función (una llamada
final). Ninguno de los dos tiene límite.

Limitada:    fn suma([]) = 0
             fn suma([x ..resto]) = x + suma(resto)       # + ocurre después
Sin límite:  total = 0
             for x in xs do total += x
Sin límite:  fn suma([] acc) = acc
             fn suma([x ..resto] acc) = suma(resto acc + x)
Más fácil:   sum(xs)  o  fold(xs 0 fn(a x) = a + x)"#,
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
            r#"E015 — Aserción fallida

`assert(condición)` o `assert_eq(obtenido esperado)` encontró que algo no es
como se esperaba. En una prueba, significa que la prueba falla: el mensaje
muestra los valores que comparar.

`rythme check` encuentra antes de ejecutar un `assert_eq` que nunca puede
pasar, porque sus dos valores son de tipos que nunca son iguales:
Mal:     assert_eq(parse_int("3") 3)      # un Result nunca es un Int
Bien:    assert_eq(parse_int("3") Ok(3))

`check_all(propiedad generador)` también señala E015 cuando un valor hace
falsa la propiedad: muestra el valor más simple encontrado, y la semilla que
lo dio (los mismos valores vuelven en cada ejecución; `rythme test --seed N`
prueba otros)."#,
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
            r#"E016 — Mal uso de ?, return, break o continue

`x?` saca el valor de Some(...) u Ok(...); con None o Err(...), hace que la
función actual lo devuelva enseguida. Así que solo funciona dentro de una
función, con una Option o un Result.

  fn total(a b)
    x = parse_int(a)?
    y = parse_int(b)?
    Ok(x + y)
  end

`return valor` también sale de una función, así que solo se escribe dentro de
una función. Fuera, el código se ejecuta hasta su última línea: pon en un `if`
lo que no debe ejecutarse siempre.

`break` y `continue` son del bucle que los rodea, `for` o `while`. Una función
no lo es: la función dada a `each` o `map` no puede salir de ellas.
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
            r#"E017 — Problema con un archivo

No se pudo leer un archivo, o no se encontró un archivo dado a `use`, o unos
archivos se usan entre sí en círculo. Las rutas de `use` son relativas a la
carpeta del archivo que contiene el `use`. Los programas son archivos de texto
guardados en UTF-8 (la opción habitual de los editores).

`input()` también se detiene con este error cuando no queda nada que leer: la
entrada del teclado se cerró (Ctrl-D), o el texto enviado al programa
(`rythme prog.ry < respuestas.txt`) no tiene más líneas."#,
        ),
        (
            r#"E018 — Unexpected character

This character has no meaning in Rythme here. Texts use straight double
quotes "...", powers use **, and comments start with #."#,
            r#"E018 — Carácter inesperado

Este carácter no significa nada en Rythme aquí. Los textos usan comillas
dobles rectas "...", las potencias usan **, y los comentarios empiezan por #."#,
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
            r#"E019 — if sin else

Un `if` sin `else` sirve para hacer algo, o nada:

  if x > 0 then print("positivo")

Cuando se usa su valor, necesita los dos casos, para que siempre haya uno:

Mal:     signo = if x > 0 then "positivo"
Bien:    signo = if x > 0 then "positivo" else "negativo"

La última línea de una función también es su valor:

Mal:     fn signo(x)
           if x > 0 then "positivo"
         end
Bien:    fn signo(x)
           if x > 0 then "positivo" else "negativo"
         end

En varias líneas, un `if` se cierra con `end`:

  if x > 0 then
    print("positivo")
  else if x == 0 then
    print("cero")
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
            r#"E020 — Falta end

Una función escrita en varias líneas, un `match`, un bloque `do`, o un bucle
o un `if` cuyo cuerpo está en las líneas siguientes deben terminar con `end`
en su propia línea.

  fn saludar(nombre)
    print("Hola {nombre}")
  end

  for x in [1 2 3] do
    print(x)
  end

En una línea, un bucle o un `if` está completo sin él:
  for x in [1 2 3] do print(x)"#,
        ),
        (
            r#"E021 — Program stopped by fail

The program called `fail(message)`, which stops everything. For errors that
the caller could handle, return Err(message) instead."#,
            r#"E021 — Programa detenido por fail

El programa llamó a `fail(mensaje)`, que lo detiene todo. Para los errores que
quien llama podría tratar, devuelve mejor Err(mensaje)."#,
        ),
        (
            r#"E022 — Impossible conversion

The text does not contain a number. When the text comes from a user or a
file, use the safe versions, which give a Result:

  match parse_int(input("Age? "))
    Ok(age) -> print("Next year: {age + 1}")
    Err(e) -> print(e)
  end"#,
            r#"E022 — Conversión imposible

El texto no contiene un número. Cuando el texto viene de un usuario o de un
archivo, usa las versiones seguras, que dan un Result:

  match parse_int(input("¿Edad? "))
    Ok(edad) -> print("El año que viene: {edad + 1}")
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
it has finished."#, r#"E023 — Valor no válido

La función recibió un valor del tipo correcto, pero fuera de lo que acepta:
una cantidad negativa, el mínimo de una lista vacía, la raíz cuadrada de un
número negativo, una fecha que no existe (30 de febrero), un intervalo, una
lista o un texto demasiado grandes, un número entero de más de 100000
cifras... El mensaje explica el límite.

Las tareas también lo tienen: una tarea cancelada no tiene resultado, un canal
cerrado no recibe nada, y una espera que nada puede terminar es un error, no un
programa que nunca responde. La tarea que envía en un canal llama a
`close(canal)` cuando ha terminado."#,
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
            r#"E024 — Se pierde un valor

Una línea calcula un valor, pero nada lo usa: solo la última línea de un
bloque da su valor, así que el resultado simplemente se pierde.

Mal:     total = precio
         - descuento             # una línea nueva: es otra instrucción
Bien:    total = precio -
           descuento             # termina la línea con el operador para seguir
Mal:     x + 1                   # no cambia x
Bien:    x = x + 1               # o x += 1
Para mostrar un valor, imprímelo:  print(x + 1)"#,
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
            r#"E025 — Problema de proyecto o de paquete

No se puede leer el `rythme.toml` del proyecto (o el `rythme.lock` escrito por
`rythme install`), una dependencia no está instalada, `rythme install` no
puede descargar una, o no se puede leer el índice de paquetes (`rythme
search`, `add`, `publish`) o no tiene lo que se pidió. Por ahora no
hay un registro público: una dependencia con `version` necesita un registro o
un índice que tú eliges. Un `rythme.toml` es así:

  name = "hola"                  # un nombre de Rythme en minúsculas
  version = "0.1.0"              # tres números
  entry = "src/main.ry"          # el programa (este por defecto)

  [dependencies]
  mathlib = { git = "https://github.com/alguien/mathlib", tag = "v1.0.0" }
  herramientas = { path = "../herramientas" }
  geometria = { version = "^1.2.0" }  # de un registro

Cada valor es un texto, entre comillas. Una dependencia de git necesita una
versión fija, un `tag` o un `commit`, y el programa `git`
(https://git-scm.com). Tras cambiar `[dependencies]`, ejecuta
`rythme install` en la carpeta del proyecto. Más: `rythme help projects`
y `rythme help packages`."#,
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
            r#"E026 — Regex no válida

Una regex (una expresión regular, dada a `matches`, `find_all`, `split_by`,
`replace_all`...) incumple una de sus reglas, o el reemplazo de `replace_all`
usa un grupo que no existe. El mensaje muestra dónde.

Mal:     find_all(texto "([0-9]+")      # el `(` nunca se cierra
Bien:    find_all(texto "([0-9]+)")
Mal:     split_by(texto "*")            # `*` no repite nada
Bien:    split_by(texto "[*]")          # el signo * en sí, entre corchetes
Mal:     replace_all(fecha "(\\d+)-(\\d+)" "$3")    # solo 2 grupos
Bien:    replace_all(fecha "(\\d+)-(\\d+)" "$2/$1")

En un texto de Rythme, la barra invertida se escribe dos veces ("\\d") y las
llaves se escriben \{ y \} ("[0-9]\{4\}"). `rythme help regex` muestra todo lo
que puede decir una regex. Cuando la regex está escrita en el código,
`rythme check` encuentra el error antes de ejecutar."#,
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
            r#"W001 — Nombre sin usar

Un nombre se define pero nunca se usa. Suele ser una errata o un paso
olvidado. Si es a propósito, empieza el nombre por `_`: `_sin_usar = ...`.

Una función no puede cambiar un nombre de fuera: devuelve el valor nuevo.

Mal:     fn sumar_uno(n)
           n = n + 1             # se pierde cuando termina la función
         end
Bien:    fn sumar_uno(n) = n + 1
         cuenta = sumar_uno(cuenta)"#,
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
            r#"W002 — Caso olvidado

Un `match` (o una función con varias definiciones) no trata todos los valores
posibles. El mensaje lista lo que falta. Si llega ese valor, el programa se
detendrá con E006.

  type Semaforo = Rojo | Ambar | Verde
  fn siguiente(Rojo) = Verde
  fn siguiente(Verde) = Ambar
  # W002: `siguiente` no trata `Ambar`. Añade la definición que falta:
  fn siguiente(Ambar) = Rojo"#,
        ),
        (
            r#"W003 — Built-in function hidden

You defined a name that already belongs to a built-in function. In your file,
the name now means your definition. Choose another name to keep both."#,
            r#"W003 — Función integrada oculta

Definiste un nombre que ya pertenece a una función integrada. En tu archivo,
el nombre significa ahora tu definición. Elige otro nombre para conservar las
dos."#,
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
            r#"W004 — Caso nunca alcanzado

Los casos se prueban en orden, y un valor va al primero que le encaja. Un caso
(o una definición de una función) nunca se puede usar cuando:
  - un caso anterior lo acepta todo (`_`, o un simple nombre): pon ese
    al final;
  - un caso anterior ya trata los mismos valores: `1 -> ...` dos veces;
  - el valor nunca puede tener esta forma: un Text nunca encaja con un patrón
    de lista como `[primero ..resto]`, un número nunca encaja con `Some(x)`;
  - un intervalo está vacío: `9..1` no contiene ningún número, escribe `1..9`.

  match nombre                   # `nombre` es un Text
    [primero ..] -> primero     # W004: un Text no es una lista
    _ -> "?"
  end
Para mirar los caracteres de un texto, usa `chars(nombre)`."#,
        ),
        (
            r#"W005 — Unknown function after a dot

`value.name(args)` calls the function `name(value args)`, or the field `name`
of a record. No function has this name, and no record of the file has such a
field: it is probably a typo.

Wrong:   fn size(xs) = xs.lenght()
Right:   fn size(xs) = xs.len()"#,
            r#"W005 — Función desconocida tras un punto

`valor.nombre(args)` llama a la función `nombre(valor args)`, o al campo
`nombre` de un registro. Ninguna función tiene este nombre, y ningún registro
del archivo tiene ese campo: probablemente es una errata.

Mal:     fn tamano(xs) = xs.lenght()
Bien:    fn tamano(xs) = xs.len()"#,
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
            r#"W006 — Comparación siempre falsa

Los valores de tipos distintos nunca son iguales: Rythme nunca los convierte
sin avisar. Cuando `x` es un número, `x == "1"` siempre es falso y `x != "1"`
siempre verdadero. Suele ser una conversión olvidada, o un valor dentro de una
Option comparado como si estuviera fuera.

Mal:     if cuenta == "3" then ...           (un número y un texto)
Bien:    if cuenta == 3 then ...
Mal:     get(notas "ada") == 19             (una Option y un número)
Bien:    get(notas "ada") == Some(19)
Bien:    unwrap_or(get(notas "ada") 0) == 19"#,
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
            r#"W007 — Prueba que nunca puede fallar

Una prueba solo falla cuando se detiene con un error, o cuando termina con
`false`, `None` o `Err(...)`. Una prueba que solo calcula o muestra un valor
con funciones que nunca se detienen, y nunca lo compara con lo esperado, nunca
puede fallar: no comprueba nada.

Mal:     test "longitud" = len([1 2])
Mal:     test "longitud" = print(len([1 2]))
Bien:    test "longitud" = assert_eq(len([1 2]) 2)
Bien:    test "longitud" = len([1 2]) == 2"#,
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

Los valores nunca cambian en Rythme: `push(lista 4)` no añade 4 a `lista`, da
una lista nueva. Una línea que solo llama a una función así, y no hace nada
con lo que da, no hace nada en absoluto.

Mal:     push(numeros 4)               # `numeros` no cambia
Bien:    numeros = push(numeros 4)     # el nombre recibe la lista nueva
Mal:     nombre.upper()
Bien:    print(nombre.upper())

Un error también puede perderse: `write_file` da `Err(mensaje)` cuando falla,
y no detiene el programa. También el error de una tarea (`async fn`) que
nunca se espera.

Mal:     write_file("a.txt" "hola")            # nada dice que ha fallado
Bien:    unwrap(write_file("a.txt" "hola"))    # se detiene, y dice por qué
A propósito:  _ = write_file("a.txt" "hola")"#,
        ),
        (
            r#"W009 — A function shown instead of its value

A function shown in a text or printed appears as `<fn name>`. To show what
it gives, call it, with parentheses, even when it takes no argument.

  fn greeting() = "hello"
Wrong:   print("{greeting}")          # shows <fn greeting>
Right:   print("{greeting()}")        # shows hello"#,
            r#"W009 — Una función mostrada en vez de su valor

Una función mostrada en un texto o impresa aparece como `<fn nombre>`. Para
mostrar lo que da, llámala, con paréntesis, aunque no reciba argumentos.

  fn saludo() = "hola"
Mal:     print("{saludo}")            # muestra <fn saludo>
Bien:    print("{saludo()}")          # muestra hola"#,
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
            r#"W010 — Intervalos que se solapan

Un patrón de intervalo `a..b` encaja con los números de `a` a `b`, ambos
incluidos. Cuando dos intervalos de un `match` (o de las definiciones de una
función) comparten números, esos números siempre van al primero: el segundo
nunca los ve. Suele ser un extremo escrito dos veces.

Mal:     match edad
           0..18 -> "joven"
           18..65 -> "adulto"        # W010: 18 va a "joven"
           _ -> "mayor"
         end
Bien:    0..17 -> "joven"
         18..64 -> "adulto"
Para los números decimales, que caen entre 17 y 18, compara mejor:
  a if a < 18 -> "joven""#,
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
            r#"W011 — Índice o resta en lugar de una llamada

Una llamada siempre lleva paréntesis. Cuando el archivo da un valor a `show`
en alguna parte (con `=`, como parámetro de una función, o en un patrón),
`show [1]` es un índice y `show -1` una resta, en todo el archivo, incluso
donde `show` es una función. El valor puede darse lejos, a un parámetro de
otra función.

Mal:     fn show(xs) = print(xs)
         fn twice(show) = show * 2
         fn one() = show [1]         # W011: un índice de la función
Bien:    fn one() = show([1])
O da otro nombre al parámetro: fn twice(n) = n * 2"#,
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
            r#"W012 — Un espacio entre valores

En una lista, un registro o los argumentos de una llamada, un espacio separa
los valores, con o sin comas: un espacio antes de `-x`, `[` o `(` empieza un
valor nuevo. `[1 -2]` son dos números, `[[1] [2]]` dos listas, `[f (x)]` una
función y un valor. Sin el espacio, o con espacios a ambos lados de `-`, es un
solo valor: `x - 1`, `x-1`, `xs[0]`, `f(x)`.

En otros sitios solo hay un valor: `y = x -1` resta, `xs [0]` es un índice y
`f (x)` una llamada, pero parecen dos valores. `rythme fix` los escribe
`x - 1`, `xs[0]` y `f(x)`.

En una lista o una llamada, el aviso señala una función seguida de un valor
entre paréntesis, seguramente una llamada escrita con un espacio, y un
espacio que separa dos valores donde los demás se separan con comas: antes
de Rythme 2.2, `[x -1, 2]` restaba.

Mal:     y = x -1                    # W012: resta, parecen dos valores
         print([f (2)])              # W012: f no se llama
         total = sum([a -b, c])      # W012: tres valores
Bien:    y = x - 1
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
            r#"W013 — Una línea fuera del `else`

En varias líneas, `end` cierra un `if`. Sin él, cada rama contiene una sola
expresión: una segunda línea debajo del `else` no forma parte de él, y se
ejecuta en todos los casos, incluso cuando la condición es verdadera.

Mal:     if edad >= 18 then
           print("adulto")
         else
           print("menor")
           print("prohibido entrar")   # W013: también se muestra a los adultos
Bien:    if edad >= 18 then
           print("adulto")
         else
           print("menor")
           print("prohibido entrar")
         end

Si la línea va de verdad después del `if`, alinéala con el `if`."#,
        ),
        ("Defines a function: `fn name(x) = expression`, or with its body on the following lines, finished by `end`. Without a name, `fn(x) = x * 2` is an anonymous function.", "Define una función: `fn nombre(x) = expresión`, o con su cuerpo en las líneas siguientes, terminado con `end`. Sin nombre, `fn(x) = x * 2` es una función anónima."),
        ("Before `fn`, at the top level of a file: `async fn name(x) = ...` defines a function whose call starts it at once and gives a Task; `await task` gives its result. Tasks run at the same time, on other cores: start several, then await them. `async` is a keyword only before `fn`; elsewhere it is a name like any other.", "Delante de `fn`, en el nivel superior de un archivo: `async fn nombre(x) = ...` define una función cuya llamada la inicia enseguida y da una Task; `await tarea` da su resultado. Las tareas se ejecutan al mismo tiempo, en otros núcleos: inicia varias y luego espéralas. `async` solo es una palabra clave delante de `fn`; en otros sitios es un nombre como cualquier otro."),
        ("Before a value: `await task` waits for a task (the call of an `async fn`) and gives its result, like `await(task)`. An error in the task stops the program at the `await`. `await_all(tasks)` waits for a list of tasks. `await_for(task seconds)` waits no longer than that time. A channel (`channel()`, `send`, `close`) gives values while the task runs.", "Delante de un valor: `await tarea` espera una tarea (la llamada de una `async fn`) y da su resultado, como `await(tarea)`. Un error en la tarea detiene el programa en el `await`. `await_all(tareas)` espera una lista de tareas. `await_for(tarea segundos)` espera solo ese tiempo. Un canal (`channel()`, `send`, `close`) da valores mientras la tarea se ejecuta."),
        ("Chooses between two values, `if condition then value else other`, or does something only when a condition is true, without `else`. On several lines, it is closed by `end`.", "Elige entre dos valores, `if condición then valor else otro`, o hace algo solo cuando una condición es verdadera, sin `else`. En varias líneas, se cierra con `end`."),
        ("Separates the condition of an `if` from the value it gives when the condition is true.", "Separa la condición de un `if` del valor que da cuando la condición es verdadera."),
        ("Gives the value of an `if` when the condition is false; `else if` chains several conditions. An `if` that only does something (`if ready then print(x)`) needs no `else`.", "Da el valor de un `if` cuando la condición es falsa; `else if` encadena varias condiciones. Un `if` que solo hace algo (`if listo then print(x)`) no necesita `else`."),
        (
            "Removed in Rythme 3.0: write the opposite with `not`, `if not condition then a else b`. `rythme fix` rewrites it.",
            "Retirado en Rythme 3.0: escribe lo contrario con `not`, `if not condición then a else b`. `rythme fix` lo reescribe.",
        ),
        ("Chooses according to the shape of a value: one case per line, `pattern -> result`, finished by `end`. Cases are tried in order, and `rythme check` warns about forgotten cases.", "Elige según la forma de un valor: un caso por línea, `patrón -> resultado`, terminado con `end`. Los casos se prueban en orden, y `rythme check` avisa de los casos olvidados."),
        ("Closes a block: a function written on several lines, a `match`, a `for` or a `while`, an `if` on several lines, a `do` or a `test`.", "Cierra un bloque: una función escrita en varias líneas, un `match`, un `for` o un `while`, un `if` en varias líneas, un `do` o un `test`."),
        ("Goes through a list, one element at a time: `for x in list do ... end` runs the body for each element, and gives `()`. The body may give new values to the names of the code around the loop (`total += x`). When the body follows `do` on the same line, the loop is complete without `end`: `for x in list do print(x)`. The name may be a pattern (`for [i x] in enumerate(xs)`); a dict gives two names, its key and its value; a set works too. The next turn always gives the name its next element, even if the body changed it: to skip some, use a `while`. A change of this name does not change the list: for that, write `for [i x] in enumerate(xs) do xs[i].hp -= 1`.", "Recorre una lista, un elemento cada vez: `for x in lista do ... end` ejecuta el cuerpo para cada elemento, y da `()`. El cuerpo puede dar valores nuevos a los nombres del código que rodea al bucle (`total += x`). Cuando el cuerpo sigue a `do` en la misma línea, el bucle está completo sin `end`: `for x in lista do print(x)`. El nombre puede ser un patrón (`for [i x] in enumerate(xs)`); un diccionario da dos nombres, su clave y su valor; un conjunto también sirve. La vuelta siguiente siempre da al nombre su próximo elemento, aunque el cuerpo lo haya cambiado: para saltarse algunos, usa un `while`. Cambiar ese nombre no cambia la lista: para eso, escribe `for [i x] in enumerate(xs) do xs[i].hp -= 1`."),
        ("Repeats its body while a condition is true: `while condition do ... end`. The body gives a new value to a name the condition reads, or the loop never ends. When the body follows `do` on the same line, the loop is complete without `end`. It gives `()`.", "Repite su cuerpo mientras una condición sea verdadera: `while condición do ... end`. El cuerpo da un valor nuevo a un nombre que la condición lee, o el bucle nunca termina. Cuando el cuerpo sigue a `do` en la misma línea, el bucle está completo sin `end`. Da `()`."),
        ("Leaves the function at once, with a value: `return value` (`return` alone gives `()`). The last line of a function already gives its value: `return` is for leaving earlier, from an `if` or a loop. In a `fn(x) ... end` given to `each`, it leaves only that `fn`: to leave the whole function, use a `for` loop.", "Sale de la función enseguida, con un valor: `return valor` (`return` a solas da `()`). La última línea de una función ya da su valor: `return` sirve para salir antes, desde un `if` o un bucle. En una `fn(x) ... end` dada a `each`, solo sale de esa `fn`: para salir de toda la función, usa un bucle `for`."),
        ("In a `for` loop, separates the names from what the loop goes through: `for x in list do ... end`. Elsewhere, `in` is a name like any other: to know if a list, a text or a dict contains a value, write `contains(xs x)`.", "En un bucle `for`, separa los nombres de lo que recorre el bucle: `for x in lista do ... end`. En otros sitios, `in` es un nombre como cualquier otro: para saber si una lista, un texto o un diccionario contiene un valor, escribe `contains(xs x)`."),
        (
            "Groups several steps inside an expression, up to `end`. The last line gives the value. It also opens the body of a `for` loop.",
            "Agrupa varios pasos dentro de una expresión, hasta `end`. La última línea da el valor. También abre el cuerpo de un bucle `for`.",
        ),
        ("Defines your own type and its variants. Each variant is a constructor, with or without fields.", "Define tu propio tipo y sus variantes. Cada variante es un constructor, con o sin campos."),
        ("Defines a test, next to the code. `rythme test file.ry` runs the tests of the file.", "Define una prueba, junto al código. `rythme test archivo.ry` ejecuta las pruebas del archivo."),
        ("Uses another file through its name: `use geometry`, then `geometry.area(2)`. The path is relative to the folder of the file that contains `use`.", "Usa otro archivo a través de su nombre: `use geometria`, y luego `geometria.area(2)`. La ruta es relativa a la carpeta del archivo que contiene `use`."),
        ("True when both conditions are true. The second one is computed only if the first one is true.", "Verdadero cuando las dos condiciones son verdaderas. La segunda solo se calcula si la primera es verdadera."),
        ("True when at least one of the conditions is true. The second one is computed only if the first one is false.", "Verdadero cuando al menos una de las condiciones es verdadera. La segunda solo se calcula si la primera es falsa."),
        ("Inverts a condition: `not true` is `false`.", "Invierte una condición: `not true` es `false`."),
        ("One of the two values of the type Bool.", "Uno de los dos valores del tipo Bool."),
        ("Shows values on the screen, separated by spaces, then always goes to the next line. To write a line piece by piece, build it in a text first, then print it.", "Muestra valores en la pantalla, separados por espacios, y luego pasa siempre a la línea siguiente. Para escribir una línea por trozos, constrúyela antes en un texto, y luego muéstralo."),
        ("Shows a value with its position in the code (on the error output) and returns it unchanged. Handy in the middle of a pipeline.", "Muestra un valor con su posición en el código (en la salida de errores) y lo devuelve sin cambios. Útil en medio de una cadena."),
        ("Converts any value to text. With a number of decimals, writes a number with exactly that many digits after the point.", "Convierte cualquier valor en texto. Con un número de decimales, escribe un número con exactamente esas cifras después del punto."),
        ("Shows the prompt, then reads a line typed on the keyboard and returns it as text. For a number, convert it: `age = int(input(\"Your age? \"))`.", "Muestra el mensaje, luego lee una línea escrita en el teclado y la devuelve como texto. Para un número, conviértela: `edad = int(input(\"¿Tu edad? \"))`."),
        ("Reads all the lines of the standard input, until its end: `Ok(list of texts)`, or `Err(message)` if it cannot be read. For `rythme count.ry < names.txt`, or text typed until Ctrl-D (Ctrl-Z then Enter on Windows).", "Lee todas las líneas de la entrada estándar, hasta su final: `Ok(lista de textos)`, o `Err(mensaje)` si no se puede leer. Para `rythme contar.ry < nombres.txt`, o texto escrito hasta Ctrl-D (Ctrl-Z y luego Intro en Windows)."),
        ("Returns the name of the type of a value: \"Int\", \"Float\", \"Text\", \"Bool\", \"List\", \"Record\", \"Function\", \"Unit\" (for `()`), \"Symbol\" (for `:ok`), \"Option\", \"Result\", or the name of your own type.", "Devuelve el nombre del tipo de un valor: \"Int\", \"Float\", \"Text\", \"Bool\", \"List\", \"Record\", \"Function\", \"Unit\" (para `()`), \"Symbol\" (para `:ok`), \"Option\", \"Result\", o el nombre de tu propio tipo."),
        ("Shows help: about a function (`help(map)`), a topic (`help(\"lists\")`), or what you can do with a value (`help([1 2])`).", "Muestra la ayuda: sobre una función (`help(map)`), un tema (`help(\"lists\")`), o lo que puedes hacer con un valor (`help([1 2])`)."),
        ("Stops with an error if the condition is false. Mostly used in tests.", "Se detiene con un error si la condición es falsa. Se usa sobre todo en las pruebas."),
        ("Stops with an error showing both values if they are different. Mostly used in tests.", "Se detiene con un error que muestra los dos valores si son distintos. Se usa sobre todo en las pruebas."),
        ("Stops the program with an error message. Prefer returning `Err(...)` for errors that can be handled.", "Detiene el programa con un mensaje de error. Mejor devuelve `Err(...)` para los errores que se pueden tratar."),
        ("Returns the list of the words given after the file name on the command line.", "Devuelve la lista de las palabras dadas después del nombre del archivo en la línea de comandos."),
        ("Reads the options of the command line (the words of `args()`, or the list given) into a record, in a Result: `--name=value` gives the text `value`, `--name` and `-n` give `true`, a `-` in a name becomes `_`, and the other words are in the field `args` (all of them after `--`). An option given twice, or a word like `-abc`, gives `Err(message)`. Use `get(opts \"name\")` or `contains(opts \"name\")` for an option that may be missing.", "Lee las opciones de la línea de comandos (las palabras de `args()`, o la lista dada) en un registro, dentro de un Result: `--nombre=valor` da el texto `valor`, `--nombre` y `-n` dan `true`, un `-` en un nombre se vuelve `_`, y las demás palabras están en el campo `args` (todas las que van después de `--`). Una opción dada dos veces, o una palabra como `-abc`, da `Err(mensaje)`. Usa `get(opts \"nombre\")` o `contains(opts \"nombre\")` para una opción que puede faltar."),
        ("The value of an environment variable of the system, as an Option: `Some(text)`, or `None` if it is not set.", "El valor de una variable de entorno del sistema, como Option: `Some(texto)`, o `None` si no está definida."),
        ("Stops the program immediately. The code (0 by default) tells the system if everything went well (0) or not; Rythme itself exits with 1 after an error in the program (see `rythme help system`).", "Detiene el programa enseguida. El código (0 por defecto) dice al sistema si todo fue bien (0) o no; el propio Rythme sale con 1 tras un error en el programa (consulta `rythme help system`)."),
        ("Returns the current time in seconds (a Float), counted from 1 January 1970. Subtract two times to measure a duration.", "Devuelve la hora actual en segundos (un Float), contados desde el 1 de enero de 1970. Resta dos horas para medir una duración."),
        ("random() gives a decimal number between 0 and 1; random(a b) a whole number from a to b (included); random(list) a random element.", "random() da un número decimal entre 0 y 1; random(a b) un número entero de a a b (incluido); random(lista) un elemento al azar."),
        ("Absolute value: the number without its sign.", "Valor absoluto: el número sin su signo."),
        ("The smallest of the values, or of the elements of a list.", "El más pequeño de los valores, o de los elementos de una lista."),
        ("The largest of the values, or of the elements of a list.", "El más grande de los valores, o de los elementos de una lista."),
        ("Square root.", "Raíz cuadrada."),
        ("x to the power n (same as `x ** n`).", "x elevado a n (igual que `x ** n`)."),
        ("Rounds down to a whole number.", "Redondea hacia abajo a un número entero."),
        ("Rounds up to a whole number.", "Redondea hacia arriba a un número entero."),
        ("Rounds to the nearest whole number, or to the given number of decimal digits. To always show 2 decimals, as in a price: `text(x 2)`.", "Redondea al número entero más cercano, o al número de decimales dado. Para mostrar siempre 2 decimales, como en un precio: `text(x 2)`."),
        ("Converts to a whole number (Int): decimals are cut, texts are read. To keep the decimals, as in a price: `float`.", "Convierte en un número entero (Int): los decimales se cortan, los textos se leen. Para conservar los decimales, como en un precio: `float`."),
        ("Converts to a decimal number (Float).", "Convierte en un número decimal (Float)."),
        ("Sine (x in radians).", "Seno (x en radianes)."),
        ("Cosine (x in radians).", "Coseno (x en radianes)."),
        ("Tangent (x in radians).", "Tangente (x en radianes)."),
        ("Arc sine: the angle (in radians) whose sine is x, for x from -1 to 1.", "Arcoseno: el ángulo (en radianes) cuyo seno es x, para x de -1 a 1."),
        ("Arc cosine: the angle (in radians) whose cosine is x, for x from -1 to 1.", "Arcocoseno: el ángulo (en radianes) cuyo coseno es x, para x de -1 a 1."),
        ("Arc tangent: the angle (in radians) whose tangent is y. With two numbers, the angle of the point (x, y), from -pi to pi.", "Arcotangente: el ángulo (en radianes) cuya tangente es y. Con dos números, el ángulo del punto (x, y), de -pi a pi."),
        ("Logarithm: natural (base e) by default, or in the given base.", "Logaritmo: natural (base e) por defecto, o en la base dada."),
        ("e to the power x.", "e elevado a x."),
        ("Is the whole number even?", "¿Es par el número entero?"),
        ("Is the whole number odd?", "¿Es impar el número entero?"),
        ("Greatest common divisor of two whole numbers: the largest number that divides both.", "Máximo común divisor de dos números enteros: el mayor número que divide a los dos."),
        ("Least common multiple of two whole numbers: the smallest number divisible by both.", "Mínimo común múltiplo de dos números enteros: el menor número divisible por los dos."),
        ("Length of a text (in characters), a list, a record, a dict or a set.", "Longitud de un texto (en caracteres), una lista, un registro, un dict o un conjunto."),
        ("The text in uppercase.", "El texto en mayúsculas."),
        ("The text in lowercase.", "El texto en minúsculas."),
        ("The text with its first character in uppercase (the rest is unchanged).", "El texto con su primer carácter en mayúscula (el resto no cambia)."),
        ("The text without spaces and line breaks at the start and the end.", "El texto sin espacios ni saltos de línea al principio y al final."),
        ("Adds `fill` (a space by default) before the text until it is `width` characters long: numbers line up in columns. A value that is not a text is first shown as `print` shows it.", "Añade `fill` (un espacio por defecto) delante del texto hasta que mida `width` caracteres: los números se alinean en columnas. Un valor que no es un texto se muestra antes como lo muestra `print`."),
        ("Adds `fill` (a space by default) after the text until it is `width` characters long.", "Añade `fill` (un espacio por defecto) detrás del texto hasta que mida `width` caracteres."),
        ("Cuts a text into a list of texts. Without separator, cuts at spaces.", "Corta un texto en una lista de textos. Sin separador, corta en los espacios."),
        ("Glues the elements of a list into one text, with the separator between them.", "Pega los elementos de una lista en un solo texto, con el separador entre ellos."),
        ("Does the text contain this piece of text? Does the list (or the set) contain this element? Does the record have this field, or the dict this key?", "¿Contiene el texto este trozo de texto? ¿Contiene la lista (o el conjunto) este elemento? ¿Tiene el registro este campo, o el dict esta clave?"),
        ("Does the text start with this piece of text?", "¿Empieza el texto por este trozo de texto?"),
        ("Does the text end with this piece of text?", "¿Termina el texto con este trozo de texto?"),
        ("Replaces every occurrence of `old` by `new`.", "Reemplaza cada aparición de `old` por `new`."),
        ("The list of the characters of a text.", "La lista de los caracteres de un texto."),
        ("The list of the lines of a text.", "La lista de las líneas de un texto."),
        ("The number of a character (its Unicode code point).", "El número de un carácter (su punto de código Unicode)."),
        ("The character with this number (Unicode code point): the opposite of `char_code`.", "El carácter con este número (punto de código Unicode): lo contrario de `char_code`."),
        ("Is the text made only of digits from 0 to 9 (and not empty)?", "¿Está hecho el texto solo de cifras del 0 al 9 (y no vacío)?"),
        ("Is the text made only of letters, accented ones included (and not empty)?", "¿Está hecho el texto solo de letras, también con tilde (y no vacío)?"),
        ("Is the text made only of spaces, tabs and line breaks (and not empty)?", "¿Está hecho el texto solo de espacios, tabuladores y saltos de línea (y no vacío)?"),
        ("A text or a list repeated n times.", "Un texto o una lista repetidos n veces."),
        ("Reads a whole number from a text: `Ok(number)`, or `Err(message)` if the text is not a number.", "Lee un número entero de un texto: `Ok(número)`, o `Err(mensaje)` si el texto no es un número."),
        ("Reads a decimal number from a text: `Ok(number)` or `Err(message)`.", "Lee un número decimal de un texto: `Ok(número)` o `Err(mensaje)`."),
        ("Reads a JSON text: `Ok(value)`, or `Err(message)` if the text is not valid JSON. Objects become records, arrays lists, and null `None`: a field that is null gives `Some(None)` with `get` and `dig` (what to do with it: `rythme help json`).", "Lee un texto JSON: `Ok(valor)`, o `Err(mensaje)` si el texto no es JSON válido. Los objetos se vuelven registros, los arrays listas, y null `None`: un campo que es null da `Some(None)` con `get` y `dig` (qué hacer con él: `rythme help json`)."),
        ("Writes a value as JSON text: records become objects, lists arrays, and `None` null. With `indent`, one element per line, shifted by that many spaces.", "Escribe un valor como texto JSON: los registros se vuelven objetos, las listas arrays, y `None` null. Con `indent`, un elemento por línea, desplazado ese número de espacios."),
        ("The text without spaces and line breaks at the start.", "El texto sin espacios ni saltos de línea al principio."),
        ("The text without spaces and line breaks at the end.", "El texto sin espacios ni saltos de línea al final."),
        ("The list of the words of a text: letters and digits, accents included, with `'` or `-` inside a word. Punctuation and spaces separate them.", "La lista de las palabras de un texto: letras y cifras, tildes incluidas, con `'` o `-` dentro de una palabra. Los signos de puntuación y los espacios las separan."),
        ("Are the two texts the same when uppercase and lowercase letters count as equal?", "¿Son iguales los dos textos cuando las mayúsculas y las minúsculas cuentan como iguales?"),
        ("Writes a number for people: thousands separated, with exactly `decimals` decimals if given, in the style of a language: \"en\" (1,234.5, by default), \"fr\" (1 234,5), \"de\", \"es\", \"it\", \"nl\" or \"pt\" (1.234,5). To line it up in a column, use `pad_left`.", "Escribe un número para las personas: miles separados, con exactamente `decimals` decimales si se dan, al estilo de un idioma: \"en\" (1,234.5, por defecto), \"fr\" (1 234,5), \"de\", \"es\", \"it\", \"nl\" o \"pt\" (1.234,5). Para alinearlo en una columna, usa `pad_left`."),
        ("Does the whole text match the regex (a regular expression: see `rythme help regex`)? To look for the regex anywhere in the text, use `find_first`.", "¿Encaja el texto entero con la regex (una expresión regular: consulta `rythme help regex`)? Para buscar la regex en cualquier parte del texto, usa `find_first`."),
        ("The first piece of the text that matches the regex, as an Option: `Some(piece)`, or `None` if there is none.", "El primer trozo del texto que encaja con la regex, como Option: `Some(trozo)`, o `None` si no hay ninguno."),
        ("Every piece of the text that matches the regex, from left to right.", "Todos los trozos del texto que encajan con la regex, de izquierda a derecha."),
        ("The first match of the regex, as an Option of a list: the whole piece, then the text of each group `(...)`, in order (\"\" for a group that matched nothing).", "La primera coincidencia de la regex, como Option de una lista: el trozo entero, y luego el texto de cada grupo `(...)`, en orden (\"\" para un grupo que no encajó con nada)."),
        ("Like `captures`, for every match: a list of lists.", "Como `captures`, para cada coincidencia: una lista de listas."),
        ("The first match of a regex with named groups `(?<name>...)`, as an Option of a record: one field for each name.", "La primera coincidencia de una regex con grupos con nombre `(?<nombre>...)`, como Option de un registro: un campo para cada nombre."),
        ("Cuts a text at every piece that matches the regex.", "Corta un texto en cada trozo que encaja con la regex."),
        ("Replaces every piece that matches the regex. `new` is a text, where `$1` stands for the text of group 1 (`$<name>` for a named group, `$0` for the whole piece, `$$` for a `$`), or a function that receives each piece and gives its replacement.", "Reemplaza cada trozo que encaja con la regex. `new` es un texto, donde `$1` representa el texto del grupo 1 (`$<nombre>` para un grupo con nombre, `$0` para el trozo entero, `$$` para un `$`), o una función que recibe cada trozo y da su reemplazo."),
        ("Applies the function f to each element and returns the list of the results. Also works on Option and Result, and on a set (giving the set of the results).", "Aplica la función f a cada elemento y devuelve la lista de los resultados. También funciona con Option y Result, y con un conjunto (dando el conjunto de los resultados)."),
        ("Keeps only the elements for which f returns true. Also works on a set, and on a dict, where f receives each key and its value.", "Se queda solo con los elementos para los que f devuelve true. También funciona con un conjunto, y con un dict, donde f recibe cada clave y su valor."),
        ("Combines all the elements into one value: starts with `start`, then computes f(result element) for each element.", "Combina todos los elementos en un solo valor: empieza con `start`, y luego calcula f(resultado elemento) para cada elemento."),
        ("Like fold, but gives the list of every intermediate result: running totals, for example.", "Como fold, pero da la lista de todos los resultados intermedios: totales parciales, por ejemplo."),
        ("Calls f on each element, for its effect (like printing). Returns (). Also works on a set, and on a dict, where f receives each key and its value.", "Llama a f con cada elemento, por su efecto (como mostrar). Devuelve (). También funciona con un conjunto, y con un dict, donde f recibe cada clave y su valor."),
        ("The sum of the numbers of a list; with f, the sum of f(x) for each element.", "La suma de los números de una lista; con f, la suma de f(x) para cada elemento."),
        ("The product of the numbers of a list.", "El producto de los números de una lista."),
        ("The first element of a list (or character of a text), as an Option: `Some(x)`, or `None` if there is none. With n, the first n elements (like `take`).", "El primer elemento de una lista (o carácter de un texto), como Option: `Some(x)`, o `None` si no hay ninguno. Con n, los n primeros elementos (como `take`)."),
        ("The last element of a list (or character of a text), as an Option. With n, the last n elements.", "El último elemento de una lista (o carácter de un texto), como Option. Con n, los n últimos elementos."),
        ("The element at a position of a list or text, the field of a record, or the value of a key of a dict, as an Option (never an error). Negative positions count from the end.", "El elemento en una posición de una lista o de un texto, el campo de un registro, o el valor de una clave de un dict, como Option (nunca un error). Las posiciones negativas cuentan desde el final."),
        ("A new list with x added at the end; or a new set with x added.", "Una lista nueva con x añadido al final; o un conjunto nuevo con x añadido."),
        ("A new list where the element at position i is replaced by x. Negative positions count from the end.", "Una lista nueva en la que el elemento de la posición i se reemplaza por x. Las posiciones negativas cuentan desde el final."),
        ("A new list with x inserted so that it is at position i (-1 adds it at the end).", "Una lista nueva con x insertado para que quede en la posición i (-1 lo añade al final)."),
        ("A new list without the element at position i. Negative positions count from the end.", "Una lista nueva sin el elemento de la posición i. Las posiciones negativas cuentan desde el final."),
        ("The list or text in reverse order.", "La lista o el texto en orden inverso."),
        ("The list sorted from smallest to largest (numbers; texts letter by letter: capitals first, accented letters after z). For the largest first: `sort(list) |> reverse`.", "La lista ordenada de menor a mayor (los números por su valor; los textos letra por letra: primero las mayúsculas, y las letras con acento después de la z). Para el mayor primero: `sort(lista) |> reverse`."),
        ("Sorts the list by the value that the function `key` gives for each element. Elements with the same value keep their order.", "Ordena la lista según el valor que da la función `key` para cada elemento. Los elementos con el mismo valor conservan su orden."),
        ("The list without duplicates (the first occurrence is kept).", "La lista sin repetidos (se conserva la primera aparición)."),
        ("The elements of the list in a random order.", "Los elementos de la lista en un orden aleatorio."),
        ("The part of a list or text from position `start` (included) to `end` (excluded). Negative positions count from the end.", "La parte de una lista o de un texto desde la posición `start` (incluida) hasta `end` (excluida). Las posiciones negativas cuentan desde el final."),
        ("The first n elements of a list or text.", "Los n primeros elementos de una lista o de un texto."),
        ("The list or text without its first n elements.", "La lista o el texto sin sus n primeros elementos."),
        ("The first elements of a list (or characters of a text), as long as f is true for them.", "Los primeros elementos de una lista (o caracteres de un texto), mientras f sea verdadera para ellos."),
        ("The list (or text) without its first elements for which f is true.", "La lista (o el texto) sin sus primeros elementos para los que f es verdadera."),
        ("One element out of n of a list (or text), starting with the first. On a range: the numbers with a step.", "Un elemento de cada n de una lista (o de un texto), empezando por el primero. En un intervalo: los números con un paso."),
        ("Cuts a list (or text) into pieces of n elements; the last piece may be shorter.", "Corta una lista (o un texto) en trozos de n elementos; el último trozo puede ser más corto."),
        ("Every group of n neighbouring elements of a list (or text), in order: handy to compare each element with the next one.", "Cada grupo de n elementos vecinos de una lista (o de un texto), en orden: útil para comparar cada elemento con el siguiente."),
        ("Pairs each element with its position: [[0 x0] [1 x1] ...].", "Empareja cada elemento con su posición: [[0 x0] [1 x1] ...]."),
        ("Is f true for at least one element?", "¿Es f verdadera para al menos un elemento?"),
        ("Is f true for every element?", "¿Es f verdadera para todos los elementos?"),
        ("The first element for which f is true, as an Option.", "El primer elemento para el que f es verdadera, como Option."),
        ("How many elements make f true; without f, how many elements there are.", "Cuántos elementos hacen verdadera a f; sin f, cuántos elementos hay."),
        ("The elements for which f is false: the opposite of `filter`. Also works on a set and on a dict, like `filter`.", "Los elementos para los que f es falsa: lo contrario de `filter`. También funciona con un conjunto y con un dict, como `filter`."),
        ("The position of an element in a list (or of a piece of text in a text), as an Option.", "La posición de un elemento en una lista (o de un trozo de texto en un texto), como Option."),
        ("The element for which the function `key` gives the smallest value (the first one if there are several).", "El elemento para el que la función `key` da el menor valor (el primero si hay varios)."),
        ("The element for which the function `key` gives the largest value (the first one if there are several).", "El elemento para el que la función `key` da el mayor valor (el primero si hay varios)."),
        ("Joins a list of lists into one list.", "Junta una lista de listas en una sola lista."),
        ("Like map, when f returns a list: the lists are joined.", "Como map, cuando f devuelve una lista: las listas se juntan."),
        ("Splits a list in two: [elements where f is true, elements where f is false].", "Divide una lista en dos: [elementos donde f es verdadera, elementos donde f es falsa]."),
        ("Groups the elements in a record: the key is the text of what `key` returns, the value the list of matching elements.", "Agrupa los elementos en un registro: la clave es el texto de lo que devuelve `key`, el valor la lista de los elementos correspondientes."),
        ("Is the list, text, record, dict or set empty?", "¿Está vacío la lista, el texto, el registro, el dict o el conjunto?"),
        ("The list of the field names of a record, or of the keys of a dict (in order).", "La lista de los nombres de los campos de un registro, o de las claves de un dict (en orden)."),
        ("The list of the values of a record or of a dict (in the order of its keys), or of the elements of a set (in order).", "La lista de los valores de un registro o de un dict (en el orden de sus claves), o de los elementos de un conjunto (en orden)."),
        ("The list of the [name value] pairs of a record, or of the [key value] pairs of a dict.", "La lista de los pares [nombre valor] de un registro, o de los pares [clave valor] de un dict."),
        ("Builds a record from a list of [name value] pairs: the opposite of `entries`.", "Construye un registro a partir de una lista de pares [nombre valor]: lo contrario de `entries`."),
        ("A new record with the field set to the value (added or replaced); or a new dict with the key set to the value.", "Un registro nuevo con el campo puesto al valor (añadido o reemplazado); o un dict nuevo con la clave puesta al valor."),
        ("A new record without this field; or a new dict without this key, or a new set without this element.", "Un registro nuevo sin este campo; o un dict nuevo sin esta clave, o un conjunto nuevo sin este elemento."),
        ("A new record (or dict) where f is applied to every value; the names (or keys) stay the same.", "Un registro (o dict) nuevo en el que f se aplica a cada valor; los nombres (o las claves) no cambian."),
        ("A dictionary: keys of any kind (but functions), each with a value, kept in the order of the keys. Made from a list of [key value] pairs (the last value of a key wins), from a record, or empty with `dict()`. Use it with get, put, contains, remove, keys, values, entries, len, map_values, filter, union...", "Un diccionario: claves de cualquier tipo (salvo funciones), cada una con un valor, guardadas en el orden de las claves. Se crea a partir de una lista de pares [clave valor] (gana el último valor de una clave), de un registro, o vacío con `dict()`. Se usa con get, put, contains, remove, keys, values, entries, len, map_values, filter, union..."),
        ("A set: values (but functions) without repetition, kept in order. Made from a list, or empty with `set()`. Use it with contains, push, remove, len, values, filter, map, union, intersection, difference, is_subset.", "Un conjunto: valores (salvo funciones) sin repetición, guardados en orden. Se crea a partir de una lista, o vacío con `set()`. Se usa con contains, push, remove, len, values, filter, map, union, intersection, difference, is_subset."),
        ("The elements of two sets together; or the pairs of two dicts, where the value of b wins for a key in both.", "Los elementos de dos conjuntos juntos; o los pares de dos dicts, donde gana el valor de b para una clave que está en los dos."),
        ("The elements of the set a that are also in b; or the pairs of the dict a whose key is in b.", "Los elementos del conjunto a que también están en b; o los pares del dict a cuya clave está en b."),
        ("The elements of the set a that are not in b; or the pairs of the dict a whose key is not in b.", "Los elementos del conjunto a que no están en b; o los pares del dict a cuya clave no está en b."),
        ("Is every element of the set a also in the set b?", "¿Está cada elemento del conjunto a también en el conjunto b?"),
        ("The value inside `Some(x)` or `Ok(x)`. Stops the program with an error for `None` or `Err(e)`.", "El valor dentro de `Some(x)` u `Ok(x)`. Detiene el programa con un error para `None` o `Err(e)`."),
        ("The value inside `Some(x)` or `Ok(x)`, or the default value for `None` or `Err(e)`.", "El valor dentro de `Some(x)` u `Ok(x)`, o el valor por defecto para `None` o `Err(e)`."),
        ("Is it `Some(...)`?", "¿Es `Some(...)`?"),
        ("Is it `None`?", "¿Es `None`?"),
        ("Is it `Ok(...)`?", "¿Es `Ok(...)`?"),
        ("Is it `Err(...)`?", "¿Es `Err(...)`?"),
        ("Chains steps that may fail: for `Some(x)` or `Ok(x)`, gives f(x), which must be an Option or a Result; `None` and `Err(e)` stay as they are.", "Encadena pasos que pueden fallar: para `Some(x)` u `Ok(x)`, da f(x), que debe ser una Option o un Result; `None` y `Err(e)` se quedan como están."),
        ("Turns an Option into a Result: `Some(x)` gives `Ok(x)`, and `None` gives `Err(error)`. Handy before `?`.", "Convierte una Option en un Result: `Some(x)` da `Ok(x)`, y `None` da `Err(error)`. Útil antes de `?`."),
        ("For `Err(e)`, gives `Err(f(e))`; `Ok(x)` stays as it is. Handy to explain an error better.", "Para `Err(e)`, da `Err(f(e))`; `Ok(x)` se queda como está. Útil para explicar mejor un error."),
        ("Reads a whole text file: `Ok(text)`, or `Err(message)` if it cannot be read.", "Lee un archivo de texto entero: `Ok(texto)`, o `Err(mensaje)` si no se puede leer."),
        ("Writes a text in a file (replacing its content): `Ok(())` or `Err(message)`.", "Escribe un texto en un archivo (reemplazando su contenido): `Ok(())` o `Err(mensaje)`."),
        ("Adds a text at the end of a file, creating the file if needed: `Ok(())` or `Err(message)`.", "Añade un texto al final de un archivo, creando el archivo si hace falta: `Ok(())` o `Err(mensaje)`."),
        ("Does this file (or folder) exist? Always `false` in the browser.", "¿Existe este archivo (o carpeta)? Siempre `false` en el navegador."),
        ("What is known about a file or a folder: `Ok({is_folder size})`, with its size in bytes (0 for a folder), or `Err(message)` if it does not exist or cannot be read.", "Lo que se sabe de un archivo o de una carpeta: `Ok({is_folder size})`, con su tamaño en bytes (0 para una carpeta), o `Err(mensaje)` si no existe o no se puede leer."),
        ("The names of the files and folders inside a folder, in alphabetical order: `Ok(list of texts)`, or `Err(message)`. `list_folder(\".\")` lists the current folder.", "Los nombres de los archivos y carpetas que hay dentro de una carpeta, en orden alfabético: `Ok(lista de textos)`, o `Err(mensaje)`. `list_folder(\".\")` lista la carpeta actual."),
        ("Creates a folder, and the folders around it that are missing: `Ok(())`, also when it already exists, or `Err(message)`.", "Crea una carpeta, y las carpetas que falten a su alrededor: `Ok(())`, también cuando ya existe, o `Err(mensaje)`."),
        ("Deletes one file (never a folder: that is an error): `Ok(())` or `Err(message)`. A deleted file cannot be brought back.", "Borra un archivo (nunca una carpeta: eso es un error): `Ok(())` o `Err(mensaje)`. Un archivo borrado no se puede recuperar."),
        ("Joins the parts of a path with `/`, which works on Linux, macOS and Windows (with `\\` if the parts already use only `\\`). Only the first part can start at a root (`/`, `C:`): a part like \"/etc\" after another one is an error.", "Junta las partes de una ruta con `/`, que funciona en Linux, macOS y Windows (con `\\` si las partes ya usan solo `\\`). Solo la primera parte puede empezar en una raíz (`/`, `C:`): una parte como \"/etc\" después de otra es un error."),
        ("The parts of a path, split at each `/` or `\\`; the first part of an absolute path is its root (`/`, `C:\\`...). `join_path` puts them back together.", "Las partes de una ruta, cortada en cada `/` o `\\`; la primera parte de una ruta absoluta es su raíz (`/`, `C:\\`...). `join_path` las vuelve a juntar."),
        ("The date and time now, where the program runs: a record {year month day hour minute second offset}, where `offset` is the number of minutes the local time is ahead of UTC (0 when the system does not tell).", "La fecha y la hora de ahora, donde se ejecuta el programa: un registro {year month day hour minute second offset}, donde `offset` es el número de minutos que la hora local va por delante de UTC (0 cuando el sistema no lo dice)."),
        ("The date of today, where the program runs: a record {year month day}.", "La fecha de hoy, donde se ejecuta el programa: un registro {year month day}."),
        ("Is the value a valid date: a record {year month day} (with `hour`, `minute`, `second`, `offset` if needed) for a day that exists?", "¿Es el valor una fecha válida: un registro {year month day} (con `hour`, `minute`, `second`, `offset` si hace falta) para un día que existe?"),
        ("The date n days later (or earlier, when n is negative), at the same time of day.", "La fecha n días después (o antes, cuando n es negativo), a la misma hora del día."),
        ("The date and time n seconds later (or earlier, when n is negative). Add `60 * minutes` or `3600 * hours` the same way.", "La fecha y la hora n segundos después (o antes, cuando n es negativo). Suma `60 * minutos` o `3600 * horas` de la misma forma."),
        ("The number of whole days from date a to date b: negative when b is before a.", "El número de días completos de la fecha a a la fecha b: negativo cuando b es anterior a a."),
        ("The number of seconds from date a to date b, taking their offsets into account: negative when b is before a.", "El número de segundos de la fecha a a la fecha b, teniendo en cuenta sus desfases: negativo cuando b es anterior a a."),
        ("The day of the week of a date, from 1 (Monday) to 7 (Sunday), as in ISO 8601.", "El día de la semana de una fecha, de 1 (lunes) a 7 (domingo), como en ISO 8601."),
        ("The number of days of a month (from 1 to 12) of a year: 28 to 31.", "El número de días de un mes (de 1 a 12) de un año: de 28 a 31."),
        ("Does the year have a 29 February? Every 4 years, except every 100 years, except every 400 years.", "¿Tiene el año un 29 de febrero? Cada 4 años, salvo cada 100 años, salvo cada 400 años."),
        (
            "Checks that a property holds for many values made by a generator (100, or `cases`): the function is called with each value and must give `true` (or `()`, `Some(...)`, `Ok(...)`). When a value makes it false or stops it with an error, that value is simplified as much as possible (shrinking) and shown, with the seed that made it: the same values come back on every run. The property may also come last: `check_all(ints() fn(x) = x + 0 == x)`.",
            "Comprueba que una propiedad se cumple para muchos valores creados por un generador (100, o `cases`): la función se llama con cada valor y debe dar `true` (o `()`, `Some(...)`, `Ok(...)`). Cuando un valor la hace falsa o la detiene con un error, ese valor se simplifica todo lo posible (shrinking) y se muestra, con la semilla que lo produjo: los mismos valores vuelven en cada ejecución. La propiedad también puede ir al final: `check_all(ints() fn(x) = x + 0 == x)`.",
        ),
        ("A list of `n` values (10 if not given) made by a generator, to see what `check_all` will try.", "Una lista de `n` valores (10 si no se da) creados por un generador, para ver lo que probará `check_all`."),
        ("A generator of whole numbers from `min` to `max` (from -1000 to 1000 if not given), often near 0 and at the edges. A failing number is simplified towards 0.", "Un generador de números enteros de `min` a `max` (de -1000 a 1000 si no se dan), a menudo cerca de 0 y en los extremos. Un número que falla se simplifica hacia 0."),
        ("A generator of decimal numbers from `min` to `max` (from -1000.0 to 1000.0 if not given).", "Un generador de números decimales de `min` a `max` (de -1000.0 a 1000.0 si no se dan)."),
        ("A generator of texts of at most `max_length` characters (20 if not given): letters mostly, with digits, spaces, punctuation and accents. A failing text is made shorter and simpler.", "Un generador de textos de `max_length` caracteres como máximo (20 si no se da): sobre todo letras, con cifras, espacios, signos de puntuación y tildes. Un texto que falla se vuelve más corto y más simple."),
        ("A generator of `true` and `false`.", "Un generador de `true` y `false`."),
        ("A generator of lists of at most `max_length` elements (10 if not given), each made by `generator`. A failing list is made shorter, then its elements simpler.", "Un generador de listas de `max_length` elementos como máximo (10 si no se da), cada uno creado por `generator`. Una lista que falla se vuelve más corta, y luego sus elementos más simples."),
        ("A generator that picks one of the values of a list. A failing value is replaced by one written before it.", "Un generador que elige uno de los valores de una lista. Un valor que falla se reemplaza por uno escrito antes que él."),
        ("A generator of records, with a generator for each field: `records_of({name: texts() age: ints(0 120)})`. Handy to give several values to `check_all`.", "Un generador de registros, con un generador para cada campo: `records_of({nombre: texts() edad: ints(0 120)})`. Útil para dar varios valores a `check_all`."),
        ("January", "enero"),
        ("February", "febrero"),
        ("March", "marzo"),
        ("April", "abril"),
        ("May", "mayo"),
        ("June", "junio"),
        ("July", "julio"),
        ("August", "agosto"),
        ("September", "septiembre"),
        ("October", "octubre"),
        ("November", "noviembre"),
        ("December", "diciembre"),
        // docs/exercises: the exercises of `rythme exercise` (see src/exercise.rs)
        ("# --- Tests (do not change them) ---", "# --- Pruebas (no las cambies) ---"),
        ("to do", "por hacer"),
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
            r#"# Ejercicio 01 · Primeros valores  ★☆☆
#
# Un nombre recibe un valor con `=`, y lo conserva hasta que
# se le da otro.
#
# Enunciado
#   `segundos_por_minuto` ya está dado. Reemplaza cada `0` (y el texto
#   vacío) de abajo por una expresión que use los nombres definidos antes:
#   - `segundos_por_hora`: el número de segundos de una hora;
#   - `segundos_por_dia`: el número de segundos de un día;
#   - `segundos_por_semana`: el número de segundos de una semana;
#   - `resumen`: el texto "Una semana tiene 604800 segundos.", donde el
#     número viene de `segundos_por_semana` (no lo escribas tú).
#
# Pistas
#   1. Una hora tiene 60 minutos: `60 * segundos_por_minuto`.
#   2. Un día tiene 24 horas, una semana tiene 7 días.
#   3. Dentro de un texto, `{nombre}` se reemplaza por el valor de `nombre`:
#      "Tengo {cantidad} manzanas".
#
# Comprueba tu trabajo:  rythme exercise check 01-valores.ry
#                    o:  rythme test 01-valores.ry

segundos_por_minuto = 60
segundos_por_hora = 0
segundos_por_dia = 0
segundos_por_semana = 0
resumen = ""

# --- Pruebas (no las cambies) ---

test "segundos de una hora" = assert_eq(segundos_por_hora 3600)

test "segundos de un día" = assert_eq(segundos_por_dia 86400)

test "segundos de una semana" = assert_eq(segundos_por_semana 604800)

test "el resumen" = assert_eq(resumen "Una semana tiene 604800 segundos.")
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
            r#"# Ejercicio 02 · Textos  ★☆☆
#
# Una función recibe valores y devuelve un valor nuevo:
#   fn doble(x) = x * 2
#
# Enunciado
#   Escribe las cuatro funciones de abajo para que pasen sus pruebas:
#   - `saludar(nombre)` da "¡Hola, Ada!" para "Ada";
#   - `gritar(texto)` da el texto en mayúsculas seguido de "!";
#   - `iniciales(nombre apellido)` da "A.L." para "Ada" y "Lovelace";
#   - `presentar(nombre edad)` da "Ada tiene 36 años.".
#
# Pistas
#   1. "¡Hola, {nombre}!" inserta el valor de `nombre` en el texto.
#   2. `upper("hola")` es "HOLA", y `+` une dos textos: "HOLA" + "!".
#   3. `palabra[0]` es el primer carácter de `palabra`; también puede ir
#      entre llaves: "{palabra[0]}.".
#
# Comprueba tu trabajo:  rythme exercise check 02-textos.ry
#                    o:  rythme test 02-textos.ry

## Un saludo para `nombre`.
fn saludar(nombre) = fail("por hacer")

## El texto en mayúsculas, seguido de "!".
fn gritar(texto) = fail("por hacer")

## Las iniciales de una persona, cada una seguida de un punto.
fn iniciales(nombre apellido) = fail("por hacer")

## Una frase que presenta a una persona.
fn presentar(nombre edad) = fail("por hacer")

# --- Pruebas (no las cambies) ---

test "saludar" = assert_eq(saludar("Ada") "¡Hola, Ada!")

test "saludar a otra persona" = assert_eq(saludar("Alan") "¡Hola, Alan!")

test "gritar"
  assert_eq(gritar("hola") "HOLA!")
  assert_eq(gritar("Alto") "ALTO!")
end

test "iniciales"
  assert_eq(iniciales("Ada" "Lovelace") "A.L.")
  assert_eq(iniciales("grace" "hopper") "g.h.")
end

test "presentar" = assert_eq(presentar("Ada" 36) "Ada tiene 36 años.")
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
            r#"# Ejercicio 03 · Aritmética  ★☆☆
#
# Los números son enteros (Int: 3) o decimales (Float: 3.5). `/` siempre da
# un Float (`7 / 2` es 3.5); `//` divide y redondea hacia abajo (`7 // 2`
# es 3) y `%` da el resto (`7 % 2` es 1).
#
# Enunciado
#   - `cuadrado(x)`: x por x;
#   - `media(a b)`: la media de dos números;
#   - `fahrenheit(celsius)`: la temperatura en grados Fahrenheit
#     (multiplica por 9, divide entre 5, suma 32);
#   - `hipotenusa(a b)`: el lado largo de un triángulo rectángulo cuyos
#     otros dos lados son a y b (la raíz cuadrada de a² + b²);
#   - `minutos_y_segundos(total)`: para un número de segundos, un texto
#     como "2 min 5 s" (para 125).
#
# Pistas
#   1. `sqrt(16)` es 4.0.
#   2. `125 // 60` es 2 y `125 % 60` es 5.
#   3. `3 == 3.0` es verdadero: un Int y un Float con el mismo valor son
#      iguales.
#
# Comprueba tu trabajo:  rythme exercise check 03-aritmetica.ry
#                    o:  rythme test 03-aritmetica.ry

fn cuadrado(x) = fail("por hacer")

fn media(a b) = fail("por hacer")

fn fahrenheit(celsius) = fail("por hacer")

fn hipotenusa(a b) = fail("por hacer")

fn minutos_y_segundos(total) = fail("por hacer")

# --- Pruebas (no las cambies) ---

test "cuadrado"
  assert_eq(cuadrado(3) 9)
  assert_eq(cuadrado(-4) 16)
  assert_eq(cuadrado(1.5) 2.25)
end

test "media"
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

test "minutos y segundos"
  assert_eq(minutos_y_segundos(125) "2 min 5 s")
  assert_eq(minutos_y_segundos(59) "0 min 59 s")
  assert_eq(minutos_y_segundos(600) "10 min 0 s")
end
"#,
        ),
        ("04-choosing", "04-elegir"),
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
            r#"# Ejercicio 04 · Elegir con `if`  ★☆☆
#
# `if condición then valor else otro_valor` es una expresión: da un valor,
# así que `else` siempre hace falta. `else if` encadena varias condiciones.
#
# Enunciado
#   Sin usar las funciones predefinidas `abs`, `min` y `max`:
#   - `absoluto(n)`: n sin su signo (`absoluto(-5)` es 5);
#   - `mayor(a b)`: el mayor de dos números;
#   - `calificacion(puntos)`: para una puntuación de 0 a 100, "A" desde 90,
#     "B" desde 80, "C" desde 70, "D" desde 60, y "F" por debajo de 60;
#   - `precio_entrada(edad)`: 0 por debajo de 4 años, 5 por debajo de 12,
#     12 desde 65, y 10 en los demás casos.
#
# Pistas
#   1. `if n < 0 then -n else n`
#   2. Prueba primero la calificación más alta:
#      `if puntos >= 90 then "A" else if ...`.
#   3. Un `if` largo puede seguir en las líneas siguientes, cada una
#      empezando con `else if`.
#
# Comprueba tu trabajo:  rythme exercise check 04-elegir.ry
#                    o:  rythme test 04-elegir.ry

fn absoluto(n) = fail("por hacer")

fn mayor(a b) = fail("por hacer")

fn calificacion(puntos) = fail("por hacer")

fn precio_entrada(edad) = fail("por hacer")

# --- Pruebas (no las cambies) ---

test "absoluto"
  assert_eq(absoluto(-5) 5)
  assert_eq(absoluto(7) 7)
  assert_eq(absoluto(0) 0)
end

test "mayor"
  assert_eq(mayor(3 8) 8)
  assert_eq(mayor(8 3) 8)
  assert_eq(mayor(-1 -2) -1)
end

test "calificación"
  assert_eq(calificacion(95) "A")
  assert_eq(calificacion(90) "A")
  assert_eq(calificacion(85) "B")
  assert_eq(calificacion(70) "C")
  assert_eq(calificacion(61) "D")
  assert_eq(calificacion(12) "F")
end

test "precio de la entrada"
  assert_eq(precio_entrada(2) 0)
  assert_eq(precio_entrada(4) 5)
  assert_eq(precio_entrada(11) 5)
  assert_eq(precio_entrada(30) 10)
  assert_eq(precio_entrada(65) 12)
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
            r#"# Ejercicio 05 · Verdadero o falso  ★☆☆
#
# Las comparaciones (`==`, `!=`, `<`, `<=`, `>`, `>=`) dan un Bool: `true`
# o `false`. `and`, `or` y `not` combinan Bools.
#
# Enunciado
#   Cada función da un Bool, y ninguna necesita `if`:
#   - `es_multiplo(n d)`: ¿es n un múltiplo de d?
#   - `esta_entre(x bajo alto)`: ¿está x entre bajo y alto (ambos
#     incluidos)?
#   - `es_bisiesto(anio)`: un año es bisiesto cuando es múltiplo de 4,
#     salvo los múltiplos de 100 que no son múltiplos de 400 (2000 es
#     bisiesto, 1900 no); la biblioteca también lo tiene, como
#     `is_leap_year`, pero aquí escribes la regla tú mismo;
#   - `o_exclusivo(a b)`: ¿es verdadero exactamente uno de a y b?
#
# Pistas
#   1. n es múltiplo de d cuando el resto `n % d` es 0.
#   2. `x >= bajo and x <= alto`
#   3. Escribe la regla de los años bisiestos con la primera función:
#      `es_multiplo(anio 4) and (...)`.
#   4. Dos Bools también se pueden comparar con `!=`.
#
# Comprueba tu trabajo:  rythme exercise check 05-logica.ry
#                    o:  rythme test 05-logica.ry

fn es_multiplo(n d) = fail("por hacer")

fn esta_entre(x bajo alto) = fail("por hacer")

fn es_bisiesto(anio) = fail("por hacer")

fn o_exclusivo(a b) = fail("por hacer")

# --- Pruebas (no las cambies) ---

test "múltiplos"
  assert(es_multiplo(12 3) "12 es múltiplo de 3")
  assert(not es_multiplo(12 5) "12 no es múltiplo de 5")
  assert(es_multiplo(0 7) "0 es múltiplo de todos los números")
end

test "entre"
  assert(esta_entre(5 1 10) "5 está entre 1 y 10")
  assert(esta_entre(1 1 10) "los límites están incluidos")
  assert(esta_entre(10 1 10) "los límites están incluidos")
  assert(not esta_entre(11 1 10) "11 es demasiado grande")
  assert(not esta_entre(0 1 10) "0 es demasiado pequeño")
end

test "años bisiestos"
  assert_eq(es_bisiesto(2024) true)
  assert_eq(es_bisiesto(2023) false)
  assert_eq(es_bisiesto(1900) false)
  assert_eq(es_bisiesto(2000) true)
end

test "o exclusivo"
  assert_eq(o_exclusivo(true false) true)
  assert_eq(o_exclusivo(false true) true)
  assert_eq(o_exclusivo(true true) false)
  assert_eq(o_exclusivo(false false) false)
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
            r#"# Ejercicio 06 · Una definición por caso  ★☆☆
#
# Una función puede escribirse en varias definiciones, que se prueban en
# orden. Un parámetro puede ser un valor (`fn f(0) = ...`), y una guarda
# (`if ...` antes del `=`) añade una condición:
#   fn describir(0) = "cero"
#   fn describir(n) if n < 0 = "negativo"
#   fn describir(_) = "positivo"
#
# Enunciado
#   - `plural(n palabra)`: "1 gato" para 1, pero "0 gatos", "2 gatos"...
#   - `fizzbuzz(n)`: "FizzBuzz" si n es múltiplo de 3 y de 5, "Fizz" para
#     los demás múltiplos de 3, "Buzz" para los demás múltiplos de 5, y el
#     número como texto en los demás casos;
#   - `tipo_de_dia(dia)`: "fin de semana" para "sábado" y "domingo",
#     "entre semana" para cualquier otro texto.
#
# Pistas
#   1. Empieza por el caso particular: `fn plural(1 palabra) = ...`, y
#      luego el caso general en la línea siguiente.
#   2. El orden importa: prueba "FizzBuzz" antes que "Fizz" y "Buzz".
#   3. `text(15)` es "15".
#   4. `_` acepta cualquier cosa, y suele ser el último caso.
#
# Comprueba tu trabajo:  rythme exercise check 06-casos.ry
#                    o:  rythme test 06-casos.ry

fn plural(n palabra) = fail("por hacer")

fn fizzbuzz(n) = fail("por hacer")

fn tipo_de_dia(dia) = fail("por hacer")

# --- Pruebas (no las cambies) ---

test "plural"
  assert_eq(plural(1 "gato") "1 gato")
  assert_eq(plural(2 "gato") "2 gatos")
  assert_eq(plural(0 "perro") "0 perros")
end

test "fizzbuzz"
  assert_eq(fizzbuzz(1) "1")
  assert_eq(fizzbuzz(3) "Fizz")
  assert_eq(fizzbuzz(10) "Buzz")
  assert_eq(fizzbuzz(30) "FizzBuzz")
  assert_eq(fizzbuzz(31) "31")
end

test "los quince primeros" = assert_eq(1..15 |> map(fizzbuzz) |> join(" ") "1 2 Fizz 4 Buzz Fizz 7 8 Fizz Buzz 11 Fizz 13 14 FizzBuzz")

test "tipo de día"
  assert_eq(tipo_de_dia("sábado") "fin de semana")
  assert_eq(tipo_de_dia("domingo") "fin de semana")
  assert_eq(tipo_de_dia("lunes") "entre semana")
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
            r#"# Ejercicio 07 · Recursión  ★★☆
#
# Para repetir sin bucle, una función se llama a sí misma. Toda función
# recursiva necesita un caso base, que se detiene, y un caso recursivo, que
# acerca el problema al caso base:
#   fn cuenta_atras(0) = "¡despegue!"
#   fn cuenta_atras(n) = "{n} " + cuenta_atras(n - 1)
#
# Enunciado
#   - `factorial(n)`: 1 × 2 × ... × n, y `factorial(0)` es 1;
#   - `suma_hasta(n)`: 1 + 2 + ... + n, y `suma_hasta(0)` es 0;
#   - `potencia(x n)`: x elevado a n, para n ≥ 0, sin `**` ni `pow`.
#
# Pistas
#   1. `factorial(5)` es `5 * factorial(4)`.
#   2. ¿Cuánto es `potencia(x 0)`? ¿Y `potencia(x n)` comparado con
#      `potencia(x n - 1)`?
#   3. Una función que nunca llega a su caso base se detiene con el error
#      E014: comprueba que n se hace más pequeño en cada llamada.
#
# Comprueba tu trabajo:  rythme exercise check 07-recursion.ry
#                    o:  rythme test 07-recursion.ry

fn factorial(n) = fail("por hacer")

fn suma_hasta(n) = fail("por hacer")

fn potencia(x n) = fail("por hacer")

# --- Pruebas (no las cambies) ---

test "factorial"
  assert_eq(factorial(0) 1)
  assert_eq(factorial(1) 1)
  assert_eq(factorial(5) 120)
  assert_eq(factorial(10) 3628800)
end

test "suma hasta"
  assert_eq(suma_hasta(0) 0)
  assert_eq(suma_hasta(1) 1)
  assert_eq(suma_hasta(10) 55)
  assert_eq(suma_hasta(100) 5050)
end

test "potencia"
  assert_eq(potencia(2 0) 1)
  assert_eq(potencia(2 10) 1024)
  assert_eq(potencia(3 4) 81)
  assert_eq(potencia(1.5 2) 2.25)
end
"#,
        ),
        ("08-digits", "08-cifras"),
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
            r#"# Ejercicio 08 · Las cifras de un número  ★★☆
#
# `n % 10` es la última cifra de n, y `n // 10` es n sin su última cifra:
# para 472, son 2 y 47.
#
# Enunciado
#   Para números enteros n ≥ 0, y con recursión (sin convertir el número
#   en texto):
#   - `cantidad_de_cifras(n)`: cuántas cifras tiene n (0 tiene una cifra);
#   - `suma_de_cifras(n)`: la suma de las cifras de n;
#   - `invertir_numero(n)`: las cifras en el orden contrario (1230 da 321).
#
# Pistas
#   1. Un número menor que 10 tiene una sola cifra: ese es el caso base.
#   2. `suma_de_cifras(472)` es `2 + suma_de_cifras(47)`.
#   3. Para `invertir_numero`, escribe una función auxiliar con un
#      parámetro más, el número construido hasta ahora:
#      `invertir_desde(n construido)`, con
#      `invertir_desde(0 construido) = construido`. Cada paso lleva la
#      última cifra de n al final de `construido`:
#      `construido * 10 + n % 10`.
#   4. O sin función auxiliar: con `fn invertir_numero(n construido = 0)`,
#      `construido` es 0 para las llamadas que no lo dan.
#
# Comprueba tu trabajo:  rythme exercise check 08-cifras.ry
#                    o:  rythme test 08-cifras.ry

fn cantidad_de_cifras(n) = fail("por hacer")

fn suma_de_cifras(n) = fail("por hacer")

fn invertir_numero(n) = fail("por hacer")

# --- Pruebas (no las cambies) ---

test "cantidad de cifras"
  assert_eq(cantidad_de_cifras(0) 1)
  assert_eq(cantidad_de_cifras(7) 1)
  assert_eq(cantidad_de_cifras(472) 3)
  assert_eq(cantidad_de_cifras(1000000) 7)
end

test "suma de cifras"
  assert_eq(suma_de_cifras(0) 0)
  assert_eq(suma_de_cifras(472) 13)
  assert_eq(suma_de_cifras(99999) 45)
end

test "invertir un número"
  assert_eq(invertir_numero(472) 274)
  assert_eq(invertir_numero(1230) 321)
  assert_eq(invertir_numero(5) 5)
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
            r#"# Ejercicio 09 · Acumuladores y llamadas de cola  ★★☆
#
# En `n + suma_hasta(n - 1)`, la suma espera a que termine la llamada: un
# millón de llamadas anidadas se detiene con el error E014 ("demasiadas
# llamadas anidadas"). Cuando la llamada recursiva es lo último que hace la
# función (una llamada de cola), nada espera, y no hay límite. Un
# parámetro extra, el acumulador, lleva el resultado construido hasta
# ahora:
#   fn suma_desde(0 total) = total
#   fn suma_desde(n total) = suma_desde(n - 1 total + n)
#
# Enunciado
#   - `suma_grande(n)`: 1 + 2 + ... + n, que debe funcionar para
#     n = 1000000;
#   - `pasos_collatz(n)`: para n ≥ 1, el número de pasos para llegar a 1,
#     donde un paso divide un número par entre 2 y convierte un número
#     impar en 3 × n + 1 (6 → 3 → 10 → 5 → 16 → 8 → 4 → 2 → 1 lleva 8
#     pasos);
#   - `fib(n)`: el n-ésimo número de Fibonacci (0, 1, 1, 2, 3, 5, 8...: cada
#     uno es la suma de los dos anteriores), rápido incluso para n = 90.
#
# Pistas
#   1. `suma_grande(n)` puede simplemente llamar a una función auxiliar:
#      `suma_desde(n 0)`.
#   2. `collatz_desde(n pasos)`: cuando n es 1, la respuesta es `pasos`.
#   3. `fib(n) = fib(n - 1) + fib(n - 2)` es correcto pero muy lento,
#      porque calcula los mismos números una y otra vez. Lleva en cambio
#      los dos últimos números: `fib_desde(n a b)`, donde a y b son dos
#      números de Fibonacci vecinos, empezando por `fib_desde(n 0 1)`.
#
# Comprueba tu trabajo:  rythme exercise check 09-acumuladores.ry
#                    o:  rythme test 09-acumuladores.ry

fn suma_grande(n) = fail("por hacer")

fn pasos_collatz(n) = fail("por hacer")

fn fib(n) = fail("por hacer")

# --- Pruebas (no las cambies) ---

test "suma grande"
  assert_eq(suma_grande(10) 55)
  assert_eq(suma_grande(1000000) 500000500000)
end

test "pasos de collatz"
  assert_eq(pasos_collatz(1) 0)
  assert_eq(pasos_collatz(6) 8)
  assert_eq(pasos_collatz(27) 111)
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
            r#"# Ejercicio 10 · Divisores y números primos  ★★☆
#
# La recursión también puede probar cada candidato, uno tras otro, hasta
# encontrar una respuesta.
#
# Enunciado
#   - `mi_mcd(a b)`: el máximo común divisor de dos números enteros ≥ 0,
#     con el método de Euclides: el mcd de a y 0 es a, y el mcd de a y b
#     es el mcd de b y `a % b` (sin la función predefinida `gcd`);
#   - `es_primo(n)`: ¿es n un número primo (un número ≥ 2 cuyos únicos
#     divisores son 1 y él mismo)?
#   - `siguiente_primo(n)`: el menor número primo estrictamente mayor que
#     n.
#
# Pistas
#   1. El método de Euclides ya está escrito como dos casos: tradúcelo.
#   2. Para `es_primo`, escribe una función auxiliar
#      `sin_divisor_desde(n d)` que prueba d, luego d + 1... Puede parar
#      en cuanto `d * d > n`.
#   3. `siguiente_primo(n)` prueba n + 1: si es primo, esa es la
#      respuesta; si no, la respuesta es `siguiente_primo(n + 1)`.
#   4. También sirve un bucle: en `while true do ... end`, suma 1 a n, y sal
#      con `break` en cuanto n sea primo.
#
# Comprueba tu trabajo:  rythme exercise check 10-divisores.ry
#                    o:  rythme test 10-divisores.ry

fn mi_mcd(a b) = fail("por hacer")

fn es_primo(n) = fail("por hacer")

fn siguiente_primo(n) = fail("por hacer")

# --- Pruebas (no las cambies) ---

test "mcd"
  assert_eq(mi_mcd(12 18) 6)
  assert_eq(mi_mcd(17 5) 1)
  assert_eq(mi_mcd(7 0) 7)
  assert_eq(mi_mcd(0 9) 9)
end

test "números primos"
  assert_eq(1..30 |> filter(es_primo) [2 3 5 7 11 13 17 19 23 29])
  assert_eq(es_primo(0) false)
  assert_eq(es_primo(7919) true)
  assert_eq(es_primo(7917) false)
end

test "siguiente primo"
  assert_eq(siguiente_primo(1) 2)
  assert_eq(siguiente_primo(13) 17)
  assert_eq(siguiente_primo(100) 101)
end
"#,
        ),
        ("11-list-patterns", "11-patrones-de-listas"),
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
            r#"# Ejercicio 11 · Desarmar listas  ★★☆
#
# Una lista es o bien vacía, `[]`, o bien un primer elemento seguido del
# resto de la lista, `[primero ..resto]`. Una función sobre listas suele
# tener una definición para cada uno de estos dos casos:
#   fn contar_elementos([]) = 0
#   fn contar_elementos([_ ..resto]) = 1 + contar_elementos(resto)
#
# Enunciado
#   Con recursión, y sin las funciones predefinidas `len`, `sum`, `max` y
#   `contains`:
#   - `total(lista)`: la suma de los números de la lista;
#   - `el_mayor(lista)`: el mayor elemento de una lista no vacía;
#   - `contiene_valor(lista x)`: ¿es x un elemento de la lista?
#   - `el_ultimo(lista)`: el último elemento de una lista no vacía.
#
# Pistas
#   1. El total de una lista vacía es 0.
#   2. Una lista de un elemento, `[x]`, es un buen caso base para
#      `el_mayor` y `el_ultimo`.
#   3. El mayor de `[x ..resto]` es el más grande entre x y el mayor de
#      resto.
#   4. `contiene_valor`: una lista vacía no contiene nada; si no, o el
#      primer elemento es x, o x está en el resto (`or`).
#   5. `rythme check` avisa (W002) de un caso olvidado, aquí la lista
#      vacía. No tiene mayor elemento: dilo con
#      `fn el_mayor([]) = fail("la lista está vacía")`.
#
# Comprueba tu trabajo:  rythme exercise check 11-patrones-de-listas.ry
#                    o:  rythme test 11-patrones-de-listas.ry

fn total(lista) = fail("por hacer")

fn el_mayor(lista) = fail("por hacer")

fn contiene_valor(lista x) = fail("por hacer")

fn el_ultimo(lista) = fail("por hacer")

# --- Pruebas (no las cambies) ---

test "total"
  assert_eq(total([]) 0)
  assert_eq(total([4]) 4)
  assert_eq(total([1 2 3 4]) 10)
end

test "el mayor"
  assert_eq(el_mayor([7]) 7)
  assert_eq(el_mayor([3 9 2]) 9)
  assert_eq(el_mayor([-3 -1 -2]) -1)
end

test "contiene el valor"
  assert_eq(contiene_valor([1 2 3] 2) true)
  assert_eq(contiene_valor([1 2 3] 5) false)
  assert_eq(contiene_valor([] 1) false)
  assert_eq(contiene_valor(["a" "b"] "b") true)
end

test "el último"
  assert_eq(el_ultimo([1 2 3]) 3)
  assert_eq(el_ultimo(["único"]) "único")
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
            r#"# Ejercicio 12 · Construir listas  ★★☆
#
# `[x ..resto]` también construye una lista: x seguido de los elementos de
# resto. Las listas nunca cambian: una función devuelve una lista nueva.
#   fn ceros(0) = []
#   fn ceros(n) = [0 ..ceros(n - 1)]
#
# Enunciado
#   Con recursión, y sin `map`, `reverse` ni rangos (`1..n`):
#   - `cuenta_atras(n)`: la lista [n, n - 1, ..., 1, 0];
#   - `repetir_valor(x n)`: una lista con n veces el valor x;
#   - `duplicar_todos(lista)`: cada número de la lista multiplicado por 2;
#   - `al_reves(lista)`: los elementos en el orden contrario.
#
# Pistas
#   1. `cuenta_atras(0)` es `[0]`.
#   2. `duplicar_todos([x ..resto])` empieza con `x * 2`.
#   3. Para `al_reves`, usa un acumulador: `al_reves_sobre(lista hecho)`
#      pasa el primer elemento de lista al principio de hecho, hasta que
#      lista quede vacía.
#      `al_reves_sobre([1 2 3] [])` → `al_reves_sobre([2 3] [1])` →
#      `al_reves_sobre([3] [2 1])`.
#
# Comprueba tu trabajo:  rythme exercise check 12-construir-listas.ry
#                    o:  rythme test 12-construir-listas.ry

fn cuenta_atras(n) = fail("por hacer")

fn repetir_valor(x n) = fail("por hacer")

fn duplicar_todos(lista) = fail("por hacer")

fn al_reves(lista) = fail("por hacer")

# --- Pruebas (no las cambies) ---

test "cuenta atrás"
  assert_eq(cuenta_atras(0) [0])
  assert_eq(cuenta_atras(3) [3 2 1 0])
end

test "repetir un valor"
  assert_eq(repetir_valor("a" 3) ["a" "a" "a"])
  assert_eq(repetir_valor(1 0) [])
end

test "duplicar todos"
  assert_eq(duplicar_todos([1 2 3]) [2 4 6])
  assert_eq(duplicar_todos([]) [])
end

test "al revés"
  assert_eq(al_reves([1 2 3]) [3 2 1])
  assert_eq(al_reves([]) [])
  assert_eq(al_reves(["x"]) ["x"])
end

test "la lista original no cambia"
  numeros = [1 2 3]
  al_reves(numeros)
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
            r#"# Ejercicio 13 · Las funciones de listas  ★★☆
#
# La mayor parte del trabajo con listas no necesita recursión: las
# funciones predefinidas lo hacen. `1..5` es la lista [1 2 3 4 5];
# `map(lista f)` aplica f a cada elemento; `filter(lista f)` conserva los
# elementos para los que f da true; `sum`, `len`, `sort`, `reverse`,
# `take`... `rythme help lists` las muestra.
#
# Enunciado
#   - `cuadrados(n)`: la lista [1, 4, 9, ..., n × n];
#   - `pares(lista)`: los números pares de la lista, en el mismo orden;
#   - `suma_de_multiplos(limite)`: la suma de los números de 1 a
#     limite - 1 que son múltiplos de 3 o de 5;
#   - `promedio(lista)`: la media de los números de una lista no vacía;
#   - `los_tres_menores(lista)`: los tres números más pequeños, del más
#     pequeño al más grande.
#
# Pistas
#   1. `map(1..n cuadrado)` con una función `cuadrado` escrita por ti, o
#      `map(1..n fn(x) = x * x)` (una función anónima, mira el
#      ejercicio 14).
#   2. `is_even` es una función predefinida: `filter(lista is_even)`.
#   3. `1..0` es la lista vacía `[]`.
#   4. `sort` y luego `take`.
#
# Comprueba tu trabajo:  rythme exercise check 13-biblioteca.ry
#                    o:  rythme test 13-biblioteca.ry

fn cuadrados(n) = fail("por hacer")

fn pares(lista) = fail("por hacer")

fn suma_de_multiplos(limite) = fail("por hacer")

fn promedio(lista) = fail("por hacer")

fn los_tres_menores(lista) = fail("por hacer")

# --- Pruebas (no las cambies) ---

test "cuadrados"
  assert_eq(cuadrados(5) [1 4 9 16 25])
  assert_eq(cuadrados(0) [])
end

test "pares" = assert_eq(pares([5 2 8 1 4]) [2 8 4])

test "suma de múltiplos"
  assert_eq(suma_de_multiplos(10) 23)
  assert_eq(suma_de_multiplos(1000) 233168)
end

test "promedio"
  assert_eq(promedio([1 2 3 4]) 2.5)
  assert_eq(promedio([7]) 7)
end

test "los tres menores"
  assert_eq(los_tres_menores([5 1 4 2 3]) [1 2 3])
  assert_eq(los_tres_menores([9 8]) [8 9])
end
"#,
        ),
        ("14-anonymous-functions", "14-funciones-anonimas"),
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
            r#"# Ejercicio 14 · Funciones anónimas  ★★☆
#
# `fn(x) = x * 2` es una función sin nombre, escrita justo donde se
# necesita. Puede usar los nombres que la rodean:
#   fn sumar_a_todos(lista n) = map(lista fn(x) = x + n)
#
# Enunciado
#   - `con_impuesto(precios porcentaje)`: cada precio aumentado en
#     `porcentaje` %;
#   - `palabras_largas(palabras n)`: las palabras que tienen más de n
#     caracteres;
#   - `longitudes(palabras)`: la longitud de cada palabra;
#   - `todos_positivos(lista)`: ¿son todos los números mayores que 0?
#   - `cuantos_por_encima(lista limite)`: cuántos números son mayores que
#     limite.
#
# Pistas
#   1. Un precio p aumentado en un 20 % es `p + p * 20 / 100`.
#   2. `len("casa")` es 4.
#   3. `all(lista f)` es true cuando f da true para todos los elementos, y
#      `count(lista f)` cuenta los elementos para los que f da true.
#
# Comprueba tu trabajo:  rythme exercise check 14-funciones-anonimas.ry
#                    o:  rythme test 14-funciones-anonimas.ry

fn con_impuesto(precios porcentaje) = fail("por hacer")

fn palabras_largas(palabras n) = fail("por hacer")

fn longitudes(palabras) = fail("por hacer")

fn todos_positivos(lista) = fail("por hacer")

fn cuantos_por_encima(lista limite) = fail("por hacer")

# --- Pruebas (no las cambies) ---

test "con impuesto"
  assert_eq(con_impuesto([100 50] 20) [120 60])
  assert_eq(con_impuesto([10] 0) [10])
end

test "palabras largas" = assert_eq(palabras_largas(["el" "árbol" "es" "verde"] 3) ["árbol" "verde"])

test "longitudes" = assert_eq(longitudes(["a" "casa" "es"]) [1 4 2])

test "todos positivos"
  assert_eq(todos_positivos([1 5 3]) true)
  assert_eq(todos_positivos([1 -5 3]) false)
  assert_eq(todos_positivos([]) true)
end

test "cuántos por encima" = assert_eq(cuantos_por_encima([3 10 7 12] 5) 3)
"#,
        ),
        ("15-functions-as-values", "15-funciones-como-valores"),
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
            r#"# Ejercicio 15 · Las funciones son valores  ★★☆
#
# Una función se puede dar a otra función, y una función puede devolver una
# función nueva:
#   fn dos_veces(f) = fn(x) = f(f(x))
#   sumar_dos = dos_veces(fn(x) = x + 1)      # sumar_dos(5) es 7
#
# Enunciado
#   - `aplicar_dos_veces(f x)`: f aplicada a x, y luego f aplicada al
#     resultado;
#   - `componer(f g)`: una función nueva que aplica g, y luego f;
#   - `sumador(n)`: una función nueva que suma n a su argumento;
#   - `mi_map(lista f)` y `mi_filter(lista f)`: tus propias versiones de
#     `map` y `filter`, con recursión.
#
# Pistas
#   1. `componer(f g)` da `fn(x) = ...`.
#   2. `mi_map([x ..resto] f)` empieza con `f(x)`.
#   3. `mi_filter([x ..resto] f)`: conserva x solo si `f(x)` es true, y
#      luego sigue con resto.
#
# Comprueba tu trabajo:  rythme exercise check 15-funciones-como-valores.ry
#                    o:  rythme test 15-funciones-como-valores.ry

fn aplicar_dos_veces(f x) = fail("por hacer")

fn componer(f g) = fail("por hacer")

fn sumador(n) = fail("por hacer")

fn mi_map(lista f) = fail("por hacer")

fn mi_filter(lista f) = fail("por hacer")

# --- Pruebas (no las cambies) ---

test "aplicar dos veces"
  assert_eq(aplicar_dos_veces(fn(x) = x * 3 2) 18)
  assert_eq(aplicar_dos_veces(upper "hola") "HOLA")
end

test "componer"
  mas_uno_y_doble = componer(fn(x) = x * 2 fn(x) = x + 1)
  assert_eq(mas_uno_y_doble(4) 10)
  assert_eq(componer(len trim)("  abc  ") 3)
end

test "sumador"
  sumar10 = sumador(10)
  assert_eq(sumar10(5) 15)
  assert_eq(map([1 2 3] sumador(100)) [101 102 103])
end

test "mi map"
  assert_eq(mi_map([1 2 3] fn(x) = x * x) [1 4 9])
  assert_eq(mi_map([] fn(x) = x) [])
end

test "mi filter"
  assert_eq(mi_filter([1 2 3 4 5 6] is_even) [2 4 6])
  assert_eq(mi_filter(["a" "bb" "ccc"] fn(p) = len(p) > 1) ["bb" "ccc"])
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
            r#"# Ejercicio 16 · Plegar una lista en un solo valor  ★★☆
#
# `fold(lista inicio f)` combina todos los elementos en un solo valor:
# empieza con `inicio`, y luego calcula `f(resultado elemento)` para cada
# elemento.
#   fold([1 2 3] 0 fn(total x) = total + x)     # 6
#
# Enunciado
#   Con `fold`, y sin recursión:
#   - `producto_de(lista)`: el producto de los números (1 para una lista
#     vacía);
#   - `palabra_mas_larga(palabras)`: la palabra más larga (la primera si
#     varias tienen la misma longitud; "" para una lista vacía);
#   - `a_numero(cifras)`: el número escrito con esas cifras
#     ([1 2 3] da 123);
#   - `contar_si(lista f)`: cuántos elementos dan true con f (sin `count`
#     ni `filter`).
#
# Pistas
#   1. Elige bien `inicio`: es la respuesta para la lista vacía.
#   2. Para `palabra_mas_larga`, el resultado hasta ahora es la palabra más
#      larga vista hasta ahora: consérvala, o toma la nueva palabra si es
#      estrictamente más larga.
#   3. `a_numero`: con 12 hasta ahora y la cifra 3, el nuevo resultado es
#      12 * 10 + 3.
#
# Comprueba tu trabajo:  rythme exercise check 16-fold.ry
#                    o:  rythme test 16-fold.ry

fn producto_de(lista) = fail("por hacer")

fn palabra_mas_larga(palabras) = fail("por hacer")

fn a_numero(cifras) = fail("por hacer")

fn contar_si(lista f) = fail("por hacer")

# --- Pruebas (no las cambies) ---

test "producto"
  assert_eq(producto_de([2 3 4]) 24)
  assert_eq(producto_de([]) 1)
end

test "palabra más larga"
  assert_eq(palabra_mas_larga(["el" "árbol" "es" "verde"]) "árbol")
  assert_eq(palabra_mas_larga(["uno" "dos"]) "uno")
  assert_eq(palabra_mas_larga([]) "")
end

test "a número"
  assert_eq(a_numero([1 2 3]) 123)
  assert_eq(a_numero([0 7]) 7)
  assert_eq(a_numero([]) 0)
end

test "contar si"
  assert_eq(contar_si([1 2 3 4 5] is_odd) 3)
  assert_eq(contar_si(["a" "bb"] fn(p) = len(p) > 5) 0)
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
            r#"# Ejercicio 17 · Tuberías  ★★☆
#
# `x |> f(a)` significa `f(x a)`: el valor de la izquierda se convierte en
# el primer argumento. Los pasos se leen de izquierda a derecha, en el
# orden en que ocurren:
#   [3 1 2] |> sort |> map(fn(x) = x * 10)        # [10 20 30]
# Una línea que empieza con `|>` continúa la línea anterior.
#
# Enunciado
#   Escribe cada función como una sola tubería:
#   - `suma_de_cuadrados_impares(n)`: la suma de los cuadrados de los
#     números impares de 1 a n;
#   - `los_tres_mejores(puntos)`: las tres mejores puntuaciones, la mejor
#     primero;
#   - `gritar_palabras(frase)`: cada palabra en mayúsculas, separadas por
#     un espacio ("hola  mundo" da "HOLA MUNDO");
#   - `iniciales_de(frase)`: la primera letra de cada palabra, en
#     mayúsculas ("portable network graphics" da "PNG").
#
# Pistas
#   1. `filter`, luego `map`, luego `sum`.
#   2. `sort`, `reverse`, `take(3)`.
#   3. `split(texto)` corta un texto en los espacios (varios espacios
#      cuentan como uno); `join(palabras " ")` vuelve a pegar las
#      palabras.
#   4. `palabra[0]` es el primer carácter de `palabra`.
#
# Comprueba tu trabajo:  rythme exercise check 17-pipelines.ry
#                    o:  rythme test 17-pipelines.ry

fn suma_de_cuadrados_impares(n) = fail("por hacer")

fn los_tres_mejores(puntos) = fail("por hacer")

fn gritar_palabras(frase) = fail("por hacer")

fn iniciales_de(frase) = fail("por hacer")

# --- Pruebas (no las cambies) ---

test "suma de cuadrados impares"
  assert_eq(suma_de_cuadrados_impares(5) 35)
  assert_eq(suma_de_cuadrados_impares(1) 1)
end

test "los tres mejores"
  assert_eq(los_tres_mejores([12 18 9 15 20]) [20 18 15])
  assert_eq(los_tres_mejores([4]) [4])
end

test "gritar palabras" = assert_eq(gritar_palabras("hola  mundo") "HOLA MUNDO")

test "iniciales de"
  assert_eq(iniciales_de("portable network graphics") "PNG")
  assert_eq(iniciales_de("Rythme") "R")
end
"#,
        ),
        ("18-text-processing", "18-procesar-textos"),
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
            r#"# Ejercicio 18 · Trabajar con textos  ★★☆
#
# Un texto se puede convertir en la lista de sus caracteres con `chars`, y
# las funciones de listas hacen el resto. `lower`, `upper`, `replace`,
# `split`, `join`, `contains`... se describen en `rythme help text`.
#
# Enunciado
#   - `es_palindromo(texto)`: ¿se lee igual el texto desde los dos
#     extremos, sin contar mayúsculas ni espacios? ("Anita lava la tina"
#     sí.)
#   - `contar_vocales(texto)`: ¿cuántos caracteres son vocales (a, e, i, o
#     o u, en minúscula o en mayúscula)?
#   - `tipo_titulo(texto)`: cada palabra empieza con mayúscula, y el resto
#     en minúsculas ("el SEÑOR de los anillos" da
#     "El Señor De Los Anillos").
#
# Pistas
#   1. `replace(texto " " "")` quita los espacios, y `reverse` también
#      funciona con textos.
#   2. `contains("aeiou" c)` dice si el carácter c es una vocal.
#   3. `capitalize("señor")` es "Señor".
#
# Comprueba tu trabajo:  rythme exercise check 18-procesar-textos.ry
#                    o:  rythme test 18-procesar-textos.ry

fn es_palindromo(texto) = fail("por hacer")

fn contar_vocales(texto) = fail("por hacer")

fn tipo_titulo(texto) = fail("por hacer")

# --- Pruebas (no las cambies) ---

test "palíndromos"
  assert_eq(es_palindromo("reconocer") true)
  assert_eq(es_palindromo("Anita lava la tina") true)
  assert_eq(es_palindromo("rythme") false)
end

test "vocales"
  assert_eq(contar_vocales("Murcielago") 5)
  assert_eq(contar_vocales("AEIOU") 5)
  assert_eq(contar_vocales("xkcd") 0)
end

test "tipo título" = assert_eq(tipo_titulo("el SEÑOR de los anillos") "El Señor De Los Anillos")
"#,
        ),
        ("19-sorting", "19-ordenar"),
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
            r#"# Ejercicio 19 · Ordenar  ★★★
#
# Dos formas clásicas de ordenar una lista, escritas con recursión (sin la
# función predefinida `sort`).
#
# Enunciado
#   - `insertar(ordenada x)`: x colocado en su lugar en una lista que ya
#     está ordenada;
#   - `ordenar_por_insercion(lista)`: ordena la lista insertando cada
#     elemento, uno tras otro, en una lista ordenada que empieza vacía;
#   - `mezclar(a b)`: una lista ordenada a partir de dos listas ordenadas;
#   - `ordenar_por_mezcla(lista)`: corta la lista en dos mitades, ordena
#     cada mitad, y las mezcla.
#
# Pistas
#   1. `insertar([] x)` es `[x]`. Para `insertar([primero ..resto] x)`:
#      si x <= primero, x va delante; si no, primero sigue primero.
#   2. `ordenar_por_insercion([x ..resto])` es
#      `insertar(ordenar_por_insercion(resto) x)` (o usa `fold` con
#      `insertar`).
#   3. `mezclar` compara los primeros elementos de las dos listas: el más
#      pequeño va primero, seguido de la mezcla de lo que queda.
#   4. `take(lista n)` y `drop(lista n)` dan las dos mitades, con
#      `n = len(lista) // 2`. Una lista de 0 o 1 elemento ya está ordenada.
#
# Comprueba tu trabajo:  rythme exercise check 19-ordenar.ry
#                    o:  rythme test 19-ordenar.ry

fn insertar(ordenada x) = fail("por hacer")

fn ordenar_por_insercion(lista) = fail("por hacer")

fn mezclar(a b) = fail("por hacer")

fn ordenar_por_mezcla(lista) = fail("por hacer")

# --- Pruebas (no las cambies) ---

test "insertar"
  assert_eq(insertar([1 3 5] 4) [1 3 4 5])
  assert_eq(insertar([] 2) [2])
  assert_eq(insertar([1 2] 9) [1 2 9])
end

test "ordenar por inserción"
  assert_eq(ordenar_por_insercion([5 2 9 1 5 6]) [1 2 5 5 6 9])
  assert_eq(ordenar_por_insercion([]) [])
end

test "mezclar"
  assert_eq(mezclar([1 4 6] [2 3 7]) [1 2 3 4 6 7])
  assert_eq(mezclar([] [1]) [1])
  assert_eq(mezclar([1] []) [1])
end

test "ordenar por mezcla"
  assert_eq(ordenar_por_mezcla([5 2 9 1 5 6]) [1 2 5 5 6 9])
  assert_eq(ordenar_por_mezcla(["pera" "manzana" "higo"]) ["higo" "manzana" "pera"])
  assert_eq(ordenar_por_mezcla(reverse(1..100)) 1..100)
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
            r#"# Ejercicio 20 · Registros  ★★☆
#
# Un registro agrupa valores con nombre: `{nombre: "Ada" nacimiento: 1815}`.
# `ada.nombre` lee un campo. `{..ada nacimiento: 1816}` es un registro
# nuevo, una copia de ada con otro `nacimiento`; `ada.nacimiento = 1816` da
# este registro nuevo al nombre `ada`. Un parámetro puede desarmar un
# registro:
# `fn hola({nombre}) = "Hola, {nombre}"`.
#
# Enunciado
#   Una persona es un registro `{nombre nacimiento}`; un punto es un
#   registro `{x y}`.
#   - `edad_en(persona anio)`: la edad de la persona al final del año;
#   - `etiqueta(persona)`: un texto como "Ada (1815)";
#   - `renombrada(persona nombre)`: la misma persona con otro nombre;
#   - `desplazado(punto dx dy)`: el punto desplazado dx en horizontal y
#     dy en vertical;
#   - `distancia(a b)`: la distancia entre dos puntos.
#
# Pistas
#   1. `persona.nacimiento`, o un parámetro `{nacimiento}`.
#   2. `{..persona nombre: nombre}`, que se puede escribir
#      `{..persona nombre}`.
#   3. En `desplazado`, `punto.x += dx` solo cambia el nombre `punto` de la
#      función; su última línea da `punto`.
#   4. La distancia es la raíz cuadrada de (xb - xa)² + (yb - ya)².
#
# Comprueba tu trabajo:  rythme exercise check 20-registros.ry
#                    o:  rythme test 20-registros.ry

fn edad_en(persona anio) = fail("por hacer")

fn etiqueta(persona) = fail("por hacer")

fn renombrada(persona nombre) = fail("por hacer")

fn desplazado(punto dx dy) = fail("por hacer")

fn distancia(a b) = fail("por hacer")

# --- Pruebas (no las cambies) ---

ada = {nombre: "Ada" nacimiento: 1815}

test "edad" = assert_eq(edad_en(ada 1852) 37)

test "etiqueta" = assert_eq(etiqueta(ada) "Ada (1815)")

test "renombrada"
  assert_eq(renombrada(ada "Augusta") {nombre: "Augusta" nacimiento: 1815})
  assert_eq(ada.nombre "Ada")
end

test "desplazado"
  assert_eq(desplazado({x: 1 y: 2} 3 -1) {x: 4 y: 1})
  assert_eq(desplazado({x: 0 y: 0} 0 0) {x: 0 y: 0})
end

test "distancia"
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
            r#"# Ejercicio 21 · Listas de registros  ★★☆
#
# Los datos reales suelen ser una lista de registros: una clase de
# alumnos, una lista de pedidos... `map`, `filter`, `sort_by`, `max_by`,
# `group_by` y `sum` funcionan con ellos como con cualquier lista.
#
# Enunciado
#   Un alumno es un registro `{nombre nota grupo}` (una nota de 0 a
#   100).
#   - `nombres_de_aprobados(alumnos)`: los nombres de los alumnos cuya
#     nota es al menos 50, en el mismo orden;
#   - `nota_media(alumnos)`: la media de las notas;
#   - `mejor(alumnos)`: el nombre del alumno con la mejor nota;
#   - `clasificacion(alumnos)`: los nombres, de la mejor nota a la más
#     baja;
#   - `tamanos_de_grupo(alumnos)`: un registro que da, para cada grupo,
#     cuántos alumnos tiene (`{A: 2 B: 1}`).
#
# Pistas
#   1. `filter` y luego `map(fn(a) = a.nombre)`.
#   2. `max_by(lista clave)` da el elemento cuya clave es la mayor.
#   3. `sort_by(lista fn(a) = -a.nota)` ordena desde la mejor nota.
#   4. `group_by(lista clave)` da un registro de listas, y
#      `map_values(registro f)` aplica f a cada uno de sus valores.
#
# Comprueba tu trabajo:  rythme exercise check 21-listas-de-registros.ry
#                    o:  rythme test 21-listas-de-registros.ry

fn nombres_de_aprobados(alumnos) = fail("por hacer")

fn nota_media(alumnos) = fail("por hacer")

fn mejor(alumnos) = fail("por hacer")

fn clasificacion(alumnos) = fail("por hacer")

fn tamanos_de_grupo(alumnos) = fail("por hacer")

# --- Pruebas (no las cambies) ---

clase = [
  {nombre: "Ada" nota: 92 grupo: "A"}
  {nombre: "Alan" nota: 45 grupo: "B"}
  {nombre: "Grace" nota: 78 grupo: "A"}
  {nombre: "Edsger" nota: 50 grupo: "B"}
  {nombre: "Barbara" nota: 85 grupo: "A"}
]

test "aprobados" = assert_eq(nombres_de_aprobados(clase) ["Ada" "Grace" "Edsger" "Barbara"])

test "media" = assert_eq(nota_media(clase) 70)

test "mejor" = assert_eq(mejor(clase) "Ada")

test "clasificación" = assert_eq(clasificacion(clase) ["Ada" "Barbara" "Grace" "Edsger" "Alan"])

test "tamaños de grupo" = assert_eq(tamanos_de_grupo(clase) {A: 3 B: 2})
"#,
        ),
        ("22-own-types", "22-tipos-propios"),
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
            r#"# Ejercicio 22 · Tus propios tipos  ★★☆
#
# `type` define una nueva clase de valor, con un constructor para cada
# forma posible:
#   type Mascota = Perro(nombre) | Gato(nombre vidas) | Pez
# Una función puede tener una definición por constructor:
#   fn sonido(Perro(_)) = "guau"
#
# Enunciado
#   El tipo `Figura` de abajo tiene tres formas.
#   - `area(figura)`: el área de la figura;
#   - `perimetro(figura)`: la longitud de su borde;
#   - `nombre_de(figura)`: "círculo", "rectángulo" o "cuadrado";
#   - `area_total(figuras)`: la suma de las áreas de una lista de figuras.
#
# Pistas
#   1. `fn area(Circulo(r)) = pi * r * r`, y luego una definición para
#      cada uno de los otros constructores.
#   2. El perímetro de un círculo es 2 × π × r.
#   3. Si olvidas un constructor, `rythme check` te dice cuál (aviso W002).
#
# Comprueba tu trabajo:  rythme exercise check 22-tipos-propios.ry
#                    o:  rythme test 22-tipos-propios.ry

type Figura = Circulo(radio) | Rectangulo(ancho alto) | Cuadrado(lado)

fn area(figura) = fail("por hacer")

fn perimetro(figura) = fail("por hacer")

fn nombre_de(figura) = fail("por hacer")

fn area_total(figuras) = fail("por hacer")

# --- Pruebas (no las cambies) ---

test "área"
  assert_eq(area(Rectangulo(2 3)) 6)
  assert_eq(area(Cuadrado(4)) 16)
  assert_eq(round(area(Circulo(1)) 2) 3.14)
end

test "perímetro"
  assert_eq(perimetro(Rectangulo(2 3)) 10)
  assert_eq(perimetro(Cuadrado(4)) 16)
  assert_eq(round(perimetro(Circulo(1)) 2) 6.28)
end

test "nombre" = assert_eq([Circulo(1) Rectangulo(1 2) Cuadrado(3)] |> map(nombre_de) ["círculo" "rectángulo" "cuadrado"])

test "área total" = assert_eq(area_total([Rectangulo(2 3) Cuadrado(2) Rectangulo(1 1)]) 11)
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
            r#"# Ejercicio 23 · Elegir con `match`  ★★☆
#
# `match` compara un valor con patrones, en orden, y da el resultado del
# primero que encaja:
#   fn describir(n) = match n
#     0 -> "cero"
#     n if n < 0 -> "negativo"
#     _ -> "positivo"
#   end
# Los patrones pueden ser números, textos, constructores, listas (`[]`,
# `[x]`, `[x ..resto]`) o registros (`{nombre}`).
#
# Enunciado
#   - `siguiente_luz(luz)`: la luz que viene después: Verde, luego Ambar,
#     luego Rojo, y luego Verde otra vez;
#   - `puede_pasar(luz)`: true solo para Verde;
#   - `describir(lista)`: "vacía" para [], "uno: 7" para [7],
#     "dos: 1 y 2" para [1 2], y "varios, empezando por 5" para listas más
#     largas;
#   - `saludo(persona)`: para un registro con un campo `titulo`,
#     "Hola, Dra. Hopper"; si no, solo con `nombre`, "Hola, Grace".
#
# Pistas
#   1. Cada una de las tres luces es un caso del `match`.
#   2. `[a b]` encaja con listas de exactamente dos elementos,
#      `[primero ..]` con listas de al menos un elemento: pon primero los
#      patrones más precisos.
#   3. `{titulo apellido}` encaja con los registros que tienen al menos
#      esos campos.
#
# Comprueba tu trabajo:  rythme exercise check 23-match.ry
#                    o:  rythme test 23-match.ry

type Luz = Verde | Ambar | Rojo

fn siguiente_luz(luz) = fail("por hacer")

fn puede_pasar(luz) = fail("por hacer")

fn describir(lista) = fail("por hacer")

fn saludo(persona) = fail("por hacer")

# --- Pruebas (no las cambies) ---

test "siguiente luz"
  assert_eq(siguiente_luz(Verde) Ambar)
  assert_eq(siguiente_luz(Ambar) Rojo)
  assert_eq(siguiente_luz(Rojo) Verde)
end

test "puede pasar"
  assert_eq(puede_pasar(Verde) true)
  assert_eq(puede_pasar(Ambar) false)
  assert_eq(puede_pasar(Rojo) false)
end

test "describir"
  assert_eq(describir([]) "vacía")
  assert_eq(describir([7]) "uno: 7")
  assert_eq(describir([1 2]) "dos: 1 y 2")
  assert_eq(describir([5 6 7]) "varios, empezando por 5")
end

test "saludo"
  assert_eq(saludo({titulo: "Dra." apellido: "Hopper" nombre: "Grace"}) "Hola, Dra. Hopper")
  assert_eq(saludo({nombre: "Grace"}) "Hola, Grace")
end
"#,
        ),
        ("24-trees", "24-arboles"),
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
            r#"# Ejercicio 24 · Árboles  ★★★
#
# Un tipo puede contenerse a sí mismo. Un árbol binario es o bien vacío
# (`Hoja`), o bien un nodo con un valor y dos árboles más pequeños, a su
# izquierda y a su derecha. Las funciones sobre árboles siguen la forma del
# tipo: un caso para `Hoja`, otro para `Nodo`, que se llama a sí mismo en
# los dos lados.
#
# Enunciado
#   - `tamano(arbol)`: cuántos valores contiene el árbol;
#   - `total(arbol)`: la suma de sus valores;
#   - `profundidad(arbol)`: el número de niveles (0 para una Hoja);
#   - `insertar(arbol x)`: un árbol de búsqueda es un árbol donde los
#     valores a la izquierda de un nodo son menores que su valor, y los
#     demás a la derecha; da el árbol de búsqueda con x añadido (un Nodo
#     nuevo en lugar de una Hoja);
#   - `a_lista(arbol)`: los valores, de izquierda a derecha.
#
# Pistas
#   1. `fn tamano(Hoja) = 0` y `fn tamano(Nodo(izquierda _ derecha)) = ...`.
#   2. `max(a b)` da el mayor de dos números.
#   3. `insertar` da un árbol nuevo:
#      `Nodo(insertar(izquierda x) valor derecha)` cuando x va a la
#      izquierda.
#   4. `a_lista` de un nodo es: la lista de la izquierda, luego el valor,
#      luego la lista de la derecha (`+` une listas).
#
# Comprueba tu trabajo:  rythme exercise check 24-arboles.ry
#                    o:  rythme test 24-arboles.ry

type Arbol = Hoja | Nodo(izquierda valor derecha)

fn tamano(arbol) = fail("por hacer")

fn total(arbol) = fail("por hacer")

fn profundidad(arbol) = fail("por hacer")

fn insertar(arbol x) = fail("por hacer")

fn a_lista(arbol) = fail("por hacer")

# --- Pruebas (no las cambies) ---

#       5
#      / \
#     3   8
#    /
#   1
pequeno = Nodo(Nodo(Nodo(Hoja 1 Hoja) 3 Hoja) 5 Nodo(Hoja 8 Hoja))

test "tamaño"
  assert_eq(tamano(Hoja) 0)
  assert_eq(tamano(pequeno) 4)
end

test "total" = assert_eq(total(pequeno) 17)

test "profundidad"
  assert_eq(profundidad(Hoja) 0)
  assert_eq(profundidad(pequeno) 3)
end

test "insertar"
  assert_eq(insertar(Hoja 4) Nodo(Hoja 4 Hoja))
  assert_eq(insertar(Nodo(Hoja 4 Hoja) 2) Nodo(Nodo(Hoja 2 Hoja) 4 Hoja))
end

test "a lista" = assert_eq(a_lista(pequeno) [1 3 5 8])

test "ordenar con un árbol" = assert_eq([7 2 9 4 1] |> fold(Hoja insertar) |> a_lista [1 2 4 7 9])
"#,
        ),
        ("25-expressions", "25-expresiones"),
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
            r#"# Ejercicio 25 · Una pequeña calculadora  ★★★
#
# Un cálculo como (1 + 2) × 3 es un árbol: la multiplicación tiene dos
# partes, la suma y 3. Con un tipo, un programa puede guardar cálculos,
# calcularlos y mostrarlos.
#
# Enunciado
#   - `evaluar(expr)`: el valor del cálculo;
#   - `mostrar(expr)`: el cálculo como texto, con paréntesis alrededor de
#     cada suma y cada multiplicación: "((1 + 2) * 3)", y una negación
#     escrita "-x" ("-4", "-(1 + 2)");
#   - `cantidad_de_numeros(expr)`: cuántos números contiene el cálculo;
#   - `simplificar(expr)`: el mismo cálculo, donde `Suma(e Num(0))`,
#     `Producto(e Num(1))` (y lo mismo con el número a la izquierda) se
#     reemplazan por e, en todos los niveles.
#
# Pistas
#   1. Un caso por constructor: `fn evaluar(Num(n)) = n`,
#      `fn evaluar(Suma(a b)) = evaluar(a) + evaluar(b)`...
#   2. `mostrar(Opuesto(e))` es "-" seguido de `mostrar(e)`.
#   3. En `simplificar`, simplifica primero las dos partes, y luego mira el
#      resultado con un `match`.
#
# Comprueba tu trabajo:  rythme exercise check 25-expresiones.ry
#                    o:  rythme test 25-expresiones.ry

type Expr = Num(valor) | Suma(izquierda derecha) | Producto(izquierda derecha) | Opuesto(interior)

fn evaluar(expr) = fail("por hacer")

fn mostrar(expr) = fail("por hacer")

fn cantidad_de_numeros(expr) = fail("por hacer")

fn simplificar(expr) = fail("por hacer")

# --- Pruebas (no las cambies) ---

calculo = Producto(Suma(Num(1) Num(2)) Num(3))

test "evaluar"
  assert_eq(evaluar(Num(4)) 4)
  assert_eq(evaluar(calculo) 9)
  assert_eq(evaluar(Opuesto(calculo)) -9)
end

test "mostrar"
  assert_eq(mostrar(calculo) "((1 + 2) * 3)")
  assert_eq(mostrar(Opuesto(Num(4))) "-4")
  assert_eq(mostrar(Opuesto(Suma(Num(1) Num(2)))) "-(1 + 2)")
end

test "cantidad de números" = assert_eq(cantidad_de_numeros(Suma(calculo Opuesto(Num(5)))) 4)

test "simplificar"
  assert_eq(simplificar(Suma(Num(7) Num(0))) Num(7))
  assert_eq(simplificar(Producto(Num(1) Suma(Num(0) Num(2)))) Num(2))
  assert_eq(simplificar(calculo) calculo)
  assert_eq(simplificar(Opuesto(Producto(Num(3) Num(1)))) Opuesto(Num(3)))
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
            r#"# Ejercicio 26 · Un valor que puede faltar: Option  ★★☆
#
# Rythme no tiene `null`. Una función que puede no encontrar nada devuelve
# un Option: `Some(valor)` cuando hay un valor, `None` si no. `match`
# maneja los dos casos, y `unwrap_or(opcion por_defecto)` da el valor o un
# valor por defecto.
#   fn primero_de([]) = None
#   fn primero_de([x ..]) = Some(x)
#
# Enunciado
#   - `division_segura(a b)`: `Some(a / b)`, o `None` cuando b es 0;
#   - `buscar_edad(personas nombre)`: la edad de la persona con ese
#     nombre, como Option (personas es una lista de registros
#     `{nombre edad}`);
#   - `edad_o_desconocida(personas nombre)`: un texto, "36" para una
#     persona conocida y "desconocida" si no;
#   - `primera_palabra_larga(palabras)`: la primera palabra con más de 5
#     caracteres, como Option;
#   - `sumar_opciones(a b)`: `Some(x + y)` cuando a es `Some(x)` y b es
#     `Some(y)`, `None` si no.
#
# Pistas
#   1. `find(lista f)` da el primer elemento para el que f es true, como
#      Option; `map(opcion f)` aplica f al valor de dentro, si lo hay.
#   2. `match buscar_edad(personas nombre)` con los casos `Some(edad)` y
#      `None`.
#   3. `match [a b]` con un caso `[Some(x) Some(y)]` y un caso `_`.
#
# Comprueba tu trabajo:  rythme exercise check 26-option.ry
#                    o:  rythme test 26-option.ry

fn division_segura(a b) = fail("por hacer")

fn buscar_edad(personas nombre) = fail("por hacer")

fn edad_o_desconocida(personas nombre) = fail("por hacer")

fn primera_palabra_larga(palabras) = fail("por hacer")

fn sumar_opciones(a b) = fail("por hacer")

# --- Pruebas (no las cambies) ---

personas = [{nombre: "Ada" edad: 36} {nombre: "Alan" edad: 41}]

test "división segura"
  assert_eq(division_segura(10 4) Some(2.5))
  assert_eq(division_segura(1 0) None)
end

test "buscar la edad"
  assert_eq(buscar_edad(personas "Alan") Some(41))
  assert_eq(buscar_edad(personas "Grace") None)
end

test "edad o desconocida"
  assert_eq(edad_o_desconocida(personas "Ada") "36")
  assert_eq(edad_o_desconocida(personas "Grace") "desconocida")
end

test "primera palabra larga"
  assert_eq(primera_palabra_larga(["un" "lenguaje" "funcional"]) Some("lenguaje"))
  assert_eq(primera_palabra_larga(["solo" "esto"]) None)
end

test "sumar opciones"
  assert_eq(sumar_opciones(Some(2) Some(3)) Some(5))
  assert_eq(sumar_opciones(Some(2) None) None)
  assert_eq(sumar_opciones(None None) None)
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
            r#"# Ejercicio 27 · Una operación que puede fallar: Result  ★★☆
#
# Rythme no tiene excepciones. Una función que puede fallar devuelve un
# Result: `Ok(valor)` cuando funcionó, `Err(mensaje)` si no. Quien la llama
# debe mirar los dos casos: ningún error se puede olvidar.
#   parse_int("42")         # Ok(42)
#   parse_int("cuarenta")   # Err("\"cuarenta\" is not a whole number")
#
# Enunciado
#   - `division_comprobada(a b)`: `Ok(a / b)`, o
#     `Err("división entre cero")`;
#   - `leer_edad(texto)`: la edad escrita en el texto, como Result:
#     `Err("no es un número")` si el texto no es un número entero,
#     `Err("una edad no puede ser negativa")` por debajo de 0,
#     `Err("demasiado mayor")` por encima de 150, y `Ok(edad)` si no;
#   - `describir(resultado)`: "ok: 42" para `Ok(42)` y
#     "error: demasiado mayor" para `Err("demasiado mayor")`;
#   - `comprobar_codigo(codigo)`: `Ok(codigo)` si tiene al menos 8
#     caracteres y contiene una cifra; si no, un Err con el primer problema
#     encontrado: "demasiado corto" o "ninguna cifra".
#
# Pistas
#   1. `match parse_int(texto)` con los casos `Err(_)`, `Ok(n) if n < 0`,
#      `Ok(n) if n > 150` y `Ok(n)`.
#   2. `any(chars(codigo) is_digit)` dice si hay una cifra.
#
# Comprueba tu trabajo:  rythme exercise check 27-result.ry
#                    o:  rythme test 27-result.ry

fn division_comprobada(a b) = fail("por hacer")

fn leer_edad(texto) = fail("por hacer")

fn describir(resultado) = fail("por hacer")

fn comprobar_codigo(codigo) = fail("por hacer")

# --- Pruebas (no las cambies) ---

test "división comprobada"
  assert_eq(division_comprobada(9 3) Ok(3))
  assert_eq(division_comprobada(1 0) Err("división entre cero"))
end

test "leer la edad"
  assert_eq(leer_edad("36") Ok(36))
  assert_eq(leer_edad(" 7 ") Ok(7))
  assert_eq(leer_edad("siete") Err("no es un número"))
  assert_eq(leer_edad("-1") Err("una edad no puede ser negativa"))
  assert_eq(leer_edad("200") Err("demasiado mayor"))
end

test "describir"
  assert_eq(describir(Ok(42)) "ok: 42")
  assert_eq(describir(Err("demasiado mayor")) "error: demasiado mayor")
  assert_eq(describir(leer_edad("-5")) "error: una edad no puede ser negativa")
end

test "comprobar el código"
  assert_eq(comprobar_codigo("rythme2024") Ok("rythme2024"))
  assert_eq(comprobar_codigo("abc1") Err("demasiado corto"))
  assert_eq(comprobar_codigo("funcional") Err("ninguna cifra"))
end
"#,
        ),
        ("28-question-mark", "28-signo-de-interrogacion"),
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
            r#"# Ejercicio 28 · Transmitir los errores con `?`  ★★★
#
# Escribir un `match` después de cada paso que puede fallar es largo. `?`
# después de un Result (o de un Option) saca el valor de `Ok(...)` (o de
# `Some(...)`), o detiene la función enseguida y devuelve el `Err(...)` (o
# `None`):
#   fn doble_texto(t)
#     n = parse_int(t)?          # se detiene aquí si t no es un número
#     Ok(n * 2)
#   end
#
# Enunciado
#   - `sumar_textos(a b)`: la suma de los dos números escritos en a y b,
#     como `Ok(suma)`, o el error de `parse_int`;
#   - `leer_punto(texto)`: para "3,4", `Ok({x: 3 y: 4})`; el error
#     `Err("se esperaba x,y")` si el texto no tiene exactamente dos partes
#     separadas por una coma, o el error de `parse_int` para una parte que
#     no es un número;
#   - `suma_de_textos(textos)`: la suma de los números escritos en una
#     lista de textos, o el primer error;
#   - `cociente_de_textos(a b)`: a / b para dos números escritos en
#     textos, o el primer error, con `Err("división entre cero")` cuando b
#     es 0.
#
# Pistas
#   1. `Ok(parse_int(a)? + parse_int(b)?)`
#   2. `match split(texto ",")` con los casos `[x y]` y `_`.
#   3. Para una lista, usa la recursión: `suma_de_textos([])` es `Ok(0)`;
#      para `[t ..resto]`, toma el número de t y la suma de resto, los dos
#      con `?`.
#   4. `?` se puede usar con cualquier función que dé un Result, también
#      con las tuyas.
#
# Comprueba tu trabajo:  rythme exercise check 28-signo-de-interrogacion.ry
#                    o:  rythme test 28-signo-de-interrogacion.ry

fn sumar_textos(a b) = fail("por hacer")

fn leer_punto(texto) = fail("por hacer")

fn suma_de_textos(textos) = fail("por hacer")

fn cociente_de_textos(a b) = fail("por hacer")

# --- Pruebas (no las cambies) ---

test "sumar textos"
  assert_eq(sumar_textos("2" "40") Ok(42))
  assert(is_err(sumar_textos("2" "cuarenta")) "cuarenta no es un número")
end

test "leer un punto"
  assert_eq(leer_punto("3,4") Ok({x: 3 y: 4}))
  assert_eq(leer_punto("3") Err("se esperaba x,y"))
  assert_eq(leer_punto("1,2,3") Err("se esperaba x,y"))
  assert(is_err(leer_punto("3,cuatro")) "cuatro no es un número")
end

test "suma de textos"
  assert_eq(suma_de_textos(["1" "2" "3"]) Ok(6))
  assert_eq(suma_de_textos([]) Ok(0))
  assert_eq(suma_de_textos(["1" "x" "y"]) parse_int("x"))
end

test "cociente de textos"
  assert_eq(cociente_de_textos("9" "2") Ok(4.5))
  assert_eq(cociente_de_textos("9" "0") Err("división entre cero"))
  assert(is_err(cociente_de_textos("nueve" "0")) "nueve no es un número")
end
"#,
        ),
        ("29-word-counts", "29-contar-palabras"),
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
            r#"# Ejercicio 29 · Un pequeño proyecto: contar palabras  ★★★
#
# Todo junto: textos, listas, registros, tuberías y Options, para un
# programa que analiza un texto.
#
# Enunciado
#   - `palabras_de(texto)`: las palabras del texto, en minúsculas, sin la
#     puntuación `.`, `,`, `!` y `?`;
#   - `frecuencias(texto)`: una lista de pares `[palabra cantidad]`, de la
#     palabra más frecuente a la menos frecuente, y en orden alfabético
#     para las palabras que aparecen el mismo número de veces;
#   - `la_mas_frecuente(texto)`: la palabra más frecuente, como Option
#     (`None` para un texto sin palabras);
#   - `informe(texto n)`: las n palabras más frecuentes, una por línea,
#     cada una como "palabra: cantidad".
#
# Pistas
#   1. `replace` cuatro veces (o `fold` sobre la lista
#      ["." "," "!" "?"]), y luego `lower` y `split`.
#   2. `group_by(palabras fn(p) = p)` da un registro
#      `{palabra: [palabra palabra]}`, y `entries(registro)` la lista de
#      sus pares `[nombre valor]`.
#   3. `sort_by` es estable: ordena primero por palabra, y luego por
#      cantidad (la mayor primero, con `fn([_ n]) = -n`).
#   4. `first(lista)` da un Option, y `map(opcion f)` cambia el valor de
#      dentro.
#   5. `join(lineas "\n")` pone cada elemento en su propia línea.
#
# Comprueba tu trabajo:  rythme exercise check 29-contar-palabras.ry
#                    o:  rythme test 29-contar-palabras.ry

fn palabras_de(texto) = fail("por hacer")

fn frecuencias(texto) = fail("por hacer")

fn la_mas_frecuente(texto) = fail("por hacer")

fn informe(texto n) = fail("por hacer")

# --- Pruebas (no las cambies) ---

poema = "El gato vio al perro. El perro vio al gato! Y el gato? El gato duerme."

test "palabras" = assert_eq(palabras_de("Hola, Mundo! Hola?") ["hola" "mundo" "hola"])

test "frecuencias"
  assert_eq(frecuencias("b a b c a b") [["b" 3] ["a" 2] ["c" 1]])
  assert_eq(frecuencias(poema) |> take(3) [["el" 4] ["gato" 4] ["al" 2]])
end

test "la más frecuente"
  assert_eq(la_mas_frecuente(poema) Some("el"))
  assert_eq(la_mas_frecuente(" ... ") None)
end

test "informe" = assert_eq(informe(poema 3) "el: 4\ngato: 4\nal: 2")
"#,
        ),
        ("30-testing", "30-pruebas"),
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
            r#"# Ejercicio 30 · Las pruebas encuentran errores  ★★★
#
# Una prueba comprueba un trozo de código: `test "nombre" = assert_eq(obtenido
# esperado)`. Cuando falla, `rythme test` muestra los dos valores: el error
# está en algún lugar entre ellos.
#
# Enunciado
#   Las funciones de abajo ya están escritas, pero cada una tiene un error.
#   1. Ejecuta las pruebas y lee lo que falla.
#   2. Corrige las funciones (¡no las pruebas!) hasta que pasen todas las
#      pruebas.
#   3. Después escribe una prueba propia para `limitar`, al final del
#      archivo: ¿qué debería dar `limitar(5 5 5)`?
#
#   - `limitar(x bajo alto)`: x devuelto entre bajo y alto;
#   - `mediana(lista)`: el valor del medio de la lista ordenada, o la media
#     de los dos valores del medio cuando la lista tiene una longitud par;
#   - `contar_palabras(texto)`: cuántas palabras tiene el texto.
#
# Pistas
#   1. Lee las líneas `obtenido:` y `esperado:` del primer fallo, y
#      calcula a mano lo que hace la función con esos argumentos.
#   2. `debug(valor)` muestra un valor mientras el programa se ejecuta, y
#      lo devuelve sin cambios: `debug(ordenada)`.
#   3. ¿Qué hace `split` sin separador con varios espacios?
#
# Comprueba tu trabajo:  rythme exercise check 30-pruebas.ry
#                    o:  rythme test 30-pruebas.ry

fn limitar(x bajo alto) = max(alto min(x bajo))

fn mediana(lista)
  medio = len(lista) // 2
  if is_even(len(lista)) then (lista[medio - 1] + lista[medio]) / 2 else lista[medio]
end

fn contar_palabras(texto) = len(split(texto " "))

# --- Pruebas (no las cambies) ---

test "limitar"
  assert_eq(limitar(15 0 10) 10)
  assert_eq(limitar(-5 0 10) 0)
  assert_eq(limitar(5 0 10) 5)
end

test "mediana de un número impar de valores"
  assert_eq(mediana([1 2 3]) 2)
  assert_eq(mediana([3 1 2]) 2)
end

test "mediana de un número par de valores" = assert_eq(mediana([4 1 3 2]) 2.5)

test "contar palabras"
  assert_eq(contar_palabras("uno dos tres") 3)
  assert_eq(contar_palabras("  uno   dos ") 2)
end

# Tu prueba:
"#,
        ),
        // ----- CSV and seeded random (crates/rythme-vm/src/builtins/csv.rs, crates/rythme-vm/src/builtins.rs, src/main.rs, crates/rythme-vm/src/help.rs)
        // crates/rythme-vm/src/builtins/csv.rs
        ("line {line}, column {column}: the quote that starts this field is never closed (a quote inside a field is written twice: \"\")", "línea {line}, columna {column}: la comilla que abre este campo nunca se cierra (una comilla dentro de un campo se escribe dos veces: \"\")"),
        ("line {line}, column {column}: a quote in the middle of a field: put the whole field between quotes, and write each quote inside it twice (\"5\"\" screen\")", "línea {line}, columna {column}: una comilla en medio de un campo: pon todo el campo entre comillas, y escribe dos veces cada comilla que contiene (\"pantalla 5\"\"\")"),
        ("line {line}, column {column}: after the quote that closes a field comes {sep} or the end of the line, not {c}", "línea {line}, columna {column}: después de la comilla que cierra un campo viene {sep} o el final de la línea, no {c}"),
        ("line {line}: the header names the column \"{name}\" twice", "línea {line}: el encabezado nombra dos veces la columna \"{name}\""),
        ("line {line}: {got} field(s), but the header has {wanted} column(s)", "línea {line}: {got} campo(s), pero el encabezado tiene {wanted} columna(s)"),
        ("line {line}: this table has too many rows or fields (more than {MAX_LIST})", "línea {line}: esta tabla tiene demasiadas filas o campos (más de {MAX_LIST})"),
        ("a tab", "un tabulador"),
        ("a space", "un espacio"),
        ("`{f}` cannot use {c} as separator: it has another meaning in CSV", "`{f}` no puede usar {c} como separador: tiene otro significado en CSV"),
        ("the separator of `{f}` is one character, not \"{s}\"", "el separador de `{f}` es un solo carácter, no \"{s}\""),
        ("the usual separators: \",\" (by default), \";\" (French spreadsheets), \"\\t\" (a tab)", "los separadores habituales: \",\" (por defecto), \";\" (hojas de cálculo en francés o en español), \"\\t\" (un tabulador)"),
        ("`csv_format`: the field {column} of row {row} must be a text, a number or a Bool, but it is {got}", "`csv_format`: el campo {column} de la fila {row} debe ser un texto, un número o un Bool, pero es {got}"),
        ("turn it into a text first, with `text(x)` or `unwrap_or(x \"\")`", "conviértelo primero en texto, con `text(x)` o `unwrap_or(x \"\")`"),
        ("`csv_format`: record {number} has the fields {{{these}}}, but the first one has {{{wanted}}}: every record must have the same fields", "`csv_format`: el registro {number} tiene los campos {{{these}}}, pero el primero tiene {{{wanted}}}: todos los registros deben tener los mismos campos"),
        ("a record, like the first row", "un registro, como la primera fila"),
        ("a list of fields", "una lista de campos"),
        ("`csv_format`: row {number} must be {wanted}, but it is {got}", "`csv_format`: la fila {number} debe ser {wanted}, pero es {got}"),
        ("`csv_format` takes a list of rows: lists of fields ([[\"name\" \"age\"] [\"Ada\" 36]]) or records ([{{name: \"Ada\" age: 36}}])", "`csv_format` recibe una lista de filas: listas de campos ([[\"nombre\" \"edad\"] [\"Ada\" 36]]) o registros ([{{nombre: \"Ada\" edad: 36}}])"),
        // src/main.rs
        ("the seed must be a whole number, like `rythme run --seed 42 game.ry`, not `{v}`", "la semilla debe ser un número entero, como `rythme run --seed 42 juego.ry`, no `{v}`"),
        ("`--seed` needs a whole number, like `rythme run --seed 42 game.ry`", "`--seed` espera un número entero, como `rythme run --seed 42 juego.ry`"),
        // crates/rythme-vm/src/builtins.rs
        ("Makes the draws of `random` and `shuffle` that follow the same on every run: the same seed (a whole number) gives the same draws, with the same version of Rythme. For tests and classes; `rythme run --seed N file.ry` does the same from the command line.", "Hace que los sorteos de `random` y `shuffle` que siguen sean los mismos en cada ejecución: la misma semilla (un número entero) da los mismos sorteos, con la misma versión de Rythme. Para las pruebas y las clases; `rythme run --seed N archivo.ry` hace lo mismo desde la línea de comandos."),
        ("Reads a CSV table (a spreadsheet saved as text): `Ok(list of rows)`, each row a list of texts, or `Err(message)` saying at which line and column the text is not valid CSV. A field between quotes may hold separators, line breaks and quotes (written twice). The separator is \",\" unless given: \";\" for French spreadsheets, \"\\t\" for tabs. See `rythme help csv`.", "Lee una tabla CSV (una hoja de cálculo guardada como texto): `Ok(lista de filas)`, cada fila una lista de textos, o `Err(mensaje)` que dice en qué línea y columna el texto no es CSV válido. Un campo entre comillas puede contener separadores, saltos de línea y comillas (escritas dos veces). El separador es \",\" salvo si se da otro: \";\" para las hojas de cálculo en francés o en español, \"\\t\" para los tabuladores. Ver `rythme help csv`."),
        ("Reads a CSV table whose first line names the columns: `Ok(list of records)`, one record for each other line, with one field for each column, in their order, holding a text. `Err(message)` when the text is not valid CSV, when a line does not have as many fields as the header, or when two columns have the same name. To get numbers, use `parse_int` or `parse_float` on the fields.", "Lee una tabla CSV cuya primera línea nombra las columnas: `Ok(lista de registros)`, un registro por cada otra línea, con un campo por cada columna, en su orden, que contiene un texto. `Err(mensaje)` cuando el texto no es CSV válido, cuando una línea no tiene tantos campos como el encabezado, o cuando dos columnas tienen el mismo nombre. Para obtener números, usa `parse_int` o `parse_float` sobre los campos."),
        ("Writes rows as a CSV text, each one on its line, ended by a line break. The rows are lists of fields, or records: then a first line names their fields. A field is a text, a number or a Bool, put between quotes only when it needs them (a separator, a quote or a line break inside). The separator is \",\" unless given.", "Escribe filas como texto CSV, cada una en su línea, terminada por un salto de línea. Las filas son listas de campos, o registros: entonces una primera línea nombra sus campos. Un campo es un texto, un número o un Bool, puesto entre comillas solo cuando las necesita (un separador, una comilla o un salto de línea dentro). El separador es \",\" salvo si se da otro."),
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
  csv_parse("a,b\"c")   # Err("line 1, column 4: a quote in the middle of a field: ...")"#, r#"CSV: LAS TABLAS DE LAS HOJAS DE CÁLCULO

Un texto CSV es una tabla: una fila por línea, sus campos separados por
comas. Todas las hojas de cálculo (LibreOffice, Excel, Google Sheets...) lo
abren y lo guardan.

  csv_parse("nombre,edad\nAda,36")           # Ok([["nombre" "edad"] ["Ada" "36"]])
  csv_records("nombre,edad\nAda,36")         # Ok([{nombre: "Ada" edad: "36"}])
  csv_format([["nombre" "edad"] ["Ada" 36]])   # "nombre,edad\nAda,36\n"
  csv_format([{nombre: "Ada" edad: 36}])    # el mismo texto: los registros dan un encabezado

Con archivos
  match read_file("notas.csv").and_then(csv_records)
    Ok(filas) -> print(len(filas) "alumnos")
    Err(e) -> print("Error: {e}")
  end
  unwrap(write_file("copia.csv" csv_format(filas)))

Las reglas (RFC 4180)
  Un campo entre comillas puede contener comas, saltos de línea y comillas,
  escritas dos veces: "dice ""hola""" es el campo  dice "hola"  ; csv_format
  añade las comillas solo donde hacen falta.
  Las líneas terminan con \n o \r\n (Windows); la última puede no tener salto
  de línea.
  Las líneas vacías se saltan; los espacios se quedan como están en el archivo.
  Cada campo es un texto: parse_int(r.edad) o parse_float(r.precio) dan números.
  csv_records: la primera línea nombra las columnas, que se vuelven los campos
  de los registros (r.nombre; get(r "segundo nombre") para un nombre con
  espacios); cada línea debe tener tantos campos como el encabezado.

Otro separador: el último argumento
  ";" (las hojas de cálculo en francés o en español, donde la coma es la de
  los decimales), "\t" (los tabuladores), "|"...
  csv_parse("a;b" ";")                      # Ok([["a" "b"]])
  csv_format(filas ";")

Un texto que no es CSV válido da Err, que dice dónde (línea y columna):
  csv_parse("a,b\"c")   # Err("línea 1, columna 4: una comilla en medio de un campo: ...")"#),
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
rythme test --seed N (see rythme help tests)."#, r#"RANDOM: EL AZAR, Y EL MISMO AZAR OTRA VEZ

  random()                   # un número decimal de 0 (incluido) a 1 (excluido)
  random(1 6)               # un número entero de 1 a 6, ambos incluidos
  random(["a" "b" "c"])    # un elemento de la lista
  shuffle([1 2 3])         # la lista en un orden al azar

Cada ejecución saca otros valores. Para obtener otra vez los mismos sorteos
(una prueba, una clase donde todos ven la misma partida, un error que volver
a encontrar), da una semilla:

  random_seed(42)                  # en el programa: los sorteos que siguen
  rythme run --seed 42 juego.ry    # desde la línea de comandos: toda la ejecución

La misma semilla da los mismos sorteos, en el mismo orden, con la misma
versión de Rythme (otra versión puede sacar otros valores). Sin semilla, nada
cambia: cada ejecución es distinta.

En una prueba, llama a random_seed al principio: sus sorteos ya no dependen
de las pruebas anteriores.
  test "una tirada de dado queda entre 1 y 6"
    random_seed(7)
    assert(all(map(1..100 fn(_) = random(1 6)) fn(d) = d >= 1 and d <= 6))
  end

Las pruebas de propiedades (check_all, sample) tienen su propia semilla:
rythme test --seed N (ver rythme help tests)."#),

        // ----- the debugger (src/debug/, crates/rythme-vm/src/help.rs)
        ("this file is not part of the program being debugged", "este archivo no forma parte del programa que se depura"),
        ("top level", "nivel principal"),
        (" [tail call, replaced {by}]", " [llamada final, reemplazó a {by}]"),
        ("`{name}` gave {}", "`{name}` dio {}"),
        ("error: {}", "error: {}"),
        ("Locals", "Locales"),
        ("Globals", "Globales"),
        ("result of {name}", "resultado de {name}"),
        ("no source to give: the files are on the disk", "no hay fuente que dar: los archivos están en el disco"),
        ("unknown request `{cmd}`", "petición desconocida `{cmd}`"),
        ("the program is running: pause it first", "el programa se está ejecutando: páusalo primero"),
        ("which program? Give its path in `program`, like \"${{file}}\"", r#"¿qué programa? Da su ruta en `program`, como "${{file}}""#),
        ("the program has errors: see the debug console", "el programa tiene errores: mira la consola de depuración"),
        ("the program is not running: `{cmd}` has nothing to show", "el programa no se está ejecutando: `{cmd}` no tiene nada que mostrar"),
        ("the program has ended: `{cmd}` has nothing to show", "el programa ha terminado: `{cmd}` no tiene nada que mostrar"),
        ("`print` shows the value of one expression, like `print n * 2` or `print len(xs)`", "`print` muestra el valor de una expresión, como `print n * 2` o `print len(xs)`"),
        ("`{name}` has an effect: the debugger only computes values, without changing anything", "`{name}` tiene un efecto: el depurador solo calcula valores, sin cambiar nada"),
        ("no code where the program can pause on line {line} of {name} or after it", "no hay código donde el programa pueda hacer una pausa en la línea {line} de {name} ni después"),
        ("no function named `{name}` in the program", "ninguna función se llama `{name}` en el programa"),
        (": did you mean `{best}`?", ": ¿quisiste decir `{best}`?"),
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
An empty line repeats next, step, finish or continue."#, r#"Comandos (formas cortas entre paréntesis):
  break 12         hacer una pausa en la línea 12 del programa (b)
  break file.ry:3  hacer una pausa en la línea 3 de otro archivo del programa
  break fact       hacer una pausa cada vez que empieza la función fact
  delete 2         quitar el punto de interrupción 2; delete solo los quita todos (d)
  breakpoints      listar los puntos de interrupción
  run              lanzar el programa (r)
  continue         seguir hasta el siguiente punto de interrupción (c)
  next             ir a la línea siguiente, sin entrar en las funciones llamadas (n)
  step             ir a la línea siguiente, entrando en las funciones llamadas (s)
  finish           seguir hasta que esta función dé su resultado (f)
  where            las llamadas en curso, con sus argumentos (w)
  frame 2          mirar la llamada número 2 de where (print y locals la usan)
  print n * 2      el valor de una expresión, calculado en la llamada actual (p)
  locals           los nombres de la llamada actual y sus valores (l)
  list             las líneas alrededor de la actual
  help             esta lista (h)
  quit             detener el programa y el depurador (q)
Una línea vacía repite next, step, finish o continue."#),
        ("unknown command `{word}`", "comando desconocido `{word}`"),
        (" (`help` lists the commands)", " (`help` lista los comandos)"),
        ("break where? A line (`break 12`), a file and a line (`break geometry.ry:3`) or a function (`break fact`)", "¿break dónde? Una línea (`break 12`), un archivo y una línea (`break geometria.ry:3`) o una función (`break fact`)"),
        ("no file `{name}` in the program (its files: {})", "no hay ningún archivo `{name}` en el programa (sus archivos: {})"),
        ("breakpoint {n} at {shown_at}", "punto de interrupción {n} en {shown_at}"),
        ("breakpoint {n} at {shown_at} (line {line} has no code where the program can pause)", "punto de interrupción {n} en {shown_at} (la línea {line} no tiene código donde el programa pueda hacer una pausa)"),
        ("breakpoint {n} at the start of `{arg}`", "punto de interrupción {n} al principio de `{arg}`"),
        ("`{arg}` is not a line number", "`{arg}` no es un número de línea"),
        ("no breakpoints: add one with `break 12` or `break fact`", "ningún punto de interrupción: añade uno con `break 12` o `break fact`"),
        ("start of `{name}`", "principio de `{name}`"),
        ("all breakpoints removed", "todos los puntos de interrupción quitados"),
        ("breakpoint {n} removed", "punto de interrupción {n} quitado"),
        ("there is no breakpoint {n} (see `breakpoints`)", "no hay punto de interrupción {n} (mira `breakpoints`)"),
        ("delete which breakpoint? Give its number, like `delete 1`", "¿quitar qué punto de interrupción? Da su número, como `delete 1`"),
        ("● breakpoint {}", "● punto de interrupción {}"),
        ("● breakpoint {n}: `{name}` starts", "● punto de interrupción {n}: empieza `{name}`"),
        ("✗ the program stops on an error: {msg}", "✗ el programa se detiene por un error: {msg}"),
        ("  look at the values with where, locals and print; continue shows the whole message", "  mira los valores con where, locals y print; continue muestra el mensaje completo"),
        (" · depth {depth}", " · profundidad {depth}"),
        (" ({rec} calls of `{name}` in progress)", " ({rec} llamadas de `{name}` en curso)"),
        ("  (a call in tail position: it took the place of the frame of `{by}`)", "  (una llamada en posición final: ocupó el lugar del marco de `{by}`)"),
        ("the program is already running: continue goes on, quit stops it", "el programa ya se está ejecutando: continue sigue, quit lo detiene"),
        (" (replaced `{by}`: tail call)", " (reemplazó a `{by}`: llamada final)"),
        ("`{name}` calls itself: {rec} calls in progress", "`{name}` se llama a sí misma: {rec} llamadas en curso"),
        ("which call? A number from 0 to {}, as `where` shows them", "¿qué llamada? Un número de 0 a {}, como los muestra `where`"),
        ("no names here yet", "todavía no hay nombres aquí"),
        ("print what? An expression, like `print n` or `print len(xs) * 2`", "¿print qué? Una expresión, como `print n` o `print len(xs) * 2`"),
        ("debugger stopped", "depurador detenido"),
        ("the program is not running: `run` starts it (`step` pauses at its first line)", "el programa no se está ejecutando: `run` lo lanza (`step` hace una pausa en su primera línea)"),
        ("which file? Example: rythme debug factorial.ry (see `rythme help debug`)", "¿qué archivo? Ejemplo: rythme debug factorial.ry (mira `rythme help debug`)"),
        ("Debugging {shown}. Pause somewhere with `break 12` or `break function`, then `run`; `help` lists the commands.", "Depurando {shown}. Haz una pausa en algún sitio con `break 12` o `break función`, luego `run`; `help` lista los comandos."),
        ("The program finished. `run` starts it again, `quit` leaves.", "El programa terminó. `run` lo vuelve a lanzar, `quit` sale."),
        ("The program stopped on an error. `run` starts it again, `quit` leaves.", "El programa se detuvo por un error. `run` lo vuelve a lanzar, `quit` sale."),
        // src/profile.rs: rythme profile
        ("which file? Example: rythme profile hello.ry", "¿qué archivo? Ejemplo: rythme profile hola.ry"),
        ("run a program and show where it spends its time", "ejecutar un programa y mostrar dónde pasa su tiempo"),
        ("`rythme profile` follows one run of a program: it has no `--watch`", "`rythme profile` sigue una ejecución de un programa: no tiene `--watch`"),
        ("\nTime of the program: {}", "\nTiempo del programa: {}"),
        ("function", "función"),
        ("calls", "llamadas"),
        ("its own time", "tiempo propio"),
        ("with its calls", "con sus llamadas"),
        ("line", "línea"),
        ("time", "tiempo"),
        ("(outside of any function)", "(fuera de toda función)"),
        ("of Rythme", "de Rythme"),
        (r#"  --seed N        the same draws of random on every run
  --sandbox       no files, folders, environment variables, network
                  nor other programs
  --format json   the report as JSON, with every function and every line
  The program runs as with `rythme run`, more slowly: each call is followed.
  The report comes at the end, on the error output. Exit code: the program's."#, r#"  --seed N        los mismos números al azar en cada ejecución
  --sandbox       ni archivos, ni carpetas, ni variables de entorno, ni red,
                  ni otros programas
  --format json   el informe en JSON, con cada función y cada línea
  El programa se ejecuta como con `rythme run`, más despacio: se sigue cada
  llamada. El informe llega al final, en la salida de error. Código de salida:
  el del programa."#),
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
measure first, change after."#, r#"DÓNDE PASA EL TIEMPO UN PROGRAMA: rythme profile

`rythme profile` ejecuta un programa y luego dice en qué se fue su tiempo:

  rythme profile scores.ry

  función    llam.  tiempo propio     con sus llamadas
  sort          10      61.20 ms  58 %        61.20 ms  58 %  de Rythme
  best          10      40.02 ms  38 %       101.22 ms  96 %  scores.ry:3

  línea        llam.     tiempo
  scores.ry:5     10   61.20 ms  58 %  sorted = sort(scores)

  llamadas            cuántas veces se la llamó: contado, no estimado
  tiempo propio       el tiempo pasado en la propia función
  con sus llamadas    lo mismo, con todo lo que llama

Las funciones van en el orden de su tiempo propio: la primera es la que hay
que mejorar. Una línea muestra el tiempo de todo lo que sale de ella: las
llamadas escritas ahí, o las vueltas de su bucle. Lo que tarda menos del medio
por ciento del tiempo no se muestra.

Las palabras después del archivo son los argumentos del programa, como con
`rythme run`. El programa va más lento, porque se sigue cada llamada: el
tiempo de ese trabajo no se cuenta. Lo que hacen las funciones `async` en sus
tareas no se sigue: el tiempo de esperarlas es el de `await`.

Lo que a menudo hace más rápido un programa:
  - una llamada sacada de un bucle, cuando su resultado es igual cada vuelta;
  - `xs[i] = v` y `d = put(d clave v)`, que cambian un valor donde está;
  - un conjunto o un diccionario para buscar un valor, en vez de `contains`
    en una lista.

`rythme profile --format json scores.ry` da cada función y cada línea a los
programas. El lugar donde un programa es lento rara vez es el que se cree:
primero mide, luego cambia."#),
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
The function `debug(value)` is something else: it prints a value and gives it back."#, r#"EL DEPURADOR: rythme debug

`rythme debug` ejecuta un programa y lo pausa donde pidas, para mirar los
valores de sus nombres mientras se ejecuta:

  rythme debug factorial.ry          y luego escribe comandos en el indicador (debug)

  break 12         pausar en la línea 12 (o en la siguiente línea con código)
  break geo.ry:3   pausar en la línea 3 de un archivo que usa el programa
  break fact       pausar cada vez que empieza la función fact
  run              lanzar el programa (step: pausar en su primera línea)
  next             ir a la línea siguiente, sin entrar en las funciones llamadas
  step             ir a la línea siguiente, entrando en las funciones llamadas
  finish           seguir hasta que esta función dé su resultado, y mostrarlo
  continue         seguir hasta el siguiente punto de interrupción
  where            las llamadas en curso, con sus argumentos
  frame 1          mirar otra llamada de where (print y locals la usan)
  print n * 2      el valor de una expresión, calculado donde está el programa
  locals           los nombres visibles aquí y sus valores
  list             las líneas alrededor de la actual
  delete 1         quitar un punto de interrupción (breakpoints los lista)
  quit             detener

Una línea vacía repite next, step, finish o continue.

Cada pausa muestra la línea, la llamada (fact(n = 2)) y la profundidad:
cuántas llamadas están en curso, y cuántas de la misma función cuando se
llama a sí misma. Una llamada en posición final (lo último que hace una
función) ocupa el lugar del marco de quien la llama: el depurador lo dice,
y where lo muestra.

print solo calcula valores: las funciones que escriben, leen, escriben
archivos o sacan números al azar se rechazan ahí, para que mirar nunca
cambie el programa. Cuando un error detiene el programa, el depurador hace
una pausa donde ocurrió, para que puedas mirar los valores antes del mensaje.

En VS Code: la extensión de Rythme añade el depurador (Ejecutar > Iniciar
depuración, o F5 en un archivo .ry): puntos de interrupción en el margen, los
valores de los nombres, paso a paso por encima, por dentro y hacia fuera.
Otros editores pueden lanzar `rythme dap`, que habla el Debug Adapter Protocol.
La función `debug(valor)` es otra cosa: muestra un valor y lo devuelve."#),
        // crates/rythme-vm/src/check/annot.rs, crates/rythme-syntax/src/parser.rs: types written in the code
        ("a whole number is an Int, not a Float: write it with a decimal point (`2.0`), or convert it with `float(...)`", "un número entero es un Int, no un Float: escríbelo con punto decimal (`2.0`), o conviértelo con `float(...)`"),
        ("a decimal number is a Float, not an Int: convert it with `int(...)`, `round(...)` or `floor(...)`", "un número decimal es un Float, no un Int: conviértelo con `int(...)`, `round(...)` o `floor(...)`"),
        ("change the value, or the type written for it; types written in the code are checked before running, and are never needed (see `rythme help types`)", "cambia el valor, o el tipo escrito para él; los tipos escritos en el código se comprueban antes de ejecutar, y nunca son obligatorios (consulta `rythme help types`)"),
        ("`{name}` is written `{w}`, but its value is {what}", "`{name}` está escrito `{w}`, pero su valor es {what}"),
        ("the type written for `{name}`", "el tipo escrito para `{name}`"),
        ("this value is {what}, but the type written for it is `{w}`", "este valor es {what}, pero el tipo escrito para él es `{w}`"),
        ("the type written here", "el tipo escrito aquí"),
        ("not `{w}`", "no es `{w}`"),
        ("`{v}` cannot be both {a} and {b} in this call to `{f}`", "`{v}` no puede ser a la vez {a} y {b} en esta llamada a `{f}`"),
        ("`{v}` is {b} here", "`{v}` es {b} aquí"),
        ("`{v}` is {a} here", "`{v}` es {a} aquí"),
        ("a type variable like `{v}` stands for the same type everywhere in the types written for `{f}`", "una variable de tipo como `{v}` representa el mismo tipo en todos los tipos escritos para `{f}`"),
        ("`{f}` expects `{ws}` for `{param}`, but receives {what}", "`{f}` espera `{ws}` para `{param}`, pero recibe {what}"),
        ("not `{ws}`", "no es `{ws}`"),
        ("the type written for `{param}`", "el tipo escrito para `{param}`"),
        ("this function receives {what}, but `{param}` is written `{w}`", "esta función recibe {what}, pero `{param}` está escrito `{w}`"),
        ("`{f}` is written to give `{w}`, but gives {what}", "`{f}` está escrita para dar `{w}`, pero da {what}"),
        ("the type written for the result of `{f}`", "el tipo escrito para el resultado de `{f}`"),
        ("`{f}` is written to give `{w}`, but its `?` may give back {what}", "`{f}` está escrita para dar `{w}`, pero su `?` puede devolver {what}"),
        ("`?` gives back the `None` or `Err(...)` it stops on: write the result as an Option or a Result, like `-> Option(Int)`", "`?` devuelve el `None` o el `Err(...)` en el que se detiene: escribe el resultado como un Option o un Result, como `-> Option(Int)`"),
        ("unknown type `{name}`", "tipo desconocido `{name}`"),
        ("in Rythme, write `{best}`", "en Rythme, escribe `{best}`"),
        ("the names of types start with an uppercase letter; a type variable, which stands for any type, is one lowercase letter, like `a`", "los nombres de los tipos empiezan con mayúscula; una variable de tipo, que representa cualquier tipo, es una sola letra minúscula, como `a`"),
        ("`{name}` takes no type between parentheses", "`{name}` no lleva ningún tipo entre paréntesis"),
        ("write `{name}` alone", "escribe `{name}` solo"),
        ("a type is one of Rythme's (`Int`, `Float`, `Text`, `Bool`, `List`, `Dict`...) or one defined with `type`", "un tipo es uno de los de Rythme (`Int`, `Float`, `Text`, `Bool`, `List`, `Dict`...) o uno definido con `type`"),
        ("`{name}` takes one type: `{example}`", "`{name}` lleva un solo tipo: `{example}`"),
        ("`{name}` takes two types: `{example}`", "`{name}` lleva dos tipos: `{example}`"),
        ("to write the type of `{name}`, put a space after `:`: `{name}: {ty} = ...`", "para escribir el tipo de `{name}`, pon un espacio después de `:`: `{name}: {ty} = ...`"),
        ("`=` and a value", "`=` y un valor"),
        ("a name with a written type is given its value right away: `total: Float = 0.0`", "un nombre con un tipo escrito recibe su valor enseguida: `total: Float = 0.0`"),
        ("`,`", "`,`"),
        ("to write the type of a parameter, put `:` right after its name, then a space: `x: {s}`", "para escribir el tipo de un parámetro, pon `:` justo después de su nombre, y luego un espacio: `x: {s}`"),
        ("`:` and the type of the field", "`:` y el tipo del campo"),
        ("`(`", "`(`"),
        ("`->` and the type of the result", "`->` y el tipo del resultado"),
        ("a type", "un tipo"),
        ("to write the type of a field, write its name first: `Circle(radius: Float)`", "para escribir el tipo de un campo, escribe primero su nombre: `Circulo(radio: Float)`"),
        ("a type is written like `Int`, `Text`, `List(Int)`, `[Int]`, `{{name: Text}}`, `fn(Int) -> Int` or `Shape`; see `rythme help types`", "un tipo se escribe como `Int`, `Text`, `List(Int)`, `[Int]`, `{{nombre: Text}}`, `fn(Int) -> Int` o `Forma`; consulta `rythme help types`"),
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
            r#"E027 — Un tipo escrito en el código no corresponde

Un tipo escrito en el código, después de `:` o `->`, es una promesa que
`rythme check` comprueba antes de ejecutar: un valor que seguro tiene otro
tipo se señala allí donde se da. El tipo también debe existir.

Mal:     total: Float = 0              # 0 es un Int
Bien:    total: Float = 0.0
Mal:     fn area(an: Int al: Int) -> Int = an * al
         area(2 "3")                  # "3" es un Text
Bien:    area(2 3)
Mal:     fn etiqueta(n: Int) -> Text = n    # da un Int
Bien:    fn etiqueta(n: Int) -> Text = text(n)
Mal:     fn doble(x: int) = x * 2      # los nombres de tipos empiezan con mayúscula
Bien:    fn doble(x: Int) = x * 2
Mal:     fn profundidad(t: Arbol(Int Text))  # type Arbol(a) toma un solo tipo
Bien:    fn profundidad(t: Arbol(Int))

Los tipos escritos son opcionales: quitar uno nunca cambia lo que hace un
programa. Más: `rythme help types`."#,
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
            r#"E028 — Una forma de escribir retirada en Rythme 3.0

Rythme 3.0 tiene una sola forma de escribir cada cosa. Las demás, tomadas
de Ruby, se retiraron; cada una da este error, que muestra qué escribir, y
`rythme fix archivo.ry` las reescribe todas.

Retirado:  "Hola #{nombre}"               Escribe:  "Hola {nombre}"
Retirado:  unless hecho then a else b     Escribe:  if not hecho then a else b
Retirado:  print "hola"   print x y       Escribe:  print("hola")   print(x y)
Retirado:  xs.map do |x| x * 2 end        Escribe:  xs.map(fn(x) = x * 2)
Retirado:  xs.filter { |x| x > 2 }        Escribe:  xs.filter(fn(x) = x > 2)
Retirado:  xs.each do |x| ... end         Escribe:  for x in xs do ... end

Una función sin nombre siempre es `fn(x) = ...` (o `fn(x)`, sus líneas y
luego `end`), dada entre los paréntesis de la llamada; una llamada siempre
lleva paréntesis. Las cadenas se mantienen: `xs.filter(is_even).sum` y
`xs |> filter(is_even) |> sum` son lo mismo.

Más: `rythme help syntax`."#,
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
            r#"TIPOS ESCRITOS EN EL CÓDIGO (opcionales)

Rythme encuentra los tipos por sí solo. También puedes escribirlos donde
ayudan a leer el código; `rythme check` los comprueba entonces (E027):
  fn area(ancho: Int alto: Int) -> Int = ancho * alto
  total: Float = 0.0
  type Forma = Circulo(radio: Float) | Rect(ancho: Float alto: Float)
  [1 2] |> map(fn(n: Int) = n * 2)

Los tipos
  Int  Float  Text  Bool  Unit  Symbol
  List(Int) o [Int]    Set(Text)   Dict(Text Int)
  Option(Int)   Result(Int Text)
  {nombre: Text edad: Int}     un registro con al menos estos campos
  fn(Int Int) -> Int           una función
  Forma                        un tipo definido con `type` (geometria.Forma
                               para un tipo de `use geometria`)
  Arbol(Int)                   un tipo definido con parámetros, con sus tipos
  a                            cualquier tipo: una letra minúscula, el mismo
                               tipo en toda una definición
  List, Dict, Set, Option, Result, Record, Function solos: cualquier contenido
  (Arbol solo también)

  fn primero(xs: List(a)) -> a = xs[0]
  primero([1 2]) + 1          # el comprobador sabe que es un Int

Tipos con parámetros: un tipo puede tomar tipos, como List(Int)
  type Arbol(a) = Hoja | Nodo(izquierda: Arbol(a) valor: a derecha: Arbol(a))
  type Par(a b) = Par(primero: a segundo: b)

  fn profundidad(t: Arbol(a)) -> Int = ...   un Arbol de cualquier cosa
  fn total(t: Arbol(Int)) -> Int = ...       un Arbol de números enteros
  total(Nodo(Hoja "dos" Hoja))             E027: es un Arbol(Text)

Una variable de tipo es una letra: una palabra en minúsculas, como `int` o
`string`, se toma por un tipo nombrado como en otro lenguaje, y
`rythme check` da su nombre en Rythme.

Los tipos escritos nunca son obligatorios y no cambian nada al ejecutar el
programa; los editores y `rythme doc` los muestran."#,
        ),
        ("`type {name} = {only}` does not give another name to `{only}`: it makes a new value, called `{only}`. Write `{only}` instead of `{name}`", "`type {name} = {only}` no da otro nombre a `{only}`: crea un valor nuevo, llamado `{only}`. Escribe `{only}` en lugar de `{name}`"),
        // crates/rythme-syntax/src/fix.rs, src/machine.rs: fixes and output for programs
        ("`{f}` is not available in the sandbox: a program run by a tool (`--sandbox`) cannot touch files or folders. Run it yourself: rythme file.ry", "`{f}` no está disponible en el entorno aislado: un programa ejecutado por una herramienta (`--sandbox`) no puede tocar archivos ni carpetas. Ejecútalo tú mismo: rythme archivo.ry"),
        ("Remove `{}`", "Quitar `{}`"),
        (r#""not equal" is written `!=`: `a != b`"#, "«distinto de» se escribe `!=`: `a != b`"),
        ("an anonymous function is written `fn(x) = x * 2`", "una función anónima se escribe `fn(x) = x * 2`"),
        (
            r#"on several lines, `if` is written:
  if x > 0 then
    "positive"
  else if x == 0 then
    "zero"
  else
    "negative"
  end"#,
            r#"en varias líneas, `if` se escribe:
  if x > 0 then
    "positivo"
  else if x == 0 then
    "cero"
  else
    "negativo"
  end"#,
        ),
        (r#"Rythme texts put values in by themselves: write `"total: {{x}}"`, without `f` in front"#, r#"los textos de Rythme insertan los valores por sí solos: escribe `"total: {{x}}"`, sin `f` delante"#),
        ("`--format` takes `json` or `text`, not `{v}`: `rythme check --format json file.ry`", "`--format` admite `json` o `text`, no `{v}`: `rythme check --format json archivo.ry`"),
        ("`--watch` does not go with `--format json`: run `rythme test --format json` again after each change", "`--watch` no va con `--format json`: vuelve a ejecutar `rythme test --format json` después de cada cambio"),
        ("unknown option `{bad}` for `rythme fix`; the options are: --dry-run, --all, --format json", "opción desconocida `{bad}` para `rythme fix`; las opciones son: --dry-run, --all, --format json"),
        ("which file? Example: rythme fix hello.ry (or rythme fix --dry-run hello.ry to see the changes first)", "¿qué archivo? Ejemplo: rythme fix hola.ry (o rythme fix --dry-run hola.ry para ver antes los cambios)"),
        ("cannot write `{shown}`: {e}", "no se puede escribir `{shown}`: {e}"),
        ("{shown}: nothing to fix", "{shown}: nada que corregir"),
        ("{shown}: {n} fix(es) to apply", "{shown}: {n} corrección(es) por aplicar"),
        ("{shown}: {n} fix(es) applied", "{shown}: {n} corrección(es) aplicada(s)"),
        ("; {errors} error(s) and {warnings} warning(s) left: `rythme check {shown}`", "; quedan {errors} error(es) y {warnings} advertencia(s): `rythme check {shown}`"),
        ("Add `use {stem}`", "Añadir `use {stem}`"),
        // src/mcp.rs: the server for AI assistants
        ("`rythme mcp` takes no argument, not `{bad}`", "`rythme mcp` no admite argumentos, y no `{bad}`"),
        (
            r#"rythme mcp: a Model Context Protocol server for AI assistants, on the standard input and output.
Its tools run (in a sandbox), check, test, format and fix Rythme code, and explain errors and functions.
Cursor and others: see the manual, section 7.10."#,
            r#"rythme mcp: un servidor Model Context Protocol para asistentes de IA, en la entrada y la salida estándar.
Sus herramientas ejecutan (en un entorno aislado), verifican, prueban, formatean y corrigen código Rythme, y explican errores y funciones.
Cursor y otros: consulta el manual, sección 7.10."#,
        ),
        ("the program was stopped after {seconds} seconds: it may never end (a recursion without a base case?)", "el programa se detuvo después de {seconds} segundos: puede que no termine nunca (¿una recursión sin caso base?)"),
        ("the program was stopped: it took more than {mb} MB of memory", "el programa se detuvo: ocupaba más de {mb} MB de memoria"),
        // crates/rythme-syntax/src/fix.rs, crates/rythme-syntax/src/suggest.rs: habits from other languages
        ("to add up a list, write `sum(xs)`; to combine its elements, `fold(xs 0 fn(acc x) = acc + x)`", "para sumar una lista, escribe `sum(xs)`; para combinar sus elementos, `fold(xs 0 fn(acc x) = acc + x)`"),
        ("a part of a list or a text is taken with a function: `slice(xs 1 3)`, `drop(xs 1)` (all but the first), `take(xs 2)` (the first two)", "una parte de una lista o de un texto se toma con una función: `slice(xs 1 3)`, `drop(xs 1)` (todo menos el primero), `take(xs 2)` (los dos primeros)"),
        ("the fields of a record are written with `:`: `{{{field}: value}}`", "los campos de un registro se escriben con `:`: `{{{field}: valor}}`"),
        ("Rythme has no named arguments (`name=value`): give the values in order, like `round(x 2)` (`rythme help NAME` shows the order)", "Rythme no tiene argumentos con nombre (`nombre=valor`): da los valores en orden, como `round(x 2)` (`rythme help NOMBRE` muestra el orden)"),
        ("to choose how a value is written in a text, use a function: `{new}`", "para elegir cómo se escribe un valor en un texto, usa una función: `{new}`"),
        ("the functions of numbers are built in: write `sqrt(x)`, `abs(x)`, `floor(x)`, `pi`... without `Math.`", "las funciones de los números están integradas: escribe `sqrt(x)`, `abs(x)`, `floor(x)`, `pi`... sin `Math.`"),
        ("Rythme has no generators: build the whole list (`map`, `filter`, `1..n`), or give a function to call", "Rythme no tiene generadores: construye toda la lista (`map`, `filter`, `1..n`), o pasa una función a la que llamar"),
        // crates/rythme-vm/src/builtins/ml.rs: vectors, matrices, statistics, chance
        (
            "`{f}` expects a list of numbers as argument {pos}, but its element {k} is {got}",
            "`{f}` espera una lista de números como argumento {pos}, pero su elemento {k} es {got}",
        ),
        (
            "a text is not a number: `parse_float(text)` reads one",
            "un texto no es un número: `parse_float(texto)` lee uno",
        ),
        (
            "`{f}` expects a matrix (a list of rows, each a list of numbers) as argument {pos}, but its row {r} is {got}",
            "`{f}` espera una matriz (una lista de filas, cada una una lista de números) como argumento {pos}, pero su fila {r} es {got}",
        ),
        (
            "a matrix of 2 rows and 3 columns: [[1 2 3] [4 5 6]]",
            "una matriz de 2 filas y 3 columnas: [[1 2 3] [4 5 6]]",
        ),
        (
            "`{f}`: argument {pos} is not a matrix: its row 0 has {cols} number(s), but its row {r} has {n}",
            "`{f}`: el argumento {pos} no es una matriz: su fila 0 tiene {cols} número(s), pero su fila {r} tiene {n}",
        ),
        ("every row of a matrix has the same length", "todas las filas de una matriz tienen la misma longitud"),
        (
            "`{f}` expects a matrix of numbers as argument {pos}, but its row {r} holds {got} at position {k}",
            "`{f}` espera una matriz de números como argumento {pos}, pero su fila {r} contiene {got} en la posición {k}",
        ),
        ("a vector of {n} number(s)", "un vector de {n} número(s)"),
        ("a {n}×{c} matrix", "una matriz {n}×{c}"),
        ("a list of {n} element(s)", "una lista de {n} elemento(s)"),
        (
            "`{f}` needs two values of the same shape, but got {a} and {b}",
            "`{f}` necesita dos valores de la misma forma, pero recibió {a} y {b}",
        ),
        (
            "`shape(x)` gives the shape of a vector or a matrix: [3] or [2 3]",
            "`shape(x)` da la forma de un vector o de una matriz: [3] o [2 3]",
        ),
        (
            "`{f}`: these lists are nested more than {MAX_NESTING} levels deep: they are not a vector nor a matrix",
            "`{f}`: estas listas están anidadas en más de {MAX_NESTING} niveles: no son ni un vector ni una matriz",
        ),
        (
            "`{f}` works on vectors and matrices of numbers, but found {got} in them",
            "`{f}` trabaja con vectores y matrices de números, pero encontró {got} en ellos",
        ),
        (
            "`{f}` needs two vectors of the same length, but got a vector of {n} number(s) and a vector of {m}",
            "`{f}` necesita dos vectores de la misma longitud, pero recibió un vector de {n} número(s) y un vector de {m}",
        ),
        (
            "`zip_with` needs two lists of the same length, but got {n} and {m} element(s)",
            "`zip_with` necesita dos listas de la misma longitud, pero recibió {n} y {m} elemento(s)",
        ),
        ("a {r}×{c} matrix", "una matriz {r}×{c}"),
        ("a vector of {nr} number(s)", "un vector de {nr} número(s)"),
        ("a {nr}×{nc} matrix", "una matriz {nr}×{nc}"),
        (
            "`matmul` cannot multiply {first} by {second}: the first one has {c} column(s), so the second one needs {c} row(s), not {nr}",
            "`matmul` no puede multiplicar {first} por {second}: la matriz de la izquierda tiene {c} columna(s), así que la derecha necesita {c} fila(s), no {nr}",
        ),
        (
            "`shape(x)` gives the shape of each one; `transpose(m)` swaps rows and columns",
            "`shape(x)` da la forma de cada uno; `transpose(m)` intercambia filas y columnas",
        ),
        (
            "`matmul`: these matrices are too large to multiply here (more than {} multiplications)",
            "`matmul`: estas matrices son demasiado grandes para multiplicarlas aquí (más de {} multiplicaciones)",
        ),
        (
            "`shape`: the elements of this list do not all have the same shape: element 0 is {a}, element {i} is {b}",
            "`shape`: los elementos de esta lista no tienen todos la misma forma: el elemento 0 es {a}, el elemento {i} es {b}",
        ),
        ("`{f}` of an empty list", "`{f}` de una lista vacía"),
        (
            "`percentile` needs a percentage from 0 to 100, not {p}",
            "`percentile` necesita un porcentaje de 0 a 100, no {p}",
        ),
        (
            "`random_normal` needs a standard deviation of 0 or more, not {sd}",
            "`random_normal` necesita una desviación típica de 0 o más, no {sd}",
        ),
        (
            "`random_choice_weighted` needs one weight per element: {n} element(s), but {m} weight(s)",
            "`random_choice_weighted` necesita un peso por elemento: {n} elemento(s), pero {m} peso(s)",
        ),
        (
            "`random_choice_weighted`: the weight {i} is {w}; a weight is a number of 0 or more",
            "`random_choice_weighted`: el peso {i} vale {w}; un peso es un número de 0 o más",
        ),
        (
            "`random_choice_weighted` needs at least one weight above 0",
            "`random_choice_weighted` necesita al menos un peso mayor que 0",
        ),
        (
            "`train_test_split` needs a share from 0 to 1 for the training part (like 0.8), not {ratio}",
            "`train_test_split` necesita una proporción de 0 a 1 para la parte de entrenamiento (como 0.8), no {ratio}",
        ),
        (
            "Machine learning: vectors, matrices, statistics",
            "Aprendizaje automático: vectores, matrices, estadística",
        ),
        (
            "Hyperbolic tangent: a smooth step from -1 to 1, used as the activation of neurons.",
            "Tangente hiperbólica: un escalón suave de -1 a 1, usado como activación de las neuronas.",
        ),
        (
            "The logistic function 1 / (1 + e^-x): a smooth step from 0 to 1, read as a probability. Its slope is `sigmoid(x) * (1 - sigmoid(x))`.",
            "La función logística 1 / (1 + e^-x): un escalón suave de 0 a 1, que se lee como una probabilidad. Su pendiente es `sigmoid(x) * (1 - sigmoid(x))`.",
        ),
        (
            "The rectifier: x when it is positive, 0.0 otherwise. The usual activation of deep networks.",
            "El rectificador: x cuando es positivo, 0.0 si no. La activación habitual de las redes profundas.",
        ),
        (
            "Dot product of two vectors (lists of numbers) of the same length: the sum of the products of their numbers, one by one.",
            "Producto escalar de dos vectores (listas de números) de la misma longitud: la suma de los productos de sus números, uno a uno.",
        ),
        (
            "Length of a vector: the square root of the sum of the squares of its numbers.",
            "Longitud de un vector: la raíz cuadrada de la suma de los cuadrados de sus números.",
        ),
        (
            "Adds two vectors, or two matrices, of the same shape, number by number.",
            "Suma dos vectores, o dos matrices, de la misma forma, número a número.",
        ),
        (
            "Subtracts two vectors, or two matrices, of the same shape, number by number.",
            "Resta dos vectores, o dos matrices, de la misma forma, número a número.",
        ),
        (
            "Multiplies two vectors, or two matrices, of the same shape, number by number (not the product of matrices: that is `matmul`).",
            "Multiplica dos vectores, o dos matrices, de la misma forma, número a número (no es el producto de matrices: ese es `matmul`).",
        ),
        (
            "Multiplies every number of a vector, or of a matrix, by the number k.",
            "Multiplica cada número de un vector, o de una matriz, por el número k.",
        ),
        (
            "Calls f with the elements of two lists of the same length, one pair at a time, and gives the list of the results.",
            "Llama a f con los elementos de dos listas de la misma longitud, un par cada vez, y da la lista de los resultados.",
        ),
        ("Product of two matrices (lists of rows): a matrix of r rows and n columns times a matrix of n rows and c columns gives r rows and c columns. With a vector as `b`, gives a vector. The result is always made of Floats.", "Producto de dos matrices (listas de filas): una matriz de r filas y n columnas por una matriz de n filas y c columnas da r filas y c columnas. Con un vector como `b`, da un vector. El resultado siempre está hecho de Floats."),
        ("Swaps the rows and the columns of a matrix of numbers. The result is always made of Floats.", "Intercambia las filas y las columnas de una matriz de números. El resultado siempre está hecho de Floats."),
        (
            "A vector of `rows` zeros, or with `columns`, a matrix full of zeros.",
            "Un vector de `rows` ceros, o con `columns`, una matriz llena de ceros.",
        ),
        (
            "A vector of `rows` ones, or with `columns`, a matrix full of ones.",
            "Un vector de `rows` unos, o con `columns`, una matriz llena de unos.",
        ),
        (
            "The identity matrix of n rows and n columns: ones on the diagonal, zeros elsewhere.",
            "La matriz identidad de n filas y n columnas: unos en la diagonal, ceros en el resto.",
        ),
        (
            "The shape of a vector or a matrix (of lists nested in lists): its length at each level, `[3]` for a vector of 3 numbers, `[2 3]` for 2 rows of 3 numbers.",
            "La forma de un vector o de una matriz (de listas anidadas en listas): su longitud en cada nivel, `[3]` para un vector de 3 números, `[2 3]` para 2 filas de 3 números.",
        ),
        (
            "A summary of a list of numbers, as a record: `count`, `mean` (the average), `median` (the middle value), `std_dev`, `min` and `max`. `stats(xs).mean` is the mean.",
            "Un resumen de una lista de números, como registro: `count`, `mean` (la media), `median` (el valor del medio), `std_dev`, `min` y `max`. `stats(xs).mean` es la media.",
        ),
        (
            "The variance of a list of numbers: the mean of the squares of their distances to their mean (of the whole population: divided by n).",
            "La varianza de una lista de números: la media de los cuadrados de sus distancias a su media (de toda la población: dividida por n).",
        ),
        (
            "The number below which p percent of the numbers of the list are (p from 0 to 100), between the two closest ones when needed. `percentile(xs 50)` is the median, the middle value.",
            "El número por debajo del cual está el p por ciento de los números de la lista (p de 0 a 100), entre los dos más cercanos si hace falta. `percentile(xs 50)` es la mediana, el valor del medio.",
        ),
        (
            "The position of the largest number of a list (the first one if several are equal).",
            "La posición del número más grande de una lista (el primero si varios son iguales).",
        ),
        (
            "The position of the smallest number of a list (the first one if several are equal).",
            "La posición del número más pequeño de una lista (el primero si varios son iguales).",
        ),
        (
            "Turns a list of scores into probabilities: each one becomes e^x divided by the sum of them all, so that they are between 0 and 1 and add up to 1, the largest score keeping the largest share.",
            "Convierte una lista de puntuaciones en probabilidades: cada una se vuelve e^x dividido por la suma de todas, de modo que estén entre 0 y 1 y sumen 1, y la mayor puntuación conserve la mayor parte.",
        ),
        (
            "Rescales a list of numbers from 0.0 (the smallest) to 1.0 (the largest), keeping their proportions. When they are all equal, gives zeros.",
            "Reescala una lista de números de 0.0 (el más pequeño) a 1.0 (el más grande), manteniendo sus proporciones. Cuando son todos iguales, da ceros.",
        ),
        (
            "A random decimal number drawn from the normal distribution (the bell curve) of this mean and standard deviation. Follows `random_seed`.",
            "Un número decimal al azar, sacado de la distribución normal (la campana) con esta media y esta desviación típica. Sigue a `random_seed`.",
        ),
        (
            "An element of the list chosen at random, each one with a chance in proportion to its weight (numbers of 0 or more, one per element). Follows `random_seed`.",
            "Un elemento de la lista elegido al azar, cada uno con una probabilidad proporcional a su peso (números de 0 o más, uno por elemento). Sigue a `random_seed`.",
        ),
        (
            "Shuffles a list, then cuts it in two: a record `{train test}`, where `train` holds this share of the elements (0.8: 80 percent) and `test` the rest. To learn on some examples and check on others. Follows `random_seed`.",
            "Mezcla una lista y luego la corta en dos: un registro `{train test}`, donde `train` contiene esta proporción de los elementos (0.8: el 80 por ciento) y `test` el resto. Para aprender con unos ejemplos y comprobar con otros. Sigue a `random_seed`.",
        ),
        // crates/rythme-vm/src/builtins/grad.rs: slopes
        (
            "the function given to `{f}` must return a number, but it returned {got}",
            "la función dada a `{f}` debe devolver un número, pero devolvió {got}",
        ),
        (
            "The slope of the function f at x (its derivative), computed from f(x + h) and f(x - h) for a tiny h: precise to about 9 significant digits for a smooth function. f takes one number and gives one.",
            "La pendiente de la función f en x (su derivada), calculada a partir de f(x + h) y f(x - h) para un h diminuto: precisa a unas 9 cifras significativas para una función suave. f toma un número y da uno.",
        ),
        (
            "The gradient of f at the point xs: the list of the slopes of f along each number of xs (see `derivative`). f takes a list of numbers and gives one number. Going against it lowers f: the heart of gradient descent.",
            "El gradiente de f en el punto xs: la lista de las pendientes de f según cada número de xs (ver `derivative`). f toma una lista de números y da un número. Ir en sentido contrario hace bajar f: el corazón del descenso de gradiente.",
        ),
        // crates/rythme-vm/src/builtins/plot.rs: charts as text
        (
            "`{f}` has nothing to draw: the list is empty, or holds no finite number",
            "`{f}` no tiene nada que dibujar: la lista está vacía, o no contiene ningún número finito",
        ),
        ("`histogram` draws at most 100 bars, not {bins}", "`histogram` dibuja como mucho 100 barras, no {bins}"),
        (
            "Draws the points (x, y) as a chart in text, 50 columns wide and 11 lines high, with the smallest and largest values on the axes; with one list, draws its numbers at the positions 0, 1, 2... Gives a text: `print(plot(losses))`.",
            "Dibuja los puntos (x, y) como un gráfico de texto, de 50 columnas de ancho y 11 líneas de alto, con los valores más pequeños y más grandes en los ejes; con una sola lista, dibuja sus números en las posiciones 0, 1, 2... Da un texto: `print(plot(perdidas))`.",
        ),
        (
            "Counts how many numbers fall in each of `bars` intervals of the same width (10 if not given) and draws them as horizontal bars of text, with the interval and the count of each. Gives a text: `print(histogram(heights))`.",
            "Cuenta cuántos números caen en cada uno de los `bars` intervalos de igual anchura (10 si no se indica) y los dibuja como barras horizontales de texto, con el intervalo y la cuenta de cada una. Da un texto: `print(histogram(alturas))`.",
        ),
        // crates/rythme-vm/src/builtins/http.rs: HTTP requests
        (
            "`{f}`: the names and the values of the headers are texts, not {got}",
            "`{f}`: los nombres y los valores de las cabeceras son textos, no {got}",
        ),
        (
            r#"for example: {{"content-type": "application/json" "x-api-key": key}}"#,
            r#"por ejemplo: {{"content-type": "application/json" "x-api-key": clave}}"#,
        ),
        (
            "`{f}` is not available in the browser: the playground cannot make requests. Run the program on your computer: rythme file.ry",
            "`{f}` no está disponible en el navegador: el playground no puede hacer peticiones. Ejecuta el programa en tu ordenador: rythme archivo.ry",
        ),
        (
            r#"a web address starts with http:// or https://, not "{url}""#,
            r#"una dirección web empieza por http:// o https://, no "{url}""#,
        ),
        (
            "an address or a header cannot hold a line break or a control character, and a header name is a word without `:` or space",
            "una dirección o una cabecera no puede contener un salto de línea ni un carácter de control, y el nombre de una cabecera es una palabra sin `:` ni espacio",
        ),
        ("the server answered {code}: {shown}{more}", "el servidor respondió {code}: {shown}{more}"),
        (
            "`{f}` needs the program `curl`, which comes with Windows 10, macOS and most Linux systems: install it (on Debian or Ubuntu: sudo apt install curl)",
            "`{f}` necesita el programa `curl`, que viene con Windows 10, macOS y la mayoría de los sistemas Linux: instálalo (en Debian o Ubuntu: sudo apt install curl)",
        ),
        (
            "server not found: {host} (no connection to the Internet, or a mistake in the address?)",
            "servidor no encontrado: {host} (¿sin conexión a Internet, o un error en la dirección?)",
        ),
        ("could not connect to {host}: {said}", "no se pudo conectar con {host}: {said}"),
        ("no answer from {host} in time (30 seconds)", "sin respuesta de {host} a tiempo (30 segundos)"),
        (
            "the secure connection (TLS) to {host} failed: {said}",
            "la conexión segura (TLS) con {host} falló: {said}",
        ),
        ("the request to {host} failed: {said}", "la petición a {host} falló: {said}"),
        ("The web: HTTP requests and servers", "La web: peticiones y servidores HTTP"),
        (
            r#"Fetches a web address (http:// or https://): `Ok(text of the answer)`, or `Err(message)` when there is no network, the address is wrong, the server answers with an error (404...) or does not answer within 30 seconds. `headers` is a record of texts, like `{"accept": "application/json"}`. Uses the program curl; not available in the playground."#,
            r#"Obtiene una dirección web (http:// o https://): `Ok(texto de la respuesta)`, o `Err(mensaje)` cuando no hay red, la dirección está mal, el servidor responde con un error (404...) o no responde en 30 segundos. `headers` es un registro de textos, como `{"accept": "application/json"}`. Usa el programa curl; no está disponible en el playground."#,
        ),
        (
            r#"Sends a text (often JSON, made with `to_json`) to a web address and gives `Ok(text of the answer)` or `Err(message)`, like `http_get`. To call a web service or a language model: `http_post(url to_json(request) {"content-type": "application/json"})`. Keep keys out of your code: read them with `env`."#,
            r#"Envía un texto (a menudo JSON, hecho con `to_json`) a una dirección web y da `Ok(texto de la respuesta)` o `Err(mensaje)`, como `http_get`. Para llamar a un servicio web o a un modelo de lenguaje: `http_post(url to_json(peticion) {"content-type": "application/json"})`. Deja las claves fuera de tu código: léelas con `env`."#,
        ),
        ("The result of a task: the call of an `async fn` starts the function and gives a Task at once; `await` waits until it is done and gives what it returned (an error in the task stops the program here). Tasks run at the same time, on other cores: start several, then await them. A task can be awaited again: it gives the same result.", "El resultado de una tarea: la llamada de una `async fn` inicia la función y da enseguida una Task; `await` espera a que termine y da lo que devolvió (un error en la tarea detiene el programa aquí). Las tareas se ejecutan al mismo tiempo, en otros núcleos: inicia varias y luego espéralas. Una tarea se puede esperar de nuevo: da el mismo resultado."),
        ("The results of a list of tasks (calls of `async fn`), in the order of the list, once all are done: the tasks run at the same time, so the whole takes about as long as the slowest one.", "Los resultados de una lista de tareas (llamadas de `async fn`), en el orden de la lista, una vez terminadas todas: las tareas se ejecutan al mismo tiempo, así que el conjunto tarda más o menos lo que la más lenta."),
        ("Waits for a task, but no longer than this number of seconds: `Ok(result)`, or `Err(message)` when the task is not finished in time; it is then cancelled. An error in the task stops the program here, like `await`.", "Espera una tarea, pero no más que este número de segundos: `Ok(resultado)`, o `Err(mensaje)` cuando la tarea no ha terminado a tiempo; entonces se cancela. Un error en la tarea detiene el programa aquí, como `await`."),
        ("The result of the first task of a list that is finished; the others are cancelled. To ask the same thing to several servers and keep the quickest answer. When several are finished, the first in the list.", "El resultado de la primera tarea terminada de una lista; las demás se cancelan. Para pedir lo mismo a varios servidores y quedarse con la respuesta más rápida. Cuando varias han terminado, la primera de la lista."),
        ("Asks a task to stop, with the tasks it started: it stops at its next call or turn of a loop, and what it waits for (`sleep`, a request, a program) is stopped at once. Nothing happens when it is finished. A cancelled task has no result: `await` on it is an error, `await_for` gives an `Err`.", "Pide a una tarea que se detenga, con las tareas que ha lanzado: se detiene en su próxima llamada o vuelta de bucle, y lo que espera (`sleep`, una petición, un programa) se detiene enseguida. No pasa nada si ya ha terminado. Una tarea cancelada no tiene resultado: `await` es entonces un error, `await_for` da un `Err`."),
        // docs/exercises: the exercises about artificial intelligence (31 to 36)
        ("31-vectors", "31-vectores"),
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
            r#"# Ejercicio 31 · Puntos como vectores  ★☆☆
#
# En aprendizaje automático, un ejemplo es una lista de números: un vector.
# Las funciones integradas `vector_add`, `vector_sub`, `vector_scale`, `dot`
# y `norm` trabajan con ellos, y siempre dan Floats.
#   vector_sub([5 5] [1 2])     # [4.0 3.0]
#   norm([3 4])                   # 5.0
#
# Enunciado
#   - `distance(a b)`: la distancia entre los puntos a y b (la longitud del
#     vector que va de uno a otro);
#   - `punto_medio(a b)`: el punto a medio camino entre a y b;
#   - `el_mas_cercano(puntos p)`: el punto de la lista más cercano a p.
#
# Pistas
#   1. `distance` es la `norm` de una diferencia.
#   2. A medio camino: suma los dos puntos y multiplica por 0.5.
#   3. `min_by(lista f)` da el elemento para el que f es el más pequeño.
#
# Comprueba tu trabajo:  rythme exercise check 31-vectores.ry
#                    o:  rythme test 31-vectores.ry

fn distance(a b) = fail("por hacer")

fn punto_medio(a b) = fail("por hacer")

fn el_mas_cercano(puntos p) = fail("por hacer")

# --- Pruebas (no las cambies) ---

test "distancia"
  assert_eq(distance([0 0] [3 4]) 5.0)
  assert_eq(distance([1 1 1] [1 1 1]) 0.0)
end

test "punto medio"
  assert_eq(punto_medio([0 0] [4 2]) [2.0 1.0])
  assert_eq(punto_medio([-1 3] [1 3]) [0.0 3.0])
end

test "el más cercano"
  assert_eq(el_mas_cercano([[0 0] [5 5] [9 1]] [6 4]) [5 5])
  assert_eq(el_mas_cercano([[2 2]] [100 -100]) [2 2])
end
"#,
        ),
        ("32-statistics", "32-estadistica"),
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
            r#"# Ejercicio 32 · Estadística sobre datos  ★★☆
#
# Antes de aprender de los datos, hay que mirarlos. `stats(xs)` da un
# registro con la cantidad, la media, la mediana, la desviación típica, el
# mínimo y el máximo:
#   stats([2 4 4 4 5 5 7 9]).mean       # 5.0
#   stats([2 4 4 4 5 5 7 9]).std_dev    # 2.0
#
# Enunciado
#   - `estandarizar(xs)`: cada número se convierte en su distancia a la
#     media, contada en desviaciones típicas: (x - media) / desviación;
#   - `atipicos(xs)`: los números a más de 2 desviaciones típicas de la
#     media, en su orden;
#   - `exactitud(predicciones respuestas)`: la proporción (de 0.0 a 1.0)
#     de predicciones iguales a la respuesta en la misma posición.
#
# Pistas
#   1. Calcula `stats(xs)` una vez, dale un nombre, y luego `map`.
#   2. `abs` da la distancia sea cual sea el lado.
#   3. `zip(a b)` empareja los elementos; `count` cuenta los aciertos.
#
# Comprueba tu trabajo:  rythme exercise check 32-estadistica.ry
#                    o:  rythme test 32-estadistica.ry

fn estandarizar(xs) = fail("por hacer")

fn atipicos(xs) = fail("por hacer")

fn exactitud(predicciones respuestas) = fail("por hacer")

# --- Pruebas (no las cambies) ---

test "estandarizar"
  assert_eq(estandarizar([2 4 4 4 5 5 7 9]) [-1.5 -0.5 -0.5 -0.5 0.0 0.0 1.0 2.0])
end

test "valores atípicos"
  assert_eq(atipicos([10 11 9 10 10 12 10 9 11 10 50]) [50])
  assert_eq(atipicos([1 2 3]) [])
end

test "exactitud"
  assert_eq(exactitud(["gato" "perro" "gato" "gato"] ["gato" "perro" "perro" "gato"]) 0.75)
  assert_eq(exactitud([1 0] [0 1]) 0.0)
end
"#,
        ),
        ("33-neurons", "33-neuronas"),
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
            r#"# Ejercicio 33 · Una neurona artificial  ★★☆
#
# Una neurona multiplica cada entrada por un peso, las suma con un sesgo, y
# pasa la suma por una función de activación como `sigmoid`, que da un
# número entre 0 y 1.
#   sigmoid(0)                     # 0.5
#   dot([1 2] [3 4])            # 11.0
#
# Enunciado
#   - `neurona(pesos sesgo entradas)`: sigmoid(pesos · entradas + sesgo);
#   - `se_activa(pesos sesgo entradas)`: true cuando la neurona da 0.5 o
#     más;
#   - `capa(matriz sesgos entradas)`: una capa de neuronas, una por fila
#     de la matriz (sus pesos) y por sesgo: la lista de sus salidas.
#
# Pistas
#   1. `dot` da la suma ponderada.
#   2. `matmul(matriz entradas)` calcula de una vez todas las sumas
#      ponderadas de una capa; `vector_add` suma los sesgos; `map` aplica
#      `sigmoid`.
#
# Comprueba tu trabajo:  rythme exercise check 33-neuronas.ry
#                    o:  rythme test 33-neuronas.ry

fn neurona(pesos sesgo entradas) = fail("por hacer")

fn se_activa(pesos sesgo entradas) = fail("por hacer")

fn capa(matriz sesgos entradas) = fail("por hacer")

# --- Pruebas (no las cambies) ---

test "neurona"
  assert_eq(neurona([1 -1] 0 [2 2]) 0.5)
  assert_eq(round(neurona([2 1] -1 [1 1]) 3) 0.881)
end

test "una neurona que calcula Y"
  assert(se_activa([10 10] -15 [1 1]))
  assert(not se_activa([10 10] -15 [1 0]))
  assert(not se_activa([10 10] -15 [0 0]))
end

test "capa"
  salidas = capa([[1 -1] [1 1]] [0 1] [2 2])
  assert_eq(map(salidas fn(x) = round(x 3)) [0.5 0.993])
end
"#,
        ),
        ("34-gradient-descent", "34-descenso-de-gradiente"),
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
            r#"# Ejercicio 34 · Bajar por la pendiente  ★★☆
#
# Un modelo aprende haciendo más pequeño su error: sigue la pendiente del
# error hacia abajo, un pequeño paso cada vez. Es el descenso de gradiente.
#   derivative(fn(x) = x * x 3)                      # 6.0, la pendiente en 3
#   gradient(fn([x y]) = x * x + y * y [1 2])      # [2.0 4.0]
#
# Enunciado
#   - `paso(f x tasa)`: un paso hacia abajo desde x:
#     x - tasa × (pendiente de f en x);
#   - `descender(f x tasa pasos)`: tantos pasos desde x, uno tras otro;
#     el punto al que se llega;
#   - `descender_todo(f xs tasa pasos)`: lo mismo con varios números:
#     cada paso da xs - tasa × (gradiente de f en xs).
#
# Pistas
#   1. `descender` se llama a sí misma con un paso menos, hasta 0 (o usa
#      `fold` sobre `1..pasos`).
#   2. `vector_sub` y `vector_scale` trabajan con la lista de números.
#
# Comprueba tu trabajo:  rythme exercise check 34-descenso-de-gradiente.ry
#                    o:  rythme test 34-descenso-de-gradiente.ry

fn paso(f x tasa) = fail("por hacer")

fn descender(f x tasa pasos) = fail("por hacer")

fn descender_todo(f xs tasa pasos) = fail("por hacer")

# --- Pruebas (no las cambies) ---

fn parabola(x) = (x - 3) ** 2

test "un paso"
  assert_eq(paso(parabola 0 0.5) 3.0)
  assert_eq(paso(parabola 1 0.25) 2.0)
end

test "hasta el fondo"
  assert_eq(round(descender(parabola 0 0.1 100) 4) 3.0)
  assert_eq(descender(parabola 10 0.1 0) 10)
end

test "varios números"
  cuenco = fn([x y]) = (x - 1) ** 2 + (y + 2) ** 2
  assert_eq(map(descender_todo(cuenco [0 0] 0.1 100) fn(v) = round(v 4)) [1.0 -2.0])
end
"#,
        ),
        ("35-nearest-neighbours", "35-vecinos-mas-cercanos"),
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
            r#"# Ejercicio 35 · Los vecinos más cercanos  ★★★
#
# Para adivinar la etiqueta de un punto nuevo, mira los k ejemplos conocidos
# más cercanos, y toma la etiqueta que tiene la mayoría. Cada ejemplo es un
# registro:
#   {punto: [1.0 2.0] etiqueta: "rojo"}
#
# Enunciado
#   - `vecinos(ejemplos punto k)`: los k ejemplos más cercanos al punto,
#     del más cercano al menos cercano;
#   - `mayoria(etiquetas)`: la etiqueta que más se repite (la primera en
#     llegar a esa cantidad, en el orden de la lista, en caso de empate);
#   - `clasificar(ejemplos punto k)`: la etiqueta que tiene la mayoría de
#     los k vecinos más cercanos.
#
# Pistas
#   1. `sort_by` con la distancia (`norm(vector_sub(a b))`), y luego `take`.
#   2. `count(etiquetas fn(l) = l == etiqueta)` cuenta una etiqueta;
#      `max_by` se queda con el primero de los mayores.
#
# Comprueba tu trabajo:  rythme exercise check 35-vecinos-mas-cercanos.ry
#                    o:  rythme test 35-vecinos-mas-cercanos.ry

fn vecinos(ejemplos punto k) = fail("por hacer")

fn mayoria(etiquetas) = fail("por hacer")

fn clasificar(ejemplos punto k) = fail("por hacer")

# --- Pruebas (no las cambies) ---

jardin = [
  {punto: [1 1] etiqueta: "rojo"}
  {punto: [1 2] etiqueta: "rojo"}
  {punto: [2 1] etiqueta: "rojo"}
  {punto: [8 8] etiqueta: "azul"}
  {punto: [9 8] etiqueta: "azul"}
  {punto: [5 5] etiqueta: "azul"}
]

test "vecinos"
  assert_eq(vecinos(jardin [0 0] 2) |> map(fn(e) = e.punto) [[1 1] [1 2]])
  assert_eq(len(vecinos(jardin [0 0] 10)) 6)
end

test "mayoría"
  assert_eq(mayoria(["a" "b" "b" "c"]) "b")
  assert_eq(mayoria(["x" "y"]) "x")
end

test "clasificar"
  assert_eq(clasificar(jardin [2 2] 3) "rojo")
  assert_eq(clasificar(jardin [7 7] 3) "azul")
  assert_eq(clasificar(jardin [4 4] 1) "azul")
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
            r#"# Ejercicio 36 · Jugar perfectamente: el minimax  ★★★
#
# Una partida de Nim: hay n cerillas en la mesa; cada jugador, por turnos,
# toma 1, 2 o 3, y quien toma la última cerilla gana. El minimax decide
# quién gana jugando perfectamente imaginando todas las jugadas: el jugador
# al que le toca gana si una de sus jugadas deja al otro en una posición
# perdedora.
#
# Enunciado
#   - `jugadas(n)`: las cantidades de cerillas que se pueden tomar (1, 2 o
#     3, pero no más de n);
#   - `gana(n)`: true cuando el jugador al que le toca puede ganar siempre
#     con n cerillas (sin cerillas, el jugador al que le toca ya perdió);
#   - `mejor_jugada(n)`: `Some(m)`, donde m es la jugada ganadora más
#     pequeña, o `None` cuando todas las jugadas pierden.
#
# Pistas
#   1. `filter(1..3 ...)` se queda con las jugadas permitidas.
#   2. `gana(n)`: ¿hay alguna jugada (`any`) tras la cual el otro jugador no
#      gana?
#   3. `find` da el primer elemento que sirve, como Option.
#
# Comprueba tu trabajo:  rythme exercise check 36-minimax.ry
#                    o:  rythme test 36-minimax.ry

fn jugadas(n) = fail("por hacer")

fn gana(n) = fail("por hacer")

fn mejor_jugada(n) = fail("por hacer")

# --- Pruebas (no las cambies) ---

test "jugadas"
  assert_eq(jugadas(10) [1 2 3])
  assert_eq(jugadas(2) [1 2])
  assert_eq(jugadas(0) [])
end

test "quién gana"
  assert_eq(map(0..8 gana) [false true true true false true true true false])
end

test "mejor jugada"
  assert_eq(mejor_jugada(5) Some(1))
  assert_eq(mejor_jugada(7) Some(3))
  assert_eq(mejor_jugada(8) None)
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
            r#"APRENDIZAJE AUTOMÁTICO E IA

Un vector es una lista de números, una matriz una lista de filas de la misma
longitud. Estas funciones nunca los cambian: dan listas nuevas, siempre de
Floats.

Vectores y matrices
  dot([1 2] [3 4])            # 11.0
  norm([3 4])                   # 5.0, la longitud
  vector_add(a b)  vector_sub(a b)  vector_mul(a b)   # número a número
  vector_scale([1 2] 3)        # [3.0 6.0]
  matmul(m n)  matmul(m v)     # producto de matrices, o matriz por vector
  transpose(m)  shape(m)  zeros(2 3)  ones(2)  identity_matrix(3)
  zip_with(xs ys f)            # f sobre los pares, para todo lo demás

Neuronas
  sigmoid(x)  tanh(x)  relu(x)   softmax(puntuaciones)   # en probabilidades

Estadística
  stats(xs)                      # {count mean median std_dev min max}
  variance(xs)  percentile(xs 90)  argmax(xs)  argmin(xs)
  normalize(xs)                  # de 0.0 (el más pequeño) a 1.0 (el más grande)

El azar, el mismo en cada ejecución tras random_seed(n)
  random_normal(0 1)  random_choice_weighted(xs pesos)
  train_test_split(ejemplos 0.8)    # {train test}

Pendientes, para el descenso de gradiente (diferencias centradas, unas 9 cifras)
  derivative(fn(x) = x * x 3)               # 6.0
  gradient(fn([x y]) = x * x + y [2 5])   # [4.0 1.0]

Gráficos de texto
  print(plot(perdidas))  print(plot(xs ys))  print(histogram(alturas))

La web y los modelos de lenguaje
  http_get(url)  http_post(url cuerpo cabeceras)   # Ok(texto) o Err(mensaje)
  http_request("PUT" url {body: "..."})        # cualquier método
  Deja las claves de API fuera del código: env("API_KEY").

Un error de forma nombra las dos formas ("no puede multiplicar una matriz
2×3 por una matriz 2×2"). Programas para leer: los ejemplos
linear_regression, perceptron, xor_network, kmeans, knn, naive_bayes, markov,
tictactoe, pathfinding y genetic; los ejercicios 31 a 36 (rythme exercise
list)."#,
        ),
        // Types with parameters: crates/rythme-vm/src/check/annot.rs, crates/rythme-vm/src/help.rs, src/lsp/features.rs, crates/rythme-syntax/src/parser.rs
        ("the type variable `{name}` appears twice in `{ty}`", "la variable de tipo `{name}` aparece dos veces en `{ty}`"),
        ("give each one its own letter: `type Pair(a b)`", "dale a cada una su propia letra: `type Par(a b)`"),
        ("`{name}` cannot be a type variable: a type variable is one lowercase letter", "`{name}` no puede ser una variable de tipo: una variable de tipo es una sola letra minúscula"),
        ("write one letter, like `{letter}`, here and in the fields", "escribe una letra, como `{letter}`, aquí y en los campos"),
        ("`{v}` is not a parameter of `{ty}`", "`{v}` no es un parámetro de `{ty}`"),
        ("not among `{header}`", "no está entre `{header}`"),
        ("add it to the parameters of the type: `type {with} = ...`", "añádela a los parámetros del tipo: `type {with} = ...`"),
        ("`{name}` takes {count} types: `{example}`", "`{name}` toma {count} tipos: `{example}`"),
        ("A whole number, as large as needed: `42`, `-7`.", "Un número entero, tan grande como haga falta: `42`, `-7`."),
        ("A decimal number: `3.14`, `2.0`.", "Un número decimal: `3.14`, `2.0`."),
        ("A text: `\"hello\"`.", "Un texto: `\"hola\"`."),
        ("`true` or `false`.", "`true` o `false`."),
        ("`()`: what a function gives when it gives nothing, like `print`.", "`()`: lo que da una función que no da nada, como `print`."),
        ("A value that is only its name: `:ok`, `:error`.", "Un valor que es solo su nombre: `:ok`, `:error`."),
        ("A list whose elements all have the type between parentheses; `List` alone: any list.", "Una lista cuyos elementos tienen todos el tipo entre paréntesis; `List` solo: cualquier lista."),
        ("A set of values of this type: `set([1 2])`.", "Un conjunto de valores de este tipo: `set([1 2])`."),
        ("A dictionary: keys of the first type, values of the second.", "Un diccionario: claves del primer tipo, valores del segundo."),
        ("`Some(value)` or `None`: a value that may be missing.", "`Some(valor)` o `None`: un valor que puede faltar."),
        ("`Ok(value)` or `Err(error)`: the result of what may fail.", "`Ok(valor)` o `Err(error)`: el resultado de lo que puede fallar."),
        ("Any record; `{{name: Text}}` is a record with at least these fields.", "Cualquier registro; `{{name: Text}}` es un registro con al menos estos campos."),
        ("Any function; `fn(Int) -> Int` is a function with these types.", "Cualquier función; `fn(Int) -> Int` es una función con estos tipos."),
        ("A type of Rythme: `rythme help types`", "Un tipo de Rythme: `rythme help types`"),
        ("type variable", "variable de tipo"),
        ("used file", "archivo usado"),
        ("a type variable, like `a`", "una variable de tipo, como `a`"),
        ("a type without parameters is written without parentheses: `type {name} = ...`", "un tipo sin parámetros se escribe sin paréntesis: `type {name} = ...`"),
        ("the parameters of a type are type variables, one lowercase letter each: `type Box(a) = Box(value: a)`", "los parámetros de un tipo son variables de tipo, de una letra minúscula cada una: `type Caja(a) = Caja(valor: a)`"),
        // src/index.rs, src/packages.rs, src/project.rs, src/manifest.rs, crates/rythme-vm/src/help.rs: the package index
        ("the address is empty", "la dirección está vacía"),
        ("`{a}` is not an address that Rythme accepts: no spaces, and no `-` at the start", "`{a}` no es una dirección que Rythme acepte: sin espacios, y sin `-` al principio"),
        ("Rythme downloads packages only with `https://`, `ssh://` or from this computer (`file://`), not with `{other}`", "Rythme solo descarga paquetes con `https://`, `ssh://` o desde este ordenador (`file://`), no con `{other}`"),
        ("`{a}` is not the address of a repository: write `https://...`, `ssh://...` or `file://...`", "`{a}` no es la dirección de un repositorio: escribe `https://...`, `ssh://...` o `file://...`"),
        ("there is no public registry of packages for now", "por ahora no hay un registro público de paquetes"),
        ("neither `rythme.toml` nor the variable RYTHME_REGISTRY chooses a registry", "ni `rythme.toml` ni la variable RYTHME_REGISTRY eligen un registro"),
        ("without a registry, a package comes from git or from a folder, in `rythme.toml`:\n[dependencies]\nmathlib = {{ git = \"https://github.com/someone/mathlib\", tag = \"v1.0.0\" }}\ntools = {{ path = \"../tools\" }}", "sin registro, un paquete viene de git o de una carpeta, en `rythme.toml`:\n[dependencies]\nmathlib = {{ git = \"https://github.com/someone/mathlib\", tag = \"v1.0.0\" }}\ntools = {{ path = \"../tools\" }}"),
        ("to use a registry, write `registry = \"https://packages.example.org\"` at the top of `rythme.toml`, with its address, or set the variable RYTHME_REGISTRY (see `rythme help packages`)", "para usar un registro, escribe `registry = \"https://packages.example.org\"` al principio de `rythme.toml`, con su dirección, o define la variable RYTHME_REGISTRY (consulta `rythme help packages`)"),
        ("set by `index` in `rythme.toml`", "dado por `index` en `rythme.toml`"),
        ("set by the variable RYTHME_INDEX", "dado por la variable RYTHME_INDEX"),
        ("`{url}` is not a package index: it has no folder `packages`", "`{url}` no es un índice de paquetes: no tiene carpeta `packages`"),
        ("an index holds one file per package, like `packages/mathlib.toml` (see `rythme help packages`)", "un índice tiene un archivo por paquete, como `packages/mathlib.toml` (consulta `rythme help packages`)"),
        ("an unknown day", "un día desconocido"),
        ("cannot update the package index from `{url}`: using the copy of {date}", "no se puede actualizar el índice de paquetes desde `{url}`: se usa la copia del {date}"),
        ("cannot download the package index from `{url}`", "no se puede descargar el índice de paquetes desde `{url}`"),
        ("check the connection to the network, or give another index with the variable RYTHME_INDEX (an address or a folder); dependencies from git or from a folder work without the index", "comprueba la conexión a la red, o indica otro índice con la variable RYTHME_INDEX (una dirección o una carpeta); las dependencias de git o de una carpeta funcionan sin el índice"),
        ("no package `{name}` in the package index", "ningún paquete `{name}` en el índice de paquetes"),
        ("`rythme search WORDS` finds packages by the words of their name and description", "`rythme search PALABRAS` encuentra paquetes por las palabras de su nombre y su descripción"),
        ("the index: {place}", "el índice: {place}"),
        ("{url} (copy of {date})", "{url} (copia del {date})"),
        ("{} (withdrawn)", "{} (retirada)"),
        ("none", "ninguna"),
        ("no version of `{name}` in the package index fits `{range}`", "ninguna versión de `{name}` del índice de paquetes cabe en `{range}`"),
        ("its versions: {}", "sus versiones: {}"),
        ("for the newest one, write `{name} = {{ version = \"^{v}\" }}`", "para la más reciente, escribe `{name} = {{ version = \"^{v}\" }}`"),
        ("every version of `{name}` was withdrawn", "todas las versiones de `{name}` se han retirado"),
        ("`{shown}` is too large for an entry of the package index", "`{shown}` es demasiado grande para una entrada del índice de paquetes"),
        ("`{key}` is a list of texts", "`{key}` es una lista de textos"),
        ("this entry of the package index is for `{found}`, but its file is named for `{name}`", "esta entrada del índice de paquetes es para `{found}`, pero su archivo lleva el nombre de `{name}`"),
        ("the entry of `{name}` has no `repository`", "la entrada de `{name}` no tiene `repository`"),
        ("the entry of `{name}` has no `{key}`", "la entrada de `{name}` no tiene `{key}`"),
        ("each version is written under `[[version]]`", "cada versión se escribe bajo `[[version]]`"),
        ("this version of `{name}` has no `{k}`", "esta versión de `{name}` no tiene `{k}`"),
        ("`{commit}` is not a full commit: 40 hexadecimal digits in lower case", "`{commit}` no es un commit completo: 40 dígitos hexadecimales en minúsculas"),
        ("`{checksum}` is not a checksum: `sha256:` and 64 hexadecimal digits, as `rythme publish` writes it", "`{checksum}` no es una suma de comprobación: `sha256:` y 64 dígitos hexadecimales, como la escribe `rythme publish`"),
        ("`{t}` is not a tag", "`{t}` no es un tag"),
        ("the version {v} is written twice", "la versión {v} está escrita dos veces"),
        ("the entry of `{name}` has no version", "la entrada de `{name}` no tiene ninguna versión"),
        ("expected `,` or `]` here", "se esperaba `,` o `]` aquí"),
        ("a list is written on one line: `[\"math\", \"vectors\"]`", "una lista se escribe en una línea: `[\"mates\", \"vectores\"]`"),
        ("like `{key} = {example}`", "como `{key} = {example}`"),
        ("write `\"^1.2.0\"` (1.2.0 or a newer compatible version, below 2.0.0), `\"~1.2.0\"` (1.2.x), `\"=1.2.0\"` (exactly this one) or `\">=1.2.0, <1.5.0\"`", "escribe `\"^1.2.0\"` (1.2.0 o una versión compatible más reciente, por debajo de 2.0.0), `\"~1.2.0\"` (1.2.x), `\"=1.2.0\"` (exactamente esta) o `\">=1.2.0, <1.5.0\"`"),
        ("for a version from the package index, write `{name} = {{ version = \"{v}\" }}`", "para una versión del índice de paquetes, escribe `{name} = {{ version = \"{v}\" }}`"),
        ("a dependency comes from the package index (`version`), from git (`git`) or from a folder (`path`): give only one", "una dependencia viene del índice de paquetes (`version`), de git (`git`) o de una carpeta (`path`): indica solo uno"),
        ("`{v}` is not a range of versions", "`{v}` no es un intervalo de versiones"),
        (
            r#"unknown option `{bad}` for `rythme {command}`
see `rythme help packages`"#,
            r#"opción desconocida `{bad}` para `rythme {command}`
consulta `rythme help packages`"#,
        ),
        ("{bad} file(s) of the package index could not be read", "no se pudo leer {bad} archivo(s) del índice de paquetes"),
        ("{n} package(s) in {place}", "{n} paquete(s) en {place}"),
        ("No package found for `{query}` in {place}", "No se encontró ningún paquete para `{query}` en {place}"),
        ("{n} package(s) found for `{query}` in {place}", "{n} paquete(s) encontrado(s) para `{query}` en {place}"),
        ("More about one: `rythme info {name}`; add it to a project: `rythme add {name}`", "Más sobre uno: `rythme info {name}`; añadirlo a un proyecto: `rythme add {name}`"),
        ("`rythme search --update{words}` searches the newest copy of the index", "`rythme search --update{words}` busca en la copia más reciente del índice"),
        ("which package? Example: rythme info mathlib", "¿qué paquete? Ejemplo: rythme info mathlib"),
        ("repository", "repositorio"),
        ("license", "licencia"),
        ("keywords", "palabras clave"),
        ("authors", "autores"),
        ("versions", "versiones"),
        ("  {v} was withdrawn: {}", "  {v} se retiró: {}"),
        ("Add it to a project: `rythme add {name}` (writes `{name} = {{ version = \"^{v}\" }}` in rythme.toml)", "Añadirlo a un proyecto: `rythme add {name}` (escribe `{name} = {{ version = \"^{v}\" }}` en rythme.toml)"),
        ("Every version of this package was withdrawn.", "Todas las versiones de este paquete se han retirado."),
        ("which package? Example: rythme add mathlib (or rythme add mathlib@1.2)", "¿qué paquete? Ejemplo: rythme add mathlib (o rythme add mathlib@1.2)"),
        ("cannot read `{}`: {e}", "no se puede leer `{}`: {e}"),
        ("`{range_text}` is not a range of versions", "`{range_text}` no es un intervalo de versiones"),
        ("`{name}` came from {from}: it now comes from the package index", "`{name}` venía de {from}: ahora viene del índice de paquetes"),
        ("`rythme.toml` was left as it was", "`rythme.toml` se dejó como estaba"),
        ("Added `{line}` to rythme.toml ({version})", "Añadido `{line}` a rythme.toml ({version})"),
        ("  use it with `use {name}/FILE` (see `rythme info {name}`)", "  úsalo con `use {name}/ARCHIVO` (consulta `rythme info {name}`)"),
        ("which entries? Example: rythme publish --verify packages/mathlib.toml", "¿qué entradas? Ejemplo: rythme publish --verify packages/mathlib.toml"),
        (
            r#"`rythme publish` takes no argument (`{a}`): it checks the package of the current folder
see `rythme help packages`"#,
            r#"`rythme publish` no recibe argumentos (`{a}`): comprueba el paquete de la carpeta actual
consulta `rythme help packages`"#,
        ),
        ("`rythme.toml` has no `{key}`", "`rythme.toml` no tiene `{key}`"),
        ("the package index shows it, and needs it", "el índice de paquetes lo muestra, y lo necesita"),
        ("add a line like `{example}` at the top", "añade una línea como `{example}` arriba"),
        ("Checking `{name}` {version} before it goes into the package index", "Comprobación de `{name}` {version} antes de que entre en el índice de paquetes"),
        ("`{version}` is not a version of semantic versioning", "`{version}` no es una versión del versionado semántico"),
        ("like `version = \"1.2.0\"`, without zeros at the start of a number", "como `version = \"1.2.0\"`, sin ceros al principio de un número"),
        ("description = \"What `{name}` is for, in one sentence\"", "description = \"Para qué sirve `{name}`, en una frase\""),
        ("the `description` is too long: one sentence, at most 200 characters", "la `description` es demasiado larga: una frase, como mucho 200 caracteres"),
        ("YOU", "TU-NOMBRE"),
        ("`{k}` is not a keyword: a word in lower case, at most 24 characters", "`{k}` no es una palabra clave: una palabra en minúsculas, como mucho 24 caracteres"),
        ("at most 5 keywords", "como mucho 5 palabras clave"),
        ("a published package cannot use a folder of this computer: `{dep_name}` comes from `{p}`", "un paquete publicado no puede usar una carpeta de este ordenador: `{dep_name}` viene de `{p}`"),
        ("publish `{dep_name}` too, then write `{dep_name} = {{ version = \"^...\" }}`", "publica también `{dep_name}`, y luego escribe `{dep_name} = {{ version = \"^...\" }}`"),
        ("`{name}` is not in a git repository", "`{name}` no está en un repositorio git"),
        ("the package index gives the commit of each version: a package is published from its git repository", "el índice de paquetes da el commit de cada versión: un paquete se publica desde su repositorio git"),
        ("`git init`, `git add .`, `git commit`, then push it to its `repository`", "`git init`, `git add .`, `git commit`, y luego súbelo a su `repository`"),
        ("`rythme.toml` must be at the root of its git repository", "`rythme.toml` debe estar en la raíz de su repositorio git"),
        ("the root of the repository: {top}", "la raíz del repositorio: {top}"),
        ("give the package a repository of its own", "dale al paquete un repositorio propio"),
        ("some changes are not committed", "algunos cambios no están confirmados (commit)"),
        ("for example: {}", "por ejemplo: {}"),
        ("commit them (`git add`, `git commit`), or set them aside, then tag the commit", "confírmalos (`git add`, `git commit`), o apártalos, y luego etiqueta el commit"),
        ("no tag `v{version}` for the version {version}", "ningún tag `v{version}` para la versión {version}"),
        ("tag the commit and push the tag: `git tag v{version}`, then `git push origin v{version}`", "etiqueta el commit y sube el tag: `git tag v{version}`, y luego `git push origin v{version}`"),
        ("the tag `{t}` is not the current commit", "el tag `{t}` no es el commit actual"),
        ("what is checked must be what is published", "lo que se comprueba debe ser lo que se publica"),
        ("publish from the tag (`git checkout {t}`), or move the tag to this commit (`git tag --force {t}`) before pushing it", "publica desde el tag (`git checkout {t}`), o mueve el tag a este commit (`git tag --force {t}`) antes de subirlo"),
        ("Running `rythme check`", "Ejecutando `rythme check`"),
        ("`rythme check` found errors", "`rythme check` encontró errores"),
        ("fix them first: a package must pass `rythme check`", "corrígelos primero: un paquete debe pasar `rythme check`"),
        ("Running `rythme test`", "Ejecutando `rythme test`"),
        ("`rythme test` failed", "`rythme test` falló"),
        ("fix them first: a package must pass its tests", "corrígelos primero: un paquete debe pasar sus pruebas"),
        ("the name `{name}` is already taken in the package index", "el nombre `{name}` ya está ocupado en el índice de paquetes"),
        ("by the repository {repo}", "por el repositorio {repo}"),
        ("choose another `name` for your package", "elige otro `name` para tu paquete"),
        ("the version {version} of `{name}` is already in the package index", "la versión {version} de `{name}` ya está en el índice de paquetes"),
        ("a published version never changes: raise `version` in `rythme.toml`, commit and tag again", "una versión publicada nunca cambia: aumenta `version` en `rythme.toml`, confirma y etiqueta de nuevo"),
        ("cannot read the package index `{url}`: it will check the name and the version itself", "no se puede leer el índice de paquetes `{url}`: él mismo comprobará el nombre y la versión"),
        ("the tag `{t}` is not in {repo}", "el tag `{t}` no está en {repo}"),
        ("push it: `git push origin {t}`", "súbelo: `git push origin {t}`"),
        ("the tag `{t}` of {repo} is not this commit", "el tag `{t}` de {repo} no es este commit"),
        ("push the tag again: `git push --force origin {t}`", "sube el tag otra vez: `git push --force origin {t}`"),
        ("cannot reach {repo} to check that the tag `{t}` is there", "no se puede acceder a {repo} para comprobar que el tag `{t}` está allí"),
        ("cannot read the files of the commit `{commit}`", "no se pueden leer los archivos del commit `{commit}`"),
        ("✓ `{name}` {version} is ready for the package index.", "✓ `{name}` {version} está listo para el índice de paquetes."),
        ("Rythme never publishes anything by itself: a version goes into the index with a pull request on its repository, {}.", "Rythme nunca publica nada por sí mismo: una versión entra en el índice con una pull request en su repositorio, {}."),
        ("1. Fork the repository of the index and clone your fork. Create the file {file} with:", "1. Haz un fork del repositorio del índice y clona tu fork. Crea el archivo {file} con:"),
        ("1. Fork the repository of the index and clone your fork. Add at the end of {file}:", "1. Haz un fork del repositorio del índice y clona tu fork. Añade al final de {file}:"),
        ("2. Commit it on a branch of your fork and push it:", "2. Confírmalo en una rama de tu fork y súbela:"),
        ("3. Open a pull request on {}: its checks run `rythme publish --verify {file}`, then a maintainer merges it.", "3. Abre una pull request en {}: sus comprobaciones ejecutan `rythme publish --verify {file}`, y luego un responsable la fusiona."),
        (
            r#"
{problems} problem(s) to fix before publishing: nothing was sent anywhere"#,
            r#"
{problems} problema(s) que corregir antes de publicar: no se envió nada a ningún sitio"#,
        ),
        ("`{f}` is not an entry of the index: `packages/NAME.toml`", "`{f}` no es una entrada del índice: `packages/NOMBRE.toml`"),
        ("✓ {f}: `{stem}`, {count} version(s) verified", "✓ {f}: `{stem}`, {count} versión(es) comprobada(s)"),
        ("✗ {f}", "✗ {f}"),
        ("{v}: the commit `{commit}` is not in `{url}`", "{v}: el commit `{commit}` no está en `{url}`"),
        ("{v}: the tag `{tag}` of `{url}` is not the commit `{commit}`", "{v}: el tag `{tag}` de `{url}` no es el commit `{commit}`"),
        ("{v}: the files of the commit do not have the checksum of the entry", "{v}: los archivos del commit no tienen la suma de comprobación de la entrada"),
        (
            r#"expected: {}
found:    {found}"#,
            r#"esperada:   {}
encontrada: {found}"#,
        ),
        ("`rythme publish` in the package, at its tag, writes the right one", "`rythme publish` en el paquete, en su tag, escribe la correcta"),
        ("{v}: the commit has no `rythme.toml` at its root", "{v}: el commit no tiene `rythme.toml` en su raíz"),
        ("{v}: the `rythme.toml` of the commit says `{found_name}` {found_version}", "{v}: el `rythme.toml` del commit dice `{found_name}` {found_version}"),
        ("{v}: the dependency `{dep_name}` is a folder of the computer of the author", "{v}: la dependencia `{dep_name}` es una carpeta del ordenador del autor"),
        ("the package index, version {range}", "el índice de paquetes, versión {range}"),
        ("the commit `{commit}` of `{name}` {version} does not exist in `{url}`", "el commit `{commit}` de `{name}` {version} no existe en `{url}`"),
        ("the package index gives this commit for this version", "el índice de paquetes da este commit para esta versión"),
        ("tell the authors of `{name}`: the history of their repository may have been rewritten", "avisa a los autores de `{name}`: puede que el historial de su repositorio se haya reescrito"),
        ("cannot read the files of `{name}` {version}", "no se pueden leer los archivos de `{name}` {version}"),
        ("the files of `{name}` {version} do not match the checksum of the package index", "los archivos de `{name}` {version} no coinciden con la suma de comprobación del índice de paquetes"),
        ("nothing was installed, and nothing of the package ran", "no se instaló nada, y no se ejecutó nada del paquete"),
        ("do not use this version; tell the maintainers of the package index", "no uses esta versión; avisa a los responsables del índice de paquetes"),
        ("Updating the dependencies of `{name}`", "Actualización de las dependencias de `{name}`"),
        ("{range} from the index, commit {short} ({how})", "{range} del índice, commit {short} ({how})"),
        ("the package index gives `{dep_name}` {wanted}, but its `rythme.toml` says `{found}` {version}", "el índice de paquetes da `{dep_name}` {wanted}, pero su `rythme.toml` dice `{found}` {version}"),
        ("tell the maintainers of the package index", "avisa a los responsables del índice de paquetes"),
        ("`rythme update` takes the names of dependencies, not `{bad}`: `rythme update` (all of them) or `rythme update mathlib`", "`rythme update` recibe nombres de dependencias, no `{bad}`: `rythme update` (todas) o `rythme update mathlib`"),
        ("`{a}` is not a dependency of `{}`", "`{a}` no es una dependencia de `{}`"),
        ("did you mean `rythme update {best}`?", "¿quisiste decir `rythme update {best}`?"),
        ("`rythme add {a}` adds it from the package index", "`rythme add {a}` lo añade desde el índice de paquetes"),
        ("Everything was already up to date", "Todo estaba ya al día"),
        ("Updated:", "Actualizado:"),
        ("{} {} (new)", "{} {} (nuevo)"),
        ("The index is the folder {url}, where Rythme writes nothing.", "El índice es la carpeta {url}, donde Rythme no escribe nada."),
        ("Create its file {file} with:", "Crea su archivo {file} con:"),
        ("Add at the end of its file {file}:", "Añade al final de su archivo {file}:"),
        ("the pattern \"{pattern}\" has an unknown directive `%{c}`", "el patrón \"{pattern}\" tiene una directiva desconocida `%{c}`"),
        ("the directives are %Y (year), %m (month), %d (day), %H (hour), %M (minute), %S (second), %y (year in 2 digits), %B and %b (month name), %A and %a (day name), %I and %p (12-hour clock), %j (day of the year), %z (offset) and %% (a %)", "las directivas son %Y (año), %m (mes), %d (día), %H (hora), %M (minuto), %S (segundo), %y (año en 2 cifras), %B y %b (nombre del mes), %A y %a (nombre del día), %I y %p (reloj de 12 horas), %j (día del año), %z (desfase) y %% (un %)"),
        (r#""{text}" does not follow the pattern "{pattern}""#, r#""{text}" no sigue el patrón "{pattern}""#),
        ("the hour must go from 1 to 12 with AM or PM, not {}", "la hora debe ir de 1 a 12 con AM o PM, no {}"),
        ("the day of the year must go from 1 to {len}, not {n}", "el día del año debe ir de 1 a {len}, no {n}"),
        ("`{c}` is not a Base64 character", "`{c}` no es un carácter de Base64"),
        ("this Base64 text is cut short", "este texto en Base64 está cortado"),
        ("the decoded bytes are not a text (UTF-8)", "los bytes decodificados no son un texto (UTF-8)"),
        ("a `%` must be followed by two hexadecimal digits, like `%20`", "un `%` debe ir seguido de dos cifras hexadecimales, como `%20`"),
        ("`{f}` would give {count} lists: too many (at most {MAX_COMBINED} elements in all)", "`{f}` daría {count} listas: demasiadas (como mucho {MAX_COMBINED} elementos en total)"),
        ("the number of combinations grows very fast: try with a shorter list, or fewer elements in each one", "el número de combinaciones crece muy rápido: prueba con una lista más corta, o menos elementos en cada una"),
        ("`unzip` needs a list of lists, but its element {k} is {}", "`unzip` necesita una lista de listas, pero su elemento {k} es {}"),
        ("the function given to `unfold` must return `Some([value next])` or `None`, but it returned Some({})", "la función dada a `unfold` debe devolver `Some([valor siguiente])` o `None`, pero devolvió Some({})"),
        ("`{f}` needs at least two numbers in each list", "`{f}` necesita al menos dos números en cada lista"),
        ("`correlation` needs numbers that vary: one of the lists has all its numbers equal", "`correlation` necesita números que varíen: una de las listas tiene todos sus números iguales"),
        ("`{f}` cannot compare {} and {}", "`{f}` no puede comparar {} y {}"),
        ("the value and its bounds must be of the same kind: all numbers, or all texts...", "el valor y sus límites deben ser del mismo tipo: todos números, o todos textos..."),
        ("`constrain`: the lower bound {} is above the upper bound {}", "`constrain`: el límite inferior {} está por encima del límite superior {}"),
        ("`binomial` needs a number of 0 or more, not {n}", "`binomial` necesita un número mayor o igual que 0, no {n}"),
        ("`expect` found `None`: there is no value", "`expect` encontró `None`: no hay ningún valor"),
        ("`expect` found an error: {}", "`expect` encontró un error: {}"),
        ("`all_ok` needs a list of Results (Ok or Err), but its element {k} is {}", "`all_ok` necesita una lista de Results (Ok o Err), pero su elemento {k} es {}"),
        ("to keep the values of a list of Options, use `filter_map(list fn(x) = x)`", "para conservar los valores de una lista de Options, usa `filter_map(lista fn(x) = x)`"),
        ("`format` cannot use \"{spec}\": {why}", "`format` no puede usar \"{spec}\": {why}"),
        (r#"a spec is written [[fill]align][sign][#][0][width][,][.precision][type]: ">8" (8 wide, on the right), "^8" (centered), "08.2f" (2 decimals, zeros before), ",d" (thousands), ".1%" (a percentage), "x" (hexadecimal), "b" (binary), "e" (exponent)"#, r#"una especificación se escribe [[relleno]alineación][signo][#][0][ancho][,][.precisión][tipo]: ">8" (ancho 8, a la derecha), "^8" (centrado), "08.2f" (2 decimales, ceros delante), ",d" (miles), ".1%" (un porcentaje), "x" (hexadecimal), "b" (binario), "e" (exponente)"#),
        ("the width is at most {MAX_WIDTH}", "el ancho es como mucho {MAX_WIDTH}"),
        ("the precision is at most {MAX_PRECISION}", "la precisión es como mucho {MAX_PRECISION}"),
        ("a number must follow the `.`", "un número debe seguir al `.`"),
        ("`{c}` is not a type of format", "`{c}` no es un tipo de formato"),
        ("this is not a format spec", "esto no es una especificación de formato"),
        ("`{kind}` cannot write {what}", "`{kind}` no puede escribir {what}"),
        ("a whole number", "un número entero"),
        ("a whole number has no decimals: write a type like `f` for them", "un número entero no tiene decimales: escribe un tipo como `f` para tenerlos"),
        ("`,` groups decimal digits only: use `_`", "`,` solo agrupa cifras decimales: usa `_`"),
        ("a decimal number", "un número decimal"),
        ("signs, `#`, `0` and `,` are for numbers", "los signos, `#`, `0` y `,` son para números"),
        ("`{f}`: the base must go from 2 to 36, not {b}", "`{f}`: la base debe ir de 2 a 36, no {b}"),
        ("\"{s}\" is not a whole number in base {radix}", "\"{s}\" no es un número entero en base {radix}"),
        ("`digits` needs a number of 0 or more, not {}", "`digits` necesita un número mayor o igual que 0, no {}"),
        ("`{f}`: the text to look for is empty", "`{f}`: el texto que hay que buscar está vacío"),
        ("`{f}` cannot replace an empty text", "`{f}` no puede reemplazar un texto vacío"),
        ("`edit_distance` compares texts of at most {MAX_DISTANCE_WORK} pairs of characters, not {} by {}", "`edit_distance` compara textos de como mucho {MAX_DISTANCE_WORK} pares de caracteres, no {} por {}"),
        ("to count a piece of text in a text, use `occurrences(text piece)`", "para contar un trozo de texto en un texto, usa `occurrences(texto trozo)`"),
        ("to count the elements equal to a value, use `occurrences(list x)`", "para contar los elementos iguales a un valor, usa `occurrences(lista x)`"),
        ("the value comes first, then the spec: `format(42 \"05\")`; to put values in a text, use braces", "el valor va primero, luego la especificación: `format(42 \"05\")`; para poner valores en un texto, usa llaves"),
        ("return `Some(x)` to keep x, or `None` to leave the element out", "devuelve `Some(x)` para conservar x, o `None` para dejar fuera el elemento"),
        ("return `Some([value next])` to go on, or `None` to stop", "devuelve `Some([valor siguiente])` para continuar, o `None` para parar"),
        ("Pairs the elements of two lists (or more: one element of each list in every group): [[a1 b1] [a2 b2] ...]. It stops at the end of the shortest list.", "Empareja los elementos de dos listas (o más: un elemento de cada lista en cada grupo): [[a1 b1] [a2 b2] ...]. Se detiene al final de la lista más corta."),
        (r#"Reads a date written as ISO 8601 ("2024-02-29", "2024-02-29T13:05:00", with `Z` or an offset like `+01:00` if needed): `Ok(date)`, or `Err(message)` if it is not a valid date. With a pattern like "%d/%m/%Y" (the directives of `format_date`), reads a date written that way."#, r#"Lee una fecha escrita en ISO 8601 ("2024-02-29", "2024-02-29T13:05:00", con `Z` o un desfase como `+01:00` si hace falta): `Ok(fecha)`, o `Err(mensaje)` si no es una fecha válida. Con un patrón como "%d/%m/%Y" (las directivas de `format_date`), lee una fecha escrita de esa forma."#),
        ("Writes a date as ISO 8601: \"2024-02-29\", with the time if the date has one, and `Z` or the offset if it has one. With a pattern, writes it the way `strftime` does: %Y year, %m month, %d day, %H hour, %M minute, %S second, %y year in two digits, %B and %b the month, %A and %a the day of the week (in English), %I and %p the 12-hour clock, %j the day of the year, %z the offset, %% a %.", "Escribe una fecha en ISO 8601: \"2024-02-29\", con la hora si la fecha tiene una, y `Z` o el desfase si tiene uno. Con un patrón, la escribe como `strftime`: %Y el año, %m el mes, %d el día, %H la hora, %M el minuto, %S el segundo, %y el año en dos cifras, %B y %b el mes, %A y %a el día de la semana (en inglés), %I y %p el reloj de 12 horas, %j el día del año, %z el desfase, %% un %."),
        ("The text that shows a value the way the REPL and `debug` show it: a text between quotes, with its special characters written as escapes. `text` gives a text as it is.", "El texto que muestra un valor como lo muestran el REPL y `debug`: un texto entre comillas, con sus caracteres especiales escritos como secuencias de escape. `text` da un texto tal cual."),
        ("Shows values on the error output (stderr), separated by spaces, then goes to the next line: for messages that must not mix with the results of a program, which go to the standard output.", "Muestra valores en la salida de error (stderr), separados por espacios, y pasa a la línea siguiente: para los mensajes que no deben mezclarse con los resultados de un programa, que van a la salida estándar."),
        ("The value kept between two bounds: `low` if it is below, `high` if it is above, itself otherwise. For numbers, texts... any values that can be compared.", "El valor mantenido entre dos límites: `low` si está por debajo, `high` si está por encima, él mismo si no. Para números, textos... cualquier valor que se pueda comparar."),
        ("The whole quotient and the remainder of a division at once: `[a // b a % b]`.", "El cociente entero y el resto de una división a la vez: `[a // b a % b]`."),
        ("The binomial coefficient \"n choose k\": the number of ways to choose k elements among n, exact even when it is very large.", "El coeficiente binomial \"n sobre k\": el número de formas de elegir k elementos entre n, exacto incluso cuando es muy grande."),
        ("The digits of a whole number (0 or more), the most significant first, in base 10 or in the base given (from 2 to 36).", "Las cifras de un número entero (mayor o igual que 0), la más significativa primero, en base 10 o en la base dada (de 2 a 36)."),
        ("Writes a whole number in a base from 2 to 36, with the digits 0 to 9 then the letters a to z.", "Escribe un número entero en una base de 2 a 36, con las cifras 0 a 9 y luego las letras a a z."),
        ("Reads a whole number written in a base from 2 to 36: `Ok(number)`, or `Err(message)` if the text is not a number in this base. `0x`, `0o` and `0b` may come before a number in base 16, 8 and 2.", "Lee un número entero escrito en una base de 2 a 36: `Ok(número)`, o `Err(mensaje)` si el texto no es un número en esa base. `0x`, `0o` y `0b` pueden preceder a un número en base 16, 8 y 2."),
        ("Is the decimal number `nan` (\"not a number\")? It is never equal to anything, not even to itself.", "¿Es el número decimal `nan` (\"no es un número\")? Nunca es igual a nada, ni siquiera a sí mismo."),
        ("Is the number finite: neither an infinity nor `nan`? Whole numbers always are.", "¿Es el número finito: ni un infinito ni `nan`? Los números enteros siempre lo son."),
        ("Adds `fill` (a space by default) on both sides of the text until it is `width` characters long: titles and cells of tables stay centered. A character left over goes to the right.", "Añade `fill` (un espacio por defecto) a ambos lados del texto hasta que mida `width` caracteres: los títulos y las celdas de las tablas quedan centrados. Un carácter que sobra va a la derecha."),
        ("Writes a value following a format spec, like Python's `format`: \".2f\" for 2 decimals, \">8\" for a width of 8, aligned on the right (\"<\" on the left, \"^\" centered), \"08.2f\" with zeros before, \",\" with the thousands separated, \"%\" as a percentage, \"x\", \"o\" and \"b\" in hexadecimal, octal and binary (\"#\" adds 0x, 0o, 0b), \"e\" with an exponent. To put values in a text, use braces. To lay out code: `rythme help fmt`.", "Escribe un valor siguiendo una especificación de formato, como `format` en Python: \".2f\" para 2 decimales, \">8\" para un ancho de 8, alineado a la derecha (\"<\" a la izquierda, \"^\" centrado), \"08.2f\" con ceros delante, \",\" con los miles separados, \"%\" como porcentaje, \"x\", \"o\" y \"b\" en hexadecimal, octal y binario (\"#\" añade 0x, 0o, 0b), \"e\" con un exponente. Para poner valores en un texto, usa llaves. Para dar formato al código: `rythme help fmt`."),
        ("Replaces the first occurrence of `old` by `new`, and only that one.", "Reemplaza la primera aparición de `old` por `new`, y solo esa."),
        ("How many times an element is in a list, or a piece of text in a text (pieces that do not overlap).", "Cuántas veces está un elemento en una lista, o un trozo de texto en un texto (trozos que no se solapan)."),
        ("The position of the last occurrence of an element in a list, or of a piece of text in a text: `Some(position)`, or `None` if it is not there.", "La posición de la última aparición de un elemento en una lista, o de un trozo de texto en un texto: `Some(posición)`, o `None` si no está."),
        ("The text without this start, if it starts with it; otherwise the text unchanged.", "El texto sin este comienzo, si empieza por él; si no, el texto tal cual."),
        ("The text without this end, if it ends with it; otherwise the text unchanged.", "El texto sin este final, si termina con él; si no, el texto tal cual."),
        ("The text with the first character of each word in uppercase (the rest is unchanged). Words are separated by spaces.", "El texto con el primer carácter de cada palabra en mayúscula (el resto no cambia). Las palabras están separadas por espacios."),
        ("Writes a name in snake_case: its words in lowercase, joined by `_`. Reads names written in any style: camelCase, PascalCase, kebab-case, with spaces...", "Escribe un nombre en snake_case: sus palabras en minúsculas, unidas por `_`. Lee nombres escritos en cualquier estilo: camelCase, PascalCase, kebab-case, con espacios..."),
        ("Writes a name in camelCase: its words glued together, each with an uppercase first letter but the first word.", "Escribe un nombre en camelCase: sus palabras pegadas, cada una con mayúscula inicial salvo la primera palabra."),
        ("Writes a name in kebab-case: its words in lowercase, joined by `-`, as in web addresses.", "Escribe un nombre en kebab-case: sus palabras en minúsculas, unidas por `-`, como en las direcciones web."),
        ("The text with its uppercase letters in lowercase, and its lowercase letters in uppercase.", "El texto con sus mayúsculas en minúsculas, y sus minúsculas en mayúsculas."),
        ("Has the text letters, all of them in uppercase? (The other characters do not count.)", "¿Tiene el texto letras, todas en mayúsculas? (Los demás caracteres no cuentan.)"),
        ("Has the text letters, all of them in lowercase? (The other characters do not count.)", "¿Tiene el texto letras, todas en minúsculas? (Los demás caracteres no cuentan.)"),
        ("The bytes of a text in UTF-8, as whole numbers from 0 to 255: an accented letter takes two of them, an emoji four.", "Los bytes de un texto en UTF-8, como números enteros de 0 a 255: una letra con tilde ocupa dos, un emoji cuatro."),
        ("Cuts a text in two at the first separator: `Some([before after])`, or `None` if the separator is not there. For lines like `key=value`.", "Corta un texto en dos en el primer separador: `Some([antes después])`, o `None` si el separador no está. Para líneas como `clave=valor`."),
        ("Cuts the lines of a text between words so that none is longer than `width` characters (a longer word stays whole on its own line).", "Corta las líneas de un texto entre las palabras para que ninguna supere `width` caracteres (una palabra más larga queda entera en su línea)."),
        ("The edit distance (Levenshtein) between two texts: the fewest characters to add, remove or replace to go from one to the other. For spelling checkers, and to find the closest word.", "La distancia de edición (Levenshtein) entre dos textos: el mínimo de caracteres que hay que añadir, quitar o reemplazar para pasar de uno a otro. Para correctores ortográficos y para encontrar la palabra más cercana."),
        ("The position of the first element for which f is true: `Some(position)`, or `None` if there is none.", "La posición del primer elemento para el que f es verdadera: `Some(posición)`, o `None` si no hay ninguno."),
        ("The list with the element at position i replaced by f(element). A negative position counts from the end.", "La lista con el elemento de la posición i reemplazado por f(elemento). Una posición negativa cuenta desde el final."),
        ("The list or text turned by n places to the left (1 by default): the first elements go to the end. A negative n turns it to the right.", "La lista o el texto girado n posiciones hacia la izquierda (1 por defecto): los primeros elementos pasan al final. Un n negativo lo gira hacia la derecha."),
        ("The list with `x` between every two elements.", "La lista con `x` entre cada dos elementos."),
        ("The elements of two lists taken in turn, one from each; what is left of the longer list comes at the end.", "Los elementos de dos listas tomados por turnos, uno de cada una; lo que queda de la lista más larga va al final."),
        ("Counts how many times each value is in a list: a dict from each value to its count (like Python's `Counter`).", "Cuenta cuántas veces está cada valor en una lista: un diccionario de cada valor a su cuenta (como `Counter` en Python)."),
        ("The values that come most often, with their counts: a list of `[value count]` pairs, the most frequent first (on a tie, the one seen first). With n, only the first n.", "Los valores que aparecen más a menudo, con sus cuentas: una lista de pares `[valor cuenta]`, el más frecuente primero (en caso de empate, el que se vio primero). Con n, solo los n primeros."),
        ("The list without the elements whose key (given by f) was already seen: the first element of each key stays.", "La lista sin los elementos cuya clave (dada por f) ya se vio: queda el primer elemento de cada clave."),
        ("The list sorted by the key that the function gives, from the largest key to the smallest; elements with the same key keep their order.", "La lista ordenada según la clave que da la función, de la clave mayor a la menor; los elementos con la misma clave conservan su orden."),
        ("Cuts a list into runs of neighbour elements that have the same key (given by f).", "Corta una lista en tramos de elementos vecinos que tienen la misma clave (dada por f)."),
        ("Cuts a list or a text in two at position i: `[before, from i on]`. A negative position counts from the end.", "Corta una lista o un texto en dos en la posición i: `[antes, desde i]`. Una posición negativa cuenta desde el final."),
        ("Every way to choose k elements of the list, each kept in the order of the list.", "Todas las formas de elegir k elementos de la lista, cada una en el orden de la lista."),
        ("Every order of the elements of the list, or of k of them.", "Todos los órdenes de los elementos de la lista, o de k de ellos."),
        ("Every way to take one element of each list: the cartesian product.", "Todas las formas de tomar un elemento de cada lista: el producto cartesiano."),
        ("The opposite of `zip`: a list of pairs (or of lists of the same length) becomes the list of the first elements, the list of the second ones...", "Lo contrario de `zip`: una lista de pares (o de listas de la misma longitud) se convierte en la lista de los primeros elementos, la lista de los segundos..."),
        ("A list of n values: `start`, then f(start), then f of that... For sequences where each value comes from the one before.", "Una lista de n valores: `start`, luego f(start), luego f de ese... Para las sucesiones en las que cada valor sale del anterior."),
        ("Builds a list from a starting state: f receives the state and gives `Some([value, next state])` to add a value and go on, or `None` to stop.", "Construye una lista a partir de un estado inicial: f recibe el estado y da `Some([valor, estado siguiente])` para añadir un valor y seguir, o `None` para parar."),
        ("Applies f to each element and keeps the values of the `Some(...)` it gives, leaving out the `None`: filtering and transforming at once.", "Aplica f a cada elemento y conserva los valores de los `Some(...)` que da, dejando fuera los `None`: filtrar y transformar a la vez."),
        ("The value found by following a path of keys into records, dicts and lists nested in one another (names of fields, keys, positions): `Some(value)`, or `None` as soon as one is missing. For data read with `parse_json`.", "El valor que se encuentra siguiendo un camino de claves por registros, diccionarios y listas anidados (nombres de campos, claves, posiciones): `Some(valor)`, o `None` en cuanto falta una. Para datos leídos con `parse_json`."),
        ("Merges two records or two dicts; for a key in both, f receives the two values and gives the one kept.", "Fusiona dos registros o dos diccionarios; para una clave que está en los dos, f recibe los dos valores y da el que se conserva."),
        ("A dict where the values of a record or a dict have become the keys, and the keys the values. When a value comes several times, the last key wins.", "Un diccionario en el que los valores de un registro o de un diccionario se han convertido en las claves, y las claves en los valores. Cuando un valor aparece varias veces, gana la última clave."),
        ("The record or dict with only the keys given (in a list or a set); a key that is missing is ignored.", "El registro o el diccionario solo con las claves dadas (en una lista o un conjunto); una clave que falta se ignora."),
        ("The record or dict without the keys given (in a list or a set).", "El registro o el diccionario sin las claves dadas (en una lista o un conjunto)."),
        ("The record or dict with each key replaced by f(key); for a record, f must give a text.", "El registro o el diccionario con cada clave reemplazada por f(clave); para un registro, f debe dar un texto."),
        ("The record or dict where the value of `key` is replaced by f(value); when the key is missing, it is added with `default`. Handy to count: `update(counts word 1 fn(n) = n + 1)`.", "El registro o el diccionario en el que el valor de `key` se reemplaza por f(valor); cuando falta la clave, se añade con `default`. Práctico para contar: `update(cuentas palabra 1 fn(n) = n + 1)`."),
        ("The elements that are in exactly one of the two sets.", "Los elementos que están exactamente en uno de los dos conjuntos."),
        ("Have the two sets no element in common?", "¿No tienen los dos conjuntos ningún elemento en común?"),
        ("The value inside `Some(x)` or `Ok(x)`; otherwise what f gives: f receives nothing for `None`, and the error for `Err(e)`. The default is computed only when it is needed.", "El valor dentro de `Some(x)` o `Ok(x)`; si no, lo que da f: f no recibe nada para `None`, y el error para `Err(e)`. El valor por defecto solo se calcula cuando hace falta."),
        ("The value inside `Some(x)` or `Ok(x)`, like `unwrap`; otherwise stops the program with your message, which says what was expected.", "El valor dentro de `Some(x)` o `Ok(x)`, como `unwrap`; si no, detiene el programa con tu mensaje, que dice lo que se esperaba."),
        ("Makes one Result of a list of Results: `Ok(list of the values)` if they are all `Ok`, or else the first `Err`. When reading many values where one mistake must stop everything.", "Hace un solo Result de una lista de Results: `Ok(lista de los valores)` si todos son `Ok`, o si no el primer `Err`. Para leer muchos valores cuando un solo error debe pararlo todo."),
        ("The date n months later (earlier if n is negative). A day that the new month does not have becomes its last day: 31 January plus one month is the end of February.", "La fecha n meses después (antes si n es negativo). Un día que el nuevo mes no tiene se convierte en su último día: el 31 de enero más un mes es el final de febrero."),
        ("The number of the day in its year, from 1 (1 January) to 365, or 366 in a leap year.", "El número del día en su año, de 1 (el 1 de enero) a 365, o 366 en un año bisiesto."),
        ("n decimal numbers evenly spaced from `start` to `end`, both included: to draw a function with `plot`, or to try values.", "n números decimales espaciados por igual de `start` a `end`, ambos incluidos: para dibujar una función con `plot`, o probar valores."),
        ("The correlation (Pearson) of two lists of numbers of the same length: from -1 (they vary in opposite ways) to 1 (they vary together); about 0 when they are not linearly related.", "La correlación (de Pearson) de dos listas de números de la misma longitud: de -1 (varían en sentidos opuestos) a 1 (varían juntas); cerca de 0 cuando no tienen relación lineal."),
        ("The covariance of two lists of numbers of the same length, divided by their length like `variance`.", "La covarianza de dos listas de números de la misma longitud, dividida por su longitud como `variance`."),
        ("Encodes a text in Base64 (its UTF-8 bytes), as in emails, web pages and the headers of HTTP requests.", "Codifica un texto en Base64 (sus bytes UTF-8), como en los correos, las páginas web y las cabeceras de las peticiones HTTP."),
        ("Decodes a Base64 text: `Ok(text)`, or `Err(message)` if it is not valid Base64, or not a text once decoded.", "Decodifica un texto en Base64: `Ok(texto)`, o `Err(mensaje)` si no es Base64 válido, o no es un texto una vez decodificado."),
        ("Encodes a text to put it in a web address: every character but the letters, the digits and `-_.~` becomes `%` and two hexadecimal digits (a space is `%20`).", "Codifica un texto para ponerlo en una dirección web: cada carácter salvo las letras, las cifras y `-_.~` se convierte en `%` y dos cifras hexadecimales (un espacio es `%20`)."),
        ("Decodes a text of a web address (`%20`...): `Ok(text)`, or `Err(message)` if a `%` is not followed by two hexadecimal digits.", "Decodifica un texto de una dirección web (`%20`...): `Ok(texto)`, o `Err(mensaje)` si un `%` no va seguido de dos cifras hexadecimales."),
        ("Cube root: the number whose cube is x, for negative numbers too.", "Raíz cúbica: el número cuyo cubo es x, también para los números negativos."),
        ("The length of the hypotenuse, or the distance from (0, 0) to the point (x, y): `sqrt(x * x + y * y)`, without overflow for very large numbers.", "La longitud de la hipotenusa, o la distancia de (0, 0) al punto (x, y): `sqrt(x * x + y * y)`, sin desbordamiento para los números muy grandes."),
        ("Hyperbolic sine.", "Seno hiperbólico."),
        ("Hyperbolic cosine.", "Coseno hiperbólico."),
        ("Inverse hyperbolic sine: the number whose `sinh` is x.", "Seno hiperbólico inverso: el número cuyo `sinh` es x."),
        ("Inverse hyperbolic cosine: the number (0 or more) whose `cosh` is x, for x of 1 or more.", "Coseno hiperbólico inverso: el número (mayor o igual que 0) cuyo `cosh` es x, para x mayor o igual que 1."),
        ("Inverse hyperbolic tangent: the number whose `tanh` is x, for x between -1 and 1 (both excluded).", "Tangente hiperbólica inversa: el número cuya `tanh` es x, para x entre -1 y 1 (ambos excluidos)."),
        ("The last element for which f is true: `Some(element)`, or `None` if there is none.", "El último elemento para el que f es verdadera: `Some(elemento)`, o `None` si no hay ninguno."),
        ("The position of the last element for which f is true: `Some(position)`, or `None` if there is none.", "La posición del último elemento para el que f es verdadera: `Some(posición)`, o `None` si no hay ninguno."),
        ("Waits `seconds` seconds (0.5 for half a second), then the program goes on: between two requests to a web service, or to show something step by step.", "Espera `seconds` segundos (0.5 para medio segundo), y luego el programa continúa: entre dos peticiones a un servicio web, o para mostrar algo paso a paso."),
        ("A new random identifier (UUID version 4): a text of 36 characters, to name the records of a database or files. Its numbers come from `random` (`random_seed` makes them repeatable): it is not for secrets.", "Un nuevo identificador aleatorio (UUID versión 4): un texto de 36 caracteres, para nombrar los registros de una base de datos o archivos. Sus números vienen de `random` (`random_seed` los hace repetibles): no sirve para secretos."),
        ("The SHA-256 digest of a text (of its UTF-8 bytes), in 64 hexadecimal digits: to check that a text or a file did not change. Not for passwords, which need a slow hash.", "El resumen SHA-256 de un texto (de sus bytes UTF-8), en 64 cifras hexadecimales: para comprobar que un texto o un archivo no ha cambiado. No sirve para contraseñas, que necesitan un hash lento."),
        ("Cuts a web address into its parts: `Ok({scheme user password host port path query fragment})`, or `Err(message)` if it is not a web address. The parts are texts as written, still encoded (empty when absent: `url_decode` decodes them, `parse_query` reads the query), except `port`, an `Option`; the scheme and the host are in lower case.", "Divide una dirección web en sus partes: `Ok({scheme user password host port path query fragment})`, o `Err(mensaje)` si no es una dirección web. Las partes son textos tal como están escritos, todavía codificados (vacíos cuando faltan: `url_decode` los decodifica, `parse_query` lee la consulta), salvo `port`, una `Option`; el esquema y el host están en minúsculas."),
        ("Reads the query of a web address (what follows the `?`, like `q=caf%C3%A9&page=2`) into a dict of texts, decoded (`+` is a space). A name given several times keeps its last value. Never fails: what cannot be decoded stays as it is.", "Lee la consulta de una dirección web (lo que sigue al `?`, como `q=caf%C3%A9&page=2`) como un diccionario de textos, decodificados (`+` es un espacio). Un nombre dado varias veces conserva su último valor. Nunca falla: lo que no se puede decodificar se queda tal cual."),
        ("Writes a record or a dict as the query of a web address: `name=value` joined by `&`, encoded like `url_encode`. A value that is not a text is shown as `print` shows it; a list gives the name once for each element.", "Escribe un registro o un diccionario como la consulta de una dirección web: `nombre=valor` unidos por `&`, codificados como con `url_encode`. Un valor que no es un texto se muestra como lo muestra `print`; una lista da el nombre una vez por cada elemento."),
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
  filter_map(xs f)   chunk_by(xs f)   unique_by(xs f)"#, r#"Más funciones sobre listas
  find_index([3 8 5] is_even)          # Some(1)
  sort_by_desc(["a" "ccc" "bb"] len)    # ["ccc" "bb" "a"]
  tally(["a" "b" "a"])                  # dict("a" => 2 "b" => 1)
  most_common(palabras 3)                # las 3 más frecuentes, con sus cuentas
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
  edit_distance("kitten" "sitting")        # 3"##, r##"Más funciones sobre textos
  format(3.14159 ".2f")         # "3.14"  (las especificaciones de formato de Python: ">8", ",d", ".1%", "#x"...)
  center("hi" 6 "*")           # "**hi**"
  replace_first("a-b-c" "-" "+")          # "a+b-c"
  occurrences("banana" "an")    # 2
  remove_prefix("Sr. Pérez" "Sr. ")        # "Pérez"  (y remove_suffix)
  split_once("clave=valor" "=") # Some(["clave" "valor"])
  snake_case("helloWorld")       # "hello_world"  (y camel_case, kebab_case)
  capitalize_words("ada lovelace")          # "Ada Lovelace"
  word_wrap(texto 40)           # líneas de como mucho 40 caracteres
  to_base(255 16)   from_base("ff" 16)    # "ff" y Ok(255)
  edit_distance("casa" "cosa")             # 1"##),
        (r#"More functions on records and dicts
  dig(data ["user" "langs" 0])           # Some(...), or None: deep inside
  select_keys(person ["name" "age"])      # only these keys (reject_keys: without them)
  merge_with(a b fn(x y) = x + y)        # f decides for a key in both
  update(counts "apples" 1 fn(n) = n + 1)  # +1, or 1 when missing
  invert({a: 1 b: 2})                      # dict(1 => "a" 2 => "b")
  map_keys(r upper)   symmetric_difference(s t)   is_disjoint(s t)"#, r#"Más funciones sobre registros y diccionarios
  dig(datos ["user" "langs" 0])          # Some(...), o None: en lo más hondo
  select_keys(persona ["nombre" "edad"])  # solo esas claves (reject_keys: sin ellas)
  merge_with(a b fn(x y) = x + y)        # f decide para una clave que está en los dos
  update(cuentas "manzanas" 1 fn(n) = n + 1)  # +1, o 1 cuando falta
  invert({a: 1 b: 2})                      # dict(1 => "a" 2 => "b")
  map_keys(r upper)   symmetric_difference(s t)   is_disjoint(s t)"#),
        (r#"More helpers
  unwrap_or_else(x, fn(e) = ...)   # the default, computed only when it is needed
  expect(x "a config file")       # like unwrap, with your message if it fails
  all_ok(map(texts parse_int))    # Ok([...]), or the first Err
  filter_map(xs f)                # the values of the Some(...) that f gives"#, r#"Más herramientas
  unwrap_or_else(x, fn(e) = ...)   # el valor por defecto, calculado solo cuando hace falta
  expect(x "un archivo de configuración")  # como unwrap, con tu mensaje si falla
  all_ok(map(textos parse_int))   # Ok([...]), o el primer Err
  filter_map(xs f)                # los valores de los Some(...) que da f"#),
        (r#"More on dates
  add_months(date 1)                       # 31 January + 1 month: the end of February
  day_of_year(date)                         # from 1 to 366
  format_date(date "%d/%m/%Y %H:%M")       # with a pattern: %Y %m %d %H %M %S %B %A...
  parse_date("29/02/2024" "%d/%m/%Y")      # Ok({year: 2024 month: 2 day: 29})"#, r#"Más sobre las fechas
  add_months(fecha 1)                      # 31 de enero + 1 mes: el final de febrero
  day_of_year(fecha)                        # de 1 a 366
  format_date(fecha "%d/%m/%Y %H:%M")      # con un patrón: %Y %m %d %H %M %S %B %A...
  parse_date("29/02/2024" "%d/%m/%Y")      # Ok({year: 2024 month: 2 day: 29})"#),
        // crates/rythme-vm/src/help/more.rs, crates/rythme-vm/src/help/notes.rs: the end of the help topics
        (
            r#"A function keeps nothing from one call to the next, and cannot change the
names around it (an `if` or a loop can): the caller keeps the new value
  fn next(n) = n + 1
  n = next(0)
  n = next(n)                    # 2"#,
            r#"Una función no recuerda nada de una llamada a otra, y no puede cambiar los
nombres de su alrededor (un `if` o un bucle sí): quien la llama guarda el
valor nuevo
  fn siguiente(n) = n + 1
  n = siguiente(0)
  n = siguiente(n)               # 2"#,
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
            r#"JSON de un archivo, y lo que está muy adentro
  read_file("datos.json")        # Ok(el texto para parse_json), o Err(por qué)
  dig(datos ["usuario" "edad"])  # Some(36), o None si falta uno de los dos

Un campo que puede faltar, o ser null (null se lee como None)
  match get(datos "edad")
    None | Some(None) -> 0
    Some(edad) -> edad
  end"#,
        ),
        ("A file of the folder above: `use ../model`, then `model.name`.", "Un archivo de la carpeta de arriba: `use ../modelo`, y luego `modelo.nombre`."),
        (
            r#"Change one field: a value of your type is built again, with its constructor
  type Item = Item(name qty)
  i = Item("pen" 1)
  i = Item(i.name 2)

Use a record for data whose fields change ({..item qty: 2}), and a type when
a value has several possible shapes."#,
            r#"Cambiar un campo: un valor de tu tipo se construye de nuevo, con su constructor
  type Articulo = Articulo(nombre cantidad)
  a = Articulo("lápiz" 1)
  a = Articulo(a.nombre 2)

Usa un registro para datos cuyos campos cambian ({..articulo cantidad: 2}), y
un tipo cuando un valor puede tener varias formas."#,
        ),
        (
            r#"Start empty, then add
  counts = dict()                 # {} is an empty record, not a dict
  counts = put(counts "a" 1)
  unwrap_or(get(counts "b") 0)    # 0: the value, or this one if it is missing"#,
            r#"Empezar con uno vacío, y luego añadir
  cuentas = dict()                # {} es un registro vacío, no un dict
  cuentas = put(cuentas "a" 1)
  unwrap_or(get(cuentas "b") 0)   # 0: el valor, o este si falta"#,
        ),
        (
            r#"Compare and sort
  days_between(a b) > 0           # b is after a
  sort_by(dates format_date)      # from the oldest to the newest"#,
            r#"Comparar y ordenar
  days_between(a b) > 0           # b va después de a
  sort_by(fechas format_date)     # de la más antigua a la más reciente"#,
        ),
        (
            r#"Sort records by one of their fields
  sort_by(people fn(p) = p.age)   # sort_by_desc: from the largest"#,
            r#"Ordenar registros por uno de sus campos
  sort_by(personas fn(p) = p.edad)   # sort_by_desc: de mayor a menor"#,
        ),
        (
            r#"Divide
  7 / 2                          # 3.5: always a Float
  7 // 2   7 % 2                 # 3   1: in whole numbers, and what is left"#,
            r#"Dividir
  7 / 2                          # 3.5: siempre un Float
  7 // 2   7 % 2                 # 3   1: en números enteros, y lo que queda"#,
        ),
        (
            r#"Sort with a function
  a.sort((x, y) => x.age - y.age)   sort_by(a fn(x) = x.age)"#,
            r#"Ordenar con una función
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
            r#"Algunas funciones dan una Option, `Some(valor)` o `None` (first, last, find,
get, index_of), o un Result, `Ok(valor)` o `Err(motivo)` (parse_int,
read_file). Saca el valor antes de usarlo:
Mal:     parse_int("3") * 2
Bien:    unwrap_or(parse_int("3") 0) * 2     (0 si algo falló)
Bien:    match parse_int("3")                (los dos casos)
           Ok(n) -> print(n * 2)
           Err(motivo) -> print(motivo)
         end
En una función, `parse_int(t)?` toma el valor, o devuelve el Err enseguida."#,
        ),
        (
            r#"A range includes its end, so `0..len(xs)` goes one position too far:
Wrong:   for i in 0..len(xs) do print(xs[i])
Right:   for i in 0..len(xs) - 1 do print(xs[i])
Simpler: for x in xs do print(x)"#,
            r#"Un intervalo incluye su final, así que `0..len(xs)` va una posición de más:
Mal:     for i in 0..len(xs) do print(xs[i])
Bien:    for i in 0..len(xs) - 1 do print(xs[i])
Mejor:   for x in xs do print(x)"#,
        ),
        (
            r#"To read every line until the end, use `input_lines()`: it gives
`Ok(list of lines)`."#,
            r#"Para leer todas las líneas hasta el final, usa `input_lines()`: da
`Ok(lista de líneas)`."#,
        ),
        (
            r#"Decimal numbers are written with a point. To accept a comma too ("45,50"):
  float(replace(t "," "."))"#,
            r#"Los números decimales se escriben con un punto. Para aceptar también la coma
("45,50"):
  float(replace(t "," "."))"#,
        ),
        // src/cli.rs
        ("run a program; the words after the file are its arguments", "lanzar un programa; las palabras después del archivo son sus argumentos"),
        ("find problems without running the program", "encontrar los problemas sin lanzar el programa"),
        ("run the tests of a file or of a folder", "lanzar las pruebas de un archivo o de una carpeta"),
        ("give the code its official layout", "dar al código su formato oficial"),
        ("write the documentation of a file from its ## comments", "escribir la documentación de un archivo a partir de sus comentarios ##"),
        ("apply the safe fixes of the problems that `rythme check` finds", "aplicar las correcciones seguras de los problemas que encuentra `rythme check`"),
        ("show a calculation step by step", "mostrar un cálculo paso a paso"),
        ("pause a program where you want and look at its values", "pausar un programa donde quieras y mirar sus valores"),
        ("the debugger for editors (Debug Adapter Protocol)", "el depurador para los editores (Debug Adapter Protocol)"),
        ("exercises checked automatically", "ejercicios comprobados automáticamente"),
        ("create a project (rythme.toml, src/, tests/)", "crear un proyecto (rythme.toml, src/, tests/)"),
        ("guided tour of the language, step by step", "visita guiada del lenguaje, paso a paso"),
        ("help on a topic, a function or an error code", "ayuda sobre un tema, una función o un código de error"),
        ("explain an error or warning code, like E003", "explicar un código de error o de advertencia, como E003"),
        ("run a piece of code given on the command line", "lanzar un trozo de código dado en la línea de comandos"),
        ("interactive mode: try code line by line (also `rythme` alone)", "modo interactivo: probar código línea a línea (también `rythme` solo)"),
        ("language server, for editors (VS Code, Neovim...)", "servidor de lenguaje, para los editores (VS Code, Neovim...)"),
        ("server for AI assistants (Model Context Protocol)", "servidor para asistentes de IA (Model Context Protocol)"),
        ("the version of Rythme", "la versión de Rythme"),
        ("completion of the commands in a shell", "completado de los comandos en un shell"),
        ("the manual page of the command, to install with `man`", "la página de manual del comando, para instalar con `man`"),
        ("how to install the latest version of Rythme", "cómo instalar la última versión de Rythme"),
        (r#"  --seed N        the same draws of random and shuffle on every run
  --watch         run the program again whenever one of its files changes
  --sandbox       no files, folders, environment variables, network
                  nor other programs
  --format json   the output and the errors as JSON, for tools
  FILE may be `-`: the program is read from the standard input.
  At the root of a project, `rythme run` runs its program."#, r#"  --seed N        las mismas tiradas de random y shuffle cada vez
  --watch         volver a ejecutar el programa cuando uno de sus archivos cambia
  --sandbox       ni archivos, ni carpetas, ni variables de entorno,
                  ni red, ni otros programas
  --format json   la salida y los errores en JSON, para las herramientas
  ARCHIVO puede ser `-`: el programa se lee en la entrada estándar.
  En la raíz de un proyecto, `rythme run` lanza su programa."#),
        (r#"  --format json   the problems as JSON, for tools and AI assistants
  A folder checks every .ry file inside it; at the root of a project,
  `rythme check` checks the files of the project.
  Exit code: 0 without errors (warnings allowed), 1 with errors."#, r#"  --format json   los problemas en JSON, para las herramientas y los asistentes de IA
  Una carpeta comprueba cada archivo .ry que contiene; en la raíz de un
  proyecto, `rythme check` comprueba los archivos del proyecto.
  Código de salida: 0 sin errores (advertencias permitidas), 1 con errores."#),
        (r#"  --filter NAME   only the tests whose name contains NAME
  --seed N        the same draws of random on every run
  --watch         run the tests again whenever a file changes
  --sandbox       no files, folders, environment variables, network
                  nor other programs
  --format json   the results as JSON
  Exit code: 0 when every test passes, 1 otherwise."#, r#"  --filter NOMBRE solo las pruebas cuyo nombre contiene NOMBRE
  --seed N        las mismas tiradas de random cada vez
  --watch         volver a lanzar las pruebas en cuanto cambia un archivo
  --sandbox       ni archivos, ni carpetas, ni variables de entorno,
                  ni red, ni otros programas
  --format json   los resultados en JSON
  Código de salida: 0 cuando pasan todas las pruebas, 1 si no."#),
        (r#"  --check         only check, for continuous integration: exit code 1 when a
                  file must be formatted
  A folder formats all its .ry files; `-` reads the code from the standard
  input and writes it formatted."#, r#"  --check         solo comprobar, para la integración continua: código de
                  salida 1 cuando hay que dar formato a un archivo
  Una carpeta da formato a todos sus archivos .ry; `-` lee el código en la
  entrada estándar y lo escribe con formato."#),
        (r#"  --dry-run       only show the changes, as a diff
  --all           also apply the fixes that are only likely
  --format json   the fixes as JSON
  Exit code: 0 when no error is left, 1 otherwise (with --dry-run: 1 when
  something would change)."#, r#"  --dry-run       solo mostrar los cambios, como un diff
  --all           aplicar también las correcciones solo probables
  --format json   las correcciones en JSON
  Código de salida: 0 cuando no queda ningún error, 1 si no (con --dry-run: 1
  cuando algo cambiaría)."#),
        (r#"  --max N         show at most N steps
  --width N       cut the lines at N characters (20 at least)
  Without an expression, the steps of the whole file, line after line."#, r#"  --max N         mostrar como mucho N pasos
  --width N       cortar las líneas a N caracteres (20 como mínimo)
  Sin expresión, los pasos de todo el archivo, línea tras línea."#),
        (r#"  In the debugger, `help` lists its commands: break, run, next, step,
  finish, where, print, locals, quit."#, r#"  En el depurador, `help` lista sus comandos: break, run, next, step,
  finish, where, print, locals, quit."#),
        ("  Your editor starts it: the VS Code extension does, for the debugger type `rythme`.", "  Lo lanza tu editor: la extensión de VS Code lo hace, para el tipo de depurador `rythme`."),
        (r#"  list            the exercises, from the easiest
  start NAME      write the file of an exercise, to complete
  check FILE.ry   run its tests and give hints"#, r#"  list            los ejercicios, del más fácil al más difícil
  start NOMBRE    escribir el archivo de un ejercicio, para completar
  check ARCHIVO   lanzar sus pruebas y dar pistas"#),
        (r#"  `rythme help` shows what a newcomer needs, `rythme help --all` every command
  and topic, `rythme help essentials` the functions most programs need,
  `rythme help builtins` every function, `rythme help llms` the whole language
  in one text (for AI assistants)."#, r#"  `rythme help` muestra lo que se necesita para empezar, `rythme help --all`
  cada comando y cada tema, `rythme help essentials` las funciones que necesitan
  la mayoría de los programas, `rythme help builtins` cada función,
  `rythme help llms` todo el lenguaje en un texto (para asistentes de IA)."#),
        ("  Without a code, the list of the codes; --format json gives them all.", "  Sin código, la lista de los códigos; --format json los da todos."),
        ("  The value of the last expression is shown, unless it is ().", "  Se muestra el valor de la última expresión, salvo si es ()."),
        ("  `:help` lists the commands of the interactive mode.", "  `:help` lista los comandos del modo interactivo."),
        ("  --verbose       also the system, the languages, the functions and the formats", "  --verbose       también el sistema, los idiomas, las funciones y los formatos"),
        ("Then open a new shell.", "Luego abre un nuevo shell."),
        (r#"  rythme man > rythme.1 && man ./rythme.1
  To install it: put rythme.1 in a folder of the manual pages, like
  ~/.local/share/man/man1."#, r#"  rythme man > rythme.1 && man ./rythme.1
  Para instalarla: pon rythme.1 en una carpeta de las páginas de manual,
  como ~/.local/share/man/man1."#),
        (r#"
Options of every command: --lang CODE ({codes}), --no-color
"#, r#"
Opciones de todos los comandos: --lang CÓDIGO ({codes}), --no-color
"#),
        (r#"See also `rythme help {topic}`.
"#, r#"Ver también `rythme help {topic}`.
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
Herramientas
  rythme CMD --help         las opciones de un comando, como rythme test --help
  rythme run -              lanzar el programa leído en la entrada estándar
  rythme check CARPETA      comprobar cada archivo .ry de una carpeta
  rythme build ARCHIVO.ry   un programa para regalar, que funciona sin Rythme
  rythme completions SHELL  completado de los comandos: bash, zsh, fish, powershell
  rythme man                la página de manual del comando (rythme man > rythme.1)
  rythme version --verbose  la versión, con el sistema y lo que contiene Rythme
  rythme upgrade            cómo instalar la última versión
"#),
        ("unknown option `{bad}` for `rythme version`: the option is --verbose", "opción desconocida `{bad}` para `rythme version`: la opción es --verbose"),
        ("`rythme upgrade` takes no argument, not `{bad}`", "`rythme upgrade` no admite argumentos, no `{bad}`"),
        (r#"This is rythme {v} ({exe}).
To install the latest version, type:
  {how}
The versions and what changed: https://github.com/maxlestage/Rythme/blob/master/CHANGELOG.md
Within 5.x, a program that runs keeps running, with the same output.
"#, r#"Esto es rythme {v} ({exe}).
Para instalar la última versión, escribe:
  {how}
Las versiones y lo que cambió: https://github.com/maxlestage/Rythme/blob/master/CHANGELOG.md
En las versiones 5.x, un programa que funciona sigue funcionando, con la misma salida.
"#),
        ("unknown shell `{s}`.", "shell desconocido `{s}`."),
        ("which shell?", "¿qué shell?"),
        (r#"{what} Write one of bash, zsh, fish, powershell, like `rythme completions bash`
see `rythme completions --help`"#, r#"{what} Escribe uno de bash, zsh, fish, powershell, como `rythme completions bash`
consulta `rythme completions --help`"#),
        ("`rythme man` takes no argument, not `{bad}`", "`rythme man` no admite argumentos, no `{bad}`"),
        ("Name", "Nombre"),
        ("rythme - a small programming language with help everywhere", "rythme - un pequeño lenguaje de programación, con ayuda en todas partes"),
        ("Synopsis", "Sinopsis"),
        ("Description", "Descripción"),
        ("Rythme runs, checks, tests and formats programs written in Rythme. Without a command, `rythme` starts the interactive mode; `rythme file.ry` runs a program. Every message has a code explained by `rythme explain CODE`, and `rythme help` shows help on the language and its functions.", "Rythme lanza, comprueba, prueba y da formato a los programas escritos en Rythme. Sin comando, `rythme` inicia el modo interactivo; `rythme archivo.ry` lanza un programa. Cada mensaje tiene un código explicado por `rythme explain CÓDIGO`, y `rythme help` muestra ayuda sobre el lenguaje y sus funciones."),
        ("Commands", "Comandos"),
        ("Options", "Opciones"),
        ("the language of the messages: {codes}", "el idioma de los mensajes: {codes}"),
        ("messages without colors", "mensajes sin colores"),
        ("the help; after a command, its options", "la ayuda; después de un comando, sus opciones"),
        ("Environment", "Entorno"),
        ("the language of the messages, before LC_ALL, LC_MESSAGES and LANG", "el idioma de los mensajes, antes que LC_ALL, LC_MESSAGES y LANG"),
        ("when set, messages without colors", "si está definida, mensajes sin colores"),
        ("Exit status", "Código de salida"),
        ("0 when everything went well; 1 after an error in the program, a failed test or a problem found; 2 for a command written wrongly. A program may choose its own code with exit(code).", "0 cuando todo fue bien; 1 tras un error en el programa, una prueba que falla o un problema encontrado; 2 para un comando mal escrito. Un programa puede elegir su propio código con exit(código)."),
        ("See also", "Ver también"),
        ("no .ry file in `{a}`", "ningún archivo .ry en `{a}`"),
        ("the standard input cannot be read: {e}", "no se puede leer la entrada estándar: {e}"),
        ("  `rythme run -- ARGS...` gives arguments to this program.", "  `rythme run -- ARGS...` da argumentos a este programa."),
        (
            r#"  Only the Rythme files (`use`) are inside. The files that the program reads
  (read_file...) are not: give them with it. They are looked for in the current
  folder, the one where the program is started."#,
            r#"  Dentro solo están los archivos de Rythme (`use`). Los archivos que lee el
  programa (read_file...) no están: dalos junto con él. Se buscan en la
  carpeta actual, aquella donde se inicia el programa."#,
        ),
        // src/cli.rs: the commands of the package index
        ("take the newest versions that the ranges of rythme.toml allow", "tomar las versiones más recientes que permiten los intervalos de rythme.toml"),
        (r#"  Without names, every dependency. rythme.toml does not change;
  rythme.lock gets the new versions."#, r#"  Sin nombres, todas las dependencias. rythme.toml no cambia;
  rythme.lock recibe las nuevas versiones."#),
        (r#"the argument `{shown}` is not valid UTF-8: Rythme reads only names and words written in UTF-8; rename the file, or give the program its input another way"#, r#"el argumento `{shown}` no es UTF-8 válido: Rythme solo lee nombres y palabras escritos en UTF-8; cambie el nombre del archivo, o dé su entrada al programa de otra manera"#),
        // REBOL: its names, read, the help of its habits, rythme help rebol
        ("a word given as a value is a symbol, written with `:` before it: `:{word}` (REBOL writes `'{word}`); a text is written with double quotes: \"{word}\"", r#"una palabra dada como valor es un símbolo, escrito con `:` delante: `:{word}` (REBOL escribe `'{word}`); un texto se escribe entre comillas dobles: "{word}""#),
        ("a file is named by a text: `read(\"notes.txt\")` (REBOL writes `%notes.txt`); `%` gives the remainder of a division: `7 % 3`", r#"un archivo se nombra con un texto: `read("notas.txt")` (REBOL escribe `%notas.txt`); `%` da el resto de una división: `7 % 3`"#),
        ("to give `{name}` a value, write `{name} = ...`: `{name}: value` is how REBOL writes it, but in Rythme a `:` after a name starts its type, as in `total: Int = 10`", r#"para dar un valor a `{name}`, escribe `{name} = ...`: `{name}: valor` es como lo escribe REBOL, pero en Rythme un `:` después de un nombre empieza su tipo, como en `total: Int = 10`"#),
        ("`either condition [a] [b]` is written `if condition then a else b`", r#"`either condición [a] [b]` se escribe `if condición then a else b`"#),
        ("functions are written `fn name(x) = x * 2`, without parameters `fn hello() = print(\"hi\")`, and anonymous ones `fn(x) = x * 2`", r#"las funciones se escriben `fn nombre(x) = x * 2`, sin parámetros `fn hola() = print("hola")`, y las anónimas `fn(x) = x * 2`"#),
        ("errors are values in Rythme: an operation that may fail gives `Ok(value)` or `Err(message)`; `unwrap_or(result default)` keeps a default", r#"los errores son valores en Rythme: una operación que puede fallar da `Ok(valor)` o `Err(mensaje)`; `unwrap_or(resultado por_defecto)` guarda un valor por defecto"#),
        ("there is no `make`: write a record directly, like `{{name: \"Ada\" age: 36}}`, or a changed copy, `{{..person age: 37}}`", r#"no hay `make`: escribe directamente un registro, como `{{nombre: "Ada" edad: 36}}`, o una copia cambiada, `{{..persona edad: 37}}`"#),
        ("write `get(list i)`: an Option, with positions counted from 0 (`get(xs 1)` is the second element); `xs[1]` stops the program if it is missing", r#"escribe `get(lista i)`: una Option, con las posiciones contadas desde 0 (`get(xs 1)` es el segundo elemento); `xs[1]` detiene el programa si falta"#),
        ("`rythme help builtins` lists every built-in function, and `help(f)` explains one", r#"`rythme help builtins` lista todas las funciones integradas, y `help(f)` explica una"#),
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
            r#"SI VIENES DE REBOL

REBOL mostró que un lenguaje puede ser pequeño y hacer mucho: unas pocas
palabras que dicen lo que hacen, una sola palabra para leer un archivo o una
página web, valores que se pueden mostrar y volver a leer. Rythme guarda ese
espíritu, con valores que nunca cambian y errores que son valores:

  page = read("https://example.com")                  # read http://example.com
  unwrap(write_file("copy.html" unwrap_or(page "")))  # write %copy.html page
  name = input("¿Tu nombre? ")                        # name: ask "¿Tu nombre? "
  print(join(["Hola, " name "!"]))                    # print rejoin ["Hola, " name "!"]
  [1 2 3] |> debug |> sum |> print                    # probe muestra [1 2 3], luego 6

Igual que en REBOL
  palabras claras               print debug input read write_file now random
  preguntas                     is_empty file_exists is_some is_none
                                is_even is_odd (una pregunta da true o false)
  símbolos                      :ok, como 'ok en REBOL (una palabra como valor)
  bloques sin comas             [1 2 3], f(a b), print(a b), {nombre: "Ada" edad: 36};
                                first, last, reverse, sort, unique (first y
                                last dan una Option)
  la ayuda                      help(map), rythme help map; rythme help
                                builtins lista todas las funciones, como what

Los nombres de REBOL de Rythme 1, retirados en Rythme 2.0 (rythme fix escribe los nuevos)
  probe → debug, ask → input, form → text, mold → inspect, rejoin → join,
  length? → len, uppercase → upper, lowercase → lower, foreach → each,
  map_each → map, remove_each → reject, found? → is_some, none? → is_none,
  write → write_file, exists? → file_exists, info? → file_info,
  delete → delete_file, make_dir → create_folder, enbase → base64_encode,
  debase → base64_decode, dehex → url_decode, wait → sleep, quit → exit.
  read da el texto de un archivo, o de una dirección web.

Lo que se escribe de otra forma
  x: 10                         x = 10 (x: Int = 10 también da su tipo)
  %notes.txt                    "notes.txt": un archivo se nombra con un texto
  'ok                           :ok
  func [x] [x * 2]              fn(x) = x * 2, o fn double(x) = x * 2
  does [print "hola"]           fn hola() = print("hola")
  either c [a] [b], if c [a]    if c then a else b, if c then a
  loop 3 [...], repeat i 3 [...]
                                for i in 1..3 do ... end
  foreach x xs [...]            for x in xs do ... end, o each(xs f)
  f a b                         f(a b)
  ; un comentario               # un comentario
  obj/campo, make object! [...] obj.campo, y los registros
                                {nombre: "Ada" edad: 36}
  append xs 4                   push(xs 4): una lista nueva, xs no cambia
  pick xs 2                     get(xs 1): una Option, posiciones desde 0
  attempt [...], try            Ok(x) o Err(mensaje), y ? para pasarlo
  switch, case                  match valor ... end, un caso por línea
  parse                         split, find_all, captures: expresiones
                                regulares (rythme help regex)

Los operadores siguen las reglas de las matemáticas, no el orden de la línea:
1 + 2 * 3 vale 7 (REBOL da 9). Escribe (1 + 2) * 3 para obtener 9."#,
        ),
        ("Reads a whole text from a file or from a web address (http:// or https://), as REBOL does: `Ok(text)`, or `Err(message)`. The same as `read_file` for a file and `http_get` for a web address; `write_file` writes it back.", "Lee todo un texto de un archivo o de una dirección web (http:// o https://), como hace REBOL: `Ok(texto)`, o `Err(mensaje)`. Lo mismo que `read_file` para un archivo y `http_get` para una dirección web; `write_file` lo vuelve a escribir."),
        // src/tools.rs, src/project.rs, src/cli.rs: rythme install facile
        ("download the dependencies of the project; rythme install facile installs Facile, the web framework", "descargar las dependencias del proyecto; rythme install facile instala Facile, el framework web"),
        (r#"`rythme install` installs the dependencies of `rythme.toml`, or Facile with `rythme install facile` (not `{a}`)
see `rythme help projects`"#, r#"`rythme install` instala las dependencias de `rythme.toml`, o Facile con `rythme install facile` (no `{a}`)
consulta `rythme help projects`"#),
        ("`{name}` needs a value", "`{name}` necesita un valor"),
        ("unknown option `{other}`: `rythme install facile [--version v0.2.0] [--dir FOLDER]`", "opción desconocida `{other}`: `rythme install facile [--version v0.2.0] [--dir CARPETA]`"),
        ("Facile has no ready-to-use program for this system ({os} {arch}): it runs on Linux and macOS, and on Windows in WSL", "Facile no tiene un programa listo para usar en este sistema ({os} {arch}): funciona en Linux y macOS, y en Windows dentro de WSL"),
        ("Downloading {asset} ({version})...", "Descargando {asset} ({version})..."),
        ("could not download {from}: {e}", "no se pudo descargar {from}: {e}"),
        ("{asset} is not listed in SHA256SUMS", "{asset} no está en SHA256SUMS"),
        ("the SHA-256 checksum of {asset} is wrong (expected {expected}, got {actual}); nothing was installed", "la suma SHA-256 de {asset} es incorrecta (se esperaba {expected}, se obtuvo {actual}); no se ha instalado nada"),
        ("Checksum verified (SHA-256).", "Suma de comprobación verificada (SHA-256)."),
        ("could not extract {asset}: {e}", "no se pudo extraer {asset}: {e}"),
        (r#"Facile {version} is installed: {shown}
Try it: facile new my-app, then facile dev my-app
"#, r#"Facile {version} está instalado: {shown}
Pruébalo: facile new mi-app, luego facile dev mi-app
"#),
        // The registry of packages: src/registry.rs, src/packages.rs, src/project.rs, src/cli.rs
        ("search the registry of packages", "buscar en el registro de paquetes"),
        ("what the registry says of a package: its versions, license and owners", "lo que el registro dice de un paquete: sus versiones, su licencia y sus propietarios"),
        ("add a package of the registry to the project, then install it", "añadir un paquete del registro al proyecto, y luego instalarlo"),
        ("check a package, then send it to the registry (--dry-run: only show what it sends)", "comprobar un paquete, y luego enviarlo al registro (--dry-run: solo mostrar lo que envía)"),
        ("withdraw a version from the registry (--undo brings it back)", "retirar una versión del registro (--undo la restablece)"),
        ("keep an API token of the registry, read from the standard input", "guardar un token de API del registro, leído en la entrada estándar"),
        ("forget the API token of the registry", "olvidar el token de API del registro"),
        (
            r#"  --format json   the packages found as JSON
  --update        with a package index: download its newest copy first
  Without words, every package (on a registry, the 100 newest)."#,
            r#"  --format json   los paquetes encontrados en JSON
  --update        con un índice de paquetes: descargar antes su copia más reciente
  Sin palabras, todos los paquetes (en un registro, los 100 más recientes)."#,
        ),
        (
            r#"  --format json   the package and its versions as JSON
  --update        with a package index: download its newest copy first"#,
            r#"  --format json   el paquete y sus versiones en JSON
  --update        con un índice de paquetes: descargar antes su copia más reciente"#,
        ),
        (
            r#"  NAME@RANGE      a range of versions, like mathlib@1.2; without a range,
                  the newest version
  rythme.toml gets the range, rythme.lock the exact version and its checksum."#,
            r#"  NOMBRE@RANGO    un rango de versiones, como mathlib@1.2; sin rango,
                  la versión más reciente
  rythme.toml recibe el rango, rythme.lock la versión exacta y su suma de control."#,
        ),
        (
            r#"  Checks rythme.toml, rythme check and rythme test, makes the archive
  (rythme.toml, the .ry files, README, LICENSE, CHANGELOG), shows its files,
  then sends it with the token of rythme login (or RYTHME_TOKEN).
  --dry-run         check and show, send nothing
  --verify FILE...  with a package index of git: its check of its entries"#,
            r#"  Comprueba rythme.toml, rythme check y rythme test, hace el archivo
  (rythme.toml, los archivos .ry, README, LICENSE, CHANGELOG), muestra sus
  archivos, y luego lo envía con el token de rythme login (o RYTHME_TOKEN).
  --dry-run         comprobar y mostrar, no enviar nada
  --verify ARCHIVO...  con un índice de paquetes de git: la comprobación de sus entradas"#,
        ),
        (
            r#"  A withdrawn version is never chosen again, but the projects whose
  rythme.lock has it still install it. --undo brings it back. Owners only."#,
            r#"  Una versión retirada ya no se elige nunca, pero los proyectos cuyo
  rythme.lock la tiene la siguen instalando. --undo la restablece. Solo los propietarios."#,
        ),
        (
            r#"  Paste a token made on the account page of the registry; it is kept in
  RYTHME_HOME/credentials.toml, readable only by you. Also: rythme login < file."#,
            r#"  Pega un token creado en la página de la cuenta del registro; se guarda en
  RYTHME_HOME/credentials.toml, legible solo por ti. También: rythme login < archivo."#,
        ),
        ("no version of `{name}` on the registry {url} fits `{range}`", "ninguna versión de `{name}` del registro {url} encaja con `{range}`"),
        ("give a `registry` or an `index`, not both", "indica un `registry` o un `index`, no los dos"),
        ("`registry` is a registry of packages (https://...), `index` a package index of git or a folder", "`registry` es un registro de paquetes (https://...), `index` un índice de paquetes de git o una carpeta"),
        ("owners", "propietarios"),
        ("Its page: {}", "Su página: {}"),
        ("`{name}` came from {from}: it now comes from the registry", "`{name}` venía de {from}: ahora viene del registro"),
        ("the registry shows it, and needs it", "el registro lo muestra, y lo necesita"),
        ("no API token for the registry {url}", "ningún token de API para el registro {url}"),
        ("Checking `{name}` {version} before publishing it on {url}", "Comprobando `{name}` {version} antes de publicarlo en {url}"),
        (r#"`{f}` cannot go into the archive: a path of at most 512 characters, without `\`, `:` or control characters"#, r#"`{f}` no puede ir en el archivo: una ruta de 512 caracteres como mucho, sin `\`, `:` ni caracteres de control"#),
        ("{n} files: the registry takes at most {max}", "{n} archivos: el registro acepta {max} como mucho"),
        ("The archive {name}-{version}.tar.gz: {n} file(s), {size} bytes", "El archivo {name}-{version}.tar.gz: {n} archivo(s), {size} bytes"),
        ("  {f} ({bytes} bytes)", "  {f} ({bytes} bytes)"),
        ("  checksum: {checksum}", "  suma de control: {checksum}"),
        ("the archive of `{name}` {version} is too large for the registry", "el archivo de `{name}` {version} es demasiado grande para el registro"),
        ("at most 10 MB, and 64 MB once unpacked", "10 MB como mucho, y 64 MB una vez descomprimido"),
        ("Nothing was sent (--dry-run): `rythme publish` sends it to {url}", "No se envió nada (--dry-run): `rythme publish` lo envía a {url}"),
        ("Sending it to {url}", "Enviándolo a {url}"),
        ("✓ Published `{name}` {version} on {url}: {page}", "✓ `{name}` {version} publicado en {url}: {page}"),
        ("Anyone can add it to a project with `rythme add {name}`; `rythme yank {name}@{version}` withdraws this version", "Cualquiera puede añadirlo a un proyecto con `rythme add {name}`; `rythme yank {name}@{version}` retira esta versión"),
        ("which version? Example: rythme yank mathlib@1.2.0 (and rythme yank mathlib@1.2.0 --undo to bring it back)", "¿qué versión? Ejemplo: rythme yank mathlib@1.2.0 (y rythme yank mathlib@1.2.0 --undo para restablecerla)"),
        ("like `rythme yank {name}@1.2.0`", "como `rythme yank {name}@1.2.0`"),
        ("`{name}` {version} is back on {url}: it can be chosen again", "`{name}` {version} vuelve a estar en {url}: se puede elegir de nuevo"),
        ("Withdrew `{name}` {version} on {url}: it is no longer chosen, but the projects whose `rythme.lock` has it still install it", "`{name}` {version} retirado de {url}: ya no se elige, pero los proyectos cuyo `rythme.lock` lo tiene lo siguen instalando"),
        (
            r#"`rythme login` reads the token from its standard input, never from the command line (`{a}`), which the shell keeps in its history
run `rythme login`, then paste the token"#,
            r#"`rythme login` lee el token en su entrada estándar, nunca en la línea de comandos (`{a}`), que el shell guarda en su historial
ejecuta `rythme login`, y luego pega el token"#,
        ),
        ("Paste an API token of {url} (made on {page}), then press Enter:", "Pega un token de API de {url} (creado en {page}), y luego pulsa Intro:"),
        ("no token was given", "no se dio ningún token"),
        ("this is not an API token: one word, without spaces or quotes", "esto no es un token de API: una sola palabra, sin espacios ni comillas"),
        ("Token kept for {url} in {shown} (readable only by you)", "Token guardado para {url} en {shown} (legible solo por ti)"),
        ("The variable RYTHME_TOKEN is set: it is used instead", "La variable RYTHME_TOKEN está definida: es la que se usa"),
        ("`rythme logout` takes no argument (`{a}`)", "`rythme logout` no acepta argumentos (`{a}`)"),
        ("Logged out of {url}: its token was removed from {shown}", "Sesión cerrada en {url}: su token se quitó de {shown}"),
        ("No token was kept for {url}", "No había ningún token guardado para {url}"),
        ("The variable RYTHME_TOKEN is still set", "La variable RYTHME_TOKEN sigue definida"),
        ("the registry, version {range}", "el registro, versión {range}"),
        ("{range} from the registry ({how})", "{range} desde el registro ({how})"),
        ("the registry gives `{dep_name}` {wanted}, but its `rythme.toml` says `{found}` {version}", "el registro da `{dep_name}` {wanted}, pero su `rythme.toml` dice `{found}` {version}"),
        ("tell the maintainers of the registry", "avisa a los responsables del registro"),
        ("`{u}` is not the address of a registry: write `https://...` (`http://` only for this computer: 127.0.0.1 or localhost)", "`{u}` no es la dirección de un registro: escribe `https://...` (`http://` solo para este ordenador: 127.0.0.1 o localhost)"),
        ("the program `tar` was not found", "no se encontró el programa `tar`"),
        ("Rythme uses tar to make and open the archives of packages", "Rythme usa tar para hacer y abrir los archivos de los paquetes"),
        ("install it: it comes with Windows 10, macOS and Linux", "instálalo: viene con Windows 10, macOS y Linux"),
        ("tar failed: {said}", "tar falló: {said}"),
        ("set by `registry` in `rythme.toml`", "indicado por `registry` en `rythme.toml`"),
        ("set by the variable RYTHME_REGISTRY", "indicado por la variable RYTHME_REGISTRY"),
        ("the program `curl` was not found", "no se encontró el programa `curl`"),
        ("Rythme uses curl to reach the registry of packages", "Rythme usa curl para llegar al registro de paquetes"),
        ("install it: it comes with Windows 10, macOS and most Linux systems (on Debian or Ubuntu: sudo apt install curl)", "instálalo: viene con Windows 10, macOS y la mayoría de los sistemas Linux (en Debian o Ubuntu: sudo apt install curl)"),
        ("cannot reach the registry {url}", "no se puede llegar al registro {url}"),
        ("curl says: {said}", "curl dice: {said}"),
        ("check the connection to the network; with `rythme.lock` and the packages already downloaded, `rythme install` needs no network", "comprueba la conexión a la red; con `rythme.lock` y los paquetes ya descargados, `rythme install` no necesita la red"),
        ("the registry {url} refused the API token", "el registro {url} rechazó el token de API"),
        ("you are not an owner of `{name}` on {url}", "no eres propietario de `{name}` en {url}"),
        ("only its owners publish and withdraw its versions: choose another `name` in `rythme.toml`, or ask an owner", "solo sus propietarios publican y retiran sus versiones: elige otro `name` en `rythme.toml`, o pídeselo a un propietario"),
        ("{what} is not on the registry {url}", "{what} no está en el registro {url}"),
        ("{what} is already published on {url}", "{what} ya está publicado en {url}"),
        ("a published version never changes: raise `version` in `rythme.toml`", "una versión publicada no cambia nunca: aumenta `version` en `rythme.toml`"),
        ("the archive of {what} is too large for the registry", "el archivo de {what} es demasiado grande para el registro"),
        ("the registry {url} refused {what}", "el registro {url} rechazó {what}"),
        ("fix `rythme.toml` as it says, then run `rythme publish` again", "corrige `rythme.toml` como dice, y luego vuelve a ejecutar `rythme publish`"),
        ("too many requests to the registry {url}", "demasiadas peticiones al registro {url}"),
        ("wait a minute, then try again", "espera un minuto, y luego vuelve a intentarlo"),
        ("the registry {url} cannot reach its storage right now", "el registro {url} no puede llegar a su almacenamiento en este momento"),
        ("try again in a moment", "vuelve a intentarlo dentro de un momento"),
        ("the registry {url} refused the request for {what}", "el registro {url} rechazó la petición para {what}"),
        ("the registry {url} answered {status} for {what}", "el registro {url} respondió {status} para {what}"),
        ("the registry says: {said}", "el registro dice: {said}"),
        ("the registry {url} sent an answer that Rythme cannot read", "el registro {url} envió una respuesta que Rythme no sabe leer"),
        ("check the address of the registry (`registry` in `rythme.toml`, or the variable RYTHME_REGISTRY)", "comprueba la dirección del registro (`registry` en `rythme.toml`, o la variable RYTHME_REGISTRY)"),
        ("make an API token on {page}, then give it to `rythme login` (or to the variable RYTHME_TOKEN)", "crea un token de API en {page}, y luego dáselo a `rythme login` (o a la variable RYTHME_TOKEN)"),
        ("no package `{name}` on the registry {url}", "ningún paquete `{name}` en el registro {url}"),
        ("the registry gives another checksum for `{name}` {version} than `rythme.lock`", "el registro da otra suma de control para `{name}` {version} que `rythme.lock`"),
        (
            r#"expected: {checksum}
found:    {}"#,
            r#"esperada:   {checksum}
encontrada: {}"#,
        ),
        ("a published version never changes: do not use this version, and tell the maintainers of the registry", "una versión publicada no cambia nunca: no uses esta versión, y avisa a los responsables del registro"),
        ("the archive of `{name}` {version} does not have its checksum", "el archivo de `{name}` {version} no tiene su suma de control"),
        (
            r#"expected: {checksum}
found:    {found}"#,
            r#"esperada:   {checksum}
encontrada: {found}"#,
        ),
        ("do not use this version; tell the maintainers of the registry", "no uses esta versión; avisa a los responsables del registro"),
        ("the archive of `{name}` {version} is refused: {why}", "el archivo de `{name}` {version} se rechaza: {why}"),
        ("more than {MAX_FILES} files", "más de {MAX_FILES} archivos"),
        ("the path `{}` goes out of its folder", "la ruta `{}` sale de su carpeta"),
        ("`{}` is not a plain file", "`{}` no es un archivo normal"),
        ("it has no `rythme.toml` at its root", "no tiene `rythme.toml` en su raíz"),
        ("`{shown}` cannot be read", "`{shown}` no se puede leer"),
        ("delete it, then run `rythme login` again", "bórralo, y luego vuelve a ejecutar `rythme login`"),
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
            r#"PAQUETES Y EL REGISTRO

Por ahora no hay un registro público: un paquete viene de git o de una
carpeta (`rythme help projects`), o de un registro que tú eliges, con
`registry = "https://packages.example.org"` en rythme.toml o la variable
RYTHME_REGISTRY. Las cuentas y sus tokens de API se crean en sus páginas. Un
índice de paquetes de git o una carpeta, como antes: `index = "..."` en
rythme.toml, o RYTHME_INDEX.

Con un registro elegido:

  rythme search vectores     # los paquetes cuyo nombre, descripción o palabras clave lo dicen
  rythme info mathlib        # su descripción, licencia, propietarios, versiones
  rythme add mathlib         # añade `mathlib = { version = "^1.2.0" }` a rythme.toml,
                             #   y luego lo instala (rythme.lock guarda la versión y su suma de control)
  rythme add mathlib@1.1     # un rango de versiones a tu elección
  rythme update              # la versión más reciente del rango de cada dependencia
  rythme login               # guarda un token de API, pegado en la entrada estándar
  rythme publish             # comprueba tu paquete, y luego lo envía (--dry-run: solo lo muestra)
  rythme audit               # ¿son los paquetes instalados los que se firmaron?
  rythme yank mathlib@1.2.0  # retira una versión (--undo la restablece)

Una dependencia del registro da un rango de versiones:

  [dependencies]
  mathlib = { version = "^1.2.0" }    # 1.2.0 o más reciente, por debajo de 2.0.0 (por defecto)
  geometria = { version = "~0.3.1" }  # 0.3.x, desde 0.3.1
  herramientas = { version = "=1.0.0" }  # exactamente esta

`rythme install` toma la versión de rythme.lock mientras esté en el rango,
y `rythme update` la más reciente; una versión retirada no se elige nunca,
pero un proyecto cuyo rythme.lock la tiene la sigue instalando.

Seguridad: los nombres son nombres Rythme (sin `/`, sin `..`), al registro
se llega con https, cada archivo debe tener la suma de control del registro
(y de rythme.lock), sus archivos deben quedarse en su carpeta, y nada de un
paquete se ejecuta cuando se instala.

Publicar: crea un token de API en la página de la cuenta del registro,
dáselo a `rythme login` (guardado en RYTHME_HOME/credentials.toml, legible
solo por ti; o la variable RYTHME_TOKEN), y luego `rythme publish` comprueba
rythme.toml (descripción, licencia), `rythme check` y `rythme test`, y envía
rythme.toml, los archivos .ry, README, LICENSE y CHANGELOG. Una versión
publicada no cambia nunca.

`rythme publish` firma el paquete con tu clave (RYTHME_HOME/signing.key,
creada la primera vez, o la variable RYTHME_SIGNING_KEY). rythme.lock guarda
esta clave y rechaza una versión siguiente firmada con otra: guarda una copia
del archivo y no se lo enseñes a nadie."#,
        ),
        ("make one program to give away, which runs without Rythme", "hacer un programa para regalar, que funciona sin Rythme"),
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
  `codesign --force -s - PROGRAM` on the Mac."#, r#"  -o SALIDA       el programa que se escribe (por defecto el nombre del archivo
                  sin .ry, con .exe para Windows)
  --native        código máquina: el mismo programa, a menudo varias veces más
                  rápido (descarga su compilador la primera vez)
  --for SISTEMA   para otro sistema: linux-x86_64, linux-arm64, macos-arm64,
                  macos-x86_64, windows-x86_64, windows-arm64, o wasm
                  (WebAssembly: un solo archivo para todos); descarga
                  el rythme de ese sistema
  El programa se comprueba primero, y contiene cada archivo que usa. Sus
  argumentos son todos para args() y options(). En la raíz de un proyecto,
  `rythme build` hace su programa. Hecho para macOS en otro sistema, puede
  necesitar `codesign --force -s - PROGRAMA` en el Mac."#),
        ("this program, made by `rythme build`, is damaged: build it again", "este programa, hecho por `rythme build`, está dañado: vuelve a construirlo"),
        ("see `rythme build --help`", "ver `rythme build --help`"),
        ("unknown system `{value}` for `--for`: write one of {known}", "sistema desconocido `{value}` para `--for`: escribe uno de {known}"),
        ("unknown option `{a}`: `rythme build FILE.ry [-o OUTPUT] [--native] [--for SYSTEM]`", "opción desconocida `{a}`: `rythme build ARCHIVO.ry [-o SALIDA] [--native] [--for SISTEMA]`"),
        ("cannot run `{}`: {e}", "no se puede lanzar `{}`: {e}"),
        ("`--native` does not exist for {system} yet, only for {known}; without it, `rythme build` works here too", "`--native` aún no existe para {system}, solo para {known}; sin ella, `rythme build` también funciona aquí"),
        ("Kept in {} for the next times.", "Guardado en {} para las próximas veces."),
        ("`--native` makes a program for this computer only: leave out `--for`, or `--native`", "`--native` hace un programa solo para este ordenador: quita `--for`, o `--native`"),
        (" (machine code)", " (código máquina)"),
        ("code that holds this many values at once (make several functions of it)", "código que guarda tantos valores a la vez (haz varias funciones con él)"),
        ("a constructor used as a value", "un constructor usado como valor"),
        ("a list used in this way", "una lista usada de esta manera"),
        ("`{}`, a function whose name changes", "`{}`, una función cuyo nombre cambia"),
        ("a function used as a value in this way", "una función usada como valor de esta manera"),
        ("`{}` used as a value", "`{}` usado como valor"),
        ("{at}: not supported in machine code yet: {what}", "{at}: todavía no es posible en código máquina: {what}"),
        ("`{shown}` is a file of the program: choose another name with `-o`", "`{shown}` es un archivo del programa: elige otro nombre con `-o`"),
        ("the program is too large", "el programa es demasiado grande"),
        ("nothing was built: without `--native`, `rythme build` makes a program of it", "no se ha construido nada: sin `--native`, `rythme build` hace un programa con él"),
        ("two constructors named `{}`", "dos constructores llamados `{}`"),
        ("`rythme build` makes one program at a time, from one file (not also `{a}`)", "`rythme build` hace un programa a la vez, a partir de un archivo (no también `{a}`)"),
        ("which file? Example: rythme build hello.ry", "¿qué archivo? Ejemplo: rythme build hola.ry"),
        ("✗ {shown}: {n} error(s), nothing was built", "✗ {shown}: {n} error(es), no se ha construido nada"),
        ("`{out_shown}` is a folder: give the name of the program to write, like `-o {out_shown}/program`", "`{out_shown}` es una carpeta: da el nombre del programa que se escribe, como `-o {out_shown}/programa`"),
        ("the program cannot be written over `{out_shown}`: choose another name with `-o`", "el programa no puede reemplazar `{out_shown}`: elige otro nombre con `-o`"),
        ("cannot find the program rythme itself: {e}", "no se encuentra el propio programa rythme: {e}"),
        (r#"Built {out_shown} for {target}{kind}: {count} Rythme file(s), {size} MB.
It runs without Rythme: {start}
"#, r#"{out_shown} está construido para {target}{kind}: {count} archivo(s) Rythme, {size} MB.
Funciona sin Rythme: {start}
"#),
        ("warning: `codesign --force -s - {shown}` failed: {said}", "atención: `codesign --force -s - {shown}` ha fallado: {said}"),
        ("On the Mac, if macOS refuses to start it, sign it again there: codesign --force -s - {shown}", "En el Mac, si macOS se niega a lanzarlo, fírmalo de nuevo allí: codesign --force -s - {shown}"),
        ("the SHA-256 checksum of {asset} is wrong (expected {expected}, got {actual}); nothing was built", "la suma SHA-256 de {asset} es incorrecta (se esperaba {expected}, se obtuvo {actual}); no se ha construido nada"),
        ("it does not contain {name}", "no contiene {name}"),
        ("the rythme {version} of {target} cannot run programs made by `rythme build` (it was made before them); nothing was built", "el rythme {version} de {target} no sabe ejecutar los programas hechos por `rythme build` (es anterior a ellos); no se ha construido nada"),
        ("a port goes from 0 to 65535, not {p}", "un puerto va de 0 a 65535, no {p}"),
        ("`serve` needs a port, like 8080, or an address, like \"0.0.0.0:8080\", not {got}", "`serve` necesita un puerto, como 8080, o una dirección, como \"0.0.0.0:8080\", no {got}"),
        ("Serving on http://{at} (Ctrl-C to stop)", "Servidor en http://{at} (Ctrl-C para detenerlo)"),
        ("{address} is already used by another program: choose another port, or stop that program", "{address} ya lo usa otro programa: elige otro puerto, o detén ese programa"),
        ("permission denied to listen on {address}: the ports below 1024 need special rights, choose one like 8080", "permiso denegado para escuchar en {address}: los puertos por debajo de 1024 requieren derechos especiales, elige uno como 8080"),
        ("cannot listen on {address}: {e}", "no se puede escuchar en {address}: {e}"),
        ("the function given to `serve` must return a text or a record {{status headers body}}, but it returned {got}", "la función dada a `serve` debe devolver un texto o un registro {{status headers body}}, pero devolvió {got}"),
        ("the status of a response is a whole number from 100 to 599, like 200 or 404, not {got}", "el estado de una respuesta es un número entero de 100 a 599, como 200 o 404, no {got}"),
        ("a header of a response cannot hold a line break or a control character, and its name is a word without `:` or space", "una cabecera de respuesta no puede contener un salto de línea ni un carácter de control, y su nombre es una palabra sin `:` ni espacio"),
        ("the body of a response is a text, not {got}: `to_json(value)` or `text(value)` makes one", "el cuerpo de una respuesta es un texto, no {got}: `to_json(valor)` o `text(valor)` crean uno"),
        ("a response has the fields `status`, `headers` and `body`, not `{other}`", "una respuesta tiene los campos `status`, `headers` y `body`, no `{other}`"),
        ("`move_cursor` counts rows and columns from 0 (the top left corner), so it needs numbers from 0 to 99999, not {row} and {column}", "`move_cursor` cuenta las filas y las columnas desde 0 (la esquina superior izquierda), así que necesita números de 0 a 99999, no {row} y {column}"),
        ("the output of the program is not a terminal (but a file, another program or a test), so it has no size", "la salida del programa no es una terminal (sino un archivo, otro programa o una prueba), así que no tiene tamaño"),
        ("the terminal does not tell its size (the variables COLUMNS and LINES can give it)", "la terminal no indica su tamaño (las variables COLUMNS y LINES pueden darlo)"),
        ("`style` needs a style like :red, or a list of styles like [:bold :green], not {got}", "`style` necesita un estilo como :red, o una lista de estilos como [:bold :green], no {got}"),
        ("unknown style `:{name}`: the styles are {styles}", "estilo desconocido `:{name}`: los estilos son {styles}"),
        ("`{f}` reads the keys of a terminal, but this program does not run in one (its input or its output is a file, another program or a test): run it in a terminal, or read lines with `input`", "`{f}` lee las teclas de una terminal, pero este programa no se ejecuta en una (su entrada o su salida es un archivo, otro programa o una prueba): ejecútalo en una terminal, o lee líneas con `input`"),
        ("`{f}` cannot read the keys one by one on this system: read lines with `input`", "`{f}` no puede leer las teclas una por una en este sistema: lee líneas con `input`"),
        ("`{f}` is not available in the browser: the playground has no terminal and no network. Run the program on your computer: rythme file.ry", "`{f}` no está disponible en el navegador: el playground no tiene terminal ni red. Ejecuta el programa en tu ordenador: rythme archivo.ry"),
        ("`{f}` is not available in `rythme.wasm`: a program in WebAssembly has files, but no network, no keys and no other programs. Run it with the Rythme of your computer: rythme file.ry", "`{f}` no está disponible en `rythme.wasm`: un programa en WebAssembly tiene archivos, pero ni red, ni teclas, ni otros programas. Ejecútalo con el Rythme de tu ordenador: rythme archivo.ry"),
        ("`{f}` is not available in the sandbox: a program run by a tool (`--sandbox`) has no keyboard and no network. Run it yourself: rythme file.ry", "`{f}` no está disponible en el entorno aislado: un programa lanzado por una herramienta (`--sandbox`) no tiene teclado ni red. Ejecútalo tú mismo: rythme archivo.ry"),
        ("the keyboard input was closed: no more keys to read", "la entrada del teclado se cerró: no quedan teclas por leer"),
        ("`read_key_timeout` waits a number of milliseconds from 0 to 86400000 (a day), not {ms}", "`read_key_timeout` espera un número de milisegundos de 0 a 86400000 (un día), no {ms}"),
        ("cannot use the terminal: {e}", "no se puede usar la terminal: {e}"),
        ("cannot read the keyboard: {e}", "no se puede leer el teclado: {e}"),
        ("The terminal: screen, colors, keys", "La terminal: pantalla, colores, teclas"),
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
Not available in the playground. A whole one: the example server."#, r#"UN PEQUEÑO SERVIDOR WEB

serve(port handler) responde a cada petición hecha a http://localhost:port
con lo que la función handler da para ella. Funciona hasta Ctrl-C.

  fn answer(request) =
    match request.path
      "/" -> "Hello!"
      "/hello" -> "Hello, {unwrap_or(get(request.query "name") "you")}!"
      _ -> {status: 404 body: "Not found"}
    end
  serve(8080 answer)      # luego abre http://localhost:8080/hello?name=Ada

La petición: un registro
  method    "GET", "POST"...
  path      "/hello" (decodificado: %20 es un espacio)
  query     dict("name" => "Ada"), de ?name=Ada
  headers   dict("user-agent" => "..."), los nombres en minúsculas
  body      el texto enviado (POST, PUT), "" si no

La respuesta: un texto (estado 200), o un registro cuyos campos pueden faltar
  {status: 404 headers: {"content-type": "text/css"} body: "..."}
  Sin content-type: HTML si el cuerpo empieza por <, JSON por { o [,
  texto si no. to_json(valor) escribe JSON; parse_json lee un cuerpo.

serve da Err(mensaje) cuando no puede escuchar (el puerto ya está en uso).
serve(8080 answer) solo responde a este ordenador; serve("0.0.0.0:8080" answer)
responde también a los demás. Cada petición se escribe en la salida de error.

Una petición a la vez. Una petición que no es HTTP válido recibe una respuesta
400 (o 408, 411, 413, 431, 505) y el servidor sigue; un error en handler
responde 500 y detiene el programa con su mensaje. handler es una función
corriente: pruébala sin ningún servidor.
  request = {method: "GET" path: "/" query: dict([]) headers: dict([]) body: ""}
  assert_eq(answer(request) "Hello!")
No disponible en el playground. Un servidor completo: el ejemplo server."#),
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

A whole game to read: the example snake."#, r#"LA TERMINAL: COLORES, CURSOR, TECLAS

Para menús, juegos y herramientas que usan toda la terminal.

Colores y estilos
  print(style("Game over" [:bold :red]))
  print(style("ok" :green) "all good")
  colores      :black :red :green :yellow :blue :magenta :cyan :white :gray
  fondos       :on_red, :on_blue... (los mismos colores)
  estilos      :bold :dim :italic :underline :reverse

La pantalla
  clear_screen()               # una pantalla vacía, el cursor arriba a la izquierda
  move_cursor(row column)      # contadas desde 0: move_cursor(0 0) es arriba a la izquierda
  hide_cursor()  show_cursor() # el final del programa lo vuelve a mostrar
  terminal_size()              # Ok({columns: 80 rows: 24}), o Err(mensaje)
  draw_screen(lines)           # una imagen entera de una vez, sin parpadeo

Las teclas, una a una, sin Intro
  read_key()                   # Ok("a"), Ok(:up)...: espera una tecla
  read_key_timeout(100)        # Ok(Some(tecla)), u Ok(None) tras 100 ms
  Un carácter es un texto: "a", "A", " ", "é". Las demás teclas son símbolos:
  :up :down :left :right :enter :escape :backspace :tab :delete :insert
  :home :end :page_up :page_down :f1 ... :f12 :ctrl_a ... :ctrl_z
  Las teclas pulsadas no se muestran. Ctrl-C sigue deteniendo el programa, y
  la terminal vuelve a ser como antes, como al final del programa; `input`
  vuelve a leer líneas enteras.

Un juego: una función que se llama con el estado siguiente
  fn play(game) =
    match read_key_timeout(150)
      Ok(Some("q")) -> game.score
      Ok(key) -> play(step(game key))   # key: Some(t), o None a tiempo
      Err(e) -> game.score
    end
  donde step mueve todo un paso y dibuja la imagen con draw_screen.

Fuera de una terminal (un archivo, otro programa, las pruebas, el playground):
style da el texto tal cual, clear_screen y move_cursor no escriben nada,
draw_screen muestra las líneas, terminal_size y read_key dan Err. NO_COLOR quita
los colores; CLICOLOR_FORCE=1 los mantiene en un archivo.

Un juego completo para leer: el ejemplo snake."#),
        ("Starts a small web server on a port of this computer (with 8080: http://localhost:8080) and answers each request with what `handler` gives. It receives a record `{method path query headers body}` (`query` and `headers` are dicts of texts, the names of headers in lower case) and returns a text, or a record `{status headers body}` (each field may be left out). Runs until Ctrl-C, one request at a time; gives `Err(message)` if the port cannot be used. An address like \"0.0.0.0:8080\" also answers other computers. Not available in the playground.", "Lanza un pequeño servidor web en un puerto de este ordenador (con 8080: http://localhost:8080) y responde a cada petición con lo que da `handler`. Recibe un registro `{method path query headers body}` (`query` y `headers` son diccionarios de textos, los nombres de las cabeceras en minúsculas) y devuelve un texto, o un registro `{status headers body}` (cada campo puede faltar). Funciona hasta Ctrl-C, una petición a la vez; da `Err(mensaje)` si el puerto no se puede usar. Una dirección como \"0.0.0.0:8080\" responde también a otros ordenadores. No disponible en el playground."),
        ("Clears the screen of the terminal and puts the cursor in the top left corner. Does nothing when the output is not a terminal (a file, another program).", "Borra la pantalla de la terminal y pone el cursor en la esquina superior izquierda. No hace nada cuando la salida no es una terminal (un archivo, otro programa)."),
        ("Puts the cursor of the terminal at a row and a column, counted from 0 from the top left corner: what is printed next starts there. Does nothing when the output is not a terminal.", "Pone el cursor de la terminal en una fila y una columna, contadas desde 0 desde la esquina superior izquierda: lo que se muestre después empieza ahí. No hace nada cuando la salida no es una terminal."),
        ("Hides the cursor of the terminal, for a game or an animation. `show_cursor` shows it again, and so does the end of the program (Ctrl-C too).", "Oculta el cursor de la terminal, para un juego o una animación. `show_cursor` lo vuelve a mostrar, y también el final del programa (Ctrl-C también)."),
        ("Shows the cursor of the terminal again, after `hide_cursor`.", "Vuelve a mostrar el cursor de la terminal, después de `hide_cursor`."),
        ("The text with a color or a style for the terminal: a style like `:red`, or a list like `[:bold :green]`. Colors: :black :red :green :yellow :blue :magenta :cyan :white :gray; backgrounds: :on_red, :on_blue... (the same colors); styles: :bold :dim :italic :underline :reverse. When the output is not a terminal, or `NO_COLOR` is set, gives the text unchanged.", "El texto con un color o un estilo para la terminal: un estilo como `:red`, o una lista como `[:bold :green]`. Colores: :black :red :green :yellow :blue :magenta :cyan :white :gray; fondos: :on_red, :on_blue... (los mismos colores); estilos: :bold :dim :italic :underline :reverse. Cuando la salida no es una terminal, o `NO_COLOR` está definida, da el texto tal cual."),
        ("The size of the terminal, in characters: `Ok({columns rows})`, or `Err(message)` when the output is not a terminal.", "El tamaño de la terminal, en caracteres: `Ok({columns rows})`, o `Err(mensaje)` cuando la salida no es una terminal."),
        ("Waits for a key of the keyboard and gives it at once, without Enter and without showing it: `Ok(key)`. A key is a text for a character (\"a\", \"A\", \" \", \"é\") and a symbol for the others: :up :down :left :right :enter :escape :backspace :tab :delete :insert :home :end :page_up :page_down, :f1 to :f12, :ctrl_a to :ctrl_z. `Err(message)` when the program does not run in a terminal. Ctrl-C still stops the program.", "Espera una tecla del teclado y la da enseguida, sin Intro y sin mostrarla: `Ok(tecla)`. Una tecla es un texto para un carácter (\"a\", \"A\", \" \", \"é\") y un símbolo para las demás: :up :down :left :right :enter :escape :backspace :tab :delete :insert :home :end :page_up :page_down, :f1 a :f12, :ctrl_a a :ctrl_z. `Err(mensaje)` cuando el programa no se ejecuta en una terminal. Ctrl-C sigue deteniendo el programa."),
        ("Like `read_key`, but waits at most `ms` milliseconds: `Ok(Some(key))`, or `Ok(None)` when no key was pressed in time. For a game that goes on between the keys.", "Como `read_key`, pero espera como mucho `ms` milisegundos: `Ok(Some(tecla))`, u `Ok(None)` cuando no se pulsó ninguna tecla a tiempo. Para un juego que sigue entre las teclas."),
        ("Draws a whole screen at once, from the top left corner of the terminal: each element of the list on its line (shown as `print` shows it), the rest of each line and of the screen cleared. A game draws each of its frames this way, without flicker. When the output is not a terminal, prints the lines.", "Dibuja una pantalla entera de una vez, desde la esquina superior izquierda de la terminal: cada elemento de la lista en su línea (mostrado como lo muestra `print`), el resto de cada línea y de la pantalla borrado. Un juego dibuja así cada una de sus imágenes, sin parpadeo. Cuando la salida no es una terminal, muestra las líneas."),
        // crates/rythme-vm/src/window/, crates/rythme-vm/src/builtins/window.rs, crates/rythme-vm/src/help/window.rs: windows, drawings, games and applications
        ("`{f}`: {} is not a color", "`{f}`: {} no es un color"),
        ("a color is a name (`:red`, `:light_blue`...), a text `\"#ff8800\"`, or a record `{{r: 255 g: 136 b: 0}}` (with `a` for the opacity, from 0 to 255)", "un color es un nombre (`:red`, `:light_blue`...), un texto `\"#ff8800\"`, o un registro `{{r: 255 g: 136 b: 0}}` (con `a` para la opacidad, de 0 a 255)"),
        ("the names of colors: {}", "los nombres de los colores: {}"),
        ("`{f}` needs a list of points, each `[x y]` or `{{x y}}`: `[[0 0] [50 0] [25 40]]`", "`{f}` necesita una lista de puntos, cada uno `[x y]` o `{{x y}}`: `[[0 0] [50 0] [25 40]]`"),
        ("`{f}` draws shapes, but got {}", "`{f}` dibuja formas, pero recibió {}"),
        ("give a list of shapes made by `rect`, `circle`, `line`, `polygon` and `text_at`: `[rect(0 0 100 50 :blue) circle(50 25 10 :red)]`", "da una lista de formas hechas con `rect`, `circle`, `line`, `polygon` y `text_at`: `[rect(0 0 100 50 :blue) circle(50 25 10 :red)]`"),
        ("`{f}`: the field `{k}` of a shape is a number, not {}", "`{f}`: el campo `{k}` de una forma es un número, no {}"),
        ("`{f}`: this shape has no field `{k}`: {}", "`{f}`: esta forma no tiene campo `{k}`: {}"),
        ("`list_box`: the selected item is a position (-1 or `None` for none), or `Some(position)`", "`list_box`: el elemento elegido es una posición (-1 o `None` para ninguno), o `Some(posición)`"),
        ("`{f}` shows widgets, but got {}", "`{f}` muestra widgets, pero recibió {}"),
        ("give widgets made by `label`, `button`, `text_field`, `checkbox`, `list_box`, `row` and `column` (a list is a column)", "da widgets hechos con `label`, `button`, `text_field`, `checkbox`, `list_box`, `row` y `column` (una lista es una columna)"),
        ("`{f}`: the {what} is a whole number of pixels from 1 to {MAX_SIDE}, not {}", "`{f}`: la dimensión `{what}` es un número entero de píxeles de 1 a {MAX_SIDE}, no {}"),
        ("`{f}` needs an image made by `render`, not {}", "`{f}` necesita una imagen hecha con `render`, no {}"),
        ("`{f}` has no setting `{k}`: the settings are {}", "`{f}` no tiene el ajuste `{k}`: los ajustes son {}"),
        ("`{f}`: `fps` is a number of frames per second from 1 to 240, not {}", "`{f}`: `fps` es un número de imágenes por segundo de 1 a 240, no {}"),
        ("`{f}`: `events` is a list of events, not {}", "`{f}`: `events` es una lista de eventos, no {}"),
        ("`{f}` is not available in the sandbox: a program run by a tool (`--sandbox`) cannot open a window. Give `events` to replay, or run it yourself: rythme file.ry", "`{f}` no está disponible en el entorno aislado: un programa lanzado por una herramienta (`--sandbox`) no puede abrir una ventana. Da `events` para reproducir, o lánzalo tú mismo: rythme archivo.ry"),
        ("`{f}` cannot replay the event {}", "`{f}` no puede reproducir el evento {}"),
        ("the events of an app are `{{click: {{x: 10 y: 20}}}}`, `{{text: \"hello\"}}`, `{{key: :enter}}` and `{{move: {{x: 10 y: 20}}}}`", "los eventos de una app son `{{click: {{x: 10 y: 20}}}}`, `{{text: \"hola\"}}`, `{{key: :enter}}` y `{{move: {{x: 10 y: 20}}}}`"),
        ("Windows: drawings, games and applications", "Ventanas: dibujos, juegos y aplicaciones"),
        (r#"windows (play, app): yes
"#, r#"ventanas (play, app): sí
"#),
        (r#"windows (play, app): no, built without the feature `window`
"#, r#"ventanas (play, app): no, compilado sin la característica `window`
"#),
        (r#"
More topics
  window      windows: drawings, games and desktop applications (play, app)
  other_languages
              programs in Python, Go, Rust, Shell, JavaScript: run and ask
"#, r#"
Otros temas
  window      ventanas: dibujos, juegos y aplicaciones de escritorio (play, app)
  other_languages
              programas en Python, Go, Rust, Shell, JavaScript: run y ask
"#),
        ("a window is already open: show one window at a time", "ya hay una ventana abierta: muestra una ventana a la vez"),
        ("this build of Rythme has no windows (it was built without the feature `window`, or runs in a browser): draw without a window with `render` and `save_png`, or give `events` to replay", "esta versión de Rythme no tiene ventanas (se compiló sin la característica `window`, o funciona en un navegador): dibuja sin ventana con `render` y `save_png`, o da `events` para reproducir"),
        ("windows open only in the `rythme` program: run the file with `rythme file.ry`", "las ventanas solo se abren en el programa `rythme`: lanza el archivo con `rythme archivo.ry`"),
        ("the window could not be opened", "no se pudo abrir la ventana"),
        ("the window could not be opened: {e} (is there a screen? on Linux, X11 or Wayland must be running)", "no se pudo abrir la ventana: {e} (¿hay una pantalla? en Linux, X11 o Wayland debe estar funcionando)"),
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
examples/window/todo.ry (an application)."##, r##"VENTANAS: DIBUJOS, JUEGOS Y APLICACIONES

Un programa con una ventana se escribe como el resto de Rythme, con valores
y funciones, al estilo de Elm: un primer estado, una función que da el
estado siguiente para cada evento, y una función que da lo que hay que
mostrar. Nada cambia en su sitio: `play` y `app` guardan el último estado.

Un juego o una animación: play(settings init step draw)
  fn step(game event) = match event
    {key: :escape} -> :quit                  # para: play da Ok(game)
    {key: :left} -> {..game x: game.x - 10}
    {tick keys} -> {..game y: game.y + 100 * tick}   # cada imagen
    {click} -> {..game x: click.x}
    _ -> game
  end
  fn draw(game) = [rect(0 0 640 480 :navy) circle(game.x game.y 20 :yellow)]
  play({width: 640 height: 480 title: "Ball"} {x: 320 y: 0} step draw)

  Eventos: {tick: segundos keys: [teclas pulsadas]}, {key: "a"} o
  {key: :left}, {key_up: tecla}, {click: {x y}}, {release: {x y}},
  {move: {x y}}.
  Teclas: "a" a "z", "0" a "9", :left :right :up :down :space :enter
  :escape :backspace :tab :delete :shift :control :alt :f1 ... :f12.
  Ajustes: width, height, title, fps (60), background, events.

Formas: registros, que se cambian con {..forma campo: valor}
  rect(x y width height color)      circle(x y radius color)
  line(x1 y1 x2 y2 color)           polygon([[x y] [x y] ...] color)
  text_at(x y text color size)      {..circle(50 50 9 :red) fill: false}
  Colores: :red, :light_blue, "#ff8800", {r: 255 g: 136 b: 0 a: 128}.
  Una lista puede contener listas de formas; las últimas se dibujan encima.

Una aplicación de escritorio: app(settings init step view)
  type Msg = Edit(text) | Add | Toggle(position) | Choose(position)
  fn view(s) = [label("Shopping") row([text_field(s.draft Edit Add)
    button("Add" Add)]) checkbox("Urgent" s.urgent Toggle(0))
    list_box(s.items s.chosen Choose)]
  Un clic o una tecla envía el mensaje de su widget a step(estado mensaje).
  text_field(value on_change on_enter): on_change(nuevo texto) en cada tecla.
  Una lista de widgets es una columna; row([...]) los pone uno al lado del otro.

Sin ventana: los tests, el playground, imágenes para un documento
  play({events: [:tick {key: :left} :tick]} init step draw)  # Ok(state)
  app({events: [{click: {x: 30 y: 60}} {text: "milk"} {key: :enter}]}
    init step view)
  image = render(200 100 draw(state))   # {width height pixels checksum}
  pixel(image 10 10)                    # Some("#e62937")
  save_png(image "frame.png")
  RYTHME_SCREENSHOT=frame.png rythme game.ry    # una imagen, sin ventana

Llama a tu función `step`, no `update`: `update` ya es una función de
Rythme, para los diccionarios. Ejemplos: examples/window/pong.ry (un juego)
y examples/window/todo.ry (una aplicación)."##),
        ("Opens a window and runs a game or an animation. In the style of Elm, `init` is the first state; `update(state event)` gives the next state for each event; `draw(state)` gives the list of shapes to show. Events: `{tick: seconds keys: [...]}` at each frame (with the keys held down), `{key: \"a\"}` or `{key: :left}`, `{key_up: k}`, `{click: {x y}}`, `{release: {x y}}`, `{move: {x y}}`. Settings: `{width height title fps background}` (640 × 480, 60 frames per second if not given). Ends with `Ok(last state)` when the window is closed or `update` gives `:quit`, `Err(message)` if no window can be opened. With `events: [...]` in the settings (`:tick` for one frame), it runs them without a window: for tests.", "Abre una ventana y ejecuta un juego o una animación. Al estilo de Elm, `init` es el primer estado; `update(estado evento)` da el estado siguiente para cada evento; `draw(estado)` da la lista de formas que mostrar. Eventos: `{tick: segundos keys: [...]}` en cada imagen (con las teclas pulsadas), `{key: \"a\"}` o `{key: :left}`, `{key_up: k}`, `{click: {x y}}`, `{release: {x y}}`, `{move: {x y}}`. Ajustes: `{width height title fps background}` (640 × 480, 60 imágenes por segundo por defecto). Termina con `Ok(último estado)` cuando se cierra la ventana o `update` da `:quit`, `Err(mensaje)` si no se puede abrir ninguna ventana. Con `events: [...]` en los ajustes (`:tick` para una imagen), los ejecuta sin ventana: para los tests."),
        ("Opens a desktop application. In the style of Elm, `init` is the first state; `view(state)` gives its widgets (`label`, `button`, `text_field`, `checkbox`, `list_box`, `row`, `column`; a list is a column); a click or a key gives the message of its widget, and `update(state message)` gives the next state. Settings: `{width height title background}` (480 × 360 if not given). Ends with `Ok(last state)` when the window is closed or `update` gives `:quit`, `Err(message)` if no window can be opened. With `events: [...]` in the settings (`{click: {x y}}`, `{text: \"...\"}`, `{key: :enter}`), it runs them without a window: for tests.", "Abre una aplicación de escritorio. Al estilo de Elm, `init` es el primer estado; `view(estado)` da sus widgets (`label`, `button`, `text_field`, `checkbox`, `list_box`, `row`, `column`; una lista es una columna); un clic o una tecla da el mensaje de su widget, y `update(estado mensaje)` da el estado siguiente. Ajustes: `{width height title background}` (480 × 360 por defecto). Termina con `Ok(último estado)` cuando se cierra la ventana o `update` da `:quit`, `Err(mensaje)` si no se puede abrir ninguna ventana. Con `events: [...]` en los ajustes (`{click: {x y}}`, `{text: \"...\"}`, `{key: :enter}`), los ejecuta sin ventana: para los tests."),
        ("A rectangle to draw, its top-left corner at (x, y): a record `{shape: :rect x y width height color fill thickness}`. The color is a name (`:red`), a text `\"#ff8800\"` or a record `{r g b}` (black if not given). For its outline only: `{..rect(...) fill: false thickness: 2}`.", "Un rectángulo que dibujar, con su esquina superior izquierda en (x, y): un registro `{shape: :rect x y width height color fill thickness}`. El color es un nombre (`:red`), un texto `\"#ff8800\"` o un registro `{r g b}` (negro por defecto). Solo para su contorno: `{..rect(...) fill: false thickness: 2}`."),
        ("A disc to draw, centered at (x, y): `{shape: :circle x y radius color fill thickness}`. For a circle only: `{..circle(...) fill: false}`.", "Un disco que dibujar, centrado en (x, y): `{shape: :circle x y radius color fill thickness}`. Solo para un círculo: `{..circle(...) fill: false}`."),
        ("A line to draw, from (x1, y1) to (x2, y2): `{shape: :line x1 y1 x2 y2 color thickness}`; `{..line(...) thickness: 4}` makes it thicker.", "Una línea que dibujar, de (x1, y1) a (x2, y2): `{shape: :line x1 y1 x2 y2 color thickness}`; `{..line(...) thickness: 4}` la hace más gruesa."),
        ("A polygon to draw, through a list of points `[x y]` (or `{x y}`), the last one joined to the first: `{shape: :polygon points color fill thickness}`.", "Un polígono que dibujar, que pasa por una lista de puntos `[x y]` (o `{x y}`), el último unido al primero: `{shape: :polygon points color fill thickness}`."),
        ("A text to draw, its top-left corner at (x, y), `size` pixels high (16 if not given; multiples of 8 are the sharpest), with the font built into Rythme: `{shape: :text x y text color size}`.", "Un texto que dibujar, con su esquina superior izquierda en (x, y), de `size` píxeles de alto (16 por defecto; los múltiplos de 8 son los más nítidos), con la fuente integrada en Rythme: `{shape: :text x y text color size}`."),
        ("Draws a picture without a window: shapes (a list of them), or widgets laid out as `app` shows them. Gives the image `{width height pixels checksum}`: `pixels` holds the color `0xRRGGBB` of each pixel, line after line, and `checksum` the SHA-256 of its pixels, to compare drawings in tests. `pixel` reads one; `save_png` writes it in a file.", "Dibuja una imagen sin ventana: formas (una lista), o widgets colocados como los muestra `app`. Da la imagen `{width height pixels checksum}`: `pixels` contiene el color `0xRRGGBB` de cada píxel, línea tras línea, y `checksum` el SHA-256 de sus píxeles, para comparar dibujos en los tests. `pixel` lee uno; `save_png` la escribe en un archivo."),
        ("The color of the pixel (x, y) of an image made by `render`, as a text `\"#rrggbb\"`: `Some(color)`, or `None` outside of the image.", "El color del píxel (x, y) de una imagen hecha con `render`, como texto `\"#rrggbb\"`: `Some(color)`, o `None` fuera de la imagen."),
        ("Writes an image made by `render` in a PNG file: `Ok(())`, or `Err(message)`. To show a drawing in a document, or a frame of a game: `RYTHME_SCREENSHOT=frame.png rythme game.ry` writes the first frame of `play` or `app` without a window.", "Escribe una imagen hecha con `render` en un archivo PNG: `Ok(())`, o `Err(mensaje)`. Para mostrar un dibujo en un documento, o una imagen de un juego: `RYTHME_SCREENSHOT=imagen.png rythme juego.ry` escribe la primera imagen de `play` o de `app` sin ventana."),
        ("A text shown by `app`: `{widget: :label text}`.", "Un texto que muestra `app`: `{widget: :label text}`."),
        ("A button of `app`: a click on it sends `message` to `update`.", "Un botón de `app`: un clic en él envía `message` a `update`."),
        ("A text field of `app`, showing `value`. Each change sends the message `on_change(new text)` (a function, often a constructor), and the Enter key sends `on_enter` if given. `{..text_field(...) width: 300 placeholder: \"Name\"}` changes its width and its hint.", "Un campo de texto de `app`, que muestra `value`. Cada cambio envía el mensaje `on_change(nuevo texto)` (una función, a menudo un constructor), y la tecla Intro envía `on_enter` si se da. `{..text_field(...) width: 300 placeholder: \"Nombre\"}` cambia su ancho y su indicación."),
        ("A checkbox of `app`, checked or not as `checked` says: a click on it sends `message`, and `update` decides what changes.", "Una casilla de `app`, marcada o no según `checked`: un clic en ella envía `message`, y `update` decide qué cambia."),
        ("A list of `app` whose items can be chosen. `selected` is the position of the chosen one (-1 or `None` for none), and a click on an item sends the message `on_select(position)`.", "Una lista de `app` cuyos elementos se pueden elegir. `selected` es la posición del elegido (-1 o `None` para ninguno), y un clic en un elemento envía el mensaje `on_select(posición)`."),
        ("Widgets of `app` side by side, from left to right.", "Widgets de `app` uno al lado del otro, de izquierda a derecha."),
        ("Widgets of `app` one under the other (a list of widgets is a column too).", "Widgets de `app` uno debajo del otro (una lista de widgets también es una columna)."),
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
            r#"Rythme {v} — ayuda
Un lenguaje de programación sencillo, donde cada error se explica.

Empezar
  rythme archivo.ry         ejecutar un programa
  rythme                    modo interactivo (probar código línea a línea)
  rythme learn              visita guiada del lenguaje, paso a paso
  rythme new NOMBRE         crear un proyecto (rythme.toml, src/, tests/)
  rythme test archivo.ry    ejecutar las pruebas de un archivo (o de una carpeta)
  rythme help TEMA          ayuda sobre un tema o una función, como rythme help map

Temas para empezar
  start       el lenguaje en un minuto
  essentials  las nociones y las funciones que necesitan la mayoría de los programas
  lists       las listas y sus funciones
  text        textos
  errors      Option, Result y ?

Todos los comandos, temas y herramientas: rythme help --all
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
            r#"LO ESENCIAL: LO QUE NECESITAN LA MAYORÍA DE LOS PROGRAMAS

Unas pocas nociones y una treintena de funciones bastan para la mayoría
de los programas. Las demás funciones: rythme help builtins. Una en detalle:
rythme help map.

Nociones
  name = "Ada"                   # un nombre para un valor
  score = score + 1   score += 1 # el nombre recibe un valor nuevo
  "Hello {name}!"                # un texto; {...} inserta un valor
  [1 2 3]   1..5                 # listas; 1..5 es [1 2 3 4 5]
  [1 -2]   [x - 1]               # un espacio separa los valores: dos números, una resta
  {name: "Ada" age: 36}          # un registro; person.age lee un campo
  fn double(x) = x * 2           # una función; su último valor es su resultado
  [1 2 3] |> map(double)         # |> pasa un valor: map([1 2 3] double)
  if n > 0 then print("+")       # else es opcional; en varias líneas, end lo cierra
  while n > 0 do n -= 1          # repite mientras la condición sea verdadera
  Some(1) None   Ok(1) Err("?")  # ni null ni excepciones (rythme help errors)
  test "double" = assert_eq(double(2) 4)   # una prueba, ejecutada por rythme test

Mostrar y leer
  print("Total:" 42)             # muestra Total: 42
  input("Name? ")                # la línea que escribe el usuario: siempre un texto
  age = int(input("Age? "))      # un número: `int` lo lee en el texto
  read_file("notes.txt")         # Ok(su texto), o Err(por qué)

Números
  text(42)                       # "42"
  int("42")   int("45.50")       # 42   45: un número entero, los decimales se pierden
  float("45.50")                 # 45.5: un número decimal (con punto, nunca con coma)
  parse_int("42")                # Ok(42), o Err(por qué) si no es un número
  round(2.567 2)                 # 2.57
  text(2.5 2)                    # "2.50": un texto con 2 decimales, para un precio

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
  each([1 2] print)              # muestra 1, luego 2
  for x in [1 2] do print(x)     # lo mismo, con un bucle (en una línea: sin end)
  sort([3 1 2])   reverse([1 2]) # [1 2 3]   [2 1]
  first([1 2])   get([1 2] 1)    # Some(1)   Some(2), o None si falta
  count([1 2 3] is_odd)          # 2
  find([1 2 3] is_even)          # Some(2)
  unwrap_or(first([]) 0)         # 0: el valor de dentro, o este
  assert_eq(double(2) 4)         # en una prueba: falla si son distintos"#,
        ),
        (
            r##"Essentials (with an example each: rythme help essentials)"##,
            r##"Lo esencial (con un ejemplo para cada una: rythme help essentials)"##,
        ),
        // Rythme 2.0: one name for each function
        (
            r#"`{name}` was removed in Rythme 2.0: use `{new}`"#,
            r#"`{name}` se retiró en Rythme 2.0: usa `{new}`"#,
        ),
        (
            r#"`exit()` stops the program"#,
            r#"`exit()` detiene el programa"#,
        ),
        (
            r#"`print` writes a whole line: build the text first, with `"{{a}}{{b}}"` or `join([a b] "")`"#,
            r#"`print` escribe una línea entera: construye primero el texto, con `"{{a}}{{b}}"` o `join([a b] "")`"#,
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
idiomas de los mensajes: {codes} (ahora: {now})
funciones integradas: {functions}
códigos: {errors} errores ({e_range}), {warnings} advertencias ({w_range})
salida JSON (--format json): versión {json}
programa: {exe}
"#,
        ),
        // Rythme 2.0: one way for each thing
        (
            r#"in Rythme, write `{new}`"#,
            r#"en Rythme, escribe `{new}`"#,
        ),
        // crates/rythme-vm/src/check/annot.rs
        ("a number is an `Int` (whole) or a `Float` (with decimals); for both, write no type", "un número es un `Int` (entero) o un `Float` (con decimales); para los dos, no escribas ningún tipo"),
        // break, continue, default values, parts of values
        ("{} cannot be a key of a dict", "{} no puede ser una clave de un diccionario"),
        ("this file uses `{s}` as a name: give that name another one, then `{s}` alone on its line is about the loop", "este archivo usa `{s}` como nombre: cambia ese nombre, y entonces `{s}` solo en su línea se referirá al bucle"),
        ("write `{s}` on its own line, or after `then`: `if x > 3 then {s}`", "escribe `{s}` en su propia línea, o después de `then`: `if x > 3 then {s}`"),
        ("`{s}` can only be used in a loop", "`{s}` solo se puede usar en un bucle"),
        ("no loop around it", "ningún bucle alrededor"),
        ("a function given to `each` or `map` cannot stop it: use a loop, which `break` leaves:\n  for x in xs do\n    if x > 3 then break\n    print(x)\n  end", "una función dada a `each` o a `map` no puede pararlo: usa un bucle, del que `break` sale:\n  for x in xs do\n    if x > 3 then break\n    print(x)\n  end"),
        ("in a function given to `each` or `map`, `return` goes on to the next element; or use a loop:\n  for x in xs do\n    if x > 3 then continue\n    print(x)\n  end", "en una función dada a `each` o a `map`, `return` pasa al elemento siguiente; o usa un bucle:\n  for x in xs do\n    if x > 3 then continue\n    print(x)\n  end"),
        ("to leave the function, use `return`", "para salir de la función, usa `return`"),
        ("write it in the body of a `for` or of a `while`; elsewhere, put what may not run in an `if`", "escríbelo en el cuerpo de un `for` o de un `while`; en otro sitio, pon en un `if` lo que puede no ejecutarse"),
        ("a part of a text cannot get a new value", "una parte de un texto no puede recibir un valor nuevo"),
        ("another user made it", "otro usuario lo creó"),
        ("`{f}`: a HEAD request has no body: remove the option `body`, or use another method", "`{f}`: una petición HEAD no tiene cuerpo: quita la opción `body`, o usa otro método"),
        ("{how}: {said}", "{how}: {said}"),
        ("`{name}` was not finished in time, but could not be stopped: it goes on (it became a program of another user)", "`{name}` no terminó a tiempo, pero no se pudo detener: sigue (se convirtió en un programa de otro usuario)"),
        ("`cd` is a command of the shell, not a program: to start a program in another folder, give the option `folder`: run(\"ls\" {{folder: \"/tmp\"}})", "`cd` es un comando del shell, no un programa: para lanzar un programa en otra carpeta, da la opción `folder`: run(\"ls\" {{folder: \"/tmp\"}})"),
        ("file not found: `{name}` in the folder {folder}: give its full path, or its folder with the option `folder`", "archivo no encontrado: `{name}` en la carpeta {folder}: da su ruta completa, o su carpeta con la opción `folder`"),
        (" (signal {n})", " (señal {n})"),
        ("`{name}` changes while it is compiled: run it again", "`{name}` cambia mientras se compila: ejecútalo de nuevo"),
        ("to write a text, use `write_file(path text)`", "para escribir un texto, usa `write_file(ruta texto)`"),
        ("the new value of `{s}` is lost at the next turn of the loop", "el nuevo valor de `{s}` se pierde en la vuelta siguiente del bucle"),
        ("`{s}` is a name of its own; to change `{xs}` itself, write:\n  {code}", "`{s}` es un nombre aparte; para cambiar `{xs}`, escribe:\n  {code}"),
        ("`{s}` is a name of its own: what the loop goes through stays as it is. Change it by its index, like `xs[i]{part}`, or build a new list with `map`", "`{s}` es un nombre aparte: lo que el bucle recorre se queda como está. Cámbialo por su índice, como `xs[i]{part}`, o construye una lista nueva con `map`"),
        ("a function cannot change `{target}`, a name of its own: change the list, in a loop:\n  {code}", "una función no puede cambiar `{target}`, un nombre suyo: cambia la lista, en un bucle:\n  {code}"),
        ("a pattern gives new names, it changes no part of a value: change each part on its own line, like `xs[0] = 9`", "un patrón da nombres nuevos, no cambia una parte de un valor: cambia cada parte en su propia línea, como `xs[0] = 9`"),
        ("for keys that are not texts, use a dict: start with `dict()`, not `{{}}` (an empty record)", "para claves que no son textos, usa un diccionario: empieza con `dict()`, no con `{{}}` (un registro vacío)"),
        ("a part of a value of type `{ty}` cannot get a new value", "una parte de un valor de tipo `{ty}` no puede recibir un valor nuevo"),
        ("a part of {shown} cannot get a new value", "una parte de {shown} no puede recibir un valor nuevo"),
        ("no function changes a list: take the last element, then keep the rest:\n  {x} = {list}[-1]\n  {list} = remove_at({list} -1)", "ninguna función cambia una lista: toma el último elemento y luego guarda el resto:\n  {x} = {list}[-1]\n  {list} = remove_at({list} -1)"),
        ("no function changes a list: take the first element, then keep the rest:\n  {x} = {list}[0]\n  {list} = drop({list} 1)", "ninguna función cambia una lista: toma el primer elemento y luego guarda el resto:\n  {x} = {list}[0]\n  {list} = drop({list} 1)"),
        ("{min} or {max} arguments", "{min} o {max} argumentos"),
        ("`{s}` is written alone: it gives no value", "`{s}` se escribe solo: no da ningún valor"),
        ("`{name}` has several definitions: none of them can give a parameter a default value", "`{name}` tiene varias definiciones: ninguna puede dar un valor por defecto a un parámetro"),
        ("a default value", "un valor por defecto"),
        ("another definition of `{name}`", "otra definición de `{name}`"),
        ("keep one definition, and choose the case in it with `match`; or give the other definitions another name", "deja una sola definición, y elige el caso dentro de ella con `match`; o da otro nombre a las demás definiciones"),
        ("a name of another file", "un nombre de otro archivo"),
        ("only a part of a name can get a new value", "solo una parte de un nombre puede recibir un valor nuevo"),
        ("a part of a name gets a value alone, on its own line: `p.x = 3`", "una parte de un nombre recibe un valor sola, en su propia línea: `p.x = 3`"),
        ("a parameter without a default value cannot follow one that has a default value", "un parámetro sin valor por defecto no puede ir después de uno que sí lo tiene"),
        ("every call must give this one", "cada llamada debe dar este"),
        ("write the parameters that every call gives first: `fn greet(name greeting = \"Hello\") = ...`", "escribe primero los parámetros que cada llamada da: `fn saludar(nombre saludo = \"Hola\") = ...`"),
        ("only a name can have a default value", "solo un nombre puede tener un valor por defecto"),
        ("give the parameter a name, then take it apart in the function:\n  fn first(xs = [1 2])\n    [x ..] = xs\n    x\n  end", "da un nombre al parámetro y luego descomponlo en la función:\n  fn first(xs = [1 2])\n    [x ..] = xs\n    x\n  end"),
        ("nothing can follow `{s}`", "nada puede ir después de `{s}`"),
        ("write the condition first: `if {test} then {s}`", "escribe primero la condición: `if {test} then {s}`"),
        ("write the condition first: `if x > 3 then {s}`", "escribe primero la condición: `if x > 3 then {s}`"),
        ("to keep a value, give it to a name first, then write `{s}` alone on its line; to give the result of a function, use `return value`", "para guardar un valor, dáselo antes a un nombre y luego escribe `{s}` solo en su línea; para dar el resultado de una función, usa `return valor`"),
        ("`+=` changes a name or a part of one: `total += 1`, `scores[0] += 1`, `person.age += 1`", "`+=` cambia un nombre o una parte de él: `total += 1`, `notas[0] += 1`, `persona.edad += 1`"),
        ("a call or a value written in the code is not changed: give it a name first, then change this name:\n  x = {code}\n  x{part} {op}= ...", "una llamada o un valor escrito en el código no se cambia: dale antes un nombre y luego cambia ese nombre:\n  x = {code}\n  x{part} {op}= ..."),
        ("no function changes a list: take an element, then keep the rest:\n  x = xs[0], then xs = drop(xs 1)            for the first\n  x = xs[-1], then xs = remove_at(xs -1)     for the last", "ninguna función cambia una lista: toma un elemento y luego guarda el resto:\n  x = xs[0], luego xs = drop(xs 1)            para el primero\n  x = xs[-1], luego xs = remove_at(xs -1)     para el último"),
        ("to give a new value, write `=`: `x = 3` for a name, `p.age = 37` or `xs[0] = 9` for a part of its value", "para dar un valor nuevo, escribe `=`: `x = 3` para un nombre, `p.age = 37` o `xs[0] = 9` para una parte de su valor"),
        ("to add an element at the end of a list, use `{xs} += [x]`", "para añadir un elemento al final de una lista, usa `{xs} += [x]`"),
        ("a text is changed as a whole, for example `s = replace(s \"old\" \"new\")`", "un texto se cambia entero, por ejemplo `s = replace(s \"viejo\" \"nuevo\")`"),
        ("the parts that can get a new value are the elements of a list, the fields of a record and the keys of a dict", "las partes que pueden recibir un valor nuevo son los elementos de una lista, los campos de un registro y las claves de un diccionario"),
        ("a dict has no fields", "un diccionario no tiene campos"),
        ("write its key in brackets: `{d}[\"{name}\"]`", "escribe su clave entre corchetes: `{d}[\"{name}\"]`"),
        ("Leaves the nearest loop at once: the program goes on after its `end`. Written alone, on its line or after `then`: `if x > 3 then break`. It gives no value. Outside of a loop, `break` is a name like any other.", "Sale enseguida del bucle más cercano: el programa sigue después de su `end`. Se escribe solo, en su línea o después de `then`: `if x > 3 then break`. No da ningún valor. Fuera de un bucle, `break` es un nombre como cualquier otro."),
        ("Goes on at once with the next turn of the nearest loop: the rest of the body does not run this time. Written alone, on its line or after `then`: `if x < 0 then continue`. It gives no value. Outside of a loop, `continue` is a name like any other.", "Pasa enseguida a la vuelta siguiente del bucle más cercano: el resto del cuerpo no se ejecuta esta vez. Se escribe solo, en su línea o después de `then`: `if x < 0 then continue`. No da ningún valor. Fuera de un bucle, `continue` es un nombre como cualquier otro."),
        // Rythme 4.1: other programs, files, watching
        ("The command:", "El comando:"),
        ("the folder {to} already exists: give the name of a new folder", "la carpeta {to} ya existe: da el nombre de una carpeta nueva"),
        ("{to} is a folder: write {inside}", "{to} es una carpeta: escribe {inside}"),
        ("{to} already exists, and it is a file, not a folder", "{to} ya existe, y es un archivo, no una carpeta"),
        ("{to} is inside the folder {from}: a folder cannot go into itself", "{to} está dentro de la carpeta {from}: una carpeta no puede ir dentro de sí misma"),
        ("{shown} is neither a file nor a folder", "{shown} no es ni un archivo ni una carpeta"),
        ("{from} and {to} are the same file: nothing was moved", "{from} y {to} son el mismo archivo: no se movió nada"),
        ("{from} was copied to {to}, but the old one could not be deleted", "{from} se copió en {to}, pero no se pudo borrar el antiguo"),
        ("{folder} is a file, not a folder", "{folder} es un archivo, no una carpeta"),
        ("`write_bytes` needs a list of bytes, whole numbers from 0 to 255, but it holds {}", "`write_bytes` necesita una lista de bytes, números enteros de 0 a 255, pero contiene {}"),
        ("`{f}` needs a method, like \"PUT\", \"PATCH\" or \"DELETE\", not \"{method}\"", "`{f}` necesita un método, como \"PUT\", \"PATCH\" o \"DELETE\", no \"{method}\""),
        ("`{f}`: the option `body` is a text, not {got}", "`{f}`: la opción `body` es un texto, no {got}"),
        ("to send a value as JSON: `body: to_json(value)`", "para enviar un valor en JSON: `body: to_json(valor)`"),
        ("`{name}` answered nothing: it must print one value in JSON", "`{name}` no respondió nada: debe mostrar un valor en JSON"),
        (
            r#"`{name}` did not answer in JSON: {why}
it printed: {got}"#,
            r#"`{name}` no respondió en JSON: {why}
mostró: {got}"#,
        ),
        ("`{f}` is not available in the browser: a program here cannot start another one. Run it on your computer: rythme file.ry", "`{f}` no está disponible en el navegador: aquí un programa no puede lanzar otro. Ejecútalo en tu ordenador: rythme archivo.ry"),
        ("`{f}` is not available in the sandbox: a program run by a tool (`--sandbox`) cannot start another one. Run it yourself: rythme file.ry", "`{f}` no está disponible en el entorno aislado: un programa ejecutado por una herramienta (`--sandbox`) no puede lanzar otro. Ejecútalo tú mismo: rythme archivo.ry"),
        ("a quote is never closed in the command: {s}", "una comilla nunca se cierra en el comando: {s}"),
        ("`{f}`: the command is a list of texts, but it holds {}", "`{f}`: el comando es una lista de textos, pero contiene {}"),
        ("the program, then each of its arguments: [\"git\" \"log\" \"-3\"]", "el programa, y luego cada uno de sus argumentos: [\"git\" \"log\" \"-3\"]"),
        ("`{f}` needs a command, a text or a list of texts, not {got}", "`{f}` necesita un comando, un texto o una lista de textos, no {got}"),
        ("for example: `{f}(\"git log -3\")` or `{f}([\"git\" \"log\" \"-3\"])`", "por ejemplo: `{f}(\"git log -3\")` o `{f}([\"git\" \"log\" \"-3\"])`"),
        ("the command is empty: it starts with the name of a program", "el comando está vacío: empieza con el nombre de un programa"),
        ("a command cannot hold the character number 0", "un comando no puede contener el carácter número 0"),
        ("no shell reads the command, so `{word}` is plain text here; to use one, write: {write}", "ningún shell lee el comando, así que `{word}` es aquí un simple texto; para usar uno, escribe: {write}"),
        ("`{f}`: the option `{name}` is {wanted}, not {got}", "`{f}`: la opción `{name}` es {wanted}, no {got}"),
        ("a number of seconds", "un número de segundos"),
        ("`{f}`: the option `seconds` is a number above 0, not {n}", "`{f}`: la opción `seconds` es un número mayor que 0, no {n}"),
        ("a record or a dict of texts", "un registro o un diccionario de textos"),
        ("`{f}`: `{k}` cannot be the name of an environment variable", "`{f}`: `{k}` no puede ser el nombre de una variable de entorno"),
        ("`{f}` has no option `{name}`", "`{f}` no tiene la opción `{name}`"),
        ("its options are: {list}", "sus opciones son: {list}"),
        ("`{name}` stopped with the code {code}", "`{name}` terminó con el código {code}"),
        ("`{name}` was stopped by the system{}", "`{name}` fue detenido por el sistema{}"),
        ("what `{name}` wrote is not a text (UTF-8): make it write a file, then read it with `read_bytes`", "lo que escribió `{name}` no es un texto (UTF-8): haz que escriba un archivo y léelo con `read_bytes`"),
        ("`{name}` was stopped: it wrote more than {mb} MB", "`{name}` fue detenido: escribió más de {mb} MB"),
        ("`{name}` needs {lang}, which is not installed on this computer (program not found: `{program}`)", "`{name}` necesita {lang}, que no está instalado en este ordenador (programa no encontrado: `{program}`)"),
        ("cannot start `{name}`: to run a program of this folder, write `./{name}`", "no se puede lanzar `{name}`: para lanzar un programa de esta carpeta, escribe `./{name}`"),
        ("program not found: `{name}` (is it installed on this computer?)", "programa no encontrado: `{name}` (¿está instalado en este ordenador?)"),
        ("permission denied: `{name}` is not a program that can be started", "permiso denegado: `{name}` no es un programa que se pueda lanzar"),
        ("cannot start `{name}`: {e}", "no se puede lanzar `{name}`: {e}"),
        ("`{name}` was stopped: it was not finished after {seconds} seconds", "`{name}` fue detenido: no había terminado después de {seconds} segundos"),
        ("no folder to keep the compiled `{name}`: the variable HOME is not set", "no hay carpeta donde guardar `{name}` compilado: la variable HOME no está definida"),
        ("cannot write the compiled `{name}` in `{shown}`: {e}", "no se puede escribir `{name}` compilado en `{shown}`: {e}"),
        ("`{name}` does not compile: {said}", "`{name}` no compila: {said}"),
        ("`{name}` was stopped: the time was over before the end of its compilation", "`{name}` fue detenido: el tiempo se acabó antes del final de su compilación"),
        ("`{word}` is plain text in a command", "`{word}` es un simple texto en un comando"),
        ("to ask something to the user, write `input(\"Your name? \")`; `ask` asks another program", "para preguntar algo al usuario, escribe `input(\"¿Tu nombre? \")`; `ask` pregunta a otro programa"),
        ("`--watch` cannot be used with `--format json`: the program runs again and again", "`--watch` no se puede usar con `--format json`: el programa se ejecuta una y otra vez"),
        ("`--watch` needs a file: the standard input cannot change", "`--watch` necesita un archivo: la entrada estándar no puede cambiar"),
        ("cannot start the program: {e}", "no se puede lanzar el programa: {e}"),
        (
            r#"
Watching {n} file(s): the program runs again when one changes (Ctrl+C to stop)."#,
            r#"
Vigilando {n} archivo(s): el programa se vuelve a ejecutar cuando uno cambia (Ctrl+C para parar)."#,
        ),
        (
            r#"
── {names} changed: running again ──
"#,
            r#"
── {names} cambió: nueva ejecución ──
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
            r#"CON OTROS LENGUAJES

Rythme lanza programas escritos en cualquier lenguaje, y ellos lanzan los de
Rythme.

run(comando opciones) lanza un programa y espera: Ok(lo que escribió) o
Err(mensaje). Un archivo .py .go .rs .sh .js .rb o .ry se lanza con su
lenguaje, que debe estar instalado (un archivo Rust se compila una vez y se
guarda).
  run("git log -3")                    # un texto, cortado en sus espacios
  run(["python3" "plot.py" "my data.csv"])   # o una lista: cada argumento tal cual
  run("plot.py" {seconds: 10})         # detenido después de 10 segundos
  run("make" {folder: "site" env: {MODE: "test"} live: true})
  run(["sh" "-c" "ls | wc -l"])        # | > * $X necesitan un shell: nómbralo

ask(comando valor opciones) envía un valor en JSON al programa, por su entrada
estándar, y lee el valor que muestra en JSON: Ok(valor) o Err(por qué).
  ask("mean.py" [2 4 6])               # Ok(4.0)

El otro lado: el mismo programa pequeño, en cinco lenguajes.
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

El programa solo muestra su respuesta en la salida estándar; sus mensajes van
a la salida de errores, que tú ves. Un código distinto de 0 da un Err.

Desde otro lenguaje, un programa Rythme es un comando como cualquier otro:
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

Para intercambiar archivos: read_file, csv_parse, read_bytes (rythme help
system). En el playground y en el entorno aislado, run y ask dan un Err."#,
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
            r#"W014 — Un comando escrito para un shell

`run` y `ask` lanzan un programa ellos mismos, sin shell: `|`, `>`, `&&` o
`$HOME` son entonces simples textos, dados al programa tal cual. Así, un texto
que viene de otro sitio nunca puede lanzar nada por sí solo.

Mal:     run("ls | wc -l")              # W014: `ls` busca un archivo llamado `|`
Bien:    run(["sh" "-c" "ls | wc -l"])  # un shell lee el comando
O hazlo en Rythme:
         len(unwrap(list_folder(".")))
         unwrap(write_file("list.txt" unwrap(run("ls"))))

Para dar a propósito un carácter así al programa, ponlo entre comillas, o
escribe el comando como lista: run("grep '|' a.txt"), run(["grep" "|" "a.txt"])."#,
        ),
        ("Copies a file, or a folder with all that it holds: `Ok(())` or `Err(message)`. Onto a file that already exists, it replaces its content, as `write_file` does; a folder is only copied to a new place.", "Copia un archivo, o una carpeta con todo lo que contiene: `Ok(())` o `Err(mensaje)`. Sobre un archivo que ya existe, reemplaza su contenido, como `write_file`; una carpeta solo se copia en un lugar nuevo."),
        ("Moves a file or a folder, or gives it another name, also from one disk to another: `Ok(())` or `Err(message)`. A file that already exists there is replaced, as with `write_file`; a folder only goes to a new place. When it fails, the file is still where it was.", "Mueve un archivo o una carpeta, o le da otro nombre, también de un disco a otro: `Ok(())` o `Err(mensaje)`. Un archivo que ya existe allí se reemplaza, como con `write_file`; una carpeta solo va a un lugar nuevo. Cuando falla, el archivo sigue donde estaba."),
        ("The paths of the files of a folder, and of all the folders inside it, whose name fits the pattern, in alphabetical order: `Ok(list of texts)` or `Err(message)`. In the pattern, `*` stands for any characters and `?` for one. A pattern with `/` is about the whole path inside the folder, where `**` stands for any folders: `\"src/**/*.ry\"`. Links to folders are not followed.", "Las rutas de los archivos de una carpeta, y de todas las carpetas que contiene, cuyo nombre corresponde al patrón, en orden alfabético: `Ok(lista de textos)` o `Err(mensaje)`. En el patrón, `*` representa cualquier serie de caracteres y `?` uno solo. Un patrón con `/` se refiere a toda la ruta dentro de la carpeta, donde `**` representa cualquier serie de carpetas: `\"src/**/*.ry\"`. No se siguen los enlaces a carpetas."),
        ("Reads any file, even one that is not a text (an image, a sound...), as its bytes: `Ok(list of whole numbers from 0 to 255)`, or `Err(message)`.", "Lee cualquier archivo, incluso uno que no es un texto (una imagen, un sonido...), como sus bytes: `Ok(lista de números enteros de 0 a 255)`, o `Err(mensaje)`."),
        ("Writes a list of bytes (whole numbers from 0 to 255) in a file, replacing its content: `Ok(())` or `Err(message)`. `bytes(text)` gives the bytes of a text.", "Escribe una lista de bytes (números enteros de 0 a 255) en un archivo, reemplazando su contenido: `Ok(())` o `Err(mensaje)`. `bytes(texto)` da los bytes de un texto."),
        ("The folder where the program was started, where relative paths begin: `Ok(path)` or `Err(message)`.", "La carpeta donde se lanzó el programa, donde empiezan las rutas relativas: `Ok(ruta)` o `Err(mensaje)`."),
        ("Creates a new empty folder for temporary files, that only you can open: `Ok(path)` or `Err(message)`. It is in the temporary folder of the system, which empties it some day.", "Crea una carpeta nueva y vacía para archivos temporales, que solo tú puedes abrir: `Ok(ruta)` o `Err(mensaje)`. Está en la carpeta temporal del sistema, que la vacía algún día."),
        ("Starts another program and waits for its end: `Ok(what it wrote)`, without the last line break, or `Err(message)` when it cannot start or fails (a code other than 0). The command is a text, cut at its spaces, or a list: the program, then each argument as it is. No shell reads it: `|`, `>` or `*` are plain text. A script in Python, Go, Rust, Shell, JavaScript, Ruby or Rythme is started by the name of its file. The options are a record: `input` (a text to read), `folder`, `env` (variables to add), `seconds` (stops it after this time) and `live: true` (it writes straight on the screen, and the result is `Ok(\"\")`). See `rythme help other_languages`.", "Lanza otro programa y espera a que termine: `Ok(lo que escribió)`, sin el último salto de línea, o `Err(mensaje)` cuando no puede lanzarse o falla (un código distinto de 0). El comando es un texto, cortado en sus espacios, o una lista: el programa y luego cada argumento tal cual. Ningún shell lo lee: `|`, `>` o `*` son simples textos. Un script en Python, Go, Rust, Shell, JavaScript, Ruby o Rythme se lanza con el nombre de su archivo. Las opciones son un registro: `input` (un texto para leer), `folder`, `env` (variables que añadir), `seconds` (lo detiene pasado ese tiempo) y `live: true` (escribe directamente en la pantalla, y el resultado es `Ok(\"\")`). Consulta `rythme help other_languages`."),
        ("Asks another program, in any language: starts it as `run` does, sends it the value in JSON on its standard input, and reads the value that it prints in JSON: `Ok(value)` or `Err(message)`. The options are a record: `folder`, `env` and `seconds`, as for `run`. `rythme help other_languages` shows the other side in Python, Go, Rust, Shell and JavaScript.", "Pregunta a otro programa, en cualquier lenguaje: lo lanza como `run`, le envía el valor en JSON por su entrada estándar y lee el valor que muestra en JSON: `Ok(valor)` o `Err(mensaje)`. Las opciones son un registro: `folder`, `env` y `seconds`, como en `run`. `rythme help other_languages` muestra el otro lado en Python, Go, Rust, Shell y JavaScript."),
        ("Sends a request with any method (PUT, PATCH, DELETE...) and gives `Ok(text of the answer)` or `Err(message)`, like `http_get`. The options are a record: `headers`, a record of texts, and `body`, a text. A redirection is followed only for GET, HEAD and POST.", "Envía una petición con cualquier método (PUT, PATCH, DELETE...) y da `Ok(texto de la respuesta)` o `Err(mensaje)`, como `http_get`. Las opciones son un registro: `headers`, un registro de textos, y `body`, un texto. Una redirección solo se sigue con GET, HEAD y POST."),
        ("`{out_shown}` is not an ordinary file (it is a device, a pipe or a socket): choose another name with `-o`", "`{out_shown}` no es un archivo normal (es un dispositivo, una tubería o un socket): elige otro nombre con `-o`"),
        ("`{name}` was stopped: it was not finished after 1 second", "`{name}` fue detenido: no había terminado después de 1 segundo"),
        ("the program was stopped after 1 second: it may never end (a recursion without a base case?)", "el programa se detuvo después de 1 segundo: puede que no termine nunca (¿una recursión sin caso base?)"),
        (r#"  facile          install Facile, the web framework, beside rythme
  --version TAG   with facile: this version, like v0.2.0 (without it, the latest)
  --dir FOLDER    with facile: in this folder
  Alone, at the root of a project: what [dependencies] of rythme.toml asks for."#, r#"  facile          instalar Facile, el framework web, junto a rythme
  --version TAG   con facile: esta versión, como v0.2.0 (sin ella, la última)
  --dir CARPETA   con facile: en esta carpeta
  Solo, en la raíz de un proyecto: lo que pide [dependencies] de rythme.toml."#),
        ("`{p}` is not a Rythme file: in the sandbox (`--sandbox`), `use` reads only files that end with `.ry`", "`{p}` no es un archivo Rythme: en el entorno aislado (`--sandbox`), `use` solo lee los archivos que terminan en `.ry`"),
        ("run the program yourself: rythme file.ry", "ejecuta tú mismo el programa: rythme archivo.ry"),
        ("`{wanted}` is not a version of Rythme", "`{wanted}` no es una versión de Rythme"),
        ("`rythme` is the oldest version that can run the project: `rythme = \"4.1\"`", "`rythme` es la versión más antigua que puede ejecutar el proyecto: `rythme = \"4.1\"`"),
        ("this project needs Rythme {wanted} or newer, and this is Rythme {version}", "este proyecto necesita Rythme {wanted} o más reciente, y este es Rythme {version}"),
        ("`rythme upgrade` says how to install the latest version", "`rythme upgrade` dice cómo instalar la última versión"),
        ("which file? Example: rythme verify hello.ry", "¿qué archivo? Ejemplo: rythme verify hola.ry"),
        ("the divisor is not 0", "el divisor no es 0"),
        ("there is a value", "hay un valor"),
        ("the index or the key exists", "el índice o la clave existe"),
        ("by the integer rules", "por las reglas de los enteros"),
        ("by the rules of numbers", "por las reglas de los números"),
        ("the rules of numbers", "las reglas de los números"),
        ("the integer rules", "las reglas de los enteros"),
        ("false with {v}", "falso con {v}"),
        ("false each time", "falso siempre"),
        ("the type of `{s}` is not written: `{s}: Int`?", "el tipo de `{s}` no está escrito: ¿`{s}: Int`?"),
        ("no proof found", "no se encontró una prueba"),
        ("called through a value, with arguments not known here", "llamada a través de un valor, con argumentos desconocidos aquí"),
        ("this code is never reached, or too complex to follow", "este código nunca se alcanza, o es demasiado complejo para seguirlo"),
        ("nothing uses it in this file", "nada la usa en este archivo"),
        ("it depends on a value not known here", "depende de un valor desconocido aquí"),
        ("it uses other files", "usa otros archivos"),
        ("a `while` may never end", "un `while` puede no terminar nunca"),
        ("what `{s}` does is not known here", "aquí no se sabe qué hace `{s}`"),
        ("it calls a function that is not known here", "llama a una función desconocida aquí"),
        ("`{s}` calls itself", "`{s}` se llama a sí misma"),
        (
            r#"    relying on: {}
"#,
            r#"    apoyándose en: {}
"#,
        ),
        (
            r#"    true in the {} cases tried
"#,
            r#"    verdadero en los {} casos probados
"#,
        ),
        (
            r#"
Relies on, not proved: {rules}, the compiler, the virtual machine (TESTED); the types written in the code
Leaves out: the other errors that stop a program, its time and its memory
"#,
            r#"
Se apoya en esto, sin haberlo probado: {rules}, el compilador, la máquina virtual (TESTED); los tipos escritos en el código
Deja fuera: los otros errores que detienen un programa, su tiempo y su memoria
"#,
        ),
        ("`{name}` has several definitions: a promise needs a function with only one", "`{name}` tiene varias definiciones: una promesa necesita una función con una sola"),
        ("a promise", "una promesa"),
        ("keep one definition, and choose the case in it with `match`", "deja una sola definición, y elige el caso dentro con `match`"),
        ("`{word}` goes at the top of a loop", "`{word}` va al principio de un bucle"),
        ("`{word}` goes at the top of a function", "`{word}` va al principio de una función"),
        ("move this line up, before the others", "sube esta línea, antes de las demás"),
        (
            r#"write it on the line after the name of the function:
  fn half(n)
    requires n % 2 == 0
    n // 2
  end"#,
            r#"escríbela en la línea que sigue al nombre de la función:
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
            r#"escríbela en la línea que sigue al nombre de la función:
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
            r#"escríbela en la línea que sigue a `do`:
  for x in xs do
    invariant total >= 0
    total += x * x
  end"#,
        ),
        ("in `ensures`, `result` is the result of the function: a parameter cannot have this name", "en `ensures`, `result` es el resultado de la función: un parámetro no puede llamarse así"),
        ("which `result` is it?", "¿qué `result` es?"),
        ("give the parameter another name", "dale otro nombre al parámetro"),
        ("`where` needs a type with only one constructor: this one has {}", "`where` necesita un tipo con un solo constructor: este tiene {}"),
        ("give this constructor a type of its own: `type Age = Age(value: Int) where value >= 0`", "dale a este constructor un tipo propio: `type Age = Age(value: Int) where value >= 0`"),
        ("a constructor", "un constructor"),
        ("an `invariant` is also checked when the loop ends, where `{s}` has no value", "un `invariant` también se comprueba cuando termina el bucle, donde `{s}` no tiene valor"),
        ("speak of what the loop changes: a total, a list being built...", "habla de lo que cambia el bucle: un total, una lista que se construye..."),
        ("the condition of `{}` only computes a value: this cannot be in it", "la condición de `{}` solo calcula un valor: esto no puede estar en ella"),
        ("compute the value in the function, and write here a simple condition: `n > 0`, `len(xs) > 0`", "calcula el valor en la función, y escribe aquí una condición simple: `n > 0`, `len(xs) > 0`"),
        ("a condition gives no name a value: `if` and `match` are enough", "una condición no da un valor a ningún nombre: bastan `if` y `match`"),
        ("`{s}` checks this condition itself: speak of its fields", "`{s}` comprueba esta condición por sí mismo: habla de sus campos"),
        ("the condition of a type only speaks of its fields, not of `{s}`", "la condición de un tipo solo habla de sus campos, no de `{s}`"),
        ("write the value itself in the condition", "escribe el propio valor en la condición"),
        ("the condition of `{word}` only computes a value: `{name}` does something else", "la condición de `{word}` solo calcula un valor: `{name}` hace otra cosa"),
        ("a program does the same thing with and without its promises", "un programa hace lo mismo con sus promesas y sin ellas"),
        ("the condition of `{word}` only calls functions of the language: `{s}` is not one", "la condición de `{word}` solo llama a funciones del lenguaje: `{s}` no lo es"),
        ("write the condition itself here, with `and`, `or`, `len`, `all`...", "escribe aquí la propia condición, con `and`, `or`, `len`, `all`..."),
        ("say which promises of a program (requires, ensures...) are proved", "decir qué promesas de un programa (requires, ensures...) están probadas"),
        (
            r#"  --format json   the report as JSON, for tools and AI assistants
  Nothing of the program is run, but its functions that only compute, on a few
  values. PROVED: true each time. CHECKED: looked at while the program runs,
  which stops when it is false. BROKEN: a case where it is false was found.
  Exit code: 1 when a promise is BROKEN, or when the file has errors."#,
            r#"  --format json   el informe en JSON, para herramientas y asistentes de IA
  No se ejecuta nada del programa, salvo sus funciones que solo calculan, con
  unos pocos valores. PROVED: verdadera siempre. CHECKED: se mira mientras el
  programa se ejecuta, y se detiene si es falsa. BROKEN: se encontró un caso falso.
  Código de salida: 1 si una promesa es BROKEN, o si el archivo tiene errores."#,
        ),
        (
            r#"{}{}
  A constructor of the type `{}`.
"#,
            r#"{}{}
  Un constructor del tipo `{}`.
"#,
        ),
        ("this promise is broken", "esta promesa no se cumple"),
        ("called here, with {v}", "llamada aquí, con {v}"),
        ("`{name}` requires `{text}`", "`{name}` requiere `{text}`"),
        ("change what this call gives, or the promise", "cambia lo que da esta llamada, o la promesa"),
        ("`{name}` ensures `{text}`", "`{name}` garantiza `{text}`"),
        ("false here, with {v}", "falso aquí, con {v}"),
        ("the mistake is in `{name}`, or in what it promises, not in the call", "el error está en `{name}`, o en lo que promete, no en la llamada"),
        ("this loop does not keep `{text}`", "este bucle no mantiene `{text}`"),
        ("an `invariant` is true before each turn of the loop, and when it ends", "un `invariant` es verdadero antes de cada vuelta del bucle, y cuando termina"),
        ("made here, with {v}", "creado aquí, con {v}"),
        ("made here", "creado aquí"),
        ("the condition of the type", "la condición del tipo"),
        ("check the value before making it: `if {text} then {name}(...) else ...`", "comprueba el valor antes de crearlo: `if {text} then {name}(...) else ...`"),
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
            r#"PROMESAS

Lo que una función necesita y lo que da se puede escribir en el código, y
comprobar. Nada de esto es obligatorio: un programa sin promesas funciona igual.

Lo que necesita la función, y cómo es su resultado: al principio de su cuerpo.
  fn half(n: Int) -> Int
    requires n % 2 == 0
    ensures result * 2 == n
    n // 2
  end
  print(half(4))         # 2
  # half(3) se detiene con E029, y muestra la llamada que dio 3

`requires` habla de los parámetros. `ensures` habla de los parámetros, tal
como los dio la llamada, y de `result`, lo que da la función.

Lo que sigue siendo cierto en un bucle: al principio de un bucle de varias líneas.
  fn sum_of_squares(xs)
    sum = 0
    for x in xs do
      invariant sum >= 0
      sum += x * x
    end
    sum
  end
Se comprueba al empezar cada vuelta, y cuando el bucle termina por sí solo.

Lo que es cierto de cada valor de un tipo: después de su único constructor.
  type Age = Age(value: Int) where value >= 0
  ada = Age(36)          # Age(-1) se detiene con E029

La condición
  Es `true` o `false`, y solo calcula: no puede mostrar nada, leer un archivo
  ni cambiar un nombre. Llama a funciones del lenguaje (len, all, contains...),
  no a las del programa. Una promesa por línea, tantas como hagan falta.

Lo que cuesta
  Las promesas se comprueban siempre, y nunca se desactivan. Una función con
  `ensures` aún tiene trabajo después de su última llamada: una recursión muy
  profunda (más de unas 600 000 llamadas) necesita entonces un bucle.

Lo que se puede saber sin ejecutar
  rythme verify archivo.ry  dice, de cada promesa, si es PROVED (verdadera
  siempre), CHECKED (se mira mientras el programa se ejecuta) o BROKEN.

requires, ensures, invariant, where y result siguen siendo nombres como los
demás en otros lugares: `result = 3` vale. Error: rythme explain E029."#,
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
            r#"E029 — Una promesa que no se cumple

Una función puede prometer algo: `requires` dice lo que necesita, `ensures`
cómo es su resultado. Un bucle mantiene un `invariant`, y un tipo puede tener
una condición, después de `where`. El programa comprueba estas promesas
mientras se ejecuta, y se detiene en la primera que es falsa.

`requires` es falso:   la llamada da un valor equivocado: mira la llamada.
`ensures` es falso:    la función da un resultado equivocado: mira la función.
`invariant` es falso:  el bucle no hace lo que se pensaba.
`where` es falso:      este valor del tipo no puede existir.

fn half(n: Int) -> Int
  requires n % 2 == 0
  ensures result * 2 == n
  n // 2
end

Mal:    print(half(3))                # 3 no es par
Bien:   print(half(4))

Cuando el valor viene de fuera (lo escribe una persona, se lee de un archivo),
míralo antes: `if n % 2 == 0 then half(n) else ...`

Más: `rythme help promises`."#,
        ),
        ("At the top of a function, what it needs: `requires n > 0`. It is checked at each call; when it is false, the program stops (E029) and shows the call. Elsewhere, `requires` is a name like any other.", "Al principio de una función, lo que necesita: `requires n > 0`. Se comprueba en cada llamada; cuando es falso, el programa se detiene (E029) y muestra la llamada. En otro lugar, `requires` es un nombre como los demás."),
        ("At the top of a function, what its result is: `ensures result >= 0`. `result` is what the function gives, and the parameters are as the call gave them. It is checked each time the function gives a result. Elsewhere, `ensures` is a name like any other.", "Al principio de una función, cómo es su resultado: `ensures result >= 0`. `result` es lo que da la función, y los parámetros son los que dio la llamada. Se comprueba cada vez que la función da un resultado. En otro lugar, `ensures` es un nombre como los demás."),
        ("At the top of a loop on several lines, what stays true: `invariant total >= 0`. It is checked at the start of each turn, and when the loop ends by itself. Elsewhere, `invariant` is a name like any other.", "Al principio de un bucle de varias líneas, lo que sigue siendo cierto: `invariant total >= 0`. Se comprueba al empezar cada vuelta, y cuando el bucle termina por sí solo. En otro lugar, `invariant` es un nombre como los demás."),
        ("After the only constructor of a type, what is true of all its values: `type Age = Age(value: Int) where value >= 0`. It is checked each time a value is made. Elsewhere, `where` is a name like any other.", "Después del único constructor de un tipo, lo que es cierto de todos sus valores: `type Age = Age(value: Int) where value >= 0`. Se comprueba cada vez que se crea un valor. En otro lugar, `where` es un nombre como los demás."),
        // embed/src/lib.rs
        ("Rythme ran into an internal problem: this program cannot be called any more", "Rythme encontró un problema interno: ya no se puede llamar a este programa"),
        ("the program has no function `{function}`", "el programa no tiene ninguna función `{function}`"),
        ("the arguments must be a JSON array{why}", "los argumentos deben ser un array JSON{why}"),
        ("a whole number counted too far for the machine code", "un número entero ha contado demasiado lejos para el código máquina"),
        ("run this program with `rythme run`: its numbers have no limit", "ejecuta este programa con `rythme run`: sus números no tienen límite"),
        // src/bench.rs: rythme bench
        ("\nOne run of each, start included: `--runs 10` says more.\n", "\nUna sola ejecución de cada uno, arranque incluido: `--runs 10` dice más.\n"),
        ("`--runs` needs a number from 1 to {MOST_RUNS}: how many times to run each program", "`--runs` necesita un número de 1 a {MOST_RUNS}: cuántas veces ejecutar cada programa"),
        ("`--against` needs a file, written before by `rythme bench --format json`", "`--against` necesita un archivo, escrito antes por `rythme bench --format json`"),
        ("unknown option `{a}` for `rythme bench`: see rythme bench --help", "opción desconocida `{a}` para `rythme bench`: ver rythme bench --help"),
        ("which file? Example: rythme bench hello.ry", "¿qué archivo? Ejemplo: rythme bench hola.ry"),
        ("cannot make a folder: {e}", "no se puede crear una carpeta: {e}"),
        ("`{name}` stops with an error: there is nothing to measure", "`{name}` se detiene con un error: no hay nada que medir"),
        ("{} (machine code)", "{} (código máquina)"),
        ("cannot read `{path}`: {e}", "no se puede leer `{path}`: {e}"),
        ("`{path}` was not written by `rythme bench --format json`", "`{path}` no fue escrito por `rythme bench --format json`"),
        ("{} % faster", "{} % más rápido"),
        ("{} times as fast", "{} veces más rápido"),
        ("{} % slower", "{} % más lento"),
        ("{} times slower", "{} veces más lento"),
        ("no clear difference", "sin diferencia clara"),
        ("program", "programa"),
        ("between", "entre"),
        ("not measured before", "no medido antes"),
        ("before:", "antes:"),
        ("\n{n} runs of each, start included. The time is the median; 8 runs in 10 are in between.\n", "\n{n} ejecuciones de cada uno, arranque incluido. El tiempo es la mediana; 8 de cada 10 ejecuciones están en el intervalo.\n"),
        ("These programs do not print the same thing.\n", "Estos programas no muestran lo mismo.\n"),
        ("measure how long programs take, and compare them", "medir cuánto tardan los programas, y compararlos"),
        (r#"  --runs N            run each program N times (without it: 5 to 30 times,
                      about 3 seconds for each program)
  --native            measure its machine code too (rythme build --native)
  --against OLD.json  compare with a report kept before
  --format json       the report as JSON: `> old.json` keeps it
  The words after `--` are the arguments of every program. What the programs
  print is not shown. Exit code: 1 when a program stops with an error, or is
  slower than in the report given to `--against`."#, r#"  --runs N            ejecutar cada programa N veces (sin ella: de 5 a 30 veces,
                      unos 3 segundos por programa)
  --native            medir también su código máquina (rythme build --native)
  --against OLD.json  comparar con un informe guardado antes
  --format json       el informe en JSON: `> antes.json` lo guarda
  Las palabras después de `--` son los argumentos de cada programa. Lo que los
  programas muestran no se ve. Código de salida: 1 cuando un programa se detiene
  con un error, o es más lento que en el informe dado a `--against`."#),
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
To know why a program is slow: rythme help profile."#, r#"CUÁNTO TARDAN LOS PROGRAMAS: rythme bench

`rythme bench` ejecuta un programa varias veces y da su tiempo. Con dos
archivos, dice cuál es más rápido:

  rythme bench loop.ry fold.ry

  programa    tiempo                entre
  loop.ry   41.20 ms  40.71 ms – 42.02 ms
  fold.ry   19.87 ms  19.50 ms – 20.66 ms  2.1 veces más rápido

  tiempo   la mediana: la mitad de las ejecuciones es más rápida, la otra mitad
           más lenta
  entre    donde están 8 de cada 10 ejecuciones

Cuando estos tiempos se cruzan, dice `sin diferencia clara`: un ordenador nunca
tarda dos veces lo mismo, y una diferencia menor no querría decir nada.

Las palabras después de `--` son los argumentos de cada programa:

  rythme bench sort.ry -- 1000

`--native` mide también el código máquina de cada programa, al lado.

Para saber si un cambio hace más rápido un programa, guarde el informe de antes
y luego compare:

  rythme bench --format json sort.ry > old.json
  rythme bench --against old.json sort.ry

El código de salida es entonces 1 cuando un programa es más lento que antes.
Para saber por qué un programa es lento: rythme help profile."#),
        // src/signing.rs, src/project.rs, src/packages.rs: the signature of packages
        ("the variable RYTHME_SIGNING_KEY is not a key", "la variable RYTHME_SIGNING_KEY no es una clave"),
        ("it holds the text of the file `signing.key`: `{SECRET}` and 64 digits", "contiene el texto del archivo `signing.key`: `{SECRET}` y 64 cifras"),
        ("`{shown}` is not a key", "`{shown}` no es una clave"),
        ("take the copy that you kept: with another key, the projects that use your packages refuse your next versions", "toma la copia que guardaste: con otra clave, los proyectos que usan tus paquetes rechazan tus próximas versiones"),
        ("cannot read `{shown}`: {e}", "no se puede leer `{shown}`: {e}"),
        ("cannot read `{f}`: {e}", "no se puede leer `{f}`: {e}"),
        ("# The key that signs your packages. Keep this file private, and keep a copy of it.", "# La clave que firma tus paquetes. Mantén este archivo en privado y guarda una copia."),
        ("`{SIGNATURE}` cannot be read", "`{SIGNATURE}` no se puede leer"),
        ("its files are not those that its author signed", "sus archivos no son los que firmó su autoría"),
        ("{how}, signed", "{how}, firmado"),
        ("the package `{name}` {version} is refused: {why}", "el paquete `{name}` {version} se rechaza: {why}"),
        ("delete the folder `{shown_dir}`, then run `rythme install` again", "borra la carpeta `{shown_dir}` y vuelve a ejecutar `rythme install`"),
        ("no signature", "sin firma"),
        ("`{name}` {version} is not signed by the author of the version in `rythme.lock`", "`{name}` {version} no está firmado con la clave de la versión de `rythme.lock`"),
        ("expected: {expected}\nfound:    {found}", "esperada:   {expected}\nencontrada: {found}"),
        ("`rythme.lock` did not change, and nothing of the package ran", "`rythme.lock` no ha cambiado, y nada del paquete se ha ejecutado"),
        ("do not use this version, and tell the author. If the author says that the key changed, delete the entry of `{name}` in `rythme.lock`, then run `rythme install` again", "no uses esta versión y avisa a quien la publica. Si te confirma que la clave ha cambiado, borra la entrada de `{name}` en `rythme.lock` y vuelve a ejecutar `rythme install`"),
        ("  signed with your key: {public}", "  firmado con tu clave: {public}"),
        ("The key that signs your packages was made: {shown}\nKeep a copy of this file in a safe place: without it, the projects that use your packages refuse your next versions", "Se ha creado la clave que firma tus paquetes: {shown}\nGuarda una copia de este archivo en un lugar seguro: sin ella, los proyectos que usan tus paquetes rechazan tus próximas versiones"),
        // src/packages.rs: rythme audit
        ("`rythme audit` takes no argument (not `{a}`)", "`rythme audit` no recibe argumentos (no `{a}`)"),
        ("1 package is not what `rythme.lock` says", "1 paquete no es lo que dice `rythme.lock`"),
        ("{bad} packages are not what `rythme.lock` says", "{bad} paquetes no son lo que dice `rythme.lock`"),
        ("delete the folder shown beside each one, then run `rythme install`: it downloads the package again and checks it", "borra la carpeta que se muestra junto a cada uno y ejecuta `rythme install`: vuelve a descargar el paquete y lo comprueba"),
        ("there is no `rythme.toml` here", "aquí no hay ningún `rythme.toml`"),
        ("run `rythme audit` in the folder of a project", "ejecuta `rythme audit` en la carpeta de un proyecto"),
        ("This project uses no package that was downloaded.", "Este proyecto no usa ningún paquete descargado."),
        ("not installed: run `rythme install`", "no está instalado: ejecuta `rythme install`"),
        ("its files changed since they were downloaded", "sus archivos han cambiado desde que se descargaron"),
        ("the commit {} of {}", "el commit {} de {}"),
        ("signed by its author, {found}", "firmado por su autoría, {found}"),
        ("signed with another key: {found} instead of {k}", "firmado con otra clave: {found} en vez de {k}"),
        ("signed by {found}, which `rythme.lock` does not have yet", "firmado por {found}, que `rythme.lock` aún no tiene"),
        ("not signed", "sin firmar"),
        ("check that the installed packages are those that their authors signed", "comprobar que los paquetes instalados son los que se firmaron al publicarlos"),
        ("  For each package of rythme.lock: is it signed with the key of its author,\n  and did a file change since? Nothing is downloaded, nothing runs. The code\n  of the command is 1 when a package is not what rythme.lock says.", "  Para cada paquete de rythme.lock: ¿está firmado con la clave de su autoría\n  y ha cambiado algún archivo desde entonces? No se descarga ni se ejecuta nada.\n  El código del comando es 1 cuando un paquete no es lo que dice rythme.lock."),
        // src/standalone.rs: rythme targets
        ("`rythme targets` takes no argument (not `{a}`)", "`rythme targets` no recibe argumentos (no `{a}`)"),
        ("this computer: rythme build", "este ordenador: rythme build"),
        ("in machine code: rythme build --native", "en código máquina: rythme build --native"),
        ("the systems for which rythme build makes programs, and what to write", "los sistemas para los que rythme build crea programas, y qué escribir"),
    ],
}
