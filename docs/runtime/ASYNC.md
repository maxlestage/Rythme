# Les tâches

L'usage est décrit par le manuel, [4.11](../reference.fr.md#411-tâches--async-fn-et-await). Cette page dit comment
elles marchent, pourquoi, et ce qui manque. La cible est la section 5.3 du
[cahier des charges](../RYTHME_5_SPEC.md#53-programmation-asynchrone).

Une **tâche** est une fonction qui tourne en même temps que le programme. Un **fil** (*thread*) est ce
que le système exécute sur un cœur du processeur.

## Ce qui existe

`async fn`, `await` et `await_all` existent depuis Rythme 1.1. La 5.1 ajoute de quoi les arrêter et les limiter, la 5.2 les canaux et
les promesses.

| Demandé (5.3) | État | Aujourd'hui |
|---|---|---|
| Async/Await, tâches, exécution concurrente | existe | `async fn`, `await`, `await_all` |
| Délais (*timeouts*) | existe, 5.1 | `await_for(tache secondes)` |
| Annulation | existe, 5.1 | `cancel(tache)` ; `await_for` et `await_first` annulent aussi |
| Première réponse | existe, 5.1 | `await_first(taches)` |
| Gestion structurée | partiel | une tâche attend celles qu'elle a lancées, et les arrête avec elle ; rien ne lie une tâche à la **fonction** qui l'a lancée |
| Erreurs asynchrones | partiel | une erreur arrête le programme au `await` ; `?` dans une tâche donne un `Err` à traiter ; l'erreur d'une tâche que personne n'attend est perdue |
| Canaux (*channels*) | existe, 5.2 | `channel`, `send`, `receive`, `close`, `for x in canal` |
| Contrats | existe, 5.2 | `requires` à l'appel, `ensures` à la fin de la tâche |
| Synchronisation, mutex | sans objet | rien n'est partagé |
| Plusieurs architectures | partiel | sans fils (WebAssembly), les tâches s'exécutent sur place, et aucun délai ne peut les arrêter |

## Comment elles tournent

- L'appel d'une `async fn` démarre la tâche aussitôt et donne une `Task`.
- **Rien n'est partagé.** Chaque fil a son interpréteur ; arguments et résultat sont copiés. Il ne peut
  donc pas y avoir deux tâches qui abîment la même donnée.
- Les fils démarrent quand il y a du travail (`crates/rythme-vm/src/tasks/pool.rs`). Ceux qui **calculent** sont au plus
  un par cœur, entre 2 et 8. Un fil dont la tâche **attend** (`sleep`, une requête, un programme, une autre tâche) ne
  compte plus : un autre peut démarrer, jusqu'à 64 en tout. Au-delà du nombre de cœurs, un fil sans travail s'arrête
  après 10 secondes.
- Dans le mode interactif ou dans le navigateur, une tâche s'exécute tout de suite, sur place : même résultat,
  sans gain de temps.
- `rythme check` prévient d'une tâche perdue (W008) et d'une `Task` utilisée sans `await` (E005).

**Mesuré**, sur 4 cœurs : 32 tâches qui font chacune `sleep(0.3)` prenaient 2,4 secondes en 5.0, et 0,3 en 5.1. Cent
requêtes vers un serveur qui répond en 0,3 seconde en prennent 0,7. 20 000 toutes petites tâches prennent le même temps
qu'avant.

## Arrêter une tâche

Arrêter un fil de force laisserait la mémoire dans un état inconnu. **La tâche regarde donc elle-même** si on lui
demande de s'arrêter (`crates/rythme-vm/src/tasks/work.rs`) :

- **quand elle calcule**, par le compteur d'appels et de tours de boucle que la machine virtuelle avait déjà
  (`steps_left`) : arrivé à zéro, elle regarde, puis repart pour un nouveau compte. Le compte s'adapte au temps que
  prennent les appels, de 1 à 16 384. Rien de plus à chaque appel : la vitesse ne change pas ;
- **quand elle attend**, elle est réveillée aussitôt. Le programme que `run` a lancé est arrêté, avec ceux qu'il a
  lancés ; `curl` aussi, pour une requête.

Ce qui n'est pas interrompu : une fonction du langage qui calcule longtemps (trier dix millions de valeurs), `input`,
et la lecture d'un très gros fichier. La tâche s'arrête juste après. Celui qui attendait, lui, n'est jamais retardé :
`await_for` rend sa réponse à l'heure.

L'arrêt descend : une tâche annulée arrête celles qu'elle a lancées. Une tâche qui réussit attend les siennes ; une
tâche qui échoue les arrête.

## Une tâche dans une tâche

Jusqu'à la 5.0, elle s'exécutait toujours sur place, au moment de l'appel. Un délai n'aurait alors aucun sens. La lancer sur
un autre fil changerait l'ordre de ce qu'affichent les programmes existants, et une version 5.x l'interdit. La règle :
**sur place, sauf si le code de la tâche qui la lance se sert de `await_for`, `await_first`, `cancel` ou des canaux**. Aucun
programme plus ancien ne s'en sert, donc aucun ne change.

Une tâche qui en attend une autre, que personne n'a commencée, la fait elle-même. Deux tâches ne peuvent donc pas
s'attendre pour toujours, même quand les 64 fils sont pris.

## Les canaux

Un canal (`crates/rythme-vm/src/tasks/channel.rs`) est une file de copies, derrière un verrou. Celui qui attend dort ; un
`send` ou un `close` le réveille. Un `Channel` est le même dans chaque tâche : son numéro est unique dans tout le programme.

**Une attente sans fin est une erreur, pas un programme muet.** C'est le défaut habituel des canaux : un `close` oublié, et
tout s'arrête sans rien dire. Rythme compte les fils d'un programme qui peuvent encore agir
(`crates/rythme-vm/src/tasks/group.rs`). Quand **tous** attendent, sans limite de temps, une chose qui n'est pas là, rien ne peut plus
changer : l'un de ceux qui attendent un canal reçoit E023, avec l'erreur de la tâche qui a échoué s'il y en a une.

- Une tâche qui dort, calcule, lit le réseau ou attend avec un délai peut encore envoyer : elle compte comme active. Le
  message ne vient donc jamais trop tôt.
- Il ne vient pas du tout quand une tâche active ne servira à rien : un programme qui attend un canal pendant qu'une autre
  tâche tourne sans fin attend toujours.
- Au-delà de 64 tâches qui attendent, plus aucun fil n'est libre pour celles qui n'ont pas commencé : c'est aussi une
  attente sans fin.

**Sans limite par défaut** : `send` n'attend jamais, donc un programme simple ne peut pas se bloquer en écrivant.
`channel(n)` est là pour une tâche qui produit plus vite que l'autre ne lit.

## La mémoire

Une tâche finie dont plus aucune valeur ne parle est oubliée, avec son résultat ; un canal aussi. Jusqu'à la 5.1, un serveur
qui lançait une tâche par requête gardait tous les résultats.

## Pourquoi des fonctions, et pas des mots

**`await` reste pour les tâches seulement.** L'accepter devant n'importe quelle fonction, comme dans l'exemple du cahier
des charges, donnerait deux écritures pour la même chose, et ferait croire à une attente qui n'existe pas. Une
fonction de la bibliothèque reste ordinaire ; c'est `async fn` qui la fait tourner à côté :

```text
async fn get_user(id: Int)
  response = http_get("https://api.example.com/users/{id}")?
  parse_json(response)
end

user = await_for(get_user(1) 2)
```

## Ce qui manque

1. **Lier une tâche à sa fonction** : attendue ou annulée quand la fonction finit, jamais oubliée. Ce serait un changement de
   comportement ; en 5.x, on peut seulement prévenir, en étendant W008 aux fonctions.
2. **Attendre plusieurs canaux à la fois** (*select*) : aujourd'hui, plusieurs tâches envoient dans le même canal.
   **Mutex : ne pas en faire.** Sans valeur partagée, il n'y a rien à protéger.
3. **Une boucle d'attente pour le réseau**, sans un fil par requête : seulement si une mesure montre que 64 ne suffisent pas.

Sur iOS, Android et WebAssembly, l'interface reste la même ; seul change ce qui fait tourner les tâches.
