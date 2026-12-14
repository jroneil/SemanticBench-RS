"""Generate a small, reproducible CPU embedding reference."""
import argparse
import importlib.metadata
import json
import platform
from pathlib import Path

import numpy as np
import torch
from sentence_transformers import SentenceTransformer

MODEL = "sentence-transformers/all-MiniLM-L6-v2"
REVISION = "1110a243fdf4706b3f48f1d95db1a4f5529b4d41"
SENTENCES = [
    "The equipment requires maintenance.",
    "The machine needs servicing.",
    "The operator inspected the measuring instrument.",
    "The purchase order was approved.",
    "The dog is playing outside.",
    "The equipment requires maintenance.",
    "Café gauges read 20°C — проверка!",
    "",
    "calibration " * 300,
]


def load_model():
    model = SentenceTransformer(MODEL, revision=REVISION, device="cpu")
    model.eval()
    return model


def generate(model):
    tokenizer = model.tokenizer
    tokens = tokenizer(SENTENCES, padding=True, truncation=True,
                       max_length=model.max_seq_length, return_tensors="pt")
    vectors = model.encode(SENTENCES, batch_size=len(SENTENCES),
                           normalize_embeddings=True, convert_to_numpy=True,
                           show_progress_bar=False, device="cpu")
    similarity = vectors @ vectors.T
    names = ["sentence-transformers", "torch", "transformers", "tokenizers",
             "huggingface-hub", "numpy", "safetensors"]
    return {
        "model": MODEL, "revision": REVISION,
        "python": platform.python_version(),
        "dependencies": {n: importlib.metadata.version(n) for n in names},
        "device": "cpu", "precision": str(vectors.dtype),
        "tokenizer": {"max_length": model.max_seq_length, "padding": "longest in batch",
                      "padding_side": tokenizer.padding_side, "truncation": True,
                      "truncation_side": tokenizer.truncation_side,
                      "add_special_tokens": True, "pad_token_id": tokenizer.pad_token_id},
        "pooling": "attention-mask mean", "normalization": "L2",
        "sentences": SENTENCES, "input_ids": tokens["input_ids"].tolist(),
        "attention_masks": tokens["attention_mask"].tolist(),
        "embeddings": vectors.tolist(), "cosine_similarity": similarity.tolist(),
    }


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--output", type=Path, default=Path(__file__).parent / "fixtures" / "minilm.json")
    args = parser.parse_args()
    model = load_model()
    data = generate(model)
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps(data, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(f"shape: {len(data['embeddings'])} x {len(data['embeddings'][0])}")
    print("first five:", data["embeddings"][0][:5])
    print("first magnitude:", float(np.linalg.norm(data["embeddings"][0])))
    print("cosine similarity (first six inputs):")
    for row in data["cosine_similarity"][:6]:
        print(" ".join(f"{x: .4f}" for x in row[:6]))
    print(f"fixture: {args.output}")


if __name__ == "__main__":
    main()
