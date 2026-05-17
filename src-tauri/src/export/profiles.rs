#[derive(Debug, Clone)]
pub enum NhlViewNgGameTarget {
    Nhl14,
    Nhl15,
    NhlLegacy,
}

#[derive(Debug, Clone)]
pub enum ExportPlatform {
    Xbox360,
    Ps3,
}

#[derive(Debug, Clone)]
pub struct ExportProfile {
    pub name: String,
    pub target: NhlViewNgGameTarget,
    pub platform: ExportPlatform,
}