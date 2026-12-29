# Rythme inside an application

*[En français](embed.fr.md)*

An application for Android, iPhone, Mac, or any program in C, can run Rythme programs: the rules of a game, the
calculations of a form, exercises to correct… The screen stays in Kotlin or Swift; what it shows comes from Rythme,
and changes without a new application when the program comes from your server.

Three words are enough: **open** a program, **call** its functions, **close** it.

```rythme
# rules.ry
fn price(basket code = "")
  total = sum(map(basket fn(x) = x.price * x.count))
  if code == "SUMMER" then total * 0.9 else total
end
```

Values travel as JSON: a record is an object, a list an array, `None` is `null`, a symbol its name.

## Android (Kotlin or Java)

1. Take [`rythme-android.aar`](https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev/releases/latest/rythme-android.aar)
   (Android 7 and later; the phones, ARM64, and the emulator, x86-64) and put it in `app/libs/`.
2. In `app/build.gradle.kts`:

   ```kotlin
   dependencies {
       implementation(files("libs/rythme-android.aar"))
   }
   ```

3. Put `rules.ry` in `app/src/main/assets/`, and:

   ```kotlin
   import dev.rythme.Rythme
   import dev.rythme.RythmeException

   val source = assets.open("rules.ry").bufferedReader().readText()
   val rules = Rythme(source)

   val basket = """[{"price": 3, "count": 2}, {"price": 4, "count": 1}]"""
   val answer = rules.call("price", """[$basket, "SUMMER"]""")
   answer.value    // "9.0"
   answer.output   // what `print` wrote

   rules.close()
   ```

The arguments are a JSON array, and `value` is JSON: read it with `org.json`, `kotlinx.serialization`… An error of
the program is a `RythmeException`, whose message is the one that `rythme` shows, with the line of the program.

A call waits for its answer. If a function may take long, do not call it from the thread of the screen:
`withContext(Dispatchers.Default) { rules.call("price", …) }`.

## iPhone, iPad and Mac (Swift)

1. Take [`rythme-swift.zip`](https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev/releases/latest/rythme-swift.zip)
   (iOS 13, macOS 10.15 and later) and open it: the folder `Rythme` is a Swift package.
2. In Xcode: *File → Add Package Dependencies… → Add Local…*, choose this folder.
3. Add `rules.ry` to the application, and:

   ```swift
   import Rythme

   struct Item: Codable { var price: Double; var count: Int }

   let source = try String(contentsOf: Bundle.main.url(forResource: "rules", withExtension: "ry")!, encoding: .utf8)
   let rules = try Rythme(source)

   let price: Double = try rules.call("price", [Item(price: 3, count: 2), Item(price: 4, count: 1)], "SUMMER")
   ```

What is `Encodable` goes to the program, what is `Decodable` comes back: a record is a `struct`. An error of the
program is a `Rythme.Problem`: `message`, `line`, and `text`, the whole message. In an `async` function, write
`try await rules.call(…)`: the screen stays alive.

## C, and the languages that call C

[`embed/include/rythme.h`](../embed/include/rythme.h) has five functions:

```c
char *answer;
RythmeProgram *rules = rythme_open(source, NULL, &answer);   /* NULL: it has an error, in the answer */
rythme_free(answer);
answer = rythme_call(rules, "price", "[[{\"price\": 3, \"count\": 2}]]");
/* {"value":6,"output":""}  or  {"output":"","error":{"code":"E007","message":…,"text":…,"line":2,"column":9}} */
rythme_free(answer);
rythme_close(rules);
```

Build the library from the repository, with Rust: `cd embed && cargo build --release` gives `librythme_embed.so`
(`.dylib`, `.dll`) and `librythme_embed.a` in `embed/target/release/`.

## The options

JSON for Java and C (`Rythme(source, """{"calls": 1000000}""")`), a structure for Swift (`Rythme.Options(calls: 1_000_000)`).

| Option | What it does | Without it |
|---|---|---|
| `name` | the name of the file, in the messages | `main.ry` |
| `folder` | where `use` finds the other files | the current folder |
| `language` | the language of the messages: `en`, `fr`, `es`, `de`, `pt`, `zh`, `it`, `ja` | the one of the system, or English |
| `files` | `true`: the program may read and write files | it only calculates |
| `calls` | the most function calls for one answer; then the program stops with an error | no limit |
| `seed` | `random` and `shuffle` always draw the same | |

**A program that you did not write**: keep `files` as it is, and give `calls`. It can then neither read the phone nor
block the application. It can still use memory: see [SECURITY.md](SECURITY.md).

## Good to know

- **A program keeps its values** between two calls: `x = …` at the top runs once, when it opens.
- **Any thread may call.** The calls of one program run one after the other; two programs run at the same time.
- **An `async fn` is waited for**: `call` gives its result. A program may start tasks, which use the other cores.
- **`exit`, `input` and the windows** (`play`, `app`) are for programs in a terminal: here they are errors, and the application goes on.
- **`http_get` and the other network functions** use the program `curl`, which phones do not have: let the application
  ask the network, and give the text to Rythme.
- **A function that gives `Ok(x)`** answers `x`; one that gives `Err(message)` answers with this error. (Inside a list or a
  record, they have no form in JSON: finish with `match`, or `unwrap_or`.)
- **The language of the messages** is the same for all the programs of an application.
- **What it adds** to an application: about 10 MB for each kind of processor, 4 MB to download.
- It is the virtual machine that runs, not machine code: iPhones do not let an application make machine code.
