---
title: Préparer vos fichiers
lede: Redressez et recadrez vos photos, nommez les feuillets, ou récupérez un volume numérisé auprès d’une bibliothèque, avant que la moindre page soit lue ou payée.
description: Tourner, recadrer et couper des photos de documents, écarter les doublons, nommer les feuillets et récupérer un volume numérisé par son manifeste IIIF.
---

[English](../prepare-files.md)

## Tourner ou recadrer une photo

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

## Nommer les pages d’un document de photos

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

## Un volume d’une bibliothèque numérique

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

Avec des photos, Kalamu les compare aussi entre elles sur votre ordinateur et vous prévient
quand deux semblent montrer la même page prise deux fois, ou quand l’une semble floue. Il les
montre côte à côte et propose la plus nette : rien n’est retiré sans votre choix, et le
fichier reste où il est. Une photo retirée revient avec **Annuler** dans le message qui le
dit, ou avec <kbd>Ctrl</kbd> <kbd>Z</kbd> (<kbd>⌘</kbd> <kbd>Z</kbd> sur un Mac) tant que le
message est affiché ; il reste affiché tant que le pointeur est dessus. Tous les messages qui
proposent **Annuler** font de même.

![Deux photographies qui semblent montrer la même page, côte à côte, avec le choix de celle à garder](../images/fr/photos-twice.png)
*La même page photographiée deux fois : Kalamu montre les deux et vous laisse en garder une, ou les deux.*
