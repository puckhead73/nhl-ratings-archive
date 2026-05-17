use std::path::{Path, PathBuf};
use std::fs;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum FhmFileType {
    PlayersMaster,
    Ratings,
    Teams,
    Leagues,
    PlayerStats,
    TeamStats,
    Draft,
    Contracts,
    Awards,
    Unknown,
}

impl FhmFileType {
    fn as_str(&self) -> &'static str {
        match self {
            FhmFileType::PlayersMaster => "players_master",
            FhmFileType::Ratings => "ratings",
            FhmFileType::Teams => "teams",
            FhmFileType::Leagues => "leagues",
            FhmFileType::PlayerStats => "player_stats",
            FhmFileType::TeamStats => "team_stats",
            FhmFileType::Draft => "draft",
            FhmFileType::Contracts => "contracts",
            FhmFileType::Awards => "awards",
            FhmFileType::Unknown => "unknown",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetectedFile {
    pub file_path: PathBuf,
    pub file_name: String,
    pub detected_type: FhmFileType,
    pub confidence_score: f32,
    pub file_size: u64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct FhmDetectionResult {
    pub players_master: Vec<DetectedFile>,
    pub ratings: Vec<DetectedFile>,
    pub teams: Vec<DetectedFile>,
    pub leagues: Vec<DetectedFile>,
    pub player_stats: Vec<DetectedFile>,
    pub team_stats: Vec<DetectedFile>,
    pub draft: Vec<DetectedFile>,
    pub contracts: Vec<DetectedFile>,
    pub awards: Vec<DetectedFile>,
    pub unknown: Vec<DetectedFile>,
    pub total_csv_files: usize,
}

pub struct FhmDetector {
    // Exact filename mappings for FHM exports
    filename_mappings: std::collections::HashMap<String, FhmFileType>,
}

impl Default for FhmDetector {
    fn default() -> Self {
        let mut filename_mappings = std::collections::HashMap::new();
        
        // Exact filename mappings as specified
        filename_mappings.insert("player_master.csv".to_string(), FhmFileType::PlayersMaster);
        filename_mappings.insert("player_ratings.csv".to_string(), FhmFileType::Ratings);
        filename_mappings.insert("teams.csv".to_string(), FhmFileType::Teams);
        filename_mappings.insert("league_data.csv".to_string(), FhmFileType::Leagues);
        filename_mappings.insert("conferences.csv".to_string(), FhmFileType::Leagues);
        filename_mappings.insert("divisions.csv".to_string(), FhmFileType::Leagues);
        filename_mappings.insert("player_stats.csv".to_string(), FhmFileType::PlayerStats);
        filename_mappings.insert("player_skater_career_stats_po.csv".to_string(), FhmFileType::PlayerStats);
        filename_mappings.insert("player_skater_career_stats_rs.csv".to_string(), FhmFileType::PlayerStats);
        filename_mappings.insert("player_goalie_career_stats_po.csv".to_string(), FhmFileType::PlayerStats);
        filename_mappings.insert("player_goalie_career_stats_rs.csv".to_string(), FhmFileType::PlayerStats);
        filename_mappings.insert("player_skater_retired_career_stats_po.csv".to_string(), FhmFileType::PlayerStats);
        filename_mappings.insert("player_skater_retired_career_stats_rs.csv".to_string(), FhmFileType::PlayerStats);
        filename_mappings.insert("player_goalie_retired_career_stats_po.csv".to_string(), FhmFileType::PlayerStats);
        filename_mappings.insert("player_goalie_retired_career_stats_rs.csv".to_string(), FhmFileType::PlayerStats);
        filename_mappings.insert("draft_class.csv".to_string(), FhmFileType::Draft);
        filename_mappings.insert("draft_info.csv".to_string(), FhmFileType::Draft);
        filename_mappings.insert("player_rights.csv".to_string(), FhmFileType::Contracts);
        filename_mappings.insert("contracts.csv".to_string(), FhmFileType::Contracts);
        filename_mappings.insert("contract.csv".to_string(), FhmFileType::Contracts);
        filename_mappings.insert("team_data.csv".to_string(), FhmFileType::Teams);
        filename_mappings.insert("team_lines.csv".to_string(), FhmFileType::Teams);
        filename_mappings.insert("team_stats.csv".to_string(), FhmFileType::TeamStats);
        filename_mappings.insert("league_awards.csv".to_string(), FhmFileType::Awards);
        
        Self {
            filename_mappings,
        }
    }
}

impl FhmDetector {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn detect_folder(&self, folder_path: &Path) -> Result<FhmDetectionResult, String> {
        if !folder_path.is_dir() {
            return Err("Path is not a directory".to_string());
        }

        let mut detected_files = Vec::new();
        
        // Recursively scan for CSV files
        self.scan_directory(folder_path, &mut detected_files)?;
        
        // Classify files by type
        let mut result = FhmDetectionResult {
            players_master: Vec::new(),
            ratings: Vec::new(),
            teams: Vec::new(),
            leagues: Vec::new(),
            player_stats: Vec::new(),
            team_stats: Vec::new(),
            draft: Vec::new(),
            contracts: Vec::new(),
            awards: Vec::new(),
            unknown: Vec::new(),
            total_csv_files: detected_files.len(),
        };

        for file in detected_files {
            match file.detected_type {
                FhmFileType::PlayersMaster => result.players_master.push(file),
                FhmFileType::Ratings => result.ratings.push(file),
                FhmFileType::Teams => result.teams.push(file),
                FhmFileType::Leagues => result.leagues.push(file),
                FhmFileType::PlayerStats => result.player_stats.push(file),
                FhmFileType::TeamStats => result.team_stats.push(file),
                FhmFileType::Draft => result.draft.push(file),
                FhmFileType::Contracts => result.contracts.push(file),
                FhmFileType::Awards => result.awards.push(file),
                FhmFileType::Unknown => result.unknown.push(file),
            }
        }

        // No need to sort by confidence since we have exact matches (1.0) or unknown (0.0)

        Ok(result)
    }

    fn scan_directory(&self, dir: &Path, files: &mut Vec<DetectedFile>) -> Result<(), String> {
        let entries = fs::read_dir(dir).map_err(|e| format!("Failed to read directory: {}", e))?;

        for entry in entries {
            let entry = entry.map_err(|e| format!("Failed to read directory entry: {}", e))?;
            let path = entry.path();

            if path.is_dir() {
                // Recursively scan subdirectories
                self.scan_directory(&path, files)?;
            } else if path.extension().and_then(|s| s.to_str()) == Some("csv") {
                // Detect CSV file type
                if let Some(detected_file) = self.detect_file_type(&path)? {
                    files.push(detected_file);
                }
            }
        }

        Ok(())
    }

    fn detect_file_type(&self, file_path: &Path) -> Result<Option<DetectedFile>, String> {
        let file_name = file_path
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or("Invalid file name")?;

        let file_size = fs::metadata(file_path)
            .map_err(|e| format!("Failed to get file metadata: {}", e))?
            .len();

        // Exact filename matching (case-insensitive)
        let lower_filename = file_name.to_lowercase();
        
        let (detected_type, confidence_score) = if let Some(&ref file_type) = self.filename_mappings.get(&lower_filename) {
            (file_type.clone(), 1.0)  // Exact match = 1.0 confidence
        } else {
            (FhmFileType::Unknown, 0.0)  // Unknown = 0.0 confidence
        };

        Ok(Some(DetectedFile {
            file_path: file_path.to_path_buf(),
            file_name: file_name.to_string(),
            detected_type,
            confidence_score,
            file_size,
        }))
    }

}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn test_exact_filename_matching() {
        let detector = FhmDetector::new();
        
        // Test exact filename matches (case insensitive)
        assert!(detector.filename_mappings.get("player_master.csv").is_some());
        assert!(detector.filename_mappings.get("player_ratings.csv").is_some());
        assert!(detector.filename_mappings.get("teams.csv").is_some());
        assert!(detector.filename_mappings.get("league_data.csv").is_some());
        assert!(detector.filename_mappings.get("draft_class.csv").is_some());
        assert!(detector.filename_mappings.get("contracts.csv").is_some());
    }

    #[test]
    fn test_file_type_detection() {
        let detector = FhmDetector::new();
        
        // Test known exact matches return 1.0 confidence
        let temp_path = Path::new("player_master.csv");
        if let Ok(Some(detected)) = detector.detect_file_type(temp_path) {
            assert!(matches!(detected.detected_type, FhmFileType::PlayersMaster));
            assert_eq!(detected.confidence_score, 1.0);
        }
        
        // Test unknown files return 0.0 confidence
        let temp_path = Path::new("unknown_file.csv");
        if let Ok(Some(detected)) = detector.detect_file_type(temp_path) {
            assert!(matches!(detected.detected_type, FhmFileType::Unknown));
            assert_eq!(detected.confidence_score, 0.0);
        }
    }

    #[test]
    fn test_new_file_types() {
        let detector = FhmDetector::new();
        
        // Test draft files
        assert!(matches!(detector.filename_mappings.get("draft_class.csv"), Some(FhmFileType::Draft)));
        assert!(matches!(detector.filename_mappings.get("draft_info.csv"), Some(FhmFileType::Draft)));
        
        // Test contract files
        assert!(matches!(detector.filename_mappings.get("contracts.csv"), Some(FhmFileType::Contracts)));
        assert!(matches!(detector.filename_mappings.get("contract.csv"), Some(FhmFileType::Contracts)));
        assert!(matches!(detector.filename_mappings.get("player_rights.csv"), Some(FhmFileType::Contracts)));
        
        // Test awards
        assert!(matches!(detector.filename_mappings.get("league_awards.csv"), Some(FhmFileType::Awards)));
        
        // Test team stats
        assert!(matches!(detector.filename_mappings.get("team_stats.csv"), Some(FhmFileType::TeamStats)));
    }
}