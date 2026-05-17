
# DEVELOPMENT_WORKFLOW.md

## Development Style

Use a hybrid development workflow.

Claude should not generate the entire application in one massive pass.

Preferred workflow:

1. Define milestone clearly.
2. Generate only the files needed for that milestone.
3. Keep modules small and testable.
4. Review/debug before moving to the next milestone.
5. Preserve clean architecture boundaries.
6. Avoid shortcuts that make later systems harder to build.

## Claude Build Behavior

Claude should:

- Ask before making major architectural changes.
- Prefer incremental scaffolding over monolithic code dumps.
- Keep database migrations explicit.
- Keep UI components modular.
- Separate UI, domain logic, database access, and calculation logic.
- Provide clear file paths for generated code.
- Explain how each generated file fits into the architecture.
- Avoid fake placeholder logic when real structure can be defined.
- Mark incomplete/stubbed behavior clearly.

## Implementation Milestone Order

1. App shell and project setup with Tauri, React, and TypeScript
2. SQLite database foundation
3. Import batch framework
4. Raw data preservation
5. Normalization layer
6. Player/team/league identity systems
7. Ratings model schema
8. Basic ratings calculation engine
9. Player browser/profile UI
10. Formula builder UI
11. Cache and recalculation system
12. Versioning/snapshots
13. Analysis and sandbox tools
14. Export adapters