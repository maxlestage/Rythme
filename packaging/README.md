# Packaging Rythme

*En français plus bas.*

Rythme is distributed by its own installers, without Homebrew, winget or
crates.io. A version tag (`v1.1.0`) builds the programs and puts them on
Cloudflare R2, which the installers download from:

```sh
curl -fsSL https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev/install.sh | sh
irm https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev/install.ps1 | iex
```

| Channel | Done by | Needs |
|---|---|---|
| Cloudflare R2, bucket `rythme`: archives (and `rythme-native-*`, which `rythme build --native` downloads; `rythme-android.aar` and `rythme-swift.zip`, for [applications](../docs/embed.md)), `SHA256SUMS`, `install.sh`, `install.ps1` | [`release.yml`](../.github/workflows/release.yml) | secrets `R2_ACCESS_KEY_ID`, `R2_SECRET_ACCESS_KEY` (else the artifact `rythme-release`) |
| VS Code Marketplace | [`vscode.yml`](../.github/workflows/vscode.yml) | secret `VSCE_PAT` (else skipped) |

## Cloudflare R2

The bucket `rythme` of the Cloudflare account, public at
`https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev`. Each version is in `releases/<tag>/`,
and the latest one again in `releases/latest/` (kept 5 minutes by caches,
a fixed version a year). For the workflow to put them there: **R2 → Manage
API tokens → Create API token**, *Object Read & Write* on the bucket
`rythme`, then save its two keys as the secrets `R2_ACCESS_KEY_ID` and
`R2_SECRET_ACCESS_KEY` of this repository. Without them, download the
artifact `rythme-release` of the run and upload its files to both folders.

`releases/versions.txt` lists the versions published, one on each line, the
newest last: a tool that installs Rythme reads it to find the last 5.1.
[`list-versions.sh`](list-versions.sh) writes it from the folders that are
there, with each release, or alone with the workflow
[`versions.yml`](../.github/workflows/versions.yml). Without the secrets, it is
not written: add the line of the version by hand, once its folder is there
(*Cache-Control: public, max-age=300*).

## The registry of packages

There is no public registry for now: packages come from git, from a folder,
or from a registry that a project chooses (`registry = "https://..."` in
`rythme.toml`, or the variable `RYTHME_REGISTRY`), which `rythme search`,
`add`, `install`, `publish` and `yank` then use. The code of the server and
how to run it are in [`registry/`](../registry). A project can also choose a
git index with `index = "..."` or `RYTHME_INDEX`, laid out as the manual
says (7.11).

## VS Code

Once: a publisher named `rythme` on the
[Marketplace](https://marketplace.visualstudio.com/manage) (the `publisher`
of `package.json`) and an Azure DevOps personal access token with the
*Marketplace (Manage)* scope, saved as the secret `VSCE_PAT`. Each tag then
publishes the extension if its version is new; the `.vsix` is always kept as
the artifact `rythme-vscode` of the workflow.

---

# Distribuer Rythme

Rythme est distribué par ses propres installeurs, sans Homebrew, winget ni
crates.io. Une étiquette de version (`v1.1.0`) construit les programmes et les
met sur Cloudflare R2, d'où les installeurs les téléchargent :

```sh
curl -fsSL https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev/install.sh | sh
irm https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev/install.ps1 | iex
```

| Canal | Fait par | Demande |
|---|---|---|
| Cloudflare R2, bucket `rythme` : archives (et `rythme-native-*`, que télécharge `rythme build --native` ; `rythme-android.aar` et `rythme-swift.zip`, pour les [applications](../docs/embed.fr.md)), `SHA256SUMS`, `install.sh`, `install.ps1` | [`release.yml`](../.github/workflows/release.yml) | secrets `R2_ACCESS_KEY_ID`, `R2_SECRET_ACCESS_KEY` (sinon l'artefact `rythme-release`) |
| VS Code Marketplace | [`vscode.yml`](../.github/workflows/vscode.yml) | secret `VSCE_PAT` (sinon sauté) |

## Cloudflare R2

Le bucket `rythme` du compte Cloudflare, public à l'adresse
`https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev`. Chaque version est dans
`releases/<étiquette>/`, et la dernière aussi dans `releases/latest/`
(gardée 5 minutes par les caches, une version fixe un an). Pour que le
workflow les y mette : **R2 → Manage API tokens → Create API token**,
*Object Read & Write* sur le bucket `rythme`, puis enregistrez ses deux clés
comme secrets `R2_ACCESS_KEY_ID` et `R2_SECRET_ACCESS_KEY` de ce dépôt. Sans
eux, téléchargez l'artefact `rythme-release` de l'exécution et envoyez ses
fichiers dans les deux dossiers.

`releases/versions.txt` liste les versions publiées, une par ligne, la plus
récente à la fin : un outil qui installe Rythme la lit pour trouver la
dernière 5.1. [`list-versions.sh`](list-versions.sh) l'écrit d'après les
dossiers présents, à chaque version, ou seule avec le workflow
[`versions.yml`](../.github/workflows/versions.yml). Sans les secrets, elle
n'est pas écrite : ajoutez la ligne de la version à la main, une fois son
dossier en place (*Cache-Control: public, max-age=300*).

## Le registre des paquets

Il n'y a pas de registre public pour l'instant : les paquets viennent de git,
d'un dossier, ou d'un registre que le projet choisit (`registry =
"https://..."` dans `rythme.toml`, ou la variable `RYTHME_REGISTRY`), que
`rythme search`, `add`, `install`, `publish` et `yank` utilisent alors. Le
code du serveur, et comment le lancer, sont dans [`registry/`](../registry).
Un projet peut aussi choisir un index git avec `index = "..."` ou
`RYTHME_INDEX`, organisé comme le dit le manuel (7.11).

## VS Code

Une fois : un éditeur (publisher) nommé `rythme` sur le
[Marketplace](https://marketplace.visualstudio.com/manage) (le `publisher` de
`package.json`) et un jeton d'accès personnel Azure DevOps avec la portée
*Marketplace (Manage)*, enregistré comme secret `VSCE_PAT`. Chaque étiquette
publie alors l'extension si sa version est nouvelle ; le `.vsix` est toujours
gardé comme artefact `rythme-vscode` du workflow.
