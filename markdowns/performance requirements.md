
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