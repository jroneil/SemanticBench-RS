# SemanticBench-RS — Chapter 8: Next.js Search Interface

## Objective

Build a clean, lightweight Next.js frontend for the existing Rust Axum REST API.

Provide an interactive document search application that allows users to execute semantic searches, BM25 keyword searches and side-by-side comparisons.

The application should demonstrate the strengths and weaknesses of both retrieval methods without requiring a generative LLM or external AI service.

Maintain the tutorial-first approach:

Simple Next.js example → API integration → Reusable components → Search interface → Comparative visualization → Automated verification.

## 1. Review the existing project

Read:

- `AGENTS.md`
- Project architecture and implementation documents.
- Chapters 1–7.
- Existing Axum API implementation.
- API request and response contracts.
- HTTP integration tests.
- Manufacturing document corpus.
- Existing experimental observations.
- `docs/semantic-search-paraphrase-sensitivity.md`

Confirm Chapter 7 acceptance before proceeding.

Use the actual implemented API contracts rather than assuming endpoint names or response structures.

Preserve all existing backend behavior.

## 2. Initialize the Next.js application

Use the existing designated frontend directory:

`frontend/semanticbench-ui/`

Use:

- Next.js App Router.
- TypeScript.
- React.
- Tailwind CSS.
- ESLint.
- npm with a committed lockfile.

Select compatible dependency versions and document them.

Keep the frontend lightweight.

Do not introduce a large UI component framework or unnecessary state management libraries.

Use port 3000 by default.

The existing Rust Axum backend remains the authoritative search engine.

## 3. Create a simple API integration example

Create a small educational page demonstrating:

- Calling the Axum health endpoint.
- Retrieving application information.
- Submitting a semantic search request.
- Displaying returned JSON results.
- Handling loading and error states.

Provide the complete example source code in the tutorial.

Keep this example separate from the complete application.

Explain:

- Server and client components.
- TypeScript request and response interfaces.
- Asynchronous API requests.
- JSON serialization.
- Frontend environment configuration.

## 4. Define the frontend API client

Create a reusable, typed API client.

Support the existing endpoints for:

- Health and readiness.
- Application information.
- Semantic search.
- BM25 search.
- Comparative search.
- Document listing.
- Individual document retrieval.

Define TypeScript interfaces matching the actual Rust API responses.

Use a configurable backend URL.

Prefer a same-origin Next.js proxy or server-side forwarding approach to avoid unnecessary CORS configuration.

Do not expose internal backend configuration unnecessarily to the browser.

Handle:

- Connection failures.
- Invalid requests.
- Backend error responses.
- Request timeouts.
- Unexpected response structures.
- Stale or superseded search requests.

Do not implement search algorithms in JavaScript.

## 5. Build the main search interface

Create a professional, compact desktop-oriented interface that also works on smaller screens.

Include:

- SemanticBench-RS application title.
- Search query input.
- Search method selector.
- Top-K result selector.
- Search button.
- Backend readiness indicator.
- Model and dataset information.
- Search execution timings.

Support three search modes:

- Semantic.
- BM25.
- Compare.

Default to comparison mode.

Allow users to submit searches using Enter.

Provide clear loading, empty-result and error states.

Do not clear useful existing results unnecessarily while a new search is running.

## 6. Implement side-by-side search comparison

In comparison mode, display:

- Semantic search results in the left column.
- BM25 search results in the right column.

Each result should show:

- Rank.
- Document identifier.
- Document title.
- Passage identifier.
- Passage text.
- Search score.
- Link or action to view the complete document.

Display execution timings independently for each search engine.

Clearly identify:

- Documents returned by both methods.
- Documents unique to semantic search.
- Documents unique to BM25.
- Differences in ranking.
- Cases where one method returns no results.

Calculate and display descriptive result overlap using document identifiers.

Define the overlap calculation explicitly and handle empty result sets.

Do not interpret overlap as retrieval accuracy.

Do not compare raw cosine similarity and BM25 scores as if they use the same numerical scale.

Do not display scores as confidence percentages.

## 7. Add reproducible demonstration queries

Provide selectable example queries, including:

- `equipment giving incorrect readings`
- `how to handle defective incoming material`
- `vendor sent us bad parts`
- `calibration failure`
- `SPEC-482`
- `PX-482`
- `T-118`
- `CAL-002`
- `how to cook pasta`

Organize examples by purpose:

- Semantic paraphrases.
- Informal language.
- Exact identifiers.
- Traditional keyword matching.
- Unrelated queries.

Selecting an example should populate the search input and allow the user to execute it.

Include a brief explanation of what each category investigates.

Do not hardcode expected rankings or fabricate search results.

## 8. Create a document browser

Create a document browsing page or panel.

Support:

- Listing available documents.
- Filtering by document identifier or title.
- Opening a complete document.
- Displaying document metadata.
- Returning to search results.

Clearly distinguish complete source documents from individual indexed passages.

Display the synthetic educational dataset disclaimer.

Do not add document editing, uploading or deletion.

## 9. Add application information

Provide a compact information page or expandable panel showing:

- Model identifier.
- Model revision.
- Embedding dimensions.
- Dataset identity.
- Document and passage counts.
- Available search engines.
- BM25 parameters.
- Index format versions.
- Backend application version.
- Backend readiness.

Explain that semantic search uses local neural inference while BM25 uses traditional mathematical information retrieval.

Explain that neither search method generates answers.

## 10. Design and usability

Use a clean technical research-tool appearance.

Prioritize:

- Readable typography.
- Clear information hierarchy.
- Consistent spacing.
- Accessible color contrast.
- Keyboard navigation.
- Responsive layouts.
- Compact result cards.
- Clearly labeled search scores.
- Minimal visual distractions.

On narrow screens, stack the two comparison columns vertically.

Avoid decorative animations, unnecessary dashboards and excessive styling.

The primary purpose is to investigate retrieval behavior.

## 11. Automated frontend verification

Add focused tests for:

- API response handling.
- Search request construction.
- Search method selection.
- Top-K selection.
- Semantic result rendering.
- BM25 result rendering.
- Comparison result rendering.
- Result overlap calculations.
- Loading states.
- Empty results.
- Backend connection errors.
- Invalid query handling.
- Stale response handling.
- Document browsing.
- Application information.

Use an appropriate lightweight frontend testing framework.

Add Playwright browser tests covering the primary search workflow.

Include tests using controlled API fixtures and at least one integrated workflow against the actual Rust backend.

Verify:

- Both search engines return visible results.
- Displayed results match the actual backend response.
- Example queries execute correctly.
- Complete documents can be opened.
- The interface remains usable on smaller screens.

Do not silently skip required integration verification.

## 12. Execute representative experiments

Start the actual Rust backend and Next.js frontend.

Execute the existing Chapter 5 and Chapter 6 comparison queries through the browser.

Record actual observations for:

- Semantic paraphrase retrieval.
- Informal query sensitivity.
- Exact identifier retrieval.
- Unrelated query behavior.
- Differences between search rankings.
- Result overlap.
- Backend-reported execution timings.

Capture representative application screenshots.

Store screenshots under an appropriate documentation directory.

Do not modify the existing relevance labels or search algorithms to improve the appearance of results.

Do not present these observations as formal benchmarks.

## 13. Write Chapter 8

Create:

`tutorial/08-nextjs-search-interface.md`

Include:

- Learning objectives.
- Next.js project initialization.
- Frontend directory structure.
- Complete simple API integration example.
- Actual example output.
- Server and client component explanation.
- TypeScript API contracts.
- API client implementation walkthrough.
- Search form implementation.
- Search result component implementation.
- Side-by-side comparison implementation.
- Result overlap calculation.
- Document browser implementation.
- Error and loading state handling.
- Frontend configuration.
- Complete application startup instructions.
- Automated frontend testing.
- Browser integration testing.
- Actual application screenshots.
- Observed search comparisons.
- Limitations.
- Preview of Chapter 9.

Include relevant implementation source code throughout the tutorial.

Do not merely link to implementation files.

The reader must be able to understand and reproduce the frontend without AI coding assistance.

## 14. Update project startup instructions

Provide clear instructions for running the complete application:

1. Prepare the pinned Hugging Face model cache.
2. Build the semantic index.
3. Build the BM25 index.
4. Start the Rust Axum backend.
5. Install frontend dependencies.
6. Start the Next.js application.
7. Open the application in a browser.

Document actual commands from the repository root.

Provide separate development and production build instructions.

Verify that the complete application runs locally without external inference services.

Do not require Internet access during normal operation once dependencies and model files have been cached.

## 15. Verification and completion

Execute:

- Existing Rust embedding tests.
- Existing numerical parity tests.
- Existing semantic search tests.
- Existing BM25 tests.
- Existing HTTP integration tests.
- Frontend unit and component tests.
- Playwright browser tests.
- Actual backend/frontend integration tests.
- TypeScript type checking.
- ESLint.
- Next.js production build.

Update:

- README.
- Tutorial index.
- Architecture documentation.
- Implementation status documents.
- Application startup instructions.

Commit the implementation, tutorial, screenshots and verified evidence.

Create the Chapter 8 milestone tag following the existing convention.

Report:

- Files created and modified.
- Dependencies introduced.
- Frontend pages and components.
- API integration approach.
- Representative screenshots.
- Actual search comparisons.
- Test results.
- Production build results.
- Known limitations.
- Git revision.

## Constraints

- Preserve Chapters 1–7.
- Preserve all existing examples.
- Preserve the existing search algorithms.
- Preserve numerical parity behavior.
- Preserve the original dataset and relevance labels.
- Preserve the existing research white paper.
- Use `frontend/semanticbench-ui/`.
- No generative LLM.
- No chatbot.
- No external inference APIs.
- No database.
- No authentication.
- No document uploads.
- No hybrid search algorithm yet.
- No backend redesign.
- No unnecessary frontend dependencies.
- No public deployment.
- No fabricated screenshots or experimental results.
- Do not begin Chapter 9.

This is a local educational research application, not a production-ready public service.

Stop after completing Chapter 8.

Do not push without explicit approval.