---
title: Analyser des textes, des entretiens et des registres
nav: Analyser
lede: Les mêmes questions posées à chaque document, avec des réponses dans des champs que vous définissez, à vérifier chacune à côté de sa source.
description: "Résumés, noms, thèmes avec des citations vérifiées mot pour mot, registres mis en tableau : posez les mêmes questions à chaque document avec Kalamu."
---

[English](../analyse.md)

## Analyser des textes

Une analyse pose les mêmes questions à chaque document et range les réponses dans des champs que
vous définissez : un résumé, les personnes, lieux et organisations cités, la tonalité avec sa
justification, des thèmes tirés de votre propre liste. Elle lit les fichiers texte, les fichiers
Word, les PDF et les résultats de traitements précédents.

Des analyses toutes prêtes répondent aux besoins courants, par exemple :

- un résumé avec des mots-clés ;
- les personnes, les lieux et les organisations ;
- la question, l’argument, les méthodes et les résultats d’une publication scientifique, pour un
  état de l’art ;
- **Description d’image et mots-clés**, pour les photographies, affiches, cartes et autres images
  avec peu ou pas de texte : ce qu’on y voit, le type d’image, et des mots-clés.

Dans Nouveau traitement, l’étape *Quelle analyse le modèle doit-il faire ?* montre chacune
avec une phrase qui dit ce qu’elle fait et, sous celle qui est choisie, ce qu’elle remplit.

Dans **Prompts**, l’éditeur de champs vous permet d’écrire les vôtres : nommez chaque champ,
indiquez le type de réponse attendu (un texte, une liste, un choix dans votre propre liste) et
décrivez ce que vous voulez.

Chaque texte est envoyé en entier : il doit tenir dans ce que le modèle lit d’un coup, environ
11 000 mots pour les modèles hors ligne Gemma 4, bien davantage pour les modèles en ligne. Si un
texte est trop long, son nom s’affiche au-dessus de **Lancer** dans Nouveau traitement, et Lancer reste
désactivé tant que vous n’avez pas choisi un autre modèle ou découpé le texte, par exemple :
*long-text.txt est trop long pour Gemma 4 E2B : environ 48 000 mots, alors qu’il en lit environ
11 000 à la fois. Choisissez un autre modèle, ou découpez le texte en documents plus courts.*
Rien n’est envoyé et aucun traitement n’est créé. Un entretien, lui, est lu en plusieurs parties
(ci-dessous).

![Une analyse : les champs avec leurs réponses, à côté du document](../images/fr/analysis.png)
*Une analyse, champ par champ, avec le document dont elle est tirée.*

### Un entretien

Un entretien s’analyse à partir de sa transcription. Dans la relecture de la transcription,
choisissez **Utiliser ce texte dans un nouveau traitement**, puis **Analyser cet entretien**.
Une seule case demande **Sur quoi porte votre recherche ?** : une phrase ou deux aident le
modèle à retenir ce qui compte pour votre travail, et vous pouvez la laisser vide. Cochez
**Garder ce texte pour mes prochains entretiens** pour le retrouver la fois suivante. Le modèle
et le coût estimé tiennent sur une ligne ; cliquez sur **Analyser**. Fermée sans lancer
l’analyse (avec **Annuler** ou <kbd>Échap</kbd>), la fenêtre garde ce que vous avez écrit
jusqu’à sa prochaine ouverture, tant que Kalamu reste ouvert.

![Analyser cet entretien : la question de recherche, le modèle, le coût estimé et vos propres thèmes](../images/fr/interview-dialog.png)
*Analyser cet entretien, avec Plus de choix ouvert : le modèle et vos propres thèmes.*

Sous **Plus de choix**, vous pouvez choisir **Approche d’analyse** (**Thèmes et citations** par
défaut, **Termes locaux et alternance de codes**, **Notes interactionnelles et réflexives**,
**Récit de vie et liens sociaux**, **Discussion de groupe et consensus**, ou **Vérifier les
identifiants indirects**), changer de modèle et saisir **Vos propres thèmes ou votre
guide d’entretien**, un thème par ligne (avec une définition facultative après un tiret ou
deux-points, comme `Foncier — manière dont les parcelles sont transmises`). Vous pouvez aussi
cocher **Inclure une contre-lecture (repère les tensions, contre-exemples et silences pour chaque thème)**. Chaque thème de la réponse dit alors s’il vient de
votre liste ou de l’entretien, et un thème de votre liste que l’entretien n’aborde pas est
signalé comme absent, plutôt qu’appuyé sur des citations faibles. Un entretien trop long pour
être lu d’un coup par le modèle est lu en plusieurs morceaux, puis le tout est rassemblé ;
Kalamu l’indique à côté du coût.

La réponse donne un résumé, des thèmes, des mots-clés, les personnes/lieux/organisations nommés (versés dans le dictionnaire du projet) et les passages à citer, chacun indiquant
qui parle et à quel moment : [Vérifier une analyse](review.md#verifier-une-analyse) explique
comment la vérifier. À côté de la transcription, Kalamu écrit une note en Markdown (chaque
citation indiquant qui parle et à quel moment), un fichier JSON et deux tableaux, chacun en tableur pour Excel
(`.xlsx`) et en CSV : la réponse dans `.analysis.xlsx` et `.analysis.csv`, et
`.analysis.quotations.xlsx` et `.analysis.quotations.csv`, une ligne par citation, avec une
colonne qui dit si vous l’avez ajoutée. Les formats choisis dans les Paramètres sont écrits
aussi.

![L’analyse d’un entretien à côté de sa transcription : les thèmes, leur origine, et les citations avec locuteur et minutage](../images/fr/interview-review.png)
*Chaque thème dit s’il vient de votre guide, et chaque citation s’écoute là où elle est dite.*

Depuis un terminal, `kalamu-cli interview` fait la même chose sur un traitement terminé : voyez
[Analyser un entretien](command-line-jobs.md#entretien).

### Un registre ou un annuaire en tableau

Une analyse réglée sur *Une ligne par entrée* lit chaque page d’un annuaire, d’un registre ou
d’une liste et en fait une ligne par entrée, dans les colonnes que vous définissez (nom, métier,
adresse ; ou date, nom, lieu). Vous vérifiez et corrigez chaque ligne à côté de sa page, et vous
exportez un seul tableau.

#### Entrées sur deux pages {#entrees-sur-deux-pages}

Chaque page est lue seule, sauf si vous demandez autre chose. Quand une entrée commence au bas
d’une page et finit en haut de la suivante, ou qu’un greffier écrit « le 14 dudit mois » parce
que le mois figure sur la page d’avant, cochez **Lire chaque page avec la page précédente**,
sous **Entrées sur deux pages** dans Nouveau traitement. Ce choix n’est proposé que pour une
analyse réglée sur *Une ligne par entrée*.

- **Ce que cela fait.** Chaque page après la première est envoyée avec la dernière entrée lue sur
  la page précédente. Une première ligne qui est la fin de cette entrée est signalée comme sa
  suite. Une valeur que la page laisse incomplète reste dans sa colonne telle qu’elle est écrite ;
  la valeur complète va à côté, marquée *Déduit*, avec les mots d’où elle vient, et seulement si
  ces mots se trouvent dans l’entrée de la page précédente ou dans une autre entrée de la même
  page. Une déduction dont les mots sont introuvables est écartée, et la relecture dit combien
  l’ont été.
- **Ce qui est envoyé.** Chaque page part chez votre modèle comme d’habitude, avec cette seule
  entrée sous forme de texte : la lecture de la page précédente par le modèle, jamais vos
  corrections. Rien d’un autre document n’est envoyé : chaque fichier repart de zéro.
- **Ce que cela coûte.** Environ 360 jetons de plus par page, envoyés et écrits ; Nouveau
  traitement indique ce que cela ajoute au prix avant le lancement. Les pages d’un même document
  sont lues l’une après l’autre : un long registre prend donc plus de temps, mais plusieurs
  documents continuent d’être lus en parallèle. En mode **Moins cher**, ces pages sont envoyées
  tout de suite, une par une, au prix habituel plutôt qu’en lot, car chaque page attend la
  réponse de celle d’avant.
- **Ce qui est relu.** Une page déjà lue avec la même entrée avant elle vient du cache et ne
  coûte rien. Si une page est relue (parce qu’elle avait échoué, par exemple), la page suivante
  n’est relue que si la dernière entrée de cette page se lit maintenant autrement ; au pire,
  toutes les pages qui suivent.
- **Dans la relecture**, une ligne au-dessus du tableau dit avec quoi la page a été lue (la
  première page, la page précédente, ou pourquoi elle a été lue seule). La suite d’une entrée
  indique *Suite de la dernière entrée de la page 3* ; **Pas une suite** retire cette marque,
  **Marquer comme la suite de la page précédente** la remet. Sous une case, *Déduit* montre la
  valeur complète et ses mots ; la croix à côté la retire. Vos changements sont gardés à part de
  la réponse du modèle, comme toute correction.
- **Dans le tableau**, chaque colonne de texte reçoit une colonne `(inferred)` à côté des
  autres, puis `inferred_from` (la colonne, la page et les mots) et `continues` (la page dont la
  ligne continue la dernière entrée). Un registre lu sans ce choix s’exporte comme avant.
- **Une ligne par entrée.** À côté du tableau, un second, terminé par `.joined.xlsx` (ou
  `.joined.csv`), réunit en une seule ligne chaque entrée coupée par un changement de page :
  `pages` et `positions` disent où se trouvent ses morceaux, et chaque case de texte les donne
  dans l’ordre des pages. Rien n’est réparé : un mot coupé par le changement de page
  reste en deux morceaux. Le premier tableau garde chaque ligne telle qu’elle est sur sa page.
  Une entrée ne continue que là où la relecture le dit : une marque que vous y retirez sépare
  les deux lignes ici aussi.
