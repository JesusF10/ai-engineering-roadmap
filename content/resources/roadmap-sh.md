+++
title = "Roadmap.sh companion"
description = "How the external AI Engineer roadmap fits the local milestones and project specifications."
+++

Use [Roadmap.sh’s AI Engineer roadmap](https://roadmap.sh/ai-engineer) as a reference for applied AI systems, especially when comparing implementation options. Use the competency evidence and acceptance criteria here to decide what to practice next.

## API integration and context · M5–M6

- Practice one model SDK with schema validation, bounded retries, and predictable errors. Try streaming and disconnect handling when a client needs incremental output.
- Give retrieved passages a token budget and define what must survive truncation or compaction. Compare retrieval and citation results against the keyword baseline in the [P4 specification](@/projects/P4.md).
- Practice session isolation with the [P5 specification](@/projects/P5.md). Verify that history and tool results remain scoped to the right session or user. Add an MCP integration when a tool needs a portable interface.
- Read {{ book(id="R-book-generative-ai-services-fastapi", label="Building Generative AI Services with FastAPI") }} for service design and {{ book(id="R-book-ai-engineering", label="AI Engineering") }} for context and model decisions.

## Evaluation and operation · M6–M7

- Compare automated grades with a small human-reviewed sample. Record disagreements, clarify the rubric, and turn a known failure into a CI regression case.
- Trace a request across retrieval and generation. Track quality, latency, errors, and model costs together when deciding whether to ship a change. Tie the runbook to the [P6 specification](@/projects/P6.md).
- Use {{ book(id="R-book-evals-for-ai-engineers", label="Evals for AI Engineers") }} for rubrics and {{ book(id="R-book-observability-engineering", label="Observability Engineering") }} for tracing.

## Extensions after the first release

Compare a hosted model with a local runtime when privacy, cost, or latency justifies it. Try a multimodal input when a user question actually needs a diagram, image, or audio. Keep vendor SDKs and frameworks interchangeable where the application contract allows it.
