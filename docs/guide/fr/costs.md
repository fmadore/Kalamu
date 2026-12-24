---
title: Coûts et confidentialité
lede: Ce que coûte un traitement, comment payer moins, et où vont vos fichiers, exactement.
description: Ce que coûtent la transcription et l’OCR par IA dans Kalamu, comment payer moitié moins ou fixer un plafond, et quels fichiers sont envoyés, à qui.
---

[English](../costs.md)

Kalamu est gratuit. Avec un modèle en ligne, vous payez son fournisseur, sur votre propre compte, pour ce que vous envoyez et pour ce que le modèle écrit. Avec un modèle sur votre ordinateur, vous ne payez personne.

## Ce que coûte un traitement

Les prix varient beaucoup : le plus petit modèle d’un fournisseur peut coûter dix fois moins que son plus grand, voire moins encore. La [liste des modèles](https://kalamu.frederickmadore.com/guide/fr/models.html) dit ce que chacun facture pour cent pages ou une heure de son. Essayez d’abord
le plus petit sur quelques pages représentatives. Un imprimé net en demande rarement plus.

- **Avant de lancer**, **Coût estimé** montre ce que le traitement devrait coûter, d’après le nombre de pages, ou la durée d’un enregistrement, et les prix publiés par le fournisseur.
- **Pendant et après**, la page du traitement montre ce qui a été réellement consommé.
- **La facture du fournisseur fait foi.** Les prix changent. La liste de Kalamu porte sa date, et Kalamu en cherche une plus récente à son démarrage.

Les prix sont en dollars américains. **Paramètres › Dépenses › Devise** les montre en euros, en livres, en dollars canadiens ou australiens ou en francs suisses, à un taux approximatif.

Quelques cas coûtent plus qu’on ne le croirait :

- **Un long texte envoyé à Claude Haiku 5.5.** Au-delà de 100 000 jetons, une requête coûte cinq fois plus cher. L’estimation en tient compte.
- **Une page que Claude Fable, Opus ou Sonnet refuse.** Anthropic la fait lire par un autre Claude dans la même requête. Le résultat nomme le modèle qui a répondu, et la part de chacun est comptée à son propre prix.
- **Une photographie lue par un ancien modèle d’OpenAI**, GPT-6 Astra, coûte environ quatre fois ce que les autres facturent pour la même image.

## Trois façons de payer moins {#trois-facons-de-payer-moins}

1. **Ne jamais payer deux fois.** Chaque page est enregistrée dès qu’elle arrive. Un traitement interrompu reprend sans renvoyer ce qui est fait, et relancer les mêmes fichiers avec le même modèle, le même prompt et les mêmes réglages ne coûte rien.
2. **Attendre un jour pour payer moitié moins.** Dans Nouveau traitement, choisissez **Moins cher** plutôt que **Plus rapide**. Le traitement part au service de traitement par lots du fournisseur, et la réponse arrive dans la journée, souvent plus tôt. Vous pouvez fermer Kalamu entre-temps.
3. **Travailler [hors ligne](offline.md)**, pour rien.

> **Avec le mode moins cher**, certains travaux partent quand même tout de suite et au prix habituel : une analyse qui cite le texte, une transcription traduite avec ses horodatages, et un registre lu avec **Lire chaque page avec la page précédente**. Nouveau traitement le dit. Les
> enregistrements envoyés à Voxtral, de Mistral, attendent comme les autres, mais Mistral ne fait pas de remise sur le son. Enfin, Mistral ne garde les réponses d’un lot que 24 heures : ouvrez Kalamu dans la journée pour les récupérer.

## Tenir un budget {#tenir-un-budget}

| Pour limiter | Réglez | Où |
| --- | --- | --- |
| Un traitement | **Arrêter à ($US)** | Nouveau traitement, au-dessus de **Lancer** |
| Tous les traitements qui n’ont pas leur propre limite | **Arrêter un traitement à ($US)** | **Paramètres › Dépenses** |
| Tout votre travail du mois | **Arrêter tout travail dans un mois à ($US)** | **Paramètres › Dépenses** |

Quand un plafond est atteint, Kalamu n’envoie plus rien et se met en pause. Ce qui était déjà envoyé est enregistré, et payé. La page du traitement indique *Mis en pause par Kalamu*, avec ce qu’il a coûté, et vous laisse relever le plafond ou continuer sans. Le plafond du mois compte tous
les traitements et la recherche par le sens. Les modèles qui ne coûtent rien continuent de travailler.

En mode moins cher, un lot ne contient que les pages pour lesquelles le plafond laisse de la place. Les autres attendent son retour, quand on sait ce qu’il a vraiment coûté, et la page du traitement le dit. Avec un plafond inférieur à l’estimation, un traitement passe donc par plusieurs lots, l’un après l’autre, chacun
d’une journée au plus. Si vous fermez Kalamu entre-temps, cliquez sur **Reprendre** pour envoyer la suite. Les lots que vos autres traitements ont envoyés et qui ne sont pas revenus comptent dans le plafond du mois, à leur estimation.

Deux autres choses vous protègent :

- **Un traitement qui coûte bien plus que son estimation se met en pause** dès qu’il la dépasse de moitié, et d’au moins dix cents. Regardez ce qu’ont coûté les pages terminées, puis cliquez sur **Reprendre**. Une case, dans **Paramètres › Dépenses**, désactive ce contrôle.
- **Un modèle bien plus cher que la tâche ne le demande est signalé** quand vous le choisissez, avec un autre moins cher à essayer.

**Annuler** arrête ce qui n’est pas encore envoyé. Les pages déjà parties se terminent d’abord, et sont payées.

## Ce que vous avez dépensé, mois par mois {#ce-que-vous-avez-depense}

**Paramètres › Dépenses › Ce qui a été dépensé** additionne votre travail par mois, et chaque mois s’ouvre sur ce qu’ont coûté chaque fournisseur et chaque projet.

![Paramètres › Dépenses : deux mois, l’un ouvert sur ce qu’ont coûté chaque fournisseur et chaque projet, les moteurs sur cet ordinateur comptés à part, sans rien à payer](../images/fr/spending.png)
*Deux mois de travail, l’un ouvert sur ses fournisseurs et ses projets.*

**Exporter en tableur…** écrit chaque appel payé de l’année dans un classeur Excel, accompagné d’un CSV, pour vos comptes ou le rapport d’un financement. Supprimer un traitement ne change pas ce qu’il a coûté, et une nouvelle liste de prix non plus. Ce relevé reste sur votre ordinateur.

Depuis un terminal, `kalamu-cli spending` additionne le même relevé : voyez [Les dépenses](command-line-settings.md#depenses).

## Où vont vos fichiers

- **Chez le fournisseur que vous avez choisi, et nulle part ailleurs.** Ils vont directement de votre ordinateur à Google, OpenAI, Anthropic ou Mistral, avec votre propre clé. Kalamu n’a pas de serveur : son auteur ne voit jamais vos fichiers, vos clés ni vos résultats.
- **Avec un modèle hors ligne, nulle part.**
- **Avec un [serveur à vous](other-servers.md#ce-qui-est-envoye-et-ou)**, ils vont à l’adresse que vous avez donnée. Sur votre ordinateur, ils y restent. Sur le réseau, ils vont à une machine que quelqu’un fait tourner, selon ses règles, et Kalamu vous le demande d’abord.
- **Vos résultats restent sur votre ordinateur**, dans le [dossier de données](data.md) de Kalamu, jusqu’à ce que vous les supprimiez.

Ce qu’un fournisseur fait de ce qu’il reçoit dépend de ses conditions d’utilisation de l’API : combien de temps il le garde, et s’il peut s’en servir pour entraîner ses modèles. Elles sont en général plus strictes que celles de son application de discussion, et votre établissement a peut-être
son propre accord. Si vos sources sont sensibles (entretiens avec des personnes vivantes, archives à accès restreint), lisez ces conditions, renseignez-vous auprès de votre établissement, et pensez à travailler hors ligne. Un projet peut aussi
[refuser tout modèle en ligne](projects.md#garder-un-projet-sur-cet-ordinateur).

Kalamu demande à Google, à chaque requête, de ne pas garder de journal de ce qui lui est envoyé, quel que soit le réglage de votre projet Google Cloud. Il supprime aussi chez Google chaque lot récupéré, avec ses fichiers. La [politique de confidentialité](../../privacy.md) (en anglais) dit en
détail ce qui est envoyé, à qui, et ce qui est gardé.

## Avant d’envoyer des sources qui ne vous appartiennent pas

Vérifiez que vous en avez le droit : le règlement d’une salle de lecture, un formulaire de consentement, la licence d’un éditeur. Kalamu ne peut pas le savoir. Il envoie ce que vous lui donnez au fournisseur que vous choisissez.
