# Packaging Rythme

*En français plus bas.*

Rythme itself is installed from its source, and from nowhere else:

```sh
cargo install --git https://github.com/maxlestage/Rythme rythme
```

No archive, install script, Homebrew formula, winget manifest or crates.io
package is published. What is distributed besides the source:

| Channel | Done by | Needs |
|---|---|---|
| VS Code Marketplace | [`vscode.yml`](../.github/workflows/vscode.yml) | secret `VSCE_PAT` (else skipped) |
| The package index | by hand, once (below) | a GitHub repository |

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

Rythme lui-même s'installe depuis sa source, et de nulle part ailleurs :

```sh
cargo install --git https://github.com/maxlestage/Rythme rythme
```

Aucune archive, aucun script d'installation, aucune formule Homebrew, aucun
manifeste winget ni paquet crates.io n'est publié. Ce qui est distribué en
plus de la source :

| Canal | Fait par | Demande |
|---|---|---|
| VS Code Marketplace | [`vscode.yml`](../.github/workflows/vscode.yml) | secret `VSCE_PAT` (sinon sauté) |
| L'index des paquets | à la main, une fois (plus bas) | un dépôt GitHub |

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
