# Rythme

**Einfacher als Python, mit genau einer Schreibweise für jede Sache: eine
kleine Programmiersprache mit Hilfe überall.**
Programme sind Dateien, die auf `.ry` enden. Der Interpreter ist in Rust geschrieben.

Rythme ist für Skripte, Dateien, Daten und Werkzeuge da, nicht nur für das Web.
Es arbeitet mit deinen Programmen in Python, Go, Rust oder Shell: Es startet
sie, gibt ihnen Werte und liest ihre Antworten (`run`, `ask`,
`rythme help other_languages`).

*[English version →](README.md) · [Version française →](README.fr.md) · [En español →](README.es.md) · [Em português →](README.pt.md) · [中文 →](README.zh.md) · [In italiano →](README.it.md) · [日本語 →](README.ja.md)*

## In 1 Minute loslegen

**1. Installieren** (Linux und macOS):

```sh
curl -fsSL https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev/install.sh | sh
```

Unter Windows, in PowerShell:

```powershell
irm https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev/install.ps1 | iex
```

**2. Schreiben** `hallo.ry`:

```rythme
alter = 36
print("Hallo! In 10 Jahren: " + (alter + 10))   # Hallo! In 10 Jahren: 46

if alter >= 18 then print("volljährig")         # volljährig

summe = 0
for x in [1 2 3] do summe += x                  # eine Schleife in einer Zeile braucht kein `end`
print(summe)                                    # 6
```

**3. Ausführen**: `rythme hallo.ry`. Wenn etwas nicht stimmt, sagt der Fehler wo, warum und wie man ihn behebt.

**4. Lernen**: `rythme learn` ist ein kurzer Kurs, der korrigiert, was du tippst, `rythme help` die kurze Hilfe, `rythme help essentials` die Funktionen, die die meisten Programme brauchen. Nichts zu installieren: der [Playground](https://maxlestage.github.io/Rythme/de/) führt Rythme im Browser aus.

**Weiter:** [das Handbuch](docs/reference.md) · [die Beispiele](examples/) · [Facile, für das Web](https://github.com/maxlestage/Facile) (`rythme install facile`)

Diese README ist eine Zusammenfassung. Die Meldungen, die Hilfe und die
Erklärungen von Rythme gibt es auf Deutsch (`--lang de`), ebenso den
[Leitfaden für Lehrkräfte](docs/teaching.de.md); das vollständige
[Referenzhandbuch](docs/reference.md) ist auf Englisch und Französisch. Die
Website und ihr Playground
gibt es auch auf Deutsch: <https://maxlestage.github.io/Rythme/de/>.

```rythme
# Funktionen sind Werte: gib eine an eine andere, Schritt für Schritt.
fn quadrat(x) = x * x

[1 2 3 4]
  |> filter(is_even)      # die geraden Zahlen behalten
  |> map(quadrat)         # jede quadrieren
  |> sum                  # sie addieren
  |> print                # 20
```

## Warum Rythme?

- **Einfacher als Python.** 18 Schlüsselwörter. Keine Klassen, kein `null`,
  keine Exceptions: weniger Begriffe zu lernen, weniger Fehler zu suchen.
  Und was ein Anfänger erwartet, funktioniert: `summe = summe + 1` oder
  `summe += 1` ändert einen Namen, `xs[0] = 9` einen Teil seines Werts, `for`
  und `while` wiederholen, `break` verlässt eine Schleife, `return` eine
  Funktion.
- **Eine Schreibweise für jede Sache.** Ein Aufruf hat immer Klammern
  (`print("hallo")`), eine Funktion ohne Namen ist immer `fn(x) = x * 2`,
  ein Wert geht mit einer Kette (`xs.filter(is_even).sum`) oder mit `|>`
  von Schritt zu Schritt, ein Schritt pro Zeile, und
  eine Schleife ist `for x in xs do ... end`. Was du im Code anderer liest,
  hast du schon gelernt.
- **Leicht, wenn du von Ruby kommst.** Namen mit `?` für eigene Fragen
  (`fn volljaehrig?(p) = ...`), Symbole (`:ok`), `do ... end`.
  `rythme help ruby` zeigt, wie man in Rythme schreibt, was du aus Ruby
  kennst, und eine Ruby-Gewohnheit (`xs.each do |x|`, `unless`, `"#{name}"`)
  bekommt einen Fehler, der zeigt, was zu schreiben ist; `rythme fix`
  schreibt sie für dich um.
- **So wenige Wörter wie REBOL.** Ein Wort liest eine Datei oder eine
  Webseite (`read("notizen.txt")`, `read("https://example.com")`),
  `write_file` schreibt sie zurück, und `rythme help rebol` zeigt, was gleich
  ist und was anders. Und ohne Kommas: `[1 2 3]`, `f(a b)`,
  `{name: "Ada" alter: 36}`.
- **Sicher wie Rust.** Ein Wert, der fehlen kann, ist eine `Option`
  (`Some(x)` oder `None`); eine Operation, die scheitern kann, liefert ein
  `Result` (`Ok(x)` oder `Err(e)`), und `?` gibt Fehler nach oben weiter. Das
  Programm wird **vor** dem Ausführen geprüft.
- **Hilfe überall.** Jeder Fehler sagt, *wo* er ist, *warum*, und *wie* man
  ihn behebt. `rythme explain E003` erklärt jeden Fehlercode, `rythme help`
  und `rythme learn` (ein Kurs in kleinen Schritten) bringen dir die Sprache
  bei, und der Sprachserver (`rythme lsp`) bringt dieselbe Hilfe in deinen
  Editor.

So sieht ein Fehler aus, auf Deutsch:

```
Fehler[E003]: unbekannter Name `altr`
 --> bericht.ry:3:21
  |
3 |   print("Alter: " + altr)
  |                     ^^^^ nicht definiert
  |
  = Hilfe: meintest du `alter`?
  = mehr über diesen Fehler: `rythme explain E003`
```

```
Fehler[E001]: `null` wird in Rythme nicht verwendet
 --> suche.ry:3:3
  |
3 |   null
  |   ^^^^ kommt aus einer anderen Sprache
  |
  = Hilfe: Rythme hat kein null: verwende `None` für „kein Wert“ und `Some(x)` für einen Wert
  = mehr über diesen Fehler: `rythme explain E001`
```

## Installieren

**Linux und macOS:**

```sh
curl -fsSL https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev/install.sh | sh
```

**Windows** (PowerShell):

```powershell
irm https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev/install.ps1 | iex
```

**Mit [Rust](https://rustup.rs), aus dem Quellcode:** `cargo install --git https://github.com/maxlestage/Rythme rythme`.
Weitere Möglichkeiten in der [englischen README](README.md#install).

## Verwenden

| Befehl                      | Was er tut                                        |
|-----------------------------|---------------------------------------------------|
| `rythme`                    | interaktiver Modus: Code tippen, Ergebnis sehen   |
| `rythme hallo.ry`           | ein Programm ausführen                            |
| `rythme run --watch hallo.ry` | es jedes Mal neu ausführen, wenn du eine seiner Dateien speicherst |
| `rythme check hallo.ry`     | Probleme finden, ohne das Programm auszuführen    |
| `rythme verify hallo.ry`    | sagen, welche Versprechen (`requires`, `ensures`...) bewiesen sind, ohne das Programm auszuführen |
| `rythme profile hallo.ry`   | sagen, wo ein Programm seine Zeit verbringt: die Funktionen und Zeilen, die am meisten brauchen |
| `rythme bench a.ry b.ry`    | sagen, wie lange Programme brauchen und welches schneller ist |
| `rythme test hallo.ry`      | die Tests in der Datei ausführen                  |
| `rythme fmt hallo.ry`       | dem Code sein offizielles Layout geben            |
| `rythme new hallo`          | ein neues Projekt: `rythme.toml`, `src/`, `tests/` |
| `rythme install`            | die Pakete aus `rythme.toml` installieren, aus git oder aus einem Ordner ([Handbuch](docs/reference.md#77-projects-and-packages)) |
| `rythme help [thema]`       | Hilfe zu einem Thema oder einer Funktion (`rythme help listen`) |
| `rythme help --all`         | alle Befehle und Themen (`rythme help` allein: die kurze Hilfe) |
| `rythme explain E003`       | einen Fehlercode erklären                         |
| `rythme learn`              | ein Kurs in 14 kurzen Lektionen, sofort korrigiert |
| `rythme steps fib.ry "fib(4)"` | die Rechnung Schritt für Schritt              |
| `rythme debug fib.ry`          | der Debugger: Haltepunkte, Zeile für Zeile, Werte |

Die Meldungen sind auf Deutsch mit `--lang de` vor dem Befehl, mit
`RYTHME_LANG=de`, oder automatisch, wenn die Sprache des Systems Deutsch ist
(`LANG=de_DE.UTF-8`). Die Schlüsselwörter, die Namen der eingebauten
Funktionen und die Befehle sind in allen Sprachen gleich. Im interaktiven
Modus wechselt `:lang de` die Sprache.

## Stabilitätsversprechen

Rythme folgt der [semantischen Versionierung](https://semver.org/lang/de/).
2.0 hat die zweiten Namen von Funktionen entfernt (`rythme fix` schreibt ein
Programm von 1.x um); 2.1 und 2.2 haben diese Vereinfachung abgeschlossen:
Werte erscheinen so, wie man sie schreibt (`[1 2]` statt `[1, 2]`), `for` ist
ein Schlüsselwort, und in Klammern trennt ein Leerzeichen die Werte (`[1 -2]`
sind zwei Zahlen). 3.0 hat die zweiten Schreibweisen aus Ruby entfernt: die
Blöcke (`do |x| ... end`, `{ |x| ... }`), die Aufrufe ohne Klammern (`print
"hallo"`), `unless` und `#{x}` in Texten. Jede ist jetzt ein Fehler (E028),
der zeigt, was zu schreiben ist, und `rythme fix` schreibt ein Programm von
2.x um. 4.0 hat die Sprache näher an das gebracht, was ein Anfänger
erwartet: ein Name kann einen neuen Wert bekommen (`summe += 1`), Schleifen
ändern die Namen des Codes um sie herum, es gibt `while` und `return`, und
eine Schleife in einer Zeile braucht kein `end`. Einige Programme von 3.x
ändern ihre Bedeutung (ein Block, der den Namen des Codes um ihn herum
wiederverwendete, ändert ihn jetzt): [`CHANGELOG.md`](CHANGELOG.md) nennt
sie. 4.1 fügt nur hinzu: `break` und `continue`, Standardwerte für Parameter,
`xs[0] = 9`, `run` und `ask` für die Arbeit mit anderen Programmen. Auch
5.0 fügt nur hinzu: Versprechen (`requires`, `ensures`, `invariant`, `where`) und
`rythme verify`; kein Programm von 4.x muss sich ändern. Ab 5.0 gilt: In allen
Versionen 5.x (5.0, 5.1, 5.2, 5.3, 5.4...) läuft ein
Programm, das läuft, weiter, mit derselben Ausgabe (bei denselben Eingaben)
und demselben Exit-Code; die Fehler- und Warnungscodes (`E003`, `W004`...)
behalten ihre Bedeutung; was entfernt werden soll, gibt zuerst mindestens eine
ganze Nebenversion lang eine Warnung und verschwindet erst in einer 6.0.
Ändern können sich der Wortlaut der Meldungen, die Geschwindigkeit und neue
Warnungen von `rythme check`. Die Einzelheiten stehen im [englischen
README](README.md#stability-promise), der Inhalt jeder Version in
[`CHANGELOG.md`](CHANGELOG.md).

## Lizenz

Rythme ist proprietär: © 2026 Maxime Nathan Lestage, alle Rechte vorbehalten.
Die offiziellen Versionen zu benutzen ist kostenlos, und deine Programme
gehören dir. Rythme zu kopieren, zu ändern oder weiterzugeben braucht eine
schriftliche Erlaubnis: siehe die [Lizenz](LICENSE).

Entworfen und entwickelt von Maxime Nathan Lestage.
