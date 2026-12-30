# Vérifier : ce qui est sûr, et ce qui ne l'est pas

Ce document dit ce que Rythme vérifie **aujourd'hui** (5.0), ce qu'il vérifiera, et les mots exacts qu'un
rapport a le droit d'employer. La cible est dans les parties 6 et 7 du
[second cahier des charges](RYTHME_5_SPEC_2.md#7-vérification-formelle--rythme-formal-proof-system).

Depuis la 5.0, `rythme verify` prouve **quelques** promesses des programmes, sur les entiers. **Rien n'est prouvé dans
Rythme lui-même**, le calcul qui prouve compris : il est testé, et le rapport le dit.

## Tester n'est pas prouver

Un test regarde quelques cas. Une preuve parle de **tous** les cas, sous des hypothèses écrites. Une hypothèse
oubliée rend la preuve trompeuse : le rapport doit donc les montrer.

## Ce qui est vérifié aujourd'hui

### Dans un programme

| Faute | Avant l'exécution | Pendant l'exécution |
|---|---|---|
| nom inconnu | E003, avant la première ligne | E003 |
| mauvais type | E005, E009, E027 **quand c'est certain** ; sinon, silence | E005 |
| cas oublié | W002, un avertissement | E006 |
| indice hors de la liste | `rythme verify`, quand il sait le prouver | E007 |
| `unwrap` sans valeur | `rythme verify`, quand il sait le prouver | E013 |
| division par zéro | `rythme verify`, quand il sait le prouver | E008 |
| promesse fausse (`requires`, `ensures`, `invariant`, `where`) | `rythme verify`, quand il sait le prouver | E029, à chaque passage |
| débordement d'un entier | sans objet : `Int` n'en a pas | au-delà de 100 000 chiffres, E023 ; jamais un résultat faux |
| liste ou texte bien trop grand | non | E023 |
| mémoire de la machine épuisée | non | non : le système arrête le programme |
| trop d'appels | non | E014 |
| mémoire (deux libérations, valeur disparue...) | sans objet : le langage ne permet pas de l'écrire | dépend de la VM, ci-dessous |
| boucle sans fin | non | non ; un hôte peut limiter les étapes |

**« Aucune erreur trouvée » ne veut pas dire « juste ».** Le vérificateur se tait quand il n'est pas sûr, pour ne
jamais refuser un programme correct.

### Dans Rythme lui-même

| Moyen | Ce qu'il montre | État |
|---|---|---|
| le compilateur Rust | pas de faute de mémoire, **si** les blocs `unsafe` sont justes | existe ; la VM a des blocs `unsafe` ([la liste](architecture/VM.md#le-code-unsafe)) |
| `Chunk::check` | chaque instruction de la VM lit une case qui existe, chaque saut arrive quelque part | existe, à chaque fonction compilée |
| 1 006 tests, 740 programmes de référence | mêmes résultats que la 4.0.2 et que chaque version publiée depuis | existe : [TESTING.md](TESTING.md), [COMPATIBILITY.md](COMPATIBILITY.md) |
| programmes au hasard | aucun plantage trouvé | existe, avec une graine fixe |
| Miri, sur la VM | pas de faute de mémoire dans les cas lancés | existe, à chaque changement, dans la CI |
| relecture de la HIR et de la MIR, les deux formes du futur compilateur ([COMPILER.md](architecture/COMPILER.md)) | leur forme est correcte après chaque passe | écrit et testé, dans `crates/rythme-ir` ; **`rythme` ne s'en sert pas** |
| même résultat par la MIR et par la VM | sur les programmes du dépôt et au hasard | de même |
| même résultat par le code natif et par la VM | sur la partie du langage qu'il accepte | écrit et testé, dans `crates/rythme-native` ([NATIVE.md](architecture/NATIVE.md)) ; de même |

Tous ces moyens sont des tests ou des contrôles. Aucun n'est une preuve que Rythme fait ce que dit le programme.

## Ce qui viendra

Dans l'ordre. Les deux premières lignes sont commencées, à côté de `rythme` ; les 3 et 4 sont dans la 5.0.

| Étape | Ce qu'on saura dire | Ce qu'on ne saura toujours pas dire |
|---|---|---|
| 1. **Relecture des formes** (*IR verifier*) après chaque passe | la MIR est bien formée | qu'elle fait ce que dit le programme |
| 2. **Tests différentiels** : 4.0.2, VM du jour, MIR, natif, sur les mêmes programmes | aucune différence sur ces programmes : `TESTED` | qu'il n'y en a pas ailleurs |
| 3. **Contrats** pendant l'exécution ([CONTRACTS.md](language/CONTRACTS.md)) : **fait** | une promesse fausse arrête le programme : `CHECKED` | qu'elle est toujours vraie |
| 4. **Petit calcul en Rust** sur les entiers et les comparaisons : **fait** | quelques promesses pour toutes les valeurs : `PROVED` | les autres : elles restent `CHECKED` |
| 5. **Solveur** extérieur, en option | plus de promesses `PROVED` | ce qu'il abandonne après son délai |
| 6. **Lean**, sur un petit cœur de la MIR | des passes justes **sur le modèle** | que le code Rust est le modèle |

### Le solveur

Un **solveur SMT** cherche des valeurs qui rendraient une promesse fausse. S'il montre qu'il n'y en a pas, elle est
vraie. Le plus connu, Z3, est écrit en C++ ; Rythme est en Rust seulement. Donc :

- jamais lié à `rythme`, jamais installé par lui : un **programme à part**, trouvé s'il est là, comme `git` et `curl`
  aujourd'hui ;
- on lui parle en SMT-LIB, un texte que plusieurs solveurs lisent : pas de lien avec un seul ;
- sans lui, `rythme verify` marche et dit `NOT PROVED` ou `CHECKED` là où il aurait servi ;
- « je ne sais pas » et « trop long » ne changent rien : la promesse garde le mot qu'elle aurait sans lui. Ce n'est
  jamais une erreur du programme ;
- son nom et sa version sont dans le rapport : on lui fait confiance, il faut que cela se voie.

### Lean, et ce qu'une preuve en Lean ne dit pas

Lean est un logiciel qui vérifie des démonstrations. Un outil d'atelier : ni `rythme` ni ses utilisateurs n'en ont
besoin. Le cœur à décrire, volontairement petit : entiers sans limite, booléens, blocs, sauts, `Return`, `Fail`. Ni
textes, ni listes, ni fonctions en valeur. Trois choses à démontrer, dans cet ordre :

1. une MIR acceptée par la relecture ne reste jamais coincée ;
2. retirer une instruction inutile ne change ni le résultat, ni l'erreur ;
3. calculer d'avance `2 + 3` non plus.

**La limite, à répéter partout où l'on en parle** : la preuve porte sur le modèle écrit en Lean, pas sur les
fichiers Rust. Entre les deux, il n'y a que des tests : les mêmes petites MIR, exécutées par le modèle et par
Rust. Une passe de Rythme dont le modèle est démontré reste donc `TESTED` ; le rapport ajoute « modèle démontré ».

### D'autres outils cités par le cahier des charges

| Outil | Place proposée |
|---|---|
| Miri | dans la CI depuis la 5.1, sur la VM |
| Kani, Creusot | un essai, sur `buffer.rs` ou `bigint.rs`, petits et sensibles ; gardés s'ils trouvent quelque chose |
| proptest | non : `tests/fuzz.rs` et `check_all` font déjà ce travail, sans dépendance |
| exploration d'un modèle (*model checking*) | plus tard, pour les tâches et leur annulation, quand elles existeront |

## Les mots du rapport

Ils sont en anglais dans toutes les langues, comme les codes d'erreur, pour qu'un programme puisse les lire. Les
explications autour sont traduites.

### Pour une promesse

| Mot | Sens exact | Ce que le rapport doit donner avec |
|---|---|---|
| `PROVED` | vraie chaque fois que le programme passe à cet endroit, sous les hypothèses écrites | par quoi, et chaque hypothèse |
| `CHECKED` | vérifiée pendant l'exécution, à chaque passage ; fausse, elle arrête le programme | pourquoi elle n'est pas prouvée, et le nombre de cas essayés s'il y en a |
| `TESTED` | vraie dans tous les cas essayés, et rien ne la vérifie à l'exécution | le nombre de cas |
| `NOT PROVED` | on ne sait pas, et rien ne la vérifie | ce qui a bloqué |
| `BROKEN` | fausse : un cas a été trouvé | ce cas |

`PROVED` ne dit pas que le programme arrive jusque-là : il peut s'arrêter avant, sur une erreur, ou ne jamais finir. La
fin d'un programme est une promesse à part (`Termination`).

Les règles, sans exception :

1. **`PROVED` n'est jamais écrit pour ce qui est testé, vérifié à l'exécution ou supposé.**
2. Un seul mot par promesse et par endroit. Quand deux conviennent, celui qui protège le plus :
   `PROVED`, puis `CHECKED`, puis `TESTED`.
3. Une preuve qui s'appuie sur une promesse `CHECKED` ou supposée la nomme dans ses hypothèses.
4. Un mot vaut pour un fichier exact et une version exacte de `rythme`. Le rapport donne l'empreinte des fichiers.
5. En cas de doute, le mot le plus faible.

### Pour un résumé

| Mot | Sens |
|---|---|
| `PROVED`, `CHECKED`, `TESTED`, `NOT PROVED` | **toutes** les promesses de la ligne ont ce mot |
| `PARTIAL` | elles n'ont pas toutes le même ; les nombres suivent |
| `BROKEN` | au moins une est fausse |
| `NONE` | il n'y a rien à vérifier : ce n'est pas un succès |

Et une seule conclusion : `FULLY VERIFIED` quand tout est `PROVED`, `NOT FULLY VERIFIED` sinon, `BROKEN` si une promesse
est fausse.

**`PASSED`, présent dans l'exemple du cahier des charges, n'est pas repris.** Il ne dit pas s'il s'agit d'une preuve
ou d'un test : c'est justement la confusion que le cahier des charges interdit.

## Le rapport

Pour ce fichier `half.ry` :

```text
fn half(n: Int) -> Int
  requires n % 2 == 0
  ensures result * 2 == n
  n // 2
end
x = int(input())
print(half(4))
print(half(x))
```

le texte est :

```text
rythme verify half.ry        rythme 5.10.0 · sha256:60335868678a

Contracts           PARTIAL      2 PROVED, 1 CHECKED
Division by zero    PROVED       2 PROVED
Index in range      NONE
Value to unwrap     NONE
Termination         NOT PROVED   what `input` does is not known here

half.ry:3  ensures result * 2 == n  PROVED   by the integer rules
    relying on: n: Int; requires n % 2 == 0
half.ry:7  requires n % 2 == 0      PROVED   by the integer rules
half.ry:8  requires n % 2 == 0      CHECKED  it depends on a value not known here

Relies on, not proved: the integer rules, the compiler, the virtual machine (TESTED); the types written in the code
Leaves out: the other errors that stop a program, its time and its memory

Overall: NOT FULLY VERIFIED
```

La ligne **« Relies on »** est toujours là. Tout ce que Rythme croit sans l'avoir démontré y est : les règles qui ont
servi à prouver (elles aussi sont un programme, qui peut se tromper), le compilateur, la VM ou le code natif, le solveur. L'exemple du cahier des charges écrit « Memory safety PROVED » ; Rythme n'a pas le droit
de l'écrire tant que la VM contient du code `unsafe` seulement testé. Un programme ne peut pas **demander** une
faute de mémoire ; ce que fait la VM, lui, est dans cette ligne.

`rythme verify half.ry --format json` donne la même chose, avec les divisions, les indices et les `unwrap`, prouvés ou non. Le
format est dans [le schéma](rythme-output.schema.json) (`verify`). Ici, les deux appels seulement :

```json
{
  "version": 1, "command": "verify", "rythme": "5.10.0", "language": "en",
  "files": [{"path": "half.ry", "sha256": "6033...", "termination": "NOT PROVED", "overall": "NOT FULLY VERIFIED"}],
  "promises": [
    {
      "kind": "requires", "text": "n % 2 == 0",
      "at": {"path": "half.ry", "line": 7, "column": 7},
      "status": "PROVED", "by": "integers", "assumes": []
    },
    {
      "kind": "requires", "text": "n % 2 == 0",
      "at": {"path": "half.ry", "line": 8, "column": 7},
      "status": "CHECKED", "why": "it depends on a value not known here"
    }
  ],
  "relies_on": [
    {"name": "integers", "status": "TESTED"},
    {"name": "compiler", "status": "TESTED"},
    {"name": "vm", "status": "TESTED"},
    {"name": "written_types", "status": "NOT PROVED"}
  ],
  "overall": "NOT FULLY VERIFIED"
}
```

| Champ | Toujours là ? |
|---|---|
| `kind`, `text`, `at`, `status` | oui |
| `by`, `assumes` | avec `PROVED` ; `by` est `integers`, ou `numbers` quand un nombre à virgule est en jeu ; une liste vide se lit « aucune hypothèse » |
| `why` | avec `CHECKED` |
| `cases` | avec `CHECKED`, quand la fonction a pu être lancée sur des valeurs |
| `values` | avec `BROKEN` |

Code de sortie : 0, ou 1 si une promesse est `BROKEN`. Ne pas tout prouver n'est pas une faute.

## Comment `rythme verify` prouve

Le code est dans `src/verify/` : `reason.rs` suit le programme sans le lancer, `numbers.rs` fait le calcul sur les entiers,
`reason/decimals.rs` celui sur les nombres à virgule, `reason/turns.rs` cherche ce que garde une boucle, `tried.rs`
essaie des valeurs.

1. **Suivre chaque chemin.** Un paramètre `n: Int` est un entier inconnu. À chaque `if`, les deux chemins sont suivis,
   chacun avec ce que l'on sait en plus. Ce qui n'est pas compris donne une valeur inconnue : on prouve moins, jamais
   faux.
2. **Une liste** se souvient d'où viennent ses éléments : d'une autre liste, d'un `filter`, d'un `map`, de `push`. Pour
   juger `all(xs f)`, un élément quelconque est pris, et `f` suivie sur lui. Après un `all` vrai, on le sait de chaque
   élément de cette liste, et d'aucune autre.
   **Un enregistrement** se souvient de ses champs, et de ce que l'on ne sait pas des autres : après `{..p x: 3}`, ceux de
   `p` sont toujours ceux de `p`. **Un dictionnaire** se souvient des clés mises et enlevées. Deux clés dont on ne sait pas
   si elles sont la même laissent les deux cas ouverts.
   **Un texte** est connu par sa longueur : `len` compte ses caractères un par un, donc celle de `a + b` est la somme des
   deux. Deux textes égaux ont la même longueur ; l'inverse n'est vrai que pour `""`.
   **Une `Option`** est une condition (y a-t-il une valeur ?) et la valeur. Ce que l'on sait de la valeur n'est vrai
   qu'avec la condition : `first(xs)` est positif si tout `xs` l'est, mais il peut ne pas y avoir de premier.
   **Un type à plusieurs cas** : quel cas est une valeur, c'est un nombre entre 0 et le nombre de cas. Un motif qui ne prend
   pas la valeur dit que ce n'est pas ce nombre-là ; après tous les cas, il n'en reste aucun. Sans type écrit, la valeur peut
   aussi être autre chose. Les champs d'un cas sont les mêmes à chaque fois, et la condition du type n'est sue que dans son cas.
   **Une fonction donnée à une autre** est suivie sur les éléments de la liste (`map(xs half)`), ou à travers le code de la
   fonction du programme qui la reçoit (`twice(half 3)`, trois l'une dans l'autre au plus). Si elle y part ailleurs, dans une
   liste, un résultat ou un nom qui change, ses `requires` restent `CHECKED`.
3. **Une boucle** : les noms qu'elle change deviennent inconnus, sauf ce que dit l'`invariant`. Celui-ci est jugé à
   l'entrée, puis à la fin d'un tour quelconque. Depuis la 5.5, des faits simples sont cherchés en plus, sans qu'on les écrive : un nombre qui
   reste au-dessus (ou au-dessous) de sa première valeur, de 0, de 1 ou d'un nombre que la boucle ne change pas ; deux nombres dont
   l'un ne grandit pas plus vite que l'autre, ou dont l'un reçoit ce que l'autre perd ; la longueur d'une liste, comparée au
   nombre de tours d'un `for` ; ce que `ensures all(result f)` dit de chaque élément. On garde d'abord tous ceux qui sont vrais à l'entrée,
   puis un tour quelconque est suivi en les croyant tous : ceux qui ne sont plus prouvés à la fin sont enlevés, et on
   recommence, jusqu'à ce qu'il ne reste que des faits qui se gardent ensemble. Une condition qui peut arrêter le programme
   (`xs[i] > 0`) n'est jamais prise pour un fait : la calculer dirait déjà que `i` est dans la liste. Pour un `fold`, trois faits simples sont essayés sans qu'on les écrive : jamais
   sous 0, jamais sous la première valeur, jamais au-dessus. Ce qui garde sa sorte à chaque tour (un entier, une liste
   d'entiers, un enregistrement avec les mêmes champs, un dictionnaire) l'a encore après.
4. **La fin** : pour un `while`, ou une fonction qui s'appelle elle-même, un entier (un paramètre, une longueur, la
   différence ou la somme de deux, ou un poids) doit être au moins 0 et diminuer à chaque fois, sur tous les chemins. Le même pour tous les
   appels. Pour des fonctions qui s'appellent l'une l'autre, un entier est cherché pour chacune : aucun appel ne
   l'agrandit, et sur chaque retour à la même fonction, un appel le diminue et un appel part d'un nombre au moins égal
   à 0. Le **poids** d'une valeur est 1 de plus que celui de toutes ses parties : une
   branche pèse moins que son arbre, un élément moins que sa liste. Les appels à travers `map(xs f)` comptent aussi ; une
   fonction qui part ailleurs reste `NOT PROVED`.
5. **Prouver**, c'est supposer le contraire et n'y trouver aucune solution entière. `a // b` et `a % b` deviennent deux
   entiers `q` et `r` avec `a == b * q + r` et un reste borné par `b`. Le reste est du calcul de sommes (la méthode de
   Fourier et Motzkin, en arrondissant aux entiers), plus deux faits : un carré n'est pas négatif, un produit de deux
   nombres positifs est positif.
6. **Un nombre à virgule** n'est connu que par son ordre : au-dessus ou au-dessous de quels autres. Une contradiction est un
   tour qui revient à son point de départ, `a <= b`, `b < a`. Les règles suivent l'arrondi de la machine, qui garde l'ordre : si
   `b >= 0.0`, alors `a + b >= a`, jamais `>`. Un grand entier qui devient un nombre à virgule est un autre nombre, et de lui
   on ne sait que le signe. `nan` n'a pas d'ordre : le programme s'arrête quand il le compare, donc jamais une promesse n'est
   *fausse* à cause de lui, et deux nombres ne sont jamais dits égaux, puisque `nan` ne l'est pas à lui-même.
7. **La recherche s'arrête** après un travail fixé, le même sur toutes les machines : la promesse reste `CHECKED`.
8. **Chercher un cas faux** : les fonctions qui ne font que calculer, dont les paramètres sont écrits `Int`, `Float`, `Bool`,
   `Text`, `List(Int)`, `List(Float)`, `List(Text)`, `Option(Int)`, `Dict(Int Int)`, `Dict(Text Int)`, ou un enregistrement de ceux-là, sont lancées sur 300 cas au plus, toujours les mêmes.

**Ce qui est cru, et écrit dans le rapport** : un type écrit (`n: Int` n'est pas vérifié à l'exécution quand la valeur
vient d'ailleurs), et une promesse déjà passée (le programme s'arrête si elle est fausse).

**Comment on sait qu'il ne ment pas** : `tests/verify.rs` écrit des programmes au hasard, avec des promesses au hasard, les
juge, puis les lance sur 169 paires de valeurs. Une promesse dite `PROVED` qui arrête un seul de ces lancements fait
échouer le test. Deux autres font de même pour les listes (152 cas chacun), et pour les fonctions et les `while` dont la
fin est dite `PROVED` : un seul qui continue sans fin fait échouer le test. Un autre passe en revue 432 phrases sur `//`
et `%`, pour tous les signes. La suite essaie 480 programmes à chaque passage ; 13 500 autres avaient été essayés avant la
5.0 : 11 701 `PROVED`, aucun faux. Depuis la 5.2, deux recherches de plus font de même pour les enregistrements et les dictionnaires (210 cas chacun),
et pour deux ou trois fonctions qui s'appellent l'une l'autre : 3 500 programmes essayés avant la 5.2, aucun faux. Depuis la 5.3,
deux autres le font pour les textes et pour les `Option` : plus de 110 000 `PROVED` essayés, aucun faux. Avant cela, elles
en avaient trouvé deux : la règle prenait `min_by` pour une fonction qui donne une `Option`. Depuis la 5.4,
deux autres le font pour les types à plusieurs cas avec des fonctions données en valeur, et pour les fonctions qui
parcourent un arbre : plus de 13 000 `PROVED` essayés, aucun faux. Avant cela, une relecture en avait trouvé trois sortes que le
hasard ne voyait pas : un champ qui est aussi une fonction, un nom de fonction qui change dans une boucle, une fonction donnée depuis le haut du
fichier. Elles ont maintenant leurs tests. Depuis la 5.5, deux autres le font pour les
boucles sans `invariant` et pour les nombres à virgule, avec l'infini, `nan`, les plus petits et les plus grands nombres : 8 300 programmes essayés avant la 5.5, aucun faux. Avant cela, une
relecture en avait trouvé une sorte : les conditions qui peuvent arrêter le programme, ci-dessus. Et 92 fausses règles, glissées exprès une par une, ont fait échouer un de ces
tests, au hasard ou écrit à la main. Deux autres changements n'ont été vus par aucun : ils enlèvent une précaution dont aucun programme
essayé n'a besoin. Ce sont des tests, pas une preuve.

## Ce que le cahier des charges vise, et ce qu'on peut en promettre

| Élément (7.3) | Visé | Ce qu'on pourra dire honnêtement en 5.0 |
|---|---|---|
| Type checker | correction démontrée | `TESTED` |
| Ownership checker | *soundness* démontrée | sans objet : [pourquoi](../ROADMAP.md#la-mémoire) |
| IR verifier | invariants prouvés | `TESTED` ; un petit modèle démontré, peut-être |
| Optimizer | passes qui gardent le sens | `TESTED` ; deux passes démontrées sur le modèle, peut-être |
| VM, natif, runtime | conformité | `TESTED` |
| Bibliothèque standard | tests et preuves ciblées | `TESTED` |

C'est moins que ce que demande le texte. Le dire est la première garantie.
