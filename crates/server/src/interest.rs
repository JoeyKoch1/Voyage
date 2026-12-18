//! Interest management: a uniform spatial grid over actor positions plus a
//! per-viewer relevancy radius and byte budget.

use std::collections::HashMap;

use crate::Actor;

/// Uniform spatial grid over actor positions.
#[derive(Debug, Default)]
pub struct SpatialGrid {
    cell_size: f32,
    cells: HashMap<(i32, i32, i32), Vec<usize>>,
}

impl SpatialGrid {
    pub fn build(actors: &[Actor], cell_size: f32) -> Self {
        let mut grid = Self {
            cell_size: cell_size.max(1.0),
            cells: HashMap::new(),
        };
        for (index, actor) in actors.iter().enumerate() {
            grid.cells.entry(grid.key(actor.position)).or_default().push(index);
        }
        grid
    }

    fn key(&self, position: [f32; 3]) -> (i32, i32, i32) {
        (
            (position[0] / self.cell_size).floor() as i32,
            (position[1] / self.cell_size).floor() as i32,
            (position[2] / self.cell_size).floor() as i32,
        )
    }

    /// Indices of actors within `radius` of `position`.
    pub fn query(&self, position: [f32; 3], radius: f32) -> Vec<usize> {
        let mut result = Vec::new();
        let reach = (radius / self.cell_size).ceil() as i32;
        let center = self.key(position);
        for x in -reach..=reach {
            for y in -reach..=reach {
                for z in -reach..=reach {
                    if let Some(indexes) = self.cells.get(&(center.0 + x, center.1 + y, center.2 + z)) {
                        result.extend_from_slice(indexes);
                    }
                }
            }
        }
        result.sort_unstable();
        result
    }
}

/// Per-viewer relevancy with a byte budget.
#[derive(Debug, Clone, Copy)]
pub struct InterestManager {
    pub radius: f32,
    pub byte_budget: usize,
    pub cell_size: f32,
}

impl Default for InterestManager {
    fn default() -> Self {
        Self {
            radius: 15_000.0,
            byte_budget: 4096,
            cell_size: 2000.0,
        }
    }
}

impl InterestManager {
    /// Actors relevant to a viewer, nearest first, until the byte budget is used.
    pub fn relevant<'a>(&self, actors: &'a [Actor], viewer: [f32; 3]) -> Vec<&'a Actor> {
        let grid = SpatialGrid::build(actors, self.cell_size);
        let mut candidates: Vec<&Actor> = grid
            .query(viewer, self.radius)
            .into_iter()
            .filter_map(|index| actors.get(index))
            .filter(|actor| distance(actor.position, viewer) <= self.radius)
            .collect();

        candidates.sort_by(|a, b| {
            distance(a.position, viewer)
                .partial_cmp(&distance(b.position, viewer))
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        let mut budget = self.byte_budget;
        let mut result = Vec::new();
        for actor in candidates {
            let cost = estimate_update_bytes(actor);
            if cost > budget {
                continue;
            }
            budget -= cost;
            result.push(actor);
        }
        result
    }
}

pub fn distance(a: [f32; 3], b: [f32; 3]) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

/// Rough serialized size of one actor update.
pub fn estimate_update_bytes(actor: &Actor) -> usize {
    actor.properties.len() * 12 + 16
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Actor, ActorRole, Inventory, PropertyBag};

    fn actor(role: ActorRole, channel: u32, position: [f32; 3]) -> Actor {
        Actor {
            role,
            channel,
            instance_path: format!("/Game/Actor{channel}.Actor{channel}_C"),
            class_path: "/Script/FortniteGame.Actor".into(),
            dirty: false,
            eliminated: false,
            damage_accumulator: 0.0,
            position,
            properties: PropertyBag::default(),
            inventory: Inventory::default(),
        }
    }

    #[test]
    fn grid_returns_only_nearby_actors() {
        let actors = vec![
            actor(ActorRole::GameState, 0, [0.0, 0.0, 0.0]),
            actor(ActorRole::PlayerState, 2, [100.0, 0.0, 0.0]),
            actor(ActorRole::Pawn, 3, [50_000.0, 0.0, 0.0]),
        ];

        let grid = SpatialGrid::build(&actors, 2000.0);
        assert_eq!(grid.query([0.0, 0.0, 0.0], 500.0), [0, 1]);
        assert_eq!(grid.query([50_000.0, 0.0, 0.0], 500.0), [2]);
    }

    #[test]
    fn interest_filters_by_radius_and_budget() {
        let actors = vec![
            actor(ActorRole::GameState, 0, [0.0, 0.0, 0.0]),
            actor(ActorRole::PlayerState, 2, [100.0, 0.0, 0.0]),
            actor(ActorRole::Pawn, 3, [50_000.0, 0.0, 0.0]),
        ];

        let interest = InterestManager::default();
        let relevant = interest.relevant(&actors, [0.0, 0.0, 0.0]);
        assert_eq!(relevant.len(), 2);
        assert_eq!(relevant[0].channel, 0); // nearest first

        let tight = InterestManager { byte_budget: 16, ..Default::default() };
        assert_eq!(tight.relevant(&actors, [0.0, 0.0, 0.0]).len(), 1);
    }
}
