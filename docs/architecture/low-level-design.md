# Low-level architecture v0.1

Decision: contracts before scaffolding; validate with a Python vertical slice rather than create empty crates prematurely.

## Workspace layout
apps/desktop (Tauri + React); apps/server (Axum); crates/{contracts,ide,education,knowledge,mastery,ai-gateway,agent,execution,debugger,language,storage,sync,security}; tests/integration; docs/adr.
Domain crates depend on contracts, not on UI or concrete adapters. Composition roots inject adapters. Server never executes student code.

## Core contracts
All names below are proposed Rust interfaces, not implemented APIs.
- IDE: WorkspaceService, FileRepository, PatchService; WorkspaceId, DocumentRevision, ProposedPatch. Canonical paths, revision-checked atomic writes.
- Education: CurriculumPlanner, LessonEngine, TaskEvaluator; CurriculumVersion, Lesson, Task, Rubric. Validate prerequisites before activation.
- Knowledge: ConceptRepository, PrerequisiteValidator; ConceptId, ConceptEdge, GraphVersion. Reject cycles.
- Mastery: EvidenceRepository, MasteryEvaluator; Attempt, Evidence, AssistanceLevel. Independent assessments distinguished from assisted work.
- AI Gateway: ModelProvider, ModelStream; ModelRequest, ModelEvent, Usage. Cancellation, bounded context, user budget, schema validation.
- Agent: AgentAdapter, CapabilityManifest; AgentSession, ToolRequest, ToolResult. Negotiate supported capabilities; reject unmediated writes.
- Execution: RuntimeAdapter, SandboxBackend; RunSpec, RunId, RunEvent, ResourceLimits. Fail closed when isolation unavailable; timeout and process-tree cleanup.
- Debugger: DebugAdapter; DebugSession, Breakpoint, StackFrame, Variable. DAP lifecycle and cancellation; redact secrets.
- Language: LanguageRegistry, LanguageExtension; manifest with runtime/LSP/DAP capabilities, platform support and curriculum mapping. No arbitrary native plugins in MVP.
- Storage: UnitOfWork, MigrationRunner, repositories; transactional local writes and outbox.
- Sync: SyncTransport, ConflictResolver; ChangeEnvelope, Cursor, Revision. Idempotent push/pull, retries and explicit conflict copies.
- Security: PolicyEngine, CredentialStore, ConsentService, AuditSink; Principal, Capability, Decision. Default deny privileged operations.

## Communication
Typed application commands return Result<T, AppError>; long tasks return operation IDs and stream typed events via bounded channels. Use cancellation tokens and correlation IDs. Persist only domain events needed for recovery/sync, not every editor keystroke. UI never calls raw shell or arbitrary filesystem commands.

## Persistence
SQLite tables: workspaces, documents_metadata, curriculum_versions, concepts, prerequisite_edges, lessons, attempts, mastery_evidence, mentor_sessions, outbox, sync_state. Source files remain on disk. PostgreSQL: accounts, devices, synchronized_records, change_log, optional backup metadata. Account-scoped authorization on every query. UUID identifiers, versioned schemas, foreign keys, transactional outbox, idempotency keys and tombstones. Do not sync credentials. Conflict policy: preserve both versions of conflicting source edits; merge evidence by immutable IDs.

## Proposed cloud API
POST /v1/auth/session (auth mechanism TBD); POST /v1/sync/push; GET /v1/sync/pull?cursor=...; GET /v1/profile; DELETE /v1/account. TLS, rate limits, request size limits, session revocation, backup/restore testing. Authentication implementation requires separate ADR.

## Threat model and release gates
Untrusted code, AI output, external agents and extension manifests. Separate student/AI writable roots; protect against symlink traversal and TOCTOU; mediate approved diffs. Sandbox must enforce filesystem/network/process/resource policy at OS level; Windows and macOS mechanisms require prototypes. Never equate a child process with isolation. Do not pass credentials to student processes. Public repo contains no secrets. Cloud sync is opt-in for source backups; minimize mentor context sent to providers.

## Implementation sequence
1. Contracts and security ADR; CI Windows/macOS.
2. Python vertical slice: editor -> policy -> sandbox -> output -> assessment; tests for denied writes and timeout.
3. Dual workspace and revision-checked patches.
4. Curriculum DAG and mastery evidence.
5. AI gateway and agent capability adapters.
6. DAP and remaining MVP languages.
7. Local persistence and cloud sync (persistence introduced earlier as needed).
8. Integration, accessibility, recovery and release tests.

Open decisions: exact sandbox backend, authentication mechanism, provider terms, VPS capacity, license. No code or compatibility tests completed by this document.
