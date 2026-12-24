---
title: Décrire vos sources
lede: "Une date, un fonds et sa cote, ou qui a été interrogé et où : écrits une fois, et repris dans la recherche, la chronologie et chaque export."
description: Donner à chaque document son titre, sa date, sa cote ou ses données de terrain, à la main ou depuis Zotero, et les retrouver dans chaque export.
---

[English](../describe-sources.md)

## Décrire vos sources

Chaque document peut être décrit à la fois sur le plan archivistique (**Description
archivistique** : dépôt, fonds, cote, auteur, date, référence, droits) et pour son contexte
d’enquête (**Contexte de terrain et d’entretien** : interlocuteur, rôle ou position sociale,
lieu d’enquête, cadre et conditions, langues parlées, interprète, consentement et accès, numéro
d’entretien). Ce que tous les documents d’un projet ont en
commun se saisit une seule fois, pour le projet (ouvrez **Projet** et choisissez **Modifier**).
Sous **Projet**, **Exporter les descriptions** les écrit dans
trois fichiers portant le nom que vous choisissez : un fichier JSON (`nom.json`), un tableur
pour Excel (`nom.xlsx`) et un CSV (`nom.csv`), dans les colonnes de Kalamu ou dans les vôtres,
que vous pouvez enregistrer pour le projet suivant, à côté du texte corrigé de chaque document,
de son état de relecture ou des réponses de ses analyses.

Seul le nom du fichier JSON vous est demandé. Si vous avez déjà un tableur ou un CSV de ce nom
dans le dossier, Kalamu n’y touche pas : il écrit le tableau sous `nom (2).xlsx` et
`nom (2).csv`, et vous le signale. Les fichiers d’un export précédent de Kalamu, que vous
n’avez pas modifiés depuis, sont remplacés. **Exporter tout le tableau**,
**Exporter la liste** et l’export du dictionnaire protègent vos fichiers de la même façon.

### Remplir les descriptions depuis Zotero

Si vos sources sont des articles, des chapitres ou des livres déjà rangés dans Zotero, Kalamu
peut reprendre leurs références dans un fichier que vous exportez, ce qui vous évite de les
ressaisir. Rien n’est envoyé, et aucun compte Zotero n’est nécessaire : Kalamu lit le fichier
sur votre ordinateur.

1. Dans Zotero, faites un clic droit sur la collection (sur Mac, un Contrôle-clic) et
   choisissez **Exporter la collection…**. Choisissez le format **BibTeX**, cliquez sur **OK**,
   puis enregistrez le fichier. Prenez BibTeX si vous pouvez : il donne le nom du PDF de chaque
   référence, et Kalamu retrouve le document par son nom de fichier. Le format **RIS** est lu
   aussi, tel que l’écrivent Zotero, EndNote et les catalogues de bibliothèque ; Zotero n’y met
   le nom des PDF que si **Exporter les fichiers** est coché (il copie alors chaque PDF à côté du
   fichier). Le format **CSL JSON** est
   lu aussi, mais Zotero n’y met pas le nom des PDF : Kalamu ne peut alors relier une référence
   qu’à un document qui porte le même titre (ou à un PDF que Zotero a renommé
   *Auteur - Année - Titre*).
2. Sur la page du projet, ouvrez **Projet**, choisissez **Remplir les descriptions depuis Zotero**, puis cliquez sur
   **Choisir le fichier…**.
3. Kalamu montre chaque document qu’il a relié à une référence, comment (**Même nom de
   fichier** ou **Même titre**), et ce qu’il remplirait : **Auteur ou producteur** (les
   auteurs), **Date**, **Adresse web** (l’adresse du DOI, ou l’URL), **Référence à citer**, et
   pour les pièces d’archives **Dépôt** et **Cote**. Un document qui porte encore le nom de son
   fichier prend aussi le titre de la référence. Ce que vous avez déjà écrit est gardé, et
   marqué *Gardé, c’est le vôtre*. Décochez ce que vous ne voulez pas.
4. Cliquez sur **Remplir *N* descriptions**. Tant que la fenêtre est ouverte, **Revenir en
   arrière** retire ce qui vient d’être rempli, sauf ce que vous avez modifié depuis. Ensuite,
   une description se modifie comme d’habitude, sur la page de son document.

Sous les correspondances, Kalamu indique ce qu’il a laissé de côté, sans rien deviner : les
documents qui correspondent à plusieurs références (décrivez-les vous-même), les documents
sans référence, les références sans document, et les entrées du fichier qu’il n’a pas pu lire.
Une entrée illisible est écartée sans empêcher la lecture des autres.

**La référence est gardée en entier.** Chaque document rempli garde aussi sa référence entière,
avec sa clé de citation, même si vous aviez déjà écrit toutes les parties de sa description. La
page du document le dit sous **Référence** (*Référence gardée de votre bibliothèque, clé de
citation …*), et **Oublier cette référence** la retire si ce n’était pas la bonne, sans toucher à
la description. La clé relie une analyse à votre bibliothèque : une colonne `citation_key`
s’ajoute au tableau des réponses et à celui des descriptions du projet, un profil d’export peut
la placer (**Clé de citation**), et le `provenance.json` de chaque résultat la donne. Le JSON des
descriptions contient la référence elle-même, en CSL JSON.
