# Plumb Modeler — From Noob to Pro (Complete Beginner's Guide)

> **Never touched a 3D program before?** You are in the right place. This guide assumes **zero prior 3D experience** and walks you step-by-step from moving the camera on minute one to building, texturing, node-graphing, and path-tracing production 3D models in **Plumb Modeler**.

---

## Chapter 1: Your First 5 Minutes (Navigating 3D Space)

When you first open **Plumb Modeler**, you see a 3D grid with a default object in the center. Think of the viewport as a camera looking at a stage:

- **The 3 Axes (Colors):**
  - **Red (`X`)** = Left / Right
  - **Green (`Y`)** = Up / Down
  - **Blue (`Z`)** = Forward / Backward

### Moving the Camera
| Action | Control | What it feels like |
| :--- | :--- | :--- |
| **Orbit (Look around)** | `Alt + Left-Drag` (or `Middle-Drag`) | Walking around the object on a turntable |
| **Pan (Slide view)** | `Alt + Middle-Drag` (or `Shift + Middle-Drag`) | Sliding your camera sideways/up/down |
| **Zoom (In / Out)** | `Mouse Wheel` (or `Alt + Right-Drag`) | Stepping closer or further away |
| **Focus on Selection** | `F` | Centers the camera on whatever you clicked |
| **Quad View (4 Panes)** | `Ctrl + Alt + Q` | Splits the screen into Top, Front, Right, and Perspective views |
| **Undo / Redo** | `Ctrl + Z` / `Ctrl + Y` | Your safety net — experiment freely! |

> **Beginner Tip:** If you ever get lost in empty space, click any object in the **Outliner** (the list of objects) and press **`F`** to snap the camera right back to it.

---

## Chapter 2: Objects, Transforms & Snapping

In **Object Mode** (the default mode), you move whole objects around like toys on a table.

### Adding Objects
- Use **Add → Primitive** in the top bar (Cube, UV Sphere, Cylinder, Torus, Plane, Cone), **or**
- Click **`Assets`** in the left Tool Strip to open the **Asset Library** (architectural pillars, floor slabs, spur gears, knurled knobs, sculpt spheres) and click **Spawn**.

### Moving, Rotating & Scaling
- **Toolbar / Gizmos:**
  - **`W`** = Move (arrows)
  - **`E`** = Rotate (rings)
  - **`R`** = Scale (cubes)
- **Fast Keyboard Numeric Transform (Pro Workflow):**
  1. Press **`G`** (Grab/Move), **`R`** (Rotate), or **`S`** (Scale).
  2. Press **`X`**, **`Y`**, or **`Z`** to lock to one axis (or **`Shift + X/Y/Z`** to lock to the *other* two axes).
  3. Type a number like **`2.5`** and press **`Enter`**!

### Pivot & Snapping
- **Pivot Mode:** Choose whether rotations/scales happen around the **Median** center, **Active** element, **Individual Origins**, or the **3D Cursor** (`Shift + Right-Click` places the 3D Cursor anywhere).
- **Snapping:** Toggle **Snap** and choose **Grid**, **Vertex**, **Edge Midpoint**, **Face Center**, or **Face Project** (sticks objects directly onto the surface of another mesh).

---

## Chapter 3: Edit Mode — How 3D Models Are Built

Every 3D model is made of three building blocks:
1. **Vertices (`1`)** — Corner dots.
2. **Edges (`2`)** — Lines connecting two dots.
3. **Faces (`3`)** — Flat surfaces enclosed by edges (aim for **4-sided quads** whenever possible!).

Press **`Tab`** to switch between **Object Mode** and **Edit Mode**.

### The Big 5 Modeling Tools
1. **Extrude (`E`):** Pulls a selected face/edge outward (or pushes it inward) to create new geometry — e.g., pulling arms out of a cube or sinking a window recess.
2. **Inset (`I`):** Shrinks a smaller inner border inside a selected face — perfect for panels, frames, and bevelled caps.
3. **Bevel (`Ctrl + B`):** Rounds sharp edges into smooth chamfers. Scroll the **Mouse Wheel** while beveling to add more segments!
4. **Loop Cut (`Ctrl + R`):** Slices a clean ring of edges all the way around a model so you can add detail where you need it.
5. **Bridge & Grid Fill (Modal HUDs):**
   - Select two open edge loops and click **Bridge** to connect them with a live **Twist / Cuts** HUD (`Enter` to apply, `Esc` to cancel).
   - Select an open boundary hole and click **Grid Fill** to cap it with clean quads using the live **Spans** HUD.

### Pro Polish Tools in Edit Mode
- **Edge / Vertex Slide (`G` in Edit Mode):** Slides selected edges or vertices cleanly along existing geometry without distorting the shape. Press **`E`** for Even spacing or **`C`** to Clamp within the edge bounds.
- **Quad Draw (Retopology):** Click **Quad Draw** in the Edit Tool Strip, then click 4 points on a high-res sculpt/scan surface to snap and build clean low-poly quad topology automatically.
- **Mesh Diagnostics & Selection:** In the Inspector's **Diagnostic & Similarity Selection** section, toggle **Viewport Diagnostics Overlay** to spot **Non-Manifold** edges, **Boundary** holes, **N-Gons (>4 sides)**, and **Poles**, or use **Linked Flat** and **Checker 2nd** for instant pattern selection.

---

## Chapter 4: Modifiers, Subdivision & Digital Sculpting

### Non-Destructive Modifiers
Instead of permanently baking every detail, add modifiers in the **Inspector → Modifier Stack**:
- **Catmull-Clark / Subdivide:** Smooths blocky low-poly cages into organic curves (supports **On-Cage** editing and sharp **Creases**).
- **Mirror:** Models half a character/vehicle and mirrors the other half automatically across X, Y, or Z.
- **Solidify:** Gives paper-thin shells real physical wall thickness (great for 3D printing!).
- **Boolean:** Combines (`Union`), carves (`Difference`), or intersects (`Intersection`) meshes.

### Digital Sculpting (`Sculpt` Mode)
Switch to **Sculpt** mode in the top ribbon when you want to shape organic clay instead of pushing individual vertices:
- **Draw / Clay:** Builds up volume.
- **Grab:** Pulls large silhouettes (best with a big Radius).
- **Smooth (`Hold Shift`):** Polishes rough bumps at any time while using any brush.
- **Custom MatCaps:** In the Sculpt Inspector under **LookDev**, choose **Clay**, **Red Wax**, **Chrome**, or click **Custom...** to load any spherical `.png`/`.jpg` MatCap image.

---

## Chapter 5: UVs, Materials & Visual Shader Nodes

### UV Unwrapping (`UV Map` Button)
Think of **UVs** as flattening a cardboard box so you can paint on it:
1. In Edit Mode, select seam edges and click **Mark Seam**.
2. Open **UV Map** from the left Tool Strip and click **Unwrap** (uses angle-preserving LSCM) or **Pack UDIM** for multi-tile textures.

### Materials & the Visual Shader Node Editor (`Shaders` Button)
- For quick materials, open **Inspector → Materials** and adjust **Base Color**, **Metallic** (`0` = plastic/stone, `1` = metal), **Roughness** (`0` = mirror, `1` = chalk), **Clearcoat**, and **Subsurface**.
- For full node-based materials, click **`Shaders`** in the left Tool Strip to open the **Shader Node Editor**:
  - Add **`Principled BSDF`**, **`Mix Shader`**, **`Color Ramp`**, **`Fresnel`**, **`Bump`**, **`Normal Map`**, **`Mapping`**, **`Image Texture`**, and **`World Shader`** nodes.
  - Click an **orange output socket**, then a **blue input socket** to wire them together. With **Live** checked, your active object's material and the path-tracer sky update in real time!

---

## Chapter 6: Procedural Geo Nodes, Annotations & Rendering (`F12`)

- **Geometry Nodes (`Nodes` button):** Build non-destructive procedural generators (grids, scattering, noise displacement, booleans, curves, volumes) and attach them via the **Geo Nodes** modifier.
- **3D Grease Pencil Annotations (`Annotate` button):** Sketch freehand 3D notes, proportions, or retopology flow lines directly over your viewport models.
- **Viewport Clipping Box (`Alt + B`):** Isolate a slice of a dense interior without hiding objects.
- **Line Art & Motion Paths:** Toggle **Line Art Contours** for ink-style silhouettes/creases, or **Motion Paths** to visualize animated object trajectories.
- **Turntable & Path-Traced Rendering (`F12`):**
  - Enable **Live Turntable** in **Camera Bookmarks & Turntable** to inspect silhouettes continuously.
  - Switch Viewport Shading to **Rendered** for real-time progressive GPU/async CPU path tracing, or press **`F12`** to render and save high-sample PNGs.

---

## Chapter 7: Essential Shortcuts Cheat Sheet

| Shortcut | Action |
| :--- | :--- |
| `Alt + LMB` / `MMB` | Orbit Camera |
| `Shift + MMB` | Pan Camera |
| `F` | Focus Camera on Selection |
| `Tab` | Toggle Object Mode / Edit Mode |
| `1` / `2` / `3` | Vertex / Edge / Face Selection (Edit Mode) |
| `W` / `E` / `R` | Move / Rotate / Scale Gizmo (Object Mode) |
| `G` / `R` / `S` + `X/Y/Z` | Numeric Transform with Axis Lock |
| `G` (Edit Mode) | Modal Edge / Vertex Slide (`E` Even, `C` Clamp) |
| `E` (Edit Mode) | Extrude |
| `I` (Edit Mode) | Inset |
| `Ctrl + B` | Modal Bevel (Scroll = Segments) |
| `Ctrl + R` | Loop Cut |
| `Ctrl + Alt + Q` | Toggle Quad View |
| `Alt + B` | Toggle Viewport Clipping Box |
| `F1` | Open In-App Help & Tutorials |
| `F12` | Open Production Path-Trace Render Dialog |
| `Ctrl + Z` / `Ctrl + Y` | Undo / Redo |
