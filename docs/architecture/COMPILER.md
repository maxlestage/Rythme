# Le compilateur : du texte aux instructions

Première partie : ce qui **existe** dans Rythme 4.0.2, lu dans le code. Seconde partie : la HIR et la
MIR, **à faire**, avec des types Rust et un exemple qui ont vraiment tourné dans une maquette, hors du
dépôt.

## Aujourd'hui, étape par étape

| Étape | Fichier | Reçoit | Donne |
|---|---|---|---|
| 1. les mots | `src/lexer.rs`, `lex` | le texte, le numéro du fichier | `Lexed` : les mots, leur place, les commentaires `##` |
| 2. les phrases | `src/parser.rs`, `parse` | `Lexed` | `Vec<Item>`, l'**AST** (`src/ast.rs`) |
| 3. les autres fichiers | `src/driver.rs`, `src/modules.rs` | les `use` | les modules chargés ; `geometry.area` devient un seul nom |
| 4. la vérification | `src/check.rs`, `src/types.rs` | l'AST, les noms déjà connus | des erreurs et des avertissements |
| 5. les noms numérotés | `src/compile.rs` | l'AST, une fonction à la fois | l'arbre `Node` : la forme intermédiaire d'aujourd'hui |
| 6. les instructions | `src/vm/gen.rs` | `Node` | `Chunk` : la liste d'instructions de la fonction |
| 7. l'exécution | `src/vm/run.rs`, `src/interp.rs` | `Chunk` | le résultat |

Les étapes 1 à 4 se font pour tout le programme avant d'exécuter la première ligne : une faute de nom au
bas du fichier empêche le haut d'afficher quoi que ce soit. Les étapes 5 et 6 se font ensuite : toutes
les fonctions d'un fichier d'abord, puis chaque ligne hors d'une fonction juste avant qu'elle ne tourne
(`Interp::exec_items`).

### Les mots et les phrases

Le parser est écrit à la main, par **descente récursive** : une fonction Rust par forme du langage, qui
appelle les autres. Il peut relire un fichier jusqu'à quatre fois pour décider où finissent les `if`
sans `end` (`IfEnds`), et garde alors l'erreur qui va le plus loin. Une expression ne peut pas dépasser
1 000 niveaux.

L'AST garde le programme presque tel qu'il est écrit. Deux détails comptent pour la suite :

- `total += x` y est déjà `total = total + x` (un `Let` et un `Binary`). Et rien n'y dit si `total = ...`
  crée un nom ou change un nom existant : `compile.rs` le décide plus tard.
- ses éléments n'ont **pas de numéro**. Les outils les retrouvent par leur place dans le texte (`Span`).

### Les types

`check.rs` déduit les types (`types::Ty`) et ne dit une erreur que s'il est **certain**. Les types
trouvés servent aux messages, à `hover` et aux signatures (`check::analyze_all`), puis **sont oubliés** :
ni `compile.rs` ni la VM ne les reçoivent. La VM regarde donc le type de chaque valeur à chaque
opération. C'est la première chose qu'une HIR peut améliorer.

### Entre l'AST et la VM : l'arbre `Node`

Une forme intermédiaire **existe** donc, contrairement à ce que laisse penser le cahier des charges.
`compile::Node` ressemble à l'AST, mais :

- un nom local est un numéro (`Local(1)`), un nom pris à la fonction qui entoure aussi (`Captured(0)`) ;
- `total = ...` est devenu `Set` (nouveau), `Assign` (il existe) ou `SetGlobal` (nom du programme) ;
- `and` et `or` sont à part, car ils ne calculent pas toujours leur droite.

C'est une HIR **partielle** : elle n'a ni types, ni vue d'ensemble (une fonction à la fois), et elle est
jetée dès que les instructions sont faites.

### Les noms

| Nom | Comment il est trouvé |
|---|---|
| local | un numéro de case, choisi par `Compiler::resolve` ; le bloc le plus proche d'abord |
| pris à une fonction qui entoure | copié dans la fonction quand elle est créée (`captures`) |
| d'une fonction locale voisine | `Sibling` : les fonctions écrites l'une après l'autre se voient |
| du programme | cherché dans la table `Globals` à l'exécution, avec une mémoire à l'endroit de l'appel (`GlobalSite`) |
| d'un autre fichier | gardé sous un nom préparé, comme `#3.area` ; un nom privé, comme `#p2._x` (`Sym::stored`) |

Un nom est un entier (`Sym`, `src/symbol.rs`) : comparer deux noms ne lit pas leur texte.

**La même question est résolue trois fois** : par `check.rs`, par `compile.rs` et par `lsp/index.rs`,
chacun avec ses règles écrites à part. Chaque nouveauté du langage (la 4.1 en a plusieurs) doit donc être
écrite trois fois, à l'identique. C'est le meilleur argument pour une HIR.

### Les places et les messages

- **`Span`** (`src/source.rs`) : le numéro du fichier, l'octet de début, l'octet de fin. Il suit chaque
  mot, chaque élément de l'AST, chaque `Node`, et chaque instruction (`Chunk::spans`, deux places par
  instruction). Le texte des fichiers est dans une table du fil d'exécution (*thread*) en cours.
- **`Diagnostic`** (`src/diagnostic.rs`) : une erreur, avant ou pendant l'exécution, toujours du même
  type : code, message, place, places secondaires, aides, corrections, appels en cours. Une étape qui
  peut échouer rend `Fallible<T>`, soit `Result<T, Box<Diagnostic>>`.
- Le message est **traduit et mis en forme à sa création**, par `t!`. Il n'existe pas sous une forme
  neutre que l'on traduirait à la fin.
- L'affichage est à un seul endroit : `Driver::report`, puis `diagnostic::show`. `--format json` et
  l'éditeur lisent la même structure.

Rien n'est à changer là. Une règle seulement pour la suite : **HIR et MIR gardent les `Span`**, sinon le
programme natif ne pourrait plus montrer où est l'erreur.

## Demain : deux formes, une seule réponse à chaque question

```text
 AST ──► HIR ──► MIR ──► instructions de la VM (celles d'aujourd'hui)
      noms      ordre   └► code machine (à faire, NATIVE.md)
      types     exact
```

- **HIR** (*high-level*, « haute ») : encore un arbre, encore les mots de Rythme. Chaque nom est un
  numéro, chaque expression a un type, et `=` dit s'il crée ou s'il change.
- **MIR** (*mid-level*, « moyenne ») : plus d'arbre. Des **blocs** d'instructions simples, et des sauts
  entre les blocs. Une boucle est un bloc qui revient à un autre.
- **SSA** : la règle de la MIR. Chaque valeur est calculée à **un seul** endroit et ne change plus.
  `total += x` ne change pas `total` : il calcule une nouvelle valeur, `v9`, à partir de l'ancienne, `v5`.
  Savoir d'où vient une valeur devient immédiat, et c'est ce que demande un optimiseur.

### La HIR proposée

```rust
/// Un numéro par fonction, nom local, nom du programme : jamais de recherche par texte.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct FnId(pub u32);
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct LocalId(pub u32);
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct GlobalId(pub u32);

/// Un fichier après la résolution des noms et la vérification.
#[derive(Default)]
pub struct Module {
    /// Toutes les fonctions du fichier, celles écrites dans d'autres comprises.
    pub fns: Vec<Function>,
    /// Les noms du programme qu'il lit ou change, et ceux des fichiers qu'il utilise.
    pub globals: Vec<Global>,
    /// Ses lignes hors de toute fonction, dans l'ordre.
    pub top: Vec<Expr>,
    /// Ses types (`type Forme = ...`), tels qu'ils sont écrits.
    pub types: Vec<TypeDef>,
    /// Ses tests : le nom, le corps.
    pub tests: Vec<(Rc<str>, Expr)>,
}

pub struct Global {
    /// Le nom tel que l'interpréteur le range (`#3.area`, voir `Sym::stored`).
    pub stored: Sym,
    /// A sûrement une valeur quand le code s'exécute : pas de test E003 à l'usage.
    pub known: bool,
}

pub struct Function {
    pub name: Option<Sym>,
    pub arity: u32,
    /// Les paramètres d'abord, puis les autres noms, chacun une fois.
    pub locals: Vec<Local>,
    /// Ce qu'elle prend à la fonction qui l'entoure, et son nom ici.
    pub captures: Vec<(Taken, LocalId)>,
    /// Les fonctions locales écrites à la suite d'elle ou avant, elle comprise : elles se
    /// voient toutes et prennent les mêmes valeurs. Elle seule, si elle s'appelle elle-même.
    pub group: Vec<FnId>,
    pub clauses: Vec<Clause>,
    pub span: Span,
    /// La définition écrite : son texte, sa documentation, `async`.
    pub def: Rc<FnDef>,
}

pub enum Taken {
    Local(LocalId),
    /// Une fonction du groupe de celle qui entoure.
    Sibling(FnId),
}

pub struct Local {
    pub name: Option<Sym>,
    /// Ce qui est certain ; `Ty::Any` sinon. Jamais une supposition.
    pub ty: Ty,
    pub span: Span,
}

pub struct Clause {
    pub params: Vec<Pat>,
    pub guard: Option<Expr>,
    pub body: Expr,
}

pub struct Expr {
    pub kind: Kind,
    pub ty: Ty,
    pub span: Span,
}

pub enum Kind {
    Const(Const),
    Local(LocalId),
    /// Une fonction du même groupe (`Function::group`).
    Sibling(FnId),
    Global(GlobalId),
    /// Une fonction écrite ici, avec les valeurs qu'elle capture.
    Closure(FnId),
    Unary(UnOp, Box<Expr>),
    /// Tous les opérateurs, `and` et `or` compris ; le `Span` est celui de l'opérateur.
    Binary(BinOp, Box<Expr>, Box<Expr>, Span),
    /// `a..b`.
    Range(Box<Expr>, Box<Expr>),
    Call(Box<Expr>, Vec<Expr>),
    /// `x.f(a)` : le champ `f` de `x`, ou la fonction `f` ; décidé à l'exécution
    /// sauf quand le type de `x` est connu (l'appel est alors un `Call`).
    Method(Box<Expr>, Name, Vec<Expr>),
    /// `x.f` : le champ, ou `f(x)`.
    Field(Box<Expr>, Name),
    Index(Box<Expr>, Box<Expr>),
    List(Vec<Item>),
    Record(Vec<(Option<Sym>, Expr)>),
    Text(Vec<Expr>),
    If(Box<Expr>, Box<Expr>, Box<Expr>),
    Match(Box<Expr>, Vec<Arm>),
    Block(Vec<Expr>),
    /// `nom = valeur` : l'AST ne dit pas si le nom est nouveau, la HIR le sait.
    New(LocalId, Box<Expr>),
    Set(LocalId, Box<Expr>),
    SetGlobal(GlobalId, Box<Expr>),
    /// `[a b] = valeur` ; le `Span` est celui du motif (E006).
    Take(Pat, Box<Expr>, Span),
    /// `head` : le `for` et ses noms, pour les messages.
    For { pats: Vec<Pat>, items: Box<Expr>, body: Box<Expr>, head: Span },
    While(Box<Expr>, Box<Expr>),
    Try(Box<Expr>),
    Return(Box<Expr>),
}

/// Le `f` de `x.f` : son nom, sa place, et la fonction que ce nom désigne ici
/// (`Local`, `Sibling` ou `Global`), pour le cas où `x` n'a pas ce champ.
pub struct Name {
    pub field: Sym,
    pub span: Span,
    pub func: Box<Expr>,
}

/// Une valeur écrite dans le code. Pas une `value::Value` : la HIR ne dépend pas de la VM.
#[derive(Clone, Debug)]
pub enum Const {
    Unit,
    Bool(bool),
    Int(i64),
    Float(f64),
    Big(Rc<BigInt>),
    Text(Rc<str>),
    Symbol(Sym),
}

pub enum Item {
    One(Expr),
    Spread(Expr),
}

pub struct Arm {
    pub pat: Pat,
    pub guard: Option<Expr>,
    pub body: Expr,
}

/// Les motifs d'aujourd'hui (`ast::PatKind`), leurs noms numérotés.
pub enum Pat {
    Any,
    Bind(LocalId),
    Const(Const),
    /// `1..9`.
    Range(Num, Num),
    /// `"M. " + nom`.
    Prefix(Rc<str>, Box<Pat>),
    Ctor(Sym, Vec<Pat>),
    List(Vec<Pat>, Option<Option<LocalId>>),
    Record(Vec<(Sym, Pat)>),
    Or(Vec<Pat>),
}
```

Quatre choix à noter :

1. **Un type est certain ou vaut `Any`.** Un programme sans types écrits reste accepté et reste exact.
2. **`x.f(a)` reste `Method`** quand le type de `x` est inconnu : on ne sait qu'à l'exécution si `f` est
   un champ ou une fonction.
3. **`async`, la documentation et le texte de la fonction** restent dans `def`, l'AST d'origine : `help(f)`,
   le débogueur et l'aide en ont besoin.
4. **`GlobalId` n'est pas une fonction connue.** Un nom du programme peut recevoir une autre valeur. Le
   passage à la MIR ne fait un appel direct que si aucune ligne ne change ce nom.

La 4.1 ajoute `break`, `continue`, les valeurs par défaut et `p.x = 3`. Il faudra deux formes de plus
(`Break`, `Continue`) et un champ dans `Function` ; `p.x = 3` donne un `Set` d'un enregistrement refait.

### La MIR proposée

```rust
/// Une valeur calculée à un seul endroit du code : c'est la règle « SSA ».
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct Val(pub u32);
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct Block(pub u32);

/// Un fichier : `bodies[FnId]`, puis ses lignes hors de toute fonction.
pub struct Module {
    pub bodies: Vec<Body>,
    pub globals: Vec<Global>,
    pub top: Body,
    pub types: Vec<TypeDef>,
    pub tests: Vec<(Rc<str>, Body)>,
}

pub struct Body {
    pub name: Option<Sym>,
    /// La définition écrite (`help(f)`, débogueur, liste des appels) ; rien pour une ligne
    /// hors de toute fonction.
    pub def: Option<Rc<FnDef>>,
    /// Voir `hir::Function::group`.
    pub group: Vec<FnId>,
    /// `blocks[0]` est l'entrée : ses paramètres sont ceux de la fonction.
    pub blocks: Vec<BlockData>,
    pub vals: Vec<ValData>,
}

pub struct ValData {
    pub ty: Ty,
    /// Le nom du programme dont c'est la valeur (débogueur, messages, registre).
    pub local: Option<LocalId>,
}

/// Des instructions sans saut entre elles, puis une seule sortie.
pub struct BlockData {
    /// Ce que les blocs qui viennent ici lui donnent (au lieu des « phi »).
    pub params: Vec<Val>,
    pub insts: Vec<Inst>,
    pub end: End,
}

pub struct Inst {
    pub out: Val,
    pub op: Op,
    /// Le premier endroit d'une erreur, et le second quand il y en a deux.
    pub span: (Span, Span),
}

#[derive(Clone)]
pub enum Op {
    Const(Const),
    Captured(u32),
    /// Une fonction du groupe de celle qui tourne, avec les valeurs déjà prises.
    Sibling(FnId),
    Global(GlobalId),
    /// Ce nom du programme a-t-il une valeur ? Pour `x.f` : sinon, E010 au lieu de E003.
    Defined(GlobalId),
    SetGlobal(GlobalId, Val),
    Closure(FnId, Vec<Val>),
    Unary(UnOp, Val),
    /// Jamais `and` ni `or` : ce sont des sauts (`End::If`).
    Binary(BinOp, Val, Val),
    Range(Val, Val),
    Index(Val, Val),
    /// `xs` avec un autre élément : sur place quand personne d'autre ne tient la liste.
    Replace(Val, Val, Val),
    /// Un champ qui existe sûrement : `Test::Field` vient de le dire.
    Field(Val, Sym),
    /// Une question à laquelle un motif, ou `x.f`, répond par oui ou par non.
    Test(Val, Test),
    /// La partie `i` d'une variante ou d'une liste dont la forme vient d'être testée.
    Part(Val, u32),
    /// Le reste : la liste après ses `i` premiers éléments, le texte après ses `i` octets.
    Rest(Val, u32),
    List(Vec<Val>),
    Append(Val, Val, Spread),
    Record(Vec<(Sym, Val)>),
    /// `{..r a: x}`, puis `{..r ..s}` : ce qui vient après l'emporte.
    With(Val, Vec<(Sym, Val)>),
    Merge(Val, Val),
    Text(Vec<Val>),
    Call(Callee, Vec<Val>),
    /// Ce qu'un `for` parcourt : une liste, ou les paires d'un dict (E005, E004).
    Items(Val, u8),
    /// Un tour de boucle de plus : limite d'étapes, débogueur.
    Turn,
    /// Un arrêt possible du débogueur, avec les noms visibles.
    Stop(Vec<Val>),
}

#[derive(Clone)]
pub enum Test {
    /// Un enregistrement (le motif `{}`).
    Record,
    /// Un enregistrement, ou une variante, qui a ce champ.
    Field(Sym),
    /// Une liste de `n` éléments, ou d'au moins `n` si le motif a un reste.
    List { n: u32, more: bool },
    Same(Const),
    Between(Num, Num),
    Starts(Rc<str>),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Spread {
    One,
    All,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Callee {
    /// Une fonction connue du programme : appel direct (jamais une `async fn`).
    Fn(FnId),
    /// Une fonction du groupe : même appel, avec les valeurs que le groupe a prises.
    Sibling(FnId),
    /// Une fonction du langage, par sa place dans la table.
    Native(u32),
    /// Une valeur : ce qu'elle est se sait à l'exécution.
    Val(Val),
}

#[derive(Clone)]
pub struct Goto {
    pub to: Block,
    pub args: Vec<Val>,
}

#[derive(Clone)]
pub enum End {
    Goto(Goto),
    /// `cond` est un Bool (sinon E005, au `Span`).
    If(Val, Goto, Goto, Span),
    /// L'élément suivant de `list` à la position `at` : le corps reçoit d'abord
    /// l'élément et la position suivante, puis `args` ; ou bien `done`.
    Next { list: Val, at: Val, body: Goto, done: Goto },
    /// Le constructeur de la valeur ; `None` : tous les autres cas.
    Switch(Val, Vec<(Option<Sym>, Goto)>),
    Return(Val),
    /// L'appel remplace la fonction : la pile ne grandit pas. `test` : c'est la droite de
    /// `and` ou de `or`, le résultat doit être un Bool (E005).
    TailCall { f: Callee, args: Vec<Val>, test: bool, span: Span },
    /// Le programme s'arrête : aucun cas (E006), aucune définition...
    Fail(&'static str, Val, Span),
}

/// Ce qu'une instruction peut faire d'autre que donner sa valeur.
#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord)]
pub enum Effect {
    /// Rien : on peut l'enlever si personne ne lit sa valeur, la déplacer, la partager.
    None,
    /// Une erreur qui arrête tout : ni l'enlever, ni la passer devant un effet.
    Fails,
    /// Écrit, lit le monde, change un nom, appelle on ne sait quoi : rester en place.
    Acts,
}
```

Trois choix à noter :

1. **Des paramètres de bloc**, au lieu des « phi » des livres : un bloc dit ce qu'il attend, chaque saut le
   donne. C'est aussi la forme de Cranelift : la traduction est directe.
2. **Une erreur n'est pas un saut.** Presque tout peut échouer en Rythme (`a + b` avec un texte). Écrire un
   saut à chaque fois doublerait la MIR. La règle : toute instruction dont `effect` n'est pas `None` peut
   quitter la fonction avec une erreur. Le natif, lui, écrira ce saut.
3. **`effect` décide de ce qu'un optimiseur a le droit de faire.** On n'enlève une instruction inutile que
   si elle ne peut ni échouer ni agir. Enlever `1 + "a"` d'une ligne dont personne ne lit la valeur
   changerait le programme : l'erreur disparaîtrait.

### La vérification

Une fonction `verify` relit la MIR après chaque passage, dans les tests et les constructions de
développement. La maquette vérifie :

- chaque valeur est donnée une seule fois ;
- elle est lue seulement là où elle existe sûrement, quel que soit le chemin suivi ;
- chaque saut donne au bloc le nombre de valeurs qu'il attend.

À ajouter : les types déjà connus ne se contredisent pas, et chaque instruction qui peut échouer a une
place. Aujourd'hui, `Chunk::check` (`src/vm/mod.rs`) fait le même travail sur les instructions de la VM.

## Un exemple, du texte à la VM

```text
fn addition(xs)
  total = 0
  for x in xs do
    total += x
  end
  total
end
```

**La HIR.** Chaque nom a son numéro. `new` crée, `set` change : c'est la question que l'AST laissait ouverte.

```text
fn addition(xs#0)
  new total#1 = 0
  for x#2 in xs#0
    set total#1 = (total#1 + x#2)
  total#1
```

**La MIR.** À droite, la place dans le texte. `v9:total` : la valeur 9, l'une de celles du nom `total`.

```text
b0(v0:xs)
  v1:total = const 0                   ; 2:11
  v3 = items v0:xs 1                   ; 3:12
  v4 = const 0                         ; 3:3
  goto b1(v1:total v4)
b1(v5:total v6)                          un tour : total et la position
  next v3 v6 b2() done b3()
b2(v7:x v8)                              x et la position suivante
  v9:total = v5:total + v7:x           ; 4:11
  turn                                 ; 3:3
  goto b1(v9:total v8)
b3()
  return v5:total
```

`v5` vaut `v1` au premier tour, `v9` aux suivants : c'est tout ce que dit la SSA.

**Les instructions de la VM.** À gauche, celles de Rythme 4.0.2. À droite, celles que la maquette tire de la
MIR, avec les mêmes instructions de VM.

```text
4.0.2                                    depuis la MIR
 0  Const { dst: 1, k: 0 }                0  Const { dst: 1, k: 0 }
 1  Move { dst: 2, src: 0 }               1  Take { dst: 3, src: 0 }
 2  ForPrep { list: 2, names: 1 }         2  ForPrep { list: 3, names: 1 }
 3  Const { dst: 3, k: 1 }                3  Const { dst: 4, k: 1 }
 4  ForNext { list: 2, dst: 4, to: 8 }    4  ForNext { list: 3, dst: 2, to: 7 }
 5  Add { dst: 1, a: 1, b: 4 }            5  Add { dst: 1, a: 1, b: 2 }
 6  Const { dst: 6, k: 2 }                6  Loop { to: 4 }
 7  Loop { to: 4 }                        7  Return { src: 1 }
 8  Const { dst: 5, k: 3 }
 9  Return { src: 1 }
```

Les lignes 6 et 8 de gauche rangent un `()` que personne ne lit : la valeur du corps, puis celle du `for`. La MIR
les voit et les enlève. `Take` remplace `Move` : la liste est lue pour la dernière fois, il n'y a rien à
copier.

### Ce que la maquette a montré

La maquette est un petit programme d'essai, hors du dépôt. Elle a servi à deux essais différents.

**Premier essai : les types ci-dessus suffisent-ils à tout le langage ?** Oui, pour la 4.0.2. Les 724
programmes de `tests/compat/programs`, `examples/` et `bench/` que le parser accepte deviennent une HIR puis
une MIR : 2 814 corps de fonction, 47 117 instructions. La vérification ci-dessous les accepte tous, sauf un
programme que `check.rs` refuse avant (un motif `|` qui donne un nom, E001). Cet essai a complété les types :
il y manquait les motifs `1..9` et `"M. " + nom`, les fonctions locales qui s'appellent entre elles, les
types et les tests du programme. Il ne dit **rien** du résultat des programmes : cette MIR n'a pas été lancée.

**Deuxième essai : la MIR donne-t-elle le bon résultat ?** Seulement pour une partie du langage : les nombres,
les noms, `=`, `+=`, les opérateurs, `if` et `for`. Ce code tourne dans la VM de 4.0.2, sans la changer. La
suite parle de cet essai.

**Même résultat** que le code d'aujourd'hui pour six listes, messages et places compris : vide, entiers et
nombres à virgule, dépassement de 64 bits, `1 + true` (E005), `3` au lieu d'une liste (E005), deux
millions d'éléments.

**La vitesse n'est pas gagnée d'avance.** Meilleur de 15 appels, 2 millions d'éléments, 7
lancements sur une machine partagée :

| Fonction | 4.0.2 | depuis la MIR |
|---|---:|---:|
| `addition`, ci-dessus | 24 à 28 ms | 19 à 23 ms |
| le plus grand, avec `if x > best` dans la boucle | 40 à 46 ms | 44 à 52 ms |

La seconde est **plus lente**. `vm/gen.rs` réunit « comparer puis sauter » en une instruction (`JumpCmp`) et
la maquette ne le fait pas ; elle range aussi des valeurs que personne ne lit au retour d'un `if`. Donc :

> Le nouveau chemin doit savoir faire **toutes** les réunions d'instructions de `vm/gen.rs` avant de le
> remplacer. Tant que ce n'est pas mesuré sur tout `bench/`, l'ancien reste celui du programme publié.

## Ce qui est à faire, en bref

| Élément | État |
|---|---|
| AST, vérificateur, messages, places | existe |
| noms résolus une fois pour tous | partiel : trois fois, à trois endroits |
| HIR | partiel : `compile::Node`, sans types, par fonction |
| types donnés à la suite du compilateur | à faire |
| MIR, SSA, vérification de la MIR | à faire ; les types proposés couvrent la 4.0.2 (maquette hors du dépôt) |
| optimisations communes à la VM et au natif | à faire ; celles d'aujourd'hui sont dans `vm/gen.rs` |

L'ordre des travaux est dans [MIGRATION.md](MIGRATION.md).
