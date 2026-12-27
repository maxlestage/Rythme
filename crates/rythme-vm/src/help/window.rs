//! The help topic `window`: drawings, games and desktop applications.

pub const EN: &str = r##"WINDOWS: DRAWINGS, GAMES AND APPLICATIONS

A program with a window is written like the rest of Rythme, with values and
functions, in the style of Elm: a first state, a function that gives the
next state for each event, and a function that gives what to show. Nothing
changes in place: `play` and `app` keep the last state.

A game or an animation: play(settings init step draw)
  fn step(game event) = match event
    {key: :escape} -> :quit                  # stops: play gives Ok(game)
    {key: :left} -> {..game x: game.x - 10}
    {tick keys} -> {..game y: game.y + 100 * tick}   # each frame
    {click} -> {..game x: click.x}
    _ -> game
  end
  fn draw(game) = [rect(0 0 640 480 :navy) circle(game.x game.y 20 :yellow)]
  play({width: 640 height: 480 title: "Ball"} {x: 320 y: 0} step draw)

  Events: {tick: seconds keys: [keys held]}, {key: "a"} or {key: :left},
  {key_up: key}, {click: {x y}}, {release: {x y}}, {move: {x y}}.
  Keys: "a" to "z", "0" to "9", :left :right :up :down :space :enter
  :escape :backspace :tab :delete :shift :control :alt :f1 ... :f12.
  Settings: width, height, title, fps (60), background, events.

Shapes: records, changed with {..shape field: value}
  rect(x y width height color)      circle(x y radius color)
  line(x1 y1 x2 y2 color)           polygon([[x y] [x y] ...] color)
  text_at(x y text color size)      {..circle(50 50 9 :red) fill: false}
  Colors: :red, :light_blue, "#ff8800", {r: 255 g: 136 b: 0 a: 128}.
  A list may hold lists of shapes; the last ones are drawn on top.

A desktop application: app(settings init step view)
  type Msg = Edit(text) | Add | Toggle(position) | Choose(position)
  fn view(s) = [label("Shopping") row([text_field(s.draft Edit Add)
    button("Add" Add)]) checkbox("Urgent" s.urgent Toggle(0))
    list_box(s.items s.chosen Choose)]
  A click or a key sends the message of its widget to step(state message).
  text_field(value on_change on_enter): on_change(new text) at each key.
  A list of widgets is a column; row([...]) puts them side by side.

Without a window: tests, the playground, pictures for a document
  play({events: [:tick {key: :left} :tick]} init step draw)  # Ok(state)
  app({events: [{click: {x: 30 y: 60}} {text: "milk"} {key: :enter}]}
    init step view)
  image = render(200 100 draw(state))   # {width height pixels checksum}
  pixel(image 10 10)                    # Some("#e62937")
  save_png(image "frame.png")
  RYTHME_SCREENSHOT=frame.png rythme game.ry    # one frame, no window

Name your function `step`, not `update`: `update` is already a function of
Rythme, for dictionaries. Examples: examples/window/pong.ry (a game) and
examples/window/todo.ry (an application)."##;

pub const FR: &str = r##"FENÊTRES : DESSINS, JEUX ET APPLICATIONS

Un programme avec une fenêtre s'écrit comme le reste de Rythme, avec des
valeurs et des fonctions, dans le style d'Elm : un premier état, une
fonction qui donne l'état suivant pour chaque événement, et une fonction qui
donne ce qu'il faut montrer. Rien ne change sur place : `play` et `app`
gardent le dernier état.

Un jeu ou une animation : play(reglages init etape dessin)
  fn etape(jeu evenement) = match evenement
    {key: :escape} -> :quit                  # arrête : play donne Ok(jeu)
    {key: :left} -> {..jeu x: jeu.x - 10}
    {tick keys} -> {..jeu y: jeu.y + 100 * tick}     # chaque image
    {click} -> {..jeu x: click.x}
    _ -> jeu
  end
  fn dessin(jeu) = [rect(0 0 640 480 :navy) circle(jeu.x jeu.y 20 :yellow)]
  play({width: 640 height: 480 title: "Balle"} {x: 320 y: 0} etape dessin)

  Événements : {tick: secondes keys: [touches tenues]}, {key: "a"} ou
  {key: :left}, {key_up: touche}, {click: {x y}}, {release: {x y}},
  {move: {x y}}.
  Touches : "a" à "z", "0" à "9", :left :right :up :down :space :enter
  :escape :backspace :tab :delete :shift :control :alt :f1 ... :f12.
  Réglages : width, height, title, fps (60), background, events.

Formes : des enregistrements, changés avec {..forme champ: valeur}
  rect(x y largeur hauteur couleur)   circle(x y rayon couleur)
  line(x1 y1 x2 y2 couleur)           polygon([[x y] [x y] ...] couleur)
  text_at(x y texte couleur taille)   {..circle(50 50 9 :red) fill: false}
  Couleurs : :red, :light_blue, "#ff8800", {r: 255 g: 136 b: 0 a: 128}.
  Une liste peut contenir des listes de formes ; les dernières sont
  dessinées par-dessus.

Une application de bureau : app(reglages init etape vue)
  type Msg = Edit(texte) | Add | Toggle(position) | Choose(position)
  fn vue(e) = [label("Courses") row([text_field(e.brouillon Edit Add)
    button("Ajouter" Add)]) checkbox("Urgent" e.urgent Toggle(0))
    list_box(e.articles e.choisi Choose)]
  Un clic ou une touche envoie le message de son widget à etape(etat message).
  text_field(valeur on_change on_enter) : on_change(nouveau texte) à chaque
  touche. Une liste de widgets est une colonne ; row([...]) les met côte à
  côte.

Sans fenêtre : les tests, le playground, des images pour un document
  play({events: [:tick {key: :left} :tick]} init etape dessin)  # Ok(etat)
  app({events: [{click: {x: 30 y: 60}} {text: "lait"} {key: :enter}]}
    init etape vue)
  image = render(200 100 dessin(etat))  # {width height pixels checksum}
  pixel(image 10 10)                    # Some("#e62937")
  save_png(image "image.png")
  RYTHME_SCREENSHOT=image.png rythme jeu.ry     # une image, sans fenêtre

Nommez votre fonction `etape` (ou `step`), pas `update` : `update` est déjà
une fonction de Rythme, pour les dictionnaires. Exemples :
examples/window/pong.ry (un jeu) et examples/window/todo.ry (une
application)."##;

/// The line that `rythme help` adds after its topics.
pub fn overview() -> String {
    t!(
        "\nMore topics\n  window      windows: drawings, games and desktop applications (play, app)\n  other_languages\n              programs in Python, Go, Rust, Shell, JavaScript: run and ask\n",
        "\nAutres sujets\n  window      fenêtres : dessins, jeux et applications de bureau (play, app)\n  other_languages\n              des programmes en Python, Go, Rust, Shell, JavaScript : run et ask\n"
    )
}
