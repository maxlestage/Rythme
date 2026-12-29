# Rythme

**Più semplice di Python, con un solo modo di scrivere ogni cosa: un piccolo linguaggio di programmazione con aiuto ovunque.**
I programmi sono file che finiscono con `.ry`. L'interprete è scritto in Rust.

Rythme serve per script, file, dati e strumenti, non solo per il web. Lavora
con i tuoi programmi in Python, Go, Rust o Shell: li avvia, dà loro dei valori
e legge le loro risposte (`run`, `ask`, `rythme help other_languages`).

*[English version →](README.md) · [Version française →](README.fr.md) · [En español →](README.es.md) · [Auf Deutsch →](README.de.md) · [Em português →](README.pt.md) · [中文 →](README.zh.md) · [日本語 →](README.ja.md)*

## Iniziare in 1 minuto

**1. Installare** (Linux e macOS):

```sh
curl -fsSL https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev/install.sh | sh
```

Su Windows, in PowerShell:

```powershell
irm https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev/install.ps1 | iex
```

**2. Scrivere** `ciao.ry`:

```rythme
eta = 36
print("Ciao! Tra 10 anni: " + (eta + 10))   # Ciao! Tra 10 anni: 46

if eta >= 18 then print("maggiorenne")      # maggiorenne

totale = 0
for x in [1 2 3] do totale += x             # un ciclo su una riga non ha bisogno di `end`
print(totale)                               # 6
```

**3. Eseguire**: `rythme ciao.ry`. Se qualcosa non va, l'errore dice dove, perché e come correggerlo.

**4. Imparare**: `rythme learn` è un breve corso che corregge quello che scrivi, `rythme help` l'aiuto breve, `rythme help essentials` le funzioni che servono alla maggior parte dei programmi. Niente da installare: il [playground](https://maxlestage.github.io/Rythme/it/) esegue Rythme nel browser.

**Poi:** [il manuale](docs/reference.md) · [gli esempi](examples/) · [Facile, per il web](https://github.com/maxlestage/Facile) (`rythme install facile`)

Questo README è un riassunto. I messaggi, l'aiuto e le spiegazioni degli
errori di Rythme esistono in italiano (`--lang it`), e così la
[guida per gli insegnanti](docs/teaching.it.md); il
[manuale di riferimento](docs/reference.md) completo è in inglese e in
francese. Il sito e il playground esistono anche in italiano:
<https://maxlestage.github.io/Rythme/it/>.

```rythme
# Le funzioni sono valori: danne una a un'altra, passo dopo passo.
fn square(x) = x * x

[1 2 3 4]
  |> filter(is_even)      # tieni i numeri pari
  |> map(square)          # eleva ognuno al quadrato
  |> sum                  # sommali
  |> print                # 20
```

## Perché Rythme?

- **Più semplice di Python.** 18 parole chiave. Niente classi, niente
  `null`, niente eccezioni: meno concetti da imparare, meno bug da cercare.
  E ciò che un principiante si aspetta funziona: `totale = totale + 1` o
  `totale += 1` cambia un nome, `xs[0] = 9` una parte del suo valore, `for` e
  `while` ripetono, `break` esce da un ciclo, `return` da una funzione.
- **Un solo modo di scrivere ogni cosa.** Una chiamata ha sempre le
  parentesi (`print("ciao")`), una funzione senza nome è sempre
  `fn(x) = x * 2`, un valore passa di passo in passo con una catena
  (`xs.filter(is_even).sum`) o con `|>`, un passo per
  riga, e un ciclo è `for x in xs do ... end`. Quello che leggi nel codice
  degli altri è quello che hai imparato.
- **Facile se vieni da Ruby.** Nomi con `?` per le tue domande
  (`fn adulto?(p) = ...`), simboli (`:ok`), `do ... end`. `rythme help ruby`
  dà il modo Rythme di scrivere ciò che conosci da Ruby, e un'abitudine di
  Ruby (`xs.each do |x|`, `unless`, `"#{nome}"`) riceve un errore che mostra
  cosa scrivere; `rythme fix` la riscrive per te.
- **Poche parole come REBOL.** Una parola legge un file o una pagina web
  (`read("note.txt")`, `read("https://example.com")`), `write_file` lo
  riscrive, e `rythme help rebol` mostra cosa è uguale e cosa cambia. E senza
  virgole: `[1 2 3]`, `f(a b)`, `{nome: "Ada" eta: 36}`.
- **Sicuro come Rust.** Un valore che può mancare è un `Option` (`Some(x)`
  o `None`); un'operazione che può fallire restituisce un `Result` (`Ok(x)`
  o `Err(e)`), e `?` passa avanti l'errore. Il programma viene controllato
  **prima** di partire.
- **Aiuto ovunque.** Ogni errore dice *dove* si trova, *perché*, e *come*
  correggerlo. `rythme explain E003` spiega ogni codice di errore,
  `rythme help` e `rythme learn` (un corso a piccoli passi) insegnano il
  linguaggio, e il server del linguaggio (`rythme lsp`) porta lo stesso aiuto
  nel tuo editor.

Ecco come appaiono gli errori (in italiano):

```
errore[E003]: nome sconosciuto `etaa`
 --> report.ry:3:19
  |
3 |   print("età: " + etaa)
  |                   ^^^^ non definito
  |
  = aiuto: intendevi `eta`?
  = altro su questo errore: `rythme explain E003`
```

```
errore[E001]: `null` non si usa in Rythme
 --> cerca.ry:3:3
  |
3 |   null
  |   ^^^^ viene da un altro linguaggio
  |
  = aiuto: Rythme non ha null: usa `None` per "nessun valore" e `Some(x)` per un valore
  = altro su questo errore: `rythme explain E001`
```

## Installazione

**Linux e macOS:**

```sh
curl -fsSL https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev/install.sh | sh
```

**Windows** (PowerShell):

```powershell
irm https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev/install.ps1 | iex
```

**Con [Rust](https://rustup.rs), dal sorgente:** `cargo install --git https://github.com/maxlestage/Rythme rythme`.
Altri modi nel [README in inglese](README.md#install).

## Uso

| Comando                     | Cosa fa                                          |
|-----------------------------|--------------------------------------------------|
| `rythme`                    | modalità interattiva: scrivi codice, guarda il risultato |
| `rythme hello.ry`           | esegue un programma                              |
| `rythme run --watch hello.ry` | lo esegue di nuovo ogni volta che salvi uno dei suoi file |
| `rythme check hello.ry`     | trova i problemi senza eseguire il programma     |
| `rythme verify hello.ry`    | dice quali promesse (`requires`, `ensures`...) sono dimostrate, senza eseguire il programma |
| `rythme profile hello.ry`   | dice dove un programma passa il suo tempo: le funzioni e le righe che ne prendono di più |
| `rythme bench a.ry b.ry`    | dire quanto tempo impiegano i programmi e qual è il più veloce |
| `rythme test hello.ry`      | esegue i test scritti nel file                   |
| `rythme fmt hello.ry`       | dà al codice il suo formato ufficiale            |
| `rythme new hello`          | nuovo progetto: `rythme.toml`, `src/`, `tests/`  |
| `rythme install`            | installa i pacchetti di `rythme.toml`, da git o da una cartella ([manuale](docs/reference.md#77-projects-and-packages)) |
| `rythme help [argomento]`   | aiuto su un argomento o una funzione (`rythme help liste`) |
| `rythme help --all`         | tutti i comandi e gli argomenti (`rythme help` da solo: l'aiuto breve) |
| `rythme explain E003`       | spiega un codice di errore                       |
| `rythme learn`              | un corso di 14 brevi lezioni, corrette subito    |
| `rythme steps fib.ry "fib(4)"` | mostra il calcolo passo per passo             |
| `rythme debug fib.ry`          | il debugger: punti di interruzione, riga per riga, valori |

I messaggi sono in italiano con `--lang it` prima del comando, con
`RYTHME_LANG=it`, o quando la lingua del sistema è l'italiano
(`LANG=it_IT.UTF-8`). Parole chiave, nomi delle funzioni predefinite e
comandi sono gli stessi in tutte le lingue. Nella modalità interattiva,
`:lang it` cambia lingua.

## Promessa di stabilità

Rythme segue il [versionamento semantico](https://semver.org/lang/it/). La 2.0
ha tolto i secondi nomi delle funzioni (`rythme fix` riscrive un programma
della 1.x); la 2.1 e la 2.2 hanno completato questa semplificazione: i valori
si mostrano come si scrivono (`[1 2]` e non `[1, 2]`), `for` è una parola
chiave e tra parentesi uno spazio separa i valori (`[1 -2]` sono due numeri).
La 3.0 ha tolto i secondi modi di scrivere venuti da Ruby: i blocchi (`do |x|
... end`, `{ |x| ... }`), le chiamate senza parentesi (`print "ciao"`),
`unless` e `#{x}` nei testi. Ognuno ora è un errore (E028) che mostra cosa
scrivere, e `rythme fix` riscrive un programma della 2.x. La 4.0 ha avvicinato
il linguaggio a ciò che un principiante si aspetta: un nome può ricevere un
nuovo valore (`totale += 1`), i cicli cambiano i nomi del codice che li
circonda, `while` e `return` esistono, e un ciclo su una riga non ha bisogno
di `end`. Alcuni programmi della 3.x cambiano significato (un blocco che
riusava il nome del codice intorno ora lo cambia): [`CHANGELOG.md`](CHANGELOG.md)
li elenca. La 4.1 aggiunge soltanto: `break` e `continue`, valori predefiniti
per i parametri, `xs[0] = 9`, `run` e `ask` per lavorare con altri programmi.
Anche la 5.0 aggiunge soltanto: promesse (`requires`, `ensures`, `invariant`,
`where`) e `rythme verify`; nessun programma della 4.x deve cambiare.
Dalla 5.0 in poi, in tutte le versioni 5.x (5.0, 5.1, 5.2, 5.3, 5.4...): un
programma che funziona continua a funzionare, con lo stesso output (a parità
di input) e lo stesso codice di uscita; i codici di errore e di avviso
(`E003`, `W004`...) mantengono il loro significato; una funzionalità da
togliere riceve prima un avviso per almeno una versione minore intera, e viene
tolta solo in una 6.0. Possono cambiare la formulazione dei messaggi, le
prestazioni e i nuovi avvisi di `rythme check`. Dettagli nel
[README in inglese](README.md#stability-promise), il contenuto di ogni
versione in [`CHANGELOG.md`](CHANGELOG.md).

## Licenza

Rythme è proprietario: © 2026 Maxime Nathan Lestage, tutti i diritti riservati.
Usare le versioni ufficiali è gratuito, e i programmi che scrivi sono tuoi.
Copiare, modificare o ridistribuire Rythme richiede un permesso scritto: vedi la
[licenza](LICENSE).

Ideato e sviluppato da Maxime Nathan Lestage.
