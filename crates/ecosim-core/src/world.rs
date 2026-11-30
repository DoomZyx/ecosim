use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::ids::{BuildingId, DistrictId, ParcelId, RoadId};

/// Supported world schema version in this build.
pub const SUPPORTED_SCHEMA_VERSION: u32 = 1;

/// Maximum allowed world width or height in grid cells.
pub const MAX_WORLD_DIMENSION: u32 = 1024;

/// Default urban generation profile used when omitted from settings.
pub const DEFAULT_PROFILE: &str = "modern_balanced";

/// Logical 2D cartesian grid coordinate `(x, y)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(from = "[u32; 2]", into = "[u32; 2]")]
pub struct GridPos {
    pub x: u32,
    pub y: u32,
}

impl GridPos {
    /// Creates a new grid coordinate.
    #[must_use]
    pub const fn new(x: u32, y: u32) -> Self {
        Self { x, y }
    }
}

impl From<[u32; 2]> for GridPos {
    fn from([x, y]: [u32; 2]) -> Self {
        Self { x, y }
    }
}

impl From<GridPos> for [u32; 2] {
    fn from(pos: GridPos) -> Self {
        [pos.x, pos.y]
    }
}

impl fmt::Display for GridPos {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

/// Versioned, engine-independent world definition loaded from JSON.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorldDefinition {
    pub schema_version: u32,
    pub world_id: String,
    pub seed: u64,
    pub settings: WorldSettings,
    pub districts: Vec<District>,
    pub parcels: Vec<Parcel>,
    pub buildings: Vec<Building>,
    pub roads: Vec<Road>,
    #[serde(default)]
    pub metadata: Option<Map<String, Value>>,
}

impl WorldDefinition {
    /// Parses a `WorldDefinition` from a JSON string without running semantic validation.
    pub fn from_json_str(json: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(json)
    }

    /// Reads and parses a `WorldDefinition` from a JSON file without running semantic validation.
    pub fn from_json_file(path: impl AsRef<Path>) -> Result<Self, WorldIoOrJsonError> {
        let path_ref = path.as_ref();
        let contents = fs::read_to_string(path_ref).map_err(|source| WorldIoOrJsonError::Io {
            path: path_ref.to_path_buf(),
            source,
        })?;
        Self::from_json_str(&contents).map_err(WorldIoOrJsonError::Json)
    }
}

/// World grid and isometric tile display settings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorldSettings {
    pub width: u32,
    pub height: u32,
    pub tile_width: u32,
    pub tile_height: u32,
    #[serde(default = "default_profile")]
    pub profile: String,
}

fn default_profile() -> String {
    DEFAULT_PROFILE.to_owned()
}

/// District functional category.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DistrictType {
    Residential,
    Commercial,
    Industrial,
    Civic,
    Park,
    Mixed,
}

/// Urban district grouping parcels.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct District {
    pub id: DistrictId,
    pub name: String,
    #[serde(rename = "type")]
    pub kind: DistrictType,
}

/// Land use category assigned to a parcel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LandUse {
    Residential,
    Commercial,
    Industrial,
    Civic,
    Green,
    Road,
    Mixed,
}

/// Buildable or reserved parcel made of logical grid cells.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Parcel {
    pub id: ParcelId,
    pub district_id: DistrictId,
    pub cells: Vec<GridPos>,
    pub land_use: LandUse,
}

/// Building functional type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BuildingType {
    House,
    Apartment,
    GroceryStore,
    Cafe,
    School,
    Clinic,
    Office,
    Workshop,
    TownHall,
    Other,
}

/// Building placed on the world grid.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Building {
    pub id: BuildingId,
    #[serde(rename = "type")]
    pub kind: BuildingType,
    #[serde(default)]
    pub district_id: Option<DistrictId>,
    #[serde(default)]
    pub parcel_id: Option<ParcelId>,
    pub position: GridPos,
    #[serde(default)]
    pub footprint: Option<Vec<GridPos>>,
    pub capacity: u64,
}

impl Building {
    /// Returns the cells occupied by this building (`footprint` when provided, otherwise `[position]`).
    #[must_use]
    pub fn effective_footprint(&self) -> &[GridPos] {
        match &self.footprint {
            Some(cells) => cells.as_slice(),
            None => std::slice::from_ref(&self.position),
        }
    }
}

/// Road hierarchy kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RoadKind {
    Primary,
    Secondary,
    Residential,
    Pedestrian,
}

/// Road segment or cell sequence in the world grid.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Road {
    pub id: RoadId,
    pub kind: RoadKind,
    pub cells: Vec<GridPos>,
}

/// Read-only summary extracted from a validated world definition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorldSummary {
    pub world_id: String,
    pub schema_version: u32,
    pub seed: u64,
    pub profile: String,
    pub width: u32,
    pub height: u32,
    pub tile_width: u32,
    pub tile_height: u32,
    pub district_count: usize,
    pub parcel_count: usize,
    pub parcel_cell_count: usize,
    pub building_count: usize,
    pub total_building_capacity: u128,
    pub road_count: usize,
    pub road_cell_count: usize,
}

/// Error returned when reading or parsing a raw world definition file.
#[derive(Debug)]
pub enum WorldIoOrJsonError {
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
    Json(serde_json::Error),
}

impl fmt::Display for WorldIoOrJsonError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, source } => {
                write!(
                    f,
                    "failed to read world file '{}': {source}",
                    path.display()
                )
            }
            Self::Json(err) => write!(f, "failed to parse world JSON: {err}"),
        }
    }
}

impl std::error::Error for WorldIoOrJsonError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            Self::Json(err) => Some(err),
        }
    }
}
