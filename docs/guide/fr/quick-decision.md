---
layout: guide
lang: fr
title: Décision rapide
order: 3.5
lede: "Quelques questions fermées posées à chaque fichier, par exemple « Cette page est-elle manuscrite ? », avec pour chaque réponse le degré de certitude du modèle. Utile pour trier des milliers de fichiers avant d’en lire un seul de près."
description: "Faire un jeu de questions pour une décision rapide dans Kalamu, chaque sorte de question avec un exemple, et ce qu’il faut garder en tête en les écrivant."
---

[English](../quick-decision.md)

Une décision rapide pose la même courte liste de questions fermées à chaque fichier : cette page
est-elle manuscrite, de quelle sorte de document s’agit-il, est-elle lisible. Un modèle de
décision répond à chaque question pour chaque fichier par des probabilités plutôt que par un
texte : vous pouvez ainsi trier une boîte de numérisations avant d’en lire quoi que ce soit de
près.

Les questions sont gardées dans un **jeu de questions**, enregistré sous un nom et réutilisé d’un
traitement à l’autre.

## Lancer une décision rapide

Ouvrez **Nouveau traitement** et choisissez **Décision rapide**, la dernière des tâches. Ajoutez
vos fichiers : images (JPEG, PNG, WebP, HEIC), PDF, fichiers texte, enregistrements audio (MP3,
WAV, M4A, FLAC, OGG, Opus, AAC, WebM) ou fichiers vidéo (MP4, WebM, MOV, MPEG, AVI, WMV). Pour
poser des questions fermées sur des vidéos YouTube publiques sans les télécharger, ouvrez **Lire
une vidéo YouTube**, collez vos liens et choisissez **Questions fermées** sous **Ce que vous
demandez à la vidéo**.

À la place d’un prompt, le formulaire montre vos jeux de questions enregistrés sous **Jeu de
questions**, chacun avec son nombre de questions : choisissez celui à poser. S’il n’y en a qu’un,
il est déjà choisi. **Créer ou modifier des jeux de questions** ouvre **Prompts** › **Jeux de
questions** ; le formulaire garde vos choix pendant ce temps. Tant qu’aucun jeu n’est enregistré,
le formulaire dit ce qu’est un jeu de questions et propose **Créer un jeu de questions**.

La liste des modèles du formulaire propose les modèles qui peuvent répondre aux questions :

- le modèle de décision de Google, *Gemini Decision 2*, en ligne. Il faut une clé Gemini dans
  **Paramètres**. Il lit les images, pages de PDF, fichiers texte, enregistrements audio (coupés
  aux pauses en morceaux de 20 minutes au plus), fichiers vidéo (envoyés en entier, jusqu’à 50 Mo)
  et liens YouTube ;
- *d1-2B* de Liquid AI, sur cet ordinateur : rien n’est envoyé nulle part, rien n’est payé, et un
  projet gardé sur cet ordinateur peut s’en servir. Téléchargez-le d’abord dans **Paramètres** ›
  **Modèles hors ligne** › **Décisions rapides** (environ 2,0 Go) ; jusque-là, la liste le marque
  *pas téléchargé*. Il lit les textes, les images et les pages de PDF, jusqu’à environ 4 000 mots
  d’un texte à la fois : un texte plus long est refusé avant que le traitement soit créé, alors
  coupez-le ou choisissez Gemini Decision 2. C’est un petit modèle, moins bon que celui de Google
  pour les questions qui demandent des connaissances sur le monde. Sa licence n’est pas libre :
  voir [Modèles hors ligne](offline.md#decisions-rapides-sur-cet-ordinateur) ;
- *d1-Omni-2B* de Liquid AI, sur cet ordinateur (environ 2,2 Go, même licence que *d1-2B*) : ajoute
  les enregistrements audio (coupés aux pauses en morceaux de 4 minutes au plus) aux textes, images
  et pages de PDF, sans rien envoyer. Fiable sur les événements sonores et la langue parlée, mais
  bien moins sûr sur de longs passages parlés (surtout hors langues à écriture latine) : préférez
  *d1-2B* pour les textes et images seuls, et *Gemini Decision 2* pour le contenu parlé, les
  fichiers vidéo ou les liens YouTube ;
- *Nemotron 3.5 Decision 8B* de NVIDIA, sur cet ordinateur (environ 5,8 Go, ordinateurs dès 16 Go,
  licence ouverte permissive OpenMDW-1.1) : quatre fois plus grand que *d1-2B*, pour les corpus
  texte seul (jusqu’à environ 4 000 mots par fichier) avec des probabilités calibrées et rien
  d’envoyé nulle part. Il ne lit ni images, ni pages de PDF, ni audio : extrayez d’abord le texte
  des numérisations, ou choisissez *d1-2B* / *d1-Omni-2B* pour les images et l’audio ;
- un modèle de décision d’un serveur à vous, sous **Autres serveurs** une fois son essai réussi
  ([plus bas](#sur-un-serveur-a-vous)).

Quand un seul d’entre eux peut lire ce que vous avez ajouté, le formulaire le nomme (*Réponses
données par Gemini Decision 2.*) au lieu de le demander.

Sous **Plus d’options**, **Niveau de détail** dit avec quelle finesse Gemini Decision 2 lit chaque
image ou page de PDF : **Bas**, **Moyen (habituel)** ou **Élevé**. Un niveau plus élevé lit les
petits détails et coûte plus cher, et l’estimation à côté de **Lancer** suit ce choix.

**Ce qui est envoyé, et ce que cela coûte.** Avec *d1-2B*, *d1-Omni-2B* et *Nemotron 3.5 Decision 8B*, rien ne quitte cet
ordinateur et rien n’est payé. Avec *Gemini Decision 2*, chaque fichier (ou morceau audio, ou lien
YouTube public) part chez Google avec les questions. Une page de PDF est envoyée comme image,
jamais comme couche texte ; un fichier vidéo part en entier (jusqu’à 50 Mo). Google facture
seulement ce que le modèle lit : 0,10 $ par million de jetons, et une page fait environ 560 jetons
au niveau de détail habituel, soit environ 0,06 $ pour mille pages (ou environ 0,0002 $ par minute
d’audio et 0,0006–0,0019 $ par minute de vidéo selon le niveau de détail), plus les questions
elles-mêmes. Comme pour toute tâche en ligne, Kalamu demande une fois avant d’envoyer vos fichiers
à Google, un plafond de dépenses arrête le traitement au montant fixé, et un projet gardé sur cet
ordinateur n’est jamais envoyé. Avec l’offre gratuite de Google, Google peut utiliser ce que vous
envoyez pour améliorer ses produits : prenez une clé payante pour ce qui doit rester privé.

### Sur un serveur à vous {#sur-un-serveur-a-vous}

Une décision rapide peut aussi passer par un modèle de décision de votre propre serveur, ajouté
dans **Paramètres** › **Ollama et autres serveurs** ([Ollama et autres serveurs](other-servers.md)) :

- **Le serveur de `llama.cpp`** (`llama-server`) à partir de la version 1.2.0, ou **Ollama** à
  partir de la version 0.35.0, avec un modèle de décision chargé ou téléchargé. Les deux
  répondent au même genre de demande ; Kalamu reconnaît lequel il interroge quand vous ajoutez le
  serveur.
- **D’abord un essai.** Quand le serveur dit qu’un modèle est un modèle de décision, Kalamu lui
  pose des questions sur une courte lettre inventée, dont il connaît les réponses ; un modèle dont
  le serveur dit qu’il lit les images voit ensuite une petite image qui porte un nombre. Seul un
  modèle qui répond comme attendu est proposé : sa ligne indique **Répond aux décisions
  rapides**, **Oui**, *proposé pour les décisions rapides sur des textes*, ou *proposé pour les
  décisions rapides sur des textes, des images et des pages de PDF*. Pour un serveur ajouté avant
  que Kalamu sache faire cet essai, choisissez **Essayer de nouveau** à côté de lui dans **Vos
  serveurs**.
- **Ce qu’il lit.** Les fichiers texte et, s’il a lu l’image de l’essai, les images et les pages
  de PDF. Une page de PDF part comme une image dessinée par Kalamu, pas plus grande que le **Plus
  grand côté d’une image** du modèle, jamais comme couche texte. Les enregistrements et les
  vidéos ne sont pas envoyés. Au plus 64 questions sont posées à chaque fichier en une demande.
  Il n’y a pas de **Niveau de détail** à choisir.
- **Ce qui est envoyé, et à qui.** Chaque fichier et les questions vont à votre serveur seul,
  comme pour ses autres travaux : un serveur sur cet ordinateur garde tout sur cet ordinateur ;
  pour un serveur sur le réseau, Kalamu demande une fois avant d’y envoyer vos fichiers, en le
  nommant.
- **Ce que cela coûte.** Rien à payer, sauf si vous avez indiqué un prix pour le modèle :
  l’estimation et le coût du traitement le disent comme pour les autres travaux du serveur.
- **Un projet gardé sur cet ordinateur** ne peut recevoir de réponses que d’un serveur sur cet
  ordinateur. Un serveur sur le réseau, ou dont vous avez dit que l’adresse mène à un autre
  ordinateur (un tunnel SSH), se voit refuser ses documents avant tout envoi.
- Les réponses sont lues comme des probabilités seulement, comme celles de Google : Kalamu
  calcule lui-même la réponse et à quel point le modèle en est sûr, de la même façon pour les
  deux.

## Lire les réponses

Pendant le traitement et une fois qu’il est fini, sa page montre **Réponses** : un tableau avec
une ligne par fichier et une colonne par question. Chaque case donne la réponse et à quel point
le modèle en est sûr, de 0 à 1 :

- pour une question oui ou non, *Oui* ou *Non* et la probabilité de cette réponse ; pour un
  fichier de plusieurs pages, la page d’où elle vient : celle qui a le plus de chances de dire
  oui ;
- pour un choix, le choix le plus probable et sa probabilité ;
- pour une échelle, le niveau le plus probable, sa probabilité et le niveau moyen.

Deux mises en garde, rappelées au-dessus du tableau. Une probabilité est l’avis du modèle, pas
une certitude. Et pour un fichier de plusieurs pages, un oui ou non montre la page qui a le plus
de chances de dire oui : ce n’est pas une probabilité pour le fichier entier.

![Tableau des réponses d’une décision rapide montrant chaque fichier en ligne avec les probabilités pour les questions oui/non, à choix et d’échelle](../images/fr/quick-decision-table.png)
*Réponses : une ligne par fichier, avec chaque réponse et sa probabilité, et Exporter les réponses en dessous.*

Cliquez sur l’en-tête d’une colonne pour trier les lignes (par nom de fichier, ou par la réponse
et à quel point le modèle en est sûr), une fois de plus pour inverser l’ordre ; les en-têtes sont
des boutons, atteints avec Tab et actionnés avec Entrée ou Espace. Cliquez sur le nom d’un
fichier pour voir chacune de ses pages avec ses propres réponses et la probabilité de chaque
choix ou niveau. Une page que Google a refusé de lire est signalée dans sa ligne (*1 page
refusée par le fournisseur*), et sur la page elle-même par *Refusé par le fournisseur*, au lieu
d’une réponse vide ; une page en échec est signalée aussi.

**Exporter les réponses** écrit de nouveau tout le tableau dans un dossier de votre choix, en
tableau CSV, en classeur Excel ou en JSON : choisissez le **Format**, puis **Exporter…**. Le
traitement écrit aussi, à sa fin, les formats choisis dans Nouveau traitement à côté de vos
fichiers. Une décision rapide n’a pas de texte à relire ni à corriger : ses fichiers n’ont donc
pas de bouton **Relire**.

Dans les fichiers CSV et Excel, la première colonne se nomme `file`. Si une question porte la
clé `file`, cette colonne devient `.file` pour qu’un script puisse lire le nom du fichier et la réponse.

## Trier et décider {#trier-et-decider}

Au-dessus des réponses, deux choix changent leur affichage : **Tableau**, le tableau ci-dessus,
choisi d’abord, et **Trier et décider**, qui trie les fichiers selon une question pour que vous
puissiez en garder ou en écarter beaucoup d’un coup.

Choisissez la question dans **Trier selon** (et, pour un choix, l’**Option** dont la probabilité
compte). Les fichiers apparaissent en cartes, du plus probable au moins probable : chacune avec sa
page (pour un fichier de plusieurs pages, celle d’où vient son oui ; un fichier texte montre sa
première ligne), son nom, le nombre selon lequel il est trié (*Oui : 0,93*, *letter : 0,81*, ou
*Niveau moyen 2,4* pour une échelle) et son groupe, écrit en toutes lettres et marqué d’une
icône : *Gardé*, *À vérifier* ou *Écarté*. Un long traitement montre ses premières cartes, et
**Afficher … de plus** les suivantes.

Deux **Seuils** répartissent les fichiers :

- **Garder à partir de** : un fichier dont le nombre l’atteint ou le dépasse est gardé ;
- **Écarter en dessous de** : un fichier dont le nombre est plus bas est écarté ;
- entre les deux, un fichier reste à vérifier à la main. Avec les deux seuils à la même valeur,
  rien ne reste à vérifier.

Pour un oui ou non et un choix, les seuils sont des probabilités, de 0 à 1 ; pour une échelle, des
niveaux moyens, de 1 au nombre de niveaux. Déplacez chacun avec son curseur (les flèches le
déplacent d’un pas, Page précédente et Page suivante d’un dixième) ou tapez-le dans sa case. Les
nombres en dessous suivent : *Gardés : 812 · À vérifier : 97 · Écartés : 3 104*. Déplacer un seuil
ne décide rien tant que vous n’appliquez pas. Un fichier dont toutes les pages ont été refusées
par Google ou sont en échec n’a pas de réponse et reste toujours à vérifier, jamais décidé à votre
place ; de même pour un fichier dont une page n’a pas été lue, sauf si son oui atteint déjà le
seuil du haut.

**Afficher** › **Seulement à vérifier** liste les fichiers entre les deux seuils. Sur chaque
carte, **Garder** ou **Écarter** décide de ce fichier vous-même, et **Pages** ouvre ses pages et
leurs probabilités, comme une ligne du tableau. Cliquer de nouveau sur le même bouton retire
votre décision.

![Vue Trier et décider avec les curseurs Garder à partir de et Écarter en dessous de, les comptes en direct et les cartes classées par probabilité](../images/fr/quick-decision-sort.png)
*Trier et décider : réglez les deux seuils, suivez les comptes en direct et appliquez les étiquettes Gardé et Écarté au projet.*

**Appliquer…** donne l’étiquette *Gardé* aux fichiers gardés et *Écarté* aux fichiers écartés,
les étiquettes que donne un [tri des documents](projects.md#documents-et-collections), après une
confirmation qui dit combien et dans quel projet. Les fichiers à vérifier gardent la décision
qu’ils avaient, sauf si vous cochez **Retirer Gardé ou Écarté des fichiers à vérifier**. Une
décision que vous avez prise à la main, sur une carte ou sur la page du projet, n’est pas
remplacée par un **Appliquer** suivant, sauf si vous cochez **Remplacer aussi les décisions que
j’ai prises à la main**. Appliquer de nouveau avec d’autres seuils met les étiquettes à jour.
Chaque application est gardée comme mémo sur le traitement dans le projet (*Quick decision: …*),
avec la question, l’option, les deux seuils, les nombres, la date et le modèle exact d’où viennent
les réponses, pour qu’une section de méthode puisse dire comment le tri a été fait. Les mémos
s’affichent sous les cartes, où vous pouvez ajouter les vôtres, et **Exporter les mémos (.md)…**, sur la page d’un
document, les écrit avec les autres mémos du projet.

Pour garder et écarter, les fichiers du traitement doivent être des documents d’un projet : c’est
le cas d’un traitement lancé sur les documents d’un projet, et un traitement lancé sur des
fichiers s’ajoute à un projet depuis la page du projet avec **Ajouter un traitement existant**.
Sans projet, la vue le dit, et les nombres restent à lire.

Les étiquettes servent ensuite comme après un tri des documents : sur la page du projet, le filtre
de l’étiquette **Gardé** montre les documents gardés, et vous pouvez
[lancer un traitement sur cette sélection](projects.md#documents-et-collections), par exemple
pour ne transcrire que les pages gardées. Vous pouvez y changer chaque étiquette ensuite.

### Vérifier les seuils sur un échantillon {#verifier-les-seuils-sur-un-echantillon}

À partir de quelle certitude peut-on se fier au modèle ? **Vérifier les seuils sur un
échantillon…** répond avec vos propres fichiers. Il faut que ce soient les documents d’un projet.

1. Choisissez combien de **Fichiers à décider**. Kalamu les prend à intervalles réguliers, de la
   réponse la plus basse à la plus haute, pour qu’ils montrent où le modèle commence à se tromper.
   Ce sont les mêmes à chaque fois.
2. Décidez de chacun avec **Garder** ou **Écarter**, après avoir regardé sa page. La réponse du
   modèle est cachée, pour qu’elle ne vous influence pas.
3. Lisez ce que les deux seuils classent bien parmi les fichiers décidés : combien d’erreurs parmi
   les **Gardés** et les **Écartés**, et jusqu’où cette part peut aller parmi tous vos fichiers.
   Un petit échantillon dit peu de chose : aucune erreur sur 10 en laisse encore possible plus
   d’une sur quatre. **Tous les seuils** donne les nombres à chaque valeur.
4. Réglez **Part d’erreurs acceptée, au plus** : Kalamu indique les deux seuils qui, pour cette
   part, vous laissent le moins de fichiers à vérifier. **Utiliser ces seuils** règle les curseurs.
   Rien n’est décidé pour autant : il reste à cliquer sur **Appliquer…**.

Vous pouvez décider d’autres fichiers quand vous voulez ; les nombres suivent. Quand vous
appliquez, le mémo dit aussi combien de fichiers vous avez décidés à la main et ce que
l’échantillon a montré, pour votre section de méthode. Vérifier n’envoie rien et ne coûte rien.

Un seuil vaut pour le jeu de questions et le modèle tels qu’ils étaient : un seuil qui a bien trié
une boîte peut ne pas convenir à une autre question ni à une autre version du modèle. Quand les
réponses d’un traitement viennent de plus d’un modèle exact (un traitement repris après que
Google a changé le modèle derrière son nom), la vue le dit avant que vous appliquiez. Trier et
appliquer n’envoient rien et ne coûtent rien : les réponses sont déjà sur cet ordinateur, et un
projet gardé sur cet ordinateur peut le faire aussi.

## Jeux de questions

Les jeux de questions sont rangés à côté des prompts : ouvrez **Prompts** dans la barre latérale,
puis l’onglet **Jeux de questions**. La liste de gauche contient vos jeux enregistrés ; celui que
vous choisissez s’ouvre à droite. Faire, modifier et partager des jeux de questions n’envoie rien
nulle part : ils restent sur cet ordinateur jusqu’à ce qu’un traitement les pose.

![Onglet Prompts › Jeux de questions montrant un jeu enregistré avec son nom, sa description et ses questions fermées](../images/fr/quick-decision-questions.png)
*Prompts › Jeux de questions : préparez des questions oui/non, à choix ou d’échelle réutilisables sur vos corpus.*

### Faire un jeu de questions

1. Cliquez sur **Nouveau jeu de questions**. Il commence avec une question et le nom *Mes
   questions* : donnez-lui un **Nom** que vous reconnaîtrez et, si vous le souhaitez, une
   **Description**. Un nouveau jeu n’en remplace jamais un autre : si son nom est pris, il est
   enregistré sous *Mes questions (2)*.
2. Écrivez la première **Question** telle que le modèle doit la lire, par exemple *Cette page
   est-elle manuscrite ?*.
3. Choisissez sa **Réponse** : **Oui ou non**, **Un choix parmi plusieurs** ou **Une échelle**
   (chacune est décrite plus bas).
4. Cliquez sur **Ajouter une question** pour chaque question suivante. **Monter la question 2**,
   **Descendre la question 2** et **Retirer la question 2** (les flèches et la croix à côté de
   chaque question) les mettent dans l’ordre ou en retirent une.
5. Cliquez sur **Enregistrer**. Si quelque chose empêche d’enregistrer le jeu, la phrase qui dit
   quoi apparaît à côté, et le curseur s’y place.

**Dupliquer** fait une copie du jeu à modifier sans toucher au premier, et **Supprimer** l’efface
une fois que vous avez confirmé. Les traitements déjà faits gardent les questions qu’ils ont
posées.

### Les trois sortes de questions

**Oui ou non.** *Cette page est-elle manuscrite ?* Deux champs facultatifs, **Ce que veut dire
« oui » (facultatif)** et **Ce que veut dire « non » (facultatif)**, disent ce que signifie chaque
réponse quand la question ne le dit pas d’elle-même : par exemple *La plus grande partie du texte
est écrite à la main*. La réponse est la probabilité d’un oui.

**Un choix parmi plusieurs.** *De quelle sorte de document s’agit-il ?*, avec des **Choix** comme
*lettre*, *rapport* et *formulaire imprimé*. Chaque choix a un nom et, au besoin, ce qu’il veut
dire (*Un formulaire imprimé, puis rempli à la main*). Une question prend de 2 à 255 choix ;
**Ajouter un choix** en ajoute un, et les flèches et la croix à côté de chacun le déplacent ou le
retirent. La réponse donne une probabilité pour chaque choix.

**Une échelle.** *Cette page est-elle lisible ?*, avec des **Niveaux, du plus bas au plus haut**
comme *Illisible*, *Difficile à lire* et *Facile à lire*. Une échelle a de 2 à 10 niveaux, chacun
décrit en quelques mots ; **Ajouter un niveau** en ajoute un. Dix est le maximum pour qu’un jeu
fonctionne avec tous les modèles de décision, dont certains n’en prennent pas plus. La réponse
donne une probabilité pour chaque niveau.

### Bien écrire ses questions

- **Demandez ce que le fichier seul permet de dire.** Le modèle voit la page, l’image ou le texte,
  rien d’autre à son sujet.
- **Nommez les choix avec des mots simples.** Le modèle lit le nom de chaque choix et ce qu’il
  veut dire : *formulaire imprimé* fonctionne mieux que *FI*.
- **Gardez le jeu tel quel une fois que vous vous fiez à ses réponses.** Ajouter ou retirer une
  question modifie un peu les autres réponses : un seuil que vous avez choisi (garder les pages
  au-dessus de 0,8, par exemple) vaut pour le jeu tel qu’il était quand vous l’avez choisi. Pour
  essayer une variante, **Dupliquez** le jeu et modifiez la copie.

### Le nom dans les exports

Sous **Options avancées**, chaque question a un **Nom dans les exports** : la colonne qui contient
ses réponses dans les tableaux exportés, par exemple `cette_page_est_elle_manuscrite`. Laissez-le
vide et Kalamu en donne un à partir du texte de la question quand le jeu est enregistré. Le modèle
ne le voit jamais. Une fois donné, il reste le même si vous reformulez la question, si bien que les
exports faits avant et après correspondent toujours ; ne le changez que si vous voulez un autre nom
de colonne. Il peut contenir des lettres, des chiffres, `-` et `_`, jusqu’à 64, sans espace ni
accent.

### Partager un jeu de questions

**Exporter…** écrit le jeu choisi dans un fichier à envoyer à un collègue ou à garder avec vos
données. **Importer…** ajoute les jeux d’un tel fichier comme jeux à vous, sous un nouveau nom
quand l’un des vôtres porte déjà le sien : un import ne remplace jamais les vôtres. Un fichier de
prompts est refusé ici, et un fichier de jeux de questions est refusé par **Importer…** des prompts.

En ligne de commande, `kalamu-cli questions` fait tout cela :
voir [Modèles, configurations et chaînes de traitement](command-line-pipelines.md#jeux-de-questions).
