# Le code natif

**À faire.** Rythme 4.0.2 ne fabrique aucun code machine. `rythme build` donne un seul fichier à lancer,
mais c'est une copie de `rythme` suivie du code source (`src/standalone.rs`). Tant que ce n'est pas changé
et testé, rien ne doit être annoncé comme natif.

Ce document dit comment y arriver, et ce qu'un essai a déjà appris. L'essai est hors du dépôt : une centaine de
lignes de Rust, avec Cranelift 0.138.

## Ce que l'on fabrique

**AOT** (*ahead of time*, « à l'avance ») : le code machine est fait sur la machine du développeur.
**JIT** (*just in time*) : il est fait pendant que le programme tourne. Rythme 5 demande l'AOT. Le JIT
n'est pas permis aux applications ordinaires d'iOS ; il servira seulement aux tests.

```text
 MIR ──► rythme-native (Cranelift) ──► programme.o ─┐
                                                     ├─► l'éditeur de liens ──► programme
         rythme-vm, compilée par Rust ──► rythme.a ─┘
```

**L'éditeur de liens** réunit les morceaux en un programme. Le nôtre n'écrit que les fonctions du
programme. Listes, textes, grands entiers, `sort`, `read_file` : tout cela reste le code Rust de
`rythme-vm`, appelé par le code machine. C'est ce qu'on nomme le **runtime**.

## Cranelift, derrière une interface

Le cahier des charges (3.6) recommande Cranelift, un générateur de code machine écrit en Rust. L'essai le
confirme, avec un prix :

| Question | Mesuré |
|---|---|
| Appels terminaux sans limite ? | **oui**. Une fonction qui s'appelle un milliard de fois en dernier : 0,7 à 0,8 s, sans que la pile grandisse |
| Appeler une fonction Rust ? | oui |
| Fichiers objets, depuis Linux | faits pour Linux, macOS et Windows (x86_64 et ARM64), iOS ARM64, Android ARM64 |
| Android ARMv7 (32 bits) | **refusé** par Cranelift |
| WebAssembly | **refusé** : Cranelift ne produit pas de WebAssembly |
| Windows ARM64 | seulement avec le réglage `is_pic` à faux ; sinon il s'arrête brutalement |
| Bibliothèques de plus (`cargo tree`, sans le JIT) | 38 à l'exécution. Rythme en a 41 aujourd'hui avec les fenêtres, 15 sans |
| Rust nécessaire | la 0.138 demande Rust 1.97, la 0.139 demande 1.98 : Cranelift suit de près la dernière version |

« Objet fait » veut dire que le fichier existe et a le bon format. Seul le code de Linux x86_64 a été
exécuté (par le JIT) ; aucun objet n'a encore été lié à un programme.

D'où deux règles :

1. Cranelift vit dans **une seule crate**, `rythme-native`, derrière une option de compilation. Qui n'en a pas
   besoin (Facile, le playground, le registre) ne la compile pas.
2. Le reste de Rythme ne voit que cette interface (proposée ; ces types compilent avec ceux de la MIR) :

```rust
/// Ce qui transforme une MIR vérifiée en code. Aucun type de Cranelift n'en sort.
pub trait Backend {
    /// Un fichier objet pour `target`, avec un symbole par fonction.
    fn object(&self, program: &Program, target: &Target, options: Options) -> Result<Vec<u8>, NotYet>;
}

/// Tout le programme : les modules dans l'ordre où ils s'exécutent.
pub struct Program {
    pub modules: Vec<mir::Module>,
    /// Les fichiers, pour montrer les erreurs au même endroit que la VM.
    pub sources: Vec<(String, String)>,
}

/// Le système et le processeur visés, comme Rust les nomme : `aarch64-apple-ios`.
pub struct Target(pub String);

pub struct Options {
    pub optimize: bool,
    /// Garder la table qui relie le code machine aux lignes du programme.
    pub debug: bool,
}

/// Ce que ce backend ne sait pas encore traduire, et où. Le programme garde alors la VM.
pub struct NotYet {
    pub what: String,
    pub span: Span,
}
```

`NotYet` compte beaucoup : le natif couvrira le langage peu à peu. `rythme build --backend native` devra
dire quelle ligne il ne sait pas traduire, jamais donner un programme qui se trompe.

## Ce que le code machine demande au runtime

### Les valeurs

Une valeur garde ses 16 octets (`Value`). Quand la MIR est **certaine** qu'une valeur est un `Float` ou un
`Bool`, elle peut voyager seule, dans un registre du processeur. C'est là que le natif gagne vraiment.

Quand le type est inconnu, chaque opération doit encore le regarder. **Un programme sans types certains ira
donc moins vite que ce que « natif » laisse espérer.** Le gain dépend surtout de la HIR.

Un choix technique : la disposition de `Value` en mémoire est décidée par Rust et peut changer. Il faudra la
fixer (`#[repr(C)]` ou un accès par le runtime), et mesurer que la VM n'y perd rien.

### Les grands entiers

Un `Int` déborde en grand entier, sans erreur. `a + b` devient donc :

1. si le type n'est pas certain, regarder que les deux sont des entiers courts ;
2. les ajouter, et regarder si le processeur signale un débordement ;
3. si l'un des deux tests échoue, appeler `rythme_add`, la fonction Rust d'aujourd'hui.

Même un nombre connu comme `Int` peut être un grand entier. `Int` ne suffit pas pour tenir en 64 bits ; il
faut en plus une preuve que la valeur est petite, comme pour la position d'une boucle.

### Les compteurs

La VM augmente un compteur à chaque copie et le diminue à chaque oubli. Le code natif doit faire
**exactement** le même compte : un de moins détruit une valeur encore utilisée, un de plus empêche le
changement sur place, et une boucle rapide devient lente. Ces opérations seront écrites **dans la MIR**, par
un passage commun, puis vérifiées. Elles ne seront pas inventées par chaque backend.

### Les erreurs

Une erreur de Rythme n'est pas un arrêt brutal : c'est une valeur Rust, `Err(Diagnostic)`, avec sa place et la
liste des appels. Chaque appel natif au runtime rend donc deux choses, un état et un résultat, et saute vers
la sortie de la fonction si l'état dit « erreur ». La sortie rend les valeurs tenues et ajoute la fonction à la
liste des appels. `Ok`, `Err` et `?`, eux, sont des valeurs ordinaires : rien de spécial.

Le message doit rester le même, dans les huit langues : il est fabriqué par le runtime, à partir de la place
(`Span`) que le code machine lui donne.

### Les appels

- **Appels terminaux** : garantis par Cranelift avec sa convention d'appel `tail`. Une **convention d'appel**
  dit où l'on met les arguments. Nos fonctions auront donc deux entrées : une interne (`tail`), et une à la
  façon du système, pour que `map` ou une application puissent les appeler.
- **Appels trop profonds** : la VM dit E014. En natif, chaque fonction doit comparer la pile à une limite au
  départ, sinon le système tue le programme sans message. Le **nombre** d'appels permis ne sera pas le même
  que dans la VM ; c'est une différence à accepter et à écrire.

### Ce qui recharge le code source aujourd'hui

`async fn` lance un fil d'exécution qui **relit et recompile les fichiers** du programme (`src/tasks.rs`). Un
programme natif n'a plus ni source ni compilateur. Il faut d'abord que la tâche reçoive le programme déjà
préparé. De même, `help(f)` a besoin de la documentation de la fonction, à garder dans des tables.

## Comparer le natif et la VM

Le cahier des charges (10.3) compare « interpréteur, VM, natif ». Il n'y a plus d'interpréteur : les trois
points de comparaison sont **la 4.0.2 publiée, la VM du jour et le natif**.

L'outil **existe** pour les deux premiers : `tests/compat.rs`. Une nouvelle façon d'exécuter un programme est
une ligne dans sa table `ENGINES`, à côté de `vm` et `built`. Il lance chaque programme et compare la sortie,
les erreurs et le code de retour.

| Doit être identique | Peut différer, écrit et expliqué |
|---|---|
| la sortie, à l'octet près | l'heure, le hasard sans graine, la durée |
| le code, le message et la place d'une erreur | le nombre d'appels avant E014 |
| le code de retour | l'ordre de sortie de tâches lancées ensemble |
| les nombres à virgule, à l'octet près | les limites d'étapes de l'hôte |

Le cahier des charges accepte des différences sur les nombres à virgule. **Recommandation : ne pas les
accepter pour `+ - * /` et la comparaison.** Sur les processeurs visés, ils donnent le même résultat partout ;
il suffit de ne pas laisser l'optimiseur réunir `a * b + c` en une opération. Pour `sin` ou `exp`, le natif
appelle la même fonction Rust que la VM.

En plus des programmes écrits à la main : les programmes tirés au hasard de `tests/fuzz.rs`, lancés des deux
côtés, et les 15 programmes de `bench/` pour la vitesse.

## Plateforme par plateforme

« Accepté » : `cargo check --lib --no-default-features --target ...` passe avec Rust 1.97, depuis Linux. Rien de
plus : ni lancé, ni publié. L'état complet est dans [PLATFORMS.md](../PLATFORMS.md).

| Cible | Le runtime | Le code machine | Il manque |
|---|---|---|---|
| Linux, macOS, Windows, x86_64 et ARM64 | accepté | objet fait | l'édition de liens, le runtime en `.a`, les tests sur place |
| iOS ARM64 | accepté | objet fait | tout ce qui suit |
| Android ARM64 | accepté | objet fait | tout ce qui suit |
| Android ARMv7 | accepté | **impossible** avec Cranelift | la VM seulement |
| WebAssembly | accepté, publié (site) | à part | rester sur la VM en WebAssembly |

L'éditeur de liens est une vraie question : Rust utilise celui du système. **Un débutant sans outils de
développement ne pourra pas fabriquer un programme natif**, alors que `rythme build` marche partout aujourd'hui.
Recommandation : garder la VM comme réponse normale, et `--backend native` comme choix.

### iOS

1. Une bibliothèque statique (`.a`) : le runtime, plus le code du programme.
2. Une petite interface en C (`rythme_start`, `rythme_call`, `rythme_free`), que Swift sait appeler.
3. Les outils d'Apple, sur un Mac, pour lier, signer et publier. **Rythme ne les remplacera pas.**
4. Pas de JIT.
5. Ce que le système refuse à une application : lancer un autre programme (`run`, `ask` de la 4.1), par exemple.

### Android

1. Une bibliothèque partagée (`.so`), avec les outils natifs d'Android (NDK).
2. La même interface en C, et une couche **JNI** : la façon dont Java et Kotlin appellent du code machine.
3. Le paquet (APK ou AAB) est fait par les outils d'Android.
4. ARM64 seulement. ARMv7 (« si retenu », dit le cahier des charges) : **recommandation, ne pas le retenir** en
   5.0. Le natif y est impossible avec Cranelift ; la VM y serait possible, mais c'est une cible de plus à tester
   ([PLATFORMS.md](../PLATFORMS.md#android)).

**Le chemin le plus court vers le mobile n'est pas le natif.** La VM seule, liée dans une application, n'a
besoin ni de JIT ni de Cranelift, et son code est déjà accepté pour ces cibles. L'interface en C, elle, est
la même dans les deux cas : c'est par elle qu'il faut commencer.

## L'ordre conseillé

1. La MIR nourrit la VM, et toute la suite passe ([MIGRATION.md](MIGRATION.md)).
2. Natif, Linux x86_64 : nombres, comparaisons, boucles, appels. Tout le reste : `NotYet`.
3. Les valeurs du runtime, les compteurs, les erreurs avec leur place.
4. Fonctions prises en valeur, `match`, textes, `map` et les autres ; `tests/compat/` en entier.
5. Les autres systèmes de bureau, chacun testé sur sa machine avant d'être annoncé.
6. Tâches sans relire les sources ; tables pour le débogueur.
7. Mobile, après l'essai avec la VM seule.
