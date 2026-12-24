---
title: Dresser une table des matières détaillée
nav: Table des matières
lede: Un numéro de journal, un dossier d’archives ou un livre numérisé d’un seul tenant devient la liste de ses articles ou de ses pièces, chacun avec ses pages.
description: Découper un numéro de journal, un dossier d’archives ou un livre numérisé en articles ou en pièces, avec pages, auteurs et résumés, et travailler sur chacun.
---

[English](../contents.md)

Un PDF de soixante pages peut contenir trente lettres, ou un numéro et ses vingt articles.
**Table des matières détaillée** le parcourt page par page et donne une entrée pour chaque article
ou chaque pièce : son titre, ses pages, et ce que vous voulez en savoir. Une fois la liste
corrigée, vous pouvez lire, analyser ou exporter chaque pièce comme si elle avait été numérisée à
part.

![Une table des matières tirée d’un numéro de journal](../../store/screenshots/windows/fr/09-contents.png)
*Un numéro de journal, une entrée par article avec ses pages.*

## Lancer le traitement

Dans **Nouveau traitement**, ajoutez le fichier et choisissez **Table des matières détaillée**.
*De quel type de document s’agit-il ?* propose trois prompts tout prêts :

| Prompt | Ce que contient chaque entrée, outre son titre et ses pages |
| --- | --- |
| **Numéro de journal ou de magazine** | Les auteurs et un résumé. |
| **Dossier d’archives, pièce à pièce** | Le type de document, sa date, son expéditeur, son destinataire, un résumé et les noms qu’il contient. |
| **Livre, rapport ou thèse** | Son niveau (partie, chapitre ou section), ses auteurs et un résumé. |

Pour demander autre chose, modifiez ces champs dans **Prompts**, comme
[ceux d’une analyse](prompts.md#les-champs-dune-analyse).

- **Un fichier par numéro, dossier d’archives ou volume.** Des photographies peuvent être lues
  comme les [pages d’un seul document](prepare-files.md#nommer-les-pages-dun-document-de-photos).
  Si vous comptez ensuite travailler pièce par pièce, réunissez-les d’abord dans un seul PDF.
- **Deux modèles se partagent le travail.** L’un lit chaque page, ce qui est le plus difficile. Un
  second, choisi sous **Regrouper les pages avec**, réunit les pages en entrées. C’est plus simple :
  un petit modèle bon marché, du même fournisseur ou d’un autre, s’en acquitte en général bien.
- **Essayez d’abord quelques pages.** Pour un long document, cochez la case sous *Faire d’abord un
  essai*, et regardez le résultat avant de lancer le tout.

## Corriger les entrées

Dans la relecture, les entrées se trouvent à côté du scan. Cliquez sur l’une d’elles pour voir sa
première page. Quand vous tournez les pages, les entrées de la page affichée sont marquées, et *Lu
sur cette page* donne ce que le premier modèle y a noté.

Trois choses sont à vérifier avant le reste : un article qui se poursuit sur une page plus
lointaine, deux articles qui partagent une page, et l’endroit où commence chaque pièce. Un dossier
d’archives demande le plus d’attention, car une lettre n’a pas de titre : un modèle peut en réunir
deux.

**Corriger les entrées** ouvre la liste. Changez un titre, les pages ou tout autre champ, choisissez
**Ajouter une entrée** pour celle que le modèle a manquée, ou retirez-en une. Ce que le modèle a
écrit est gardé en dessous, comme partout dans Kalamu.

## Travailler pièce par pièce

Quand la liste est juste, appuyez sur **Pièces**, puis sur **Créer les pièces à partir des
entrées**. Chaque entrée devient une pièce, avec son titre, ses pages et ses champs. Les pièces sont
ensuite à vous, et corriger les entrées par la suite ne les change plus :

- **Corriger** change le titre d’une pièce et ses pages, écrites dans l’ordre de lecture et selon la
  numérotation du document : `1, 3-5, 8 (gauche)`.
- **Joindre à la suivante** réunit un article et sa suite.
- **Scinder** sépare une pièce qui en est deux, à la page que vous choisissez.
- **Ajouter une pièce** et **Retirer** font ce qu’ils disent.

Une pièce se compose de pages entières. Quand deux articles partagent une page, chacun la prend en
entier, et la liste vous le signale. Un modèle qui lit l’un voit alors aussi l’autre.

Sélectionnez les pièces voulues, puis :

- **Extraire le texte** lance un traitement qui ne lit que leurs pages, chaque pièce comme un
  fichier distinct ;
- **Analyser** pose vos questions à chaque pièce, et non au numéro entier ;
- **Exporter** écrit les pages de chaque pièce en PDF dans un dossier de votre choix, avec la liste
  des pièces en classeur Excel, en CSV et en JSON.

Pour l’instant, seules les pièces d’un PDF peuvent être lues ou exportées séparément.

## Les fichiers écrits

La table des matières est écrite à côté de l’original, dans les formats que vous avez cochés :
`.md` et `.docx` avec un titre par entrée, `.xlsx` et `.csv` avec une ligne par entrée, `.txt` et
`.json`. Ils contiennent vos corrections. Les [formats de fichiers](../../formats.md#tables-of-contents)
(en anglais) sont décrits un par un.
