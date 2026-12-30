---
title: Noms, traductions et pseudonymes
nav: Noms et pseudonymes
lede: Réunissez les graphies d’un nom en une seule entrée, choisissez sa traduction, ou remplacez-le dans les copies que vous partagez.
description: Rapprocher les graphies des personnes, des lieux et des organisations d’un corpus, garder une traduction pour chacun et écrire des copies pseudonymisées.
---

[English](../dictionary.md)

Une même personne peut être *Amadou Diallo*, *A. Diallo* et *Diallo (Amadou)* dans un même fonds, et *Dialo* là où le modèle a mal lu. Le **Dictionnaire** d’un projet rassemble les
noms et les termes relevés par vos analyses, et vous laisse dire lesquels sont les mêmes.

![Le dictionnaire des noms d’un projet, avec des regroupements proposés](../images/fr/dictionary.png)
*Le dictionnaire : des graphies réunies en entrées, avec les regroupements proposés par un modèle.*

## Réunir les graphies d’un nom

Il se remplit à mesure que vous analysez : tout champ de type liste, comme les personnes, les lieux ou les mots-clés, y ajoute ses noms. Chaque ligne dit combien de documents contiennent
le nom. Ouvrez-en une pour voir toutes ses graphies, et où il a été trouvé.

- **Fusionnez-les vous-même.** Cochez les graphies et choisissez **Fusionner en une entrée**, sous le libellé que vous préférez. Le filtre **Variantes possibles** montre les noms écrits de
  la même façon une fois écartés les majuscules, les accents, la ponctuation et l’ordre des mots, et les noms de plusieurs mots qui se prononcent de la même façon,
  comme *Aboubacar Cissé* et *Aboubakar Cissé*. Il n’envoie rien et ne coûte rien : commencez par lui.
- **Ou demandez à un modèle.** **Demander à un modèle de proposer des regroupements** envoie les noms, avec quelques titres de documents, et revient avec des propositions marquées **Certain**,
  **Probable** ou **Possible**. C’est le mot du modèle, pas une probabilité. Rien n’est fusionné avant que vous l’acceptiez. Un modèle hors ligne peut le
  faire aussi, environ quatre-vingts noms à la fois, ce qui prend plus de temps. Méfiez-vous de ce qu’un petit modèle dit **Possible** : lors de notre essai de
  Gemma 4 E4B, neuf fois sur dix, c’étaient deux personnes qui n’avaient en commun qu’un prénom ou un nom de famille.
- **Dites quand ils sont deux.** Deux frères peuvent porter le même nom de famille. **Garder distinctes** règle la question, et la paire n’est plus proposée.

Une fois réunis, les noms servent ailleurs. Les exports peuvent donner les réponses de vos analyses sous vos libellés. Une nouvelle transcription peut les recevoir, avec
**Ajouter les noms du dictionnaire de ce projet** sous **Noms et mots à orthographier**, et les écrit comme vous. Dans [Thèmes](themes.md), des thèmes réunis en une entrée ne forment plus qu’une ligne.

Les réponses elles-mêmes ne changent jamais : le dictionnaire se tient à côté d’elles.

## Traductions pour un glossaire

Ouvrez une entrée, choisissez une **Langue** sous **Traductions**, tapez la **Traduction** et cliquez sur **Enregistrer**. Quand vous traduisez des documents du projet, le
[Glossaire](correct.md#un-glossaire-de-vos-propres-termes) de Nouveau traitement les reprend toutes d’un coup, chacune avec toutes les graphies de son entrée. Elles sont gardées avec le dictionnaire,
dans son export et dans le [fichier de projet](project-files.md).

## Pseudonymes

Un comité d’éthique, un entrepôt de données ou un éditeur peut demander des transcriptions sans les noms. Kalamu fait la copie, et vous montre chaque endroit où il a changé quelque chose.

1. Dans le dictionnaire, cliquez sur **Pseudonymes**. Une colonne, **Remplacé par**, apparaît.
2. Ouvrez un nom, saisissez son **Remplacement** (*Personne 1*, *Lieu 2*) et cliquez sur **Enregistrer**. **Proposer** suggère le type de nom et le prochain numéro libre. Toutes les graphies de
   l’entrée sont remplacées.
3. Sur la page d’un document, cliquez sur **Afficher la copie pseudonymisée**. Chaque nom remplacé est marqué à sa place, et listé sous *Ce qui a été remplacé*.
4. Lisez la copie. Cliquez sur un nom marqué pour le laisser tel quel à cet endroit : Rose la personne, et une rose du jardin. Cliquez de nouveau pour le remplacer.
5. Regardez *Parties d’un nom remplacé encore dans la copie* : les noms de famille et les prénoms qui s’y trouvent seuls, soulignés dans le texte. Kalamu les laisse, car quelqu’un d’autre peut
   porter le même nom. **Remplacer par Personne 1** fait de l’un d’eux une graphie de ce nom, dans tous les documents du projet.
6. Cliquez sur **Exporter la copie pseudonymisée…**. Le fichier ne contient que le texte de la copie.

> **Une copie pseudonymisée n’est pas anonyme.** Kalamu remplace seulement les noms auxquels vous avez donné un remplacement, et seulement là où le texte les écrit comme le dictionnaire, même
> coupés par un trait d’union en fin de ligne ou touchés par le numéro d’une note. Il ne peut trouver ni un nom écrit autrement, ni les détails qui désignent quelqu’un sans le nommer : un métier,
> un village, un parent, une date. Lisez la copie en entier avant de la partager. Et un enregistrement garde les voix.

### Chercher ce qui identifie encore quelqu’un

Sur la copie pseudonymisée, **Vérifier les identifiants indirects…** demande à un modèle de signaler les métiers, les fonctions, les liens de famille et les dates qui pourraient encore mener à une
personne. **Analyser cette copie pseudonymisée…** lance toute autre analyse sur elle. Seule la copie est envoyée, sous le titre du document où les noms sont remplacés : jamais le nom ni
l’emplacement du fichier d’origine, ni un nom remplacé. Les résultats portent ce même nom, à côté de l’original, et leur `provenance.json` ne nomme ni l’original ni son projet.

### Ce que Kalamu garde

- **Le document ne change pas.** La copie est refaite chaque fois à partir de votre texte et de votre dictionnaire, tels qu’ils sont.
- **Vous exportez ce que vous avez lu.** Si le dictionnaire a changé pendant que la copie était ouverte, Kalamu refuse l’export, montre la nouvelle copie et vous la laisse lire d’abord. Si le texte a
  été corrigé, un nom que vous aviez laissé tel quel est de nouveau remplacé, et la carte le signale.
- **Les remplacements restent sur cet ordinateur.** Ils ne sont ni dans l’export du dictionnaire, ni dans un fichier de projet. **Enregistrer la table des remplacements…** les écrit quand vous le demandez.
  Cette table relie chaque pseudonyme au vrai nom : gardez-la à part des copies que vous partagez.

En chinois, en japonais, en thaï et dans d’autres langues écrites sans espaces, un nom court peut aussi se trouver à l’intérieur d’un mot plus long. Regardez de près ce qui a été remplacé.
