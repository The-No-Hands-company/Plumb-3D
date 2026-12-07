# Plumb Modeler — Human Female Base Mesh & Studio Realism Guide

A step-by-step companion guide for building a clean, quad-dominant **human female A-pose base mesh** in **Plumb Modeler**, knowing **exactly when to hand off to Plumb Sculptor**, and understanding what studio stages remain for extreme photorealism.

---

## 1. Viewport Setup & Reference Workaround

> **Current Studio Note:** `plumb-modeler` does not yet have Blender-style translucent Viewport Image Empties.
> - **Side-by-Side Workflow:** Open `docs/female_character_modeling_guide.html` in a browser window beside `plumb-modeler` to use the built-in 8-head orthographic proportion diagram and interactive checklist.
> - **In-Viewport Plane Workaround:** If you want an image inside the 3D scene, spawn a **Grid Plane**, rotate it upright behind your character, and assign an image via `albedo_texture_path` in **Inspector → Material**.

---

## 2. 8-Head Female A-Pose Proportion Landmarks (`1.70 m` Scale)

`1 head ≈ 0.2125 m` (classic 8-head anatomical canon).

| Landmark | Height from Floor (`m`) | Head Line | Key Anatomical Proportions |
| :--- | :---: | :---: | :--- |
| **Top of Head** | `1.70` | `0` | Cranium width `~0.15 m`, depth `~0.19 m` |
| **Chin** | `1.49` | `1` | Bottom of jaw / top of neck column |
| **Shoulders (Acromion)** | `1.39` | `~1.45` | `~0.37–0.39 m` total width (`~1.75–1.85` heads) |
| **Bust / Nipple Line** | `1.27` | `2` | Ribcage widest here; shoulder blades align behind |
| **Natural Waist / Elbows** | `1.06` | `3` | Narrowest torso point (`~0.23–0.25 m` wide); elbows align with waist |
| **Greater Trochanter (Hips)** | `0.85` | `4` | Body midpoint; `~0.34–0.36 m` wide (pelvis flare balances shoulders) |
| **Wrists (at ~45° A-Pose)** | `0.83` | `~4.1` | Hands hang slightly below hip line |
| **Fingertips** | `0.65` | `~5` | Mid-thigh level |
| **Knees (Patella)** | `0.45` | `~6` | Slight backward curve of calf below |
| **Ankles** | `0.08` | `~7.6` | Feet `~0.18–0.22 m` apart center-to-center |

---

## 3. Verified `plumb-modeler` Shortcuts & Tools

| Shortcut / Tool | Action |
| :--- | :--- |
| `Tab` | Toggle **Object Mode ↔ Edit Mode** |
| `1` / `2` / `3` | **Vertex** / **Edge** / **Face** selection |
| `E` | **Extrude** selected faces/edges |
| `I` | **Inset** faces (essential for eye/mouth/joint loops) |
| `Ctrl+B` | **Bevel** edges/vertices |
| `W` | **Subdivide** selected elements |
| `O` | Toggle **Proportional Editing (Soft Selection)** for organic shaping |
| **Loop Cut** | Insert edge loops around torso, limbs, and joints |
| **Knife** | Cut custom edge flow (e.g., shoulder deltoid, nasolabial fold) |
| **Edge Crease** | Adjust SubD sharpness (`0.0` soft → `1.0` sharp) |
| **Mirror (X)** | Non-destructive symmetry modifier (`Inspector → Modifiers`) |
| **Subdivide (Catmull-Clark)** | Live SubD smoothing modifier (`Inspector → Modifiers`) |

---

## 4. Step-by-Step Base Mesh Workflow in `plumb-modeler`

### Step 1 — Symmetry & SubD Modifier Stack
1. Start with the default **Cube** (`Tab` into Edit Mode).
2. Add a center **Loop Cut** at `X = 0`, select all `-X` vertices, and delete them so only the `+X` half remains.
3. In **Inspector → Modifiers**, add:
   - **1st:** `Mirror (Symmetry)` on **X**
   - **2nd:** `Subdivide (Catmull-Clark)` (Level `1` or `2` for live preview)
4. Keep the Mirror modifier **above** Subdivide so the centerline welds smoothly without a seam crease.

### Step 2 — Torso & Spine S-Curve (`0.85 m` → `1.42 m`)
1. Position the base block at the pelvis (`~0.85 m` to `1.00 m`).
2. Extrude (`E`) upward in 3 segments: **Pelvis → Waist (`1.06 m`) → Ribcage/Bust (`1.27 m`) → Shoulders (`1.39 m`)**.
3. Switch to **Side View** and use `1` (Vertex) + **`O` (Soft Selection)** to shape the natural spine curve:
   - Pelvis tilts slightly forward.
   - Lumbar (lower back) curves inward.
   - Thoracic (ribcage) curves outward.
   - Upper chest slopes slightly back toward the neck.
4. Switch to **Front View** and taper the waist inward while widening the iliac crest / hips (`0.85 m`).

### Step 3 — Legs & Feet (`0.85 m` → `0.00 m`)
1. Select the outer-bottom face of the pelvis block (angled slightly outward).
2. Extrude (`E`) down to **Mid-Thigh**, **Knee (`0.45 m`)**, **Calf**, and **Ankle (`0.08 m`)**.
3. Add an extra Loop Cut directly above and below the knee (`0.45 m`) so it bends cleanly when rigged later.
4. From the ankle (`0.08 m`), extrude (`E`) forward for the foot arch and toes, flattening the sole at `Y/Z = 0.00 m`.

### Step 4 — Arms & Hands in ~45° A-Pose
1. Select the upper-outer shoulder face (`~1.35 m`) and Extrude (`E`) outward at **~45° downward** (never straight 90° T-pose—45° A-pose deforms shoulders naturally).
2. Extrude segments for **Deltoid → Bicep → Elbow → Forearm → Wrist (`0.83 m`) → Palm**.
3. Use **`O` (Soft Selection)** to give the forearm a subtle taper toward the wrist and add a slight natural forward bend at the elbow.
4. On the palm block:
   - **Inset (`I`)** and **Extrude (`E`)** the inner edge for the **thumb**.
   - Subdivide the outer palm edge into 4 quad strips and Extrude (`E`) 3 segments per finger.

### Step 5 — Neck & Head Topology (`1.42 m` → `1.70 m`)
1. Select the top torso opening and Extrude (`E`) up twice for the **neck** (angling slightly forward toward the chin).
2. Extrude (`E`) up and scale outward to block the **jaw** (`1.49 m`) and **cranium** (`1.70 m`).
3. Establish clean facial edge loops early:
   - Use **Inset (`I`)** on the eye region to form concentric **orbicularis oculi** loops.
   - Use **Inset (`I`)** on the lower face to form concentric **mouth** loops.
   - Use **Knife** or **Loop Cut** to connect the brow/cheekbone/jaw loop (the "mask" topology).

### Step 6 — Topology Audit & Export
1. Keep the un-subdivided cage around **1,500–3,500 quads** with **no N-gons or poles on high-deformation joints** (shoulders, elbows, knees, eyelids).
2. Save your `.plmb` project, then export **Wavefront OBJ (`.obj`)** or **glTF Binary (`.glb`)** via **File → Export** to bring the base mesh into **Plumb Sculptor**.

---

## 5. When You MUST Leave `plumb-modeler` for Extreme Realism

| Stage | Target App | Why / What Happens Here |
| :--- | :--- | :--- |
| **1. Base Mesh & Edge Flow** | **`plumb-modeler`** | Clean quad topology, Mirror + Catmull-Clark SubD, UV layout, low-poly proportions. **Stop here** once major forms and facial loops are in place. |
| **2. Realistic Anatomy & Micro-Detail** | **`plumb-sculptor`** | **Must switch here** for clavicles, sternocleidomastoid, eyelids, lips, nostrils, ear cartilage, knuckles, fat pads, and skin pores. Uses Clay/Crease/Pinch/Grab/Surface brushes, DynaMesh/VDB, Multiresolution, alpha stencils, and Polypaint. |
| **3. Photoreal Skin, Hair, Cloth & Rigging** | **Future Character Creator / Studio Apps** | `plumb-painter`, `plumb-materials`, `plumb-groom`, `plumb-tailor`, and `plumb-animator` are currently `"Coming Soon"` stubs. Engine primitives (`Material::Subsurface` in `render-pathtracer`, `xpbd_cloth`, `ik`, `animation`) already exist under the hood, waiting to be unified into the future Character Creation App. |
