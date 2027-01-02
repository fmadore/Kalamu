---
title: Décision rapide
lede: "Posez les mêmes questions fermées à chaque fichier, par exemple « Cette page est-elle manuscrite ? », et triez-en des milliers avant d’en lire un seul de près."
description: Trier des milliers de scans, d’enregistrements ou de textes par des questions fermées, avec la certitude du modèle et des seuils vérifiés sur un échantillon.
---

[English](../quick-decision.md)

Cette page est-elle manuscrite ? De quelle sorte de document s’agit-il ? Est-elle lisible ? Un modèle de décision répond à ces questions pour chaque fichier. Il n’écrit aucun texte, seulement la réponse et son degré de certitude. C’est assez rapide et assez bon marché pour trier toute une boîte de scans
avant de payer la lecture d’un seul.

## Écrire vos questions

Les questions sont gardées dans un **jeu de questions**, à reprendre d’un traitement à l’autre. Ouvrez **Prompts**, puis l’onglet **Jeux de questions**, et cliquez sur **Nouveau jeu de questions**. Un nouveau jeu n’en remplace jamais un autre : si son nom est pris, un numéro le suit, comme dans *Mes questions (2)*.

![Onglet Prompts › Jeux de questions montrant un jeu enregistré avec son nom, sa description et ses questions fermées](../images/fr/quick-decision-questions.png)
*Un jeu de questions : son nom, et les questions qu’il pose.*

Il y a trois sortes de réponse :

| Réponse | Exemple | Ce que vous obtenez |
| --- | --- | --- |
| **Oui ou non** | *Cette page est-elle manuscrite ?* | La probabilité d’un oui. Pour un fichier de plusieurs pages, la page qui a le plus de chances de dire oui |
| **Un choix parmi plusieurs** | *De quelle sorte de document s’agit-il ?* Une lettre, un rapport, un formulaire imprimé… | La probabilité de chaque choix. De 2 à 255 choix |
| **Une échelle** | *Cette page est-elle lisible ?* D’*Illisible* à *Facile à lire* | La probabilité de chaque niveau, et le niveau moyen. De 2 à 10 niveaux |

- **Demandez ce que le fichier peut dire à lui seul.** Le modèle voit la page, l’image ou le texte, et n’en sait rien d’autre.
- **Dites ce que veut dire une réponse** quand la question ne suffit pas. *La plus grande partie du texte est écrite à la main* règle ce qui compte comme un oui.
- **Nommez les choix avec des mots simples.** *Formulaire imprimé* marche mieux que *FI*.
- **Ne changez pas un jeu dont vous vous servez.** Ajouter une question déplace un peu les autres réponses. **Dupliquez** le jeu, et changez la copie.

**Exporter…** écrit un jeu dans un fichier pour un collègue, et **Importer…** l’ajoute aux siens. Sous **Options avancées**, **Nom dans les exports** est le nom de la colonne de la question dans vos tableaux. Il reste le même quand vous reformulez la question.

## Lancer une décision rapide

1. Dans **Nouveau traitement**, choisissez **Décision rapide** et ajoutez vos fichiers : images, PDF, textes, enregistrements ou vidéos. Pour des vidéos YouTube, choisissez **Lire une vidéo YouTube**, puis **Questions fermées**.
2. Choisissez le **Jeu de questions**.
3. Choisissez le modèle, regardez l’estimation, et cliquez sur **Lancer**.

| Modèle | Où | Lit |
| --- | --- | --- |
| **Gemini Decision 2** | En ligne, avec une clé Gemini | Tout, y compris les liens YouTube et les vidéos de 50 Mo au plus |
| **d1-2B** | Sur cet ordinateur | Les images, les pages de PDF, les textes d’environ 4 000 mots au plus |
| **d1-Omni-2B** | Sur cet ordinateur | La même chose, et les enregistrements |
| **Nemotron 3.5 Decision 8B** | Sur cet ordinateur, avec 16 Go de mémoire | Les textes d’environ 4 000 mots au plus |

Gemini Decision 2 coûte environ 0,06 $ pour mille pages, et les trois autres rien. Ils sont moins bons pour les questions qui demandent de connaître le monde : voir [Décisions rapides sur cet ordinateur](offline.md#decisions-rapides-sur-cet-ordinateur), qui donne aussi leurs licences. Chez Google, une page de
PDF part comme une image, avec vos questions. **Niveau de détail**, sous **Plus d’options**, lui fait voir de plus petits caractères, pour un peu plus cher. Pour une vidéo, **Bas** et **Moyen (habituel)** reviennent au même, et **Élevé** distingue les petits caractères à l’écran pour environ trois fois le prix.

> Avec l’offre gratuite de Google, Google peut utiliser ce que vous envoyez pour améliorer ses produits. Prenez une clé payante pour ce qui doit rester privé.

## Lire les réponses

La page du traitement les montre dans un tableau : une ligne par fichier, une colonne par question, et dans chaque case la réponse avec le degré de certitude du modèle, de 0 à 1.

![Tableau des réponses d’une décision rapide montrant chaque fichier en ligne avec les probabilités pour les questions oui/non, à choix et d’échelle](../images/fr/quick-decision-table.png)
*Une ligne par fichier. Cliquez sur l’en-tête d’une colonne pour trier, et sur le nom d’un fichier pour voir ses pages.*

Au-delà de 200 fichiers, le tableau montre les 200 premiers, et **Afficher 200 de plus** ajoute les suivants. Le tri porte toujours sur tous les fichiers, affichés ou non.

Ce nombre est l’avis du modèle lui-même, pas une certitude. Une page en échec, ou que Google a refusée, le dit au lieu de donner une réponse.

Sur la page d’un document dans un projet, **Voir les réponses** ouvre la source (scan, texte, enregistrement ou vidéo) en regard de chaque question, de la réponse retenue, de la certitude et de la répartition complète des probabilités pour chaque option ou niveau. Pour un document de plusieurs pages, les probabilités de la page affichée apparaissent au-dessus du résumé **Document entier**, avec un lien direct vers la page nommée pour un oui ou non ; en comparaison, les réponses de chaque modèle figurent ensemble. Quand le document appartient à un projet, **Garder** et **Écarter** sont placés juste au-dessus des réponses, et **Trier et décider** comme **Tableau des réponses** ouvrent les vues du traitement. L’ouvrir n’envoie rien et ne coûte rien.

**Exporter les réponses** écrit le tableau en CSV, en Excel ou en JSON. Kalamu demande avant de remplacer un fichier déjà présent dans le dossier que vous choisissez.

## Trier et décider {#trier-et-decider}

**Trier et décider**, au-dessus des réponses, trie les fichiers selon une ou plusieurs questions,
pour en garder ou en écarter beaucoup d’un coup. Les fichiers doivent être des documents d’un
projet : sinon, utilisez **Ajouter un traitement existant** sur la page du projet.

![Vue Trier et décider avec les curseurs Garder à partir de et Écarter en dessous de, les comptes en direct et les cartes classées par probabilité](../images/fr/quick-decision-sort.png)
*Deux seuils répartissent les fichiers. Les comptes suivent quand vous les déplacez.*

1. Choisissez la question sous **Trier selon**. À côté, **Option** nomme l’option que vous cherchez,
   et **Réponse** dit si vous gardez le *oui* ou le *non*.
2. Réglez les deux **Seuils**. Un fichier est gardé **Garder à partir de** l’un, et écarté **Écarter en dessous de** l’autre. Entre les deux, il vous reste à vérifier.
3. Sous **Afficher**, choisissez **Seulement à vérifier**, et décidez vous-même de ceux-là avec **Garder** ou **Écarter**.
4. Cliquez sur **Appliquer…**. Les fichiers reçoivent les étiquettes *Gardé* et *Écarté*, comme lors d’un [tri des documents](projects.md#lesquels-parlent-de-ma-question).

Ce que vous avez décidé à la main n’est jamais remplacé, sauf si vous le demandez. Appliquer de
nouveau avec d’autres seuils met les étiquettes à jour. Chaque fois, Kalamu ajoute au projet un mémo
avec les questions, leurs seuils, les nombres, la date et le modèle, pour votre section de méthode.

Vous pouvez ensuite [confier les documents gardés à une configuration enregistrée](projects.md#continuer-avec-ce-que-vous-avez-garde), en gardant la trace de ce qui a continué : le lien sous les seuils y mène. Trier n’envoie rien et ne coûte rien.

### Trier selon plusieurs questions {#trier-selon-plusieurs-questions}

Une seule réponse suffit rarement : vous voulez les lettres, mais seulement celles écrites à la
main. **Trier aussi selon une autre question** ajoute une question avec ses propres seuils.

![Deux questions côte à côte, chacune avec son option et ses deux seuils, puis le choix Garder un fichier quand et les cartes qui montrent les deux réponses](../images/fr/quick-decision-several.png)
*Sous chaque question, ce qu’elle dit seule. Sur chaque carte, les deux réponses et où elles placent
le fichier ensemble.*

**Garder un fichier quand** dit comment elles se combinent :

- **toutes les questions le gardent** : le fichier doit les passer toutes. Il est écarté dès qu’une
  question l’écarte.
- **au moins une question le garde** : une seule suffit. Il n’est écarté que si toutes les questions
  l’écartent.

Ce qui n’est ni gardé ni écarté vous reste à vérifier. **Retirer** enlève une question.

### Vérifier les seuils sur un échantillon {#verifier-les-seuils-sur-un-echantillon}

À partir de quelle certitude peut-on se fier au modèle ? **Vérifier les seuils sur un échantillon…** répond avec vos propres fichiers.

1. Choisissez combien de **Fichiers à décider**. Kalamu les prend à intervalles réguliers, de la réponse la plus basse à la plus haute, pour montrer où le modèle commence à se tromper.
2. Regardez chacun, et décidez avec **Garder** ou **Écarter**. La réponse du modèle est cachée, pour qu’elle ne vous influence pas.
3. Lisez combien les seuils en classent mal, et jusqu’où cette part peut aller parmi tous vos fichiers. Un petit échantillon dit peu de chose : aucune erreur sur 10 en laisse encore possible plus d’une sur quatre.
4. Sous **Part d’erreurs acceptée, au plus**, réglez ce que vous pouvez accepter. Kalamu propose les seuils qui vous laissent le moins de fichiers à vérifier — deux seuils pour une seule question, ou deux seuils par question quand plusieurs questions trient ensemble. **Utiliser ces seuils** les règle tous.

Avec plusieurs questions, décidez de chaque fichier pour toutes ensemble : ne le gardez que si toutes devraient le garder, ou si au moins une le devrait, selon votre choix. Déplacez n’importe quel seuil et relisez les nombres : l’échantillon reste le même. Les seuils proposés étant choisis sur l’échantillon lui-même, leur taux d’erreur est légèrement optimiste ; un échantillon plus grand resserre l’incertitude.

Sous **Comparer avec un collègue**, deux personnes peuvent décider du même échantillon indépendamment, sans voir ni les réponses du modèle ni celles de l’autre :

1. Cliquez sur **Exporter l’échantillon vierge…** pour enregistrer un simple CSV (`file,decision,source_id`, sans aucune probabilité) à faire remplir à un collègue, ou sur **Exporter mes décisions…** pour partager vos décisions prises à la main.
2. Quand votre collègue renvoie son CSV ou TSV (rempli en français, en anglais ou en allemand, ou avec *oui*/*non*), cliquez sur **Comparer avec le fichier d’un collègue…**.
3. Kalamu indique combien de fichiers ont été décidés par les deux, l’accord exact, le κ de Cohen, le détail 2×2 et chaque fichier sur lequel vous avez divergé. Cochez **Afficher seulement les désaccords** pour revoir ces cartes directement. Si vous cliquez sur **Appliquer…** avec une comparaison chargée, Kalamu inscrit l’accord inter-codeurs dans le mémo du traitement à côté des comptes de l’échantillon. Rien n’est envoyé et rien n’est dépensé.

Un seuil vaut pour le jeu de questions et le modèle avec lesquels vous l’avez essayé. Une autre boîte, une autre question ou une version plus récente du modèle peuvent en demander un autre.

## Sur un serveur à vous {#sur-un-serveur-a-vous}

Un modèle de décision sur votre propre serveur peut répondre aussi, une fois ajouté dans **Paramètres › Ollama et autres serveurs** ([comment en ajouter un](other-servers.md)). Il faut `llama-server` à partir de la version 1.2.0, ou Ollama à partir de la version 0.35.0.

- **Kalamu l’essaie d’abord**, avec une courte lettre inventée dont il connaît les réponses, et une petite image si le modèle lit les images. Sa ligne indique ensuite **Répond aux décisions rapides**. Pour un serveur ajouté il y a longtemps, cliquez sur **Essayer de nouveau**.
- **Il lit les textes**, et les images et les pages de PDF s’il a réussi cet essai. Les enregistrements et les vidéos ne sont pas envoyés.
- **Il pose 64 questions au plus** à chaque fichier.
- **Rien à payer**, sauf si vous avez donné un prix au modèle.
- **Un projet gardé sur cet ordinateur** n’accepte qu’un serveur sur cet ordinateur.

En ligne de commande, `kalamu-cli questions` crée et partage des [jeux de questions](command-line-pipelines.md#jeux-de-questions), et `kalamu-cli decide` [trie et décide](command-line-jobs.md#garder-et-ecarter) comme le fait cette page.
