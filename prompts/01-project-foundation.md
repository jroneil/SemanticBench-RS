# SemanticBench-RS — Tutorial Initialization and Chapter 1

## Objective

Establish the initial repository baseline and complete Chapter 1 of the public SemanticBench-RS tutorial.

This is a small, tutorial-first learning project, not an enterprise application. Prioritize education, simplicity, technical correctness and reproducibility.

## 1. Review existing documentation

Read and follow:

- `AGENTS.md`
- `README.md`
- `LICENSE`
- `docs/PRD.md`
- `docs/ARCHITECTURE.md`
- `docs/IMPLEMENTATION.md`
- `docs/BENCHMARK-METHODOLOGY.md`

Resolve any documentation inconsistencies while preserving the approved project scope.

## 2. Verify repository structure

Preserve the following directory structure:

```text
SemanticBench-RS/
├── backend/
├── benchmarks/
├── datasets/
├── docs/
├── frontend/
│   └── semanticbench-ui/
├── reference-python/
├── tutorial/
├── AGENTS.md
├── LICENSE
└── README.md
```

- Correct any accidental nesting under `docs/`.
- Preserve the existing Next.js application.
- Update documentation references to use `frontend/semanticbench-ui/`.
- Create or update the root `.gitignore`.
- Exclude build artifacts, model caches, downloaded weights, Python virtual environments, local configuration and credentials.
- Do not introduce unnecessary dependencies or infrastructure.

## 3. Establish development environment baseline

Inspect and record installed versions of:

- Operating system
- Rust and Cargo
- Python and pip
- Node.js and npm
- Git
- Docker, if available

Do not install or upgrade software without approval.

Document missing prerequisites and distinguish required tools from optional tools.

## 4. Create the tutorial index

Create `tutorial/README.md` containing:

- Tutorial purpose and intended audience.
- Learning objectives.
- Required knowledge and prerequisites.
- Development environment setup.
- Chapter navigation.
- Instructions for reproducing each chapter.
- Explanation of the project's scope limitations.
- Current chapter completion status.

Use the existing ten-chapter roadmap.

## 5. Complete Chapter 1 — Understanding Hugging Face

Create:

`tutorial/01-hugging-face.md`

Write this as a standalone educational chapter suitable for eventual public publication.

Explain:

- What Hugging Face is.
- The Model Hub, Datasets and Spaces.
- What a model card contains.
- What embedding models do.
- How embeddings differ from generative language models.
- What tokenization, pooling and normalization mean.
- What cosine similarity measures.
- What Safetensors files contain.
- What Hugging Face Candle provides.
- How Candle differs from Ollama.
- Why this project uses native Rust inference.
- Why Python will be used as a reference implementation.

Use `sentence-transformers/all-MiniLM-L6-v2` as the initial model.

Examine its official model card and available model files. Verify its architecture, embedding dimensions, sequence length, pooling requirements, normalization behavior and license against authoritative sources.

Explain the purpose of the relevant model files and provide links to official resources.

Include a simple practical exercise that teaches the reader how to inspect the model repository.

Conclude with:

- What the reader learned.
- Verification checklist.
- Common misconceptions.
- Preparation for Chapter 2.

## 6. Establish Git baseline

Inspect the current Git status.

If the repository has not been initialized, initialize it locally.

Verify that no credentials, generated dependencies, downloaded weights or unrelated files will be committed.

Create a clean initial commit and a Chapter 1 Git tag after successful verification. Do not push to a remote repository without approval.

## Scope restrictions

Do not:

- Implement Candle inference yet.
- Implement Python embeddings yet.
- Build frontend screens.
- Add a database.
- Add authentication.
- Add Ollama integration.
- Add GPU support.
- Implement RAG.
- Introduce additional embedding models.
- Begin Chapter 2.

## Completion report

Report:

1. Files created or modified.
2. Repository structure.
3. Development environment versions.
4. Verified model characteristics.
5. Documentation inconsistencies corrected.
6. Verification results.
7. Git commit and tag.
8. Blockers or unresolved questions.
9. Readiness for Chapter 2.

Stop after completing Chapter 1 and wait for approval.

Guiding principle: Learn the technology. Prove the results. Teach the reader. Keep the project small.