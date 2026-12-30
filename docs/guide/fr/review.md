---
title: Vérifier et corriger les résultats
nav: Vérifier et corriger
lede: Chaque résultat est placé à côté de sa source. Vos corrections ne remplacent jamais ce que le modèle a écrit, et deux modèles confrontés vous montrent où regarder.
description: Vérifier une transcription par IA face au scan ou à l’enregistrement, comparer deux modèles ligne à ligne, corriger sur place et mesurer le taux d’erreur.
---

[English](../review.md)

Le texte d’un modèle n’est qu’une proposition tant que personne ne l’a lu face à la page. La relecture est faite pour cela. Ouvrez n’importe quel traitement, ou n’importe quel document d’un projet, et vous y êtes.

## La relecture, côte à côte

La source est à gauche : le scan sur un fond sombre, ou le lecteur pour un enregistrement. Le texte est à droite.

| Pour | Faites ceci |
| --- | --- |
| Tourner les pages | <kbd>Pg suiv</kbd> et <kbd>Pg préc</kbd>, ou la liste des pages |
| Regarder de plus près | Tournez la molette sur le scan en maintenant <kbd>Ctrl</kbd> (<kbd>⌘</kbd> sur un Mac), et faites glisser pour vous déplacer. **Ajuster à la largeur** la montre de nouveau sur toute sa largeur |
| Écouter une ligne | Choisissez-la dans la transcription : le lecteur s’y rend |
| Trouver un mot dans le document | <kbd>Ctrl</kbd> <kbd>F</kbd>, ou <kbd>⌘</kbd> <kbd>F</kbd> sur un Mac |
| Emporter le texte ailleurs | **Copier le texte**. La petite flèche à côté copie tout le document |
| Donner leur nom aux personnes qui parlent | **Locuteurs**, sous une transcription |

Dans une fenêtre étroite, **Source**, **Texte** et **Vue partagée** choisissent ce qui est affiché. Les autres touches sont dans la [liste des raccourcis](https://kalamu.frederickmadore.com/guide/fr/shortcuts.html), et le texte peut être
[agrandi](around.md#la-taille-du-texte).

### Voir d’où viennent les mots

Tesseract, Mistral OCR, LightOnOCR-3 et Soma-1X Lite notent où leur texte se trouve sur la page. Cliquez sur **Afficher les zones de texte**, choisissez un bloc sur le scan, et ses mots sont marqués dans le texte. Zoomez : les blocs deviennent des lignes,
puis des mots. Un contour en pointillés veut dire que Kalamu a déduit la place à partir du bloc qui l’entoure.

![Une page de journal avec les zones de texte du modèle dessinées, et une zone tracée sur un titre](../images/fr/region.png)
*Les blocs trouvés par le modèle, dessinés sur la page, et une zone à vous sur un titre.*

## Corriger le texte

Cliquez sur **Corriger**, changez le texte sur place, puis cliquez sur **Enregistrer la correction** (<kbd>Ctrl</kbd> <kbd>Entrée</kbd>, ou <kbd>⌘</kbd> <kbd>Retour</kbd> sur un Mac). La page est aussi marquée comme relue. Si une page est juste telle quelle, **Marquer
comme relu** le dit. Votre projet compte ces pages, et sa liste de [ce qu’il faut vérifier](projects.md#ce-quil-faut-verifier) s’appuie sur elles.

- **Le texte du modèle est gardé en dessous.** **Revenir au texte du modèle** le montre de nouveau à tout moment.
- **Les exports utilisent votre texte**, et indiquent qu’il a été corrigé.
- **Ce qui a été tiré du texte sait qu’il a changé.** Une analyse ou une traduction signale que vous avez corrigé sa source après coup.
- **Une transcription garde son horodatage.** Chaque ligne garde ses heures et son locuteur sous vos mots. [Corriger une transcription](transcribe.md#corriger-une-transcription) dit comment ajouter une phrase que le modèle a manquée.
- **Un tableau se corrige entre ses balises.** Le texte le montre comme un tableau. Sous **Corriger**, chaque rangée se trouve entre `<tr>` et `</tr>`, et chaque cellule entre `<td>` et `</td>` : changez les mots, et laissez les balises qui les entourent.

Kalamu demande avant d’abandonner une correction que vous n’avez pas enregistrée, que vous changiez de page, quittiez la relecture ou fermiez la fenêtre.

### Faire corriger un passage par un modèle

Parfois, quelques lignes sont mal lues et le reste est bon. Sélectionnez-les, choisissez **Corriger avec un modèle…**, puis un modèle et un prompt. Seuls le passage et un peu du texte qui l’entoure sont envoyés, et vous voyez d’abord le coût. La réponse est
montrée face à votre sélection : acceptez-la, modifiez-la ou écartez-la.

Les mots sélectionnés peuvent aussi être cherchés dans les autres documents du projet, pour voir si un autre journal les a imprimés : cliquez sur **Chercher ailleurs** ([Articles et passages repris](search.md#passages-repris)).

## Comparer des modèles {#comparer-des-modeles}

Le moyen le plus rapide de trouver les erreurs est de faire lire les mêmes pages par deux modèles, et de regarder là où ils divergent. Quand deux lectures indépendantes concordent, elles sont en général justes. Quand elles diffèrent, l’une des deux au moins se trompe.

1. Dans **Nouveau traitement**, choisissez **Comparer avec un autre modèle** et ajoutez-en un second, d’un autre fournisseur si possible : leurs erreurs se ressemblent moins.
2. Dans la relecture, chaque différence est surlignée. Choisissez-en une pour voir ce que chaque modèle a lu, puis cliquez sur **Mettre dans le texte**, ou tapez votre propre lecture.
3. Appuyez sur <kbd>F</kbd> pour aller à la suivante, page après page.

**Comparer** ouvre le texte de l’autre modèle à côté du vôtre, pour les lire ligne à ligne.

> **Une mise en garde.** Deux modèles peuvent faire la même erreur, surtout sur un mot effacé ou un nom peu courant. Leur accord diminue le risque. Il ne remplace pas un échantillon que vous lisez vous-même.

### Quel modèle lit le mieux vos documents

Corrigez quelques pages, ou marquez-les comme relues, et Kalamu compte ce que chaque modèle y a mal lu : son **taux d’erreur**, par caractère et par mot. Il est mesuré sur vos documents, pas sur le banc d’essai de quelqu’un d’autre : c’est une bonne raison de choisir
un modèle pour la suite. Une erreur qui vous a échappé n’est pas comptée. Dans une transcription, seules les paroles comptent, pas les heures ni les noms des locuteurs.

Deux modèles peuvent découper un même enregistrement à des moments différents. Kalamu ne compare jamais des minutes différentes entre elles. La relecture montre alors le texte d’un seul modèle à la fois, et **Afficher son texte**, sous **Modèles**, ouvre celui de l’autre. Les taux
d’erreur portent sur tout l’enregistrement dès que vous avez corrigé ou relu toutes les parties de l’un d’eux.

Chaque traitement donne les taux de ses propres pages. Un projet les rassemble tous : voyez [les modèles d’un projet](#modeles-d-un-projet).

Pour une analyse, la page du traitement donne plutôt un **Accord entre les modèles**. Pour chaque champ, il dit combien de fois les deux ont donné la même réponse, avec le kappa de Cohen quand il s’agit d’un choix : l’accord qui reste une fois le hasard mis de côté. Un champ où ils
divergent souvent est un champ à mieux décrire, ou à coder à la main.

### Comparer un traitement terminé avec un autre modèle {#comparer-un-traitement-termine}

Quelques mois plus tard, un modèle plus récent lira peut-être mieux vos documents. Vérifiez-le sur les pages que vous avez déjà corrigées, sans les corriger de nouveau.

1. Sur la page d’un traitement terminé, cliquez sur **Comparer avec un autre modèle**. Le menu d’un traitement le propose aussi, et un projet le propose pour les documents que vous sélectionnez.
2. Kalamu propose un modèle que le traitement n’a pas utilisé ; choisissez-en un autre si vous préférez. Pour essayer le même modèle avec un autre prompt ou plus de réflexion, choisissez-le de nouveau et ouvrez **Autres réglages**.
3. S’il y a plusieurs documents, gardez **Seulement les documents corrigés ou relus**, ou prenez **Tous les documents**. Cliquez ensuite sur **Lancer**.

Seul le nouveau modèle reçoit quelque chose, et seul lui est payé. Les lectures précédentes viennent de ce que Kalamu a gardé, même si leur modèle n’est plus proposé. Si certaines ont été effacées du disque, ou s’il leur manque [ce qu’une version précédente a perdu](help.md#texte-coupe), la fenêtre dit combien de pages seraient lues de nouveau, au prix de ce modèle.

Les scores sont mesurés par rapport à vos corrections telles qu’elles étaient le jour du lancement, et la page le dit. En corriger d’autres ensuite ne les change pas.

Une comparaison peut être comparée à son tour. Les pages que vous y avez corrigées depuis comptent aussi, et la page nomme chaque traitement d’où viennent vos corrections, avec sa date.

Depuis un terminal, `kalamu-cli compare` fait la même chose : voyez [Comparer des modèles](command-line-jobs.md#comparer).

### Les modèles d’un projet {#modeles-d-un-projet}

Au bout de quelques mois, les pages que vous avez corrigées sont réparties entre de nombreux traitements. **Modèles**, dans le panneau latéral du projet, réunit dans un seul tableau tous les modèles qui les ont lues : combien de pages vous avez vérifiées, ce que chacun y a mal lu, et ce que
lui a coûté une page. Il y a un tableau par tâche, et une ligne par prompt et par jeu d’options, car un même modèle à qui l’on demande autre chose lit autrement. Rien n’est envoyé, et cela ne coûte rien.

![Les modèles qui ont lu un projet, chacun avec les pages vérifiées, ses erreurs, le coût d’une page et sa comparaison sur les mêmes pages](../images/fr/models.png)
*Un modèle peut faire moins d’erreurs sur les pages communes, et coûter plus cher par page.*

- La phrase du haut répond à la question : lequel de deux modèles a fait le moins d’erreurs **sur les pages que les deux ont lues**. Des taux relevés sur des pages différentes ne se comparent pas : l’un a pu avoir les textes dactylographiés bien nets, et l’autre les lettres tachées.
  **Comparer avec** place les autres à côté du modèle de votre choix, sur les pages qu’ils ont en commun.
- **En tête** signale un modèle qu’aucun autre n’a dépassé, sur dix pages ou plus que les deux ont lues. **Peu de pages** en signale un dont moins de dix ont été vérifiées : une seule page difficile à lire y pèse lourd.
- **Documents** et **Étiquette** limitent le tableau à une écriture, à une langue ou à un journal. Le modèle qui lit le mieux vos textes dactylographiés n’est peut-être pas celui qu’il faut pour vos lettres.
- Si les modèles ont lu des pages différentes, le tableau le dit. **Comparer avec un autre modèle**, sur un traitement terminé, en fait lire un second sur les pages que vous avez déjà corrigées.
- **Exporter le tableau…** l’écrit dans un classeur Excel accompagné d’un CSV.

> **Une mise en garde.** Le texte que vous corrigez a été écrit par l’un des modèles. Si l’une de ses erreurs vous échappe, les autres passent pour s’être trompés alors qu’ils avaient bien lu ce mot. Corrigez avec soin les pages qui servent à comparer.

Les traductions n’y figurent pas : un texte a plus d’une bonne traduction. Depuis un terminal, `kalamu-cli projects models` donne le même tableau : voyez [Quel modèle a le mieux lu](command-line-projects.md#models).

## Vérifier une analyse {#verifier-une-analyse}

Les réponses sont affichées champ par champ à côté du document. Chacune s’accompagne de la justification du modèle. Elle vous aide à juger, mais ce n’est pas une preuve : revenez au texte.

- **Corrigez une réponse** sur place. Dans une liste de noms, ouvrez le menu d’un nom pour le renommer ou le retirer, et utilisez **Ajouter** pour celui que le modèle a oublié. Ce que vous ajoutez ou renommez est souligné comme venant de vous, dans les exports aussi.
- **Les citations sont les mots mêmes du document.** Kalamu cherche chacune dans le texte et laisse de côté celles qu’il ne trouve pas. **Voir dans le texte** y mène, **Ouvrir la page** montre le scan dont elle est tirée, et **Écouter** la fait entendre dans un enregistrement. Pour en ajouter une, sélectionnez le passage, faites un clic droit (Contrôle-clic sur un Mac) et choisissez **Ajouter comme citation**, ou
  **Nouvelle entrée avec ce passage…**. **Ajouter une entrée** en crée une vide.
- **Dites qui parle.** Sous **Locuteurs**, un rôle (**Enquêteur / Enquêtrice**, **Interlocuteur / Interlocutrice**, **Interprète**, **Autre participant**) indique à l’analyse suivante de qui viennent les mots.
- **Un texte très long est lu en plusieurs morceaux**, dans une analyse qui le cite. Si l’un a échoué, la relecture dit quelles pages ou quelles minutes manquent, et propose **Le relire**.

Les ouvrages lus dans une bibliographie ont leur propre relecture, référence par référence : voyez [Vérifier les références](references.md#verifier-les-references).

### Les passages appuient-ils la réponse ? {#passages-et-reponse}

Une analyse avec des [passages à l’appui](analyse.md#reponses-avec-passages) place chaque réponse au-dessus des mots sur lesquels elle repose. Kalamu a vérifié que ces mots sont dans le texte. Le reste est affaire de lecture, et vous revient.

1. Lisez les passages, puis la réponse. Si elle en dit plus qu’eux, ou autre chose, cliquez sur **Modifier** et corrigez-la : une source que les auteurs ne font que discuter, un résultat qui est celui d’un autre. Ce que le modèle avait écrit reste dessous, pour mémoire.
2. Cliquez sur **Confirmer** quand les passages appuient ce que dit la réponse. Elle est donnée comme confirmée dans les exports aussi.
3. Regardez sous **2 réponses sans passage**, à la fin d’une question. Le modèle a donné ces réponses, mais aucun mot du texte ne les appuie ; les mots qu’il donnait comme ceux du texte sont là pour en juger. **Remettre** en garde une, à laquelle vous ajoutez son passage.

Deux notes demandent d’y regarder de plus près :

- *Ces mots figurent à plusieurs endroits, et le modèle n’a pas dit lequel.* Une phrase du résumé revient souvent dans la conclusion. Vérifiez que la page est la bonne.
- *Le texte a été corrigé à cet endroit depuis que l’analyse l’a lu.* La réponse et son passage restent tels quels ; relancez l’analyse si la correction change ce qu’ils disent.

Un projet range ces analyses sous **À vérifier**, comme [**Passages à vérifier**](projects.md#ce-quil-faut-verifier).

## Vos propres zones sur un scan

Vous pouvez aussi marquer vous-même une partie de la page, pour noter ce qui s’y trouve ou la faire relire.

![Une zone tracée sur un titre, son panneau en dessous avec Ce qui est écrit ici (facultatif) et Relire cette zone](../images/fr/region-panel.png)
*Une zone à vous, avec son panneau.*

1. Cliquez sur **Afficher les zones de texte** (**Afficher les zones** sur une page où le modèle n’en a placé aucune), puis sur **Tracer une zone**.
2. Faites glisser sur la page pour tracer le cadre. Faites glisser ses côtés ou ses coins pour le changer.
3. Saisissez **Ce qui est écrit ici (facultatif)**, ou cliquez sur **Relire cette zone…**.

La relire découpe cette partie dans l’original et l’envoie, seule, au modèle que vous choisissez. Vous voyez d’abord le coût. La réponse est une proposition : **En faire le texte de cette zone**, **Remplacer ces mots dans le texte de la page**, **Modifier d’abord** ou **Écarter**.

Les cadres du modèle peuvent eux aussi être déplacés et redimensionnés, et **Remettre le cadre du modèle** l’annule. Les fichiers ALTO, PAGE XML et PDF interrogeable suivent vos zones : là où l’une des vôtres contient du texte, elle prend la place de ce que le modèle a lu en dessous.

Au clavier, appuyez deux fois sur **Tracer une zone** pour placer un cadre au milieu de la page. Les flèches le déplacent et, avec <kbd>Maj</kbd>, elles changent sa taille.

## Ce qui peut mal tourner, et comment Kalamu vous le dit

- **Une page a échoué.** Le fournisseur l’a refusée, ou la connexion a été coupée. La page est signalée, avec la raison, et **Relancer les pages en échec** ne renvoie que celles-là. Les fichiers des documents auxquels elles appartiennent sont alors écrits à nouveau ; ceux des autres documents restent tels quels.
- **Une réponse a été tronquée** à la longueur maximale que le modèle peut écrire. La page le dit. Envoyez moins de pages à la fois, ou prenez un modèle qui écrit des réponses plus longues.
- **Une transcription n’a aucun mot pendant une minute ou plus.** Au-dessus d’elle, la relecture dit de quand à quand. L’enregistrement est peut-être silencieux à cet endroit, ou le modèle a laissé de côté ce qui s’y dit : appuyez sur la ligne d’avant, et écoutez.
- **Un mot contient des lettres d’un autre alphabet**, comme un *а* cyrillique dans un mot yoruba, ou un *ș* roumain à la place du *ṣ*. Il paraît juste, et aucune recherche ne le trouve. La page nomme ces mots, dans un texte lu, une transcription ou une correction, jusqu’à ce que vous les corrigiez ou marquiez la page comme relue. Choisissez la **Langue** dans Nouveau traitement, pour que Kalamu sache quelles lettres attendre : avec **Détecter automatiquement**, il ne nomme que les mots qui mêlent des alphabets qui se ressemblent.
- **Une traduction est revenue telle quelle**, mot pour mot. La page le dit, au-dessus du texte. C’est normal quand la page était déjà dans la langue demandée. Sinon, la page n’est pas traduite : [nommez sa langue](offline.md#les-textes-en-langues-africaines) dans le prompt, ou essayez un autre modèle.
- **Une traduction a oublié un paragraphe, ou changé un nombre.** Les passages à relire sont listés au-dessus des deux textes : voir [Les passages à relire](correct.md#passages-a-relire).
- **Un modèle a écrit quelque chose qui n’est pas sur la page.** Rien ne peut le repérer à votre place, et c’est pour cela que la relecture existe. Les petits modèles hors ligne le font plus souvent que les grands modèles en ligne.
- **Un modèle a écrit quelque chose de choquant ou de dangereux.** **Signaler un problème**, dans la relecture, nous en avertit.
