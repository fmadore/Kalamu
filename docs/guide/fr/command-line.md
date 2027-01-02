---
title: La ligne de commande
nav: Premiers pas
lede: kalamu-cli fait depuis un terminal ce que l’application fait dans sa fenêtre. Lancer une configuration sur un dossier de numérisations pendant la nuit, suivre et exporter les traitements, ranger les projets, sur le même dossier des données que l’application.
description: "kalamu-cli, la ligne de commande de Kalamu sous Windows, macOS et Linux : un premier traitement depuis un terminal, et les règles sur le consentement et les coûts."
---

[English](../command-line.md)

## À quoi elle sert {#a-quoi-elle-sert}

`kalamu-cli`, c’est Kalamu sans sa fenêtre. Elle sert par exemple à lire un corpus de
numérisations pendant la nuit, à envoyer chaque nouveau lot d’enregistrements avec les mêmes
réglages depuis un script, ou à exporter des résultats sur une machine sans écran. Elle lance une **configuration** (un modèle, un prompt
et leurs réglages, enregistrés sous un nom) sur les fichiers que vous lui donnez, suit le traitement
jusqu’à sa fin, puis liste, reprend et exporte les traitements. Elle range aussi les projets, y
cherche, gère les prompts, les chaînes de traitement, les serveurs et les Paramètres : presque tout
ce que fait l’application, avec le même code.

> **La nuit, l’ordinateur reste éveillé.** `kalamu-cli` l’empêche de se mettre en veille pendant un traitement, comme l’application. Un portable se met en général tout de même en veille quand vous le fermez.

Elle s’adresse aux chercheurs à l’aise dans un terminal. Rien ici n’est nécessaire pour se servir
de Kalamu : l’application de bureau fait tout cela aussi, et ce chapitre dit où.

Elle utilise le même moteur et le même dossier des données que l’application. Les traitements
lancés en ligne de commande apparaissent dans **Traitements** quand vous ouvrez Kalamu, et ceux de
l’application dans les listes de `kalamu-cli`. Elle envoie ce que l’application enverrait pour le
même travail, au même fournisseur, et rien à personne d’autre. En anglais, une configuration
s’appelle *pipeline*, et une chaîne de traitement *workflow* : ce sont les mots des commandes. Les
messages de `kalamu-cli` sont en anglais.

## Où la trouver {#ou-la-trouver}

L’installateur Windows, le paquet du Microsoft Store, l’image disque macOS (et le cask Homebrew)
ainsi que le paquet `.deb` pour Linux contiennent `kalamu-cli`, à côté de l’application. La version
du Mac App Store et l’AppImage pour Linux ne la contiennent pas : le bac à sable (App Sandbox)
d’Apple n’autorise pas d’outil en ligne de commande autonome qui lise des fichiers arbitraires hors
du conteneur de l’application, et une AppImage se monte à un chemin temporaire à chaque lancement.
Sous macOS, pour disposer de `kalamu-cli`, installez Kalamu depuis l’image disque notariée du site
de Kalamu, ou avec Homebrew :

```sh
brew install --cask fmadore/tap/kalamu
```

Sur tout système, vous pouvez aussi la compiler depuis le code source.

`kalamu-cli` s’installe avec Kalamu et se retire avec lui. Dans l’application, **Paramètres ›
Général › Ligne de commande** indique où elle se trouve (**Copier son chemin** place le chemin dans le
presse-papiers) et comment un terminal la trouve. Rien ne change sur votre ordinateur avant que vous
appuyiez sur son bouton, et la même section défait ce qu’elle a fait.

- **Windows (Microsoft Store) :** le paquet enregistre `kalamu-cli.exe` comme alias d’exécution
  d’application (`%LOCALAPPDATA%\Microsoft\WindowsApps\kalamu-cli.exe`), déjà dans votre `PATH`, et
  le retire à la désinstallation de Kalamu. Rien à faire dans les Paramètres. Il tourne avec
  l’identité du paquet Store, partage donc le même dossier des données et fonctionne automatiquement
  pendant que l’application est ouverte.
- **Windows (installateur) :** le programme est `kalamu-cli.exe`, dans un dossier à lui,
  `%LOCALAPPDATA%\Kalamu\cli`. **Ajouter au PATH** ajoute ce dossier à la fin du `PATH` de votre
  propre compte (pas de celui de l’ordinateur : aucun administrateur n’est nécessaire), et rien
  d’autre : les autres programmes de Kalamu, comme FFmpeg, n’y sont pas ajoutés. Les terminaux
  ouverts ensuite trouvent `kalamu-cli` ; un terminal déjà ouvert, non : ouvrez-en un nouveau.
  **Retirer du PATH** retire ce dossier, et la désinstallation de Kalamu aussi (une mise à jour le
  garde).
- **macOS (image disque ou Homebrew) :** le programme est dans l’application, à
  `Kalamu.app/Contents/MacOS/kalamu-cli`, signé et notarié avec elle. **Créer le lien** crée un
  lien, `/usr/local/bin/kalamu-cli`, que le `PATH` de tout terminal comprend. Sur la plupart des Mac
  ce dossier appartient au système : macOS demande alors le nom et le mot de passe d’un
  administrateur dans sa propre fenêtre, et Kalamu ne les voit jamais. **Retirer le lien** le
  retire. Si vous mettez d’abord Kalamu à la Corbeille, le lien ne mène plus nulle part. Ceci le
  retire :

  ```sh
  sudo rm /usr/local/bin/kalamu-cli
  ```

  Si un autre programme porte déjà ce nom à cet endroit, Kalamu n’y touche pas et le dit. La
  première fois que `kalamu-cli` lit une clé enregistrée par Kalamu, macOS peut demander s’il peut
  utiliser l’élément du Trousseau : choisissez **Toujours autoriser**. (La version du Mac App Store,
  soumise au bac à sable, ne comprend pas `kalamu-cli`.)

- **Linux (`.deb`) :** le paquet installe `/usr/bin/kalamu-cli`, déjà dans le `PATH`, et le retirer
  le retire. Rien à faire dans les Paramètres. L’AppImage ne le contient pas.
- **Depuis le code source** (tout système, ou à côté d’une version des stores) :

  ```bash
  cargo build -p kalamu-cli --release
  ```

  Cette commande produit `target/release/kalamu-cli.exe` sous Windows et
  `target/release/kalamu-cli` sous macOS et Linux. Placez-le dans votre `PATH` ou appelez-le par son
  chemin complet. Pour les modèles hors ligne qui s’appuient sur FFmpeg ou llama.cpp, placez ces
  programmes auxiliaires à côté (une compilation de développement cherche aussi dans
  `KALAMU_FFMPEG_DIR`, `KALAMU_LLAMA_DIR` et le `PATH` ; Tesseract et Whisper sur processeur sont
  intégrés)
  ([notes de développement, en anglais](https://github.com/fmadore/Kalamu/blob/main/docs/development.md#the-command-line)).

Vérifiez qu’elle fonctionne :

```bash
kalamu-cli --version
```

`kalamu-cli --help` liste les commandes, et `kalamu-cli <commande> --help` donne les options de
chacune ; une commande qui a des sous-commandes prend `--help` après n’importe laquelle
(`kalamu-cli projects meaning ask --help`).

## Avant le premier lancement {#avant-le-premier-lancement}

1. **Rendre `kalamu-cli` accessible depuis un terminal**, comme ci-dessus, ou l’appeler par son
   chemin complet.
2. **Avoir une clé pour le fournisseur choisi**, enregistrée dans **Paramètres › Clés d’API** de
   l’application ou avec [`kalamu-cli keys save`](command-line-settings.md#cles), ou donnée dans une
   variable d’environnement ([plus bas](#envoyer-vos-fichiers)). Un modèle hors ligne n’en demande
   aucune.
3. **Lancer avec Kalamu ouvert ou fermé.** Si Kalamu est ouvert sur le même dossier des données,
   `kalamu-cli` transmet la commande à l’application en cours sur un canal local pour que les
   traitements s’affichent en direct dans **Traitements** ; si Kalamu est fermé, `kalamu-cli`
   tourne seul ([Travailler à côté de l’application ouverte](#un-seul-kalamu-a-la-fois)).

## Un premier traitement, du début à la fin {#un-premier-traitement}

Prenons un dossier `scans` de lettres manuscrites en français. Choisissez d’abord un modèle qui lit
les pages, puis enregistrez une configuration qui le nomme, avec le prompt prêt à l’emploi pour
l’écriture manuscrite :

```bash
kalamu-cli models --task text_extraction
kalamu-cli pipelines new --name Lettres --model gemini-helium --prompt handwritten --language fr --format txt,docx
```

Une configuration enregistrée dans **Nouveau traitement** avec **Enregistrer comme configuration**
fait la même chose, et `kalamu-cli pipelines` liste les deux. Demandez ensuite ce que coûterait le
traitement, sans rien envoyer :

```bash
kalamu-cli run -p Lettres scans --dry-run
```

Cette commande lit les fichiers, affiche leurs avertissements (une numérisation trop peu définie,
une double page) et l’estimation, et nomme les fournisseurs qui attendent encore votre
consentement. Si l’estimation vous convient, lancez le traitement, avec les résultats écrits dans
un dossier de votre choix :

```bash
kalamu-cli run -p Lettres scans --out resultats
```

`run` affiche l’estimation, demande avant d’envoyer vos fichiers à un fournisseur que vous n’avez
pas encore accepté, puis suit le traitement page par page jusqu’à sa fin. <kbd>Ctrl</kbd>+<kbd>C</kbd>
le met en pause ; `kalamu-cli resume` le reprend plus tard, sans payer de nouveau ce qui a été lu.
Une fois le traitement terminé :

```bash
kalamu-cli jobs                          # les traitements, les plus récents d’abord, avec leur identifiant court
kalamu-cli text 3f2a91c0 > lettres.txt   # le texte du traitement, avec vos corrections
kalamu-cli export 3f2a91c0 page-xml --to resultats
```

Ouvrez Kalamu pour relire le texte face aux numérisations : le traitement est dans
**Traitements**, et les corrections que vous y faites se retrouvent dans le prochain `text` ou
`export`.

## Options générales {#options-generales}

Elles se placent avant ou après la commande, et valent pour toutes :

- `--data-dir <FOLDER>` : utiliser ce dossier des données au lieu de celui de l’application.
- `--json` : un objet JSON par ligne au lieu de phrases, pour les scripts
  ([La ligne de commande dans des scripts](command-line-scripts.md)).
- `--no-keychain` : lire les clés d’API dans les variables d’environnement seulement, jamais dans
  le trousseau du système.

## Ce que partagent toutes les commandes {#ce-que-partagent-les-commandes}

**Désigner les choses.** Un traitement se désigne par son identifiant complet ou par ses premiers
caractères, pourvu qu’ils suffisent à le distinguer : les huit que `jobs` affiche suffisent en
général. Une configuration, un prompt, une chaîne de traitement, un projet, une collection ou un
profil se désigne par son nom, sans tenir compte des majuscules, ou par son identifiant ; un
document par son titre, le nom de son fichier ou les premiers caractères de son identifiant. Un nom
qui contient des espaces se met entre guillemets.

**Demander d’abord.** Une commande qui supprime ou retire quelque chose (un traitement, un prompt,
un serveur, les fichiers d’un modèle) demande d’abord confirmation dans un terminal. Dans un script,
ou avec `--json`, elle ne peut pas demander : elle ne fait rien tant que vous n’ajoutez pas `--yes`
(`-y`). Quand une commande enverrait vos fichiers à un fournisseur que vous n’avez pas accepté,
`--yes` veut dire `--allow-send` ([plus bas](#envoyer-vos-fichiers)).

**Arrêter.** <kbd>Ctrl</kbd>+<kbd>C</kbd> met proprement un traitement en pause : les pages en cours
de lecture se terminent et sont gardées, et la commande s’arrête avec le code de sortie `130`. Un
second appui arrête aussitôt le travail sur cet ordinateur ou sur un serveur à vous ; une page
interrompue là est relue depuis le début à la reprise. Un téléchargement, la récupération des pages
d’une bibliothèque ou la préparation d’une recherche par le sens s’arrêtent de la même façon, en
gardant ce qui est arrivé. Une réponse demandée par un projet (à partir des passages trouvés, une
synthèse, une préparation d’entretien) est payée dès qu’elle est envoyée : la commande l’attend et
la garde, et la redemander ne coûte rien ; un second appui arrête aussitôt. Un traitement que fait
l’application ouverte se met en pause ou s’annule depuis n’importe quel terminal, avec [`pause` et
`cancel`](command-line-jobs.md#arreter-un-traitement), et
[`delete`](command-line-jobs.md#renommer-et-supprimer) est la façon de se défaire d’un traitement.

**Ce qu’elle consigne.** Chaque fichier écrit par `kalamu-cli` indique qu’il provient de la ligne
de commande : `provenance.json` et les exports JSON portent `"interface": "command line"`.

## Envoyer vos fichiers : consentement et clés {#envoyer-vos-fichiers}

L’application demande une fois, pour chaque fournisseur, avant de lui envoyer vos fichiers, et
garde votre réponse. Un consentement donné dans l’application vaut aussi pour `kalamu-cli`. Pour un
fournisseur que vous n’avez pas encore accepté :

- dans un terminal, `kalamu-cli` demande `[y/N]` avant d’envoyer quoi que ce soit ;
- dans un script, ou dès que `--json` est présent, elle s’arrête sans rien envoyer (code `4`) tant
  que vous n’ajoutez pas `--allow-send` (ou `--yes`, `-y`, là où `--help` les donne). Ce
  consentement vaut pour cette exécution seulement et n’est jamais enregistré : la suivante demande
  de nouveau, sauf si vous acceptez dans l’application.

Il en va de même pour ce qu’envoient les commandes d’un projet : son texte pour la recherche par le
sens, des citations pour une synthèse, les noms d’un dictionnaire pour des regroupements proposés.
Un modèle sur cet ordinateur ne demande aucun consentement.

**Un projet gardé sur cet ordinateur.** Un projet marqué **Garder sur cet ordinateur** se voit
refuser tout travail qui enverrait ailleurs ses documents, son texte ou ses citations, quoi que vous
ayez accepté, comme dans l’application : la commande s’arrête avant d’envoyer (code `5`), et
`--dry-run` ou `--estimate` sont refusés aussi. Les moteurs de cet ordinateur, et un serveur à vous
à l’adresse `localhost`, restent permis.

**Les clés.** Les clés d’API sont lues d’abord dans les variables d’environnement, puis parmi celles
enregistrées dans les Paramètres de Kalamu (le Gestionnaire d’identification sous Windows, le
Trousseau sous macOS, le trousseau de votre bureau sous Linux) :

```text
KALAMU_GEMINI_API_KEY
KALAMU_OPENAI_API_KEY
KALAMU_ANTHROPIC_API_KEY
KALAMU_MISTRAL_API_KEY
```

Pour un serveur à vous qui demande une clé, le nom de la variable se forme sur l’identifiant de son
fournisseur (affiché par `kalamu-cli models`), en majuscules, les traits d’union remplacés par des
tirets bas : `own-0000abcd` donne `KALAMU_OWN_0000ABCD_API_KEY`. Ajoutez `--no-keychain` pour ne lire
que les variables d’environnement, ce qui sert sur une machine sans écran dont le trousseau est
verrouillé. `kalamu-cli` n’affiche, ne consigne ni n’enregistre jamais une clé ;
[`keys save`](command-line-settings.md#cles) en enregistre une là où l’application la lit.

Ces variables ne sont lues que lorsque `kalamu-cli` tourne seul. Tant que Kalamu est ouvert sur le
même dossier des données, c’est l’application ouverte qui exécute la commande, avec les clés
enregistrées dans ses Paramètres : une clé placée dans l’environnement de votre terminal n’est pas
lue, et n’est jamais transmise à l’application. `kalamu-cli` le dit en une ligne sur la sortie
d’erreur, en nommant les variables qu’il a trouvées
([Travailler à côté de l’application ouverte](#un-seul-kalamu-a-la-fois)).

## Ce que cela coûte {#ce-que-cela-coute}

Les coûts sont ceux de l’application, tirés de la même liste de prix
([Coûts et confidentialité](costs.md)). Toute commande qui paie quelque chose donne d’abord son
estimation : `run` avant d’envoyer, les autres avec `--dry-run` ou `--estimate`, qui affichent
l’estimation et s’arrêtent, sans rien créer ni envoyer. Les pages que Kalamu a déjà lues sont prises
dans ce qu’il a gardé, sans frais : reprendre un traitement, lire le reste d’un essai ou comparer un
traitement terminé avec un autre modèle ne fait payer que ce qui est nouveau.

Les limites de **Paramètres › Dépenses** s’appliquent toutes : **Arrêter un traitement à ($US)**,
**Arrêter tout travail dans un mois à ($US)**, et la mise en pause d’un traitement dont le coût
dépasse nettement son estimation. `--ceiling 2.50` fixe le plafond d’un traitement à la place de
celui par défaut. Un traitement mis en pause à son plafond s’arrête avec le code de sortie `7` ;
reprenez-le avec un plafond plus élevé (`kalamu-cli resume 3f2a91c0 --ceiling 5`). Les limites
elles-mêmes se changent avec [`settings set`](command-line-settings.md#parametres-settings), et ce
qui a été dépensé s’additionne avec [`spending`](command-line-settings.md#depenses).

## Travailler à côté de l’application ouverte {#un-seul-kalamu-a-la-fois}

Un seul moteur tourne sur un dossier des données à la fois, afin que le cache, les plafonds de
dépenses, la cadence des fournisseurs et la mémoire des modèles hors ligne restent unifiés :

- **Tant que Kalamu est ouvert**, `kalamu-cli` confie sa commande à l’application en cours par un
  canal local (`127.0.0.1`, authentifié par un jeton propre à chaque lancement dans
  `kalamu-ipc.json` à l’intérieur du dossier des données). Les chemins relatifs sont résolus depuis
  le dossier courant de votre terminal, `Ctrl+C` met en pause ou arrête le traitement, et les
  traitements lancés depuis le terminal apparaissent en direct dans **Traitements**.
  (`--no-keychain` est refusé tant que l’application est ouverte, car elle utilise son propre
  trousseau : fermez Kalamu ou passez `--data-dir` pour n’utiliser que les variables
  d’environnement.)
  C’est l’application ouverte qui exécute la commande : elle le fait avec ses clés, ses
  paramètres et ses serveurs tels qu’ils sont à cet instant. Une variable `KALAMU_…_API_KEY`
  définie dans le terminal n’est pas lue, et `kalamu-cli` le dit en une ligne ; `keys save`,
  `settings set` et `servers` modifient aussitôt ce que l’application elle-même détient. Si le
  Kalamu ouvert n’est pas de la même version que votre `kalamu-cli`, une ligne dit lequel exécute
  la commande. Un texte passé à une commande par l’entrée standard (`-`) est refusé au-delà de
  15 Mo tant que l’application est ouverte : enregistrez-le dans un fichier que vous nommez, ou
  fermez d’abord Kalamu.
- **Tant qu’un `kalamu-cli` autonome tourne**, ouvrir Kalamu (ou un second `kalamu-cli` autonome)
  le signale et vous invite à laisser la commande se terminer (code `3` pour un second
  `kalamu-cli`, sauf [`watch`](command-line-jobs.md#watch), qui attend de lui-même).
- Si un déplacement du dossier des données attend le prochain lancement de Kalamu, ou si le disque
  d’un dossier déplacé n’est pas branché, `kalamu-cli` s’arrête avec le code `3` plutôt que de
  déplacer des dossiers lui-même.
- Si `settings.json` est là mais illisible, `kalamu-cli` s’arrête et le laisse tel quel, plutôt que
  de travailler sans vos plafonds ni vos accords : ouvrez Kalamu, qui le met de côté et le signale.
- Si la base des traitements est illisible, `kalamu-cli` n’y touche pas : ouvrez Kalamu pour la
  restaurer depuis ses copies de sécurité.

`--data-dir <FOLDER>` fait tourner `kalamu-cli` sur un autre dossier des données. Sous macOS, le
Kalamu du Mac App Store garde ses données dans son conteneur sandbox plutôt que dans
`~/Library/Application Support/Kalamu` : indiquez ce conteneur à `--data-dir` pour partager des
traitements avec lui.

## Les autres pages {#les-autres-pages}

- [Lancer et suivre des traitements](command-line-jobs.md) : `run` sur des fichiers, des dossiers,
  des liens YouTube, les documents d’un projet, le volume d’une bibliothèque ou le texte d’un
  traitement terminé ; lire chaque nouveau fichier d’un dossier dès qu’il arrive ; suivre,
  reprendre, relancer, arrêter, renommer et supprimer des traitements ; leur texte et leurs
  exports ; comparaisons et essais ; des sous-titres importés comme transcriptions ; des fichiers PAGE et ALTO XML importés hors ligne ; l’analyse d’un
  entretien ; une décision rapide et ses réponses ; les pièces d’une table des matières ; les
  ouvrages que cite une publication ; un fichier pour les logiciels d’analyse qualitative.
- [Modèles, configurations et chaînes de traitement](command-line-pipelines.md) : `models`,
  `pipelines`, `prompts`, `workflows` et leurs exécutions, `runs`.
- [Les projets en ligne de commande](command-line-projects.md) : les projets et leurs documents, un
  projet en un fichier, les mémos et les exports ; la recherche, la recherche par le sens et les
  thèmes ; les descriptions et les bibliographies ; le dictionnaire et les pseudonymes ; le tri des
  documents et les profils d’export.
- [Paramètres, serveurs et stockage](command-line-settings.md) : `settings`, `keys`, `servers`,
  `ollama`, `offline`, `spending`, `storage`, `copies`, `diagnostics` et `about`.
- [La ligne de commande dans des scripts](command-line-scripts.md) : les lignes JSON et leurs
  événements, les codes de sortie, des exemples en PowerShell et dans un shell POSIX, et ce qui
  reste dans l’application.
