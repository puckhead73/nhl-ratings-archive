use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RatingModel {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub model_type: String, // 'simple', 'advanced'
    pub is_active: bool,
    pub created_by: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RatingModelVersion {
    pub id: String,
    pub rating_model_id: String,
    pub version_number: i32,
    pub version_name: Option<String>,
    pub description: Option<String>,
    pub is_current: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RatingModelOutput {
    pub id: String,
    pub model_version_id: String,
    pub position_group: String, // 'forward', 'defenseman', 'goalie'
    pub archetype: Option<String>, // archetype-specific outputs
    pub ea_attribute_name: String,
    pub min_value: Option<i32>,
    pub max_value: Option<i32>,
    pub rounding_mode: Option<String>,
    pub scaling_method: Option<String>,
    pub formula_expression: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RatingModelInput {
    pub id: String,
    pub model_output_id: String,
    pub fhm_attribute_name: String,
    pub weight: f32,
    pub position_modifier: Option<f32>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RatingModelPositionGroup {
    pub id: String,
    pub model_version_id: String,
    pub position_group: String, // 'forward', 'defenseman', 'goalie'
    pub supports_archetypes: bool,
    pub archetype_detection_method: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OvrFormulaConfig {
    pub id: String,
    pub model_version_id: Option<String>, // null = global formula
    pub position_group: String,
    pub archetype: Option<String>,
    pub formula_type: String, // 'weighted_average', 'threshold_contribution', 'custom_expression'
    pub formula_data: String, // JSON configuration
    pub base_ovr: Option<i32>,
    pub is_global: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RatingModelSummary {
    pub model: RatingModel,
    pub current_version: Option<RatingModelVersion>,
    pub version_count: i32,
    pub position_groups: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RatingModelDetails {
    pub model: RatingModel,
    pub current_version: Option<RatingModelVersion>,
    pub all_versions: Vec<RatingModelVersion>,
    pub position_groups: Vec<RatingModelPositionGroup>,
    pub outputs: Vec<RatingModelOutput>,
    pub inputs: Vec<RatingModelInput>,
    pub ovr_formulas: Vec<OvrFormulaConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateRatingModelRequest {
    pub name: String,
    pub description: Option<String>,
    pub model_type: String,
    pub position_groups: Vec<String>, // which position groups this model supports
    pub supports_archetypes: bool,
    pub created_by: Option<String>,
}

// Supported position groups
pub const POSITION_GROUPS: &[&str] = &["forward", "defenseman", "goalie"];

// Supported forward archetypes
pub const FORWARD_ARCHETYPES: &[&str] = &[
    "playmaker",
    "sniper", 
    "power_forward",
    "two_way_forward",
    "grinder",
    "enforcer"
];

// Supported defenseman archetypes
pub const DEFENSEMAN_ARCHETYPES: &[&str] = &[
    "offensive_defenseman",
    "two_way_defenseman", 
    "defensive_defenseman"
];

// Supported OVR formula types
pub const OVR_FORMULA_TYPES: &[&str] = &[
    "weighted_average",
    "threshold_contribution", 
    "custom_expression"
];

// Supported model types
pub const MODEL_TYPES: &[&str] = &["simple", "advanced"];

// Supported scaling methods
pub const SCALING_METHODS: &[&str] = &["linear", "exponential", "logarithmic"];

// Supported rounding modes
pub const ROUNDING_MODES: &[&str] = &["round", "floor", "ceiling"];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RatingModelResult {
    pub id: String,
    pub player_id: String,
    pub import_batch_id: String,
    pub model_version_id: String,
    pub position_group: String,
    pub archetype: Option<String>,
    pub ea_attribute_name: String,
    pub calculated_value: f32,
    pub final_value: i32,
    pub calculation_method: String,
    pub source_data_hash: Option<String>,
    pub calculation_metadata: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RatingModelExecution {
    pub id: String,
    pub import_batch_id: String,
    pub model_version_id: String,
    pub execution_status: String, // 'running', 'completed', 'failed'
    pub players_processed: i32,
    pub total_players: i32,
    pub attributes_calculated: i32,
    pub errors_count: i32,
    pub execution_time_ms: i32,
    pub error_details: Option<String>,
    pub started_at: String,
    pub completed_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerRatingData {
    pub player_id: String,
    pub position_group: String,
    pub archetype: Option<String>,
    pub fhm_attributes: std::collections::HashMap<String, f32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CalculationResult {
    pub ea_attribute_name: String,
    pub calculated_value: f32,
    pub final_value: i32,
    pub metadata: CalculationMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CalculationMetadata {
    pub inputs_used: Vec<String>,
    pub missing_attributes: Vec<String>,
    pub weights_applied: Vec<f32>,
    pub position_modifier: Option<f32>,
    pub raw_sum: f32,
    pub scaling_applied: String,
    pub capping_applied: Option<(i32, i32)>, // min, max
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchExecutionRequest {
    pub import_batch_id: String,
    pub model_version_id: String,
    pub overwrite_existing: bool,
}