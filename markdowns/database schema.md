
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
- Export configurations and logs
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

### Export Tables

- `export_profiles`
- `export_profile_versions` 
- `export_field_mappings`
- `export_id_mappings`
- `export_operations`
- `export_logs`
- `export_backups`
- `nhlviewng_base_dbs`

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
- Export operation tracking
- Export profile lookup
