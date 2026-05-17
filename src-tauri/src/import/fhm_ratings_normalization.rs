use chrono::Utc;
use uuid::Uuid;
use std::collections::HashMap;
use serde_json;
use serde::{Serialize, Deserialize};

use crate::database::{DatabaseConnection, DatabaseResult, DatabaseError};
use super::{ImportFileMappingData};

#[derive(Debug, Clone)]
pub struct FhmRatingData {
    pub player_id: String,
    pub source_row_id: String,
    pub fhm_attribute_name: String,
    pub raw_value: f32,
    pub season: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NormalizedRatingsBatch {
    pub import_batch_id: String,
    pub processed_files: i32,
    pub total_ratings: i32,
    pub linked_ratings_count: i32,
    pub unlinked_ratings_count: i32,
    pub linkage_success_percentage: f32,
    pub errors: Vec<String>,
    pub missing_attributes: Vec<String>,
}

pub fn normalize_fhm_ratings_for_batch(
    db: &DatabaseConnection,
    batch_id: &str,
) -> DatabaseResult<NormalizedRatingsBatch> {
    db.begin_transaction()?;
    
    let mut processed_files = 0;
    let mut total_ratings = 0;
    let mut linked_ratings_count = 0;
    let mut unlinked_ratings_count = 0;
    let mut errors = Vec::new();
    let mut missing_attributes = Vec::new();
    
    // Get confirmed FHM ratings file mappings
    let ratings_files = get_confirmed_ratings_files(db, batch_id)?;
    
    if ratings_files.is_empty() {
        return Err(DatabaseError::Validation(
            "No confirmed FHM ratings files found for batch".to_string()
        ));
    }
    
    // Clear existing FHM ratings for this batch
    clear_existing_fhm_ratings(db, batch_id)?;
    
    // Process each ratings file
    for file_mapping in ratings_files {
        match process_ratings_file(db, batch_id, &file_mapping) {
            Ok((file_ratings, file_linked, file_unlinked, file_missing)) => {
                processed_files += 1;
                total_ratings += file_ratings;
                linked_ratings_count += file_linked;
                unlinked_ratings_count += file_unlinked;
                missing_attributes.extend(file_missing);
            }
            Err(e) => {
                errors.push(format!("File {}: {}", file_mapping.file_name, e));
            }
        }
    }
    
    // Calculate linkage success percentage
    let linkage_success_percentage = if total_ratings > 0 {
        (linked_ratings_count as f32 / total_ratings as f32) * 100.0
    } else {
        0.0
    };
    
    // Store linkage statistics
    store_linkage_statistics(db, batch_id, linked_ratings_count, unlinked_ratings_count, total_ratings, linkage_success_percentage, processed_files)?;
    
    db.commit_transaction()?;
    
    Ok(NormalizedRatingsBatch {
        import_batch_id: batch_id.to_string(),
        processed_files,
        total_ratings,
        linked_ratings_count,
        unlinked_ratings_count,
        linkage_success_percentage,
        errors,
        missing_attributes,
    })
}

fn get_confirmed_ratings_files(
    db: &DatabaseConnection,
    batch_id: &str,
) -> DatabaseResult<Vec<ImportFileMappingData>> {
    db.prepare_and_query(
        "SELECT id, import_batch_id, file_path, file_name, detected_type, 
         user_confirmed_type, confidence_score, created_at, updated_at
         FROM import_file_mappings 
         WHERE import_batch_id = ? 
         AND (user_confirmed_type LIKE '%ratings%' OR detected_type LIKE '%ratings%')",
        [batch_id],
        |row| {
            Ok(ImportFileMappingData {
                id: row.get(0)?,
                import_batch_id: row.get(1)?,
                file_path: row.get(2)?,
                file_name: row.get(3)?,
                detected_type: row.get(4)?,
                user_confirmed_type: row.get(5)?,
                confidence_score: row.get(6)?,
                created_at: row.get(7)?,
                updated_at: row.get(8)?,
            })
        },
    )
}

fn clear_existing_fhm_ratings(
    db: &DatabaseConnection,
    batch_id: &str,
) -> DatabaseResult<()> {
    db.execute(
        "DELETE FROM player_fhm_ratings WHERE import_batch_id = ?",
        [batch_id],
    )?;
    Ok(())
}

fn process_ratings_file(
    db: &DatabaseConnection,
    batch_id: &str,
    file_mapping: &ImportFileMappingData,
) -> DatabaseResult<(i32, i32, i32, Vec<String>)> {
    // Get raw CSV data for this file
    let raw_rows = get_raw_rows_for_file(db, &file_mapping.file_path)?;
    
    if raw_rows.is_empty() {
        return Ok((0, 0, 0, Vec::new()));
    }
    
    // Parse CSV headers to identify rating columns
    let rating_columns = identify_rating_columns(&raw_rows[0])?;
    
    let mut total_ratings = 0;
    let mut linked_ratings = 0;
    let mut unlinked_ratings = 0;
    let mut missing_attributes = Vec::new();
    
    // Process each player row
    for row_data in &raw_rows[1..] { // Skip header
        let player_data = parse_row_data(row_data)?;
        
        // Try to link player using different strategies
        let linked_player_id = link_player_to_canonical_identity(db, batch_id, &player_data)?;
        
        // Extract FHM ratings from this row
        let (fhm_ratings, file_missing) = extract_fhm_ratings_with_missing(&player_data, &rating_columns)?;
        missing_attributes.extend(file_missing);
        
        for rating in fhm_ratings {
            if let Some(ref player_id) = linked_player_id {
                // Store linked rating
                store_fhm_rating_with_normalization(db, batch_id, player_id, &rating)?;
                linked_ratings += 1;
            } else {
                // Store unlinked rating with placeholder
                store_unlinked_fhm_rating_with_normalization(db, batch_id, &rating)?;
                unlinked_ratings += 1;
            }
            total_ratings += 1;
        }
    }
    
    Ok((total_ratings, linked_ratings, unlinked_ratings, missing_attributes))
}

fn get_raw_rows_for_file(
    db: &DatabaseConnection,
    file_path: &str,
) -> DatabaseResult<Vec<HashMap<String, String>>> {
    // Get import file ID
    let file_id: String = db.query_row(
        "SELECT id FROM import_files WHERE file_path = ?",
        [file_path],
        |row| Ok(row.get(0)?),
    )?;
    
    // Get raw rows
    let raw_data_rows = db.prepare_and_query(
        "SELECT raw_data FROM raw_import_rows WHERE import_file_id = ? ORDER BY row_number",
        [&file_id],
        |row| {
            let raw_data: String = row.get(0)?;
            Ok(raw_data)
        },
    )?;
    
    // Parse JSON data back to HashMap
    let mut parsed_rows = Vec::new();
    for raw_data in raw_data_rows {
        match serde_json::from_str::<HashMap<String, String>>(&raw_data) {
            Ok(row_data) => parsed_rows.push(row_data),
            Err(e) => return Err(DatabaseError::Validation(
                format!("Failed to parse raw row data: {}", e)
            )),
        }
    }
    
    Ok(parsed_rows)
}

fn identify_rating_columns(header_row: &HashMap<String, String>) -> DatabaseResult<Vec<String>> {
    let mut rating_columns = Vec::new();
    
    // Common FHM rating attribute patterns
    let fhm_attributes = vec![
        "skating", "speed", "acceleration", "agility", "balance", "stamina",
        "passing", "puckhandling", "shooting", "slapshot", "wristshot", "accuracy",
        "offensive_awareness", "defensive_awareness", "checking", "hitting",
        "shot_blocking", "faceoffs", "leadership", "penalty_shot", "fighting",
        "bravery", "determination", "teamplayer", "consistency", "dirty",
        // Goalie attributes
        "reflexes", "positioning", "rebound_control", "puck_handling",
        "low_shots", "high_shots", "breakaway", "mental_toughness"
    ];
    
    for column_name in header_row.keys() {
        let lower_col = column_name.to_lowercase();
        
        // Check if this column matches any known FHM attribute
        for attr in &fhm_attributes {
            if lower_col.contains(attr) || lower_col.replace("_", "").contains(&attr.replace("_", "")) {
                rating_columns.push(column_name.clone());
                break;
            }
        }
        
        // Additional pattern matching
        if lower_col.contains("rating") || lower_col.contains("skill") {
            rating_columns.push(column_name.clone());
        }
    }
    
    Ok(rating_columns)
}

fn parse_row_data(row_data: &HashMap<String, String>) -> DatabaseResult<HashMap<String, String>> {
    Ok(row_data.clone())
}

fn link_player_to_canonical_identity(
    db: &DatabaseConnection,
    batch_id: &str,
    row_data: &HashMap<String, String>,
) -> DatabaseResult<Option<String>> {
    // Strategy 1: Try source row linkage if available
    if let Some(source_row_id) = row_data.get("id").or_else(|| row_data.get("player_id")) {
        if let Ok(player_id) = find_player_by_source_row(db, batch_id, source_row_id) {
            return Ok(Some(player_id));
        }
    }
    
    // Strategy 2: Try canonical key matching
    if let (Some(first_name), Some(last_name)) = (
        row_data.get("first_name").or_else(|| row_data.get("firstname")),
        row_data.get("last_name").or_else(|| row_data.get("lastname"))
    ) {
        let dob = row_data.get("date_of_birth")
            .or_else(|| row_data.get("dob"))
            .or_else(|| row_data.get("birth_date"));
        
        let canonical_key = if let Some(dob) = dob {
            format!("{}_{}_{}",
                first_name.to_lowercase().replace(" ", "_"),
                last_name.to_lowercase().replace(" ", "_"),
                dob
            )
        } else {
            format!("{}_{}",
                first_name.to_lowercase().replace(" ", "_"),
                last_name.to_lowercase().replace(" ", "_")
            )
        };
        
        if let Ok(player_id) = find_player_by_canonical_key(db, &canonical_key) {
            return Ok(Some(player_id));
        }
    }
    
    Ok(None)
}

fn find_player_by_source_row(
    db: &DatabaseConnection,
    batch_id: &str,
    source_row_id: &str,
) -> DatabaseResult<String> {
    db.query_row(
        "SELECT player_id FROM player_import_links 
         WHERE import_batch_id = ? AND source_row_id = ?",
        [batch_id, source_row_id],
        |row| Ok(row.get(0)?),
    )
}

fn find_player_by_canonical_key(
    db: &DatabaseConnection,
    canonical_key: &str,
) -> DatabaseResult<String> {
    db.query_row(
        "SELECT id FROM players WHERE canonical_key = ?",
        [canonical_key],
        |row| Ok(row.get(0)?),
    )
}

fn extract_fhm_ratings(
    row_data: &HashMap<String, String>,
    rating_columns: &[String],
) -> DatabaseResult<Vec<FhmRatingData>> {
    let mut ratings = Vec::new();
    
    let source_row_id = row_data.get("id")
        .or_else(|| row_data.get("player_id"))
        .map(|s| s.clone())
        .unwrap_or_else(|| "unknown".to_string());
    
    let season = row_data.get("season")
        .or_else(|| row_data.get("year"))
        .map(|s| s.to_string());
    
    for column in rating_columns {
        if let Some(value_str) = row_data.get(column) {
            match value_str.parse::<f32>() {
                Ok(raw_value) => {
                    ratings.push(FhmRatingData {
                        player_id: String::new(), // Will be filled by caller
                        source_row_id: source_row_id.clone(),
                        fhm_attribute_name: normalize_attribute_name(column),
                        raw_value,
                        season: season.clone(),
                    });
                }
                Err(_) => {
                    // Skip non-numeric values
                    continue;
                }
            }
        }
    }
    
    Ok(ratings)
}

fn normalize_attribute_name(raw_name: &str) -> String {
    raw_name
        .to_lowercase()
        .trim()
        .replace(" ", "_")
        .replace("-", "_")
        .replace(".", "_")
        .replace("(", "_")
        .replace(")", "_")
        .replace("&", "and")
        .replace("/", "_")
        .replace("__", "_")
        .replace("___", "_")
        .trim_matches('_')
        .to_string()
}

fn store_fhm_rating(
    db: &DatabaseConnection,
    batch_id: &str,
    player_id: &str,
    rating: &FhmRatingData,
) -> DatabaseResult<()> {
    let now = Utc::now().to_rfc3339();
    let rating_id = Uuid::new_v4().to_string();
    
    db.execute(
        "INSERT INTO player_fhm_ratings 
         (id, player_id, import_batch_id, source_row_id, fhm_attribute_name, 
          raw_value, normalized_value, season, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        [
            &rating_id,
            player_id,
            batch_id,
            &rating.source_row_id,
            &rating.fhm_attribute_name,
            &rating.raw_value.to_string(),
            &rating.raw_value.to_string(), // For now, normalized = raw
            &rating.season.as_deref().unwrap_or(""),
            &now,
            &now,
        ],
    )?;
    
    Ok(())
}

fn store_unlinked_fhm_rating(
    db: &DatabaseConnection,
    batch_id: &str,
    rating: &FhmRatingData,
) -> DatabaseResult<()> {
    let now = Utc::now().to_rfc3339();
    let rating_id = Uuid::new_v4().to_string();
    
    db.execute(
        "INSERT INTO player_fhm_ratings 
         (id, player_id, import_batch_id, source_row_id, fhm_attribute_name, 
          raw_value, normalized_value, season, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        [
            &rating_id,
            "unlinked", // Placeholder for unlinked ratings
            batch_id,
            &rating.source_row_id,
            &rating.fhm_attribute_name,
            &rating.raw_value.to_string(),
            &rating.raw_value.to_string(),
            &rating.season.as_deref().unwrap_or(""),
            &now,
            &now,
        ],
    )?;
    
    Ok(())
}

fn extract_fhm_ratings_with_missing(
    row_data: &HashMap<String, String>,
    rating_columns: &[String],
) -> DatabaseResult<(Vec<FhmRatingData>, Vec<String>)> {
    let mut ratings = Vec::new();
    let mut missing_attributes = Vec::new();
    
    let source_row_id = row_data.get("id")
        .or_else(|| row_data.get("player_id"))
        .map(|s| s.clone())
        .unwrap_or_else(|| "unknown".to_string());
    
    let season = row_data.get("season")
        .or_else(|| row_data.get("year"))
        .map(|s| s.to_string());
    
    for column in rating_columns {
        if let Some(value_str) = row_data.get(column) {
            if value_str.trim().is_empty() {
                missing_attributes.push(column.clone());
                continue;
            }
            
            match value_str.parse::<f32>() {
                Ok(raw_value) => {
                    ratings.push(FhmRatingData {
                        player_id: String::new(), // Will be filled by caller
                        source_row_id: source_row_id.clone(),
                        fhm_attribute_name: normalize_attribute_name(column),
                        raw_value,
                        season: season.clone(),
                    });
                }
                Err(_) => {
                    // Log non-numeric values as missing
                    missing_attributes.push(format!("{}_non_numeric", column));
                }
            }
        } else {
            // Column is completely missing from row
            missing_attributes.push(column.clone());
        }
    }
    
    Ok((ratings, missing_attributes))
}

fn store_fhm_rating_with_normalization(
    db: &DatabaseConnection,
    batch_id: &str,
    player_id: &str,
    rating: &FhmRatingData,
) -> DatabaseResult<()> {
    let now = Utc::now().to_rfc3339();
    let rating_id = Uuid::new_v4().to_string();
    let raw_name = extract_original_attribute_name(&rating.fhm_attribute_name);
    
    db.execute(
        "INSERT INTO player_fhm_ratings 
         (id, player_id, import_batch_id, source_row_id, fhm_attribute_name, 
          fhm_attribute_name_raw, fhm_attribute_name_normalized,
          raw_value, normalized_value, season, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        [
            &rating_id,
            player_id,
            batch_id,
            &rating.source_row_id,
            &rating.fhm_attribute_name,
            &raw_name,
            &rating.fhm_attribute_name,
            &rating.raw_value.to_string(),
            &rating.raw_value.to_string(), // For now, normalized = raw
            &rating.season.as_deref().unwrap_or(""),
            &now,
            &now,
        ],
    )?;
    
    Ok(())
}

fn store_unlinked_fhm_rating_with_normalization(
    db: &DatabaseConnection,
    batch_id: &str,
    rating: &FhmRatingData,
) -> DatabaseResult<()> {
    let now = Utc::now().to_rfc3339();
    let rating_id = Uuid::new_v4().to_string();
    let raw_name = extract_original_attribute_name(&rating.fhm_attribute_name);
    
    db.execute(
        "INSERT INTO player_fhm_ratings 
         (id, player_id, import_batch_id, source_row_id, fhm_attribute_name, 
          fhm_attribute_name_raw, fhm_attribute_name_normalized,
          raw_value, normalized_value, season, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        [
            &rating_id,
            "unlinked", // Placeholder for unlinked ratings
            batch_id,
            &rating.source_row_id,
            &rating.fhm_attribute_name,
            &raw_name,
            &rating.fhm_attribute_name,
            &rating.raw_value.to_string(),
            &rating.raw_value.to_string(),
            &rating.season.as_deref().unwrap_or(""),
            &now,
            &now,
        ],
    )?;
    
    Ok(())
}

fn extract_original_attribute_name(normalized_name: &str) -> String {
    // This is a simple heuristic to reverse normalize attribute names
    // In practice, we should store the raw name when we first normalize it
    normalized_name
        .replace("_", " ")
        .replace("and", "&")
        .to_string()
}

fn store_linkage_statistics(
    db: &DatabaseConnection,
    batch_id: &str,
    linked_ratings_count: i32,
    unlinked_ratings_count: i32,
    total_ratings_count: i32,
    linkage_success_percentage: f32,
    processed_files_count: i32,
) -> DatabaseResult<()> {
    let now = Utc::now().to_rfc3339();
    let stats_id = Uuid::new_v4().to_string();
    
    // First, try to update existing record, then insert if not exists
    let updated_rows = db.execute(
        "UPDATE fhm_batch_linkage_stats 
         SET linked_ratings_count = ?, unlinked_ratings_count = ?, total_ratings_count = ?,
             linkage_success_percentage = ?, processed_files_count = ?, updated_at = ?
         WHERE import_batch_id = ?",
        [
            &linked_ratings_count.to_string(),
            &unlinked_ratings_count.to_string(),
            &total_ratings_count.to_string(),
            &linkage_success_percentage.to_string(),
            &processed_files_count.to_string(),
            &now,
            batch_id,
        ],
    )?;
    
    if updated_rows == 0 {
        // Insert new record
        db.execute(
            "INSERT INTO fhm_batch_linkage_stats 
             (id, import_batch_id, linked_ratings_count, unlinked_ratings_count, 
              total_ratings_count, linkage_success_percentage, processed_files_count, 
              created_at, updated_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
            [
                &stats_id,
                batch_id,
                &linked_ratings_count.to_string(),
                &unlinked_ratings_count.to_string(),
                &total_ratings_count.to_string(),
                &linkage_success_percentage.to_string(),
                &processed_files_count.to_string(),
                &now,
                &now,
            ],
        )?;
    }
    
    Ok(())
}