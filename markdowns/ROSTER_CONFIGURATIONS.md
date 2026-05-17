# ROSTER_CONFIGURATIONS.md

## Roster Configuration System

The roster configuration system manages both historical roster snapshots and custom fantasy rosters.

## Core Concepts

### Roster Configuration Types

1. **Historical Rosters**: Real team rosters from specific seasons
   - Example: 1985-86 Edmonton Oilers
   - Based on imported FHM data
   - Preserves historical accuracy

2. **Custom/Fantasy Rosters**: User-created rosters
   - Example: All-Time Pittsburgh Penguins
   - Example: NHL Legends roster
   - User-selected players from any era
   - Custom team assignments

### Roster Configuration Components

Each roster configuration stores:

- **Configuration Metadata**
  - Name and description
  - Creation date and version
  - Selected rating model
  - Export profile compatibility
  - Creator notes

- **Player Selection**
  - Selected players from the database
  - Player season snapshots or "peak" definitions
  - Custom eligibility rules
  - Position assignments
  - Jersey number assignments

- **Team Assignments**
  - Player-to-team mapping
  - Franchise vs specific team assignment
  - Line/depth chart assignments (future)
  - Captain/alternate designations

- **Override Layer**
  - Manual player rating overrides
  - Custom biographical overrides
  - Position adjustments
  - Special status flags

## Export Integration

Roster configurations must be designed for NHLViewNG export:

### Export Compatibility
- Each roster configuration specifies compatible export profiles
- Export validation checks before roster finalization
- Export preview shows how roster will appear in target game
- Export warnings for incompatible players/ratings

### Export Requirements
- Player ID mapping validation
- Jersey number conflict resolution
- Position compatibility checking
- Team assignment verification
- Rating range validation for target game

## Configuration Management

### Versioning
- Roster configurations support versioning
- Save major versions before significant changes
- Compare versions to see differences
- Rollback to previous versions

### Templates and Duplication
- Create roster templates for common scenarios
- Duplicate existing configurations as starting point
- Share configurations via export/import
- Template library for common roster types

### Validation and Warnings
- Real-time validation of roster composition
- Warnings for duplicate jersey numbers
- Position coverage analysis
- Rating distribution analysis
- Export compatibility checking

## User Workflows

### Creating Historical Rosters
1. Select target season and team
2. Auto-populate with imported roster data
3. Apply selected rating model
4. Review and adjust player assignments
5. Validate for export compatibility
6. Save configuration

### Creating Custom Rosters
1. Define roster concept and rules
2. Search and select players
3. Assign teams and positions
4. Apply rating models
5. Resolve conflicts and warnings
6. Export to NHLViewNG format

### Roster Maintenance
- Regular validation against database updates
- Re-apply rating models when formulas change
- Update export compatibility as new profiles are added
- Maintain roster change history