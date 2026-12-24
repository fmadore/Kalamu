---
title: Votre premier traitement
lede: Lire quelques pages numérisées, les vérifier face au scan et exporter le texte. Dix minutes, et quelques centimes avec un modèle en ligne.
description: "Lire vos premières pages avec Kalamu : ajouter des fichiers, choisir un modèle et un prompt, voir le coût, corriger le texte face au scan et l’exporter."
---

[English](../first-job.md)

Commencez petit. Prenez trois ou quatre pages représentatives de vos documents, pas les plus
propres : un premier traitement sert à voir si un modèle lit bien *vos* documents, et ce que
cela coûte.

## 1. Ajouter les fichiers et vérifier la tâche

Ouvrez **Nouveau traitement** (<kbd>Ctrl</kbd> <kbd>N</kbd>, ou <kbd>⌘</kbd> <kbd>N</kbd> sur un
Mac). Cliquez sur **Ajouter des fichiers** ou déposez un PDF ou des images (JPEG, PNG, TIFF)
dans la fenêtre. Vérifiez que la tâche **Extraire le texte** est sélectionnée. Kalamu peut lire
un dossier de pages photographiées comme un seul document, dans l’ordre des noms de fichiers.

Si un enregistrement n’apparaît pas dans la fenêtre de sélection, choisissez
**Tous les fichiers pris en charge**. Si vous ajoutez ensemble un enregistrement et un PDF,
Kalamu indique quel fichier la tâche choisie ne peut pas lire et propose une tâche adaptée.
Ajouter des fichiers locaux et consulter ces suggestions ne coûte rien et n’envoie rien
à un fournisseur.

## 2. Choisir le modèle

Sous *Quel modèle doit faire le travail ?*, **le modèle** fait la lecture. La liste montre les
modèles auxquels vos clés donnent accès (avec leurs prix), les modèles hors ligne (en indiquant
*(non téléchargé)* pour ceux qui ne sont pas encore sur votre ordinateur), ainsi que les modèles
de vos [autres serveurs](other-servers.md). Il est raisonnable
d’essayer d’abord un petit modèle, et de passer à un plus puissant seulement si le résultat ne
suffit pas. La liste s’ouvre sur un champ, *Chercher par nom ou fournisseur* : tapez une
partie du nom d’un modèle ou de son fournisseur (majuscules et accents n’y changent rien) pour
la réduire, puis choisissez avec les flèches et <kbd>Entrée</kbd>. <kbd>Échap</kbd> efface ce
que vous avez tapé, et un second <kbd>Échap</kbd> ferme la liste. Certains modèles proposent
aussi une *Réflexion* : pour un premier traitement, gardez le niveau suggéré.

## 3. Choisir le prompt

L’étape suivante, *Quel prompt le modèle doit-il suivre ?*, choisit **le prompt** : les
consignes envoyées avec chaque page. Kalamu fournit des prompts pour les documents courants
(texte imprimé, écriture manuscrite, journaux en colonnes, etc.), chacun avec une phrase qui dit
ce qu’il fait. L’un d’eux est déjà choisi : prenez le plus proche de vos documents. [Prompts et
champs](prompts.md) explique comment lire exactement ce qui est envoyé, le modifier, ou écrire le
vôtre.

Les modèles spécialisés dans la lecture ou la parole (comme Tesseract, Mistral OCR ou Whisper) ne
prennent pas de prompt : l’étape le dit, et il n’y a rien à choisir.

**Les langues** du document, à l’étape suivante, aident le modèle pour les noms et les
orthographes anciennes si vous les connaissez.

## 4. Vérifier l’estimation et lancer

Vérifiez le nombre de fichiers, la **Destination** et les **Résultats** près du coût estimé.
Même si un modèle est installé sur votre ordinateur, le traitement choisi peut envoyer
vos fichiers à un service en ligne. Pour comparer les résultats, ouvrez **Comparer des modèles**
dans la section du modèle. Si le fournisseur propose le traitement par lots, ouvrez
**Rapidité et traitement par lots** pour comparer les tarifs avant de lancer le traitement.

En bas, le **Coût estimé** est calculé à partir du nombre de pages et des prix publiés par le
fournisseur. C’est une estimation : seule la facture du fournisseur fait foi, et elle en est
généralement proche. Au-dessus de **Lancer**, **Arrêter à ($US)** permet de fixer un coût maximal
pour le traitement : une fois ce montant atteint, il se met en pause (voir
[Tenir un budget](costs.md#tenir-un-budget)). Laissez vide pour n’en fixer aucun. Cliquez sur
**Lancer**.

Le traitement apparaît dans la barre latérale, sous *En cours*, et avance page par page. Vous
pouvez continuer à travailler, lancer un autre traitement ou fermer l’application : ce qui est
fait est enregistré, et le traitement reprend à votre retour.

Pendant qu’il avance, sa page montre le début de la dernière page lue sous **Dernier résultat**.
Une fois cette page corrigée dans la relecture, la page du traitement montre votre correction à
la place du texte du modèle, avec la mention *Tel que corrigé dans la relecture*.

## 5. Vérifier le texte face au scan

Une fois terminé, le traitement passe sous *À vérifier*. Ouvrez-le : le scan est à gauche, le
texte à droite.

- Lisez vraiment quelques pages, en regardant d’abord les noms, les chiffres et les dates. C’est
  là que les modèles se trompent le plus souvent, et là que les erreurs comptent le plus.
- Pour corriger, modifiez le texte directement. Votre correction est gardée à côté de ce que le
  modèle a écrit, qui reste consultable.
- Cliquez sur **Marquer comme relu** quand une page est juste. Le traitement indique combien de
  pages vous avez relues.
- <kbd>Ctrl</kbd> <kbd>F</kbd> (<kbd>⌘</kbd> <kbd>F</kbd> sur un Mac) cherche dans tout le document.

Le chapitre [Vérifier les résultats](review.md) présente la relecture en détail, y compris le
moyen le plus rapide de trouver les erreurs : faire lire les mêmes pages par deux modèles et ne
regarder que les endroits où ils diffèrent.

## 6. Exporter

Kalamu écrit le texte dans les formats que vous avez cochés sous **Résultats** dans Nouveau
traitement, à côté de vos originaux ou dans un dossier de votre choix, et les écrit à nouveau
après vos corrections : texte brut, Markdown, Word, tableur Excel, JSON, CSV, PDF interrogeable, ou ALTO et PAGE XML avec la place de chaque mot sur la page. Chaque export
s’accompagne d’un fichier `provenance.json` qui indique le modèle, le prompt et les réglages :
vous pouvez ainsi citer exactement la façon dont le texte a été produit. Voir
[Exporter et citer](export.md).

Les fichiers portent le nom de l’original : `lettre.txt` pour `lettre.pdf`. Si un autre
traitement conservé écrit déjà des fichiers pour le même original, ceux du nouveau
traitement portent aussi le nom de son modèle, `lettre.lightonocr-3-1b.txt`, comme ceux d’une
comparaison, et aucun ne remplace l’autre. Si ce nom est pris lui aussi, par exemple par
une comparaison antérieure des mêmes modèles, un numéro le suit :
`lettre.lightonocr-3-1b (2).txt`.

## Et ensuite ?

- Pour un long document, Kalamu fait ce premier essai pour vous : quand un PDF a plus de
  15 pages, Nouveau traitement propose **Essayer sur 3 pages**, prises ici et là dans le
  document. Sur la page de ce traitement, **Lancer le reste avec…** (en nommant le modèle) lit
  les autres pages sans faire payer ces trois-là une seconde fois, et **Comparer avec un autre
  modèle** fait lire les trois mêmes pages par un second modèle.
- Si la lecture est bonne : lancez le reste de la collection, et pensez au
  [mode moins cher](costs.md), qui coûte moitié moins si vous acceptez une réponse dans la
  journée.
- Sinon : essayez un autre prompt ou un modèle plus puissant sur les mêmes pages. Comme les
  résultats sont gardés en cache, vous ne payez que ce qui change.
- Rangez les documents dans un [projet](projects.md) pour garder ensemble tout ce qui en a été
  lu.
- Pour lancer la même configuration sur un dossier après l’autre depuis un terminal, pendant la nuit
  ou dans un script, voyez [la ligne de commande](command-line.md#un-premier-traitement).

![Nouveau traitement avec un PDF de 40 pages, qui propose d’essayer le modèle sur 3 pages d’abord](../images/fr/sample-first.png)
*Un long PDF : Nouveau traitement propose d’essayer le modèle sur 3 pages d’abord.*

![La page d’un essai sur 3 pages, avec Lancer le reste et Comparer avec un autre modèle](../images/fr/sample-page.png)
*La page de l’essai : lancer le reste, ou faire lire les trois mêmes pages par un autre modèle.*
