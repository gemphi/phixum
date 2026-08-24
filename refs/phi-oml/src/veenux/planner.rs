//! Killer Heuristic Planner — chess-inspired path pruning for spatial navigation.
//!
//! The planner remembers collision coordinates (killer moves) and uses them to
//! instantly prune candidate directions that would lead to known hazards. This
//! two-phase approach first checks killer zones, then sweeps remaining candidates
//! against all obstacle bounding boxes.

use glam::Vec3;

use super::corridor::{ray_aabb_intersect, Ray};
use super::entity::Aabb;

/// Killer Heuristic Planner for spatial navigation.
///
/// Inspired by the killer heuristic in chess engines, this planner records
/// collision coordinates and uses them to prune candidate navigation directions
/// before performing full obstacle intersection tests.
#[derive(Debug, Clone)]
pub struct KillerHeuristicPlanner {
    /// Recorded killer coordinates in most-recent-first order.
    pub(crate) killer_coordinates: Vec<Vec3>,
    /// Maximum number of killer coordinates to retain.
    pub(crate) max_killers: usize,
    /// Distance threshold for recording a collision as a killer coordinate.
    pub(crate) kill_threshold: f32,
}

impl KillerHeuristicPlanner {
    /// Create a new planner with default settings (max 8 killers, 1.5 unit threshold).
    pub fn new() -> Self {
        Self {
            killer_coordinates: Vec::new(),
            max_killers: 8,
            kill_threshold: 1.5,
        }
    }

    /// Record a collision at the given position if it is closer than the kill threshold.
    ///
    /// Collisions are stored in most-recent-first order. If the list exceeds
    /// `max_killers`, the oldest entry is dropped.
    pub fn record_collision(&mut self, position: Vec3, distance: f32) {
        if distance < self.kill_threshold {
            self.killer_coordinates.insert(0, position);
            if self.killer_coordinates.len() > self.max_killers {
                self.killer_coordinates.pop();
            }
        }
    }

    /// Find the safest corridor from a set of candidate directions.
    ///
    /// Two-phase search:
    /// 1. For each candidate, cast a ray from the origin toward the candidate.
    ///    If the ray intersects any killer zone AABB, prune immediately.
    /// 2. For remaining candidates, check ray-AABB intersection against all
    ///    obstacle bounding boxes.
    ///
    /// If all candidates are pruned, returns the target direction as a fallback.
    /// Otherwise, returns the first unpruned candidate.
    pub fn find_safest_corridor(
        &self,
        candidates: &[Vec3],
        target: Vec3,
        obstacles: &[Aabb],
    ) -> Vec3 {
        if candidates.is_empty() {
            return target.normalize_or_zero();
        }

        // Build killer zone AABBs around each killer coordinate
        let killer_aabbs: Vec<Aabb> = self
            .killer_coordinates
            .iter()
            .map(|&pos| {
                let half = Vec3::splat(self.kill_threshold);
                Aabb::new(pos - half, pos + half)
            })
            .collect();

        let mut surviving_candidates: Vec<Vec3> = Vec::new();

        for &candidate in candidates {
            let direction = candidate.normalize_or_zero();
            if direction == Vec3::ZERO {
                continue;
            }

            let ray = Ray::new(Vec3::ZERO, direction);

            // Phase 1: Check against killer zones
            let mut pruned = false;
            for killer_aabb in &killer_aabbs {
                if ray_aabb_intersect(&ray, killer_aabb) {
                    pruned = true;
                    break;
                }
            }

            if !pruned {
                surviving_candidates.push(candidate);
            }
        }

        // Phase 2: Check surviving candidates against obstacle bounding boxes
        let mut final_candidates: Vec<Vec3> = Vec::new();

        for &candidate in &surviving_candidates {
            let direction = candidate.normalize_or_zero();
            let ray = Ray::new(Vec3::ZERO, direction);

            let mut blocked = false;
            for obstacle in obstacles {
                if ray_aabb_intersect(&ray, obstacle) {
                    blocked = true;
                    break;
                }
            }

            if !blocked {
                final_candidates.push(candidate);
            }
        }

        // If all pruned, return target direction as fallback
        if final_candidates.is_empty() {
            target.normalize_or_zero()
        } else {
            // Select the candidate closest to the target (goal-biased selection)
            final_candidates
                .into_iter()
                .min_by(|a, b| {
                    let dist_a = (*a - target).length_squared();
                    let dist_b = (*b - target).length_squared();
                    dist_a
                        .partial_cmp(&dist_b)
                        .unwrap_or(std::cmp::Ordering::Equal)
                })
                .unwrap_or_else(|| target.normalize_or_zero())
        }
    }

    /// Get the current killer coordinates.
    pub fn killer_coordinates(&self) -> &[Vec3] {
        &self.killer_coordinates
    }

    /// Get the maximum number of killer coordinates.
    pub fn max_killers(&self) -> usize {
        self.max_killers
    }

    /// Get the kill threshold distance.
    pub fn kill_threshold(&self) -> f32 {
        self.kill_threshold
    }
}

impl Default for KillerHeuristicPlanner {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_record_collision_within_threshold() {
        let mut planner = KillerHeuristicPlanner::new();
        planner.record_collision(Vec3::new(1.0, 0.0, 1.0), 1.0);
        assert_eq!(planner.killer_coordinates.len(), 1);
        assert_eq!(planner.killer_coordinates[0], Vec3::new(1.0, 0.0, 1.0));
    }

    #[test]
    fn test_record_collision_beyond_threshold() {
        let mut planner = KillerHeuristicPlanner::new();
        planner.record_collision(Vec3::new(5.0, 0.0, 5.0), 2.0);
        assert_eq!(planner.killer_coordinates.len(), 0);
    }

    #[test]
    fn test_record_collision_most_recent_first() {
        let mut planner = KillerHeuristicPlanner::new();
        planner.record_collision(Vec3::new(1.0, 0.0, 0.0), 1.0);
        planner.record_collision(Vec3::new(2.0, 0.0, 0.0), 1.0);
        planner.record_collision(Vec3::new(3.0, 0.0, 0.0), 1.0);
        assert_eq!(planner.killer_coordinates[0], Vec3::new(3.0, 0.0, 0.0));
        assert_eq!(planner.killer_coordinates[1], Vec3::new(2.0, 0.0, 0.0));
        assert_eq!(planner.killer_coordinates[2], Vec3::new(1.0, 0.0, 0.0));
    }

    #[test]
    fn test_max_killers_limit() {
        let mut planner = KillerHeuristicPlanner::new();
        for i in 0..10 {
            planner.record_collision(Vec3::new(i as f32, 0.0, 0.0), 1.0);
        }
        assert_eq!(planner.killer_coordinates.len(), 8);
        // Most recent should be first
        assert_eq!(planner.killer_coordinates[0], Vec3::new(9.0, 0.0, 0.0));
    }

    #[test]
    fn test_find_safest_corridor_no_obstacles() {
        let planner = KillerHeuristicPlanner::new();
        let candidates = vec![Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0)];
        let target = Vec3::new(1.0, 0.0, 1.0);
        let result = planner.find_safest_corridor(&candidates, target, &[]);
        assert_eq!(result, Vec3::new(1.0, 0.0, 0.0));
    }

    #[test]
    fn test_find_safest_corridor_all_pruned_returns_target() {
        let mut planner = KillerHeuristicPlanner::new();
        // Record killer at the origin area so all directions are blocked
        planner.record_collision(Vec3::new(1.0, 0.0, 0.0), 0.5);
        planner.record_collision(Vec3::new(0.0, 0.0, 1.0), 0.5);

        let candidates = vec![Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0)];
        let target = Vec3::new(0.0, 1.0, 0.0);
        let obstacles = vec![
            // Block any remaining candidates
            Aabb::new(Vec3::new(-2.0, -2.0, -2.0), Vec3::new(2.0, 2.0, 2.0)),
        ];
        let result = planner.find_safest_corridor(&candidates, target, &obstacles);
        // Should return normalized target direction
        let expected = target.normalize();
        assert!((result - expected).length() < 1e-5);
    }

    #[test]
    fn test_find_safest_corridor_empty_candidates() {
        let planner = KillerHeuristicPlanner::new();
        let target = Vec3::new(1.0, 0.0, 1.0);
        let result = planner.find_safest_corridor(&[], target, &[]);
        let expected = target.normalize();
        assert!((result - expected).length() < 1e-5);
    }

    #[test]
    fn test_killer_prunes_candidate() {
        let mut planner = KillerHeuristicPlanner::new();
        // Place a killer directly in the +X direction
        planner.record_collision(Vec3::new(3.0, 0.0, 0.0), 1.0);

        let candidates = vec![
            Vec3::new(1.0, 0.0, 0.0), // Should be pruned by killer
            Vec3::new(0.0, 0.0, 1.0), // Should survive
        ];
        let target = Vec3::new(1.0, 0.0, 1.0);
        let result = planner.find_safest_corridor(&candidates, target, &[]);
        assert_eq!(result, Vec3::new(0.0, 0.0, 1.0));
    }
}
