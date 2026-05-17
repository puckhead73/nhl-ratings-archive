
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