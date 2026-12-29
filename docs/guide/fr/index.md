---
title: Premiers pas
lede: Ce guide vous accompagne de l’installation de Kalamu jusqu’à l’export d’un texte que vous avez vérifié.
description: "Le guide de Kalamu, l’application gratuite qui lit scans et manuscrits, transcrit des entretiens et analyse des textes : ce qu’il faut et par où commencer."
---

[English](../index.md)

Kalamu est une application gratuite pour Windows, macOS et Linux. Elle lit les scans et l’écriture manuscrite et transcrit les enregistrements, puis corrige, traduit et analyse le texte. Le travail est fait par un
fournisseur en ligne que vous choisissez, ou par un modèle sur votre propre ordinateur. Vous vérifiez chaque résultat à côté de sa source.

![Une page de document à côté du texte que deux modèles en ont tiré, avec leurs différences surlignées](../../store/screenshots/windows/fr/01-comparison.png)
*La relecture : la source à gauche, le texte à côté, et en jaune ce que deux modèles ont lu différemment.*

## Par où commencer

[Installez Kalamu](install.md), puis lancez [votre premier traitement](first-job.md) sur deux ou trois pages. Ensuite, allez à ce que vous avez :

| Vous avez | Lisez |
| --- | --- |
| Des photographies d’archives | [Préparer vos fichiers](prepare-files.md), puis [Extraire le texte](extract-text.md) |
| Des entretiens | [Transcrire un enregistrement](transcribe.md), puis [Un entretien](analyse.md#un-entretien) |
| Des journaux, un registre, un dossier de nombreuses pièces | [Table des matières détaillée](contents.md), ou [une ligne par entrée](analyse.md#un-registre-ou-un-annuaire-en-tableau) |
| Des articles et des livres à trier | [Lesquels parlent de ma question ?](projects.md#lesquels-parlent-de-ma-question) |
| Une bibliographie à emporter dans Zotero | [Extraire les références bibliographiques](references.md) |
| Des textes prêts à l’emploi | [Analyser des textes](analyse.md), ou [les traduire](correct.md#traduire-un-texte) |

## Ce qu’il vous faut

- **Un ordinateur.** Un PC sous Windows 11 (Intel, AMD ou Snapdragon), un Mac avec une puce Apple et macOS 14 ou plus récent, ou un PC Linux x86-64 avec une distribution récente, comme Ubuntu 24.04 ou Debian 13.
- **De quoi faire la lecture**, c’est-à-dire l’un des trois :
  - une **clé d’API** de Google (Gemini), OpenAI, Anthropic (Claude) ou Mistral. C’est un mot de passe que le fournisseur vous donne, pour que Kalamu utilise ses modèles sur votre compte. Vous payez le fournisseur pour
    ce que vous utilisez, en général quelques centimes pour un premier traitement. Kalamu lui-même est gratuit, et ne prend rien ;
  - un **modèle hors ligne**, téléchargé une fois depuis l’application. Rien n’est envoyé et rien n’est payé, mais il est plus lent et se trompe plus que les meilleurs modèles en ligne. Voir
    [Travailler hors ligne](offline.md) ;
  - un **serveur auquel vous avez accès**, si votre université héberge des modèles pour ses membres ou si un ordinateur de votre bureau fait tourner Ollama. Voir [Ollama et autres serveurs](other-servers.md).

Vous n’avez besoin ni de Python, ni de ligne de commande, ni d’un compte Kalamu.

## Trois choses à savoir avant de commencer

- **Un modèle peut écrire bien et se tromper.** Il peut sauter une ligne, moderniser une orthographe ou écrire un nom qui n’est pas sur la page, avec la même assurance. Comparez toujours un échantillon avec la source avant de
  vous fier à un résultat.
- **Ce que le modèle a écrit n’est jamais effacé.** Vos corrections sont gardées à côté, et chaque export dit quel modèle, quel prompt et quels réglages ont produit le texte.
- **Vous ne payez jamais deux fois le même travail.** Les résultats sont enregistrés page par page. Un traitement interrompu reprend où il en était, et redemander la même chose avec les mêmes réglages ne coûte rien.
