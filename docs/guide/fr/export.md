---
title: Exporter et citer
lede: Emportez vos résultats vérifiés là où vous en avez besoin, avec une trace de leur fabrication que vous pouvez citer.
description: Exporter en Word, Excel, CSV, PDF interrogeable, ALTO, PAGE et TEI XML, sous-titres ou REFI-QDA, avec la provenance à citer dans votre méthodologie.
---

[English](../export.md)

Il n’y a pas d’étape d’export à retenir. Vous cochez les formats sous **Résultats** dans Nouveau
traitement, et Kalamu écrit les fichiers à la fin du traitement, puis à nouveau après chacune de vos
corrections.

## Formats

Chaque fichier contient le texte **tel que vous l’avez corrigé**. Nouveau traitement propose les formats
qui conviennent à la tâche.

| Format | Utile pour |
| --- | --- |
| Texte brut, Markdown | Lire, citer, passer dans n’importe quel autre outil |
| Word | Partager avec des collègues, retravailler le texte. L’italique, le gras et les [tableaux](#un-tableau-sur-une-page) marqués par le modèle y sont mis en forme |
| Tableur pour Excel (`.xlsx`) | Lire, trier et filtrer un tableau dans Excel, LibreOffice ou Numbers |
| Tableau pour d’autres outils (`.csv`), JSON | Le même tableau pour R, Python, un logiciel de statistiques ou une base de données |
| Sous-titres (`.srt`, `.vtt`) | Une transcription horodatée, ou sa traduction, à superposer à une vidéo |
| PDF interrogeable | Votre PDF avec le texte derrière l’image, pour pouvoir y chercher et en copier des passages. Produit seulement à partir d’un PDF |
| ALTO XML, PAGE XML | Le texte avec sa place sur la page, pour les bibliothèques numériques, Transkribus ou eScriptorium. Demande un modèle qui donne les places, ou une [correction](correct.md#garder-les-mots-à-leur-place) de son texte |
| TEI XML | Une édition savante, pour continuer l’encodage dans Oxygen, FairCopy ou TEI Publisher |
| BibTeX (`.bib`), RIS (`.ris`), CSL JSON (`.csl.json`) | Les ouvrages que cite une publication, dans [Zotero, EndNote ou LaTeX](references.md#ouvrir-dans-zotero). Produits seulement par **Extraire les références bibliographiques** |
| Projet REFI-QDA (`.qdpx`) | Des entretiens et des passages codés dans [votre logiciel d’analyse qualitative](#pour-nvivo-maxqda-ou-atlasti) |

Quand plusieurs modèles lisent les mêmes fichiers, seuls ceux qui donnent les places ont un PDF
interrogeable, de l’ALTO XML ou du PAGE XML. Nouveau traitement nomme les autres sous **Formats**, et la
page du traitement sous **Écrits**. Un bouton y ouvre la chaîne de traitement
[**Lire et corriger, en gardant les positions**](correct.md#garder-les-mots-à-leur-place), où Tesseract
donne les places et un autre modèle corrige le texte.

[Formats de sortie](../../formats.md) (en anglais) décrit chaque fichier, champ par champ.

## Où vont les fichiers

Les fichiers se trouvent à côté de vos originaux, ou dans un dossier choisi dans Nouveau traitement, et
portent le nom de l’original : `lettre.txt` pour `lettre.pdf`. Quand un autre traitement conservé écrit déjà
des fichiers pour le même original, ou quand vous avez vous-même un fichier de ce nom, les nouveaux portent
aussi le nom de leur modèle, comme `lettre.lightonocr-3-1b.txt` : rien n’est remplacé. Si ce nom est pris lui
aussi, un numéro le suit.

Si un fichier ne peut pas être écrit (des sous-titres pour une transcription sans horodatage, un PDF
interrogeable dont l’original a changé depuis sa lecture, un dossier inaccessible), le traitement se termine *Terminé avec des erreurs*, et sa page donne la raison sous
*Certains fichiers n’ont pas pu être écrits :*.

Pour écrire d’autres formats d’un traitement terminé depuis un terminal, voyez
[Exporter les résultats](command-line-jobs.md#exporter).

## Les tableaux

Prenez le `.xlsx` pour ouvrir un tableau vous-même. Excel en français ou en allemand attend des
points-virgules, et peut afficher tout un `.csv` dans une seule colonne quand vous double-cliquez dessus. Dans
le `.xlsx`, chaque cellule est gardée comme du texte, telle qu’elle a été lue ou corrigée : un numéro de
téléphone, un numéro de page ou une date écrite à la manière de la source ne sont jamais transformés.

Une analyse donne une ligne par document ; un registre ou un annuaire, une ligne par entrée. Dans un
registre, `corrected` marque les lignes que vous avez modifiées ou ajoutées, et `reviewed` toutes les lignes
d’une page que vous avez relue. Les colonnes propres aux [entrées sur deux
pages](analyse.md#entrees-sur-deux-pages) sont décrites à cet endroit.

### Un tableau sur une page

Un tableau qui se trouve sur une page lue avec **Extraire le texte** reste dans le texte de la page, à sa
place. Mistral OCR 4.1, LightOnOCR-3 et Soma-1X Lite le marquent comme un tableau, et les fichiers Word et
TEI en contiennent alors un vrai.

Dans le texte brut, chaque rangée est une ligne, avec une tabulation entre les cellules. Collez ces lignes
dans un tableur, et chaque valeur trouve sa colonne. **Copier le texte**, dans la relecture, donne les mêmes
lignes. Le `.xlsx` et le `.csv` d’un tel traitement ont une ligne par page, avec ` | ` entre les cellules de
ses tableaux.

Pour choisir vous-même les colonnes, demandez plutôt [une ligne par
entrée](analyse.md#un-registre-ou-un-annuaire-en-tableau).

## Le TEI pour une édition

Le fichier TEI est écrit par règle, à partir du texte et de ce que Kalamu sait déjà. Aucun modèle n’est
appelé et rien n’est deviné. Il contient :

- les pages, les paragraphes et les lignes d’un document, avec la place de chaque ligne quand le modèle l’a
  donnée ;
- les tours de parole d’une transcription, avec qui parle et quand ;
- une lacune ou une lecture incertaine pour chaque `[illegible]` ou `[mot?]` ;
- un en-tête avec votre description de la source, le modèle, et ce que vous avez corrigé et relu. La
  description d’un entretien (qui parle, son consentement) en est laissée hors.

Les noms, les dates et les lieux ne sont pas balisés. Cette part de l’encodage vous revient.

## Pour NVivo, MAXQDA ou ATLAS.ti

Une analyse dont les réponses citent le texte, comme **Analyser cet entretien**, peut passer dans votre
logiciel d’analyse qualitative, sous forme de projet REFI-QDA (`.qdpx`), le format ouvert que ces logiciels
ont en commun.

- **Depuis un traitement** : sur sa page, sous **Pour NVivo, MAXQDA ou ATLAS.ti**, choisissez **Exporter
  comme projet REFI-QDA…**. Le fichier contient le texte de chaque document et ses citations codées.
- **Depuis tout un projet** : sous **Thèmes**, choisissez **Exporter**, puis **Exporter le projet
  (.qdpx)…**. Le fichier contient tous les documents, avec leur texte seul pour ceux que vous n’avez pas analysés. Il ajoute les
  codes que votre dictionnaire a rapprochés, les descriptions de vos sources comme variables, un cas par
  document, vos mémos comme notes, et vos collections et étiquettes comme ensembles.

Vos corrections comptent. Un thème ou une citation que vous avez retirés n’y sont pas, et une citation
ajoutée est marquée comme la vôtre. Tout autre passage indique qu’un modèle l’a proposé, et si vous avez
vérifié l’analyse de ce document : rien de ce qu’un modèle a écrit ne passe pour votre propre codage. Rien
n’est envoyé ni payé.

Un document qui ne peut pas être dans le fichier est nommé une fois celui-ci enregistré, avec la raison :
cette analyse ne lui a donné aucune réponse, il n’est pas encore lu en texte, il a été lu plusieurs fois
sans que vous ayez retenu une lecture, ou son fichier a été modifié, déplacé ou supprimé depuis. Dans un
texte modifié, vos citations tomberaient sur d’autres mots.

Ouvrez le fichier avec l’import REFI-QDA de votre logiciel, qui en fait un nouveau projet. Cet export est
nouveau et n’a pas encore été essayé dans chacun de ces logiciels. Si l’un place mal un passage ou refuse le
fichier, dites-le avec **Signaler un problème**.

## Provenance

Chaque export s’accompagne d’un fichier `provenance.json`. Pour chaque résultat, il indique :

- le fournisseur et le modèle exact ; pour un [serveur à
  vous](other-servers.md#le-modele-exact-page-par-page), aussi le serveur et la version exacte qui a lu chaque
  page ;
- le prompt complet et les réglages ;
- la date ;
- si une personne a corrigé et relu le texte ;
- la façon dont la source est décrite dans son projet (lieu de conservation, cote, référence).

Gardez-le avec les fichiers. Il vous permet, à vous ou à un relecteur, de dire exactement comment un texte a
été produit, et rend un résultat aussi reproductible que ces modèles le permettent.

## Citer votre méthode

Pour la partie méthodologique d’un article, exportez la [configuration](workflows.md#les-configurations-des-réglages-à-reprendre), avec son modèle, ses
réglages et ses prompts complets, à mettre en annexe. Une phrase suffit alors :

> Les pages ont été transcrites avec *modèle* (*fournisseur*, *mois et année*) dans Kalamu *version*, avec le
> prompt donné en annexe. *N* pages sur *M* ont été vérifiées face aux scans et corrigées par l’auteur ; le
> texte non corrigé et le texte corrigé sont tous deux conservés.

Si vous avez relu une grosse collection par échantillon, exportez aussi la liste de relecture du projet. Elle
indique quelles pages ont été tirées et combien ont été vérifiées : voyez
[Ce qu’il faut vérifier](projects.md#ce-quil-faut-verifier).

Depuis un terminal, `kalamu-cli pipelines export` écrit la même fiche : voyez [Partager une
configuration](command-line-pipelines.md#partager-une-configuration).

## Citer Kalamu

Kalamu est un logiciel libre, sous licence MIT. Citez la version que vous avez utilisée et son DOI
([10.5281/zenodo.24730622](https://doi.org/10.5281/zenodo.24730622)), tous deux affichés dans **Paramètres ›
À propos**, ou utilisez *Cite this repository* sur
[github.com/fmadore/Kalamu](https://github.com/fmadore/Kalamu).
