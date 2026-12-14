# Chapter 8A — Complete Application Startup and Testing Guide

## Objective

Correct and expand Chapter 8's startup, execution and testing instructions.

The current tutorial explains the frontend implementation but does not provide a sufficiently complete, reproducible guide for running and testing the entire application.

A developer unfamiliar with the repository must be able to follow the instructions from a fresh checkout without guessing commands, environment variables, ports or prerequisites.

## 1. Inspect the actual implementation

Review:

- README.md
- Chapters 7 and 8.
- backend/Cargo.toml
- Backend server configuration.
- Frontend package.json.
- Next.js configuration.
- Playwright configuration.
- Frontend environment variables.
- Existing test scripts.
- Model cache configuration.
- Semantic and BM25 index locations.

Verify all commands against the actual implementation.

## 2. Create a complete standalone guide

Create:

`docs/RUN-AND-TEST.md`

Organize the guide into the following sections.

### A. Prerequisites

Document:

- Required Rust version.
- Required Node.js and npm versions.
- Python requirements for reference verification only.
- Required browser installation for Playwright.
- Model download requirements.
- Disk and memory considerations.
- Required environment variables.

Explain which dependencies are needed for normal application operation and which are only needed for development or testing.

### B. First-time setup

Provide complete copy-and-paste commands for:

- Cloning the repository.
- Entering the repository root.
- Installing required dependencies.
- Preparing the Hugging Face model cache.
- Downloading the pinned model.
- Compiling the Rust backend.
- Installing frontend dependencies.
- Building both search indexes.

Explain the expected output of each command.

Explain the difference between build and rebuild and how to handle an existing index.

### C. Running the application

Provide explicit instructions using two separate terminals.

Terminal 1 — Rust backend:

- Starting directory.
- Required environment variables.
- Exact startup command.
- Expected startup messages.
- Backend URL.
- Health verification using curl.

Terminal 2 — Next.js frontend:

- Starting directory.
- Required environment variables.
- Exact startup command.
- Expected startup messages.
- Browser URL.

Explain that both terminals must remain running.

Provide separate instructions for development mode and optimized production builds.

### D. Manual browser testing

Provide a step-by-step manual acceptance test.

Include:

1. Open the application.
2. Verify backend readiness.
3. Select comparison mode.
4. Enter a search query.
5. Select top-K.
6. Execute the search.
7. Inspect semantic and BM25 results.
8. Compare document rankings.
9. Inspect result overlap.
10. Open a complete source document.
11. Return to search results.
12. Open application information.
13. Test an empty query.
14. Test an unrelated query.
15. Test an exact identifier.
16. Test backend connection failure.

For every step, document the expected behavior.

Include representative screenshots from the actual application.

### E. Recommended test queries

Provide a table containing:

- Search query.
- Purpose of the test.
- Expected qualitative behavior.
- Previously observed results.
- Known limitations.

Include:

- equipment giving incorrect readings
- how to handle defective incoming material
- vendor sent us bad parts
- calibration failure
- SPEC-482
- PX-482
- T-118
- CAL-002
- how to cook pasta

Do not guarantee exact scores or timings across environments.

### F. Direct API testing

Provide complete curl commands for every implemented API endpoint.

Include actual representative JSON responses.

Explain how to verify the backend independently of the frontend.

Include invalid request examples and expected HTTP status codes.

### G. Automated backend testing

Provide exact commands for running:

- Python reference tests.
- Rust embedding tests.
- Numerical parity tests.
- Semantic search tests.
- BM25 tests.
- HTTP API tests.
- Complete Rust test suite.
- Cargo formatting checks.
- Clippy.

Explain which tests require cached model files, generated indexes or a running server.

Document expected results.

### H. Automated frontend testing

Provide exact commands for running:

- TypeScript type checking.
- ESLint.
- Production build.
- Fixture-based browser tests.
- Actual backend integration tests.

Explain the purpose of each test category.

Clearly identify which tests require running servers.

### I. Complete integration testing procedure

Resolve the current port configuration ambiguity.

The normal application uses ports 8080 and 3000, while the documented integration tests expect ports 18080 and 13000.

Provide one complete, verified integration testing sequence using three terminals.

Terminal 1 — Start the Rust backend on the required integration test port.

Terminal 2 — Start Next.js on the required integration test port with the correct backend URL.

Terminal 3 — Configure Playwright and execute the automated tests.

Document all required environment variables, including:

- HF_HOME
- HF_HUB_OFFLINE
- PORT
- BACKEND_URL
- TEST_BASE_URL
- CHROME_PATH

Verify which variables are actually supported by the implementation.

Explain how to change ports safely.

Provide exact commands rather than general descriptions.

### J. Troubleshooting

Include common problems and their resolutions:

- Index already exists.
- Index missing.
- Stale index.
- Hugging Face model cache missing.
- Offline model loading failure.
- Cargo dependency cache missing.
- Port already in use.
- Backend connection unavailable.
- Incorrect backend URL.
- Incorrect Playwright test URL.
- Browser executable not found.
- npm dependency installation failure.
- Frontend build failure.
- Integration test timeout.

Include commands for diagnosing occupied ports and checking server readiness.

### K. Stopping and restarting

Explain how to:

- Stop both servers.
- Restart without rebuilding indexes.
- Rebuild indexes after changing documents.
- Restart after changing backend configuration.
- Run the compiled Rust executable directly.
- Run the production frontend.

## 3. Update Chapter 8

Expand the startup and testing sections of:

`tutorial/08-nextjs-search-interface.md`

Include a concise but complete quick-start sequence.

Link to `docs/RUN-AND-TEST.md` for detailed setup, manual acceptance testing, automated verification and troubleshooting.

Do not require the reader to search previous chapters for essential startup commands.

## 4. Update the repository README

Add a prominent Quick Start section.

Provide:

- Prerequisites.
- Backend startup commands.
- Frontend startup commands.
- Application URL.
- Basic health verification.
- First demonstration query.
- Links to the complete run-and-test guide.

A new GitHub visitor should be able to run the application without reading all eight tutorial chapters first.

## 5. Verify the documentation

Execute every documented command against the actual repository.

Verify:

- First-time index creation.
- Existing index reuse.
- Index rebuilding.
- Normal backend startup.
- Normal frontend startup.
- Manual browser workflow.
- Direct API requests.
- Automated backend tests.
- Automated frontend tests.
- Complete integration testing using the documented ports.
- Production build.
- Offline application operation.

Correct any documentation that does not match actual behavior.

Do not claim verification that was not performed.

Record actual results and remaining limitations.

## Constraints

- Documentation-first remediation.
- Preserve the existing application architecture.
- Preserve existing search algorithms.
- Preserve all previous chapters.
- Preserve the original dataset and relevance labels.
- Do not introduce new application features.
- Make implementation changes only if necessary to correct a verified startup or testing defect.
- Do not begin Chapter 9.

Commit the documentation and any necessary verified corrections.

Report files changed, commands verified, test results and remaining limitations.

Do not push without explicit approval.