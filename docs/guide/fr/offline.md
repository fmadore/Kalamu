---
title: Travailler hors ligne
lede: Certaines sources ne peuvent pas être envoyées à une entreprise, et certains budgets sont nuls. Kalamu peut lire, transcrire et analyser sur votre propre ordinateur, avec des modèles téléchargés une fois.
description: "Transcrire, lire des scans et analyser des textes sur votre ordinateur avec Whisper, Cohere Transcribe, Tesseract, LightOnOCR et Gemma : gratuit, sans rien envoyer."
---

[English](../offline.md)

Avec un modèle hors ligne, rien n’est envoyé et rien n’est payé. Il ne faut ni clé ni compte, et une fois le modèle téléchargé, plus de connexion non plus. Le prix, c’est le temps et, pour les tâches difficiles, la qualité.

![Paramètres : les modèles hors ligne, chacun avec sa taille et un bouton de téléchargement](../../store/screenshots/windows/fr/10-offline.png)
*Paramètres › Modèles hors ligne : téléchargez ce dont vous avez besoin, retirez ce qui ne vous sert plus.*

## Ce qui fonctionne hors ligne

| Pour | Commencez par | Et si cela ne suffit pas |
| --- | --- | --- |
| Les enregistrements | **Whisper Large v3 Turbo**, dans la plupart des langues | **Cohere Transcribe 2** ou **GigaAM**, dans [leurs langues](#les-langues-des-modèles-de-transcription) |
| Les enregistrements en langues africaines, comme le mooré, le dioula, le haoussa, le yoruba ou le wolof | **Omnilingual ASR 1B**, pour [un brouillon à corriger](#les-enregistrements-en-langues-africaines) | Un modèle en ligne |
| Savoir qui parle | **Identification des locuteurs**, à côté de l’un ou l’autre | Un modèle en ligne |
| L’imprimé net | **Tesseract**, avec les données de [chaque langue](#les-langues-de-tesseract) | **LightOnOCR-3 1B** |
| L’imprimé abîmé, les colonnes, les tableaux, les formulaires | **LightOnOCR-3 1B** | **LightOnOCR-3 4B**, sur un ordinateur de 16 Go de mémoire |
| Le haoussa, le yoruba, le wolof, le swahili et d’autres langues africaines | **Soma-1X Lite** | Un modèle en ligne |
| Les pages en chinois, en japonais ou en coréen, et les formules | **GLM-OCR** | Un modèle en ligne |
| Les manuscrits allemands, l’arabe ou l’ourdou imprimés, les imprimés hébreux anciens | Un modèle fait pour [cette seule écriture](#des-modeles-pour-une-seule-ecriture) | Un modèle en ligne |
| Les analyses, tables des matières, corrections et traductions | **Gemma 4 E4B**, sur un portable ordinaire | Un Gemma 4 plus grand, Qwen 4 ou Mistral 5 Nano, si vous avez la mémoire |
| Les traductions depuis et vers des langues africaines | **Sunflower 9B**, sur un ordinateur de 16 Go de mémoire ([quelles langues](#les-textes-en-langues-africaines)) | Un modèle en ligne |
| Trier par des questions fermées | **d1-2B** ([Décisions rapides](#decisions-rapides-sur-cet-ordinateur)) | **Nemotron 3.5 Decision 8B**, pour les textes |
| La [recherche par le sens](search.md#la-recherche-par-le-sens-et-la-carte) | **EmbeddingGemma 2** | – |

La [liste des modèles](https://kalamu.frederickmadore.com/guide/fr/models.html#on-this-computer) donne la taille de chacun, la mémoire qu’il demande et sa licence.

> **Vérifiez un échantillon.** Comme ceux en ligne, ces modèles peuvent écrire un texte qui n’est pas sur la page, et les petits le font plus souvent.

### Les langues des modèles de transcription

Whisper couvre la plupart des langues, certaines assez mal. Les trois autres sont là pour les langues qu’il transcrit mal ou pas du tout, ou transcrivent mieux les leurs. Ils refusent dès le départ un traitement dans une autre langue, ne peuvent pas recevoir de liste de noms à orthographier, et ne traduisent pas.

- **Cohere Transcribe 2** : anglais, français, allemand, espagnol, italien, portugais, néerlandais, polonais, grec, arabe, chinois, japonais, coréen et vietnamien.
- **GigaAM Multilingual v2** : kazakh, kirghize, ouzbek, tadjik et turkmène, que Whisper transcrit à peine, ainsi qu’azéri, tatar, bachkir, arménien, géorgien, biélorusse, russe, anglais, français, allemand, espagnol, italien, néerlandais, polonais, portugais et
  roumain.
- **Omnilingual ASR 1B** : les [langues d’Afrique de l’Ouest](#les-enregistrements-en-langues-africaines) qu’aucun autre modèle ne transcrit ici, et presque toutes les autres langues de Kalamu.

### Les enregistrements en langues africaines

**Omnilingual ASR 1B** est le modèle de Meta pour plus de 1 600 langues, un téléchargement de 1,0 Go qui tourne sur le processeur de n’importe quel ordinateur : environ 25 minutes pour une heure de parole, sur quatre cœurs. Parmi celles de la liste de Kalamu :

- **Afrique de l’Ouest** : adja, bambara, baoulé, bariba, dagbani, dendi, dioula, éwé, fon, gourmantchéma, haoussa, igbo, kabiyè, kanouri, kotokoli, krio, mandinka, mina, mooré, peul, pidgin nigérian, sérère, songhaï, soninké, soussou, twi, wolof, yoruba et zarma.
- **Le reste de l’Afrique** : afrikaans, amharique, bemba, chichewa, kabyle, kikuyu, kinyarwanda, kirundi, lingala, luganda, luo, malgache, oromo, sango, shona, somali, swahili, tigrigna, tswana, xhosa et zoulou.

Son texte est un brouillon à corriger. Il n’a ni majuscules ni ponctuation, et une nouvelle ligne commence à chaque pause ou quand une autre personne parle. Voici les mots qui avaient une erreur, souvent d’une seule lettre, dans les essais de Kalamu :

| Mots avec une erreur | Langues |
| --- | --- |
| Un sur huit | Swahili |
| D’un sur quatre à un sur trois | Haoussa, shona, wolof |
| Deux sur cinq | Dioula, igbo, lingala, malgache, twi, yoruba |
| Un sur deux | Amharique, éwé, peul |
| Deux sur trois, ou plus | Bambara, baoulé, dagbani, fon, zarma |

Le mooré, comme les autres langues absentes de ce tableau, n’a pas été essayé.

- **Nommez la langue** dans Nouveau traitement. Kalamu ne garde alors que les lettres avec lesquelles elle s’écrit. Pour une langue que Kalamu ne liste pas, laissez-la détecter.
- **Commencez par quelques minutes** de votre enregistrement, corrigées par quelqu’un qui parle la langue. Quand la moitié des mots sont faux, taper le texte peut aller plus vite que le corriger.
- **Corrigez d’abord les noms.** Le modèle n’en connaît aucun, et il ne prend pas de liste de noms à orthographier.

### Les langues de Tesseract

Chaque langue est un téléchargement à part, de 3 à 15 Mo :

- **Europe** : anglais, français, allemand, espagnol, italien, portugais, néerlandais, polonais, russe, grec et latin.
- **Moyen-Orient et Asie du Sud** : arabe, persan, turc, hébreu, ourdou et hindi.
- **Asie centrale** : kazakh, kirghize, ouzbek dans les deux alphabets, tadjik, ouïghour, mongol et pachto.
- **Asie de l’Est et du Sud-Est** : chinois, japonais, coréen, indonésien et malais.
- **Afrique** : afrikaans, amharique, swahili et yoruba.

Les autres langues africaines de la liste qui s’écrivent en lettres latines, comme le bambara, le dioula, l’éwé, le fon, le haoussa, l’igbo, le lingala, le mooré, le peul, le somali, le twi, le wolof et le zoulou, n’ont pas de données à elles, pas plus que le turkmène. Kalamu les lit avec un seul téléchargement de 100 Mo, fait pour toutes les langues écrites en lettres latines.

## Des modèles pour une seule écriture {#des-modeles-pour-une-seule-ecriture}

Quatre téléchargements sont faits pour un seul type de page. Chacun le lit mieux que les modèles généraux, et rien d’autre.

| Pour | Téléchargement | Ce qu’ont montré les essais de Kalamu |
| --- | --- | --- |
| Les manuscrits en allemand, surtout du XIXe siècle, en Kurrent ou en écriture latine | **Historic German Handwriting 1B** | Sur deux pages de procès-verbaux suisses, 16 % et 31 % des caractères faux, contre 33 % et 45 % avec LightOnOCR-3 1B. Lisible, à corriger face à la page |
| L’arabe imprimé, vocalisé ou non | **Nuqta OCR 0.8B** | 0,4 % des caractères faux sur une page nette, contre 3 % avec Tesseract, et 4 à 16 % sur trois pages plus difficiles, contre 32 à 77 %. Sur des manuscrits, il a sauté des lignes et inventé du texte |
| L’ourdou imprimé moderne, en nastaliq | **Urdu Nastaliq OCR 2B** | 3 à 9 % des caractères faux sur des coupures de presse, contre 35 % avec Tesseract. Lent sur un processeur. Les livres anciens n’ont pas été mesurés |
| Les imprimés hébreux anciens, en caractères carrés | **hébreu (imprimés anciens)**, une langue de Tesseract | 79 à 88 % des mots justes dans des livres rabbiniques de 1794 à 1935, contre 62 à 78 % avec **hébreu**. Gardez **hébreu** pour les pages récentes, et ajoutez **anglais** quand la page a des lettres latines |

Ce sont de petits échantillons, quelques pages chacun. Essayez d’abord les vôtres : **Nouveau traitement** peut lire les mêmes pages avec deux modèles ([Comparer des modèles](review.md#comparer-des-modeles)). Les trois premiers rendent le texte seul, sans sa place sur la
page : ils ne donnent donc ni PDF interrogeable, ni ALTO, ni PAGE XML.

**Historic German Handwriting 1B** garde l’orthographe et les lignes de la page, et note les gestes du scripteur :

| Signe | Sens |
| --- | --- |
| `⟦…⟧` | biffé |
| `⟨…⟩` | inséré |
| `〔…〕` | souligné |
| `⌈…⌉` et `⌊…⌋` | en exposant, en indice |
| `⌈+⌉` | le signe d’insertion du scripteur lui-même |
| `▨` | un endroit que le modèle n’a pas pu lire |

## Les textes en langues africaines

**Sunflower 9B** est le modèle de Sunbird AI pour traduire entre l’anglais et 67 langues africaines ; il écrit aussi le français. Nouveau traitement ne le propose que pour **Traduire un texte**. C’est un téléchargement de 5,7 Go, pour un ordinateur de 16 Go de mémoire, sous **Choisir un modèle de langue plus grand**.

| Sunbird AI le juge | En |
| --- | --- |
| Bon | acholi, afrikaans, amharique, chichewa, éwé, haoussa, igbo, kikuyu, kinyarwanda, kirundi, lingala, luganda, luo, lusoga, malgache, ndébélé, oromo, pidgin nigérian, rukiga, runyankole, runyoro, shona, somali, sotho, swahili, tswana, xhosa, yoruba, zoulou |
| Moyen | akan (twi), bambara, bari, bemba, kabyle, wolof, et quatorze langues d’Ouganda, comme l’ateso, le lango et le lugbara |
| Faible | berbère, dagaare, dagbani, dinka, kanouri, peul, et douze autres, comme l’alur, le kalenjin et le luhya |

Il n’a appris ni le mooré, ni le dioula, ni le fon. Pour ces langues, prenez un modèle en ligne.

Kalamu l’a essayé sur 26 courts récits en treize de ces langues, remis en anglais. Chacun est revenu plus près de l’original qu’avec Gemma 4 E4B, qui tourne sur un ordinateur plus modeste.

- **Un anglais correct ne prouve rien.** Depuis le bambara, le wolof, le peul, l’éwé, le twi et le yoruba, Gemma 4 E4B a souvent écrit un texte fluide qui raconte autre chose. Sunflower 9B a chaque fois raconté la bonne histoire, avec quelques détails faux ou oubliés : dans une nouvelle du jour en bambara, 31 blessés sont devenus 31 disparus. Faites vérifier un échantillon par quelqu’un qui connaît la langue.
- **Vers une langue africaine, vérifiez d’abord les nombres.** Dans un récit mis en yoruba, 22 et 23 sont devenus 33 et 34.
- **Il ne fait que traduire.** Pour résumer des textes ou relever les noms cités, traduisez-les d’abord, puis analysez les traductions avec un Gemma 4. Une [chaîne de traitement](workflows.md) fait l’un après l’autre.
- **Il ne lit que des textes.** [Extrayez d’abord le texte](extract-text.md) de vos scans, avec **Soma-1X Lite** par exemple, ou [transcrivez](transcribe.md) vos enregistrements, avec **Omnilingual ASR 1B**. Sur deux enregistrements de phrases lues, en haoussa et en swahili, l’anglais disait ensuite ce que disaient 20 des 24 phrases, avec quelques noms et un nombre faux.
- **Dans une transcription, il traduit des phrases entières**, ou ce qui est dit entre deux pauses quand elle n’a pas de points. Kalamu les répartit sur leurs lignes, dont les temps ne changent pas. Un mot peut se trouver une ligne trop tôt ou trop tard.
- **Quand un texte s’arrête au milieu d’une phrase, il peut en deviner la suite.** Kalamu lui dit que le texte s’arrête là, et le plus souvent cela suffit. Vérifiez la dernière phrase d’une telle page.

**Pour le tigrigna, essayez AfriqueQwen 8B**, le modèle de McGill NLP (5,0 Go, pour un ordinateur de 16 Go de mémoire), à côté de Gemma 4 E4B : Sunflower 9B ne connaît pas cette langue. Sur deux courts récits, il en a raconté un mieux que Gemma 4 E4B, et a oublié deux phrases de l’autre. Il peut aussi rendre un texte vide ou non traduit. Une page vide échoue, et [une page non traduite le dit](review.md#ce-qui-peut-mal-tourner-et-comment-kalamu-vous-le-dit).

**Pour l’arabe du Maroc, de Tunisie ou d’Égypte, prenez Gemma 4 E4B.** Il a traduit six courts récits sur six, aussi bien qu’AfriqueQwen 8B et sur un ordinateur plus modeste.

## Télécharger un modèle

1. Ouvrez **Paramètres › Modèles hors ligne** et choisissez votre tâche sous **Par tâche**. Chaque modèle dit à quoi il convient, sa taille et sa licence.
2. Regardez la pastille, qui compare le modèle à votre ordinateur. **Confortable** convient. **Lent ou juste** fonctionnera, en partie sur le processeur ou avec peu de marge. **Trop lourd** demande plus de mémoire que vous n’en avez.
3. Cliquez sur **Télécharger**. Si la connexion est coupée, le téléchargement reprend plus tard là où il s’était arrêté. Kalamu vérifie chaque fichier avec son empreinte publiée avant de s’en servir.

Les modèles de langue plus grands sont sous **Choisir un modèle de langue plus grand**, selon la mémoire qu’ils demandent. Retirez un modèle au même endroit quand vous n’en voulez plus.

Dans **Nouveau traitement**, les modèles hors ligne sont à côté de ceux en ligne, et ceux qui ne sont pas sur votre ordinateur portent la mention *(non téléchargé)*. Tesseract ne devine pas la langue : choisissez celles de vos documents et téléchargez leurs données. S’il manque
quelque chose, Kalamu dit quoi, avec **Le télécharger dans Paramètres** pour l’obtenir.

## Décisions rapides sur cet ordinateur {#decisions-rapides-sur-cet-ordinateur}

Trois modèles répondent aux questions d’une [décision rapide](quick-decision.md) sans rien envoyer.

| Modèle | Lit | À garder en tête |
| --- | --- | --- |
| **d1-2B** | Des textes d’environ 4 000 mots au plus, des images, des pages de PDF | Un bon premier choix sur la plupart des ordinateurs |
| **d1-Omni-2B** | La même chose, et des enregistrements | Sûr pour les sons et la langue parlée, bien moins pour ce que dit un long passage |
| **Nemotron 3.5 Decision 8B** | Seulement des textes, d’environ 4 000 mots au plus | Plus sûr, mais il demande 16 Go de mémoire. Extrayez d’abord le texte de vos scans |

**d1-2B** et **d1-Omni-2B** ne sont pas sous licence libre. Tout le monde peut s’en servir pour la recherche, l’enseignement et tout autre travail non commercial. L’usage commercial n’est permis qu’aux personnes et aux organisations dont le chiffre d’affaires, filiales
comprises, est inférieur à 10 millions de dollars américains par an. **Lire la licence**, au-dessus de **Télécharger**, ouvre le texte complet. C’est à vous de vérifier que votre usage est permis.

## À quelle vitesse ? {#a-quelle-vitesse}

Cela dépend de votre ordinateur, et surtout de son processeur graphique.

- **Sur un Mac avec une puce Apple**, les modèles utilisent le processeur graphique et donnent le meilleur d’eux-mêmes.
- **Sous Windows et Linux**, Whisper, les modèles OCR et les modèles de langue utilisent une carte graphique s’il y en a une d’utilisable. Sinon, ils tournent sur le processeur, parfois très lentement. Sous Linux, le pilote Vulkan de la carte doit être installé : celui de Mesa pour
  Intel et AMD, celui de NVIDIA pour ses cartes.
- **Partout**, Tesseract, Cohere Transcribe 2, GigaAM, Omnilingual ASR et Identification des locuteurs tournent sur le processeur. Tesseract est rapide sur n’importe quel ordinateur, et Cohere Transcribe 2 Nano y est en général plus rapide que Whisper.

Essayez d’abord un enregistrement ou trois pages. Laissez ensuite tourner le long traitement : il peut [continuer en arrière-plan](around.md#laisser-tourner-un-long-traitement), et être mis en pause. **Mettre en pause** laisse finir la page en cours, ce qui peut prendre une minute ou
deux sur un ordinateur lent. **Arrêter maintenant** l’interrompt aussitôt, et cette page est relue à la reprise.

### Choisir le processeur graphique

Sous Windows et Linux, dès que Kalamu a trouvé un processeur graphique qu’il peut utiliser, **Paramètres › Modèles hors ligne** le nomme en haut. Décochez la case pour le laisser libre pour un autre travail. S’il y en a plusieurs, choisissez-en un sous **Processeur graphique à utiliser**.
Quand une page échoue sur la carte, Kalamu la relit sur le processeur, et y reste jusqu’à son prochain démarrage.

## Quand préférer un modèle en ligne

L’écriture manuscrite, les documents abîmés, les enregistrements à plusieurs voix et toute analyse qui demande du discernement donnent de bien meilleurs résultats avec les grands modèles en ligne. Si vos sources le permettent, lisez hors ligne ce qui est facile (imprimé net,
enregistrements clairs) et gardez les modèles en ligne pour le reste. Sinon, restez hors ligne et vérifiez davantage de pages.

Si votre ordinateur, ou un autre de votre bureau, a la mémoire pour de plus grands modèles, Kalamu peut s’en servir par Ollama, ou par un service que fait tourner votre université : voir [Ollama et autres serveurs](other-servers.md). Sur votre propre ordinateur, vos fichiers y restent.

Quoi que vous utilisiez, le fichier `provenance.json` de l’export dit quel modèle a lu le texte.
