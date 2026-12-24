---
title: Vérifier les résultats
lede: C’est dans la relecture que Kalamu montre tout son intérêt. Chaque résultat est placé à côté de sa source, vos corrections n’effacent jamais ce que le modèle a écrit, et deux modèles confrontés l’un à l’autre vous montrent où regarder.
description: Vérifier une transcription par IA face au scan ou à l’enregistrement, comparer deux modèles ligne à ligne, corriger sur place et mesurer le taux d’erreur.
---

[English](../review.md)

## La relecture, côte à côte

Ouvrez n’importe quel traitement pour le relire. La source est à gauche : le scan sur un fond
sombre, ou le lecteur pour un enregistrement. Le texte est à droite.

Dans une fenêtre étroite, le résultat s’affiche en premier. Choisissez **Source** pour voir
le scan ou le lecteur, **Texte** pour revenir à la transcription ou au texte extrait, ou
**Vue partagée** pour voir les deux. Pour les autres tâches, le bouton indique ce que vous
relisez, par exemple **Réponses**. Lors d’une comparaison, **Texte comparé** affiche l’autre
lecture. Vous pouvez consulter la source en pleine correction et retrouver votre brouillon.
Changer de vue n’envoie rien à un modèle et ne coûte rien.

Sur un petit écran, la barre latérale se replie pendant la relecture. Vous pouvez la rouvrir
avec <kbd>Ctrl</kbd> <kbd>B</kbd> (<kbd>⌘</kbd> <kbd>B</kbd> sur Mac). Si la fenêtre est
peu haute, les numéros de page et les coches remplacent les vignettes et les commandes de
zoom passent sous le scan.

Si une chaîne attend votre accord, dépliez l’étape au-dessus de la source pour lire la suite
prévue. **Marquer comme relu** concerne la page ou la partie affichée. **Continuer** autorise
la chaîne à poursuivre le travail avec les résultats tels que vous les avez laissés. L’étape
suivante peut envoyer des données à son fournisseur et entraîner des frais. Cliquez sur
**Voir la chaîne** pour vérifier les étapes avant de continuer.

- **Passez d’une page à l’autre** avec <kbd>Pg suiv</kbd> et <kbd>Pg préc</kbd>, ou avec la
  liste des pages.
- **Zoomez** sur le scan autour du pointeur, et faites-le glisser pour le déplacer. <kbd>Ctrl</kbd>
  <kbd>0</kbd> (<kbd>⌘</kbd> <kbd>0</kbd> sur un Mac) ou **Ajuster à la largeur** remet la page à
  la largeur du volet.
- **Cherchez** dans tout le document avec <kbd>Ctrl</kbd> <kbd>F</kbd> (<kbd>⌘</kbd> <kbd>F</kbd>
  sur un Mac).
- **Copier le texte**, le bouton aux deux feuilles à côté de la recherche, copie le texte affiché
  en texte brut, avec vos corrections et les noms donnés aux locuteurs, tel que l’écrit le
  fichier `.txt` du traitement. La petite flèche à côté propose **Copier le texte affiché** et
  **Copier le texte de tout le document**, toutes les pages dans l’ordre, séparées comme dans le
  fichier `.txt` (`--- Page 2 ---`). Le texte va seulement dans le presse-papiers. Rien n’est
  envoyé et cela ne coûte rien. La relecture d’une analyse ou d’une table des matières n’a pas de
  texte de page, ni ce bouton.
- Quand le modèle a situé son texte sur la page (Tesseract, Mistral OCR, LightOnOCR-3, Soma-1X Lite), vous
  pouvez afficher les zones sur le scan et en choisir une pour retrouver ses mots dans le texte.
  À la largeur du panneau, ce sont des blocs ; au-delà d’un zoom de 175 %, des lignes, et
  au-delà de 350 %, des mots. Là où Mistral OCR, LightOnOCR-3 ou Soma-1X Lite a placé un bloc d’un seul tenant,
  Kalamu estime ses lignes et ses mots et les dessine en pointillés.
- Un titre qu’un modèle a écrit comme un titre Markdown (Mistral OCR écrit « # The Daily
  Nebraskan ») s’affiche en gras sans son `#`, et les mots qu’il a écrits entre des marques
  d’emphase, en italique ou en gras sans leurs marques (LightOnOCR-3 écrit
  « \*Dakar, le 3 mai 1957\* » pour une date en italique). Un astérisque ou un tiret bas qui
  fait partie de la page, comme un appel de note, reste tel qu’il est écrit. Le texte, les
  fichiers et **Corriger** gardent ces marques, sauf le fichier Word, qui met ces mots en
  italique ou en gras comme la relecture.

Tous les raccourcis sont listés dans le **Glossaire**, sous *Clavier*, tels qu’ils s’écrivent
sur votre système.

**Une fenêtre plus étroite.** La barre du haut tient sur une ligne : d’abord le raccourci à côté
de **Marquer comme relu** disparaît, puis **Comparer** et **Corriger** ne montrent plus que leur
icône, et leur nom s’affiche quand vous pointez dessus. Plus étroite encore, le nom du traitement et
celui du fichier prennent une ligne à eux.

**Un texte plus grand.** <kbd>Ctrl</kbd> <kbd>+</kbd> et <kbd>Ctrl</kbd> <kbd>−</kbd>
(<kbd>⌘</kbd> <kbd>+</kbd> et <kbd>⌘</kbd> <kbd>−</kbd> sur un Mac) agrandissent ou réduisent
toute l’interface, de 80 % à 150 %, et <kbd>Ctrl</kbd> <kbd>0</kbd> (<kbd>⌘</kbd> <kbd>0</kbd>
sur un Mac) revient à 100 % ; en relecture d’un scan, ces touches agrandissent ou réduisent plutôt
le scan. Le texte que vous vérifiez a sa propre taille, en plus de celle-ci : **Paramètres ›
Général › Apparence et langue**, *Taille du texte relu*. Les deux sont gardées sur cet ordinateur.
Rien n’est envoyé et cela ne coûte rien.

## Corriger le texte

Corrigez le texte directement, puis cliquez sur **Enregistrer la correction** (<kbd>Ctrl</kbd> <kbd>Entrée</kbd>,
<kbd>⌘</kbd> <kbd>Entrée</kbd> sur un Mac), ce qui marque aussi la page comme relue ; **Abandonner les
modifications** la laisse telle qu’elle était. Les deux restent au pied du texte pendant que
vous le faites défiler, quelle que soit la longueur de la page. Trois choses en découlent :

- le texte du modèle est **gardé tel quel** en dessous, et vous pouvez toujours le revoir ;
- les exports utilisent votre texte corrigé et indiquent qu’il a été corrigé ;
- tout ce qui a été tiré de ce texte (une analyse, une traduction) sait si vous l’avez corrigé
  après coup, et le signale.

Une correction non enregistrée n’est jamais perdue sans que vous l’ayez voulu. Si vous changez de
page, quittez la relecture, fermez la fenêtre ou quittez Kalamu, l’application demande d’abord
s’il faut l’abandonner : **Abandonner les modifications** continue, **Continuer à modifier** garde
votre correction. Sur un Mac, le bouton rouge ne fait que masquer la fenêtre : il ne demande
rien ; <kbd>⌘</kbd> <kbd>Q</kbd>, si.

**Marquer comme relu** indique à Kalamu, et plus tard à vous-même, qu’une page a été vérifiée
par une personne. Un projet compte les pages relues, et sa liste de
[ce qu’il faut vérifier](projects.md#ce-quil-faut-verifier) s’appuie sur elles.

## Comparer des modèles {#comparer-des-modeles}

Pour repérer rapidement les erreurs, faites lire les mêmes pages par deux modèles et
concentrez-vous sur leurs divergences. Quand deux lectures indépendantes concordent, elles sont
en général justes ; quand elles diffèrent, l’une des deux au moins se trompe.

1. Dans **Nouveau traitement**, choisissez **Comparer avec un autre modèle** et ajoutez un
   second modèle (d’un autre fournisseur si possible : leurs erreurs se ressemblent moins).
2. Dans la relecture, les différences sont surlignées. Pointez-en une pour voir la lecture de
   chaque modèle ; choisissez la bonne avec **Mettre dans le texte**, ou tapez la vôtre.
3. Passez d’une différence à la suivante au clavier, page après page.

Avec **Comparer**, le texte de l’autre modèle s’ouvre à côté du vôtre, sous le titre **Texte
comparé**. Un clic droit dans ce volet (Contrôle-clic sur un Mac, ou la touche de menu sous
Windows et Linux) permet de **Copier** les mots sélectionnés, de **Copier tout le texte comparé** et, sur
une différence surlignée, de **Mettre dans le texte** ou d’**Afficher les versions à cet
endroit**.

Une fois quelques pages corrigées, Kalamu affiche aussi le **taux d’erreur** de chaque modèle
par rapport à votre texte corrigé. C’est une base honnête pour choisir le modèle du reste de la
collection : il est mesuré sur vos documents, pas sur le banc d’essai de quelqu’un d’autre.

> **Une mise en garde.** Deux modèles peuvent faire la même erreur, surtout sur un mot effacé
> ou un nom peu courant. Leur accord diminue le risque ; il ne remplace pas la lecture de
> quelques pages par vous-même.

### Comparer un traitement terminé avec un autre modèle {#comparer-un-traitement-termine}

Quelques mois plus tard, un modèle plus récent, ou le même modèle avec plus de réflexion, lira
peut-être mieux vos documents. Vous pouvez le vérifier sur les pages que vous avez déjà
corrigées, sans les corriger de nouveau.

1. Sur la page d’un traitement terminé, choisissez **Comparer avec un autre modèle** en haut. La
   page d’un essai propose la même chose dans son bandeau, et un projet la propose pour une
   sélection de documents (voir [Projets](projects.md#documents-et-collections)). Le menu d’un
   traitement la propose aussi, dans la barre latérale et dans **Tous les traitements** : faites
   un clic droit sur le traitement (Contrôle-clic sur un Mac, ou la touche de menu sous Windows et Linux)
   ou utilisez son bouton ⋯, puis choisissez **Comparer avec un autre modèle**.
2. Choisissez le modèle. Pour comparer un modèle avec lui-même autrement réglé, choisissez le
   même modèle, puis ouvrez **Autres réglages** et changez son **Prompt** ou sa **Réflexion**.
   Le même modèle avec le même prompt et les mêmes réglages est refusé : il serait comparé à
   lui-même.
3. Quand le traitement a plusieurs documents, choisissez **Seulement les documents corrigés ou
   relus** (le choix par défaut quand il y en a) ou **Tous les documents**. Le nombre de chacun
   est entre parenthèses.
4. Avant **Lancer**, la fenêtre dit par rapport à quoi la comparaison est évaluée, ce que coûte
   le nouveau modèle, et que les résultats du modèle précédent ne coûtent rien. **Lancer** crée
   la comparaison, la démarre et ouvre sa page.

Ce qui est envoyé et ce que cela coûte : seul le nouveau modèle reçoit les documents choisis,
et seul lui est payé. Les pages du modèle précédent viennent de ce que Kalamu a conservé, sans
frais, même quand ce modèle n’est plus proposé par son fournisseur ; la fenêtre le dit alors.
Si Kalamu ne conserve plus certaines des pages précédentes (le cache a été vidé), la fenêtre dit
combien : elles sont lues de nouveau avec le modèle précédent et payées en plus du prix
affiché, et un modèle qui n’est plus proposé les laisse non lues.

La comparaison est évaluée par rapport aux pages que vous aviez corrigées ou marquées comme
relues dans le traitement précédent, telles qu’elles étaient quand vous l’avez lancée. Sa page
le dit : *Évalué par rapport au texte que vous avez corrigé ou marqué comme relu dans « … », tel
qu’il était le …*, avec le nombre de pages et de documents, le nom du traitement précédent
étant un lien vers sa page. Une correction faite ensuite, dans l’un ou l’autre traitement, ne
change pas cette référence ; supprimer le traitement précédent ne la retire pas (la ligne dit
alors *dans un traitement supprimé depuis*). Un modèle qui a découpé un document autrement (un
enregistrement coupé à d’autres moments, par exemple) est évalué sur le document entier, et les
pages qui n’ont pas pu être évaluées sont comptées sous son taux. Quand rien n’a été corrigé ni
marqué comme relu, la fenêtre dit qu’il y aura des différences, mais pas de taux d’erreur.

Depuis un terminal, `kalamu-cli compare` fait la même comparaison et affiche ses taux d’erreur,
l’accord et les différences : voyez [Comparer des modèles](command-line-jobs.md#comparer).

## Vérifier une analyse {#verifier-une-analyse}

Une analyse se relit champ par champ, à côté de son document. Corrigez une réponse ; pour une
liste de noms, renommez ou retirez un nom depuis son menu (un clic, <kbd>Entrée</kbd>, ou un
clic droit sur le nom, ou Contrôle-clic sur un Mac). Chaque réponse s’accompagne de la justification du modèle : elle vous
aide à juger, mais ce n’est pas une preuve. Revenez au texte.

Pour ajouter un nom, un mot-clé ou un thème que le modèle a oublié, utilisez **Ajouter** au bout
de la liste. Ce que vous ajoutez ou renommez est souligné pour montrer que cela vient de vous,
et passe dans les exports, le dictionnaire et la recherche.

Dans l’analyse d’un entretien, chaque citation reprend les mots mêmes de la transcription :
Kalamu cherche chacune dans le texte (sur une prise de parole ou un bref échange entre prises
adjacentes) et laisse de côté celles qu’il ne retrouve pas. Pour
ajouter une citation que le modèle a manquée, sélectionnez le passage dans la transcription
(dans une prise de parole ou jusqu’à six prises adjacentes),
faites un clic droit (Contrôle-clic sur un Mac) et choisissez **Ajouter comme citation** (dans
un thème existant) ou **Nouvelle entrée avec ce passage…**. Vous pouvez aussi créer une entrée
sans sélection avec **Ajouter une entrée** sous les cartes. Dans **Locuteurs**, vous pouvez
associer un rôle (**Enquêteur / Enquêtrice**, **Interlocuteur / Interlocutrice**,
**Interprète**, **Autre participant**) à chaque personne nommée pour guider les analyses. Ce qui
vient de vous est indiqué **Ajoutée par vous**, à l’écran et dans tous les exports. Un entretien très long
est lu en plusieurs morceaux, puis le tout est rassemblé : si un morceau n’a pas pu être lu,
l’écran dit quelles minutes manquent et propose **Le relire**.

## Vos propres zones sur un scan

Avec **Afficher les zones de texte** (ou **Afficher les zones**, sur une page où le modèle n’en
a placé aucune), vous pouvez aussi marquer vous-même des parties de la page, pour noter ce qui
s’y trouve ou les faire relire. Rien de tout cela n’apparaît tant que les zones ne sont pas
affichées.

- **Tracer une zone**, puis faites glisser sur la page pour tracer un cadre. Un second appui
  place un cadre au milieu de la page, que les flèches déplacent ; <kbd>Échap</kbd> annule.
- **Déplacer ou changer la taille** d’un cadre en faisant glisser le cadre, ses coins ou ses
  côtés. Au clavier, les flèches le déplacent, avec <kbd>Maj</kbd> (<kbd>⇧</kbd> sur un Mac) elles
  changent sa taille, <kbd>Entrée</kbd> enregistre.
- Saisissez si vous le voulez un texte dans **Ce qui est écrit ici (facultatif)**, ou cliquez sur
  **Supprimer** pour retirer la zone.
- Un clic droit sur une zone (Contrôle-clic sur un Mac ; sous Windows et Linux, la touche de menu ou
  <kbd>Maj</kbd> <kbd>F10</kbd> fonctionnent aussi) propose les mêmes actions que son panneau,
  ainsi que **Copier son texte**.
- Quand le panneau cache ce que vous lisez, faites-le glisser vers le haut ou le bas par sa
  poignée (**Déplacer ce panneau**) ou ses parties vides ; depuis la poignée, les flèches le
  déplacent, et un double-clic le remet en place.
- Un cadre tracé par le modèle peut lui aussi être déplacé ou redimensionné. Son propre cadre
  est conservé, et **Remettre le cadre du modèle** le rétablit.

![Une page de journal avec les zones de texte du modèle dessinées, et une zone tracée sur un titre](../images/fr/region.png)
*Afficher les zones de texte : les blocs trouvés par le modèle, et une zone à vous sur un titre.*

![Une zone tracée sur un titre, son panneau en dessous avec Ce qui est écrit ici (facultatif) et Relire cette zone](../images/fr/region-panel.png)
*Une zone à vous, avec son panneau : ce qui y est écrit, la déplacer, la supprimer ou la faire relire.*

**Relire cette zone…** découpe cette partie de la page dans l’original et l’envoie seule, sous
forme d’image, au modèle que vous choisissez ; rien d’autre du document n’est envoyé. Kalamu
indique d’abord ce que cela devrait coûter, ou que c’est gratuit avec un modèle sur votre
ordinateur. La réponse est une proposition : **En faire le texte de cette zone**, **Remplacer
ces mots dans le texte de la page**, **Modifier d’abord**, ou **Écarter**. Les exports ALTO,
PAGE XML et PDF interrogeable reprennent vos zones. Un cadre du modèle que vous avez déplacé ou
redimensionné y est écrit là où vous l’avez mis, avec ses mots. Une zone à vous qui contient du
texte l’emporte sur les mots que le modèle a lus en dessous : ces exports les laissent de côté,
pour que le texte de la page n’y figure pas deux fois. Kalamu conserve quant à lui les mots et
les cadres du modèle tels qu’ils ont été lus.

## Faire corriger un passage par un modèle

Quand quelques lignes sont mal lues et que le reste est bon, sélectionnez-les dans le texte et
faites un clic droit (Contrôle-clic sur un Mac) pour choisir **Corriger ce passage avec un
modèle…**, ou utilisez **Corriger avec un modèle…**, qui apparaît dès qu’il y a une sélection. Choisissez un modèle et un prompt de correction : **Document manuscrit** est
proposé d’abord pour une page lue avec le prompt des manuscrits, **Document imprimé ou
journal** sinon. Kalamu vous dit ce qui sera envoyé
(le passage et un peu du texte qui l’entoure) et ce que cela devrait coûter. La réponse du
modèle est une proposition, montrée face à votre sélection : acceptez-la, modifiez-la d’abord,
ou écartez-la. L’accepter l’enregistre comme votre correction, que vous pouvez annuler ; rien ne
change tout seul.

## Ce qui peut mal tourner, et comment Kalamu vous le dit

- **Une page a échoué** (le fournisseur l’a refusée, ou la connexion a été coupée) : elle est
  signalée, avec la raison dans la langue de l’interface, et **Relancer les pages en échec** ne
  refait que les pages en échec. Les fichiers écrits et `provenance.json` gardent la raison en
  anglais, quelle que soit la langue de l’interface, et une page en échec sous une version
  antérieure de Kalamu la montre aussi en anglais.
- **Une réponse a été tronquée** parce qu’elle a atteint la longueur maximale que le modèle peut
  écrire : la page l’indique. Envoyez moins de pages à la fois, ou prenez un modèle qui écrit
  des réponses plus longues.
- **Un modèle a écrit un texte qui n’est pas sur la page.** Rien ne peut le repérer
  automatiquement, et c’est justement pour cela que la relecture existe. Les petits modèles hors
  ligne le font plus souvent que les grands modèles en ligne.
- **Un contenu inapproprié** peut être signalé depuis la relecture avec **Signaler un problème**.
