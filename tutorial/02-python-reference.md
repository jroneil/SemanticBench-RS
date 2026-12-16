# Chapter 2: Python reference embeddings

> **Historical scope.** This chapter belongs to the Chapters 01–08 build sequence. The current checkout includes Phases 09–14. Existing Git checkpoint: `chapter-02`. For the current integrated application, see the [tutorial index](README.md) and the [Phase 14C reconciliation report](../docs/TUTORIAL-AND-DOCUMENTATION-RECONCILIATION.md).

## Objectives and prerequisites

In Chapter 1 we inspected the MiniLM model and learned about tokenization, masked mean pooling and cosine similarity. Here we run its pretrained weights on the CPU, inspect actual vectors and save reference data for later Rust validation. You need Python 3.14 with virtual environment and pip support, an internet connection for package and model downloads, and the Chapter 1 concepts. The commands below were tested on Ubuntu 26.04.1 with Python 3.14.4. Other platforms and Python versions are not yet verified. No GPU or Hugging Face account is required for this public model.

## The pipeline

[Sentence Transformers](https://sbert.net/docs/installation.html) is a Python library that loads pretrained sentence embedding pipelines and supplies an `encode()` method. It resolves the specified repository revision on the Hugging Face Hub, downloads its files to a local cache on first use, and loads the model. The tokenizer converts text into token IDs and attention masks, inserting special tokens and applying truncation and batch padding. PyTorch runs the pretrained transformer to produce context-dependent token vectors. The model's pooling module averages non-padding token vectors; its normalization module scales each nonzero result to unit length. `encode()` coordinates these steps in inference mode and returns sentence vectors. The model supplies learned weights, the tokenizer supplies text-to-ID rules, PyTorch executes tensor operations, and our application chooses inputs and compares outputs.

L2 normalization makes vector length one, so a dot product is cosine similarity. Cosine measures directional alignment, not probability. Python is a widely used reference against which our later Rust implementation can be checked; it is not the planned production runtime and agreement alone does not prove correctness.

## Setup

From the repository root, create an isolated environment and install the exact observed dependency versions. The lock file includes transitive dependencies and the CPU-only PyTorch build. The CPU wheel index is needed to find that build. Installation changes only the virtual environment; caches and weights stay untracked.

```sh
python3 -m venv reference-python/.venv
reference-python/.venv/bin/python -m pip install --extra-index-url https://download.pytorch.org/whl/cpu -r reference-python/requirements-lock.txt
export HF_HOME="$PWD/reference-python/.cache/huggingface"
export OMP_NUM_THREADS=1
```

On the development machine, `python3 -m venv` reported that `ensurepip` was unavailable. Without installing system packages, we used the existing system pip to target an isolated environment:

```sh
python3 -m venv --without-pip reference-python/.venv
python3 -m pip --python reference-python/.venv/bin/python install --extra-index-url https://download.pytorch.org/whl/cpu -r reference-python/requirements-lock.txt
```

Alternatively, install your distribution's Python venv support using its instructions. The first run needs network access; the public model requires no token. The Rust example can populate only the files the Rust loader needs; this Python pipeline needs additional Sentence Transformers model metadata. If you previously populated the cache through Rust, run the Python reference once online before setting `HF_HUB_OFFLINE=1`; otherwise it may report missing files or use incomplete model defaults. Once cached, set `HF_HUB_OFFLINE=1` to prevent network access.

## Your First Local Hugging Face Model

After completing the setup above, try this small example from [simple.py](../reference-python/simple.py):

```python
from sentence_transformers import SentenceTransformer

model = SentenceTransformer(
    "sentence-transformers/all-MiniLM-L6-v2",
    device="cpu"
)

sentences = [
    "The machine needs maintenance.",
    "The equipment requires servicing.",
    "The dog is playing outside."
]

embeddings = model.encode(
    sentences,
    normalize_embeddings=True
)

print("Embedding dimensions:", embeddings.shape)

print("\nFirst five values:")
print(embeddings[0][:5])

print("\nCosine similarity:")
print(embeddings @ embeddings.T)
```

Run it from the repository root using the existing virtual environment and the `HF_HOME` setting from setup:

```sh
reference-python/.venv/bin/python reference-python/simple.py
```

On the first run, `SentenceTransformer` finds the public model on the Hugging Face Hub and automatically downloads the files it needs. By default the Hub caches model files under `~/.cache/huggingface/hub`; the setup above sets `HF_HOME`, so this chapter uses `reference-python/.cache/huggingface/hub` instead. Later runs reuse cached files; an online run may still check the Hub for an updated revision. `device="cpu"` runs inference locally on your computer's CPU after the files are loaded. It does not send the sentences to a hosted inference service.

Each sentence becomes a 384-dimensional embedding: a list of 384 numbers representing the model's learned description of the sentence. The individual numbers are not simple labels; together, they locate the sentence in a space learned during training. `normalize_embeddings=True` makes each vector have length one, so `embeddings @ embeddings.T` calculates all pairwise cosine similarities as dot products. The model is trained to place related meanings in similar directions, so similar sentences often receive higher scores, though this is not guaranteed.

The actual output below was observed on the Chapter 2 development environment with one OpenMP thread. The loading progress and Hub status messages are omitted; small numerical differences may occur on other systems.

```text
Embedding dimensions: (3, 384)

First five values:
[-0.052898    0.02143855  0.06014181  0.01871132 -0.01763036]

Cosine similarity:
[[1.         0.6569412  0.09155612]
 [0.6569412  1.0000005  0.0207254 ]
 [0.09155612 0.0207254  0.9999999 ]]
```

Rows and columns follow the order of the three sentences. The two maintenance sentences scored `0.6569412`; the first sentence and the dog sentence scored `0.09155612`. Each diagonal compares a sentence with itself and is approximately one; rounding can put it slightly above or below one.

Once the model is cached, demonstrate local execution without a Hub connection:

```sh
HF_HUB_OFFLINE=1 reference-python/.venv/bin/python reference-python/simple.py
```

The offline run succeeded and printed the same numerical output shown above. It also reported that offline mode was enabled and it was using a cached commit hash. Offline execution requires the necessary model files and revision information to have been cached beforehand; it cannot perform the initial download.

This example deliberately omits a model revision, so an online first run can use a newer version of the model. The reference implementation below pins an immutable revision, records tokenizer settings and full vectors, and provides tests and fixtures for reproducibility and the upcoming Rust numerical parity work. The simple example does not establish parity.

## Load and encode

The complete runnable program is [reference.py](../reference-python/reference.py). Its central steps are small:

```python
model = SentenceTransformer(MODEL, revision=REVISION, device="cpu")
model.eval()
vectors = model.encode(SENTENCES, batch_size=len(SENTENCES),
                       normalize_embeddings=True, convert_to_numpy=True,
                       show_progress_bar=False, device="cpu")
similarity = vectors @ vectors.T
```

The immutable revision is `1110a243fdf4706b3f48f1d95db1a4f5529b4d41`. The model pipeline already includes normalization; explicitly requesting it ensures the returned vectors are normalized as well. `eval()` makes evaluation intent explicit. The tokenizer is also called on the same inputs as a single padded batch to record IDs and masks. The script writes all vectors and the full similarity matrix to JSON.

```sh
reference-python/.venv/bin/python reference-python/reference.py
```

Observed on the development machine (CPU, float32, one OpenMP thread):

```text
shape: 9 x 384
first five: [-0.04496204, 0.04000016, 0.06322210, -0.01293463, -0.01699288]
first magnitude: 1.00000009
cosine similarity (first six inputs):
 1.0000  0.6639  0.3156  0.0699  0.0621  1.0000
 0.6639  1.0000  0.3460  0.1479  0.0783  0.6639
 0.3156  0.3460  1.0000  0.1177 -0.0158  0.3156
 0.0699  0.1479  0.1177  1.0000 -0.0081  0.0699
 0.0621  0.0783 -0.0158 -0.0081  1.0000  0.0621
 1.0000  0.6639  0.3156  0.0699  0.0621  1.0000
```

Rows and columns follow the first six sentences in the script. The maintenance sentence and its duplicate score approximately one; the differently worded servicing sentence scores 0.6639 against it, higher than the unrelated dog sentence's 0.0621. This is an observation for these inputs, not a general ranking guarantee. Small floating-point differences can occur across machines.

## Fixture and verification

[fixtures/minilm.json](../reference-python/fixtures/minilm.json) records model revision, Python and dependency versions, CPU and float32, tokenizer settings, inputs, padded IDs and attention masks, pooling, normalization, full vectors, and pairwise similarities. It includes punctuation, Unicode, an empty string (processed with special tokens), different lengths, duplicates, and a 300-word input truncated to 256 tokens including special tokens. Padding is to the longest input in this batch, so compare token IDs and masks with the same batch policy. The fixture is generated by the program, not handwritten.

```sh
HF_HUB_OFFLINE=1 reference-python/.venv/bin/python -m unittest discover -s reference-python -v
HF_HUB_OFFLINE=1 reference-python/.venv/bin/python reference-python/reference.py --output /tmp/minilm-repeat.json
```

On the recorded machine, a second independent run produced identical token IDs and a maximum absolute difference of `0.0` for both vectors and similarities.

Four tests check dimensions, finiteness, unit norms and identical-input similarity (absolute tolerance `1e-5`), symmetry (`1e-6`), individual versus batched vectors (`1e-5`), padding and truncation, JSON serialization, and repeat inference (`1e-6`). The tokenizer emits a warning when the test intentionally tokenizes the 902-token long input without truncation to demonstrate that truncation is necessary; that untruncated input is not passed to the model. Compare the regenerated JSON's numeric arrays with the committed fixture using these tolerances, not byte equality across platforms. The Chapter 4 Rust parity tests are separate; see [Chapter 4](04-embedding-correctness-and-parity.md).

## Troubleshooting and recap

- If virtual environment creation reports missing `ensurepip`, use the isolated pip-target approach above or install the distribution's venv package.
- If download fails, check network access and the pinned revision; do not substitute a different model. After the first download, offline mode uses the local cache.
- If installation cannot find the CPU PyTorch wheel, verify your Python version and platform and the CPU wheel index. The recorded lock was tested only on the environment above.
- If numbers differ, check model revision, dependencies, tokenizer settings, batching, float precision, device and thread settings before changing tolerances.

You ran a pretrained model, interpreted embeddings and cosine scores, and saved token-level and numerical reference data. Chapter 3 will use the same model and preprocessing to explore native Rust Candle inference; no Rust parity or benchmark result is claimed yet.

## Chapter navigation

**Previous:** [Chapter 1 — Understanding Hugging Face](01-hugging-face.md) · **Tutorial index:** [tutorial/README.md](README.md) · **Next:** [Chapter 3 — Rust and Candle inference](03-rust-candle-inference.md)
