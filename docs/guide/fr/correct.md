---
title: Corriger et traduire des textes
nav: Corriger et traduire
lede: Réparer un texte qu’une machine a mal lu, ou le traduire page par page, en gardant toujours l’original sous les yeux.
description: Corriger l’OCR d’un PDF ou d’un fichier texte en voyant chaque changement, garder les mots à leur place sur la page, et traduire avec votre propre glossaire.
---

[English](../correct.md)

## Corriger un texte existant

Choisissez **Corriger un texte existant** quand une machine a déjà lu la page, et l’a mal lue. Le
texte peut être :

- la couche de texte d’un PDF, celle que l’on peut y sélectionner ;
- un fichier texte venu d’une bibliothèque numérique ou d’un ancien projet ;
- le texte d’un traitement précédent, envoyé avec **Utiliser ce texte dans un nouveau traitement**.

Le texte copié d’un PDF arrive souvent avec des mots collés, ou de l’arabe à l’envers. Kalamu le lit
d’après la place des lettres sur la page : les mots sont séparés, et dans l’ordre où vous les lisez.

Un modèle le corrige page par page, en gardant l’orthographe et la formulation de l’époque. La
relecture signale tout ce qu’il a changé par rapport à l’original : vous vérifiez les changements, et
non toute la page. Trois prompts sont prêts :

| Prompt | Pour |
| --- | --- |
| **Document imprimé ou journal** | Un texte imprimé, dont les colonnes sont remises dans l’ordre |
| **Document manuscrit** | La transcription d’un manuscrit : seuls changent les mots mal lus, jamais l’orthographe ni les abréviations de l’auteur |
| **Correction OCR en gardant la mise en page** | Un texte dont les lignes ne doivent pas bouger, pour l’ALTO XML, le PAGE XML et un PDF interrogeable |

Certains PDF contiennent un texte qui paraît juste à l’écran et n’a aucun sens en dessous : mauvais
encodage, mots collés, OCR défectueux, ou lettres tracées comme des formes. Kalamu vérifie les
premières pages sur votre ordinateur avant tout envoi, nomme celles qu’il ne peut pas lire et propose
**Extraire le texte** à la place.

### Laisser le modèle voir la page

Un modèle qui n’a que le texte devine les mots mal lus. S’il lit aussi les images, il peut regarder.
Sous **Images des pages**, cochez **Envoyer l’image de chaque page avec son texte**, pour un PDF ou le
texte d’une extraction précédente. Cela coûte plus cher que le texte seul. L’estimation compte les
images, et Nouveau traitement indique au-dessus de **Lancer** qu’elles seront envoyées.

### Garder les mots à leur place

Tesseract, LightOnOCR-3, Soma-1X Lite et Mistral OCR disent où se trouve le texte sur la page. Quand
vous corrigez un texte venu de l’un d’eux, **Résultats** propose de nouveau **ALTO XML**, **PAGE XML**
et, pour un PDF, **PDF interrogeable** : les mots corrigés reprennent la place des mots mal lus. Si une
page a été largement réécrite, son texte est posé sur la page entière, à titre d’estimation.

L’exemple de chaîne de traitement **Lire et corriger, en gardant les positions** fait tout cela en
deux étapes : Tesseract lit sur votre ordinateur, puis un modèle corrige ligne par ligne. Vous
choisissez la langue des documents pour la première, et si la seconde voit l’image de chaque page.

Cela marche pour des pages que Tesseract lit déjà assez bien. Pour des scans abîmés, des colonnes
compliquées, des tableaux ou des manuscrits, extrayez plutôt le texte avec LightOnOCR-3 ou Mistral
OCR.

## Traduire un texte

**Traduire un texte** prend un fichier texte, la couche de texte d’un PDF ou le texte que vous avez
corrigé dans un traitement précédent, et le met dans la langue de votre choix, page par page. Rien
n’est résumé ni laissé de côté, et les noms restent tels qu’ils sont écrits. La relecture montre la
traduction à côté du texte. Comme pour une correction, un PDF dont le texte est illisible est repéré
avant tout envoi.

Corrigez d’abord, traduisez ensuite : une traduction ne vaut que ce que vaut le texte dont elle part.
Une transcription traduite garde ses locuteurs et son horodatage : la traduction peut donc aussi être
enregistrée en [sous-titres](export.md#formats).

### Un glossaire de vos propres termes

Un terme doit être traduit de la même façon à chaque page. Sous **Glossaire**, écrivez un terme par
ligne, avec la traduction voulue après un signe égal, et une barre entre ses graphies :

```text
medersa | médersa = madrasa
```

Les majuscules, les accents et les retours à la ligne ne comptent pas, ni l’appel de note qui touche
un terme. Dans un projet, **Ajouter les traductions de ce projet (…)** remplit la liste à partir de
[son dictionnaire](dictionary.md#traductions-pour-un-glossaire).

- **Vérifiez qu’il a été suivi.** Le modèle est invité à employer votre traduction, et peut accorder
  un terme selon la phrase. Kalamu liste les termes qu’il n’a employés nulle part dans leur page, parmi
  [les passages à relire](#passages-a-relire).
- **Il ne coûte presque rien.** Chaque page n’est envoyée qu’avec les termes qui s’y trouvent.
  L’estimation ne compte pas ces quelques mots.
- **Changez un terme, et ne payez que ses pages.** Relancez le traitement : seules les pages qui
  contiennent ce terme sont traduites de nouveau.
- **Il est conservé.** `provenance.json` consigne les termes envoyés avec chaque page, et une
  [configuration](workflows.md#les-configurations-des-réglages-à-reprendre) enregistrée garde son glossaire.

### Les passages à relire {#passages-a-relire}

Une traduction peut se lire très bien et avoir perdu un paragraphe, ou changé 1957 en 1975. Quand une
page est traduite, Kalamu la compare à son original sur votre ordinateur, et liste les passages à relire
au-dessus des deux textes :

| Ce que dit la liste | Ce qui a pu arriver |
| --- | --- |
| **Un paragraphe que rien ne semble traduire** | Il a été oublié. Un trait jaune dans la traduction montre où il se trouverait |
| **« 1957 » n’est pas dans la traduction, qui a ici « 1975 »** | Une date ou un chiffre a été changé |
| **Le glossaire donne « madrasa » pour « médersa », que la traduction n’emploie pas** | Le modèle a choisi un autre mot |
| **La page fait 48 % de la longueur habituelle ici** | Une partie manque, ou figure deux fois |

![Deux passages à relire au-dessus d’une page et de sa traduction, avec 1957 marqué dans l’original et, à côté, la phrase qui donne 1975](../images/fr/translation.png)
*Le rapport dit 1957, et la traduction 1975.*

Choisissez un passage pour le voir marqué dans les deux textes. Si la traduction est fausse, appuyez sur
**Corriger** : la liste suit ce que vous changez. Si elle est juste, appuyez sur **C’est juste** : le
passage quitte la liste, et n’y revient que si son texte change. **Suite : Page 12** va à la page suivante
où il reste quelque chose, et une page que vous marquez comme relue n’a plus rien à relire.

- **Un passage de la liste est souvent juste.** Des miles remplacent des kilomètres, ou un nombre est
  écrit en toutes lettres. Quand une traduction écrit beaucoup de ses nombres en lettres, comme en yoruba
  ou en dioula, seuls ceux qu’un autre nombre remplace sont listés.
- **Un passage qui n’y est pas peut quand même être faux.** Kalamu compare les paragraphes, les nombres,
  les termes et les longueurs. Il ne juge jamais le sens : une négation oubliée passe inaperçue. Les
  nombres inférieurs à 13 sont laissés de côté, car on les traduit souvent en toutes lettres.
- **Le traitement entier.** Sur la page du traitement, **Par rapport à l’original** dit combien de
  passages il reste. **Les relire** ouvre le premier, et **Enregistrer le rapport…** les écrit tous, ceux
  que vous avez jugés justes compris. Dans un projet, [**À vérifier**](projects.md#ce-quil-faut-verifier)
  liste ces pages sous **Traduction à vérifier**.
- **Vos traductions précédentes aussi.** Elles sont comparées de la même façon, tant que le fichier dont
  elles partent n’a pas changé. Rien n’est envoyé, et rien n’est payé.
