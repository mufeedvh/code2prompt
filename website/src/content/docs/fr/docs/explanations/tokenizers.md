---
title: Tokenisation dans Code2Prompt
description: Découvrez la tokenisation et comment Code2Prompt traite le texte pour les LLMs.
---

Lorsque l'on travaille avec des modèles de langage, le texte doit être transformé en un format que le modèle peut comprendre — **tokens**, qui sont des séquences de nombres. Cette transformation est gérée par un **tokeniseur**.

---

**CLI** — Le nombre de tokens annoncé est une **estimation** : Code2Prompt compte les fichiers
en parallèle après traitement et numérotation éventuelle, puis ajoute le coût estimé
du template. Le prompt complet n'est pas recompté. Les frontières entre fragments et
les transformations du template peuvent modifier le résultat ; l'estimation n'est
pas une borne supérieure garantie. Le champ numérique `token_count` garde son nom
et exclut l'enveloppe JSON ainsi que les échappements de sérialisation.

Dans la TUI v5, **Analysis** compte les tokens de la sortie complète avec le tokeniseur choisi, enveloppe JSON comprise. Le coût de chaque composant reste une estimation.

## Qu'est-ce qu'un Tokeniseur ?

Un tokeniseur convertit le texte brut en tokens, qui sont les blocs de construction pour la façon dont les modèles de langage traitent l'entrée. Ces tokens peuvent représenter des mots, des sous-mots ou même des caractères individuels, selon la conception du tokeniseur.

Pour `code2prompt`, nous utilisons le tokeniseur **tiktoken**. Il est efficace, robuste et optimisé pour les modèles OpenAI.
Vous pouvez explorer sa fonctionnalité dans le référentiel officiel

👉 [Référentiel GitHub de tiktoken](https://github.com/openai/tiktoken)

Si vous souhaitez en savoir plus sur les tokeniseurs en général, consultez le

👉 [Guide de tokenisation Mistral](https://docs.mistral.ai/guides/tokenization/).

## Implémentation dans `code2prompt`

La tokenisation est implémentée à l'aide de [`tiktoken-rs`](https://github.com/zurawiki/tiktoken-rs). `tiktoken` prend en charge ces encodages utilisés par les modèles OpenAI :

| Argument CLI | Nom de l'encodage       | Modèles OpenAI                                                           |
| ---- | ----------------------- | ----------------------------------------------------------------------- |
| `cl100k` | `cl100k_base`           | Modèles ChatGPT, `text-embedding-ada-002`                                |
| `p50k` | `p50k_base`             | Modèles de code, `text-davinci-002`, `text-davinci-003`                   |
| `p50k_edit` | `p50k_edit`             | Utiliser pour les modèles d'édition comme `text-davinci-edit-001`, `code-davinci-edit-001` |
| `r50k` | `r50k_base` (ou `gpt2`) | Modèles GPT-3 comme `davinci`                                             |
| `o200k` | `o200k_base`            | Modèles GPT-4o                                                           |

Pour plus de contexte sur les différents tokeniseurs, consultez le [OpenAI Cookbook](https://github.com/openai/openai-cookbook/blob/66b988407d8d13cad5060a881dc8c892141f2d5c/examples/How_to_count_tokens_with_tiktoken.ipynb)

> Cette page a été traduite automatiquement pour votre commodité. Veuillez vous référer à la version anglaise pour le contenu original.
