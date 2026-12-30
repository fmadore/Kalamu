---
title: Ollama et autres serveurs
lede: Votre université fait peut-être tourner des modèles d’IA pour ses membres, ou un ordinateur plus puissant de votre bureau fait tourner Ollama. Kalamu peut se servir de leurs modèles, après avoir essayé chacun.
description: Utiliser dans Kalamu les modèles d’Ollama, de LM Studio, de vLLM ou d’un serveur universitaire, ici ou par un tunnel SSH, et savoir où vont vos fichiers.
---

[English](../other-servers.md)

## Quand cela vaut la peine

- **Votre établissement propose un service** qui lui est propre, en général à une adresse « de
  type OpenAI », et vous avez le droit, ou la consigne, d’y envoyer vos documents plutôt qu’à
  une entreprise.
- **Un autre ordinateur de votre bureau fait tourner Ollama**, avec plus de mémoire ou une
  meilleure carte graphique que le vôtre.
- **Vous voulez un modèle plus grand que ceux que Kalamu fait tourner lui-même** dans
  [Modèles hors ligne](offline.md), et votre ordinateur a la mémoire nécessaire.

Sinon, inutile de vous en occuper : les [modèles hors ligne](offline.md) de Kalamu ne demandent
aucun réglage, et les quatre fournisseurs en ligne lisent les scans difficiles et l’écriture
manuscrite mieux que la plupart des modèles qu’une seule machine peut faire tourner. Essayez
quelques-unes de vos pages avant d’y faire passer toute une collection.

Les autres serveurs n’apparaissent pas dans Nouveau traitement tant que vous n’en avez pas
ajouté un.

## Avant de commencer

**Le service d’une université ou d’un centre de calcul** vous donne son adresse, et le plus
souvent une clé. Demandez à la personne qui le gère quels modèles lisent les images, puis
passez à [Ajouter un serveur, étape par étape](#ajouter-un-serveur-etape-par-etape).

### LM Studio

[LM Studio](https://lmstudio.ai) fait tourner des modèles sous Windows, macOS et Linux avec une
interface graphique. Activez son serveur local (dans l’onglet **Developer**) : par défaut, il
répond à `http://localhost:1234` et ne demande pas de clé. Chargez le modèle voulu et réglez sa
longueur de contexte dans LM Studio avant de cliquer sur **Se connecter** dans Kalamu — ou
laissez le chargement à la demande activé pour qu’il charge le modèle au premier essai.

Kalamu lit la liste enrichie de LM Studio en plus de celle de type OpenAI : il sait quels modèles
sont *chargé* ou *non chargé*, lesquels lisent les images et la longueur de contexte de chaque
modèle chargé, tandis que les modèles de plongements restent sous **Non proposés pour le
travail**, car Kalamu n’utilise que ceux d’Ollama pour la recherche par le sens.

### Unsloth Studio

[Unsloth Studio](https://unsloth.ai) lance un serveur de type OpenAI (`unsloth studio run`) à
`http://localhost:8888` par défaut. Si l’authentification est activée, copiez la clé affichée
dans ses réglages, cochez **Ce serveur demande une clé** dans Kalamu et collez la **Clé**.

Kalamu voit quel modèle est *chargé* et lesquels sont *non chargé*, lit la longueur de contexte
du modèle chargé et s’il accepte les images, sans la confondre avec le maximum d’entraînement du
modèle. Un modèle non chargé échoue si *Switch model by request* est désactivé dans Unsloth
Studio : cochez le modèle chargé ou activez ce réglage dans Unsloth Studio. Si vous lancez
Unsloth Studio avec `--secure` (tunnel Cloudflare), saisissez son adresse `https://` plutôt que
`localhost` : Kalamu le traite alors comme un serveur sur le réseau et demande accord avant
d’envoyer vos fichiers.

### Le serveur de `llama.cpp` (`llama-server`)

`llama-server` répond à `http://localhost:8080` par défaut. Pour un modèle qui lit des pages,
lancez-le avec `--mmproj <fichier-mmproj>` en plus du modèle ; si vous le protégez avec
`--api-key`, cochez **Ce serveur demande une clé** dans Kalamu et collez la clé.

Kalamu fonctionne avec `llama-server` aussi bien avec un seul modèle qu’en mode routeur
(`--models-preset`), en lisant le contexte de chaque modèle et s’il est *chargé* ou *non
chargé* sans déclencher le chargement des modèles au repos lors de la connexion.

Les autres serveurs de type OpenAI (vLLM, Jan, KoboldCpp, LocalAI) s’ajoutent de la même
manière sous [Ajouter un serveur, étape par étape](#ajouter-un-serveur-etape-par-etape).

**Ollama** est gratuit et fonctionne sous Windows 10 ou 11, macOS 14 ou plus récent et Linux.
C’est un programme qui fait tourner des modèles sur votre propre ordinateur ; Kalamu
s’adresse ensuite à lui. Installez-le (étape 1), et Kalamu peut faire le reste sans
terminal : il trouve Ollama, l’ajoute et lui demande de télécharger un modèle (voir
[Ajouter Ollama sur cet ordinateur](#ajouter-ollama-sur-cet-ordinateur)). Les étapes 2 à 4
ci-dessous font la même chose à la main, pour qui préfère un terminal ou veut un modèle que
Kalamu ne propose pas.

### 1. Installer Ollama

Téléchargez-le sur [ollama.com](https://ollama.com) et installez-le comme n’importe quel
programme. Il tourne ensuite en arrière-plan, avec son icône dans la zone de notification sous
Windows et dans la barre des menus sur un Mac ; sous Linux, son programme d’installation en fait
un service qui démarre avec l’ordinateur. Si vous le quittez, rouvrez-le depuis le menu
Démarrer ou le dossier Applications avant de vous en servir dans Kalamu.

### 2. Choisir un modèle adapté à votre ordinateur

Un modèle doit tenir dans la mémoire de votre ordinateur (la mémoire vive, ou la mémoire
unifiée d’un Mac) avec de la marge, sinon il est très lent ou ne fonctionne pas du tout. Pour
lire des pages, il doit aussi lire les images : la bibliothèque d’Ollama marque ces modèles
*vision*. Votre mémoire est indiquée dans **Paramètres › Système › Informations système** sous
Windows, **menu Pomme › À propos de ce Mac** sur un Mac, ou **Paramètres › Système › À propos**
sous Linux (ou `free -h` dans un terminal). Choisissez ensuite :

| Mémoire de votre ordinateur | Un modèle pour commencer | Téléchargement |
| --- | --- | --- |
| 8 Go | `gemma4:e2b` | environ 4,6 Go |
| 16 Go | `gemma4:12b` | environ 8 Go |
| 32 Go | `gemma4:26b` | environ 18,7 Go |
| 64 Go ou plus | `qwen4:35b-a3b` | environ 37 Go |

Un modèle plus grand lit mieux, et plus lentement. Une carte graphique (NVIDIA ou AMD) sous
Windows ou Linux, ou n’importe quel Mac à puce Apple, le rend beaucoup plus rapide ; sans elle, une page
peut prendre plusieurs minutes. Ces noms étaient valables en décembre 2026 et changent
souvent : si l’un a disparu, cherchez un modèle marqué *vision* d’une taille de téléchargement
voisine dans la [bibliothèque de modèles d’Ollama](https://ollama.com/search?c=vision). Un
modèle qui ne lit que du texte peut quand même faire des analyses, des corrections et des
traductions, mais pas lire des pages.

### 3. Télécharger le modèle

Ouvrez un terminal : sous Windows, **Terminal** depuis le menu Démarrer ; sur un Mac,
**Terminal** dans Applications › Utilitaires ; sous Linux, **Terminal** depuis le menu
d’applications de votre bureau. Tapez `ollama pull` suivi du nom du modèle, puis
appuyez sur <kbd>Entrée</kbd>, par exemple :

```
ollama pull gemma4:12b
```

Le téléchargement n’a lieu qu’une fois, affiche sa progression et peut prendre un moment : le
modèle pèse plusieurs Go. Une fois terminé, le modèle reste sur votre ordinateur.

### 4. Vérifier que tout fonctionne

Dans le même terminal, tapez :

```
ollama list
```

La commande affiche les modèles téléchargés. Si elle indique plutôt qu’elle n’a pas pu se
connecter à Ollama, c’est qu’Ollama ne tourne pas : rouvrez-le (étape 1) et réessayez. Vous
pouvez ensuite fermer le terminal.

### Ollama sur un autre ordinateur de votre réseau

Ollama ne répond qu’à son propre ordinateur tant que la personne à qui il appartient ne lui dit
pas le contraire. Sur l’ordinateur où tourne Ollama, réglez `OLLAMA_HOST` sur `0.0.0.0:11434`,
puis quittez Ollama et rouvrez-le :

- **Windows** : dans le menu Démarrer, cherchez *Modifier les variables d’environnement pour
  votre compte*. Sous les variables utilisateur, choisissez **Nouvelle…**, nommez-la
  `OLLAMA_HOST` et donnez-lui la valeur `0.0.0.0:11434`.
- **Mac** : dans Terminal, tapez :

  ```sh
  launchctl setenv OLLAMA_HOST "0.0.0.0:11434"
  ```

- **Linux** : ouvrez les réglages du service d’Ollama :

  ```sh
  sudo systemctl edit ollama.service
  ```

  Ajoutez ces deux lignes et enregistrez :

  ```ini
  [Service]
  Environment="OLLAMA_HOST=0.0.0.0:11434"
  ```

  Puis rechargez et redémarrez Ollama :

  ```sh
  sudo systemctl daemon-reload
  sudo systemctl restart ollama
  ```

[La documentation d’Ollama](https://docs.ollama.com/faq#how-can-i-expose-ollama-on-my-network)
(en anglais) donne le détail. Si le pare-feu de cet ordinateur demande s’il faut laisser Ollama
accepter des connexions, autorisez-le, sur les réseaux privés seulement. Dans Kalamu,
l’adresse est alors `http://<nom ou adresse de cet ordinateur>:11434`.

### Ollama sur un autre ordinateur, par un tunnel SSH

Si vous pouvez vous connecter à l’autre ordinateur par SSH (un serveur de votre établissement,
un ordinateur joint par un VPN), il existe une voie plus sûre que d’ouvrir Ollama au réseau :
laissez Ollama ne répondre qu’à son propre ordinateur, et amenez son port jusqu’au vôtre par SSH.
Dans un terminal, sur votre ordinateur :

```
ssh -L 11435:127.0.0.1:11434 <serveur>
```

Tant que cette connexion reste ouverte, `http://localhost:11435` sur votre ordinateur mène à
Ollama sur le serveur. Pour l’avoir à chaque connexion, ajoutez ces lignes à `~/.ssh/config`
(dans le dossier `.ssh` de votre dossier utilisateur sous Windows) et connectez-vous avec
`ssh <serveur>` :

```
Host <serveur>
    LocalForward 11435 127.0.0.1:11434
```

Régler `OLLAMA_HOST` sur `0.0.0.0` (ci-dessus) ouvre Ollama à tout le réseau, sans identifiant :
quiconque joint l’ordinateur peut se servir de ses modèles, ou en télécharger de nouveaux sur son
disque. Par le tunnel, seule une personne qui peut se connecter au serveur y accède, et ce que
vous envoyez circule chiffré. Kalamu n’ouvre jamais le tunnel lui-même et ne lance rien sur le
serveur : la connexion est la vôtre.

Dans Kalamu, choisissez **Ajouter un serveur**, donnez l’**Adresse** `http://localhost:11435`,
et cochez **Cette adresse mène à un autre ordinateur (par exemple un tunnel SSH)**, qui ne
s’affiche que pour une adresse de cet ordinateur. Kalamu ne distingue pas un tunnel d’Ollama sur
votre propre ordinateur, et ne devine rien d’après le port : sans la case, il dit *sur cet
ordinateur*, comme avant. Une fois la case cochée, Kalamu dit que le serveur est *sur un autre
ordinateur*, et :

- **il vous demande avant d’envoyer** vos fichiers (*Envoyer vos fichiers à un autre serveur ?*),
  comme pour tout serveur du réseau, et redemande chaque fois que la case est cochée ou décochée ;
- **un projet gardé sur cet ordinateur n’y est pas envoyé**, ni pour ses tâches ni pour la
  recherche par le sens ;
- **Télécharger un modèle** reste proposé : l’Ollama du serveur télécharge le modèle depuis
  ollama.com et le garde sur le disque du serveur, où Kalamu ne voit pas la place qui reste. Si
  le serveur ne peut pas joindre ollama.com, Kalamu le dit : *Le serveur n’a pas pu joindre
  ollama.com : il n’a pas trouvé son adresse. Le problème vient du serveur.* ;
- **sa mémoire** n’est pas connue : Ollama ne dit pas combien en a le serveur. Indiquez-la sous
  **Mémoire du serveur**, en Go (sur un Mac, toute sa mémoire ; sur un PC avec une carte
  graphique, la mémoire de la carte), et Kalamu signale les modèles proposés qui y tiennent ;
  laissez-la vide et Kalamu n’en recommande aucun.

## Ajouter Ollama sur cet ordinateur

![Paramètres › Ollama et autres serveurs montrant Ollama détecté sur cet ordinateur et un serveur connecté sur le réseau](../images/fr/other-servers.png)
*Paramètres › Ollama et autres serveurs : ajoutez Ollama sur cet ordinateur en un clic, ou connectez un serveur sur votre réseau.*

Une fois Ollama installé et lancé (étape 1 ci-dessus) :

1. Ouvrez **Paramètres**, puis **Ollama et autres serveurs**. Kalamu interroge une fois l’adresse
   habituelle d’Ollama sur cet ordinateur, `http://localhost:11434`, et rien d’autre : il ne
   cherche jamais sur votre réseau et n’essaie pas d’autres adresses. Si Ollama répond, Kalamu
   indique *Ollama fonctionne sur cet ordinateur.* Cliquez sur **L’ajouter** : Kalamu
   remplit le **Nom** (*Ollama sur cet ordinateur*, que vous pouvez changer) et l’**Adresse**,
   puis se connecte. Si Ollama ne répond pas, il n’y a qu’un lien, *Ollama sur cet
   ordinateur : comment l’installer*, qui ramène à ce chapitre.
2. Kalamu indique ce qu’il a trouvé, par exemple *Ollama 0.40.18, sur cet ordinateur.*, et
   liste les **Modèles de ce serveur**. Cochez ceux que vous voulez utiliser.
3. Pas encore de modèle, ou pas celui que vous voulez ? Sous **Télécharger un modèle**, Kalamu
   en propose quelques-uns (voir ci-dessous). Cliquez sur **Télécharger** à côté de l’un
   d’eux ; une fois qu’Ollama l’a, Kalamu le coche et l’essaie aussitôt.
4. Cliquez sur **Essayer et ajouter**. Kalamu essaie chaque modèle, montre ce qu’il sait faire
   et enregistre le serveur. Ses modèles sont désormais dans **Nouveau traitement**.

Si Ollama répond à une autre adresse, ou si Kalamu ne le trouve pas, choisissez plutôt
**Ajouter un serveur**, donnez-lui un **Nom** de votre choix (il s’affiche partout où figure le
nom d’un fournisseur) et l’**Adresse** `http://localhost:11434`, laissez **Ce serveur demande
une clé** décoché et cliquez sur **Se connecter** : la suite est la même.

La suite de ce chapitre détaille chaque étape, ce que décide l’essai et ce qu’il faut faire quand
quelque chose ne fonctionne pas.

### Télécharger un modèle depuis Kalamu

**Télécharger un modèle** n’apparaît que pour Ollama à une adresse de cet ordinateur, jamais pour
un serveur du réseau ; pour un serveur [joint par un tunnel SSH](#ollama-sur-un-autre-ordinateur-par-un-tunnel-ssh),
le modèle va sur le disque du serveur. La liste reprend les modèles que Kalamu propose, moins ceux qu’Ollama a déjà, chacun
avec ce pour quoi il est proposé, sa taille de téléchargement et la mémoire de l’ordinateur
auquel il convient, indiquées avant que rien ne commence :

| Modèle | Proposé pour | Téléchargement | Pour un ordinateur de |
| --- | --- | --- | --- |
| `gemma4:e2b` | la lecture des pages ; les analyses, corrections et traductions | environ 4,6 Go | 8 Go de mémoire ou plus |
| `gemma4:12b` | la lecture des pages ; les analyses, corrections et traductions | environ 8 Go | 16 Go de mémoire ou plus |
| `gemma4:26b` | la lecture des pages ; les analyses, corrections et traductions | environ 18,7 Go | 32 Go de mémoire ou plus |
| `qwen4:35b-a3b` | la lecture des pages ; les analyses, corrections et traductions | environ 37 Go | 64 Go de mémoire ou plus |
| `mistral-5-nano:95b-a7b` | les analyses, corrections et traductions (texte seul, Ollama 0.40.25+ ; il réfléchit avant de répondre, donc plus lentement) | environ 53,0 Go (53,8 Go sur puce Apple) | 96 Go de mémoire ou plus |
| `qwen3:4b` | les analyses, corrections et traductions (il réfléchit avant de répondre, donc plus lentement) | environ 2,5 Go | 8 Go de mémoire ou plus |
| `embeddinggemma-2:270m` | la recherche par le sens | environ 304 Mo | 8 Go de mémoire ou plus |
| `nemotron-3.5-decision:8b` | les décisions rapides (texte seul, Ollama 0.35.0+) | environ 8,9 Go (7,2 Go sur puce Apple) | 16 Go de mémoire ou plus |

La mémoire est une suggestion, comme à l’étape 2, et non une mesure : les essais de Kalamu
n’ont pas encore chronométré un modèle Gemma 4 ou Qwen 4 lisant des pages. `embeddinggemma-2:270m`
est EmbeddingGemma 2, le modèle que Kalamu fait aussi tourner [hors ligne](offline.md) pour la
recherche par le sens, tel qu’Ollama le fournit. Il est assez petit pour fonctionner sur le seul
processeur, sans carte graphique, mais la préparation d’un grand projet pour la recherche par le
sens est alors plus lente. Les versions précédentes de Kalamu proposaient le premier
EmbeddingGemma (`embeddinggemma:latest`) : un projet déjà préparé avec lui le garde, car les
vecteurs de deux modèles ne se comparent pas ; seul ce qui est proposé aux nouveaux
téléchargements a changé. `nemotron-3.5-decision:8b` est le modèle de décision texte seul 8 Md de NVIDIA (OpenMDW-1.1), qui répond aux questions fermées via `/v1/systemone` dans Ollama 0.35.0 et plus récent (il ne lit ni images, ni pages de PDF, ni audio). `mistral-5-nano:95b-a7b` est le modèle de raisonnement 95B-A7B de Mistral (aperçu, Mistral 5 Ecosystem Open-Weight License, texte seul dans Ollama 0.40.25+, niveaux de raisonnement *low*, *high* et *max*). Kalamu ne sait
pas combien de mémoire a votre ordinateur : elle est indiquée dans **Paramètres › Système ›
Informations système** sous Windows, **menu Pomme › À propos de ce Mac** sur un Mac, ou
**Paramètres › Système › À propos** sous Linux (ou `free -h` dans un terminal ; étape 2
ci-dessus) ; choisissez un modèle qui laisse de la marge. Pour un modèle absent de la liste,
passez par le terminal (étape 3 ci-dessus).

- **Qui télécharge.** Ollama, depuis ollama.com, comme le ferait `ollama pull` ; Kalamu ne
  fait que demander le modèle par son nom à Ollama sur cet ordinateur et en montrer la
  progression. Le modèle est celui d’Ollama, rangé là où Ollama range ses modèles.
- **La place sur le disque.** Avant de demander, Kalamu vérifie que le disque où Ollama range
  ses modèles a de la place pour le modèle et un quart de gigaoctet de plus : par défaut le
  dossier `.ollama\models` de votre dossier personnel sous Windows, `~/.ollama/models` sur un
  Mac ou sous Linux, ou le dossier que nomme `OLLAMA_MODELS` si Kalamu le voit. Si Ollama a été réglé pour
  ranger ses modèles ailleurs, Kalamu ne peut pas le savoir : Ollama s’arrête alors avec son
  propre message quand le disque est plein.
- **Arrêter.** **Arrêter** interrompt le téléchargement. Ollama garde ce qui est arrivé :
  **Télécharger** à nouveau reprend là où il s’est arrêté, comme le dit la documentation
  d’Ollama.
- **Un à la fois.** Les autres boutons **Télécharger** attendent que le premier téléchargement
  soit terminé ou arrêté.
- **Retirer un modèle** ne se fait pas depuis Kalamu : dans un terminal, `ollama rm` suivi
  du nom du modèle.

Depuis un terminal, `kalamu-cli ollama` et `ollama pull` font la même chose : voyez [Ollama sur cet
ordinateur](command-line-settings.md#ollama).

## Ajouter un serveur, étape par étape {#ajouter-un-serveur-etape-par-etape}

### 1. Le nom et l’adresse

Dans **Paramètres › Ollama et autres serveurs**, choisissez **Ajouter un serveur**. Le **Nom** est à
votre choix. L’**Adresse** est celle où le serveur répond : Ollama sur cet ordinateur répond à
`http://localhost:11434`. Ne cochez **Ce serveur demande une clé** que s’il en demande une, et
collez la **Clé**. Cliquez sur **Se connecter**. Case cochée et clé laissée vide, rien n’est
envoyé : le champ demande la clé. Quand vous modifiez un serveur enregistré avec une clé, une
**Clé** laissée vide garde celle qui est enregistrée, tant que l’adresse ne change pas.

Certains serveurs ne démarrent que si on les interroge, comme celui qu’un service en ligne met en
veille tant que personne ne s’en sert. Kalamu attend un tel serveur jusqu’à trois minutes, et le dit ;
**Arrêter** met fin à l’attente.

### 2. Ce que Kalamu a trouvé

Kalamu demande au serveur ce qu’il est et quels modèles il a ; vous n’avez pas à choisir de
type de serveur. Il le dit en une ligne, par exemple *Ollama 0.40.18, sur le réseau, à
l’adresse 192.168.1.20.* ou *Un serveur de type OpenAI, sur cet ordinateur.* Pour une adresse
du réseau qui commence par `http://`, il prévient que vos fichiers circulent sans chiffrement
(voir [Ce qui est envoyé, et où](#ce-qui-est-envoye-et-ou)).

Sous **Modèles de ce serveur**, chaque modèle indique ce que le serveur en dit : s’il est
*chargé* ou *non chargé* quand le serveur le dit, sa taille sur
le disque, son nombre de paramètres et la façon dont ses poids sont stockés, tels que le serveur les
donne (*chargé · 3,4 Go · 3.9B paramètres · Q4_K_M*), puis *lit les images, selon le serveur*, ou *ne
lit pas les images, selon le serveur* (ou *le serveur ne dit pas s’il lit les images*). Cochez les
modèles à utiliser, ou **Sélectionner tous les modèles** pour cocher tous ceux qui peuvent l’être
(une seconde fois pour tout décocher). Un modèle qui *S’exécute chez ollama.com, pas sur ce serveur : il ne peut
donc pas être ajouté.* ne peut pas être coché : Ollama transmettrait vos pages aux serveurs
d’une entreprise, sans que rien ne le montre derrière une adresse de votre propre ordinateur.

Les modèles dont le serveur dit qu’ils n’écrivent pas de réponse sont listés à part, sous
**Non proposés pour le travail**, avec ce qu’est chacun, par exemple, sur Ollama, *Un modèle de
parole : il écoute des enregistrements et n’écrit pas de réponse.* ou, sur un serveur de type
OpenAI, *Un modèle de plongements : il change les textes en nombres pour la recherche.* Ils ne
peuvent ni lire une page ni remplir un formulaire : ils n’ont pas de case à cocher et ne sont
jamais essayés.

Sur un serveur de type OpenAI (`speaches`, `faster-whisper-server`, le serveur de `whisper.cpp`,
vLLM ou une passerelle universitaire offrant `/v1/audio/transcriptions`), les modèles de parole ne
sont pas mis à part : ils peuvent être cochés et essayés pour la transcription audio (plus bas).
Avec Ollama, un modèle de plongements (`embeddinggemma-2:270m` ou `nomic-embed-text`, par exemple) n’est
pas mis à part : il peut être coché, pour la seule
[recherche par le sens](#pour-la-recherche-par-le-sens). À côté de son nom, Kalamu dit ce
qu’en dit le serveur : *Un modèle de plongements : il transforme les textes en 768 nombres, dit
le serveur. Essayé pour la recherche par le sens seulement.*

### 3. Plus de choix, si besoin

Vous n’avez rien à toucher ici pour commencer : Kalamu remplit chaque valeur. Chaque modèle a
ses propres **Plus de choix** :

- **Lit jusqu’à** : combien de jetons (des morceaux de mots) le modèle lit à la fois, réponse
  comprise. Kalamu part de ce avec quoi le serveur fait déjà tourner le modèle, quand Ollama,
  `llama-server`, LM Studio (pour un modèle chargé) ou Unsloth Studio le
  dit ; sinon de ce pour quoi le modèle a été entraîné, jusqu’à 16 384. Sous le champ,
  *Entraîné à lire jusqu’à* … *jetons.* dit le maximum pour lequel il a été fait. Davantage lui
  permet de lire des pages et des textes plus longs, mais prend plus de mémoire sur le serveur :
  une page fait environ 1 500 jetons, si bien que 4 096 suffisent pour lire des pages une à
  une, et que les longs textes demandent davantage.
- **Réponse la plus longue** : le nombre maximal de jetons qu’il peut écrire en une réponse,
  4 096 pour commencer (le quart de **Lit jusqu’à** s’il est moindre). Elle doit dépasser 0, et **Lit jusqu’à** doit être plus grand qu’elle, puisque la réponse
  fait partie de ce que le modèle lit. Kalamu vérifie pendant la saisie et dit ce qui ne va pas
  juste sous les deux champs : *Ce modèle doit lire plus de jetons que sa réponse la plus
  longue : augmentez « Lit jusqu’à » ou réduisez « Réponse la plus longue ».* ou *« Réponse la
  plus longue » doit dépasser 0 jeton.* Tant que ce n’est pas corrigé, **Essayer et ajouter**
  (**Essayer et enregistrer** pour un serveur déjà ajouté, ou **Enregistrer**) n’enregistre rien : il ouvre les **Plus de choix** de ce modèle et vous
  place dans le champ à changer.
- **Plus grand côté d’une image** : en pixels, de 512 à 7 680, 2 048 pour commencer. Chaque
  page est réduite à cette taille avant d’être envoyée, dans son propre format : une page
  dessinée à 300 ppp fait environ 2 500 sur 3 500 pixels, et une image plus petite prend moins
  de mémoire et de temps sur le serveur, mais une écriture très fine peut se perdre ;
  augmentez-le pour de telles pages. Une valeur hors de ces bornes est signalée sous le champ,
  *De 512 à 7 680 pixels.*, et rien n’est enregistré tant qu’elle n’est pas corrigée. Le
  `provenance.json` de chaque résultat note ce côté sous `image_max_side`. Un modèle ajouté avant
  ce réglage prend 2 048.
- **Prix par million de jetons lus** et **Prix par million de jetons écrits** : en dollars
  américains, si votre établissement facture. Laissés vides, le coût d’un traitement affiche
  « rien à payer, sur cet ordinateur » pour un serveur sur cet ordinateur, et
  « sans prix » pour un serveur sur le réseau, qui peut coûter quelque chose. Un prix saisi
  est toujours utilisé, sur cet ordinateur aussi : si un seul des deux est rempli, l’autre
  compte pour zéro.

Les **Plus de choix** d’un modèle de plongements ne contiennent que **Lit jusqu’à**, *en
jetons : le plus long passage qui lui est envoyé d’un coup. Kalamu découpe le texte en
conséquence, en comptant deux jetons par caractère.*

Sous les modèles, **Plus de choix pour ce serveur** contient **Requêtes
simultanées**, de 1 à 8, une par défaut. Davantage n’accélère que si le serveur répond à
plusieurs à la fois.

Cliquez sur **Essayer et ajouter**.

Depuis un terminal, `kalamu-cli servers add` trouve un serveur, essaie ses modèles avec le même
essai et l’enregistre : voyez [Vos serveurs](command-line-settings.md#serveurs).

## L’essai, et ce qu’il décide

Avant qu’un modèle soit proposé où que ce soit, Kalamu l’essaie avec quelques petites requêtes de
test : une question d’une ligne ; une petite image, fournie avec Kalamu, qui contient un nombre ;
et un court formulaire de deux champs à remplir à propos d’une phrase. Un modèle qui regarde
l’image mais ne remplit pas le formulaire exactement comme demandé est peut-être fait pour les pages
seulement : Kalamu lui montre donc aussi une petite page, fournie également. **Aucun de vos fichiers
n’est envoyé.**

Chaque modèle affiche ensuite deux lignes, chacune **Oui** ou **Non**, et une de plus entre elles
quand il la mérite :

| Ligne | Oui veut dire |
| --- | --- |
| **Lit les pages** | il a lu le nombre de l’image : proposé pour l’extraction de texte. |
| **Indique l’emplacement du texte** | il a lu la petite page bloc par bloc, chacun à sa place : ses pages peuvent aussi être enregistrées en ALTO XML, en PAGE XML et en PDF interrogeable ([Soma sur un serveur à vous](#soma-sur-un-serveur-a-vous)). |
| **Remplit le formulaire d’une analyse** | il a rempli le formulaire correctement : proposé pour les analyses, les corrections et les traductions. |

Avec les deux, il est aussi proposé pour les tables des matières. Un modèle qui n’a fait ni
l’un ni l’autre n’est pas ajouté.

Certains modèles sont faits pour lire des pages, et rien d’autre : ils ne répondent rien à une
question ordinaire. Quand le serveur dit qu’un tel modèle lit les images, Kalamu lui montre
l’image et la page même s’il n’a rien répondu à la question : s’il lit l’une ou l’autre, il est
proposé pour l’extraction de texte seulement, et le formulaire, qui est du texte, n’est pas essayé.

L’essai se fait avec un petit contexte, 4 096 jetons, quel que soit **Lit jusqu’à**, pour
qu’un modèle que votre machine peut faire tourner ne soit pas refusé faute de la mémoire que
prend un contexte plus grand. Votre travail utilise ensuite **Lit jusqu’à** : si la machine ne
peut pas en contenir autant, la première page le dit, et un **Lit jusqu’à** plus petit est le
remède.

Certains modèles réfléchissent avant de répondre. L’essai garde ce qu’Ollama dit que chacun
accepte, et Nouveau traitement propose alors ses niveaux sous **Réflexion**, comme pour les
modèles des entreprises (voir [Réflexion](#reflexion) plus bas). Un modèle qui ne réfléchit pas
ne reçoit rien à ce sujet. Ce qui a été envoyé figure dans le `provenance.json` de chaque
résultat.

Vous ne pouvez pas passer outre l’essai, et c’est ce qui vous protège : un modèle qui ne voit
pas les images répondrait sinon à chaque page d’un scan de quarante pages par une lecture
inventée ou vide, avec la même assurance.

- Le premier essai peut prendre **quelques minutes**, le temps que le serveur charge le
  modèle ; **Arrêter** l’interrompt, et le modèle n’est pas ajouté.
- Un modèle a été mis à jour sur le serveur ? **Essayer de nouveau**, à côté de lui dans
  **Vos serveurs**, refait son essai. Kalamu remarque aussi de lui-même quand le modèle qui
  porte un nom n’est plus celui qu’il a essayé (après un `ollama pull` qui a apporté une
  version plus récente, ou un autre modèle copié sous ce nom) : chaque fois que **Vos
  serveurs** s’ouvre, il demande aux serveurs de cet ordinateur ou de son réseau ce qu’ils
  contiennent, et indique sous un tel
  modèle *Modifié sur le serveur depuis son essai du* (le jour) *: le modèle sous ce nom n’est
  plus celui qui a été essayé. Choisissez « Essayer de nouveau » avant de l’utiliser.* Son
  résultat commence alors par *Le modèle sous ce nom avait changé sur le serveur depuis son
  dernier essai : cet essai porte sur le modèle qui s’y trouve maintenant.* Un serveur qui ne
  répond pas à ce moment-là n’affiche rien de nouveau. Avec Ollama, cela vaut pour chaque
  modèle ; un serveur qui ne dit pas quelle version d’un modèle il contient n’est jamais dit
  modifié, et Kalamu ne lui demande rien.
- **Un serveur sur internet n’est pas interrogé d’office**, car il peut ne démarrer que lorsqu’on
  lui demande quelque chose, et coûter de l’argent tant qu’il tourne. **Essayer de nouveau** vérifie
  ses modèles, et une tâche le signale avant de se servir d’un modèle modifié (voir
  [Un modèle modifié sur le serveur](#un-modele-modifie-sur-le-serveur) plus bas).
- Un modèle dont **Essayer de nouveau** constate qu’il ne fait ni l’un ni l’autre est retiré de
  la liste, et Kalamu l’indique sous le serveur : *gemma3:12b a été retiré de la liste de ce
  serveur après ce nouvel essai. Ce que l’essai a montré :*, puis les lignes de l’essai et
  pourquoi.
- Sous les lignes, l’essai dit pourquoi un modèle n’a pas été jugé capable de quelque
  chose, par des phrases comme *Son serveur indique que ce modèle ne lit pas d’images.* ou *Il
  n’a pas rempli le formulaire correctement ; il a répondu :* suivi de sa réponse.
- **Un modèle de parole sur un serveur de type OpenAI** est essayé avec un extrait audio généré
  d’une demi-seconde envoyé à `/audio/transcriptions` après le refus de la question de texte par le
  serveur de parole. Si le serveur renvoie un JSON contenant un champ `text`, sa seule ligne
  indique **Transcrit les enregistrements** **Oui**, *proposé pour la transcription audio*.
- **Un modèle de plongements** est essayé avec une seule phrase courte, qu’il doit transformer
  en autant de nombres que le serveur l’a dit, sans nombre manquant et pas tous nuls. Sa seule
  ligne indique **Pour la recherche par le sens** **Oui**, *a transformé le texte de l’essai en
  768 nombres : proposé pour la recherche par le sens, les voisins des documents et leur carte,
  et pour rien d’autre*. Un serveur dont les seuls modèles font des plongements peut être
  enregistré.
- **Un modèle de décision** (que `llama-server` 1.2.0 ou plus récent, ou Ollama 0.35.0 ou plus
  récent, présente comme tel) reçoit aussi les questions d’une décision rapide sur une courte
  lettre inventée, dont Kalamu connaît les réponses, puis, quand son serveur dit qu’il lit les
  images, sur l’image de l’essai. Aucun de vos fichiers n’est envoyé. Sa ligne indique
  **Répond aux décisions rapides** **Oui**, *proposé pour les décisions rapides sur des textes*,
  ou *proposé pour les décisions rapides sur des textes, des images et des pages de PDF*. Ce que
  le serveur dit d’un modèle choisit seulement les modèles qui passent cet essai : seules les
  réponses décident. Un serveur ajouté avant que cet essai existe n’est proposé pour aucune
  décision rapide tant que vous n’avez pas choisi **Essayer de nouveau** à côté de son modèle de
  décision. Voir [Décision rapide](quick-decision.md#sur-un-serveur-a-vous).
- **« Non » pour Lit les pages** signifie le plus souvent un modèle qui ne lit que du
  texte : choisissez-en un qui lit les images. **« Non » pour le formulaire** signifie le plus
  souvent un modèle trop petit pour s’en tenir à un formulaire : choisissez-en un plus grand.

## S’en servir

Dans **Nouveau traitement**, les modèles du serveur sont réunis sous leur propre titre,
**Autres serveurs**, chacun accompagné du nom que vous avez donné au serveur, et seulement pour
les tâches validées par son essai. Ils lisent une page à la fois. Le mode moins cher ne
s’applique pas à eux. Les modèles de parole d’un serveur de type OpenAI qui ont réussi leur essai
audio sont proposés sous **Transcription audio** (avec indication de langue, *Noms et mots à
épeler*, horodatages par segment et étiquettes de locuteurs dès que le serveur inclut `speaker` ou
`speaker_id` dans ses segments `verbose_json`, par exemple une passerelle universitaire WhisperX ou
`speaches`) ; Ollama n’a pas de
point de terminaison de transcription, et pour transcrire en local sans serveur vous disposez de
Whisper, Cohere Transcribe 2, GigaAM et Omnilingual ASR dans [Modèles hors ligne](offline.md). Un modèle de décision qui a
réussi son essai est proposé sous **Décision rapide**, à côté de celui de Google
([Décision rapide](quick-decision.md#sur-un-serveur-a-vous)).

### Soma sur un serveur à vous {#soma-sur-un-serveur-a-vous}

[Soma-1X Lite](offline.md), entraîné pour dix langues d’Afrique, donne la place de chaque bloc de
texte sur la page. Kalamu le fait tourner de lui-même sur votre ordinateur ; si le vôtre est trop lent
pour lui, faites-le tourner sur une machine louée ou celle de votre université, et ajoutez ce serveur
comme n’importe quel autre. L’essai reconnaît Soma à ce qu’il fait, et non à son nom : **Indique
l’emplacement du texte** affiche **Oui**. Un modèle entraîné à partir de Soma pour répondre de la même
façon est traité de même.

- Kalamu lui demande chaque page dans les termes avec lesquels Soma a été entraîné. Dans Nouveau
  traitement, il *ne prend pas de prompt*, et n’est proposé que pour l’extraction de texte.
- **ALTO XML**, **PAGE XML** et **PDF interrogeable** peuvent être cochés, comme pour le Soma que
  Kalamu télécharge. Les blocs sont placés ; les lignes et les mots qu’ils contiennent sont estimés.
- Pour des pages entières en petits caractères, comme celles d’un dictionnaire, réglez **Lit jusqu’à**
  sur 12 288 jetons ou plus, **Réponse la plus longue** sur 6 144 et **Plus grand côté d’une image**
  sur 1 792 : ce que Kalamu utilise pour le Soma qu’il télécharge.
- Un serveur ajouté avant la version 2.3.0 doit essayer son modèle de nouveau : choisissez **Essayer
  de nouveau** à côté de lui. Les traitements déjà terminés gardent leur texte sans sa place. Un
  nouveau traitement relit les pages.

### Pour la recherche par le sens {#pour-la-recherche-par-le-sens}

Un modèle de plongements qui a réussi son essai est proposé dans la **Recherche** › **Sens** du
projet, parmi les modèles de la
[recherche par le sens](search.md#la-recherche-par-le-sens-et-la-carte), sous son nom sur le
serveur ; ceux de Kalamu et des entreprises y restent. À côté, Kalamu dit où va le texte :
*Sur cet ordinateur, par* (le serveur) *: rien n’en sort*, ou *Envoyé à* (le serveur)*, un
serveur à l’adresse* (son hôte).

- **Sur cet ordinateur**, rien n’est demandé ni facturé, et le modèle est proposé pour un
  projet gardé sur cet ordinateur.
- **Sur le réseau**, Kalamu demande d’abord votre accord, pour chaque projet, en nommant le
  serveur et son hôte (*Envoyer le texte de ce projet à* … (…) *?*), puis
  **J’accepte de l’envoyer**. Il le redemande si l’adresse du serveur change, ou après que le
  serveur a été retiré puis ajouté de nouveau. Un projet gardé sur cet ordinateur ne se le voit
  pas proposer. Le coût indique *Le prix de ce modèle n’est pas connu.*
- Kalamu envoie quelques passages à la fois. Un passage plus long que **Lit jusqu’à** est
  refusé, jamais coupé : la préparation s’arrête avec *A passage is longer than* (le modèle)
  *reads on* (le serveur)*: nothing of it was embedded.* (en anglais). Augmentez
  **Lit jusqu’à**, ou choisissez un autre modèle.
- **Un modèle téléchargé de nouveau** sous le même nom (après `ollama pull`) est un autre
  modèle : ses nombres ne peuvent pas être comparés aux anciens. Kalamu interroge le serveur
  avant chaque préparation et chaque question ; une question indique alors *Le modèle a changé
  sur son serveur depuis la préparation du texte de ce projet…*, et préparer de nouveau fait de
  nouveaux nombres à côté des anciens, gardés jusqu’à ce que vous les supprimiez.
- **Un modèle décoché, ou son serveur retiré**, laisse les nombres, la carte et les voisins du
  projet tels qu’ils étaient ; la recherche indique *Le modèle choisi pour ce projet n’est plus
  proposé.* et vous demande d’en choisir un autre. Pendant qu’une préparation tourne sur un
  serveur, son adresse ne peut pas changer, ni le modèle être décoché, ni le serveur retiré.

### Réflexion {#reflexion}

Un modèle d’Ollama qui réfléchit avant de répondre a un choix **Réflexion** dans Nouveau
traitement, comme les modèles des entreprises. Ses niveaux sont ceux qu’Ollama dit qu’il
accepte :

- un modèle qui peut réfléchir ou non : **Aucune** et **Élevée**. **Élevée** met sa réflexion en
  marche ; Ollama n’a pas de niveau plus fin pour lui.
- un modèle qui nomme ses niveaux : ces niveaux, avec **Aucune** s’il peut s’arrêter.
- un modèle qui ne peut pas s’empêcher de réfléchir (`qwen3:4b`, par exemple) : seulement ce
  qu’il accepte, et Nouveau traitement ne propose pas **Aucune**.

Chacun commence à son niveau le plus bas, pour les pages comme pour les analyses : la réflexion
arrêtée là où le modèle le peut, ce qui va plus vite. Montez-le pour une analyse ou une table
des matières si les réponses sont pauvres ; aucun essai n’a encore montré quel niveau convient
le mieux à ces modèles. Quand une analyse revient avec tous ses champs vides, Kalamu redemande
avec plus de réflexion, comme pour tout modèle. Ce que le modèle réfléchit ne fait jamais partie
de la réponse ; cela prend tout de même du temps et des jetons, qui comptent dans la durée de
la page et dans les jetons écrits. Le `provenance.json` de chaque résultat consigne le `think`
envoyé.

Un modèle ajouté avant le 10 décembre 2026 n’a pas de niveaux tant que vous n’avez pas choisi
**Essayer de nouveau** à côté de lui dans **Vos serveurs** ; d’ici là, il reçoit ce qu’il
recevait avant. On ne demande pas à un serveur qui parle comme celui d’OpenAI de réfléchir ou
non : ces serveurs ne s’accordent pas sur la façon de le demander.

### Pendant la lecture d’une page

Sans carte graphique, Ollama peut passer de longues minutes sur une page. Kalamu attend tant
qu’Ollama continue d’écrire sa réponse, et n’abandonne une page qu’après dix minutes sans un mot
de sa part ; la page est alors relancée. **Mettre en pause** sur le traitement laisse Ollama
terminer la page qu’il lit, et la garde : le traitement indique *Mise en pause* pendant ce temps.
**Arrêter maintenant** (le même bouton, cliqué une seconde fois) ou **Annuler** arrête aussitôt
le travail d’Ollama, au lieu de laisser votre ordinateur occupé à une page que personne ne
lira ; quand vous cliquez sur **Reprendre**, cette page est relue depuis son début. Un serveur
de type OpenAI est attendu jusqu’à 15 minutes par page, et même un arrêt prend effet une fois
rendue la page qu’il est en train de lire.

Kalamu joint Ollama sur cet ordinateur directement, même quand les réglages réseau de votre
ordinateur indiquent un proxy, comme ceux de certaines universités ; un serveur du réseau est
joint par ce proxy.

Certains modèles répètent, au début ou à la fin du texte d’une page, la balise sous laquelle
l’image leur a été remise, comme `<start_of_image>`. Kalamu l’y retire. La même balise au milieu
du texte est gardée, car elle peut appartenir à la page elle-même.

### Une réponse qui se répète

Sur une page qu’il ne parvient pas à déchiffrer, un modèle écrit parfois quelques mots, puis le
même court passage encore et encore jusqu’à sa réponse la plus longue : des minutes de travail
de votre ordinateur pour rien. Avec Ollama, Kalamu surveille la réponse à mesure qu’elle arrive,
et l’arrête dès que le même passage l’a terminée cent fois de suite sur quelque 4 000 caractères,
bien plus que ce qu’une page répète (une colonne de « d° », des lignes vides, des points de
conduite, des lignes tracées en restent loin). Ollama s’arrête aussitôt. La page échoue, et rien
de la réponse n’est gardé ; son message, affiché avec le fichier sur la page du traitement,
en anglais pour l’instant, commence par *The model wrote the same words over and over* (« le modèle
a écrit les mêmes mots encore et encore »). Essayez un autre modèle sur cette page, ou
faites-la d’abord pivoter ou recadrez-la pour qu’elle soit plus lisible, puis cliquez sur
**Relancer les pages en échec**. Kalamu ne relance pas une telle page de lui-même. Un serveur de
type OpenAI n’est pas encore surveillé : une telle réponse y va jusqu’au bout et est marquée
comme coupée.

### À quelle vitesse, et pourquoi {#a-quelle-vitesse-et-pourquoi}

Un modèle est le plus rapide quand il tient tout entier dans la mémoire de la carte graphique.
Après l’essai d’un modèle, et sur la page d’un traitement une fois sa première page lue, Kalamu
demande à Ollama où se trouve le modèle et le dit en une phrase, avec ce qu’il lit et l’heure à
laquelle Ollama le déchargera :

- *… tient entièrement dans la mémoire graphique* : la façon la plus rapide dont ce serveur
  peut le faire tourner.
- *Seuls 62 % de … tiennent dans la mémoire graphique ; le reste tourne sur le processeur, ce qui
  ralentit chaque page.* Choisissez un modèle plus petit, ou baissez son **Lit jusqu’à** dans
  **Plus de choix** : un contexte plus petit prend moins de mémoire, et le modèle peut alors y
  tenir.
- *… tourne sur le processeur, sans mémoire graphique* : c’est ce que fait un ordinateur sans
  carte graphique, comme beaucoup de portables et les PC Windows ARM64. Rien n’est en défaut ;
  les pages prennent plus de temps, et un modèle plus petit lit plus vite.

Une fois qu’un modèle a lu des pages sur un serveur, **Nouveau traitement** indique sous sa
ligne dans l’estimation *environ N s par page sur ce serveur*, d’après les dernières pages
qu’il a lues pour le même genre de travail, et à part les secondes qu’Ollama a mises à charger
le modèle pour la première. C’est la mesure de ce qui s’est passé, pas une promesse : une page
plus chargée de texte prend plus de temps.

Sur un serveur de cet ordinateur, Kalamu demande à Ollama de garder le modèle chargé quinze
minutes après chaque page, pour qu’une pause dans un traitement ne l’oblige pas à le charger de
nouveau ; un serveur du réseau, ou un serveur dont vous avez dit qu’il mène à un autre ordinateur, garde son
propre réglage, puisque d’autres peuvent le partager.
Kalamu ne décharge jamais un modèle : Ollama le fait quand ce temps est écoulé. Un traitement
qui compare deux modèles sur un même serveur lit toutes les pages avec le premier, puis toutes
avec le second, plutôt que de changer de modèle à chaque page, ce qui obligerait Ollama à
charger chacun encore et encore.

## Ce qui est envoyé, et où {#ce-qui-est-envoye-et-ou}

- **Sur cet ordinateur** (`localhost`), rien n’en sort, et Kalamu ne demande rien, sauf si vous
  avez coché **Cette adresse mène à un autre ordinateur (par exemple un tunnel SSH)** : le serveur
  est alors sur le réseau, comme ci-dessous.
- **Pour la recherche par le sens**, le texte corrigé d’un projet et chaque question ne vont au
  serveur qu’une fois l’un de ses modèles de plongements choisi pour ce projet, et, sur le
  réseau, votre accord donné pour ce projet ([plus haut](#pour-la-recherche-par-le-sens)).
- **Sur le réseau**, vos fichiers vont à une machine que quelqu’un fait tourner, selon les
  règles de cette personne ou de cet établissement, et non à une entreprise sous votre compte.
  Avant le premier traitement, Kalamu pose la question une fois, en nommant le serveur et son
  adresse (*Envoyer vos fichiers à un autre serveur ?*), et la pose de nouveau si l’adresse
  change, avant qu’un traitement créé plus tôt ne reprenne là-bas.
- **Une adresse qui commence par `http://`** envoie vos fichiers, et la clé s’il y en a une,
  sans chiffrement sur le réseau. C’est courant à l’intérieur du réseau d’un établissement, et
  c’est une raison de ne pas utiliser une telle adresse à travers internet : demandez une
  adresse en `https://` à la personne qui gère le serveur.
- **Kalamu ne connaît que l’adresse.** Ce que le programme qui s’y trouve garde, et qui peut le
  lire, dépend de la personne qui le fait tourner : demandez-le-lui.
- **La clé** est gardée dans le Gestionnaire d’identification de Windows, dans le Trousseau
  de macOS ou dans le trousseau de votre bureau Linux, et n’est envoyée qu’à ce serveur. Si vous changez l’adresse du serveur, la clé
  enregistrée n’est pas envoyée à la nouvelle : les Paramètres indiquent *La clé enregistrée
  valait pour l’ancienne adresse : saisissez-la de nouveau pour celle-ci.* Si le trousseau
  est verrouillé, la nouvelle adresse peut être enregistrée sans sa clé. Vérifiez l’adresse
  enregistrée avant de saisir à nouveau la clé.

Le fichier `provenance.json` d’un export nomme le serveur et son adresse. La
[politique de confidentialité](../../privacy.md) (en anglais) dit la même chose en détail.

Au début de chaque tâche, et chaque fois qu’elle reprend ou que ses pages en échec sont
réessayées, Kalamu demande au serveur quel modèle il contient sous ce nom (avec Ollama, sa
version, sa liste de modèles et les réglages du modèle), pour l’inscrire avec chaque page (voir
[Le modèle exact, page par page](#le-modele-exact-page-par-page)). Avant que la tâche ne
démarre, l’interface demande à un serveur Ollama ce qu’il contient, pour savoir si un modèle a
changé. Avec Ollama, Kalamu demande aussi quels modèles il garde en mémoire après un essai
et une fois dans chaque traitement (voir
[À quelle vitesse, et pourquoi](#a-quelle-vitesse-et-pourquoi)). Aucun de vos fichiers ne figure
dans ces demandes.

## Ce que cela coûte

Rien, sauf si votre établissement facture. Sans prix dans **Plus de choix** :

- **un serveur sur cet ordinateur** ne coûte rien. Le **Coût estimé** de Nouveau traitement
  affiche « rien à payer, sur cet ordinateur », comme pour les moteurs de Kalamu, et le
  coût du traitement est de 0,000 $US.
- **un serveur sur le réseau** peut facturer, et Kalamu ne peut pas le savoir : le coût
  affiche « sans prix ».

Saisissez un prix dans **Plus de choix** et il est utilisé à la place, sur cet ordinateur aussi,
par exemple pour compter le coût d’une machine partagée. Dans Paramètres › **Dépenses**, les
appels qui ne coûtent rien sont comptés sous **Sur cet ordinateur, rien à payer**, ceux sans prix sous
**Sans prix** ; aucun n’est ajouté à ce qui a été dépensé, si bien qu’aucun n’atteint un
plafond de dépenses. La colonne se lit d’après l’endroit où se trouve le serveur aujourd’hui :
un serveur supprimé, ou déplacé sur un autre ordinateur, compte ses appels antérieurs comme
« sans prix ».

## Jamais une lecture partielle

Une page ou un texte plus long que ce que le modèle lit sur ce serveur est refusé, jamais
coupé en silence. La page échoue avec un message, en anglais pour l’instant, qui commence par
*The page or text is longer than* (« la page ou le texte dépasse ce que le modèle lit sur le
serveur »). Deux remèdes : augmenter **Lit jusqu’à** pour ce modèle, si la machine a
la mémoire nécessaire ; ou choisir un modèle qui lit davantage.

Nouveau traitement le dit d’ordinaire avant que vous ne lanciez quoi que ce soit. Un texte trop
long pour le modèle choisi désactive **Lancer**, avec une phrase comme *daily-nebraskan-1911.txt
est trop long pour gemma3:270m : environ 2 000 mots, alors qu’il en lit environ 130 à la fois.*
Pour un modèle de votre propre serveur, elle continue : *Pour que gemma3:270m lise davantage,
augmentez son « Lit jusqu’à » dans Paramètres › Ollama et autres serveurs : Modifier « Ollama sur ce
PC », Se connecter, puis Plus de choix.* L’analyse d’un entretien et *Lesquels parlent de ma
question ?* disent la même chose d’un modèle de votre serveur.

### Une page tronquée, relue avec une réponse plus longue

Une page dont la réponse a atteint **Réponse la plus longue** avant sa fin est gardée, marquée
« Tronqué ». Pour la lire en entier, augmentez la **Réponse la plus longue** de ce modèle
dans Paramètres › Ollama et autres serveurs et lancez un nouveau traitement sur la page : une
réponse tronquée à une limite plus petite n’est pas reprise du cache, la page est envoyée de
nouveau, et l’estimation de Nouveau traitement la compte. La nouvelle réponse est gardée à côté de
la première, que le traitement antérieur conserve. Une page qui a reçu une réponse entière est
toujours reprise du cache, comme toute page quand seul **Lit jusqu’à** a changé : un texte trop long
est refusé, jamais coupé, si bien que cette limite ne change aucune réponse donnée. Il en va de même
pour les modèles des entreprises quand la liste des modèles de Kalamu relève une limite.

Avec Ollama, Kalamu demande au serveur de refuser plutôt que de couper. `llama-server`, LM Studio
et Unsloth Studio refusent aussi par une erreur toute requête qui dépasse leur contexte chargé.
Pour les autres serveurs de type OpenAI, Kalamu compare le nombre de jetons que le serveur dit
avoir lus avec le texte envoyé, et refuse une réponse qui n’en a lu qu’une partie. Un serveur
qui ne dit pas combien il a lu est cru sur parole.

## Un modèle modifié sur le serveur {#un-modele-modifie-sur-le-serveur}

Un nom peut, sur un serveur, en venir à désigner un autre modèle : `ollama pull` apporte une
version plus récente, ou un autre modèle est copié sous ce nom. Kalamu le traite comme un autre
modèle.

- **Avant qu’une tâche ne démarre**, ne reprenne ou ne réessaie ses pages en échec, Kalamu
  demande à chaque serveur qu’elle utilise ce qu’il contient maintenant. Si un modèle n’est plus
  celui qui a été essayé, il le dit : *« gemma3:12b » sur « Lab Ollama » a changé sur le serveur
  depuis son essai : le modèle sous ce nom n’est plus celui qui a été essayé, et ne lira
  peut-être pas les pages ni ne remplira les formulaires comme l’essai l’a montré. Essayez-le de
  nouveau dans Paramètres › Ollama et autres serveurs d’abord, ou lancez quand même.* **Essayer de
  nouveau d’abord** ouvre Paramètres › **Ollama et autres serveurs**, où **Essayer de nouveau** se
  trouve à côté du modèle ; **Lancer quand même** poursuit. La tâche n’est jamais refusée pour cela,
  et un serveur qui ne répond pas à ce moment-là n’est pas mis en cause.
- **Les pages déjà lues par l’ancien modèle sont relues**, et non reprises du cache : les
  nouvelles réponses sont gardées à côté des premières, que les tâches précédentes conservent,
  et une tâche qui revient à l’ancien modèle reçoit ses propres réponses. Une page lue avant le
  10 décembre 2026 n’indique aucun modèle, et reste reprise du cache.
- **Au-dessus d’une tâche dont des pages ont échoué**, quand le modèle a changé depuis son
  essai sur un serveur de cet ordinateur ou de son réseau, la page de la tâche dit que c’en est
  peut-être la raison (*… a changé sur le serveur depuis son essai : le modèle sous ce nom n’est
  plus celui qui a été essayé, ce qui explique peut-être l’échec de pages.*), avec **Ouvrir Ollama
  et autres serveurs**. Kalamu ne diagnostique pas les pannes du serveur lui-même : son journal dit
  ce qui s’y est passé.

## Le modèle exact, page par page {#le-modele-exact-page-par-page}

Le `provenance.json` d’un document indique sous `read_on`, page par page, le serveur tel qu’il
était quand la page a été lue (son nom et son adresse) et le modèle qui l’a lue, tel que le
serveur l’a décrit au début de cette exécution de la tâche : avec Ollama, son `digest` (qui
change quand le modèle change), sa quantification, sa taille en paramètres, la version d’Ollama
et la température que donnent les réglages du modèle, quand ils en donnent une. Un serveur de
type OpenAI est décrit par ce que sa liste de modèles dit du modèle, et rien de plus. `server`,
en tête du fichier, est le serveur tel qu’il est quand le fichier est écrit : un serveur renommé
entre deux exécutions d’une tâche apparaît sous ses deux noms.

Kalamu n’envoie aucune température sauf si une configuration en donne une, et aucune n’en donne
encore : la valeur par défaut du serveur pour ce modèle s’applique, et l’enregistrement de
chaque page le dit. Aucune graine (*seed*) n’est envoyée non plus, et l’enregistrement dit
pourquoi : une graine fixe redonne la même réponse sur une machine, pas sur une autre.

## Modifier ou retirer un serveur

Dans **Vos serveurs**, **Modifier** rouvre les trois mêmes étapes ; un modèle déjà essayé à la
même adresse garde son essai, sauf si le serveur contient maintenant un autre modèle sous son
nom : celui-là indique *Modifié sur le serveur depuis son essai du* (le jour) *: « Essayer et
enregistrer » l’essaie donc de nouveau.* Le dernier bouton du formulaire y indique **Essayer et
enregistrer**, puisque le serveur est déjà ajouté. **Retirer** demande d’abord confirmation et indique ce qui part avec lui : ses
traitements et leurs résultats restent, mais un traitement en pause ou interrompu sur ce serveur
ne pourra pas être terminé, et les configurations et chaînes de traitement enregistrées qui
l’utilisent échoueront. Un serveur ajouté de nouveau est un nouveau serveur, dont on choisit de
nouveau les modèles. L’adresse d’un serveur ne peut pas être changée, ni le serveur retiré,
pendant qu’un traitement tourne dessus : mettez le traitement en pause, ou laissez-le finir.
Après un changement d’adresse, **Reprendre** sur un traitement créé avant redemande si vos
fichiers peuvent y être envoyés.

## Quand cela ne marche pas

| Kalamu dit | Ce qu’il faut vérifier |
| --- | --- |
| *Rien ne répond à l’adresse* … | L’adresse, et qu’Ollama (ou le programme du serveur) tourne sur cet ordinateur : `ollama list` dans un terminal le dit. Pour un autre ordinateur, que la personne à qui il appartient a réglé `OLLAMA_HOST` et laissé passer Ollama par le pare-feu. Les deux sont dans [Avant de commencer](#avant-de-commencer). |
| *Le serveur à l’adresse* … *est là, mais n’est pas prêt* | Il démarre, ou il a trop à faire : réessayez dans quelques minutes. |
| *Quelque chose répond à l’adresse* …*, mais ce n’est pas un serveur que Kalamu connaît* | L’adresse, auprès de la personne qui gère le serveur. |
| *Le serveur à l’adresse* … *demande une clé.* | Cochez **Ce serveur demande une clé** et collez-la. |
| *Le serveur à l’adresse* … *a refusé la clé.* | La clé, auprès de la personne qui gère le serveur. |
| *Saisissez la clé que ce serveur demande, ou décochez « Ce serveur demande une clé ».* | Collez la **Clé**, ou décochez la case si le serveur n’en demande pas. |
| *The page or text is longer than* … (en anglais) | Augmentez **Lit jusqu’à**, ou choisissez un modèle qui lit davantage (ci-dessus). |
| … *is no longer on* … (en anglais : le modèle n’est plus sur le serveur) | Le modèle a été retiré ou renommé sur le serveur : reconnectez-vous avec **Modifier** et cochez son nouveau nom. |

Pour tout le reste : [En cas de problème](help.md).

## Encore nouveau

Les autres serveurs sont nouveaux dans Kalamu. Ils ont été essayés à la main avec Ollama
(0.40.21), `llama-server` (`b13171`), LM Studio (`0.4.30+2`) et Unsloth Studio (`0.1.934-beta`)
sous Windows 11 ARM64, ainsi qu’avec des réponses enregistrées, mais pas encore avec chaque
serveur de type OpenAI. Si quelque chose ne marche pas comme ce chapitre le dit,
[signalez-le](help.md#questions).
