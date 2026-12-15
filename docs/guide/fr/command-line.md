---
layout: guide
title: La ligne de commande
order: 11
lede: "Pour les utilisateurs avancés qui automatisent leur travail : lancer une configuration enregistrée sur des fichiers depuis un terminal, suivre son avancement et exporter ses résultats, sans ouvrir la fenêtre."
description: "kalamu-cli, la ligne de commande de Kalamu, pour lancer des configurations enregistrées, suivre des traitements et exporter des résultats depuis un terminal."
---

[English](../command-line.md)

> **Pas encore dans les installateurs.** `kalamu-cli` est compilé et testé à chaque modification,
> mais le paquet du Microsoft Store, l’installateur Windows, l’image disque macOS et les paquets
> Linux ne le contiennent pas encore. Pour l’instant, il se compile depuis le code source
> ([notes de développement, en anglais](https://github.com/fmadore/Kalamu/blob/main/docs/development.md#the-command-line)).
> Tout ce qui suit s’adresse aux chercheurs à l’aise dans un terminal ; l’application de bureau
> fait tout cela aussi.

## À quoi elle sert

Un corpus de numérisations à lire pendant la nuit, un script qui envoie chaque nouveau lot
d’enregistrements avec les mêmes réglages, ou des résultats exportés sur une machine sans écran.
`kalamu-cli` lance une **configuration** enregistrée dans **Nouveau traitement** (**Enregistrer
comme configuration**) sur les fichiers que vous lui passez, suit le traitement jusqu’à sa fin, et
permet de reprendre ou d’exporter des traitements depuis un terminal. En anglais, la ligne de
commande l’appelle *pipeline*.

Elle utilise le même moteur et le même dossier des données que l’application de bureau : les
traitements créés en ligne de commande apparaissent dans **Traitements** quand vous ouvrez Kalamu,
et ceux de l’application apparaissent dans les listes de `kalamu-cli`. Elle envoie ce que
l’application enverrait pour le même traitement, au même fournisseur, et rien à personne d’autre.

## Avant votre premier lancement

1. **Compiler `kalamu-cli`** depuis la racine du dépôt :

   ```bash
   cargo build -p kalamu-cli --release
   ```

   Cette commande produit `target/release/kalamu-cli.exe` sous Windows et `target/release/kalamu-cli`
   sous macOS et Linux. Placez l’exécutable dans votre `PATH` ou appelez-le par son chemin complet.
   Pour les modèles hors ligne qui s’appuient sur FFmpeg ou llama.cpp, placez ces programmes
   auxiliaires à côté du binaire release (une compilation de développement cherche aussi dans
   `KALAMU_FFMPEG_DIR`, `KALAMU_LLAMA_DIR` et le `PATH` ; Tesseract et Whisper sur processeur sont
   intégrés).
2. **Enregistrer une configuration dans l’application.** Ouvrez Kalamu, allez dans **Nouveau
   traitement**, choisissez la tâche, le modèle, le prompt et les formats d’export voulus, puis
   cliquez sur **Enregistrer comme configuration** (par exemple, `Lettres`).
3. **Fermer Kalamu.** L’application et la ligne de commande n’utilisent jamais le même dossier des
   données en même temps.
4. **Vérifier que `kalamu-cli` voit votre configuration :**

   ```bash
   kalamu-cli pipelines
   ```

## Les commandes

```bash
kalamu-cli pipelines                                 # lister les configurations enregistrées
kalamu-cli run --pipeline Lettres scans/*.pdf        # en lancer une sur des fichiers et suivre le traitement
kalamu-cli jobs                                      # lister les traitements, les plus récents d’abord
kalamu-cli status 3f2a91c0                           # consulter l’état d’un traitement
kalamu-cli resume 3f2a91c0                           # reprendre un traitement en pause ou interrompu
kalamu-cli export 3f2a91c0 docx --to resultats       # exporter les résultats enregistrés dans un format
kalamu-cli models --task text_extraction             # lister les modèles que Kalamu propose
```

Exécutez `kalamu-cli --help`, ou `kalamu-cli <commande> --help`, pour afficher toutes les options.
Les messages de `kalamu-cli` sont en anglais.

### Options globales

Ces options s’appliquent à toutes les commandes :

- `--data-dir <DOSSIER>` : utiliser un autre dossier des données à la place de celui de
  l’application.
- `--json` : afficher un objet JSON par ligne au lieu de texte brut, pour les scripts.
- `--no-keychain` : lire les clés d’API uniquement dans les variables d’environnement, jamais dans
  le trousseau du système.

### Lancer une configuration (`run`)

`run` crée un traitement à partir d’une configuration enregistrée, vérifie chaque fichier d’entrée,
affiche le coût estimé et suit le traitement jusqu’à sa fin.

- `--pipeline <NOM|ID>` (`-p`) : la configuration enregistrée, désignée par son identifiant ou par
  son nom sans tenir compte des majuscules.
- `<FICHIER>...` : un ou plusieurs fichiers d’entrée. Si un fichier ne peut pas être lu, `run`
  s’arrête avant de créer le traitement ; les avertissements sur les fichiers (résolution trop
  faible, double page) s’affichent avant tout envoi.
- `--name <NOM>` : un nom personnalisé pour le traitement (par défaut, le nom de la configuration).
- `--out <DOSSIER>` : écrire les fichiers exportés dans ce dossier plutôt qu’à l’emplacement prévu
  par la configuration (à côté des sources, ou son dossier de sortie).
- `--ceiling <USD>` : dépense maximale pour ce traitement, en dollars américains (supérieure à zéro ;
  par défaut, le plafond fixé dans **Paramètres › Dépenses**).
- `--allow-send` (`--yes`, `-y`) : accepter, pour cette exécution seulement, d’envoyer les fichiers
  aux fournisseurs que vous n’avez pas encore acceptés dans l’application.

**Passer des fichiers selon le terminal.** `kalamu-cli` attend des chemins de fichiers et non de
dossiers (les dossiers ne sont pas encore parcourus automatiquement). Sous macOS et Linux, bash et
zsh développent les motifs comme `scans/*.pdf` avant de les transmettre à `kalamu-cli`. Sous
Windows, PowerShell transmet le motif tel quel aux programmes natifs ; indiquez les fichiers
explicitement ou développez-les d’abord :

```powershell
# PowerShell sous Windows
kalamu-cli run -p Lettres --out resultats (Get-Item scans\*.pdf).FullName
```

```bash
# bash ou zsh sous macOS et Linux
kalamu-cli run -p Lettres --out resultats scans/*.pdf
```

### Suivre et reprendre des traitements (`jobs`, `status`, `resume`)

Un traitement se désigne par son identifiant complet ou par un début d’identifiant unique (les huit
caractères affichés par `jobs` suffisent en général).

- `kalamu-cli jobs` liste tous les traitements, les plus récents d’abord, avec leur identifiant
  court, leur état (y compris la raison d’une mise en pause par Kalamu), le nombre de segments
  terminés et au total, le coût et le nom.
- `kalamu-cli status <TRAITEMENT>` affiche l’identifiant complet, la tâche, l’état, le décompte des
  segments, le coût et le plafond, les modèles et les fichiers sources.
- `kalamu-cli resume <TRAITEMENT>` reprend un traitement en pause, interrompu ou inachevé là où il
  s’est arrêté. Les segments déjà terminés viennent du cache et ne sont ni renvoyés ni facturés une
  seconde fois. Ajoutez `--ceiling <USD>` pour relever le plafond, et `--allow-send` si le
  fournisseur attend encore votre consentement.

### Mettre en pause un traitement en cours

Appuyez une fois sur <kbd>Ctrl</kbd>+<kbd>C</kbd> pour mettre en pause proprement : les segments en
cours se terminent d’abord et sont gardés avec ceux déjà lus, et `kalamu-cli` se termine avec le
code `130`. Reprenez plus tard avec `kalamu-cli resume <TRAITEMENT>` ou **Reprendre** dans
l’application.

Appuyez une seconde fois sur <kbd>Ctrl</kbd>+<kbd>C</kbd> pour arrêter aussitôt le travail sur cet
ordinateur ou sur l’un de vos serveurs : un segment interrompu est relu depuis son début à la
reprise.

### Exporter des résultats enregistrés (`export`)

`kalamu-cli export <TRAITEMENT> <FORMAT> [--to <DOSSIER>]` écrit les résultats à partir de ce qui
est enregistré, vos corrections dans l’application comprises, et n’envoie rien. `--to` pointe par
défaut sur le dossier courant (`.`).

Valeurs admises pour `<FORMAT>` : `txt`, `markdown`, `docx`, `json`, `srt`, `vtt`, `csv`, `xlsx`,
`searchable-pdf`, `alto` et `page-xml`. Les formats qui demandent la position des mots ou des blocs
(`searchable-pdf`, `alto`, `page-xml`) ne sont écrits que si le modèle du traitement a enregistré
ces positions, et `export` refuse les formats qui ne conviennent pas à la tâche (comme des
sous-titres pour une extraction de texte).

### Lister les modèles (`models`)

`kalamu-cli models` liste tous les modèles du catalogue ainsi que ceux des serveurs ajoutés dans
**Paramètres › Autres serveurs**, avec l’identifiant du fournisseur, l’identifiant du modèle et les
tâches prises en charge. Filtrez par tâche avec `--task` : `text_extraction`,
`audio_transcription`, `analysis`, `contents`, `text_correction` ou `translation` (les traits
d’union comme `text-extraction` sont aussi acceptés).

## Envoyer vos fichiers : consentement et clés

L’application demande une fois, pour chaque fournisseur, avant de lui envoyer vos fichiers. Un
consentement donné dans l’application vaut aussi pour `kalamu-cli`. Pour un fournisseur non encore
accepté :

- dans un terminal interactif, `kalamu-cli` demande confirmation (`[y/N]`) avant de démarrer ;
- dans un script, ou dès que `--json` est activé, il s’arrête sans rien envoyer (code `4`) tant que
  vous n’ajoutez pas `--allow-send` (ou `--yes` / `-y`). Le consentement donné en ligne de commande
  vaut pour cette exécution seulement et n’est jamais enregistré.

Un projet marqué **Garder sur cet ordinateur** se voit refuser tout travail qui ferait sortir ses
fichiers, même avec `--allow-send`, comme dans l’application (code `5`).

Les clés d’API sont lues d’abord dans les variables d’environnement, puis dans les clés enregistrées
dans les Paramètres de Kalamu (Gestionnaire d’identification sous Windows, Trousseau sous macOS,
trousseau du système sous Linux) :

```text
KALAMU_GEMINI_API_KEY
KALAMU_OPENAI_API_KEY
KALAMU_ANTHROPIC_API_KEY
KALAMU_MISTRAL_API_KEY
```

Pour un serveur à vous qui demande une clé, formez le nom de la variable à partir de l’identifiant
du fournisseur (affiché par `kalamu-cli models`), en majuscules avec les traits d’union remplacés
par des tirets bas : par exemple, `own-0000abcd` donne `KALAMU_OWN_0000ABCD_API_KEY`.

Ajoutez `--no-keychain` pour ne lire que les variables d’environnement (utile sur une machine sans
écran dont le trousseau est verrouillé). Une clé n’est jamais affichée, écrite dans un journal ni
enregistrée par `kalamu-cli`.

## Ce qu’elle coûte

Les coûts sont les mêmes que dans l’application de bureau. `run` affiche une estimation avant tout
envoi, et les limites de **Paramètres › Dépenses** — **Arrêter un traitement à ($US)**, **Arrêter
tout travail dans un mois à ($US)** et la mise en pause d’un traitement qui dépasse nettement son
estimation — s’appliquent toutes. Ajoutez `--ceiling 2.50` pour fixer le plafond d’un traitement,
ou un plafond plus élevé avec `resume` après une mise en pause au plafond (code `7`).

## Un seul Kalamu à la fois

L’application de bureau et `kalamu-cli` n’ouvrent jamais le même dossier des données en même
temps :

- Tant que Kalamu est ouvert, `kalamu-cli` le signale et s’arrête avec le code `3`.
- Tant que `kalamu-cli` tourne, ouvrir Kalamu le signale et vous invite à laisser la commande se
  terminer.
- Si un déplacement du dossier des données attend le prochain lancement de Kalamu, ou si le disque
  d’un dossier déplacé n’est pas branché, `kalamu-cli` s’arrête avec le code `3` plutôt que de
  déplacer des dossiers lui-même.
- Si la base de données des traitements est illisible, `kalamu-cli` n’y touche pas : ouvrez Kalamu
  pour restaurer l’une de ses copies de sécurité.

Utilisez `--data-dir <DOSSIER>` pour faire tourner `kalamu-cli` sur un dossier des données distinct
pendant que l’application reste ouverte. Sous macOS, la version du Mac App Store conserve ses
données dans son conteneur sandbox plutôt que dans `~/Library/Application Support/Kalamu` ;
indiquez ce conteneur à `--data-dir` pour partager des traitements avec elle.

Chaque fichier écrit par `kalamu-cli` indique qu’il provient de la ligne de commande :
`provenance.json` et les exports JSON contiennent `"interface": "command line"`.

## Pour les scripts

Avec `--json`, `kalamu-cli` écrit un objet JSON par ligne sur la sortie standard (`stdout`) :
`job_created`, `warning`, `progress`, `job_finished`, `job`, `written`, `model`, `pipeline` ou
`error`. Les messages de diagnostic et les erreurs partent sur la sortie d’erreur (`stderr`), de
sorte que les tubes et les analyseurs JSON reçoivent des lignes propres. Définissez `RUST_LOG=warn`
(ou `RUST_LOG=info`) pour afficher davantage de diagnostics sur la sortie d’erreur.

```bash
kalamu-cli --json run -p Lettres --allow-send --ceiling 5.00 --out resultats scans/*.pdf
```

Exemples de lignes sur la sortie standard :

```json
{"event":"job_created","job":"3f2a91c0-…","name":"Lettres","pipeline":"…","files":12,"estimate_usd":0.42}
{"event":"progress","progress":{"event":"PieceUpdated","job_id":"3f2a91c0-…","status":"done"}}
{"event":"job_finished","job":{"id":"3f2a91c0-…","status":"completed","pieces_finished":48,"pieces_total":48,"pieces_failed":0,"cost_usd":0.39}}
```

Le code de sortie indique comment la commande s’est terminée :

| Code | Sens |
| --- | --- |
| `0` | Terminé : le traitement est achevé, ou la liste ou l’export a réussi. |
| `1` | Une erreur : la base de données, un fichier d’entrée, ou un export impossible à écrire. |
| `2` | La commande ou ses arguments n’ont pas été compris. |
| `3` | Le dossier des données est utilisé (par Kalamu ou un autre `kalamu-cli`), attend un déplacement, ou est introuvable. |
| `4` | L’envoi demande votre consentement : relancez avec `--allow-send` (ou `--yes`). |
| `5` | Refusé : un projet marqué **Garder sur cet ordinateur**. |
| `6` | Le traitement s’est terminé inachevé : des segments ont échoué, ou il a été annulé. |
| `7` | Le traitement est en pause : un plafond de dépenses, son estimation, ou Kalamu l’a mis en pause. |
| `8` | Introuvable : la configuration, le traitement, la tâche ou le format d’export n’existe pas. |
| `130` | Arrêté avec <kbd>Ctrl</kbd>+<kbd>C</kbd> : le traitement est en pause et peut être repris. |

## Pas dans cette version

Les projets, les chaînes de traitement, les comparaisons de modèles, la vérification interactive,
le parcours automatique des dossiers et la bascule d’un dossier des données déplacé restent dans
l’application de bureau.
