# NHL Ratings Database Archive — Developer Build Docs

## File Suite Overview

This project should be documented as a multi-file markdown handoff package for Claude or any AI-assisted developer.

Recommended files:

1. `CLAUDE.md`
2. `ARCHITECTURE.md`
3. `DATABASE_SCHEMA.md`
4. `IMPORT_PIPELINE.md`
5. `RATINGS_ENGINE.md`
6. `ROSTER_CONFIGURATIONS.md`
7. `IDENTITY_RESOLUTION.md`
8. `UI_UX_REQUIREMENTS.md`
9. `PERFORMANCE_REQUIREMENTS.md`
10. `VERSIONING_AND_SNAPSHOTS.md`
11. `CUSTOMIZATION_SYSTEM.md`
12. `ROADMAP.md`

---

# CLAUDE.md

## Project Name

NHL Ratings Database Archive

## Project Purpose

Build a Windows-only local desktop application for importing, managing, converting, customizing, and browsing historical hockey ratings data exported from Franchise Hockey Manager games.

The application foundation is a large local database containing league, team, franchise, player, season, roster, and ratings data from over 100 leagues. The system converts FHM ratings into EA NHL-style ratings using configurable conversion models.

The application must be cleanly built, optimized for performance, fully customizable, and designed for long-term expansion.

## Target Platform

- Windows only
- Local desktop application
- Not browser-based from the user perspective
- No hosted service required
- Designed local-first, but architecture should avoid blocking future hosted/exportable versions

## Preferred Technical Stack

- Desktop shell: Tauri
- UI: React + TypeScript
- Database: SQLite
- Backend: Tauri/Rust backend for heavy app operations
- Optional processing layer: backend calculation workers or sidecar utilities if needed
- Data format: imported FHM CSV exports, normalized into SQLite

## Core Principles

1. Preserve raw imported data exactly as imported.
2. Normalize data into clean relational tables for performance and querying.
3. Never overwrite source import history.
4. Support both single-season imports and bulk historical imports.
5. Support multiple saved rating models.
6. Support multiple saved roster configurations.
7. Allow full customization of rating conversion logic.
8. Cache expensive calculations while keeping formulas editable.
9. Provide identity resolution tools for players, teams, franchises, and leagues.
10. Keep UI modular, clean, and scalable.
11. Prioritize performance for large data sets.
12. Use versioning/snapshots for critical user-created data.

## Major Functional Areas

### 0. Player View, Editing, and Defaults

The Player View is a core screen and must support tabbed browsing between major player data groups.

Required Player View tabs:

1. EA Ratings
2. FHM Ratings
3. Career Stats
4. Player History / Jersey Numbers

Career Stats must support both:

- Stats imported from FHM exports
- Manual or alternate stat-source imports added later

The Player View must allow editing of almost all player-level data, including:

- Biographical data
- Display name
- Date of birth
- Birthplace
- Nationality/country fields
- Height/weight
- Handedness
- Positions
- FHM ratings where appropriate
- EA generated ratings through an override layer
- Final OVR
- Player notes/metadata
- Jersey number history

Edits must not destroy imported defaults. The app must separate imported/generated default values from user-edited override values.

Reset behavior required:

- Reset individual field to default
- Reset all edited data for an individual player
- Reset player ratings to generated model output
- Master reset/default option in the program Edit menu
- Confirm destructive reset actions before applying

Player history must include the various jersey numbers a player wore over time.

Jersey number history should support:

- Number
- Team/team season
- League
- Season or date range
- Source/import reference if available
- Manual edits
- Notes

### 1. Import System

The app must import raw FHM exports.

Required import modes:

- Single-season import
- Bulk historical import

Import behavior:

- Auto-detect standard FHM export folder structures
- Allow manual file mapping if auto-detection fails
- Store every raw imported row exactly as imported
- Create import logs
- Support reprocessing from preserved raw import data
- Track import batches and source files

### 2. Database Archive

The database stores:

- Leagues
- League categories
- Teams
- Team seasons
- Franchises
- Franchise lineage
- Players
- Canonical player identities
- Player aliases
- Player seasons
- FHM source ratings
- EA converted ratings
- Rating models
- Roster configurations
- Import batches
- Snapshots/version history

### 3. Player Identity System

The app must use its own canonical player identity system.

Default player identity seed:

`firstname_lastname_dob`

The system must support:

- Canonical player records
- Linked imported FHM player rows
- Alternate names
- Encoding/name corrections
- Duplicate detection
- Manual merge
- Manual split
- Identity resolution UI

### 4. Team and Franchise Identity System

The app must support both:

- Exact historical team/team-season identities
- Full franchise lineage identities

Views must allow toggling between:

- Full franchise history
- Single team era
- Defunct/historical team era

Manual linking tools are required for team and franchise history management.

### 5. League Categorization

Leagues must be grouped into user-editable categories.

Examples:

- NHL
- WHA
- AHL
- Junior
- International
- European pro
- Historical/minor leagues
- Custom leagues

The system should allow user-editable category management.

### 6. Ratings Conversion and OVR System

The app must support multiple rating/formula models at the same time.

Examples:

- Min/max model
- Hybrid model
- Percentile model
- Position-adjusted model
- Custom model
- User-created saved model

The app must support:

- Simple drag-and-drop formula builder
- Advanced expression builder
- Adjustable FHM attribute weights
- EA rating outputs
- Saved models
- Model duplication
- Model versioning
- Cached generated ratings
- Manual player overrides
- Hybrid OVR generation and override behavior

OVR must be handled as a hybrid value:

- Generated OVR is calculated from EA attributes using an OVR formula/model.
- Manual OVR override can be applied without destroying generated OVR.
- UI must clearly show generated OVR vs overridden/final OVR.
- Reset actions must allow reverting OVR to generated/default value.

OVR formulas must support both:

- A default global OVR formula
- Optional model-specific OVR formula overrides

This allows consistent global behavior by default while allowing specific rating models to define different OVR logic.

Built-in OVR formula types required:

1. Weighted average OVR
2. Threshold/contribution OVR
3. Custom expression OVR
4. Manual final OVR override

Rating models must support broad position groups:

1. Forwards
2. Defensemen
3. Goalies

Forward, defense, and goalie conversion models must be independently configurable because each group uses different attribute assumptions and OVR logic.

Skater OVR must support calculation by either:

1. Broad skater position group: Forward / Defense
2. Player archetype

Supported forward archetypes:

- Playmaker
- Sniper
- Power Forward
- Two Way Forward
- Grinder
- Enforcer

Supported defenseman archetypes:

- Offensive Defenseman
- Two Way Defenseman
- Defensive Defenseman

Player archetype must be auto-detected from ratings/profile data but editable by the user.

Archetype behavior:

- Auto-detect default archetype from ratings and position.
- Allow manual archetype override.
- Store generated archetype separately from manual override.
- Allow reset to auto-detected archetype.
- Show whether archetype is generated or manually overridden.

Threshold/contribution OVR must support NHL 26-style behavior where individual attributes contribute OVR increases only after reaching configured rating thresholds.

### 7. Simple Rating Builder

The simple builder should let users:

- Select an EA output rating
- Drag FHM source attributes into that EA rating formula
- Adjust each FHM attribute weight
- Set caps/floors
- Set scale ranges
- Set position modifiers
- Preview output impact

Example:

EA Speed could be built from:

- FHM Speed: 60%
- FHM Acceleration: 25%
- FHM Agility: 15%

### 8. Position Group and Archetype Model Support

The ratings engine must support separate model branches for:

1. Forwards
2. Defensemen
3. Goalies

Each branch can define its own:

- FHM input mappings
- EA output attributes
- Scaling rules
- Weights
- Caps/floors
- OVR formula
- Threshold table
- Position modifiers

Skater OVR must support two calculation modes:

1. Broad position mode: Forward / Defense
2. Archetype mode

Forward archetypes:

- Playmaker
- Sniper
- Power Forward
- Two Way Forward
- Grinder
- Enforcer

Defenseman archetypes:

- Offensive Defenseman
- Two Way Defenseman
- Defensive Defenseman

Archetypes must be auto-detected but editable.

Required archetype features:

- Generate suggested archetype from player ratings/profile.
- Allow manual archetype override.
- Preserve generated archetype after override.
- Reset archetype to generated/default value.
- Display generated vs overridden archetype clearly.

Goalies should have their own separate goalie-specific ratings and OVR logic.

### 9. Advanced Formula Mode

Advanced mode should allow power users to define formulas more directly.

Example expression:

`0.60 * speed + 0.25 * acceleration + 0.15 * agility`

Advanced formulas must be validated before saving.

The system must prevent invalid expressions from breaking rating generation.

### 10. Roster Configuration System

Roster configurations must support both:

- Real historical snapshots
- Fully custom fantasy/archive rosters

Examples:

- 1985-86 Edmonton Oilers
- All-Time Pittsburgh Penguins
- NHL Legends roster
- Custom franchise roster

Roster configurations should store:

- Selected players
- Selected player seasons or peak definitions
- Selected rating model
- Manual overrides
- Eligibility status
- Team/franchise assignment
- Optional future line/depth chart assignments

### 11. Editable Data and Override System

Almost all player data should be editable while preserving original import/generated defaults.

The system must use an override layer instead of directly overwriting imported source data.

Editable data includes:

- Player bio fields
- Player ratings
- Final OVR
- Positions
- Handedness
- Jersey numbers
- Player notes
- Roster eligibility
- Team/franchise assignment in custom roster contexts

Default/reset requirements:

- Every editable field should know its default/source value.
- Users can reset a single field.
- Users can reset all fields for one player.
- Users can reset ratings only.
- Users can reset bio only.
- Program Edit menu should include a master reset/default option.
- Reset actions should be transactional and confirmable.

### 12. Ratings Cache

The app must use a hybrid ratings cache.

Behavior:

- UI can preview lightweight calculations
- Backend handles heavy batch calculations
- Generated ratings are cached in SQLite
- Cache invalidates when source data changes
- Cache invalidates when model definition changes
- Cache invalidates when manual overrides change
- User can trigger selective recalculation
- User can trigger full model recalculation

### 13. Versioning and Snapshots

The app must use hybrid versioning.

Automatic versioning required for critical changes:

- Rating model changes
- Roster configuration changes
- Identity merges/splits
- Import processing changes

Manual named snapshots required for milestones:

- Before major formula rebuilds
- Before large imports
- Before roster release versions
- Before global recalculations

The app should support:

- Duplicate configuration
- Compare versions
- Roll back selected versioned objects
- View change history

---

# ARCHITECTURE.md

## Architecture Summary

The application is a Windows-only local desktop app using Tauri, React, and SQLite.

High-level layers:

1. Desktop Shell
2. React UI Layer
3. Tauri Command/API Layer
4. Domain Services
5. Import/Processing Workers
6. SQLite Persistence Layer
7. Cache/Versioning Layer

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
- Snapshot/version management UI

React must not perform heavy batch calculations.

React may perform lightweight previews only.

### Tauri Backend Layer

Responsible for:

- File system access
- Import orchestration
- Database access
- Heavy calculation commands
- Cache invalidation
- Snapshot creation
- Identity merge/split transactions

### Database Layer

SQLite stores:

- Raw imports
- Normalized records
- User configurations
- Cached calculations
- Version history

All database writes involving identity resolution, imports, formula saves, or roster saves should be transactional.

## Design Requirements

- Use clear service boundaries.
- Avoid business logic inside UI components.
- Avoid duplicated calculation logic across frontend and backend.
- Use shared schemas/types where possible.
- Frontend code must use TypeScript.
- Avoid `any` unless explicitly justified with a comment.
- Use deterministic formula output.
- Preserve raw imported data permanently unless user explicitly deletes an import batch.

---

# DATABASE_SCHEMA.md

## Schema Goals

The database must support:

- Large historical data sets
- Over 100 leagues
- Hundreds of thousands of player-season rows
- Multiple rating models
- Multiple roster configurations
- Manual identity correction
- Fast search/filtering
- Cached generated ratings
- Editable player data through override layers
- Player jersey number history
- Version history

## Core Table Groups

### Import Tables

- `import_batches`
- `import_files`
- `raw_import_rows`
- `import_errors`
- `import_file_mappings`

### League Tables

- `leagues`
- `league_categories`
- `league_category_links`

### Team/Franchise Tables

- `franchises`
- `teams`
- `team_seasons`
- `franchise_team_links`
- `team_aliases`

### Player Identity Tables

- `players`
- `player_aliases`
- `player_import_links`
- `player_identity_events`

### Player Season Tables

- `player_seasons`
- `player_fhm_ratings`
- `player_bio_snapshots`
- `player_career_stats`
- `player_stat_sources`
- `player_stat_import_batches`
- `player_jersey_number_history`

### Rating Model Tables

- `rating_models`
- `rating_model_versions`
- `rating_model_outputs`
- `rating_model_inputs`
- `rating_model_expressions`
- `rating_model_position_modifiers`

### EA Rating Output Tables

- `ea_rating_sets`
- `ea_player_ratings`
- `ea_rating_cache_entries`
- `ea_rating_overrides`

### Editable Override Tables

- `player_bio_overrides`
- `player_rating_overrides`
- `player_ovr_overrides`
- `player_position_overrides`
- `player_jersey_number_overrides`
- `roster_context_overrides`

Overrides must preserve source/default values and allow reset operations.

### Roster Configuration Tables

- `roster_configs`
- `roster_config_versions`
- `roster_players`
- `roster_player_assignments`
- `roster_rating_model_links`

### Versioning Tables

- `snapshots`
- `snapshot_objects`
- `change_events`

## Indexing Requirements

Indexes required for:

- Player canonical key
- Player name search
- Date of birth
- League/team/season combinations
- Team season lookup
- Franchise lineage lookup
- Import batch lookup
- Rating model cache lookup
- Roster configuration lookup
- Player season lookup by player UUID

---

# IMPORT_PIPELINE.md

## Import Modes

The app supports:

1. Single-season import
2. Bulk historical import

## Supported Import Data

The import system must support:

- FHM league/team/player/rating exports
- FHM career/stat exports where available
- Manual or alternate stat-source imports in later phases

Alternate stat-source imports should use configurable field mapping, similar to FHM file mapping.

## Import Conflict Resolution and Data Trust Model

The system must use a hybrid conflict resolution model.

### Conflict Types

- Player identity conflicts (name/DOB mismatches)
- Duplicate player records across imports
- Team/franchise mismatches
- League mismatches
- Stat discrepancies
- Rating discrepancies

### Resolution Strategy

- System generates **suggested matches** using confidence scoring
- Auto-link when confidence exceeds a high threshold
- Queue medium-confidence matches for user review
- Flag low-confidence matches as potential duplicates

### Confidence Scoring

Confidence should consider:

- Name similarity
- Date of birth match
- League/team overlap
- Season overlap
- Statistical similarity (optional advanced)

Example thresholds:

- 95–100%: auto-resolve
- 70–94%: review queue
- <70%: flagged as possible duplicate

### User Tools

- Bulk approve high-confidence matches
- Review queue UI
- Side-by-side comparison for conflicts
- Manual override (merge, split, relink)
- Undo/rollback via snapshot system

### Data Trust Model

- Imported data is preserved as source of truth
- Overrides and corrections are stored separately
- Every resolved conflict is logged as a change event

## Import Flow

1. User selects source folder or file set.
2. App attempts auto-detection.
3. User reviews detected file mappings.
4. User manually corrects mappings if needed.
5. App creates an import batch.
6. App stores raw rows exactly as imported.
7. App validates expected columns.
8. App normalizes league/team/player/ratings data.
9. App attempts identity resolution.
10. App reports warnings and unresolved matches.
11. User may review unresolved identities.
12. App finalizes import batch.

## Raw Preservation

Raw data must be preserved before normalization.

The app should never rely only on normalized output.

## Error Handling

Import should report:

- Missing expected files
- Missing expected columns
- Encoding issues
- Duplicate player identity candidates
- Unmatched teams
- Unmatched leagues
- Bad date values
- Invalid numeric ratings

## Reprocessing

Users should be able to reprocess an import batch using preserved raw rows without selecting the original CSV files again.

---

# RATINGS_ENGINE.md

## Purpose

Convert FHM ratings into EA NHL-style ratings using configurable models.

The ratings engine must also generate OVR values while supporting manual OVR overrides.

## Required Modes

1. Simple visual builder
2. Advanced expression builder
3. Saved model configurations
4. Cached calculation output
5. Manual overrides
6. Hybrid generated/override OVR system
7. Global OVR formula with optional model-specific OVR overrides

## Position Group and Archetype Support

Rating models must support separate configurations for:

- Forwards
- Defensemen
- Goalies

Skater OVR can be calculated by either:

- Broad position group: Forward / Defense
- Archetype

Forward archetypes:

- Playmaker
- Sniper
- Power Forward
- Two Way Forward
- Grinder
- Enforcer

Defenseman archetypes:

- Offensive Defenseman
- Two Way Defenseman
- Defensive Defenseman

Goalie models must be separate from skater models.

Archetype assignment must be auto-detected from ratings/profile data but editable by the user. Generated archetype and manual archetype override must be stored separately.

## Simple Builder Requirements

For each EA output attribute, user can:

- Drag FHM attributes into the formula
- Set weights
- Normalize weights
- Set minimum output
- Set maximum output
- Set rounding behavior
- Set scaling method
- Add position modifiers

## Advanced Formula Requirements

Advanced mode supports formula expressions.

Expressions must be:

- Validated before save
- Safe to evaluate
- Deterministic
- Versioned
- Recalculation-aware

## Cache Requirements

Rating output cache key should include:

- Player season ID
- Rating model version ID
- Source data hash
- Override hash
- Position context if relevant

Cache invalidates when any dependency changes.

## OVR Handling

OVR must be stored and displayed as both a generated value and a final value.

Required OVR fields/concepts:

- Generated OVR
- OVR formula source
- Global OVR formula version
- Model-specific OVR formula version when applicable
- Manual OVR override
- Final displayed OVR

OVR calculation behavior:

- Default behavior uses the global OVR formula.
- Individual rating models may define their own OVR formula.
- Model-specific OVR formula overrides global OVR formula for that model.
- Manual OVR override overrides generated OVR for final display/export.
- Generated OVR must remain recoverable after manual override.

Built-in OVR calculation modes:

1. Weighted average OVR
2. Threshold/contribution OVR
3. Custom expression OVR
4. Manual override final OVR

Threshold/contribution OVR requirements:

- Define a base OVR.
- Define per-attribute threshold breakpoints.
- Define contribution values per threshold.
- Support position-specific threshold sets.
- Support archetype-specific threshold sets for skaters.
- Support model-specific threshold sets.
- Show attribute contribution breakdown in the UI.
- Allow testing a player against the threshold table.

## Manual Overrides

Manual overrides should allow editing:

- Individual EA attributes
- Overall rating
- Position/archetype metadata if needed
- Notes explaining override reason

Overrides should be stored separately from generated ratings.

Generated rating should remain recoverable.

---

# ROSTER_CONFIGURATIONS.md

## Purpose

Allow users to create, save, duplicate, version, and compare roster builds.

## Roster Types

Supported roster types:

1. Historical team/season snapshot
2. Full franchise history roster
3. Single team era roster
4. Defunct/historical team roster
5. Custom fantasy roster
6. All-time team roster
7. NHL Legends-style roster

## Stored Data

Roster configurations store:

- Name
- Description
- Roster type
- Linked league/team/franchise if applicable
- Selected players
- Selected player seasons
- Selected rating model
- Rating model version
- Manual overrides
- Eligibility status
- Notes
- Snapshot/version history

## Future Expansion

Optional future fields:

- Lines
- Depth charts
- Special teams
- Captains/alternates
- Strategy presets
- Export format mappings

---

# IDENTITY_RESOLUTION.md

## Player Identity

The app uses canonical player identities independent of FHM row IDs.

Default key seed:

`firstname_lastname_dob`

## Player Identity Tools

Required UI actions:

- View possible duplicates
- Merge players
- Split players
- Assign imported row to canonical player
- Add alias
- Mark alias as preferred display name
- Correct encoding/name issues
- Review identity history

## Team/Franchise Identity

The app must distinguish between:

- Team season
- Team era
- Franchise lineage

Required UI actions:

- Link team eras to franchise
- Split incorrect lineage
- Add team aliases
- Mark team as defunct/historical
- Toggle views between team era and franchise history

---

# UI_UX_REQUIREMENTS.md

## Design Goals

The UI should be:

- Clean
- Fast
- Desktop-friendly
- Highly filterable
- Designed for large data sets
- Friendly for editing formulas and rosters
- Capable of advanced power-user workflows

## Core Screens

Required screens:

1. Dashboard
2. Import Wizard
3. League Browser
4. Team/Franchise Browser
5. Player Search
6. Player Profile
7. Ratings Model Builder
8. Advanced Formula Editor
9. Roster Configuration Builder
10. Identity Resolution Center
11. Snapshot/Version Manager
12. Settings

## Player Profile UX

Player Profile must use tabs:

1. EA Ratings
2. FHM Ratings
3. Career Stats
4. Player History / Jersey Numbers

Career Stats tab must be designed to support both FHM-imported stats and manual/alternate stat-source imports.

Player Profile must support editing most player fields through an override layer.

Required edit/reset actions:

- Edit individual bio fields
- Edit EA rating overrides
- Edit final OVR override
- Edit jersey number history
- Reset field to default
- Reset player to default
- Reset player ratings to generated values
- Reset OVR override to generated OVR
- Show whether a value is default, generated, imported, or manually overridden

The UI should make overridden values visually identifiable.

## Formula Builder UX

The formula builder should support:

- Drag FHM attributes into EA outputs
- Weight sliders/number inputs
- Auto-normalize weights option
- Live preview against sample players
- Warnings for missing inputs
- Duplicate model button
- Save as new version button

---

# PERFORMANCE_REQUIREMENTS.md

## Performance Goals

The app must remain responsive with:

- 100+ leagues
- Hundreds of thousands of player-season rows
- Multiple rating models
- Multiple roster configurations
- Large bulk imports

## Required Strategies

- SQLite indexing
- Pagination for large tables
- Virtualized lists/grids in UI
- Background import processing
- Background batch recalculation
- Cached rating outputs
- Selective cache invalidation
- Debounced search/filter input
- Avoid loading full data sets into React state

## Heavy Operations

Heavy operations should run outside the main UI thread:

- Bulk imports
- Full rating model recalculations
- Duplicate detection
- Large roster generation
- Snapshot comparison

---

# VERSIONING_AND_SNAPSHOTS.md

## Versioning Strategy

Use hybrid versioning.

Automatic history is required for critical changes.

Manual named snapshots are required for major milestones.

## Automatically Versioned Objects

- Rating models
- Roster configurations
- Player identity merges/splits
- Team/franchise linkage changes
- Import processing changes

## Manual Snapshots

User can create named snapshots such as:

- Before formula rebuild
- Before bulk import
- Before roster release
- Before global recalculation

## Required Features

- Duplicate config
- Compare versions
- Roll back selected object
- View change history
- Restore from snapshot

---

# CUSTOMIZATION_SYSTEM.md

## Customizable Areas

Users must be able to customize:

- Rating conversion models
- EA output attribute formulas
- FHM input mappings
- Weighting
- Scaling methods
- Position modifiers
- League categories
- Team/franchise links
- Roster configurations
- Manual rating overrides

## Tagging and Metadata System

The app must support a fully customizable, structured tagging system.

Requirements:

- User-defined tags
- Multi-tag assignment to players, teams, franchises, leagues, and test groups
- Tags grouped by **type/category** (e.g., Era, Skill Tier, Role)
- Ability to create, rename, merge, and delete tags and tag types
- Tags usable in:
  - search filters
  - analysis tools
  - saved test groups
  - roster configurations

Example tag types and values:

- Era: 1920s, 1990s, Modern
- Skill Tier: Generational, Elite, Top 6, Depth
- Role: Playmaker, Enforcer, Shutdown D
- Context: Expansion Era, Original Six, International

Storage requirements:

- `tag_types`
- `tags`
- `tag_assignments` (polymorphic: player/team/franchise/league/test_group)

Behavior:

- Tags are non-destructive metadata (do not alter source data)
- Tags support bulk assignment/removal
- Tags are version-aware for snapshots

## Saved Configurations

All major configurations should be saved, duplicated, renamed, and versioned.

---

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

---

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

## Phase 7 — Export and Advanced Features

- Advanced expression builder
- Snapshot compare/rollback
- Bulk recalculation tools
- CSV export tools
- Roster configuration export tools
- Optional line/depth chart builder

## Stretch Goal — NHLViewNG / NHL 14-15-Legacy Export

Long-term stretch goal: export a usable output for NHLViewNG to help create roster saves for NHL 14, NHL 15, and NHL Legacy.

This should be treated as a later export adapter, not part of the core database foundation.

Potential requirements:

- Map internal EA-style ratings to NHLViewNG-compatible fields
- Export player bio data
- Export player ratings
- Export final OVR where supported
- Export team assignments
- Export jersey numbers
- Export roster configurations
- Validate required fields before export
- Provide warnings for fields that cannot be represented in NHLViewNG
- Keep exporter modular so additional game/export formats can be added later

