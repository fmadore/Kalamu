---
layout: guide
lang: fr
title: La ligne de commande
order: 11
lede: "Pour les utilisateurs avancés qui automatisent leur travail : lancer une configuration enregistrée sur des fichiers depuis un terminal, suivre et exporter ses traitements, sans ouvrir la fenêtre."
description: "kalamu-cli, la ligne de commande de Kalamu, pour lancer des configurations enregistrées, suivre des traitements et exporter des résultats depuis un terminal."
---

[English](../command-line.md)

> **Pas encore dans les installateurs.** `kalamu-cli` est compilé et testé à chaque modification,
> mais le paquet du Microsoft Store, l’installateur Windows, l’image disque macOS et les paquets
> Linux ne le contiennent pas encore. Pour l’instant, on le compile depuis le code source
> ([notes de développement, en anglais](https://github.com/fmadore/Kalamu/blob/main/docs/development.md#the-command-line)).
> Tout ce qui suit s’adresse aux chercheurs à l’aise dans un terminal ; l’application fait tout
> cela aussi.

## À quoi elle sert

Un corpus de numérisations à lire pendant la nuit, un script qui envoie chaque nouveau lot
d’enregistrements avec les mêmes réglages, des résultats exportés sur une machine sans écran.
`kalamu-cli` lance une **configuration** enregistrée dans Nouveau traitement (**Enregistrer comme
configuration**) sur les fichiers que vous nommez, et suit le traitement jusqu’à sa fin. En anglais,
la ligne de commande l’appelle *pipeline*.

Elle travaille sur le même dossier des données que l’application : ses traitements apparaissent dans
**Traitements** quand vous ouvrez Kalamu, et celles de l’application dans ses listes. Elle envoie ce
que l’application enverrait pour le même traitement, au même fournisseur, et rien à personne d’autre.

## Les commandes

```
kalamu-cli pipelines                             les configurations enregistrées
kalamu-cli run --pipeline Lettres scans/*.pdf    en lancer une sur des fichiers, et suivre le traitement
kalamu-cli jobs                                  les traitements, les plus récents d’abord
kalamu-cli status 3f2a91c0                       où en est un traitement
kalamu-cli resume 3f2a91c0                       reprendre un traitement en pause
kalamu-cli export 3f2a91c0 docx --to resultats   écrire ses résultats dans un format
kalamu-cli models --task text_extraction         les modèles que Kalamu propose
```

Un traitement se désigne par les premiers caractères de son identifiant, tels que `jobs` les affiche ;
une configuration par son nom, sans tenir compte des majuscules. `export` écrit à partir de ce qui
est enregistré, vos corrections comprises, et n’envoie rien. Ses formats sont `txt`, `markdown`,
`docx`, `json`, `srt`, `vtt`, `csv`, `xlsx`, `searchable-pdf`, `alto` et `page-xml`.
`kalamu-cli --help`, et `--help` après chaque commande, listent toutes les options. Les messages
de la ligne de commande sont en anglais.

`run` écrit ses fichiers là où la configuration le dit (à côté des sources, ou dans un dossier),
ou dans le dossier que nomme `--out`. Ctrl+C met le traitement en pause : les pages en cours se
terminent d’abord et sont gardées avec celles déjà lues, et `resume` le reprend là où il s’est
arrêté, comme **Reprendre** dans l’application. Un second Ctrl+C arrête tout de suite : une page
interrompue sur cet ordinateur est relue depuis son début à la reprise.

## Envoyer vos fichiers : consentement et clés

L’application demande une fois, pour chaque fournisseur, avant de lui envoyer vos fichiers. Un
fournisseur accepté dans l’application compte ici aussi. Sinon, dans un terminal, `kalamu-cli`
pose la même question ; dans un script, il ne lance rien tant que vous n’ajoutez pas
**`--allow-send`** (ou `--yes`), qui accepte pour cette exécution seulement et n’est jamais
enregistré.

Un projet marqué **Garder sur cet ordinateur** se voit refuser tout travail qui le ferait sortir,
quoi que vous acceptiez, comme dans l’application.

Les clés viennent d’abord d’une variable d’environnement au nom du fournisseur, puis des clés
enregistrées dans les Paramètres de Kalamu (dans le Gestionnaire d’identification sous Windows, le
Trousseau sous macOS, le trousseau du système sous Linux) :

```
KALAMU_GEMINI_API_KEY   KALAMU_OPENAI_API_KEY   KALAMU_ANTHROPIC_API_KEY   KALAMU_MISTRAL_API_KEY
```

`--no-keychain` ne lit que l’environnement. Une clé n’est jamais affichée, écrite dans un journal
ni enregistrée par la ligne de commande.

## Ce qu’elle coûte

Comme dans l’application : le traitement est estimé avant de commencer, et les plafonds de
**Paramètres › Dépenses**, par traitement et par mois, ainsi que la pause d’un traitement qui dépasse
nettement son estimation, s’appliquent. `--ceiling 2.50` fixe le plafond de ce traitement (en
dollars US). Un traitement en pause reprend avec `resume`, avec `--ceiling` pour le relever.

## Un seul Kalamu à la fois

L’application et la ligne de commande ne travaillent jamais en même temps sur le même dossier des
données. Tant que Kalamu est ouvert, `kalamu-cli` le dit et s’arrête ; tant que `kalamu-cli`
tourne, l’application le dit quand vous l’ouvrez. Laissez l’un finir, puis lancez l’autre.
`--data-dir` dirige la ligne de commande vers un autre dossier, pour un ensemble de traitements à part.

Les fichiers qu’elle écrit disent qu’ils viennent de la ligne de commande : leur trace de
fabrication (`provenance.json`, et l’export JSON) contient `"interface": "command line"`.

## Pour les scripts

`--json` affiche un objet JSON par ligne au lieu de phrases : le traitement créé, son avancement, sa
fin, ou une erreur. Le code de sortie dit comment elle s’est terminée :

| Code | Sens |
| --- | --- |
| 0 | Terminé. |
| 1 | Une erreur : la base de données, un fichier, un export impossible à écrire. |
| 2 | La commande n’a pas été comprise. |
| 3 | Le dossier des données est utilisé (Kalamu ou un autre `kalamu-cli`), ou introuvable. |
| 4 | L’envoi demande votre consentement : ajoutez `--allow-send`. |
| 5 | Refusé : un projet gardé sur cet ordinateur. |
| 6 | Le traitement s’est terminé inachevé : des morceaux ont échoué, ou il a été annulé. |
| 7 | Le traitement est en pause : un plafond, son estimation, ou Kalamu l’a mis en pause. |
| 8 | Introuvable : la configuration, le traitement ou le format. |
| 130 | Arrêté avec Ctrl+C : le traitement est en pause. |

Pas dans cette version : les projets, les chaînes de traitement, les comparaisons et la vérification, qui
restent dans l’application.
