# AI Software Education

An AI-assisted educational desktop IDE for learning to code independently. Windows first, macOS next. Free individual learning; revenue is not a launch requirement.

## Learning experience
- Learning Mode: personalized curriculum with system-selected projects.
- Project Mode: user-defined project with an adaptive learning path.
- Shared mastery graph across both modes; prerequisite validation, practice and independent assessment.
- Dual workspace: student editor and isolated AI demonstration editor. Student changes require explicit approval of a reviewed diff.
- Interactive debugger: stepping, variables, call stack and supported runtime visualization.

## Architecture baseline
Tauri 2 and Rust desktop runtime; proposed React/TypeScript, Monaco, xterm.js, Tokio, SQLite. Cloud: proposed Axum/PostgreSQL modular monolith. Local-first with account-based sync. No central inference or remote code execution in MVP.

| Core | Responsibility |
|---|---|
| IDE | Workspace, files, editor and project lifecycle |
| Education | Curriculum generation, lessons and task orchestration |
| Knowledge Graph | Versioned concepts and prerequisite DAG |
| Mastery | Evidence-based skill tracking and independent assessment |
| AI Gateway | Provider adapters, streaming, cancellation and budgets |
| Agent | External agent adapters and capability negotiation |
| Execution | Restricted runtime, resource limits and test execution |
| Debugger | Debug Adapter Protocol and runtime state |
| Language | Runtime, LSP, DAP and curriculum extension manifests |
| Storage | SQLite repositories, migrations and durable outbox |
| Cloud Sync | Authentication, synchronization and optional backups |
| Security | Capability checks, credential storage, consent and audit |

## Boundaries
Rust workspace with independent crates and a shared contracts crate. Tauri commands expose typed application use cases, not arbitrary shell or filesystem access. Use async traits for external adapters, bounded Tokio channels for transient events, durable transactional outbox for sync. Domain logic must not depend on UI or provider SDKs. Security checks apply at every privileged operation. AI output is untrusted.

Student and AI workspaces use separate writable roots; student edits are proposed as diffs with revision checks and explicit approval. External agents must not receive unrestricted access to the student workspace. Execution isolation is a release gate; ordinary process spawning is not a sandbox.

## Data and sync
Local SQLite stores projects, curriculum versions, lesson attempts, mastery evidence, mentor sessions and outbox. PostgreSQL stores account-scoped synchronized records. Use UUIDs, schema versions, idempotency keys, revision checks and tombstones. Preserve conflicting project edits rather than silently overwrite. Credentials remain in OS credential storage. Source backups are opt-in; minimize transmitted data and support export/deletion.

## AI
MVP: BYOK and supported external agents (Codex/OpenCode prioritized, subject to official integration and account terms). Local models later; managed inference optional only if sustainable. Validate structured curriculum output against prerequisite graph. No assumption that a subscription grants third-party access.

## Language roadmap
MVP: Python, JavaScript, TypeScript, HTML, CSS, SQL/SQLite. Next: Rust, C, C++, C#, Java, Go. Later: Swift, Kotlin, Dart, PHP. Support varies by runtime; HTML/CSS use browser inspection rather than native stepping.

## Delivery gates
1. Workspace scaffold, CI, typed contracts and threat model.
2. Dual editor and isolated execution vertical slice (Python).
3. Adaptive curriculum, assessment and AI gateway.
4. Debugger and additional MVP languages.
5. Account service and offline sync; deploy to existing VPS only after capacity checks.
6. Agent adapters, integration policy review and release hardening.

## Status
Architecture baseline only; implementation has not started. Apache-2.0 is proposed, not yet adopted. Provider compatibility, Windows/macOS sandbox strategy and server capacity require validation. No secrets or private infrastructure details belong in this public repository.
