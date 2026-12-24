---
title: Exporter et citer
lede: Emportez vos résultats vérifiés là où vous en avez besoin, avec une trace de leur fabrication que vous pouvez citer.
description: Exporter en Word, Excel, CSV, PDF interrogeable, ALTO, PAGE et TEI XML, sous-titres ou REFI-QDA, avec la provenance à citer dans votre méthodologie.
---

[English](../export.md)

## Formats

Dans **Nouveau traitement**, sous **Résultats**, vous cochez les formats qui conviennent au type
de résultat. Kalamu écrit les fichiers à côté de vos originaux, ou dans un dossier de votre
choix, et les écrit à nouveau après vos corrections. Quand un fichier ne peut pas être écrit
(des sous-titres pour une transcription sans horodatage, un dossier inaccessible), le traitement
se termine *Terminé avec des erreurs*, et sa page liste chaque fichier sous *Certains fichiers
n’ont pas pu être écrits :*, avec la raison.

| Format | Utile pour |
| --- | --- |
| Texte brut, Markdown | Lire, citer, passer dans n’importe quel autre outil. |
| Word | Partager avec des collègues, retravailler le texte. Les mots qu’un modèle a écrits entre des marques d’emphase (\*italique\*, \*\*gras\*\*) y sont en italique ou en gras. |
| Tableur pour Excel (`.xlsx`) | Lire, trier et filtrer un tableau dans Excel, LibreOffice ou Numbers : il s’ouvre d’un double-clic, quelle que soit la langue de votre tableur. Les analyses s’exportent avec une ligne par document, ou une ligne par entrée pour un registre. |
| Tableau pour d’autres outils (`.csv`), JSON | Le même tableau pour R, Python, un logiciel de statistiques ou l’import dans une base de données. |
| Sous-titres | Les transcriptions avec leur horodatage, à superposer à une vidéo. |
| PDF interrogeable | Le PDF d’origine avec le texte derrière, pour pouvoir y chercher et en copier des passages. Produit seulement à partir d’un PDF (ou d’une correction d’une extraction placée issue d’un PDF) : dans Nouveau traitement, il ne peut pas être coché quand aucun des fichiers choisis n’en est un, et une image placée à côté d’un PDF reçoit seulement les autres formats. |
| ALTO XML, PAGE XML | Chaque mot avec sa place sur la page, pour les bibliothèques numériques et les éditions. Proposés pour les extractions placées et pour les traitements **Corriger un texte existant** qui en dérivent ; vos corrections sont incluses. |
| TEI XML | Le texte d’une extraction, d’une transcription, d’une correction ou d’une traduction en TEI P5, le standard des éditions savantes, pour continuer l’encodage dans Oxygen, FairCopy ou TEI Publisher. |

Les exports utilisent toujours le texte **tel que vous l’avez corrigé**. La page sur les
[formats de sortie](../../formats.md) (en anglais) décrit chaque fichier, champ par champ.

**Ce que contient le fichier TEI.** Kalamu l’écrit par règle, à partir du texte et de ce qu’il
sait déjà : aucun modèle n’est appelé et rien n’est deviné. Un texte lu sur des pages a ses
pages, ses paragraphes et ses lignes, avec la place de chaque ligne quand le modèle l’a donnée ;
une transcription horodatée a ses tours de parole, avec qui parle et quand. Une lecture marquée
`[illegible]` ou `[mot?]` devient une lacune ou une lecture incertaine. L’en-tête donne votre
description de la source, le modèle, et ce que vous avez corrigé et relu. Les noms, les dates et
les lieux ne sont pas balisés : cette part de l’encodage vous revient. La description d’un
entretien (qui parle, son consentement) reste hors de l’en-tête.

**Quel tableau choisir.** Prenez le `.xlsx` pour ouvrir un tableau vous-même. Un `.csv` ouvert
d’un double-clic dans un Excel réglé en français ou en allemand peut afficher tout le tableau
dans la première colonne, parce que ces versions d’Excel attendent des points-virgules ; le
`.xlsx` n’a pas ce problème. Chaque cellule du `.xlsx` est gardée comme du texte, exactement
comme elle a été lue ou corrigée : un numéro de téléphone, une date écrite à la manière de la
source ou un numéro de page restent tels quels. Pour une table des matières, un registre ou un
annuaire, le `.xlsx` est coché d’avance.

Dans un registre ou un annuaire, la colonne `corrected` ne marque que les lignes que vous
avez modifiées ou ajoutées ; `reviewed` marque toutes les lignes d’une page que vous avez
relue. Un registre lu avec **Lire chaque page avec la page précédente** a en plus une colonne
`(inferred)` à côté de chaque colonne de texte, puis `inferred_from` et `continues`
([Entrées sur deux pages](analyse.md#entrees-sur-deux-pages)) : ce qui est écrit reste
dans sa propre colonne. Un second tableau, `.joined.xlsx` ou `.joined.csv`, réunit sur une
ligne chaque entrée qui passe d’une page à l’autre.

`kalamu-cli export` écrit les mêmes fichiers depuis un terminal, un format à la fois : voyez
[Exporter les résultats](command-line-jobs.md#exporter).

## Pour NVivo, MAXQDA ou ATLAS.ti

Une analyse dont les réponses citent le texte, comme **Analyser cet entretien**, peut passer
dans votre logiciel d’analyse qualitative. Depuis la page d’un traitement (**Exporter comme projet
REFI-QDA…**, sous **Pour NVivo, MAXQDA ou ATLAS.ti**) ou pour l’ensemble du projet sous
**Thèmes** (**Exporter le projet (.qdpx)…**), Kalamu enregistre un fichier `.qdpx`, le format
d’échange ouvert que ces logiciels importent. L’export d’un projet entier inclut en plus les codes
rapprochés par le dictionnaire, les variables archivistiques et de terrain, les fiches cas par
document, vos mémos analytiques comme notes et les ensembles de collections et d’étiquettes. Vos
corrections comptent : un thème ou une citation que vous avez
retirés n’y sont pas, et une citation ajoutée est marquée comme la vôtre. Chaque autre passage
indique que le modèle l’a proposé, et si vous avez marqué l’analyse de ce document comme
vérifiée : rien de ce qu’un modèle a proposé ne passe pour votre propre codage. Le fichier est
produit à partir de ce que Kalamu garde : rien n’est envoyé ni payé.

Ouvrez-le avec l’import de projet REFI-QDA de votre logiciel ; chacun en fait un nouveau projet.
Cet export est nouveau et n’a pas encore été essayé dans chacun de ces logiciels : si l’un place mal les
passages ou refuse le fichier, dites-le avec **Signaler un problème**.

## Provenance

Chaque export s’accompagne d’un fichier `provenance.json`. Il indique, pour chaque résultat :

- le fournisseur et le modèle exact ;
  pour un [serveur à vous](other-servers.md#le-modele-exact-page-par-page), aussi le
  serveur et la version exacte du modèle qui a lu chaque page (`read_on`) ;
- le prompt complet et les réglages ;
- la date du traitement ;
- si le texte a été corrigé et relu par une personne ;
- la façon dont la source est décrite dans son projet (lieu de conservation, cote, référence).

Gardez-le avec les fichiers exportés. C’est lui qui vous permet, à vous ou à un relecteur, de
dire exactement comment un texte a été produit, et qui rend un résultat reproductible, autant
que ces modèles le permettent.

## Citer votre méthode

Pour la partie méthodologique d’un article, une **configuration** peut être exportée avec son
modèle, ses réglages et ses prompts complets. Une phrase de ce genre suffit alors, avec les
fichiers en annexe ou dans un dépôt :

> Les pages ont été transcrites avec *modèle* (*fournisseur*, *mois et année*) dans Kalamu
> *version*, avec le prompt donné en annexe. *N* pages sur *M* ont été vérifiées face aux scans
> et corrigées par l’auteur ; le texte non corrigé et le texte corrigé sont tous deux conservés.

Pour une grosse collection relue par échantillon, exportez aussi la liste de relecture du
projet : elle indique quelles pages ont été tirées et combien ont été vérifiées. Voir
[Ce qu’il faut vérifier](projects.md#ce-quil-faut-verifier).

`kalamu-cli pipelines export` écrit la même fiche depuis un terminal : voyez [Partager une
configuration](command-line-pipelines.md#partager-une-configuration).

## Citer Kalamu

Kalamu est un logiciel libre, sous licence MIT. Citez la version que vous avez utilisée et son DOI
([10.5281/zenodo.24730622](https://doi.org/10.5281/zenodo.24730622)), tous deux affichés dans
**Paramètres › À propos**, ou utilisez *Cite this repository* sur
[github.com/fmadore/Kalamu](https://github.com/fmadore/Kalamu).
