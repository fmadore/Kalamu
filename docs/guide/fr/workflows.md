---
title: Configurations et chaînes de traitement
lede: Enregistrez des réglages qui servent souvent, enchaînez-les sur les mêmes fichiers, et arrêtez-vous entre deux étapes pour vérifier le texte.
description: Enregistrer les réglages d’un traitement, enchaîner des étapes qui attendent votre relecture, et ne payer de nouveau que celles qui ont changé.
---

[English](../workflows.md)

Une recherche se contente rarement d’un seul traitement. Les lettres sont lues, puis vérifiées,
puis on y relève les noms ; les entretiens sont transcrits, corrigés, puis résumés. Kalamu peut
transmettre le texte d’un traitement au suivant, et retenir la suite d’opérations pour le prochain
carton.

Trois mots reviennent ici, et l’application les explique aussi, sous *Différence entre prompt,
configuration enregistrée et chaîne de traitement* :

- un [**prompt**](prompts.md), c’est ce que l’on dit à un modèle pour une tâche ;
- une **configuration**, ce sont tous les réglages d’un traitement : la tâche, le modèle, le
  prompt, les langues, les formats ;
- une **chaîne de traitement**, ce sont plusieurs étapes exécutées l’une après l’autre sur les
  mêmes fichiers.

## Un traitement après l’autre

Tout texte que vous avez vérifié peut passer directement dans un nouveau traitement avec
**Utiliser ce texte dans un nouveau traitement** : l’analyser, le corriger ou le traduire, sans
relire les fichiers. Le nouveau traitement prend le texte tel que vous l’avez corrigé ; les
corrections faites ensuite ne lui parviennent pas.

Vous pouvez aussi demander le traitement suivant avant même que le premier ait commencé. La
dernière section de Nouveau traitement, **Ensuite (facultatif)**, propose **Analyser le texte** une
fois qu’il est lu. Laissez cochée la case **Me laisser d’abord vérifier le texte** : l’analyse vous
attend, lit votre texte corrigé, et n’envoie rien avant que vous cliquiez sur **Continuer**.

Quand vous refaites souvent le même travail, enregistrez-le.

## Les configurations : des réglages à reprendre

En bas de Nouveau traitement, **Enregistrer comme configuration** garde sous un nom les réglages du
formulaire : la tâche, le ou les modèles, le prompt, les langues, les retours à la ligne, les
formats, le dossier des résultats. Les fichiers n’en font pas partie. Les configurations
enregistrées apparaissent en haut de Nouveau traitement, sous **Partir d’une configuration** : un
clic remplit le formulaire, et vous ajoutez le lot de fichiers suivant. Pour en changer une,
enregistrez les nouveaux réglages sous son nom : Kalamu demande avant de la remplacer. Dans un
projet, une configuration peut aussi recevoir [les documents que vous avez
gardés](projects.md#continuer-avec-ce-que-vous-avez-garde).

Exportez-en une pour la citer ou la transmettre à un collègue. Kalamu écrit deux fichiers :

- un fichier `.json` qu’un autre Kalamu lit avec **Importer une configuration**, prompts compris ;
- le même contenu en Markdown, pour une section méthodologique ou une annexe : chaque modèle et ses
  réglages, le texte complet de chaque prompt, les champs d’une analyse, les questions d’une décision
  rapide, le glossaire d’une traduction et les noms donnés à écrire à une transcription.

Aucun des deux ne contient de clé API, de fichier à vous ni le nom de votre dossier.

## Les chaînes de traitement : plusieurs étapes, et votre vérification entre elles

**Chaînes de traitement**, dans la barre latérale, réunit les chaînes que vous avez enregistrées et
les exécutions que vous avez lancées.

![Une exécution arrêtée après sa première étape, avec Continuer, en attendant que le texte soit vérifié](../../store/screenshots/windows/fr/04-workflow.png)
*Une chaîne de traitement : extraire, vérifier, puis analyser.*

### Partir d’un exemple

**Partir d’un exemple** propose cinq chaînes, construites avec les modèles pour lesquels vous avez
une clé :

| Exemple | Ce qu’il fait |
| --- | --- |
| **Lettres : lire, vérifier, puis personnes et lieux** | Lettres ou rapports numérisés, dont le texte est vérifié avant le relevé des noms. |
| **Entretiens : transcrire, vérifier, puis résumer** | Enregistrements transcrits, transcription corrigée, puis résumée pour la recherche. |
| **Texte de bibliothèque numérique : corriger, puis résumer** | Texte issu de la lecture automatique d’une bibliothèque numérique, corrigé, puis résumé. |
| **Documents dans une autre langue : lire, vérifier, traduire, puis résumer** | Documents numérisés lus et vérifiés, traduits dans la langue de votre choix, puis résumés à partir de la traduction. |
| **Lire et corriger, en gardant les positions** | Tesseract place chaque mot sur cet ordinateur, puis un modèle corrige le texte ligne par ligne face à la page, pour que les fichiers ALTO, PAGE XML et le PDF interrogeable gardent leurs boîtes. |

**Utiliser cet exemple** en ouvre un. Un dessin, en haut, montre comment les étapes s’enchaînent et
où vous intervenez. Changez ce que vous voulez, puis cliquez sur **Enregistrer**.

### Composer la vôtre

**Nouvelle chaîne** en ouvre une vide. **Ajouter une étape** propose tous les prompts, fournis ou
écrits par vous, avec le modèle que Nouveau traitement choisirait pour chacun, ainsi que **Vos
configurations**, avec les modèles que vous y avez enregistrés. Pour chaque étape :

- **Porte sur** dit ce que l’étape lit : *Les fichiers ou le texte sur lesquels vous l’exécutez*,
  ou le texte d’une étape précédente, *tel que vous l’avez corrigé*.
- **Me laisser vérifier les résultats avant de continuer** fait attendre les étapes qui la lisent.
  Cochez-la partout où une erreur se transmettrait : un nom mal lu à l’étape 1 donne une personne
  inexacte à l’étape 2.
- **Prompt** change de prompt sans quitter la page. Une traduction demande dans quelle langue
  **Traduire en**, et une lecture par Tesseract la **Langue** des documents.

Une étape peut lire le texte d’une extraction, d’une transcription, d’une correction ou d’une
traduction. Les réponses d’une analyse ou d’une table des matières sont des résultats, pas un texte
qu’une autre étape peut lire.

**Enregistrer** crée une nouvelle version de la chaîne. Les exécutions déjà lancées gardent les
étapes et les prompts de leur départ.

### L’exécuter

**Exécuter sur des fichiers**, puis **Choisir des fichiers**, lance la chaîne sur tout un dossier de
documents. Pour l’exécuter sur des documents déjà réunis dans un projet, sélectionnez-les dans ce
projet et choisissez **Exécuter une chaîne** ; ses traitements rejoignent alors le projet. Pour
l’exécuter sur un texte déjà lu, choisissez **Lui appliquer une chaîne de traitement** sous
**Utiliser ce texte dans un nouveau traitement**.

Avant que vous cliquiez sur **Lancer**, *Ce que chaque étape envoie* indique, étape par étape, ce
qui part, vers quel fournisseur, et à quel prix. Le coût d’une étape qui lit le texte d’une autre
n’est connu qu’une fois ce texte écrit. Si une étape lit sur cet ordinateur et qu’une étape
suivante envoie son texte ailleurs, Kalamu le signale : retirez cette dernière quand les documents
doivent rester chez vous.

### Vérifier, puis continuer

Chaque étape est un traitement comme les autres, avec sa page, sa relecture et ses fichiers. Quand
une étape vous attend, son traitement vient en tête de la barre latérale, sous *À vérifier*.
Corrigez le texte dans la relecture et cliquez sur **Continuer** : l’étape suivante le lit tel que
vous l’avez laissé.

Une exécution s’arrête aussi quand des pages n’ont pas pu être lues. Relancez-les depuis la page du
traitement, ou cliquez sur **Continuer avec ce qui a été lu** ; les pages laissées de côté sont
alors indiquées dans le `provenance.json` des étapes suivantes. **Arrêter l’exécution** annule les
étapes en cours et conserve ce qui a été lu.

### L’exécuter de nouveau

Exécuter une chaîne de nouveau ne fait payer que les étapes dont le modèle, le prompt ou le texte a
changé ; le reste vient des réponses déjà gardées. Vos corrections appartiennent au traitement où
vous les avez faites : une nouvelle exécution repart donc du texte des modèles. Pour partir du texte
que vous avez corrigé, choisissez plutôt **Utiliser ce texte dans un nouveau traitement**.

Quand un fournisseur remplace le modèle d’une étape, la page de la chaîne le marque *(remplacé)* et
propose **Utiliser …** avec le nouveau ; un modèle qui n’est plus servi est marqué *(plus servi)*.

### La partager

**Exporter** écrit la chaîne dans un fichier `.json`, avec ses prompts, et une notice Markdown à
côté. **Importer une chaîne** en lit une. Aucune clé, aucun fichier ni dossier n’y figure.
**Dupliquer** en fait une copie à modifier, et **Supprimer** retire une chaîne mais conserve ses
exécutions et leurs traitements.

Depuis un terminal, `kalamu-cli workflows` construit les chaînes étape par étape et `kalamu-cli
runs` les exécute : voyez [Les chaînes de traitement](command-line-pipelines.md#chaines).
