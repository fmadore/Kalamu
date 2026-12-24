---
layout: guide
lang: fr
title: Ce que Kalamu sait faire
nav: Les tâches
order: 3
lede: "Huit sortes de traitements, tous lancés depuis Nouveau traitement et tous vérifiés de la même façon, à côté de leur source."
description: "Extraction de texte, transcription d’enregistrements et de vidéos YouTube, analyse, tables des matières, correction, traduction et décisions rapides dans Kalamu."
---

[English](../tasks.md)

## Extraire le texte

Pour les documents imprimés et manuscrits, en PDF ou en images. Les lignes peuvent être gardées
comme sur la page ou réunies en un texte continu. Les pages sont lues une par une ou plusieurs à
la fois, et toujours relues page par page.

Avec Mistral, **Mistral OCR 4.1** reste le choix par défaut pour une reconnaissance rapide sans
prompt avec les blocs de mise en page (nécessaires pour les PDF interrogeables, ALTO et PAGE
XML), tandis que **Mistral 5 Nano** et **Mistral 5 Flash** suivent votre prompt et lisent chaque
page en image (les pages d’un PDF sont converties en images avant l’envoi) afin de lire
directement l’écriture manuscrite et les numérisations abîmées.

Hors ligne, **Tesseract** lit gratuitement l’imprimé net et donne à chaque mot sa place sur la
page. Pour l’imprimé abîmé, les vieux journaux en colonnes, les tableaux et les archives en langues
africaines, trois modèles de vision faits pour l’OCR (**LightOnOCR-3** 1B & 4B, **GLM-OCR** et
**Soma-1X Lite**) fonctionnent aussi hors ligne. Les manuscrits allemands, l’arabe imprimé, l’ourdou
imprimé et les imprimés hébreux anciens ont chacun
[leur propre modèle](offline.md#des-modeles-pour-une-seule-ecriture). Voir
[Travailler hors ligne](offline.md).

![Une page manuscrite à côté de sa transcription](../../store/screenshots/windows/fr/03-handwriting.png)
*Une écriture manuscrite, lue par un modèle en ligne et vérifiée face à la page.*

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

## Analyser des textes

Une analyse pose les mêmes questions à chaque document et range les réponses dans des champs que
vous définissez : un résumé, les personnes, lieux et organisations cités, la tonalité avec sa
justification, des thèmes tirés de votre propre liste. Elle lit les fichiers texte, les fichiers
Word, les PDF et les résultats de traitements précédents.

Des analyses toutes prêtes répondent aux besoins courants, par exemple :

- un résumé avec des mots-clés ;
- les personnes, les lieux et les organisations ;
- la question, l’argument, les méthodes et les résultats d’une publication scientifique, pour un
  état de l’art ;
- **Description d’image et mots-clés**, pour les photographies, affiches, cartes et autres images
  avec peu ou pas de texte : ce qu’on y voit, le type d’image, et des mots-clés.

Dans Nouveau traitement, l’étape *Quelle analyse le modèle doit-il faire ?* montre chacune
avec une phrase qui dit ce qu’elle fait et, sous celle qui est choisie, ce qu’elle remplit.

Dans **Prompts**, l’éditeur de champs vous permet d’écrire les vôtres : nommez chaque champ,
indiquez le type de réponse attendu (un texte, une liste, un choix dans votre propre liste) et
décrivez ce que vous voulez.

Chaque texte est envoyé en entier : il doit tenir dans ce que le modèle lit d’un coup, environ
11 000 mots pour les modèles hors ligne Gemma 4, bien davantage pour les modèles en ligne. Si un
texte est trop long, son nom s’affiche au-dessus de **Lancer** dans Nouveau traitement, et Lancer reste
désactivé tant que vous n’avez pas choisi un autre modèle ou découpé le texte, par exemple :
*long-text.txt est trop long pour Gemma 4 E2B : environ 48 000 mots, alors qu’il en lit environ
11 000 à la fois. Choisissez un autre modèle, ou découpez le texte en documents plus courts.*
Rien n’est envoyé et aucun traitement n’est créé. Un entretien, lui, est lu en plusieurs parties
(ci-dessous).

![Une analyse : les champs avec leurs réponses, à côté du document](../images/fr/analysis.png)
*Une analyse, champ par champ, avec le document dont elle est tirée.*

### Un entretien

Un entretien s’analyse à partir de sa transcription. Dans la relecture de la transcription,
choisissez **Utiliser ce texte dans un nouveau traitement**, puis **Analyser cet entretien**.
Une seule case demande **Sur quoi porte votre recherche ?** : une phrase ou deux aident le
modèle à retenir ce qui compte pour votre travail, et vous pouvez la laisser vide. Cochez
**Garder ce texte pour mes prochains entretiens** pour le retrouver la fois suivante. Le modèle
et le coût estimé tiennent sur une ligne ; cliquez sur **Analyser**. Fermée sans lancer
l’analyse (avec **Annuler** ou <kbd>Échap</kbd>), la fenêtre garde ce que vous avez écrit
jusqu’à sa prochaine ouverture, tant que Kalamu reste ouvert.

![Analyser cet entretien : la question de recherche, le modèle, le coût estimé et vos propres thèmes](../images/fr/interview-dialog.png)
*Analyser cet entretien, avec Plus de choix ouvert : le modèle et vos propres thèmes.*

Sous **Plus de choix**, vous pouvez choisir **Approche d’analyse** (**Thèmes et citations** par
défaut, **Termes locaux et alternance de codes**, **Notes interactionnelles et réflexives**,
**Récit de vie et liens sociaux**, **Discussion de groupe et consensus**, ou **Vérifier les
identifiants indirects**), changer de modèle et saisir **Vos propres thèmes ou votre
guide d’entretien**, un thème par ligne (avec une définition facultative après un tiret ou
deux-points, comme `Foncier — manière dont les parcelles sont transmises`). Vous pouvez aussi
cocher **Inclure une contre-lecture (repère les tensions, contre-exemples et silences pour chaque thème)**. Chaque thème de la réponse dit alors s’il vient de
votre liste ou de l’entretien, et un thème de votre liste que l’entretien n’aborde pas est
signalé comme absent, plutôt qu’appuyé sur des citations faibles. Un entretien trop long pour
être lu d’un coup par le modèle est lu en plusieurs morceaux, puis le tout est rassemblé ;
Kalamu l’indique à côté du coût.

La réponse donne un résumé, des thèmes, des mots-clés, les personnes/lieux/organisations nommés (versés dans le dictionnaire du projet) et les passages à citer, chacun indiquant
qui parle et à quel moment : [Vérifier une analyse](review.md#verifier-une-analyse) explique
comment la vérifier. À côté de la transcription, Kalamu écrit une note en Markdown (chaque
citation indiquant qui parle et à quel moment), un fichier JSON et deux tableaux, chacun en tableur pour Excel
(`.xlsx`) et en CSV : la réponse dans `.analysis.xlsx` et `.analysis.csv`, et
`.analysis.quotations.xlsx` et `.analysis.quotations.csv`, une ligne par citation, avec une
colonne qui dit si vous l’avez ajoutée. Les formats choisis dans les Paramètres sont écrits
aussi.

![L’analyse d’un entretien à côté de sa transcription : les thèmes, leur origine, et les citations avec locuteur et minutage](../images/fr/interview-review.png)
*Chaque thème dit s’il vient de votre guide, et chaque citation s’écoute là où elle est dite.*

Depuis un terminal, `kalamu-cli interview` fait la même chose sur un traitement terminé : voyez
[Analyser un entretien](command-line-jobs.md#entretien).

### Un registre ou un annuaire en tableau

Une analyse réglée sur *Une ligne par entrée* lit chaque page d’un annuaire, d’un registre ou
d’une liste et en fait une ligne par entrée, dans les colonnes que vous définissez (nom, métier,
adresse ; ou date, nom, lieu). Vous vérifiez et corrigez chaque ligne à côté de sa page, et vous
exportez un seul tableau.

#### Entrées sur deux pages {#entrees-sur-deux-pages}

Chaque page est lue seule, sauf si vous demandez autre chose. Quand une entrée commence au bas
d’une page et finit en haut de la suivante, ou qu’un greffier écrit « le 14 dudit mois » parce
que le mois figure sur la page d’avant, cochez **Lire chaque page avec la page précédente**,
sous **Entrées sur deux pages** dans Nouveau traitement. Ce choix n’est proposé que pour une
analyse réglée sur *Une ligne par entrée*.

- **Ce que cela fait.** Chaque page après la première est envoyée avec la dernière entrée lue sur
  la page précédente. Une première ligne qui est la fin de cette entrée est signalée comme sa
  suite. Une valeur que la page laisse incomplète reste dans sa colonne telle qu’elle est écrite ;
  la valeur complète va à côté, marquée *Déduit*, avec les mots d’où elle vient, et seulement si
  ces mots se trouvent dans l’entrée de la page précédente ou dans une autre entrée de la même
  page. Une déduction dont les mots sont introuvables est écartée, et la relecture dit combien
  l’ont été.
- **Ce qui est envoyé.** Chaque page part chez votre modèle comme d’habitude, avec cette seule
  entrée sous forme de texte : la lecture de la page précédente par le modèle, jamais vos
  corrections. Rien d’un autre document n’est envoyé : chaque fichier repart de zéro.
- **Ce que cela coûte.** Environ 360 jetons de plus par page, envoyés et écrits ; Nouveau
  traitement indique ce que cela ajoute au prix avant le lancement. Les pages d’un même document
  sont lues l’une après l’autre : un long registre prend donc plus de temps, mais plusieurs
  documents continuent d’être lus en parallèle. En mode **Moins cher**, ces pages sont envoyées
  tout de suite, une par une, au prix habituel plutôt qu’en lot, car chaque page attend la
  réponse de celle d’avant.
- **Ce qui est relu.** Une page déjà lue avec la même entrée avant elle vient du cache et ne
  coûte rien. Si une page est relue (parce qu’elle avait échoué, par exemple), la page suivante
  n’est relue que si la dernière entrée de cette page se lit maintenant autrement ; au pire,
  toutes les pages qui suivent.
- **Dans la relecture**, une ligne au-dessus du tableau dit avec quoi la page a été lue (la
  première page, la page précédente, ou pourquoi elle a été lue seule). La suite d’une entrée
  indique *Suite de la dernière entrée de la page 3* ; **Pas une suite** retire cette marque,
  **Marquer comme la suite de la page précédente** la remet. Sous une case, *Déduit* montre la
  valeur complète et ses mots ; la croix à côté la retire. Vos changements sont gardés à part de
  la réponse du modèle, comme toute correction.
- **Dans le tableau**, chaque colonne de texte reçoit une colonne `(inferred)` à côté des
  autres, puis `inferred_from` (la colonne, la page et les mots) et `continues` (la page dont la
  ligne continue la dernière entrée). Un registre lu sans ce choix s’exporte comme avant.
- **Une ligne par entrée.** À côté du tableau, un second, terminé par `.joined.xlsx` (ou
  `.joined.csv`), réunit en une seule ligne chaque entrée coupée par un changement de page :
  `pages` et `positions` disent où se trouvent ses morceaux, et chaque case de texte les donne
  dans l’ordre des pages. Rien n’est réparé : un mot coupé par le changement de page
  reste en deux morceaux. Le premier tableau garde chaque ligne telle qu’elle est sur sa page.
  Une entrée ne continue que là où la relecture le dit : une marque que vous y retirez sépare
  les deux lignes ici aussi.

## Table des matières détaillée

Pour un long document numérisé d’un seul tenant : un numéro de journal ou de magazine, un
dossier d’archives, un livre ou un rapport. Un modèle lit chaque page ; un second, moins cher,
rassemble les pages en une entrée par article ou par pièce, avec ses pages, ses auteurs, sa date
ou un résumé. Chaque entrée peut ensuite devenir une pièce à part entière, dont les pages sont
extraites, analysées ou exportées séparément du reste.

![Une table des matières tirée d’un numéro de journal](../../store/screenshots/windows/fr/09-contents.png)
*Un numéro de journal, une entrée par article avec ses pages.*

## Corriger un texte existant

Pour un texte qu’une machine a déjà mal lu : la couche texte d’un PDF, un fichier texte venu
d’une bibliothèque numérique ou le texte figé d’une extraction précédente. Avant d’envoyer quoi que
ce soit, Kalamu vérifie localement les premières pages d’un PDF et signale toute couche de texte
illisible (mauvais encodage, OCR défectueux ou lettres tracées comme des formes), en indiquant les
pages concernées et en proposant **Extraire le texte**. Un modèle le corrige
page par page en gardant l’orthographe et la formulation de l’époque, et chaque modification est
montrée face à l’original : vous l’acceptez en connaissance de cause. Choisissez **Document
imprimé ou journal** pour un texte imprimé, **Document manuscrit** pour la transcription d’un
manuscrit, ou **Correction OCR en gardant la mise en page** pour corriger les mots mal lus ligne
par ligne sans déplacer de mots d’une ligne à l’autre afin que les fichiers ALTO XML, PAGE XML
et le PDF interrogeable gardent leurs positions.

Quand la source est un PDF ou une extraction figée et que le modèle choisi lit les images,
**Images des pages** propose **Envoyer l’image de chaque page avec son texte**. En cochant cette
option, Kalamu envoie l’image rendue de chaque page avec son texte OCR afin que le modèle puisse
vérifier les mots douteux sur la numérisation ; le coût est plus élevé que la correction du texte
seul (l’estimation inclut les jetons d’image), et **Nouveau traitement** l’indique au-dessus de
**Lancer**.

**Garder la position des mots (ALTO, PAGE XML, PDF interrogeable).** Si le texte vient d’une
extraction qui place le texte (Tesseract, LightOnOCR-3, Soma-1X Lite ou Mistral OCR), **Résultats** propose
aussi **ALTO XML**, **PAGE XML** et **PDF interrogeable** (pour les PDF) sur le traitement de
correction, en replaçant le texte corrigé dans les boîtes figées (ou dans un bloc estimé sur la
page entière si la page a été profondément réécrite). Dans **Chaînes de traitement**, l’exemple
**Lire et corriger, en gardant les positions** enchaîne Tesseract en local puis une correction
ligne par ligne avec l’image de chaque page ; dans l’éditeur de chaîne, vous pouvez choisir la
langue du document pour Tesseract et activer ou non l’envoi de l’image de chaque page à l’étape 2.
N’utilisez cette chaîne que sur des pages que
Tesseract lit déjà lisiblement : pour des numérisations dégradées, des colonnes complexes, des
tableaux ou des manuscrits que Tesseract lit mal, extrayez plutôt directement avec LightOnOCR-3
(hors ligne) ou Mistral OCR.

## Traduire un texte

Un fichier texte, la couche texte d’un PDF, ou le texte d’un traitement précédent tel que vous
l’avez corrigé, traduit dans la langue de votre choix, page par page, sans rien résumer ni
omettre, et en gardant les noms tels qu’ils sont écrits. Comme pour **Corriger un texte
existant**, Kalamu vérifie localement les premières pages d’un PDF avant l’envoi et signale toute
couche de texte illisible en proposant **Extraire le texte**. La relecture montre la traduction à
côté du texte.

**Un glossaire, pour qu’un terme soit toujours traduit de la même façon.** Sous **Glossaire**,
écrivez les termes et les noms dont vous voulez choisir la traduction, un par ligne, comme
*medersa | médersa = madrasa* : une barre sépare les graphies d’un même terme, et la traduction à
employer vient après le signe égal. Les majuscules, les accents et les retours à la ligne ne
comptent pas. Chaque page n’est envoyée qu’avec les termes qui s’y trouvent : un long glossaire
n’ajoute donc que quelques mots à une page, que l’estimation ne compte pas, et une page qui n’en
contient aucun est envoyée comme avant. Le modèle est invité à suivre le glossaire et peut
accorder un terme selon la phrase ; c’est à la relecture que vous vérifiez qu’il l’a fait. Si vous
modifiez un terme et relancez, seules les pages qui le contiennent sont traduites, et payées, de
nouveau. Les termes envoyés avec chaque page sont gardés dans `provenance.json`, et une
configuration enregistrée garde son glossaire.

Si vous avez lancé le traitement depuis un projet, **Ajouter les traductions de ce projet (…)**
remplit le glossaire à partir du
[dictionnaire du projet](projects.md#traductions-pour-un-glossaire).

## Décision rapide

**Décision rapide** pose les mêmes quelques questions fermées à chaque image, page de PDF,
fichier texte, enregistrement, fichier vidéo ou lien YouTube (cette page est-elle manuscrite, de quelle sorte de document s’agit-il, est-elle
lisible) et répond à chacune en disant à quel point le modèle en est sûr, pour trier une boîte de
numérisations avant d’en lire une seule de près. Les questions forment un jeu de questions que
vous enregistrez dans **Prompts** › **Jeux de questions**. Voir
[Décision rapide](quick-decision.md).

## Un traitement après l’autre

Tout texte que vous avez vérifié peut passer directement dans un nouveau traitement avec
**Utiliser ce texte dans un nouveau traitement** : l’analyser, le corriger ou le traduire, sans
relire les fichiers.

Quand vous refaites souvent la même suite d’opérations, enregistrez-la :

- une **configuration**, ce sont les réglages d’un traitement (tâche, modèle, prompt, options)
  enregistrés sous un nom avec **Enregistrer comme configuration**, pour lancer le lot suivant en
  un clic, et à exporter pour la partie méthodologique d’un article. Pour en changer une,
  enregistrez les nouveaux réglages sous son nom : Kalamu demande avant de la remplacer ;
- une **chaîne de traitement** fait passer plusieurs configurations l’une après l’autre sur un
  dossier ou sur une sélection de documents d’un projet, et s’arrête là où vous avez demandé à
  vérifier le texte d’abord. Chaque étape est un traitement à part entière, et relancer une
  chaîne ne fait payer que les étapes qui ont changé. Quand un fournisseur remplace le modèle
  d’une étape, la page de la chaîne le marque *(remplacé)* et propose **Utiliser …** avec le
  nouveau ; un modèle qui n’est plus servi est marqué *(plus servi)*.

![Une chaîne de traitement en plusieurs étapes](../../store/screenshots/windows/fr/04-workflow.png)
*Une chaîne de traitement : extraire, vérifier, puis analyser.*

Depuis un terminal, `kalamu-cli workflows` construit les chaînes étape par étape et `kalamu-cli
runs` les exécute : voyez [Les chaînes de traitement](command-line-pipelines.md#chaines).
