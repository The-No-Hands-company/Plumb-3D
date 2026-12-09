# Plumb Modeler — From Noob to Pro (Menu-First Beginner's Guide)

> **Never touched a 3D program before?** You are in the right place. This guide assumes **zero prior 3D experience** and teaches you **where every button and menu lives first**, with optional keyboard shortcuts in parentheses as you speed up.

---

## Chapter 1: Your First 5 Minutes (Navigating 3D Space)

When you first open **Plumb Modeler**, you see the **Top Menu Bar** (`File`, `Edit`, `Add`, `Mode`, `Mesh`, `Viewport`, `Shading`, `UV`, `Render`, `Window`, `Help`), the **Left Tool Strip**, the **3D Viewport** in the center, and the **Outliner / Inspector** on the sides.

- **The 3 Axes (Colors):**
  - **Red (`X`)** = Left / Right
  - **Green (`Y`)** = Up / Down
  - **Blue (`Z`)** = Forward / Backward

### Moving the Camera (Menu & Mouse)
| Action | Menu / UI Control | Optional Shortcut |
| :--- | :--- | :--- |
| **Orbit (Look around)** | Drag with **Middle Mouse** (or `Alt + Left-Drag`) | `Alt + LMB` |
| **Pan (Slide view)** | Drag with `Shift + Middle Mouse` | `Shift + MMB` |
| **Zoom (In / Out)** | Scroll the **Mouse Wheel** | `Mouse Wheel` |
| **Focus on Selection** | **Viewport → Frame Selected** | `F` |
| **Reset Camera** | **Viewport → Reset Camera** | — |
| **Quad View (4 Panes)** | **Viewport** menu (4-pane split) | `Ctrl + Alt + Q` |
| **Undo / Redo** | **Edit → Undo / Redo** (or **Undo History...**) | `Ctrl + Z` / `Ctrl + Y` |

> **Beginner Tip:** If you ever get lost in empty space, click any object in the **Outliner** and choose **Viewport → Frame Selected** (`F`) to bring it right back into view.

---

## Chapter 2: Adding Objects, Moving Them & Snapping

In **Object Mode** (selected in the **Mode** menu or top-left Mode pill), you move whole objects around like pieces on a table.

### Adding Objects (Menu & Asset Library)
- **Top Menu:** Click **Add → Mesh Primitives** and pick **Box / Cube**, **Plane Grid**, **UV Sphere**, **Cylinder**, **Torus / Donut**, or **Cone**.
- **Asset Library:** Click **`Assets`** in the Left Tool Strip to open the **Asset Library** window, filter by **Arch**, **Hard-Surface**, or **Organic**, and click **Spawn**.

### Moving, Rotating & Scaling
- **Left Tool Strip / Quick Bar:**
  - Click **Move** (`W`) to drag the colored X/Y/Z arrows.
  - Click **Rotate** (`E`) to spin around the colored rings.
  - Click **Scale** (`R`) to stretch or shrink along X/Y/Z.
- **Exact Numeric Input (Optional Speedup):**
  Press `G` (Move), `R` (Rotate), or `S` (Scale), press `X`/`Y`/`Z` to lock an axis, type a number like `2.5`, and press `Enter`.

### Pivot & Snapping
- **Transform Pivot:** In the **Inspector → Transform** tab (or Quick Bar), choose **Median**, **Active**, **Origins**, or **3D Cursor**.
- **Snapping:** Toggle **Snap** in the Top Quick Bar and pick **Grid**, **Vertex**, **Edge Midpoint**, **Face Center**, or **Face Project** (sticks objects directly onto another mesh's surface).

---

## Chapter 3: Edit Mode — Building Shapes from Vertices, Edges & Faces

Every 3D model is made of three parts:
1. **Vertex** (`1`) — Corner dots.
2. **Edge** (`2`) — Lines connecting two dots.
3. **Face** (`3`) — Flat surfaces enclosed by edges (aim for **4-sided quads** whenever possible!).

To edit a mesh's shape, click **Mode → Edit** (or press **`Tab`**), then pick **Vertex**, **Edge**, or **Face** in the Left Tool Strip (or press `1`, `2`, `3`).

### The Big 5 Modeling Tools (Left Tool Strip)
1. **Extrude (`E`):** Select a face and click **Extrude** in the Left Tool Strip. Pull outward to grow new geometry, or push inward to carve a recess.
2. **Inset (`I`):** Select a face and click **Inset** in the Left Tool Strip to shrink an inner border frame inside the face.
3. **Bevel (`Ctrl + B`):** Select edges and click **Bevel** in the Left Tool Strip (or **Mesh → Add Live Bevel**) to round sharp corners into smooth chamfers.
4. **Loop Cut (`Ctrl + R`):** Click **Loop Cut** in the Left Tool Strip and click an edge to slice a clean ring around the mesh.
5. **Bridge & Grid Fill:**
   - Select two open edge loops and click **Bridge** in the Left Tool Strip to connect them using the live **Twist / Cuts** HUD (`Apply` or `Enter`).
   - Select an open boundary hole and click **Grid Fill** in the Left Tool Strip to cap it with clean quads using the live **Spans** HUD.

### Retopology, Sliding & Mesh Health
- **Quad Draw:** Click **Quad Draw** in the Left Tool Strip, then click 4 points on a high-poly reference mesh to snap and build clean low-poly quad faces.
- **Edge / Vertex Slide (`G` in Edit Mode):** Click **Slide** in **Inspector → Mesh Tools** (or press `G`) to slide selected edges/vertices along the surface without distorting it. Toggle **Even (`E`)** or **Clamp (`C`)** in the modal HUD.
- **Mesh Diagnostics & Selection:** In **Inspector → Diagnostic & Similarity Selection**, turn on **Viewport Diagnostics Overlay** to spot **Non-Manifold** edges, **Boundary** holes, **N-Gons (>4)**, and **Poles**, or click **Linked Flat** and **Checker 2nd** for instant pattern selection.

---

## Chapter 4: Modifiers, Subdivision & Digital Sculpting

### Non-Destructive Modifiers
Open the **Inspector → Modifiers** tab on the right (or use the **Mesh** top menu) to stack non-destructive effects:
- **Mesh → Add Live Catmull-Clark SubD (2x):** Smooths blocky low-poly cages into organic curves (supports **On-Cage** editing and **Crease Selected Edges**).
- **Mirror / Solidify / Bevel / Boolean:** Add from **Inspector → Modifiers** to mirror across an axis, add physical wall thickness for 3D printing, or cut/union shapes.

### Digital Sculpting
Click **Mode → Sculpt** in the top menu to shape organic clay with brushes:
- Use **Draw** or **Clay** in the Left Tool Strip to build volume, **Grab** to pull large silhouettes, and **Smooth** (or hold `Shift`) to polish rough areas.
- Under **Shading** (top menu) or **Inspector → Sculpt → LookDev**, switch between **Clay**, **Red Wax**, **Chrome**, or click **Custom...** to load any `.png`/`.jpg` MatCap image.

---

## Chapter 5: UVs, Materials & Visual Shader Nodes

### UV Unwrapping (**UV** Top Menu & `UV Map` Tool)
1. In Edit Mode, select seam edges and click **UV → Mark Seam** (or **Mark Seam** in the Edit Tool Strip).
2. Click **`UV Map`** in the Left Tool Strip to open the 2D UV Editor and click **Unwrap** or **Pack UDIM**.

### Materials & the Visual Shader Node Editor
- **Quick PBR Material:** Open **Inspector → Materials** and adjust **Base Color**, **Metallic**, **Roughness**, **Clearcoat**, and **Subsurface**.
- **Shader Node Graph:** Click **`Shaders`** in the Left Tool Strip to open the **Shader Node Editor**:
  - Click **`+ Principled`**, **`+ Mix Shader`**, **`+ Color Ramp`**, **`+ Fresnel`**, **`+ Bump`**, **`+ Normal Map`**, **`+ Mapping`**, **`+ Image Tex`**, or **`+ World Shader`**.
  - Click an **orange output socket**, then a **blue input socket** to connect them. With **Live** checked, your active object's material and the path-tracer sky update immediately.

---

## Chapter 6: Geometry Nodes, Annotations & Rendering

- **Geometry Nodes:** Click **`Nodes`** in the Left Tool Strip to open the Geometry Nodes canvas and attach procedural graphs via **Inspector → Modifiers**.
- **3D Grease Pencil Annotations:** Click **`Annotate`** in the Left Tool Strip to sketch freehand 3D notes or topology guides directly over your scene.
- **Line Art & Motion Paths:** In **Inspector → Diagnostic & Similarity Selection**, toggle **Line Art Contours** for ink-style silhouettes/creases or **Motion Paths** to visualize animated object paths.
- **Viewport Clipping Box:** Use **Viewport** menu (`Alt + B`) to isolate a section of a dense model.
- **Turntable & Path-Traced Rendering:**
  - Open **Inspector → Camera Bookmarks & Turntable** and check **Live Turntable** to spin smoothly around your model.
  - Choose **Shading → Rendered** for live progressive path tracing, or click **Render → Render Image - Path Tracer (`F12`)** to export a final PNG.

---

## Chapter 7: Quick-Reference Shortcuts (Optional Speedups)

| Menu / Button | Shortcut | Action |
| :--- | :--- | :--- |
| **Viewport → Frame Selected** | `F` | Center camera on selection |
| **Mode → Object / Edit** | `Tab` | Switch Object Mode / Edit Mode |
| **Tool Strip: Vertex / Edge / Face** | `1` / `2` / `3` | Switch Edit selection level |
| **Tool Strip: Move / Rotate / Scale** | `W` / `E` / `R` | Switch 3D transform gizmo |
| *(Numeric Transform)* | `G` / `R` / `S` + `X/Y/Z` | Exact numeric Move / Rotate / Scale |
| **Inspector: Slide** | `G` (Edit Mode) | Modal Edge / Vertex Slide (`E` Even, `C` Clamp) |
| **Tool Strip: Extrude / Inset / Bevel / Loop Cut** | `E` / `I` / `Ctrl+B` / `Ctrl+R` | Core polygon modeling tools |
| **Viewport (4-Pane Split)** | `Ctrl + Alt + Q` | Toggle Quad View |
| **Viewport Clipping Box** | `Alt + B` | Toggle Clipping Box |
| **Help → Manual / Tutorials** | `F1` | Open In-App Help & Tutorials |
| **Render → Render Image - Path Tracer** | `F12` | Open Path-Trace Render Dialog |
| **Edit → Undo / Redo** | `Ctrl + Z` / `Ctrl + Y` | Undo / Redo |
