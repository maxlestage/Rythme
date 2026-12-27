#!/usr/bin/env python3
"""La carte des modules de src/ : qui utilise qui, les cycles, les tailles, et ce qui
manque dans WebAssembly. Lit le code, ne change rien d'autre que le document demandé.

    python3 tools/carte.py                        les tableaux, sur la sortie
    python3 tools/carte.py --json                 les mêmes données, pour un programme
    python3 tools/carte.py --qui value            ce que `value` utilise, et qui l'utilise
    python3 tools/carte.py --ecrire FICHIER.md    remplace la partie entre les deux repères
    python3 tools/carte.py --verifier FICHIER.md  échoue (1) si cette partie n'est plus à jour

Un module est un fichier de src/ (ou d'une crate déjà sortie de src/) avec son dossier : `check` est check.rs et check/*.rs. Les
chemins `crate::a::b` et `super::...` sont lus après avoir retiré commentaires et textes. Ce
qui passe par une méthode, sans nommer le module, n'est pas vu : il faut le compilateur.
"""
import json
import re
import sys
from collections import defaultdict
from pathlib import Path

RACINE = Path(__file__).resolve().parent.parent
SRC = RACINE / "src"
# Les crates déjà sorties de `src/` : leurs modules restent sur la carte.
SORTIES = ["rythme-base", "rythme-syntax", "rythme-vm"]
DOSSIERS = [SRC, *(RACINE / "crates" / c / "src" for c in SORTIES)]
DEBUT, FIN = "<!-- carte : début (python3 tools/carte.py) -->", "<!-- carte : fin -->"

# Les crates du plan (docs/architecture/MIGRATION.md), de la base vers le haut : une crate
# n'utilise que celles d'avant. Les lignes du tableau « à couper » viennent de là.
CRATES = [
    ("rythme-base", "lang symbol source diagnostic io"),
    ("rythme-syntax", "ast bigint lexer parser names removed suggest hints mistakes fix format format_spec modules"),
    # Le vérificateur et la VM partagent valeurs, fonctions et messages : une seule crate.
    ("rythme-vm", "buffer dict value whole types kinds check compile vm interp watcher tasks window builtins folders processes commands help sha256"),
    ("rythme", ""),  # tout le reste, avec les commandes : la crate de façade
]


def sans_textes(code):
    """Le code, où commentaires et textes sont des espaces (mêmes positions, mêmes lignes)."""
    jeton = re.compile(
        r'//[^\n]*|/\*|b?r(#*)"|b?"(?:\\.|[^"\\])*"|b?\'(?:\\(?:u\{[^}]*\}|x..|.)|[^\\\'\n])\'', re.S
    )
    blanc = lambda s: re.sub(r"[^\n]", " ", s)
    out, i = [], 0
    while m := jeton.search(code, i):
        fin = m.end()
        if m.group() == "/*":
            niveau = 1
            while niveau and (n := re.compile(r"/\*|\*/").search(code, fin)):
                niveau, fin = niveau + (1 if n.group() == "/*" else -1), n.end()
        elif m.group(1) is not None:
            fin = code.index('"' + m.group(1), fin) + 1 + len(m.group(1))
        elif m.group()[0] in "br" and m.start() and (code[m.start() - 1].isalnum() or code[m.start() - 1] == "_"):
            fin = m.start() + 1  # la fin d'un nom, pas un préfixe de texte
            out.append(code[i:fin])
            i = fin
            continue
        out += [code[i : m.start()], blanc(code[m.start() : fin])]
        i = fin
    return "".join(out) + code[i:]


def fin_element(code, i):
    """La fin de l'élément (fonction, module, champ, instruction...) qui commence à `i`."""
    niveau = 0
    while i < len(code):
        c = code[i]
        if c in "([{":
            niveau += 1
        elif c in ")]}":
            niveau -= 1
            if niveau < 0:
                return i
            if niveau == 0 and c == "}":
                return i + 1
        elif c in ";," and niveau == 0:
            return i + 1
        i += 1
    return i


def elements(code, condition):
    """Les morceaux de code placés sous un `#[cfg(...)]` qui vérifie `condition`."""
    out = []
    for m in re.finditer(r"#\[cfg\(", code):
        fin = fin_element(code, m.start() + 1)
        attribut = re.match(r"\[.*?\)\]", code[m.start() + 1 :], re.S)
        if attribut and condition(re.sub(r"\s", "", attribut.group())):
            fin = fin_element(code, m.start() + 1 + attribut.end())
            out.append((m.start(), fin))
    return out


def hors_wasm(cfg):
    """`cfg(not(target_arch = "wasm32"))`, seul ou dans `all(...)` (les textes sont effacés)."""
    return "target_arch" in cfg and re.search(r"(?<!not\(all\()(?:\(|,)not\(target_arch=\)", cfg) is not None


def chemins(code):
    """Chaque chemin `crate::...` ou `super::...`, ses accolades développées."""
    def suite(i):
        m = re.compile(r"\s*([A-Za-z_]\w*!?|\*)").match(code, i)
        if m:
            j = re.compile(r"\s*::\s*(?=[A-Za-z_{*])").match(code, m.end())
            if j:
                for reste in suite(j.end()):
                    yield [m.group(1), *reste]
            else:
                yield [m.group(1)]
        elif m := re.compile(r"\s*\{").match(code, i):
            i = m.end()
            while True:
                yield from suite(i)
                niveau = 0
                while code[i] not in ",}" or niveau:
                    niveau += {"{": 1, "}": -1}.get(code[i], 0)
                    i += 1
                if code[i] == "}":
                    return
                i += 1

    for m in re.finditer(r"(?<![\w$])(crate|super)\s*::\s*", code):
        for reste in suite(m.end()):
            yield m.start(), [m.group(1), *reste]


def lire():
    noms, absents = [], set()
    for dossier in DOSSIERS:
        racine = sans_textes((dossier / "lib.rs").read_text())
        noms += re.findall(r"^(?:pub )?mod (\w+);", racine, re.M)
        absents |= {m.group(1) for a, b in elements(racine, hors_wasm) if (m := re.search(r"mod (\w+)", racine[a:b]))}
    mods = {n: dict(lignes=0, tests=0, wasm=0, crate=0, fichiers=0, uses=defaultdict(set), essais=defaultdict(set), impls=set()) for n in noms}
    types = {}
    textes = {}
    for dossier, f in ((d, f) for d in DOSSIERS for f in sorted(d.rglob("*.rs"))):
        chemin = f.relative_to(dossier).with_suffix("").parts
        if chemin[0] in ("lib", "main", "i18n"):
            continue
        code = sans_textes(f.read_text())
        textes[chemin] = code
        for t in re.findall(r"^\s*(?:pub(?:\([^)]*\))? )?(?:struct|enum|union) (\w+)", code, re.M):
            types.setdefault(t, set()).add(chemin[0])
    for chemin, code in textes.items():
        nom, m = chemin[0], mods[chemin[0]]
        lignes = lambda morceaux: sum(code.count("\n", a, b) + 1 for a, b in morceaux)
        essais = elements(code, lambda c: "test" in c and "not(test" not in c)
        m["fichiers"] += 1
        m["lignes"] += code.count("\n")
        m["tests"] += lignes(essais)
        dehors = [(a, b) for a, b in elements(code, hors_wasm) if not any(x <= a < y for x, y in essais)]
        m["wasm"] += lignes(dehors)
        m["crate"] += len(re.findall(r"\bpub\(crate\)", code))
        ici = [p for p in chemin if p != "mod"]
        for at, p in chemins(code):
            # `super` : le module qui contient celui du fichier (ou d'un `mod tests` du fichier).
            base = ici + ["tests"] if any(a <= at < b for a, b in essais) else ici
            while p and p[0] == "super":
                base, p = base[:-1], p[1:]
            p = p[1:] if p and p[0] == "crate" else [*base, *p]
            cible = "lang" if p[:1] == ["t!"] else p[0] if p else nom
            if cible in mods and cible != nom:
                dans = "essais" if any(a <= at < b for a, b in essais) else "uses"
                m[dans][cible].add(p[1] if len(p) > 1 else "(module)")
        if re.search(r"(?<![\w!])t!\s*\(", code) and nom != "lang":
            m["uses"]["lang"].add("t!")
        for t in re.findall(r"^impl(?:<[^>]*>)? (\w+)(?:<[^>]*>)? \{", code, re.M):
            if nom not in types.get(t, {nom}):
                m["impls"].add((t, "/".join(types[t])))
    for n in absents:
        mods[n]["wasm"] = mods[n]["lignes"]
        mods[n]["absent"] = True
    return mods


def cycles(uses):
    """Les groupes de modules qui s'utilisent tous l'un l'autre, directement ou non (Tarjan)."""
    ordre, bas, pile, out = {}, {}, [], []

    def visite(v):
        ordre[v] = bas[v] = len(ordre)
        pile.append(v)
        for w in sorted(uses[v]):
            if w not in ordre:
                visite(w)
                bas[v] = min(bas[v], bas[w])
            elif w in pile:
                bas[v] = min(bas[v], ordre[w])
        if bas[v] == ordre[v]:
            i = pile.index(v)
            out.append(sorted(pile[i:]))
            del pile[i:]

    sys.setrecursionlimit(10000)
    for v in sorted(uses):
        if v not in ordre:
            visite(v)
    return sorted((c for c in out if len(c) > 1), key=len, reverse=True)


def crate_de(mods):
    de = {m: i for i, (_, liste) in enumerate(CRATES) for m in liste.split()}
    return {m: de.get(m, len(CRATES) - 1) for m in mods}


def liste(noms, n=6):
    noms = sorted(noms)
    return ", ".join(f"`{x}`" for x in noms[:n]) + (f" et {len(noms) - n} autres" if len(noms) > n else "")


def tableaux(mods):
    uses = {n: set(m["uses"]) for n, m in mods.items()}
    par = {n: {k for k in mods if n in uses[k]} for n in mods}
    groupes = cycles(uses)
    rang = {n: i + 1 for i, g in enumerate(groupes) for n in g}
    de = crate_de(mods)
    total = lambda c: sum(m[c] for m in mods.values())
    o = [
        f"{len(mods)} modules, {sum(m['fichiers'] for m in mods.values())} fichiers, {total('lignes')} lignes "
        f"(dont {total('tests')} de tests dans `src/`), {sum(map(len, uses.values()))} liens entre modules. "
        f"Hors de WebAssembly : {total('wasm')} lignes. `main.rs`, `lib.rs` et les catalogues de `i18n/` ne sont pas comptés.",
        "",
        "**Les modules.** « Utilise » et « utilisé par » : nombre de modules (hors tests). « Cycle » : le numéro du groupe "
        "ci-dessous. « `pub(crate)` » : ce qui n'est plus visible si le module part seul dans une crate.",
        "",
        "| Module | Lignes | dont tests | Utilise | Utilisé par | Cycle | `pub(crate)` | WebAssembly | Crate visée |",
        "|---|---:|---:|---:|---:|:-:|---:|---|---|",
    ]
    for n, m in sorted(mods.items(), key=lambda x: (de[x[0]], -x[1]["lignes"])):
        w = "**absent**" if m.get("absent") else f"{m['wasm']} lignes en moins" if m["wasm"] else "entier"
        o.append(
            f"| `{n}` | {m['lignes']} | {m['tests'] or ''} | {len(uses[n])} | {len(par[n])} | {rang.get(n, '')} "
            f"| {m['crate'] or ''} | {w} | {CRATES[de[n]][0]} |"
        )
    o += ["", "**Les cycles.** Des modules d'un même groupe ne peuvent pas aller dans des crates différentes.", ""]
    for i, g in enumerate(groupes):
        o.append(f"{i + 1}. {len(g)} modules : " + ", ".join(f"`{x}`" for x in g))
    paires = sorted({tuple(sorted((a, b))) for a in uses for b in uses[a] if a in uses[b]})
    o += ["", f"Cycles directs (A utilise B, et B utilise A) : {len(paires)}.", ""]
    o += [", ".join(f"`{a}` ↔ `{b}`" for a, b in paires) + "."]
    o += [
        "",
        "**À couper.** Les liens qui vont d'une crate visée vers une crate plus haute : tant qu'il en reste, "
        "les crates du plan ne compilent pas séparément.",
        "",
        "| De | Vers | Ce qui est utilisé |",
        "|---|---|---|",
    ]
    for a in sorted(mods, key=lambda x: (de[x], x)):
        for b in sorted(uses[a]):
            if de[b] > de[a]:
                o.append(f"| `{a}` ({CRATES[de[a]][0]}) | `{b}` ({CRATES[de[b]][0]}) | {liste(mods[a]['uses'][b], 9)} |")
    o += ["", "**Méthodes écrites loin de leur type.** Rust n'accepte `impl T` que dans la crate de `T`.", ""]
    o += [f"- `{n}` : " + ", ".join(f"`impl {t}` (type de `{ou}`)" for t, ou in sorted(m["impls"])) for n, m in sorted(mods.items()) if m["impls"]]
    return "\n".join(o)


def main(args):
    mods = lire()
    if not args:
        print(tableaux(mods))
    elif args[0] == "--json":
        print(json.dumps(mods, default=sorted, ensure_ascii=False, indent=1))
    elif args[0] == "--qui" and len(args) == 2 and args[1] in mods:
        for titre, champ in (("utilise", "uses"), ("utilise (tests)", "essais")):
            for b, quoi in sorted(mods[args[1]][champ].items()):
                print(f"{args[1]} {titre} {b} : {', '.join(sorted(quoi))}")
        for a, m in sorted(mods.items()):
            if args[1] in m["uses"]:
                print(f"utilisé par {a} : {', '.join(sorted(m['uses'][args[1]]))}")
    elif args[0] in ("--ecrire", "--verifier") and len(args) == 2:
        doc = Path(args[1])
        avant, reste = doc.read_text().split(DEBUT)
        neuf = f"{avant}{DEBUT}\n{tableaux(mods)}\n{FIN}{reste.split(FIN)[1]}"
        if args[0] == "--ecrire":
            doc.write_text(neuf)
        elif neuf != doc.read_text():
            sys.exit(f"{doc} : la carte n'est plus à jour (python3 tools/carte.py --ecrire {doc})")
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main(sys.argv[1:])
