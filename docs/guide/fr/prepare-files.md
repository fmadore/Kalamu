---
title: Préparer vos fichiers
lede: Redressez et recadrez vos photos, nommez les feuillets, ou récupérez un volume numérisé auprès d’une bibliothèque, avant que la moindre page soit lue ou payée.
description: Tourner, recadrer et couper des photos de documents, écarter les doublons, nommer les feuillets et récupérer un volume numérisé par son manifeste IIIF.
---

[English](../prepare-files.md)

Rien de ce qui suit n’est envoyé à un modèle ni facturé. Vos propres fichiers ne sont jamais modifiés.

## De bonnes images, de bons enregistrements

La plupart des erreurs de lecture viennent de l’image. Si vous pouvez encore choisir comment les pages
sont photographiées :

- une page par image, droite, à plat et entièrement dans le cadre, pas un livre ouvert ;
- une lumière uniforme, sans ombre ni reflet de flash ;
- 300 à 400 ppp, en couleur ou en niveaux de gris, surtout pour les encres pâlies et les manuscrits.

Pour les enregistrements : un micro près des personnes qui parlent, une pièce calme, et un fichier par
entretien.

Kalamu lit les PDF, les images (JPEG, PNG, TIFF, WebP, HEIC), les enregistrements, les vidéos et les
textes (TXT, Markdown, Word, LibreOffice, RTF, EPUB, pages web enregistrées en HTML, CSV). **Ajouter des fichiers** prend des fichiers un à un, et
**Ajouter un dossier** un dossier entier. Au-delà de 200 fichiers, la liste montre les 200 premiers, et
**Afficher 200 de plus** ajoute les suivants ; un fichier que Kalamu ne peut pas lire, ou dont il a quelque
chose à dire, est montré dès le début. Les fichiers de sous-titres (SRT, WebVTT)
[s’importent comme transcriptions](transcribe.md#importer-une-transcription).

Un fichier Word (`.docx`), LibreOffice (`.odt`) ou RTF (`.rtf`) est lu avec ses tableaux, ses zones de texte et ses
notes. `[^1]` se trouve là où le texte appelle une note, et les notes suivent le texte, celles de fin de
document numérotées à la suite de celles de bas de page. Ses images, les commentaires dans ses marges, ses
en-têtes et ses pieds de page ne sont pas lus ; sa ligne dit combien d’images et de commentaires il contient.
Pour une analyse qui regarde aussi les images, enregistrez le fichier en PDF et ajoutez celui-ci. Un ancien
`.doc` est lu une fois enregistré en `.docx`, `.odt` ou `.rtf`.

Un livre EPUB (`.epub`) est lu chapitre par chapitre, avec les titres de sa table des matières, ses tableaux
et ses notes, afin que les citations et résultats indiquent leur chapitre ; les livres protégés par DRM ne
peuvent pas être lus. Une page web enregistrée (`.html`, `.htm`) est lue pour son article principal, sans les
menus, colonnes latérales, bandeaux ni pieds de page. Pour les deux, les images sont comptées sur la ligne du
fichier et ne sont pas lues.

![L’écran Nouveau traitement, avec les fichiers, un modèle, un prompt et le coût estimé](../../store/screenshots/windows/fr/08-new-job.png)
*Nouveau traitement : les fichiers, le modèle, le prompt et ce que cela devrait coûter, avant tout envoi.*

## Ce que Kalamu vérifie pour vous

Avant tout envoi, Kalamu examine vos fichiers et dit ce qui pourrait gâcher la lecture :

- deux pages photographiées côte à côte, une résolution très faible, une page penchée ;
- une page couchée sur le côté. Les modèles la lisent mal, avec des mots qui paraissent justes : en
  anglais, *windshield* pour *windscreen*. [Redressez-la](#tourner-ou-recadrer-une-photo) avant de lancer
  le traitement ;
- un PDF qui contient déjà du texte : vous n’avez peut-être pas besoin de l’extraire ;
- pour une correction ou une traduction, une couche de texte illisible ;
- un fichier texte qui n’est pas en UTF-8, comme en enregistrent d’anciens programmes Windows. Kalamu le
  lit en Windows-1252, ce qui garde les accents du français, de l’allemand et des autres langues d’Europe
  occidentale. S’il est dans une autre langue, comme l’arabe ou le russe, enregistrez-le en UTF-8 et
  ajoutez-le de nouveau ;
- un enregistrement très faible (cochez **Égaliser le volume**), ou sans son.

Quand il le peut, l’avertissement propose le remède. Les photos sont aussi comparées entre elles. Quand
deux semblent montrer la même page, ou qu’une paraît floue, Kalamu les montre côte à côte et propose la
plus nette. Rien n’est écarté sans votre accord, et le fichier reste sur votre disque. **Annuler**, dans
le message qui le confirme, ramène une photo.

![Deux photographies qui semblent montrer la même page, côte à côte, avec le choix de celle à garder](../images/fr/photos-twice.png)
*La même page photographiée deux fois : Kalamu montre les deux et vous laisse en garder une, ou les deux.*

## Tourner ou recadrer une photo

Une photo prise en salle de lecture demande souvent un peu de préparation : une page prise de travers, la
table ou une main autour, un livre ouvert dont les deux pages ne se rejoignent pas au milieu. Chaque
image de Nouveau traitement a un bouton **Tourner ou recadrer…** sur sa ligne.

![La fenêtre Tourner ou recadrer sur une page numérisée, avec le cadre de recadrage, les bords grisés et la pliure en pointillé entre deux pages](../images/fr/prepare-photo.png)
*Tourner ou recadrer : tournez une page, ajustez la partie gardée ou placez la pliure entre deux pages sans toucher à la photo originale.*

| Choisissez | Pour |
| --- | --- |
| **Tourner à gauche**, **Tourner à droite** | Tourner la page d’un quart de tour |
| **Couper les bords** | Tracer un cadre autour de la partie à garder. Ce qui est coupé reste visible, en grisé |
| **Deux pages côte à côte** | Lire la photo comme deux pages. Faites glisser le trait en pointillé : **Où les deux pages se rejoignent** |
| **Faire de même pour les 3 autres photos** | Traiter tout le dossier de la même façon. Pour un document de plusieurs images, **Faire de même pour les pages** prend une suite de pages |
| **Faire de même pour les 2 autres photos couchées sur le côté** | Tourner celles-là de la même façon et laisser celles qui sont droites. Kalamu ne sait pas reconnaître une page à l’envers : regardez-les ensuite |
| **Comme sur la photo** | Remettre la page comme elle était |

**Garder** enregistre vos changements. Les flèches déplacent le cadre, et <kbd>Maj</kbd> avec les flèches
en change la taille.

Certains fichiers indiquent le sens de leur page : une photo prise avec un téléphone tenu de côté, ou un
TIFF que le scanner a marqué comme couché sur le côté. Kalamu les redresse de lui-même. Si le fichier se
trompe, tournez la page vous-même, et votre choix est gardé.

Kalamu ne peut pas encore tourner les pages d’un PDF. S’il en signale qui sont couchées sur le côté,
redressez-les dans un éditeur de PDF, puis ajoutez de nouveau le fichier. Une écriture qui va de haut en
bas, comme le chinois ou le japonais anciens, peut être prise pour une page couchée : laissez-la telle
quelle.

Kalamu garde la préparation avec la photo, pas avec le traitement : une photo ajoutée de nouveau plus tard
est lue de la même façon. Si vous changez la préparation d’une page, seule cette page est relue et
facturée de nouveau. Les fichiers ALTO et PAGE XML placent le texte sur la photo telle que vous l’avez
prise, et `provenance.json` indique ce qui a été fait à chaque page.

Les pages d’un PDF ne peuvent pas encore être préparées, seulement les images. Pour un livre ouvert
numérisé en PDF, cochez **Scinder les doubles pages** à côté du fichier. Depuis un terminal, `kalamu-cli`
tourne ou scinde [toutes les images d’un dossier](command-line-jobs.md#images-couchees-et-doubles-pages)
en une fois.

## Ne lire que certaines pages {#certaines-pages}

Un fichier peut contenir bien plus que ce qu’il vous faut : un chapitre d’un livre, la bibliographie d’une
thèse. Appuyez sur **Choisir les pages…** sur sa ligne, et saisissez les pages sous **Pages à lire**, sous la
forme `24-31, 60`. Les autres ne sont ni envoyées ni payées. Laissez le champ vide pour les lire toutes.

Les pages se comptent depuis le début du fichier, quel que soit le numéro imprimé dessus. Le bouton est là
quand la tâche lit un fichier page par page : pour en extraire le texte, le corriger ou le traduire, dresser sa
table des matières, ou lire un registre ou une [bibliographie](references.md). Une analyse qui lit un document
d’un seul tenant ne l’a pas.

## Nommer les pages d’un document de photos

Un dossier de photos peut être un seul document. Sous *Comment lire les images*, choisissez **Les pages
d’un seul document** : les images sont rangées selon les numéros de leurs noms, et vous déplacez une page
avec ses boutons ou en la faisant glisser.

Chaque page a un **Libellé**, pour le nom que le volume lui-même lui donne : *f. 12v*, *p. iii*, *pl. 4*.
Saisissez le premier et appuyez sur le bouton à côté (*Numéroter les pages après IMG_1.jpg à partir de
son libellé*). Kalamu compte à partir de là : recto puis verso pour des folios (*f. 12v*, *f. 13r*,
*f. 13v*), ou numéros de page, ou chiffres romains. Un libellé se corrige en le retapant.

Le libellé désigne alors la page partout : dans la relecture (*Page 3 · f. 12v*), dans les titres des
fichiers texte et Word, dans une colonne `page_label` des tableurs, et dans l’ALTO et le PAGE XML. Une page
sans libellé garde son numéro. Un libellé ne fait jamais relire une page.

## Un volume d’une bibliothèque numérique

Gallica, la Bodleian, l’Internet Archive et bien d’autres bibliothèques publient leurs volumes numérisés
sous une forme commune, IIIF. Vous pouvez en récupérer un sans télécharger ses pages une à une.

1. Sur la page du volume, cherchez son **manifeste IIIF**, souvent un lien près du logo IIIF, et copiez
   son adresse.
2. Dans Nouveau traitement, choisissez **Ajouter depuis une bibliothèque numérique (IIIF)**, collez
   l’adresse et appuyez sur **Lire l’adresse**. Une œuvre en plusieurs volumes montre d’abord ses
   volumes : choisissez-en un.
3. Lisez les droits, tels que la bibliothèque les énonce. Vous restez responsable de l’usage des images
   dans le respect de ses conditions.
4. Choisissez **Toutes les pages**, ou **Pages** de l’une à l’autre, et appuyez sur **Télécharger 12 pages** (le bouton
   donne le nombre).
5. Appuyez sur **Ajouter les 12 pages téléchargées**, et choisissez un dossier pour les résultats.

![Un registre de 1904 lu depuis son manifeste : les droits, la description proposée et les six pages à choisir](../images/fr/library.png)
*Les droits, la description que donne la bibliothèque et les pages à choisir, avant tout téléchargement.*

Les pages forment un seul document, qui porte le nom du volume. Elles sont téléchargées quelques-unes à la
fois, à environ 3 000 pixels sur leur grand côté, et gardées dans le dossier de données de Kalamu. Si vous
appuyez sur **Arrêter**, ou fermez Kalamu, les pages déjà téléchargées sont gardées, et télécharger le
volume à nouveau ne demande que le reste. Une page que la bibliothèque refuse est listée avec la raison.
Au-delà de 300 pages, le téléchargement attend que vous cochiez une confirmation.

Le nom que la bibliothèque donne à chaque page est affiché en grisé dans son champ **Libellé**. Il ne sert
que si vous appuyez sur **Reprendre les libellés de la bibliothèque** ou en saisissez un, car beaucoup de
bibliothèques donnent le même libellé à toute une suite de pages.

La bibliothèque voit l’adresse de votre ordinateur et les pages que vous récupérez, comme lorsque vous
visitez son site. Kalamu ne télécharge que depuis des adresses `https` sur internet, jamais depuis votre
ordinateur ni votre réseau local, quoi qu’indique un manifeste. `provenance.json` consigne l’adresse du
manifeste et l’origine de chaque page.
