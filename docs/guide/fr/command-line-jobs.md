---
title: Lancer et suivre des traitements
nav: Traitements
lede: Lancer une configuration sur des fichiers, des dossiers, les documents d’un projet ou le volume d’une bibliothèque, faire lire chaque nouveau fichier d’un dossier dès qu’il arrive, suivre et reprendre le traitement, puis emporter son texte et ses résultats là où vous en avez besoin, depuis un terminal.
description: "Lancer OCR, transcriptions et analyses depuis un terminal avec kalamu-cli : run, watch, jobs, status, resume, retry, text, export, references, compare et sample."
---

[English](../command-line-jobs.md)

Ce que [la ligne de commande](command-line.md) dit une fois pour toutes vaut ici : comment se
désignent les traitements et les configurations, le consentement et les clés, ce que coûte un
traitement et comment <kbd>Ctrl</kbd>+<kbd>C</kbd> le met en pause.

## Lancer un traitement (`run`) {#lancer-un-traitement-run}

`run` fait ce que fait **Lancer** dans **Nouveau traitement** : il lit les fichiers que vous lui
donnez, affiche leurs avertissements et l’estimation, demande le consentement s’il le faut, puis
suit le traitement jusqu’à sa fin.

```bash
kalamu-cli run --pipeline Lettres scans
kalamu-cli run -p Lettres --name "Carton 12" --out resultats --ceiling 2.50 scans
```

- `--pipeline <PIPELINE>` (`-p`) : une configuration enregistrée, par son nom (sans tenir compte des
  majuscules) ou son identifiant
  ([Modèles, configurations et chaînes](command-line-pipelines.md#configurations)). Sans elle, le
  traitement se fait depuis `--pipeline-file` ou avec les choix que vous tapez ([plus bas](#sans-configuration)).
- `--pipeline-file <FILE>` : lancer directement à partir d’un fichier JSON de configuration exporté
  (tel que `pipelines export` l’écrit) sans l’ajouter à vos configurations enregistrées.
- `--like <JOB>` : lire les fichiers comme ce traitement a lu les siens ([plus bas](#comme-un-traitement)).
- `--files-from <LIST>` : lire aussi les fichiers que liste un fichier texte ([plus
  bas](#liste-de-fichiers)).
- `--project <PROJECT>` : lier le traitement à un projet ; les fichiers que vous donnez en deviennent
  des documents ([plus bas](#fichiers-pour-un-projet)). Sans fichiers, lire [les documents du
  projet](#documents-dun-projet).
- `--name <NAME>` : le nom du traitement ; par défaut celui de la configuration, ou avec `--like` celui du
  premier fichier, du dossier ou de la liste.
- `--out <FOLDER>` : écrire les résultats dans ce dossier, plutôt que là où le prévoit la
  configuration (à côté des fichiers lus, ou dans son propre dossier).
- `--ceiling <USD>` : la dépense maximale du traitement, en dollars américains, supérieure à zéro ;
  sinon **Arrêter un traitement à ($US)** dans **Paramètres › Dépenses**.
- `--allow-send` (`--yes`, `-y`) : accepter, pour cette exécution seulement, d’envoyer les fichiers
  aux fournisseurs que vous n’avez pas acceptés dans l’application.
- `--only-new` : ne lire que ce que la configuration n’a pas encore lu ([plus bas](#seulement-le-nouveau)).
- `--wait-for-connection` : si le fournisseur est injoignable, attendre et continuer dès qu’il répond,
  comme le fait l’application, au lieu de finir sur un traitement en pause (code `7`). `resume` et
  `retry` l’acceptent aussi.

Une configuration enregistrée avec plusieurs modèles (une comparaison, faite dans **Nouveau
traitement** avec **Comparer avec un autre modèle** puis enregistrée, ou créée avec
`pipelines new --model … --model …`) les fait tous lire les mêmes fichiers : l’estimation donne le
prix de chacun, le consentement est demandé une fois pour tous les fournisseurs qu’elle nomme, et le
plafond vaut pour tout le traitement. Les fichiers de chaque modèle portent son libellé.

### Fichiers et dossiers {#fichiers-et-dossiers}

Donnez des fichiers, des dossiers, ou les deux. Un dossier est lu comme **Nouveau traitement** lit
un dossier déposé : parcouru sur huit niveaux, les fichiers de chaque dossier dans l’ordre
(`page-2` avant `page-10`), sans les fichiers `._` que laisse macOS. Un fichier ou un dossier qui
ne donne rien à lire à la tâche est mis de côté et nommé, et le traitement se fait avec le reste ;
s’il ne reste rien, rien n’est créé (code `2`). Des chemins qui n’existent pas, nommés ensemble
(code `8`), ou un fichier illisible arrêtent `run` avant qu’aucun traitement ne soit créé.

Pour lire un ensemble d’images comme un seul document multipages trié dans l’ordre naturel (comme **Lire
comme un seul document** dans **Nouveau traitement**), ajoutez `--as-one-document` (avec
`--document-name <NAME>` et `--first-label <LABEL>` facultatifs, ex. `f. 1r`, incrémenté sur les pages
suivantes). Pour lancer un nouveau traitement sur les pièces analytiques d’une table des matières (comme
**Pièces › Extraire le texte / Analyser**), passez `--units <JOB>` (avec `--unit <ITEM>` répétable,
`--setup` et `--source` facultatifs). Une pièce s’y désigne comme avec [`units`](#pieces).

Sous macOS et Linux, bash et zsh développent les jokers comme `scans/*.pdf` avant que `kalamu-cli`
ne les voie. Sous Windows, PowerShell passe un joker à un programme tel qu’il est écrit : donnez le
dossier lui-même, les fichiers un par un, ou développez-les d’abord :

```powershell
# PowerShell sous Windows
kalamu-cli run -p Lettres --out resultats scans
kalamu-cli run -p Lettres --out resultats (Get-Item scans\*.pdf).FullName
```

```bash
# bash ou zsh sous macOS et Linux
kalamu-cli run -p Lettres --out resultats scans/*.pdf
```

### Des fichiers listés dans un fichier (`--files-from`) {#liste-de-fichiers}

Windows accepte environ 32 000 caractères par commande, que quelques centaines de fichiers suffisent
à remplir. Écrivez les choix plus longs dans un fichier texte, un fichier par ligne, et donnez cette
liste avec `--files-from`, seule ou à côté d’autres fichiers :

```bash
kalamu-cli run --task quick_decision --questions "Presse" --files-from nouveaux-articles.txt
kalamu-cli projects add presse --files-from nouveaux-articles.txt
```

- Une ligne est un fichier, un dossier ou un lien YouTube, comme vous le taperiez. Celui dont le
  chemin n’est pas complet est cherché depuis le dossier où vous êtes. Les lignes vides, et les
  guillemets autour d’une ligne, sont ignorés. Le nom de la liste elle-même l’est aussi :
  `ls > liste.txt` l’y écrit.
- Une tabulation après un fichier, puis un titre, nomme son document quand les fichiers vont à un projet
  ([plus bas](#fichiers-pour-un-projet)). Un tableau de deux colonnes enregistré en *Texte (séparateur :
  tabulation)* est une telle liste.
- `-` lit la liste sur l’entrée standard, telle qu’une autre commande l’affiche.
- La liste peut être en UTF-8, en UTF-16 comme l’écrit Windows PowerShell, ou en Windows-1252 comme
  l’écrit Excel. C’est vrai aussi de tout autre fichier texte ou JSON que vous donnez à une commande.
- Un traitement créé sans configuration porte le nom de la liste.

`projects add`, `runs start`, `transcripts check`, `transcripts import`, `ocr check` et `ocr import` acceptent aussi
`--files-from`. [`decide --list`](#garder-et-ecarter) écrit une telle liste avec les fichiers que
garde une décision rapide.

### Images couchées et doubles pages (`--turn`, `--split-double-pages`) {#images-couchees-et-doubles-pages}

Les modèles lisent mal une page couchée sur le côté. `run` nomme celles qu’il trouve
(`lettre.jpg: warning, sideways (page 1)`), avec `--dry-run` aussi. Si tout un dossier a été numérisé
ainsi, faites tourner ses images au moment où le traitement les lit, et scinder les livres ouverts :

```bash
kalamu-cli run -p Lettres --turn 90 --split-double-pages scans
```

- `--turn <DEGREES>` : tourner chaque image dans le sens des aiguilles d’une montre, de `90`, `180` ou
  `270` degrés par rapport à ce que montre son fichier. Kalamu s’en souvient avec chaque image, comme le
  fait **Tourner ou recadrer…** dans **Nouveau traitement** : les traitements suivants la lisent tournée
  aussi, et redonner l’option ne change rien. `--turn 0` remet les images comme elles étaient.
- `--split-double-pages` : lire chaque double page comme deux pages, comme le fait **Scinder les doubles
  pages**. Une double page est une image ou une page de PDF nettement plus large que haute, une fois
  tournée. Les pages simples sont lues entières.
- `--fold <PERCENT>` : où les deux pages d’une image se rejoignent, en pourcentage de sa largeur depuis la
  gauche, si ce n’est pas au milieu : `--fold 48`.

Une photo que vous avez tournée ou recadrée dans l’application est lue telle que vous l’avez préparée, avec
ou sans ces options : elles gardent la partie que vous avez choisie, et une double page que vous lisez
entière. Avec `--dry-run`, ou si aucun traitement n’est créé, rien n’est retenu.

Les pages d’un PDF peuvent être scindées, au milieu, mais pas encore tournées : `run --turn` s’arrête et
nomme le PDF. Tournez celles-là dans un éditeur de PDF. Pour recadrer, ou pour ne tourner que certaines
pages d’un document, passez par **Tourner ou recadrer…** dans l’application.

### Seulement certaines pages (`--pages`, `--bibliography-pages`) {#certaines-pages}

`--pages` correspond à **Choisir les pages…** dans **Nouveau traitement** : les autres pages ne sont ni
envoyées ni payées.

```bash
kalamu-cli run -p Lettres --pages 24-31,60 these.pdf
kalamu-cli run -p "Ouvrages cités" --bibliography-pages --pages "scan.pdf=212-219" articles
```

- `--pages <PAGES>` : ces pages de chaque fichier, comptées depuis son début. `<FILE>=<PAGES>` donne celles
  d’un seul fichier, par son nom, et `<FILE>=all` le lit en entier. Répétez l’option pour plusieurs fichiers.
- `--bibliography-pages` : les pages où chaque fichier imprime sa bibliographie. Elles sont cherchées dans son
  texte, comme le fait **Trouver leurs pages**, et rien n’est envoyé pour cela. `run` dit lesquelles, et sous
  quel titre, avant de rien lire, avec `--dry-run` aussi.
- Quand aucune bibliographie n’est trouvée dans un fichier, comme dans un scan sans texte, aucun traitement
  n’est créé (code `2`) : donnez ses pages, comme ci-dessus. Avec `--only-new`, seul ce fichier est laissé de
  côté et nommé (code `6`).

Un traitement qui lit ses fichiers d’un seul tenant, comme un résumé ou une transcription, ne prend aucune des
deux options (code `2`).

### Seulement ce qui est nouveau (`--only-new`) {#seulement-le-nouveau}

Pour un dossier auquel vous ajoutez des fichiers au fil du temps : `--only-new` laisse de côté ceux que
la configuration a déjà lus. Donnez la même commande chaque semaine, et seules les numérisations de la
semaine sont lues et payées.

```bash
kalamu-cli run -p Lettres --only-new scans
```

- Un fichier est reconnu à son contenu. Renommé ou déplacé, il n’est pas relu ; modifié, il l’est.
- Un traitement lancé dans l’application avec les mêmes modèles et les mêmes prompts compte aussi. Un
  échantillon ne compte pas, ni un traitement que vous avez supprimé.
- Ce que Kalamu a écrit à partir de ces fichiers est laissé de côté également.
- Un fichier dont le traitement s’est arrêté en route est laissé à ce traitement, que la commande
  nomme avec le moyen de le continuer.
- Un nouveau fichier illisible est nommé, et les autres sont lus (code `6`). Si rien n’est nouveau,
  aucun traitement n’est créé (code `0`).
- Le traitement porte le nom de ses fichiers, ou celui que donne `--name`.

`--only-new` demande une configuration enregistrée (`--pipeline`) ou un traitement précédent (`--like`).
Avec `--project`, il lit les documents du projet qui n’ont pas encore été lus avec cette configuration, ou avec
les réglages de ce traitement.

### Comme un traitement précédent (`--like`) {#comme-un-traitement}

Quand un traitement a donné ce que vous vouliez, `--like` lit d’autres fichiers de la même façon, sans qu’il
faille d’abord enregistrer une configuration : même tâche, mêmes modèles, même prompt, mêmes réglages et mêmes
formats, et des résultats au même endroit, sauf si vous donnez `--out`.

```bash
kalamu-cli run --like 3f2a91c0 scans/carton-13
kalamu-cli run --like 3f2a91c0 --project entretiens --only-new   # les documents qu’il n’a pas lus
```

Le traitement se désigne par les premiers caractères de son identifiant, tels que `jobs` le liste. Son plafond
n’est pas repris : donnez `--ceiling`, sinon celui des Paramètres vaut. Aucun autre choix de modèle, de prompt
ou de réglage ne va avec `--like` : pour en changer un, enregistrez une configuration.

### Des liens YouTube {#liens-youtube}

Un lien YouTube public (`https://www.youtube.com/watch?v=…`) peut remplacer un fichier quand la
tâche de la configuration lit les vidéos : une transcription, ou une analyse comme *Description
visuelle, scène par scène*. Gemini lit la vidéo à partir de son lien, comme avec **Lire une vidéo
YouTube** dans l’application. Une vidéo n’a pas de dossier à elle : donnez `--out` ou une
configuration qui enregistre dans un dossier choisi. Son titre n’est pas demandé : la vidéo porte
le nom de son identifiant.

### Un traitement sans configuration {#sans-configuration}

`run` prend aussi directement les choix de **Nouveau traitement** : `--task`, `--model`,
`--prompt`, `--reasoning`, `--label`, `--language`, `--pace` et `--format`, ainsi que
`--vocabulary` / `--vocabulary-file`, `--translate`, `--diarize` / `--no-diarize`,
`--no-timestamps`, `--speakers` pour la transcription, `--page-before` pour l’analyse de registres,
`--with-page` pour la correction de texte et `--glossary <FILE>` pour la traduction (un fichier
texte, un terme par ligne comme dans **Glossaire**), comme
[`pipelines new`](command-line-pipelines.md#creer-une-configuration) les prend, et vérifiés de la
même façon. Sans `--model`, le traitement part du modèle que **Nouveau traitement** choisirait pour
la tâche et ces fichiers, parmi ceux que vous pouvez employer (une clé enregistrée, un modèle hors
ligne téléchargé). Le traitement porte le nom du dossier, ou du premier fichier, comme dans
**Nouveau traitement** ; `--name` le change. `--model` répété fait lire les mêmes fichiers par
plusieurs modèles, comme **Comparer avec un autre modèle**. `--pipeline` et ces choix ne se donnent
pas ensemble.

```bash
kalamu-cli run --task text_extraction --prompt handwritten --language fr --dry-run scans
kalamu-cli run --model gemini-helium --model gemini-4-carbon --prompt printed --out resultats scans
```

### Le mode moins cher {#le-mode-moins-cher}

Avec une configuration dont le rythme est `economy` (**Rapidité et prix › Moins cher** dans
**Nouveau traitement**), `run` affiche l’estimation au prix du traitement par lots, envoie les pages
au service de traitement par lots du fournisseur, dit combien de pages ou parties il a envoyées, et attend
les réponses, ce qui peut prendre jusqu’à une journée. Inutile de garder le terminal ouvert :
<kbd>Ctrl</kbd>+<kbd>C</kbd>, et le lot reste chez le fournisseur. `kalamu-cli resume <JOB>`
récupère plus tard les réponses sans renvoyer ces pages, et ouvrir Kalamu aussi.

### L’estimation seule (`--dry-run`) {#estimation-seule}

`--dry-run` lit les fichiers, affiche leurs avertissements, ce que coûterait le traitement, modèle
par modèle, et les fournisseurs qui attendent encore votre consentement, puis s’arrête : aucun
traitement n’est créé et rien n’est envoyé. Un projet gardé sur cet ordinateur est refusé ici comme
il le serait au lancement.

### Les documents d’un projet (`--project`) {#documents-dun-projet}

`run --project <PROJECT>` lit les documents d’un projet au lieu de fichiers, comme **Nouveau
traitement avec ceux-ci** le fait avec les documents choisis dans la page **Projets**. Le traitement
est créé pour le projet et lié à lui avant de démarrer, si bien que ses résultats apparaissent dans
la page de chaque document. Sans rien de plus, tous les documents du projet sont lus ; choisissez-en
comme le permet cette page :

- `--document <DOCUMENT>` : un document, par son titre, le nom de son fichier ou les premiers
  caractères de son identifiant ; répété pour plusieurs.
- `--collection <COLLECTION>` : les documents d’une collection. Le traitement est alors lié au
  projet dans cette collection, comme quand vous le lancez depuis la page de la collection.
- `--tag <TAG>` : les documents qui portent cette étiquette, sans tenir compte des majuscules ;
  avec `--collection`, ceux de la collection qui la portent. Ne se donne pas avec `--document`.

```bash
kalamu-cli run -p Lettres --project entretiens --collection "Carton 12" --dry-run
kalamu-cli run -p Lettres --project entretiens --document "Entretien 3" --document "Entretien 7" --out resultats
```

Chaque document est lu depuis son original, là où il a été ajouté. Un document dont le fichier n’est
plus là ([`projects find-originals`](command-line-projects.md#projet-en-fichier) le cherche) et une
vidéo YouTube (lancez-la par son lien) sont laissés de côté et nommés. `--project` ne se donne pas avec
`--text-of` ni `--library`.

### Des fichiers pour un projet (`--project` avec des fichiers) {#fichiers-pour-un-projet}

Nommez des fichiers et un projet, et une seule commande fait ce qui en demandait trois : les fichiers
deviennent des documents du projet, et le traitement leur est lié.

```bash
kalamu-cli run -p Lettres --project "Carton 12" --make-project scans
kalamu-cli run -p Lettres --project presse --collection "Décembre" --files-from nouveaux-articles.txt
```

- `--make-project` : créer le projet si aucun ne porte ce nom, et la collection que nomme
  `--collection` aussi. Sans cette option, un nom introuvable est refusé (code `8`), pour qu’une
  faute de frappe ne crée pas un second projet.
- Un fichier qui est déjà un document du projet n’est pas ajouté de nouveau : le traitement est lié à ce
  document.
- Un document porte le nom de son fichier. Quand ce nom vient d’une adresse web, comme
  `burkina-faso-une-attaque-a-djibo.pdf`, ses mots deviennent le titre : *Burkina faso une attaque a
  djibo*. Pour choisir vous-même les titres, écrivez-les dans [la liste](#liste-de-fichiers). Un
  titre donné dans Kalamu n’est jamais remplacé.
- Rien n’est créé quand le traitement ne l’est pas : avec `--dry-run`, sans votre consentement, ou
  pour un projet gardé sur cet ordinateur quand le traitement enverrait ses fichiers (code `5`).

`runs start` accepte les mêmes options.

### Le volume d’une bibliothèque numérique (`library`, `--library`) {#bibliotheque-numerique}

`kalamu-cli library <ADDRESS>` lit un manifeste IIIF, comme **Ajouter depuis une bibliothèque
numérique (IIIF)** dans **Nouveau traitement**, et dit ce qu’il contient : le titre du volume, ses
pages et leurs dimensions, ses droits et la description qu’il donne (une cote, une date) ; pour une
collection, ses volumes et leurs adresses. Rien n’est téléchargé.

`run --library <ADDRESS>` lit le volume. Ses pages sont téléchargées dans le dossier des données de
Kalamu (`libraries/`), quelques-unes à la fois et à environ 3 000 pixels sur leur grand côté dans
la limite de ce que la bibliothèque permet, réunies en un document dans l’ordre du manifeste, chaque
page gardant son libellé, puis lues par le traitement.

```bash
kalamu-cli library https://iiif.example.org/manifest/ms-12.json
kalamu-cli run -p Lettres --library https://iiif.example.org/manifest/ms-12.json --pages 1-20 --out resultats
```

- `--pages <LIST>` : ne télécharger que ces pages, par leur place dans le manifeste (`1-20,25`).
- `--many-pages` : plus de 300 pages ne se téléchargent qu’avec cette option, ou avec votre réponse
  dans un terminal.
- Le document porte le titre du volume, ou `--name`.
- Les pages restent dans le dossier des données de Kalamu : les résultats ont donc besoin d’un
  dossier de votre choix, `--out` ou une configuration qui enregistre dans un dossier.
- <kbd>Ctrl</kbd>+<kbd>C</kbd> arrête le téléchargement (code `130`) : les pages en cours se
  terminent, toutes celles arrivées sont gardées, et la même commande reprend à partir d’elles sans
  les redemander à la bibliothèque. `--dry-run` télécharge les pages aussi, puisque l’estimation les
  compte.

Seules des adresses publiques en `https://` sont demandées, jamais cet ordinateur ni le réseau
local. La bibliothèque voit l’adresse de votre ordinateur et ce que vous lisez, comme quand vous
visitez son site ; aucun de vos fichiers ne lui est envoyé. L’usage des images dans le respect des
conditions de la bibliothèque reste votre responsabilité.

### D’abord un essai (`--sample`) {#essai}

`--sample <PAGES>` fait ce que fait **Faire d’abord un essai** : seulement ce nombre de pages de
chaque document, les premières, ou avec `--spread` des pages prises ici et là dans chaque document,
comme les choisit **Essayer d’abord sur quelques pages**. C’est pour une tâche qui lit page par
page, et refusé pour un enregistrement. Une fois l’essai relu, [`sample rest`](#essais-sample) lit le
reste sans payer une seconde fois ces pages.

```bash
kalamu-cli run -p Lettres --sample 3 --spread scans
```

### Les décisions rapides (`--questions`, `--questions-file`) {#decisions-rapides}

Une décision rapide pose des questions fermées à chaque fichier (*Cette page est-elle manuscrite ?*,
*De quel type de document s’agit-il ?*, *Est-elle lisible ?*) et garde, pour chaque image ou page,
la probabilité de chaque réponse plutôt qu’un texte. Elle passe par **Gemini Decision 2** de Google,
avec une clé Gemini (images, pages de PDF, textes, enregistrements audio en morceaux de 20 minutes
au plus, fichiers vidéo jusqu’à 50 Mo en entier, et liens YouTube publics) ; ou, avec `--model
d1-2b`, par **d1-2B** de Liquid AI sur cet ordinateur (textes et images), `--model d1-omni-2b`
par **d1-Omni-2B** (qui ajoute les enregistrements audio en morceaux de 4 minutes au plus — fiable
sur les événements sonores et la langue parlée, moins sûr sur de longs passages parlés) ou
`--model nemotron-3.5-decision-8b` par **Nemotron 3.5 Decision 8B** de NVIDIA (texte seul, dès
16 Go, licence ouverte permissive OpenMDW-1.1), une fois
que `kalamu-cli offline download d1-2b`, `d1-omni-2b` ou `nemotron-3.5-decision-8b` l’a téléchargé : rien n’est envoyé ni payé,
et `--resolution` ne s’applique pas à eux
([Travailler hors ligne](offline.md#decisions-rapides-sur-cet-ordinateur)) ; ou par un modèle de
décision d’un serveur à vous qui a réussi son essai
([Décision rapide](quick-decision.md#sur-un-serveur-a-vous)), nommé avec `--model
<SERVER-ID>/<MODEL>` comme `kalamu-cli servers` et `models` l’affichent : rien à payer, pas de
`--resolution`, au plus 64 questions, et des images et pages de PDF seulement pour un modèle dont
l’essai a lu l’image.

`--task quick_decision` (ou `quick-decision`) pose un jeu de questions enregistré dans Kalamu (dans
**Prompts** › **Jeux de questions** de l’application, ou avec `kalamu-cli questions`), nommé avec
`--questions <SET>` : son nom, en majuscules ou non, ou son identifiant. Ou bien il prend ses
questions dans un fichier de listes de questions tel que Kalamu l’exporte (`kalamu-questions`),
donné avec `--questions-file <FILE>` : la première liste du fichier, ou celle que nomme
`--question-set <NAME>`, en majuscules ou non, quand il en contient plusieurs. Donnez l’un ou
l’autre, pas les deux. Images, PDF, textes, enregistrements audio, fichiers vidéo et liens YouTube
sont lus, fichiers et dossiers comme plus haut, ou les documents d’un projet avec `--project`.

```bash
kalamu-cli run --task quick_decision --questions "Pages d’archives" scans
kalamu-cli run --task quick_decision --questions-file pages.json --dry-run scans
kalamu-cli run --task quick_decision --questions-file pages.json --question-set "Pages d’archives" --resolution low --out resultats scans
kalamu-cli run --task quick_decision --model d1-2b --questions "Archive pages" scans
kalamu-cli run --task quick_decision --questions "Pages d’archives" --model own-1a2b3c4d/d1-2b scans
```

- Chaque image et chaque page d’un PDF fait une requête, un texte une seule requête en entier. Une
  page de PDF est envoyée comme image seule, sans la couche de texte qu’elle peut contenir.
- `--resolution <LEVEL>` : la finesse avec laquelle Gemini lit images et pages, `low` (basse),
  `medium` (moyenne, par défaut) ou `high` (haute) ; un modèle de décision d’un serveur n’a pas ces
  niveaux. Plus elle est haute, mieux se lisent les petites
  écritures, et plus cela coûte : l’estimation compte 280, 560 ou 1 120 jetons par page, plus les
  questions envoyées avec chaque requête, à 0,10 $ le million de jetons ; les réponses ne sont pas
  facturées.
- À la fin, la réponse de chaque fichier à chaque question s’affiche avec sa probabilité : pour un
  oui ou non, la page la plus susceptible de dire oui ; pour un choix, l’option la plus probable ;
  pour une échelle, le niveau le plus probable et le niveau moyen. Avec `--json`, une ligne
  `decision` par fichier donne les réponses combinées et les probabilités de chaque page.
  `kalamu-cli text <JOB>` affiche de nouveau les mêmes lignes pour un traitement terminé (`--source` pour
  un seul fichier).
- La fiche du traitement nomme le jeu de questions d’où viennent ses questions. Poser les mêmes
  questions sous un autre nom relit les réponses déjà payées : le nom ne fait pas partie de ce que
  le cache compare.
- Les résultats sont un tableau (`csv`, et `xlsx` pour Excel), une ligne par fichier avec une
  colonne par réponse et par probabilité, et les probabilités de chaque page (`json`) ; les trois
  sont écrits sauf si `--format` en nomme certains.
- `pipelines new` prend aussi `--questions`, `--questions-file`, `--question-set` et `--resolution` : les questions
  sont gardées dans la configuration, et `run -p` les pose de nouveau.

### Garder et écarter selon un seuil (`decide`) {#garder-et-ecarter}

`decide <JOB>` fait ce que fait **Trier et décider** sur la page d’une décision rapide terminée
([Décision rapide](quick-decision.md#trier-et-decider)) : les fichiers triés selon une ou plusieurs
questions, gardés à partir d’un seuil, écartés en dessous d’un autre, les autres laissés à vérifier.

```bash
kalamu-cli decide 3f2a91c0 --question handwritten --keep-at 0.8 --set-aside-below 0.3 --dry-run
kalamu-cli decide 3f2a91c0 --question kind=letter --keep-at 0.8 --set-aside-below 0.3
kalamu-cli decide 3f2a91c0 --question legible --keep-at 2.5 --set-aside-below 1.5 --list check
kalamu-cli decide 3f2a91c0 --question handwritten --keep-at 0.8 --set-aside-below 0.8 --list kept --out gardes.txt
```

- `--question <KEY>` nomme la question par sa clé, telle que le jeu de questions l’écrit. `--question
  KEY=OPTION` mesure une option d’un choix, par sa probabilité ; `--question KEY=no` le *non* d’un
  oui ou non, pour garder les fichiers que la réponse exclut. Pour un oui ou non, un fichier de
  plusieurs pages compte par sa page qui a le plus de chances de dire oui ; pour une échelle, les
  seuils sont des niveaux moyens, de 1 au nombre de niveaux. Des seuils hors des bornes ou croisés
  sont refusés, avec le code de sortie 2.
- [Plusieurs questions](#plusieurs-questions-a-la-fois) trient les fichiers ensemble.
- Un fichier sans réponse, toutes ses pages refusées ou en échec, reste toujours à vérifier ; de
  même pour un fichier dont une page n’a pas été lue, sauf si une page déjà lue suffit : pour un oui ou
  non, une page qui dit oui.
- `--dry-run` affiche les trois nombres (*Kept: 812 · To check: 97 · Set aside: 3,104*) et ne pose
  aucune étiquette ; avec `--json`, une ligne `file` par fichier avec sa valeur, son groupe et la
  décision que porte son document, puis une ligne `counts`.
- `--list kept`, `check` ou `set-aside` affiche les fichiers d’un groupe, un chemin par ligne, et ne
  pose aucune étiquette. `--out <FILE>` les écrit dans un fichier, que lit `run --files-from`
  ([un exemple](command-line-scripts.md#trier-puis-lire)) ; ajoutez `--replace` pour écrire
  par-dessus un fichier déjà là. Une fois qu’ils sont étiquetés,
  [`projects continue`](command-line-projects.md#continuer) les confie à une configuration et garde la
  trace de ce qui a continué.
- Sans eux, les documents des fichiers gardés reçoivent l’étiquette *Gardé* et ceux des fichiers
  écartés *Écarté*, dans la langue d’interface de `settings` (les étiquettes d’un tri des
  documents), et le tri est gardé comme mémo sur le traitement dans chaque projet (question,
  option, seuils, nombres, date, modèle exact). Les fichiers du traitement doivent être des
  documents d’un projet (`run --project`, ou
  [`projects link`](command-line-projects.md#traitements-lies)) ; sinon `decide` le dit, avec le
  code de sortie 2. Une décision prise à la main reste telle quelle sauf avec
  `--overwrite-by-hand` ; les fichiers à vérifier gardent la leur sauf avec `--clear-to-check`.
  Quand les réponses viennent de plus d’un modèle exact, une note le dit d’abord.
- `--sample <FILES>` ajoute au mémo ce qu’un échantillon de ce nombre de fichiers, décidés à la
  main, dit des seuils (voir `calibrate` ci-dessous). Avec `--compare-with <FILE>`, le mémo
  inscrit aussi l’accord inter-codeurs mesuré face au fichier CSV ou TSV d’un collègue.
- Rien n’est envoyé et rien n’est dépensé.

### Plusieurs questions à la fois {#plusieurs-questions-a-la-fois}

Répétez `--question` pour trier selon plusieurs, comme le fait **Trier aussi selon une autre
question** : ici, les articles situés dans l’un de cinq pays qui parlent aussi d’un pèlerinage.

```bash
kalamu-cli decide 3f2a91c0 --question in_five_countries --question pilgrimage --keep-at 0.7 --set-aside-below 0.3
kalamu-cli decide 3f2a91c0 --question kind=letter --question kind=telegram --any --keep-at 0.7 --set-aside-below 0.3
```

- Un fichier est gardé quand toutes les questions le gardent, et écarté dès que l’une l’écarte. Avec
  `--any`, il est gardé dès que l’une le garde, et écarté quand toutes l’écartent. Sinon, il reste à
  vérifier.
- Donnez chaque seuil une fois pour toutes les questions, ou une fois pour chacune, dans leur ordre :
  `--keep-at 0.7 --keep-at 2.5`.
- Les nombres sont donnés pour chaque question seule, puis pour toutes ensemble. Le mémo et `--json` les
  portent aussi, chaque question avec ses seuils.

### Vérifier les seuils sur un échantillon (`calibrate`) {#verifier-les-seuils}

`calibrate <JOB> --question <KEY>` fait ce que fait **Vérifier les seuils sur un échantillon…**
([Décision rapide](quick-decision.md#verifier-les-seuils-sur-un-echantillon)) : il tire les fichiers
à décider, lit les décisions que vous avez prises à la main, et dit ce que chaque seuil classe bien.

```bash
kalamu-cli calibrate 3f2a91c0 --question handwritten --to-decide --out a-decider.txt
kalamu-cli projects decide lettres keep "Lettre 12"                       # puis chacun des autres
kalamu-cli calibrate 3f2a91c0 --question handwritten --most-wrong 5
kalamu-cli calibrate 3f2a91c0 --question handwritten --question kind=letter --most-wrong 5
kalamu-cli calibrate 3f2a91c0 --question handwritten --export-sample vierge.csv
kalamu-cli calibrate 3f2a91c0 --question handwritten --compare-with collegue.csv
```

- `--sample <FILES>` dit combien de fichiers sont tirés (**Fichiers à décider**) ; `--to-decide`
  affiche ceux dont vous n’avez pas encore décidé, un chemin par ligne, ou les écrit avec `--out` (et
  `--replace`). Les réponses du modèle ne sont pas affichées avec eux.
- `--most-wrong <PERCENT>` est la part de fichiers mal classés que les seuils proposés peuvent
  laisser (5 par défaut) ; `--keep-at` avec `--set-aside-below` dit ce que vos seuils classent bien.
- Avec [plusieurs questions](#plusieurs-questions-a-la-fois), décidez de chaque fichier pour toutes
  ensemble. Kalamu propose une paire de seuils par question ; donnez aussi `--keep-at` et
  `--set-aside-below` pour mesurer vos propres seuils à côté de la proposition.
- `--export-sample <FILE>` écrit un CSV vierge sans probabilités (`file,decision,source_id`) pour
  un collègue, et `--export-decisions <FILE>` écrit la même feuille avec vos décisions prises à la
  main (ajoutez `--replace` pour remplacer un fichier existant).
- `--compare-with <FILE>` compare vos décisions prises à la main sur l’échantillon avec le fichier
  CSV ou TSV d’un collègue, et affiche l’accord exact, le kappa de Cohen, les comptes 2×2 et chaque
  désaccord.
- Rien n’est étiqueté, envoyé ni dépensé ; `decide` applique les seuils.

### Le texte d’un traitement terminé (`--text-of`) {#texte-dun-traitement-termine}

`--text-of <JOB>` lit, au lieu de fichiers, le texte d’un traitement terminé tel que vous l’avez
corrigé, figé comme le fige **Utiliser ce texte dans un nouveau traitement** : les corrections
faites ensuite ne parviennent pas au nouveau traitement, et les fichiers ne sont pas relus. C’est
pour une configuration dont la tâche lit du texte : une analyse, une correction, une traduction.
`--setup <SETUP>` désigne le modèle d’une comparaison dont lire le texte, et `--source <FILE>` un
seul fichier du traitement. Les résultats vont à côté des fichiers d’origine, sauf si la
configuration ou `--out` désigne un dossier.

```bash
kalamu-cli run -p Resume --text-of 3f2a91c0
```

## Surveiller un dossier (`watch`) {#watch}

`watch` lit chaque nouveau fichier qui arrive dans un dossier, dès qu’il est complet, jusqu’à ce que
vous appuyiez sur <kbd>Ctrl</kbd>+<kbd>C</kbd>. C’est pour un scanner dont le programme enregistre
toutes ses numérisations dans le même dossier, ou pour des enregistrements que vous y copiez au fur et
à mesure. L’application elle-même ne lance jamais un traitement seule.

```bash
kalamu-cli watch scans --pipeline Lettres
kalamu-cli watch scans -p Lettres --out resultats --ceiling 10 --existing
```

La surveillance dit d’abord à qui les fichiers sont envoyés et ce qu’elle peut dépenser, et demande
une seule fois votre consentement s’il le faut. Puis elle attend. Les fichiers arrivés ensemble sont
lus dans un même traitement, qu’elle suit comme le fait `run` et qui figure dans **Traitements** comme
les autres.

- `--existing` : lire aussi les fichiers déjà dans le dossier que la configuration n’a pas encore lus,
  pour ce qui est arrivé quand aucune surveillance ne tournait. Sans cette option, ils restent tels
  quels.
- `--ceiling <USD>` : la dépense maximale de toutes ses lectures réunies : la surveillance s’arrête là
  (code `7`). Sans cette option, la limite est **Arrêter un traitement à ($US)** dans **Paramètres ›
  Dépenses**.
- `--settle <SECONDS>` : combien de temps un fichier doit rester tel quel avant d’être lu, 5 secondes
  par défaut. Pour un scanner qui ajoute chaque page au même fichier, donnez plus que le temps entre
  deux pages.
- `--turn`, `--split-double-pages`, `--fold` : préparer chaque numérisation comme
  [le fait `run`](#images-couchees-et-doubles-pages), pour un scanner qui enregistre ses pages couchées.
- `--bibliography-pages` : ne lire que les pages où chaque nouvelle publication imprime sa bibliographie, comme
  [le fait `run`](#certaines-pages). Celle où aucune n’est trouvée est nommée, et n’est pas lue.
- `--out <FOLDER>` : écrire les résultats dans ce dossier, plutôt que là où le prévoit la configuration.
  Ils peuvent aussi rester à côté des numérisations : ce que Kalamu a écrit n’est jamais lu à son tour.
- `--allow-send` : accepter, tant que dure la surveillance, les fournisseurs auxquels la configuration
  envoie au départ. Si la configuration changeait ensuite de fournisseur, la surveillance s’arrêterait
  sans rien y envoyer.

**Ce qui ne l’arrête pas.** Une page en échec, un fichier illisible ou un fichier d’un projet gardé sur
cet ordinateur est signalé, et la surveillance passe au suivant. Une connexion perdue ou un disque
retiré est attendu jusqu’à son retour, et un autre `kalamu-cli` jusqu’à ce qu’il ait fini.

**Ce qui l’arrête.** <kbd>Ctrl</kbd>+<kbd>C</kbd> met en pause le traitement en cours et arrête la
surveillance (code `130`) ; `resume` continue ce traitement. La surveillance s’arrête aussi quand un
traitement en pause attend votre décision, ou quand plus rien ne pourrait être lu : la configuration
supprimée, une clé manquante, un consentement retiré.

Vous pouvez ouvrir et fermer Kalamu pendant qu’elle attend : si Kalamu est ouvert, c’est l’application
qui fait chaque traitement. L’ordinateur peut se mettre en veille entre deux fichiers, et ce qui est
arrivé entre-temps est lu au réveil. Sous Windows, arrêtez la surveillance avant de mettre Kalamu à
jour, car elle tient son programme occupé.

Une configuration dont le rythme est `economy` est refusée, car ses réponses peuvent prendre un jour :
lisez plutôt tout le dossier de temps en temps avec [`run --only-new`](#seulement-le-nouveau).

## Suivre les traitements (`jobs`, `status`, `resume`, `retry`) {#suivre-les-traitements}

Ces commandes font ce que montrent et proposent **Traitements** et la page d’un traitement.

```bash
kalamu-cli jobs                    # tous les traitements, les plus récents d’abord
kalamu-cli status 3f2a91c0         # un traitement en détail
kalamu-cli resume 3f2a91c0 --ceiling 5
kalamu-cli retry 3f2a91c0
```

- `jobs` liste tous les traitements, les plus récents d’abord, avec leur identifiant court, leur
  état (et pourquoi Kalamu l’a mis en pause, le cas échéant), leurs pages ou parties lues et leur total,
  leur coût et leur nom.
- `status <JOB>` donne d’un traitement son identifiant complet, sa tâche, son état, ses pages ou parties,
  son coût et son plafond, ses modèles et ses fichiers. Les noms de fichiers et les libellés de
  modèles qu’il liste sont ceux que prennent `text`, `export` et `compare`. Il nomme aussi les pages à
  vérifier : une réponse tronquée, une transcription sans ses locuteurs, aux temps étranges ou avec des
  minutes sans paroles, une traduction revenue telle quelle ou qui a des
  [passages à relire](#traduction-et-original), et des mots en
  [lettres d’un autre alphabet](review.md#ce-qui-peut-mal-tourner-et-comment-kalamu-vous-le-dit).
  `run`, `watch`, `resume` et `retry` les nomment à la fin du traitement, et comptent ce qui a été
  tronqué après ce qui a échoué (*4 of 4 pieces done, 0 failed, 1 cut off*). Pour un traitement issu des
  [documents gardés](command-line-projects.md#continuer) d’un projet, il nomme la sélection.
- `resume <JOB>` fait ce que fait **Reprendre** : un traitement en pause, interrompu ou inachevé
  repart là où il s’est arrêté. Ce qui a été lu vient de ce que Kalamu a gardé, et n’est jamais
  envoyé ni payé deux fois. `--ceiling <USD>` donne au traitement un nouveau plafond, et
  `--allow-send` accepte ses fournisseurs pour cette exécution.
- `retry <JOB>` fait ce que fait **Relancer les pages en échec** : les pages ou parties en échec sont remises
  en file et le traitement est suivi jusqu’à sa fin, avec les options et les refus de `resume`. Les
  fichiers des documents auxquels elles appartiennent sont écrits à nouveau ; ceux des autres
  documents restent tels quels. Un traitement sans page ni partie en échec est refusé (code `2`).

Un traitement mis en pause par <kbd>Ctrl</kbd>+<kbd>C</kbd> (code `130`), à son plafond ou au-delà
de son estimation (code `7`) se reprend avec `resume`, ou avec **Reprendre** dans l’application.

## Arrêter un traitement que fait l’application (`pause`, `cancel`) {#arreter-un-traitement}

Tant que Kalamu est ouvert, c’est lui qui fait tous les traitements, ceux que lance un terminal
compris. Ces commandes font ce que font **Mettre en pause** et **Annuler** dans la page du
traitement, depuis n’importe quel terminal ou un script.

```bash
kalamu-cli pause 3f2a91c0
kalamu-cli cancel 3f2a91c0
```

- `pause <JOB>` : les pages en cours se terminent d’abord, et sont gardées. Redonnée pendant
  qu’elles se terminent, la commande fait ce que fait **Arrêter maintenant** : elle interrompt
  aussitôt le travail sur cet ordinateur ou sur l’un de vos serveurs.
- `cancel <JOB>` : les pages déjà envoyées se terminent d’abord, et sont payées.

Les deux rendent la main aussitôt, avant que le traitement soit arrêté : `status` dit quand il
l’est. Ce qui a été lu est gardé, et `resume` reprend le reste. Un traitement qui ne tourne pas est
refusé (code `2`).

Quand Kalamu est fermé, un traitement ne tourne que tant que la commande `kalamu-cli` qui l’a lancé
le suit : <kbd>Ctrl</kbd>+<kbd>C</kbd>, dans son propre terminal, est la façon de l’arrêter.

## Renommer et supprimer des traitements {#renommer-et-supprimer}

- `rename <JOB> <NAME>` fait ce que fait **Renommer** dans la page du traitement. Les fichiers que
  le traitement a écrits gardent leur nom.
- `delete <JOB>...` fait ce que fait **Supprimer**, pour un ou plusieurs traitements, tous ou
  aucun : leurs résultats quittent Kalamu, et un lot qui attend encore chez un fournisseur y est
  d’abord arrêté pour ne pas être facturé. Les fichiers que les traitements ont écrits restent sur
  le disque. La commande demande d’abord, ou prend `--yes`.

```bash
kalamu-cli rename 3f2a91c0 "Carton 12"
kalamu-cli delete 3f2a91c0 7b1e0d44 --yes
```

## Le texte d’un traitement (`text`) {#le-texte-dun-traitement}

`text <JOB>` écrit le texte d’un traitement sur la sortie standard, comme **Copier le texte** le
copie dans la relecture : ce que contiennent ses fichiers `.txt`, vos corrections et les noms des
locuteurs compris, avec des repères de page pour un document de plusieurs pages. Rien n’est envoyé
et aucun fichier n’est écrit. Avec plusieurs fichiers, chacun commence par `==> nom <==`.

```bash
kalamu-cli text 3f2a91c0 > carton12.txt
kalamu-cli text 9b1c22e4 --setup "Gemini 4 Carbon" --source lettre.pdf
```

- `--source <FILE>` : un seul fichier du traitement, par son nom tel que `status` le liste.
- `--setup <SETUP>` : le modèle dont écrire le texte, dans un traitement qui en compare plusieurs
  (nécessaire alors).
- `--original` : le texte du fichier lui-même tel que Kalamu l’a lu, pour un fichier texte,
  Markdown, CSV, Word, LibreOffice, RTF, EPUB ou HTML, plutôt qu’un résultat.

## Exporter les résultats (`export`) {#exporter}

`export <JOB> <FORMAT>` écrit les résultats d’un traitement à partir de ce qui est enregistré, avec
les corrections faites dans l’application, comme la page du traitement écrit ses fichiers
([Exporter et citer](export.md)). Rien n’est envoyé.

```bash
kalamu-cli export 3f2a91c0 docx --to resultats
kalamu-cli export 3f2a91c0 alto --to resultats --source lettre.pdf
```

- `<FORMAT>` : `txt`, `markdown`, `docx`, `json`, `srt`, `vtt`, `csv`, `xlsx`, `searchable-pdf`,
  `alto`, `page-xml` ou `tei` ; pour une [bibliographie](#references-publication), `bibtex`, `ris` ou
  `csl-json` aussi. Les formats qui ont besoin de la place des mots ou des blocs
  (`searchable-pdf`, `alto`, `page-xml`) ne s’écrivent que si le modèle du traitement l’a donnée, ou
  si le traitement corrige une extraction qui l’a donnée. Un format qui ne convient pas à la tâche du
  traitement (des sous-titres pour une extraction de texte) est refusé.
- `--to <FOLDER>` : le dossier où écrire ; le dossier courant par défaut.
- `--source <FILE>` : un seul fichier du traitement, par son nom tel que `status` le liste, sous le
  nom qu’il a quand tout le traitement est écrit.
- `--replace` : remplacer les fichiers déjà présents dans le dossier sous les mêmes noms. Sans elle,
  `export` les nomme et n’écrit rien (code `2`).

Les fichiers prennent les noms que l’application donne aux fichiers du traitement : le nom de la
source, le libellé du modèle quand le traitement en compare plusieurs, et la terminaison de la
tâche, comme `lettre.corrected.txt`, `lettre.analysis.csv` ou `lettre.translated.fr.docx`. Deux
sources dont les noms se rencontrent dans le dossier y sont numérotées, `scan` puis `scan (2)`, et
un fichier que le traitement a lu n’est jamais remplacé. `export` n’écrit que le format demandé : pas de
`provenance.json` à côté, et les fichiers du traitement lui-même restent tels quels.

## Comparer des modèles (`compare`) {#comparer}

Ces commandes font ce que propose la page d’un traitement terminé : **Comparer avec un autre
modèle**, ses taux d’erreur et la lecture côte à côte de la relecture
([Vérifier les résultats](review.md#comparer-des-modeles)).

### Un autre modèle sur un traitement terminé (`compare with`) {#un-autre-modele}

`compare with <JOB> --model <MODEL>` fait ce que fait **Comparer avec un autre modèle** dans la page
d’un traitement : un nouveau traitement qui lit les fichiers du traitement avec un autre modèle, ou
avec le même modèle interrogé autrement (`--prompt` pour un autre prompt, `--reasoning` pour un
autre niveau de **Réflexion**). Le même modèle interrogé de la même façon est refusé.

```bash
kalamu-cli compare with 3f2a91c0 --model gemini-4-carbon --estimate
kalamu-cli compare with 3f2a91c0 --model gemini-4-carbon --reasoning low
```

- Par défaut, comme la fenêtre de l’application le propose d’abord, seuls les fichiers que vous avez
  corrigés ou marqués comme relus sont comparés (**Seulement les documents corrigés ou relus**).
  `--all` les prend tous, et `--file <FILE>`, répété, ceux que vous nommez.
- Les modèles du traitement précédent sont repris tels qu’ils ont tourné, et ce qu’ils ont lu vient
  de ce que Kalamu a gardé : seul le nouveau modèle est payé. `--estimate` affiche le prix et
  s’arrête, sans rien créer ni envoyer.
- Les corrections du traitement précédent sont figées comme référence de la comparaison au moment
  où elle est créée : ses taux d’erreur se mesurent par rapport à elles.
- Le nouveau traitement rejoint les projets où sont les documents du traitement précédent, puis
  tourne et est suivi comme `run` suit un traitement. `--name` et `--ceiling` fonctionnent comme
  pour `run` ; un fournisseur que vous n’avez pas accepté demande `--allow-send`, et un projet gardé
  sur cet ordinateur est refusé avant toute chose.

Des documents choisis ensemble dans la page d’un projet se comparent avec
[`projects compare`](command-line-projects.md#comparer-des-documents).

### Taux d’erreur, accord et différences {#taux-derreur}

```bash
kalamu-cli compare reviewed 9b1c22e4
kalamu-cli compare scores 9b1c22e4
kalamu-cli compare scores 9b1c22e4 --file lettre.pdf
kalamu-cli compare agreement 7b1e0d44
kalamu-cli compare diff 9b1c22e4 --file lettre.pdf --setup "Gemini Helium" --with "Gemini 4 Carbon"
kalamu-cli compare diff-files lecture-a.txt lecture-b.txt
```

Aucune de ces commandes n’envoie quoi que ce soit.

- `compare reviewed <JOB>` : les fichiers d’un traitement que vous avez corrigés ou marqués comme
  relus, et combien de pages : ce par rapport à quoi une comparaison faite à partir de lui est
  notée.
- `compare scores <JOB>` : les taux d’erreur par caractère et par mot (CER, WER), modèle par modèle,
  sur tout le traitement et fichier par fichier, comme la page du traitement les montre, par rapport
  aux pages que vous avez corrigées ou marquées comme relues (pour une comparaison faite à partir
  d’un travail terminé, par rapport à la référence figée à sa création, chaque traitement d’où elle
  vient étant nommé ; `against.from` avec `--json`). `--file <FILE>` donne ceux d’un fichier, avec
  l’écart entre les modèles page par page, comme les **Scores** de la relecture ; pour un
  enregistrement, partie par partie, chacune désignée par ses temps, et sur tout l’enregistrement
  pour deux modèles qui l’ont découpé autrement. Pour du texte lu sur des pages et dans des
  enregistrements.
- `compare agreement <JOB>` : à quel point les modèles d’une analyse s’accordent, champ par champ :
  pour un choix, la part des documents qui reçoivent la même réponse et le kappa de Cohen ; pour une
  liste, le recouvrement des éléments. Rien pour un traitement d’un seul modèle.
- `compare diff <JOB> --setup <SETUP> --with <SETUP>` : là où deux modèles d’un traitement lisent un
  fichier différemment, leurs textes tels que vous les avez corrigés comparés mot à mot, comme la
  relecture les met côte à côte. `--file` désigne le fichier quand le traitement en a lu plusieurs.
  Ce que seul le premier lit est marqué `[-…-]`, ce que seul le second lit `{+…+}` ; guillemets
  courbes et droits comptent pour les mêmes, comme les deux façons dont un ordinateur écrit une lettre
  accentuée.
- `compare diff-files <LEFT> <RIGHT>` fait de même pour deux fichiers texte à vous.

## Après un essai (`sample`) {#essais-sample}

Après un traitement lancé avec [`--sample`](#essai), ces commandes font ce que propose sa page.
Chacune dit d’abord son prix ; `--estimate` s’arrête là, sans rien créer ni envoyer. Les pages lues
par l’essai viennent de ce que Kalamu a gardé, sans frais. Le nouveau traitement rejoint les projets
de l’essai et est suivi comme `run` suit un traitement ; `--name`, `--ceiling` et `--allow-send`
fonctionnent comme pour `run`, et un projet gardé sur cet ordinateur est refusé avant toute chose.

```bash
kalamu-cli sample rest 3f2a91c0 --estimate
kalamu-cli sample rest 3f2a91c0
kalamu-cli sample compare 3f2a91c0 --model gemini-4-carbon
```

- `sample rest <JOB>` fait ce que fait **Lancer le reste avec** l’un des modèles de l’essai : toutes
  les pages de ses documents, celles qu’il a lues prises dans ce que Kalamu a gardé.
  `--setup <SETUP>` choisit le modèle quand l’essai en a fait tourner plusieurs. Le nouveau
  traitement s’appelle « … (every page) ». Un traitement qui n’est pas un essai est refusé.
- `sample compare <JOB> --model <MODEL>` relit les pages de l’essai avec un autre modèle, à côté des
  siens et interrogé de la même façon. Comme la fenêtre de l’application le propose d’abord, seuls
  les fichiers corrigés ou marqués comme relus sont comparés s’il y en a ; `--all` les prend tous.
  Le nouveau traitement s’appelle « … (compared) ».

Tirer au hasard des pages à relire dans un projet, c’est
[`sample review`](command-line-projects.md#liste-de-relecture).

## Des sous-titres comme transcriptions (`transcripts`) {#transcripts}

`transcripts` [importe une transcription déjà faite](transcribe.md#importer-une-transcription) depuis des
fichiers `.srt` et `.vtt`. Aucun modèle n’est interrogé et rien n’est envoyé.

```bash
kalamu-cli transcripts check entretien.srt
kalamu-cli transcripts import entretien.srt --recordings-beside --project "Entretiens"
kalamu-cli transcripts pair e7bcdde3 entretien.mp3
kalamu-cli run --text-of e7bcdde3 --pipeline "Entretien en français"
```

- `check <FILE>…` dit ce que contient chaque fichier : combien de sous-titres, le premier et le dernier,
  qui parle, ce qui ne serait pas gardé, et l’enregistrement qui se trouve à côté. Un sous-titre illisible
  est désigné avec sa ligne (code `6`). Rien n’est gardé.
- `import <FILE>…` fait des fichiers un seul traitement terminé, ou aucun quand l’un d’eux est illisible.
  `--name <NAME>` lui donne un nom. `--project <PROJECT>` met les transcriptions dans un projet, et
  `--collection <COLLECTION>` dans l’une de ses collections. `--language <CODE>` note les langues parlées.
- `--recording <RECORDING>` associe un fichier à son enregistrement, et `--recordings-beside` chaque
  fichier à celui qui porte son nom dans le même dossier. Un enregistrement trop court ou trop long pour ses
  sous-titres est associé aussi, et c’est dit : `check` le dit d’abord.
- Les noms écrits avant les paroles et qui reviennent sont lus comme des locuteurs. `--speaker <NAME>`,
  répété, dit plutôt qui ils sont, et `--no-speakers` laisse tous les noms parmi les paroles.
- `pair <JOB> <RECORDING>` donne plus tard son enregistrement à une transcription, et `pair <JOB> --none` le
  retire. `--source <FILE>` dit pour quel fichier, quand le traitement en a plusieurs.

## Des fichiers PAGE et ALTO XML (`ocr`) {#ocr}

`ocr` [importe des extractions PAGE XML et ALTO XML](extract-text.md#importer-page-alto-xml) hors
ligne, avec association facultative d’une numérisation ou d’un PDF. Aucun modèle n’est interrogé et
rien n’est envoyé.

```bash
kalamu-cli ocr check folio-01.page.xml folio-02.page.xml
kalamu-cli ocr import folio-01.page.xml folio-02.page.xml --name "Folio 1" --scan folio.pdf --project "Archives"
kalamu-cli ocr import numero.alto.xml --scans-beside
kalamu-cli ocr pair 3f2a91c0 folio.pdf
kalamu-cli export 3f2a91c0 alto --to sorties/
```

- `check <FILE>…` examine chaque fichier XML sans rien enregistrer : format et schéma, nombre de
  pages, zones, lignes et mots, logiciel créateur, ordre de lecture et sens d’écriture, première et
  dernière ligne, notes sur les pertes de format, et numérisation ou PDF repéré à côté (avec les
  avertissements sur le nombre de pages ou les proportions). Un XML mal formé indique l’élément et
  la ligne (code `6`).
- `import <FILE>…` crée un traitement terminé (tout ou rien). Plusieurs fichiers XML d’une page
  sont réunis en un seul document ordonné par défaut (`--document-name <NAME>` pour le nommer, ou
  `--separate` pour garder chaque fichier à part). `--name <NAME>` nomme le traitement, `--language
  <CODE>` note les langues, et `--project <PROJECT>` / `--collection <COLLECTION>` l’ajoute à un
  projet.
- `--scan <FILE>` (répétable pour des images de pages) associe un PDF ou des scans au document
  importé, et `--scans-beside` associe à chaque document les fichiers correspondants trouvés à côté
  du XML.
- `pair <JOB> <SCAN>…` associe plus tard une numérisation, un PDF ou des images de pages ordonnées,
  et `pair <JOB> --none` retire l’association (`--source <FILE>` désigne un document si le
  traitement en a plusieurs).

## Analyser un entretien (`interview`) {#entretien}

`interview <JOB>` fait ce que fait **Analyser cet entretien** sur la transcription d’un traitement
terminé, telle que vous l’avez corrigée, figée comme la fenêtre la fige
([Ce que Kalamu sait faire](analyse.md#un-entretien)). Les réglages, la question, les formats et le
nom viennent du même code que la fenêtre de l’application.

```bash
kalamu-cli interview 3f2a91c0 --question "Comment les jeunes commerçants trouvent leurs premiers clients" --theme "Tontines" --theme "Aide de la famille"
kalamu-cli interview 3f2a91c0 --prompt interview_life_history --project entretiens --counter-reading --dry-run
```

- `--question` correspond à **Sur quoi porte votre recherche ?** ; `--theme`, répété, à **Vos
  propres thèmes ou votre guide d’entretien** ; `--counter-reading` à **Inclure une
  contre-lecture**.
- `--prompt` est l’**Approche d’analyse** : `interview` (par défaut), `interview_emic`,
  `interview_interactional`, `interview_life_history`, `interview_focus_group` ou
  `quasi_identifiers`, ou une description gardée dans l’application, qui porte sa propre question.
- `--project` lie le traitement à un projet, comme quand la fenêtre est ouverte depuis lui.
- `--setup <SETUP>` lit le texte d’un modèle dans une comparaison, `--source <FILE>` un seul fichier
  du traitement.
- `--model` choisit le modèle (sinon le premier choix de la fenêtre), et `--language` les langues
  dans lesquelles répondre (sinon celle du texte).

Le texte est envoyé au fournisseur du modèle. `--dry-run` affiche l’estimation et s’arrête ;
`--name`, `--ceiling` et `--allow-send` fonctionnent comme pour `run`. Une transcription trop longue
pour le modèle est refusée avant tout envoi : choisissez-en un autre avec `--model`. Le traitement
est suivi jusqu’à sa fin comme `run` en suit un.

Trier les documents d’un projet selon une question, c’est
[`projects screen`](command-line-projects.md#tri) ; analyser une copie pseudonymisée,
[`projects pseudonyms analyse`](command-line-projects.md#pseudonymes).

## Les pièces d’une table des matières (`units`) {#pieces}

`units <JOB>` liste les **Pièces** d’une table des matières, chaque article, lettre ou pièce sous la
forme de pages de son document, numérotées comme la liste de la relecture les numérote, et fait ce
que fait cette liste. Les pages s’écrivent comme Kalamu les lit, dans l’ordre de lecture :
`1, 3-5, 8 (left)`. Rien n’est envoyé.

```bash
kalamu-cli units 5d0b9e13                       # les pièces, leurs pages, les pages partagées
kalamu-cli units 5d0b9e13 seed                  # Créer les pièces à partir des entrées, une fois
kalamu-cli units 5d0b9e13 edit 3 --title "Lettre de Kankan" --pages "4-5"
kalamu-cli units 5d0b9e13 add --title "Avis" --pages 9
kalamu-cli units 5d0b9e13 join 4                # la pièce 4 et la suivante
kalamu-cli units 5d0b9e13 split 6 --at 2        # la pièce 6 garde ses deux premières pages
kalamu-cli units 5d0b9e13 delete 7
kalamu-cli units 5d0b9e13 export pieces --unit 3 --unit 4
```

- `--source <FILE>` désigne le fichier du traitement quand il en a lu plusieurs, `--setup <SETUP>`
  le modèle quand il en a comparé plusieurs.
- `seed` fait ce que fait **Créer les pièces à partir des entrées** : une pièce par entrée de la
  table des matières corrigée, avec son titre, ses pages et ses champs ; les entrées qu’il n’a pas
  pu placer sont nommées. Il ne sert qu’une fois : ensuite les pièces sont à vous, et corriger les
  entrées ne les change pas.
- `edit` correspond à **Corriger** (le titre, les pages, ou les deux), `add` à **Ajouter une pièce**
  en fin de liste, `join` à **Joindre à la suivante**, `split` à **Scinder** (la seconde pièce
  commence après les pages que la première garde, `--at`), et `delete` à **Retirer**.
- Une pièce se désigne par son numéro dans la liste, par son titre ou par les premiers caractères de
  son identifiant. Un nombre est toujours une place dans la liste : quand la liste n’a pas cette place,
  la commande est refusée (code `8`) et rien ne change. Pour un titre ou un identifiant fait de
  chiffres, écrivez `title:1957` ou `id:3012`.
- `export <FOLDER>` correspond à **Exporter** : les pages de chaque pièce en PDF dans le dossier,
  avec leur liste en classeur Excel, en CSV et en JSON (`<document> units.xlsx`…) ; toutes les
  pièces sans `--unit`. Les fichiers déjà présents sont gardés et les nouveaux numérotés. Seules
  les pièces d’un PDF se découpent pour l’instant.

## Les références d’une publication (`references`) {#references-publication}

Un traitement avec le prompt `references` est **Extraire les références bibliographiques** ([la
tâche](references.md)). `references <JOB>` liste les ouvrages que citent ses publications, chacun avec sa page
et pourquoi le vérifier, et en fait ce qu’en font la relecture et la page du traitement. Rien n’est envoyé.

```bash
kalamu-cli run --task analysis --prompt references --bibliography-pages --out bibliographies articles
kalamu-cli references 4c7e12aa
kalamu-cli references 4c7e12aa --to-check --source these.pdf
kalamu-cli references 4c7e12aa set traore2004fleuve.1 "title=Le fleuve Niger" "authors=Traoré, M.; Sow, F."
kalamu-cli references 4c7e12aa split sow1997marches.1 --at "Keïta, B. (1998)"
kalamu-cli references 4c7e12aa check traore2004fleuve.1 sow1997marches.1
kalamu-cli references 4c7e12aa export ouvrages.bib
```

- Une référence se désigne par sa clé, celle qu’elle a dans les fichiers. La corriger ne change pas sa clé.
  Une clé que le traitement n’a pas est refusée (code `8`), et rien ne change.
- `--to-check` ne liste que celles qui sont à vérifier, et `--left-out` celles qui sont hors des fichiers.
  `--source <FILE>` s’en tient à un fichier du traitement, et `--setup <SETUP>` désigne le modèle quand il en a
  comparé plusieurs.
- `set <KEY> <PART=VALUE>…` corrige des parties d’une référence, par les noms que liste son aide (`title`,
  `authors`, `date`…) ou par celui de la colonne. Les noms de personnes se séparent par des points-virgules, et
  `volume=` vide le volume. `put-back <KEY> <PART>…` remet ce que le modèle avait lu.
- `check` correspond à **Marquer comme vérifiée**, et `leave-out` à **Écarter**. `uncheck` et `include` les
  annulent.
- `split <KEY> --at "<WORDS>"` correspond à **Séparer en deux…**, aux mots par lesquels la seconde commence.
  `join <KEY>` correspond à **Joindre à la référence précédente**, et `separate <KEY>` à **Pas la même
  référence**.
- `add "<WORDS>"`, avec `--after <KEY>` ou `--page <PAGE>`, correspond à **Ajouter une référence**, ses mots
  tels qu’imprimés. `remove <KEY>` retire celle que vous avez ajoutée.
- `export <FILE>` correspond à **Exporter…** sur la page du traitement. La terminaison du fichier choisit le
  format : `.bib`, `.ris`, `.json` (CSL JSON), ou `.xlsx` pour le tableau seul. Le tableau est écrit à côté des
  autres, en `.xlsx` et en `.csv`. Un tableau à vous sous ce nom est gardé, et le nouveau numéroté.

## Une traduction et son original (`translation`) {#traduction-et-original}

`translation <JOB>` liste, page par page, [les passages d’une traduction à
relire](correct.md#passages-a-relire), chacun avec l’original, la traduction et une clé. Il compare les
deux textes sur cet ordinateur : rien n’est envoyé.

```bash
kalamu-cli translation 8d21c5f0
kalamu-cli translation 8d21c5f0 --source rapport-1957.docx
kalamu-cli translation 8d21c5f0 check 4be1a07c 91d3f2aa
kalamu-cli translation 8d21c5f0 export passages.json
```

- `check <KEY>…` correspond à **C’est juste**, par les clés listées ou leurs premiers caractères : le
  passage quitte la liste jusqu’à ce que son texte change. `uncheck <KEY>…` correspond à **À revoir**. Une
  clé que le traitement n’a pas est refusée (code `8`), et rien ne change.
- `--all` liste aussi les autres pages, avec ce que vous avez jugé juste et ce qui est sur les pages
  marquées comme relues. `--source <FILE>` s’en tient à un fichier du traitement, et `--setup <SETUP>`
  désigne le modèle quand il en a comparé plusieurs.
- `export <FILE>` correspond à **Enregistrer le rapport…** sur la page du traitement : un fichier `.json`
  avec toutes les pages comparées, et les passages en classeur Excel et en CSV à côté. Un tableau à vous
  sous ce nom est gardé, et le nouveau numéroté.

## Contrôles de registre (`checks`) {#controles-de-registre}

`checks` gère les jeux de contrôles facultatifs et exécute localement les vérifications avant export
sur les valeurs littérales corrigées d’un registre, avec les mêmes règles et décisions que
**Contrôles de registre** sur la page du traitement ([Contrôler les lignes d’un registre avant
l’export](analyse.md#controles-de-registre)). Rien n’est envoyé.

```bash
kalamu-cli checks sets save --file controles-paroisse.json
kalamu-cli checks preview 7b1e0d44 --set "Contrôles paroisse"
kalamu-cli checks run 7b1e0d44 --set "Contrôles paroisse" --attach
kalamu-cli checks acknowledge 7b1e0d44 9c21ab40 --note "Numéro 11 sauté dans le registre original"
kalamu-cli checks defer 7b1e0d44 3f8a12e4 --note "Vérifier le registre relié"
kalamu-cli checks reopen 7b1e0d44 3f8a12e4
kalamu-cli checks run 7b1e0d44 --export anomalies.json
kalamu-cli checks detach 7b1e0d44
```

- `checks sets` liste les jeux enregistrés ; `show`, `save --file`, `delete`,
  `export --to <FILE> <SET>…` et `import <FILE>` les gèrent et les partagent. Modifier les règles ou
  la vue d’un jeu augmente automatiquement sa version.
- `checks preview <JOB> (--set <SET> | --file <JSON>)` vérifie la correspondance des colonnes et
  indique le nombre de lignes d’origine, d’entrées logiques réunies, de pages non lues et de
  cellules déduites avant l’exécution.
- `checks run <JOB>` évalue le jeu attaché au traitement (ou `--set` / `--file`), affiche les
  anomalies ouvertes (ou toutes avec `--all`), attache le jeu avec `--attach` et écrit les anomalies
  en JSON, `.xlsx` et `.csv` avec `--export <FILE>`.
- `acknowledge <JOB> <KEY> --note <TEXT>` exige une note et laisse les données du registre intactes ;
  relancer des contrôles inchangés conserve les acceptations, tandis que modifier une cellule ou une
  règle concernée rouvre l’anomalie.

## Pour les logiciels d’analyse qualitative (`qda`) {#qda}

`qda <JOB> <FILE>` écrit une analyse dont les champs citent le texte, pour NVivo, MAXQDA ou
ATLAS.ti, comme **Exporter comme projet REFI-QDA…** sous **Pour NVivo, MAXQDA ou ATLAS.ti** dans la
page du traitement ([Exporter et citer](export.md#pour-nvivo-maxqda-ou-atlasti)). Il écrit un seul
fichier `.qdpx` (l’extension s’ajoute quand le nom en a une autre), avec le texte de chaque document
et chaque citation sous forme de passage codé sous l’analyse, son champ et son thème, en disant que
le modèle l’a proposée et si vous l’avez vérifiée. Un document sans réponse, ou dont le fichier a été
modifié, déplacé ou supprimé depuis sa lecture, est laissé de côté et nommé avec la raison
(`left_out`) ; quand il n’en reste aucun, rien n’est écrit (code `1`). Rien n’est envoyé.

```bash
kalamu-cli qda 7b1e0d44 entretiens-themes.qdpx
```

`--setup <SETUP>` désigne le modèle d’une comparaison quand plusieurs citent. Un traitement d’une
autre tâche, ou un modèle dont les champs ne citent rien, est refusé (code `2`). Le fichier de tout
un projet s’écrit avec [`projects export qda`](command-line-projects.md#exports).
