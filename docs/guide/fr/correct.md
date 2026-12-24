---
title: Corriger et traduire des textes
nav: Corriger et traduire
lede: Réparer un texte qu’une machine a mal lu, ou le traduire page par page, en gardant toujours l’original sous les yeux.
description: Corriger l’OCR d’un PDF ou d’un fichier texte en voyant chaque changement, garder les mots à leur place sur la page, et traduire avec votre propre glossaire.
---

[English](../correct.md)

## Corriger un texte existant

Pour un texte qu’une machine a déjà mal lu : la couche texte d’un PDF, un fichier texte venu
d’une bibliothèque numérique ou le texte figé d’une extraction précédente. Avant d’envoyer quoi que
ce soit, Kalamu vérifie localement les premières pages d’un PDF et signale toute couche de texte
illisible (mauvais encodage, OCR défectueux ou lettres tracées comme des formes), en indiquant les
pages concernées et en proposant **Extraire le texte**. Un modèle le corrige
page par page en gardant l’orthographe et la formulation de l’époque, et chaque modification est
montrée face à l’original : vous l’acceptez en connaissance de cause. Choisissez **Document
imprimé ou journal** pour un texte imprimé, **Document manuscrit** pour la transcription d’un
manuscrit, ou **Correction OCR en gardant la mise en page** pour corriger les mots mal lus ligne
par ligne sans déplacer de mots d’une ligne à l’autre afin que les fichiers ALTO XML, PAGE XML
et le PDF interrogeable gardent leurs positions.

Quand la source est un PDF ou une extraction figée et que le modèle choisi lit les images,
**Images des pages** propose **Envoyer l’image de chaque page avec son texte**. En cochant cette
option, Kalamu envoie l’image rendue de chaque page avec son texte OCR afin que le modèle puisse
vérifier les mots douteux sur la numérisation ; le coût est plus élevé que la correction du texte
seul (l’estimation inclut les jetons d’image), et **Nouveau traitement** l’indique au-dessus de
**Lancer**.

**Garder la position des mots (ALTO, PAGE XML, PDF interrogeable).** Si le texte vient d’une
extraction qui place le texte (Tesseract, LightOnOCR-3, Soma-1X Lite ou Mistral OCR), **Résultats** propose
aussi **ALTO XML**, **PAGE XML** et **PDF interrogeable** (pour les PDF) sur le traitement de
correction, en replaçant le texte corrigé dans les boîtes figées (ou dans un bloc estimé sur la
page entière si la page a été profondément réécrite). Dans **Chaînes de traitement**, l’exemple
**Lire et corriger, en gardant les positions** enchaîne Tesseract en local puis une correction
ligne par ligne avec l’image de chaque page ; dans l’éditeur de chaîne, vous pouvez choisir la
langue du document pour Tesseract et activer ou non l’envoi de l’image de chaque page à l’étape 2.
N’utilisez cette chaîne que sur des pages que
Tesseract lit déjà lisiblement : pour des numérisations dégradées, des colonnes complexes, des
tableaux ou des manuscrits que Tesseract lit mal, extrayez plutôt directement avec LightOnOCR-3
(hors ligne) ou Mistral OCR.

## Traduire un texte

Un fichier texte, la couche texte d’un PDF, ou le texte d’un traitement précédent tel que vous
l’avez corrigé, traduit dans la langue de votre choix, page par page, sans rien résumer ni
omettre, et en gardant les noms tels qu’ils sont écrits. Comme pour **Corriger un texte
existant**, Kalamu vérifie localement les premières pages d’un PDF avant l’envoi et signale toute
couche de texte illisible en proposant **Extraire le texte**. La relecture montre la traduction à
côté du texte.

**Un glossaire, pour qu’un terme soit toujours traduit de la même façon.** Sous **Glossaire**,
écrivez les termes et les noms dont vous voulez choisir la traduction, un par ligne, comme
*medersa | médersa = madrasa* : une barre sépare les graphies d’un même terme, et la traduction à
employer vient après le signe égal. Les majuscules, les accents et les retours à la ligne ne
comptent pas. Chaque page n’est envoyée qu’avec les termes qui s’y trouvent : un long glossaire
n’ajoute donc que quelques mots à une page, que l’estimation ne compte pas, et une page qui n’en
contient aucun est envoyée comme avant. Le modèle est invité à suivre le glossaire et peut
accorder un terme selon la phrase ; c’est à la relecture que vous vérifiez qu’il l’a fait. Si vous
modifiez un terme et relancez, seules les pages qui le contiennent sont traduites, et payées, de
nouveau. Les termes envoyés avec chaque page sont gardés dans `provenance.json`, et une
configuration enregistrée garde son glossaire.

Si vous avez lancé le traitement depuis un projet, **Ajouter les traductions de ce projet (…)**
remplit le glossaire à partir du
[dictionnaire du projet](dictionary.md#traductions-pour-un-glossaire).
