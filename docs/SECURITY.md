# La sécurité : aujourd'hui, et vers Rythme 5

État mesuré sur Rythme 4.0.2, essais compris, puis corrigé pour la 4.1. La cible est la section 9 du
[cahier des charges](RYTHME_5_SPEC.md#9-sécurité-et-fiabilité).

**En une phrase :** Rythme protège bien contre les erreurs du programmeur, et mal contre un programme
malveillant. Sans `--sandbox`, un programme Rythme a tous les droits de la personne qui le lance.
**Pour un programme inconnu : `--sandbox`, avec la 4.1 ou une version plus récente.**

## Le bac à sable, fermé en 4.1

Un **bac à sable** est un endroit où un programme ne peut rien toucher. Jusqu'à la 4.0.2, `--sandbox`
promettait plus qu'il ne tenait. **Si vous comptez sur lui, installez la 4.1.**

| Trou, jusqu'à la 4.0.2 | Depuis la 4.1 |
|---|---|
| **Le réseau restait ouvert** : `http_get`, `http_post` et `read("http://...")` joignaient un serveur, dans l'outil `run` de `rythme mcp` aussi | refusé, comme `http_request` |
| **Une tâche sortait du bac** : une `async fn` écrivait un fichier | chaque tâche reçoit le réglage du programme |
| **La variable était ignorée** : `RYTHME_SANDBOX=1 rythme run f.ry` lisait les fichiers | la variable vaut pour toutes les commandes |
| `use "../secret.txt"` montrait une ligne du fichier dans son erreur | dans le bac, `use` ne lit que des fichiers `.ry` |

`run` et `ask`, nouveaux en 4.1, y sont refusés aussi. Le test qui empêche le retour est `tests/sandbox.rs` : il
essaie chaque fonction du langage qui touche au dehors, appelée directement et depuis une `async fn`.

Ce bac à sable est tenu par Rythme lui-même, pas par le système : un défaut de Rythme pourrait encore l'ouvrir.

## Ce que Rythme garantit aujourd'hui

**Le langage (9.1).** Existe : ni `null` ni exceptions ; `Option` et `Result` ; indices vérifiés (E007) ;
entiers sans débordement ; motifs vérifiés ; valeurs immuables.

**Le code `unsafe`.** C'est du Rust dont le compilateur ne vérifie pas la mémoire. Il est dans sept
fichiers : `vm/run.rs`, `buffer.rs`, `builtins/terminal.rs`, `builtins/files.rs`, `processes.rs`, `value.rs`
(dans `src/`) et `crates/rythme-base/src/io.rs`. Les règles
de `vm/run.rs` sont écrites en tête, et `CONTRIBUTING.md` donne l'essai avec Miri (un outil qui surveille
la mémoire). Depuis la 5.1, l'intégration continue le lance à chaque changement.

**Les limites à l'exécution (9.2).**

| Limite | État |
|---|---|
| Profondeur des appels | existe : plus de 600 000, erreur E014, pas de plantage |
| Taille d'une liste, d'un texte, d'un entier | existe : 50 millions d'éléments, 100 millions d'octets, 100 000 chiffres |
| Mémoire totale | à faire : beaucoup de petites listes remplissent la mémoire, et le programme s'arrête brutalement |
| Temps de calcul | à faire pour `run` ; `rythme mcp` arrête après 10 secondes (60 au plus) |
| Mémoire sous `rythme mcp` | partiel : 512 Mo, contrôlés sous Linux seulement |
| Nombre de tâches | partiel : 8 fils au plus, file sans limite |

**Le réseau.** `http_get` n'accepte que `http://` et `https://`, redirections comprises (5 au plus, 30
secondes) ; les clés ne passent jamais par la ligne de commande. `serve` écoute sur `127.0.0.1` par
défaut et limite la taille et la durée de chaque requête.

**Les paquets (9.5).**

| Demandé | État |
|---|---|
| Vérification des sommes de contrôle | existe : SHA-256 dans `rythme.lock` ; un paquet git est tenu par son commit exact |
| Rien ne s'exécute à l'installation | existe |
| Archives contrôlées (pas de `..`, pas de liens) | existe, des deux côtés (`src/registry.rs`, `registry/src/archive.rs`) |
| Registre authentifié | existe : jeton gardé dans un fichier privé (droits `0600`, Linux et macOS), HTTPS obligatoire |
| Retrait d'une version | partiel : `yank` la cache, mais un projet qui l'a verrouillée l'installe encore ; pas de quarantaine |
| Substitution de dépendance | partiel : le registre est noté dans `rythme.lock` |
| Audit des dépendances | existe : chaque semaine et à chaque changement, face à la liste des failles connues (`.github/workflows/weekly.yml`) |
| SBOM (liste de ce que contient un programme) | existe pour `rythme` depuis la 5.9 : `rythme-sbom.json` ; à faire pour les programmes de `rythme build` |
| Construction reproductible | existe sous Linux : `packaging/build.sh` refait `rythme` et `rythme-native` octet pour octet, vérifié chaque semaine ; deux `rythme build` de suite donnent aussi le même fichier. Pas vérifié sur Mac ni sous Windows |
| Signature des paquets | existe depuis la 5.11 : Ed25519, la clé reste chez l'auteur, `rythme.lock` la garde et refuse une version signée par une autre ; `rythme audit` vérifie ceux déjà installés. La première installation fait confiance au registre |
| Signature de `rythme` lui-même, provenance, journal public | à faire |

**L'installation de Rythme.** Les installeurs vérifient une somme SHA-256, mais elle vient du même
endroit que le programme. Elle protège d'un téléchargement abîmé, pas d'un serveur piraté. Il faut une
**signature**, dont la clé n'est pas sur ce serveur. Il en va de même pour ce que `rythme build` télécharge avec `--for` et
`--native` : le même dossier, la même somme.

**La compilation (9.6).** Aujourd'hui, vérifier un programme n'exécute rien de lui : pas de macros, pas
de scripts de construction. C'est la meilleure protection. Toute macro future doit la garder : une
macro ne lit ni fichier ni réseau.

## De qui se protège-t-on ?

C'est le **modèle de menace** : qui pourrait nuire, par où, et qu'est-ce qui l'arrête.

| Qui | Par où | Aujourd'hui | Cible |
|---|---|---|---|
| Un débutant qui se trompe | son programme efface ou écrase un fichier | `delete_file` refuse les dossiers ; `write_file` écrase sans prévenir | permissions, si on les demande |
| Un programme reçu d'un inconnu | fichiers, réseau, clés dans l'environnement | `--sandbox` (4.1), si on y pense | permissions, puis protection du système |
| Un paquet piégé | il a tous les droits du programme qui l'utilise | rien ne s'exécute à l'installation ; depuis la 5.11, la version suivante doit venir du même auteur | permissions, audit |
| Un texte piégé lu par un assistant d'IA | `rythme mcp` | fichiers et réseau fermés (4.1) | la protection du système en plus |
| Un élève dans le playground | boucle sans fin, mémoire | isolé par le navigateur | la même chose, avec quotas |
| Un client du serveur `serve` | requêtes énormes, lentes, mal formées | limites et codes d'erreur | plusieurs requêtes à la fois |
| Un voisin sur la même machine | dossiers temporaires aux noms prévisibles (`rythme-mcp-NUMÉRO-1`, `rythme-build-NUMÉRO`) | faible sur une machine partagée | dossiers privés au nom aléatoire |
| Un serveur de téléchargement piraté | programme remplacé | non couvert | signature |

Hors sujet : une machine déjà contrôlée par l'attaquant, une faille du système ou du navigateur.

## Les permissions

### La syntaxe proposée

`permissions { filesystem: read("data/") ... }` ne convient pas à Rythme, pour deux raisons vérifiées :
un nom suivi de `{` est une erreur (E001), et le même champ écrit deux fois aussi (E011). Et un mot-clé
`permissions` casserait un programme 4.x qui a ce nom.

**Surtout, celui qui décide doit être celui qui lance, pas le programme.** Un programme malveillant ne
déclarera pas ses intentions. Le cahier des charges le dit aussi. D'où trois endroits, avec les mêmes
quatre mots, dans cet ordre d'autorité :

```sh
rythme run --allow read:data --allow connect:api.example.com programme.ry
```

```toml
# rythme.toml : ce dont le projet dit avoir besoin
[permissions]
read = ["data"]
write = ["output"]
connect = ["api.example.com"]
run = []
```

```text
# dans le programme : renoncer à des droits, pour la suite
permissions({read: ["data"] write: ["output"] connect: ["api.example.com"] run: []})
```

(**Propositions, rien de tout cela n'existe encore.** La dernière est un simple appel de fonction : elle
n'ajoute aucune syntaxe, et ne peut que **retirer** des droits.)

- Le droit réel est ce que les trois acceptent. Un paquet ne peut jamais donner un droit à lui-même :
  au plus, `rythme add` montre ce qu'il demande.
- Dès qu'un `--allow` est donné, tout ce qui n'est pas nommé est refusé. `--sandbox` veut dire « rien ».
- **Sans option ni déclaration, tout reste permis, comme en 4.x.** Un débutant n'en entend jamais
  parler. Refuser par défaut serait plus sûr, mais romprait la promesse : c'est une question pour la 5.0.
- Un refus est un `Err` qui dit quoi ajouter, comme aujourd'hui dans le bac à sable, pas un arrêt.
- **Une ancienne version ignorera ces limites dans un cas courant.** Rythme 4.0 refuse un `rythme.toml`
  avec une section inconnue (E025) pour `rythme run`, `check` ou `test` à la racine du projet. Mais
  `rythme run fichier.ry` et `rythme build fichier.ry` ne lisent pas `rythme.toml` quand le programme
  n'utilise aucun paquet : le programme part, sans limite. Vérifié avec 4.0.2. La nouvelle version devra
  le lire dans tous les cas.

### Quelle fonction demande quoi

| Permission | Fonctions de la 4.0 | Ajoutées par la 4.1 |
|---|---|---|
| `read` (chemin) | `read_file`, `read` (fichier), `file_exists`, `file_info`, `list_folder` | `read_bytes`, `find_files`, `copy_file` (source) |
| `write` (chemin) | `write_file`, `append_file`, `create_folder`, `delete_file`, `save_png` | `write_bytes`, `copy_file` (cible), `move_file` (les deux), `temp_folder` |
| `connect` (serveur) | `http_get`, `http_post`, `read` (adresse web) | `http_request` |
| `listen` (port) | `serve` | |
| `run` (programme) | aucune | `run`, `ask` |
| `env` (nom) | `env` | |
| écran et clavier | `play`, `app`, `read_key`, `read_key_timeout` : fermés sous `--sandbox` seulement, comme aujourd'hui | |
| aucune | les autres, dont `print`, `input`, `args`, `now`, `random`, `sleep` | `current_folder` |

`listen` et `env` manquent au cahier des charges. `env` compte beaucoup : c'est là que sont les clés
d'accès.

### Ce qui est difficile

- **`run` ouvre tout.** Un programme lancé n'est pas limité par Rythme. Tant que le système n'aide pas,
  accorder `run`, c'est accorder tous les droits, et le message doit le dire.
- **Les chemins trompeurs.** `data/../../clé` ou un lien vers ailleurs : comparer le chemin réel, et sous
  Linux laisser le système le faire, car le lien peut changer entre la vérification et l'ouverture.
- **Les redirections.** `curl` les suit seul aujourd'hui : un serveur permis peut renvoyer vers un
  autre, ou vers la machine elle-même. Il faudra les suivre une par une et vérifier chacune.
- **Les tâches et les fichiers `use`** doivent recevoir les mêmes droits que le programme.

## Ordre de travail

1. **Fait en 4.1** : fermer les trous, avec le test sur toutes les fonctions.
2. **Un seul point de passage.** Une fonction interne « a-t-on le droit ? », au lieu d'un test dans
   chaque fichier. La table `Outside` de `crates/rythme-vm/src/builtins.rs` devient la table ci-dessus : une nouvelle
   fonction sans permission déclarée ne compile pas.
3. `--allow` et la section de `rythme.toml`.
4. **Des limites** : `--seconds` et `--memory` pour `run` et `test`, avec un arrêt propre.
5. **La protection du système**, qui tient même si Rythme a un défaut : Landlock et seccomp sous Linux
   d'abord, puis des équivalents sous macOS et Windows. À appeler sans nouvelle dépendance, ou avec une
   seule, justifiée.
6. **Les paquets** : ~~leur signature~~ (fait en 5.11) ; celle des versions de Rythme, dont la clé doit rester chez
   le propriétaire ; quarantaine.
7. **Fait en 5.9** : l'audit des dépendances, chaque semaine.
8. **Audit externe**, en phase 7, comme prévu. Il ne remplace aucune étape.

## Signaler une faille

Il n'y a pas encore d'adresse privée pour cela. À créer avant la 5.0 (décision du propriétaire).
