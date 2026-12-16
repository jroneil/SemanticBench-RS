# Chapter 1: Understanding Hugging Face

> **Historical scope.** This chapter belongs to the Chapters 01–08 build sequence. The current checkout includes Phases 09–14. Existing Git checkpoint: `chapter-01`. For the current integrated application, see the [tutorial index](README.md) and the [Phase 14C reconciliation report](../docs/TUTORIAL-AND-DOCUMENTATION-RECONCILIATION.md).

## What you will learn

You will navigate a model repository, identify the files needed for an embedding model, and explain how text becomes a vector for similarity search. You need a browser and an internet connection, basic programming familiarity, and no machine learning background. This chapter is an inspection exercise: no packages, model weights, or code need to be installed or run.

## Hugging Face and the Hub

[Hugging Face](https://huggingface.co/docs/hub/index) is a company and an open-source ecosystem for sharing and working with machine learning. Its Hub hosts versioned repositories. The **Model Hub** holds model cards, configurations and weights; [Datasets](https://huggingface.co/docs/hub/datasets) hosts datasets and their documentation; [Spaces](https://huggingface.co/docs/hub/spaces) hosts interactive applications and demos. A repository can contain several file formats for different runtimes. A Hub account is not needed to inspect this public model.

A **model card** describes a model's intended uses, training, limitations, license and usage examples, as available. Read it before using a model: a model's name alone does not guarantee it suits your language, domain or task. Cards vary in completeness; absence of a limitation is not evidence that none exists.

## From text to similarity

An embedding model transforms text into a fixed-length list of numbers, a **vector**. Training encourages useful relationships in that vector space: similar meanings may have nearby directions. For example, a question about a faulty gauge might be close to a procedure on out-of-tolerance instruments, even with different words. This is an illustration, not a measured result; similarity is imperfect and depends on the model and data.

A generative language model typically predicts subsequent tokens to produce text. This model is an encoder trained to represent sentences for comparison; it does not answer a question by generating an explanation. Both use neural networks and tokens, but their outputs and purposes differ.

The pipeline we will study is:

1. **Tokenization:** split and convert text into token IDs using the model's vocabulary and rules, add required special tokens, truncate long input, and pad shorter inputs when batching. An attention mask identifies real tokens versus padding.
2. **Transformer:** calculate contextual token vectors: the representation of a token depends on its surrounding tokens.
3. **Pooling:** combine token vectors into one sentence vector. For this model, use the attention mask to average non-padding token vectors, including its special tokens. Dividing by the count of unmasked tokens prevents padding from skewing the result.
4. **Normalization:** L2 normalization divides a nonzero vector by its length, giving a unit vector. The model's Sentence Transformers pipeline includes normalization; its Transformers example explicitly normalizes after mean pooling. Do not infer normalization merely from the transformer weights. Match the complete pipeline in both implementations.

**Cosine similarity** is the dot product divided by the product of the two vector lengths: `cos(a, b) = (a · b) / (||a|| ||b||)`. It measures alignment in direction, not the probability that two texts mean the same thing. It ranges from -1 to 1 for nonzero vectors; closer to 1 means more aligned. For unit vectors the dot product equals cosine similarity. A zero vector has undefined cosine similarity and needs explicit handling in an implementation.

## Inspect the initial model

We use [`sentence-transformers/all-MiniLM-L6-v2`](https://huggingface.co/sentence-transformers/all-MiniLM-L6-v2), an English sentence and short-paragraph encoder. The following facts were checked on 2026-12-14 against its model card and repository at revision [`1110a243fdf4706b3f48f1d95db1a4f5529b4d41`](https://huggingface.co/sentence-transformers/all-MiniLM-L6-v2/tree/1110a243fdf4706b3f48f1d95db1a4f5529b4d41). A revision identifies a snapshot; `main` can change. Use this revision for future experiments and record it with results.

- **Architecture:** MiniLM based on an uncased BERT encoder; [configuration](https://huggingface.co/sentence-transformers/all-MiniLM-L6-v2/blob/1110a243fdf4706b3f48f1d95db1a4f5529b4d41/config.json) specifies `BertModel`, six layers, 12 attention heads and hidden size 384. The model card describes fine-tuning for sentence embeddings.
- **Output:** a 384-dimensional sentence vector after pooling.
- **Length:** the Sentence Transformers [configuration](https://huggingface.co/sentence-transformers/all-MiniLM-L6-v2/blob/1110a243fdf4706b3f48f1d95db1a4f5529b4d41/sentence_bert_config.json) sets `max_seq_length` to 256; longer inputs are truncated by default, including the token budget for special tokens. The transformer configuration has 512 position embeddings; this capacity is not the default sentence-encoder limit. Fine-tuning used a length of 128, a separate training setting.
- **Pooling and normalization:** [pooling configuration](https://huggingface.co/sentence-transformers/all-MiniLM-L6-v2/blob/1110a243fdf4706b3f48f1d95db1a4f5529b4d41/1_Pooling/config.json) selects mean pooling; [modules.json](https://huggingface.co/sentence-transformers/all-MiniLM-L6-v2/blob/1110a243fdf4706b3f48f1d95db1a4f5529b4d41/modules.json) orders transformer, pooling and normalization. The [model card](https://huggingface.co/sentence-transformers/all-MiniLM-L6-v2/blob/1110a243fdf4706b3f48f1d95db1a4f5529b4d41/README.md) shows masked mean pooling and L2 normalization.
- **License:** the model card identifies Apache-2.0. The model's license is separate from this repository's MIT license; check the applicable terms before redistribution.

### Files and their roles

Browse the [pinned file list](https://huggingface.co/sentence-transformers/all-MiniLM-L6-v2/tree/1110a243fdf4706b3f48f1d95db1a4f5529b4d41). Useful files include:

| File | Purpose |
|---|---|
| `README.md` | Model card: intended uses, limitations, examples and license metadata. |
| `config.json` | Transformer architecture and dimensions, not the complete sentence embedding pipeline. |
| `model.safetensors` | Learned tensor weights for the model. |
| `tokenizer.json`, `tokenizer_config.json`, `vocab.txt`, `special_tokens_map.json` | Tokenizer representation, settings, vocabulary and special-token mappings. |
| `sentence_bert_config.json` | Sentence encoder settings, including maximum sequence length. |
| `modules.json`, `1_Pooling/config.json` | Sentence Transformers pipeline order and pooling settings. |
| `pytorch_model.bin`, `rust_model.ot`, `tf_model.h5`, `onnx/`, `openvino/` | Alternative weight formats or exports for other runtimes; not all are needed for this tutorial. |

[Safetensors](https://huggingface.co/docs/safetensors/index) is a format for storing named tensors, their shapes and data types, and tensor data. Model weights are learned numbers, not the tokenizer or executable inference code. The format avoids pickle-based object deserialization; it does not by itself certify that a model is suitable or trustworthy.

## Candle, Ollama and the reference

[Hugging Face Candle](https://github.com/huggingface/candle) is a Rust machine-learning framework providing tensors, operations, model components and support for loading formats including Safetensors. We plan to use it directly in a Rust CPU application, along with the model's tokenizer and configuration. This exposes the steps needed to understand inference and compare results; it is not a claim that Rust will be faster.

[Ollama](https://docs.ollama.com/) is a tool for running and serving models with an application-facing API, including embedding models. It operates at a different level of abstraction from Candle, a library embedded in Rust programs. Ollama is not required by this project.

Python and Sentence Transformers provide an established reference pipeline. In Chapter 2 we plan to pin the model and dependencies and generate reference vectors; later we will compare Rust tokenization, pooling, normalization and numerical results against those vectors. A reference helps find mistakes but is not an absolute guarantee of correctness. No Python embedding code has been implemented yet.

## Exercise: inspect a model repository

1. Open the [pinned model card](https://huggingface.co/sentence-transformers/all-MiniLM-L6-v2/blob/1110a243fdf4706b3f48f1d95db1a4f5529b4d41/README.md). Find its intended use, vector dimension, default truncation and license. Expected: sentence similarity/search, 384 dimensions, 256 word pieces and Apache-2.0.
2. Open the [pinned files](https://huggingface.co/sentence-transformers/all-MiniLM-L6-v2/tree/1110a243fdf4706b3f48f1d95db1a4f5529b4d41). Locate the weights, tokenizer, transformer configuration and pooling directory using the table above. Inspect `modules.json` and identify the order Transformer → Pooling → Normalize.
3. Compare `max_position_embeddings` in `config.json` with `max_seq_length` in `sentence_bert_config.json`. Expected: 512 versus 256; explain why these describe different limits. Record the revision alongside your notes.

If a link fails, check your connection and open the model's Files tab, then select the revision above. No model download is necessary. If a value on `main` differs, compare revisions instead of silently changing the experiment.

## Recap and verification

You learned how Hub repositories document models, how tokenization and pooling produce embeddings, why normalization and cosine similarity matter, and why we will compare Candle with a Python reference.

- [ ] I can find the pinned model card, file list and license.
- [ ] I can identify the 384-dimensional output and distinguish 256-token default truncation from 512 positions.
- [ ] I can explain masked mean pooling and L2 normalization.
- [ ] I can explain cosine similarity and identify the model weights and tokenizer files.
- [ ] I can explain the roles of Candle, Ollama and the Python reference.

## Common misconceptions

- An embedding is not generated prose, and cosine similarity is not a probability.
- A Safetensors file contains tensors, not the whole preprocessing and pooling pipeline.
- A 512-position architecture does not make 512 the model's default sentence-encoder limit.
- Mean pooling must exclude padding; using a model's raw token output alone does not reproduce its sentence embeddings.
- A model card's license and stated capabilities do not replace evaluation on your own data.

## Prepare for Chapter 2

Review Python virtual environments and the pinned model revision. Chapter 2 will establish a reproducible Python reference, including dependencies and preprocessing. Wait until that chapter is available before running embedding code or downloading weights.

## Chapter navigation

**Previous:** [Paper 00 — AI Where It Matters](../docs/whitepapers/00-ai-where-it-matters.md) · **Tutorial index:** [tutorial/README.md](README.md) · **Next:** [Chapter 2 — Python reference embeddings](02-python-reference.md)
