//! Face Sets and Polygroups Management Engine (ZBrush Polygroup / Blender Face Set style).
//!
//! Provides topological isolation, per-face grouping, colored overlays, and automasking
//! for high-density digital sculpting. Artists can partition a creature or hard-surface asset
//! into distinct functional regions (e.g., lips, eyelids, fingers, armor plates) to sculpt
//! without bleeding deformations into adjacent geometric features.

use std::collections::{HashMap, HashSet};

use crate::mesh::{FaceKey, Mesh};

/// Pre-configured high-contrast color palette for visual distinction between Face Sets.
pub const PALETTE: [[f32; 4]; 12] = [
    [0.92, 0.34, 0.34, 0.85], // Crimson Coral
    [0.26, 0.65, 0.96, 0.85], // Azure Sky
    [0.30, 0.82, 0.45, 0.85], // Emerald Mint
    [0.95, 0.77, 0.25, 0.85], // Amber Gold
    [0.72, 0.42, 0.91, 0.85], // Royal Violet
    [0.96, 0.52, 0.21, 0.85], // Vibrant Tangerine
    [0.20, 0.85, 0.80, 0.85], // Bright Turquoise
    [0.92, 0.38, 0.67, 0.85], // Hot Pink
    [0.55, 0.78, 0.25, 0.85], // Lime Citrus
    [0.40, 0.50, 0.90, 0.85], // Cobalt Blue
    [0.85, 0.60, 0.45, 0.85], // Warm Terracotta
    [0.60, 0.65, 0.75, 0.85], // Slate Steel
];

/// A distinct topological face grouping with assigned visual color and visibility state.
#[derive(Debug, Clone, PartialEq)]
pub struct FaceSet {
    /// Unique numerical identifier.
    pub id: u32,
    /// User-friendly label (e.g. "Upper Lip", "Forearm", "Armor Plating").
    pub name: String,
    /// RGBA tint color for viewport rendering.
    pub color: [f32; 4],
    /// When false, faces belonging to this set are hidden from viewport and raycasting.
    pub is_visible: bool,
    /// When true, faces belonging to this set are locked and immune to sculpting brush strokes.
    pub is_masked: bool,
}

impl FaceSet {
    /// Constructs a new FaceSet with the given ID, label, and tint color.
    pub fn new(id: u32, name: &str, color: [f32; 4]) -> Self {
        Self {
            id,
            name: name.to_string(),
            color,
            is_visible: true,
            is_masked: false,
        }
    }
}

/// Registry managing per-face assignments, face set definitions, and topological operations.
#[derive(Debug, Clone, Default)]
pub struct FaceSetRegistry {
    /// Mapping from half-edge mesh face keys to their owning FaceSet identifier.
    pub assignments: HashMap<FaceKey, u32>,
    /// Catalogue of defined face sets.
    pub sets: Vec<FaceSet>,
    /// Next available auto-incrementing ID.
    next_id: u32,
    /// Active FaceSet targeted for selection, brush isolation, or automasking.
    pub active_set_id: Option<u32>,
}

/// Helper to retrieve all faces adjacent to a face across shared edge twins.
fn face_neighbors(mesh: &Mesh, face: FaceKey) -> Vec<FaceKey> {
    let mut neighbors = Vec::new();
    for he_key in mesh.face_half_edges(face) {
        if let Some(he) = mesh.half_edges.get(he_key) {
            let twin_key = he.twin;
            if let Some(twin_he) = mesh.half_edges.get(twin_key) {
                if let Some(adj_face) = twin_he.face {
                    neighbors.push(adj_face);
                }
            }
        }
    }
    neighbors
}

impl FaceSetRegistry {
    /// Creates an empty FaceSetRegistry.
    pub fn new() -> Self {
        Self {
            assignments: HashMap::new(),
            sets: Vec::new(),
            next_id: 1,
            active_set_id: None,
        }
    }

    /// Creates and registers a new FaceSet, automatically selecting a palette color if not provided.
    pub fn create_set(&mut self, name: &str, custom_color: Option<[f32; 4]>) -> u32 {
        let id = self.next_id;
        self.next_id += 1;
        let color_index = (id as usize - 1) % PALETTE.len();
        let color = custom_color.unwrap_or(PALETTE[color_index]);

        let face_set = FaceSet::new(id, name, color);
        self.sets.push(face_set);
        self.active_set_id = Some(id);
        id
    }

    /// Assigns a batch of faces to a given FaceSet ID.
    pub fn assign_faces(&mut self, faces: impl IntoIterator<Item = FaceKey>, set_id: u32) {
        if !self.sets.iter().any(|s| s.id == set_id) {
            return;
        }
        for face in faces {
            self.assignments.insert(face, set_id);
        }
    }

    /// Returns the FaceSet ID assigned to a face, if any.
    #[must_use]
    pub fn get_face_set(&self, face: FaceKey) -> Option<u32> {
        self.assignments.get(&face).copied()
    }

    /// Returns all FaceKeys assigned to a given FaceSet ID.
    pub fn faces_in_set(&self, set_id: u32) -> Vec<FaceKey> {
        self.assignments
            .iter()
            .filter_map(|(&k, &v)| if v == set_id { Some(k) } else { None })
            .collect()
    }

    /// Checks if a face is permitted for sculpting under active FaceSet automasking.
    /// If FaceSet automasking is active and the face belongs to a different set, returns false.
    pub fn allows_stroke(&self, face: FaceKey, active_id: u32) -> bool {
        match self.assignments.get(&face) {
            Some(&id) => id == active_id,
            None => false,
        }
    }

    /// Isolates a FaceSet by setting its visibility to true and all others to false.
    pub fn isolate_set(&mut self, set_id: u32) {
        for set in &mut self.sets {
            set.is_visible = set.id == set_id;
        }
    }

    /// Restores visibility for all defined FaceSets.
    pub fn show_all(&mut self) {
        for set in &mut self.sets {
            set.is_visible = true;
        }
    }

    /// Inverts the visibility states across all defined FaceSets.
    pub fn invert_visibility(&mut self) {
        for set in &mut self.sets {
            set.is_visible = !set.is_visible;
        }
    }

    /// Toggles the mask lock on a specific FaceSet.
    pub fn set_masked(&mut self, set_id: u32, masked: bool) {
        if let Some(set) = self.sets.iter_mut().find(|s| s.id == set_id) {
            set.is_masked = masked;
        }
    }

    /// Grows a FaceSet to neighboring adjacent faces across shared edges.
    pub fn grow_set(&mut self, mesh: &Mesh, set_id: u32) {
        let current_faces: HashSet<FaceKey> = self
            .assignments
            .iter()
            .filter_map(|(&k, &v)| if v == set_id { Some(k) } else { None })
            .collect();

        let mut faces_to_add = Vec::new();
        for &face in &current_faces {
            for neighbor in face_neighbors(mesh, face) {
                if !current_faces.contains(&neighbor) {
                    faces_to_add.push(neighbor);
                }
            }
        }

        for neighbor in faces_to_add {
            self.assignments.insert(neighbor, set_id);
        }
    }

    /// Shrinks a FaceSet by stripping boundary faces adjacent to other sets or unassigned faces.
    pub fn shrink_set(&mut self, mesh: &Mesh, set_id: u32) {
        let current_faces: HashSet<FaceKey> = self
            .assignments
            .iter()
            .filter_map(|(&k, &v)| if v == set_id { Some(k) } else { None })
            .collect();

        let mut faces_to_remove = Vec::new();
        for &face in &current_faces {
            let neighbors = face_neighbors(mesh, face);
            let on_boundary = neighbors.iter().any(|n| !current_faces.contains(n));
            if on_boundary {
                faces_to_remove.push(face);
            }
        }

        for face in faces_to_remove {
            self.assignments.remove(&face);
        }
    }

    /// Automatically generates FaceSets from disconnected geometric components (islands).
    pub fn from_loose_parts(&mut self, mesh: &Mesh) -> usize {
        self.assignments.clear();
        self.sets.clear();
        self.next_id = 1;

        let mut visited = HashSet::new();
        let mut created_count = 0;

        for face_key in mesh.faces.keys() {
            if visited.contains(&face_key) {
                continue;
            }

            created_count += 1;
            let set_id = self.create_set(&format!("Island {}", created_count), None);
            let mut queue = vec![face_key];
            visited.insert(face_key);

            while let Some(current) = queue.pop() {
                self.assignments.insert(current, set_id);
                for neighbor in face_neighbors(mesh, current) {
                    if !visited.contains(&neighbor) {
                        visited.insert(neighbor);
                        queue.push(neighbor);
                    }
                }
            }
        }

        created_count
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::Primitives;

    #[test]
    fn test_faceset_registry_lifecycle() {
        let mut reg = FaceSetRegistry::new();
        let s1 = reg.create_set("Head", None);
        let s2 = reg.create_set("Torso", None);

        assert_eq!(reg.sets.len(), 2);
        assert_eq!(reg.sets[0].name, "Head");
        assert_eq!(reg.sets[1].name, "Torso");

        let cube = Primitives::create_cube(2.0);
        let faces: Vec<FaceKey> = cube.faces.keys().collect();
        assert_eq!(faces.len(), 6);

        reg.assign_faces(faces[0..2].iter().copied(), s1);
        reg.assign_faces(faces[2..6].iter().copied(), s2);

        assert_eq!(reg.get_face_set(faces[0]), Some(s1));
        assert_eq!(reg.get_face_set(faces[1]), Some(s1));
        assert_eq!(reg.get_face_set(faces[2]), Some(s2));

        assert!(reg.allows_stroke(faces[0], s1));
        assert!(!reg.allows_stroke(faces[2], s1));

        // Visibility isolation
        reg.isolate_set(s1);
        assert!(reg.sets[0].is_visible);
        assert!(!reg.sets[1].is_visible);

        reg.show_all();
        assert!(reg.sets[0].is_visible);
        assert!(reg.sets[1].is_visible);
    }

    #[test]
    fn test_faceset_grow_and_shrink() {
        let cube = Primitives::create_cube(2.0);
        let mut reg = FaceSetRegistry::new();
        let s1 = reg.create_set("FaceRegion", None);

        let faces: Vec<FaceKey> = cube.faces.keys().collect();
        reg.assign_faces(vec![faces[0]], s1);
        assert_eq!(reg.faces_in_set(s1).len(), 1);

        // Grow set across adjacent cube faces
        reg.grow_set(&cube, s1);
        assert!(reg.faces_in_set(s1).len() > 1);

        // Shrink set back
        reg.shrink_set(&cube, s1);
        assert!(reg.faces_in_set(s1).len() < 6);
    }

    #[test]
    fn test_faceset_loose_parts() {
        let cube = Primitives::create_cube(2.0);
        let mut reg = FaceSetRegistry::new();
        let count = reg.from_loose_parts(&cube);
        assert_eq!(count, 1);
        assert_eq!(reg.sets.len(), 1);
        assert_eq!(reg.faces_in_set(reg.sets[0].id).len(), 6);
    }
}
