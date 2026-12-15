---
layout: guide
lang: fr
title: Travailler hors ligne
order: 6
lede: "Certaines sources ne peuvent pas être envoyées sur les serveurs d’une entreprise, et certains budgets sont nuls. Kalamu peut lire, transcrire et analyser sur votre propre ordinateur, avec des modèles téléchargés une fois pour toutes."
description: "Transcription, OCR et analyse hors ligne dans Kalamu, avec Whisper, Cohere Transcribe 2, Tesseract et de petits modèles locaux."
---

[English](../offline.md)

![Paramètres : les modèles hors ligne, chacun avec sa taille et un bouton de téléchargement](../../store/screenshots/windows/fr/10-offline.png)
*Paramètres › Modèles hors ligne : téléchargez ce dont vous avez besoin, retirez ce qui ne vous sert plus.*

## Ce qui fonctionne hors ligne

| Pour | Modèle | À quoi s’attendre |
| --- | --- | --- |
| Les enregistrements | **Whisper**, en plusieurs tailles | Une bonne transcription dans de nombreuses langues. Les grandes tailles sont plus justes et plus lentes. |
| Les enregistrements (14 langues) | **Cohere Transcribe 2** (Nano et 2B) | Tourne sur le processeur ; souvent plus rapide et plus précis que Whisper dans ses 14 langues (anglais, français, allemand, espagnol, italien, portugais, néerlandais, polonais, grec, arabe, chinois, japonais, coréen, vietnamien). Sans liste de vocabulaire ni traduction. |
| Identification des locuteurs (hors ligne) | **Identification des locuteurs** (`pyannote-segmentation-3.0` + `WeSpeaker ResNet34-LM`, 33 Mo) | Identifie les locuteurs sur cet ordinateur avec Whisper ou Cohere Transcribe 2, quand **Identifier les locuteurs** est coché dans **Nouveau traitement**. Tourne sur le processeur. |
| L’imprimé net | **Tesseract** | Rapide, gratuit, chaque mot avec sa place sur la page. Les données se téléchargent langue par langue. Ne lit pas l’écriture manuscrite. |
| L’imprimé abîmé, les colonnes, les tableaux | **LightOnOCR-3**, **GLM-OCR** | De petits modèles de vision. Bien meilleurs que Tesseract sur les pages difficiles, mais bien plus lents sur le processeur. Comme tout modèle de langue, ils peuvent écrire du texte qui n’est pas sur la page. |
| La recherche par le sens | **EmbeddingGemma 2** | Un petit modèle (310 Mo) qui prépare le texte d’un projet pour [la recherche par le sens et la carte](projects.md#la-recherche-par-le-sens-et-la-carte). |
| Les analyses, les tables des matières, la correction, la traduction | **Gemma 4** (E4B et E2B) | De petits modèles de langue. Bien moins bons que les modèles en ligne : vérifiez leurs réponses. |

Rien n’est envoyé nulle part et rien n’est facturé. Le prix à payer, c’est le temps, et pour les
modèles de langue, la qualité.

## Télécharger un modèle

Ouvrez **Paramètres**, puis **Modèles hors ligne**. Chaque modèle indique sa taille ;
**Télécharger** le récupère une fois pour toutes, et un téléchargement interrompu reprend là où il
s’était arrêté. Avant de se servir d’un fichier, Kalamu vérifie qu’il correspond à l’empreinte
publiée. Retirez un modèle au même endroit quand vous n’en avez plus besoin.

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

## À quelle vitesse ? {#a-quelle-vitesse}

Cela dépend de votre ordinateur, et surtout de son processeur graphique.

- **Sur un Mac avec une puce Apple**, les modèles hors ligne utilisent le processeur graphique
  (Metal) et donnent le meilleur d’eux-mêmes.
- **Sous Windows et Linux**, Whisper et les modèles de vision et de langue passent par la carte
  graphique avec Vulkan quand l’ordinateur en a une utilisable. Sinon, ils tournent sur le
  processeur, ce qui est plus lent, parfois beaucoup plus pour les modèles de vision et de langue.
  Sous Linux, le pilote Vulkan de la carte doit être installé : celui de Mesa pour Intel et AMD,
  que la plupart des distributions installent, ou celui de NVIDIA pour ses cartes.
- Tesseract, Cohere Transcribe 2 et Identification des locuteurs tournent toujours sur le processeur ; Tesseract est rapide partout, Cohere Transcribe 2 Nano est généralement plus rapide que Whisper Large v3 Turbo sur le processeur, et Identification des locuteurs ajoute quelques secondes par minute d’enregistrement (les numéros de locuteurs restent cohérents dans chaque partie de 20 minutes d’un enregistrement découpé, mais peuvent s’échanger à une coupure de 20 minutes, comme avec les modèles en ligne).

Sous Windows et Linux, **Paramètres** › **Modèles hors ligne** a, sous **Extraction de texte
avec des modèles OCR**, une case qui nomme le processeur graphique utilisé : **Faire tourner
Whisper, les modèles OCR et les modèles de langue sur le processeur graphique** suivi de son
nom. Décochez-la pour garder ces modèles sur le processeur et laisser le processeur graphique
libre pour d’autres tâches.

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
ou par un service que fait tourner votre université : voir [Autres serveurs](other-servers.md).

Quoi que vous utilisiez, Kalamu le note : le fichier `provenance.json` d’un export indique quel
modèle a lu le texte, en ligne ou hors ligne.
