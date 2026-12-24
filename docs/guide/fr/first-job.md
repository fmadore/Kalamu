---
layout: guide
lang: fr
title: Votre premier traitement
order: 2
lede: "Lire quelques pages numérisées, les vérifier face au scan et exporter le texte. Dix minutes, et quelques centimes avec un modèle en ligne."
description: "Une première extraction de texte dans Kalamu, du choix des fichiers à l’export du texte vérifié."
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

### Nommer les pages d’un document de photos

Avec plusieurs images, *Comment lire les images* propose **Les pages d’un seul document** : les
images sont alors listées sous *Ordre des pages*, où vous les déplacez avec leurs boutons ou en
les faisant glisser. À côté de chaque fichier, un champ **Libellé** reçoit le nom propre de la
page tel que le volume le donne : *f. 12v*, *p. iii*, *pl. 4*. Saisissez le libellé de la
première page et appuyez sur le bouton à côté (*Numéroter les pages après IMG_1.jpg à partir de
son libellé*) : Kalamu remplit les pages suivantes en comptant les folios recto puis verso
(*f. 12v*, *f. 13r*, *f. 13v*), les numéros de page ou les chiffres romains (*p. iii*,
*p. iv*). Chaque libellé se corrige ensuite en le retapant ; **Effacer les libellés** les vide
tous, et le message de confirmation propose **Annuler**.

Une page libellée est désignée par son libellé dans la relecture (*Page 3 · f. 12v*) et dans
les fichiers de résultat : les titres de page des fichiers texte, Markdown et Word indiquent
*f. 12v* au lieu de *Page 3*, les tableurs et le JSON ajoutent une colonne `page_label` à côté
du numéro de la page, l’ALTO le donne comme numéro imprimé de la page et le PAGE XML comme une
information de ses métadonnées. Une page laissée sans libellé garde son numéro. Les libellés
ne coûtent rien et n’envoient rien ; en saisir un ne fait jamais relire une page.

### Un volume d’une bibliothèque numérique

Beaucoup de bibliothèques et d’archives (Gallica, la Bodleian, l’Internet Archive et d’autres)
servent leurs volumes numérisés par IIIF. Plutôt que de télécharger les pages une à une,
cherchez sur la page du volume son manifeste IIIF, souvent un lien près du logo IIIF, et copiez
son adresse. Dans Nouveau traitement, à côté d’**Ajouter des fichiers** et d’**Ajouter un
dossier**, choisissez **Ajouter depuis une bibliothèque numérique (IIIF)**, collez-la et appuyez
sur **Lire l’adresse**.

Kalamu montre alors les droits du volume, tels que la bibliothèque les énonce, avant tout
téléchargement : vous restez responsable de l’usage des images dans le respect de ses
conditions. Viennent ensuite les pages, avec les numéros que leur donne la bibliothèque
(*f. 1r*, *p. 12*) et de petites vignettes. Choisissez **Toutes les pages**, ou **Pages** de
l’une à l’autre, et appuyez sur **Télécharger** (le bouton dit combien, *Télécharger 12
pages*). Une œuvre en plusieurs volumes montre d’abord ses volumes : choisissez-en un.

![*Alice's Adventures in Wonderland* de l’Internet Archive lu depuis son manifeste : les droits, la description proposée et les 306 pages à choisir](../images/fr/library.png)

Les pages sont téléchargées quelques-unes à la fois, à environ 3 000 pixels sur leur grand
côté, et gardées dans le dossier de données de Kalamu. **Arrêter** ne demande plus aucune
page : le téléchargement des pages déjà demandées se termine, et les pages téléchargées sont gardées. Rien n’est
ajouté avant que vous appuyiez sur **Ajouter les 12 pages téléchargées** (le bouton dit
combien) ; télécharger à nouveau le même volume, même après avoir fermé Kalamu, ne demande
que les pages qui manquent. Une page que la bibliothèque refuse est listée avec la raison, et
vous pouvez ajouter les autres ou **Télécharger à nouveau**. Au-delà de 300 pages, le
téléchargement attend que vous cochiez la confirmation.

Les pages forment un seul document, dans l’ordre de la bibliothèque et au nom du volume, le
libellé que la bibliothèque donne à chaque page affiché en grisé dans son champ **Libellé**. Une
page n’est désignée par un libellé qu’une fois que vous en saisissez un ou appuyez sur
**Reprendre les libellés de la bibliothèque**, car les bibliothèques libellent souvent beaucoup
de pages de la même façon (*NP*, pour une page non numérotée). Choisissez un dossier pour les résultats : les
pages étant dans le dossier de données, Kalamu en demande un. Le `provenance.json` écrit à côté
des résultats garde l’adresse du manifeste et, pour chaque page, le canevas de la bibliothèque
dont elle vient.

Le téléchargement est gratuit et n’envoie aucune de vos données. La bibliothèque voit l’adresse de
votre ordinateur et ce que vous lisez, comme lorsque vous visitez son site. Kalamu ne demande
que des adresses `https` sur internet, jamais votre ordinateur ni votre réseau local, quoi que
le manifeste indique.

Avant d’envoyer quoi que ce soit, Kalamu examine les fichiers et vous signale ce qui pourrait
gêner la lecture : deux pages photographiées ensemble en double page, une résolution très
faible, une page penchée ou, lors d’une correction ou d’une traduction de PDF, une couche de texte
illisible (mauvais encodage, OCR défectueux ou lettres tracées comme des formes). Chaque
avertissement propose une correction, que vous pouvez accepter (par exemple passer directement à
**Extraire le texte**).
Vos fichiers d’origine ne sont jamais modifiés. Une photo tournée ou recadrée est examinée
telle qu’elle sera lue : une double page scindée là où ses deux pages se rejoignent n’est plus
signalée, et un recadrage qui garde trop peu de pixels est signalé comme une résolution faible,
avec la correction à faire dans **Tourner ou recadrer…**.

Un fichier texte enregistré par un ancien programme Windows n’est souvent pas en UTF-8,
l’encodage habituel aujourd’hui. Kalamu le lit en Windows-1252, ce qui garde les accents du
français, de l’allemand et des autres langues d’Europe occidentale, et le dit à côté du fichier.
Si le texte est dans une autre langue, comme l’arabe ou le russe, enregistrez-le en UTF-8 depuis
le programme qui l’a écrit et ajoutez-le de nouveau.

Un fichier Word est lu avec ses tableaux, ses zones de texte et ses notes : `[^1]` se trouve là
où le texte appelle une note, et les notes suivent le texte, celles de fin de document numérotées
à la suite de celles de bas de page.

Avec des photos, Kalamu les compare aussi entre elles sur votre ordinateur et vous prévient
quand deux semblent montrer la même page prise deux fois, ou quand l’une semble floue. Il les
montre côte à côte et propose la plus nette : rien n’est retiré sans votre choix, et le
fichier reste où il est. Une photo retirée revient avec **Annuler** dans le message qui le
dit, ou avec <kbd>Ctrl</kbd> <kbd>Z</kbd> (<kbd>⌘</kbd> <kbd>Z</kbd> sur un Mac) tant que le
message est affiché ; il reste affiché tant que le pointeur est dessus. Tous les messages qui
proposent **Annuler** font de même.

![Deux photographies qui semblent montrer la même page, côte à côte, avec le choix de celle à garder](../images/fr/photos-twice.png)
*La même page photographiée deux fois : Kalamu montre les deux et vous laisse en garder une, ou les deux.*

### Tourner ou recadrer une photo

Une photo prise en salle de lecture demande souvent un peu de préparation : une page prise de
travers, la table ou une main autour, un livre photographié ouvert dont les deux pages ne se
rejoignent pas au milieu. Chaque image (et chaque document fait d’images) a un bouton
**Tourner ou recadrer…** sur sa ligne. Il ouvre la photo telle que vous l’avez prise, avec ce
qui sera lu dessiné dessus :

- **Tourner à gauche** et **Tourner à droite** tournent la page d’un quart de tour.
- **Couper les bords** pose un cadre sur la page : la partie gardée. Faites glisser le cadre ou
  ses coins ; ou choisissez-le, déplacez-le avec les flèches et changez sa taille avec
  <kbd>Maj</kbd> et les flèches (<kbd>⇧</kbd> sur un Mac). Ce qui est coupé reste visible, en
  grisé : rien n’est retiré sans que vous le voyiez.
- **Deux pages côte à côte** lit la page comme deux pages, séparées au trait en pointillé.
  Déplacez-le avec **Où les deux pages se rejoignent**, en faisant glisser le curseur ou avec les
  flèches. Une page préparée est séparée en deux seulement si cette case est cochée, quoi que dise
  **Scinder les doubles pages** pour le reste du fichier.
- **Comme sur la photo** remet la page comme elle était. Pour un document de plusieurs images,
  **Page précédente** et **Page suivante** passent d’une page à l’autre, chacune préparée à part.
- **Faire de même pour les 3 autres photos** (le nombre est celui des autres images de la
  liste) donne à toutes les autres photos la préparation de la page affichée, quand elles ont
  toutes été prises de la même façon : un dossier entier tourné, ou recadré de même, en une fois.
  Pour un document de plusieurs pages, **Faire de même pour les pages** avec une première et une
  dernière page fait de même pour une suite de ses pages. Les pages que vous n’avez pas ouvertes
  sont comprises ; chacune est gardée pour sa propre photo.

**Garder** enregistre les modifications ; **Annuler** ou <kbd>Échap</kbd> ferme sans rien
enregistrer. La ligne dit ensuite combien de pages sont préparées (*1 page tournée ou
recadrée*), et le message qui le confirme propose **Annuler**, qui remet chaque page modifiée
comme elle était, préparation propre comprise.

Kalamu garde la préparation avec la photo, pas avec le traitement : la même photo ajoutée à un
traitement suivant, seule ou dans un autre document, est lue de la même façon sans rien vous
redemander. Seules les pages dont la préparation a changé sont relues (et facturées) une nouvelle
fois ; les autres reprennent ce qui avait déjà été lu. Votre photo elle-même n’est jamais modifiée : Kalamu
envoie une copie tournée ou recadrée, faite au moment de la lecture, et `provenance.json` indique
chaque page préparée, son fichier et ce qui lui a été fait. La relecture montre chaque page telle
qu’elle a été lue, et les exports ALTO et PAGE XML replacent le texte sur la photo telle que vous
l’avez prise. Préparer une page n’envoie rien et ne coûte rien.

Les pages d’un PDF ne peuvent pas encore être préparées : seulement les images et les documents
faits d’images.

![La fenêtre Tourner ou recadrer sur une page numérisée, avec le cadre de recadrage, les bords grisés et la pliure en pointillé entre deux pages](../images/fr/prepare-photo.png)
*Tourner ou recadrer : tournez une page, ajustez la partie gardée ou placez la pliure entre deux pages sans toucher à la photo originale.*

![L’écran Nouveau traitement, avec les fichiers, un modèle, un prompt et le coût estimé](../../store/screenshots/windows/fr/08-new-job.png)
*Nouveau traitement : les fichiers, le modèle, le prompt et ce que cela devrait coûter, avant tout envoi.*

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

L’étape suivante, *Quel prompt le modèle doit-il suivre ?*, choisit **le prompt** : les
consignes envoyées avec chaque page. Kalamu fournit des prompts pour les documents courants
(texte imprimé, écriture manuscrite, journaux en colonnes, etc.), chacun avec une phrase qui dit
ce qu’il fait. L’un d’eux est déjà choisi : prenez le plus proche de vos documents. Pour une
analyse, l’étape demande *Quelle analyse le modèle doit-il faire ?*, et pour une table des
matières *De quel type de document s’agit-il ?*. Quand il y en a plus de dix, ils sont réunis
dans un seul menu, avec la phrase de celui qui est choisi en dessous.

Sous le choix, **Lire ou modifier ces consignes dans Prompts** ouvre le prompt dans
**Prompts**, où vous pouvez lire exactement ce qui est envoyé, l’adapter ou le copier. *Ce
formulaire reste tel que vous l’avez laissé, fichiers compris* : **Retour au nouveau
traitement**, en haut de Prompts, vous y ramène, et le prompt montre les modifications que vous
avez enregistrées. Si vous quittez Prompts avec des modifications non enregistrées, Kalamu vous
le demande d’abord. Il le demande aussi avant que **Supprimer** retire l’un de vos prompts et
avant que **Rétablir la version par défaut** remplace votre version d’un prompt par défaut :
ni l’un ni l’autre ne peut être annulé, mais les traitements déjà faits gardent le prompt qu’ils
ont utilisé.

Les prompts par défaut sont écrits en anglais, la langue que les modèles suivent le mieux. Quand
l’interface de Kalamu est en français, Prompts affiche en français un prompt par défaut que vous
n’avez pas modifié, pour le lire : une note au-dessus indique *Traduction pour la lecture. Le
modèle reçoit ce prompt en anglais, tel qu’il est enregistré.* Le texte ne peut pas être modifié
tant que la traduction est affichée ; **Afficher l’original** montre l’anglais, qui est ce qui
est envoyé et ce que vous modifiez, et **Afficher la traduction** y revient. Les marques et les
valeurs que le modèle doit écrire, comme `[illegible]` ou les choix d’un champ, restent en
anglais dans la traduction. Rien ne change dans ce qui est envoyé : le même prompt anglais
parvient au modèle, pour le même coût et les mêmes résultats, quelle que soit la langue de
l’interface. Un prompt par défaut que vous avez modifié, et vos propres prompts, s’affichent tels
que vous les avez écrits.

**Dupliquer en français**, à côté de la note, crée un prompt à vous avec le texte français, et les
noms et l’aide des champs en français ; les choix par lesquels le modèle répond restent en
anglais, pour que ses réponses se lisent comme celles du prompt par défaut. C’est désormais votre
prompt : il est envoyé en français, tel qu’il est écrit, et ne change pas avec la langue de
l’interface. Un prompt en français peut attirer les réponses d’un modèle vers le français :
vérifiez qu’elles restent dans la langue que vous avez demandée.

Les modèles spécialisés dans la lecture ou la parole (comme Tesseract, Mistral OCR ou Whisper) ne
prennent pas de prompt : l’étape le dit, et il n’y a rien à choisir.

Quand vous comparez des modèles (**Comparer avec un autre modèle**), ils suivent tous le même
prompt. **Choisir pour chaque modèle séparément** donne à chacun le sien, et **Choisir une
seule fois pour tous les modèles** revient à un seul.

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
traitement conservé écrit déjà des fichiers pour le même original, ou si vous avez vous-même un
fichier de ce nom, ceux du nouveau traitement portent aussi le nom de son modèle,
`lettre.lightonocr-3-1b.txt`, comme ceux d’une comparaison : rien n’est remplacé. Si ce nom est
pris lui aussi, par exemple par une comparaison antérieure des mêmes modèles, un numéro le
suit : `lettre.lightonocr-3-1b (2).txt`.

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
