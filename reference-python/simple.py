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