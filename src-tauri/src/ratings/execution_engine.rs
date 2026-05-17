use chrono::Utc;
use uuid::Uuid;
use std::collections::HashMap;
use serde_json;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use crate::database::{DatabaseConnection, DatabaseResult, DatabaseError};
use super::models::*;

// Execute a rating model for all players in a batch
pub fn run_rating_model_for_batch(
    db: &DatabaseConnection,
    request: &BatchExecutionRequest,
) -> DatabaseResult<RatingModelExecution> {
    let start_time = std::time::Instant::now();
    let now = Utc::now().to_rfc3339();
    let execution_id = Uuid::new_v4().to_string();

    db.begin_transaction()?;

    // Create execution record
    db.execute(
        "INSERT INTO rating_model_executions (id, import_batch_id, model_version_id, execution_status, started_at)
         VALUES (?, ?, ?, 'running', ?)",
        [&execution_id, &request.import_batch_id, &request.model_version_id, &now],
    )?;

    // Get model configuration
    let model_config = get_model_configuration(db, &request.model_version_id)?;
    if model_config.outputs.is_empty() {
        return Err(DatabaseError::Validation(
            "Rating model has no configured outputs".to_string()
        ));
    }

    // Get player data from batch
    let player_data = get_player_rating_data(db, &request.import_batch_id)?;
    let total_players = player_data.len() as i32;

    if total_players == 0 {
        return Err(DatabaseError::Validation(
            "No players found in import batch".to_string()
        ));
    }

    // Clear existing results if overwriting
    if request.overwrite_existing {
        clear_existing_results(db, &request.import_batch_id, &request.model_version_id)?;
    }

    let mut players_processed = 0;
    let mut attributes_calculated = 0;
    let mut errors_count = 0;
    let mut error_details = Vec::new();

    // Process each player
    for player in &player_data {
        match process_player_ratings(db, player, &model_config, &request.import_batch_id) {
            Ok(results) => {
                players_processed += 1;
                attributes_calculated += results.len() as i32;
                
                // Store results for this player
                for result in results {
                    if let Err(e) = store_rating_result(db, &result, &player.player_id, &request.import_batch_id, &request.model_version_id) {
                        errors_count += 1;
                        error_details.push(format!("Player {}: {}", player.player_id, e));
                    }
                }
            }
            Err(e) => {
                errors_count += 1;
                error_details.push(format!("Player {}: {}", player.player_id, e));
            }
        }
    }

    let execution_time_ms = start_time.elapsed().as_millis() as i32;
    let completion_time = Utc::now().to_rfc3339();

    let execution_status = if errors_count == 0 { "completed" } else { "failed" };
    let error_details_json = if error_details.is_empty() {
        None
    } else {
        Some(serde_json::to_string(&error_details).unwrap_or_default())
    };

    let error_details_for_db = error_details_json.as_deref().unwrap_or("");

    // Update execution record
    db.execute(
        "UPDATE rating_model_executions SET 
         execution_status = ?, players_processed = ?, total_players = ?, 
         attributes_calculated = ?, errors_count = ?, execution_time_ms = ?,
         error_details = ?, completed_at = ?
         WHERE id = ?",
        [
            execution_status,
            &players_processed.to_string(),
            &total_players.to_string(),
            &attributes_calculated.to_string(),
            &errors_count.to_string(),
            &execution_time_ms.to_string(),
            error_details_for_db,
            &completion_time,
            &execution_id,
        ],
    )?;

    db.commit_transaction()?;

    Ok(RatingModelExecution {
        id: execution_id,
        import_batch_id: request.import_batch_id.clone(),
        model_version_id: request.model_version_id.clone(),
        execution_status: execution_status.to_string(),
        players_processed,
        total_players,
        attributes_calculated,
        errors_count,
        execution_time_ms,
        error_details: error_details_json,
        started_at: now,
        completed_at: Some(completion_time),
    })
}

#[derive(Debug)]
struct ModelConfiguration {
    outputs: Vec<RatingModelOutput>,
    inputs: Vec<RatingModelInput>,
    position_groups: Vec<RatingModelPositionGroup>,
}

// Get model configuration including outputs and inputs
fn get_model_configuration(
    db: &DatabaseConnection,
    model_version_id: &str,
) -> DatabaseResult<ModelConfiguration> {
    // Get outputs
    let outputs = db.prepare_and_query(
        "SELECT id, model_version_id, position_group, archetype, ea_attribute_name, min_value, max_value, rounding_mode, scaling_method, formula_expression, created_at, updated_at
         FROM rating_model_outputs WHERE model_version_id = ?",
        [model_version_id],
        |row| {
            Ok(RatingModelOutput {
                id: row.get(0)?,
                model_version_id: row.get(1)?,
                position_group: row.get(2)?,
                archetype: row.get(3)?,
                ea_attribute_name: row.get(4)?,
                min_value: row.get(5)?,
                max_value: row.get(6)?,
                rounding_mode: row.get(7)?,
                scaling_method: row.get(8)?,
                formula_expression: row.get(9)?,
                created_at: row.get(10)?,
                updated_at: row.get(11)?,
            })
        },
    )?;

    // Get inputs for all outputs
    let inputs = db.prepare_and_query(
        "SELECT rmi.id, rmi.model_output_id, rmi.fhm_attribute_name, rmi.weight, rmi.position_modifier, rmi.created_at, rmi.updated_at
         FROM rating_model_inputs rmi
         INNER JOIN rating_model_outputs rmo ON rmi.model_output_id = rmo.id
         WHERE rmo.model_version_id = ?",
        [model_version_id],
        |row| {
            Ok(RatingModelInput {
                id: row.get(0)?,
                model_output_id: row.get(1)?,
                fhm_attribute_name: row.get(2)?,
                weight: row.get(3)?,
                position_modifier: row.get(4)?,
                created_at: row.get(5)?,
                updated_at: row.get(6)?,
            })
        },
    )?;

    // Get position groups
    let position_groups = db.prepare_and_query(
        "SELECT id, model_version_id, position_group, supports_archetypes, archetype_detection_method, created_at, updated_at
         FROM rating_model_position_groups WHERE model_version_id = ?",
        [model_version_id],
        |row| {
            Ok(RatingModelPositionGroup {
                id: row.get(0)?,
                model_version_id: row.get(1)?,
                position_group: row.get(2)?,
                supports_archetypes: row.get(3)?,
                archetype_detection_method: row.get(4)?,
                created_at: row.get(5)?,
                updated_at: row.get(6)?,
            })
        },
    )?;

    Ok(ModelConfiguration {
        outputs,
        inputs,
        position_groups,
    })
}

// Get player rating data from an import batch
fn get_player_rating_data(
    db: &DatabaseConnection,
    import_batch_id: &str,
) -> DatabaseResult<Vec<PlayerRatingData>> {
    // Get all players from the batch that have FHM ratings data
    let players = db.prepare_and_query(
        "SELECT DISTINCT p.id, p.first_name, p.last_name 
         FROM players p 
         INNER JOIN player_fhm_ratings pfr ON p.id = pfr.player_id
         WHERE pfr.import_batch_id = ? AND pfr.player_id != 'unlinked'",
        [import_batch_id],
        |row| {
            Ok((
                row.get::<usize, String>(0)?,
                row.get::<usize, String>(1)?,
                row.get::<usize, String>(2)?
            ))
        },
    )?;

    let mut player_data = Vec::new();

    for (player_id, first_name, last_name) in players {
        // Get FHM ratings for this player from the normalized ratings table
        let fhm_attributes = get_fhm_attributes_for_player(db, import_batch_id, &player_id)?;
        
        if fhm_attributes.is_empty() {
            continue; // Skip players with no ratings data
        }

        // Detect position group from FHM attributes
        let position_group = detect_position_group(&fhm_attributes, &first_name, &last_name);
        
        // TODO: Implement archetype detection
        let archetype = None; // Placeholder for now

        player_data.push(PlayerRatingData {
            player_id,
            position_group,
            archetype,
            fhm_attributes,
        });
    }

    Ok(player_data)
}

// Get FHM attributes for a specific player from normalized ratings
fn get_fhm_attributes_for_player(
    db: &DatabaseConnection,
    import_batch_id: &str,
    player_id: &str,
) -> DatabaseResult<HashMap<String, f32>> {
    let ratings = db.prepare_and_query(
        "SELECT fhm_attribute_name, COALESCE(normalized_value, raw_value) as value
         FROM player_fhm_ratings 
         WHERE import_batch_id = ? AND player_id = ?",
        [import_batch_id, player_id],
        |row| {
            Ok((
                row.get::<usize, String>(0)?,
                row.get::<usize, f32>(1)?
            ))
        },
    )?;

    let mut attributes = HashMap::new();
    for (attr_name, value) in ratings {
        attributes.insert(attr_name, value);
    }

    Ok(attributes)
}

// Detect position group from FHM attributes and player info
fn detect_position_group(fhm_attributes: &HashMap<String, f32>, _first_name: &str, _last_name: &str) -> String {
    // Check for goalie-specific attributes
    let goalie_attributes = [
        "reflexes", "positioning", "rebound_control", "puck_handling",
        "low_shots", "high_shots", "breakaway", "mental_toughness"
    ];
    
    for goalie_attr in &goalie_attributes {
        if fhm_attributes.contains_key(*goalie_attr) {
            return "goalie".to_string();
        }
    }
    
    // Check for defenseman indicators (higher defensive stats)
    let defensive_value = fhm_attributes.get("defensive_awareness").unwrap_or(&50.0) +
                          fhm_attributes.get("shot_blocking").unwrap_or(&50.0) +
                          fhm_attributes.get("checking").unwrap_or(&50.0);
    
    let offensive_value = fhm_attributes.get("offensive_awareness").unwrap_or(&50.0) +
                          fhm_attributes.get("shooting").unwrap_or(&50.0) +
                          fhm_attributes.get("passing").unwrap_or(&50.0);
    
    // If defensive stats are significantly higher, likely a defenseman
    if defensive_value > offensive_value + 30.0 {
        return "defenseman".to_string();
    }
    
    // Default to forward for skaters
    "forward".to_string()
}

// Process ratings for a single player
fn process_player_ratings(
    _db: &DatabaseConnection,
    player: &PlayerRatingData,
    model_config: &ModelConfiguration,
    _import_batch_id: &str,
) -> DatabaseResult<Vec<CalculationResult>> {
    let mut results = Vec::new();

    // Find applicable outputs for this player's position
    for output in &model_config.outputs {
        if output.position_group != player.position_group {
            continue;
        }

        // Check archetype match if specified
        if let Some(ref output_archetype) = output.archetype {
            if player.archetype.as_ref() != Some(output_archetype) {
                continue;
            }
        }

        // Find inputs for this output
        let output_inputs: Vec<&RatingModelInput> = model_config
            .inputs
            .iter()
            .filter(|input| input.model_output_id == output.id)
            .collect();

        if output_inputs.is_empty() {
            continue;
        }

        // Calculate weighted sum
        let calculation = calculate_weighted_attribute(player, output, &output_inputs)?;
        results.push(calculation);
    }

    Ok(results)
}

// Calculate a single EA attribute using weighted inputs
fn calculate_weighted_attribute(
    player: &PlayerRatingData,
    output: &RatingModelOutput,
    inputs: &[&RatingModelInput],
) -> DatabaseResult<CalculationResult> {
    let mut weighted_sum = 0.0;
    let mut total_weight = 0.0;
    let mut inputs_used = Vec::new();
    let mut missing_attributes = Vec::new();
    let mut weights_applied = Vec::new();

    for input in inputs {
        if let Some(&fhm_value) = player.fhm_attributes.get(&input.fhm_attribute_name) {
            let effective_weight = input.weight * input.position_modifier.unwrap_or(1.0);
            weighted_sum += fhm_value * effective_weight;
            total_weight += effective_weight;
            
            inputs_used.push(input.fhm_attribute_name.clone());
            weights_applied.push(effective_weight);
        } else {
            // Track missing attributes
            missing_attributes.push(input.fhm_attribute_name.clone());
        }
    }

    if total_weight == 0.0 {
        return Err(DatabaseError::Validation(format!(
            "No valid inputs found for EA attribute: {} (missing: {:?})",
            output.ea_attribute_name,
            missing_attributes
        )));
    }

    // Calculate average
    let raw_sum = weighted_sum / total_weight;

    // Apply scaling (linear only for now)
    let scaled_value = match output.scaling_method.as_deref().unwrap_or("linear") {
        "linear" => raw_sum,
        _ => raw_sum, // TODO: Implement other scaling methods
    };

    // Apply min/max capping
    let min_val = output.min_value.unwrap_or(40) as f32;
    let max_val = output.max_value.unwrap_or(99) as f32;
    let capped_value = scaled_value.clamp(min_val, max_val);

    // Apply rounding
    let final_value = match output.rounding_mode.as_deref().unwrap_or("round") {
        "round" => capped_value.round() as i32,
        "floor" => capped_value.floor() as i32,
        "ceiling" => capped_value.ceil() as i32,
        _ => capped_value.round() as i32,
    };

    let metadata = CalculationMetadata {
        inputs_used,
        missing_attributes,
        weights_applied,
        position_modifier: None, // Placeholder
        raw_sum,
        scaling_applied: output.scaling_method.clone().unwrap_or_else(|| "linear".to_string()),
        capping_applied: Some((min_val as i32, max_val as i32)),
    };

    Ok(CalculationResult {
        ea_attribute_name: output.ea_attribute_name.clone(),
        calculated_value: capped_value,
        final_value,
        metadata,
    })
}

// Store a rating calculation result
fn store_rating_result(
    db: &DatabaseConnection,
    result: &CalculationResult,
    player_id: &str,
    import_batch_id: &str,
    model_version_id: &str,
) -> DatabaseResult<()> {
    let now = Utc::now().to_rfc3339();
    let result_id = Uuid::new_v4().to_string();
    let metadata_json = serde_json::to_string(&result.metadata).unwrap_or_default();

    // Get position group from the player data
    let position_group = get_player_position_group(db, player_id, import_batch_id)?;
    
    // Get FHM attributes for this player to create source data hash
    let fhm_attributes = get_fhm_attributes_for_player(db, import_batch_id, player_id)?;
    let source_data_hash = calculate_source_data_hash(&fhm_attributes, &result.metadata.inputs_used);

    db.execute(
        "INSERT OR REPLACE INTO rating_model_results 
         (id, player_id, import_batch_id, model_version_id, position_group, 
          ea_attribute_name, calculated_value, final_value, calculation_method, 
          source_data_hash, calculation_metadata, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, 'weighted', ?, ?, ?, ?)",
        [
            &result_id,
            player_id,
            import_batch_id,
            model_version_id,
            &position_group,
            &result.ea_attribute_name,
            &result.calculated_value.to_string(),
            &result.final_value.to_string(),
            &source_data_hash,
            &metadata_json,
            &now,
            &now,
        ],
    )?;

    Ok(())
}

// Get position group for a player (helper function)
fn get_player_position_group(
    db: &DatabaseConnection,
    player_id: &str,
    import_batch_id: &str,
) -> DatabaseResult<String> {
    // Try to get position from player data, fallback to detecting from FHM ratings
    let fhm_attributes = get_fhm_attributes_for_player(db, import_batch_id, player_id)?;
    
    if fhm_attributes.is_empty() {
        return Ok("forward".to_string()); // Default fallback
    }
    
    let player_name = db.query_row(
        "SELECT first_name, last_name FROM players WHERE id = ?",
        [player_id],
        |row| {
            Ok((
                row.get::<usize, String>(0)?,
                row.get::<usize, String>(1)?
            ))
        },
    ).unwrap_or(("Unknown".to_string(), "Player".to_string()));
    
    Ok(detect_position_group(&fhm_attributes, &player_name.0, &player_name.1))
}

// Clear existing results for overwrite
fn clear_existing_results(
    db: &DatabaseConnection,
    import_batch_id: &str,
    model_version_id: &str,
) -> DatabaseResult<()> {
    db.execute(
        "DELETE FROM rating_model_results 
         WHERE import_batch_id = ? AND model_version_id = ?",
        [import_batch_id, model_version_id],
    )?;

    Ok(())
}

// Calculate deterministic hash of source FHM data used in calculation
fn calculate_source_data_hash(fhm_attributes: &HashMap<String, f32>, inputs_used: &[String]) -> String {
    let mut hasher = DefaultHasher::new();
    
    // Create a sorted vector of (attribute_name, value) pairs for deterministic hashing
    let mut sorted_inputs: Vec<(String, String)> = inputs_used
        .iter()
        .filter_map(|attr_name| {
            fhm_attributes.get(attr_name).map(|value| {
                (attr_name.clone(), format!("{:.6}", value)) // Use 6 decimal places for consistency
            })
        })
        .collect();
    
    // Sort by attribute name for deterministic ordering
    sorted_inputs.sort_by(|a, b| a.0.cmp(&b.0));
    
    // Hash the sorted inputs
    for (attr_name, value) in sorted_inputs {
        attr_name.hash(&mut hasher);
        value.hash(&mut hasher);
    }
    
    // Return hex representation of hash
    format!("{:x}", hasher.finish())
}