use ecosim_core::{SimTime, ValidatedWorld, WorldDefinition};

/// Minimal mutable simulation state anchored to a validated world definition.
#[derive(Debug, Clone, PartialEq)]
pub struct WorldState {
    time: SimTime,
    seed: u64,
    world: ValidatedWorld,
}

impl WorldState {
    /// Initializes a new [`WorldState`] exclusively from a [`ValidatedWorld`].
    #[must_use]
    pub fn from_definition(world: ValidatedWorld) -> Self {
        let seed = world.definition().seed;
        Self {
            time: SimTime(0),
            seed,
            world,
        }
    }

    /// Returns the current simulation tick.
    #[must_use]
    pub const fn time(&self) -> SimTime {
        self.time
    }

    /// Returns the deterministic seed associated with this world state.
    #[must_use]
    pub const fn seed(&self) -> u64 {
        self.seed
    }

    /// Returns the underlying validated world wrapper.
    #[must_use]
    pub const fn world(&self) -> &ValidatedWorld {
        &self.world
    }

    /// Returns the underlying immutable [`WorldDefinition`].
    #[must_use]
    pub const fn definition(&self) -> &WorldDefinition {
        self.world.definition()
    }
}

#[cfg(test)]
mod tests {
    use ecosim_core::load_and_validate_str;

    use super::*;

    const MODERN_TOWN_JSON: &str = include_str!("../../../scenarios/modern-town/world.json");

    #[test]
    fn initializes_world_state_from_validated_world() {
        let validated =
            load_and_validate_str(MODERN_TOWN_JSON).expect("modern-town fixture should validate");
        let state = WorldState::from_definition(validated);

        assert_eq!(state.time(), SimTime(0));
        assert_eq!(state.seed(), 42);
        assert_eq!(state.definition().world_id, "modern-town-prototype");
    }
}
