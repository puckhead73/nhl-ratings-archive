use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Import Batch - tracks import operations
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportBatch {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub import_type: String, // "single_season" | "bulk_historical"
    pub status: String,      // "pending" | "processing" | "completed" | "failed"
    pub source_path: String,
    pub created_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
    pub file_count: i32,
    pub row_count: i32,
    pub error_count: i32,
}

/// Import Files - tracks individual files within an import batch
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportFile {
    pub id: Uuid,
    pub import_batch_id: Uuid,
    pub file_name: String,
    pub file_path: String,
    pub file_type: String, // "players" | "teams" | "leagues" | "ratings" | "stats"
    pub file_size: i64,
    pub row_count: i32,
    pub processed_at: Option<DateTime<Utc>>,
    pub status: String, // "pending" | "processed" | "failed"
}

/// Raw Import Rows - preserves exact imported data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RawImportRow {
    pub id: Uuid,
    pub import_file_id: Uuid,
    pub row_number: i32,
    pub raw_data: String, // JSON string of the original CSV row
    pub processed: bool,
    pub created_at: DateTime<Utc>,
}

/// League Categories - user-defined groupings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LeagueCategory {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub color: Option<String>,
    pub sort_order: i32,
    pub created_at: DateTime<Utc>,
}

/// Leagues - normalized league data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct League {
    pub id: Uuid,
    pub category_id: Option<Uuid>,
    pub name: String,
    pub abbreviation: Option<String>,
    pub country: Option<String>,
    pub level: Option<String>, // "Professional" | "Junior" | "Amateur" | etc.
    pub start_year: Option<i32>,
    pub end_year: Option<i32>,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
}

/// Franchises - represents team franchises/organizations
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Franchise {
    pub id: Uuid,
    pub name: String,
    pub city: Option<String>,
    pub founded_year: Option<i32>,
    pub defunct_year: Option<i32>,
    pub is_active: bool,
    pub primary_color: Option<String>,
    pub secondary_color: Option<String>,
    pub created_at: DateTime<Utc>,
}

/// Teams - specific team incarnations within franchises
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Team {
    pub id: Uuid,
    pub franchise_id: Option<Uuid>,
    pub league_id: Uuid,
    pub name: String,
    pub city: String,
    pub abbreviation: Option<String>,
    pub start_year: Option<i32>,
    pub end_year: Option<i32>,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
}

/// Team Seasons - specific team data for a given season
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TeamSeason {
    pub id: Uuid,
    pub team_id: Uuid,
    pub season: String,
    pub name: String,
    pub city: String,
    pub abbreviation: Option<String>,
    pub division: Option<String>,
    pub conference: Option<String>,
    pub created_at: DateTime<Utc>,
}

/// Players - canonical player identities
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Player {
    pub id: Uuid,
    pub canonical_name: String,
    pub first_name: String,
    pub last_name: String,
    pub date_of_birth: Option<chrono::NaiveDate>,
    pub birthplace: Option<String>,
    pub country: Option<String>,
    pub height_inches: Option<i32>,
    pub weight_lbs: Option<i32>,
    pub shoots: Option<String>, // "L" | "R"
    pub catches: Option<String>, // "L" | "R" (for goalies)
    pub canonical_key: String,   // firstname_lastname_dob
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Player Aliases - alternate names/spellings for players
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerAlias {
    pub id: Uuid,
    pub player_id: Uuid,
    pub alias_name: String,
    pub alias_type: String, // "common_name" | "nickname" | "spelling_variant"
    pub source: String,     // "import" | "manual" | "correction"
    pub created_at: DateTime<Utc>,
}

/// Player Seasons - player data for specific seasons
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerSeason {
    pub id: Uuid,
    pub player_id: Uuid,
    pub team_season_id: Option<Uuid>,
    pub season: String,
    pub league_id: Uuid,
    pub team_id: Option<Uuid>,
    pub jersey_number: Option<i32>,
    pub position: Option<String>,
    pub games_played: Option<i32>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Rating Models - configurable rating conversion models
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RatingModel {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub version: i32,
    pub model_type: String, // "simple" | "advanced" | "threshold"
    pub position_group: String, // "forward" | "defense" | "goalie"
    pub is_active: bool,
    pub created_by: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Rating Model Versions - tracks changes to rating models
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RatingModelVersion {
    pub id: Uuid,
    pub rating_model_id: Uuid,
    pub version: i32,
    pub configuration: String, // JSON string of model configuration
    pub change_summary: Option<String>,
    pub created_at: DateTime<Utc>,
}