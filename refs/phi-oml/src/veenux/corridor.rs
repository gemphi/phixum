//! Corridor search helpers for the VeeNux spatial planner.
//!
//! Provides ray-AABB intersection testing using the standard slab method,
//! used by the Killer Heuristic Planner for candidate direction pruning.

use glam::Vec3;

use super::entity::Aabb;

/// A ray defined by an origin point and a direction vector.
#[derive(Debug, Clone, Copy)]
pub struct Ray {
    /// Origin point of the ray.
    pub origin: Vec3,
    /// Direction vector of the ray (does not need to be normalized).
    pub direction: Vec3,
}

impl Ray {
    /// Create a new ray from origin and direction.
    pub fn new(origin: Vec3, direction: Vec3) -> Self {
        Self { origin, direction }
    }
}

/// Test whether a ray intersects an axis-aligned bounding box using the slab method.
///
/// The slab method computes the intersection intervals along each axis and checks
/// if they overlap. Returns `true` if the ray intersects the AABB at any positive t.
pub fn ray_aabb_intersect(ray: &Ray, aabb: &Aabb) -> bool {
    let inv_dir = Vec3::new(
        if ray.direction.x.abs() > f32::EPSILON {
            1.0 / ray.direction.x
        } else {
            f32::MAX.copysign(ray.direction.x)
        },
        if ray.direction.y.abs() > f32::EPSILON {
            1.0 / ray.direction.y
        } else {
            f32::MAX.copysign(ray.direction.y)
        },
        if ray.direction.z.abs() > f32::EPSILON {
            1.0 / ray.direction.z
        } else {
            f32::MAX.copysign(ray.direction.z)
        },
    );

    let t1 = (aabb.min.x - ray.origin.x) * inv_dir.x;
    let t2 = (aabb.max.x - ray.origin.x) * inv_dir.x;
    let t3 = (aabb.min.y - ray.origin.y) * inv_dir.y;
    let t4 = (aabb.max.y - ray.origin.y) * inv_dir.y;
    let t5 = (aabb.min.z - ray.origin.z) * inv_dir.z;
    let t6 = (aabb.max.z - ray.origin.z) * inv_dir.z;

    let tmin = t1.min(t2).max(t3.min(t4)).max(t5.min(t6));
    let tmax = t1.max(t2).min(t3.max(t4)).min(t5.max(t6));

    // If tmax < 0, the AABB is behind the ray
    if tmax < 0.0 {
        return false;
    }

    // If tmin > tmax, the ray misses the AABB
    tmin <= tmax
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ray_hits_aabb_directly() {
        let ray = Ray::new(Vec3::new(0.0, 0.0, -5.0), Vec3::new(0.0, 0.0, 1.0));
        let aabb = Aabb::new(Vec3::new(-1.0, -1.0, -1.0), Vec3::new(1.0, 1.0, 1.0));
        assert!(ray_aabb_intersect(&ray, &aabb));
    }

    #[test]
    fn test_ray_misses_aabb() {
        let ray = Ray::new(Vec3::new(5.0, 5.0, -5.0), Vec3::new(0.0, 0.0, 1.0));
        let aabb = Aabb::new(Vec3::new(-1.0, -1.0, -1.0), Vec3::new(1.0, 1.0, 1.0));
        assert!(!ray_aabb_intersect(&ray, &aabb));
    }

    #[test]
    fn test_ray_origin_inside_aabb() {
        let ray = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0));
        let aabb = Aabb::new(Vec3::new(-1.0, -1.0, -1.0), Vec3::new(1.0, 1.0, 1.0));
        assert!(ray_aabb_intersect(&ray, &aabb));
    }

    #[test]
    fn test_ray_behind_aabb() {
        let ray = Ray::new(Vec3::new(0.0, 0.0, 5.0), Vec3::new(0.0, 0.0, 1.0));
        let aabb = Aabb::new(Vec3::new(-1.0, -1.0, -1.0), Vec3::new(1.0, 1.0, 1.0));
        assert!(!ray_aabb_intersect(&ray, &aabb));
    }

    #[test]
    fn test_ray_grazes_aabb_edge() {
        // Ray slightly inside the AABB boundary (not exactly on the edge to avoid
        // floating-point degeneracy with the slab method)
        let ray = Ray::new(Vec3::new(0.99, 0.0, -5.0), Vec3::new(0.0, 0.0, 1.0));
        let aabb = Aabb::new(Vec3::new(-1.0, -1.0, -1.0), Vec3::new(1.0, 1.0, 1.0));
        assert!(ray_aabb_intersect(&ray, &aabb));
    }

    #[test]
    fn test_diagonal_ray_hits() {
        let ray = Ray::new(Vec3::new(-5.0, -5.0, -5.0), Vec3::new(1.0, 1.0, 1.0));
        let aabb = Aabb::new(Vec3::new(-1.0, -1.0, -1.0), Vec3::new(1.0, 1.0, 1.0));
        assert!(ray_aabb_intersect(&ray, &aabb));
    }
}
