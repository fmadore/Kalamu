---
title: Prompts et champs
lede: Lisez exactement ce qui est demandé à un modèle, changez-le ou écrivez le vôtre, avec les champs que remplit une analyse.
description: Lire et adapter les prompts fournis avec Kalamu, écrire les vôtres, définir les champs d’une analyse ou les colonnes d’un registre, et les partager.
---

[English](../prompts.md)

Un prompt, c’est ce que l’on dit à un modèle avant qu’il lise votre page, votre enregistrement ou
votre texte : ce qu’il doit en faire, comment l’écrire, et ce qu’il doit laisser tel quel. Kalamu
en fournit un ou plusieurs pour chaque tâche, essayés sur des documents d’archives. [Les prompts
fournis](https://kalamu.frederickmadore.com/guide/fr/ready-made-prompts.html) les donne tous en
entier, et vous pouvez modifier chacun d’eux.

## Choisir un prompt pour un traitement

Dans **Nouveau traitement**, l’étape *Quel prompt le modèle doit-il suivre ?* propose les prompts
faits pour la tâche choisie, chacun avec une phrase qui dit ce qu’il fait. L’un d’eux est déjà
choisi : prenez le plus proche de vos documents. Pour une analyse, l’étape demande *Quelle analyse
le modèle doit-il faire ?*, et pour une table des matières *De quel type de document s’agit-il ?*.
Quand il y en a plus de dix, ils sont réunis dans un seul menu, avec la phrase de celui qui est
choisi en dessous.

**Lire ou modifier ces consignes dans Prompts** ouvre le prompt lui-même. *Ce formulaire reste tel
que vous l’avez laissé, fichiers compris* : **Retour au nouveau traitement**, en haut de Prompts,
vous y ramène, et le prompt montre les modifications que vous avez enregistrées.

Les modèles spécialisés dans la lecture ou la parole, comme Tesseract, Mistral OCR ou Whisper, ne
prennent pas de prompt. L’étape le dit, et il n’y a rien à choisir.

Quand vous comparez des modèles, ils suivent tous le même prompt. **Choisir pour chaque modèle
séparément** donne à chacun le sien, par exemple pour comparer deux prompts sur un même modèle, et
**Choisir une seule fois pour tous les modèles** revient à un seul.

## De quoi se compose un prompt

**Prompts**, dans la barre latérale, les range par tâche. Chacun porte la mention **Par défaut**,
**Modifié** quand vous l’avez changé, ou **Le vôtre**.

| Partie | Ce qu’elle dit |
| --- | --- |
| **Instructions (prompt système)** | Les règles : ce qu’il faut transcrire ou chercher, comment marquer un mot illisible, ce qu’il ne faut jamais corriger. |
| **Requête envoyée avec chaque page** (ou document) | La courte phrase qui accompagne chaque page et demande le travail. |
| **Sur quoi porte votre recherche ?** et **Vos propres thèmes ou votre guide d’entretien** | Pour l’analyse d’entretiens, et facultatifs : écrits une fois ici, ils partent avec chaque entretien. Ce que vous tapez dans **Analyser cet entretien** les remplace. |
| **Instructions pour regrouper les pages** | Pour une table des matières seulement : comment les lectures des pages deviennent des entrées. |
| **Pages chargées de texte** | Pour les journaux et autres pages aux colonnes serrées : quand un traitement lit plusieurs pages par appel, il en regroupe moins. |

Deux mots entre accolades sont remplis pour chaque traitement. `{languages}` devient les langues
choisies dans Nouveau traitement, ou la consigne de les détecter ; `{speakers}` devient le nombre
de personnes qui parlent dans un enregistrement. Un même prompt sert ainsi à plusieurs fonds.

## Modifier un prompt, ou en écrire un

Modifiez le texte et cliquez sur **Enregistrer**. Votre version remplace celle par défaut jusqu’à
ce que **Rétablir la version par défaut** ramène l’original. Pour garder les deux, cliquez sur
**Dupliquer** et modifiez la copie.

**Nouveau prompt** en ouvre un vide. Choisissez sous **Utilisé pour** la tâche à laquelle il
appartient, car Nouveau traitement ne le propose que pour elle, puis écrivez vos instructions ; la
requête et les champs d’une analyse partent du prompt par défaut de cette tâche. Dites ce que sont
les documents, d’où et de quand ils viennent, et ce qui y compte : *Vous lisez des pages de
journaux imprimés d’Afrique occidentale française, de 1940 à 1960. Transcrivez le texte tel qu’il
est imprimé, colonne par colonne, en gardant l’orthographe d’origine.*

Essayez un prompt modifié sur les pages que vous connaissez le mieux avant de le lancer sur le
reste. Les réponses sont gardées : seules les pages lues avec le nouveau prompt sont payées.

**Supprimer** et **Rétablir la version par défaut** demandent d’abord confirmation et ne peuvent
pas être annulés. Les traitements déjà faits gardent le prompt qu’ils ont utilisé, quoi qu’il
devienne : `provenance.json` en conserve le texte complet à côté des résultats. Si vous quittez la
page avec des **Modifications non enregistrées**, Kalamu vous le demande aussi.

## Les champs d’une analyse

Une analyse est un ensemble de champs à remplir pour chaque document, et chaque champ devient une
colonne du tableur. **Ajouter un champ** part d’un champ courant (Résumé, Personnes, Lieux,
Organisations, Mots-clés, Tonalité, Réponse avec passages à l’appui) ou d’un champ vide, **Autre**.
Donnez-lui un **Nom**,
choisissez le type de **Réponse**, et dites en une phrase, sous **Ce qui relève de ce champ**, ce
qui compte : *villes, villages et régions ; les mosquées comptent comme des lieux*.

| Réponse | Pour |
| --- | --- |
| **Texte** | Un résumé, un argument, une date telle qu’elle est écrite. |
| **Liste de noms ou de termes** | Des personnes, des lieux, des mots-clés. **Au plus** en limite le nombre. |
| **Un choix** | Une seule réponse de votre propre liste, comme Positive, Neutre ou Négative, écrite sous **Choix, séparés par des virgules**. |
| **Plusieurs choix** | Autant de réponses de votre liste qu’il en faut : les thèmes d’une grille de codage. |
| **Réponse avec passages à l’appui** | Une réponse rédigée, au-dessus des passages du texte sur lesquels elle repose. **Combien** en demande **Une seule réponse**, comme l’argument central, ou **Plusieurs réponses**, comme les sources employées, que limite **Au plus**. [Comment cela marche](analyse.md#reponses-avec-passages). |
| **Passages cités du texte** | Des citations seules, comme dans les analyses d’un entretien. Ce type vient avec les analyses prêtes à l’emploi qui s’en servent et ne se crée pas ici. |

**Demander une justification** fait dire au modèle, en quelques mots, pourquoi il a choisi une
réponse. Cochez-la pour tout ce qui demande un jugement, comme la tonalité : la justification
montre si le modèle a lu le passage comme vous l’auriez fait. Elle n’est pas proposée à côté des
passages, qui en disent davantage.

Les noms relevés par un champ de type liste peuvent alimenter le [dictionnaire](dictionary.md) du
projet.

### Une ligne par entrée

Pour un registre, un annuaire ou une liste de membres, cochez **Une ligne par entrée**. Les champs
deviennent des **Colonnes**, chaque page est lue séparément, et chaque entrée de la page devient
une ligne, numérotée selon sa place sur la page. Dites sous **Les entrées à relever** ce qui compte
pour une entrée, et ajoutez avec **Ajouter une colonne** chaque chose à y lire. [Un registre ou un
annuaire en tableau](analyse.md#un-registre-ou-un-annuaire-en-tableau) suit un tel traitement
jusqu’au bout, entrées à cheval sur deux pages comprises.

## Le prompt du dictionnaire

Un prompt n’appartient à aucun traitement. **Dictionnaire** est envoyé quand vous demandez à un
modèle de proposer quelles graphies du [dictionnaire](dictionary.md) d’un projet désignent la même
personne ou le même lieu. Ses instructions se modifient, par exemple pour dire que deux frères qui
portent le même nom de famille ne doivent jamais être regroupés ; la forme de sa réponse ne change
pas, car le dictionnaire la lit.

## La langue d’un prompt

Les prompts fournis sont écrits en anglais, la langue que les modèles suivent le mieux. Quand
l’interface de Kalamu est en français, Prompts affiche en français un prompt par défaut que vous
n’avez pas modifié, pour le lire : une note au-dessus indique *Traduction pour la lecture. Le
modèle reçoit ce prompt en anglais, tel qu’il est enregistré.* Le texte ne peut pas être modifié
tant que la traduction est affichée ; **Afficher l’original** montre l’anglais, qui est ce qui est
envoyé et ce que vous modifiez, et **Afficher la traduction** y revient. Les marques et les valeurs
que le modèle doit écrire, comme `[illegible]` ou les choix d’un champ, restent en anglais dans la
traduction. Le même prompt parvient au modèle, pour le même coût et les mêmes résultats, quelle que
soit la langue de l’interface.

**Dupliquer en français**, à côté de la note, crée un prompt à vous avec le texte français, et les
noms et l’aide des champs en français ; les choix par lesquels le modèle répond restent en anglais,
pour que ses réponses se lisent comme celles du prompt par défaut. Il est envoyé en français, tel
qu’il est écrit, et ne change pas avec la langue de l’interface. Un prompt en français peut attirer
les réponses d’un modèle vers le français : vérifiez qu’elles restent dans la langue que vous avez
demandée.

Vous pouvez écrire vos propres prompts dans la langue de votre choix.

## Les jeux de questions

Le second onglet de Prompts, **Jeux de questions**, contient les questions fermées d’une décision
rapide : voyez [Décision rapide](quick-decision.md).

## Partager des prompts

**Exporter…** écrit le prompt affiché dans un petit fichier JSON, champs compris, et **Importer…**
ajoute les prompts d’un tel fichier à côté des vôtres, sans jamais remplacer l’un d’eux. Pour citer
la façon dont un texte a été produit, le fichier `provenance.json` du traitement suffit : il
contient déjà le prompt entier.

Depuis un terminal, `kalamu-cli prompts` les affiche, les écrit, les modifie et les partage : voyez
[Les prompts](command-line-pipelines.md#prompts).
