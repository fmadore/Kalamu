---
title: Votre premier traitement
lede: Lire quelques pages numérisées, les vérifier face au scan et exporter le texte. Dix minutes, et quelques centimes avec un modèle en ligne.
description: "Lire vos premières pages avec Kalamu : ajouter des fichiers, choisir un modèle et un prompt, voir le coût, corriger le texte face au scan et l’exporter."
---

[English](../first-job.md)

Prenez trois ou quatre pages représentatives de vos documents, pas les plus propres. Un premier traitement
sert à voir si un modèle lit bien *vos* documents, et ce que cela coûte.

Ce chapitre suit des pages numérisées. Un enregistrement suit le même chemin : choisissez **Transcrire un
enregistrement** à la première étape.

## 1. Ajouter les fichiers et vérifier la tâche

Ouvrez **Nouveau traitement** (<kbd>Ctrl</kbd> <kbd>N</kbd>, ou <kbd>⌘</kbd> <kbd>N</kbd> sur un Mac).
Cliquez sur **Ajouter des fichiers**, ou déposez un PDF ou des images dans la fenêtre, et vérifiez que
**Extraire le texte** est sélectionné. Si un fichier ne convient pas à la tâche, Kalamu le dit et propose
une tâche qui le lit.

Une page prise de travers, deux pages sur une photo, un dossier de photos qui est en fait un seul
document : [Préparer vos fichiers](prepare-files.md) en parle. Vous pouvez vous en passer pour un premier
essai.

## 2. Choisir le modèle

Sous *Quel modèle doit faire le travail ?*, la liste montre les modèles auxquels vos clés donnent accès,
avec leurs prix, et ceux qui tournent sur votre ordinateur, marqués *(non téléchargé)* tant que vous ne les
avez pas pris. Tapez une partie d’un nom dans *Chercher par nom ou fournisseur* pour raccourcir la liste.

Commencez par un petit modèle, et ne passez à un plus puissant que si le résultat ne suffit pas. [Extraire
le texte](extract-text.md#choisir-un-modèle-pour-vos-pages) dit quel modèle convient à quelles pages.
Laissez *Réflexion* tel quel.

## 3. Choisir le prompt

*Quel prompt le modèle doit-il suivre ?* choisit les consignes envoyées avec chaque page. Prenez le plus
proche de vos documents : texte imprimé, manuscrit, journal en colonnes. Vous pouvez [le lire et le
modifier](prompts.md), mais un premier traitement n’en a pas besoin. Tesseract et Mistral OCR ne prennent
pas de prompt, et l’étape le dit alors.

À l’étape suivante, indiquez la langue des documents si vous la connaissez. Cela aide pour les noms et les
orthographes anciennes.

## 4. Vérifier l’estimation et lancer

Le **Coût estimé** est calculé d’après le nombre de pages et les prix publiés par le fournisseur. Seule la
facture du fournisseur fait foi, et elle en est généralement proche. **Destination** dit où les pages
seront envoyées, ou qu’elles restent sur cet ordinateur.

**Arrêter à ($US)** fixe le coût maximal du traitement : à ce montant, il se met en pause. Laissez vide
pour n’en fixer aucun. Cliquez ensuite sur **Lancer**. La première fois que vous utilisez un fournisseur,
Kalamu demande si vos fichiers peuvent lui être envoyés.

Vous pouvez quitter Nouveau traitement avant de lancer, pour ajouter une clé par exemple : vos fichiers, vos
choix et le plafond sont là à votre retour. **Recommencer** vide le formulaire.

Le traitement apparaît dans la barre latérale, sous *En cours*. Continuez à travailler, lancez-en un autre
ou fermez Kalamu : chaque page est enregistrée dès qu’elle est lue, et le traitement repart de là à votre
retour.

## 5. Vérifier le texte face au scan

Une fois terminé, le traitement passe sous *À vérifier*. Ouvrez-le : le scan est à gauche, le texte à
droite.

- Lisez vraiment quelques pages. Regardez d’abord les noms, les chiffres et les dates : c’est là que les
  modèles se trompent le plus souvent, et là que les erreurs comptent le plus.
- Pour corriger, écrivez dans le texte. Ce que le modèle a écrit est gardé en dessous, et vous pouvez
  toujours le revoir.
- Cliquez sur **Marquer comme relu** quand une page est juste. Le traitement compte les pages relues.

Le moyen le plus rapide de trouver les erreurs est de faire lire les mêmes pages par deux modèles et de ne
regarder que là où ils diffèrent. [Vérifier les résultats](review.md) montre comment.

## 6. Retrouver vos fichiers

Kalamu écrit le texte dans les formats que vous avez cochés sous **Résultats** : texte brut, Word, Excel, PDF
interrogeable et [d’autres](export.md#formats). Les fichiers sont à côté de vos originaux, ou dans le dossier
que vous avez choisi, et ils sont écrits à nouveau après chaque correction.

À côté d’eux, `provenance.json` indique le modèle, le prompt et les réglages : vous pouvez ainsi dire
exactement comment le texte a été produit.

## Et ensuite ?

- **La lecture est bonne.** Lancez le reste de la collection. **Moins cher**, sous **Rapidité et traitement
  par lots**, coûte [moitié moins](costs.md) pour une réponse dans la journée.
- **Elle ne l’est pas.** Essayez un autre prompt ou un modèle plus puissant sur les mêmes pages. Ce qui a
  déjà été lu est gardé : vous ne payez que ce qui change.
- **Le document est long.** Quand un PDF a plus de 15 pages, Nouveau traitement propose **Essayer sur
  3 pages**, prises ici et là dans le document. La page de l’essai propose ensuite **Lancer le reste avec …**,
  sans faire payer ces trois pages une seconde fois, et **Comparer avec un autre modèle**.
- **Vous avez plusieurs documents.** Rangez-les dans un [projet](projects.md), pour les décrire, y chercher
  et garder toutes les lectures de chacun.

![Nouveau traitement avec un PDF de 40 pages, qui propose d’essayer le modèle sur 3 pages d’abord](../images/fr/sample-first.png)
*Un long PDF : Nouveau traitement propose d’essayer le modèle sur 3 pages d’abord.*

![La page d’un essai sur 3 pages, avec Lancer le reste et Comparer avec un autre modèle](../images/fr/sample-page.png)
*La page de l’essai : lancer le reste, ou faire lire les trois mêmes pages par un autre modèle.*
