#!/usr/bin/env python3
"""Le laboratoire de vitesse : les mêmes algorithmes en Rythme, Rust, C et Go, construits et
lancés sur cette machine. Un langage absent est sauté, et le rapport le dit. Le protocole est
dans docs/BENCHMARKS.md. Un outil d'atelier : `rythme` n'en dépend pas.

    python3 bench/lab/lab.py --rythme chemin/rythme            20 tours, tout
    python3 bench/lab/lab.py --rythme chemin/rythme --tours 5  plus court, moins sûr
    python3 bench/lab/lab.py --programmes appels,mots          seulement ceux-là
    python3 bench/lab/lab.py --json mesures.json               chaque temps mesuré, en plus

`rythme-natif` est le code machine : RYTHME_NATIVE donne le `rythme-native` à mesurer, sinon `rythme`
prend celui de sa version.

Un tour lance chaque programme une fois avec chaque façon, dans un ordre tiré au hasard. Tous
doivent afficher la même chose : sinon l'outil s'arrête (code 1) et ne montre aucun temps.
"""
import argparse
import json
import os
import platform
import random
import re
import shutil
import statistics
import subprocess
import sys
import tempfile
import time
from datetime import datetime, timezone
from pathlib import Path

ICI = Path(__file__).resolve().parent

# Le programme et sa taille : assez grande pour que le plus rapide dépasse le démarrage,
# donnée au lancement pour qu'aucun compilateur ne calcule la réponse d'avance.
PROGRAMMES = {
    "vide": None,
    "appels": 37,
    "entiers": 300_000,
    "crible": 5_000_000,
    "matrices": 300,
    "mots": 1_000_000,
}

# Le nom, la fin du fichier, l'outil à trouver, la commande qui dit sa version, la construction
# ({src}, {exe}).
FACONS = [
    ("rythme-vm", "ry", "rythme", ["version"], None),
    ("rythme-natif", "ry", "rythme", ["version"], ["build", "--native", "-o", "{exe}", "{src}"]),
    ("rust", "rs", "rustc", ["--version"], ["-C", "opt-level=3", "-C", "overflow-checks=on", "-o", "{exe}", "{src}"]),
    ("rust-sans", "rs", "rustc", ["--version"], ["-C", "opt-level=3", "-o", "{exe}", "{src}"]),
    ("c", "c", "cc", ["--version"], ["-O3", "-o", "{exe}", "{src}"]),
    ("go", "go", "go", ["version"], ["build", "-o", "{exe}", "{src}"]),
]

LIMITE = 120  # secondes, pour un lancement


def sortie(commande, **options):
    fait = subprocess.run(commande, capture_output=True, text=True, timeout=LIMITE, stdin=subprocess.DEVNULL, **options)
    if fait.returncode:
        sys.exit(f"échec de {' '.join(map(str, commande))} (code {fait.returncode}) :\n{fait.stderr}")
    return fait.stdout


def lancer(commande):
    """Ce qu'affiche la commande et sa durée, en millisecondes, démarrage compris."""
    debut = time.perf_counter_ns()
    texte = sortie(commande)
    return texte, (time.perf_counter_ns() - debut) / 1e6


def machine():
    cpu = platform.processor() or platform.machine()
    memoire = None
    try:
        lignes = Path("/proc/cpuinfo").read_text().splitlines()
        cpu = next((l.split(":", 1)[1].strip() for l in lignes if l.startswith("model name")), cpu)
        memoire = round(int(Path("/proc/meminfo").read_text().split()[1]) / 2**20, 1)
    except OSError:
        pass  # Pas Linux : le rapport garde ce que Python sait.
    return {"processeur": cpu, "coeurs": os.cpu_count(), "memoire_gio": memoire, "systeme": f"{platform.system()} {platform.release().split('-')[0]} {platform.machine()}"}


def resume(temps):
    """La médiane, et l'intervalle où tombent 8 mesures sur 10."""
    if len(temps) == 1:
        return temps[0], temps[0], temps[0]
    dixiemes = statistics.quantiles(temps, n=10, method="inclusive")
    return statistics.median(temps), dixiemes[0], dixiemes[8]


def nombre(ms):
    return f"{ms:.0f}" if ms >= 100 else f"{ms:.1f}"


def tableau(mesures, programmes, facons):
    """Le temps du milieu (d'un dixième à neuf dixièmes), et combien de fois Rust."""
    lignes = ["| Programme | " + " | ".join(facons) + " |", "|---|" + "---:|" * len(facons)]
    for p in programmes:
        milieux = {f: resume(mesures[p, f]) for f in facons}
        cases = []
        for f in facons:
            m, bas, haut = milieux[f]
            case = f"{nombre(m)} ({nombre(bas)} à {nombre(haut)})"
            if "rust" in milieux and f != "rust":
                m2, bas2, haut2 = milieux["rust"]
                # Deux intervalles qui se touchent ne départagent rien.
                pareil = bas <= haut2 and bas2 <= haut
                case += " ≈" if pareil else f" ×{m / m2:.0f}" if m > 10 * m2 else f" ×{m / m2:.2f}"
            cases.append(case)
        lignes.append(f"| `{p}` | " + " | ".join(cases) + " |")
    return "\n".join(lignes)


def main():
    a = argparse.ArgumentParser(description="Compare Rythme à d'autres langages, sur cette machine.")
    a.add_argument("--rythme", default="rythme", help="le programme `rythme` à mesurer")
    a.add_argument("--tours", type=int, default=20, help="combien de mesures de chaque (20)")
    a.add_argument("--programmes", default=",".join(PROGRAMMES), help="les noms, séparés par des virgules")
    a.add_argument("--graine", type=int, default=5, help="celle de l'ordre au hasard")
    a.add_argument("--json", type=Path, help="écrire aussi toutes les mesures dans ce fichier")
    o = a.parse_args()
    programmes = o.programmes.split(",")
    if inconnus := [p for p in programmes if p not in PROGRAMMES]:
        a.error(f"programme inconnu : {', '.join(inconnus)} ; il y a {', '.join(PROGRAMMES)}")
    if o.tours < 1:
        a.error("--tours : au moins 1")

    versions, absents = {}, []
    # Go ne doit pas aller chercher une autre version sur le réseau.
    environnement = dict(os.environ, GOTOOLCHAIN="local", GOWORK="off")
    with tempfile.TemporaryDirectory(prefix="rythme-lab-") as dossier:
        commandes = {}
        for nom, fin, outil, version, construire in FACONS:
            chemin = shutil.which(o.rythme if outil == "rythme" else outil)
            if not chemin:
                absents.append(nom)
                continue
            chemin = os.path.abspath(chemin)
            versions[nom] = {
                "version": sortie([chemin, *version], env=environnement).splitlines()[0],
                "commande": " ".join([outil, *construire]).format(exe="X", src=f"X.{fin}") if construire else "rythme X.ry",
            }
            for p in programmes:
                source, exe = ICI / p / f"{p}.{fin}", Path(dossier) / f"{p}-{nom}"
                if construire:
                    sortie([chemin, *(c.format(exe=exe, src=source) for c in construire)], env=environnement)
                debut = [exe] if construire else [chemin, source]
                taille = PROGRAMMES[p]
                commandes[p, nom] = [*map(str, debut), *([str(taille)] if taille else [])]
        facons = list(versions)
        if not facons:
            sys.exit("aucun langage trouvé")

        # Un premier lancement, non mesuré : il remplit les caches et compare les réponses.
        for p in programmes:
            reponses = {f: lancer(commandes[p, f])[0].replace("\r\n", "\n") for f in facons}
            if len(set(reponses.values())) > 1:
                sys.exit(f"{p} : les réponses diffèrent, rien n'est mesuré\n" + "\n".join(f"  {f} : {r!r}" for f, r in reponses.items()))
            versions[facons[0]].setdefault("reponses", {})[p] = reponses[facons[0]].strip()
        reponses = versions[facons[0]].pop("reponses")

        charge = [os.getloadavg()[0]] if hasattr(os, "getloadavg") else []
        hasard, mesures = random.Random(o.graine), {c: [] for c in commandes}
        for tour in range(o.tours):
            ordre = list(commandes)
            hasard.shuffle(ordre)
            for c in ordre:
                texte, ms = lancer(commandes[c])
                if texte.strip() != reponses[c[0]]:
                    sys.exit(f"{c[0]}, {c[1]} : une autre réponse au tour {tour + 1}")
                mesures[c].append(ms)
            print(f"tour {tour + 1} sur {o.tours}", file=sys.stderr)
        if charge:
            charge.append(os.getloadavg()[0])

    m, date = machine(), datetime.now(timezone.utc).strftime("%Y-%m-%d %H:%M UTC")
    memoire = f", {m['memoire_gio']} Gio" if m["memoire_gio"] else ""
    print(f"{date} ; {m['processeur']}, {m['coeurs']} cœurs{memoire} ; {m['systeme']}")
    if charge:
        print(f"charge de la machine : {charge[0]:.1f} avant, {charge[1]:.1f} après")
    print(f"{o.tours} mesures de chaque, ordre au hasard (graine {o.graine})\n")
    for f, v in versions.items():
        print(f"- `{f}` : {v['version']} ; `{v['commande']}`")
    if absents:
        print(f"- absents, non mesurés : {', '.join(absents)}")
    print("\nMillisecondes : la médiane (8 mesures sur 10 sont entre les deux autres nombres).")
    print("×2 : deux fois le temps de `rust` ; ≈ : les intervalles se touchent, pas de différence sûre.\n")
    print(tableau(mesures, programmes, facons))
    if o.json:
        tout = {
            "version": 1,
            "date": date,
            "machine": m,
            "charge": charge,
            "graine": o.graine,
            "tours": o.tours,
            "facons": versions,
            "absents": absents,
            "programmes": [
                {"nom": p, "taille": PROGRAMMES[p], "reponse": reponses[p], "ms": {f: [round(t, 3) for t in mesures[p, f]] for f in facons}}
                for p in programmes
            ],
        }
        # Une ligne par liste de nombres : le fichier se relit.
        texte = re.sub(r"\[\s+([-\d.,\s]+?)\s+\]", lambda m: "[" + " ".join(m[1].split()) + "]", json.dumps(tout, ensure_ascii=False, indent=1))
        o.json.write_text(texte + "\n")


if __name__ == "__main__":
    main()
