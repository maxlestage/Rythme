# Rythme

**Einfacher als Python, mit genau einer Schreibweise für jede Sache: eine
rein funktionale Programmiersprache, mit Hilfe überall.**
Programme sind Dateien, die auf `.ry` enden. Der Interpreter ist in Rust geschrieben.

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
fn square(x) = x * x

print("Hallo, Welt!")
print(map([1 2 3 4] square))       # [1 4 9 16]
print(sum(filter(1..10 is_even)))  # 30
```

**3. Ausführen**: `rythme hallo.ry`. Wenn etwas nicht stimmt, sagt der Fehler wo, warum und wie man ihn behebt.

**4. Lernen**: `rythme learn` ist eine geführte Tour durch die Sprache, `rythme help` die kurze Hilfe, `rythme help essentials` die Funktionen, die die meisten Programme brauchen. Nichts zu installieren: der [Playground](https://maxlestage.github.io/Rythme/de/) führt Rythme im Browser aus.

**Weiter:** [das Handbuch](docs/reference.md) · [die Beispiele](examples/) · [Facile, für das Web](https://github.com/maxlestage/Facile) (`rythme install facile`)

Diese README ist eine Zusammenfassung. Die Meldungen, die Hilfe und die
Erklärungen von Rythme gibt es auf Deutsch (`--lang de`), ebenso den
[Leitfaden für Lehrkräfte](docs/teaching.de.md); das vollständige
[Referenzhandbuch](docs/reference.md) ist auf Englisch und Französisch. Die
Website und ihr Playground
gibt es auch auf Deutsch: <https://maxlestage.github.io/Rythme/de/>.

```rythme
# Werte ändern sich nie. Alles ist eine Funktion.
fn quadrat(x) = x * x

[1 2 3 4]
  |> filter(is_even)      # die geraden Zahlen behalten
  |> map(quadrat)         # jede quadrieren
  |> sum                  # sie addieren
  |> print                # 20
```

## Warum Rythme?

- **Einfacher als Python.** 16 Schlüsselwörter. Keine Klassen, kein `null`,
  keine Exceptions, kein `while`, keine Mutation: weniger Begriffe zu
  lernen, weniger Fehler zu suchen.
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
  und `rythme learn` (eine geführte Tour) bringen dir die Sprache bei, und
  der Sprachserver (`rythme lsp`) bringt dieselbe Hilfe in deinen Editor.

So sieht ein Fehler aus, auf Deutsch:

```
Fehler[E005]: `+` kann nicht mit Text und Int verwendet werden
 --> bericht.ry:2:17
  |
2 | print("Alter: " + alter)
  |                 ^ Text "Alter: " + Int
  |
  = Hilfe: um einen Text mit einem Wert darin zu bauen, verwende geschweifte Klammern: "total: {x}"
      oder wandle den Wert zuerst um: text(x)
  = mehr über diesen Fehler: `rythme explain E005`
```

```
Fehler[E001]: `while` wird in Rythme nicht verwendet
 --> schleife.ry:1:1
  |
1 | while n > 0
  | ^^^^^ kommt aus einer anderen Sprache
  |
  = Hilfe: Rythme hat kein `while`: durchlaufe eine Liste mit `for`, oder arbeite mit der ganzen Liste:
        for i in 1..5 do print(i) end
        [1 2 3] |> map(fn(x) = x * 2)
      oder schreib eine rekursive Funktion. Siehe `rythme help functional`.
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
| `rythme check hallo.ry`     | Probleme finden, ohne das Programm auszuführen    |
| `rythme test hallo.ry`      | die Tests in der Datei ausführen                  |
| `rythme fmt hallo.ry`       | dem Code sein offizielles Layout geben            |
| `rythme new hallo`          | ein neues Projekt: `rythme.toml`, `src/`, `tests/` |
| `rythme add mathlib`        | ein Paket aus dem [Paketindex](docs/reference.md#711-the-package-index) hinzufügen (`rythme search WÖRTER` findet sie) |
| `rythme help [thema]`       | Hilfe zu einem Thema oder einer Funktion (`rythme help listen`) |
| `rythme help --all`         | alle Befehle und Themen (`rythme help` allein: die kurze Hilfe) |
| `rythme explain E003`       | einen Fehlercode erklären                         |
| `rythme learn`              | geführte Tour durch die Sprache                   |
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
2.x um. Ab 3.0 gilt: In allen Versionen 3.x (3.0, 3.1, 3.2...) läuft ein
Programm, das läuft, weiter, mit derselben Ausgabe (bei denselben Eingaben)
und demselben Exit-Code; die Fehler- und Warnungscodes (`E003`, `W004`...)
behalten ihre Bedeutung; was entfernt werden soll, gibt zuerst mindestens eine
ganze Nebenversion lang eine Warnung und verschwindet erst in einer 4.0.
Ändern können sich der Wortlaut der Meldungen, die Geschwindigkeit und neue
Warnungen von `rythme check`. Die Einzelheiten stehen im [englischen
README](README.md#stability-promise), der Inhalt jeder Version in
[`CHANGELOG.md`](CHANGELOG.md).

## Lizenz

[MIT](LICENSE).
