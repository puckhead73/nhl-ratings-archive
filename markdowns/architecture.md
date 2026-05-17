
# ARCHITECTURE.md

## Architecture Summary

The application is a Windows-only local desktop app using Tauri, React, and SQLite.

High-level layers:

1. Desktop Shell
2. React UI Layer
3. Tauri Command/API Layer
4. Domain Services
5. Import/Processing Workers
6. Export Adapter Layer
7. SQLite Persistence Layer
8. Cache/Versioning Layer

## Layer Responsibilities

### React UI Layer

Responsible for:

- Navigation
- Data browsing
- Search/filter views
- Drag-and-drop formula builder
- Advanced formula editor
- Roster editor
- Identity resolution screens
- Import wizard
- Export wizard and preview
- Snapshot/version management UI

React must not perform heavy batch calculations.

React may perform lightweight previews only.

### Tauri Backend Layer

Responsible for:

- File system access
- Import orchestration
- Export orchestration
- Database access
- Heavy calculation commands
- Cache invalidation
- Snapshot creation
- Identity merge/split transactions
- Export validation and processing

### Export Adapter Layer

The Export Adapter Layer is a core architectural component responsible for:

- NHLViewNG database format export
- Field mapping between internal EA ratings and target schema
- Player/team/franchise ID resolution and mapping
- Export profile management (NHL 14, NHL 15, NHL Legacy)
- Base .db file patching and validation
- Export preview and verification
- Backup and rollback functionality
- Export audit logging

Export Adapters must:

- Never generate .db files from scratch
- Always patch existing valid base .db files
- Provide comprehensive field mapping
- Include robust validation and error handling
- Support rollback on export failure
- Generate detailed export logs

### Database Layer

SQLite stores:

- Raw imports
- Normalized records
- User configurations
- Cached calculations
- Export configurations
- Export logs
- Version history

All database writes involving identity resolution, imports, formula saves, roster saves, or export operations should be transactional.

## Design Requirements

- Use clear service boundaries.
- Avoid business logic inside UI components.
- Avoid duplicated calculation logic across frontend and backend.
- Use shared schemas/types where possible.
- Frontend code must use TypeScript.
- Avoid `any` unless explicitly justified with a comment.
- Use deterministic formula output.
- Preserve raw imported data permanently unless user explicitly deletes an import batch.
