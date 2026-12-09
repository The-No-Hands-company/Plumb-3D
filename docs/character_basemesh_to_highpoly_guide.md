# Plumb Studio — Character Basemesh to High-Poly Production Guide

> **Menu-First Side-by-Side Workflow** for **Plumb Modeler** (`plumb-modeler`), **Plumb Sculptor** (`plumb-sculptor`), **Plumb Prism**, and **Plumb Ray** (keyboard shortcuts shown in parentheses).

---

## Why This Pipeline Works
In **Edit Mode** (`Vert` / `Edge` / `Face`), a polygon modeler tracks exact topology (half-edges, UV seams, edge loops, creases). Manually pushing individual vertices works best on a clean **`1,000–15,000` face quad cage**. Once you move into **Sculpting**, you treat the mesh as digital clay and subdivide up to **hundreds of thousands or millions of polygons** for fine anatomy, folds, and skin detail.

---

## Phase 1: Block Out the Clean Low-Poly Cage (**Plumb Modeler**)
Goal: Build or refine a light, clean quad cage (`1,000–5,000` faces) before adding high-frequency detail.

1. **Create or Import a Starting Mesh**
   - From scratch: Top menu **Add → Cube** (or **Add → UV Sphere**).
   - Existing basemesh: Top menu **File → Import** (`.obj`, `.glb`, `.ply`, `.fbx`, `.plmb`).
2. **Enable Live Mirror Symmetry**
   - Right **Inspector → Modifiers → `+ Add Modifier` → MODIFY & NORMALS → Mirror (Symmetry)** (near the bottom of the dropdown).
   - *(Tip: If editing an already-symmetrical imported basemesh in Edit Mode, use **Tools → PICK → `Sym X`** instead of adding a Mirror modifier.)*
3. **Add Live Subdivision Smoothness (SubD Cage)**
   - Right **Inspector → Modifiers → `+ Add Modifier` → GENERATE → Subdivide (Catmull-Clark)**.
   - Set **`Iterations:`** on the **Catmull-Clark** card to `1` or `2` (`1` = 4× polygons, `2` = 16× polygons). Your lightweight cage now renders smoothly while you only edit the simple control points.
4. **Shape the Body & Proportions in Edit Mode**
   - Top-left `MODE` bar: click **Edit** (`Tab`).
   - **Tools → PICK**:
     - Select **Faces** (`3:F` / `3`), **Edges** (`2:E` / `2`), or **Vertices** (`1:V` / `1`).
     - Turn on **`Soft (O)`** (Proportional Editing, shortcut `O`) and set **Radius** to smoothly move whole regions (chest, hips, shoulders, waist) without pinching.
     - Turn on **`Sym X`** so edits mirror across the center plane.
   - **Tools → SHAPE**:
     - **Extrude (`E`)**: Pull out torso, neck, head, arms, legs, hands, and feet.
     - **Loop Cut (`Ctrl+R`)**: Add edge loops around joints (shoulders, elbows, knees, hips) and facial features.
     - **Inset (`I`)**: Create concentric loops for eye sockets, mouth, and chest contours.
     - **Bevel (`Ctrl+B`)** / **Crease (`Shift+E`)**: Sharpen hard-surface edges (belts, armor, fingernails, eyelids).

---

## Phase 2: Freeze Base Topology & Unwrap UVs (**UV & Retopo**)
Goal: Lock in clean UVs on your base mesh before subdividing into high-poly sculpting.

1. In **Inspector → Modifiers**, click **Apply** on **Mirror (Symmetry)** (and optionally **Apply** `1` level of **Subdivide (Catmull-Clark)** if you want a `10k–30k` face mid-poly sculpting base).
2. Mark UV seams on limbs/torso edges in **Edit** mode, then run **Mesh → UV Unwrap (`U`)** or switch to **Window → Workspaces → UV & Retopo**.
3. Verify your UV islands are clean and non-overlapping.

---

## Phase 3: Push Into Fine Anatomy & High-Poly Detail (**Sculpting** / **Plumb Sculptor**)
Goal: Scale up polygon density in controlled layers from primary silhouette to micro-detail.

1. Switch to Sculpting via **Window → Workspaces → Sculpting** (or open your saved `.plmb` in **Plumb Sculptor**).
2. **Increase Resolution in Stages**
   - **Clean Quad Stages:** In **Inspector → Modifiers → `+ Add Modifier` → Subdivide (Catmull-Clark)** → click **Apply** each time you finish a detail pass (`15k` → `60k` → `240k` → `1M+` faces).
   - **Freeform Clay Stages:** Use **Inspector → Modifiers → `+ Add Modifier` → Voxel Remesh (DynaMesh)** and lower **Voxel Size (m)** whenever you merge parts or need uniform polygon density.
3. **Sculpt from Large → Medium → Fine**
   - Enable **`Sym X`** in Sculpt settings.
   - **Primary Forms (Large Brush Radius):** Use **Grab / Move** to adjust silhouette, posture, ribcage, breast/pectoral volume, and hip curves.
   - **Secondary Anatomy (Medium Brush Radius):** Use **Clay / Draw** and **Inflate** (hold **`Ctrl` + Drag** to **Deflate** / carve inward) for clavicles, abs, deltoids, kneecaps, and facial planes.
   - **Creases & Folds (Small Brush Radius):** Use **Crease / Pinch** for under-eye folds, lips, knuckles, collarbone hollows, and clothing wrinkles.
   - **Blend & Polish:** Hold **`Shift + Drag`** (or select **Smooth**) to blend transitions cleanly.

---

## Phase 4: Production Output (Games vs. Film Render)

### Option A: Game-Ready Low-Poly + Baked Maps
1. Keep your clean UV-unwrapped mesh (`8k–30k` faces) from **Phase 2** (or use **Inspector → Modifiers → Decimate** on a duplicate).
2. Open **Render → Bake Textures** to bake **Normal Maps** and **Ambient Occlusion** from your high-poly sculpt onto the game mesh, then click **Export PNG...**.
3. Export via **File → Export → glTF / GLB (`.glb`)** or **Wavefront OBJ (`.obj`)**.

### Option B: Cinematic Stills & Turntables (**Plumb Prism** & **Plumb Ray**)
1. Switch viewport shading in the top bar:
   - **PBR** (**Plumb Prism**): Real-time direct PBR, IBL, clearcoat, and zero noise for fast look-dev.
   - **Rendered** (**Plumb Ray GPU**): Live progressive path-traced GI, subsurface scattering, HDR bloom, and optical DoF.
2. In **Inspector → Material**, assign a **Subsurface** material for realistic skin scattering.
3. Open **Render → Render Image (`F12`)**, select **Plumb Ray**, configure resolution, samples, and Depth of Field, and render your final image.
