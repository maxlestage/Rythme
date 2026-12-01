# Packaging Rythme

*En français plus bas.*

Rythme is distributed by its own installers, without Homebrew, winget or
crates.io. A version tag (`v1.1.0`) builds the programs and puts them on
Cloudflare R2, which the installers download from:

```sh
curl -fsSL https://raw.githubusercontent.com/maxlestage/Rythme/master/install.sh | sh
irm https://raw.githubusercontent.com/maxlestage/Rythme/master/install.ps1 | iex
```

| Channel | Done by | Needs |
|---|---|---|
| Cloudflare R2, bucket `rythme`: archives, `SHA256SUMS`, `install.sh`, `install.ps1` | [`release.yml`](../.github/workflows/release.yml) | secrets `R2_ACCESS_KEY_ID`, `R2_SECRET_ACCESS_KEY` (else the artifact `rythme-release`) |
| VS Code Marketplace | [`vscode.yml`](../.github/workflows/vscode.yml) | secret `VSCE_PAT` (else skipped) |
| The package index | by hand, once (below) | a GitHub repository |

## Cloudflare R2

The bucket `rythme` of the Cloudflare account, public at
`https://pub-557c67d3ac8344c8a14acaf22f106562.r2.dev`. Each version is in `releases/<tag>/`,
and the latest one again in `releases/latest/` (kept 5 minutes by caches,
a fixed version a year). For the workflow to put them there: **R2 → Manage
API tokens → Create API token**, *Object Read & Write* on the bucket
`rythme`, then save its two keys as the secrets `R2_ACCESS_KEY_ID` and
`R2_SECRET_ACCESS_KEY` of this repository. Without them, download the
artifact `rythme-release` of the run and upload its files to both folders.

## The package index

`rythme search`, `add` and `publish` use the package index
`https://github.com/maxlestage/rythme-index` by default. It is not created
by any workflow: the owner creates it once from
[`index-template/`](index-template) (its README says how: copy the README
and the workflow that checks pull requests, not the example entry).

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
curl -fsSL https://raw.githubusercontent.com/maxlestage/Rythme/master/install.sh | sh
irm https://raw.githubusercontent.com/maxlestage/Rythme/master/install.ps1 | iex
```

| Canal | Fait par | Demande |
|---|---|---|
| Cloudflare R2, bucket `rythme` : archives, `SHA256SUMS`, `install.sh`, `install.ps1` | [`release.yml`](../.github/workflows/release.yml) | secrets `R2_ACCESS_KEY_ID`, `R2_SECRET_ACCESS_KEY` (sinon l'artefact `rythme-release`) |
| VS Code Marketplace | [`vscode.yml`](../.github/workflows/vscode.yml) | secret `VSCE_PAT` (sinon sauté) |
| L'index des paquets | à la main, une fois (plus bas) | un dépôt GitHub |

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

## L'index des paquets

`rythme search`, `add` et `publish` utilisent par défaut l'index des paquets
`https://github.com/maxlestage/rythme-index`. Aucun workflow ne le crée : le
propriétaire le crée une fois à partir de [`index-template/`](index-template)
(son README dit comment : copier le README et le workflow qui vérifie les
pull requests, pas l'entrée d'exemple).

## VS Code

Une fois : un éditeur (publisher) nommé `rythme` sur le
[Marketplace](https://marketplace.visualstudio.com/manage) (le `publisher` de
`package.json`) et un jeton d'accès personnel Azure DevOps avec la portée
*Marketplace (Manage)*, enregistré comme secret `VSCE_PAT`. Chaque étiquette
publie alors l'extension si sa version est nouvelle ; le `.vsix` est toujours
gardé comme artefact `rythme-vscode` du workflow.
