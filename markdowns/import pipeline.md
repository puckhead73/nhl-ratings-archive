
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
