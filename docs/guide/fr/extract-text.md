---
title: Extraire le texte de scans et de photos
nav: Extraire le texte
lede: Imprimés, manuscrits, vieux journaux, tableaux et plus d’un alphabet, lus par un modèle en ligne ou sur votre ordinateur.
description: "OCR et lecture de manuscrits pour la recherche : quel modèle pour l’imprimé net, les vieux journaux, l’écriture manuscrite, l’arabe ou les langues africaines."
---

[English](../extract-text.md)

**Extraire le texte** transforme des pages en texte, imprimées ou manuscrites, à partir d’un PDF ou
d’images (JPEG, PNG, TIFF). Chaque page est ensuite vérifiée à côté de son image.

![Une page manuscrite à côté de sa transcription](../../store/screenshots/windows/fr/03-handwriting.png)
*Une écriture manuscrite, lue par un modèle en ligne et vérifiée face à la page.*

## Choisir un modèle pour vos pages

| Vos pages | En ligne | Sur votre ordinateur |
| --- | --- | --- |
| Imprimé net, dactylographie | Un petit modèle bon marché, ou **Mistral OCR 4.1** | **Tesseract** |
| Vieux journaux en colonnes, impression pâlie ou abîmée | Un modèle moyen | **LightOnOCR-3** |
| Tableaux et formulaires | Un modèle moyen, ou **Mistral OCR 4.1** | **GLM-OCR**, **LightOnOCR-3** |
| Écriture manuscrite | L’un des modèles les plus puissants, comparé à un second | **LightOnOCR-3 4B** ; pour l’allemand, **Historic German Handwriting 1B** |
| Langues d’Afrique | Un modèle moyen ou puissant | **Soma-1X Lite**, entraîné pour dix d’entre elles |
| Arabe imprimé, ourdou imprimé, imprimés hébreux anciens | Un modèle moyen | [Un modèle à part](offline.md#des-modeles-pour-une-seule-ecriture) pour chacun |

Dans Nouveau traitement, la liste dit à quoi convient chaque modèle et ce qu’il coûte.
[Modèles et tarifs](https://kalamu.frederickmadore.com/guide/fr/models.html) les met côte à côte, et
[Travailler hors ligne](offline.md) dit ce que demandent les modèles gratuits. Quel que soit votre
choix, essayez-le sur trois ou quatre pages typiques avant de lui confier toute la boîte.

## Avec un prompt, ou sans

La plupart des modèles en ligne suivent un [prompt](prompts.md), et *Quel prompt le modèle doit-il
suivre ?* en propose un pour chaque sorte de page : **Document imprimé ou dactylographié**,
**Journal ou magazine**, **Document manuscrit**, et d’autres. Vous pouvez le lire et le modifier,
par exemple pour que les abréviations soient gardées ou développées.

Les modèles faits seulement pour lire des pages n’en prennent pas. Plusieurs disent aussi où se
trouve le texte sur la page, ce dont ont besoin un PDF interrogeable et les
[fichiers ALTO et PAGE XML](export.md#formats) : Tesseract donne la place de chaque mot ;
Mistral OCR 4.1, LightOnOCR-3 et Soma-1X Lite celle de chaque bloc.
[Soma sur un serveur à vous](other-servers.md#soma-sur-un-serveur-a-vous) la donne aussi.
Tous, sauf Tesseract, marquent aussi les tableaux d’une page : la relecture et votre [fichier
Word](export.md#un-tableau-sur-une-page) les montrent alors comme des tableaux.

Mistral propose les deux. **Mistral OCR 4.1**, choisi par défaut, est rapide et donne les places.
**Mistral 5 Nano** et **Mistral 5 Flash** suivent votre prompt et reçoivent chaque page en image
(les pages d’un PDF sont d’abord converties), ce qui convient aux manuscrits et aux scans abîmés.

## Comment sont gardées les lignes

**Retours à la ligne** offre deux choix :

- **Texte continu** réunit les lignes en paragraphes et recolle les mots coupés en fin de ligne.
  C’est celui qu’il faut pour lire, chercher et analyser.
- **Comme sur la page** garde chaque ligne là où elle finit, traits d’union compris. C’est le plus
  facile à vérifier face au scan, et ce que demande une transcription diplomatique.

Un modèle qui ne prend pas de prompt dispose les lignes à sa façon : ce choix ne s’applique pas à
lui.

## Une page à la fois, ou plusieurs

**Pages par appel** peut rester sur **Une page à la fois**. Avec **Plusieurs pages ensemble**, le
modèle voit un article en entier quand il se poursuit à la page suivante, et **Le document entier**
envoie autant de pages qu’il peut en écrire en une réponse. Kalamu redécoupe ensuite la réponse en
pages pour la relecture, et relit seule toute page que le modèle aurait omise. Les images sont
toujours lues une par une, comme les PDF dont les doubles pages sont scindées.

La photo d’un livre ouvert contient deux pages. Cochez **Scinder les doubles pages** à côté du
fichier, ou [indiquez où elles se rejoignent](prepare-files.md#tourner-ou-recadrer-une-photo) quand
le pli n’est pas au milieu.

## Importer un PAGE XML ou un ALTO XML déjà fait {#importer-page-alto-xml}

Un fichier PAGE XML (issu d’eScriptorium, Kraken ou Transkribus) ou un fichier ALTO XML (issu de
Gallica, e-rara, Chronicling America ou d’une autre bibliothèque numérique) contient déjà du texte
extrait avec la position de ses zones et de ses lignes. Kalamu le reprend tel quel : vérifiez-le,
corrigez-le, traduisez-le, analysez-le et exportez-le (en ALTO XML, PAGE XML ou PDF recherchable)
sans relire les scans. Aucun modèle ne lit le fichier, rien n’est envoyé et cela ne coûte rien.

1. Choisissez **Importer PAGE / ALTO XML…**, dans **Nouveau traitement** sous **Extraire le
   texte**, ou dans un projet sous **Ajouter**. Vous pouvez aussi déposer les fichiers `.xml` sur
   la fenêtre.
2. Vérifiez ce que Kalamu a lu : le format et le schéma, le nombre de pages, de zones et de lignes,
   l’ordre de lecture, le sens d’écriture, le logiciel qui a produit le fichier, la première et la
   dernière ligne, ainsi que les notes sur ce qui ne se garde pas à l’identique (lignes de base
   courbes omises ou polygones simplifiés en cadres rectangulaires).
3. Quand vous ajoutez plusieurs fichiers XML d’une page, **Réunir les fichiers XML d’une page en un
   seul document ordonné** est coché par défaut ; changez l’ordre si besoin, ou décochez l’option
   pour importer chaque fichier comme un document séparé. Les fichiers ALTO multipages s’importent
   avec toutes leurs pages dans l’ordre.
4. Si vous avez le PDF ou les images de pages, choisissez **Associer une numérisation ou un
   PDF…** (un fichier correspondant à côté du XML est repéré automatiquement). Les numérisations
   restent où elles sont et ne sont pas envoyées lors de l’importation.
5. Choisissez **Importer l’extraction** (ou **Importer N documents**).

L’extraction devient un traitement terminé. Sur sa page, **Utiliser ce texte dans un nouveau
traitement** permet de lancer une correction en gardant la mise en page, une traduction ou une
analyse — seul ce que vous lancez ensuite est envoyé, et vous voyez le coût d’abord.

- **Vous pouvez associer une numérisation ou un PDF plus tard**, sur la page du traitement ou dans
  la relecture. D’ici là, la relecture affiche les zones importées de chaque page à côté du texte ;
  une fois la numérisation associée, les zones s’affichent sur le scan avec des cadres modifiables
  et l’export en PDF recherchable (pour un PDF associé). Kalamu avertit si le nombre de pages ou
  leurs proportions diffèrent, sans jamais déformer les cadres.
- **Un fichier XML mal formé est laissé de côté.** La fenêtre indique le fichier, l’élément et le
  numéro de ligne pour le corriger avant de l’ajouter de nouveau. Vos fichiers XML ne sont jamais
  modifiés.
