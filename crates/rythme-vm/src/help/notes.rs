//! The last lines of some topics and error codes: what newcomers miss most,
//! written apart so that the translations of the pages stay right.

use crate::lang::pick;

/// The last lines of the topic or of the error code `name`, if it has some.
pub fn note(name: &str) -> Option<&'static str> {
    let (_, en, fr) = NOTES.iter().find(|n| n.0 == name)?;
    Some(pick(en, fr))
}

/// Every English note, for the catalogs of the other languages.
pub fn fixed_texts() -> Vec<&'static str> {
    NOTES.iter().map(|n| n.1).collect()
}

const NOTES: &[(&str, &str, &str)] = &[
    (
        "types",
        r##"Change one field: a value of your type is built again, with its constructor
  type Item = Item(name qty)
  i = Item("pen" 1)
  i = Item(i.name 2)

Use a record for data whose fields change ({..item qty: 2}), and a type when
a value has several possible shapes."##,
        r##"Changer un champ : une valeur de votre type se construit à nouveau, avec son
constructeur
  type Item = Item(name qty)
  i = Item("stylo" 1)
  i = Item(i.name 2)

Prenez un enregistrement pour des données dont les champs changent
({..item qty: 2}), et un type quand une valeur a plusieurs formes possibles."##,
    ),
    (
        "dicts",
        r##"Start empty, then add
  counts = dict()                 # {} is an empty record, not a dict
  counts = put(counts "a" 1)
  unwrap_or(get(counts "b") 0)    # 0: the value, or this one if it is missing"##,
        r##"Partir de rien, puis ajouter
  nombres = dict()                # {} est un enregistrement vide, pas un dictionnaire
  nombres = put(nombres "a" 1)
  unwrap_or(get(nombres "b") 0)   # 0 : la valeur, ou celle-ci si elle manque"##,
    ),
    (
        "dates",
        r##"Compare and sort
  days_between(a b) > 0           # b is after a
  sort_by(dates format_date)      # from the oldest to the newest"##,
        r##"Comparer et trier
  days_between(a b) > 0           # b est après a
  sort_by(dates format_date)      # de la plus ancienne à la plus récente"##,
    ),
    (
        "lists",
        r##"Sort records by one of their fields
  sort_by(people fn(p) = p.age)   # sort_by_desc: from the largest"##,
        r##"Trier des enregistrements selon un de leurs champs
  sort_by(gens fn(p) = p.age)     # sort_by_desc : à partir du plus grand"##,
    ),
    (
        "essentials",
        r##"Divide
  7 / 2                          # 3.5: always a Float
  7 // 2   7 % 2                 # 3   1: in whole numbers, and what is left"##,
        r##"Diviser
  7 / 2                          # 3.5 : toujours un Float
  7 // 2   7 % 2                 # 3   1 : en nombres entiers, et le reste"##,
    ),
    (
        "javascript",
        r##"Sort with a function
  a.sort((x, y) => x.age - y.age)   sort_by(a fn(x) = x.age)"##,
        r##"Trier avec une fonction
  a.sort((x, y) => x.age - y.age)   sort_by(a fn(x) = x.age)"##,
    ),
    (
        "E005",
        r##"Some functions give an Option, `Some(value)` or `None` (first, last, find, get,
index_of), or a Result, `Ok(value)` or `Err(why)` (parse_int, read_file). Take
the value out before using it:
Wrong:   parse_int("3") * 2
Right:   unwrap_or(parse_int("3") 0) * 2     (0 after a failure)
Right:   match parse_int("3")                (both cases)
           Ok(n) -> print(n * 2)
           Err(why) -> print(why)
         end
In a function, `parse_int(t)?` takes the value, or returns the Err at once."##,
        r##"Certaines fonctions donnent une Option, `Some(valeur)` ou `None` (first, last,
find, get, index_of), ou un Result, `Ok(valeur)` ou `Err(raison)` (parse_int,
read_file). Sortez la valeur avant de vous en servir :
Faux :   parse_int("3") * 2
Juste :  unwrap_or(parse_int("3") 0) * 2     (0 après un échec)
Juste :  match parse_int("3")                (les deux cas)
           Ok(n) -> print(n * 2)
           Err(raison) -> print(raison)
         end
Dans une fonction, `parse_int(t)?` prend la valeur, ou renvoie l'Err aussitôt."##,
    ),
    (
        "E007",
        r##"A range includes its end, so `0..len(xs)` goes one position too far:
Wrong:   for i in 0..len(xs) do print(xs[i])
Right:   for i in 0..len(xs) - 1 do print(xs[i])
Simpler: for x in xs do print(x)"##,
        r##"Un intervalle comprend sa fin : `0..len(xs)` va donc une position trop loin.
Faux :   for i in 0..len(xs) do print(xs[i])
Juste :  for i in 0..len(xs) - 1 do print(xs[i])
Plus simple : for x in xs do print(x)"##,
    ),
    (
        "E017",
        r##"To read every line until the end, use `input_lines()`: it gives
`Ok(list of lines)`."##,
        r##"Pour lire toutes les lignes jusqu'à la fin, utilisez `input_lines()` : elle
donne `Ok(liste des lignes)`."##,
    ),
    (
        "E022",
        r##"Decimal numbers are written with a point. To accept a comma too ("45,50"):
  float(replace(t "," "."))"##,
        r##"Les nombres décimaux s'écrivent avec un point. Pour accepter aussi la virgule
("45,50") :
  float(replace(t "," "."))"##,
    ),
];
