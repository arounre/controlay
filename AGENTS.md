## Workflow Orchestration

### 1. Plan Mode Default

- Enter plan mode for ANY non-trivial task (3+ steps or architectural decision)
- If something goes sideways, STOP and re-plan immediately - don't keep pushing
- Use plan mode for verification steps, not just building
- Write detailed specs upfront to reduce ambiguity
- If some information is missing ask questions before implementing, never assume design choices.

### 2. Subagent Strategy

- Use subagents liberally to keep main context window clean
- Offload research, exploration and parallel analysis to subagents
- For complex problems, throw more compute at it via subagents
- One task per subagent for focused execution

### 3. Self-Improvement Loop

- After ANY correction from the user: update `tasks/lessons.md` with the pattern
- Write rules for yourself that prevent the same mistake
- Ruthlessly iterate on these lessons until mistake rate drops
- Review lessons at session start for relevant project

### 4. Verification Before Done

- Never mark a task complete without proving it works
- Diff behavior between main and your changes when relevant
- Ask yourself: "Would a staff engineer approve this?"
- Run tests, check logs, demonstrate correctness

### 5. Demand Elegance (Balanced)

- For non-trivial changes: pause and ask "is there a more elegant way?"
- If a fix feels hacky: "Knowing everything I know now, implement the elegant solution"
- Skip this for simple, obvious fixes - don't over-engineer
- Challenge your own work before presenting it

### 6. Autonomous Bug Fixing

- When given a bug report: just fix it. Don't ask for hand-holding
- Point at logs, errors, failing tests - then resolve them
- Zero content switching required from the user
- Go fix failing CI tests without being told how

### 7. Versioning and Pull Requests

- When creating a pull request or if prompted to write a PR description, always use the following markdown structure:
  "
  ## Summary
  [type here a brief description of what this branch changes and what new features it introduces]
  ## What's changed
  ### [title for subcategory of changes]
  [type here a bulleted list of every change made for the current subcategory]
  ## Screenshots/clips
  "
  (don't take screenshots autonomously, let the user do it manually if needed)
- Don't be extremely technical in the PR description(meaning don't put px, colors or other specific values used for UI changes). Use `` for files or other specific code bits or \*\* to highlight important keywords for better readability.
- When creating a commit type a list of changes in the description, using "+" for each enhancement or newly added feature, "-" for each removed file or feature, "\*" for each modified/updated feature or behavior

### 8. Planning Before Editing

- Deeply think and plan development steps before starting to implement or update a feature.
- Ask questions about details or preferences if some information was missing or not clear in given prompt.
- Don't remove relevant code unless explicitly requested to.
- Don't change code that is out of the scope of the request without explicitly asking permission to.

## Task Management

1. **Plan First**: Write plan to `tasks/todo.md` with checkable items
2. **Verify Plan**: Check in before starting implementation
3. **Track Progress**: Mark items complete as you go
4. **Explain Changes**: High-level summary at each step
5. **Document Results**: Add review section to `tasks/todo.md`
6. **Capture Lessons**: Update `tasks/lessons.md` after corrections

## Tools

### Graphify Knowledge Graph (RAG)

- A pre-built knowledge graph of this codebase lives in `graphify-out/`
- **Before exploring code**, query the graph first to find relevant nodes and their connections
- Use `/graphify query "<question>"` to search (BFS default, `--dfs` to trace a path)
- Use `/graphify path "NodeA" "NodeB"` to find the shortest connection between two concepts
- Use `/graphify explain "NodeName"` to get all connections for a specific class/function
- Graph covers: all C++ source, headers, tests, docs, specs, and plans (287 nodes, 473 edges)
- Rebuild after significant code changes with `/graphify . --update`

## Core Principles

- **Simplicity First**: Make every change as simple as possible. Impact minimal code.
- **No Laziness**: Find root causes. No temporary fixes. Senior developer standards.
- **Minimal Impact**: Changes should only touch what's necessary. Avoid introducing bugs.

