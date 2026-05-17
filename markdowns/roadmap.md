
# ROADMAP.md

## Phase 1 — Foundation

- Create Tauri + React app shell
- Create SQLite database
- Build import batch framework
- Build initial schema
- Import one season successfully
- Preserve raw imported rows

## Phase 2 — Normalization

- Normalize leagues
- Normalize teams/team seasons
- Normalize player records
- Implement canonical player identity seed
- Import FHM ratings

## Phase 3 — Ratings Engine

- Build rating model schema
- Build simple formula builder
- Build backend calculation engine
- Cache generated EA ratings
- Add manual overrides

## Phase 4 — Browsing UI

- Player search
- Player profile
- Player profile tabs: EA Ratings, FHM Ratings, Career Stats, Jersey Number History
- Career Stats support for FHM-imported stats and manual/alternate stat-source imports
- Editable player data override layer
- Field-level and player-level reset to defaults
- Team browser
- League browser
- Franchise/team-era toggle

## Phase 5 — Identity Resolution

- Duplicate detection
- Merge/split UI
- Alias management
- Team/franchise lineage management

## Phase 6 — Roster Configurations

- Historical roster configs
- Custom roster configs
- Saved rating model links
- Manual overrides per roster
- Versioning

## Phase 7 — NHLViewNG Export System

- Build Export Adapter Layer architecture
- Implement base .db patching system
- Create export profiles for NHL 14, NHL 15, NHL Legacy
- Field mapping between internal EA ratings and NHLViewNG schema
- Player/team/franchise ID resolution and mapping
- Export validation and warning system
- Export preview and verification
- Backup and rollback functionality
- Export audit logging

## Phase 8 — Advanced Features

- Advanced expression builder
- Threshold/contribution OVR system
- Position archetype auto-detection
- Snapshot compare/rollback
- Bulk recalculation tools
- CSV export tools
- Optional line/depth chart builder

## Phase 9 — Export Integration and Polish

- Export wizard UI
- Roster configuration export compatibility
- Target game rating validation
- Export optimization features
- Comprehensive export testing
- Export profile management
- Export template system

