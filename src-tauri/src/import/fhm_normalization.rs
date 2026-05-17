use chrono::Utc;
use csv::Reader;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::File;
use uuid::Uuid;

use crate::database::{DatabaseConnection, DatabaseResult};
use super::fhm_persistence::ImportFileMappingData;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NormalizationResult {
    pub batch_id: String,
    pub leagues_created: usize,
    pub franchises_created: usize,
    pub teams_created: usize,
    pub players_created: usize,
    pub player_aliases_created: usize,
    pub errors: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct NormalizedLeague {
    pub id: String,
    pub name: String,
    pub short_name: Option<String>,
    pub country: Option<String>,
    pub level: Option<String>,
    pub import_batch_id: String,
    pub source_row_id: String,
}

#[derive(Debug, Clone)]
pub struct NormalizedFranchise {
    pub id: String,
    pub name: String,
    pub short_name: Option<String>,
    pub city: Option<String>,
    pub founded_year: Option<i32>,
    pub import_batch_id: String,
    pub source_row_id: String,
}

#[derive(Debug, Clone)]
pub struct NormalizedTeam {
    pub id: String,
    pub franchise_id: Option<String>,
    pub league_id: String,
    pub name: String,
    pub short_name: Option<String>,
    pub city: Option<String>,
    pub season: String,
    pub import_batch_id: String,
    pub source_row_id: String,
}

#[derive(Debug, Clone)]
pub struct NormalizedPlayer {
    pub id: String,
    pub canonical_key: String,
    pub first_name: String,
    pub last_name: String,
    pub date_of_birth: Option<String>,
    pub birthplace: Option<String>,
    pub country: Option<String>,
    pub height: Option<i32>,
    pub weight: Option<i32>,
    pub shoots: Option<String>,
    pub position: Option<String>,
    pub import_batch_id: String,
    pub source_row_id: String,
}

#[derive(Debug, Clone)]
pub struct NormalizedPlayerAlias {
    pub id: String,
    pub player_id: String,
    pub alias_name: String,
    pub alias_type: String, // "full_name", "first_name", "last_name", "nickname"
    pub import_batch_id: String,
    pub source_row_id: String,
}

// Expected column mappings for FHM files
#[derive(Debug, Clone)]
pub struct FhmColumnMappings {
    pub leagues: HashMap<String, String>,
    pub teams: HashMap<String, String>,
    pub players: HashMap<String, String>,
}

impl Default for FhmColumnMappings {
    fn default() -> Self {
        let mut leagues = HashMap::new();
        leagues.insert("name".to_string(), "Name".to_string());
        leagues.insert("short_name".to_string(), "Short Name".to_string());
        leagues.insert("country".to_string(), "Country".to_string());
        leagues.insert("level".to_string(), "Level".to_string());

        let mut teams = HashMap::new();
        teams.insert("name".to_string(), "Name".to_string());
        teams.insert("short_name".to_string(), "Short Name".to_string());
        teams.insert("city".to_string(), "City".to_string());
        teams.insert("league".to_string(), "League".to_string());
        teams.insert("season".to_string(), "Season".to_string());

        let mut players = HashMap::new();
        players.insert("first_name".to_string(), "First Name".to_string());
        players.insert("last_name".to_string(), "Last Name".to_string());
        players.insert("date_of_birth".to_string(), "Date of Birth".to_string());
        players.insert("birthplace".to_string(), "Birthplace".to_string());
        players.insert("country".to_string(), "Country".to_string());
        players.insert("height".to_string(), "Height".to_string());
        players.insert("weight".to_string(), "Weight".to_string());
        players.insert("shoots".to_string(), "Shoots".to_string());
        players.insert("position".to_string(), "Position".to_string());

        Self {
            leagues,
            teams,
            players,
        }
    }
}

pub fn generate_canonical_player_key(first_name: &str, last_name: &str, date_of_birth: Option<&str>) -> String {
    let clean_first = clean_name_for_key(first_name);
    let clean_last = clean_name_for_key(last_name);
    
    match date_of_birth {
        Some(dob) => format!("{}_{}_{}",clean_first, clean_last, clean_date_for_key(dob)),
        None => format!("{}_{}_unknown", clean_first, clean_last),
    }
}

fn clean_name_for_key(name: &str) -> String {
    name.trim()
        .to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric())
        .collect()
}

fn clean_date_for_key(date: &str) -> String {
    // Try to parse various date formats and normalize to YYYY-MM-DD
    date.trim()
        .replace("/", "-")
        .replace(".", "-")
        .chars()
        .filter(|c| c.is_numeric() || *c == '-')
        .collect()
}

pub fn validate_file_columns(
    file_type: &str,
    headers: &[String],
    mappings: &FhmColumnMappings,
) -> Result<(), Vec<String>> {
    let mut errors = Vec::new();
    
    let required_columns = match file_type {
        "leagues" => &mappings.leagues,
        "teams" => &mappings.teams,
        "players_master" => &mappings.players,
        _ => return Ok(()), // Skip validation for other file types for now
    };

    for (_field_name, expected_column) in required_columns {
        if !headers.iter().any(|h| h.eq_ignore_ascii_case(expected_column)) {
            errors.push(format!("Missing required column '{}' for {} file", expected_column, file_type));
        }
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

pub fn get_file_mappings_for_batch(
    db: &DatabaseConnection,
    batch_id: &str,
) -> DatabaseResult<Vec<ImportFileMappingData>> {
    super::fhm_persistence::get_detection_results_for_batch(db, batch_id)
}

pub fn normalize_batch(
    db: &DatabaseConnection,
    batch_id: &str,
) -> DatabaseResult<NormalizationResult> {
    db.begin_transaction()?;

    let mut result = NormalizationResult {
        batch_id: batch_id.to_string(),
        leagues_created: 0,
        franchises_created: 0,
        teams_created: 0,
        players_created: 0,
        player_aliases_created: 0,
        errors: Vec::new(),
    };

    // Get confirmed file mappings for this batch
    let file_mappings = match get_file_mappings_for_batch(db, batch_id) {
        Ok(mappings) => mappings,
        Err(e) => {
            db.rollback_transaction()?;
            return Err(e);
        }
    };

    let column_mappings = FhmColumnMappings::default();

    // Process each file based on its confirmed type
    for mapping in file_mappings {
        let file_type = mapping.user_confirmed_type
            .as_deref()
            .unwrap_or(&mapping.detected_type);

        match file_type {
            "leagues" => {
                if let Err(e) = normalize_leagues_file(db, &mapping, &column_mappings, &mut result) {
                    result.errors.push(format!("Error normalizing leagues file {}: {}", mapping.file_name, e));
                }
            }
            "teams" => {
                if let Err(e) = normalize_teams_file(db, &mapping, &column_mappings, &mut result) {
                    result.errors.push(format!("Error normalizing teams file {}: {}", mapping.file_name, e));
                }
            }
            "players_master" => {
                if let Err(e) = normalize_players_file(db, &mapping, &column_mappings, &mut result) {
                    result.errors.push(format!("Error normalizing players file {}: {}", mapping.file_name, e));
                }
            }
            _ => {
                // Skip other file types for now (ratings, stats, unknown)
            }
        }
    }

    // Commit transaction if no critical errors
    if result.errors.is_empty() {
        db.commit_transaction()?;
    } else {
        db.rollback_transaction()?;
    }

    Ok(result)
}

fn normalize_leagues_file(
    db: &DatabaseConnection,
    mapping: &ImportFileMappingData,
    column_mappings: &FhmColumnMappings,
    result: &mut NormalizationResult,
) -> DatabaseResult<()> {
    // Read CSV file and validate columns
    let file = File::open(&mapping.file_path)
        .map_err(|e| crate::database::DatabaseError::Io(e))?;
    
    let mut reader = Reader::from_reader(file);
    let headers = reader.headers()
        .map_err(|e| crate::database::DatabaseError::Validation(format!("CSV error: {}", e)))?;
    
    let header_strings: Vec<String> = headers.iter().map(|h| h.to_string()).collect();
    
    // Validate required columns
    if let Err(errors) = validate_file_columns("leagues", &header_strings, column_mappings) {
        result.errors.extend(errors);
        return Ok(());
    }
    
    // Create column index map
    let mut column_indices = HashMap::new();
    for (field, expected_column) in &column_mappings.leagues {
        if let Some(index) = header_strings.iter().position(|h| h.eq_ignore_ascii_case(expected_column)) {
            column_indices.insert(field.clone(), index);
        }
    }
    
    // Process each row
    for (row_index, record_result) in reader.records().enumerate() {
        let record = match record_result {
            Ok(r) => r,
            Err(e) => {
                result.errors.push(format!("Error reading row {}: {}", row_index + 1, e));
                continue;
            }
        };
        
        let row_data: Vec<String> = record.iter().map(|field| field.to_string()).collect();
        
        // Create normalized league
        let league = NormalizedLeague {
            id: Uuid::new_v4().to_string(),
            name: get_field_value(&row_data, &column_indices, "name").unwrap_or_default(),
            short_name: get_optional_field_value(&row_data, &column_indices, "short_name"),
            country: get_optional_field_value(&row_data, &column_indices, "country"),
            level: get_optional_field_value(&row_data, &column_indices, "level"),
            import_batch_id: mapping.import_batch_id.clone(),
            source_row_id: format!("{}_{}", mapping.file_name, row_index + 1),
        };
        
        // Store in database
        store_normalized_league(db, &league)?;
        result.leagues_created += 1;
    }
    
    Ok(())
}

fn normalize_teams_file(
    db: &DatabaseConnection,
    mapping: &ImportFileMappingData,
    column_mappings: &FhmColumnMappings,
    result: &mut NormalizationResult,
) -> DatabaseResult<()> {
    // Read CSV file and validate columns
    let file = File::open(&mapping.file_path)
        .map_err(|e| crate::database::DatabaseError::Io(e))?;
    
    let mut reader = Reader::from_reader(file);
    let headers = reader.headers()
        .map_err(|e| crate::database::DatabaseError::Validation(format!("CSV error: {}", e)))?;
    
    let header_strings: Vec<String> = headers.iter().map(|h| h.to_string()).collect();
    
    // Validate required columns
    if let Err(errors) = validate_file_columns("teams", &header_strings, column_mappings) {
        result.errors.extend(errors);
        return Ok(());
    }
    
    // Create column index map
    let mut column_indices = HashMap::new();
    for (field, expected_column) in &column_mappings.teams {
        if let Some(index) = header_strings.iter().position(|h| h.eq_ignore_ascii_case(expected_column)) {
            column_indices.insert(field.clone(), index);
        }
    }
    
    // Track created franchises to avoid duplicates within this file
    let mut franchise_cache: HashMap<String, String> = HashMap::new();
    
    // Process each row
    for (row_index, record_result) in reader.records().enumerate() {
        let record = match record_result {
            Ok(r) => r,
            Err(e) => {
                result.errors.push(format!("Error reading row {}: {}", row_index + 1, e));
                continue;
            }
        };
        
        let row_data: Vec<String> = record.iter().map(|field| field.to_string()).collect();
        
        let team_name = get_field_value(&row_data, &column_indices, "name").unwrap_or_default();
        let team_city = get_optional_field_value(&row_data, &column_indices, "city");
        let league_name = get_field_value(&row_data, &column_indices, "league").unwrap_or_default();
        let season = get_field_value(&row_data, &column_indices, "season").unwrap_or_default();
        
        // Generate franchise key from team name + city
        let franchise_key = format!("{}_{}", 
            clean_name_for_key(&team_name),
            team_city.as_deref().map(clean_name_for_key).unwrap_or_else(|| "unknown".to_string())
        );
        
        // Create or get franchise ID
        let franchise_id = if let Some(existing_id) = franchise_cache.get(&franchise_key) {
            existing_id.clone()
        } else {
            let franchise = NormalizedFranchise {
                id: Uuid::new_v4().to_string(),
                name: team_name.clone(),
                short_name: get_optional_field_value(&row_data, &column_indices, "short_name"),
                city: team_city.clone(),
                founded_year: None, // Teams file doesn't typically have founding year
                import_batch_id: mapping.import_batch_id.clone(),
                source_row_id: format!("{}_{}", mapping.file_name, row_index + 1),
            };
            
            let franchise_id = franchise.id.clone();
            store_normalized_franchise(db, &franchise)?;
            franchise_cache.insert(franchise_key, franchise_id.clone());
            result.franchises_created += 1;
            franchise_id
        };
        
        // Create normalized team
        let team = NormalizedTeam {
            id: Uuid::new_v4().to_string(),
            franchise_id: Some(franchise_id),
            league_id: league_name, // Will need league lookup in future
            name: team_name,
            short_name: get_optional_field_value(&row_data, &column_indices, "short_name"),
            city: team_city,
            season,
            import_batch_id: mapping.import_batch_id.clone(),
            source_row_id: format!("{}_{}", mapping.file_name, row_index + 1),
        };
        
        // Store in database
        store_normalized_team(db, &team)?;
        result.teams_created += 1;
    }
    
    Ok(())
}

fn normalize_players_file(
    db: &DatabaseConnection,
    mapping: &ImportFileMappingData,
    column_mappings: &FhmColumnMappings,
    result: &mut NormalizationResult,
) -> DatabaseResult<()> {
    // Read CSV file and validate columns
    let file = File::open(&mapping.file_path)
        .map_err(|e| crate::database::DatabaseError::Io(e))?;
    
    let mut reader = Reader::from_reader(file);
    let headers = reader.headers()
        .map_err(|e| crate::database::DatabaseError::Validation(format!("CSV error: {}", e)))?;
    
    let header_strings: Vec<String> = headers.iter().map(|h| h.to_string()).collect();
    
    // Validate required columns
    if let Err(errors) = validate_file_columns("players_master", &header_strings, column_mappings) {
        result.errors.extend(errors);
        return Ok(());
    }
    
    // Create column index map
    let mut column_indices = HashMap::new();
    for (field, expected_column) in &column_mappings.players {
        if let Some(index) = header_strings.iter().position(|h| h.eq_ignore_ascii_case(expected_column)) {
            column_indices.insert(field.clone(), index);
        }
    }
    
    // Process each row
    for (row_index, record_result) in reader.records().enumerate() {
        let record = match record_result {
            Ok(r) => r,
            Err(e) => {
                result.errors.push(format!("Error reading row {}: {}", row_index + 1, e));
                continue;
            }
        };
        
        let row_data: Vec<String> = record.iter().map(|field| field.to_string()).collect();
        
        let first_name = get_field_value(&row_data, &column_indices, "first_name").unwrap_or_default();
        let last_name = get_field_value(&row_data, &column_indices, "last_name").unwrap_or_default();
        let date_of_birth = get_optional_field_value(&row_data, &column_indices, "date_of_birth");
        
        // Generate canonical key
        let canonical_key = generate_canonical_player_key(&first_name, &last_name, date_of_birth.as_deref());
        
        // Parse numeric fields
        let height = get_optional_field_value(&row_data, &column_indices, "height")
            .and_then(|h| h.parse::<i32>().ok());
        let weight = get_optional_field_value(&row_data, &column_indices, "weight")
            .and_then(|w| w.parse::<i32>().ok());
        
        // Create normalized player
        let player = NormalizedPlayer {
            id: Uuid::new_v4().to_string(),
            canonical_key,
            first_name,
            last_name,
            date_of_birth,
            birthplace: get_optional_field_value(&row_data, &column_indices, "birthplace"),
            country: get_optional_field_value(&row_data, &column_indices, "country"),
            height,
            weight,
            shoots: get_optional_field_value(&row_data, &column_indices, "shoots"),
            position: get_optional_field_value(&row_data, &column_indices, "position"),
            import_batch_id: mapping.import_batch_id.clone(),
            source_row_id: format!("{}_{}", mapping.file_name, row_index + 1),
        };
        
        // Store in database
        store_normalized_player(db, &player)?;
        result.players_created += 1;
        
        // Generate player aliases
        let aliases = generate_player_aliases(&player);
        for alias in aliases {
            store_normalized_player_alias(db, &alias)?;
            result.player_aliases_created += 1;
        }
    }
    
    Ok(())
}

// Helper functions for field access
fn get_field_value(row_data: &[String], column_indices: &HashMap<String, usize>, field_name: &str) -> Option<String> {
    column_indices.get(field_name)
        .and_then(|&index| row_data.get(index))
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

fn get_optional_field_value(row_data: &[String], column_indices: &HashMap<String, usize>, field_name: &str) -> Option<String> {
    get_field_value(row_data, column_indices, field_name)
}

// Database storage functions
fn store_normalized_league(db: &DatabaseConnection, league: &NormalizedLeague) -> DatabaseResult<()> {
    let now = Utc::now().to_rfc3339();
    
    db.execute(
        "INSERT INTO leagues (id, name, short_name, country, level, import_batch_id, source_row_id, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
        [
            &league.id,
            &league.name,
            league.short_name.as_deref().unwrap_or(""),
            league.country.as_deref().unwrap_or(""),
            league.level.as_deref().unwrap_or(""),
            &league.import_batch_id,
            &league.source_row_id,
            &now,
            &now,
        ],
    )?;
    Ok(())
}

fn store_normalized_franchise(db: &DatabaseConnection, franchise: &NormalizedFranchise) -> DatabaseResult<()> {
    let now = Utc::now().to_rfc3339();
    
    db.execute(
        "INSERT INTO franchises (id, name, short_name, city, founded_year, import_batch_id, source_row_id, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
        [
            &franchise.id,
            &franchise.name,
            franchise.short_name.as_deref().unwrap_or(""),
            franchise.city.as_deref().unwrap_or(""),
            &franchise.founded_year.map(|y| y.to_string()).unwrap_or_default(),
            &franchise.import_batch_id,
            &franchise.source_row_id,
            &now,
            &now,
        ],
    )?;
    Ok(())
}

fn store_normalized_team(db: &DatabaseConnection, team: &NormalizedTeam) -> DatabaseResult<()> {
    let now = Utc::now().to_rfc3339();
    
    db.execute(
        "INSERT INTO teams (id, franchise_id, league_id, name, short_name, city, season, import_batch_id, source_row_id, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        [
            &team.id,
            team.franchise_id.as_deref().unwrap_or(""),
            &team.league_id,
            &team.name,
            team.short_name.as_deref().unwrap_or(""),
            team.city.as_deref().unwrap_or(""),
            &team.season,
            &team.import_batch_id,
            &team.source_row_id,
            &now,
            &now,
        ],
    )?;
    Ok(())
}

fn store_normalized_player(db: &DatabaseConnection, player: &NormalizedPlayer) -> DatabaseResult<()> {
    let now = Utc::now().to_rfc3339();
    
    db.execute(
        "INSERT INTO players (id, canonical_key, first_name, last_name, date_of_birth, birthplace, country, height, weight, shoots, position, import_batch_id, source_row_id, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        [
            &player.id,
            &player.canonical_key,
            &player.first_name,
            &player.last_name,
            player.date_of_birth.as_deref().unwrap_or(""),
            player.birthplace.as_deref().unwrap_or(""),
            player.country.as_deref().unwrap_or(""),
            &player.height.map(|h| h.to_string()).unwrap_or_default(),
            &player.weight.map(|w| w.to_string()).unwrap_or_default(),
            player.shoots.as_deref().unwrap_or(""),
            player.position.as_deref().unwrap_or(""),
            &player.import_batch_id,
            &player.source_row_id,
            &now,
            &now,
        ],
    )?;
    Ok(())
}

fn store_normalized_player_alias(db: &DatabaseConnection, alias: &NormalizedPlayerAlias) -> DatabaseResult<()> {
    let now = Utc::now().to_rfc3339();
    
    db.execute(
        "INSERT INTO player_aliases (id, player_id, alias_name, alias_type, import_batch_id, source_row_id, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
        [
            &alias.id,
            &alias.player_id,
            &alias.alias_name,
            &alias.alias_type,
            &alias.import_batch_id,
            &alias.source_row_id,
            &now,
            &now,
        ],
    )?;
    Ok(())
}

// Generate player aliases for identity resolution
fn generate_player_aliases(player: &NormalizedPlayer) -> Vec<NormalizedPlayerAlias> {
    let mut aliases = Vec::new();
    
    // Full name alias
    let full_name = format!("{} {}", player.first_name, player.last_name);
    aliases.push(NormalizedPlayerAlias {
        id: Uuid::new_v4().to_string(),
        player_id: player.id.clone(),
        alias_name: full_name,
        alias_type: "full_name".to_string(),
        import_batch_id: player.import_batch_id.clone(),
        source_row_id: player.source_row_id.clone(),
    });
    
    // First name alias
    aliases.push(NormalizedPlayerAlias {
        id: Uuid::new_v4().to_string(),
        player_id: player.id.clone(),
        alias_name: player.first_name.clone(),
        alias_type: "first_name".to_string(),
        import_batch_id: player.import_batch_id.clone(),
        source_row_id: player.source_row_id.clone(),
    });
    
    // Last name alias
    aliases.push(NormalizedPlayerAlias {
        id: Uuid::new_v4().to_string(),
        player_id: player.id.clone(),
        alias_name: player.last_name.clone(),
        alias_type: "last_name".to_string(),
        import_batch_id: player.import_batch_id.clone(),
        source_row_id: player.source_row_id.clone(),
    });
    
    // Generate common nickname variations if applicable
    if let Some(nickname) = generate_common_nickname(&player.first_name) {
        aliases.push(NormalizedPlayerAlias {
            id: Uuid::new_v4().to_string(),
            player_id: player.id.clone(),
            alias_name: nickname,
            alias_type: "nickname".to_string(),
            import_batch_id: player.import_batch_id.clone(),
            source_row_id: player.source_row_id.clone(),
        });
    }
    
    aliases
}

// Generate common nicknames for identity matching
fn generate_common_nickname(first_name: &str) -> Option<String> {
    match first_name.to_lowercase().as_str() {
        "alexander" => Some("Alex".to_string()),
        "alexandra" => Some("Alex".to_string()),
        "anthony" => Some("Tony".to_string()),
        "christopher" => Some("Chris".to_string()),
        "daniel" => Some("Dan".to_string()),
        "david" => Some("Dave".to_string()),
        "edward" => Some("Ed".to_string()),
        "frederick" => Some("Fred".to_string()),
        "gregory" => Some("Greg".to_string()),
        "jonathan" => Some("Jon".to_string()),
        "joseph" => Some("Joe".to_string()),
        "matthew" => Some("Matt".to_string()),
        "michael" => Some("Mike".to_string()),
        "nicholas" => Some("Nick".to_string()),
        "patrick" => Some("Pat".to_string()),
        "robert" => Some("Rob".to_string()),
        "stephen" => Some("Steve".to_string()),
        "thomas" => Some("Tom".to_string()),
        "william" => Some("Bill".to_string()),
        "zachary" => Some("Zach".to_string()),
        _ => None,
    }
}