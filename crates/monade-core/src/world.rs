//! Bounded, immutable object-centric scene snapshots for procedural vision.
//! Each object has a translated local frame. Scene coordinates and simulation
//! ticks have no implicit mapping to the D34 address lanes or to real time.

use crate::relation::World;
use std::collections::BTreeMap;
use std::sync::Arc;

/// Maximum live objects per snapshot (including inherited objects).
pub const MAX_OBJECTS: usize = 256;
/// Maximum private snapshot layers before an explicit anchor is needed.
pub const MAX_DEPTH: u8 = 8;
/// Largest square side of an observation.
pub const MAX_SIDE: u8 = 64;

/// Caller-assigned identity, stable across movement and world forks.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct ObjectId(pub u32);

/// Integer solids sampled at voxel centers in the object's local frame.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Shape {
    /// An axis-aligned cube with equal half-extents.
    Cube,
    /// Euclidean ball with a closed boundary.
    Ball,
}

/// Parametric description in scene coordinates, independent of object identity.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Object {
    /// Local origin of the object in world coordinates.
    pub center: [i16; 3],
    /// Local radius in voxels, zero for a single point and at most seven.
    pub radius: u8,
    /// Nonzero grey level; zero is reserved for background.
    pub shade: u8,
    /// Occupancy rule in the local frame.
    pub shape: Shape,
}

impl Object {
    fn validate(self) -> Result<(), &'static str> {
        if self.radius > 7 || self.shade == 0 {
            return Err("invalid radius or background-coloured object");
        }
        Ok(())
    }
}

/// One snapshot operation. A batch may write each identity at most once.
#[derive(Clone, Copy, Debug)]
pub enum Edit {
    /// Insert or replace the object's description under a stable identity.
    Put(ObjectId, Object),
    /// Remove an existing object from this world.
    Remove(ObjectId),
}

#[derive(Debug)]
struct Snapshot {
    world: World,
    tick: i64,
    depth: u8,
    live: usize,
    parent: Option<Scene>,
    // Tombstones hide inherited objects.
    objects: BTreeMap<ObjectId, Option<Object>>,
}

/// An immutable snapshot. Clones share their base and preserve exact history.
#[derive(Clone, Debug)]
pub struct Scene(Arc<Snapshot>);

impl Scene {
    /// Start a scene from a unique collection of live objects.
    pub fn new(
        world: World,
        tick: i64,
        objects: &[(ObjectId, Object)],
    ) -> Result<Self, &'static str> {
        if objects.len() > MAX_OBJECTS {
            return Err("scene exceeds live object limit");
        }
        let mut map = BTreeMap::new();
        for &(id, object) in objects {
            object.validate()?;
            if map.insert(id, Some(object)).is_some() {
                return Err("duplicate scene object");
            }
        }
        Ok(Self(Arc::new(Snapshot {
            world,
            tick,
            live: map.len(),
            depth: 0,
            parent: None,
            objects: map,
        })))
    }

    /// Exact provenance world of this snapshot.
    pub fn world(&self) -> World {
        self.0.world
    }
    /// Simulation tick within the world.
    pub fn tick(&self) -> i64 {
        self.0.tick
    }

    /// Resolve an identity through at most eight private layers and the anchor.
    pub fn object(&self, id: ObjectId) -> Option<Object> {
        match self.0.objects.get(&id) {
            Some(entry) => *entry,
            None => self.0.parent.as_ref()?.object(id),
        }
    }

    /// Closest retained snapshot preceding this event or fork.
    pub fn parent(&self) -> Option<&Scene> {
        self.0.parent.as_ref()
    }

    fn layer(
        &self,
        world: World,
        tick: i64,
        objects: BTreeMap<ObjectId, Option<Object>>,
        live: usize,
    ) -> Result<Self, &'static str> {
        if self.0.depth >= MAX_DEPTH {
            return Err("scene history full; anchor the current snapshot before extending it");
        }
        Ok(Self(Arc::new(Snapshot {
            world,
            tick,
            depth: self.0.depth + 1,
            parent: Some(self.clone()),
            objects,
            live,
        })))
    }

    /// Freeze the current visible state into a new depth-zero base. The caller
    /// can retain the original snapshot to preserve its event history.
    pub fn anchor(&self) -> Self {
        let objects = self
            .objects()
            .into_iter()
            .map(|(id, object)| (id, Some(object)))
            .collect();
        Self(Arc::new(Snapshot {
            world: self.world(),
            tick: self.tick(),
            depth: 0,
            live: self.0.live,
            parent: None,
            objects,
        }))
    }

    /// Start an isolated imagined world at the parent's tick. The caller
    /// assigns fresh IDs across independent lineages; ancestor reuse is rejected.
    pub fn fork(&self, id: u32) -> Result<Self, &'static str> {
        let world = World::Imagined(id);
        if std::iter::successors(Some(self), |s| s.parent()).any(|s| s.world() == world) {
            return Err("imagined world ID already in ancestry");
        }
        self.layer(world, self.tick(), BTreeMap::new(), self.0.live)
    }

    /// Advance the same world to a strictly later tick with up to eight edits.
    /// Validation and publication cover the entire batch.
    pub fn advance(&self, tick: i64, edits: &[Edit]) -> Result<Self, &'static str> {
        if tick <= self.tick() || edits.len() > 8 {
            return Err("expected a later tick and at most eight edits");
        }
        let mut delta = BTreeMap::new();
        let mut live = self.0.live;
        for edit in edits {
            let (id, value) = match *edit {
                Edit::Put(id, object) => {
                    object.validate()?;
                    (id, Some(object))
                }
                Edit::Remove(id) => (id, None),
            };
            if delta.insert(id, value).is_some() {
                return Err("duplicate edit in scene event");
            }
            match (self.object(id), value) {
                (Some(_), None) => live -= 1,
                (None, None) => return Err("cannot remove missing object"),
                (None, Some(_)) => live += 1,
                _ => {}
            }
        }
        if live > MAX_OBJECTS {
            return Err("scene exceeds live object limit");
        }
        self.layer(self.world(), tick, delta, live)
    }

    /// Materialize visible identity/description pairs in stable ID order.
    pub fn objects(&self) -> BTreeMap<ObjectId, Object> {
        let mut live = self.parent().map(Scene::objects).unwrap_or_default();
        for (&id, &value) in &self.0.objects {
            match value {
                Some(object) => {
                    live.insert(id, object);
                }
                None => {
                    live.remove(&id);
                }
            }
        }
        live
    }

    /// Orthographic grayscale observation, row-major. Rays start at the view
    /// plane and travel in its positive depth direction. Nearest occupied voxel
    /// wins; equal depth uses smaller object ID. Only pixel values are exposed.
    pub fn render(&self, view: View) -> Result<Vec<u8>, &'static str> {
        if !(1..=MAX_SIDE).contains(&view.width) || !(1..=MAX_SIDE).contains(&view.height) {
            return Err("observation dimensions out of bounds");
        }
        let size = usize::from(view.width) * usize::from(view.height);
        let mut pixels = vec![0; size];
        let mut depths = vec![i32::MAX; size];
        let [u, v, w] = match view.axis {
            ViewAxis::Front => [0, 1, 2],
            ViewAxis::Side => [2, 1, 0],
            ViewAxis::Top => [0, 2, 1],
        };
        for (_, object) in self.objects() {
            let local = |i: usize| i32::from(object.center[i]) - i32::from(view.origin[i]);
            let (x, y, z) = (local(u), local(v), local(w));
            let r = i32::from(object.radius);
            for row in (y - r).max(0)..=(y + r).min(i32::from(view.height) - 1) {
                for col in (x - r).max(0)..=(x + r).min(i32::from(view.width) - 1) {
                    let half_depth = match object.shape {
                        Shape::Cube => r,
                        Shape::Ball => {
                            let remaining = r * r - (row - y).pow(2) - (col - x).pow(2);
                            if remaining < 0 {
                                continue;
                            }
                            remaining.isqrt()
                        }
                    };
                    if z + half_depth < 0 {
                        continue;
                    }
                    let front = (z - half_depth).max(0);
                    let index = row as usize * usize::from(view.width) + col as usize;
                    if front < depths[index] {
                        pixels[index] = object.shade;
                        depths[index] = front;
                    }
                }
            }
        }
        Ok(pixels)
    }
}

/// Plane axes and direction of increasing ray depth.
#[derive(Clone, Copy, Debug)]
pub enum ViewAxis {
    /// Image x/y; depth +z.
    Front,
    /// Image z/y; depth +x.
    Side,
    /// Image x/z; depth +y.
    Top,
}

/// Translation and dimensions of an orthographic pixel grid.
#[derive(Clone, Copy, Debug)]
pub struct View {
    /// World coordinate of the upper left pixel on the clipping plane.
    pub origin: [i16; 3],
    /// Orientation of the grid.
    pub axis: ViewAxis,
    /// Number of columns, at most 64.
    pub width: u8,
    /// Number of rows, at most 64.
    pub height: u8,
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ball(x: i16, z: i16) -> Object {
        Object {
            center: [x, 1, z],
            radius: 1,
            shade: 40,
            shape: Shape::Ball,
        }
    }
    fn view() -> View {
        View {
            origin: [0; 3],
            axis: ViewAxis::Front,
            width: 3,
            height: 3,
        }
    }

    #[test]
    fn exact_forks_tombstones_history_and_reanchoring() {
        let id = ObjectId(1);
        let base = Scene::new(World::External, 6, &[(id, ball(1, 2))]).unwrap();
        let fork = base.fork(3).unwrap();
        let branch = fork.advance(8, &[Edit::Put(id, ball(2, 2))]).unwrap();
        let absent = branch.advance(10, &[Edit::Remove(id)]).unwrap();
        assert_eq!(base.object(id), Some(ball(1, 2)));
        assert_eq!(absent.object(id), None);
        assert_eq!(absent.parent().unwrap().object(id), Some(ball(2, 2)));
        assert_eq!(branch.anchor().objects(), branch.objects());
        assert_eq!(absent.anchor().objects(), absent.objects());
        assert_eq!(absent.world(), World::Imagined(3));
        assert!(absent.fork(3).is_err());
        assert!(branch.advance(8, &[]).is_err());
        assert!(branch.advance(7, &[]).is_err());
        assert!(branch
            .advance(9, &[Edit::Remove(id), Edit::Remove(id)])
            .is_err());
        let mut full = base;
        for t in 0..MAX_DEPTH {
            full = full.advance(7 + i64::from(t), &[]).unwrap();
        }
        assert!(full.advance(100, &[]).is_err());
        assert!(full.anchor().advance(100, &[]).is_ok());
    }
    #[test]
    fn bounded_sparse_scene_validates_entire_event() {
        let rows: Vec<_> = (0..MAX_OBJECTS as u32)
            .map(|i| (ObjectId(i), ball(1, 2)))
            .collect();
        let full = Scene::new(World::External, 0, &rows).unwrap();
        assert!(full
            .advance(1, &[Edit::Put(ObjectId(999), ball(2, 3))])
            .is_err());
        assert!(full
            .advance(
                1,
                &[
                    Edit::Put(ObjectId(999), ball(2, 3)),
                    Edit::Remove(ObjectId(0))
                ]
            )
            .is_ok());
        assert!(full.advance(1, &[Edit::Remove(ObjectId(999))]).is_err());
        assert!(full
            .advance(
                1,
                &[Edit::Put(
                    ObjectId(999),
                    Object {
                        radius: 8,
                        ..ball(2, 3)
                    }
                )]
            )
            .is_err());
        assert!(full.advance(1, &[Edit::Remove(ObjectId(0)); 9]).is_err());
        assert!(full
            .render(View {
                width: 65,
                ..view()
            })
            .is_err());
        assert!(full
            .render(View {
                height: 0,
                ..view()
            })
            .is_err());
    }
    #[test]
    fn voxel_observation_depth_and_clipping() {
        let front = ball(1, 2);
        let back = Object {
            shade: 80,
            shape: Shape::Cube,
            ..ball(1, 6)
        };
        let base = Scene::new(
            World::External,
            0,
            &[(ObjectId(1), back), (ObjectId(2), front)],
        )
        .unwrap();
        assert_eq!(
            base.render(view()).unwrap(),
            [80, 40, 80, 40, 40, 40, 80, 40, 80]
        );
        assert_eq!(
            base.render(View {
                origin: [0, 0, 4],
                ..view()
            })
            .unwrap(),
            [80; 9]
        );
        assert_eq!(
            base.render(View {
                origin: [0, 0, 8],
                ..view()
            })
            .unwrap(),
            [0; 9]
        );
        // A camera cutting into the front ball sees its remaining voxels.
        assert_eq!(
            base.render(View {
                origin: [0, 0, 3],
                ..view()
            })
            .unwrap(),
            [80, 80, 80, 80, 40, 80, 80, 80, 80]
        );
    }
    #[test]
    fn projection_changes_plane_and_handles_extreme_translations() {
        let obj = Object {
            center: [1, 2, 3],
            radius: 0,
            ..ball(1, 2)
        };
        let base = Scene::new(World::External, 0, &[(ObjectId(66), obj)]).unwrap();
        let v = View {
            width: 5,
            height: 5,
            ..view()
        };
        for (axis, col, row) in [
            (ViewAxis::Front, 1, 2),
            (ViewAxis::Side, 3, 2),
            (ViewAxis::Top, 1, 3),
        ] {
            let pixels = base.render(View { axis, ..v }).unwrap();
            assert_eq!(pixels.iter().filter(|&&p| p != 0).count(), 1);
            assert_eq!(pixels[row * 5 + col], 40);
        }
        assert_eq!(
            base.render(View {
                origin: [i16::MIN; 3],
                ..v
            })
            .unwrap(),
            [0; 25]
        );
    }
}
