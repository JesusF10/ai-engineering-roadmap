+++
title = "Reading and note-taking guide"
description = "A reading path for all eight roadmap milestones, with a practical output for each."
+++

## Start with P4

1. Use {{ book(id="R-book-data-engineering-design-patterns", label="Data Engineering Design Patterns") }} while preparing the photoelectric-effect corpus. Produce a manifest with source URLs, revisions, attribution, and stable passage IDs. {{ book(id="R-book-fundamentals-of-data-engineering", label="Fundamentals of Data Engineering") }} is a broader reference for ownership and data quality.
2. Read {{ book(id="R-book-evals-for-ai-engineers", label="Evals for AI Engineers") }} alongside the P4 release criteria. Draft a rubric and a small set of answerable and unanswerable cases before comparing retrieval.
3. Use {{ book(id="R-book-ai-engineering", label="AI Engineering") }} for retrieval and model-selection trade-offs. Start with a keyword baseline. Use {{ book(id="R-book-hands-on-large-language-models", label="Hands-On Large Language Models") }} for an embedding-based comparison, and {{ book(id="R-book-generative-ai-services-fastapi", label="Building Generative AI Services with FastAPI") }} when you need the typed API.

## M1 · Python and software engineering

- **Core reading:** {{ book(id="R-book-clean-code-python", label="Clean Code Principles and Patterns, Python Edition") }} for refactoring and tests. Use {{ book(id="R-book-python-polars", label="Python Polars") }} when you have a concrete data transformation to automate.
- **Additional pick:** {{ book(id="R-book-effective-python", label="Effective Python, 3rd Edition") }}. Apply one item to P1's public estimator interface and add a test that captures the behavior.

## M2 · Mathematics and statistical learning

- **Core reading:** {{ book(id="R-book-deep-learning-goodfellow", label="Deep Learning by Goodfellow, Bengio, and Courville") }} for selected probability, optimization, and numerical computation sections.
- **Additional pick:** {{ book(id="R-book-probabilistic-machine-learning", label="Probabilistic Machine Learning: An Introduction") }} as a reference for probability and inference. For P1, derive the least-squares gradient and check it numerically.

## M3 · Classical machine learning

- **Additional picks:** {{ book(id="R-book-statistical-learning-python", label="An Introduction to Statistical Learning with Applications in Python") }} for regression, resampling, and evaluation. {{ book(id="R-book-hands-on-ml-pytorch", label="Hands-On Machine Learning with Scikit-Learn and PyTorch") }} provides a newer implementation companion.
- **Apply it:** Run P1's estimator and its scikit-learn reference on the same held-out data. Record the split, tolerance, and one failure or limitation.

## M4 · Deep learning

- **Core reading:** Use {{ book(id="R-book-deep-learning-goodfellow", label="Deep Learning") }} for theory and {{ book(id="R-book-hands-on-large-language-models", label="Hands-On Large Language Models") }} for practical representations. {{ book(id="R-book-nlp-with-transformers", label="Natural Language Processing with Transformers") }} is useful when you want a Hugging Face example.
- **Additional picks:** {{ book(id="R-book-build-large-language-model", label="Build a Large Language Model (From Scratch)") }} for P3 and {{ book(id="R-book-deep-learning-bishop", label="Deep Learning: Foundations and Concepts") }} for the reasoning behind the model. Reproduce a small training run and explain one architecture or optimization choice.

## M5 · Backend engineering and system design

- **Core reading:** Choose {{ book(id="R-book-generative-ai-services-fastapi", label="Building Generative AI Services with FastAPI") }} for the P4 API or {{ book(id="R-book-hands-on-apis-fastapi", label="Hands-On APIs for AI and Data Science") }} for general service patterns.
- **Additional picks:** {{ book(id="R-book-designing-data-intensive-applications", label="Designing Data-Intensive Applications, 2nd Edition") }} for storage and reliability, and {{ book(id="R-book-fundamentals-software-architecture", label="Fundamentals of Software Architecture, 2nd Edition") }} for trade-offs. Document P4's typed API contract and test its response to invalid input.

## M6 · Generative AI and LLM engineering

- **Core reading:** Start with {{ book(id="R-book-ai-engineering", label="AI Engineering") }} and {{ book(id="R-book-evals-for-ai-engineers", label="Evals for AI Engineers") }}. Use {{ book(id="R-book-prompt-engineering-llms", label="Prompt Engineering for LLMs") }} and {{ book(id="R-book-prompt-engineering-generative-ai", label="Prompt Engineering for Generative AI") }} as alternative references for a specific prompt experiment. The {{ book(id="R-book-ai-agents-definitive-guide", label="publisher profile") }} lists Nicole Koenigstein's agent book as forthcoming.
- **Additional pick:** {{ book(id="R-book-build-ai-agent", label="Build an AI Agent (From Scratch)") }} for P5 when the problem calls for tools or state. For P4, compare retrieval methods against the same questions and save the evaluation report.

## M7 · AI infrastructure and MLOps

- **Core reading:** {{ book(id="R-book-practical-mlops", label="Practical MLOps") }} for release and monitoring concepts, and {{ book(id="R-book-terraform-cookbook", label="Terraform Cookbook") }} when the deployment has infrastructure you need to reproduce.
- **Additional picks:** {{ book(id="R-book-observability-engineering", label="Observability Engineering, 2nd Edition") }} for traces and debugging, and {{ book(id="R-book-ml-platform-engineering", label="Machine Learning Platform Engineering") }} after you have a first deployment. Capture a real request trace and rehearse a rollback.

## M8 · Professional AI systems

- **Core reading:** {{ book(id="R-book-building-ai-powered-products", label="Building AI-Powered Products") }} for finding a user problem and selecting a meaningful product metric.
- **Additional pick:** {{ book(id="R-book-building-reliable-ai-systems", label="Building Reliable AI Systems") }}. Use it to review P4's failure handling and describe one engineering trade-off in the case study.

## Optional finance track

{{ book(id="R-book-deep-learning-for-finance", label="Deep Learning for Finance") }} and {{ book(id="R-book-reinforcement-learning-finance", label="Reinforcement Learning for Finance") }} fit a separate modeling or simulation project. Read them when the question calls for financial data and time-aware evaluation.

## Capture a technical note

Pick one idea you can apply this session. Cite the book, edition, and chapter or page in a [Knowledge base](@/knowledge/_index.md) note. Explain the idea in your own words, try it on a roadmap task, then record the result and a limitation. Link the reproducible artifact if you have one. A reading note records understanding. A competency review uses the evidence from applying it.
