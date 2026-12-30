---
title: Paramètres, serveurs et stockage
nav: Paramètres et stockage
lede: Changer les paramètres de Kalamu, enregistrer et tester des clés, ajouter vos propres serveurs, télécharger des modèles hors ligne, voir ce qu’a coûté votre travail et prendre soin du dossier des données, depuis un terminal.
description: Enregistrer des clés, ajouter des serveurs, télécharger des modèles, suivre les dépenses et prendre soin du dossier des données depuis un terminal, avec kalamu-cli.
---

[English](../command-line-settings.md)

Ces commandes font ce que font les **Paramètres** de l’application, avec le même code : un
changement fait ici apparaît dans l’application. Ce que [la ligne de commande](command-line.md) dit
une fois pour toutes vaut ici : comment se désignent les choses, la confirmation demandée et
`--yes`, et <kbd>Ctrl</kbd>+<kbd>C</kbd>.

## Les paramètres (`settings`) {#parametres-settings}

`settings` liste chaque paramètre que garde l’application, avec sa valeur, son libellé dans
l’application et ce qu’il accepte. `settings set <NAME> <VALUE>` en change un, vérifié comme le
vérifierait le contrôle de l’application.

```bash
kalamu-cli settings
kalamu-cli settings set concurrency 4                    # pages envoyées en même temps
kalamu-cli settings set requests_per_minute.gemini 15    # requêtes par minute, au plus
kalamu-cli settings set default_ceiling_usd 2.50         # Arrêter un traitement à ($US)
kalamu-cli settings set month_ceiling_usd none           # Arrêter tout travail dans un mois à ($US)
kalamu-cli settings set pause_past_estimate on
```

Une valeur est un nombre, `on` ou `off`, l’un des choix que liste `settings`, ou `none` pour un
paramètre qui peut rester vide. Les valeurs sont gardées comme l’application les garde : de 1 à 8
pages à la fois, une limite par minute de 10 000 au plus (`0` ou `none` pour aucune limite), un
montant en centimes entiers (`none`, `0` ou moins pour aucun plafond).
`requests_per_minute.<provider>` fixe la limite d’un seul fournisseur.

- `theme`, `language` et `currency` (**Thème** et **Langue de l’interface** dans **Paramètres ›
  Général**, et **Devise d’affichage** dans **Paramètres › Dépenses**) se changent, mais ce sont
  ceux de la fenêtre : les messages de `kalamu-cli` restent en anglais et les montants en dollars
  américains. `language` choisit aussi la langue d’une synthèse ou d’une note de préparation quand
  `--language` n’est pas donné ([Les thèmes entre entretiens](command-line-projects.md#themes)).
- L’emploi du processeur graphique par les moteurs hors ligne est un paramètre :

  ```bash
  kalamu-cli settings set ocr_graphics_processor on
  ```

- Le consentement à envoyer vos fichiers à un fournisseur se donne dans l’application seulement ;
  `--allow-send` accepte pour une exécution ([Envoyer vos fichiers](command-line.md#envoyer-vos-fichiers)).
- Quelques paramètres listés n’ont pas de contrôle dans l’application (les formats et le dossier
  dont part Nouveau traitement, les choix d’export) et ne se changent pas ici non plus.

## Les clés (`keys`) {#cles}

`keys` liste chaque fournisseur avec la provenance de sa clé : une variable d’environnement, le
trousseau du système, aucune, ou aucune nécessaire (un moteur hors ligne). Les autres actions font
ce que font **Enregistrer**, **Tester** et **Retirer** dans **Paramètres › Clés d’API**.

```bash
kalamu-cli keys save gemini      # demande la clé sans l’afficher
kalamu-cli keys test gemini      # demande à Gemini quels modèles la clé ouvre
kalamu-cli keys remove gemini
```

- `keys save <PROVIDER>` lit la clé tapée à l’invite, qui ne s’affiche pas, ou sur l’entrée standard
  dans un script (`kalamu-cli keys save gemini < cle.txt`), jamais en argument, que l’historique de
  votre shell garderait. La clé est vérifiée comme l’application la vérifie (une espace ou un
  caractère invisible collé avec elle est refusé) et enregistrée là où l’application la lit : le
  Gestionnaire d’identification sous Windows, le Trousseau sous macOS, le trousseau de votre bureau
  sous Linux.
- `keys test <PROVIDER>` envoie la clé à ce fournisseur seulement, qui répond avec les modèles
  qu’elle ouvre. Rien d’autre n’est envoyé, et rien n’est payé.
- `keys remove <PROVIDER>` retire la clé du trousseau.

`--no-keychain` refuse `keys save` et `keys remove`. La clé d’un serveur à vous s’enregistre avec
le serveur ([plus bas](#serveurs)).

## Vos serveurs (`servers`) {#serveurs}

`servers` liste les serveurs que vous avez ajoutés, dans l’application ou ici, avec chaque modèle et
ce que son essai a montré qu’il sait faire. Les autres actions font ce que fait **Paramètres ›
Ollama et autres serveurs** ([Ollama et autres serveurs](other-servers.md)).

```bash
kalamu-cli servers find http://192.168.1.20:11434              # ce qui répond là, et ses modèles
kalamu-cli servers add http://192.168.1.20:11434 --name "Labo"  # trouver, essayer chaque modèle, enregistrer
kalamu-cli servers add http://localhost:11434 --name Ollama --model glm-ocr
kalamu-cli servers try Labo                                    # réessayer ses modèles
kalamu-cli servers try Labo --address http://192.168.1.30:11434 # une nouvelle adresse, réessayée
kalamu-cli servers add http://localhost:11435 --name "Mac mini" --another-computer --memory 64
kalamu-cli servers remove Labo
```

- `servers find <ADDRESS>` demande au serveur ce qu’il est et quels modèles il a, sans rien essayer.
  Comme `add` et `try`, elle attend jusqu’à trois minutes un serveur qui ne démarre que si on
  l’interroge.
- `servers add <ADDRESS> --name <NAME>` trouve le serveur, essaie chaque modèle (ou ceux nommés avec
  `--model`, répété ou séparés par des virgules), et enregistre le serveur avec les modèles qui ont
  gagné une tâche. Comme dans l’application, un modèle n’est proposé que pour ce que son essai a
  montré, jamais pour ce que vous déclarez
  ([L’essai, et ce qu’il décide](other-servers.md#lessai-et-ce-quil-décide)). `--at-once` est le
  nombre de requêtes qui lui sont envoyées en même temps, de 1 à 8 (1 par défaut).
- `servers try <SERVER>` réessaie les modèles d’un serveur enregistré (`--model` pour certains, ou un
  nouveau, `--drop` pour en retirer un), et change son nom (`--name`), son adresse (`--address`) ou
  le nombre de requêtes qu’il reçoit à la fois (`--at-once`). Un modèle dont `servers find` dit
  *says it is a decision model* (le serveur le présente comme modèle de décision) passe aussi
  l’essai d’une décision rapide ; s’il le réussit, la ligne du serveur indique *answers quick
  decisions on texts* (ou *on texts, pictures and pages*). Un serveur ajouté avant que cet essai
  existe le passe avec `servers try`
  ([Décision rapide](quick-decision.md#sur-un-serveur-a-vous)). Un modèle qui place le texte de la
  page de l’essai *reads pages and says where their text sits* (il lit les pages et dit où se trouve
  leur texte) : ses traitements acceptent `--format alto`, `page-xml` et `searchable-pdf`
  ([Soma sur un serveur à vous](other-servers.md#soma-sur-un-serveur-a-vous)).
- `--another-computer` (à `add` ou `try`) dit qu’une adresse de cet ordinateur mène à un
  autre ordinateur, comme le bout d’un tunnel SSH, ce que fait dans l’application la case **Cette
  adresse mène à un autre ordinateur (par exemple un tunnel SSH)**
  ([Ollama sur un autre ordinateur, par un tunnel SSH](other-servers.md#ollama-sur-un-autre-ordinateur-par-un-tunnel-ssh)) :
  le serveur compte alors comme sur le réseau, son consentement est demandé, et un projet gardé sur
  cet ordinateur lui est refusé. `--memory <GB>` donne la mémoire de ce serveur, qu’Ollama ne dit
  pas ; `try --no-memory` l’oublie, et `try --this-computer` décoche la case. `servers` dit où est
  chaque serveur (*on this computer*, *on another computer*, *on the network*) et sa mémoire.
- `servers remove <SERVER>` retire le serveur et sa clé ; ses traitements et ses résultats restent.
  La commande demande d’abord, ou prend `--yes`.

**Ce qu’envoie un essai.** Chaque modèle reçoit les petits textes, l’image et la page fournis avec
Kalamu, rien de ce qui est à vous. Un modèle qui ne gagne aucune tâche n’est pas enregistré, et un serveur
sans un tel modèle ne l’est pas du tout. Un essai ne dure que le temps de la commande : trouver,
essayer et enregistrer sont donc une seule commande ; <kbd>Ctrl</kbd>+<kbd>C</kbd> l’arrête, et rien
n’est enregistré.

**Une nouvelle adresse, la case cochée ou décochée, ou un serveur retiré,** retire le consentement que vous aviez donné à la
recherche par le sens d’un projet pour envoyer son texte à ce serveur, comme dans l’application. Les
limites et les prix d’un modèle, sous **Plus de choix**, se règlent dans l’application.

**Un serveur qui demande une clé.** Ajoutez `--asks-key` (à `find`, `add` ou `try`), et
`kalamu-cli` lit la clé comme `keys save`, tapée sans s’afficher ou sur l’entrée standard, jamais en
argument. Elle ne va qu’à ce serveur, enregistrée dans le trousseau du système.
`servers try --new-key` la remplace, et `--no-key` la retire. Si l’enregistrement échoue
lors d’un changement d’adresse, vérifiez l’adresse avec `kalamu-cli servers` avant de saisir
à nouveau la clé. Si le trousseau est verrouillé, la nouvelle adresse peut être enregistrée
sans sa clé.

## Ollama sur cet ordinateur (`ollama`) {#ollama}

`ollama` dit si Ollama répond à son adresse habituelle sur cet ordinateur
(`http://localhost:11434`) et s’il fait partie de vos serveurs, puis liste les modèles que Kalamu
lui suggère et qu’il n’a pas encore, avec leur usage et leur taille à télécharger, comme
**Paramètres › Ollama et autres serveurs**
([Ajouter Ollama sur cet ordinateur](other-servers.md#ajouter-ollama-sur-cet-ordinateur)).

```bash
kalamu-cli ollama
kalamu-cli ollama pull gemma4:e2b
kalamu-cli servers add http://localhost:11434 --name Ollama
```

`ollama pull <MODEL>` demande à Ollama de télécharger l’un d’eux, après avoir vérifié que le disque
où Ollama garde ses modèles a la place, et montre l’avancement. Le téléchargement est celui
d’Ollama, depuis ollama.com : Kalamu n’envoie à Ollama que le nom du modèle.
<kbd>Ctrl</kbd>+<kbd>C</kbd> l’arrête ; Ollama garde ce qui est arrivé, et relancer `pull` reprend
de là. Ajoutez ensuite le modèle avec `servers add`, ou avec `servers try` si Ollama est déjà ajouté.

`--server <SERVER>` interroge plutôt un serveur Ollama enregistré, par son nom ou son identifiant,
dont l’adresse est sur cet ordinateur, comme le bout d’un tunnel SSH (un serveur du réseau est
refusé, comme dans l’application) :

```bash
kalamu-cli ollama --server "Mac mini"
kalamu-cli ollama pull gemma4:26b --server "Mac mini"
```

Pour un serveur dont vous avez dit qu’il mène à un autre ordinateur, les modèles proposés sont
signalés comme tenant ou non dans sa mémoire quand vous l’avez donnée (`servers add --memory`), et
aucun n’est recommandé sinon ; le modèle est téléchargé par l’Ollama du serveur et gardé sur le
disque du serveur, dont Kalamu ne vérifie pas la place. Quand le serveur ne peut pas joindre
ollama.com, `kalamu-cli` le dit, avec les mots d’Ollama.

## Les modèles hors ligne (`offline`) {#hors-ligne}

`offline` affiche d’abord la mémoire et le processeur graphique détectés (`offline_hardware` avec
`--json`), puis liste les fichiers de chaque moteur hors ligne comme **Paramètres › Modèles hors
ligne**, avec pour chacun son estimation vert / jaune / rouge (`comfortable`, `slow or tight`, ou
`too large for this computer`) et la mémoire recommandée ([Travailler hors ligne](offline.md)).

```bash
kalamu-cli offline
kalamu-cli offline download gemma-4-12b
kalamu-cli offline download whisper-large-v3-turbo
kalamu-cli offline remove whisper-large-v3-turbo
```

`offline download <MODEL>` télécharge un modèle depuis la même source épinglée que l’application
(Hugging Face ou GitHub), vérifie sa taille et son SHA-256 avant qu’il ne serve, et montre
l’avancement. Si le modèle dépasse la mémoire de cet ordinateur (estimation rouge), la commande
demande d’abord confirmation, ou prend `--yes`. <kbd>Ctrl</kbd>+<kbd>C</kbd> l’arrête ; ce qui est
arrivé est gardé, et le `offline download` suivant reprend de là. `offline remove <MODEL>` retire un
modèle téléchargé, et ce qu’un téléchargement inachevé en avait gardé ; la commande demande d’abord,
ou prend `--yes`.

Le modèle des décisions rapides, `d1-2b` de Liquid AI, n’est pas sous une licence libre. `offline`
nomme sa licence, la *LFM Open License v1.0*, avec son adresse, et dit sa limite en mots simples
(tout le monde pour un travail non commercial ; l’usage commercial seulement sous 10 millions de
dollars américains de chiffre d’affaires annuel, sauf pour l’usage non commercial ou de recherche
d’une association à but non lucratif reconnue), et `offline download d1-2b` le redit avant de
commencer ; avec `--json`, une ligne `offline_licence` porte la même chose.

## Les dépenses (`spending`) {#depenses}

`spending` additionne ce qu’a coûté votre travail, comme **Paramètres › Dépenses**, par mois,
fournisseur, modèle et projet, à partir du relevé que Kalamu tient sur cet ordinateur de chaque
appel payé ([Ce que vous avez dépensé, mois par mois](costs.md#ce-que-vous-avez-depense)).

```bash
kalamu-cli spending --year 2026
kalamu-cli spending export --year 2026
```

- `--year <YEAR>` garde une seule année.
- `spending export [FILE]` fait ce que fait **Exporter en tableur…** : chaque ligne de ce relevé
  dans un classeur, avec un CSV à côté. Le classeur s’appelle `Kalamu spending.xlsx`, dans le
  dossier courant, ou `Kalamu spending 2026.xlsx` avec `--year 2026`, sauf si vous nommez le fichier.
  Un classeur déjà présent n’est remplacé qu’avec `--replace`, et un fichier à vous à côté n’est
  jamais remplacé : le CSV prend alors le nom libre suivant.

## Le dossier des données (`storage`, `copies`) {#dossier-des-donnees}

`storage` montre ce que montre **Paramètres › Stockage** : le dossier des données, la place que
prend chacune de ses parties et ce qui reste libre sur son disque
([Ce que Kalamu garde](data.md#ce-que-kalamu-garde-et-la-place-que-cela-prend)).

```bash
kalamu-cli storage
kalamu-cli storage unused
kalamu-cli storage clear-unused --yes
kalamu-cli storage clear-listening
```

- `storage unused` compte les réponses enregistrées qu’aucun traitement ne détient (celles des
  traitements supprimés, et celles que vos projets ont demandées hors d’un traitement : synthèses,
  préparations d’entretien, réponses à partir des passages trouvés), et la place qu’elles
  prennent ; `storage clear-unused` les supprime, comme **Supprimer les résultats inutilisés**,
  après avoir demandé (ou avec `--yes`). Redemander la même chose serait payé de nouveau.
- `storage clear-listening` supprime les copies d’enregistrements converties pour l’écoute, comme
  **Vider les copies pour l’écoute** ; elles sont refaites, sans frais, quand on en écoute une.

Déplacer le dossier des données reste dans l’application.

### Les copies de sécurité (`copies`) {#copies-de-securite}

`copies` liste les **Copies de sécurité** de la base des traitements, et le second endroit où va
aussi la plus récente ([Les copies de sécurité de votre travail](data.md#les-copies-de-securite-de-votre-travail)).

```bash
kalamu-cli copies
kalamu-cli copies second-place E:/copies-kalamu --check
kalamu-cli copies second-place E:/copies-kalamu
kalamu-cli copies bring-in D:/recuperees/jobs-daily-2026-12-01-093000.sqlite
```

- `copies second-place <FOLDER>` fait ce que fait **Garder aussi une copie dans un autre
  dossier…** : il vérifie le dossier (en refusant un dossier situé dans le dossier des données, ou
  un dossier que le système supprime avec l’application), dit qui le synchronise d’après son chemin,
  vous demande (ou prend `--yes`), puis y garde désormais la copie la plus récente et l’envoie
  aussitôt. Kalamu garde sa copie dans un dossier à lui à l’intérieur. `--check` vérifie seulement,
  sans rien écrire ; `--none` renonce au second endroit (la copie qui s’y trouve reste). Tant qu’un
  projet est gardé sur cet ordinateur, aucune copie n’en sort : la commande est refusée.
- `copies bring-in <FILE>` fait ce que fait **Ouvrir une copie venue d’un autre dossier…** : la copie
  (un fichier `jobs-….sqlite`) est copiée dans le dossier des copies et vérifiée d’abord, et un
  fichier qui n’est pas une base des traitements, qui vient d’un Kalamu plus récent ou qui est abîmé
  est refusé. L’ouvrir à la place de votre base des traitements se fait dans l’application, qui le
  propose et redémarre dessus.

## Diagnostic et version (`diagnostics`, `about`) {#diagnostic-et-version}

`diagnostics` liste ce que contiendrait un fichier de diagnostic, et `diagnostics save [FILE]`
l’écrit, comme **Enregistrer un fichier de diagnostic…** dans **Paramètres › À propos**
([Signaler un problème](help.md#signaler-un-problème)).

```bash
kalamu-cli diagnostics
kalamu-cli diagnostics save
kalamu-cli about
```

Le fichier s’appelle `kalamu-diagnostics.zip`, dans le dossier courant, sauf si vous en nommez un
autre, et un fichier déjà présent n’est remplacé qu’avec `--replace`. Il contient les journaux
récents de l’application, chaque ligne réduite de la même façon que dans l’application, les versions
et vos paramètres. Il ne contient jamais vos documents, vos prompts, vos réponses, vos clés, votre
nom d’utilisateur, ni les noms et adresses de vos serveurs, et Kalamu n’envoie rien : joignez
vous-même le fichier à votre signalement. Il lui manque ce que seule la fenêtre connaît (sa vue web,
les moteurs hors ligne qu’elle a trouvés).

`about` donne cette version, le dossier des données et celui des journaux, et nomme une version plus
récente quand la liste des modèles en usage en nomme une (lancez d’abord `models --refresh` pour
avoir la liste la plus récente).
