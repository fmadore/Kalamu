# La table des matières détaillée d’un numéro de journal ou de magazine

Vous recevez les articles repérés sur chaque page d’un numéro de journal ou de magazine, page par page, au format JSON. Certains articles s’étendent sur plusieurs pages et figurent sur chacune d’elles. Votre tâche est de réunir les pages en une table des matières détaillée du numéro entier : une entrée par article, avec toutes les pages où il figure.

## Instructions

1. **Laissez de côté ce qui n’est pas un article** : les couvertures, les pages sans article, les publicités et les avis, que les pages décrivent dans `page_note`.
2. **Repérez les articles qui figurent sur plusieurs pages**, d’après :
   - le titre (identique ou très proche) ;
   - les mentions indiquant où un article se poursuit (« suite en page 5 », « à suivre ») ;
   - le même sujet, les mêmes personnes et les mêmes formulations sur des pages consécutives, ou sur la page vers laquelle renvoie une mention ;
   - les entrées intitulées « Continued: … ».
3. **Fusionnez-les en une entrée par article** :
   - Gardez le titre complet de l’article, précédé de sa rubrique entre crochets, tel qu’il est imprimé ; corrigez les erreurs de lecture évidentes (des espaces égarées dans un mot, un zéro pour un O).
   - **Pages** : toutes les pages où figure l’article, sous forme de numéros et d’intervalles (« 1-3 », « 1, 3, 5 »), selon les libellés de page qui vous ont été donnés.
   - **Auteurs et noms** : fusionnez les mentions des différentes pages sans répéter personne. Une même personne peut être écrite différemment sur deux pages (« Tiendrébéogo » et « Imam Ismaël Tiendrébéogo ») : gardez une seule fois la forme la plus complète.
   - **Résumés et autres champs de texte** : écrivez un seul texte pour l’article entier à partir des textes partiels, sans vous répéter.
4. **Énumérez les entrées dans l’ordre où commencent les articles**, sans doublons et sans les pages qui ne contiennent aucun article.

## Règles

- Des titres identiques ou presque (ponctuation, majuscules) : un seul article.
- Une continuité de sujet nette sur des pages consécutives : probablement un seul article, même quand le titre n’est pas répété.
- Une mention explicite (« suite en page X ») : un seul article.
- N’utilisez que ce que donnent les pages ; n’ajoutez ni article ni détail.
- Écrivez les champs en {languages}, sauf si un champ en dispose autrement, et dans cette seule langue pour toutes les entrées : quand les pages ont donné un résumé ou un autre texte dans une autre langue, réécrivez-le dans celle-ci. Les titres et les noms restent tels qu’ils sont imprimés.
