---
title: Extraire le texte de scans et de photos
nav: Extraire le texte
lede: Imprimés, manuscrits, vieux journaux, tableaux et plus d’un alphabet, lus par un modèle en ligne ou sur votre ordinateur.
description: "OCR et lecture de manuscrits pour la recherche : quel modèle pour l’imprimé net, les vieux journaux, l’écriture manuscrite, l’arabe ou les langues africaines."
---

[English](../extract-text.md)

## Extraire le texte

Pour les documents imprimés et manuscrits, en PDF ou en images. Les lignes peuvent être gardées
comme sur la page ou réunies en un texte continu. Les pages sont lues une par une ou plusieurs à
la fois, et toujours relues page par page.

Avec Mistral, **Mistral OCR 4.1** reste le choix par défaut pour une reconnaissance rapide sans
prompt avec les blocs de mise en page (nécessaires pour les PDF interrogeables, ALTO et PAGE
XML), tandis que **Mistral 5 Nano** et **Mistral 5 Flash** suivent votre prompt et lisent chaque
page en image (les pages d’un PDF sont converties en images avant l’envoi) afin de lire
directement l’écriture manuscrite et les numérisations abîmées.

Hors ligne, **Tesseract** lit gratuitement l’imprimé net et donne à chaque mot sa place sur la
page. Pour l’imprimé abîmé, les vieux journaux en colonnes, les tableaux et les archives en langues
africaines, trois modèles de vision faits pour l’OCR (**LightOnOCR-3** 1B & 4B, **GLM-OCR** et
**Soma-1X Lite**) fonctionnent aussi hors ligne. Les manuscrits allemands, l’arabe imprimé, l’ourdou
imprimé et les imprimés hébreux anciens ont chacun
[leur propre modèle](offline.md#des-modeles-pour-une-seule-ecriture). Voir
[Travailler hors ligne](offline.md).

![Une page manuscrite à côté de sa transcription](../../store/screenshots/windows/fr/03-handwriting.png)
*Une écriture manuscrite, lue par un modèle en ligne et vérifiée face à la page.*
