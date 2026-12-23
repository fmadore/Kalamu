---
layout: guide
lang: fr
title: Travailler hors ligne
order: 6
lede: "Certaines sources ne peuvent pas être envoyées sur les serveurs d’une entreprise, et certains budgets sont nuls. Kalamu peut lire, transcrire et analyser sur votre propre ordinateur, avec des modèles téléchargés une fois pour toutes."
description: "Transcription, OCR et analyse hors ligne dans Kalamu, avec Whisper, Cohere Transcribe 2, GigaAM, Tesseract et de petits modèles locaux."
---

[English](../offline.md)

![Paramètres : les modèles hors ligne, chacun avec sa taille et un bouton de téléchargement](../../store/screenshots/windows/fr/10-offline.png)
*Paramètres › Modèles hors ligne : téléchargez ce dont vous avez besoin, retirez ce qui ne vous sert plus.*

Dans **Paramètres › Modèles hors ligne**, utilisez **Par tâche** pour trouver un modèle.
Vérifiez sa taille et ses limites avant de le télécharger. Filtrez la liste avec **Installés**,
**Disponibles** ou **Interrompus**. **Afficher** mène aux commandes du téléchargement.
Consulter la liste est gratuit et n’envoie aucun document. Le téléchargement utilise votre
connexion Internet et de l’espace disque.

## Ce qui fonctionne hors ligne

| Pour | Modèle | À quoi s’attendre |
| --- | --- | --- |
| Les enregistrements | **Whisper**, en plusieurs tailles | Une bonne transcription dans de nombreuses langues. Les grandes tailles sont plus justes et plus lentes. |
| Les enregistrements (14 langues) | **Cohere Transcribe 2** (Nano et 2B) | Tourne sur le processeur ; souvent plus rapide et plus précis que Whisper dans ses 14 langues (anglais, français, allemand, espagnol, italien, portugais, néerlandais, polonais, grec, arabe, chinois, japonais, coréen, vietnamien). Sans liste de vocabulaire ni traduction. Un traitement dans une autre langue est refusé à son démarrage : choisissez alors Whisper ou un modèle en ligne. |
| Les enregistrements (Asie centrale, Caucase, russe) | **GigaAM Multilingual v2** (828 Mo) | Tourne sur le processeur. Transcrit le kazakh, le kirghize, l’ouzbek, le tadjik et le turkmène, que Whisper lit à peine, ainsi que l’azéri, le tatar, le bachkir, l’arménien, le géorgien, le biélorusse, le russe, l’anglais, le français, l’allemand, l’espagnol, l’italien, le néerlandais, le polonais, le portugais et le roumain. Sans liste de vocabulaire ni traduction, et un traitement dans une autre langue est refusé, comme avec Cohere Transcribe 2. |
| Identification des locuteurs (hors ligne) | **Identification des locuteurs** (`pyannote-segmentation-3.0` + `WeSpeaker ResNet34-LM`, 33 Mo) | Identifie les locuteurs sur cet ordinateur avec Whisper, Cohere Transcribe 2 ou GigaAM, quand **Identifier les locuteurs** est coché dans **Nouveau traitement**. Tourne sur le processeur. |
| L’imprimé net | **Tesseract** | Rapide, gratuit, chaque mot avec sa place sur la page. Les données se téléchargent langue par langue, dont le kazakh, le kirghize, l’ouzbek (latin ou cyrillique), le tadjik, l’ouïghour, le mongol et le pachto, et **hébreu (imprimés anciens)** à côté de l’hébreu. Ne lit pas l’écriture manuscrite. |
| L’imprimé abîmé, les colonnes, les tableaux, les langues africaines et les archives | **LightOnOCR-3** (1B et 4B), **GLM-OCR**, **Soma-1X Lite** | Modèles de vision gardés chargés en mémoire d’une page à l’autre. Bien meilleurs que Tesseract sur les pages difficiles, mais bien plus lents sur le processeur. **LightOnOCR-3 1B** (1,1 Go), **LightOnOCR-3 4B** (4,8 Go, recommandé dès 16 Go, le plus précis sur les archives et les manuscrits) et **Soma-1X Lite** (2,7 Go, entraîné pour dix langues africaines, les manuscrits et les archives) placent chaque bloc sur la page (ALTO, PAGE XML, PDF interrogeable) ; **GLM-OCR** (1,4 Go) excelle sur les langues CJK, les tableaux et les formules sans boîtes de mise en page. Comme tout modèle de langue, ils peuvent écrire du texte qui n’est pas sur la page. |
| Les manuscrits allemands, l’arabe imprimé, l’ourdou imprimé | **Historic German Handwriting 1B**, **Nuqta OCR 0.8B**, **Urdu Nastaliq OCR 2B** | Un modèle pour chacun, meilleur sur son matériau que les modèles ci-dessus et fait pour rien d’autre : voir [plus bas](#des-modeles-pour-une-seule-ecriture). Ils rendent le texte seul, sans son emplacement sur la page. |
| La recherche par le sens | **EmbeddingGemma 2** (+ projecteur multimodal facultatif, 555 Mo) | Un petit modèle (310 Mo) qui prépare le texte d’un projet pour [la recherche par le sens et la carte](projects.md#la-recherche-par-le-sens-et-la-carte), avec un projecteur vision et audio facultatif pour vectoriser localement images, audio et vidéo dans le même espace. |
| Les analyses, les tables des matières, la correction, la traduction | **Gemma 4** (E2B, E4B, 12B, 26B-A4B, 31B), **Qwen 4** (35B-A3B) et **Mistral 5 Nano** (95B-A7B, aperçu) | Modèles de langue sélectionnés selon la mémoire (8 à 96 Go+), gardés chargés pendant un traitement. Gemma 4 et Qwen 4 sont sous licence Apache 2.0 ; Mistral 5 Nano (55,2 Go, 96 Go+) est sous la licence non libre *Mistral 5 Ecosystem Open-Weight License* (licence commerciale requise pour un service de modèle ou un chiffre d’affaires supérieur à 1 milliard de dollars par an). Plus solides dans les grandes tailles, tout en restant en dessous des meilleurs modèles en ligne : vérifiez un échantillon. |
| Les décisions rapides | **d1-2B** (2,0 Go) et **d1-Omni-2B** (2,2 Go, Liquid AI), **Nemotron 3.5 Decision 8B** (5,8 Go, NVIDIA) | Répondent par des probabilités aux questions fermées d’une [décision rapide](quick-decision.md) : **d1-2B** pour les textes, images et pages de PDF ; **d1-Omni-2B** ajoute les enregistrements audio (fiable sur les événements sonores et la langue parlée, moins sûr sur de longs passages parlés) ; **Nemotron 3.5 Decision 8B** (16 Go+, licence ouverte permissive OpenMDW-1.1) est quatre fois plus grand pour les corpus texte seul. Les modèles de Liquid AI sont sous licence non libre : voir [plus bas](#decisions-rapides-sur-cet-ordinateur). |

Rien n’est envoyé nulle part et rien n’est facturé. Le prix à payer, c’est le temps, et pour les
modèles de langue, la qualité.

## Des modèles pour une seule écriture {#des-modeles-pour-une-seule-ecriture}

Quatre téléchargements sont faits pour un seul type de page. Chacun le lit mieux que les modèles
généraux, et rien d’autre. Essayez d’abord quelques pages à vous, à côté du modèle que vous
utilisez : **Nouveau traitement** peut lancer les deux sur les mêmes pages
([Comparer des modèles](review.md#comparer-des-modeles)).

| Pour | Téléchargement | Ce qu’ont montré les essais de Kalamu |
| --- | --- | --- |
| Les manuscrits en allemand, surtout du XIXe siècle, en Kurrent ou en écriture latine | **Historic German Handwriting 1B**, 1,5 Go (Bernd Straub, CC BY-SA 4.0) | Deux pages de procès-verbaux suisses : 16 % et 31 % des caractères faux, contre 33 % et 45 % avec LightOnOCR-3 1B. Lisible, à corriger en regard de la page. |
| L’arabe imprimé, vocalisé ou non | **Nuqta OCR 0.8B**, 1,1 Go (Apache 2.0) | 0,4 % des caractères faux sur une page nette, contre 3 % avec Tesseract, et 4 à 16 % sur trois pages plus difficiles, contre 32 à 77 %. Sur des manuscrits, il a sauté des lignes et inventé du texte : prenez pour eux un modèle en ligne. |
| L’ourdou imprimé moderne en nastaliq | **Urdu Nastaliq OCR 2B**, 2,7 Go (Apache 2.0) | 3 à 9 % des caractères faux sur des coupures de presse, contre 35 % avec Tesseract. Lent sur un processeur. Les livres anciens n’ont pas été mesurés. |
| Les imprimés hébreux anciens, en caractères carrés | **hébreu (imprimés anciens)**, 3,6 Mo, une langue de Tesseract (HeOCR R8b, Apache 2.0) | 79 à 88 % des mots justes dans des livres rabbiniques de 1794 à 1935, contre 62 à 78 % avec **hébreu**. Pour les numérisations et photographies de pages récentes, gardez **hébreu**. Ni points-voyelles ni lettres latines : ajoutez **anglais** quand la page en contient. |

Ce sont de petits échantillons, quelques pages chacun. Les trois premiers écrivent le texte seul,
sans son emplacement sur la page : ils ne donnent donc ni ALTO, ni PAGE XML, ni PDF interrogeable ;
**hébreu (imprimés anciens)** les donne, comme toute langue de Tesseract. Comme tout modèle de
langue, les trois premiers peuvent écrire du texte qui n’est pas sur la page.

**Historic German Handwriting 1B** garde l’orthographe et les lignes de la page, et note les gestes
du scripteur par des signes que Kalamu laisse tels quels :

| Signe | Sens |
| --- | --- |
| `⟦…⟧` | biffé |
| `⟨…⟩` | inséré |
| `〔…〕` | souligné |
| `⌈…⌉` et `⌊…⌋` | en exposant, en indice |
| `⌈+⌉` | le signe d’insertion du scripteur lui-même |
| `▨` | un endroit que le modèle n’a pas pu lire |

## Télécharger un modèle

Ouvrez **Paramètres**, puis **Modèles hors ligne**. Chaque modèle indique sa taille ;
**Télécharger** le récupère une fois pour toutes, et un téléchargement interrompu reprend là où il
s’était arrêté. Avant de se servir d’un fichier, Kalamu vérifie qu’il correspond à l’empreinte
publiée. Retirez un modèle au même endroit quand vous n’en avez plus besoin.

La page commence par ce que tous ses modèles ont en commun (rien n’est envoyé, aucune clé ni
aucun compte n’est nécessaire, et une fois téléchargé un modèle fonctionne sans connexion
internet), par ce qui est déjà sur votre ordinateur (*Sur cet ordinateur : 5 modèles et 2 langues
pour Tesseract, 8,4 Go*, ou *Rien n’est encore téléchargé.*) et par la mémoire et le processeur
graphique détectés (*Cet ordinateur : 16 Go de mémoire · …*). Chaque modèle commence
par une ligne, **Convient pour :**, qui dit à quels documents il convient, et finit par sa **Licence :**, un
lien vers la page de son éditeur. Il affiche aussi une pastille
d’estimation selon votre matériel : **Confortable** (vert — tient aisément dans la mémoire unifiée
ou graphique), **Lent ou juste** (jaune — tient en mémoire vive, mais tourne en partie ou en
totalité sur le processeur, ou avec peu de marge) ou **Trop lourd** (rouge — dépasse la mémoire de
cet ordinateur ; Kalamu demande confirmation avant de télécharger). Sous **Analyses avec des modèles
de langue**, les modèles par défaut pour portable (**Gemma 4 E4B** et **Gemma 4 E2B**) ainsi que
tout modèle téléchargé apparaissent en lignes, tandis que les modèles plus grands (**Gemma 4 12B**,
**Gemma 4 26B-A4B**, **Gemma 4 31B**, **Qwen 4 35B-A3B** et **Mistral 5 Nano**) sont rangés dans **Choisir un modèle de langue plus
grand**, groupés par mémoire recommandée (16 Go, 32 Go, 64 Go, 96 Go). Dans chaque moteur, les modèles
téléchargés, ou interrompus en cours de route, viennent en premier ; un modèle dont vous lancez le
téléchargement reste à sa place jusqu’à la fin du téléchargement.

Les modèles hors ligne apparaissent dans **Nouveau traitement**, à côté des modèles en ligne ;
celui qui n’est pas encore sur votre ordinateur porte la mention *(non téléchargé)* après son nom.
**Nouveau traitement** propose d’abord un modèle déjà téléchargé, et reprend le modèle hors ligne
(et les langues de Tesseract) de votre dernier traitement du même genre. Si vous choisissez un
modèle qui n’est pas téléchargé, **Lancer** reste inactif et le dit, avec **Le télécharger
dans Paramètres** pour le récupérer. Si le modèle d’un traitement a été retiré depuis, le
traitement attend : sa page indique *Mis en pause par Kalamu* et nomme le modèle qu’il lui faut ;
téléchargez-le, puis appuyez sur **Reprendre**.

Si une langue choisie pour Tesseract dans **Nouveau traitement** n’est pas encore téléchargée,
**Le télécharger dans Paramètres** ouvre cette liste avec la langue déjà affichée
et son bouton **Télécharger** prêt. Tesseract ne détecte pas la langue : tant que les
langues des documents ne sont pas choisies et téléchargées, **Lancer** reste inactif et dit
pourquoi juste en dessous.

Depuis un terminal, `kalamu-cli offline download` télécharge les mêmes fichiers depuis les mêmes
sources, et `kalamu-cli models` dit à quoi chacun convient et sa licence : voyez [Les modèles hors ligne](command-line-settings.md#hors-ligne).

## Décisions rapides sur cet ordinateur {#decisions-rapides-sur-cet-ordinateur}

Sous **Décisions rapides**, Kalamu propose trois modèles de décision hors ligne qui répondent aux
questions d’une [décision rapide](quick-decision.md) sans rien envoyer :

- **d1-2B** (environ 2,0 Go, Liquid AI, ordinateurs dès 8 Go) : lit des textes d’environ 4 000 mots
  au plus à la fois, des images, et les pages de PDF comme des images.
- **d1-Omni-2B** (environ 2,2 Go, Liquid AI, ordinateurs dès 8 Go) : ajoute les enregistrements
  audio (coupés aux pauses en morceaux de 4 minutes au plus). Fiable sur les événements sonores et
  l’identification de la langue parlée, mais bien moins sûr sur de longs passages parlés (surtout
  hors langues à écriture latine) — préférez **d1-2B** pour les textes et images seuls, et **Gemini
  Decision 2** pour le contenu parlé, les fichiers vidéo ou les liens YouTube.
- **Nemotron 3.5 Decision 8B** (environ 5,8 Go, NVIDIA, ordinateurs dès 16 Go, licence ouverte
  permissive **OpenMDW-1.1**) : quatre fois plus grand que **d1-2B**, il répond par des
  probabilités calibrées aux questions fermées sur des textes seuls jusqu’à environ 4 000 mots par
  document (demande environ 7,5 Go de mémoire libre). Il ne lit ni images, ni pages de PDF, ni
  audio : extrayez d’abord le texte des numérisations, ou choisissez **d1-2B** / **d1-Omni-2B** pour
  les images et l’audio.

Kalamu fait tourner ces trois modèles dans le serveur de llama.cpp, qu’il démarre sur cet
ordinateur au début d’un traitement, joignable depuis cet ordinateur seulement, qu’il garde pendant
le traitement pour ne charger le modèle qu’une fois, et qu’il arrête trois minutes après le dernier
fichier, quand vous retirez le modèle ou quand vous quittez Kalamu.

**La licence de Liquid AI (`d1-2B` et `d1-Omni-2B`) n’est pas libre**, contrairement à tous les
autres modèles de cette page (y compris **Nemotron 3.5 Decision 8B** de NVIDIA, sous licence
ouverte permissive *OpenMDW-1.1*). Liquid AI publie **d1-2B** et **d1-Omni-2B** sous la *LFM Open
License v1.0*, que la section rappelle au-dessus de **Télécharger**, avec **Lire la licence** :

- tout le monde peut s’en servir pour la recherche, l’enseignement ou tout autre travail non
  commercial ;
- l’usage commercial n’est permis qu’aux personnes et aux organisations dont le chiffre
  d’affaires annuel, filiales comprises, est inférieur à 10 millions de dollars américains ;
- une association à but non lucratif reconnue n’a pas cette limite pour un usage non commercial
  ou de recherche.

Kalamu ne distribue pas ces modèles : **Télécharger** les récupère depuis leurs dépôts épinglés sur
Hugging Face, sous leurs licences respectives, et c’est à vous de vérifier que votre usage est
permis.

## À quelle vitesse ? {#a-quelle-vitesse}

Cela dépend de votre ordinateur, et surtout de son processeur graphique.

- **Sur un Mac avec une puce Apple**, les modèles hors ligne utilisent le processeur graphique
  (Metal) et donnent le meilleur d’eux-mêmes.
- **Sous Windows et Linux**, Whisper et les modèles de vision et de langue passent par la carte
  graphique avec Vulkan quand l’ordinateur en a une utilisable. Sinon, ils tournent sur le
  processeur, ce qui est plus lent, parfois beaucoup plus pour les modèles de vision et de langue.
  Sous Linux, le pilote Vulkan de la carte doit être installé : celui de Mesa pour Intel et AMD,
  que la plupart des distributions installent, ou celui de NVIDIA pour ses cartes.
- Tesseract, Cohere Transcribe 2, GigaAM et Identification des locuteurs tournent toujours sur le processeur ; Tesseract est rapide partout, Cohere Transcribe 2 Nano est généralement plus rapide que Whisper Large v3 Turbo sur le processeur, et Identification des locuteurs ajoute quelques secondes par minute d’enregistrement (les numéros de locuteurs restent cohérents dans chaque partie de 20 minutes d’un enregistrement découpé, mais peuvent s’échanger à une coupure de 20 minutes, comme avec les modèles en ligne).
- Quand un modèle ne peut pas du tout fonctionner sur cet ordinateur (un processeur sans les instructions dont Whisper a besoin, par exemple), **Nouveau traitement** le dit sous le modèle, *Ce modèle ne peut pas fonctionner sur cet ordinateur.*, et **Lancer** reste inactif tant que vous n’avez pas choisi un autre modèle.

Sous Windows et Linux, **Paramètres** › **Modèles hors ligne** a, en haut de la page sous
**Processeur graphique**, avant le premier moteur, une case qui nomme le processeur graphique
utilisé : **Faire tourner Whisper, les modèles OCR et les modèles de langue sur le processeur
graphique** suivi de son nom. Elle apparaît dès que Whisper ou le moteur des modèles OCR et de
langue a trouvé un processeur graphique qu’il peut utiliser. Décochez-la pour garder ces modèles
sur le processeur et laisser le processeur graphique libre pour d’autres tâches. Seuls les
modèles OCR dont on sait qu’ils lisent correctement sur ce processeur graphique l’utilisent ;
les autres lisent avec le processeur. Les modèles de langue y placent autant du modèle que sa
mémoire en contient et font tourner le reste sur le processeur : une carte qui a peu de mémoire
propre aide donc quand même.

Quand l’ordinateur a plusieurs processeurs graphiques que Kalamu peut utiliser, par exemple une
carte qui affiche les écrans et une seconde pour les gros calculs, un choix apparaît sous la
case : **Processeur graphique à utiliser**. Sa première option, **Choisi par Kalamu**, nomme celui
que Kalamu prend de lui-même : une carte graphique avant une puce graphique intégrée et, parmi
les cartes, celle qui a le plus de mémoire. Choisissez-en une autre pour garder celle-ci libre,
ou quand l’autre est plus rapide pour vous. Le choix s’applique dès la page, l’enregistrement ou
la requête suivants, sans redémarrer Kalamu. Si la carte choisie n’est plus là (une carte
externe débranchée, un pilote changé), Kalamu revient à son propre choix. Si une page ou un
enregistrement échoue sur une carte, Kalamu le refait sur le processeur et s’en tient au
processeur jusqu’à son prochain démarrage ; choisir une autre carte fait de nouveau essayer le
processeur graphique. Les processeurs graphiques que Kalamu n’utilise jamais, comme ceux qui ont
moins de 2 Go de mémoire, ne sont pas proposés. Un Mac n’a qu’un processeur graphique : il n’y
a rien à choisir.

Essayez d’abord un enregistrement ou quelques pages pour voir ce que votre ordinateur peut faire,
puis laissez tourner un long traitement : vous pouvez le mettre en pause, et il reprend là où il
s’était arrêté. **Mettre en pause** laisse se terminer la page ou la partie d’enregistrement en
cours de lecture, et la garde, ce qui peut prendre une minute ou deux sur un ordinateur lent :
pendant ce temps, le traitement indique *Mise en pause : les pages en cours se terminent
d’abord, et sont gardées*, et le bouton devient **Arrêter maintenant**, qui interrompt aussitôt
ce travail ; il est alors refait depuis son début quand vous cliquez sur **Reprendre**.
**Annuler**, et quitter Kalamu, l’interrompent aussi aussitôt.

## Quand préférer un modèle en ligne

L’écriture manuscrite, les documents abîmés, les enregistrements avec beaucoup de locuteurs et
toute analyse qui demande du discernement donnent nettement de meilleurs résultats avec les
grands modèles en ligne. Si vos sources le permettent, une bonne façon de faire est de réaliser
la première lecture hors ligne quand elle suffit (imprimé net, enregistrements clairs), et de
garder les modèles en ligne pour ce qui en a besoin. Si vos sources ne le permettent pas, restez
hors ligne et relisez davantage.

Les modèles hors ligne sont petits pour tourner sur la plupart des ordinateurs. Si le vôtre, ou
un autre de votre bureau, a la mémoire pour de plus grands, Kalamu peut s’en servir par Ollama,
ou par un service que fait tourner votre université : voir [Ollama et autres serveurs](other-servers.md).
La fin de **Modèles hors ligne** y renvoie aussi : sous **D’autres modèles avec Ollama**,
**Ajouter Ollama comme serveur** ouvre l’onglet où l’on ajoute Ollama
([Ajouter Ollama sur cet ordinateur](other-servers.md#ajouter-ollama-sur-cet-ordinateur)). Les
modèles que Kalamu propose dans **Modèles hors ligne** ont été choisis et mesurés pour lui ; un
modèle qu’on fait tourner par Ollama est seulement essayé par Kalamu, par trois petites
requêtes, avant d’être proposé : c’est donc à vous de juger de la façon dont il lit vos
documents. Quand Ollama tourne sur cet ordinateur, vos fichiers y restent.

Quoi que vous utilisiez, Kalamu le note : le fichier `provenance.json` d’un export indique quel
modèle a lu le texte, en ligne ou hors ligne.
