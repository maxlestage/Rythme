# La machine virtuelle

Tout ce qui suit **existe** dans Rythme 4.0.2, sauf la dernière partie. La VM est un programme Rust qui lit
des instructions simples et les exécute une par une. Elle reste la **référence** de Rythme 5 : le natif
devra donner les mêmes résultats qu'elle.

| Fichier | Lignes | Rôle |
|---|---:|---|
| `crates/rythme-vm/src/vm/mod.rs` | 1 083 | les instructions (`Op`), la liste d'une fonction (`Chunk`), ses vérifications, ses tests |
| `crates/rythme-vm/src/vm/gen.rs` | 1 046 | fabrique les instructions depuis l'arbre de `compile.rs` |
| `crates/rythme-vm/src/vm/run.rs` | 1 611 | les exécute |
| `crates/rythme-vm/src/vm/stack.rs` | 200 | la pile des valeurs |
| `crates/rythme-vm/src/interp.rs` | 1 992 | les noms du programme, les appels, les limites, les opérations rares |

(`wc -l crates/rythme-vm/src/vm/*.rs crates/rythme-vm/src/interp.rs`)

`run.rs` ajoute des méthodes au type `Interp`, défini dans `interp.rs`. Rust ne le permet que dans une même
crate : **ces deux modules partiront ensemble**.

## Des registres, pas une pile

Chaque fonction qui tourne a un **cadre** : une rangée de cases numérotées, les **registres**. D'abord ses
arguments, puis ses noms, puis les valeurs de passage.

```text
Add { dst: 1, a: 1, b: 4 }      case 1 = case 1 + case 4
```

Une machine à pile demanderait trois instructions et deux copies de plus. Les copies comptent : une valeur
partagée tient un compteur, qu'il faut augmenter puis diminuer.

- Il y a **57 instructions** différentes, de 16 octets au plus (vérifié par un test de `crates/rythme-vm/src/vm/mod.rs`).
- Ce qui ne tient pas dans une instruction est dans des tables à côté : constantes, noms, motifs.
- `Chunk::spans` garde, pour chaque instruction, les places à montrer si elle échoue.

### Les raccourcis

Quelques instructions font d'un coup ce qui est fréquent :

| Instruction | Pour |
|---|---|
| `AddInt`, `SubInt`, `BinaryInt` | `n + 1`, `n - 1`, `n * 2` |
| `JumpCmp`, `JumpCmpInt` | comparer et sauter : `if n < 2` |
| `CallGlobal` | appeler une fonction du programme dont le nom a sûrement une valeur |
| `Take` | déplacer une valeur lue pour la dernière fois, au lieu de la copier |
| `Replace` | `xs = set_at(xs i v)`, sur place si personne d'autre ne tient la liste |

Deux entiers de 64 bits passent par un chemin court. Si le résultat déborde, l'opération est refaite par le
chemin lent, qui donne un grand entier.

Une limite connue : la recherche des dernières lectures (`last_uses`, dans `gen.rs`) s'arrête quand un saut
revient en arrière. **Une fonction avec une boucle ne profite donc qu'en partie de `Take`.** Le commentaire
du code dit encore que les sauts vont seulement en avant ; ce n'est plus vrai depuis les boucles de la 4.0.
La MIR, où l'on suit chaque valeur, règle ce cas.

## Les appels

- Les arguments sont calculés dans les dernières cases de celui qui appelle. Elles deviennent les
  premières de celui qui est appelé : rien n'est copié.
- Un appel ordinaire reste dans la même boucle (`exec`), depuis la 5.4. La fonction qui attend est notée dans une
  liste (`Interp::waiting`) : où reprendre, où ranger le résultat, où est son cadre. L'appel ne prend **rien** sur la
  pile de la machine.
- À la fin d'une fonction, ses cases sont vidées. `gen::finish` sait lesquelles ne tiennent sûrement plus rien, selon
  le chemin suivi : `Return` commence après elles (`free`).
- Un **appel terminal** (la dernière chose que fait une fonction) prend la place de celui qui appelle. Il
  n'y a **pas de limite** à leur nombre, entre plusieurs fonctions aussi.
- Une fonction du langage qui appelle une fonction du programme (`map`, `fold`) entre à nouveau dans `exec`. Là
  seulement, un appel prend de la pile de la machine.

### Les boucles, depuis la 5.3

Ce qu'une boucle fait à chaque tour n'est plus une suite de petites instructions :

- un calcul ou une comparaison entre un nom et un nombre écrit (`i += 1`, `while i < n`, `x % 2 == 0`) est **une**
  instruction, qui saute elle-même ;
- `for i in 1..n` compte dans un registre, sans fabriquer la suite ;
- `xs[i] = v`, `d[k] += 1`, `grid[y][x] = v` changent la valeur **là où elle est**, quand elle n'est tenue qu'une fois ;
- deux nombres à virgule, ou deux petits entiers, sont traités dans la boucle de la VM ; le reste (grands entiers,
  erreurs) est dans des fonctions à part, pour que la boucle reste petite ;
- `vm/machine.rs` demande au compilateur de garder de vrais sauts, que le processeur devine.

Le résultat est celui d'avant dans tous les cas : `tests/compat/programs/since-5.2` et les
programmes au hasard de `tests/fuzz.rs` le vérifient.

### Les limites

| Limite | Valeur | Erreur | Où |
|---|---|---|---|
| appels en cours, commande `rythme` | 983 040 | E014 | 960 Mio, à 1 Kio par appel (`src/main.rs`, `crates/rythme-vm/src/vm/run.rs`) |
| appels en cours, page web | 600 | E014 | `playground/src/lib.rs` |
| éléments d'une liste | 50 millions | — | `crates/rythme-vm/src/interp.rs` |
| taille d'un texte | 100 Mo | — | `crates/rythme-vm/src/interp.rs` |
| chiffres d'un entier | 100 000 | E023 | `crates/rythme-syntax/src/bigint.rs` |

Le premier nombre est exact pour une fonction qui s'appelle elle-même (la 5.3.0 s'arrêtait à 898 779, la 5.2.0 à
706 905). Il est atteint avant par une fonction qui tient plus de 42 valeurs, ou qui se rappelle à travers `map` :

```bash
rythme -e 'fn f(n) = if n == 0 then 0 else 1 + f(n - 1)
print(f(2000000))'
# error[E014]: too many nested calls (983040 calls in progress)
```

L'hôte peut aussi limiter les **étapes** (appels et tours de boucle) avec `Interp::set_step_limit`. Facile
s'en sert pour arrêter un programme trop long.

## Les valeurs

Une valeur (`Value`, `crates/rythme-vm/src/value.rs`) tient en **16 octets** (vérifié par un test). Les petites y sont
entières : `()`, `Bool`, `Int`, `Float`, symbole. Les autres sont une adresse vers la mémoire : grand entier,
texte, liste, enregistrement, variante, dictionnaire, ensemble, fonction.

- **La mémoire est rendue par comptage** (`Rc`) : chaque valeur sait combien de fois elle est tenue, et
  disparaît à zéro. Il n'y a pas de ramasse-miettes, donc pas de pause.
- **Une valeur ne change pas**, donc deux valeurs ne peuvent pas se tenir l'une l'autre en rond.
- Quand le compteur vaut 1, la VM change la valeur **sur place** : personne ne peut le voir. C'est ce qui
  rend `xs = xs + [x]` rapide dans une boucle.
- Les compteurs ne sont pas faits pour plusieurs fils d'exécution. Une `async fn` tourne donc avec **son
  propre** interpréteur, et les valeurs lui sont copiées (`crates/rythme-vm/src/tasks.rs`).

## Le code `unsafe`

Rust vérifie la mémoire, sauf dans un bloc `unsafe`, où c'est à nous de le faire. Lignes qui contiennent ce
mot (`grep -c unsafe`) : `vm/run.rs` 88, `builtins/terminal.rs` 19, `buffer.rs` 13, `processes.rs` 4,
`value.rs` 3, `vm/machine.rs` 2, `vm/mod.rs` 1.

La VM s'appuie sur les vérifications de `Chunk::check` : chaque registre existe, chaque saut arrive quelque
part, la dernière instruction sort. **Tout nouveau fabricant d'instructions, celui de la MIR compris, doit
passer par `Chunk::check`.** Un outil de Rust, Miri, cherche les fautes de mémoire :

```bash
MIRIFLAGS=-Zmiri-disable-isolation cargo +nightly miri test -p rythme-vm --lib vm
```

## Le débogueur

Une fonction préparée pour le débogueur a des instructions de plus (`Stop`), et des tours de boucle qui
l'appellent. Le code normal n'en a aucune et ne perd rien. `src/debug/mod.rs` et la VM se connaissent
directement : c'est un des liens à couper ([MIGRATION.md](MIGRATION.md)).

## Ce qui manque pour un fichier `.rybc`

Le cahier des charges (12) veut un fichier de bytecode avec une version, un en-tête, des tables et une
signature. **À faire** : aujourd'hui, `Chunk` ne vit qu'en mémoire. Il contient :

- des adresses (`Rc`) et des valeurs déjà construites ;
- des mémoires d'appel, remplies pendant l'exécution (`GlobalSite`, `ShapeSeen`) ;
- l'AST de chaque fonction (`FnDef`), pour `help(f)`, le débogueur et les messages ;
- des noms en `Sym`, des nombres qui changent d'un lancement à l'autre.

Il faudrait donc un format à part, et une fabrique dans les deux sens.

**Recommandation : après la MIR, et seulement s'il sert.** Le chargement depuis le texte marche, `rythme build`
donne déjà un seul fichier, et un format publié est une promesse à tenir pour toujours. Les instructions
actuelles changent encore à chaque version ; les figer maintenant coûterait plus que cela ne rapporte.

## Ce qui ne doit pas changer

Pendant toute la migration, la VM garde les mêmes valeurs, les mêmes erreurs aux mêmes places, les mêmes
limites et sa vitesse. Les moyens de le vérifier existent :

| Moyen | Ce qu'il compare |
|---|---|
| `cargo test --test compat` | les programmes de `tests/compat/` avec ce que donnait la 4.0.2 publiée |
| `cargo test` | tout le reste, dont `tests/steps.rs` |
| `RYTHME_FUZZ_CASES=1000000 cargo test --release --test fuzz -- --ignored` | des programmes tirés au hasard |
| `RYTHME=chemin/rythme bench/run.sh` | la vitesse et la sortie des 15 programmes de `bench/` |
