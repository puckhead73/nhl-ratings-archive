import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import "./App.css";

interface ImportSummary {
  batch_id: string;
  file_id: string;
  filename: string;
  row_count: number;
  error_count: number;
  warnings: string[];
}

interface DetectedFile {
  file_path: string;
  file_name: string;
  detected_type: string;
  confidence_score: number;
  file_size: number;
}

interface FhmDetectionResult {
  players_master: DetectedFile[];
  ratings: DetectedFile[];
  teams: DetectedFile[];
  leagues: DetectedFile[];
  player_stats: DetectedFile[];
  team_stats: DetectedFile[];
  draft: DetectedFile[];
  contracts: DetectedFile[];
  awards: DetectedFile[];
  unknown: DetectedFile[];
  total_csv_files: number;
}

interface FhmDetectionPersistResult {
  batch_id: string;
  total_files: number;
  mappings_created: number;
}

interface ImportFileMappingData {
  id: string;
  import_batch_id: string;
  file_path: string;
  file_name: string;
  detected_type: string;
  user_confirmed_type: string | null;
  confidence_score: number;
  created_at: string;
  updated_at: string;
}

interface ImportBatchInfo {
  batch_id: string;
  name: string;
  source_path: string;
  import_type: string;
  status: string;
  created_at: string;
  file_count: number;
  row_count: number;
  mapping_count: number;
}

function App() {
  const [dbStatus, setDbStatus] = useState<string>("Not initialized");
  const [isInitializing, setIsInitializing] = useState(false);
  const [healthCheckResult, setHealthCheckResult] = useState<string>("");
  
  // CSV Import state
  const [selectedFile, setSelectedFile] = useState<string>("");
  const [isImporting, setIsImporting] = useState(false);
  const [importResult, setImportResult] = useState<ImportSummary | null>(null);
  const [importError, setImportError] = useState<string>("");

  // FHM Detection state
  const [selectedFolder, setSelectedFolder] = useState<string>("");
  const [isDetecting, setIsDetecting] = useState(false);
  const [detectionResult, setDetectionResult] = useState<FhmDetectionResult | null>(null);
  const [detectionError, setDetectionError] = useState<string>("");
  
  // FHM Persistence state
  const [isSaving, setIsSaving] = useState(false);
  const [persistResult, setPersistResult] = useState<FhmDetectionPersistResult | null>(null);
  const [savedMappings, setSavedMappings] = useState<ImportFileMappingData[]>([]);
  const [isLoadingMappings, setIsLoadingMappings] = useState(false);

  // Developer Pipeline state
  const [pipelineBatchId, setPipelineBatchId] = useState<string>("");
  const [pipelineResult, setPipelineResult] = useState<any>(null);
  const [pipelineError, setPipelineError] = useState<string>("");
  const [isRunningPipeline, setIsRunningPipeline] = useState(false);

  // Import Raw Rows state
  const [isImportingRawRows, setIsImportingRawRows] = useState(false);

  // Debug state
  const [debugReport, setDebugReport] = useState<string>("");

  // Batch Lookup state
  const [recentBatches, setRecentBatches] = useState<ImportBatchInfo[]>([]);
  const [isLoadingBatches, setIsLoadingBatches] = useState(false);
  const [batchError, setBatchError] = useState<string>("");

  const initializeDatabase = async () => {
    setIsInitializing(true);
    try {
      const result = await invoke<string>("initialize_app_database");
      setDbStatus("Initialized: " + result);
    } catch (error) {
      setDbStatus("Error: " + String(error));
    } finally {
      setIsInitializing(false);
    }
  };

  const runHealthCheck = async () => {
    try {
      const result = await invoke<string>("database_health_check");
      setHealthCheckResult(result);
    } catch (error) {
      setHealthCheckResult("Error: " + String(error));
    }
  };

  const selectCsvFile = async () => {
    try {
      const filePath = await invoke<string | null>("select_csv_file");
      if (filePath) {
        setSelectedFile(filePath);
        setImportResult(null);
        setImportError("");
      }
    } catch (error) {
      setImportError("File selection failed: " + String(error));
    }
  };

  const importCsvFile = async () => {
    if (!selectedFile) {
      setImportError("No file selected");
      return;
    }

    setIsImporting(true);
    setImportError("");
    setImportResult(null);

    try {
      const result = await invoke<ImportSummary>("import_csv_file", {
        filePath: selectedFile,
        batchName: `Import ${new Date().toISOString().split('T')[0]}`,
        batchDescription: `CSV import from ${selectedFile.split('\\').pop() || selectedFile.split('/').pop()}`
      });
      setImportResult(result);
    } catch (error) {
      setImportError("Import failed: " + String(error));
    } finally {
      setIsImporting(false);
    }
  };

  const selectFolder = async () => {
    try {
      const folderPath = await invoke<string | null>("select_folder_path");
      if (folderPath) {
        setSelectedFolder(folderPath);
        setDetectionResult(null);
        setDetectionError("");
      }
    } catch (error) {
      setDetectionError("Folder selection failed: " + String(error));
    }
  };

  const detectFhmFiles = async () => {
    if (!selectedFolder) {
      setDetectionError("No folder selected");
      return;
    }

    setIsDetecting(true);
    setDetectionError("");
    setDetectionResult(null);

    try {
      const result = await invoke<FhmDetectionResult>("detect_fhm_files", {
        folderPath: selectedFolder
      });
      
      // Defensive validation of the result structure
      if (!result || typeof result !== 'object') {
        throw new Error("Invalid detection result format");
      }
      
      // Ensure all expected arrays exist (provide empty arrays as fallback)
      const validatedResult: FhmDetectionResult = {
        players_master: Array.isArray(result.players_master) ? result.players_master : [],
        ratings: Array.isArray(result.ratings) ? result.ratings : [],
        teams: Array.isArray(result.teams) ? result.teams : [],
        leagues: Array.isArray(result.leagues) ? result.leagues : [],
        player_stats: Array.isArray(result.player_stats) ? result.player_stats : [],
        team_stats: Array.isArray(result.team_stats) ? result.team_stats : [],
        draft: Array.isArray(result.draft) ? result.draft : [],
        contracts: Array.isArray(result.contracts) ? result.contracts : [],
        awards: Array.isArray(result.awards) ? result.awards : [],
        unknown: Array.isArray(result.unknown) ? result.unknown : [],
        total_csv_files: typeof result.total_csv_files === 'number' ? result.total_csv_files : 0
      };
      
      setDetectionResult(validatedResult);
    } catch (error) {
      setDetectionError("Detection failed: " + String(error));
      setDetectionResult(null);
    } finally {
      setIsDetecting(false);
    }
  };

  const detectAndSaveFhmFiles = async () => {
    if (!selectedFolder) {
      setDetectionError("No folder selected");
      return;
    }

    setIsSaving(true);
    setDetectionError("");
    setPersistResult(null);

    const batchName = `FHM Detection ${new Date().toISOString().split('T')[0]}`;

    try {
      const result = await invoke<FhmDetectionPersistResult>("detect_and_save_fhm_files", {
        folderPath: selectedFolder,
        batchName: batchName
      });
      setPersistResult(result);
      
      // Load the saved mappings
      await loadBatchMappings(result.batch_id);
    } catch (error) {
      setDetectionError("Save failed: " + String(error));
    } finally {
      setIsSaving(false);
    }
  };

  const loadBatchMappings = async (batchId: string) => {
    setIsLoadingMappings(true);
    try {
      const mappings = await invoke<ImportFileMappingData[]>("get_batch_file_mappings", {
        batchId: batchId
      });
      setSavedMappings(mappings);
    } catch (error) {
      setDetectionError("Failed to load mappings: " + String(error));
    } finally {
      setIsLoadingMappings(false);
    }
  };

  const updateMappingType = async (mappingId: string, newType: string) => {
    try {
      await invoke("update_file_mapping_type", {
        mappingId: mappingId,
        userConfirmedType: newType
      });
      
      // Reload mappings to show the update
      if (persistResult?.batch_id) {
        await loadBatchMappings(persistResult.batch_id);
      }
    } catch (error) {
      setDetectionError("Failed to update mapping: " + String(error));
    }
  };

  // Developer Pipeline Functions
  const runNormalizeBatch = async () => {
    if (!pipelineBatchId.trim()) {
      setPipelineError("Batch ID is required");
      return;
    }

    setIsRunningPipeline(true);
    setPipelineError("");
    setPipelineResult(null);

    try {
      const result = await invoke("normalize_batch_files", {
        batchId: pipelineBatchId.trim()
      });
      setPipelineResult(result);
    } catch (error) {
      setPipelineError("Normalize batch failed: " + String(error));
    } finally {
      setIsRunningPipeline(false);
    }
  };

  const runNormalizeFhmRatings = async () => {
    if (!pipelineBatchId.trim()) {
      setPipelineError("Batch ID is required");
      return;
    }

    setIsRunningPipeline(true);
    setPipelineError("");
    setPipelineResult(null);

    try {
      const result = await invoke("normalize_fhm_ratings", {
        batchId: pipelineBatchId.trim()
      });
      setPipelineResult(result);
    } catch (error) {
      setPipelineError("Normalize FHM ratings failed: " + String(error));
    } finally {
      setIsRunningPipeline(false);
    }
  };

  const runIdentityMatching = async () => {
    if (!pipelineBatchId.trim()) {
      setPipelineError("Batch ID is required");
      return;
    }

    setIsRunningPipeline(true);
    setPipelineError("");
    setPipelineResult(null);

    try {
      const result = await invoke("run_identity_matching_for_batch", {
        batchId: pipelineBatchId.trim()
      });
      setPipelineResult(result);
    } catch (error) {
      setPipelineError("Identity matching failed: " + String(error));
    } finally {
      setIsRunningPipeline(false);
    }
  };

  const importRawRowsForDetectedBatch = async () => {
    if (!pipelineBatchId.trim()) {
      setPipelineError("Batch ID is required");
      return;
    }

    setIsImportingRawRows(true);
    setPipelineError("");
    setPipelineResult(null);

    try {
      const result = await invoke<ImportSummary>("import_raw_rows_for_detected_batch", {
        batchId: pipelineBatchId.trim()
      });
      setPipelineResult(result);
    } catch (error) {
      setPipelineError("Import raw rows failed: " + String(error));
    } finally {
      setIsImportingRawRows(false);
    }
  };

  const debugBatchState = async () => {
    if (!pipelineBatchId.trim()) {
      setPipelineError("Batch ID is required for debug");
      return;
    }

    try {
      const report = await invoke<string>("debug_batch_state", {
        batchId: pipelineBatchId.trim()
      });
      setDebugReport(report);
    } catch (error) {
      setPipelineError("Debug failed: " + String(error));
    }
  };

  const loadRecentBatches = async () => {
    setIsLoadingBatches(true);
    setBatchError("");
    
    try {
      const batches = await invoke<ImportBatchInfo[]>("get_recent_import_batches");
      setRecentBatches(batches);
    } catch (error) {
      setBatchError("Failed to load recent batches: " + String(error));
    } finally {
      setIsLoadingBatches(false);
    }
  };

  const copyBatchIdToPipeline = (batchId: string) => {
    setPipelineBatchId(batchId);
  };

  const renderFileGroup = (title: string, files: DetectedFile[] | undefined) => {
    if (!files || files.length === 0) return null;
    
    return (
      <div style={{ marginBottom: "15px" }}>
        <h5 style={{ marginBottom: "5px", color: "#333" }}>{title} ({files.length})</h5>
        <ul style={{ margin: "0 0 0 20px", padding: "0", listStyle: "disc" }}>
          {files.map((file, index) => (
            <li key={index} style={{ marginBottom: "3px", fontSize: "0.9em" }}>
              <span style={{ fontWeight: "bold" }}>{file.file_name}</span>
              {" "}
              <span style={{ color: "#666" }}>
                (confidence: {Math.round(file.confidence_score * 100)}%, 
                {" "}{Math.round(file.file_size / 1024)}KB)
              </span>
            </li>
          ))}
        </ul>
      </div>
    );
  };

  return (
    <div className="container">
      <h1>NHL Ratings Archive</h1>
      <p>Database Foundation & FHM File Detection Test</p>

      <div className="row">
        <div style={{ marginBottom: "20px" }}>
          <h3>Database Status</h3>
          <p><strong>Status:</strong> {dbStatus}</p>
          
          <button
            type="button"
            onClick={initializeDatabase}
            disabled={isInitializing}
          >
            {isInitializing ? "Initializing..." : "Initialize Database"}
          </button>
        </div>
      </div>

      <div className="row">
        <div style={{ marginBottom: "20px" }}>
          <h3>Health Check</h3>
          <button
            type="button"
            onClick={runHealthCheck}
          >
            Run Health Check
          </button>
          {healthCheckResult && (
            <p><strong>Result:</strong> {healthCheckResult}</p>
          )}
        </div>
      </div>

      <div className="row">
        <div style={{ marginBottom: "20px" }}>
          <h3>FHM File Detection</h3>
          
          <div style={{ marginBottom: "10px" }}>
            <button
              type="button"
              onClick={selectFolder}
              style={{ marginRight: "10px" }}
            >
              Select FHM Folder
            </button>
            
            <button
              type="button"
              onClick={detectFhmFiles}
              disabled={!selectedFolder || isDetecting}
              style={{ marginRight: "10px" }}
            >
              {isDetecting ? "Detecting..." : "Detect Files"}
            </button>

            <button
              type="button"
              onClick={detectAndSaveFhmFiles}
              disabled={!selectedFolder || isSaving}
            >
              {isSaving ? "Saving..." : "Save Detection Results"}
            </button>
          </div>

          {selectedFolder && (
            <p><strong>Selected Folder:</strong> {selectedFolder.split('\\').pop() || selectedFolder.split('/').pop()}</p>
          )}

          {detectionError && (
            <p style={{ color: "red" }}><strong>Error:</strong> {detectionError}</p>
          )}

          {detectionResult && (
            <div style={{ backgroundColor: "#f0f0f0", padding: "15px", margin: "10px 0", textAlign: "left" }}>
              <h4>Detection Results</h4>
              <p><strong>Total CSV Files Found:</strong> {detectionResult?.total_csv_files || 0}</p>
              
              {renderFileGroup("Players/Master Files", detectionResult?.players_master)}
              {renderFileGroup("Rating Files", detectionResult?.ratings)}
              {renderFileGroup("Team Files", detectionResult?.teams)}
              {renderFileGroup("League Files", detectionResult?.leagues)}
              {renderFileGroup("Player Stats Files", detectionResult?.player_stats)}
              {renderFileGroup("Team Stats Files", detectionResult?.team_stats)}
              {renderFileGroup("Draft Files", detectionResult?.draft)}
              {renderFileGroup("Contract Files", detectionResult?.contracts)}
              {renderFileGroup("Award Files", detectionResult?.awards)}
              {renderFileGroup("Unknown Files", detectionResult?.unknown)}
            </div>
          )}

          {persistResult && (
            <div style={{ backgroundColor: "#e8f5e8", padding: "15px", margin: "10px 0", textAlign: "left" }}>
              <h4>Save Results</h4>
              <p><strong>Batch ID:</strong> {persistResult.batch_id}</p>
              <p><strong>Total Files Saved:</strong> {persistResult.total_files}</p>
              <p><strong>Mappings Created:</strong> {persistResult.mappings_created}</p>
            </div>
          )}

          {savedMappings.length > 0 && (
            <div style={{ backgroundColor: "#f9f9f9", padding: "15px", margin: "10px 0", textAlign: "left" }}>
              <h4>Saved File Mappings</h4>
              <p><strong>Total Mappings:</strong> {savedMappings.length}</p>
              {isLoadingMappings ? (
                <p>Loading mappings...</p>
              ) : (
                <div>
                  {savedMappings.map((mapping) => (
                    <div key={mapping.id} style={{ marginBottom: "10px", padding: "10px", border: "1px solid #ddd", borderRadius: "4px" }}>
                      <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center" }}>
                        <div style={{ flex: 1 }}>
                          <div><strong>{mapping.file_name}</strong></div>
                          <div style={{ fontSize: "0.9em", color: "#666" }}>
                            Detected: {mapping.detected_type} (confidence: {Math.round(mapping.confidence_score * 100)}%)
                          </div>
                        </div>
                        <div style={{ minWidth: "150px", marginLeft: "10px" }}>
                          <select
                            value={mapping.user_confirmed_type || mapping.detected_type}
                            onChange={(e) => updateMappingType(mapping.id, e.target.value)}
                            style={{ padding: "5px", borderRadius: "4px", border: "1px solid #ccc" }}
                          >
                            <option value="players_master">Players/Master</option>
                            <option value="ratings">Ratings</option>
                            <option value="teams">Teams</option>
                            <option value="leagues">Leagues</option>
                            <option value="stats">Stats</option>
                            <option value="unknown">Unknown</option>
                          </select>
                        </div>
                      </div>
                    </div>
                  ))}
                </div>
              )}
            </div>
          )}
        </div>
      </div>

      <div className="row">
        <div style={{ marginBottom: "20px" }}>
          <h3>CSV Import Test</h3>
          
          <div style={{ marginBottom: "10px" }}>
            <button
              type="button"
              onClick={selectCsvFile}
              style={{ marginRight: "10px" }}
            >
              Select CSV File
            </button>
            
            <button
              type="button"
              onClick={importCsvFile}
              disabled={!selectedFile || isImporting}
            >
              {isImporting ? "Importing..." : "Import CSV"}
            </button>
          </div>

          {selectedFile && (
            <p><strong>Selected File:</strong> {selectedFile.split('\\').pop() || selectedFile.split('/').pop()}</p>
          )}

          {importError && (
            <p style={{ color: "red" }}><strong>Error:</strong> {importError}</p>
          )}

          {importResult && (
            <div style={{ backgroundColor: "#f0f0f0", padding: "10px", margin: "10px 0" }}>
              <h4>Import Success!</h4>
              <p><strong>Batch ID:</strong> {importResult.batch_id}</p>
              <p><strong>File ID:</strong> {importResult.file_id}</p>
              <p><strong>Filename:</strong> {importResult.filename}</p>
              <p><strong>Rows Imported:</strong> {importResult.row_count}</p>
              <p><strong>Errors:</strong> {importResult.error_count}</p>
              {importResult.warnings.length > 0 && (
                <div>
                  <p><strong>Warnings:</strong></p>
                  <ul style={{ textAlign: "left", fontSize: "0.9em" }}>
                    {importResult.warnings.map((warning, index) => (
                      <li key={index}>{warning}</li>
                    ))}
                  </ul>
                </div>
              )}
            </div>
          )}
        </div>
      </div>

      <div className="row">
        <div style={{ marginBottom: "20px" }}>
          <h3>Developer Pipeline Tools</h3>
          <p style={{ fontSize: "0.9em", color: "#666" }}>Testing interface for backend pipeline commands</p>
          
          <div style={{ marginBottom: "15px" }}>
            <label style={{ display: "block", marginBottom: "5px", fontWeight: "bold" }}>
              Batch ID:
            </label>
            <input
              type="text"
              value={pipelineBatchId}
              onChange={(e) => setPipelineBatchId(e.target.value)}
              placeholder="Enter batch ID (e.g., from import or detection)"
              style={{ 
                padding: "8px", 
                width: "400px", 
                border: "1px solid #ccc", 
                borderRadius: "4px",
                fontSize: "14px"
              }}
            />
          </div>

          <div style={{ marginBottom: "15px" }}>
            <button
              type="button"
              onClick={debugBatchState}
              disabled={!pipelineBatchId.trim()}
              style={{ marginRight: "10px", backgroundColor: "#dc3545", color: "white", border: "none", padding: "8px 12px", borderRadius: "4px" }}
            >
              Debug Batch State
            </button>
            <button
              type="button"
              onClick={importRawRowsForDetectedBatch}
              disabled={!pipelineBatchId.trim() || isImportingRawRows || isRunningPipeline}
              style={{ marginRight: "10px", backgroundColor: "#28a745", color: "white", border: "none", padding: "8px 12px", borderRadius: "4px" }}
            >
              {isImportingRawRows ? "Importing..." : "Import Raw Rows for Detected Batch"}
            </button>
          </div>

          <div style={{ marginBottom: "15px" }}>
            <button
              type="button"
              onClick={runNormalizeBatch}
              disabled={!pipelineBatchId.trim() || isRunningPipeline || isImportingRawRows}
              style={{ marginRight: "10px" }}
            >
              {isRunningPipeline ? "Running..." : "Normalize Base Data"}
            </button>
            
            <button
              type="button"
              onClick={runNormalizeFhmRatings}
              disabled={!pipelineBatchId.trim() || isRunningPipeline || isImportingRawRows}
              style={{ marginRight: "10px" }}
            >
              {isRunningPipeline ? "Running..." : "Normalize FHM Ratings"}
            </button>

            <button
              type="button"
              onClick={runIdentityMatching}
              disabled={!pipelineBatchId.trim() || isRunningPipeline || isImportingRawRows}
            >
              {isRunningPipeline ? "Running..." : "Run Identity Matching"}
            </button>
          </div>

          {pipelineError && (
            <div style={{ backgroundColor: "#ffe6e6", padding: "10px", margin: "10px 0", border: "1px solid #ff9999", borderRadius: "4px" }}>
              <strong style={{ color: "red" }}>Error:</strong> {pipelineError}
            </div>
          )}

          {pipelineResult && (
            <div style={{ backgroundColor: "#f0f8ff", padding: "15px", margin: "10px 0", border: "1px solid #ccc", borderRadius: "4px", textAlign: "left" }}>
              <h4>Pipeline Result:</h4>
              <pre style={{ 
                backgroundColor: "#f9f9f9", 
                padding: "10px", 
                border: "1px solid #ddd", 
                borderRadius: "4px", 
                fontSize: "12px",
                overflow: "auto",
                maxHeight: "300px",
                whiteSpace: "pre-wrap"
              }}>
                {JSON.stringify(pipelineResult, null, 2)}
              </pre>
            </div>
          )}

          {debugReport && (
            <div style={{ backgroundColor: "#fff3cd", padding: "15px", margin: "10px 0", border: "1px solid #ffeeba", borderRadius: "4px", textAlign: "left" }}>
              <h4>Batch Debug Report:</h4>
              <pre style={{ 
                backgroundColor: "#f9f9f9", 
                padding: "10px", 
                border: "1px solid #ddd", 
                borderRadius: "4px", 
                fontSize: "11px",
                overflow: "auto",
                maxHeight: "500px",
                whiteSpace: "pre-wrap"
              }}>
                {debugReport}
              </pre>
            </div>
          )}
        </div>
      </div>

      <div className="row">
        <div style={{ marginBottom: "20px" }}>
          <h3>Developer Batch Lookup</h3>
          <p style={{ fontSize: "0.9em", color: "#666" }}>Find recent import batches and identify which have FHM mappings or raw data</p>
          
          <div style={{ marginBottom: "15px" }}>
            <button
              type="button"
              onClick={loadRecentBatches}
              disabled={isLoadingBatches}
              style={{ marginBottom: "10px" }}
            >
              {isLoadingBatches ? "Loading..." : "Load Recent Batches"}
            </button>
          </div>

          {batchError && (
            <div style={{ backgroundColor: "#ffe6e6", padding: "10px", margin: "10px 0", border: "1px solid #ff9999", borderRadius: "4px" }}>
              <strong style={{ color: "red" }}>Error:</strong> {batchError}
            </div>
          )}

          {recentBatches.length > 0 && (
            <div style={{ backgroundColor: "#f8f9fa", padding: "15px", margin: "10px 0", border: "1px solid #dee2e6", borderRadius: "4px" }}>
              <h4>Recent Import Batches ({recentBatches.length})</h4>
              <div style={{ overflowX: "auto" }}>
                <table style={{ width: "100%", borderCollapse: "collapse", fontSize: "12px" }}>
                  <thead>
                    <tr style={{ backgroundColor: "#e9ecef" }}>
                      <th style={{ padding: "8px", border: "1px solid #dee2e6", textAlign: "left" }}>Batch ID</th>
                      <th style={{ padding: "8px", border: "1px solid #dee2e6", textAlign: "left" }}>Name</th>
                      <th style={{ padding: "8px", border: "1px solid #dee2e6", textAlign: "left" }}>Type</th>
                      <th style={{ padding: "8px", border: "1px solid #dee2e6", textAlign: "left" }}>Status</th>
                      <th style={{ padding: "8px", border: "1px solid #dee2e6", textAlign: "left" }}>Files</th>
                      <th style={{ padding: "8px", border: "1px solid #dee2e6", textAlign: "left" }}>Rows</th>
                      <th style={{ padding: "8px", border: "1px solid #dee2e6", textAlign: "left" }}>Mappings</th>
                      <th style={{ padding: "8px", border: "1px solid #dee2e6", textAlign: "left" }}>Created</th>
                      <th style={{ padding: "8px", border: "1px solid #dee2e6", textAlign: "left" }}>Actions</th>
                    </tr>
                  </thead>
                  <tbody>
                    {recentBatches.map((batch, index) => (
                      <tr key={batch.batch_id} style={{ backgroundColor: index % 2 === 0 ? "white" : "#f8f9fa" }}>
                        <td style={{ padding: "6px", border: "1px solid #dee2e6", fontFamily: "monospace", fontSize: "10px" }}>
                          {batch.batch_id.substring(0, 8)}...
                        </td>
                        <td style={{ padding: "6px", border: "1px solid #dee2e6" }}>{batch.name}</td>
                        <td style={{ padding: "6px", border: "1px solid #dee2e6" }}>{batch.import_type}</td>
                        <td style={{ padding: "6px", border: "1px solid #dee2e6" }}>
                          <span style={{ 
                            backgroundColor: batch.status === 'completed' ? '#d4edda' : '#fff3cd', 
                            color: batch.status === 'completed' ? '#155724' : '#856404',
                            padding: "2px 6px",
                            borderRadius: "3px",
                            fontSize: "10px"
                          }}>
                            {batch.status}
                          </span>
                        </td>
                        <td style={{ padding: "6px", border: "1px solid #dee2e6", textAlign: "center" }}>{batch.file_count}</td>
                        <td style={{ padding: "6px", border: "1px solid #dee2e6", textAlign: "center" }}>{batch.row_count}</td>
                        <td style={{ padding: "6px", border: "1px solid #dee2e6", textAlign: "center" }}>
                          <span style={{ 
                            backgroundColor: batch.mapping_count > 0 ? '#d1ecf1' : '#f8d7da', 
                            color: batch.mapping_count > 0 ? '#0c5460' : '#721c24',
                            padding: "2px 6px",
                            borderRadius: "3px",
                            fontSize: "10px"
                          }}>
                            {batch.mapping_count}
                          </span>
                        </td>
                        <td style={{ padding: "6px", border: "1px solid #dee2e6", fontSize: "10px" }}>
                          {new Date(batch.created_at).toLocaleDateString()}
                        </td>
                        <td style={{ padding: "6px", border: "1px solid #dee2e6" }}>
                          <button
                            onClick={() => copyBatchIdToPipeline(batch.batch_id)}
                            style={{ 
                              fontSize: "10px", 
                              padding: "2px 6px", 
                              backgroundColor: "#007bff", 
                              color: "white", 
                              border: "none", 
                              borderRadius: "3px",
                              cursor: "pointer"
                            }}
                          >
                            Use ID
                          </button>
                        </td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
              
              <div style={{ marginTop: "10px", fontSize: "11px", color: "#6c757d" }}>
                <strong>Legend:</strong> 
                <span style={{ marginLeft: "10px" }}>Mappings &gt; 0 = Has FHM file mappings</span>
                <span style={{ marginLeft: "10px" }}>Rows &gt; 0 = Has raw import data</span>
              </div>
            </div>
          )}
        </div>
      </div>

      <div className="row">
        <div style={{ fontSize: "0.9em", color: "#666" }}>
          <h4>Database Foundation Tables Created:</h4>
          <ul style={{ textAlign: "left", margin: "0 auto", display: "inline-block" }}>
            <li>app_meta</li>
            <li>import_batches</li>
            <li>import_files</li>
            <li>import_file_mappings</li>
            <li>raw_import_rows</li>
            <li>leagues</li>
            <li>franchises</li>
            <li>teams</li>
            <li>players</li>
            <li>player_aliases</li>
          </ul>
        </div>
      </div>
    </div>
  );
}

export default App;