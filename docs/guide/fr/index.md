---
title: Premiers pas
lede: Kalamu est une application de bureau gratuite pour Windows, macOS et Linux. Elle lit les documents numérisés et manuscrits et transcrit les enregistrements, puis corrige, traduit et analyse leur texte, avec le fournisseur d’IA de votre choix ou hors ligne, et vous permet de vérifier chaque résultat face à sa source.
description: "Le guide de Kalamu, l’application gratuite qui lit les scans et les manuscrits, transcrit les entretiens et analyse les textes : ce qu’il vous faut et par où commencer."
---

[English](../index.md)

Ce guide vous accompagne de l’installation de Kalamu jusqu’à l’export de résultats que vous avez
vérifiés. Chaque chapitre se lit seul. Si vous débutez, lisez celui-ci, puis
[Votre premier traitement](first-job.md).

![Une page de document à côté du texte que deux modèles en ont tiré, avec leurs différences surlignées](../../store/screenshots/windows/fr/01-comparison.png)
*La relecture : la source à gauche, le texte à côté, et en jaune ce que deux modèles ont lu différemment.*

## Ce qu’il vous faut

- **Un ordinateur** : un PC sous Windows 11 (Intel, AMD ou Snapdragon), un Mac avec une puce
  Apple et macOS 14 ou plus récent, ou un PC Linux x86-64 (Ubuntu 24.04 ou plus récent,
  Debian 13 ou une autre distribution récente).
- **De quoi faire la lecture**, au choix :
  - une **clé d’API** de Google (Gemini), OpenAI, Anthropic (Claude) ou Mistral. Vous payez le
    fournisseur pour ce que vous utilisez, en général quelques centimes pour un premier
    traitement. Kalamu lui-même est gratuit et ne prend rien ;
  - ou un **modèle hors ligne**, téléchargé une fois pour toutes dans l’application : Whisper pour
    les enregistrements, Tesseract pour l’imprimé net, de petits modèles pour les pages plus
    difficiles et pour les analyses. Rien n’est envoyé et rien n’est facturé, mais ces modèles
    sont plus lents et moins bons que les modèles en ligne. Voir
    [Travailler hors ligne](offline.md).

Si votre université héberge des modèles pour ses membres, ou si un ordinateur de votre
bureau fait tourner Ollama, Kalamu peut aussi s’en servir : voir
[Ollama et autres serveurs](other-servers.md).

L’application fonctionne sans Python, ligne de commande ni compte Kalamu.

## Trois choses à savoir avant de commencer

- **Une IA peut écrire un texte fluide et faux.** Un modèle peut sauter une ligne, moderniser une
  orthographe ou écrire un nom qui n’est pas sur la page, et il le fera avec la même assurance.
  Kalamu est conçu pour la vérification : comparez toujours quelques pages avec la source avant
  de vous fier à un résultat.
- **Ce que le modèle a écrit n’est jamais effacé.** Vos corrections sont gardées à côté, et chaque
  export indique quel modèle, quel prompt et quels réglages ont produit le texte.
- **Vous ne payez jamais deux fois le même travail.** Les résultats sont enregistrés page par
  page. Un traitement interrompu reprend là où il s’était arrêté, et redemander la même chose
  avec les mêmes réglages ne coûte rien.
