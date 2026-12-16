---
layout: guide
title: La ligne de commande
order: 11
lede: "Pour les utilisateurs avancés qui automatisent leur travail : créer des configurations et des prompts, lancer une configuration sur des fichiers depuis un terminal, suivre son avancement et exporter ses résultats, sans ouvrir la fenêtre."
description: "kalamu-cli, la ligne de commande de Kalamu, pour créer et lancer des configurations et des prompts, suivre des traitements et exporter des résultats depuis un terminal."
---

[English](../command-line.md)

> **D’où elle vient.** L’installateur Windows, l’image disque macOS et le paquet `.deb` pour
> Linux contiennent `kalamu-cli`, à côté de l’application ([L’installer](#linstaller)). Les
> versions du Microsoft Store et du Mac App Store et l’AppImage ne la contiennent pas encore :
> installez Kalamu depuis son site pour l’avoir, ou compilez-la depuis le code source. Tout ce qui
> suit s’adresse aux chercheurs à l’aise dans un terminal ; l’application de bureau fait tout cela
> aussi.

## À quoi elle sert

Un corpus de numérisations à lire pendant la nuit, un script qui envoie chaque nouveau lot
d’enregistrements avec les mêmes réglages, ou des résultats exportés sur une machine sans écran.
`kalamu-cli` lance une **configuration** sur les fichiers que vous lui passez, suit le traitement
jusqu’à sa fin, et permet de reprendre ou d’exporter des traitements depuis un terminal. En anglais,
la ligne de commande l’appelle *pipeline*. Une configuration s’enregistre dans **Nouveau
traitement** (**Enregistrer comme configuration**) ou se crée dans la ligne de commande elle-même,
avec le modèle, le prompt et le niveau de **Réflexion** que vous choisissez
([Créer une configuration](#creer-une-configuration-pipelines-new)) ; vos propres prompts peuvent
s’y écrire aussi ([Vos propres prompts](#vos-propres-prompts-prompts)).

Elle utilise le même moteur et le même dossier des données que l’application de bureau : les
traitements créés en ligne de commande apparaissent dans **Traitements** quand vous ouvrez Kalamu,
et ceux de l’application apparaissent dans les listes de `kalamu-cli`. Elle envoie ce que
l’application enverrait pour le même traitement, au même fournisseur, et rien à personne d’autre.

## Avant votre premier lancement

1. **Rendre `kalamu-cli` accessible depuis un terminal** ([L’installer](#linstaller)) : dans
   Kalamu, **Paramètres › Général › Ligne de commande** indique où il se trouve et, sous Windows
   et macOS, l’ajoute au `PATH` en un clic. Ou appelez-le par son chemin complet.
2. **Enregistrer une configuration dans l’application**, ou en créer une avec
   `kalamu-cli pipelines new` ([plus bas](#creer-une-configuration-pipelines-new)). Dans
   l’application, allez dans **Nouveau traitement**, choisissez la tâche, le modèle, le prompt et
   les formats d’export voulus, puis cliquez sur **Enregistrer comme configuration** (par exemple,
   `Lettres`).
3. **Fermer Kalamu.** L’application et la ligne de commande n’utilisent jamais le même dossier des
   données en même temps.
4. **Vérifier que `kalamu-cli` voit votre configuration :**

   ```bash
   kalamu-cli pipelines
   ```

## L’installer

`kalamu-cli` s’installe avec Kalamu et se retire avec lui. **Paramètres › Général › Ligne de
commande** indique où il se trouve (**Copier son chemin** place le chemin dans le presse-papiers) et
comment un terminal le trouve. Rien ne change sur votre ordinateur avant que vous appuyiez sur son
bouton, et la même section l’annule.

- **Windows (installateur) :** le programme est `kalamu-cli.exe`, dans un dossier à lui,
  `%LOCALAPPDATA%\Kalamu\cli`. **Ajouter au PATH** ajoute ce dossier à la fin du `PATH` de votre
  propre compte (pas de celui de l’ordinateur : aucun administrateur n’est nécessaire), et rien
  d’autre : les autres programmes de Kalamu, comme FFmpeg, n’y sont pas ajoutés. Les terminaux
  ouverts ensuite trouvent `kalamu-cli` ; un terminal déjà ouvert, non : ouvrez-en un nouveau.
  **Retirer du PATH** retire ce dossier, et la désinstallation de Kalamu aussi (une mise à jour le
  garde).
- **macOS (image disque) :** le programme est dans l’application, à
  `Kalamu.app/Contents/MacOS/kalamu-cli`, signé et notarié avec elle. **Créer le lien** crée un
  lien, `/usr/local/bin/kalamu-cli`, que le `PATH` de tout terminal comprend. Sur la plupart des Mac
  ce dossier appartient au système : macOS demande alors le nom et le mot de passe d’un
  administrateur dans sa propre fenêtre ; Kalamu ne les voit jamais. **Retirer le lien** le retire.
  Si vous mettez d’abord Kalamu à la Corbeille, le lien ne mène plus nulle part : retirez-le avec
  `sudo rm /usr/local/bin/kalamu-cli`. Si un autre programme porte déjà ce nom à cet endroit,
  Kalamu n’y touche pas et le dit. La première fois que `kalamu-cli` lit une clé enregistrée par
  Kalamu, macOS peut demander s’il peut utiliser l’élément du trousseau : choisissez **Toujours
  autoriser**.
- **Linux (`.deb`) :** le paquet installe `/usr/bin/kalamu-cli`, déjà dans le `PATH`, et le retirer
  le retire. Rien à faire dans les paramètres. L’AppImage ne le contient pas.
- **Depuis le code source** (tout système, ou une version des stores) :

  ```bash
  cargo build -p kalamu-cli --release
  ```

  Cette commande produit `target/release/kalamu-cli.exe` sous Windows et
  `target/release/kalamu-cli` sous macOS et Linux. Placez-le dans votre `PATH` ou appelez-le par son
  chemin complet. Pour les modèles hors ligne qui s’appuient sur FFmpeg ou llama.cpp, placez ces
  programmes auxiliaires à côté (une compilation de développement cherche aussi dans
  `KALAMU_FFMPEG_DIR`, `KALAMU_LLAMA_DIR` et le `PATH` ; Tesseract et Whisper sur processeur sont
  intégrés)
  ([notes de développement, en anglais](https://github.com/fmadore/Kalamu/blob/main/docs/development.md#the-command-line)).

Vérifiez qu’il fonctionne avec `kalamu-cli --version`.

## Les commandes

```bash
kalamu-cli pipelines                                 # lister les configurations enregistrées
kalamu-cli pipelines show Lettres                    # ce qu’elle envoie, à quel modèle, avec quel prompt
kalamu-cli pipelines new --name Lettres --model …    # en créer une (voir plus bas)
kalamu-cli pipelines delete Lettres                  # en supprimer une
kalamu-cli pipelines export Lettres lettres          # sa fiche, pour la citer ou la partager ; pipelines import
kalamu-cli prompts --task text_extraction            # lister les prompts, prêts à l’emploi et les vôtres
kalamu-cli prompts show handwritten                  # afficher un prompt en entier
kalamu-cli prompts new --name … --from ma-main.md    # enregistrer votre propre prompt (voir plus bas)
kalamu-cli prompts edit handwritten --from ma-main.md # en modifier un ; duplicate, delete, export, import
kalamu-cli workflows                                 # lister les chaînes de traitement ; en afficher, enregistrer, exporter une
kalamu-cli workflows new "Lire et lister" --step Lettres --step "Personnes et lieux"
kalamu-cli workflows step move "Lire et lister" 2 --to 1  # ajouter, déplacer, retirer ou changer une étape
kalamu-cli runs start "Lire et lister" scans         # exécuter une chaîne sur des fichiers et la suivre
kalamu-cli runs start "Lire et lister" --project entretiens # ou sur les documents d’un projet
kalamu-cli runs approve 7c41e2d9 1                   # continuer après avoir vérifié l’étape 1
kalamu-cli run --pipeline Lettres scans/*.pdf        # en lancer une sur des fichiers et suivre le traitement
kalamu-cli run --pipeline Lettres scans --dry-run    # avertissements et estimation d’un dossier, sans rien envoyer
kalamu-cli run --pipeline Resume --text-of 3f2a91c0  # un nouveau traitement sur le texte corrigé d’un autre
kalamu-cli run --pipeline Lettres --sample 3 scans   # faire d’abord un essai ; sample rest lit le reste
kalamu-cli run --task text_extraction scans          # sans configuration : le modèle que choisirait Nouveau traitement
kalamu-cli run -p Lettres --project entretiens --tag Bamako --out resultats  # les documents d’un projet
kalamu-cli library https://…/manifest.json            # ce que contient un volume IIIF d’une bibliothèque
kalamu-cli run -p Lettres --library https://…/manifest.json --out resultats  # télécharger ses pages, les lire
kalamu-cli interview 3f2a91c0 --question "…"         # Analyser cet entretien, sur la transcription d’un traitement
kalamu-cli compare with 3f2a91c0 --model gemini-4-carbon # un autre modèle sur un traitement terminé
kalamu-cli compare scores 9b1c22e4                   # taux d’erreur par rapport à vos corrections
kalamu-cli jobs                                      # lister les traitements, les plus récents d’abord
kalamu-cli status 3f2a91c0                           # consulter l’état d’un traitement
kalamu-cli resume 3f2a91c0                           # reprendre un traitement en pause ou interrompu
kalamu-cli retry 3f2a91c0                            # relire les pages en échec d’un traitement
kalamu-cli rename 3f2a91c0 "Carton 12"               # renommer un traitement
kalamu-cli delete 3f2a91c0                           # supprimer un traitement (ses fichiers restent)
kalamu-cli text 3f2a91c0 > carton12.txt              # le texte d’un traitement, avec vos corrections
kalamu-cli export 3f2a91c0 docx --to resultats       # exporter les résultats enregistrés dans un format
kalamu-cli qda 7b1e0d44 themes.qdpx                  # une analyse qui cite, pour NVivo, MAXQDA, ATLAS.ti
kalamu-cli units 5d0b9e13                            # les pièces d’une table des matières ; seed, edit, export
kalamu-cli models --task text_extraction             # lister les modèles et leurs niveaux de réflexion
kalamu-cli projects                                  # lister les projets ; en afficher, ranger, exporter un (voir plus bas)
kalamu-cli projects search entretiens "prière"      # chercher dans le texte d’un projet, rien n’est envoyé
kalamu-cli projects meaning entretiens               # sa recherche par le sens ; choisir, préparer, demander
kalamu-cli projects themes entretiens                # ses thèmes entre entretiens ; exporter, synthétiser
kalamu-cli projects describe entretiens "Entretien 3" # une description ; references en remplit depuis Zotero
kalamu-cli projects dictionary entretiens            # son dictionnaire des noms ; fusionner, proposer, exporter
kalamu-cli projects pseudonyms entretiens            # remplacements ; la copie pseudonymisée d’un document
kalamu-cli projects screen entretiens --question "…" # Lesquels parlent de ma question ?
kalamu-cli profiles                                  # les profils d’export ; en créer, enregistrer, partager, importer un
kalamu-cli settings                                  # lister les paramètres ; settings set <nom> <valeur>
kalamu-cli keys                                      # quels fournisseurs ont une clé ; keys save/test/remove
kalamu-cli servers                                   # vos serveurs ; en trouver, ajouter, essayer, retirer un
kalamu-cli ollama                                    # Ollama sur cet ordinateur ; ollama pull un modèle suggéré
kalamu-cli offline                                   # les modèles hors ligne ; en télécharger, supprimer un
kalamu-cli spending --year 2026                      # ce que votre travail a coûté ; spending export
kalamu-cli storage                                   # la place prise par le dossier des données
kalamu-cli copies                                    # les copies de sécurité de la base des traitements ; second-place
kalamu-cli diagnostics save                          # un fichier de diagnostic pour signaler un problème
kalamu-cli about                                     # cette version, et une plus récente s’il y en a une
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
  son nom sans tenir compte des majuscules. Ou, sans configuration, les choix que prend
  `pipelines new` ([plus bas](#un-traitement-sans-configuration)).
- `<FICHIER>...` : un ou plusieurs fichiers ou dossiers d’entrée, ou à leur place les documents
  d’un projet (`--project`, [plus bas](#les-documents-dun-projet-run---project)) ou un volume
  d’une bibliothèque numérique (`--library`,
  [plus bas](#un-volume-dune-bibliotheque-numerique-library-run---library)). Un dossier est lu comme
  **Nouveau traitement** lit un dossier déposé : parcouru sur huit niveaux, les fichiers de chaque
  dossier dans l’ordre (`page-2` avant `page-10`), sans les fichiers `._` que laisse macOS. Un
  fichier, ou un dossier, qui ne donne rien à lire à la tâche de la configuration est mis de côté
  et nommé, comme dans **Nouveau traitement**, et le traitement se fait avec le reste ; s’il ne
  reste rien, rien n’est créé (code `2`). Si un chemin n’existe pas (code `8`) ou si un fichier ne
  peut pas être lu, `run` s’arrête avant de créer le traitement ; les avertissements sur les fichiers (résolution trop
  faible, double page) s’affichent avant tout envoi. Un lien YouTube public
  (`https://www.youtube.com/watch?v=…`) peut remplacer un fichier quand la tâche de la
  configuration lit les vidéos (une transcription, ou une analyse comme *Description visuelle,
  scène par scène*) : Gemini lit la vidéo à partir de son lien, comme avec *Lire une vidéo
  YouTube* dans l’application. Une vidéo n’a pas de dossier à elle : donnez `--out` ou une
  configuration qui enregistre dans un dossier choisi ; son titre n’est pas demandé, et la vidéo
  porte le nom de son identifiant.
- `--name <NOM>` : un nom personnalisé pour le traitement (par défaut, le nom de la configuration).
- `--out <DOSSIER>` : écrire les fichiers exportés dans ce dossier plutôt qu’à l’emplacement prévu
  par la configuration (à côté des sources, ou son dossier de sortie).
- `--ceiling <USD>` : dépense maximale pour ce traitement, en dollars américains (supérieure à zéro ;
  par défaut, le plafond fixé dans **Paramètres › Dépenses**).
- `--allow-send` (`--yes`, `-y`) : accepter, pour cette exécution seulement, d’envoyer les fichiers
  aux fournisseurs que vous n’avez pas encore acceptés dans l’application.
- `--sample <PAGES>` : **Faire d’abord un essai** : seulement ce nombre de pages de chaque
  document, les premières, ou avec `--spread` des pages prises ici et là dans chaque document,
  comme les choisit **Essayer d’abord sur quelques pages**. Pour une tâche qui lit page par page
  (refusé pour un enregistrement). `kalamu-cli sample rest` lit ensuite le reste sans payer une
  seconde fois ces pages (voir plus bas).
- `--dry-run` : lire les fichiers, afficher leurs avertissements, ce que coûterait le traitement,
  modèle par modèle, et les fournisseurs qui attendent encore votre consentement, puis s’arrêter :
  aucun traitement n’est créé et rien n’est envoyé. Un projet marqué **Garder sur cet ordinateur**
  est refusé ici comme il le serait au lancement.
- `--text-of <TRAITEMENT>` : au lieu de fichiers, lire le texte d’un traitement terminé tel que
  vous l’avez corrigé, figé comme le fige **Utiliser ce texte dans un nouveau traitement** dans
  l’application : les corrections faites ensuite ne parviennent pas au nouveau traitement, et les
  fichiers ne sont pas relus. Pour une configuration dont la tâche lit du texte (une analyse, une
  correction, une traduction). `--setup <LIBELLÉ>` désigne le modèle d’une comparaison dont lire
  le texte, et `--source <FICHIER>` un seul fichier du traitement. Les résultats vont à côté des
  fichiers d’origine, sauf si la configuration ou `--out` désigne un dossier.

Une configuration enregistrée avec plusieurs modèles (une comparaison, faite dans **Nouveau
traitement** avec **Comparer avec un autre modèle** puis enregistrée, ou importée avec
`pipelines import`) les fait tous lire les mêmes fichiers : `--dry-run` donne le prix de chacun, le
consentement est demandé une fois pour tous les fournisseurs qu’elle nomme, et le plafond vaut pour
tout le traitement. Les fichiers de chaque modèle portent son libellé.

#### Un traitement sans configuration

`run` prend aussi directement les choix de **Nouveau traitement**, sans enregistrer d’abord de
configuration : `--task`, `--model`, `--prompt`, `--reasoning`, `--language`, `--pace` et
`--format`, comme `pipelines new` les prend ([plus bas](#creer-une-configuration-pipelines-new)), et
vérifiés de la même façon. Sans `--model`, le traitement part du modèle que **Nouveau traitement**
choisirait pour la tâche et ces fichiers, parmi ceux que vous pouvez employer (une clé enregistrée,
un modèle hors ligne téléchargé). Le traitement porte le nom du dossier, ou du premier fichier,
comme dans **Nouveau traitement** ; `--name` le change. `--model` répété fait lire les mêmes
fichiers à plusieurs modèles, comme **Comparer avec un autre modèle**. `--pipeline` et ces choix ne
se donnent pas ensemble.

```bash
kalamu-cli run --task text_extraction --prompt handwritten --language fr --dry-run scans
kalamu-cli run --model gemini-4-hydrogen --model gemini-4-carbon --prompt printed --out resultats scans
```

Une photo que vous avez tournée ou recadrée avec **Tourner ou recadrer…** dans **Nouveau
traitement** est lue telle que vous l’avez préparée : `run` applique ce que Kalamu a gardé pour
elle, comme l’application. Préparer une photo se fait dans l’application.

**Passer des fichiers selon le terminal.** Sous macOS et Linux, bash et zsh développent les motifs
comme `scans/*.pdf` avant de les transmettre à `kalamu-cli`. Sous Windows, PowerShell transmet le
motif tel quel aux programmes natifs ; donnez le dossier lui-même, les fichiers un par un, ou
développez-les d’abord :

```powershell
# PowerShell sous Windows
kalamu-cli run -p Lettres --out resultats scans
kalamu-cli run -p Lettres --out resultats (Get-Item scans\*.pdf).FullName
```

```bash
# bash ou zsh sous macOS et Linux
kalamu-cli run -p Lettres --out resultats scans/*.pdf
```

**Une configuration en mode économique.** `run` affiche l’estimation au prix du traitement par lots,
envoie les pages au service de traitement par lots du fournisseur, dit combien de morceaux il a
envoyés, et attend les réponses. Inutile de garder le terminal ouvert jusqu’à une journée :
<kbd>Ctrl</kbd>+<kbd>C</kbd> met en pause, et le lot reste chez le fournisseur.
`kalamu-cli resume <TRAITEMENT>` récupère ensuite ses réponses sans renvoyer ces pages (ou ouvrez
Kalamu, qui les récupère à son ouverture).

#### Les documents d’un projet (`run --project`)

`run --project <PROJET>` lit les documents d’un projet au lieu de fichiers, comme **Nouveau
traitement avec ceux-ci** avec les documents choisis sur la page **Projets** : le traitement est
créé pour le projet et lui est rattaché avant de démarrer, si bien que ses résultats apparaissent
sur la page de chaque document. Sans rien d’autre, tous les documents du projet sont lus ;
choisissez-en comme la page le permet :

- `--document <DOCUMENT>` : un document, par son titre, le nom de son fichier ou les premiers
  caractères de son identifiant ; répétez-le pour en donner plusieurs.
- `--collection <COLLECTION>` : les documents d’une collection. Le traitement est alors rattaché
  au projet dans cette collection, comme quand vous le lancez depuis la page de la collection.
- `--tag <ÉTIQUETTE>` : les documents qui portent cette étiquette, sans tenir compte des
  majuscules ; avec `--collection`, ceux de la collection qui la portent. Il ne se donne pas avec
  `--document`.

Chaque document est lu depuis son original, là où il a été ajouté, comme **Nouveau traitement**
lit des fichiers. Un document dont le fichier n’est plus là (`projects find-originals` le cherche)
et une vidéo YouTube (lancez-la par son lien) sont laissés de côté et nommés. Un projet marqué
**Garder sur cet ordinateur** est refusé pour tout travail qui enverrait ses documents ailleurs
(code `5`), quel que soit le consentement, `--dry-run` compris. `--project` remplace les fichiers,
`--text-of` et `--library`.

```bash
kalamu-cli run -p Lettres --project entretiens --collection "Carton 12" --dry-run
kalamu-cli run -p Lettres --project entretiens --document "Entretien 3" --document "Entretien 7" --out resultats
```

#### Un volume d’une bibliothèque numérique (`library`, `run --library`)

`kalamu-cli library <ADRESSE>` lit un manifeste IIIF, comme **Ajouter depuis une bibliothèque
numérique (IIIF)** dans **Nouveau traitement**, et dit ce qu’il contient : le titre du volume, ses
pages et leurs dimensions, ses droits et la description qu’il propose (une cote, une date…) ; pour
une collection, ses volumes et leurs adresses. Rien n’est téléchargé.

`run --library <ADRESSE>` lit le volume : ses pages sont téléchargées dans le dossier des données
de Kalamu (`libraries/`), quelques-unes à la fois et à environ 3 000 pixels sur leur grand côté,
dans ce que la bibliothèque permet, réunies en un seul document dans l’ordre du manifeste, chaque
page gardant sa vue et son libellé, puis lues par le traitement.

- `--pages <LISTE>` : seulement ces pages, par leur place dans le manifeste (`1-20,25`).
- `--many-pages` : plus de 300 pages ne sont téléchargées qu’avec cette option, ou avec votre
  réponse dans un terminal.
- Le document porte le titre du volume, ou `--name`.
- Les pages sont gardées dans le dossier des données de Kalamu : leurs résultats demandent un
  dossier de votre choix, `--out` ou une configuration qui enregistre dans un dossier.
- <kbd>Ctrl</kbd>+<kbd>C</kbd> arrête le téléchargement (code `130`) : les pages en cours se
  terminent, chaque page arrivée est gardée, et la même commande reprend à partir d’elles sans les
  redemander à la bibliothèque. `--dry-run` télécharge aussi les pages, puisque l’estimation les
  compte.

Seules des adresses publiques en `https://` sont demandées, jamais cet ordinateur ni le réseau
local. La bibliothèque voit l’adresse de votre ordinateur et ce que vous lisez, comme quand vous
visitez son site ; aucun de vos fichiers n’est envoyé. Vous restez responsable de l’usage de ces
images dans le respect des conditions de la bibliothèque.

```bash
kalamu-cli library https://iiif.example.org/manifest/ms-12.json
kalamu-cli run -p Lettres --library https://iiif.example.org/manifest/ms-12.json --pages 1-20 --out resultats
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
- `kalamu-cli retry <TRAITEMENT>` fait ce que fait **Relancer les pages en échec** : les segments
  en échec sont remis en file et le traitement est suivi jusqu’à sa fin, avec les options et les
  refus de `resume` (consentement, projet gardé sur cet ordinateur). Un traitement sans segment en
  échec est refusé (code `2`).

### Renommer et supprimer des traitements (`rename`, `delete`)

- `kalamu-cli rename <TRAITEMENT> <NOM>` donne un autre nom à un traitement, comme **Renommer**
  sur sa page. Les fichiers qu’il a écrits gardent leur nom.
- `kalamu-cli delete <TRAITEMENT>...` supprime un ou plusieurs traitements, tous ou aucun, comme
  **Supprimer** : leurs résultats quittent Kalamu, et un lot qui attend encore chez un
  fournisseur y est d’abord arrêté, pour ne pas être facturé. Les fichiers écrits restent sur le
  disque. Dans un terminal, la commande demande d’abord ; dans un script, ou avec `--json`,
  ajoutez `--yes` (`-y`), sinon rien n’est supprimé (code `2`).

Il n’y a pas de `cancel` : un traitement ne tourne que tant que le `kalamu-cli` qui l’a lancé le
suit, en tenant le dossier des données ; <kbd>Ctrl</kbd>+<kbd>C</kbd> sert donc à l’arrêter
([plus bas](#mettre-en-pause-un-traitement-en-cours)), et `delete` à s’en débarrasser.

### Le texte d’un traitement (`text`)

`kalamu-cli text <TRAITEMENT>` écrit le texte d’un traitement sur la sortie standard, comme
**Copier le texte** le copie dans la vérification : ce que contiennent ses fichiers `.txt`, vos
corrections et les noms des intervenants compris, avec les repères de page dans un document de
plusieurs pages. Rien n’est envoyé, aucun fichier n’est écrit. Avec plusieurs fichiers, chacun
est précédé de `==> nom <==`.

- `--source <FICHIER>` : un seul fichier du traitement, par son nom tel que `status` l’affiche.
- `--setup <LIBELLÉ>` : le modèle dont écrire le texte, dans un traitement qui en compare
  plusieurs (obligatoire alors).
- `--original` : le texte du fichier lui-même tel que Kalamu l’a lu, pour un fichier texte,
  Markdown, CSV ou Word, plutôt qu’un résultat.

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
défaut sur le dossier courant (`.`). `--source <FICHIER>` n’écrit qu’un fichier du traitement,
désigné par son nom tel que `status` l’affiche, sous le nom qu’il porte quand tout le traitement
est écrit.

Valeurs admises pour `<FORMAT>` : `txt`, `markdown`, `docx`, `json`, `srt`, `vtt`, `csv`, `xlsx`,
`searchable-pdf`, `alto` et `page-xml`. Les formats qui demandent la position des mots ou des blocs
(`searchable-pdf`, `alto`, `page-xml`) ne sont écrits que si le modèle du traitement a enregistré
ces positions, ou si le traitement corrige une extraction qui les a enregistrées, et `export`
refuse les formats qui ne conviennent pas à la tâche (comme des sous-titres pour une extraction de
texte).

Les fichiers portent les noms que l’application donne aux fichiers du traitement : le nom de la
source, le libellé du modèle quand le traitement en compare plusieurs, et la terminaison de la
tâche, par exemple `lettre.corrected.txt`, `lettre.analysis.csv` ou `lettre.translated.fr.docx`.
Deux sources dont les noms se rencontrent dans le dossier `--to` y sont numérotées, `scan` puis
`scan (2)`, et un fichier n’est jamais écrit à la place de sa source. `export` n’écrit que le
format demandé : pas de `provenance.json` à côté, et les fichiers du traitement restent tels
quels.

### Pour les logiciels d’analyse qualitative, et les pièces d’une table des matières (`qda`, `units`)

`kalamu-cli qda <TRAITEMENT> <FICHIER>` écrit une analyse dont les champs citent le texte pour
NVivo, MAXQDA ou ATLAS.ti, comme **Exporter comme projet REFI-QDA…** sous **Pour NVivo, MAXQDA ou
ATLAS.ti** sur la page du traitement : un seul fichier `.qdpx` (l’extension est ajoutée quand le
nom en a une autre), avec le texte de chaque document et chaque citation comme un passage codé
sous l’analyse, son champ et son thème, en indiquant que le modèle l’a proposé et si vous l’avez
vérifié. `--setup <LIBELLÉ>` désigne le modèle d’une comparaison quand plusieurs citent. Un
traitement d’une autre tâche, ou un modèle dont les champs ne citent rien, est refusé (code `2`).
Rien n’est envoyé. Le fichier du projet entier est `projects export qda`
([plus bas](#les-projets-projects)).

```bash
kalamu-cli qda 7b1e0d44 themes-entretiens.qdpx
```

`kalamu-cli units <TRAITEMENT>` liste les **Pièces** d’une table des matières, chaque article,
lettre ou pièce sous la forme de pages de son document, numérotées comme dans la liste de la
vérification, et fait ce que fait cette liste. `--source <FICHIER>` désigne le fichier du
traitement quand il en a lu plusieurs, `--setup <LIBELLÉ>` le modèle quand il en a comparé
plusieurs. Les pages s’écrivent comme Kalamu les lit, dans l’ordre de lecture, les moitiés de page
en anglais : `1, 3-5, 8 (left)` pour la gauche, `(right)` pour la droite. Rien n’est envoyé.

```bash
kalamu-cli units 5d0b9e13                         # les pièces, leurs pages, les pages qu’elles partagent
kalamu-cli units 5d0b9e13 seed                    # Créer les pièces à partir des entrées, une fois
kalamu-cli units 5d0b9e13 edit 3 --title "Lettre de Kankan" --pages "4-5"
kalamu-cli units 5d0b9e13 add --title "Avis" --pages 9
kalamu-cli units 5d0b9e13 join 4                  # la pièce 4 et celle qui la suit
kalamu-cli units 5d0b9e13 split 6 --at 2          # la pièce 6 garde ses deux premières pages
kalamu-cli units 5d0b9e13 delete 7
kalamu-cli units 5d0b9e13 export pieces --unit 3 --unit 4   # toutes les pièces sans --unit
```

- `seed` correspond à **Créer les pièces à partir des entrées** : une pièce par entrée de la table
  des matières corrigée, avec son titre, ses pages et ses champs ; les entrées qui n’ont pas pu
  être placées sont nommées. Cela ne se fait qu’une fois : ensuite, les pièces sont à vous, et
  corriger les entrées ne les modifie pas.
- `edit` correspond à **Corriger** (le titre, les pages, ou les deux), `add` à **Ajouter une
  pièce**, `join` à **Joindre à la suivante**, `split` à **Scinder**, la seconde pièce commençant
  après les pages que garde la première (`--at`), et `delete` à **Retirer**. Une pièce se désigne
  par son numéro dans la liste ou par les premiers caractères de son identifiant.
- `export` correspond à **Exporter** : les pages de chaque pièce en PDF dans le dossier, avec leur
  liste en tableur Excel, en CSV et en JSON (`<document> units.xlsx`…) ; les fichiers déjà
  présents sont gardés et les nouveaux numérotés. Seules les pièces d’un PDF sont découpées pour
  l’instant.

### Comparer des modèles, et les essais (`compare`, `sample`)

Ce que propose la page d’un traitement après un essai, et son **Comparer avec un autre modèle**,
se fait à partir d’un travail terminé, par le même code que l’application. Chaque nouveau
traitement reprend les modèles du traitement précédent tels qu’ils ont tourné : ce qu’ils ont lu
vient de ce que Kalamu a conservé, sans frais, et seul le nouveau modèle, ou les pages pas encore
lues, sont payés. Chaque commande donne d’abord son prix ; `--estimate` s’arrête là, sans rien créer
ni envoyer. Un projet marqué **Garder sur cet ordinateur** est refusé avant tout (code `5`), et un
fournisseur que vous n’avez pas accepté demande `--allow-send` (sinon code `4`). Le traitement créé
rejoint les projets où sont les documents du traitement précédent, puis il tourne et il est suivi
comme `run` le suit (<kbd>Ctrl</kbd>+<kbd>C</kbd> le met en pause ; `resume` le reprend). `--name` et
`--ceiling` s’emploient comme pour `run`.

```bash
kalamu-cli run -p Lettres --sample 3 --spread scans          # 3 pages de chaque document
kalamu-cli sample rest 3f2a91c0 --estimate                   # ce que coûte le reste, rien d’envoyé
kalamu-cli sample rest 3f2a91c0                              # toutes les pages, celles de l’essai conservées
kalamu-cli sample compare 3f2a91c0 --model gemini-4-carbon   # un autre modèle sur les pages de l’essai
kalamu-cli compare with 3f2a91c0 --model gemini-4-carbon --reasoning low
kalamu-cli compare scores 9b1c22e4                           # taux d’erreur, modèle par modèle
kalamu-cli compare diff 9b1c22e4 --file lettre.pdf --setup "Gemini 4 Hydrogen" --with "Gemini 4 Carbon"
```

- `sample rest <TRAITEMENT> [--setup <LIBELLÉ>]` : **Lancer le reste avec** l’un des modèles de
  l’essai (le seul, par défaut) : toutes les pages de ses documents, celles qu’il a lues reprises de
  ce que Kalamu a conservé. Le nouveau traitement s’appelle « … (every page) » : la ligne de
  commande nomme en anglais. Refusé pour un traitement qui n’est pas un essai.
- `sample compare <TRAITEMENT> --model <MODÈLE>` : un autre modèle sur les pages de l’essai, à côté
  de ses modèles et avec la même demande. Comme le propose d’abord la fenêtre de l’application,
  seuls les fichiers que vous avez corrigés ou marqués comme relus sont comparés s’il y en a ;
  `--all` les prend tous. Il s’appelle « … (compared) ».
- `compare with <TRAITEMENT> --model <MODÈLE>` : un traitement terminé comparé avec un autre modèle,
  ou avec le même autrement réglé : `--prompt` pour un autre prompt que celui du traitement,
  `--reasoning` pour un autre niveau de **Réflexion**. Par défaut, comme le propose d’abord la
  fenêtre de l’application, seuls les fichiers que vous avez corrigés ou marqués comme relus sont
  comparés (**Seulement les documents corrigés ou relus**) ; `--all` les prend tous, `--file
  <FICHIER>` (répété) ceux que vous nommez. Les corrections du traitement précédent sont figées au
  moment où la comparaison est créée et servent de référence : ses taux d’erreur sont mesurés par
  rapport à elles. Le même modèle avec la même demande est refusé : changez son prompt ou sa
  Réflexion.
- `projects compare <PROJET> <DOCUMENT>...` : si des documents choisis ensemble sur la page d’un
  projet peuvent être comparés, et à partir de quel traitement : ils doivent tous avoir été lus par
  un même traitement, avec une lecture préférée quand il y en a plusieurs (`projects prefer`). Avec
  `--model` (et `--prompt`, `--reasoning`), la comparaison est créée sur eux, comme avec
  `compare with`.
- `compare reviewed <TRAITEMENT>` : les fichiers d’un traitement que vous avez corrigés ou marqués
  comme relus, et combien de pages : ce par rapport à quoi une comparaison créée à partir de lui est
  évaluée.
- `compare scores <TRAITEMENT>` : les taux d’erreur sur les caractères et sur les mots (CER, WER)
  du traitement, modèle par modèle, sur tout le traitement et fichier par fichier, comme les montre
  la page du traitement, par rapport aux pages que vous avez corrigées ou marquées comme relues (pour
  une comparaison créée à partir d’un travail terminé, par rapport à la référence figée à sa
  création). `--file <FICHIER>` donne ceux d’un fichier, avec l’écart entre les modèles page par
  page, comme les **Scores** de la vérification. Pour le texte lu sur des pages et dans des
  enregistrements.
- `compare agreement <TRAITEMENT>` : à quel point les modèles d’une analyse s’accordent, champ par
  champ : pour un choix, la part des documents qui ont reçu la même réponse et le kappa de Cohen ;
  pour une liste, le recouvrement des éléments. Rien pour un traitement d’un seul modèle.
- `compare diff <TRAITEMENT> --setup <LIBELLÉ> --with <LIBELLÉ> [--file <FICHIER>]` : là où deux
  modèles d’un traitement lisent différemment un fichier, leurs textes tels que vous les avez
  corrigés comparés mot à mot, comme la vérification les met côte à côte. Ce que seul le premier lit
  est marqué `[-…-]`, ce que seul le second lit `{+…+}` ; les guillemets courbes et droits comptent
  pour les mêmes. `compare diff-files <GAUCHE> <DROITE>` fait de même pour deux fichiers texte à
  vous.
- `sample review <PROJET> --size <PAGES> [--seed <NOMBRE>]` : **Tirer au hasard** dans la liste à
  vérifier d’un projet : des pages que rien ne signale, gardées avec le projet pour la vérification
  et écrites dans la liste de `projects export review`. `--collection` ou `--document` (répété) ne
  tire que parmi ces documents. Le même **Numéro de tirage** tire les mêmes pages dans les mêmes
  documents : notez-le pour citer l’échantillon, ou donnez un numéro lu dans un manifeste pour les
  tirer de nouveau (six chiffres au plus). `--remove` retire le tirage (**Retirer le tirage**).

### Analyser un entretien, passer un projet au crible (`interview`, `projects screen`)

**Analyser cet entretien** et **Lesquels parlent de ma question ?** font leur traitement comme les
fenêtres de l’application le font : la configuration, la question, les formats et le nom viennent
du même code. Avec `--dry-run`, chacune ne donne que son prix, sans rien créer ; un projet marqué
**Garder sur cet ordinateur** est refusé avant tout (code `5`), un fournisseur que vous n’avez pas
accepté demande `--allow-send` (sinon code `4`), et `--ceiling`, `--name`, `--model` et
`--language` s’emploient comme pour `run`. Le traitement est suivi jusqu’à sa fin comme `run` le
suit.

```bash
kalamu-cli interview 3f2a91c0 --question "Comment les jeunes commerçants trouvent leurs premiers clients" --theme "Les tontines" --theme "L’aide de la famille"
kalamu-cli interview 3f2a91c0 --prompt interview_life_history --project entretiens --counter-reading
kalamu-cli projects screen entretiens --question "Ce que les commerçantes du marché ont demandé au conseil municipal"
kalamu-cli projects screen entretiens "Entretien 3" "Entretien 7" --question "Les conflits fonciers" --dry-run
```

- `interview <TRAITEMENT>` est **Analyser cet entretien** sur la transcription d’un traitement
  terminé, telle que vous l’avez corrigée, figée comme la fenêtre la fige (`--setup <LIBELLÉ>` pour
  un modèle d’une comparaison, `--source <FICHIER>` pour un seul fichier). `--question` est **Sur
  quoi porte votre recherche ?** ; `--theme`, répété, est **Vos propres thèmes ou votre guide
  d’entretien** ; `--counter-reading` est **Inclure une contre-lecture**. `--prompt` est
  l’**Approche d’analyse** (`interview`, `interview_emic`, `interview_interactional`,
  `interview_life_history`, `interview_focus_group`, `quasi_identifiers`) ou une description que
  vous avez gardée dans l’application, qui porte sa propre question. `--project` rattache le
  traitement à un projet, comme quand la fenêtre est ouverte depuis lui. Une transcription trop
  longue pour le modèle est refusée avant tout envoi : choisissez-en un autre avec `--model`.
- `projects screen <PROJET> [DOCUMENT]...` est **Lesquels de ces documents parlent de ma
  question ?** sur les documents nommés, ou sur tous ceux du projet : chacun est lu dans son texte
  tel que vous l’avez corrigé (la lecture que vous avez préférée). Un document sans texte encore,
  lu plusieurs fois sans lecture préférée, ou trop long pour le modèle est laissé de côté et nommé,
  comme la fenêtre le laisse de côté. `--question` est **Votre question de recherche**. Le
  traitement est rattaché au projet, et ses réponses filtrent les documents du projet dans
  l’application.

### Lister les modèles (`models`)

`kalamu-cli models` liste les modèles que Kalamu propose pour un nouveau travail, ceux du
catalogue et ceux des serveurs ajoutés dans **Paramètres › Ollama et autres serveurs**, avec l’identifiant du
fournisseur, l’identifiant du modèle, les tâches prises en charge et les niveaux de **Réflexion**
qu’il accepte (`reasoning: low medium high`). Filtrez par tâche avec `--task` : `text_extraction`,
`audio_transcription`, `analysis`, `contents`, `text_correction` ou `translation` (les traits
d’union comme `text-extraction` sont aussi acceptés) ; une étoile marque alors le niveau dont part
un traitement de cette tâche.

`--refresh` fait d’abord ce que fait **Chercher une liste de modèles à jour** dans
**Paramètres › Général** : il télécharge la liste des modèles depuis le dépôt de Kalamu sur GitHub,
la vérifie et la garde si elle est plus récente que celle en usage, pour l’application aussi. Rien
de ce qui est à vous n’est envoyé. Une liste qui ne passe pas les vérifications de Kalamu n’est
pas utilisée, et `models` le dit.

### Créer une configuration (`pipelines new`)

`pipelines new` enregistre une configuration à partir des choix que vous tapez, le fichier
qu’écrit **Enregistrer comme configuration** : l’application la propose aussi dans **Nouveau
traitement**, et `run --pipeline` la lance par son nom. L’OCR et la reconnaissance de l’écriture
manuscrite sont une seule tâche, `text_extraction` ; le prompt distingue l’imprimé du manuscrit.
Les prompts prêts à l’emploi sont `text_extraction.printed`, `text_extraction.newspaper` et
`text_extraction.handwritten`, et une configuration peut les désigner par leur dernier mot :

```bash
kalamu-cli models --task text_extraction
kalamu-cli pipelines new --name "Lettres (manuscrit)" --model gemini-4-hydrogen --prompt handwritten --reasoning low --language fr,ar --format txt,docx,page-xml --out resultats
kalamu-cli pipelines show "Lettres (manuscrit)"
kalamu-cli run -p "Lettres (manuscrit)" --name "Carton 12" scans/*.pdf
```

- `--name <NOM>` : le nom de la configuration, tel que `run --pipeline` le prend (sans tenir compte
  des majuscules).
- `--model <MODÈLE>` : un modèle tel que `models` le liste, par son identifiant seul, ou sous la
  forme `fournisseur/identifiant` quand deux fournisseurs ont le même. Un modèle que Kalamu ne
  propose plus est refusé, avec celui qui l’a remplacé. Redonnez `--model` pour chaque modèle à
  comparer, comme **Comparer avec un autre modèle** les ajoute dans **Nouveau traitement** : chacun
  lit les mêmes fichiers et écrit ses propres fichiers. Sans lui, la configuration part du modèle
  que **Nouveau traitement** choisirait pour la tâche.
- `--task <TÂCHE>` : nécessaire seulement quand le modèle fait plusieurs tâches et qu’aucun prompt
  ne dit laquelle.
- `--prompt <PROMPT>` : un prompt tel que `prompts` le liste, par son identifiant, son nom ou le
  dernier mot d’un prompt prêt à l’emploi (`handwritten` désigne celui de l’extraction de texte,
  avant celui de la correction) ; sinon celui de la tâche par défaut. Avec plusieurs modèles,
  donnez-le une fois pour tous, ou une fois par `--model`, dans le même ordre.
- `--reasoning <NIVEAU>` : la **Réflexion** de **Nouveau traitement**, parmi les niveaux que
  `models` liste pour ce modèle. Sans lui, le traitement part du niveau suggéré, comme dans
  l’application. Plus de réflexion coûte plus cher et prend plus de temps. Une fois pour tous les
  modèles, ou une fois par `--model`, comme `--prompt`.
- `--language <CODE>` : les langues des documents (`fr`, `ar`), répétées ou séparées par des
  virgules ; détectées sinon.
- `--pace <RYTHME>` : `fast`, ou `economy` (aussi `batch`) pour **Rapidité et prix › Moins cher**
  dans **Nouveau traitement** : toutes les pages partent ensemble vers le service de traitement par
  lots du fournisseur, à environ moitié prix, et les résultats peuvent prendre jusqu’à une journée.
  Refusé pour un modèle dont le fournisseur n’a pas de service de traitement par lots pour la tâche
  (un moteur hors ligne, par exemple). Rapide sinon.
- `--format <FORMAT>` : les formats à écrire (`txt`, `docx`, `page-xml`…), répétés ou séparés par
  des virgules ; sinon ceux que **Nouveau traitement** coche pour la tâche.
- `--out <DOSSIER>` : le dossier des résultats ; à côté des fichiers lus sinon. `run --out` le
  remplace toujours pour un lancement.
- `--replace` : remplacer la configuration déjà enregistrée sous ce nom ; sans lui, un nom déjà pris
  est refusé.

```bash
kalamu-cli pipelines new --name "Deux mains" --model gemini-4-hydrogen --model gemini-4-carbon --prompt handwritten --reasoning low --reasoning high
```

La configuration de chaque modèle est celle que **Nouveau traitement** ouvre pour lui : une
transcription demande les intervenants et leurs temps quand le modèle les donne, et une table des
matières est assemblée par le modèle le moins cher de son fournisseur. Un choix que le modèle ou la
tâche n’accepte pas (un niveau de **Réflexion** que le modèle n’a pas, un format que la tâche
n’écrit pas, le même modèle à qui l’on demande deux fois la même chose) est refusé avec ce qui
serait accepté, et rien n’est enregistré (code `2`). `kalamu-cli pipelines delete <NOM>` supprime une configuration enregistrée ; les
traitements faits avec elle gardent ce qu’ils ont lancé.

### Partager une configuration (`pipelines export`, `pipelines import`)

`pipelines export` écrit ce qu’écrit **Exporter « … » : modèles, réglages et prompts complets, pour
les citer ou les partager** dans **Nouveau traitement** : un fichier JSON qu’un autre Kalamu
importe, et la même fiche en Markdown à côté, pour une section méthodologique. Rien n’est envoyé.

```bash
kalamu-cli pipelines export "Lettres (HTR)" methodes/lettres-htr
kalamu-cli pipelines import lettres-htr.json
```

- `pipelines export <CONFIGURATION> <FICHIER>` : `.json` est ajouté au nom du fichier, et le
  Markdown va à côté sous le nom `<nom>.md`. Un fichier Markdown à vous qui s’y trouve déjà est
  gardé, et la fiche va dans `<nom> (2).md` ; une fiche que Kalamu y a écrite auparavant est
  remplacée. Un fichier JSON qui s’y trouve déjà n’est remplacé qu’avec `--replace`, comme la
  fenêtre d’enregistrement de l’application le demande d’abord.
- `pipelines import <FICHIER>` ajoute la configuration comme **Importer une configuration** : sous
  un nom encore libre (`Lettres (2)`), ses résultats écrits à côté des fichiers lus plutôt que dans
  le dossier de la personne qui l’a partagée, et avec les prompts qu’elle apporte. Un prompt
  identique à l’un des vôtres est repris tel quel ; tout autre devient un prompt à vous, de sorte
  qu’une importation ne change jamais vos prompts ni ceux prêts à l’emploi.

### Vos propres prompts (`prompts`)

`kalamu-cli prompts` liste les prompts de toutes les tâches, ou d’une seule avec `--task`, chacun
marqué `default`, `edited` ou `yours`, comme **Prompts** les marque dans l’application (**Par
défaut**, **Modifié**, **Le vôtre**). `kalamu-cli prompts show <PROMPT>` en affiche un en entier :
les instructions (le prompt système) et le message envoyé avec chaque page ; `--instructions`
n’affiche que les instructions, prêtes à modifier.

Pour écrire le vôtre, mettez ses instructions dans un fichier texte ou Markdown et enregistrez-le
sous un nom :

```bash
kalamu-cli prompts show handwritten --instructions > ma-main.md
# modifiez ma-main.md, puis :
kalamu-cli prompts new --name "Main de Dupuis" --task text_extraction --from ma-main.md --like handwritten
kalamu-cli pipelines new --name Journaux --model gemini-4-hydrogen --prompt "Main de Dupuis"
```

- `--name <NOM>` et `--task <TÂCHE>` : le nom du prompt, tel que `pipelines new --prompt` le
  prend, et la tâche à laquelle il sert.
- `--from <FICHIER>` : les instructions, envoyées comme prompt système ; elles peuvent utiliser
  `{languages}`. Passez `-` pour les lire sur l’entrée standard.
- `--like <PROMPT>` : le prompt dont partir, pour ce que le fichier ne remplace pas (le message
  envoyé avec chaque page, les champs d’une analyse) ; sinon celui de la tâche par défaut.
- `--request <FICHIER>` : un fichier avec le message envoyé avec chaque page, à la place de celui
  du prompt de départ.
- `--description <TEXTE>` : une ligne qui dit à quoi il sert, affichée dans **Prompts**.
- `--fields <FICHIER>` : pour une analyse ou une table des matières, ses champs, dans un fichier
  JSON tel que `prompts show --fields` l’écrit ; sinon ceux du prompt de départ.
- `--replace` : remplacer votre prompt de ce nom, pour l’améliorer et relancer la configuration.
  `prompts new` ne remplace pas un prompt prêt à l’emploi : modifiez-le avec `prompts edit`.

`prompts edit <PROMPT>` modifie un prompt comme **Prompts**, en gardant ce que vous ne nommez pas.
Un prompt prêt à l’emploi que vous modifiez devient votre version de celui-ci, marquée `edited`,
jusqu’à ce que vous le rétablissiez :

```bash
kalamu-cli prompts edit handwritten --from ma-main.md
kalamu-cli prompts show "Personnes et lieux" --fields > champs.json
# modifiez champs.json, puis :
kalamu-cli prompts edit "Personnes et lieux" --fields champs.json --question "Le commerce à Kankan"
```

- `--name <NOM>`, `--description <TEXTE>` : un nouveau nom, une nouvelle ligne qui dit à quoi il
  sert.
- `--from <FICHIER>`, `--request <FICHIER>` : de nouvelles instructions, un nouveau message envoyé
  avec chaque page.
- `--fields <FICHIER>` : les champs d’une analyse ou d’une table des matières, tels que
  `prompts show --fields` les écrit (le libellé, les instructions et le genre de chaque champ). Ils
  sont vérifiés comme **Prompts** les vérifie : une analyse demande au moins un champ, chacun avec
  un nom, et rien n’est enregistré sinon (code `2`).
- `--combine <FICHIER>` : pour une table des matières, les instructions qui rassemblent en entrées
  ce qui a été lu sur chaque page.
- `--question <TEXTE>`, `--themes <FICHIER>` : pour une analyse, le sujet de votre recherche et vos
  thèmes ou votre guide d’entretien, un par ligne, envoyés avec chaque document ; `""` ou un
  fichier vide pour aucun.

Les autres changements que **Prompts** propose :

- `prompts duplicate <PROMPT> --name <NOM>` : **Dupliquer**, une copie de n’importe quel prompt,
  que vous pouvez modifier.
- `prompts delete <PROMPT>` : **Supprimer** pour un prompt à vous, ce qui ne peut pas être annulé,
  ou **Rétablir la version par défaut** pour un prompt prêt à l’emploi que vous avez modifié. La
  question est posée d’abord dans un terminal ; dans un script, passez `--yes`. Une configuration
  enregistrée qui nommait un prompt que vous supprimez est signalée, car elle ne peut plus être
  lancée tant qu’elle n’en nomme pas un autre. Les traitements déjà lancés gardent le prompt
  qu’ils ont utilisé.
- `prompts export <PROMPT>... --to <FICHIER>` : **Exporter…**, les prompts nommés dans un fichier
  JSON à partager (`--replace` pour remplacer un fichier qui s’y trouve déjà).
- `prompts import <FICHIER>` : **Importer…**, chaque prompt du fichier ajouté comme l’un des vôtres,
  sans jamais en remplacer un que vous avez.

Un nom qui répond pour plusieurs tâches (`handwritten`) demande `--task`.

### Les chaînes de traitement (`workflows`)

Une chaîne de traitement lance des configurations l’une après l’autre sur les mêmes fichiers,
comme **Chaînes de traitement** dans l’application : extraire le texte, le vérifier, puis
l’analyser. `kalamu-cli workflows` liste celles qui sont enregistrées, chacune avec sa version et
ses étapes ; `workflows show <CHAÎNE>` affiche le modèle et le prompt de chaque étape, ce qu’elle
lit (les fichiers, ou le texte corrigé d’une étape précédente) et si elle attend votre
vérification.

Une chaîne se construit étape par étape à partir de configurations enregistrées, comme
l’éditeur de chaînes de l’application la construit, ou s’écrit dans un fichier : `workflows show
--json` en écrit un, que `workflows save` relit.

```bash
kalamu-cli workflows new "Lire et lister" --step "Lettres" --step "Personnes et lieux"
kalamu-cli workflows step set "Lire et lister" 1 --review
kalamu-cli workflows show "Lire et lister"
```

Chaque étape est une configuration enregistrée (`pipelines new` en crée une, à partir d’un prompt
et d’un modèle). Les règles de l’éditeur valent ici, décidées par le même code : une étape ajoutée
lit le dernier texte avant elle qu’elle sait lire (une analyse lit le texte de l’extraction, une
traduction la correction), et toute autre lit les fichiers. Chaque changement est vérifié comme
**Enregistrer** le vérifie et enregistré comme version suivante de la chaîne ; les exécutions déjà
lancées gardent les étapes de leur lancement.

- `workflows new <NOM> --step <CONFIGURATION>...` : **Nouvelle chaîne**, un `--step` par étape,
  dans l’ordre. Un nom déjà pris est refusé : changez plutôt les étapes de cette chaîne.
- `workflows step add <CHAÎNE> <CONFIGURATION>` : **Ajouter une étape**, en dernier.
- `workflows step move <CHAÎNE> <ÉTAPE> --to <N>` : **Monter l’étape *n*** et **Descendre l’étape
  *n***, à n’importe quelle place. Ce que lit chaque étape suit l’étape qu’elle lisait ; une étape
  qui lirait alors une étape placée après elle lit les fichiers.
- `workflows step remove <CHAÎNE> <ÉTAPE>` : **Retirer l’étape *n*** ; une étape qui la lisait lit
  les fichiers. Une chaîne garde au moins une étape : supprimez-la avec `workflows delete`.
- `workflows step set <CHAÎNE> <ÉTAPE>` change une étape :
  - `--reads files` ou `--reads <N>` : **Porte sur**, les fichiers ou le texte d’une étape
    précédente, parmi ce que l’éditeur propose (les champs d’une analyse ne sont pas un texte
    qu’une autre étape lit, et une table des matières ne lit que des numérisations).
  - `--review` ou `--no-review` : **Me laisser vérifier les résultats avant de continuer**, pour
    une étape qu’une étape suivante lit.
  - `--prompt <PROMPT>` : **Prompt**, un autre prompt de la tâche de l’étape, pour une étape d’un
    seul modèle qui en prend un. Une étape qui porte encore le nom de son prompt prend le nom du
    nouveau.
  - `--language <CODE>` : **Traduire en** pour une traduction, ou la langue des documents pour un
    modèle qui ne la détecte pas (Tesseract).

Les étapes sont numérotées à partir de 1, comme `workflows show` les numérote. Ce que l’éditeur ne
proposerait pas est refusé avec la raison, et rien n’est enregistré. Avec `--json`, chaque
changement écrit `workflow_saved` avec la chaîne et, pour chaque étape, ce qu’elle peut lire
(`inputs`) et si une étape suivante la lit (`read`) :

```json
{"event":"workflow_saved","workflow":{"id":"workflow-…","name":"Lire et lister","version":2,"steps":[…],"updated_at":1797434084},"steps":[{"inputs":[{"kind":"sources"}],"read":true},{"inputs":[{"kind":"sources"},{"kind":"step","step":0}],"read":false}]}
```

Une chaîne écrite dans un fichier :

```bash
kalamu-cli --json workflows show "Lire et lister" > lire-et-lister.json
# modifiez lire-et-lister.json (le modèle, le prompt, l’entrée ou la vérification d’une étape), puis :
kalamu-cli workflows save lire-et-lister.json --replace
```

- `workflows save <FICHIER>` enregistre une chaîne à partir d’un fichier JSON (`-` pour l’entrée
  standard) : vérifiée comme l’application la vérifie (un nom, un modèle pour chaque étape, une
  étape qui lit du texte lit une étape précédente, une traduction a sa langue), et ses modèles et
  ses prompts doivent être de ceux que Kalamu connaît. L’enregistrer sous le nom d’une chaîne déjà
  enregistrée en fait la version suivante, seulement avec `--replace` ; les exécutions déjà lancées
  gardent les étapes et les prompts de leur lancement.
- `workflows duplicate <CHAÎNE> --name <NOM>` : **Dupliquer**, une copie qui est sa propre première
  version, numérotée quand le nom est déjà pris.
- `workflows delete <CHAÎNE>` : **Supprimer** ; ses exécutions et leurs traitements sont gardés. La
  question est posée d’abord dans un terminal ; dans un script, passez `--yes`.
- `workflows export <CHAÎNE> <FICHIER>` : **Exporter**, le JSON qu’un autre Kalamu importe et le
  Markdown à côté, écrits comme `pipelines export` les écrit.
- `workflows import <FICHIER>` : **Importer une chaîne**, sous un nom encore libre, avec ses
  prompts, sans les dossiers de résultats de la personne qui l’a partagée.

### Les exécutions d’une chaîne (`runs`)

`runs start` exécute une chaîne enregistrée sur des fichiers, comme **Exécuter sur des fichiers**
puis **Lancer**, et la suit jusqu’à ce que plus rien ne tourne seul : toutes les étapes terminées,
ou une étape qui vous attend.

```bash
kalamu-cli runs start "Lire et lister" scans --name "Carton 12" --out resultats
kalamu-cli runs                                   # les exécutions, les plus récentes d’abord
kalamu-cli runs show 7c41e2d9                     # l’état et le traitement de chaque étape
kalamu-cli text 5d0b9e13 > etape1.txt             # vérifier le texte de l’étape 1 (ou dans l’application)
kalamu-cli runs approve 7c41e2d9 1                # Continuer : les étapes suivantes le lisent
```

- `runs start <CHAÎNE> <FICHIER>...` : les fichiers ou dossiers, lus comme `run` les lit, pour la
  première étape qui lit les fichiers. `--name` nomme l’exécution et le traitement de chaque étape
  (`Carton 12 · Extraire`) ; `--out <DOSSIER>` y écrit les résultats de toutes les étapes. Chaque
  étape est un traitement comme un autre : `jobs` le liste, `text` et `export` le lisent.
- `runs start <CHAÎNE> --project <PROJET>` : les documents d’un projet au lieu de fichiers, choisis
  avec `--document`, `--collection` et `--tag` comme pour
  [`run --project`](#les-documents-dun-projet-run---project), comme les lance **Exécuter une
  chaîne** depuis la page **Projets** : le traitement de chaque étape est rattaché au projet (dans
  la collection choisie) quand il démarre, y compris quand `runs approve` ou `runs resume` le
  lance.
- Une étape réglée sur **Me laisser vérifier les résultats avant de continuer** arrête l’exécution
  (code `9`) : vérifiez et corrigez ses résultats, dans l’application ou avec `text`, puis
  `runs approve <EXÉCUTION> <ÉTAPE>` (**Continuer**). Une étape dont des pages n’ont pas pu être
  lues l’arrête aussi (code `6`) : `retry <TRAITEMENT>` les relit, ou `runs approve` continue avec
  ce qui a été lu (**Continuer avec ce qui a été lu**). Les étapes sont numérotées à partir de 1,
  comme `runs show` les numérote.
- `runs resume <EXÉCUTION>` : reprend une exécution là où elle s’est arrêtée, une étape mise en
  pause à son plafond (code `7`) ou par <kbd>Ctrl</kbd>+<kbd>C</kbd>, ou une exécution dont le
  terminal a été fermé : les traitements des étapes dont l’entrée est prête sont créés, comme
  l’application les crée à son ouverture, et chaque traitement d’étape en pause, interrompu ou pas
  encore lancé repart, sans renvoyer ce qui a déjà été lu. `--ceiling <USD>` donne à ces
  traitements un nouveau plafond.
- `runs show --job <TRAITEMENT>` : l’exécution et l’étape dont fait partie un traitement.
- `runs cancel <EXÉCUTION>` : **Arrêter l’exécution**, aucune autre étape ne démarre et ce qui a été
  lu est gardé ; `runs delete <EXÉCUTION>` : **Retirer de cette liste**, ses traitements et leurs
  résultats sont gardés. Les deux posent la question d’abord dans un terminal ; dans un script,
  passez `--yes`.

Le traitement d’une étape ne tourne que tant que `kalamu-cli` suit l’exécution : `runs start`,
`runs approve` et `runs resume` restent donc jusqu’à ce que l’exécution se termine ou vous attende.
Le consentement est demandé pour chaque fournisseur auquel les étapes envoient avant le lancement,
et avant `approve` ou `resume` pour les étapes qu’ils peuvent lancer ; un projet marqué **Garder
sur cet ordinateur** est refusé (code `5`) ; les limites de **Paramètres › Dépenses** s’appliquent
au traitement de chaque étape ; <kbd>Ctrl</kbd>+<kbd>C</kbd> met en pause les étapes en cours
(code `130`).

### Les projets (`projects`)

`kalamu-cli projects` organise les projets de la page **Projets**, avec le même code : ce que vous
faites ici apparaît dans l’application, et inversement. Organiser n’appelle jamais un modèle :
aucune de ces commandes n’envoie quoi que ce soit ni ne coûte quoi que ce soit. Un projet, un
document, une collection ou un mémo se désigne par son nom (majuscules ou non), un document aussi
par le nom de son fichier, ou par les premiers caractères de son identifiant, tels que
`projects show` les affiche.

```bash
kalamu-cli projects                                  # lister les projets (--archived pour tous)
kalamu-cli projects new "Entretiens" --description "Bamako, 2024"
kalamu-cli projects show entretiens                  # collections, étiquettes, documents, traitements
kalamu-cli projects update entretiens --name "Entretiens de Bamako"
kalamu-cli projects archive entretiens               # et `restore` pour le lister à nouveau
kalamu-cli projects keep entretiens                  # Garder sur cet ordinateur ; `lift-lock` lève le verrou
kalamu-cli projects delete entretiens                # les traitements, les résultats et vos fichiers restent
```

- `keep` fait ce que fait **Garder sur cet ordinateur** : dès lors, les documents du projet ne sont
  lus que par des moteurs installés sur cet ordinateur, et `run` comme `resume` refusent tout
  travail qui les enverrait ailleurs (code de sortie `5`), y compris pour les traitements déjà
  rattachés au projet. Rien n’est envoyé ni relu ; le fichier `provenance.json` des résultats déjà
  écrits est réécrit pour le dire. `lift-lock` correspond à **Lever le verrou**.
- `delete` supprime le projet et la façon dont il rangeait ses documents. Les fichiers d’origine
  que Kalamu avait copiés dans son dossier des données à l’ouverture d’un fichier de projet sont
  supprimés avec lui ; les fichiers gardés ailleurs ne sont jamais touchés.

**Documents, collections et étiquettes.**

```bash
kalamu-cli projects add entretiens enregistrements/*.m4a --collection "Première visite"
kalamu-cli projects document entretiens "Entretien 3"    # sa description et tous ses résultats
kalamu-cli projects rename-document entretiens ent3.m4a "Entretien 3"
kalamu-cli projects merge-documents entretiens ent3-copie.m4a "Entretien 3"
kalamu-cli projects delete-documents entretiens ent3-copie.m4a
kalamu-cli projects collections entretiens new "Première visite"   # aussi rename, delete, add, remove
kalamu-cli projects tag entretiens "Kankan" "Entretien 3" "Entretien 4"
kalamu-cli projects untag entretiens "Kankan" "Entretien 4"
kalamu-cli projects rename-tag entretiens kankan "Kankan (Guinée)"
```

**Rattacher des traitements à des documents.** Un traitement lancé avec `run` n’est dans aucun
projet tant qu’il n’y est pas rattaché, comme le fait **Ajouter un traitement existant** dans
l’application :

```bash
kalamu-cli projects link entretiens 3f2a91c0 7b1e0d44     # chaque fichier à son document, ou à un nouveau
kalamu-cli projects attach entretiens 3f2a91c0 --plan     # montrer ce qui serait rattaché, sans rien rattacher
kalamu-cli projects attach entretiens 3f2a91c0 --choose ent3.m4a="Entretien 3" --choose ent9.m4a=skip
kalamu-cli projects detach entretiens "Entretien 3" 3f2a91c0
kalamu-cli projects prefer entretiens "Entretien 3" --task audio_transcription --job 3f2a91c0
kalamu-cli projects prefer entretiens "Entretien 3" --task audio_transcription --none
```

`link` rattache tous les traitements nommés, ou aucun. `attach` suit, pour chaque fichier, ce que
Kalamu propose (le document ajouté avec ce même fichier, celui dont vient son texte, ou le même
fichier au même endroit, sinon un nouveau document) ; `--choose FICHIER=DOCUMENT`, `FICHIER=new`
ou `FICHIER=skip` change le choix pour un fichier. `prefer` choisit le résultat par lequel un
document est lu pour une tâche, avec `--setup` quand le traitement a fait tourner plusieurs
modèles.

**Un projet en un seul fichier.** `save` écrit le projet dans un fichier, comme **Enregistrer dans
un fichier…**, avec `--with-originals` pour y mettre les numérisations et les enregistrements ;
`--plan` dit seulement ce qu’il contiendrait. `open` ouvre un tel fichier comme un nouveau projet,
comme **Ouvrir un fichier de projet…** ; `open --check` se contente de le vérifier, et se termine
avec le code de sortie `1` si le fichier est abîmé. Les deux sont refusés, avant toute écriture,
quand le disque manque de place.

```bash
kalamu-cli projects save entretiens entretiens.kalamu --with-originals
kalamu-cli projects open entretiens.kalamu --check
kalamu-cli projects open entretiens.kalamu
kalamu-cli projects find-originals entretiens D:/terrain --relink
```

`find-originals` fait ce que fait **Retrouver les fichiers…** : il cherche dans un dossier et ses
sous-dossiers les fichiers d’origine manquants d’après leur contenu, quel que soit leur nom, et
liste ce qu’il a trouvé ; `--relink` fait ensuite pointer les documents et les traitements du
projet vers eux. Rien n’est déplacé, copié ni modifié dans le dossier.

**Mémos.**

```bash
kalamu-cli projects memos entretiens                                      # les lister
kalamu-cli projects memos entretiens new --title "Cadre" --from note.md --document "Entretien 3"
kalamu-cli projects memos entretiens new --from note.md --theme "Réseaux marchands"
kalamu-cli projects memos entretiens new --memo 5c0a --from note.md       # remplacer le texte d’un mémo
kalamu-cli projects memos entretiens delete cadre
kalamu-cli projects memos entretiens export memos.md                      # comme Exporter les mémos (.md)…
```

`--from -` lit le mémo sur l’entrée standard. Un mémo sur une citation s’écrit dans l’application.

**Exports.** Chacun écrit le fichier nommé et, à côté, le même tableau en `.xlsx` et en `.csv`,
comme le fait l’application : un classeur ou un CSV à vous qui s’y trouve déjà n’est jamais
remplacé, et le tableau prend alors le premier nom libre (`nom (2).csv`).

```bash
kalamu-cli projects export descriptions entretiens inventaire.json --collection "Première visite"
kalamu-cli projects export descriptions entretiens inventaire.json --profile "Liste d’archives"
kalamu-cli projects export answers entretiens 7b1e0d44 tri.xlsx
kalamu-cli projects export review entretiens verification.json
```

- `descriptions` : **Exporter les descriptions**, chaque élément avec sa provenance, ou les
  colonnes d’un profil d’export (`--profile`, créé dans l’application ou avec
  [`profiles`](#les-profils-dexport-profiles)).
- `answers` : les réponses d’une analyse, une ligne par document, avec vos étiquettes (`--setup`
  quand le traitement a fait tourner plusieurs modèles).
- `review` : la liste de vérification du projet, d’une collection (`--collection`) ou de documents
  (`--document`, répété) : ce qui vous attend, l’échantillon et ce que vous avez écarté, avec vos
  décisions.

`projects export qda` écrit le projet entier pour NVivo, MAXQDA ou ATLAS.ti, comme **Exporter le
projet (.qdpx)…** dans l’onglet **Thèmes** : un seul fichier REFI-QDA (`.qdpx` est ajouté quand le
nom a une autre extension), avec le texte de chaque document, ses citations codées sous les
libellés du dictionnaire, sa description en variables, vos mémos, et ses collections et
étiquettes en ensembles. Il est écrit d’un seul tenant, remplace un fichier de ce nom, et il est
refusé avant toute écriture quand le disque manque de place. Rien n’est envoyé.

```bash
kalamu-cli projects export qda entretiens entretiens.qdpx
```

### Les profils d’export (`profiles`)

Un profil d’export, ce sont les colonnes qu’écrit **Exporter les descriptions**, dans votre ordre
et sous vos intitulés, enregistrées dans la fenêtre **Exporter les descriptions** de
l’application et gardées pour tous les projets. `kalamu-cli profiles` se sert des mêmes profils :
un profil créé ici est proposé dans l’application, et inversement. `projects export descriptions
--profile` écrit avec l’un d’eux.

```bash
kalamu-cli profiles                                   # les lister
kalamu-cli profiles new "Liste d’archives" --from dublin-core   # ou --from every (par défaut)
kalamu-cli profiles show "Liste d’archives" --json > liste.json # le profil dans un fichier
kalamu-cli profiles check liste.json                  # ce qui l’empêche d’être enregistré, s’il y a lieu
kalamu-cli profiles save liste.json --replace         # le réenregistrer par-dessus lui-même
kalamu-cli profiles fields entretiens                 # les champs auxquels les analyses d’un projet ont répondu
kalamu-cli profiles duplicate "Liste d’archives" --name "Import Omeka"
kalamu-cli profiles share "Liste d’archives" liste-archives --fixed-texts
kalamu-cli profiles import liste-archives.json
kalamu-cli profiles delete "Import Omeka"
```

- `new` crée un profil à partir des colonnes de départ d’un nouveau profil, comme **Nouveau
  profil** : **À partir de toutes les colonnes** (`--from every`) ou **À partir des termes Dublin
  Core** (`--from dublin-core`), et l’enregistre. Un nom déjà pris demande `--replace`.
- `show --json` écrit le profil lui-même ; modifiez ses colonnes dans un éditeur de texte, puis
  réenregistrez-le avec `save` (`--replace` pour l’enregistrer à la place du profil de même nom ou
  de même identifiant, `-` pour lire l’entrée standard). `save` accepte aussi un fichier partagé,
  et un profil écrit à la main n’a pas besoin d’`id`. Chaque colonne a un `heading` (son intitulé)
  et une `value` : `{"kind": "title"}`, `{"kind": "part", "field": "creator"}`,
  `{"kind": "fixed", "text": "Fonds Diallo"}`, `{"kind": "text", "task": "text_extraction"}`,
  `{"kind": "answer", "key": "people"}`, `{"kind": "labelled", "key": "people"}` (avec les
  libellés du dictionnaire) et les autres que propose l’application. `list_separator`, `missing`
  et `join_lines` correspondent à **Entre les éléments d’une liste**, **Texte d’une cellule vide**
  et **Remplacer les retours à la ligne d’une valeur par une espace**.
- `check` et `save` refusent un profil comme le fait **Enregistrer le profil** (pas de nom, pas de
  colonne, un intitulé manquant ou en double, une valeur que Kalamu ne peut pas donner), en
  nommant la colonne en cause (code `2`).
- `fields` liste, par clé, les champs auxquels les analyses du projet ont répondu : ce que nomme
  une colonne `answer` ou `labelled`.
- `share` correspond à **Partager…** : un fichier qu’un autre Kalamu importe (`.json` est ajouté),
  ses textes fixes laissés vides sauf avec `--fixed-texts`, car ils peuvent être propres à un
  projet ; un fichier déjà présent demande `--replace`. `import` correspond à **Importer un
  profil…**, sous un nom encore libre. `delete` demande d’abord confirmation dans un terminal, et
  il lui faut `--yes` dans un script ; les fichiers déjà exportés restent tels quels.

### Chercher dans un projet (`projects search`, `meaning`, `themes`)

Ces commandes font ce que font les onglets **Recherche** et **Thèmes** d’un projet, avec le même
code, sur le même index et les mêmes vecteurs : une recherche faite ici donne les mêmes passages
dans l’application.

**Chercher par les mots.** `projects search` trouve chaque passage qui contient vos mots, dans le
texte tel que vous l’avez corrigé ; les majuscules, les accents et les signes vocaliques de l’arabe
sont ignorés. Rien n’est envoyé : la recherche se fait sur cet ordinateur.

```bash
kalamu-cli projects search entretiens "prière du vendredi"
kalamu-cli projects search entretiens Kankan marché --mode near --near 5
kalamu-cli projects search entretiens "mission catholique" OR "mission protestante" --collection "Première visite"
kalamu-cli projects search entretiens imam --task analysis --generated --review not-reviewed --all-results
kalamu-cli projects prepare-search entretiens        # préparer le texte avant la première recherche
kalamu-cli projects rebuild-search-index             # Préparer à nouveau le texte, à partir de vos résultats
```

- `--mode` correspond à **Trouver** : `phrase` (**L’expression exacte**, par défaut), `all-words`
  (**Tous ces mots**) ou `near` (**Ces mots proches les uns des autres**, au plus `--near` mots
  d’écart).
- `--collection`, `--tag`, `--task` et `--review` (`any`, `reviewed`, `not-reviewed`) limitent ce
  qui est cherché ; `--all-results` cherche dans **Tous les résultats** plutôt que dans **Le
  résultat retenu, s’il y en a un** ; `--generated` correspond à **Chercher aussi ce que les modèles
  en ont écrit : analyses et tables des matières**.
- Chaque occurrence est listée sous son document et son résultat ; une ligne de bilan dit combien
  de documents ont été parcourus et combien n’ont encore rien de lu, pour que ne rien trouver ne
  soit pas pris pour une absence.
- `rebuild-search-index` correspond à **Préparer à nouveau le texte** : la copie du texte que garde
  la recherche est vidée, puis refaite à partir de vos résultats et de vos corrections à la
  recherche suivante ; rien n’est perdu.

**Chercher par le sens.** `projects meaning` reprend les réglages et la recherche de **Chercher
par** › **Sens**. Un modèle transforme une fois chaque passage du projet en nombres, quand vous le
préparez, puis chaque question que vous posez. Avec le modèle d’une entreprise ou d’un serveur sur
le réseau, le texte du projet, puis chaque question, y sont envoyés : voir *Envoyer vos fichiers*
plus bas.

```bash
kalamu-cli projects meaning entretiens                                   # les modèles, celui choisi, ce que coûte la préparation
kalamu-cli projects meaning entretiens choose openai/text-embedding-3-small   # rien n’est envoyé
kalamu-cli projects meaning entretiens prepare --allow-send              # Préparer le texte, suivi jusqu’au bout
kalamu-cli projects meaning entretiens ask "disputes sur qui dirige la prière" --allow-send
kalamu-cli projects meaning entretiens ask "qui dirige la prière" --answer-with gemini/gemini-4-hydrogen --estimate
kalamu-cli projects meaning entretiens ask "qui dirige la prière" --answer-with gemini/gemini-4-hydrogen --allow-send
kalamu-cli projects meaning entretiens neighbours "Entretien 3"           # les documents les plus proches d’un document
kalamu-cli projects meaning entretiens remove openai/text-embedding-3-small --yes
```

- `prepare` correspond à **Préparer le texte** (ou **Mettre à jour**, **Reprendre**) : la commande
  transforme ce qui n’est pas encore préparé et suit la préparation jusqu’au bout.
  <kbd>Ctrl</kbd>+<kbd>C</kbd> fait **Pause** après le lot en cours (code `130`), une seconde fois
  **Annuler** ; dans les deux cas ce qui a été transformé est gardé, et `prepare` repart de là.
- `ask` accepte les filtres de `search` (`--collection`, `--tag`, `--task`, `--review`,
  `--all-results`). `--answer-with MODÈLE` fait ensuite **Écrire une réponse à partir de ces
  passages** avec ce modèle : d’abord l’estimation, puis la réponse, chaque phrase avec les passages
  sur lesquels elle s’appuie ; seul ce que Kalamu a pu vérifier mot pour mot est affiché.
  `--estimate` s’arrête après l’estimation.
- `remove` correspond à **Supprimer** : les nombres qu’un modèle a faits du projet sont effacés ;
  préparer à nouveau le texte avec ce modèle l’enverrait à nouveau. La commande demande d’abord, ou
  accepte `--yes`.
- La carte des documents est un écran : elle reste dans l’application.

**Le consentement pour la recherche par le sens.** L’application demande une fois par projet avant
d’envoyer son texte (**J’accepte de l’envoyer**) et garde votre réponse. `kalamu-cli` ne la garde
jamais : `--allow-send` (ou un `y` dans un terminal) vaut pour ce lancement seulement, et le
lancement suivant redemande, sauf si vous avez accepté dans l’application. Un modèle sur cet
ordinateur ne demande aucun consentement. Un projet gardé sur cet ordinateur refuse tout modèle qui
enverrait son texte, quoi que vous ayez accepté (code `5`).

**Les thèmes entre entretiens.** `projects themes` liste la matrice de l’onglet **Thèmes** : chaque
thème avec les entretiens qui l’abordent et ses citations, puis les thèmes du guide absents de
certains entretiens.

```bash
kalamu-cli projects themes entretiens
kalamu-cli projects themes entretiens export-matrix matrice.xlsx          # Exporter la matrice…
kalamu-cli projects themes entretiens export-quotations commerce.xlsx --theme "Réseaux marchands"
kalamu-cli projects themes entretiens synthesise "Réseaux marchands" --model gemini/gemini-4-hydrogen --estimate
kalamu-cli projects themes entretiens synthesise "Réseaux marchands" --model gemini/gemini-4-hydrogen --counter-reading --allow-send
kalamu-cli projects themes entretiens next-interview --model gemini/gemini-4-hydrogen \
    --question "Comment le commerce a-t-il changé ?" --guide guide.txt --lead "les caravanes" --allow-send
```

- `export-matrix` et `export-quotations` écrivent un classeur avec un CSV à côté, comme **Exporter
  la matrice…** et **Exporter les citations…** (`--theme` pour celles d’un seul thème).
- `synthesise` correspond à **Synthétiser entre entretiens…** puis **Générer la synthèse
  vérifiée** : toutes les citations du thème sont envoyées au modèle, qui écrit une synthèse dont
  Kalamu vérifie les citations mot pour mot. `--counter-reading` correspond à **Comparer les
  tensions et contre-exemples (contre-lecture)**.
- `next-interview` correspond à **Préparer le prochain entretien…** puis **Générer la note de
  préparation** : les thèmes abordés, les thèmes du guide qu’aucun entretien n’a soulevés, et ce
  que vous ajoutez (`--question`, **Question de recherche (facultatif)** ; `--guide FICHIER`,
  **Guide d’entretien (un thème par ligne)**, `-` pour l’entrée standard ; `--lead`, répété,
  **Pistes ou notes de terrain (une par ligne)**).
- Les deux affichent d’abord leur estimation (`--estimate` s’arrête là), sont refusées pour un
  projet gardé sur cet ordinateur sauf si le modèle s’y trouve (code `5`), demandent votre
  consentement pour envoyer au fournisseur du modèle (`--allow-send` pour ce lancement, sinon code
  `4`), s’arrêtent à **Arrêter tout travail dans un mois à ($US)**, et sont gardées : demander à
  nouveau la même chose affiche la même réponse sans frais. `--language` indique la langue dans
  laquelle écrire. Sans lui, la réponse est écrite dans la langue où l’application l’écrit, sa
  **Langue de l’interface** (**Paramètres › Général**) : English ou Français, et pour **Celle du
  système**, la première des langues de cet ordinateur que Kalamu connaît, sinon l’anglais. La
  même synthèse ou la même note demandée dans l’application et ici n’est donc payée qu’une fois.

### Descriptions, dictionnaire et pseudonymes (`projects describe`, `references`, `dictionary`, `pseudonyms`)

Ces commandes font ce que font dans l’application la **Description archivistique et de terrain**
d’un document, **Remplir les descriptions depuis Zotero**, le **Dictionnaire** d’un projet et ses
**Pseudonymes**, avec le même code. Seule `dictionary propose` envoie quelque chose ; tout le reste
reste sur cet ordinateur et ne coûte rien.

**La description d’un document.** `projects describe` affiche la description d’un document, ou,
avec `--shared`, les parties que partagent les documents du projet (**Commune à ses documents**).
`--set PARTIE=VALEUR` écrit une partie et `--clear PARTIE` en vide une, chacune répétable ; les
autres parties restent telles quelles. Le `provenance.json` des résultats déjà écrits est réécrit,
comme le fait **Enregistrer la description**.

```bash
kalamu-cli projects describe entretiens "Entretien 3"                          # l’afficher
kalamu-cli projects describe entretiens "Entretien 3" --set site=Kankan --set interview_number=3
kalamu-cli projects describe entretiens "Entretien 3" --clear interpreter
kalamu-cli projects describe entretiens --shared --set repository="Archives nationales"
```

Les parties portent des noms anglais, dans l’ordre de l’application : `repository` (**Dépôt**),
`fonds` (**Fonds ou collection**), `series` (**Série**), `file` (**Carton ou dossier**),
`shelfmark` (**Cote**), `creator` (**Auteur ou producteur**), `date` (**Date**), `url` (**Adresse
web**), `citation` (**Référence à citer**), `rights` (**Droits**), `interlocutor` (**Interlocuteur
(ou pseudonyme)**), `interlocutor_role` (**Position sociale ou rôle**), `site` (**Lieu
d’enquête**), `setting` (**Cadre et conditions**), `interview_languages` (**Langues parlées**),
`interpreter` (**Interprète**), `consent` (**Consentement et accès**) et `interview_number`
(**Numéro d’entretien**).

**Des descriptions depuis une bibliographie.** `projects references` correspond à **Remplir les
descriptions depuis Zotero** : un fichier BibTeX, RIS ou CSL JSON exporté de Zotero est lu sur cet
ordinateur et rapproché des documents du projet, par le nom de fichier d’une pièce jointe, puis par
le titre. Rien n’est envoyé.

```bash
kalamu-cli projects references entretiens read zotero.bib                       # ce qui changerait ; rien n’est écrit
kalamu-cli projects references entretiens fill zotero.bib --undo-file rempli.json
kalamu-cli projects references entretiens fill zotero.bib --undo-file rempli.json --document "Entretien 3"
kalamu-cli projects references entretiens unfill rempli.json                    # Revenir en arrière
```

- `read` liste chaque correspondance avec ce qu’elle remplirait, partie par partie (une partie que
  vous avez déjà écrite est **Gardé, c’est le vôtre**), puis les documents qui vont avec plusieurs
  références (décrivez-les un par un), les documents et les références restés seuls, et les entrées
  illisibles. Rien n’est écrit.
- `fill` remplit chaque correspondance qui change quelque chose, ou seulement celles des documents
  nommés avec `--document`, comme les correspondances cochées de **Remplir N descriptions** : une
  partie qu’un document a déjà n’est jamais remplacée, et son titre seulement tant qu’il est encore
  le nom que Kalamu lui a donné. Ce qui a été écrit est gardé dans le fichier nommé par
  `--undo-file` (une liste JSON des documents et des parties écrites, rien d’autre), pour que
  `unfill` puisse le reprendre.
- `unfill` correspond à **Revenir en arrière**, à tout moment : il retire ce que ce remplissage a
  écrit, sauf ce que vous avez changé depuis.

**Le dictionnaire.** `projects dictionary` liste les noms qu’ont relevés les analyses du projet,
champ par champ (un champ de liste comme *Personnes*), chaque ligne avec les documents qui la
nomment, combien des résultats qui les ont lus l’ont relevée (**Relevé par**), et si elle est
vérifiée, gardée distincte, semblable à une autre ou dotée d’un remplacement. Une ligne se désigne
par son libellé (majuscules indifférentes), l’une de ses graphies, ou les premiers caractères de
l’identifiant de son entrée ; un champ par sa clé ou son libellé, avec `--field` quand le projet en
a plusieurs.

```bash
kalamu-cli projects dictionary entretiens                                       # tous les champs et lignes
kalamu-cli projects dictionary entretiens list --field people --to-review --collection "Première visite"
kalamu-cli projects dictionary entretiens evidence "Moussa Traoré"              # Où elle a été relevée
kalamu-cli projects dictionary entretiens merge "Moussa Traoré" "M. Traoré" --label "Moussa Traoré"
kalamu-cli projects dictionary entretiens relabel "Moussa Traoré" "Moussa Traoré (imam)"
kalamu-cli projects dictionary entretiens split "Moussa Traoré (imam)" "M. Traoré"
kalamu-cli projects dictionary entretiens reviewed "Fatou Sow" "Kankan"         # --undo : Marquer à vérifier
kalamu-cli projects dictionary entretiens apart "Oumar Tall" "Omar Tall"        # --undo pour revenir dessus
kalamu-cli projects dictionary entretiens export "Entretiens dictionnaire.json"
```

- `merge` correspond à **Fusionner en une entrée** : les lignes deviennent une seule entrée sous
  `--label` (**Libellé de l’entrée** ; celui de la première ligne s’il manque), marquée comme
  vérifiée. Des lignes que vous avez gardées distinctes sont refusées.
- `split` retire des graphies d’une entrée (**Retirer « … » de cette entrée**) ; les retirer toutes
  défait une fusion. `relabel` correspond à **Renommer**. `reviewed` correspond à **Marquer comme
  vérifiée**, `--undo` à **Marquer à vérifier**. `apart` correspond à **Garder distinctes**,
  `--undo` à **Ne plus garder distincte de …**.
- `export` correspond à **Exporter** : les entrées en JSON, avec chaque graphie et son entrée dans
  un classeur et un CSV à côté. Les remplacements n’y sont pas.

**Les regroupements proposés.** `dictionary propose` correspond à **Demander à un modèle de
proposer des regroupements** : les lignes d’un champ, avec leurs graphies, les titres de trois
documents au plus qui nomment chacune et les paires que vous avez gardées distinctes, sont envoyées
au modèle dans un traitement d’analyse à part, nommé en anglais *Dictionary: merges in …*, dont le
coût et les réponses figurent parmi les traitements. Rien n’est fusionné tant que vous n’acceptez
pas une proposition.

```bash
kalamu-cli projects dictionary entretiens propose --field people --model gemini/gemini-4-hydrogen --estimate
kalamu-cli projects dictionary entretiens propose --field people --model gemini/gemini-4-hydrogen --allow-send --ceiling 1
kalamu-cli projects dictionary entretiens proposals                             # demandes et propositions
kalamu-cli projects dictionary entretiens proposals accept 3e9a0c1f --label "Moussa Traoré" --leave-out "Traoré"
kalamu-cli projects dictionary entretiens proposals dismiss 3e9a0c1f            # Écarter ; --undo : Rétablir
kalamu-cli projects dictionary entretiens proposals forget 6b2d                 # Oublier : le traitement reste
```

- `propose` affiche d’abord son estimation, et `--estimate` s’arrête là. La commande est refusée
  pour un projet gardé sur cet ordinateur sauf si le modèle s’y trouve (code `5`), demande votre
  consentement pour envoyer au fournisseur du modèle (`--allow-send` pour ce lancement, sinon code
  `4`), et suit le traitement jusqu’au bout comme `run` : `--ceiling` est le plafond du traitement,
  **Arrêter tout travail dans un mois à ($US)** s’applique, et <kbd>Ctrl</kbd>+<kbd>C</kbd> le met
  en pause (`resume` le reprend). `--pace economy` correspond au **Mode économique**, là où le
  fournisseur a un service par lots. `--collection` ne compare que les lignes que relèvent les
  documents d’une collection.
- `proposals` liste les demandes (combien de groupes ont reçu une réponse, combien de propositions
  restent ouvertes) et chaque proposition avec une courte référence, son libellé, la certitude que
  donne le modèle (**Certain**, **Probable**, **Possible** : ce n’est pas une probabilité) et sa
  raison. `accept` fusionne ses lignes, comme **Fusionner**, sous son libellé ou `--label`, sans
  les lignes nommées avec `--leave-out`.

**Les pseudonymes.** `projects pseudonyms` liste les lignes dotées d’un remplacement (**Remplacé
par**).

```bash
kalamu-cli projects pseudonyms entretiens                                       # les remplacements
kalamu-cli projects pseudonyms entretiens suggest Personne                      # Proposer : « Personne 3 »
kalamu-cli projects pseudonyms entretiens set "Moussa Traoré" "Personne 3"      # --none : Retirer le remplacement
kalamu-cli projects pseudonyms entretiens copy "Entretien 3"                    # le texte de la copie
kalamu-cli projects pseudonyms entretiens copy "Entretien 3" --names            # chaque nom trouvé, numéroté
kalamu-cli projects pseudonyms entretiens leave "Entretien 3" 4                 # le nom 4 laissé tel quel ; --undo
kalamu-cli projects pseudonyms entretiens export "Entretien 3" "Entretien 3 (pseudonymisé).txt"
kalamu-cli projects pseudonyms entretiens table "Entretiens table des remplacements.xlsx"
```

- `set` donne à une ligne son **Remplacement** ; chaque graphie réunie dans l’entrée est remplacée,
  et son libellé aussi. Un remplacement qui est l’une de ces graphies est refusé. `suggest` donne
  le type nommé et le prochain numéro libre ; rien n’est envoyé.
- `copy` correspond à **Afficher la copie pseudonymisée** : la copie est faite à partir du texte
  dans lequel le projet lit le document (la lecture que vous avez retenue, vos corrections et les
  noms des intervenants compris), affichée, et jamais enregistrée. Un document lu plusieurs fois
  sans lecture retenue est refusé tant que vous n’en avez pas choisi une (`projects prefer`).
  `--names` liste chaque nom trouvé avec son numéro, sa place et ce qui le remplace.
- `leave` revient à cliquer sur un nom marqué : les noms aux numéros donnés sont laissés tels quels
  à cet endroit (`--undo` les remplace à nouveau). Kalamu garde ce choix pour ce texte seulement,
  comme l’application.
- `export` correspond à **Exporter la copie pseudonymisée…** : un fichier texte UTF-8 qui contient
  le texte de la copie et rien d’autre (pas de `provenance.json`, qui nommerait l’original). La
  copie écrite est celle faite à ce moment-là ; pour être sûr que c’est celle que vous avez lue,
  donnez-lui les empreintes affichées par `copy --json` (`--shown` pour `text_sha256`,
  `--made-with` pour `made_with`) : elle est alors refusée, comme dans l’application, dès que le
  texte ou le dictionnaire a changé depuis.
- `table` correspond à **Enregistrer la table des remplacements…** : un classeur avec un CSV à côté,
  qui relie chaque pseudonyme au vrai nom. Gardez-le à part des copies que vous partagez.

Où chaque chose est gardée : les remplacements et les noms laissés tels quels sont dans la base des
traitements du dossier des données de Kalamu, sur cet ordinateur, à côté des entrées du
dictionnaire, mais jamais dans l’export du dictionnaire, dans un projet enregistré dans un fichier
(`projects save`) ni dans une copie pseudonymisée. Ils n’en sortent que dans les fichiers qu’écrit
`table`. La copie elle-même n’est écrite que là où `export` l’indique. **Une copie pseudonymisée
n’est pas anonyme** : Kalamu ne remplace que les noms auxquels vous avez donné un remplacement, là
où le texte les écrit comme le dictionnaire ; relisez la copie en entier avant de la partager.

`analyse` est **Analyser cette copie pseudonymisée…** : la copie, telle que `copy` l’affiche, est
figée comme un texte à part, et seul ce texte est envoyé, puis analysée comme `interview` analyse
une transcription ([plus haut](#analyser-un-entretien-passer-un-projet-au-crible-interview-projects-screen)),
avec ses options (`--question`, `--theme`, `--prompt`, `--model`, `--dry-run`, `--allow-send`,
`--ceiling`). `--check-identifiers` est **Vérifier les identifiants indirects…**. `--shown` et
`--made-with` s’emploient comme pour `export`. Le traitement est rattaché au projet.

```bash
kalamu-cli projects pseudonyms entretiens analyse "Entretien 3" --question "Le crédit entre commerçants"
kalamu-cli projects pseudonyms entretiens analyse "Entretien 3" --check-identifiers --dry-run
```

### Les paramètres (`settings`)

`kalamu-cli settings` liste tous les paramètres que l’application garde, avec leur valeur, leur
libellé dans l’application et ce qu’ils acceptent. `kalamu-cli settings set <nom> <valeur>` en
change un, comme le ferait la commande de l’application :

```bash
kalamu-cli settings set concurrency 4                    # Pages envoyées simultanément
kalamu-cli settings set requests_per_minute.gemini 15    # Requêtes par minute, au plus
kalamu-cli settings set default_ceiling_usd 2.50         # Arrêter un traitement à ($US)
kalamu-cli settings set month_ceiling_usd none           # Arrêter tout travail dans un mois à ($US)
kalamu-cli settings set pause_past_estimate on
```

Les valeurs sont gardées comme l’application les garde : de 1 à 8 pages à la fois, une limite par
minute de 10 000 au plus (`0` ou `none` pour aucune limite), un montant au centime près (`none`,
`0` ou moins pour aucun plafond). `theme` et `language` (**Thème** et **Langue de l’interface**
dans **Paramètres › Général**) se changent aussi, mais seulement pour la fenêtre : les messages de
`kalamu-cli` restent en anglais ; `language` choisit toutefois la langue dans laquelle une
synthèse ou une note de préparation est écrite sans `--language`. Le consentement à envoyer vos fichiers à un fournisseur ne se
donne que dans l’application ; `run --allow-send` l’accorde pour un seul lancement. Quelques
paramètres listés n’ont pas de commande dans l’application (les formats et le dossier dont part un
nouveau traitement, les choix d’export) et ne se changent pas ici non plus.

### Les clés (`keys`)

`kalamu-cli keys` liste chaque fournisseur avec la provenance de sa clé : une variable
d’environnement, le trousseau du système, aucune, ou aucune nécessaire (un moteur hors ligne). Les
autres actions font ce que font **Enregistrer**, **Tester** et **Retirer** dans
**Paramètres › Clés d’API** :

```bash
kalamu-cli keys save gemini      # demande la clé sans l’afficher
kalamu-cli keys test gemini      # demande à Gemini quels modèles la clé ouvre
kalamu-cli keys remove gemini
```

`keys save` lit la clé tapée à l’invite, qui ne s’affiche pas, ou sur l’entrée standard dans un
script (`kalamu-cli keys save gemini < cle.txt`) : jamais en argument, que l’historique de votre
terminal garderait. La clé est vérifiée comme l’application la vérifie (une espace ou un caractère
invisible collé avec elle est refusé) et enregistrée là où l’application la lit : le Gestionnaire
d’identification sous Windows, le Trousseau sous macOS, le trousseau de votre bureau sous Linux.
`keys test` envoie la clé à ce seul fournisseur, qui répond par les modèles qu’elle ouvre ; rien
d’autre n’est envoyé et rien n’est payé. `--no-keychain` refuse `keys save` et `keys remove`. La
clé d’un serveur à vous s’enregistre avec le serveur (voir ci-dessous).

### Vos serveurs (`servers`)

`kalamu-cli servers` liste les serveurs que vous avez ajoutés, dans l’application ou ici, avec
chaque modèle et ce que son essai a montré qu’il sait faire. Les autres actions font ce que fait
**Paramètres › Ollama et autres serveurs** :

```bash
kalamu-cli servers find http://192.168.1.20:11434                # ce qui répond là, et ses modèles
kalamu-cli servers add http://192.168.1.20:11434 --name "Labo"   # trouver, essayer chaque modèle, enregistrer
kalamu-cli servers add http://localhost:11434 --name Ollama --model glm-ocr
kalamu-cli servers try Labo                                      # essayer de nouveau ses modèles
kalamu-cli servers try Labo --address http://192.168.1.30:11434  # une nouvelle adresse, essayée de nouveau
kalamu-cli servers remove Labo
```

`servers find` demande au serveur ses modèles et n’essaie rien. `servers add` trouve le serveur,
essaie chaque modèle (ou ceux que nomme `--model`) et enregistre le serveur avec les modèles qui
ont gagné une tâche : comme dans l’application, un modèle n’est proposé que pour ce que son essai a
montré, jamais pour ce que vous déclarez. L’essai envoie à chaque modèle de courts textes et une
image fournis avec Kalamu, rien de ce qui vous appartient. Un modèle qui ne gagne rien n’est pas
enregistré, et un serveur sans aucun tel modèle n’est pas enregistré du tout. Les essais ne durent
que le temps de la commande : trouver, essayer et enregistrer se font donc en une seule commande ;
<kbd>Ctrl</kbd>+<kbd>C</kbd> arrête un essai, et rien n’est enregistré.

`servers try` essaie de nouveau les modèles d’un serveur enregistré (`--model` pour certains,
`--drop` pour en laisser un de côté), et change son nom (`--name`), son adresse (`--address`), le
nombre de pages qu’il lit à la fois (`--at-once`) ou sa clé. Une nouvelle adresse fait essayer de
nouveau chaque modèle et, comme dans l’application, retire l’accord que vous aviez donné pour
envoyer à ce serveur le texte d’un projet, pour sa recherche par le sens. Les limites et les prix
d’un modèle, sous **Plus de choix**, se règlent dans l’application.

Un serveur qui demande une clé : ajoutez `--asks-key`, et `kalamu-cli` lit la clé comme
`keys save`, tapée sans être affichée ou depuis l’entrée standard, jamais en argument ; elle ne va
qu’à ce serveur et s’enregistre dans le trousseau du système. `servers try --new-key` la remplace,
`--no-key` la supprime. `servers remove` demande d’abord (`--yes` dans un script), supprime la clé
du serveur et retire le même accord.

### Ollama sur cet ordinateur (`ollama`)

`kalamu-cli ollama` dit si Ollama répond à son adresse habituelle sur cet ordinateur
(`http://localhost:11434`) et s’il fait partie de vos serveurs, puis liste les modèles que Kalamu
suggère pour lui et qu’il n’a pas encore, avec leur usage et la taille du téléchargement, comme
**Paramètres › Ollama et autres serveurs**. `kalamu-cli ollama pull <MODÈLE>` demande à Ollama
d’en télécharger un, après avoir vérifié qu’il reste de la place sur le disque où Ollama garde ses
modèles, et montre l’avancement. Le téléchargement est celui d’Ollama, depuis ollama.com : Kalamu
n’envoie à Ollama que le nom du modèle. <kbd>Ctrl</kbd>+<kbd>C</kbd> l’arrête ; Ollama garde ce qui est
arrivé, et le relancer reprend de là. Ajoutez ensuite le modèle avec `servers add` (ou
`servers try` si Ollama est déjà ajouté).

### Les modèles hors ligne (`offline`)

`kalamu-cli offline` liste les fichiers de chaque moteur hors ligne, comme
**Paramètres › Modèles hors ligne** : Whisper et Cohere Transcribe pour la parole, la détection
des intervenants, Tesseract et les modèles d’OCR pour les pages, les petits modèles de langue et le
modèle de la recherche par le sens, chacun téléchargé ou non, avec sa taille.

```bash
kalamu-cli offline download whisper-large-v3-turbo
kalamu-cli offline remove whisper-large-v3-turbo
```

`offline download` télécharge un modèle depuis la même source fixée que l’application (Hugging Face
ou GitHub), vérifie sa taille et son empreinte SHA-256 avant qu’il serve, et montre l’avancement.
<kbd>Ctrl</kbd>+<kbd>C</kbd> l’arrête ; ce qui est arrivé est gardé, et le prochain `offline download` reprend
de là. `offline remove` demande d’abord (`--yes` dans un script). L’usage du processeur graphique
par les moteurs est un paramètre : `kalamu-cli settings set ocr_graphics_processor on`.

### Les dépenses (`spending`)

`kalamu-cli spending` additionne ce que votre travail a coûté, comme **Paramètres › Dépenses**,
par mois, fournisseur, modèle et projet, à partir du registre que Kalamu tient sur cet ordinateur
de chaque appel payé ; `--year 2026` ne garde qu’une année. `kalamu-cli spending export` écrit
chaque ligne de ce registre dans un classeur, `Kalamu spending.xlsx` dans le dossier courant (ou le
fichier que vous nommez), avec un CSV à côté, comme **Exporter en tableur…**. Un classeur déjà
présent n’est remplacé qu’avec `--replace`, et un fichier à vous à côté n’est jamais remplacé : le
CSV prend alors le premier nom libre.

### Le dossier des données (`storage`, `copies`)

`kalamu-cli storage` montre ce que montre **Paramètres › Stockage** : le dossier des données, la
place que prend chacune de ses parties et ce qui reste libre sur son disque. Ses actions :

- `storage unused` compte les réponses enregistrées dont plus aucun traitement ne se sert (celles
  des traitements supprimés) ; `storage clear-unused` les supprime, comme **Supprimer les résultats
  inutilisés**, après avoir demandé (`--yes` dans un script). Redemander ces pages se paierait à
  nouveau.
- `storage clear-listening` supprime les copies d’enregistrements converties pour l’écoute, comme
  **Vider les copies pour l’écoute** ; elles sont refaites, sans frais, au besoin.

`kalamu-cli copies` liste les **Copies de sécurité** de la base des traitements et le second
endroit où va aussi la plus récente. `kalamu-cli copies bring-in <FICHIER>` fait entrer une
copie venue d’un autre dossier, comme **Ouvrir une copie venue d’un autre dossier…** : elle est
d’abord vérifiée, et un fichier qui n’est pas une base des traitements, qui vient d’un Kalamu plus
récent ou qui est abîmé est refusé. L’ouvrir à la place de votre base des traitements se fait dans
l’application, qui redémarre dessus. Déplacer le dossier des données reste dans l’application.

`kalamu-cli copies second-place <DOSSIER>` fait ce que fait
**Garder aussi une copie dans un autre dossier…** : il vérifie le dossier (et refuse un dossier
situé dans le dossier des données, ou un dossier que le système supprime avec l’application), dit
qui le synchronise d’après son chemin, vous demande votre accord (`--yes` dans un script), puis
garde là désormais la copie la plus récente et l’y envoie aussitôt. `--check` ne fait que
vérifier ; `--none` renonce au second endroit (la copie qui s’y trouve reste). Tant qu’un projet
est marqué **Garder sur cet ordinateur**, aucune copie n’en sort : la commande est refusée.

### Diagnostic et version (`diagnostics`, `about`)

`kalamu-cli diagnostics` liste ce que contiendrait un fichier de diagnostic, et
`kalamu-cli diagnostics save [FICHIER]` l’écrit (`kalamu-diagnostics.zip` par défaut), comme
**Enregistrer un fichier de diagnostic…** dans **Paramètres › À propos** : les journaux récents de
l’application, chaque ligne réduite de la même façon, les versions et vos paramètres. Il ne
contient jamais vos documents, vos prompts, les réponses, vos clés, votre nom d’utilisateur, ni les
noms et adresses de vos serveurs, et Kalamu n’envoie rien : joignez vous-même le fichier à votre
signalement. Il lui manque ce que seule la fenêtre connaît (sa vue web, les moteurs hors ligne
qu’elle a trouvés).

`kalamu-cli about` affiche cette version, le dossier des données et le dossier des journaux, et
nomme une version plus récente quand la liste des modèles en usage en nomme une (lancez d’abord
`models --refresh` pour avoir la liste la plus récente).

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
`job_created`, `warning`, `set_aside`, `frozen`, `left_out`, `estimate`, `progress`, `job_finished`, `job`,
`renamed`, `deleted`, `text`, `written`, `model`, `pipeline`, `pipeline_saved`,
`pipeline_deleted`, `pipeline_exported`, `pipeline_imported`, `prompt`, `prompt_saved`,
`prompt_deleted`, `prompt_reset`, `prompts_exported`, `prompt_imported`, `workflow`,
`workflow_saved`, `workflow_deleted`, `workflow_exported`, `workflow_imported`, les évènements de
`runs` (`run`, `run_started`, `step_started`, `progress` avec l’exécution et l’étape,
`step_approved`, `run_resumed`, `run_ended`, `run_cancelled`, `run_deleted`, `job_step`), ceux
d’une bibliothèque numérique (`library_volume`, `library_collection`, `library_progress`,
`library_failed`, `library_fetched`, `library_unread`),
les évènements de `projects` (`project`,
`project_view`, `document`, `collection`, `memo`, `tied`, `untied`, `match`, `preferred`…),
ceux de la recherche d’un projet (`search_document`, `search_done`, `search_prepared`,
`search_index_rebuilt`), de la recherche par le sens (`meaning_status`, `meaning_model_chosen`,
`meaning_progress`, `meaning_prepared`, `meaning_document`, `meaning_done`, `answer_estimate`,
`answer`, `neighbour`, `meaning_space_removed`) et des thèmes (`theme`, `absent_guide_theme`,
`theme_matrix`, `theme_synthesis`, `next_interview_brief`), des descriptions (`description`,
`match`, `several`, `document_alone`, `reference_alone`, `references`, `filled`, `unfilled`), du
dictionnaire (`field`, `row`, `dictionary`, `evidence`, `entry`, `split`, `reviewed`, `apart`,
`request`, `proposal`, `forgotten`) et des pseudonymes (`replacement`, `replacements`,
`suggested`, `pseudonymised_copy`, `left_as_written`), des profils d’export (`profile`,
`profile_saved`, `profile_problem`, `profile_checked`, `profile_deleted`, `profile_shared`,
`profile_imported`, `answer_field`), des pièces d’une table des matières (`unit`, `units`,
`units_made`, `seed_problem`, `unit_removed`), ceux des comparaisons et des essais
(`compare_estimate`, `rest_estimate`, `reviewed`, `scores`, `comparison`, `agreement`, `diff`,
`selection_comparison`, `review_sample`, `review_sample_removed`), `catalog`, `setting`,
`setting_saved`, `key`, `key_saved`, `key_works`, `key_removed`, `spending`, `spending_total`,
`storage`, `storage_part`, `unused_results`, `unused_cleared`, `listening_cleared`, `copy`,
`copy_brought_in`, `second_place`, `second_place_checked`, `second_place_set`,
`second_place_given_up`, `server`, `server_found`, `found_model`, `model_tried`, `model_gone`,
`model_left_out`, `server_saved`, `server_removed`, `ollama_here`, `ollama_suggestion`,
`pull_progress`, `pull_done`, `pull_stopped`, `offline_engine`, `offline_model`,
`offline_processor`, `download_progress`, `model_downloaded`, `download_stopped`,
`model_removed`, `diagnostics_entry`, `about` ou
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

Un traitement lancé sans configuration indique `"pipeline":null` ; celui que font `interview`,
`projects screen` ou `pseudonyms analyse` nomme son projet (`project`) à la place. `run --project`
dit chaque document laissé de côté et le traitement rattaché ; `run --library` dit le volume,
l’avancée du téléchargement et les pages gardées :

```json
{"event":"left_out","document":"Entretien 9","why":"missing"}
{"event":"tied","job":"3f2a91c0-…","project":"…","collection":null,"documents":["…","…"]}
{"event":"library_progress","progress":{"done":12,"failed":0,"total":20}}
{"event":"library_fetched","folder":"…/libraries/5be1c0d2a9e3f417","pages":20,"failed":0,"stopped":false}
```

`run --dry-run` se termine par une ligne `estimate`, `text` écrit une ligne `text` par fichier :

```json
{"event":"estimate","name":"Lettres","pipeline":"…","files":12,"estimate_usd":0.42,"pace":"fast","needs_consent":["Google Gemini"],"estimate":{"rows":[…],"total_usd":0.42,"total_economy_usd":0.21}}
{"event":"text","job":"3f2a91c0-…","file":"lettre.pdf","source":"…","setup":"Gemini 4 Hydrogen","original":false,"text":"--- Page 1 ---\n\n…"}
```

`compare with`, `sample rest` et `sample compare` donnent d’abord le prix, puis créent le
traitement comme `run` ; `compare diff` écrit une ligne avec les différences :

```json
{"event":"compare_estimate","job":"3f2a91c0-…","provider":"gemini","model":"gemini-4-carbon","files":1,"estimate_usd":0.02,"cached_pieces":3,"read_again_pieces":0,"retired":[],"needs_consent":[],"estimate":{"rows":[…],"total_usd":0.02,"total_economy_usd":0.01}}
{"event":"job_created","job":"9b1c22e4-…","name":"Lettres (compared)","from_job":"3f2a91c0-…","setups":["Gemini 4 Hydrogen","Gemini 4 Carbon"],"files":1,"estimate_usd":0.02}
{"event":"diff","job":"9b1c22e4-…","file":"lettre.pdf","setup":"Gemini 4 Hydrogen","with":"Gemini 4 Carbon","differences":1,"spans":[{"kind":"same","text":"Le gouverneur est "},{"kind":"removed","text":"venu"},{"kind":"added","text":"parti"}]}
```

`runs start`, `runs approve` et `runs resume` signalent le démarrage de chaque étape et le
`progress` de son traitement, avec l’exécution et l’étape, et se terminent par une ligne
`run_ended` :

```json
{"event":"step_started","run":"7c41e2d9-…","step":1,"job":"5d0b9e13-…"}
{"event":"run_ended","run":"7c41e2d9-…","name":"Carton 12","status":"needs_you","cost_usd":0.12,"steps":[{"step":1,"name":"Extraire","state":"review","needs_you":true,"job":"5d0b9e13-…","error":null},{"step":2,"name":"Personnes et lieux","state":"waiting","needs_you":false,"job":null,"error":null}]}
```

Le code de sortie indique comment la commande s’est terminée :

| Code | Sens |
| --- | --- |
| `0` | Terminé : le traitement est achevé, ou la liste ou l’export a réussi. |
| `1` | Une erreur : la base de données, un fichier d’entrée, un traitement interrompu par une erreur (par exemple une clé d’API manquante), ou un export impossible à écrire. |
| `2` | La commande ou ses arguments n’ont pas été compris, ou le format d’export demandé ne produit aucun fichier pour ce traitement. |
| `3` | Le dossier des données est utilisé (par Kalamu ou un autre `kalamu-cli`), attend un déplacement, ou est introuvable. |
| `4` | L’envoi demande votre consentement : relancez avec `--allow-send` (ou `--yes`). |
| `5` | Refusé : un projet marqué **Garder sur cet ordinateur**. |
| `6` | Le traitement s’est terminé inachevé : des segments ont échoué, ou il a été annulé. |
| `7` | Le traitement est en pause : un plafond de dépenses, son estimation, ou Kalamu l’a mis en pause. |
| `8` | Introuvable : la configuration, le traitement, le modèle, le prompt, la tâche ou le format d’export n’existe pas. |
| `9` | Une exécution de chaîne vous attend : vérifiez les résultats d’une étape, puis `runs approve`. |
| `130` | Arrêté avec <kbd>Ctrl</kbd>+<kbd>C</kbd> : le traitement est en pause et peut être repris ; un téléchargement, d’un modèle ou des pages d’une bibliothèque, est arrêté, ce qui est arrivé est gardé. |

## Pas dans cette version

La carte des documents d’un projet, une étape de chaîne faite d’un prompt seul (faites-en
d’abord une configuration avec `pipelines new`), le lancement d’une configuration ou d’une chaîne
directement depuis un fichier exporté (importez-le, puis lancez-le), le libellé propre d’une
configuration et ses autres options de **Nouveau traitement** (noms à orthographier, traduction,
page précédente), la vérification interactive, la lecture des pièces d’une table des matières dans
un nouveau traitement (**Extraire le texte** et **Analyser** sous **Pièces**), la préparation d’une
photo, plusieurs de vos images lues comme un seul document avec les libellés de leurs pages (un
volume d’une bibliothèque l’est), les limites
et les prix d’un modèle de serveur et la bascule d’un dossier des données déplacé restent dans
l’application de bureau.
