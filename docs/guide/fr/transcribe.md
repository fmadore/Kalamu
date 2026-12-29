---
title: Transcrire des enregistrements et des vidéos
nav: Transcrire
lede: Qui parle, quand, et ce qui est dit, à partir d’un enregistrement, d’un fichier vidéo ou d’un lien YouTube.
description: Transcrire entretiens et vidéos avec locuteurs et horodatage, en ligne ou hors ligne, bien orthographier les noms, et lire une vidéo YouTube, son et image.
---

[English](../transcribe.md)

## Enregistrements et fichiers vidéo

**Transcrire un enregistrement** prend les enregistrements et les fichiers vidéo de votre ordinateur
(MP3, M4A, WAV, MP4, MOV, WebM, MKV, AVI, MPEG) et rend le texte avec les locuteurs et
l’horodatage. Les silences et la musique sont sautés. Le travail se fait en ligne, ou sur votre
ordinateur avec **Whisper**, **Cohere Transcribe 2**, **GigaAM** ou, pour les langues d’Afrique de
l’Ouest, **Omnilingual ASR** ; téléchargez aussi **Identification des locuteurs**, et tous les quatre
sauront distinguer qui parle.
[Travailler hors ligne](offline.md#les-langues-des-modèles-de-transcription) dit quelles langues connaît chacun.
Cherchez dans Nouveau traitement une langue que le modèle choisi ne connaît pas, et ceux qui la connaissent
vous sont nommés.

Pendant la relecture, le lecteur suit le texte : choisissez une ligne pour l’écouter. Sous
**Locuteurs**, au bas de la transcription, donnez à chacun son vrai nom, une seule fois pour tout
l’enregistrement.

![Une transcription avec les locuteurs et l’horodatage, à côté du lecteur audio](../../store/screenshots/windows/fr/06-transcript.png)
*Une transcription : les locuteurs, l’horodatage, et l’enregistrement à écouter pendant la vérification.*

Trois modèles en ligne sont faits seulement pour la parole :

| Modèle | Locuteurs | Horodatage | Facturé |
| --- | --- | --- | --- |
| **Gemini Transcribe 1** (Google) | Oui | Oui | Aux jetons lus et écrits |
| **Voxtral** (Mistral) | Oui | Oui | À la minute |
| **GPT Transcribe** (OpenAI) | Non | Non, donc sans sous-titres | À la minute |

Ils ne prennent pas de prompt : une simple transcription n’en demande pas. Quand vous les laissez
détecter la langue, Gemini Transcribe 1 et Voxtral indiquent laquelle ils ont reconnue. Quand vous
choisissez une langue pour Gemini Transcribe 1, Kalamu envoie toutes ses variantes régionales, par
exemple le français de France et du Canada.

Les modèles généraux de Gemini, comme Gemini Helium, transcrivent aussi, et suivent un
[prompt](prompts.md) que vous pouvez lire et modifier : **Entretien ou enregistrement, transcrit**
note ce qui est dit mot pour mot, dans les langues parlées.

## Noms et mots à orthographier

Un modèle écrit un nom qu’il n’a jamais vu comme il l’entend. Avec Whisper, Gemini Transcribe 1, GPT
Transcribe ou Voxtral, Nouveau traitement propose **Noms et mots à orthographier** : personnes, lieux
et termes tels que vous les écrivez, un par ligne, ou **Ajouter les noms du dictionnaire de ce
projet**. Ce sont des indications. Le modèle n’écrit un nom que s’il l’entend.

Whisper lit votre liste sur votre ordinateur. Les autres la reçoivent avec l’enregistrement : Gemini
Transcribe 1 jusqu’à 1 000 termes, Voxtral les 6 000 premiers caractères environ, GPT Transcribe
avec chaque partie de l’enregistrement.

## Longs enregistrements

Un long enregistrement est coupé aux pauses, envoyé en parties, puis réuni en une seule
transcription. Nouveau traitement compte les parties avant le lancement (*Coupé aux pauses en 4
segments d’environ 12 min*).

- Une partie dure 20 minutes au plus, ou moins quand un modèle le demande : 12 minutes avec Gemini
  Transcribe 1, qui n’identifie les locuteurs que sur 15 minutes au plus et peut laisser de côté des
  minutes entières d’une partie plus longue.
- **Les locuteurs peuvent changer de nom d’une partie à l’autre.** La personne appelée *Speaker 1*
  au début peut devenir *Speaker 2* plus loin. Donner les vrais noms dans la relecture règle la
  question.

Kalamu vous prévient quand une réponse paraît fautive. Si un modèle devait identifier les locuteurs
et n’en rend aucun, s’il ne rend aucun texte, ou si ses horodatages ne correspondent pas à
l’enregistrement, la relecture le signale au-dessus de la transcription, laissée telle que le modèle
l’a écrite. Une réponse qui se répète en boucle est refusée et demandée de nouveau.

Il vous dit aussi où une transcription n’a aucun mot pendant une minute ou plus, quel que soit le
modèle. L’enregistrement est peut-être silencieux à cet endroit, ou le modèle a laissé de côté ce qui
s’y dit : appuyez sur la ligne d’avant, et écoutez.

## Corriger une transcription {#corriger-une-transcription}

Cliquez sur **Corriger** et changez les mots. Chaque ligne garde son horodatage et son locuteur : les
sous-titres, les tableaux et la traduction suivent donc votre texte.

- **Une phrase que le modèle a manquée** se tape à l’endroit où elle est dite, seule sur sa ligne.
  Commencez-la par le nom du locuteur et deux points.
- **Pour couper une ligne en deux**, laissez une ligne vide à l’intérieur.
- **Réécoutez un long passage que vous avez retapé.** Ses heures sont réparties également sur vos mots :
  elles sont proches, mais pas exactes.
- **Quand il reste peu de ce que le modèle a écrit dans une partie**, rien ne dit quand vos mots sont
  prononcés. La relecture vous le signale au-dessus du texte, et cette partie ne peut pas devenir des
  sous-titres. Choisissez **Annuler**, ou commencez chaque paragraphe par son heure, comptée depuis le
  début de la partie, comme dans `[00:01:30]`.

## Importer une transcription déjà faite {#importer-une-transcription}

Un fichier de sous-titres (SRT ou WebVTT) venu de Live Translation, d’un centre d’archives ou d’un collègue
contient déjà une transcription et son horodatage. Kalamu le prend tel quel : vous pouvez la corriger, la
traduire, l’analyser et la citer sans transcrire de nouveau l’enregistrement. Aucun modèle ne lit le
fichier, rien n’est envoyé et cela ne coûte rien.

1. Choisissez **Importer une transcription…**, dans **Nouveau traitement** sous **Transcrire un
   enregistrement**, ou dans un projet sous **Ajouter**. Vous pouvez aussi déposer les fichiers sur la
   fenêtre.
2. Vérifiez ce que Kalamu a trouvé : les premiers et les derniers sous-titres, qui parle, et ce qui est
   inhabituel. Sous **Locuteurs**, décochez un nom qui n’en est pas un.
3. Si vous avez l’enregistrement, choisissez **Associer un enregistrement…**. Celui qui porte le même nom
   dans le même dossier est trouvé pour vous. Il reste où il est et n’est pas envoyé.
4. Choisissez **Importer la transcription**.

La transcription est alors un traitement terminé. Sur sa page, **Utiliser ce texte dans un nouveau
traitement** la traduit, la corrige ou l’analyse. Seul le texte est envoyé, jamais l’enregistrement, et
vous voyez d’abord ce que cela coûte.

- **Gardez un paragraphe par sous-titre quand vous corrigez**, avec une ligne vide entre eux : c’est ainsi
  que chacun garde son horodatage. Si vous en réunissez ou en coupez, la relecture signale que leur
  horodatage est perdu. Choisissez **Annuler**, ou rétablissez les paragraphes.
- **Vous pouvez associer l’enregistrement plus tard**, sur la page du traitement. D’ici là, la relecture n’a
  pas de lecteur audio. Kalamu vous prévient quand un enregistrement est trop court ou trop long pour la
  transcription, et ne déplace jamais l’horodatage pour l’y ajuster.
- **Un fichier dont un sous-titre est abîmé est laissé de côté.** La fenêtre donne son numéro et sa ligne :
  corrigez-le dans un éditeur de texte, puis ajoutez de nouveau le fichier.
- **Les italiques, les couleurs, la place à l’écran et les commentaires ne sont pas gardés.** La fenêtre le
  signale quand un fichier en contient. Votre fichier n’est jamais modifié : exportée en SRT à côté de lui,
  la transcription s’appelle `entretien.kalamu.srt`.

## Dans une autre langue

Il y a trois façons d’obtenir une transcription dans une autre langue que celle qui est parlée :

- **Transcrire, vérifier, puis traduire.** C’est la plus sûre, car vous corrigez d’abord la
  transcription. Choisissez **Utiliser ce texte dans un nouveau traitement**, puis **Le traduire**.
  La traduction garde les locuteurs et l’horodatage ligne par ligne : elle peut donc aussi devenir
  des sous-titres.
- **En une fois, en ligne.** Avec l’un des modèles généraux de Gemini, le prompt **Entretien ou
  enregistrement, traduit en anglais** rend tout ce qui est dit en anglais, avec locuteurs et
  horodatage. Pour une autre langue, dupliquez le prompt et changez la langue qu’il nomme.
- **En une fois, sur votre ordinateur.** Avec Whisper Large v3, Small ou Base, cochez **L’écrire en
  anglais**.

Dans les deux derniers cas, les paroles prononcées ne sont pas notées : vérifiez la traduction à
l’écoute.

## Vidéos YouTube

**Lire une vidéo YouTube** prend les liens de vidéos publiques et les lit avec Gemini, son et
image. Sous les liens, **Ce que vous demandez à la vidéo** propose cinq choix :

- **Transcription** : ce qui est dit, avec horodatage et intervenants, comme pour un
  enregistrement.
- **Transcription avec notes visuelles** : la transcription, avec des notes horodatées de ce qui
  se voit (texte à l’écran, diapositives, changement de scène, document montré), chacune sur une
  ligne à elle qui commence par `[Visual: …]`. Les fichiers de sous-titres (SRT et VTT) laissent
  les notes de côté ; les autres formats les gardent.
- **Description visuelle** : ce que montre la vidéo, scène par scène, horodaté, avec le texte à
  l’écran et les personnes, lieux et organisations nommés. Utile quand l’image est la source :
  images avec peu de paroles, cérémonie, démonstration.
- **Résumé** : ce qui est dit et montré, ses grandes parties horodatées, pour vérifier chaque
  point dans la vidéo.
- **Questions fermées** : un jeu de questions de [Décision rapide](quick-decision.md), posé avec
  Gemini Decision 2, qui répond par des probabilités et non par un texte libre.

La description et le résumé sont des analyses : leurs réponses viennent en champs, relus et
exportés comme toute analyse. Chaque choix part d’un prompt prêt à l’emploi, que vous pouvez changer
comme les autres. Quoi que vous demandiez, la barre latérale et **Tous les traitements** listent le
traitement sous le nom **Lire une vidéo YouTube**, avec une caméra.

Quoi que vous demandiez, Google lit lui-même la vidéo à partir de son lien, en un seul appel. Rien
n’est téléchargé sur votre ordinateur, et la vidéo est facturée selon sa durée. La lecture de liens
YouTube est une fonction en préversion de Gemini, et convient aux vidéos de deux heures environ au
plus. Un résumé fait à partir d’une transcription, dans une chaîne de traitement de deux étapes,
coûte moins cher mais ne voit que les paroles.

Dans la relecture, la vidéo se lit depuis YouTube à côté de sa transcription. Sur macOS et Linux, où
le lecteur de YouTube ne lit pas les vidéos dans Kalamu, **Ouvrir sur YouTube** l’ouvre dans votre
navigateur, et un clic sur une ligne l’ouvre à ce moment.
