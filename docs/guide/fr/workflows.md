---
title: Configurations et chaînes de traitement
lede: Enregistrez des réglages qui servent souvent, enchaînez-les sur les mêmes fichiers, et arrêtez-vous entre deux étapes pour vérifier le texte.
description: Enregistrer les réglages d’un traitement, enchaîner des étapes qui attendent votre relecture, et ne payer de nouveau que celles qui ont changé.
---

[English](../workflows.md)

## Un traitement après l’autre

Tout texte que vous avez vérifié peut passer directement dans un nouveau traitement avec
**Utiliser ce texte dans un nouveau traitement** : l’analyser, le corriger ou le traduire, sans
relire les fichiers.

Quand vous refaites souvent la même suite d’opérations, enregistrez-la :

- une **configuration**, ce sont les réglages d’un traitement (tâche, modèle, prompt, options)
  enregistrés sous un nom, pour lancer le lot suivant en un clic, et à exporter pour la partie
  méthodologique d’un article ;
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
