# Les tâches : aujourd'hui, et vers Rythme 5

État mesuré sur Rythme 4.0.2. La cible est la section 5.3 du
[cahier des charges](../RYTHME_5_SPEC.md#53-programmation-asynchrone). L'usage est décrit par le manuel,
[4.11](../reference.fr.md#411-tâches--async-fn-et-await).

Une **tâche** est une fonction qui tourne en même temps que le programme. Un **fil** (*thread*) est ce
que le système exécute sur un cœur du processeur.

## À corriger dans le cahier des charges

Il parle de « nouvelle capacité fondamentale ». `async fn`, `await` et `await_all` **existent depuis
Rythme 1.1** (`CHANGELOG.md`, `crates/rythme-vm/src/tasks.rs`). Le travail n'est pas d'ajouter les tâches, mais de les
arrêter, de les limiter et de mieux attendre.

## Ce qui existe

```rythme
fn fib(n) = if n < 2 then n else fib(n - 1) + fib(n - 2)

async fn fib_lent(n) = fib(n)

print(await_all(map([20 21 22] fib_lent)))
```

```text
[6765 10946 17711]
```

- L'appel d'une `async fn` démarre la tâche aussitôt et donne une `Task`.
- **Rien n'est partagé.** Chaque fil a son interpréteur ; arguments et résultat sont copiés. Il ne peut
  donc pas y avoir deux tâches qui abîment la même donnée.
- Entre 2 et 8 fils, selon le nombre de cœurs (`crates/rythme-vm/src/tasks.rs`, `available_parallelism().clamp(2, 8)`).
- Une tâche lancée depuis une tâche, dans le mode interactif ou dans le navigateur s'exécute tout de
  suite, sur place : même résultat, sans gain de temps.
- `rythme check` prévient d'une tâche perdue (W008) et d'une `Task` utilisée sans `await` (E005).

| Demandé (5.3) | État | Aujourd'hui |
|---|---|---|
| Async/Await, tâches, exécution concurrente | existe | `async fn`, `await`, `await_all` |
| Erreurs asynchrones | partiel | une erreur arrête le programme au `await` ; `?` dans une tâche donne un `Err` à traiter ; l'erreur d'une tâche que personne n'attend est perdue |
| Gestion structurée | partiel | la fin du programme arrête les tâches en cours ; rien ne lie une tâche à la fonction qui l'a lancée |
| Annulation | à faire | aucun moyen d'arrêter une tâche |
| Délais (*timeouts*) | à faire | seules les requêtes HTTP ont le leur : 30 secondes |
| Canaux (*channels*) | à faire | |
| Synchronisation, mutex | sans objet | rien n'est partagé |
| Plusieurs architectures | partiel | sans fils (WebAssembly), les tâches s'exécutent sur place |

**Une limite mesurée.** Une tâche qui attend occupe son fil. Sur une machine à 4 cœurs, 32 tâches qui
font chacune `sleep(0.3)` prennent 2,4 secondes (4 à la fois), et non 0,3. C'est bien pour calculer,
faible pour attendre cent réponses du réseau.

## Les conflits de syntaxe, et la forme proposée

L'exemple du cahier des charges est refusé par 4.0.2 pour trois raisons :

| Cahier des charges | Le problème | Forme de Rythme |
|---|---|---|
| `async fn f(id: Int) =` puis plusieurs lignes | après `=`, une seule expression (E001 à la deuxième ligne) | sans `=`, et `end` à la fin. **Marche déjà** |
| `await http_get(...)` | `http_get` n'est pas une tâche : elle attend elle-même et donne un `Result` (E006) | `http_get(...)?` dans une `async fn`. **Marche déjà** |
| `http_get("/users/{id}")` | une adresse commence par `http://` ou `https://` | l'adresse entière |

Le même programme, valable aujourd'hui :

```text
async fn get_user(id: Int)
  response = http_get("https://api.example.com/users/{id}")?
  parse_json(response)
end

user = await get_user(1)
```

**Recommandation : garder `await` pour les tâches seulement.** Accepter `await` devant n'importe quelle
fonction donnerait deux écritures pour la même chose, et ferait croire à une attente qui n'existe pas.
Une fonction de la bibliothèque reste ordinaire ; c'est `async fn` qui la fait tourner à côté.

## Ce qu'il faudrait ajouter

Des fonctions, pas de mots nouveaux. Les noms sont des propositions :

| Fonction | Ce qu'elle donne |
|---|---|
| `await_for(tache secondes)` | `Ok(valeur)`, ou `Err(message)` quand le délai passe ; la tâche est alors annulée |
| `cancel(tache)` | demande l'arrêt ; la tâche s'arrête au prochain appel de fonction ou tour de boucle |
| `await_first(taches)` | le premier résultat ; les autres tâches sont annulées |

**L'annulation doit être coopérative** : la tâche regarde elle-même, à intervalles réguliers, si on lui
demande de s'arrêter. Arrêter un fil de force laisserait la mémoire dans un état inconnu. La machine
virtuelle a déjà un compteur d'appels qui sert à arrêter un programme (`set_step_limit`,
`crates/rythme-vm/src/interp.rs`) : c'est le point d'appui. Une fonction qui attend le système (`sleep`, `http_get`) doit
avoir son propre arrêt, sinon l'annulation arrive en retard.

**Structurer.** En 5.0, une tâche devrait finir avec la fonction qui l'a lancée : elle est attendue ou
annulée, jamais oubliée. En 4.x ce serait un changement de comportement ; on peut seulement prévenir,
en étendant W008 aux fonctions (il ne voit aujourd'hui que le premier niveau).

**Canaux.** Utiles pour un flux continu entre deux tâches. À faire après l'annulation, car un canal sans
annulation bloque facilement un programme pour toujours. **Mutex : ne pas en faire.** Sans valeur
partagée, il n'y a rien à protéger ; le proposer enseignerait un problème que Rythme n'a pas.

## Ordre de travail

1. **Fait en 4.1** : une tâche ne sort plus du bac à sable. Voir [SECURITY.md](../SECURITY.md).
2. **Le plus petit pas** : `await_for`. Une fonction, aucune syntaxe, utile dès la première requête.
3. `cancel` et `await_first`.
4. Plus de fils quand tous attendent, ou une boucle d'attente pour le réseau. Aucun changement visible
   pour le programme. À mesurer avant et après avec les 32 tâches ci-dessus.
5. En 5.0 : tâches liées à leur fonction, puis canaux.

Sur iOS, Android et WebAssembly, l'interface reste la même ; seul change ce qui fait tourner les tâches
(les fils du système, ou « sur place »). Un programme doit donc rester juste quand les tâches
s'exécutent l'une après l'autre : c'est déjà la règle de 4.x, et elle doit être écrite dans la
spécification.

## Ce qu'a apporté la 4.1

`run` et `ask` lancent un autre programme, avec un délai (`seconds`) qui l'arrête. Appelés dans une
`async fn`, ils en lancent plusieurs à la fois, dans la limite de 8. Rien ne change pour les tâches
elles-mêmes.
