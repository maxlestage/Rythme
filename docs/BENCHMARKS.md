# Mesurer la vitesse : le protocole et les premiers nombres

La cible est la partie 9 du [second cahier des charges](RYTHME_5_SPEC_2.md#9-benchmark-lab--rythme-contre-blood).
Rythme 4.0.2 n'a qu'une façon d'exécuter un programme, la machine virtuelle (VM) : **ces nombres disent d'où l'on part**,
pas où l'on est arrivé.

Deux outils, deux questions :

| Outil | Question |
|---|---|
| `bench/run.sh` ([mesures](../bench/reference-4.0.2.md)) | cette version de Rythme est-elle plus lente que l'ancienne ? |
| `bench/lab/lab.py`, ici | où en est Rythme face à Rust, C et Go, sur le **même algorithme** ? |

## Le lancer

```sh
python3 bench/lab/lab.py --rythme chemin/rythme --json mesures.json
```

Python 3 suffit ; Rust, C et Go sont mesurés s'ils sont installés, sinon le rapport dit qu'ils manquent. Essayé sous
Linux seulement. Compter quatre minutes. C'est un outil d'atelier : ni `rythme`, ni sa CI n'en ont besoin.

## Les programmes

| Nom | Ce qu'il fait | Ce qu'il mesure |
|---|---|---|
| `vide` | affiche `0` | le démarrage, compris dans tous les autres temps |
| `appels` | Fibonacci de 37, sans rien garder | les appels de fonctions |
| `entiers` | la plus longue suite de Collatz sous 300 000 | les calculs sur des entiers, dans une boucle |
| `crible` | les nombres premiers jusqu'à 5 millions | une liste changée case par case |
| `matrices` | un produit de deux matrices de 300 × 300, trois boucles | les nombres à virgule |
| `mots` | un million de textes fabriqués puis comptés | les textes et les dictionnaires |

Les sources sont côte à côte dans [`bench/lab/`](../bench/lab), une par langage, écrites de la même façon. Une
différence voulue : `mots` prend la table habituelle de chaque langage. Celle de Rythme garde ses clés triées ; C n'en
a pas, la sienne est écrite à la main.

## Le protocole

| Règle (9.4) | Ce que fait l'outil |
|---|---|
| même machine, même système | une seule machine ; elle est écrite dans le résultat |
| même nombre de fils | aucun programme n'en crée ; Go peut nettoyer sa mémoire en parallèle |
| mêmes données, même algorithme | la taille est donnée au lancement, pour qu'aucun compilateur ne calcule la réponse d'avance |
| même vérification du résultat | les réponses doivent être égales, à **chaque** lancement ; sinon l'outil s'arrête et ne montre aucun temps |
| versions exactes | écrites, avec la commande de construction |
| chauffe identique | un lancement non mesuré de chaque |
| au moins 20 mesures | 20 par défaut |
| médiane, dispersion | la médiane, et l'intervalle où tombent 8 mesures sur 10 ; toutes les mesures sont dans le fichier JSON |
| ordre | à chaque tour, tout est mélangé, avec une graine écrite |

Trois règles de plus :

1. **Deux intervalles qui se touchent ne départagent rien** : le tableau met `≈`, pas un gagnant.
2. **Rust est mesuré deux fois.** `rust` arrête un entier qui déborde, comme une vérification le ferait ; `rust-sans` est
   le réglage habituel. C et Go ne regardent pas les débordements, et C ne regarde pas les indices. Rythme fait les deux, et ses
   entiers n'ont pas de limite : c'est à `rust` qu'il faut le comparer.
3. **Une défaite se publie** comme une victoire.

## Les nombres du 30 décembre 2026 : la 5.11

Même machine, mêmes outils, mêmes programmes ; charge de 1,1 à 1,5. Toutes les réponses étaient égales. Chaque temps est dans
[`resultats/2026-12-30-5.11.json`](../bench/lab/resultats/2026-12-30-5.11.json).

| Programme | rythme-vm | rythme-natif | rust | rust-sans | c | go |
|---|---:|---:|---:|---:|---:|---:|
| `vide` | 3,2 (2,9 à 3,7) ×2,00 | 2,9 (2,6 à 3,4) ×1,80 | 1,6 (1,4 à 1,8) | 1,6 (1,5 à 1,6) ≈ | 1,3 (1,2 à 1,4) ×0,82 | 1,6 (1,4 à 1,8) ≈ |
| `appels` | 1086 (1078 à 1137) ×9,54 | 149 (148 à 157) ×1,31 | 114 (112 à 116) | 64,0 (63,2 à 65,6) ×0,56 | 34,9 (34,6 à 40,8) ×0,31 | 102 (101 à 112) ×0,90 |
| `entiers` | 456 (453 à 465) ×6,58 | 69,8 (69,2 à 72,7) ≈ | 69,3 (68,7 à 70,5) | 41,1 (40,8 à 42,9) ×0,59 | 56,4 (55,7 à 60,1) ×0,81 | 63,8 (63,6 à 70,9) ≈ |
| `crible` | 573 (550 à 646) ×20 | 44,5 (43,4 à 46,0) ×1,56 | 28,5 (28,0 à 31,3) | 25,1 (24,5 à 26,0) ×0,88 | 28,0 (27,3 à 30,5) ≈ | 27,6 (27,0 à 28,7) ≈ |
| `matrices` | 702 (697 à 751) ×12 | 70,3 (69,6 à 74,2) ≈ | 57,9 (57,0 à 69,9) | 57,7 (57,0 à 63,7) ≈ | 15,0 (14,7 à 18,2) ×0,26 | 28,3 (27,3 à 34,8) ×0,49 |
| `mots` | 221 (216 à 226) ×3,67 | 102 (101 à 106) ×1,70 | 60,2 (59,6 à 66,5) | 60,2 (59,3 à 74,8) ≈ | 54,9 (51,8 à 62,3) ≈ | 64,6 (63,6 à 72,0) ≈ |

Ce que cela dit :

- **`mots` prend la moitié du temps de la 5.10** en code machine (102 ms au lieu de 198), et un sixième de moins dans la VM : les
  dictionnaires sont un autre arbre, plus large et moins haut, et `update` calcule sur place. Plus aucun des cinq programmes n'est à
  plus de 1,7 fois le temps de Rust.
- **`matrices` est touché par l'intervalle de Rust**, qui a eu quelques tours lents : sa médiane reste 1,2 fois celle de Rust.
- **Le reste n'a pas changé**, et n'avait pas de raison de changer.

## Les nombres du 30 décembre 2026 : la 5.10

Même machine, mêmes outils, mêmes programmes ; charge de 1,0 à 1,1. Toutes les réponses étaient égales. Chaque temps est dans
[`resultats/2026-12-30-5.10.json`](../bench/lab/resultats/2026-12-30-5.10.json).

| Programme | rythme-vm | rythme-natif | rust | rust-sans | c | go |
|---|---:|---:|---:|---:|---:|---:|
| `vide` | 3,1 (2,9 à 3,4) ×1,94 | 2,6 (2,5 à 3,0) ×1,66 | 1,6 (1,4 à 1,7) | 1,5 (1,5 à 1,8) ≈ | 1,3 (1,2 à 1,5) ≈ | 1,5 (1,3 à 1,9) ≈ |
| `appels` | 1065 (1056 à 1127) ×9,45 | 149 (148 à 150) ×1,32 | 113 (112 à 113) | 63,4 (62,7 à 64,1) ×0,56 | 34,9 (34,6 à 35,4) ×0,31 | 101 (101 à 103) ×0,90 |
| `entiers` | 474 (471 à 492) ×6,88 | 69,3 (68,9 à 71,9) ≈ | 68,9 (68,5 à 70,2) | 41,0 (40,8 à 41,7) ×0,60 | 55,9 (55,7 à 56,5) ×0,81 | 63,9 (63,3 à 64,7) ×0,93 |
| `crible` | 565 (549 à 589) ×20 | 44,2 (43,3 à 45,4) ×1,58 | 27,9 (27,7 à 29,3) | 24,8 (24,3 à 25,6) ×0,89 | 27,5 (26,9 à 29,3) ≈ | 27,1 (26,6 à 28,6) ≈ |
| `matrices` | 700 (695 à 800) ×12 | 75,1 (74,3 à 77,8) ×1,31 | 57,3 (56,9 à 58,4) | 57,6 (57,1 à 58,4) ≈ | 15,0 (14,8 à 15,3) ×0,26 | 28,3 (27,0 à 29,3) ×0,49 |
| `mots` | 267 (266 à 300) ×4,46 | 198 (196 à 204) ×3,31 | 59,9 (59,2 à 60,5) | 59,3 (58,9 à 61,7) ≈ | 54,5 (52,0 à 60,0) ≈ | 64,0 (62,8 à 66,4) ×1,07 |

Ce que cela dit :

- **`entiers` prend le temps de Rust** quand Rust vérifie aussi les débordements, et Rythme continue au-delà de 64 bits au lieu de
  s'arrêter. De 98,5 à 69,3 ms.
- **`crible` prend la moitié du temps de la 5.9**, `matrices` un cinquième de moins : une boucle ne cherche plus à chaque tour où est
  sa liste.
- **`appels` n'a pas changé** : 149 ms au lieu de 151. C'est `rust` qui est plus lent ce jour-là (113 ms au lieu de 87,6, le même
  programme) ; le ×1,32 vient de là, pas de Rythme.
- **`mots` gagne 23 %** : chaque clé d'un dictionnaire garde une marque de ses premières lettres. Il reste le plus loin de Rust.

## Les nombres du 30 décembre 2026 : la 5.9

Même machine, mêmes outils, mêmes programmes ; charge de 1,1 à 1,3. Toutes les réponses étaient égales. Chaque temps est dans
[`resultats/2026-12-30-5.9.json`](../bench/lab/resultats/2026-12-30-5.9.json).

| Programme | rythme-vm | rythme-natif | rust | rust-sans | c | go |
|---|---:|---:|---:|---:|---:|---:|
| `vide` | 3,4 (3,1 à 3,9) ×2,10 | 2,9 (2,7 à 3,2) ×1,78 | 1,6 (1,5 à 2,0) | 1,6 (1,5 à 1,9) ≈ | 1,4 (1,3 à 1,5) ≈ | 1,8 (1,5 à 1,9) ≈ |
| `appels` | 1094 (1082 à 1188) ×12 | 151 (149 à 180) ×1,72 | 87,6 (86,3 à 105) | 48,9 (48,3 à 68,9) ×0,56 | 35,6 (35,1 à 43,2) ×0,41 | 103 (102 à 118) ≈ |
| `entiers` | 441 (434 à 499) ×6,85 | 98,5 (97,1 à 122) ×1,53 | 64,4 (63,4 à 74,7) | 42,2 (41,5 à 45,2) ×0,65 | 56,6 (56,0 à 59,3) ×0,88 | 64,7 (63,9 à 76,4) ≈ |
| `crible` | 616 (592 à 674) ×21 | 84,8 (83,5 à 87,7) ×2,86 | 29,6 (28,7 à 31,7) | 25,5 (24,7 à 28,4) ×0,86 | 28,2 (27,6 à 28,5) ×0,95 | 28,0 (27,3 à 34,1) ≈ |
| `matrices` | 711 (700 à 781) ×12 | 94,8 (93,5 à 116) ×1,61 | 58,8 (57,2 à 71,1) | 57,7 (57,1 à 60,8) ≈ | 15,4 (15,0 à 19,3) ×0,26 | 28,9 (27,7 à 33,2) ×0,49 |
| `mots` | 301 (296 à 348) ×4,95 | 257 (250 à 317) ×4,23 | 60,8 (59,8 à 74,5) | 61,4 (59,6 à 64,5) ≈ | 54,7 (53,2 à 59,2) ×0,90 | 66,3 (64,4 à 89,3) ≈ |

Ce que cela dit :

- **Le code machine est à moins de deux fois le temps de Rust sur les calculs** : ×1,53 à ×1,72 pour `entiers`, `matrices` et
  `appels`, au lieu de ×2,1 à ×3,2 en 5.6. Les entiers de Rythme n'ont toujours pas de limite.
- **`crible` passe de ×12 à ×2,86** : une liste de `Bool` prend maintenant un octet par élément.
- **`mots` n'a pas bougé** : les textes et les dictionnaires restent le prochain gros morceau, dans la VM aussi.

## Les nombres du 29 décembre 2026 : la 5.6 et son code machine

Même machine, mêmes outils, mêmes programmes ; charge de 1,3 à 2,3. Une colonne de plus : `rythme-natif`, le programme fait par
`rythme build --native`. Toutes les réponses étaient égales. Chaque temps est dans
[`resultats/2026-12-29-5.6.json`](../bench/lab/resultats/2026-12-29-5.6.json).

| Programme | rythme-vm | rythme-natif | rust | rust-sans | c | go |
|---|---:|---:|---:|---:|---:|---:|
| `vide` | 4,0 (3,8 à 4,9) ×2,10 | 3,5 (2,9 à 4,4) ×1,82 | 1,9 (1,7 à 2,4) | 1,9 (1,7 à 2,4) ≈ | 1,6 (1,4 à 2,1) ≈ | 2,0 (1,8 à 2,3) ≈ |
| `appels` | 1171 (1094 à 1434) ×13 | 189 (184 à 219) ×2,11 | 89,2 (87,4 à 97,0) | 50,0 (48,8 à 51,9) ×0,56 | 36,8 (35,6 à 48,9) ×0,41 | 106 (103 à 118) ×1,19 |
| `entiers` | 475 (452 à 659) ×7,30 | 150 (147 à 183) ×2,31 | 65,1 (64,1 à 72,5) | 42,5 (42,0 à 45,8) ×0,65 | 57,2 (56,5 à 64,7) ≈ | 66,7 (64,6 à 75,7) ≈ |
| `crible` | 872 (745 à 954) ×28 | 387 (341 à 451) ×12 | 31,0 (30,3 à 33,5) | 27,2 (26,0 à 31,8) ≈ | 30,0 (28,8 à 31,4) ≈ | 30,0 (29,2 à 36,3) ≈ |
| `matrices` | 748 (714 à 950) ×12 | 194 (177 à 260) ×3,15 | 61,6 (58,5 à 79,9) | 61,4 (58,5 à 69,2) ≈ | 16,1 (15,6 à 20,6) ×0,26 | 31,9 (29,4 à 42,6) ×0,52 |
| `mots` | 321 (309 à 429) ×4,87 | 271 (260 à 363) ×4,12 | 65,8 (61,0 à 97,1) | 63,0 (60,5 à 76,2) ≈ | 56,0 (53,3 à 78,2) ≈ | 68,1 (65,4 à 87,8) ≈ |

Ce que cela dit :

- **Le code machine est à 2 ou 3 fois le temps de Rust sur les calculs** (`appels`, `entiers`, `matrices`), au lieu de 7 à 13 pour
  la VM.
- **`crible` reste à ×12.** Un élément d'une liste prend 16 octets, contre 1 en Rust pour un `bool` : ici, c'est la mémoire
  qui coûte. Une liste compacte de `Bool` ou d'entiers serait le vrai gain, dans la VM aussi.
- **`mots` ne gagne presque rien** : les textes et les dictionnaires sont le même code dans les deux.
- La VM n'a pas bougé depuis la 5.4.

## Les nombres du 28 décembre 2026 : la 5.4

Même machine, mêmes outils et mêmes programmes que pour la 5.3, le soir du même jour ; charge de 1,0 à 1,2. Toutes les réponses
étaient égales. Chaque temps est dans [`resultats/2026-12-28-5.4.json`](../bench/lab/resultats/2026-12-28-5.4.json).

| Programme | rythme-vm | rust | rust-sans | c | go |
|---|---:|---:|---:|---:|---:|
| `vide` | 3,3 (3,0 à 3,8) ×2,10 | 1,6 (1,5 à 2,0) | 1,6 (1,5 à 1,7) ≈ | 1,3 (1,2 à 1,5) ≈ | 1,6 (1,5 à 1,9) ≈ |
| `appels` | 1120 (1086 à 1326) ×13 | 88,2 (86,8 à 101) | 50,3 (48,5 à 56,3) ×0,57 | 35,8 (35,1 à 47,0) ×0,41 | 105 (102 à 123) ×1,19 |
| `entiers` | 451 (435 à 611) ×6,97 | 64,7 (63,4 à 73,5) | 42,6 (41,9 à 43,4) ×0,66 | 57,3 (56,1 à 60,0) ×0,89 | 66,7 (64,4 à 79,3) ≈ |
| `crible` | 647 (603 à 735) ×22 | 29,7 (28,7 à 33,4) | 25,1 (24,7 à 27,4) ×0,84 | 28,1 (27,6 à 30,7) ≈ | 28,2 (27,4 à 31,5) ≈ |
| `matrices` | 740 (709 à 1001) ×13 | 58,8 (57,6 à 67,9) | 59,0 (57,5 à 65,0) ≈ | 15,4 (15,0 à 17,1) ×0,26 | 30,4 (28,9 à 38,7) ×0,52 |
| `mots` | 315 (306 à 421) ×5,14 | 61,3 (59,9 à 83,4) | 60,7 (59,2 à 84,4) ≈ | 58,8 (53,0 à 80,5) ≈ | 71,2 (66,1 à 86,2) ≈ |

Ce que cela dit :

- **`appels` prend 37 % de temps en moins** : de 1784 à 1120 ms, donc de ×20 à ×13. Un appel de fonction reste plus cher
  qu'en Rust, qui en fait disparaître une partie en construisant le programme.
- Les autres n'ont pas bougé : les intervalles se touchent, dans un sens ou dans l'autre.
- Face à la 5.3 publiée, sur les programmes de `bench/`, en instructions (`bench/instructions.sh`) : `fib` −36 %, `closures`
  −15 %, `match` −15 %, `count` −9 %, `bst` −5 %, `pipeline` −5 %, `sort` −4 %, `append` −1 %, `text` ≈ ; **`records` +2,5 %**.

## Les nombres du 28 décembre 2026 : la 5.3

Même machine, mêmes outils que deux jours avant ; elle était plus calme (charge de 1,2 à 2,0). Toutes les réponses étaient
égales. Mêmes programmes, sauf une ligne de `crible` : `prime = set_at(prime j false)` est devenu `prime[j] = false`, comme on
l'écrit aujourd'hui. Chaque temps est dans [`resultats/2026-12-28.json`](../bench/lab/resultats/2026-12-28.json).

| Programme | rythme-vm | rust | rust-sans | c | go |
|---|---:|---:|---:|---:|---:|
| `vide` | 3,1 (2,8 à 4,0) ×1,98 | 1,6 (1,4 à 1,7) | 1,5 (1,4 à 1,9) ≈ | 1,3 (1,1 à 1,4) ≈ | 1,6 (1,3 à 1,8) ≈ |
| `appels` | 1784 (1724 à 2019) ×20 | 87,0 (86,1 à 90,6) | 48,8 (48,3 à 51,7) ×0,56 | 35,8 (34,7 à 49,0) ×0,41 | 104 (101 à 118) ×1,19 |
| `entiers` | 460 (444 à 613) ×7,18 | 64,1 (63,2 à 67,9) | 42,1 (41,3 à 45,0) ×0,66 | 56,1 (55,4 à 60,8) ×0,88 | 64,7 (63,4 à 79,4) ≈ |
| `crible` | 600 (559 à 671) ×21 | 28,9 (28,1 à 32,9) | 25,1 (24,5 à 27,5) ×0,87 | 28,0 (27,2 à 29,1) ≈ | 28,3 (26,3 à 34,2) ≈ |
| `matrices` | 716 (699 à 851) ×12 | 58,0 (57,2 à 61,4) | 57,7 (57,0 à 61,1) ≈ | 15,2 (14,5 à 20,3) ×0,26 | 29,6 (27,4 à 41,6) ×0,51 |
| `mots` | 308 (300 à 425) ×5,04 | 61,2 (59,6 à 86,4) | 59,8 (58,9 à 62,8) ≈ | 57,4 (53,0 à 72,0) ≈ | 67,3 (63,1 à 80,7) ≈ |

Ce que cela dit :

- **La VM est 5 à 21 fois plus lente que Rust**, au lieu de 15 à 60 en 4.0.2. `mots` passe de ×19 à ×5, `crible` de ×62 à
  ×21, `entiers` de ×17 à ×7, `matrices` de ×23 à ×12.
- **`appels` n'a presque pas bougé** : un appel de fonction reste ce que la VM fait de plus cher. C'était le travail de la
  5.4, ci-dessus.
- Face à la 5.2 publiée, sur les programmes de `bench/`, **aucun ne demande plus d'instructions** (`bench/instructions.sh` : de
  0,2 % à 6,6 % de moins).

## Les nombres du 26 décembre 2026 : la 4.0.2

Intel Xeon à 2,30 GHz, 4 cœurs, 15,7 Gio, machine virtuelle partagée ; Linux 6.18.44, x86_64. **La machine n'était
pas calme** (charge de 2,5 à 2,8 pour 4 cœurs) : à lire comme un ordre de grandeur.

`rythme` 4.0.2 publié ; `rustc` 1.101.0, `-C opt-level=3`, avec puis sans `-C overflow-checks=on` ; `gcc` 13.3.0, `-O3` ;
Go 1.24.7. 20 mesures de chaque, graine 5. Toutes les réponses étaient égales. Chaque temps mesuré est dans
[`resultats/2026-12-26.json`](../bench/lab/resultats/2026-12-26.json).

Millisecondes, démarrage compris : la médiane, puis l'intervalle. `×17` : dix-sept fois le temps de `rust`.

| Programme | rythme-vm | rust | rust-sans | c | go |
|---|---:|---:|---:|---:|---:|
| `vide` | 3,6 (3,1 à 4,5) ×2,22 | 1,6 (1,5 à 2,1) | 1,7 (1,5 à 2,1) ≈ | 1,4 (1,2 à 1,8) ≈ | 1,7 (1,5 à 2,2) ≈ |
| `appels` | 2021 (1783 à 2504) ×17 | 119 (113 à 138) | 65,0 (63,3 à 83,8) ×0,55 | 36,0 (34,7 à 56,5) ×0,30 | 111 (102 à 131) ≈ |
| `entiers` | 1260 (1239 à 1401) ×17 | 75,4 (69,4 à 91,3) | 42,6 (41,1 à 46,0) ×0,57 | 57,3 (56,1 à 68,9) ×0,76 | 66,0 (63,9 à 77,2) ≈ |
| `crible` | 1822 (1557 à 2016) ×62 | 29,4 (28,1 à 33,4) | 26,0 (25,1 à 31,2) ≈ | 28,6 (27,8 à 34,3) ≈ | 30,0 (27,7 à 35,0) ≈ |
| `matrices` | 1445 (1350 à 2038) ×23 | 62,3 (58,1 à 73,2) | 61,5 (57,6 à 71,8) ≈ | 15,6 (15,0 à 28,0) ×0,25 | 30,1 (27,9 à 36,6) ×0,48 |
| `mots` | 1171 (1108 à 1456) ×19 | 63,2 (59,9 à 89,5) | 61,2 (59,5 à 94,1) ≈ | 64,0 (53,9 à 82,3) ≈ | 75,1 (67,4 à 91,5) ≈ |

Ce que cela dit :

- **La VM est environ 15 à 60 fois plus lente que Rust** sur ces programmes. C'est ce que le code natif doit réduire.
- **Le pire est `crible`** : changer une case de liste. Les moins mauvais, `appels` et `entiers`, restent à 15 ou 18 fois.
- `matrices` : C va quatre fois plus vite que Rust, et Go deux fois. La cause n'a pas été cherchée : le programme
  Rust n'a pas été travaillé pour gagner.
- Sur `crible` et `mots`, Rust, C et Go ne se départagent pas ici.
- Rythme démarre en 2 ms de plus qu'un programme Rust.

**Refait une seconde fois le même jour**, avec le même outil
([mesures](../bench/lab/resultats/2026-12-26-b.json)) : mêmes réponses, même ordre, mais des rapports qui bougent.
`rythme-vm` face à `rust` : `appels` ×15, `entiers` ×18, `crible` ×59, `matrices` ×23, `mots` ×15 (au lieu de ×19). Un écart
d'un quart entre deux lancements ne veut donc rien dire sur cette machine.

Ce que cela **ne dit pas** : la mémoire tenue, le temps de compilation, plusieurs fils, les fichiers, le réseau, les
autres processeurs. Et ce sont de petits programmes : une vraie application passe une partie de son temps dans les
fonctions du langage (`sort`, `sum`, `matmul`), déjà écrites en Rust.

## Les objectifs

Le cahier des charges (9.5) vise d'« égaler ou dépasser Rust sur certains workloads ». Rien ne le montre aujourd'hui.
Une progression qu'on peut vérifier :

| Étape | Se vérifie par | État |
|---|---|---|
| la MIR ne ralentit pas la VM | `bench/run.sh`, avant et après | à faire |
| le natif bat nettement la VM sur `appels` et `entiers` | ce laboratoire | **fait en 5.6** : 6 fois et 3 fois ; 7 et 4 en 5.9 |
| le natif à moins de deux fois le temps de `rust` sur les programmes aux types certains | le même tableau | **fait en 5.9** : ×1,5 à ×1,7 |
| égaler `rust` quelque part | le même tableau, sans `≈` ambigu | à faire |

Aucune publicité sur la vitesse avant la ligne correspondante. Et un programme aux types inconnus ira moins vite :
[NATIVE.md](architecture/NATIVE.md) dit pourquoi.

## Ce qui manque au laboratoire

- Une machine calme, toujours la même. Sans elle, ces nombres ne servent pas à juger un petit changement ; le
  **nombre d'instructions** y est plus sûr ([comment](../bench/reference-4.0.2.md#les-instructions-sont-elles-stables-)).
- Rythme en WebAssembly ; C++ et Swift ; la mémoire.
- Entrées-sorties, JSON, tâches, et de vrais programmes. `matmul`, qui existe, mérite sa propre ligne face à la boucle
  écrite à la main.

## Blood et Rattle

Le cahier des charges veut se mesurer à Blood, et sa dernière partie proposait de construire Rythme avec les deux. **Le
propriétaire a décidé que non** ([feuille de route](../ROADMAP.md#blood-et-rattle)). Voici ce que disent **leurs propres pages**, lues le 26 décembre 2026. Rien n'a été installé ni mesuré ici.

| | Blood | Rattle |
|---|---|---|
| Ce que c'est | un langage système, avec effets (`needs`) et vérification de la propriété | un langage proche de Rust, avec des contrats **prouvés** jusqu'au code machine |
| État | « early pre-alpha », sans compatibilité avant la 1.0 ; version 0.0.23 | « Research preview. Not maintained and not accepting contributions » |
| Entretenu ? | oui, son site liste cinq versions, de 0.0.19 à 0.0.23 ; pas de contributions de code extérieures | **non** ; un seul commit visible |
| Licence | MIT | Apache 2.0, sauf dossiers signalés |
| Source du compilateur | **publiée**, écrite en Blood | **publiée**, construite depuis son assistant de preuve, lui-même fait avec Rust |
| Machines | macOS 15+ (Apple), Linux x86-64 et ARM64, Windows à l'essai, WebAssembly | Linux x86-64 seulement |
| Pour construire | Clang 16+ sous Linux ; passe par LLVM, donc du C++ | Bazel ; 4 à 6 heures avec 12 cœurs et 32 Gio de mémoire |
| Limites dites par ses auteurs | le vérificateur de propriété « still accepts some unsafe programs » ; cryptographie et TLS non audités ; ses `requires` et `ensures` sont vérifiés **à l'exécution**, « They are not proofs » | « known holes » ; ne pas utiliser en production ; la lecture du texte source est crue, pas prouvée ; le programme final non plus ; la conformité du modèle au vrai processeur est « tested, not proved » |

**Les vitesses de Blood.** Son site annonce par exemple 1,42 fois simdjson et 1,38 fois libdeflate. Son dépôt de mesures est
plus prudent que le site : prises sur une machine virtuelle partagée, elles sont marquées « exploratory » ; sur
6 séries mesurées, une seule est « qualified » ; sur 5 petits programmes classiques, Blood fait 0,98 fois `clang -O3`,
résultat « provisional ». Ses pertes sont publiées. C'est la bonne méthode, et le tableau du dessus en reprend les idées.

### Leur place, décidée

Rust seul construit Rythme. Ces deux langages servent de comparaison, rien de plus.

1. **Blood, pour la vitesse.** Une ligne de plus dans ce laboratoire, avec une version fixée, quand le natif de Rythme
   saura lancer ces programmes. Avant, la réponse est connue d'avance. Blood passe par LLVM : l'égaler veut dire, pour
   beaucoup, égaler LLVM. Sa façon de publier ses mesures est aussi un modèle.
2. **Rattle, pour les idées de preuve.** Trois sont à lire : les contrats s'appuient sur la MIR (la forme simple du
   programme, entre le texte et le code machine) et non sur le texte ; chaque passe doit montrer qu'elle garde le sens ;
   une page dit tout ce qui est **cru sans preuve**. Cette page est le modèle de la ligne « Relies on » de
   [VERIFICATION.md](VERIFICATION.md#le-rapport).
3. **Jamais une dépendance** : ni pour construire Rythme, ni pour l'utiliser, ni dans sa CI. De plus, l'un change sans
   prévenir, l'autre n'est plus entretenu, et aucun ne couvre les plateformes de Rythme.

### Sources

- Blood : [dépôt et README](https://github.com/anomalyco/blood),
  [ce qui est protégé ou non](https://github.com/anomalyco/blood/blob/HEAD/.github/SECURITY.md),
  [son compilateur](https://github.com/anomalyco/blood/blob/HEAD/compiler/README.md), [site](https://blood-lang.org),
  [versions](https://blood-lang.org/changelog), [mesures](https://github.com/anomalyco/blood-benchmarks) et
  [leur méthode](https://github.com/anomalyco/blood-benchmarks/blob/HEAD/METHODOLOGY.md).
- Rattle : [dépôt et README](https://github.com/anthropics/rattle),
  [construire le compilateur](https://github.com/anthropics/rattle/blob/main/rattle/README.md),
  [ce qui est cru sans preuve](https://github.com/anthropics/rattle/blob/main/rattle/docs/THREAT_MODEL.md).

Un autre projet, sans rapport, s'appelle aussi Blood : `jkindrix/blood`. Ne pas les confondre.
