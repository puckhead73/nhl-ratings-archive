

# CLAUDE.md

## Project Name

NHL Ratings Database Archive

## Project Purpose

Build a Windows-only local desktop application for importing, managing, converting, customizing, exporting, and browsing historical hockey ratings data exported from Franchise Hockey Manager games.

The application foundation is a large local database containing league, team, franchise, player, season, roster, and ratings data from over 100 leagues. The system converts FHM ratings into EA NHL-style ratings using configurable conversion models and exports completed rosters to NHLViewNG database format.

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

### 13. NHLViewNG Export System

The app must include a core Export Adapter Layer for generating NHLViewNG-compatible database files.

NHLViewNG export is a fundamental feature, not a stretch goal. The system must support exporting completed roster configurations to .db files compatible with NHL video games.

Export workflow:

- Patch existing valid NHLViewNG base .db files rather than generating from scratch
- Support multiple export profiles for different game targets
- Include comprehensive field mapping and ID resolution
- Provide validation and export warnings
- Allow preview and verification before export

Required export profiles:

1. NHL 14 Legacy
2. NHL 15 Legacy  
3. NHL Legacy (generic/fallback)

Export features:

- Field mapping between internal EA ratings and NHLViewNG schema
- Player ID mapping and resolution
- Team/franchise ID mapping
- Jersey number assignment
- Position mapping
- Export validation with detailed warnings
- Pre-export preview and verification
- Backup/restore of original base .db files
- Export logs and audit trails

Safety features:

- Always backup original .db files before patching
- Validate base .db structure before export
- Comprehensive error handling and rollback
- Export verification against known schema constraints
- User confirmation for destructive operations

### 14. Versioning and Snapshots

The app must use hybrid versioning.

Automatic versioning required for critical changes:

- Rating model changes
- Roster configuration changes
- Identity merges/splits
- Import processing changes
- Export adapter configurations

Manual named snapshots required for milestones:

- Before major formula rebuilds
- Before large imports
- Before roster release versions
- Before global recalculations
- Before export operations

The app should support:

- Duplicate configuration
- Compare versions
- Roll back selected versioned objects
- View change history
