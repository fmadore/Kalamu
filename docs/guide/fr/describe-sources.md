---
title: Décrire vos sources
lede: "Une date, un fonds et sa cote, ou qui a été interrogé et où : écrits une fois, et repris dans la recherche, la chronologie et chaque export."
description: Donner à chaque document son titre, sa date, sa cote ou ses données de terrain, à la main ou depuis Zotero, et les exporter dans vos propres colonnes.
---

[English](../describe-sources.md)

Une description est à vous. Aucun modèle ne l’écrit, et aucun ne la modifie. Elle suit le document partout : une
date le place sur la [chronologie](projects.md#la-chronologie), une description resserre une
[recherche](search.md), et `provenance.json` nomme la source de chaque résultat.

## Ce que contient une description

Sur la page d’un document, deux groupes de champs vous attendent. Remplissez ce dont vous avez besoin, et laissez
le reste vide.

| Groupe | Champs |
| --- | --- |
| **Description archivistique** | Dépôt, fonds ou collection, série, carton ou dossier, cote, auteur ou producteur, date, adresse web, référence à citer, droits |
| **Contexte de terrain et d’entretien** | Interlocuteur (ou pseudonyme), position sociale ou rôle, lieu d’enquête, cadre et conditions, langues parlées, interprète, consentement et accès, numéro d’entretien |

Ce que tous les documents ont en commun, comme le dépôt ou le lieu d’enquête, s’écrit une seule fois pour le projet :
ouvrez **Projet** et choisissez **Modifier**. La valeur propre à un document prend la place de la valeur commune.

## Remplir les descriptions depuis Zotero

Si vos sources sont déjà dans Zotero, exportez leurs références dans un fichier et laissez Kalamu le lire. Rien n’est
envoyé, et aucun compte Zotero n’est nécessaire.

1. Dans Zotero, faites un clic droit sur la collection (un Contrôle-clic sur Mac), choisissez **Exporter la
   collection…** et le format **BibTeX**, puis enregistrez le fichier.
2. Dans Kalamu, sur la page du projet, ouvrez **Projet**, choisissez **Remplir les descriptions depuis Zotero**, puis
   **Choisir le fichier…**.
3. Kalamu montre chaque document qu’il a relié à une référence, comment (**Même nom de fichier** ou **Même titre**), et
   ce qu’il remplirait : l’auteur, la date, l’adresse web, une référence à citer, et pour une pièce d’archives son dépôt
   et sa cote. Ce que vous avez déjà écrit est gardé, et marqué *Gardé, c’est le vôtre*. Décochez ce que vous ne voulez
   pas.
4. Cliquez sur **Remplir *N* descriptions**. **Revenir en arrière** les retire tant que la fenêtre est ouverte.

Sous les correspondances se trouve ce que Kalamu a laissé de côté, pour ne rien deviner : les documents qui répondent à
plusieurs références, les documents et les références sans correspondance, et les entrées du fichier qu’il n’a pas pu
lire.

**Quel format choisir.** BibTeX donne le nom du PDF de chaque référence : Kalamu retrouve donc le document par son
fichier. **RIS** est lu aussi, tel que l’écrivent Zotero, EndNote et les catalogues de bibliothèque ; Zotero n’y met le
nom des PDF que si **Exporter les fichiers** est coché. **CSL JSON** ne les contient jamais : seuls les titres peuvent
alors correspondre.

Dans l’autre sens, les ouvrages que citent vos documents peuvent aller dans Zotero : voyez [Extraire les
références d’une bibliographie](references.md).

### La référence reste avec le document

Kalamu garde la référence entière de chaque document rempli, avec sa clé de citation. Cette clé relie vos résultats à
votre bibliothèque : elle a sa propre colonne, `citation_key`, dans les tableaux des réponses et des descriptions du
projet, et chaque `provenance.json` la nomme. Si une référence n’était pas la bonne, **Oublier cette référence**, sur la
page du document, la retire sans toucher à la description.

## Exporter les descriptions

Sous **Projet**, **Exporter les descriptions** écrit trois fichiers sous le nom que vous choisissez : un tableur pour
Excel, un CSV et un fichier JSON. Par défaut, ils contiennent chaque partie de chaque description, et d’où vient chacune.

Pour le formulaire d’import d’une bibliothèque, un instrument de recherche ou une base de données, faites un **profil** :
vos propres colonnes, dans votre ordre, sous vos propres intitulés.

1. Choisissez **Nouveau profil**, puis **À partir de toutes les colonnes** ou **À partir des termes Dublin Core**.
2. Pour chaque colonne, écrivez un **Intitulé** et choisissez sa **Valeur** : une donnée du document (son titre, son
   fichier, ses collections, ses étiquettes ou sa clé de citation), une partie de sa description, ou un texte identique à
   chaque ligne.
3. Une colonne peut aussi contenir un résultat : où en est la relecture du document, le modèle qui l’a lu, son texte tel
   que vous l’avez corrigé, ou sa réponse à un champ d’une analyse.

Un profil sert à tous vos projets. **Partager…** l’enregistre dans un fichier pour un collègue, qui l’ouvre avec **Importer
un profil…**.

> Quand un document a plusieurs résultats pour la même tâche, la colonne lit celui que vous avez
> [retenu](projects.md#plusieurs-lectures-dun-même-document). Si vous n’en avez retenu aucun, la cellule reste vide :
> Kalamu ne choisit pas à votre place.

Kalamu n’écrase jamais un tableau à vous. Si un tableur ou un CSV de ce nom se trouve déjà dans le dossier, et que Kalamu ne
l’a pas fait ou que vous l’avez modifié depuis, le nouveau s’appelle `nom (2).xlsx`, et Kalamu vous le dit.
