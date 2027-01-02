---
title: Extraire les références d’une bibliographie
nav: Références
lede: La bibliographie d’un article, d’un livre ou d’une thèse devient une liste que vous vérifiez à côté de ses pages, puis que vous ouvrez dans Zotero.
description: Transformer la bibliographie imprimée d’un article, d’un livre ou d’une thèse en références pour Zotero, EndNote ou LaTeX, vérifiées à côté de leur page.
---

[English](../references.md)

**Extraire les références bibliographiques** relève les travaux qu’une publication cite, tels qu’elle les
imprime : qui a écrit chacun d’eux, quand, son titre, où il a paru, ses pages, son DOI s’il y en a un. Vous
les vérifiez à côté de la page, puis vous les écrivez tous dans un fichier BibTeX, RIS ou CSL JSON.

Rien n’est cherché ailleurs. Un DOI qui n’est pas imprimé reste vide, et une erreur de la bibliographie
reste une erreur tant que vous ne la corrigez pas.

![Une référence à côté de la page où elle a été lue, avec la raison de la vérifier sur fond ambré](../images/fr/references.png)
*Une page de bibliographie et les références qui y ont été lues. Sur fond ambré, pourquoi l’une d’elles mérite un coup d’œil.*

## Lancer le traitement

1. Dans **Nouveau traitement**, ajoutez vos publications, un fichier pour chacune, et choisissez **Extraire
   les références bibliographiques**.
2. Sous **Ne lire que les bibliographies**, cliquez sur **Trouver leurs pages**.
3. Regardez les pages indiquées à côté du nom de chaque fichier. Là où elles sont fausses, cliquez sur
   **Choisir les pages…** et saisissez-les, sous la forme `24-31, 60`.
4. Choisissez le modèle, regardez l’estimation, et cliquez sur **Lancer**.

![Nouveau traitement avec trois publications : les pages de deux bibliographies sont trouvées, le troisième fichier n’a pas de texte](../images/fr/references-pages.png)
*Deux bibliographies trouvées. Le troisième fichier est un scan sans texte : c’est à vous de saisir ses pages.*

- **Chercher les pages n’envoie rien.** Kalamu cherche dans le texte de chaque fichier un titre comme
  *Bibliographie*, *Références* ou *Works cited*, puis les pages qui le suivent. Il peut prendre une page de
  trop, ou manquer une bibliographie imprimée sans titre.
- **Les pages se comptent depuis le début du fichier.** Le numéro imprimé sur une page peut être différent.
- **Si vous n’en choisissez aucune, toutes les pages sont lues.** Le traitement coûte plus cher, et un
  ouvrage nommé dans une note peut être pris pour une entrée de la liste.
- **Chaque page part avec la dernière référence de la page précédente**, pour que celle que le saut de page
  a coupée soit recollée. C’est pourquoi les pages d’un fichier sont lues l’une après l’autre.
- **Un fichier Word, LibreOffice, RTF ou HTML ne marque pas ses pages.** Il est lu par passages, et chaque référence dit
  dans lequel elle se trouve. Un EPUB est lu chapitre par chapitre, et chaque référence dit dans lequel elle se trouve.
- **Si l’impression est pâlie, extrayez d’abord le texte.** Corrigez-le, puis choisissez **Utiliser ce texte
  dans un nouveau traitement** et **En extraire les références**.

## Vérifier les références {#verifier-les-references}

Dans la relecture, chaque référence est à côté de sa page : les mots tels qu’imprimés, et les parties qui en
ont été tirées. Cliquez sur une partie et saisissez pour la corriger, avec un point-virgule entre deux noms.
Chaque modification est enregistrée aussitôt, et le message qui l’annonce permet de l’annuler.

Commencez par celles qui sont à vérifier. <kbd>F</kbd> mène à la suivante, quelle que soit sa page, et
<kbd>Maj</kbd> <kbd>F</kbd> à la précédente. Chacune dit pourquoi :

| Ce qui est dit | Ce qu’il faut regarder |
| --- | --- |
| *Manque : Titre*, ou une autre partie | Un ouvrage de cette nature en a un. Le modèle l’a peut-être sauté |
| *Auteurs : un tiret, lu comme ceux de la référence précédente* | Le tiret remplace les auteurs du dessus. Les noms que Kalamu lui donne sont indiqués dessous |
| *Date : pas parmi les mots imprimés* | Le modèle a écrit ce que la page ne dit pas |
| *DOI : pas sous la forme attendue* | Un chiffre ou une lettre a pu être mal lu |
| *Peut-être plusieurs références lues comme une seule* | Où commence la seconde, pour la séparer à cet endroit |
| *Le numéro 14 de la liste manque avant elle* | La page : une référence a été sautée |
| *Sa fin manque peut-être* | La page suivante, qui n’a pas été lue |
| *Le modèle dit : …* | Ce dont le modèle lui-même n’était pas sûr |

Quand elle est juste, cliquez sur **Marquer comme vérifiée**. **Marquer comme relu**, en haut, le dit de toute
la page.

Ce qui a été mal lu se répare :

- **Une note ou un titre courant pris pour une référence** : **Écarter**. Il reste dans la liste, mais pas
  dans vos fichiers.
- **Deux références lues comme une seule** : dans le menu **…**, **Séparer en deux…**, puis cliquez sur le
  premier mot de la seconde.
- **Une référence lue comme deux** : **Joindre à la référence précédente**, dans le même menu. Si Kalamu en a
  joint deux par erreur à un saut de page, cliquez sur **Pas la même référence**.
- **Une référence que le modèle a manquée** : **Ajouter une référence**, saisie telle qu’elle est imprimée.
  Vous remplissez ensuite ses parties.

Ce que le modèle a lu est gardé en dessous. La flèche à côté d’une partie remet ce qu’il avait lu, et
**Revenir au texte du modèle** montre toute la page comme elle était.

Dans un projet, les pages où se trouvent de telles références sont listées sous **À vérifier**, comme
[**Références à vérifier**](projects.md#ce-quil-faut-verifier).

## Les ouvrir dans Zotero {#ouvrir-dans-zotero}

Sur la page du traitement, **Références** dit combien ont été relevées, dans combien de documents, et combien
restent à vérifier. **Les vérifier** ouvre la première.

Choisissez un format sous **Les écrire au format**, puis cliquez sur **Exporter…**.

| Format | S’ouvre dans |
| --- | --- |
| **BibTeX** (`.bib`) | Zotero, JabRef, LaTeX |
| **RIS** (`.ris`) | Zotero, EndNote, Mendeley, la plupart des catalogues de bibliothèques |
| **CSL JSON** (`.json`) | Zotero, Pandoc. Des trois, c’est celui qui en garde le plus |
| **Tableau** (`.xlsx` et `.csv`) | Excel, LibreOffice, Numbers |

Un seul fichier contient les références de tout le traitement, telles que vous les avez corrigées, sans celles
que vous avez écartées. Dans Zotero, **Fichier › Importer…** l’ouvre.

- **Un tableau est écrit à côté.** Il a une ligne par référence : la publication qui la cite, la page, les mots
  tels qu’imprimés, et pourquoi elle était à vérifier. Celles que vous avez écartées y sont aussi. Sa colonne
  `key` est la clé de citation de l’autre fichier : vous pouvez donc revenir de n’importe quelle entrée à sa
  page.
- **Les références encore à vérifier sont écrites aussi.** Kalamu dit combien il y en a.
- **Ce qu’un format ne peut pas contenir**, comme la lettre de *2019a* en BibTeX, est nommé après l’export, et
  reste dans le tableau.
- **Exporter de nouveau n’interroge aucun modèle.** Vous obtenez le même fichier, avec vos dernières
  corrections.

Chaque publication a aussi ses propres fichiers, écrits à la fin du traitement puis après vos corrections, dans
les formats cochés sous **Résultats** : BibTeX et un tableau, sauf si vous en choisissez d’autres. [Formats de
sortie](../../formats.md#references) (en anglais) dit ce que chacun contient.

## Ce qui reste à votre charge

- **Un ouvrage cité par deux de vos publications y est deux fois**, une pour chacune, avec sa page. Zotero
  trouve ces doublons et les fusionne.
- **Les ouvrages cités seulement en note de bas de page ne sont pas lus.** Cette tâche lit une liste
  d’ouvrages. Pour un article dont les références sont dans les notes, écrivez [une analyse à
  vous](prompts.md#une-ligne-par-entrée).
- **Ce que la page tait reste tu.** Kalamu ne complète aucune référence à partir d’un catalogue.

Depuis un terminal, `kalamu-cli references` les liste, les corrige et les exporte : voyez [Les références d’une
publication](command-line-jobs.md#references-publication).
