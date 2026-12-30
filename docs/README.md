# Rythme documentation

*[English](#in-english) · [Français](#en-français)*

## In English

- [**Reference manual**](reference.md): the complete, precise description of
  the language and its tools: lexical structure, values and types,
  expressions, definitions, errors and their codes, standard library, command
  line, interactive mode, playground, formatter and language server. Every
  example shows its real output.
- [**The standard library, compared**](stdlib-audit.md): each operation that
  Ruby, Python and Elixir offer, and its Rythme function (or why there is
  none).
- [**Teaching with Rythme**](teaching.md): why Rythme fits a course, a
  12-session course outline, exercises checked and graded automatically,
  the playground and the debugger in class, and AI assistants. Also in
  [French](enseigner.md), [Spanish](teaching.es.md),
  [German](teaching.de.md), [Portuguese](teaching.pt.md) and
  [Chinese](teaching.zh.md).
- [**Exercises**](exercises/README.md): 36 graded exercises for a first
  course (six about AI), with hints and tests, built into `rythme exercise`.
- **Inside the interpreter**: `rythme learn` (a course),
  `rythme help` (topics and functions), `rythme help builtins` (every built-in
  function), `rythme explain E003` (any error code), `rythme help fmt` (the
  official layout), `rythme help editors`, `help(x)` in a program, `:doc` in
  the interactive mode.
- [**Rythme inside an application**](embed.md): Android (Kotlin, Java), iPhone
  and Mac (Swift), C.
- [**Editors**](../editors/README.md): the language server, `rythme lsp`, in
  VS Code, Neovim, Helix, Zed, Emacs...
- **For AI assistants**: [`llms-full.txt`](llms-full.txt), the whole
  language in one text (`rythme help llms`), its index
  [`llms.txt`](llms.txt), the [JSON output](rythme-output.schema.json) of
  `--format json`, and `rythme mcp` ([manual, 7.10](reference.md#710-rythme-and-ai-assistants)).
- **Towards Rythme 5** (in French): the owner's two specifications, the
  [first](RYTHME_5_SPEC.md) and the [second](RYTHME_5_SPEC_2.md); the one
  [roadmap](../ROADMAP.md) for both and what exists today; the
  [architecture](architecture/OVERVIEW.md); the
  [specification of the language](language/SPECIFICATION.md), each rule with the
  program that checks it; [contracts](language/CONTRACTS.md);
  [what is really verified](VERIFICATION.md); the
  [compatibility tests](COMPATIBILITY.md); and the
  [speed next to Rust, C and Go](BENCHMARKS.md).
- [**Examples**](../examples): small complete programs, each with its expected
  output.
- [**Contributing**](../CONTRIBUTING.md): how the interpreter is organised and
  how to change it.

## En français

- [**Manuel de référence**](reference.fr.md) : la description complète et
  précise du langage et de ses outils : structure lexicale, valeurs et types,
  expressions, définitions, erreurs et leurs codes, bibliothèque standard,
  ligne de commande, mode interactif, playground, mise en forme et serveur de
  langage. Chaque exemple montre ce qu'il affiche réellement.
- [**La bibliothèque standard, comparée**](stdlib-audit.md) (en anglais) :
  chaque opération de Ruby, Python et Elixir, et sa fonction en Rythme (ou
  pourquoi il n'y en a pas).
- [**Enseigner avec Rythme**](enseigner.md) : pourquoi Rythme convient à un
  cours, un plan de cours en 12 séances, des exercices corrigés et notés
  automatiquement, le playground et le débogueur en cours, et les
  assistants d'IA. Aussi en [anglais](teaching.md),
  [espagnol](teaching.es.md), [allemand](teaching.de.md),
  [portugais](teaching.pt.md) et [chinois](teaching.zh.md).
- [**Exercices**](exercises/README.fr.md) : 36 exercices gradués pour un
  premier cours (dont six sur l'IA), avec des indices et des tests, intégrés à `rythme exercise`.
- **Dans l'interpréteur** : `rythme learn` (un cours),
  `rythme help` (sujets et fonctions), `rythme help builtins` (toutes les
  fonctions intégrées), `rythme explain E003` (n'importe quel code d'erreur),
  `rythme help fmt` (la mise en forme officielle), `rythme help editors`,
  `help(x)` dans un programme, `:doc` dans le mode interactif. Ajoutez
  `--lang fr` (ou définissez `RYTHME_LANG=fr`) pour tout avoir en français.
- [**Rythme dans une application**](embed.fr.md) : Android (Kotlin, Java), iPhone
  et Mac (Swift), C.
- [**Éditeurs**](../editors/README.fr.md) : le serveur de langage,
  `rythme lsp`, dans VS Code, Neovim, Helix, Zed, Emacs...
- **Pour les assistants d'IA** : [`llms-full.txt`](llms-full.txt), tout le
  langage en un texte (`rythme help llms`, en anglais), son index
  [`llms.txt`](llms.txt), la [sortie JSON](rythme-output.schema.json) de
  `--format json`, et `rythme mcp` ([manuel, 7.10](reference.fr.md#710-rythme-et-les-assistants-dia)).
- **Vers Rythme 5** : les deux cahiers des charges du propriétaire, le
  [premier](RYTHME_5_SPEC.md) et le [second](RYTHME_5_SPEC_2.md) ; la
  [feuille de route](../ROADMAP.md), une seule pour les deux, et ce qui existe
  aujourd'hui ; l'[architecture](architecture/OVERVIEW.md) ; la
  [spécification du langage](language/SPECIFICATION.md), chaque règle avec le
  programme qui la vérifie ; les [contrats](language/CONTRACTS.md) ; [ce qui est vraiment
  vérifié](VERIFICATION.md) ; les [tests de compatibilité](COMPATIBILITY.md) ;
  la [vitesse face à Rust, C et Go](BENCHMARKS.md).
- [**Exemples**](../examples) : de petits programmes complets, chacun avec ce
  qu'il doit afficher.
- [**Contribuer**](../CONTRIBUTING.md) (en anglais) : l'organisation de
  l'interpréteur et la façon de le modifier.
