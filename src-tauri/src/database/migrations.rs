use super::{DatabaseConnection, DatabaseError, DatabaseResult};

#[derive(Debug)]
struct Migration {
    version: i32,
    name: String,
    sql_statements: Vec<String>,
    sql: String, // Backwards compatibility for legacy migrations
}

/// Initialize the migration tracking table
fn initialize_migration_table(db: &DatabaseConnection) -> DatabaseResult<()> {
    db.execute(
        r#"
        CREATE TABLE IF NOT EXISTS schema_migrations (
            version INTEGER PRIMARY KEY,
            name TEXT NOT NULL,
            applied_at TEXT NOT NULL
        )
        "#,
        [],
    )?;
    Ok(())
}

/// Get the current schema version
fn get_current_version(db: &DatabaseConnection) -> DatabaseResult<i32> {
    match db.query_row(
        "SELECT MAX(version) FROM schema_migrations",
        [],
        |row| {
            let version: Option<i32> = row.get(0)?;
            Ok(version.unwrap_or(0))
        },
    ) {
        Ok(version) => Ok(version),
        Err(_) => Ok(0),
    }
}

/// Record a migration as applied
fn record_migration(db: &DatabaseConnection, version: i32, name: &str) -> DatabaseResult<()> {
    db.execute(
        "INSERT INTO schema_migrations (version, name, applied_at) VALUES (?, ?, datetime('now'))",
        [&version.to_string(), name],
    )?;
    Ok(())
}

/// Define all migrations
fn get_migrations() -> Vec<Migration> {
    vec![
        Migration {
            version: 1,
            name: "create_foundation_tables".to_string(),
            sql: "".to_string(), // Not used for this migration
            sql_statements: vec![
                // App Metadata table
                "CREATE TABLE IF NOT EXISTS app_meta (
                    key TEXT PRIMARY KEY,
                    value TEXT NOT NULL,
                    created_at TEXT NOT NULL,
                    updated_at TEXT NOT NULL
                )".to_string(),

                // Import Batches
                "CREATE TABLE IF NOT EXISTS import_batches (
                    id TEXT PRIMARY KEY,
                    name TEXT NOT NULL,
                    description TEXT,
                    import_type TEXT NOT NULL,
                    status TEXT NOT NULL DEFAULT 'pending',
                    source_path TEXT NOT NULL,
                    created_at TEXT NOT NULL,
                    updated_at TEXT NOT NULL,
                    file_count INTEGER DEFAULT 0,
                    row_count INTEGER DEFAULT 0,
                    error_count INTEGER DEFAULT 0
                )".to_string(),

                // Import Files
                "CREATE TABLE IF NOT EXISTS import_files (
                    id TEXT PRIMARY KEY,
                    import_batch_id TEXT NOT NULL,
                    file_name TEXT NOT NULL,
                    file_path TEXT NOT NULL,
                    file_type TEXT NOT NULL,
                    file_size INTEGER NOT NULL,
                    row_count INTEGER DEFAULT 0,
                    status TEXT NOT NULL DEFAULT 'pending',
                    created_at TEXT NOT NULL,
                    updated_at TEXT NOT NULL,
                    FOREIGN KEY (import_batch_id) REFERENCES import_batches(id)
                )".to_string(),

                // Import File Mappings (for FHM detection)
                "CREATE TABLE IF NOT EXISTS import_file_mappings (
                    id TEXT PRIMARY KEY,
                    import_batch_id TEXT NOT NULL,
                    file_path TEXT NOT NULL,
                    file_name TEXT NOT NULL,
                    detected_type TEXT NOT NULL,
                    user_confirmed_type TEXT,
                    confidence_score REAL DEFAULT 0.0,
                    created_at TEXT NOT NULL,
                    updated_at TEXT NOT NULL,
                    FOREIGN KEY (import_batch_id) REFERENCES import_batches(id)
                )".to_string(),

                // Raw Import Rows (preserve exact import data)
                "CREATE TABLE IF NOT EXISTS raw_import_rows (
                    id TEXT PRIMARY KEY,
                    import_file_id TEXT NOT NULL,
                    row_number INTEGER NOT NULL,
                    raw_data TEXT NOT NULL,
                    processed BOOLEAN DEFAULT FALSE,
                    created_at TEXT NOT NULL,
                    FOREIGN KEY (import_file_id) REFERENCES import_files(id)
                )".to_string(),

                // Leagues
                "CREATE TABLE IF NOT EXISTS leagues (
                    id TEXT PRIMARY KEY,
                    name TEXT NOT NULL,
                    abbreviation TEXT,
                    country TEXT,
                    level TEXT,
                    is_active BOOLEAN DEFAULT TRUE,
                    created_at TEXT NOT NULL,
                    updated_at TEXT NOT NULL
                )".to_string(),

                // Franchises
                "CREATE TABLE IF NOT EXISTS franchises (
                    id TEXT PRIMARY KEY,
                    name TEXT NOT NULL,
                    city TEXT,
                    founded_year INTEGER,
                    is_active BOOLEAN DEFAULT TRUE,
                    created_at TEXT NOT NULL,
                    updated_at TEXT NOT NULL
                )".to_string(),

                // Teams
                "CREATE TABLE IF NOT EXISTS teams (
                    id TEXT PRIMARY KEY,
                    franchise_id TEXT,
                    league_id TEXT NOT NULL,
                    name TEXT NOT NULL,
                    city TEXT NOT NULL,
                    abbreviation TEXT,
                    is_active BOOLEAN DEFAULT TRUE,
                    created_at TEXT NOT NULL,
                    updated_at TEXT NOT NULL,
                    FOREIGN KEY (franchise_id) REFERENCES franchises(id),
                    FOREIGN KEY (league_id) REFERENCES leagues(id)
                )".to_string(),

                // Players (canonical identities)
                "CREATE TABLE IF NOT EXISTS players (
                    id TEXT PRIMARY KEY,
                    first_name TEXT NOT NULL,
                    last_name TEXT NOT NULL,
                    date_of_birth TEXT,
                    birthplace TEXT,
                    country TEXT,
                    canonical_key TEXT NOT NULL UNIQUE,
                    created_at TEXT NOT NULL,
                    updated_at TEXT NOT NULL
                )".to_string(),

                // Player Aliases (alternate names/spellings)
                "CREATE TABLE IF NOT EXISTS player_aliases (
                    id TEXT PRIMARY KEY,
                    player_id TEXT NOT NULL,
                    alias_name TEXT NOT NULL,
                    alias_type TEXT NOT NULL,
                    source TEXT NOT NULL,
                    created_at TEXT NOT NULL,
                    FOREIGN KEY (player_id) REFERENCES players(id)
                )".to_string(),

                // Indexes for foundation tables
                "CREATE INDEX IF NOT EXISTS idx_import_files_batch_id ON import_files(import_batch_id)".to_string(),
                "CREATE INDEX IF NOT EXISTS idx_import_file_mappings_batch_id ON import_file_mappings(import_batch_id)".to_string(),
                "CREATE INDEX IF NOT EXISTS idx_raw_import_rows_file_id ON raw_import_rows(import_file_id)".to_string(),
                "CREATE INDEX IF NOT EXISTS idx_leagues_name ON leagues(name)".to_string(),
                "CREATE INDEX IF NOT EXISTS idx_teams_league_id ON teams(league_id)".to_string(),
                "CREATE INDEX IF NOT EXISTS idx_teams_franchise_id ON teams(franchise_id)".to_string(),
                "CREATE INDEX IF NOT EXISTS idx_players_canonical_key ON players(canonical_key)".to_string(),
                "CREATE INDEX IF NOT EXISTS idx_players_name ON players(last_name, first_name)".to_string(),
                "CREATE INDEX IF NOT EXISTS idx_player_aliases_player_id ON player_aliases(player_id)".to_string(),

                // Insert initial app metadata (idempotent)
                "INSERT OR IGNORE INTO app_meta (key, value, created_at, updated_at) VALUES ('app_version', '0.1.0', datetime('now'), datetime('now'))".to_string(),
                "INSERT OR IGNORE INTO app_meta (key, value, created_at, updated_at) VALUES ('db_schema_version', '1', datetime('now'), datetime('now'))".to_string(),
            ],
        },
        Migration {
            version: 2,
            name: "add_identity_matching_tables".to_string(),
            sql_statements: vec![],
            sql: r#"
                -- Identity Matches (for player identity resolution)
                CREATE TABLE identity_matches (
                    id TEXT PRIMARY KEY,
                    player_id_1 TEXT NOT NULL,
                    player_id_2 TEXT NOT NULL,
                    match_type TEXT NOT NULL, -- 'canonical', 'alias', 'manual'
                    confidence_score REAL NOT NULL,
                    import_batch_id TEXT NOT NULL,
                    created_at TEXT NOT NULL,
                    updated_at TEXT NOT NULL,
                    FOREIGN KEY (player_id_1) REFERENCES players(id),
                    FOREIGN KEY (player_id_2) REFERENCES players(id),
                    FOREIGN KEY (import_batch_id) REFERENCES import_batches(id)
                );

                -- Update existing tables to support identity resolution
                ALTER TABLE players ADD COLUMN import_batch_id TEXT;
                ALTER TABLE players ADD COLUMN source_row_id TEXT;
                ALTER TABLE franchises ADD COLUMN import_batch_id TEXT;
                ALTER TABLE franchises ADD COLUMN source_row_id TEXT;
                ALTER TABLE teams ADD COLUMN import_batch_id TEXT;
                ALTER TABLE teams ADD COLUMN source_row_id TEXT;
                ALTER TABLE leagues ADD COLUMN import_batch_id TEXT;
                ALTER TABLE leagues ADD COLUMN source_row_id TEXT;
                ALTER TABLE player_aliases ADD COLUMN import_batch_id TEXT;
                ALTER TABLE player_aliases ADD COLUMN source_row_id TEXT;

                -- Update player_aliases structure
                ALTER TABLE player_aliases ADD COLUMN updated_at TEXT;

                -- Indexes for identity matching
                CREATE INDEX idx_identity_matches_player1 ON identity_matches(player_id_1);
                CREATE INDEX idx_identity_matches_player2 ON identity_matches(player_id_2);
                CREATE INDEX idx_identity_matches_batch ON identity_matches(import_batch_id);
                CREATE INDEX idx_identity_matches_confidence ON identity_matches(confidence_score DESC);
                CREATE INDEX idx_identity_matches_type ON identity_matches(match_type);

                -- Update app metadata
                UPDATE app_meta SET value = '2' WHERE key = 'db_schema_version';
            "#.to_string(),
        },
        Migration {
            version: 3,
            name: "harden_identity_matching".to_string(),
            sql_statements: vec![],
            sql: r#"
                -- Add new fields to identity_matches table
                ALTER TABLE identity_matches ADD COLUMN match_reason TEXT;
                ALTER TABLE identity_matches ADD COLUMN matched_value TEXT;

                -- Drop existing table and recreate with UNIQUE constraint
                -- First backup existing data
                CREATE TEMP TABLE identity_matches_backup AS SELECT * FROM identity_matches;
                
                -- Drop and recreate with proper constraints
                DROP TABLE identity_matches;
                CREATE TABLE identity_matches (
                    id TEXT PRIMARY KEY,
                    player_id_1 TEXT NOT NULL,
                    player_id_2 TEXT NOT NULL,
                    match_type TEXT NOT NULL, -- 'canonical', 'alias', 'manual', 'low_confidence'
                    confidence_score REAL NOT NULL,
                    match_reason TEXT NOT NULL,
                    matched_value TEXT NOT NULL,
                    import_batch_id TEXT NOT NULL,
                    created_at TEXT NOT NULL,
                    updated_at TEXT NOT NULL,
                    FOREIGN KEY (player_id_1) REFERENCES players(id),
                    FOREIGN KEY (player_id_2) REFERENCES players(id),
                    FOREIGN KEY (import_batch_id) REFERENCES import_batches(id),
                    UNIQUE(player_id_1, player_id_2, import_batch_id)
                );

                -- Restore backed up data (if any exists)
                INSERT INTO identity_matches (id, player_id_1, player_id_2, match_type, confidence_score, 
                                            match_reason, matched_value, import_batch_id, created_at, updated_at)
                SELECT id, player_id_1, player_id_2, match_type, confidence_score, 
                       COALESCE(match_reason, 'legacy_match') as match_reason,
                       COALESCE(matched_value, 'unknown') as matched_value,
                       import_batch_id, created_at, updated_at
                FROM identity_matches_backup;

                -- Drop backup table
                DROP TABLE identity_matches_backup;

                -- Recreate indexes
                CREATE INDEX idx_identity_matches_player1 ON identity_matches(player_id_1);
                CREATE INDEX idx_identity_matches_player2 ON identity_matches(player_id_2);
                CREATE INDEX idx_identity_matches_batch ON identity_matches(import_batch_id);
                CREATE INDEX idx_identity_matches_confidence ON identity_matches(confidence_score DESC);
                CREATE INDEX idx_identity_matches_type ON identity_matches(match_type);

                -- Update app metadata
                UPDATE app_meta SET value = '3' WHERE key = 'db_schema_version';
            "#.to_string(),
        },
        Migration {
            version: 4,
            name: "add_identity_control_tables".to_string(),
            sql_statements: vec![],
            sql: r#"
                -- Identity Groups (manage collections of related players)
                CREATE TABLE identity_groups (
                    id TEXT PRIMARY KEY,
                    canonical_player_id TEXT, -- nullable, points to the "canonical" player in group
                    group_status TEXT NOT NULL DEFAULT 'active', -- 'active', 'inactive', 'merged'
                    created_at TEXT NOT NULL,
                    updated_at TEXT NOT NULL,
                    FOREIGN KEY (canonical_player_id) REFERENCES players(id)
                );

                -- Player Identity Group Members (which players belong to which groups)
                CREATE TABLE player_identity_group_members (
                    id TEXT PRIMARY KEY,
                    group_id TEXT NOT NULL,
                    player_id TEXT NOT NULL,
                    member_role TEXT NOT NULL DEFAULT 'member', -- 'canonical', 'member', 'alias'
                    created_at TEXT NOT NULL,
                    updated_at TEXT NOT NULL,
                    FOREIGN KEY (group_id) REFERENCES identity_groups(id),
                    FOREIGN KEY (player_id) REFERENCES players(id),
                    UNIQUE(group_id, player_id)
                );

                -- Identity Match Decisions (track user decisions on identity matches)
                CREATE TABLE identity_match_decisions (
                    id TEXT PRIMARY KEY,
                    identity_match_id TEXT NOT NULL,
                    decision TEXT NOT NULL, -- 'accepted', 'rejected', 'pending'
                    decision_reason TEXT, -- nullable, user-provided reason for rejection
                    created_at TEXT NOT NULL,
                    updated_at TEXT NOT NULL,
                    FOREIGN KEY (identity_match_id) REFERENCES identity_matches(id),
                    UNIQUE(identity_match_id)
                );

                -- Indexes for identity control tables
                CREATE INDEX idx_identity_groups_canonical ON identity_groups(canonical_player_id);
                CREATE INDEX idx_identity_groups_status ON identity_groups(group_status);
                CREATE INDEX idx_group_members_group_id ON player_identity_group_members(group_id);
                CREATE INDEX idx_group_members_player_id ON player_identity_group_members(player_id);
                CREATE INDEX idx_group_members_role ON player_identity_group_members(member_role);
                CREATE INDEX idx_match_decisions_match_id ON identity_match_decisions(identity_match_id);
                CREATE INDEX idx_match_decisions_decision ON identity_match_decisions(decision);

                -- Update app metadata
                UPDATE app_meta SET value = '4' WHERE key = 'db_schema_version';
            "#.to_string(),
        },
        Migration {
            version: 5,
            name: "add_rating_model_schema".to_string(),
            sql_statements: vec![],
            sql: r#"
                -- Rating Models (main rating model configurations)
                CREATE TABLE rating_models (
                    id TEXT PRIMARY KEY,
                    name TEXT NOT NULL,
                    description TEXT,
                    model_type TEXT NOT NULL DEFAULT 'simple', -- 'simple', 'advanced'
                    is_active BOOLEAN NOT NULL DEFAULT TRUE,
                    created_by TEXT,
                    created_at TEXT NOT NULL,
                    updated_at TEXT NOT NULL
                );

                -- Rating Model Versions (versioning for rating models)
                CREATE TABLE rating_model_versions (
                    id TEXT PRIMARY KEY,
                    rating_model_id TEXT NOT NULL,
                    version_number INTEGER NOT NULL,
                    version_name TEXT,
                    description TEXT,
                    is_current BOOLEAN NOT NULL DEFAULT FALSE,
                    created_at TEXT NOT NULL,
                    updated_at TEXT NOT NULL,
                    FOREIGN KEY (rating_model_id) REFERENCES rating_models(id),
                    UNIQUE(rating_model_id, version_number)
                );

                -- Rating Model Outputs (EA attributes generated by model)
                CREATE TABLE rating_model_outputs (
                    id TEXT PRIMARY KEY,
                    model_version_id TEXT NOT NULL,
                    position_group TEXT NOT NULL, -- 'forward', 'defenseman', 'goalie'
                    archetype TEXT, -- nullable, for position-specific archetypes
                    ea_attribute_name TEXT NOT NULL,
                    min_value INTEGER DEFAULT 40,
                    max_value INTEGER DEFAULT 99,
                    rounding_mode TEXT DEFAULT 'round', -- 'round', 'floor', 'ceiling'
                    scaling_method TEXT DEFAULT 'linear', -- 'linear', 'exponential', 'logarithmic'
                    formula_expression TEXT, -- for advanced mode
                    created_at TEXT NOT NULL,
                    updated_at TEXT NOT NULL,
                    FOREIGN KEY (model_version_id) REFERENCES rating_model_versions(id),
                    UNIQUE(model_version_id, position_group, archetype, ea_attribute_name)
                );

                -- Rating Model Inputs (FHM attributes used in calculations)
                CREATE TABLE rating_model_inputs (
                    id TEXT PRIMARY KEY,
                    model_output_id TEXT NOT NULL,
                    fhm_attribute_name TEXT NOT NULL,
                    weight REAL NOT NULL DEFAULT 1.0,
                    position_modifier REAL DEFAULT 1.0,
                    created_at TEXT NOT NULL,
                    updated_at TEXT NOT NULL,
                    FOREIGN KEY (model_output_id) REFERENCES rating_model_outputs(id),
                    UNIQUE(model_output_id, fhm_attribute_name)
                );

                -- Rating Model Position Groups (supported position configurations)
                CREATE TABLE rating_model_position_groups (
                    id TEXT PRIMARY KEY,
                    model_version_id TEXT NOT NULL,
                    position_group TEXT NOT NULL, -- 'forward', 'defenseman', 'goalie'
                    supports_archetypes BOOLEAN NOT NULL DEFAULT FALSE,
                    archetype_detection_method TEXT DEFAULT 'auto', -- 'auto', 'manual'
                    created_at TEXT NOT NULL,
                    updated_at TEXT NOT NULL,
                    FOREIGN KEY (model_version_id) REFERENCES rating_model_versions(id),
                    UNIQUE(model_version_id, position_group)
                );

                -- OVR Formula Configs (overall rating calculation configurations)
                CREATE TABLE ovr_formula_configs (
                    id TEXT PRIMARY KEY,
                    model_version_id TEXT, -- nullable, null = global formula
                    position_group TEXT NOT NULL, -- 'forward', 'defenseman', 'goalie'
                    archetype TEXT, -- nullable, for archetype-specific formulas
                    formula_type TEXT NOT NULL, -- 'weighted_average', 'threshold_contribution', 'custom_expression'
                    formula_data TEXT NOT NULL, -- JSON configuration for formula
                    base_ovr INTEGER DEFAULT 50, -- for threshold_contribution
                    is_global BOOLEAN NOT NULL DEFAULT FALSE,
                    created_at TEXT NOT NULL,
                    updated_at TEXT NOT NULL,
                    FOREIGN KEY (model_version_id) REFERENCES rating_model_versions(id),
                    UNIQUE(model_version_id, position_group, archetype)
                );

                -- Indexes for rating model tables
                CREATE INDEX idx_rating_models_name ON rating_models(name);
                CREATE INDEX idx_rating_models_active ON rating_models(is_active);
                CREATE INDEX idx_rating_model_versions_model_id ON rating_model_versions(rating_model_id);
                CREATE INDEX idx_rating_model_versions_current ON rating_model_versions(is_current);
                CREATE INDEX idx_rating_model_outputs_version ON rating_model_outputs(model_version_id);
                CREATE INDEX idx_rating_model_outputs_position ON rating_model_outputs(position_group);
                CREATE INDEX idx_rating_model_inputs_output ON rating_model_inputs(model_output_id);
                CREATE INDEX idx_position_groups_version ON rating_model_position_groups(model_version_id);
                CREATE INDEX idx_position_groups_group ON rating_model_position_groups(position_group);
                CREATE INDEX idx_ovr_configs_version ON ovr_formula_configs(model_version_id);
                CREATE INDEX idx_ovr_configs_position ON ovr_formula_configs(position_group);
                CREATE INDEX idx_ovr_configs_global ON ovr_formula_configs(is_global);

                -- Update app metadata
                UPDATE app_meta SET value = '5' WHERE key = 'db_schema_version';
            "#.to_string(),
        },
        Migration {
            version: 6,
            name: "add_rating_model_results".to_string(),
            sql_statements: vec![],
            sql: r#"
                -- Rating Model Results (calculated EA ratings for players)
                CREATE TABLE rating_model_results (
                    id TEXT PRIMARY KEY,
                    player_id TEXT NOT NULL,
                    import_batch_id TEXT NOT NULL,
                    model_version_id TEXT NOT NULL,
                    position_group TEXT NOT NULL, -- 'forward', 'defenseman', 'goalie'
                    archetype TEXT, -- nullable, detected or assigned archetype
                    ea_attribute_name TEXT NOT NULL,
                    calculated_value REAL NOT NULL,
                    final_value INTEGER NOT NULL, -- rounded/capped final rating
                    calculation_method TEXT NOT NULL DEFAULT 'weighted', -- 'weighted', 'threshold', 'custom'
                    source_data_hash TEXT, -- hash of FHM source data used
                    calculation_metadata TEXT, -- JSON with calculation details
                    created_at TEXT NOT NULL,
                    updated_at TEXT NOT NULL,
                    FOREIGN KEY (player_id) REFERENCES players(id),
                    FOREIGN KEY (import_batch_id) REFERENCES import_batches(id),
                    FOREIGN KEY (model_version_id) REFERENCES rating_model_versions(id),
                    UNIQUE(player_id, import_batch_id, model_version_id, ea_attribute_name)
                );

                -- Rating Model Executions (track execution runs)
                CREATE TABLE rating_model_executions (
                    id TEXT PRIMARY KEY,
                    import_batch_id TEXT NOT NULL,
                    model_version_id TEXT NOT NULL,
                    execution_status TEXT NOT NULL DEFAULT 'running', -- 'running', 'completed', 'failed'
                    players_processed INTEGER DEFAULT 0,
                    total_players INTEGER DEFAULT 0,
                    attributes_calculated INTEGER DEFAULT 0,
                    errors_count INTEGER DEFAULT 0,
                    execution_time_ms INTEGER DEFAULT 0,
                    error_details TEXT, -- JSON array of error messages
                    started_at TEXT NOT NULL,
                    completed_at TEXT,
                    FOREIGN KEY (import_batch_id) REFERENCES import_batches(id),
                    FOREIGN KEY (model_version_id) REFERENCES rating_model_versions(id)
                );

                -- Indexes for rating model results
                CREATE INDEX idx_rating_results_player ON rating_model_results(player_id);
                CREATE INDEX idx_rating_results_batch ON rating_model_results(import_batch_id);
                CREATE INDEX idx_rating_results_model ON rating_model_results(model_version_id);
                CREATE INDEX idx_rating_results_position ON rating_model_results(position_group);
                CREATE INDEX idx_rating_results_attribute ON rating_model_results(ea_attribute_name);
                CREATE INDEX idx_rating_executions_batch ON rating_model_executions(import_batch_id);
                CREATE INDEX idx_rating_executions_model ON rating_model_executions(model_version_id);
                CREATE INDEX idx_rating_executions_status ON rating_model_executions(execution_status);

                -- Update app metadata
                UPDATE app_meta SET value = '6' WHERE key = 'db_schema_version';
            "#.to_string(),
        },
        Migration {
            version: 7,
            name: "add_player_fhm_ratings".to_string(),
            sql_statements: vec![],
            sql: r#"
                -- Player FHM Ratings table for normalized source ratings data
                CREATE TABLE player_fhm_ratings (
                    id TEXT PRIMARY KEY,
                    player_id TEXT NOT NULL,
                    import_batch_id TEXT NOT NULL,
                    source_row_id TEXT,
                    fhm_attribute_name TEXT NOT NULL,
                    raw_value REAL NOT NULL,
                    normalized_value REAL,
                    season TEXT,
                    created_at TEXT NOT NULL,
                    updated_at TEXT NOT NULL,
                    FOREIGN KEY (player_id) REFERENCES players(id),
                    FOREIGN KEY (import_batch_id) REFERENCES import_batches(id)
                );

                -- Add UNIQUE constraint for rating results to prevent duplicates
                CREATE UNIQUE INDEX idx_rating_results_unique ON rating_model_results(
                    player_id, import_batch_id, model_version_id, ea_attribute_name
                );

                -- Indexes for player_fhm_ratings
                CREATE INDEX idx_player_fhm_ratings_player ON player_fhm_ratings(player_id);
                CREATE INDEX idx_player_fhm_ratings_batch ON player_fhm_ratings(import_batch_id);
                CREATE INDEX idx_player_fhm_ratings_attribute ON player_fhm_ratings(fhm_attribute_name);
                CREATE INDEX idx_player_fhm_ratings_source ON player_fhm_ratings(source_row_id);

                -- Update app metadata
                UPDATE app_meta SET value = '7' WHERE key = 'db_schema_version';
            "#.to_string(),
        },
        Migration {
            version: 8,
            name: "harden_fhm_ratings_normalization".to_string(),
            sql_statements: vec![],
            sql: r#"
                -- Add duplicate protection for player_fhm_ratings
                CREATE UNIQUE INDEX idx_player_fhm_ratings_unique ON player_fhm_ratings(
                    player_id, import_batch_id, fhm_attribute_name
                );

                -- Add normalized FHM attribute names columns
                ALTER TABLE player_fhm_ratings ADD COLUMN fhm_attribute_name_raw TEXT;
                ALTER TABLE player_fhm_ratings ADD COLUMN fhm_attribute_name_normalized TEXT;

                -- Update existing records to populate new columns
                UPDATE player_fhm_ratings 
                SET fhm_attribute_name_raw = fhm_attribute_name,
                    fhm_attribute_name_normalized = fhm_attribute_name
                WHERE fhm_attribute_name_raw IS NULL;

                -- Add linkage reporting to NormalizedRatingsBatch tracking
                CREATE TABLE fhm_batch_linkage_stats (
                    id TEXT PRIMARY KEY,
                    import_batch_id TEXT NOT NULL,
                    linked_ratings_count INTEGER NOT NULL DEFAULT 0,
                    unlinked_ratings_count INTEGER NOT NULL DEFAULT 0,
                    total_ratings_count INTEGER NOT NULL DEFAULT 0,
                    linkage_success_percentage REAL NOT NULL DEFAULT 0.0,
                    processed_files_count INTEGER NOT NULL DEFAULT 0,
                    created_at TEXT NOT NULL,
                    updated_at TEXT NOT NULL,
                    FOREIGN KEY (import_batch_id) REFERENCES import_batches(id),
                    UNIQUE(import_batch_id)
                );

                -- Create index for linkage stats
                CREATE INDEX idx_fhm_linkage_stats_batch ON fhm_batch_linkage_stats(import_batch_id);
                CREATE INDEX idx_fhm_linkage_stats_success ON fhm_batch_linkage_stats(linkage_success_percentage);

                -- Add source_data_hash to rating_model_results if not present
                UPDATE rating_model_results 
                SET source_data_hash = 'legacy_' || substr(id, 1, 8)
                WHERE source_data_hash IS NULL OR source_data_hash = '';

                -- Update app metadata
                UPDATE app_meta SET value = '8' WHERE key = 'db_schema_version';
            "#.to_string(),
        },
        Migration {
            version: 9,
            name: "add_csv_encoding_support".to_string(),
            sql_statements: vec![
                "ALTER TABLE import_files ADD COLUMN file_encoding TEXT".to_string(),
                "ALTER TABLE import_files ADD COLUMN encoding_confidence REAL".to_string(),
                "ALTER TABLE import_files ADD COLUMN encoding_had_errors BOOLEAN DEFAULT FALSE".to_string(),
                "UPDATE app_meta SET value = '9' WHERE key = 'db_schema_version'".to_string(),
            ],
            sql: "".to_string(),
        },

        Migration {
            version: 10,
            name: "add_malformed_row_tracking".to_string(),
            sql_statements: vec![
                "ALTER TABLE raw_import_rows ADD COLUMN is_malformed_row BOOLEAN DEFAULT FALSE".to_string(),
                "ALTER TABLE raw_import_rows ADD COLUMN malformed_reason TEXT".to_string(),
                "UPDATE app_meta SET value = '10' WHERE key = 'db_schema_version'".to_string(),
            ],
            sql: "".to_string(),
        },
    ]
}

/// Run all pending migrations
pub async fn run_migrations(db: &DatabaseConnection) -> DatabaseResult<()> {
    // Initialize migration tracking
    initialize_migration_table(db)?;
    
    // Get current version
    let current_version = get_current_version(db)?;
    
    // Get all migrations
    let migrations = get_migrations();
    
    // Apply pending migrations
    for migration in migrations {
        if migration.version > current_version {
            println!("Applying migration {}: {}", migration.version, migration.name);
            
            // Begin transaction
            db.begin_transaction()?;
            
            let migration_result = apply_migration_statements(db, &migration);
            match migration_result {
                Ok(_) => {
                    // Record the migration
                    if let Err(e) = record_migration(db, migration.version, &migration.name) {
                        db.rollback_transaction()?;
                        return Err(DatabaseError::Migration(format!(
                            "Failed to record migration {}: {}",
                            migration.version, e
                        )));
                    }
                    
                    // Commit transaction
                    db.commit_transaction()?;
                    println!("Migration {} applied successfully", migration.version);
                }
                Err(e) => {
                    db.rollback_transaction()?;
                    return Err(DatabaseError::Migration(format!(
                        "Failed to apply migration {}: {}",
                        migration.version, e
                    )));
                }
            }
        }
    }
    
    Ok(())
}

/// Apply migration statements individually for better error handling
fn apply_migration_statements(db: &DatabaseConnection, migration: &Migration) -> DatabaseResult<()> {
    // Handle migrations with individual SQL statements (new format) - preferred
    if !migration.sql_statements.is_empty() {
        for (idx, sql_statement) in migration.sql_statements.iter().enumerate() {
            match db.execute(sql_statement.trim(), []) {
                Ok(_) => {
                    // Success - continue to next statement
                }
                Err(e) => {
                    return Err(DatabaseError::Migration(format!(
                        "Failed to execute statement {} in migration {}: {} - SQL: {}",
                        idx + 1, migration.version, e, sql_statement.trim()
                    )));
                }
            }
        }
        Ok(())
    } else if !migration.sql.is_empty() {
        // Handle legacy migrations with single SQL string (backwards compatibility)
        // This only executes the first statement due to SQLite limitations!
        match db.execute(&migration.sql, []) {
            Ok(_) => {
                println!("⚠️  Warning: Migration {} uses legacy single SQL format - only first statement executed", migration.version);
                Ok(())
            }
            Err(e) => {
                Err(DatabaseError::Migration(format!(
                    "Failed to execute legacy migration {}: {}",
                    migration.version, e
                )))
            }
        }
    } else {
        Err(DatabaseError::Migration(format!(
            "Migration {} has no SQL statements to execute",
            migration.version
        )))
    }
}

/// Validate that all required foundation tables exist
pub fn validate_foundation_schema(db: &DatabaseConnection) -> DatabaseResult<Vec<String>> {
    let required_tables = vec![
        "app_meta",
        "import_batches", 
        "import_files",
        "raw_import_rows",
        "import_file_mappings",
        "leagues",
        "franchises", 
        "teams",
        "players",
        "player_aliases"
    ];
    
    let existing_tables = db.prepare_and_query(
        "SELECT name FROM sqlite_master WHERE type='table'",
        [],
        |row| {
            let name: String = row.get(0)?;
            Ok(name)
        }
    )?;
    
    let mut missing_tables = Vec::new();
    for required_table in required_tables {
        if !existing_tables.contains(&required_table.to_string()) {
            missing_tables.push(required_table.to_string());
        }
    }
    
    Ok(missing_tables)
}

/// Repair missing foundation tables by re-running Migration 1
pub fn repair_foundation_schema(db: &DatabaseConnection) -> DatabaseResult<()> {
    println!("🔧 Repairing foundation schema...");
    
    // Get Migration 1 definition
    let migrations = get_migrations();
    let migration_1 = migrations.iter().find(|m| m.version == 1)
        .ok_or_else(|| DatabaseError::Migration("Migration 1 not found".to_string()))?;
    
    // Apply Migration 1 statements (idempotent due to IF NOT EXISTS)
    db.begin_transaction()?;
    
    match apply_migration_statements(db, migration_1) {
        Ok(_) => {
            db.commit_transaction()?;
            println!("✅ Foundation schema repaired successfully");
            Ok(())
        }
        Err(e) => {
            db.rollback_transaction()?;
            Err(e)
        }
    }
}