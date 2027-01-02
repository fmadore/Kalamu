---
title: Les projets en ligne de commande
nav: Projets
lede: Ranger les documents d’un projet, l’enregistrer en un seul fichier, chercher dans son texte par les mots ou par le sens, décrire ses sources, rapprocher ses noms et écrire des copies pseudonymisées, depuis un terminal.
description: "Ranger, décrire et fouiller un projet depuis un terminal avec kalamu-cli projects : thèmes, dictionnaire, pseudonymes, tri et profils d’export."
---

[English](../command-line-projects.md)

`kalamu-cli projects` fait ce que fait la page **Projets**, avec le même code : ce que vous faites
ici apparaît dans l’application, et inversement ([Projets](projects.md)). Ce que
[la ligne de commande](command-line.md) dit une fois pour toutes vaut ici : comment se désignent
projets et documents, le consentement, un projet gardé sur cet ordinateur, les coûts.

Ranger, chercher par les mots, relever un mot en contexte, vérifier des citations, chercher des passages
repris, la chronologie, décrire, le dictionnaire et les pseudonymes n’appellent jamais de modèle : rien n’est envoyé et rien ne coûte. Seules la recherche par le sens, une synthèse ou une
note de préparation entre entretiens, les regroupements proposés du dictionnaire, un tri, une
configuration lancée sur les documents gardés, une comparaison et l’analyse d’une copie pseudonymisée
envoient quelque chose, et chacune dit quoi et à qui là où elle est décrite plus bas.

Un projet, une collection, un mémo ou un profil se désigne par son nom (sans tenir compte des
majuscules) ou par les premiers caractères de son identifiant, tels que `projects show` les liste ;
un document par son titre, le nom de son fichier ou les premiers caractères de son identifiant.

## Les projets et leurs documents {#projets-et-documents}

```bash
kalamu-cli projects                                  # les projets (list --archived pour tous)
kalamu-cli projects new "Entretiens" --description "Bamako, 2024"
kalamu-cli projects show entretiens                  # collections, étiquettes, documents, traitements
kalamu-cli projects update entretiens --name "Entretiens de Bamako"
kalamu-cli projects archive entretiens               # et restore pour le lister de nouveau
kalamu-cli projects delete entretiens                # les traitements, résultats et vos fichiers restent
```

`delete` supprime le projet et la façon dont il rangeait ses documents. Les fichiers d’origine que
Kalamu a copiés dans son dossier des données à l’ouverture du projet depuis un fichier sont
supprimés avec lui ; les fichiers gardés ailleurs ne sont jamais touchés.

### Documents, collections et étiquettes {#documents-collections-etiquettes}

```bash
kalamu-cli projects add entretiens enregistrements --collection "Première visite"   # un dossier, ou des fichiers
kalamu-cli projects document entretiens "Entretien 3"    # sa description et tous ses résultats
kalamu-cli projects rename-document entretiens ent3.m4a "Entretien 3"
kalamu-cli projects merge-documents entretiens ent3-copie.m4a "Entretien 3"
kalamu-cli projects delete-documents entretiens ent3-copie.m4a
kalamu-cli projects collections entretiens new "Première visite"
kalamu-cli projects collections entretiens add "Première visite" "Entretien 3" "Entretien 4"
kalamu-cli projects tag entretiens Kankan "Entretien 3" "Entretien 4"
kalamu-cli projects untag entretiens Kankan "Entretien 4"
kalamu-cli projects rename-tag entretiens kankan "Kankan (Guinée)"
kalamu-cli projects decide entretiens keep "Entretien 3"    # Gardé, ou set-aside, ou clear
```

- `add` prend des fichiers et des dossiers, dans la commande ou
  [dans une liste](command-line-jobs.md#liste-de-fichiers) (`--files-from`), qui peut donner son titre à chaque
  fichier. Chaque fichier d’un dossier que Kalamu sait lire devient un
  document, sous-dossiers compris, et Kalamu y cherche ensuite [ce qui est nouveau](#nouveaux-fichiers). Un
  fichier que vous nommez et qui ne peut pas être lu arrête la commande avant tout ajout ; rencontré dans un
  dossier, il est signalé, et les autres sont ajoutés (code `6`).
- `merge-documents <PROJECT> <FROM> <INTO>` fond le premier document dans le second, avec ses
  résultats, ses liens, ses étiquettes et ses mémos, sa description pour les parties que le
  second laisse vides, et sa référence bibliographique si le second n’en a pas. Quand un même
  traitement a lu les deux fichiers avec la même configuration, `document`, `search` et `meaning`
  nomment le fichier de chaque résultat.
- `delete-documents` retire des documents du projet ; leurs traitements, résultats et fichiers
  restent.
- `decide <PROJECT> keep|set-aside|clear <DOCUMENTS…>` fait ce que font **Garder** et **Écarter**
  sur la page du projet : une seule étiquette de décision sur chaque document, *Gardé* ou *Écarté*
  dans la langue d’interface de `settings` (*Kept* ou *Set aside* en anglais), quelle que soit la
  langue d’une décision précédente ; `clear` la retire. Les fichiers d’une décision rapide se
  décident en nombre avec [`decide`](command-line-jobs.md#garder-et-ecarter).
- `collections <PROJECT>` liste les collections ; `new`, `rename`, `delete` (ses documents restent
  dans le projet), `add` et `remove` (ils restent dans le projet) les changent.

### Ce qui est nouveau dans ses dossiers (`new-files`) {#nouveaux-fichiers}

`new-files` fait ce que fait **Ajouter les nouveaux fichiers…**
([Projets](projects.md#ajouter-ce-qui-est-nouveau)) : il regarde dans les dossiers d’où viennent les documents
du projet, et liste les fichiers que Kalamu sait lire et que le projet n’a pas.

```bash
kalamu-cli projects new-files entretiens                       # ce qui est nouveau, dossier par dossier
kalamu-cli projects new-files entretiens add                   # tout ajouter (--collection pour le classer)
kalamu-cli projects new-files entretiens add enregistrements/jour-2   # seulement ce qui y est nouveau, ou des fichiers
kalamu-cli projects new-files entretiens leave-out bruit.wav   # ne plus le signaler comme nouveau
kalamu-cli projects new-files entretiens look D:/terrain       # y chercher aussi désormais
kalamu-cli projects new-files entretiens stop D:/Downloads     # et là, ne plus chercher
```

- `--left-out` liste aussi les fichiers laissés de côté. Nommez-en un après `add` pour l’ajouter quand même.
- `add` s’arrête avec le code `6` quand un fichier ne peut pas être lu : les autres sont ajoutés, et celui-là
  reste nouveau.
- `look` fait ce que fait **Chercher dans un autre dossier…** : le dossier est parcouru avec ses sous-dossiers,
  et tout ce qu’il contient et que le projet n’a pas est nouveau. `look --as-before` fait ce que fait
  **Chercher ici**, pour un dossier où Kalamu ne cherche pas : seul ce qui est arrivé depuis est nouveau.
- `stop` vaut aussi pour un sous-dossier d’un dossier parcouru.
- La commande finit sur celle qui lit les nouveaux fichiers comme le dernier traitement du projet sur de tels
  fichiers a lu les autres, avec [`run --like`](command-line-jobs.md#comme-un-traitement).

Rien n’est surveillé entre deux commandes ; [`watch`](command-line-jobs.md#watch) le fait pour un dossier et une
configuration.

### Les traitements liés aux documents {#traitements-lies}

Un traitement lancé avec `run` sur des fichiers n’est dans aucun projet tant qu’il n’y est pas lié,
comme **Ajouter un traitement existant** le lie dans l’application. Un traitement lancé avec
`run --project`, sur [les documents du projet](command-line-jobs.md#documents-dun-projet) ou sur
[des fichiers](command-line-jobs.md#fichiers-pour-un-projet), l’est déjà.

```bash
kalamu-cli projects link entretiens 3f2a91c0 7b1e0d44     # chaque fichier à son document, ou à un nouveau
kalamu-cli projects attach entretiens 3f2a91c0 --plan     # montrer ce qui serait lié, ne rien lier
kalamu-cli projects attach entretiens 3f2a91c0 --choose ent3.m4a="Entretien 3" --choose ent9.m4a=skip
kalamu-cli projects detach entretiens "Entretien 3" 3f2a91c0
kalamu-cli projects prefer entretiens "Entretien 3" --task audio_transcription --job 3f2a91c0
kalamu-cli projects prefer entretiens "Entretien 3" --task audio_transcription --none
```

- `link` lie tous les traitements nommés, ou aucun.
- `attach` suit la proposition de Kalamu pour chaque fichier : le document ajouté avec ce fichier
  même, celui dont vient son texte, ou le même fichier au même endroit, sinon un nouveau document.
  `--choose FILE=DOCUMENT`, `FILE=new` ou `FILE=skip` change celle d’un fichier.
- `--collection` place des documents dans une collection : avec `link`, tous ceux des traitements ;
  avec `attach`, les nouveaux.
- `detach` délie un traitement d’un document (`--file` désigne le fichier du traitement quand
  plusieurs y sont liés) ; le traitement et ses résultats restent.
- `prefer` choisit le résultat par lequel un document est lu pour une tâche, avec `--setup` quand le
  traitement a fait tourner plusieurs modèles ; `--none` n’en retient aucun.

### Garder un projet sur cet ordinateur {#garder-sur-cet-ordinateur}

```bash
kalamu-cli projects keep entretiens
kalamu-cli projects lift-lock entretiens
```

`keep` fait ce que fait **Garder sur cet ordinateur**
([Projets](projects.md#garder-un-projet-sur-cet-ordinateur)) : désormais, les documents du projet ne
sont lus que par des moteurs de cet ordinateur, et chaque commande refuse le travail qui les
enverrait ailleurs (code `5`), y compris pour les traitements déjà liés. Un traitement que
l’application ouverte exécute sur eux se met en pause. Rien n’est envoyé ni relu ;
le `provenance.json` de ses résultats déjà écrits est réécrit pour le dire. `lift-lock` fait ce que
fait **Lever le verrou**.

### Un projet en un seul fichier {#projet-en-fichier}

`save` écrit le projet dans un seul fichier, comme **Enregistrer dans un fichier…**, avec
`--with-originals` pour y mettre les numérisations et les enregistrements ; `--plan` dit seulement
ce qu’il contiendrait. `open` ouvre un tel fichier comme un nouveau projet, comme **Ouvrir un
fichier de projet…** ; `open --check` le vérifie seulement, et s’arrête avec le code `1` quand le
fichier est abîmé. Les deux sont refusés, avant que rien ne soit écrit, quand le disque manque de
place.

```bash
kalamu-cli projects save entretiens entretiens.kalamu --with-originals
kalamu-cli projects open entretiens.kalamu --check
kalamu-cli projects open entretiens.kalamu
kalamu-cli projects find-originals entretiens D:/terrain --relink
```

`find-originals` fait ce que fait **Retrouver les fichiers…** : il parcourt un dossier et ses
sous-dossiers à la recherche des originaux manquants, d’après leur contenu, quels que soient leurs
noms, et liste ce qu’il a trouvé ; `--relink` fait ensuite pointer vers eux les documents et les
traitements du projet. Rien n’est déplacé, copié ni modifié dans le dossier.

### Les mémos {#memos}

```bash
kalamu-cli projects memos entretiens                                      # les mémos
kalamu-cli projects memos entretiens new --title "Cadre" --from note.md --document "Entretien 3"
kalamu-cli projects memos entretiens new --from note.md --theme "Réseaux marchands"
kalamu-cli projects memos entretiens new --memo 5c0a --from note.md       # remplacer le titre et le texte d’un mémo
kalamu-cli projects memos entretiens delete cadre
kalamu-cli projects memos entretiens export memos.md                      # comme Exporter les mémos (.md)…
```

`--from -` lit le mémo sur l’entrée standard. Un mémo sur une citation s’écrit dans l’application.

### Les exports {#exports}

Chacun écrit le fichier nommé et, à côté, le même tableau en `.xlsx` et en `.csv`, comme
l’application. Un classeur ou un CSV à vous déjà présent n’est jamais remplacé : le tableau va alors
sous le nom libre suivant (`nom (2).csv`).

```bash
kalamu-cli projects export descriptions entretiens inventaire.json --collection "Première visite"
kalamu-cli projects export descriptions entretiens inventaire.json --profile "Liste d’archives"
kalamu-cli projects export answers entretiens 7b1e0d44 tri.xlsx
kalamu-cli projects export review entretiens relecture.json
kalamu-cli projects export selection entretiens 5b1e0d44 selection.json
```

- `descriptions` fait ce que fait **Exporter les descriptions** : chaque élément avec sa
  provenance, ou les colonnes d’un profil d’export (`--profile`, créé dans l’application ou avec
  [`profiles`](#profils)).
- `answers` écrit les réponses d’une analyse, une ligne par document, avec vos étiquettes
  (`--setup` quand le traitement a fait tourner plusieurs modèles).
- `review` écrit la liste de relecture du projet, d’une collection (`--collection`) ou de documents
  (`--document`, répété) : ce qui vous attend, le tirage, et ce que vous avez mis de côté, avec vos
  décisions.
- `selection` écrit ce que [`projects continue`](#continuer) a confié à une configuration, comme
  **Exporter…** : une ligne par document de la sélection, ceux laissés de côté compris, avec votre
  décision, la réponse du modèle, le texte lu, et le traitement et le fichier qu’il est devenu
  ([ses colonnes](../../formats.md#the-selection-manifest-kalamu-selection-manifest-version-1), en
  anglais).

`projects export matrix` et `projects export evidence` écrivent le
[tableau comparatif](#tableau-comparatif).

`projects export qda` écrit tout le projet pour NVivo, MAXQDA ou ATLAS.ti, comme **Exporter le projet
(.qdpx)…** dans l’onglet **Thèmes** : un seul fichier REFI-QDA (`.qdpx` s’ajoute quand le nom a une
autre extension), avec le texte de chaque document, ses citations codées sous les libellés du
dictionnaire, sa description en variables, vos mémos, et ses collections et étiquettes en ensembles.
Un document qu’aucune analyse n’a lu y va avec son texte seul, et celui qui ne peut pas y être est
nommé avec la raison (`left_out`). Le fichier est écrit d’un coup, en remplaçant un fichier de ce
nom, et refusé avant toute écriture quand le disque manque de place. Une seule analyse s’écrit avec
[`qda`](command-line-jobs.md#qda).

```bash
kalamu-cli projects export qda entretiens entretiens.qdpx
```

### La liste de relecture, et un tirage au hasard {#liste-de-relecture}

`sample review <PROJECT> --size <PAGES>` fait ce que fait **Tirer au hasard** dans la liste de
relecture d’un projet : des pages que rien ne signale (de 1 à 1 000), gardées avec le projet pour la
relecture et écrites dans la liste de `projects export review`. Rien n’est envoyé.

```bash
kalamu-cli sample review entretiens --size 20
kalamu-cli sample review entretiens --size 20 --seed 482913 --collection "Première visite"
kalamu-cli sample review entretiens --remove
```

`--collection` ou `--document` (répété) ne tire que parmi ces documents. La même graine tire les
mêmes pages des mêmes documents : notez-la pour citer le tirage, ou donnez une graine lue dans un
manifeste ou un article pour retrouver les mêmes pages (six chiffres au plus). `--remove` fait ce
que fait **Retirer le tirage**.

## Chercher dans un projet {#chercher}

Ces commandes font ce que fait l’onglet **Rechercher** d’un projet, sur le même index et les mêmes
vecteurs : une recherche faite ici montre les mêmes passages dans l’application
([Chercher dans un projet](search.md)).

### Par les mots (`projects search`) {#par-les-mots}

`projects search` trouve chaque passage qui contient vos mots, dans le texte tel que vous l’avez
corrigé ; majuscules, accents, voyelles brèves de l’arabe et façon dont une lettre est dessinée
(`XIXᵉ` pour `XIXe`) ne comptent pas. `OR` entre deux mots ou expressions en fait des possibilités. Rien
n’est envoyé : la recherche se fait sur cet ordinateur.

```bash
kalamu-cli projects search entretiens "prière du vendredi"
kalamu-cli projects search entretiens Kankan marché --mode near --near 5
kalamu-cli projects search entretiens "mission catholique" OR "mission protestante" --collection "Première visite"
kalamu-cli projects search entretiens imam --task analysis --generated --review not-reviewed --all-results
```

- `--mode` correspond à **Trouver** : `phrase` (**L’expression exacte**, par défaut), `all-words`
  (**Tous ces mots**) ou `near` (**Ces mots proches les uns des autres**, séparés d’au plus `--near`
  mots, 10 par défaut).
- `--collection`, `--tag`, `--task` et `--review` (`any`, `reviewed`, `not-reviewed`) restreignent
  ce qui est cherché. `--all-results` cherche dans **Tous les résultats** plutôt que dans **Le
  résultat retenu, s’il y en a un** ; `--generated` correspond à **Chercher aussi ce que les modèles
  en ont écrit : analyses et tables des matières**.
- Chaque passage trouvé est listé sous son document et son résultat. Une dernière ligne dit combien
  de documents ont été parcourus et combien n’ont encore rien de lu, pour que ne rien trouver ne
  passe pas pour une absence.

```bash
kalamu-cli projects prepare-search entretiens   # préparer le texte avant la première recherche
kalamu-cli projects rebuild-search-index        # vider l’index de tous les projets
```

`prepare-search` prépare le texte d’un projet avant sa première recherche, qui le ferait sinon.
`rebuild-search-index` fait ce que fait **Préparer à nouveau le texte** : la copie de votre texte
que garde la recherche, pour tous les projets, est vidée et refaite depuis vos résultats et vos
corrections à la recherche suivante. Rien n’est perdu.

### Un mot en contexte (`projects concordance`) {#concordance}

`projects concordance` relève chaque endroit où figure un mot, avec les mots qui l’entourent, puis
sa fréquence par document, par année et par décennie, comme **Mots en contexte**
([Un mot en contexte](search.md#un-mot-en-contexte)). Rien n’est envoyé.

```bash
kalamu-cli projects concordance entretiens "imam*" --context 10 --order after
kalamu-cli projects concordance entretiens Kankan marché --near 5 --collection "Première visite"
kalamu-cli projects concordance entretiens laïcité --export laicite.xlsx --export-counts par-document.xlsx
```

- `--near`, `--any-accent`, `--case` et `--old-spelling` sont les **Options** de l’écran. `--order`
  vaut `document`, `before` (le mot qui précède), `after` (le mot qui suit) ou `found` (le mot
  trouvé). `--limit` (100 par défaut) est le nombre de lignes listées ; toutes les occurrences sont
  comptées.
- `--collection`, `--tag`, `--from`, `--to`, `--task` et `--review` disent quels textes sont lus. Les
  deux dates s’écrivent comme dans une description (`1957`, `"mars 1957"`, `1957-03-12`) ; un document
  sans date lisible est alors laissé de côté, et compté.
- `--export` écrit toutes les lignes, et `--export-counts` les fréquences par document, chacun dans un
  classeur accompagné d’un CSV. Avec `--json`, la dernière ligne donne aussi les fréquences par année
  et par décennie et les mots souvent à côté.

### Les citations (`projects quotation`, `projects check-draft`) {#citations}

`projects quotation` cherche une citation, et `projects check-draft` toutes celles d’un brouillon Word,
LibreOffice ou RTF (`.docx`, `.odt`, `.rtf`), qui est seulement lu. Chacune est dite exacte, proche, différente ou
introuvable, avec son endroit et les mots qui diffèrent
([Vérifier vos citations](search.md#vérifier-vos-citations)). Rien n’est envoyé.

```bash
kalamu-cli projects quotation entretiens "le marché de Kankan était fermé [...] cette année-là"
kalamu-cli projects check-draft entretiens chapitre-2.docx --export citations-chapitre-2.xlsx
```

`--export` écrit un classeur, un CSV et un rapport Word. Le code de sortie est 0 quels que soient les
verdicts : un script les lit dans `--json`.

### Les passages repris (`projects reuse`) {#passages-repris}

`projects reuse` liste les passages qu’un document partage avec les autres, comme **Passages repris**
([Articles et passages repris](search.md#passages-repris)), et garde ce que vous dites de chacun. Rien
n’est envoyé.

```bash
kalamu-cli projects reuse presse find "Bulletin 12"
kalamu-cli projects reuse presse find "Bulletin 12" --from 1957 --to 1960 --export bulletin-12.xlsx
kalamu-cli projects reuse presse find "Bulletin 12" --passage "la délégation a quitté Kankan vendredi matin"
kalamu-cli projects reuse presse decide "Bulletin 12" 4f0c2a91b7de likely-reuse --note "même communiqué"
kalamu-cli projects reuse presse decisions --export decisions.xlsx
```

- `find` liste 20 passages (`--limit`) et les compte tous, chacun avec les mots qui diffèrent et le code
  que prend `decide`. `--least` correspond à **Mots en commun au minimum**, 8 au moins. Les options de la
  concordance disent quels documents sont lus.
- `decide` prend les options données à `find`, ce code, et `likely-reuse` (**Reprise probable**),
  `boilerplate` (**Formule**), `unrelated` (**Sans rapport**), `undecided` (**Non tranché**) ou `clear`,
  qui retire ce qui avait été dit.
- `decisions` liste tout ce que vous avez dit, et ce qui l’a été d’un texte changé depuis.
- `--export` écrit un classeur accompagné d’un CSV.

### La chronologie (`projects timeline`) {#chronologie}

`projects timeline` compte les documents selon la date de leur description, par année ou, avec
`--decades`, par décennie, et dit combien n’ont pas de date
([La chronologie](projects.md#la-chronologie)). Rien n’est envoyé.

```bash
kalamu-cli projects timeline entretiens
kalamu-cli projects timeline entretiens --collection "Première visite" --tag marché --decades --export annees.xlsx
```

`--collection` et `--tag` peuvent être répétés, cinq groupes en tout.

### Quel modèle a le mieux lu (`projects models`) {#models}

`projects models` correspond à **Modèles** : tous les modèles qui ont lu les documents du projet, avec
leurs taux d’erreur sur les pages que vous avez corrigées ou relues, ce qu’a coûté une page, et chacun
comparé aux autres sur les pages que les deux ont lues
([Les modèles d’un projet](review.md#modeles-d-un-projet)). Rien n’est envoyé.

```bash
kalamu-cli projects models entretiens
kalamu-cli projects models entretiens --collection Lettres --task text_extraction --export modeles.xlsx
```

`--collection` et `--tag` prennent les documents d’une collection ou d’une étiquette. `--task` ne garde
qu’un tableau : `text_extraction`, `audio_transcription` ou `text_correction`.

### Par le sens (`projects meaning`) {#par-le-sens}

`projects meaning` correspond à la préparation et à la recherche de **Chercher par › Sens**
([La recherche par le sens, et la carte](search.md#la-recherche-par-le-sens-et-la-carte)). Un
modèle transforme chaque passage du projet en nombres une fois, quand vous préparez le texte, puis
chaque question que vous posez.

```bash
kalamu-cli projects meaning entretiens                                   # les modèles, celui choisi, ce que coûte la préparation
kalamu-cli projects meaning entretiens choose openai/text-embedding-3-small   # rien n’est envoyé
kalamu-cli projects meaning entretiens prepare --allow-send              # Préparer le texte, suivi jusqu’au bout
kalamu-cli projects meaning entretiens prepare --media                   # Préparer images, audio et vidéo sur cet ordinateur
kalamu-cli projects meaning entretiens ask "disputes sur qui dirige la prière" --allow-send
kalamu-cli projects meaning entretiens ask "foule devant une mosquée" --media
kalamu-cli projects meaning entretiens neighbours "Entretien 3"          # les documents les plus proches d’un autre
kalamu-cli projects meaning entretiens remove openai/text-embedding-3-small --yes
```

- `choose <MODEL>` fait d’un modèle celui du projet ; rien n’est envoyé.
- `prepare` fait ce que fait **Préparer le texte** (ou **Mettre à jour**, **Reprendre**) : il
  transforme ce qui n’est pas encore préparé et suit la préparation jusqu’au bout. Avec `--media`,
  il prépare localement les images, pages de PDF, tranches audio et segments vidéo avec le
  projecteur multimodal optionnel d’EmbeddingGemma 2.
  <kbd>Ctrl</kbd>+<kbd>C</kbd> correspond à **Mettre en pause** après le lot en cours (code `130`),
  un second appui à **Annuler** ; ce qui a été transformé est gardé dans les deux cas, et `prepare`
  reprend de là.
- `ask <QUESTION>` prend les filtres de `search` (`--collection`, `--tag`, `--task`, `--review`,
  `--all-results`), ainsi que `--media` (**Inclure les images, l’audio et la vidéo**) pour chercher
  les images, l’audio et la vidéo préparés avec le texte.
- `neighbours <DOCUMENT>` liste les documents les plus semblables à un autre.
- `remove <MODEL>` fait ce que fait **Retirer** : les nombres qu’un modèle a faits du projet sont
  supprimés, et préparer de nouveau le texte avec lui l’enverrait de nouveau (`--dimensions` désigne
  la longueur de vecteur quand le projet garde le modèle à plusieurs longueurs). La commande demande
  d’abord, ou prend `--yes`.
- La carte des documents est un écran, dans l’application seulement.

**Ce qui est envoyé.** Avec le modèle d’une entreprise ou d’un serveur du réseau, le texte du projet
lui est envoyé quand vous le préparez, puis chaque question quand vous la posez. Un modèle sur cet
ordinateur n’envoie rien. L’application demande une fois par projet avant d’envoyer son texte
(**J’accepte de l’envoyer**) et garde votre réponse ; `kalamu-cli` ne la garde jamais :
`--allow-send`, ou un `y` dans un terminal, accepte pour cette exécution seulement. Un projet gardé
sur cet ordinateur se voit refuser tout modèle qui enverrait son texte (code `5`).

**Une réponse à partir des passages.** `ask --answer-with <MODEL>` fait ensuite ce que fait **Écrire
une réponse à partir de ces passages** avec ce modèle
([Une réponse à partir des passages trouvés](search.md#une-réponse-à-partir-des-passages-trouvés)) :
les passages trouvés lui sont envoyés, son estimation s’affiche d’abord, puis la réponse, chaque
phrase avec les passages sur lesquels elle s’appuie ; seul ce que Kalamu a pu vérifier mot pour mot
est montré. `--estimate` s’arrête après l’estimation, mais la question est tout de même cherchée, et
donc envoyée au modèle de la recherche quand ce modèle n’est pas sur cet ordinateur.

```bash
kalamu-cli projects meaning entretiens ask "qui dirige la prière" --answer-with gemini/gemini-helium --estimate --allow-send
kalamu-cli projects meaning entretiens ask "qui dirige la prière" --answer-with gemini/gemini-helium --allow-send
```

### Les thèmes entre entretiens (`projects themes`) {#themes}

`projects themes` liste la matrice de l’onglet **Thèmes** : chaque thème avec les entretiens qui
l’abordent et ses citations, puis les thèmes du guide absents de certains entretiens
([Thèmes entre entretiens](themes.md)).

```bash
kalamu-cli projects themes entretiens
kalamu-cli projects themes entretiens export-matrix matrice.xlsx          # Exporter la matrice…
kalamu-cli projects themes entretiens export-quotations commerce.xlsx --theme "Réseaux marchands"
kalamu-cli projects themes entretiens synthesise "Réseaux marchands" --model gemini/gemini-helium --estimate
kalamu-cli projects themes entretiens synthesise "Réseaux marchands" --model gemini/gemini-helium --counter-reading --allow-send
kalamu-cli projects themes entretiens next-interview --model gemini/gemini-helium \
    --question "Comment le commerce a-t-il changé ?" --guide guide.txt --lead "les caravanes" --allow-send
```

- `export-matrix` et `export-quotations` écrivent un classeur avec un CSV à côté, comme **Exporter
  la matrice…** et **Exporter les citations…** (`--theme` pour les citations d’un seul thème). Rien
  n’est envoyé.
- `synthesise <THEME>` correspond à **Synthétiser entre entretiens…** puis **Générer la synthèse
  vérifiée** : toutes les citations du thème sont envoyées au modèle, qui écrit une synthèse dont
  Kalamu vérifie les citations mot pour mot. `--counter-reading` correspond à **Comparer les tensions
  et contre-exemples (contre-lecture)**.
- `next-interview` correspond à **Préparer le prochain entretien…** puis **Générer la note de
  préparation** : les thèmes couverts, les thèmes du guide qu’aucun entretien n’a abordés et ce que
  vous ajoutez sont envoyés au modèle : `--question` (**Question de recherche (facultatif)**),
  `--guide FILE` (**Guide d’entretien (un thème par ligne)**, `-` pour l’entrée standard) et
  `--lead`, répété (**Pistes ou notes de terrain (une par ligne)**).

Les deux affichent d’abord leur estimation, et `--estimate` s’arrête là. Elles sont refusées pour un
projet gardé sur cet ordinateur, sauf si le modèle y est aussi (code `5`), demandent votre
consentement pour envoyer au fournisseur du modèle (`--allow-send` pour l’exécution, code `4` sinon),
s’arrêtent à **Arrêter tout travail dans un mois à ($US)**, et sont gardées : demander de nouveau la
même chose montre la même réponse, sans frais. `--language` désigne la langue dans laquelle écrire,
par son nom ou son code. Sans lui, la réponse est écrite dans la langue où l’application l’écrit,
celle de sa **Langue de l’interface** (**Paramètres › Général**) : English ou Français, et pour
**Celle du système**, la première des langues de cet ordinateur que Kalamu connaît, sinon l’anglais.
Ainsi, la même synthèse ou la même note demandée dans l’application et ici n’est payée qu’une fois.

## Décrire les sources {#decrire}

### La description d’un document (`projects describe`) {#description}

`projects describe` affiche la **Description archivistique et de terrain** d’un document ou, avec
`--shared`, les éléments que partagent les documents de son projet (**Commune à ses documents**),
que ceux d’un document remplacent ([Décrire vos sources](describe-sources.md)).
`--set ÉLÉMENT=VALEUR` écrit un élément et `--clear ÉLÉMENT` en vide un, chacun répété ; les autres
éléments restent tels quels. La provenance des résultats déjà écrits est réécrite, comme le fait
**Enregistrer la description**.

```bash
kalamu-cli projects describe entretiens "Entretien 3"                          # l’afficher
kalamu-cli projects describe entretiens "Entretien 3" --set site=Kankan --set interview_number=3
kalamu-cli projects describe entretiens "Entretien 3" --clear interpreter
kalamu-cli projects describe entretiens --shared --set repository="Archives nationales"
```

Les éléments se nomment ainsi, dans l’ordre de l’application : `repository` (**Dépôt**), `fonds`
(**Fonds ou collection**), `series` (**Série**), `file` (**Carton ou dossier**), `shelfmark`
(**Cote**), `creator` (**Auteur ou producteur**), `date` (**Date**), `url` (**Adresse web**),
`citation` (**Référence à citer**), `rights` (**Droits**), `interlocutor` (**Interlocuteur (ou
pseudonyme)**), `interlocutor_role` (**Position sociale ou rôle**), `site` (**Lieu d’enquête**),
`setting` (**Cadre et conditions**), `interview_languages` (**Langues parlées**), `interpreter`
(**Interprète**), `consent` (**Consentement et accès**) et `interview_number` (**Numéro
d’entretien**).

### Des descriptions tirées d’une bibliographie (`projects references`) {#references}

`projects references` fait ce que fait **Remplir les descriptions depuis Zotero**
([Remplir les descriptions depuis Zotero](describe-sources.md#remplir-les-descriptions-depuis-zotero)) : un
fichier BibTeX, RIS ou CSL JSON exporté de Zotero est lu sur cet ordinateur et rapproché des
documents du projet, par le nom de fichier d’une pièce jointe, puis par le titre. Rien n’est
envoyé.

```bash
kalamu-cli projects references entretiens read zotero.bib                       # ce qui changerait ; rien n’est écrit
kalamu-cli projects references entretiens fill zotero.bib --undo-file rempli.json
kalamu-cli projects references entretiens fill zotero.bib --undo-file rempli.json --document "Entretien 3"
kalamu-cli projects references entretiens unfill rempli.json                    # Revenir en arrière
kalamu-cli projects references entretiens forget "Entretien 3"                  # Oublier cette référence
```

- `read` liste chaque rapprochement avec ce qu’il remplirait, élément par élément (un élément que
  vous avez déjà écrit est **Gardé, c’est le vôtre**), puis les documents qui correspondent à
  plusieurs références (décrivez-les un par un), les documents et les références restés seuls, et
  les entrées illisibles. Rien n’est écrit.
- `fill` remplit chaque rapprochement qui change quelque chose, ou seulement ceux des documents
  nommés avec `--document`, comme les rapprochements cochés de **Remplir N descriptions**. Un élément
  qu’un document a déjà n’est jamais écrasé, et son titre seulement tant que c’est encore le nom que
  Kalamu lui a donné. Ce qui a été écrit est gardé dans le fichier que nomme `--undo-file` (une
  liste JSON des documents et des éléments écrits, rien d’autre), pour que `unfill` puisse le
  reprendre. Chaque document rempli garde aussi sa référence entière, avec sa clé de citation, que
  `projects export` écrit alors dans une colonne `citation_key`.
- `unfill` fait ce que fait **Revenir en arrière**, à tout moment ensuite : il retire ce que ce
  remplissage a écrit, sauf ce que vous avez changé depuis.
- `forget` retire la référence gardée d’un document, sans toucher à sa description.

## Le dictionnaire et les pseudonymes {#dictionnaire-et-pseudonymes}

Ces commandes font ce que font le **Dictionnaire** d’un projet et ses **Pseudonymes**
([Le dictionnaire](dictionary.md)). Seules `dictionary propose` et
`pseudonyms analyse` envoient quelque chose.

### Le dictionnaire (`projects dictionary`) {#dictionnaire}

`projects dictionary` liste les noms que les analyses du projet ont relevés, champ par champ (un
champ liste comme *Personnes*), chaque ligne avec les documents qui la nomment, combien des
résultats qui les lisent l’ont relevée (**Relevé par**), et si elle est vérifiée, gardée distincte,
proche d’une autre ou dotée d’un remplacement. Une ligne se désigne par son libellé (sans tenir
compte des majuscules), l’une de ses graphies, ou les premiers caractères de l’identifiant de son
entrée ; un champ par sa clé ou son libellé, avec `--field` quand le projet en a plusieurs.

```bash
kalamu-cli projects dictionary entretiens                                       # tous les champs et lignes
kalamu-cli projects dictionary entretiens list --field people --to-review --collection "Première visite"
kalamu-cli projects dictionary entretiens evidence "Moussa Traoré"              # où il a été trouvé
kalamu-cli projects dictionary entretiens merge "Moussa Traoré" "M. Traoré" --label "Moussa Traoré"
kalamu-cli projects dictionary entretiens relabel "Moussa Traoré" "Moussa Traoré (imam)"
kalamu-cli projects dictionary entretiens split "Moussa Traoré (imam)" "M. Traoré"
kalamu-cli projects dictionary entretiens reviewed "Fatou Sow" "Kankan"         # --undo : Marquer à vérifier
kalamu-cli projects dictionary entretiens apart "Oumar Tall" "Omar Tall"        # --undo le retire
kalamu-cli projects dictionary entretiens translate "Haute-Volta" "Upper Volta" --into en   # --none la retire
kalamu-cli projects dictionary entretiens glossary --into en --out glossaire.txt
kalamu-cli projects dictionary entretiens export "Dictionnaire entretiens.json"
```

- `merge` fait ce que fait **Fusionner en une entrée** : les lignes deviennent une entrée sous
  `--label` (**Libellé de l’entrée** ; celui de la première ligne s’il n’est pas donné), marquée
  vérifiée. Des lignes que vous avez gardées distinctes sont refusées.
- `split` retire des graphies d’une entrée (**Retirer « … » de cette entrée**) ; les retirer toutes
  défait une fusion. `relabel` correspond à **Renommer**. `reviewed` correspond à **Marquer comme
  vérifiée**, `--undo` à **Marquer à vérifier**. `apart` correspond à **Garder distinctes**,
  `--undo` à **Ne plus garder distincte de …**.
- `translate` donne à une ligne sa traduction dans une langue, comme **Traductions** dans ses
  détails. `glossary` écrit celles d’une langue sous la forme que lit `run --glossary`
  ([Un traitement sans configuration](command-line-jobs.md#sans-configuration)), ou les affiche
  sans `--out`.
- `export` fait ce que fait **Exporter** : les entrées en JSON, avec chaque graphie et son entrée
  dans un classeur et un CSV à côté. Les remplacements n’y sont pas.

### Les regroupements proposés (`dictionary propose`) {#regroupements-proposes}

`dictionary propose` fait ce que fait **Demander à un modèle de proposer des regroupements** : les
lignes d’un champ, avec leurs graphies, les titres de trois documents au plus qui nomment chacune et
les paires que vous avez gardées distinctes, sont envoyées au modèle dans un traitement d’analyse à
part, nommé *Dictionary: merges in …*, dont le coût et les réponses figurent parmi les traitements.
Rien n’est fusionné avant que vous n’acceptiez une proposition.

```bash
kalamu-cli projects dictionary entretiens propose --field people --model gemini/gemini-helium --estimate
kalamu-cli projects dictionary entretiens propose --field people --model gemini/gemini-helium --allow-send --ceiling 1
kalamu-cli projects dictionary entretiens proposals                             # demandes et propositions
kalamu-cli projects dictionary entretiens proposals accept 3e9a0c1f --label "Moussa Traoré" --leave-out "Traoré"
kalamu-cli projects dictionary entretiens proposals dismiss 3e9a0c1f            # Écarter ; --undo : Rétablir
kalamu-cli projects dictionary entretiens proposals forget 6b2d                 # Oublier : le traitement reste
```

- `propose` affiche d’abord son estimation, et `--estimate` s’arrête là. Elle est refusée pour un
  projet gardé sur cet ordinateur, sauf si le modèle y est aussi (code `5`), demande votre
  consentement pour envoyer au fournisseur du modèle (`--allow-send` pour cette exécution, code `4`
  sinon), et suit le traitement jusqu’à sa fin comme `run` : `--ceiling` est le plafond du
  traitement, **Arrêter tout travail dans un mois à ($US)** s’applique, et
  <kbd>Ctrl</kbd>+<kbd>C</kbd> le met en pause (`resume` le reprend). `--pace economy` correspond au
  **Mode économique**, là où le fournisseur a un service par lots. `--collection` ne compare que les
  lignes que relèvent les documents d’une collection.
- `proposals` liste les demandes (combien de groupes ont reçu une réponse, combien de propositions
  restent ouvertes) et chaque proposition avec une référence courte, son libellé, la certitude du
  modèle (**Certain**, **Probable**, **Possible** : ce n’est pas une probabilité) et sa raison.
  `accept` fusionne ses lignes, comme **Fusionner**, sous son libellé ou `--label`, en laissant de
  côté les lignes nommées avec `--leave-out`.

### Les pseudonymes {#pseudonymes}

`projects pseudonyms` liste les lignes dotées d’un remplacement (**Remplacé par**)
([Pseudonymes](dictionary.md#pseudonymes)).

```bash
kalamu-cli projects pseudonyms entretiens                                       # les remplacements
kalamu-cli projects pseudonyms entretiens suggest Personne                      # Proposer : « Personne 3 »
kalamu-cli projects pseudonyms entretiens set "Moussa Traoré" "Personne 3"      # --none : retirer le remplacement
kalamu-cli projects pseudonyms entretiens copy "Entretien 3"                    # le texte de la copie
kalamu-cli projects pseudonyms entretiens copy "Entretien 3" --names            # chaque nom trouvé, numéroté
kalamu-cli projects pseudonyms entretiens also "Moussa Traoré" "Traoré"         # Remplacer par Personne 3, le nom de famille seul aussi
kalamu-cli projects pseudonyms entretiens leave "Entretien 3" 4                 # le nom 4 laissé tel quel ; --undo
kalamu-cli projects pseudonyms entretiens export "Entretien 3" "Entretien 3 (pseudonymisé).txt"
kalamu-cli projects pseudonyms entretiens table "Table des remplacements entretiens.xlsx"
```

- `set` donne à une ligne son **Remplacement** ; chaque graphie réunie dans l’entrée est remplacée,
  son libellé aussi. Un remplacement qui est l’une de ces graphies est refusé. `suggest` donne la
  sorte de nom indiquée et le prochain numéro libre ; rien n’est envoyé.
- `copy` fait ce que fait **Afficher la copie pseudonymisée** : faite à partir du texte par lequel
  le projet lit le document (le résultat retenu, vos corrections et les noms des locuteurs compris),
  affichée, et jamais enregistrée. Un document lu plusieurs fois sans résultat retenu est refusé
  jusqu’à ce que vous en choisissiez un (`projects prefer`). `--names` liste chaque nom trouvé avec
  son numéro, sa place et ce qui le remplace. Viennent ensuite, dans les deux cas, les mots d’un nom
  remplacé qui se trouvent encore seuls dans la copie (**Parties d’un nom remplacé encore dans la
  copie**).
- `also` correspond à **Remplacer par …** à côté d’un tel mot : il devient une graphie de la ligne,
  pour tous les documents du projet. `dictionary split` l’en retire.
- `leave` revient à cliquer sur un nom marqué : il laisse tels qu’écrits, à cet endroit, les noms
  numérotés (`--undo` les remplace de nouveau). Kalamu garde ce choix pour ce texte seulement, comme
  l’application.
- `export` fait ce que fait **Exporter la copie pseudonymisée…** : un fichier texte UTF-8 qui
  contient le texte de la copie et rien d’autre (pas de `provenance.json`, qui nommerait l’original).
  La copie écrite est celle faite à ce moment-là. Pour être sûr que c’est celle que vous avez lue,
  donnez-lui les empreintes que `copy --json` a affichées (`--shown` pour `text_sha256`,
  `--made-with` pour `made_with`) : elle est alors refusée, comme l’application la refuse, si le
  texte ou le dictionnaire a changé depuis. `leave` prend aussi `--shown`.
- `table` fait ce que fait **Enregistrer la table des remplacements…** : un classeur avec un CSV à
  côté, qui relie chaque pseudonyme au vrai nom. Gardez-le à l’écart des copies que vous partagez.

Les remplacements et les noms laissés tels quels sont gardés dans la base des traitements du dossier
des données de Kalamu, sur cet ordinateur, à côté des entrées du dictionnaire, mais jamais dans
l’export du dictionnaire, dans un projet enregistré en fichier ni dans une copie pseudonymisée. Ils
n’en sortent que dans les fichiers qu’écrit `table`. La copie elle-même n’est écrite que là où
`export` le demande. **Une copie pseudonymisée n’est pas anonyme** : Kalamu ne remplace que les noms
auxquels vous avez donné un remplacement, là où le texte les écrit comme le dictionnaire. Lisez
toute la copie avant de la partager.

`analyse <DOCUMENT>` fait ce que fait **Analyser cette copie pseudonymisée…** : la copie, telle que
`copy` la montre, est figée comme un texte à part et seul ce texte est envoyé, sous le titre du
document où les noms sont remplacés, puis analysé comme
[`interview`](command-line-jobs.md#entretien) analyse une transcription, avec ses options
(`--question`, `--theme`, `--prompt`, `--counter-reading`, `--model`, `--language`, `--name`,
`--dry-run`, `--allow-send`, `--ceiling`). `--check-identifiers` correspond à **Vérifier les
identifiants indirects…**. `--shown` et `--made-with` fonctionnent comme pour `export`. Le
traitement est lié au projet.

```bash
kalamu-cli projects pseudonyms entretiens analyse "Entretien 3" --question "Le crédit entre commerçants"
kalamu-cli projects pseudonyms entretiens analyse "Entretien 3" --check-identifiers --dry-run
```

## Trier les documents (`projects screen`) {#tri}

`projects screen <PROJECT> [DOCUMENT]...` fait ce que fait **Lesquels de ces documents parlent de ma
question ?** sur les documents nommés, ou sur tous ceux du projet. Chacun est lu dans son texte tel
que vous l’avez corrigé (le résultat retenu) et reçoit la réponse pertinent, non pertinent ou
incertain, avec les passages qui le montrent. `--question` correspond à **Votre question de
recherche**. Le traitement est lié au projet, et ses réponses filtrent les documents du projet dans
l’application.

```bash
kalamu-cli projects screen entretiens --question "Ce que les commerçantes demandaient à la mairie"
kalamu-cli projects screen entretiens "Entretien 3" "Entretien 7" --question "Conflits fonciers" --dry-run
```

Un document qui n’a pas encore de texte, lu plusieurs fois sans résultat retenu, ou trop long pour
le modèle est laissé de côté et nommé, comme la fenêtre le laisse de côté. Les textes sont envoyés
au fournisseur du modèle ; `--model`, `--language` (les langues dans lesquelles répondre), `--name`,
`--ceiling`, `--allow-send` et `--dry-run` fonctionnent comme pour
[`interview`](command-line-jobs.md#entretien), et un projet gardé sur cet ordinateur est refusé avant
toute chose (code `5`). Le traitement est suivi jusqu’à sa fin comme `run` en suit un.

## Continuer avec les documents gardés (`projects continue`) {#continuer}

`projects continue <PROJECT> --pipeline <NAME>` fait ce que fait **Continuer avec la sélection
vérifiée** ([Projets](projects.md#continuer-avec-ce-que-vous-avez-garde)) : il confie à une
configuration enregistrée les documents que vous avez gardés. Il faut deux commandes. La première
montre la sélection, la seconde continue avec exactement ce qui a été montré.

```bash
kalamu-cli projects continue rapports --pipeline "Thèmes des rapports"
kalamu-cli projects continue rapports --pipeline "Thèmes des rapports" --approve 3f9c02ab71de --ceiling 10
kalamu-cli projects continued rapports                # ce qui a continué auparavant
kalamu-cli projects continued rapports 5b1e0d44       # une sélection, document par document
```

La première range chaque document sous ce qu’il devient, comme la page, avec l’origine de la décision
et la réponse du modèle. Viennent ensuite l’estimation, les fournisseurs et ce qui a changé depuis la
dernière sélection, puis un code. Rien n’est créé et rien n’est envoyé.

`--approve <CODE>` établit de nouveau la sélection. Si elle est toujours celle pour laquelle le code a
été donné, elle devient un traitement, rattaché au projet et suivi jusqu’à sa fin comme `run` en suit
un. Si quelque chose a changé (une étiquette, une correction, la configuration), elle est montrée de
nouveau avec un nouveau code, rien n’est créé, et la commande s’arrête avec le code de sortie `9`.

- `--collection <NAME>` : les documents de cette collection seulement.
- `--read texts` ou `--read files` : ce que la configuration reçoit de chaque document, son texte tel
  que vous l’avez corrigé ou le fichier lui-même. Les textes, pour une configuration qui lit des
  textes.
- `--question <QUESTION>` : la question dont les réponses figurent à côté de vos décisions, par ses
  mots ou par le traitement qui l’a posée ; `none` pour aucune.
- `--document <DOCUMENT>`, `--lacking` et `--outdated` : ces documents seulement, ou ceux dont le
  [tableau comparatif](#tableau-comparatif) dit qu’ils restent à lire ou qu’ils ont été lus avec un
  prompt antérieur.
- `--leave-behind` : continuer sans les documents gardés qui ne peuvent pas être lus, ou qui l’ont été
  plusieurs fois sans résultat retenu (`projects prefer` en choisit un). Sans cette option, ils
  arrêtent la commande (code `2`).
- `--again` : confier de nouveau les documents qu’une sélection antérieure a déjà confiés à la même
  configuration, inchangés depuis.
- `--name`, `--out`, `--ceiling` et `--allow-send` fonctionnent comme pour
  [`run`](command-line-jobs.md#lancer-un-traitement-run).

Donnez les mêmes options aux deux commandes, puisque le code vaut pour ce qu’elles montrent. Une
configuration qui enverrait les documents d’un projet gardé sur cet ordinateur est refusée (code `5`).

`continued` liste ce qui a continué, la dernière sélection d’abord ; nommez-en une, par les premiers
caractères de son identifiant ou de celui de son traitement, pour voir ses documents tels qu’ils
étaient ce jour-là. `status` nomme la sélection dont un traitement est issu.

## Comparer les documents côte à côte (`projects matrix`) {#tableau-comparatif}

`projects matrix <PROJECT>` est le **Tableau comparatif**
([Projets](projects.md#comparer-les-documents-cote-a-cote)) : ce que les analyses du projet ont répondu
de chaque document, et ce que sont devenus ceux qu’elles n’ont pas lus. La commande lit ce qui est
enregistré. Aucun modèle n’est interrogé.

```bash
kalamu-cli projects matrix mosquees                   # ce que chaque document est devenu
kalamu-cli projects matrix mosquees --with-answers    # ses réponses aussi, avec leurs passages
kalamu-cli projects matrix mosquees --answer "Sources and data/Kind=Archives" \
  --answer "Sources and data/Role=Used by the authors"
kalamu-cli projects export matrix mosquees comparaison.xlsx --order year
kalamu-cli projects export evidence mosquees passages.xlsx
```

Elle commence par les analyses de ces documents, chacune avec le nombre de ceux qu’elle a lus, et, pour
celle qui est montrée, ses lectures et ses colonnes. Suit une ligne par document.

- `--collection`, `--tag`, `--decision` (`kept`, `set-aside`, `undecided` ou `all`) : quels documents.
  Ceux que vous avez gardés, ou tous si aucun ne l’est.
- `--analysis <ANALYSIS>`, répété pour plusieurs : sinon l’analyse qui en a lu le plus.
- `--reading <READING>` : la lecture qui compte quand un document a été lu plusieurs fois.
  `projects prefer` choisit pour un seul document.
- `--column` ou `--without-column <COLUMN>`, répétés : quelles colonnes, par leurs libellés. Ceux des
  prompts fournis avec Kalamu, et leurs choix, sont ici en anglais, comme ils sont enregistrés.
- `--words <WORDS>`, `--state <STATE>` et `--answer <COLUMN>=<VALUE>` restreignent les lignes. Dans une
  colonne qui cite son texte, `<COLUMN>/<FIELD>=<VALUE>` demande ce que dit une entrée, et plusieurs
  réponses demandées dans cette colonne sont cherchées dans la même entrée. Rien après le `=` trouve les
  documents sans réponse.
- `--order title`, `author` ou `year`.

`projects export matrix` et `projects export evidence` écrivent les deux fichiers du menu **Exporter** du
tableau, avec les mêmes options : un tableau filtré peut ainsi être écrit de nouveau plus tard.
`--profile <NAME>` donne plutôt aux documents les colonnes d’un [profil d’export](#profils).
[Ce que contient chaque colonne](../../formats.md#the-comparison-table), en anglais.

Pour lire ce qui manque, `projects continue` accepte `--lacking` (les documents à qui les questions de la
configuration n’ont pas été posées, ou qui ont changé depuis), `--outdated` (ceux lus avec un prompt
antérieur), ou `--document`, répété, pour des documents que vous nommez :

```bash
kalamu-cli projects continue mosquees --pipeline "État de l’art" --lacking
```

## Comparer des documents choisis (`projects compare`) {#comparer-des-documents}

`projects compare <PROJECT> <DOCUMENT>...` dit si des documents choisis ensemble dans la page d’un
projet peuvent être comparés avec un autre modèle, et à partir de quel traitement : ils doivent tous
avoir été lus par un même traitement, avec un résultat retenu là où il y en a plusieurs
(`projects prefer`). Avec `--model` (et `--prompt`, `--reasoning`), la comparaison est faite sur eux
et suivie, comme [`compare with`](command-line-jobs.md#un-autre-modele) la fait, avec ses
`--estimate`, `--name`, `--ceiling` et `--allow-send`.

```bash
kalamu-cli projects compare entretiens "Entretien 3" "Entretien 7"
kalamu-cli projects compare entretiens "Entretien 3" "Entretien 7" --model gemini-4-carbon --estimate
```

## Les profils d’export (`profiles`) {#profils}

Un profil d’export, ce sont les colonnes qu’écrit **Exporter les descriptions**, dans votre ordre et
sous vos en-têtes, enregistrées dans la fenêtre **Exporter les descriptions** de l’application et
gardées pour tous les projets. `profiles` utilise les mêmes profils : un profil créé ici est proposé
dans l’application, et inversement. `projects export descriptions --profile` écrit avec l’un d’eux.

```bash
kalamu-cli profiles                                   # les profils
kalamu-cli profiles new "Liste d’archives" --from dublin-core   # ou --from every (par défaut)
kalamu-cli profiles show "Liste d’archives" --json > liste.json # le profil en fichier
kalamu-cli profiles check liste.json                  # ce qui l’empêche d’être enregistré, s’il y a lieu
kalamu-cli profiles save liste.json --replace         # enregistré par-dessus lui-même
kalamu-cli profiles fields entretiens                 # les champs auxquels les analyses d’un projet ont répondu
kalamu-cli profiles duplicate "Liste d’archives" --name "Import catalogue"
kalamu-cli profiles share "Liste d’archives" liste-archives --fixed-texts
kalamu-cli profiles import liste-archives.json
kalamu-cli profiles delete "Import catalogue"
```

- `new` crée un profil à partir des colonnes avec lesquelles un nouveau profil commence, comme
  **Nouveau profil** : **À partir de toutes les colonnes** (`--from every`) ou **À partir des termes
  Dublin Core** (`--from dublin-core`), et l’enregistre. Un nom déjà pris demande `--replace`.
- `show --json` écrit le profil lui-même. Changez ses colonnes dans un éditeur de texte, puis
  enregistrez-le avec `save` (`--replace` pour l’enregistrer par-dessus le profil de son nom ou de
  son identifiant, `-` pour lire l’entrée standard). `save` prend aussi un fichier partagé, et un
  profil écrit à la main n’a pas besoin d’`id`. Chaque colonne est un `heading` et une `value` :
  `{"kind": "title"}`, `{"kind": "part", "field": "creator"}`,
  `{"kind": "fixed", "text": "Fonds Diallo"}`, `{"kind": "text", "task": "text_extraction"}`,
  `{"kind": "answer", "key": "people"}`, `{"kind": "labelled", "key": "people"}` (sous les libellés
  du dictionnaire) et les autres que propose l’application. `list_separator`, `missing` et
  `join_lines` correspondent à **Entre les éléments d’une liste**, **Texte d’une cellule vide** et
  **Remplacer les retours à la ligne d’une valeur par une espace**.
- `check` et `save` refusent un profil comme **Enregistrer le profil** le refuse (pas de nom, pas de
  colonnes, un en-tête manquant ou en double, une valeur que Kalamu ne peut pas donner), en nommant
  la colonne en cause (code `2`).
- `fields <PROJECT>` liste par clé les champs auxquels les analyses du projet ont répondu : ce que
  nomme une colonne `answer` ou `labelled`.
- `share` fait ce que fait **Partager…** : un fichier qu’un autre Kalamu importe (`.json` s’ajoute),
  ses textes fixes laissés vides sauf avec `--fixed-texts`, car ils peuvent être propres à un projet ;
  un fichier déjà présent demande `--replace`. `import` fait ce que fait **Importer un profil…**,
  sous un nom encore libre. `delete` demande d’abord, ou prend `--yes` ; les fichiers déjà exportés
  restent tels quels.
