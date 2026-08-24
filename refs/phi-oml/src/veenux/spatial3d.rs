//! 3D spatial hash grid for O(1) local neighbor queries and ray-collision checks.
//!
//! `SpatialSystem3D` partitions continuous 3D space into uniform cubic cells,
//! enabling efficient spatial queries without scanning all entities.

use glam::Vec3;
use std::collections::HashMap;

use crate::error::PhiMlError;

/// An entry in the spatial grid representing a positioned entity with a bounding sphere.
#[derive(Debug, Clone)]
pub struct SpatialEntry {
    /// Unique identifier for this entity.
    pub id: u64,
    /// Position in 3D space.
    pub position: Vec3,
    /// Bounding sphere radius.
    pub radius: f32,
}

/// A 3D spatial hash grid for O(1) local neighbor queries.
///
/// Entities are stored in cells determined by floor-dividing their position by `cell_size`.
/// Neighbor queries check only adjacent cells within the query radius, avoiding full scans.
#[derive(Debug, Clone)]
pub struct SpatialSystem3D {
    cell_size: f32,
    cells: HashMap<(i32, i32, i32), Vec<SpatialEntry>>,
}

impl SpatialSystem3D {
    /// Create a new spatial system with the given cell size.
    ///
    /// # Errors
    ///
    /// Returns `PhiMlError::Config` if `cell_size` is not positive.
    pub fn new(cell_size: f32) -> Result<Self, PhiMlError> {
        if cell_size <= 0.0 {
            return Err(PhiMlError::Config {
                operation: "SpatialSystem3D::new".to_string(),
                message: format!("cell_size must be > 0, got {}", cell_size),
            });
        }
        Ok(Self {
            cell_size,
            cells: HashMap::new(),
        })
    }

    /// Compute grid coordinates for a 3D position.
    ///
    /// Each component is divided by `cell_size` and floored to produce integer cell indices.
    pub fn grid_coords(&self, pos: Vec3) -> (i32, i32, i32) {
        (
            (pos.x / self.cell_size).floor() as i32,
            (pos.y / self.cell_size).floor() as i32,
            (pos.z / self.cell_size).floor() as i32,
        )
    }

    /// Insert an entity into the grid.
    ///
    /// The entity is stored in the cell corresponding to its position.
    pub fn insert(&mut self, entry: SpatialEntry) {
        let coords = self.grid_coords(entry.position);
        self.cells.entry(coords).or_default().push(entry);
    }

    /// Remove an entity by ID, scanning all cells.
    ///
    /// Returns `true` if an entity with the given ID was found and removed.
    pub fn remove(&mut self, id: u64) -> bool {
        for bucket in self.cells.values_mut() {
            if let Some(pos) = bucket.iter().position(|e| e.id == id) {
                bucket.swap_remove(pos);
                return true;
            }
        }
        false
    }

    /// Query all entities within a radius of the target position.
    ///
    /// Checks adjacent cells that could contain entities within the query radius,
    /// then filters by Euclidean distance.
    pub fn query_neighbors(&self, position: Vec3, radius: f32) -> Vec<&SpatialEntry> {
        let mut results = Vec::new();

        // Determine the range of cells to check based on the query radius.
        let cells_to_check = (radius / self.cell_size).ceil() as i32;
        let center = self.grid_coords(position);

        for dx in -cells_to_check..=cells_to_check {
            for dy in -cells_to_check..=cells_to_check {
                for dz in -cells_to_check..=cells_to_check {
                    let cell = (center.0 + dx, center.1 + dy, center.2 + dz);
                    if let Some(bucket) = self.cells.get(&cell) {
                        for entry in bucket {
                            let dist = (entry.position - position).length();
                            if dist <= radius {
                                results.push(entry);
                            }
                        }
                    }
                }
            }
        }

        results
    }

    /// Perform a ray-collision check, returning the closest hit entity.
    ///
    /// Tests the ray against each entity's bounding sphere along the ray direction
    /// up to `max_distance`. Returns `Some((id, distance))` for the closest hit,
    /// or `None` if no intersection occurs.
    pub fn ray_cast(&self, origin: Vec3, direction: Vec3, max_distance: f32) -> Option<(u64, f32)> {
        let dir = direction.normalize_or_zero();
        if dir == Vec3::ZERO {
            return None;
        }

        let mut closest: Option<(u64, f32)> = None;

        // Walk cells along the ray. For simplicity and correctness, we check all
        // cells that the ray could pass through within max_distance.
        // Determine bounding box of the ray segment in grid space.
        let end = origin + dir * max_distance;
        let min_pos = origin.min(end);
        let max_pos = origin.max(end);

        let min_cell = self.grid_coords(min_pos - Vec3::splat(self.cell_size));
        let max_cell = self.grid_coords(max_pos + Vec3::splat(self.cell_size));

        for cx in min_cell.0..=max_cell.0 {
            for cy in min_cell.1..=max_cell.1 {
                for cz in min_cell.2..=max_cell.2 {
                    if let Some(bucket) = self.cells.get(&(cx, cy, cz)) {
                        for entry in bucket {
                            if let Some(t) =
                                ray_sphere_intersect(origin, dir, entry.position, entry.radius)
                            {
                                if t >= 0.0 && t <= max_distance {
                                    match closest {
                                        Some((_, best_t)) if t < best_t => {
                                            closest = Some((entry.id, t));
                                        }
                                        None => {
                                            closest = Some((entry.id, t));
                                        }
                                        _ => {}
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        closest
    }

    /// Get the cell size.
    pub fn cell_size(&self) -> f32 {
        self.cell_size
    }
}

/// Ray-sphere intersection test.
///
/// Returns the smallest non-negative `t` at which the ray `origin + t * direction`
/// intersects the sphere centered at `center` with the given `radius`, or `None`
/// if no intersection occurs.
fn ray_sphere_intersect(origin: Vec3, direction: Vec3, center: Vec3, radius: f32) -> Option<f32> {
    let oc = origin - center;
    let a = direction.dot(direction);
    let b = 2.0 * oc.dot(direction);
    let c = oc.dot(oc) - radius * radius;
    let discriminant = b * b - 4.0 * a * c;

    if discriminant < 0.0 {
        return None;
    }

    let sqrt_disc = discriminant.sqrt();
    let t1 = (-b - sqrt_disc) / (2.0 * a);
    let t2 = (-b + sqrt_disc) / (2.0 * a);

    // Return the smallest non-negative t.
    if t1 >= 0.0 {
        Some(t1)
    } else if t2 >= 0.0 {
        Some(t2)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_valid_cell_size() {
        let system = SpatialSystem3D::new(1.0);
        assert!(system.is_ok());
        assert_eq!(system.unwrap().cell_size(), 1.0);
    }

    #[test]
    fn test_new_zero_cell_size_fails() {
        let result = SpatialSystem3D::new(0.0);
        assert!(result.is_err());
        if let Err(PhiMlError::Config { operation, .. }) = result {
            assert_eq!(operation, "SpatialSystem3D::new");
        }
    }

    #[test]
    fn test_new_negative_cell_size_fails() {
        let result = SpatialSystem3D::new(-1.0);
        assert!(result.is_err());
    }

    #[test]
    fn test_grid_coords_positive() {
        let system = SpatialSystem3D::new(2.0).unwrap();
        assert_eq!(system.grid_coords(Vec3::new(3.0, 5.0, 7.0)), (1, 2, 3));
    }

    #[test]
    fn test_grid_coords_negative() {
        let system = SpatialSystem3D::new(2.0).unwrap();
        assert_eq!(
            system.grid_coords(Vec3::new(-1.0, -3.0, -5.0)),
            (-1, -2, -3)
        );
    }

    #[test]
    fn test_grid_coords_on_boundary() {
        let system = SpatialSystem3D::new(1.0).unwrap();
        // Exactly on boundary: floor(2.0/1.0) = 2
        assert_eq!(system.grid_coords(Vec3::new(2.0, 0.0, 0.0)), (2, 0, 0));
    }

    #[test]
    fn test_insert_and_query() {
        let mut system = SpatialSystem3D::new(1.0).unwrap();
        system.insert(SpatialEntry {
            id: 1,
            position: Vec3::new(0.5, 0.5, 0.5),
            radius: 0.1,
        });

        let results = system.query_neighbors(Vec3::new(0.5, 0.5, 0.5), 1.0);
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].id, 1);
    }

    #[test]
    fn test_query_empty_result() {
        let mut system = SpatialSystem3D::new(1.0).unwrap();
        system.insert(SpatialEntry {
            id: 1,
            position: Vec3::new(10.0, 10.0, 10.0),
            radius: 0.1,
        });

        let results = system.query_neighbors(Vec3::ZERO, 1.0);
        assert!(results.is_empty());
    }

    #[test]
    fn test_remove_existing() {
        let mut system = SpatialSystem3D::new(1.0).unwrap();
        system.insert(SpatialEntry {
            id: 42,
            position: Vec3::new(1.0, 2.0, 3.0),
            radius: 0.5,
        });

        assert!(system.remove(42));
        let results = system.query_neighbors(Vec3::new(1.0, 2.0, 3.0), 5.0);
        assert!(results.is_empty());
    }

    #[test]
    fn test_remove_nonexistent() {
        let mut system = SpatialSystem3D::new(1.0).unwrap();
        assert!(!system.remove(999));
    }

    #[test]
    fn test_ray_cast_hit() {
        let mut system = SpatialSystem3D::new(2.0).unwrap();
        system.insert(SpatialEntry {
            id: 1,
            position: Vec3::new(0.0, 0.0, 5.0),
            radius: 1.0,
        });

        let result = system.ray_cast(Vec3::ZERO, Vec3::new(0.0, 0.0, 1.0), 10.0);
        assert!(result.is_some());
        let (id, dist) = result.unwrap();
        assert_eq!(id, 1);
        assert!((dist - 4.0).abs() < 0.01); // sphere at z=5 with radius 1 → hit at z=4
    }

    #[test]
    fn test_ray_cast_miss() {
        let mut system = SpatialSystem3D::new(2.0).unwrap();
        system.insert(SpatialEntry {
            id: 1,
            position: Vec3::new(10.0, 10.0, 10.0),
            radius: 0.5,
        });

        let result = system.ray_cast(Vec3::ZERO, Vec3::new(0.0, 0.0, 1.0), 10.0);
        assert!(result.is_none());
    }

    #[test]
    fn test_ray_cast_closest_hit() {
        let mut system = SpatialSystem3D::new(2.0).unwrap();
        system.insert(SpatialEntry {
            id: 1,
            position: Vec3::new(0.0, 0.0, 5.0),
            radius: 0.5,
        });
        system.insert(SpatialEntry {
            id: 2,
            position: Vec3::new(0.0, 0.0, 3.0),
            radius: 0.5,
        });

        let result = system.ray_cast(Vec3::ZERO, Vec3::new(0.0, 0.0, 1.0), 10.0);
        assert!(result.is_some());
        let (id, _) = result.unwrap();
        assert_eq!(id, 2); // Entity 2 is closer
    }

    #[test]
    fn test_ray_cast_beyond_max_distance() {
        let mut system = SpatialSystem3D::new(2.0).unwrap();
        system.insert(SpatialEntry {
            id: 1,
            position: Vec3::new(0.0, 0.0, 20.0),
            radius: 1.0,
        });

        let result = system.ray_cast(Vec3::ZERO, Vec3::new(0.0, 0.0, 1.0), 10.0);
        assert!(result.is_none());
    }

    #[test]
    fn test_ray_cast_zero_direction() {
        let mut system = SpatialSystem3D::new(1.0).unwrap();
        system.insert(SpatialEntry {
            id: 1,
            position: Vec3::new(0.0, 0.0, 5.0),
            radius: 1.0,
        });

        let result = system.ray_cast(Vec3::ZERO, Vec3::ZERO, 10.0);
        assert!(result.is_none());
    }
}
