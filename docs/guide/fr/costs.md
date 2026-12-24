---
layout: guide
lang: fr
title: Coûts et confidentialité
order: 8
lede: "Ce que coûte un traitement, comment payer moins, et où vont vos fichiers, exactement."
description: "Coûts estimés, mode moins cher par lots, résultats réutilisés et confidentialité dans Kalamu."
---

[English](../costs.md)

## Ce que coûte un traitement

Kalamu est gratuit. Avec un modèle en ligne, vous payez le fournisseur, sur votre propre compte,
pour ce que vous envoyez et ce que le modèle écrit. Les prix varient beaucoup d’un modèle à
l’autre : le plus petit modèle d’un fournisseur peut coûter dix fois moins que son plus grand,
voire moins encore.

Avant le lancement d’un traitement, le **Coût estimé** indique ce qu’il devrait coûter, à partir du
nombre de pages et des prix publiés par le fournisseur ; pour un enregistrement, à partir de sa
durée. Quand Kalamu ne peut pas lire la durée d’un enregistrement, l’estimation indique « durée
inconnue », et le coût s’affiche dans **Traitements** au fil du traitement. Une fois le traitement
fini, vous voyez ce qui a été réellement consommé. La facture du fournisseur fait foi : les prix
changent, et la liste de prix de Kalamu porte sa date. Au démarrage, Kalamu va chercher une liste
plus récente sur son dépôt (**Vérifier au démarrage** dans **Paramètres › Général**, sous
**Modèles**) et la vérifie avant de s’en servir : si elle contient des erreurs, elle n’est pas
utilisée, **Paramètres** l’indique sous la date de la liste, et Kalamu garde celle qu’il a.

Les fournisseurs publient leurs prix en dollars américains. Sous **Paramètres › Dépenses ›
Devise**, **Devise d’affichage** permet d’afficher les estimations, les plafonds et les dépenses
dans une autre devise (`USD`, `EUR`, `GBP`, `CAD`, `CHF` ou `AUD`), à l’aide des taux de change
approximatifs intégrés à la liste des modèles (sans requête réseau supplémentaire). Les relevés
enregistrés, les plafonds enregistrés et les exports en tableur restent en dollars américains ;
la facture du fournisseur fait toujours foi.

Une photographie ou un scan donné en image coûte plus cher sur certains anciens modèles qu’une
page de PDF : l’ancien GPT-6 Astra (remplacé par GPT-6.3 Astra) lit les images à leur pleine
taille, ce qui coûte environ quatre fois ce que les autres modèles d’OpenAI facturent pour la même
image.

Un [serveur à vous](other-servers.md) ne coûte rien, sauf si la personne qui le gère facture.
À moins que vous n’ayez donné un prix à ses modèles dans les Paramètres, le coût de ses
traitements affiche « rien à payer, sur cet ordinateur » quand il tourne sur cet ordinateur,
comme pour les moteurs de Kalamu, et « sans prix » quand il est sur le réseau.

Un conseil simple : essayez d’abord le plus petit modèle sur quelques pages représentatives.
Pour beaucoup de collections d’imprimés nets, il n’en faut pas plus.

Avec Claude, deux choses peuvent faire qu’une page ne coûte pas le prix de son modèle. Quand
Claude Fable, Opus ou Sonnet refuse une page, Anthropic la fait relire par un autre modèle
Claude dans la même requête : le résultat nomme le modèle qui a répondu, et la part de chaque
modèle est comptée à son propre prix (un refus avant toute réponse est gratuit dans la plupart
des cas ; Haiku n’a pas cette seconde lecture). Et Claude Haiku 5.5 coûte cinq fois plus cher
pour une requête de plus de 100 000 jetons, comme l’analyse d’un long texte : l’estimation et
le coût en tiennent compte.

## Tenir un budget {#tenir-un-budget}

- **Un plafond par traitement.** **Arrêter à ($US)**, au-dessus de **Lancer** dans Nouveau
  traitement, fixe le coût maximal du traitement, toutes reprises comprises. D’ici là,
  et tant que le traitement n’est pas terminé, sa page l’indique sous **Dépensé**, par exemple
  « Se met en pause à 2,00 $US, son plafond ». Dès que son coût l’atteint, Kalamu n’envoie plus
  rien et met le traitement en pause : ce qui était déjà envoyé est enregistré et payé, et un lot
  déjà envoyé en mode moins cher est payé à son retour. Près de son plafond, un traitement qui
  envoie plusieurs pages à la fois les envoie une par une là où, ensemble, elles le
  dépasseraient : il dépasse donc son plafond d’une page au plus, ou d’un peu plus quand une page
  coûte plus que prévu. En mode moins cher, un lot ne contient que les pages pour lesquelles le
  plafond laisse de la place, et les autres attendent son retour, quand on sait ce qu’il a coûté :
  avec un plafond inférieur à l’estimation, le traitement peut donc passer par plusieurs lots, l’un
  après l’autre, chacun d’une journée au plus. Si vous fermez Kalamu entre-temps, cliquez sur
  **Reprendre** pour envoyer la suite. La page du traitement indique *Mis en pause par
  Kalamu* avec ce qu’il a coûté ; pour continuer, saisissez un montant plus élevé sous **Nouveau
  plafond ($US)** et cliquez sur **Reprendre avec ce plafond**, ou cliquez sur **Reprendre sans
  plafond**. Le plafond tient même si Kalamu est relancé.
- **Un plafond par défaut.** Dans **Paramètres › Dépenses**, **Arrêter un traitement à ($US)**
  remplit ce champ dans Nouveau traitement, et sert de plafond à tout traitement lancé sans
  plafond propre : les étapes d’une chaîne de traitement, la suite d’un échantillon, une lecture
  suivie d’une analyse.
- **Un plafond pour le mois.** Dans **Paramètres › Dépenses**, **Arrêter tout travail dans un
  mois à ($US)** fixe le coût maximal de l’ensemble de votre travail sur un mois du calendrier,
  tel que le compte votre ordinateur : tous les traitements, et ce qu’a coûté la recherche par le
  sens, comme les additionne **Ce qui a été dépensé**. Quand les dépenses du mois l’atteignent,
  chaque traitement se met en pause avant son prochain appel payant ; ce qui était déjà envoyé est
  enregistré et payé. Près de ce plafond, comme près de celui d’un traitement, les pages qui le
  dépasseraient ensemble sont envoyées une par une, et un lot ne contient que les pages pour
  lesquelles il reste de la place. Les lots que d’autres traitements ont envoyés et qui ne sont pas
  encore revenus comptent aussi, à leur estimation. La page du traitement indique *Mis en pause
  par Kalamu* avec ce qu’a coûté le mois ; tapez un montant plus élevé
  sous **Nouveau plafond mensuel ($US)** et appuyez sur
  **Reprendre avec ce plafond mensuel**, ou appuyez sur **Reprendre sans plafond mensuel** : l’un
  et l’autre changent le réglage pour tous les traitements. Un traitement ainsi mis en pause peut
  aussi reprendre le mois suivant. La préparation du texte d’un projet pour la recherche par le
  sens s’arrête entre deux lots quand le mois l’atteint, en gardant ce qu’elle a préparé :
  relevez le plafond, puis appuyez sur **Mettre à jour** pour reprendre là où elle s’est arrêtée.
  L’écriture d’une réponse à partir des passages d’une recherche par le sens, une question posée à
  cette recherche, et un passage ou une zone relus depuis une relecture sont refusés avant tout
  envoi une fois le plafond mensuel atteint, sauf si le modèle ne coûte rien.
- **Un traitement qui coûte bien plus que son estimation se met en pause.** Quand un traitement a
  coûté la moitié de plus que son estimation, et au moins dix cents de plus, Kalamu le met en
  pause et le dit : regardez ce qu’ont coûté les pages terminées avant de continuer.
  **Reprendre** le laisse continuer, et il n’est plus mis en pause pour cette raison. Désactivez
  ce contrôle dans **Paramètres › Dépenses** avec **Mettre en pause un traitement dont le coût
  dépasse nettement l’estimation**.
- **Annuler arrête ce qui n’est pas encore envoyé.** Les pages déjà envoyées quand vous appuyez
  sur **Annuler**, sur la page du traitement, se terminent d’abord, et sont payées : la page
  indique *Annulation en cours : les pages déjà envoyées se terminent d’abord, et sont payées.*
  jusqu’à la fin du traitement.
- **Un modèle très cher est signalé dès qu’il est choisi.** Quand vous choisissez dans Nouveau
  traitement un modèle bien plus cher que ce que la tâche demande, un avertissement s’affiche sous
  le champ et vous propose un modèle recommandé ou un petit échantillon d’abord.

## Ce que vous avez dépensé, mois par mois {#ce-que-vous-avez-depense}

**Paramètres › Dépenses › Ce qui a été dépensé** additionne ce que votre travail a
coûté, mois par mois, pour une année ou pour **Toutes les années** ; chaque mois s’ouvre sur ce
qu’ont coûté chaque fournisseur et chaque projet. Kalamu inscrit une ligne pour chaque appel payé
dès sa réponse, avec sa date, le fournisseur, le modèle, le traitement, le projet, les jetons
comptés et le prix appliqué alors : supprimer un traitement ou un projet laisse ce qu’il a coûté
dans son mois, et une liste de prix plus récente ne change rien à ce qui a été dépensé. Un moteur
sur cet ordinateur, ou un serveur à vous installé là sans prix, est compté à part sous **Sur cet
ordinateur, rien à payer** ; un serveur à vous sur le réseau sans prix est compté à part
sous **Sans prix**, jamais additionné comme s’il ne coûtait rien. Une page reprise de ce que Kalamu a déjà lu ne coûte rien
et n’est pas comptée.

![Paramètres › Dépenses : deux mois, l’un ouvert sur ce qu’ont coûté chaque fournisseur et chaque projet, les moteurs sur cet ordinateur comptés à part, sans rien à payer](../images/fr/spending.png)

**Exporter en tableur…** écrit chaque appel payé de l’année affichée en classeur Excel,
accompagné d’un fichier CSV, pour vos comptes ou le rapport d’un financement. Les montants sont
ceux de Kalamu, calculés d’après les prix qu’il connaît, en dollars américains : la facture du
fournisseur fait foi.

Ce que vous avez dépensé avant Kalamu 1.12.0 a été compté lors de la mise à jour de Kalamu,
d’après les traitements et projets qu’il conservait ce jour-là ; les traitements supprimés
auparavant ne sont pas comptés, et l’onglet Dépenses le dit. Ce relevé reste sur votre
ordinateur : il n’est jamais envoyé, ni écrit dans un projet enregistré dans un fichier.

Depuis un terminal, `kalamu-cli spending` additionne le même relevé et `spending export` écrit le
même tableur : voyez [Les dépenses](command-line-settings.md#depenses). La ligne de commande
respecte les mêmes limites ([Ce que cela coûte](command-line.md#ce-que-cela-coute)).

## Trois façons de payer moins {#trois-facons-de-payer-moins}

- **Ne jamais payer deux fois.** Le résultat de chaque page est enregistré dès qu’il arrive. Un
  traitement qui échoue en route, ou que vous arrêtez, reprend sans renvoyer ce qui est déjà
  fait. Relancer un traitement avec les mêmes fichiers, le même modèle, le même prompt et les
  mêmes réglages ne coûte rien : Kalamu reconnaît le travail et le réutilise.
- **Le mode moins cher.** Pour une grosse collection qui n’est pas urgente, choisissez
  **Moins cher** dans Nouveau traitement : le traitement part au service de traitement par lots
  du fournisseur, à moitié prix, et la réponse arrive dans la journée, souvent plus tôt. Vous
  pouvez fermer l’application entre-temps : les résultats sont récupérés à sa prochaine
  ouverture. Trois sortes de travail partent quand même tout de suite, au prix habituel, plutôt
  qu’en lot : une analyse qui cite le texte (comme le tri selon une question de recherche, ou
  l’analyse d’un entretien) et une transcription traduite ligne par ligne avec ses horodatages,
  parce que Kalamu vérifie chaque réponse dans le texte dès qu’elle arrive ; et un registre lu
  avec **Lire chaque page avec la page précédente**, parce que chaque page attend la réponse de
  celle d’avant. L’estimation les compte au prix
  habituel, et sous **Rapidité et prix** Nouveau traitement dit pour quels modèles c’est le
  cas ; quand rien dans le traitement ne peut partir par lots, **Moins cher** n’est pas
  proposé. Les enregistrements transcrits avec Voxtral, de Mistral, partent eux aussi par
  lots, mais Mistral n’annonce pas de remise pour l’audio : ils coûtent leur prix habituel, ce
  que dit **Rapidité et prix**, et seule l’attente change. Chaque enregistrement est déposé
  dans l’espace de stockage de votre compte Mistral pour le lot, puis supprimé avec les autres
  fichiers du lot une fois les réponses enregistrées. Notez que Mistral ne conserve les résultats
  d’un lot que 24 heures après la fin du traitement (contre une trentaine de jours chez OpenAI et
  Anthropic) : rouvrez Kalamu dans la journée pour récupérer un lot Mistral.
- **Les modèles hors ligne** ne coûtent rien du tout. Voir [Travailler hors ligne](offline.md).

## Où vont vos fichiers

- **Chez le fournisseur que vous avez choisi, et nulle part ailleurs.** Les fichiers vont
  directement de votre ordinateur à Google, OpenAI, Anthropic ou Mistral, avec votre propre clé
  d’API. Kalamu n’a pas de serveur : son auteur ne voit jamais vos fichiers, vos clés ni vos
  résultats.
- **Vos clés** sont gardées dans le Gestionnaire d’identification de Windows, dans le
  Trousseau de macOS ou dans le trousseau de votre bureau Linux, et ne sont envoyées qu’à leur fournisseur.
- **Vos résultats** sont gardés sur votre ordinateur, dans le dossier de données de Kalamu,
  jusqu’à ce que vous les supprimiez.
- **Hors ligne**, rien ne quitte l’ordinateur.
- **Un serveur à vous** reçoit vos fichiers à l’adresse que vous avez donnée : à `localhost`,
  ils restent sur votre ordinateur ; sur le réseau, ils vont à une machine que quelqu’un fait
  tourner, selon les règles de cette personne ou de cet établissement, et Kalamu vous le demande
  d’abord. Voir [Ollama et autres serveurs](other-servers.md#ce-qui-est-envoye-et-ou).

Ce que chaque fournisseur fait de ce qu’il reçoit (combien de temps il le garde, s’il peut s’en
servir pour améliorer ses modèles) dépend de ses conditions d’utilisation de l’API, en général
plus strictes que celles de son application de discussion grand public, et de l’accord
éventuel passé avec votre établissement. Si vos sources sont sensibles (entretiens avec des
personnes vivantes, archives à accès restreint), lisez ces conditions, renseignez-vous auprès de
votre établissement, et pensez à travailler hors ligne.

Google peut garder un journal de chaque requête dans votre projet Google Cloud, requêtes et
réponses, jusqu’à 55 jours, et le fait par défaut dans les projets créés depuis le 26 octobre
2026. Kalamu lui demande de ne pas le faire, dans chaque requête qu’il envoie à Gemini, ce qui
l’emporte sur le réglage du projet. Une fois qu’un lot envoyé en mode moins cher a été récupéré,
annulé ou a échoué, Kalamu le supprime aussi chez Google, avec les fichiers qu’il y a laissés.

La [politique de confidentialité](../../privacy.md) (en anglais) dit en détail ce que Kalamu
envoie, à qui, et ce qu’il garde.

## Avant d’envoyer des sources qui ne vous appartiennent pas

Vérifiez que vous en avez le droit : le règlement de la salle de lecture d’un service
d’archives, un formulaire de consentement, la licence d’un éditeur. Kalamu ne peut pas le
savoir : il envoie ce que vous lui donnez au fournisseur que vous choisissez.
