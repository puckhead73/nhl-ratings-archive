use chrono::Utc;
use uuid::Uuid;

use crate::database::{DatabaseConnection, DatabaseResult, DatabaseError};
use super::models::*;

// Create a new rating model
pub fn create_rating_model(
    db: &DatabaseConnection,
    request: &CreateRatingModelRequest,
) -> DatabaseResult<String> {
    db.begin_transaction()?;

    let now = Utc::now().to_rfc3339();
    let model_id = Uuid::new_v4().to_string();
    let version_id = Uuid::new_v4().to_string();

    // Validate position groups
    for position_group in &request.position_groups {
        if !POSITION_GROUPS.contains(&position_group.as_str()) {
            return Err(DatabaseError::Validation(format!(
                "Invalid position group: {}. Must be one of: {:?}",
                position_group, POSITION_GROUPS
            )));
        }
    }

    // Validate model type
    if !MODEL_TYPES.contains(&request.model_type.as_str()) {
        return Err(DatabaseError::Validation(format!(
            "Invalid model type: {}. Must be one of: {:?}",
            request.model_type, MODEL_TYPES
        )));
    }

    // Create the rating model
    db.execute(
        "INSERT INTO rating_models (id, name, description, model_type, created_by, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, ?)",
        [
            &model_id,
            &request.name,
            request.description.as_deref().unwrap_or(""),
            &request.model_type,
            request.created_by.as_deref().unwrap_or(""),
            &now,
            &now,
        ],
    )?;

    // Create the initial version
    db.execute(
        "INSERT INTO rating_model_versions (id, rating_model_id, version_number, version_name, is_current, created_at, updated_at)
         VALUES (?, ?, 1, 'Initial Version', TRUE, ?, ?)",
        [&version_id, &model_id, &now, &now],
    )?;

    // Create position group configurations
    for position_group in &request.position_groups {
        let position_group_id = Uuid::new_v4().to_string();
        
        db.execute(
            "INSERT INTO rating_model_position_groups (id, model_version_id, position_group, supports_archetypes, created_at, updated_at)
             VALUES (?, ?, ?, ?, ?, ?)",
            [
                &position_group_id,
                &version_id,
                position_group,
                &request.supports_archetypes.to_string(),
                &now,
                &now,
            ],
        )?;
    }

    db.commit_transaction()?;
    Ok(model_id)
}

// Get all rating models with summary information
pub fn get_rating_models(db: &DatabaseConnection) -> DatabaseResult<Vec<RatingModelSummary>> {
    let models = db.prepare_and_query(
        "SELECT id, name, description, model_type, is_active, created_by, created_at, updated_at
         FROM rating_models WHERE is_active = TRUE ORDER BY name",
        [],
        |row| {
            Ok(RatingModel {
                id: row.get(0)?,
                name: row.get(1)?,
                description: row.get(2)?,
                model_type: row.get(3)?,
                is_active: row.get(4)?,
                created_by: row.get(5)?,
                created_at: row.get(6)?,
                updated_at: row.get(7)?,
            })
        },
    )?;

    let mut summaries = Vec::new();
    
    for model in models {
        // Get current version
        let current_version = db.query_row(
            "SELECT id, rating_model_id, version_number, version_name, description, is_current, created_at, updated_at
             FROM rating_model_versions WHERE rating_model_id = ? AND is_current = TRUE",
            [&model.id],
            |row| {
                Ok(RatingModelVersion {
                    id: row.get(0)?,
                    rating_model_id: row.get(1)?,
                    version_number: row.get(2)?,
                    version_name: row.get(3)?,
                    description: row.get(4)?,
                    is_current: row.get(5)?,
                    created_at: row.get(6)?,
                    updated_at: row.get(7)?,
                })
            },
        ).ok();

        // Get version count
        let version_count = db.count(
            "SELECT COUNT(*) FROM rating_model_versions WHERE rating_model_id = ?",
            [&model.id],
        )?;

        // Get position groups
        let position_groups = if let Some(ref version) = current_version {
            db.prepare_and_query(
                "SELECT position_group FROM rating_model_position_groups WHERE model_version_id = ?",
                [&version.id],
                |row| Ok(row.get::<usize, String>(0)?),
            )?
        } else {
            Vec::new()
        };

        summaries.push(RatingModelSummary {
            model,
            current_version,
            version_count: version_count as i32,
            position_groups,
        });
    }

    Ok(summaries)
}

// Get detailed information about a specific rating model
pub fn get_rating_model_details(
    db: &DatabaseConnection,
    model_id: &str,
) -> DatabaseResult<RatingModelDetails> {
    // Get the model
    let model = db.query_row(
        "SELECT id, name, description, model_type, is_active, created_by, created_at, updated_at
         FROM rating_models WHERE id = ?",
        [model_id],
        |row| {
            Ok(RatingModel {
                id: row.get(0)?,
                name: row.get(1)?,
                description: row.get(2)?,
                model_type: row.get(3)?,
                is_active: row.get(4)?,
                created_by: row.get(5)?,
                created_at: row.get(6)?,
                updated_at: row.get(7)?,
            })
        },
    )?;

    // Get current version
    let current_version = db.query_row(
        "SELECT id, rating_model_id, version_number, version_name, description, is_current, created_at, updated_at
         FROM rating_model_versions WHERE rating_model_id = ? AND is_current = TRUE",
        [model_id],
        |row| {
            Ok(RatingModelVersion {
                id: row.get(0)?,
                rating_model_id: row.get(1)?,
                version_number: row.get(2)?,
                version_name: row.get(3)?,
                description: row.get(4)?,
                is_current: row.get(5)?,
                created_at: row.get(6)?,
                updated_at: row.get(7)?,
            })
        },
    ).ok();

    // Get all versions
    let all_versions = db.prepare_and_query(
        "SELECT id, rating_model_id, version_number, version_name, description, is_current, created_at, updated_at
         FROM rating_model_versions WHERE rating_model_id = ? ORDER BY version_number DESC",
        [model_id],
        |row| {
            Ok(RatingModelVersion {
                id: row.get(0)?,
                rating_model_id: row.get(1)?,
                version_number: row.get(2)?,
                version_name: row.get(3)?,
                description: row.get(4)?,
                is_current: row.get(5)?,
                created_at: row.get(6)?,
                updated_at: row.get(7)?,
            })
        },
    )?;

    // Get position groups, outputs, inputs, and OVR formulas for current version
    let (position_groups, outputs, inputs, ovr_formulas) = if let Some(ref version) = current_version {
        let position_groups = db.prepare_and_query(
            "SELECT id, model_version_id, position_group, supports_archetypes, archetype_detection_method, created_at, updated_at
             FROM rating_model_position_groups WHERE model_version_id = ?",
            [&version.id],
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

        let outputs = db.prepare_and_query(
            "SELECT id, model_version_id, position_group, archetype, ea_attribute_name, min_value, max_value, rounding_mode, scaling_method, formula_expression, created_at, updated_at
             FROM rating_model_outputs WHERE model_version_id = ?",
            [&version.id],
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

        let inputs = db.prepare_and_query(
            "SELECT rmi.id, rmi.model_output_id, rmi.fhm_attribute_name, rmi.weight, rmi.position_modifier, rmi.created_at, rmi.updated_at
             FROM rating_model_inputs rmi
             INNER JOIN rating_model_outputs rmo ON rmi.model_output_id = rmo.id
             WHERE rmo.model_version_id = ?",
            [&version.id],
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

        let ovr_formulas = db.prepare_and_query(
            "SELECT id, model_version_id, position_group, archetype, formula_type, formula_data, base_ovr, is_global, created_at, updated_at
             FROM ovr_formula_configs WHERE model_version_id = ?",
            [&version.id],
            |row| {
                Ok(OvrFormulaConfig {
                    id: row.get(0)?,
                    model_version_id: row.get(1)?,
                    position_group: row.get(2)?,
                    archetype: row.get(3)?,
                    formula_type: row.get(4)?,
                    formula_data: row.get(5)?,
                    base_ovr: row.get(6)?,
                    is_global: row.get(7)?,
                    created_at: row.get(8)?,
                    updated_at: row.get(9)?,
                })
            },
        )?;

        (position_groups, outputs, inputs, ovr_formulas)
    } else {
        (Vec::new(), Vec::new(), Vec::new(), Vec::new())
    };

    Ok(RatingModelDetails {
        model,
        current_version,
        all_versions,
        position_groups,
        outputs,
        inputs,
        ovr_formulas,
    })
}

// Delete a rating model (soft delete)
pub fn delete_rating_model(
    db: &DatabaseConnection,
    model_id: &str,
) -> DatabaseResult<()> {
    let now = Utc::now().to_rfc3339();
    
    db.execute(
        "UPDATE rating_models SET is_active = FALSE, updated_at = ? WHERE id = ?",
        [&now, model_id],
    )?;
    
    Ok(())
}