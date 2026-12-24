---
title: Transcrire des enregistrements et des vidéos
nav: Transcrire
lede: Qui parle, quand, et ce qui est dit, à partir d’un enregistrement, d’un fichier vidéo ou d’un lien YouTube.
description: Transcrire entretiens et vidéos avec locuteurs et horodatage, en ligne ou hors ligne, bien orthographier les noms, et lire une vidéo YouTube, son et image.
---

[English](../transcribe.md)

## Transcrire un enregistrement ou une vidéo

**Transcrire un enregistrement** prend les enregistrements et les fichiers vidéo de votre
ordinateur (MP3, M4A, WAV, MP4, MOV, WebM, MKV, AVI, MPEG) et rend le texte avec les locuteurs et l’horodatage. La
transcription se fait en ligne, ou hors ligne avec **Whisper**, **Cohere Transcribe 2** ou **GigaAM** (tous
trois compatibles avec l’**Identification des locuteurs** hors ligne), en sautant les silences et la
musique. Pendant la relecture, le lecteur suit le texte : choisissez une ligne pour l’écouter.
Vous pouvez donner leur vrai nom aux locuteurs, une seule fois pour tout l’enregistrement, sous
**Locuteurs**, sous la transcription dans sa relecture.

Avec Whisper, Gemini Transcribe 1, GPT Transcribe d’OpenAI ou Voxtral de Mistral, Nouveau
traitement propose **Noms et mots à orthographier** : personnes, lieux et termes tels que vous
les écrivez, un par ligne, ou **Ajouter les noms du dictionnaire de ce projet**. Whisper les lit
sur votre ordinateur ; Gemini Transcribe 1 reçoit jusqu’à 1 000 termes sur les serveurs de Google
comme vocabulaire personnalisé, GPT Transcribe les reçoit avec chaque partie de l’enregistrement
sur les serveurs d’OpenAI comme mots à reconnaître, et Voxtral sur ceux de Mistral (les 6 000
premiers caractères environ). Ce sont des indications : le modèle n’écrit un nom que s’il
l’entend. Ni Gemini Transcribe 1, ni GPT Transcribe ni Voxtral ne prennent de prompt (un texte
brut n’en demande pas) ; GPT Transcribe et Voxtral sont facturés à la minute d’enregistrement,
et Gemini Transcribe 1 aux jetons lus et écrits. Quand ils détectent la langue eux-mêmes, Gemini
Transcribe 1 et Voxtral indiquent laquelle ils ont reconnue.

GPT Transcribe rend le texte sans horodatage : Nouveau traitement laisse alors **Horodatage**
décoché et indique *Ce modèle ne sait pas donner l’horodatage*, et ses transcriptions ne peuvent
pas être exportées en sous-titres.

Un long enregistrement est envoyé en parties coupées aux pauses, puis réunies en une seule
transcription : des parties de 20 minutes au plus, ou moins quand un modèle en prend moins
(12 minutes avec Gemini Transcribe 1, qui n’identifie les locuteurs que sur 15 minutes au plus).
Les locuteurs peuvent changer de nom d’une partie à l’autre. Avec **Identifier les locuteurs**
décoché, Gemini Transcribe 1 reçoit une heure à la fois : moins de raccords, au même prix,
puisqu’il est facturé selon ce qu’il lit et écrit (les segments de plus de 15 minutes passent
temporairement par l’API Fichiers de Google et sont supprimés dès la réponse reçue). Lorsque
vous choisissez une langue pour Gemini Transcribe 1, Kalamu envoie toutes ses variantes
régionales (par exemple le français de France et du Canada). Si une transcription en ligne ou sur
serveur personnel ne renvoie aucun locuteur alors qu’**Identifier les locuteurs** est coché, ne
renvoie aucun texte ou donne des horodatages incohérents, la relecture (et `kalamu-cli`) affiche
un avertissement sans modifier la réponse du modèle ; les réponses bloquées en boucle répétitive
sont rejetées et relancées automatiquement. Nouveau traitement compte les parties avec le
modèle et les réglages choisis : dans son schéma (*Coupé aux pauses en 3 segments d’environ
60 min*) et, sous un enregistrement de plus de deux heures, dans la note *Enregistrement long
(…) : il sera envoyé en 3 segments*.

**Lire une vidéo YouTube** prend les liens de vidéos publiques et les lit avec Gemini, son et
image. Sous les liens, **Ce que vous demandez à la vidéo** propose cinq choix :

- **Transcription** : ce qui est dit, avec horodatage et intervenants, comme pour un
  enregistrement.
- **Transcription avec notes visuelles** : la transcription, avec des notes horodatées de ce qui
  se voit (texte à l’écran, diapositives, changement de scène, document montré), chacune sur une
  ligne à elle qui commence par `[Visual: …]`. Les fichiers de sous-titres (SRT et VTT) laissent
  les notes de côté ; les autres formats les gardent.
- **Description visuelle** : ce que montre la vidéo, scène par scène, horodaté, avec le texte à
  l’écran et les personnes, lieux et organisations nommés. Utile quand l’image est la source :
  images avec peu de paroles, cérémonie, démonstration.
- **Résumé** : ce qui est dit et montré, ses grandes parties horodatées, pour vérifier chaque
  point dans la vidéo.
- **Questions fermées** : poser à la vidéo un jeu de questions de
  [décision rapide](quick-decision.md) avec Gemini Decision 2 et obtenir des probabilités plutôt
  qu’un texte libre.

La description et le résumé sont des analyses : leurs réponses viennent en champs, relus et
exportés comme toute analyse. Chaque choix part d’un prompt prêt à l’emploi (*Transcription avec
notes visuelles*, *Description visuelle, scène par scène*, *Résumé de vidéo, avec ses grandes
parties*), que vous pouvez changer comme les autres.

Quoi que vous demandiez, Google lit lui-même la vidéo à partir de son lien, en un seul appel :
rien n’est téléchargé sur votre ordinateur, et la vidéo est facturée selon sa durée. Un résumé
fait à partir d’une transcription, dans une chaîne de traitement de deux étapes, coûte moins cher
mais ne voit que les paroles. La lecture de liens YouTube est une fonction en préversion de
Gemini, et chaque vidéo est lue d’un seul tenant, ce qui convient aux vidéos de deux heures
environ au plus. Dans la relecture, la vidéo se lit depuis YouTube à côté de sa transcription. Sur macOS et Linux, où le lecteur de YouTube ne lit pas les vidéos
dans Kalamu, **Ouvrir sur YouTube** l’ouvre dans votre navigateur, et un clic sur une ligne
l’ouvre à ce moment.

![Une transcription avec les locuteurs et l’horodatage, à côté du lecteur audio](../../store/screenshots/windows/fr/06-transcript.png)
*Une transcription : les locuteurs, l’horodatage, et l’enregistrement à écouter pendant la vérification.*
