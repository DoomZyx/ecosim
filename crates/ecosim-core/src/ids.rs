use std::fmt;

use serde::{Deserialize, Serialize};

macro_rules! define_id_type {
    ($(#[$meta:meta])* $name:ident) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(pub u64);

        impl $name {
            /// Returns the underlying raw numeric identifier.
            #[must_use]
            pub const fn get(self) -> u64 {
                self.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, "{}({})", stringify!($name), self.0)
            }
        }
    };
}

define_id_type!(
    /// Stable identifier for a district within a world.
    DistrictId
);

define_id_type!(
    /// Stable identifier for a parcel within a world.
    ParcelId
);

define_id_type!(
    /// Stable identifier for a building within a world.
    BuildingId
);

define_id_type!(
    /// Stable identifier for a road within a world.
    RoadId
);

define_id_type!(
    /// Generic stable entity identifier for simulation entities.
    EntityId
);

/// Discrete simulation timestamp measured in ticks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct SimTime(pub u64);

impl SimTime {
    /// Returns the underlying tick count.
    #[must_use]
    pub const fn ticks(self) -> u64 {
        self.0
    }

    /// Advances simulation time by `delta` ticks without silent overflow.
    #[must_use]
    pub const fn checked_add(self, delta: u64) -> Option<Self> {
        match self.0.checked_add(delta) {
            Some(next) => Some(Self(next)),
            None => None,
        }
    }
}

impl fmt::Display for SimTime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "SimTime({})", self.0)
    }
}

/// Element category used to report ID collisions and validation context.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum WorldElementKind {
    District,
    Parcel,
    Building,
    Road,
}

impl fmt::Display for WorldElementKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self {
            Self::District => "district",
            Self::Parcel => "parcel",
            Self::Building => "building",
            Self::Road => "road",
        };
        f.write_str(label)
    }
}
