---
title: Modèles, configurations et chaînes de traitement
nav: Modèles et configurations
lede: Lister les modèles que propose Kalamu, enregistrer vos configurations et vos prompts, les partager pour citer votre méthode, et enchaîner des configurations dans des chaînes de traitement qui attendent votre relecture, depuis un terminal.
description: Lister les modèles, enregistrer et partager configurations et prompts, et les enchaîner depuis un terminal, avec kalamu-cli models, pipelines, workflows et runs.
---

[English](../command-line-pipelines.md)

Ce que [la ligne de commande](command-line.md) dit une fois pour toutes vaut ici : comment se
désignent les choses, le consentement et les clés, les coûts. Rien sur cette page n’envoie quoi que
ce soit ni ne coûte quoi que ce soit, sauf `models --refresh`, qui télécharge la liste des modèles,
et les exécutions de chaînes à la fin.

En anglais, une configuration s’appelle *pipeline*, et une chaîne de traitement *workflow* : d’où
les noms des commandes.

## Les modèles (`models`) {#modeles}

`models` liste les modèles que Kalamu propose pour un nouveau travail, tirés de sa liste de modèles
et des serveurs ajoutés dans **Paramètres › Ollama et autres serveurs**, avec pour chacun
l’identifiant de son fournisseur, son identifiant, les tâches qu’il fait et les niveaux de
**Réflexion** qu’il accepte (`reasoning: low medium high`), ou, pour un modèle de décision qui lit les
images plus ou moins finement, ce que prend `--resolution` (`resolution: low medium* high`). Sous un
modèle hors ligne, une ligne dit à quoi il convient (`good for:`, en anglais).

```bash
kalamu-cli models --task text_extraction
kalamu-cli models --refresh
```

- `--task <TASK>` : seulement les modèles d’une tâche : `text_extraction`, `audio_transcription`,
  `analysis`, `contents`, `text_correction`, `translation` ou `quick_decision` (`text-extraction`
  avec des traits d’union est accepté aussi). Une étoile marque alors le niveau auquel démarre un
  traitement de cette tâche.
- `--refresh` fait d’abord ce que fait **Chercher une liste de modèles à jour** dans **Paramètres ›
  Général** : il télécharge la liste des modèles depuis le dépôt de Kalamu sur GitHub, la vérifie, et
  la garde si elle est plus récente que celle en usage, pour l’application aussi. Rien de ce qui est
  à vous n’est envoyé. Une liste qui ne passe pas les vérifications de Kalamu n’est pas utilisée, et
  `models` le dit.

Un modèle se désigne partout par son identifiant tel que `models` le liste, ou par
`fournisseur/identifiant` quand deux fournisseurs partagent un identifiant. Un modèle que Kalamu ne
propose plus est refusé, avec celui qui l’a remplacé.

## Les configurations (`pipelines`) {#configurations}

Une configuration, c’est ce que garde **Enregistrer comme configuration** dans **Nouveau
traitement** : un ou plusieurs modèles, un prompt, un niveau de **Réflexion**, des langues, des
formats et un dossier pour les résultats. Les configurations créées ici sont proposées dans
**Nouveau traitement**, et inversement.

```bash
kalamu-cli pipelines                      # les configurations enregistrées
kalamu-cli pipelines show Lettres         # ses modèles, prompt, réflexion, langues, formats, dossier
kalamu-cli pipelines delete Lettres       # les traitements faits avec elle gardent ce qu’ils ont lancé
```

### Créer une configuration {#creer-une-configuration}

`pipelines new` enregistre une configuration à partir des choix que vous tapez, comme le ferait
**Enregistrer comme configuration**. OCR et HTR sont une seule tâche, `text_extraction` ; c’est le
prompt qui distingue le texte imprimé de l’écriture manuscrite. Les prompts prêts à l’emploi sont
`text_extraction.printed`, `text_extraction.newspaper` et `text_extraction.handwritten`, et une
configuration peut les désigner par leur dernier mot.

```bash
kalamu-cli models --task text_extraction
kalamu-cli pipelines new --name "Lettres (HTR)" --model gemini-helium --prompt handwritten --reasoning low --language fr,ar --format txt,docx,page-xml --out resultats
kalamu-cli pipelines show "Lettres (HTR)"
kalamu-cli run -p "Lettres (HTR)" --name "Carton 12" scans
```

- `--name <NAME>` : le nom de la configuration, tel que `run --pipeline` le prend (sans tenir
  compte des majuscules).
- `--model <MODEL>` : un modèle tel que `models` le liste. Répétez `--model` pour chaque modèle à
  comparer, comme **Comparer avec un autre modèle** les ajoute dans **Nouveau traitement** : chacun
  lit les mêmes fichiers et écrit ses propres fichiers. Sans lui, la configuration part du modèle que
  **Nouveau traitement** choisirait pour la tâche.
- `--task <TASK>` : nécessaire seulement quand le modèle fait plusieurs tâches et qu’aucun prompt ne
  dit laquelle.
- `--prompt <PROMPT>` : un prompt tel que `prompts` le liste, par son identifiant, son nom ou le
  dernier mot d’un prompt prêt à l’emploi (`handwritten` est celui de l’extraction de texte, avant
  celui de la correction) ; sinon celui de la tâche par défaut.
- `--reasoning <LEVEL>` : la **Réflexion** de **Nouveau traitement**, parmi les niveaux que `models`
  liste pour ce modèle. Sans lui, le traitement démarre au niveau suggéré, comme dans l’application.
  Plus de réflexion coûte plus cher et prend plus de temps.
- `--language <CODE>` : les langues des documents (`fr`, `ar`), répétées ou séparées par des
  virgules ; détectées sinon.
- `--pace <PACE>` : `fast`, ou `economy` (aussi `batch`) pour **Rapidité et prix › Moins cher**
  dans **Nouveau traitement** : toutes les pages sont envoyées ensemble au service de traitement par
  lots du fournisseur, pour environ la moitié du prix, et les résultats peuvent prendre jusqu’à une
  journée. Refusé pour un modèle dont le fournisseur n’a pas de service par lots pour la tâche (un
  moteur hors ligne, par exemple). Rapide sinon.
- `--format <FORMAT>` : les formats à écrire (`txt`, `docx`, `page-xml`…), répétés ou séparés par
  des virgules ; sinon ceux que **Nouveau traitement** coche pour la tâche.
- `--out <FOLDER>` : le dossier des résultats ; à côté des fichiers lus sinon. `run --out` le
  remplace encore pour une exécution.
- `--replace` : remplacer la configuration déjà enregistrée sous ce nom ; sans cette option, un nom
  déjà pris est refusé.

Avec plusieurs modèles, donnez `--prompt` et `--reasoning` une fois pour tous, ou une fois par
`--model`, dans le même ordre :

```bash
kalamu-cli pipelines new --name "Deux mains" --model gemini-helium --model gemini-4-carbon --prompt handwritten --reasoning low --reasoning high
```

Les réglages de chaque modèle sont ceux que **Nouveau traitement** ouvre pour lui : une
transcription demande les locuteurs et leurs temps quand le modèle les donne, et une table des
matières est assemblée par le modèle le moins cher de son fournisseur. Un choix que le modèle ou la
tâche n’accepte pas (un niveau de **Réflexion** que le modèle n’a pas, un format que la tâche
n’écrit pas, le même modèle interrogé deux fois de la même façon) est refusé avec ce qui serait
accepté, et rien n’est enregistré (code `2`).

### Partager une configuration {#partager-une-configuration}

`pipelines export` écrit ce qu’écrit **Exporter « … » : modèles, réglages et prompts complets, pour
les citer ou les partager** dans **Nouveau traitement** : un fichier JSON qu’un autre Kalamu importe,
et la même fiche en Markdown à côté, pour une section de méthode
([Citer votre méthode](export.md#citer-votre-méthode)).

```bash
kalamu-cli pipelines export "Lettres (HTR)" methode/lettres-htr
kalamu-cli pipelines import lettres-htr.json
```

- `pipelines export <PIPELINE> <FILE>` : `.json` s’ajoute au nom du fichier, et le Markdown va à
  côté sous `<nom>.md`. Un fichier Markdown à vous déjà présent est gardé, et la fiche va sous
  `<nom> (2).md` ; une fiche que Kalamu y a écrite auparavant est remplacée. Un fichier JSON déjà
  présent n’est remplacé qu’avec `--replace`, comme la fenêtre d’enregistrement de l’application le
  demande d’abord.
- `pipelines import <FILE>` fait ce que fait **Importer une configuration** : la configuration est
  ajoutée sous un nom encore libre (`Lettres (2)`), ses résultats écrits à côté des fichiers lus
  plutôt que dans le dossier de la personne qui l’a partagée, avec les prompts qu’elle apporte. Un
  prompt identique à l’un des vôtres est utilisé tel quel ; tout autre devient un prompt à vous :
  une importation ne change jamais vos prompts ni ceux qui sont prêts à l’emploi.

Pour lancer une configuration partagée, importez-la d’abord, puis lancez-la par son nom avec `run`.

## Les prompts (`prompts`) {#prompts}

Ces commandes font ce que fait **Prompts** dans l’application. `prompts` liste les prompts de toutes
les tâches, ou d’une seule avec `--task`, chacun marqué `default`, `edited` ou `yours` comme
**Prompts** les marque.

```bash
kalamu-cli prompts --task text_extraction
kalamu-cli prompts show handwritten                  # les instructions et le message envoyé avec chaque page
kalamu-cli prompts show handwritten --instructions   # les instructions seules, prêtes à modifier
```

`prompts show <PROMPT>` affiche un prompt en entier : les instructions (le prompt système) et le
message envoyé avec chaque page. `--instructions` n’affiche que les instructions, et `--fields` les
champs d’une analyse ou d’une table des matières, en JSON. Un nom qui vaut pour plusieurs tâches
(`handwritten`) demande `--task`.

### Un prompt à vous {#votre-prompt}

Mettez ses instructions dans un fichier texte ou Markdown, et enregistrez-le sous un nom :

```bash
kalamu-cli prompts show handwritten --instructions > ma-main.md
# modifiez ma-main.md, puis :
kalamu-cli prompts new --name "Main de Dupuis" --task text_extraction --from ma-main.md --like handwritten
kalamu-cli pipelines new --name Journaux --model gemini-helium --prompt "Main de Dupuis"
```

- `--name <NAME>` et `--task <TASK>` : le nom du prompt, tel que `pipelines new --prompt` le prend,
  et la tâche à laquelle il sert.
- `--from <FILE>` : les instructions, envoyées comme prompt système ; elles peuvent utiliser
  `{languages}`. Passez `-` pour les lire sur l’entrée standard.
- `--like <PROMPT>` : le prompt dont partir, pour ce que le fichier ne remplace pas (le message
  envoyé avec chaque page, les champs d’une analyse) ; sinon celui de la tâche par défaut.
- `--request <FILE>` : un fichier avec le message envoyé avec chaque page, à la place de celui du
  prompt de départ.
- `--description <TEXT>` : une ligne qui dit à quoi il sert, affichée dans **Prompts**.
- `--fields <FILE>` : pour une analyse ou une table des matières, ses champs, dans un fichier JSON
  tel que `prompts show --fields` l’écrit ; sinon ceux du prompt de départ.
- `--replace` : remplacer votre prompt de ce nom, pour l’améliorer et relancer la configuration. Un
  prompt prêt à l’emploi n’est pas remplacé par `prompts new` : modifiez-le avec `prompts edit`.

### Modifier un prompt {#modifier-un-prompt}

`prompts edit <PROMPT>` modifie un prompt comme le fait **Prompts**, en gardant ce que vous ne
nommez pas. Un prompt prêt à l’emploi que vous modifiez devient votre version de celui-ci, marquée
`edited`, jusqu’à ce que vous le rétablissiez.

```bash
kalamu-cli prompts edit handwritten --from ma-main.md
kalamu-cli prompts show "Personnes et lieux" --fields > champs.json
# modifiez champs.json, puis :
kalamu-cli prompts edit "Personnes et lieux" --fields champs.json --question "Le commerce à Kankan"
```

- `--name <NAME>`, `--description <TEXT>` : un nouveau nom, une nouvelle ligne qui dit à quoi il
  sert.
- `--from <FILE>`, `--request <FILE>` : de nouvelles instructions, un nouveau message envoyé avec
  chaque page.
- `--fields <FILE>` : les champs d’une analyse ou d’une table des matières, tels que
  `prompts show --fields` les écrit (pour chaque champ, son libellé, ses instructions et sa sorte).
  Ils sont vérifiés comme **Prompts** les vérifie : une analyse demande au moins un champ, chacun
  avec un nom, et rien n’est enregistré sinon (code `2`).
- `--combine <FILE>` : pour une table des matières, les instructions qui assemblent les lectures des
  pages en entrées.
- `--question <TEXT>`, `--themes <FILE>` : pour une analyse, l’objet de votre recherche et vos thèmes
  ou votre guide d’entretien, un par ligne, envoyés avec chaque document ; `""` ou un fichier vide
  pour aucun.

### Des questions avec leurs passages {#questions-avec-passages}

Une [réponse avec passages à l’appui](analyse.md#reponses-avec-passages) est un champ de la sorte
`cited`, avec `"answer": true` :

```json
[
  {
    "label": "Archives",
    "instructions": "Les archives dont les auteurs se sont servis, ou qu’ils ne font que discuter.",
    "kind": {
      "type": "cited",
      "answer": true,
      "max": 5,
      "fields": [
        { "label": "Fonds", "kind": { "type": "text" } },
        { "label": "Rôle", "kind": { "type": "choice", "values": ["Employé", "Seulement discuté"] } }
      ]
    }
  }
]
```

- Un libellé et une sorte suffisent pour chaque champ : Kalamu remplit le reste.
- `max` est le nombre de réponses à ne pas dépasser, `1` pour une seule.
- `fields` est ce que dit chaque réponse, la réponse elle-même en premier. L’éditeur de **Prompts** ne
  fait que celle-ci ; ici, vous pouvez en ajouter d’autres à côté, un choix par exemple.

```bash
kalamu-cli prompts new --name Archives --task analysis --from archives.md --fields archives.json
kalamu-cli run --task analysis --model gemini-helium --prompt Archives --text-of 3f2a91c0 --format csv
```

La seconde ligne lit le texte d’un traitement terminé. Un scan, un PDF ou un enregistrement donné à un
tel prompt est refusé (code `2`) : il n’a pas encore de mots à citer. Les passages sont dans le fichier
qui se termine par `.quotations.csv`, et les réponses qu’aucun passage n’appuie dans `.exceptions.csv`
([leurs colonnes](../../formats.md#an-analysis-that-quotes-its-text), en anglais).

### Copier, supprimer et partager des prompts {#copier-supprimer-partager-prompts}

```bash
kalamu-cli prompts duplicate handwritten --name "Main de Dupuis (2)"
kalamu-cli prompts delete "Main de Dupuis (2)"
kalamu-cli prompts export "Main de Dupuis" "Personnes et lieux" --to mes-prompts.json
kalamu-cli prompts import mes-prompts.json
```

- `prompts duplicate <PROMPT> --name <NAME>` fait ce que fait **Dupliquer** : une copie de
  n’importe quel prompt, à vous de la modifier.
- `prompts delete <PROMPT>` fait ce que fait **Supprimer** pour un prompt à vous, sans retour
  possible, ou **Rétablir la version par défaut** pour un prompt prêt à l’emploi que vous avez
  modifié. La commande demande d’abord, ou prend `--yes`. Une configuration enregistrée qui nommait
  le prompt est nommée, car elle ne peut plus tourner avant d’en nommer un autre. Les traitements
  déjà lancés gardent le prompt qu’ils ont utilisé.
- `prompts export <PROMPT>... --to <FILE>` fait ce que fait **Exporter…** : les prompts nommés, dans
  un seul fichier JSON à partager (`--replace` remplace un fichier déjà présent).
- `prompts import <FILE>` fait ce que fait **Importer…** : chaque prompt du fichier ajouté comme
  l’un des vôtres, sans jamais en remplacer un que vous avez.

## Les jeux de questions (`questions`) {#jeux-de-questions}

Ces commandes font ce que fait **Prompts › Jeux de questions** dans l’application : les questions
fermées qu’une [décision rapide](quick-decision.md) pose à chaque fichier, enregistrées sous un
nom. `questions` liste les jeux enregistrés, et `questions show <SET>` en affiche un, ses questions
numérotées à partir de 1, chacune avec sa sorte, sa clé (son nom dans les exports) et ses choix ou
ses niveaux.

```bash
kalamu-cli questions
kalamu-cli questions show "Trier les pages"
kalamu-cli questions show "Trier les pages" --json   # le jeu tel que l’application l’enregistre
```

### Faire un jeu de questions {#faire-un-jeu-de-questions}

`questions new` enregistre un jeu avec sa première question ; `questions add` ajoute les autres,
chacune après la dernière. Une question est oui ou non, sauf si vous donnez ses choix ou ses
niveaux.

```bash
kalamu-cli questions new --name "Trier les pages" --text "Cette page est-elle manuscrite ?" \
  --yes-means "La plus grande partie du texte est écrite à la main"
kalamu-cli questions add "Trier les pages" --text "De quelle sorte de document s’agit-il ?" --key sorte \
  --option lettre --option rapport --option "formulaire imprimé=Un formulaire imprimé, puis rempli à la main"
kalamu-cli questions add "Trier les pages" --text "Cette page est-elle lisible ?" \
  --level Illisible --level "Difficile à lire" --level "Facile à lire"
```

- `--name <NAME>` : le nom du jeu ; `--description <TEXT>` : une ligne qui dit à quoi il sert.
- `--text <TEXT>` : la question telle que le modèle la lit.
- `--option <OPTION>`, une fois par choix, de 2 à 255 : une question à un choix parmi plusieurs.
  Écrivez un choix par son nom, ou sous la forme `nom=ce qu’il veut dire` ; le modèle lit les deux.
- `--level <LEVEL>`, une fois par niveau, du plus bas au plus haut, de 2 à 10 : une échelle.
- `--yes-means <TEXT>`, `--no-means <TEXT>` : pour une question oui ou non, ce que veut dire
  chaque réponse quand la question ne le dit pas d’elle-même.
- `--key <KEY>` : le nom de la question dans les tableaux exportés (lettres, chiffres, `-` et `_`,
  jusqu’à 64). Sans lui, un nom est fait à partir du texte (`cette_page_est_elle_manuscrite`) et
  gardé ensuite.
- `--from <FILE>` (pour `new`, à la place de `--text`) : toutes les questions d’un fichier, soit un
  fichier écrit par **Exporter…** ou `questions export` qui contient un seul jeu, soit du JSON avec
  une liste `questions`, comme `questions show --json` l’écrit dans `question_set`.
- `--replace` (pour `new`) : remplace votre jeu de ce nom.

Chaque modification est enregistrée aussitôt et vérifiée comme le fait **Enregistrer** dans
l’application : un choix d’une seule option, une échelle de onze niveaux ou une clé avec une espace
sont refusés avec une phrase qui dit pourquoi, et rien n’est enregistré (code de sortie `2`).

### Modifier un jeu de questions {#modifier-un-jeu-de-questions}

Une question se désigne par son numéro, tel que `questions show` le donne, ou par sa clé.

```bash
kalamu-cli questions change "Trier les pages" 1 --text "La plus grande partie de cette page est-elle manuscrite ?"
kalamu-cli questions change "Trier les pages" sorte --option lettre --option rapport --option formulaire
kalamu-cli questions move "Trier les pages" sorte --to 1
kalamu-cli questions remove "Trier les pages" 3
```

- `questions change <SET> <QUESTION>` modifie ce que vous nommez et garde le reste : `--text`,
  `--key`, `--option` ou `--level` (tous les choix ou tous les niveaux d’un coup), `--yes-no` pour
  en faire une question oui ou non, `--yes-means` et `--no-means`. Une question reformulée garde sa
  clé, si bien que les exports précédents correspondent toujours ; `--key` lui en donne une autre.
- `questions move <SET> <QUESTION> --to <N>` la place au rang `N`, à partir de 1.
- `questions remove <SET> <QUESTION>` la retire.

Ajouter ou retirer une question modifie un peu les autres réponses : pour essayer une variante d’un
jeu auquel vous vous fiez, copiez-le d’abord.

### Copier, supprimer et partager des jeux de questions {#copier-supprimer-partager-questions}

```bash
kalamu-cli questions rename "Trier les pages" "Trier la boîte des années 1950"
kalamu-cli questions duplicate "Trier la boîte des années 1950" --name "Tri, second essai"
kalamu-cli questions delete "Tri, second essai"
kalamu-cli questions export "Trier la boîte des années 1950" --to tri.json
kalamu-cli questions import tri.json
```

- `questions rename <SET> <NAME>` : un autre nom, `nom (2)` quand le vôtre est pris.
- `questions duplicate <SET> --name <NAME>` fait ce que fait **Dupliquer**.
- `questions delete <SET>` fait ce que fait **Supprimer**. La commande demande d’abord, ou prend
  `--yes` ; les traitements déjà faits gardent les questions qu’ils ont posées.
- `questions export <SET>... --to <FILE>` fait ce que fait **Exporter…** (`--replace` remplace un
  fichier déjà présent), et `questions import <FILE>` ce que fait **Importer…** : chaque jeu du
  fichier ajouté comme l’un des vôtres, sous un nouveau nom quand l’un des vôtres porte déjà le
  sien. Un fichier de prompts est refusé, et `prompts import` refuse un fichier de jeux de questions.

## Les chaînes de traitement (`workflows`) {#chaines}

Une chaîne de traitement fait tourner des configurations l’une après l’autre sur les mêmes fichiers,
comme **Chaînes de traitement** dans l’application : extraire le texte, le vérifier, puis l’analyser
([Un traitement après l’autre](workflows.md#un-traitement-après-lautre)).

```bash
kalamu-cli workflows                        # les chaînes enregistrées, avec leurs versions et leurs étapes
kalamu-cli workflows show "Lire et lister"  # le modèle, le prompt, ce que lit chaque étape, sa relecture
```

### Construire une chaîne étape par étape {#construire-une-chaine}

Une chaîne se construit à partir de configurations enregistrées, comme dans l’éditeur de chaînes de
l’application ; chaque étape est une configuration enregistrée (`pipelines new` en crée une à
partir d’un modèle et d’un prompt). Les règles de l’éditeur valent ici, décidées par le même code :
une étape ajoutée lit le dernier texte avant elle qu’elle peut lire (une analyse lit le texte de
l’extraction, une traduction la correction), et toute autre lit les fichiers. Chaque changement est
vérifié comme le vérifie **Enregistrer** et enregistré comme la version suivante de la chaîne ; les
exécutions déjà commencées gardent les étapes avec lesquelles elles ont commencé.

```bash
kalamu-cli workflows new "Lire et lister" --step Lettres --step "Personnes et lieux"
kalamu-cli workflows step set "Lire et lister" 1 --review
kalamu-cli workflows step move "Lire et lister" 2 --to 1
kalamu-cli workflows show "Lire et lister"
```

Les étapes sont numérotées à partir de 1, comme `workflows show` les numérote. Ce que l’éditeur ne
proposerait pas est refusé avec la raison, et rien n’est enregistré.

- `workflows new <NAME> --step <PIPELINE>...` fait ce que fait **Nouvelle chaîne**, un `--step` par
  étape, dans l’ordre. Un nom déjà pris est refusé : changez plutôt les étapes de cette chaîne.
- `workflows new [NAME] --example <EXAMPLE> [--language <CODE>]` part d’une des chaînes d’exemple
  prêtes à l’emploi (`letters`, `interviews`, `library`, `translated` ou `ocr-keep-layout`),
  construite sur les modèles que **Nouveau traitement** proposerait. Passez `--language` pour
  `ocr-keep-layout` (langue de lecture de Tesseract) ou `translated` (langue cible).
- `workflows step add <WORKFLOW> <PIPELINE>` (ou `--prompt <PRESET>`) fait ce que fait **Ajouter
  une étape**, en dernier : soit une configuration enregistrée, soit un prompt transformé en étape
  sur le modèle que **Nouveau traitement** proposerait pour sa tâche.
- `workflows step move <WORKFLOW> <STEP> --to <PLACE>` correspond à **Monter l’étape *n*** et
  **Descendre l’étape *n***, vers n’importe quelle place. Ce que lit chaque étape suit l’étape
  qu’elle lisait ; une étape qui lirait alors une étape placée après elle lit les fichiers.
- `workflows step remove <WORKFLOW> <STEP>` correspond à **Retirer l’étape *n*** ; une étape qui la
  lisait lit les fichiers. Une chaîne garde au moins une étape : supprimez-la avec
  `workflows delete`.
- `workflows step set <WORKFLOW> <STEP>` change une étape :
  - `--reads files` ou `--reads <N>` : **Porte sur**, les fichiers ou le texte d’une étape
    précédente, parmi ce que l’éditeur propose (les champs d’une analyse ne sont pas un texte
    qu’une autre étape lit, et une table des matières ne lit que des numérisations).
  - `--review` ou `--no-review` : **Me laisser vérifier les résultats avant de continuer**, pour une
    étape qu’une étape suivante lit.
  - `--prompt <PROMPT>` : **Prompt**, un autre prompt de la tâche de l’étape, pour une étape d’un
    seul modèle. Une étape qui porte encore le nom de son prompt prend le nom du nouveau.
  - `--language <CODE>` : **Traduire en** pour une traduction, ou la langue des documents pour un
    modèle qui ne la détecte pas (Tesseract).

### Une chaîne en fichier {#chaine-en-fichier}

`workflows show --json` écrit une chaîne en JSON, que `workflows save` relit : changez le modèle,
le prompt, ce que lit une étape ou sa relecture dans un éditeur de texte, puis enregistrez-la.

```bash
kalamu-cli --json workflows show "Lire et lister" > lire-et-lister.json
# modifiez lire-et-lister.json, puis :
kalamu-cli workflows save lire-et-lister.json --replace
```

- `workflows save <FILE>` enregistre une chaîne depuis un fichier JSON (`-` pour l’entrée
  standard), vérifiée comme l’application la vérifie : un nom, un modèle pour chaque étape, une
  étape qui lit du texte lit une étape précédente, une traduction a sa langue, et ses modèles et ses
  prompts existent dans Kalamu. Enregistrer sous le nom d’une chaîne existante crée sa version
  suivante, seulement avec `--replace` ; les exécutions déjà commencées gardent leurs étapes et
  leurs prompts.
- `workflows duplicate <WORKFLOW> --name <NAME>` fait ce que fait **Dupliquer** : une copie, première
  version d’elle-même, numérotée si le nom est pris.
- `workflows delete <WORKFLOW>` fait ce que fait **Supprimer** ; ses exécutions et leurs traitements
  sont gardés. La commande demande d’abord, ou prend `--yes`.
- `workflows export <WORKFLOW> <FILE>` fait ce que fait **Exporter** : le JSON qu’un autre Kalamu
  importe et le Markdown à côté, écrits comme `pipelines export` les écrit.
- `workflows import <FILE>` fait ce que fait **Importer une chaîne** : sous un nom encore libre, avec
  ses prompts, sans les dossiers de sortie de la personne qui l’a partagée. Pour exécuter une chaîne
  partagée, importez-la d’abord.

## Exécuter une chaîne (`runs`) {#executer-une-chaine}

`runs start` exécute une chaîne enregistrée, comme **Exécuter sur des fichiers** puis **Lancer**, et
la suit jusqu’à ce que plus rien ne tourne de lui-même : toutes les étapes faites, ou une étape qui
vous attend. Chaque étape est un traitement comme un autre : `jobs` la liste, `text` et `export` la
lisent.

```bash
kalamu-cli runs start "Lire et lister" scans --name "Carton 12" --out resultats
kalamu-cli runs                                # les exécutions, les plus récentes d’abord
kalamu-cli runs show 7c41e2d9                  # l’état et le traitement de chaque étape
kalamu-cli text 5d0b9e13 > etape1.txt          # vérifier le texte de l’étape 1, ou dans la relecture
kalamu-cli runs approve 7c41e2d9 1             # Continuer : les étapes suivantes le lisent
```

- `runs start <WORKFLOW> <FILE>...` : les fichiers ou dossiers, lus comme `run` les lit, pour la
  première étape qui lit les fichiers. `--name` nomme l’exécution et le traitement de chaque étape
  (`Carton 12 · Extract`) ; `--out <FOLDER>` y écrit les résultats de toutes les étapes. `--turn` et
  `--split-double-pages` [préparent les images](command-line-jobs.md#images-couchees-et-doubles-pages)
  comme pour `run`.
- `runs start <WORKFLOW> --project <PROJECT>` : les documents d’un projet au lieu de fichiers,
  choisis avec `--document`, `--collection` et `--tag` comme pour
  [`run --project`](command-line-jobs.md#documents-dun-projet), comme **Exécuter une chaîne** la
  lance depuis la page **Projets**. Le traitement de chaque étape est lié au projet (dans la
  collection choisie) quand il démarre, aussi quand `runs approve` ou `runs resume` le démarre.
- Une étape qui attend **Me laisser vérifier les résultats avant de continuer** arrête l’exécution
  (code `9`) : vérifiez et corrigez ses résultats, dans l’application ou avec `text`, puis
  `runs approve <RUN> <STEP>` (**Continuer**). Une étape dont des pages n’ont pas pu être lues
  l’arrête aussi (code `6`) : `retry <JOB>` les relit, ou `runs approve` continue avec ce qui a été
  lu (**Continuer avec ce qui a été lu**).
- `runs resume <RUN>` reprend une exécution là où elle s’est arrêtée : une étape en pause à son
  plafond (code `7`) ou par <kbd>Ctrl</kbd>+<kbd>C</kbd>, ou une exécution dont le terminal a été
  fermé. Les traitements des étapes dont l’entrée est prête sont créés, comme l’application les crée
  à son ouverture, et chaque traitement d’étape en pause, interrompu ou pas encore commencé repart,
  sans renvoyer ce qui a été lu. `--ceiling <USD>` donne à ces traitements un nouveau plafond.
- `runs show <RUN>` affiche une exécution ; `runs show --job <JOB>` l’exécution et l’étape dont un
  traitement fait partie. Une exécution se désigne par son identifiant, ses premiers caractères ou
  son nom.
- `runs cancel <RUN>` fait ce que fait **Arrêter l’exécution** : aucune autre étape ne démarre, et
  ce qui a été lu est gardé. `runs delete <RUN>` fait ce que fait **Retirer de cette liste** : ses
  traitements et leurs résultats sont gardés. Les deux demandent d’abord, ou prennent `--yes`.

Le traitement d’une étape ne tourne que tant que `kalamu-cli` suit l’exécution : `runs start`,
`runs approve` et `runs resume` restent donc jusqu’à ce que l’exécution se termine ou vous attende.
Le consentement est demandé pour chaque fournisseur auquel les étapes envoient avant que l’exécution
ne démarre, et avant `approve` ou `resume` pour les étapes qu’elles peuvent démarrer ;
`--allow-send` accepte pour l’exécution. Un projet gardé sur cet ordinateur est refusé (code `5`),
les limites de **Paramètres › Dépenses** s’appliquent au traitement de chaque étape, et
<kbd>Ctrl</kbd>+<kbd>C</kbd> met en pause les étapes en cours (code `130`).
