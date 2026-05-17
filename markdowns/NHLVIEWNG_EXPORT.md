# NHLVIEWNG_EXPORT.md

## NHLViewNG Export System

The NHLViewNG Export System is a core feature that enables exporting roster configurations to .db files compatible with NHL video games via NHLViewNG.

## Core Principles

### Safety-First Approach
- **Never generate .db files from scratch**
- **Always patch existing valid base .db files**
- **Always backup original files before modification**
- **Provide rollback functionality for failed exports**
- **Comprehensive validation before any file modification**

### Export Workflow Philosophy
The safest and most reliable approach is to patch existing, working NHLViewNG .db files rather than attempting to generate complete database files from scratch. This ensures compatibility with game-specific database schemas and constraints.

## Export Profiles

### Required Export Profiles
1. **NHL 14 Legacy**
   - Target: NHL 14 via NHLViewNG
   - Rating ranges: NHL 14 specific constraints
   - Position mappings: NHL 14 position system
   - Team mappings: NHL 14 team IDs

2. **NHL 15 Legacy**
   - Target: NHL 15 via NHLViewNG  
   - Rating ranges: NHL 15 specific constraints
   - Position mappings: NHL 15 position system
   - Team mappings: NHL 15 team IDs

3. **NHL Legacy (Generic)**
   - Target: Generic NHL game compatibility
   - Rating ranges: Conservative NHL rating ranges
   - Position mappings: Standard NHL positions
   - Team mappings: Standard NHL team IDs

### Export Profile Components
Each export profile contains:
- Target game identification
- Rating range constraints and validation rules
- Position mapping tables
- Team/franchise ID mapping tables
- Player ID resolution strategies
- Field mapping schemas
- Validation rule sets
- Export transformation rules

## Field Mapping System

### Internal to NHLViewNG Mapping
- **EA Ratings**: Map internal EA-style ratings to NHLViewNG rating fields
- **Player Bio**: Map biographical data (name, DOB, birthplace, height, weight)
- **Positions**: Convert internal position data to game-specific position codes
- **Jersey Numbers**: Map jersey numbers with conflict resolution
- **Team Assignments**: Convert internal team/franchise IDs to game team IDs
- **Overall Ratings**: Map final OVR calculations to game OVR fields

### Field Mapping Features
- **Configurable mapping rules per export profile**
- **Range validation and clamping**
- **Missing field handling strategies**
- **Custom transformation functions**
- **Field priority and fallback systems**

## ID Mapping and Resolution

### Player ID Mapping
- **Canonical Player ID**: Internal UUID to game-specific player ID
- **Name-based matching**: Fallback matching by name variants
- **DOB validation**: Cross-reference dates of birth for accuracy
- **Duplicate detection**: Handle potential ID conflicts
- **Manual override support**: Allow manual ID assignments

### Team/Franchise ID Mapping  
- **Franchise lineage mapping**: Map historical franchises to current game teams
- **Team season mapping**: Handle team moves and name changes
- **League mapping**: Map different league contexts appropriately
- **Custom team handling**: Support for custom/fictional teams

### Jersey Number Resolution
- **Conflict detection**: Identify duplicate jersey numbers within teams
- **Priority systems**: Resolve conflicts using configurable priority rules
- **Manual assignment**: Allow manual jersey number overrides
- **Historical accuracy**: Preserve historical jersey number assignments where possible

## Validation and Warnings

### Pre-Export Validation
- **Base .db file integrity**: Validate structure and compatibility
- **Rating range compliance**: Check all ratings fit target game constraints
- **Required field presence**: Ensure all mandatory fields are populated
- **ID mapping completeness**: Verify all necessary IDs are resolved
- **Jersey number conflicts**: Detect and report number conflicts

### Export Warnings
- **Out-of-range ratings**: Warn about ratings that will be clamped
- **Missing biographical data**: Report incomplete player information
- **Unmapped entities**: List players/teams without valid mappings
- **Potential compatibility issues**: Flag known problem areas
- **Data quality concerns**: Highlight questionable data values

### Validation Reports
- **Comprehensive validation summary**: Full pre-export validation report
- **Export impact analysis**: Show what changes will be made
- **Compatibility assessment**: Rate overall export compatibility
- **Recommendation system**: Suggest fixes for common issues

## Export Preview and Verification

### Preview System
- **Visual roster preview**: Show how roster will appear in target game
- **Rating comparison**: Compare internal vs exported ratings
- **Team roster preview**: Show complete team rosters as they will appear
- **Conflict resolution preview**: Show how conflicts will be resolved
- **Missing data preview**: Highlight what data will be missing/defaulted

### Verification Tools
- **Export simulation**: Simulate export without actual file modification
- **Schema validation**: Verify exported data against game schema
- **Integrity checking**: Validate database integrity after export
- **Compatibility testing**: Test against known compatibility requirements

## Backup and Rollback System

### Automatic Backup
- **Pre-export backup**: Automatically backup original .db file
- **Timestamped backups**: Include timestamp in backup filename
- **Backup verification**: Verify backup file integrity
- **Backup metadata**: Store export operation details with backup

### Rollback Functionality
- **Instant rollback**: Quickly restore from backup if export fails
- **Selective rollback**: Restore specific components if needed
- **Rollback verification**: Verify successful rollback operation
- **Rollback logging**: Log all rollback operations

### Backup Management
- **Backup retention**: Configurable backup retention policies
- **Backup cleanup**: Automatic cleanup of old backup files
- **Backup organization**: Organize backups by date and operation type
- **Backup compression**: Optional compression for storage efficiency

## Export Logging and Audit

### Export Operations Log
- **Operation tracking**: Log all export operations with timestamps
- **User identification**: Track which user performed each export
- **Operation details**: Log export profile, roster config, and parameters used
- **Success/failure tracking**: Record operation outcomes
- **Error logging**: Detailed error information for failed exports

### Audit Trail
- **Change tracking**: Track what data was modified during export
- **Version tracking**: Link exports to specific rating model versions
- **Dependency tracking**: Track roster config and rating model dependencies
- **Rollback tracking**: Log all rollback operations and reasons

### Export Analytics
- **Export statistics**: Track export frequency and success rates
- **Profile usage**: Monitor which export profiles are most used
- **Error analysis**: Analyze common export failure patterns
- **Performance tracking**: Monitor export operation timing

## Integration Requirements

### Roster Configuration Integration
- **Export compatibility flags**: Mark roster configs as compatible with specific profiles
- **Pre-export validation**: Validate roster configs before export
- **Export optimization**: Optimize roster configs for specific target games
- **Export templates**: Provide templates optimized for different targets

### Ratings Engine Integration
- **Target-specific rating optimization**: Adjust ratings for specific target games
- **Export mode variants**: Provide rating variants optimized for export
- **Range validation**: Validate rating outputs against target game constraints
- **Export compatibility reporting**: Report rating model export compatibility

### User Interface Integration
- **Export wizard**: Step-by-step export process guidance
- **Progress tracking**: Real-time progress during export operations
- **User confirmations**: Require user confirmation for destructive operations
- **Results presentation**: Clear presentation of export results and any issues

## Error Handling and Recovery

### Error Categories
- **Validation errors**: Issues identified before export begins
- **Mapping errors**: Problems with ID or field mapping
- **File system errors**: Issues with file access or permissions
- **Database errors**: Problems with .db file structure or constraints
- **Compatibility errors**: Target game compatibility issues

### Recovery Strategies
- **Graceful degradation**: Continue export with warnings where possible
- **Automatic retry**: Retry failed operations with backoff
- **Manual intervention points**: Allow user intervention for complex issues
- **Fallback options**: Provide alternative approaches for failed operations

### Error Reporting
- **Detailed error messages**: Clear, actionable error descriptions
- **Error context**: Provide context about what was being attempted
- **Recovery suggestions**: Suggest potential solutions for each error type
- **Support information**: Provide information for getting additional help