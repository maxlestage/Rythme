# Rythme dans une application

*[In English](embed.md)*

Une application Android, iPhone ou Mac, ou n'importe quel programme en C, peut lancer des programmes Rythme : les
règles d'un jeu, les calculs d'un formulaire, des exercices à corriger… L'écran reste en Kotlin ou en Swift ; ce
qu'il montre vient de Rythme, et change sans nouvelle application quand le programme vient de votre serveur.

Trois mots suffisent : **ouvrir** un programme, **appeler** ses fonctions, le **fermer**.

```rythme
# regles.ry
fn prix(panier code = "")
  total = sum(map(panier fn(x) = x.prix * x.nombre))
  if code == "ETE" then total * 0.9 else total
end
```

Les valeurs voyagent en JSON : une fiche est un objet, une liste un tableau, `None` est `null`, un symbole son nom.

## Android (Kotlin ou Java)

1. Prenez [`rythme-android.aar`](https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev/releases/latest/rythme-android.aar)
   (Android 7 et plus ; les téléphones, ARM64, et l'émulateur, x86-64) et mettez-le dans `app/libs/`.
2. Dans `app/build.gradle.kts` :

   ```kotlin
   dependencies {
       implementation(files("libs/rythme-android.aar"))
   }
   ```

3. Mettez `regles.ry` dans `app/src/main/assets/`, puis :

   ```kotlin
   import dev.rythme.Rythme
   import dev.rythme.RythmeException

   val source = assets.open("regles.ry").bufferedReader().readText()
   val regles = Rythme(source)

   val panier = """[{"prix": 3, "nombre": 2}, {"prix": 4, "nombre": 1}]"""
   val reponse = regles.call("prix", """[$panier, "ETE"]""")
   reponse.value    // "9.0"
   reponse.output   // ce que `print` a écrit

   regles.close()
   ```

Les arguments sont un tableau JSON, et `value` est du JSON : lisez-le avec `org.json`, `kotlinx.serialization`… Une
erreur du programme est une `RythmeException`, dont le message est celui que montre `rythme`, avec la ligne du programme.

Un appel attend sa réponse. Si une fonction peut durer, ne l'appelez pas depuis le fil de l'écran :
`withContext(Dispatchers.Default) { regles.call("prix", …) }`.

## iPhone, iPad et Mac (Swift)

1. Prenez [`rythme-swift.zip`](https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev/releases/latest/rythme-swift.zip)
   (iOS 13, macOS 10.15 et plus) et ouvrez-le : le dossier `Rythme` est un paquet Swift.
2. Dans Xcode : *File → Add Package Dependencies… → Add Local…*, choisissez ce dossier.
3. Ajoutez `regles.ry` à l'application, puis :

   ```swift
   import Rythme

   struct Article: Codable { var prix: Double; var nombre: Int }

   let source = try String(contentsOf: Bundle.main.url(forResource: "regles", withExtension: "ry")!, encoding: .utf8)
   let regles = try Rythme(source)

   let prix: Double = try regles.call("prix", [Article(prix: 3, nombre: 2), Article(prix: 4, nombre: 1)], "ETE")
   ```

Ce qui est `Encodable` va au programme, ce qui est `Decodable` en revient : une fiche est une `struct`. Une erreur du
programme est un `Rythme.Problem` : `message`, `line`, et `text`, le message entier. Dans une fonction `async`,
écrivez `try await regles.call(…)` : l'écran reste vivant.

## C, et les langages qui appellent du C

[`embed/include/rythme.h`](../embed/include/rythme.h) a cinq fonctions :

```c
char *reponse;
RythmeProgram *regles = rythme_open(source, NULL, &reponse);   /* NULL : il a une erreur, dans la réponse */
rythme_free(reponse);
reponse = rythme_call(regles, "prix", "[[{\"prix\": 3, \"nombre\": 2}]]");
/* {"value":6,"output":""}  ou  {"output":"","error":{"code":"E007","message":…,"text":…,"line":2,"column":9}} */
rythme_free(reponse);
rythme_close(regles);
```

Construisez la bibliothèque depuis le dépôt, avec Rust : `cd embed && cargo build --release` donne `librythme_embed.so`
(`.dylib`, `.dll`) et `librythme_embed.a` dans `embed/target/release/`.

## Les options

En JSON pour Java et C (`Rythme(source, """{"calls": 1000000}""")`), une structure pour Swift
(`Rythme.Options(calls: 1_000_000)`).

| Option | Ce qu'elle fait | Sans elle |
|---|---|---|
| `name` | le nom du fichier, dans les messages | `main.ry` |
| `folder` | où `use` trouve les autres fichiers | le dossier courant |
| `language` | la langue des messages : `en`, `fr`, `es`, `de`, `pt`, `zh`, `it`, `ja` | celle du système, ou l'anglais |
| `files` | `true` : le programme peut lire et écrire des fichiers | il ne fait que calculer |
| `calls` | le plus d'appels de fonctions pour une réponse ; ensuite le programme s'arrête avec une erreur | pas de limite |
| `seed` | `random` et `shuffle` tirent toujours la même chose | |

**Un programme que vous n'avez pas écrit** : laissez `files` comme il est, et donnez `calls`. Il ne peut alors ni lire
le téléphone, ni bloquer l'application. Il peut encore prendre de la mémoire : voir [SECURITY.md](SECURITY.md).

## Bon à savoir

- **Un programme garde ses valeurs** entre deux appels : `x = …` en haut se calcule une fois, à l'ouverture.
- **N'importe quel fil d'exécution peut appeler.** Les appels d'un programme se font l'un après l'autre ; deux programmes tournent en même temps.
- **Une `async fn` est attendue** : `call` donne son résultat. Un programme peut lancer des tâches, qui prennent les autres cœurs.
- **`exit`, `input` et les fenêtres** (`play`, `app`) sont pour les programmes d'un terminal : ici, ce sont des erreurs, et l'application continue.
- **`http_get` et les autres fonctions du réseau** utilisent le programme `curl`, que les téléphones n'ont pas : laissez
  l'application demander au réseau, et donnez le texte à Rythme.
- **Une fonction qui donne `Ok(x)`** répond `x` ; une qui donne `Err(message)` répond par cette erreur. (Dans une liste ou
  une fiche, ils n'ont pas de forme en JSON : finissez par `match`, ou `unwrap_or`.)
- **La langue des messages** est la même pour tous les programmes d'une application.
- **Ce que cela ajoute** à une application : environ 10 Mo par sorte de processeur, 4 Mo à télécharger.
- C'est la machine virtuelle qui tourne, pas du code machine : un iPhone ne laisse pas une application en fabriquer.
