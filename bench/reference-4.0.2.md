# Mesures de référence : Rythme 4.0.2

Ces nombres servent de **point de départ**. Toute version suivante, puis la machine virtuelle et le code
natif de la 5, se compareront à eux. Ils répondent à la partie 10.5 du
[cahier des charges](../docs/RYTHME_5_SPEC.md).

**Un temps ne se compare qu'à un temps pris sur la même machine.** Pour juger un changement, ne prenez pas
les nombres de cette page : mesurez les deux programmes, l'ancien et le nouveau, l'un après l'autre.

## La machine

| | |
|---|---|
| Date | 24 décembre 2026 |
| Processeur | Intel Xeon à 2,30 GHz, 4 cœurs, machine virtuelle (KVM) |
| Mémoire | 15 Gio |
| Système | Linux 6.18.44, x86_64 |
| Programme | `rythme` 4.0.2 publié, 14 461 528 octets |

**La machine n'était pas calme** : d'autres compilations tournaient (charge de 2,7 à 3,3 pour 4 cœurs). C'est
pourquoi chaque mesure est faite plusieurs fois et garde le **meilleur** temps, le moins gêné par le reste.
Deux séries complètes, prises à dix minutes d'écart, donnent des meilleurs temps écartés de moins de
20 %, sauf `fmt` sur les deux premiers programmes (jusqu'à 30 %). Un écart plus petit que cela ne prouve rien.

Le **nombre d'instructions** exécutées par le processeur, plus bas, est bien plus stable : c'est lui qu'il
faut regarder pour un petit changement.

## Les commandes

Avec le programme publié à la place de `chemin/rythme` :

```sh
RYTHME=chemin/rythme bench/run.sh 10          # les 15 programmes, meilleur temps sur 10
tests/compat/measure.sh chemin/rythme         # démarrage, vérification, JSON, tâches, mémoire
tests/compat/measure.sh chemin/rythme count   # les instructions, avec valgrind (environ 8 minutes)
```

`measure.sh` marche sous Linux seulement : il lit `/proc`, et `valgrind` compte les instructions.

## Les 15 programmes de `bench/`

Chacun affiche un résultat, comparé à son fichier `.out` : les 15 étaient justes. Le temps comprend le
démarrage. La mémoire est la plus grande quantité tenue par le programme (`VmHWM` de Linux).

| Programme | Ce qu'il mesure | Temps (s) | Instructions (millions) | Mémoire (Mo) |
|---|---|---:|---:|---:|
| `append` | listes qui grandissent | 0,035 | 412 | 18,4 |
| `bst` | arbres binaires | 0,405 | 3 769 | 23,7 |
| `closures` | fonctions données à `map`, `filter`... | 0,281 | 3 270 | 40,8 |
| `count` | dix millions d'appels qui se suivent | 0,171 | 2 162 | 9,9 |
| `fib` | appels de fonctions | 0,019 | 211 | 9,7 |
| `local` | fonctions définies dans une fonction | 0,166 | 2 000 | 9,8 |
| `match` | choix par motifs | 0,179 | 2 323 | 9,8 |
| `ml` | matrices et vecteurs | 0,025 | 198 | 11,1 |
| `pipeline` | `\|>` sur de longues listes | 0,235 | 1 845 | 48,8 |
| `records` | fiches et champs | 0,121 | 1 301 | 9,7 |
| `regex` | expressions régulières | 0,119 | 1 075 | 39,1 |
| `sieve` | crible des nombres premiers | 0,087 | 1 100 | 19,5 |
| `sort` | tri | 0,059 | 526 | 30,3 |
| `text` | textes | 0,235 | 2 640 | 60,9 |
| `textbuild` | textes construits morceau par morceau | 0,043 | 532 | 19,4 |

## Le démarrage

Meilleur temps et temps du milieu, sur 200 lancements. La première ligne est ce que coûte le simple fait de
lancer un programme sur cette machine : à retirer des autres.

| Commande | Meilleur (ms) | Milieu (ms) |
|---|---:|---:|
| `/bin/true`, qui ne fait rien | 1,00 | 1,41 |
| `rythme version` | 1,75 | 2,44 |
| `rythme run` d'un fichier vide | 2,12 | 2,85 |
| `rythme run` de `print("Hello, World!")` | 2,24 | 3,02 |
| `rythme check` du même | 2,06 | 3,13 |
| un programme fait par `rythme build` | 2,10 | 2,82 |

Rythme lui-même démarre donc en un peu plus d'une milliseconde. Un programme vide tient 9,5 Mo de mémoire.
`rythme build` d'un programme d'une ligne prend 8,6 ms (18 ms au milieu) : il copie `rythme`.

## Vérifier et compiler un gros programme

`measure.sh` écrit des programmes de 100, 1 000 et 5 000 fonctions, de 14 lignes chacune, puis les donne à
`check`, `run` et `fmt --check`. En `run`, une seule fonction est appelée : presque tout le temps est celui de
la lecture, de la vérification et de la compilation. Meilleur temps sur 20.

| Lignes | Taille | `check` | `run` | `fmt --check` | Instructions de `run` (millions) | Mémoire de `run` |
|---:|---:|---:|---:|---:|---:|---:|
| 1 401 | 27 Ko | 9,5 ms | 10,1 ms | 15,8 ms | 91 | non mesurée |
| 14 001 | 279 Ko | 110 ms | 121 ms | 125 ms | 895 | 24,4 Mo |
| 70 001 | 1,4 Mo | 797 ms | 866 ms | 825 ms | 4 449 | 90,1 Mo |

Ce que cela dit :

- **Lire et vérifier est presque tout** : 4 183 des 4 449 millions d'instructions du plus gros. Compiler vers
  la machine virtuelle ajoute environ 6 %.
- Le nombre d'instructions grandit comme le programme : 5 fois plus de lignes, 5 fois plus d'instructions.
  Mais le **temps** grandit 7 fois. Cause probable, non vérifiée : le programme ne tient plus dans la
  mémoire rapide du processeur (8 Mo pour les 4 cœurs, donc 2 Mo chacun).

C'est la référence pour les représentations intermédiaires de la phase 1 : elles ajoutent une étape.

## JSON et tâches

Ces deux programmes sont écrits par `measure.sh`. Meilleur temps sur 20.

| Programme | Temps | Instructions (millions) | Mémoire |
|---|---:|---:|---:|
| 20 000 fiches écrites en JSON, relues, comparées | 89 ms | 500 | 40,5 Mo |
| 20 000 petites tâches (`async fn`), puis attendues | 78 ms | non compté : `valgrind` ne fait tourner qu'un cœur | 71,2 Mo |

## Les instructions sont-elles stables ?

Trois mesures de suite, avec `valgrind --tool=cachegrind --cache-sim=no` :

| Commande | Trois comptes (millions) | Écart |
|---|---|---:|
| `version` | 1,129 · 1,129 · 1,129 | 0 |
| `bench/fib.ry` | 211,009 · 211,009 · 211,009 | presque 0 |
| `check` de 1 401 lignes | 85,414 · 85,465 · 85,494 | 0,1 % |
| `bench/ml.ry` | 196,5 · 197,3 · 197,7 | 0,6 % |

Moins d'instructions ne veut pas toujours dire plus vite, mais une hausse de quelques pour cent est réelle.

## Ce que demande le cahier des charges

| Demandé (10.5) | État | Où |
|---|---|---|
| Fibonacci, appels de fonctions | existe | `fib`, `local`, `closures` |
| Tri | existe | `sort` |
| Calcul matriciel | existe | `ml` : produits de matrices de 100 × 100, et un petit apprentissage |
| Chaînes | existe | `text`, `textbuild` |
| Collections | existe | `append`, `pipeline`, `records`, `bst` |
| Regex | existe | `regex` |
| JSON | partiel | dans `measure.sh`, pas dans `bench/` |
| Création de tâches | partiel | dans `measure.sh`, pas dans `bench/` |
| Allocations mémoire | partiel | la plus grande quantité tenue, pas le nombre de demandes |
| Démarrage, temps de compilation | partiel | dans `measure.sh`, pas dans `bench/` |
| Réseau | à faire | Rythme passe par le programme `curl` : on mesurerait `curl` |
| Comparer 4.x, machine virtuelle 5 et natif 5 | à faire | il n'y a qu'une façon d'exécuter aujourd'hui |

Rien ne compare encore les temps tout seul à chaque changement. Les machines partagées de l'intégration
continue sont trop irrégulières pour des temps ; le nombre d'instructions, lui, s'y prêterait.
