---
title: Noms, traductions et pseudonymes
nav: Noms et pseudonymes
lede: Rassemblez les graphies d’un nom en une seule entrée, choisissez sa traduction, ou remplacez-le dans les copies que vous partagez.
description: Rapprocher les graphies des personnes, des lieux et des organisations d’un corpus, fixer leur traduction et écrire des copies pseudonymisées.
---

[English](../dictionary.md)

## Le dictionnaire

Les personnes, lieux, organisations et termes relevés par vos analyses sont rassemblés dans le
**Dictionnaire** du projet. Une même personne s’écrit souvent de plusieurs façons (une autre
translittération, des initiales, le nom de famille en premier) : le dictionnaire vous permet de
réunir ces graphies en une seule entrée, sous le libellé de votre choix.

![Le dictionnaire des noms d’un projet, avec des regroupements proposés](../images/fr/dictionary.png)
*Le dictionnaire : des graphies réunies en entrées, avec les regroupements proposés par un modèle.*

- Vous pouvez regrouper des entrées vous-même, ou cliquer sur
  **Demander à un modèle de proposer des regroupements**. Une proposition n’est jamais qu’une
  proposition : vous l’acceptez, la modifiez ou la refusez, et deux noms que vous avez décidé de
  garder séparés ne sont plus proposés.
- Les exports peuvent donner les réponses des analyses telles que le modèle les a écrites, ou
  sous les libellés de votre dictionnaire.
- Vous pouvez donner à une nouvelle analyse les noms déjà présents dans le dictionnaire, pour
  qu’elle les écrive comme vous.

### Traductions pour un glossaire

Une ligne peut porter la traduction que vous voulez pour elle, une par langue. Ouvrez ses détails,
choisissez la **Langue** sous **Traductions**, tapez la **Traduction** et cliquez sur
**Enregistrer**. Quand vous traduisez ensuite des documents du projet, le
[Glossaire](correct.md#traduire-un-texte) de Nouveau traitement les reprend toutes d’un coup,
chacune avec toutes les graphies de son entrée. Elles sont gardées avec le dictionnaire : elles
figurent donc dans son export et dans un
[fichier de projet](projects.md#enregistrer-un-projet-dans-un-fichier). Les écrire n’envoie rien.

### Pseudonymes

Un comité d’éthique, un entrepôt de données ou un éditeur peut demander des transcriptions
d’entretiens où les noms sont remplacés. Le dictionnaire peut faire ce rechercher-remplacer pour
vous, nom par nom, en vous montrant chaque endroit où il l’a fait.

1. Dans le dictionnaire, cliquez sur **Pseudonymes**. Une colonne **Remplacé par** apparaît.
   Cliquez de nouveau sur **Pseudonymes** pour la masquer ; rien de ce que vous avez saisi n’est
   perdu.
2. Cliquez sur un nom pour en afficher le détail, saisissez son **Remplacement** (*Personne 1*,
   *Lieu 2*) et cliquez sur **Enregistrer**. **Proposer** remplit le type de nom et le prochain
   numéro libre ; rien n’est envoyé. Toutes les graphies réunies dans l’entrée sont remplacées,
   ainsi que son libellé. **Retirer le remplacement** l’enlève.
3. Sur la page d’un document du projet, la carte **Copie pseudonymisée** apparaît dès que le
   dictionnaire compte un remplacement. Cliquez sur **Afficher la copie pseudonymisée** : la copie
   est faite à partir du texte retenu par le projet pour ce document (la lecture que vous avez
   retenue, avec vos corrections et les noms des personnes qui parlent), et chaque nom remplacé est
   marqué à sa place et listé sous *Ce qui a été remplacé*. Cliquez sur un nom marqué pour le
   laisser tel quel à cet endroit (une personne appelée Rose, et une rose du jardin) ; cliquez de
   nouveau pour le remplacer. Dans une langue écrite sans espaces, comme le chinois, le japonais ou
   le thaï, un nom court peut aussi se trouver à l’intérieur d’un mot plus long : regardez ce qui a
   été remplacé. Kalamu garde ces choix pour le texte du document : la copie les
   montre de nouveau la prochaine fois que vous l’ouvrez.
4. Cliquez sur **Exporter la copie pseudonymisée…** pour l’enregistrer en fichier texte. Le fichier
   ne contient que le texte de la copie.

Le document, son texte et vos corrections ne sont jamais modifiés : la copie est refaite chaque
fois que vous l’ouvrez, à partir du texte et du dictionnaire tels qu’ils sont.

Le fichier exporté est toujours la copie que vous avez lue. Si le dictionnaire a changé après
l’affichage de la copie (un nom qui a reçu un remplacement, deux entrées fusionnées, une graphie
retirée, un remplacement modifié ou retiré, un nom laissé tel quel depuis une autre fenêtre),
l’export est refusé : la copie est affichée de nouveau, telle que le fichier la contiendrait, pour
que vous la relisiez avant de l’exporter. Un nom laissé tel quel ne vaut que pour le texte sur
lequel vous l’avez choisi : une fois le texte corrigé, ou si le dictionnaire lit ce nom autrement,
il est de nouveau remplacé et la carte le signale (*Un nom que vous aviez laissé tel quel est de
nouveau remplacé…*) ; relisez alors la copie.

> **Une copie pseudonymisée n’est pas anonyme.** Kalamu remplace seulement les noms auxquels vous
> avez donné un remplacement, et seulement là où le texte les écrit comme le dictionnaire
> (majuscules, accents, apostrophes et retours à la ligne mis à part). Il ne trouve ni un nom écrit
> autrement, ni un nom absent du dictionnaire, ni les détails qui désignent quelqu’un sans le
> nommer : un métier, un village, un parent, une date. Relisez la copie en entier avant de la
> partager. Un enregistrement garde les voix : partagé avec sa transcription, il permet de
> reconnaître qui parle.

Les remplacements, et les noms que vous avez laissés tels quels, sont gardés sur cet ordinateur,
dans la base de données de Kalamu. Ils ne figurent ni dans l’export du dictionnaire, ni dans un
projet enregistré dans un fichier ; supprimer le projet ou le document les supprime.
**Enregistrer la table des remplacements…**, affiché avec les pseudonymes, les écrit à la demande
(un classeur Excel, et un CSV à côté) : ce fichier relie chaque pseudonyme au vrai nom, gardez-le donc à
part des copies que vous partagez.

Depuis la **Copie pseudonymisée** d’un document, vous pouvez aussi lancer **Analyser cette
copie pseudonymisée…** ou **Vérifier les identifiants indirects…** (afin de repérer métiers,
fonctions, liens familiaux ou dates qui pourraient encore identifier quelqu’un). Kalamu fige
uniquement le texte pseudonymisé affiché — sans chemin d’origine ni vrais noms — pour le confier
au modèle choisi. Un projet gardé sur cet ordinateur le reste : sa copie et ses analyses sur
copie pseudonymisée ne peuvent alors tourner que sur un modèle hors ligne ou un serveur local de
cet ordinateur.
