# Rythme

**Más sencillo que Python, con una sola forma de escribir cada cosa: un
pequeño lenguaje de programación, con ayuda en todas partes.**
Los programas son archivos que terminan en `.ry`. El intérprete está escrito en Rust.

Rythme sirve para scripts, archivos, datos y herramientas, no solo para la web.
Trabaja con tus programas en Python, Go, Rust o Shell: los inicia, les da
valores y lee sus respuestas (`run`, `ask`, `rythme help other_languages`).

*[English version →](README.md) · [Version française →](README.fr.md) · [Auf Deutsch →](README.de.md) · [Em português →](README.pt.md) · [中文 →](README.zh.md) · [In italiano →](README.it.md) · [日本語 →](README.ja.md)*

## Empezar en 1 minuto

**1. Instalar** (Linux y macOS):

```sh
curl -fsSL https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev/install.sh | sh
```

En Windows, en PowerShell:

```powershell
irm https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev/install.ps1 | iex
```

**2. Escribir** `hola.ry`:

```rythme
edad = 36
print("¡Hola! Dentro de 10 años: " + (edad + 10))   # ¡Hola! Dentro de 10 años: 46

if edad >= 18 then print("adulto")                  # adulto

total = 0
for x in [1 2 3] do total += x                      # en una línea, un bucle no necesita `end`
print(total)                                        # 6
```

**3. Ejecutar**: `rythme hola.ry`. Si algo va mal, el error dice dónde, por qué y cómo corregirlo.

**4. Aprender**: `rythme learn` es un curso corto que corrige lo que escribes, `rythme help` la ayuda corta, `rythme help essentials` las funciones que necesitan la mayoría de los programas. Nada que instalar: el [playground](https://maxlestage.github.io/Rythme/es/) ejecuta Rythme en tu navegador.

**Después:** [el manual](docs/reference.md) · [los ejemplos](examples/) · [Facile, para la web](https://github.com/maxlestage/Facile) (`rythme install facile`)

Este README es un resumen. Los mensajes, la ayuda y las explicaciones de
Rythme existen en español (`--lang es`), y también la
[guía para docentes](docs/teaching.es.md); el
[manual de referencia](docs/reference.md) completo está en inglés y en
francés. El sitio web y su playground también
están en español: <https://maxlestage.github.io/Rythme/es/>.

```rythme
# Las funciones son valores: se dan unas a otras, paso tras paso.
fn cuadrado(x) = x * x

[1 2 3 4]
  |> filter(is_even)      # quedarse con los números pares
  |> map(cuadrado)        # elevar cada uno al cuadrado
  |> sum                  # sumarlos
  |> print                # 20
```

## ¿Por qué Rythme?

- **Más sencillo que Python.** 18 palabras clave. Sin clases, sin `null`,
  sin excepciones: menos conceptos que aprender, menos fallos que buscar. Y
  lo que espera un principiante funciona: `total = total + 1` o `total += 1`
  cambia un nombre, `xs[0] = 9` una parte de su valor, `for` y `while`
  repiten, `break` sale de un bucle, `return` de una función.
- **Una sola forma de escribir cada cosa.** Una llamada siempre lleva
  paréntesis (`print("hola")`), una función sin nombre siempre es
  `fn(x) = x * 2`, un valor pasa de paso en paso con una cadena
  (`xs.filter(is_even).sum`) o con `|>`, un paso por
  línea, y un bucle es `for x in xs do ... end`. Lo que lees en el código de
  otros es lo que aprendiste.
- **Fácil si vienes de Ruby.** Nombres con `?` para tus propias preguntas
  (`fn adulto?(p) = ...`), símbolos (`:ok`), `do ... end`.
  `rythme help ruby` da la forma de Rythme de escribir lo que conoces de
  Ruby, y una costumbre de Ruby (`xs.each do |x|`, `unless`, `"#{nombre}"`)
  recibe un error que muestra qué escribir; `rythme fix` la reescribe por ti.
- **Tan pocas palabras como REBOL.** Una palabra lee un archivo o una página
  web (`read("notas.txt")`, `read("https://example.com")`), `write_file` lo
  escribe, y `rythme help rebol` muestra lo que es igual y lo que cambia. Y sin
  comas: `[1 2 3]`, `f(a b)`, `{nombre: "Ada" edad: 36}`.
- **Seguro como Rust.** Un valor que puede faltar es una `Option` (`Some(x)` o
  `None`); una operación que puede fallar devuelve un `Result` (`Ok(x)` o
  `Err(e)`), y `?` pasa los errores hacia arriba. El programa se comprueba
  **antes** de ejecutarse.
- **Ayuda en todas partes.** Cada error dice *dónde* está, *por qué*, y *cómo
  corregirlo*. `rythme explain E003` explica cada código de error,
  `rythme help` y `rythme learn` (un curso, pasito a pasito) enseñan el
  lenguaje, y el servidor de lenguaje (`rythme lsp`) trae la misma ayuda a tu
  editor.

Así se ve un error, en español:

```
error[E003]: nombre desconocido `eda`
 --> informe.ry:3:20
  |
3 |   print("edad: " + eda)
  |                    ^^^ no definido
  |
  = ayuda: ¿quisiste decir `edad`?
  = más sobre este error: `rythme explain E003`
```

```
error[E001]: `null` no se usa en Rythme
 --> buscar.ry:3:3
  |
3 |   null
  |   ^^^^ viene de otro lenguaje
  |
  = ayuda: Rythme no tiene null: usa `None` para «ningún valor» y `Some(x)` para un valor
  = más sobre este error: `rythme explain E001`
```

## Instalar

**Linux y macOS:**

```sh
curl -fsSL https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev/install.sh | sh
```

**Windows** (PowerShell):

```powershell
irm https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev/install.ps1 | iex
```

**Con [Rust](https://rustup.rs), desde el código fuente:** `cargo install --git https://github.com/maxlestage/Rythme rythme`.
Más opciones en el [README en inglés](README.md#install).

## Usar

| Comando                     | Qué hace                                         |
|-----------------------------|--------------------------------------------------|
| `rythme`                    | modo interactivo: escribe código, mira el resultado |
| `rythme hola.ry`            | ejecutar un programa                             |
| `rythme run --watch hola.ry` | ejecutarlo de nuevo cada vez que guardas uno de sus archivos |
| `rythme check hola.ry`      | encontrar los problemas sin ejecutar el programa |
| `rythme verify hola.ry`     | decir qué promesas (`requires`, `ensures`...) están demostradas, sin ejecutar el programa |
| `rythme profile hola.ry`    | decir en qué gasta su tiempo un programa: las funciones y las líneas que más ocupan |
| `rythme bench a.ry b.ry`    | decir cuánto tardan los programas y cuál es más rápido |
| `rythme test hola.ry`       | ejecutar las pruebas escritas en el archivo      |
| `rythme fmt hola.ry`        | dar al código su formato oficial                 |
| `rythme new hola`           | un proyecto nuevo: `rythme.toml`, `src/`, `tests/` |
| `rythme install`            | instalar los paquetes de `rythme.toml`, de git o de una carpeta ([manual](docs/reference.md#77-projects-and-packages)) |
| `rythme help [tema]`        | ayuda sobre un tema o una función (`rythme help listas`) |
| `rythme help --all`         | todos los comandos y temas (`rythme help` solo: la ayuda corta) |
| `rythme explain E003`       | explicar un código de error                      |
| `rythme learn`              | un curso de 14 lecciones cortas, corregidas al momento |
| `rythme steps fib.ry "fib(4)"` | el cálculo paso a paso                        |
| `rythme debug fib.ry`          | el depurador: puntos de interrupción, línea a línea, valores |

Los mensajes están en español con `--lang es` antes del comando, con
`RYTHME_LANG=es`, o automáticamente cuando el idioma del sistema es el español
(`LANG=es_ES.UTF-8`). Las palabras clave, los nombres de las funciones
integradas y los comandos son los mismos en todos los idiomas. En el modo
interactivo, `:lang es` cambia el idioma.

## Promesa de estabilidad

Rythme sigue el [versionado semántico](https://semver.org/lang/es/). La 2.0
quitó los segundos nombres de las funciones (`rythme fix` reescribe un
programa de la 1.x); la 2.1 y la 2.2 terminaron esa simplificación: los
valores se muestran como se escriben (`[1 2]` y no `[1, 2]`), `for` es una
palabra clave y entre corchetes un espacio separa los valores (`[1 -2]` son
dos números). La 3.0 quitó las segundas formas de escribir que venían de Ruby:
los bloques (`do |x| ... end`, `{ |x| ... }`), las llamadas sin paréntesis
(`print "hola"`), `unless` y `#{x}` en los textos. Cada una es ahora un error
(E028) que muestra qué escribir, y `rythme fix` reescribe un programa de la
2.x. La 4.0 acercó el lenguaje a lo que espera un principiante: un nombre
puede recibir un valor nuevo (`total += 1`), los bucles cambian los nombres
del código que los rodea, `while` y `return` existen, y un bucle en una línea
no necesita `end`. Algunos programas de la 3.x cambian de sentido (un bloque
que reutilizaba un nombre del código que lo rodea ahora lo cambia):
[`CHANGELOG.md`](CHANGELOG.md) da la lista. La 4.1 solo añade: `break` y
`continue`, valores por defecto para los parámetros, `xs[0] = 9`, `run` y
`ask` para trabajar con otros programas. La 5.0 también solo
añade: promesas (`requires`, `ensures`, `invariant`, `where`) y `rythme verify`;
ningún programa de la 4.x tiene que cambiar. A partir de la 5.0, en todas las
versiones 5.x (5.0, 5.1, 5.2, 5.3, 5.4...), un programa que funciona sigue funcionando,
con la misma salida (para las mismas entradas) y el mismo código de salida;
los códigos de error y de aviso (`E003`, `W004`...) no cambian de sentido; lo
que vaya a retirarse primero da un aviso durante al menos una versión menor
completa, y solo se retira en una 6.0. Pueden cambiar la redacción de los
mensajes, el rendimiento y los avisos nuevos de `rythme check`. Los detalles
están en el [README en inglés](README.md#stability-promise) y el contenido de
cada versión en [`CHANGELOG.md`](CHANGELOG.md).

## Licencia

Rythme es propietario: © 2026 Maxime Nathan Lestage, todos los derechos
reservados. Usar las versiones oficiales es gratis, y los programas que escribes
son tuyos. Copiar, modificar o redistribuir Rythme requiere un permiso por
escrito: consulta la [licencia](LICENSE).

Diseñado y desarrollado por Maxime Nathan Lestage.
