```markdown
# Design System: High-End Editorial Reading & Chat

## 1. Overview & Creative North Star
**Creative North Star: The Silent Curator**

This design system moves beyond the "app" aesthetic and into the realm of digital print. Inspired by the Swiss International Typographic Style and mid-century editorial design, the goal is to create a "Silent Curator"—a space that recedes to allow content (the text you read) and connection (the people you chat with) to become the primary interface.

We break the "template" look by rejecting the standard grid in favor of **intentional asymmetry**. We utilize high-contrast typography scales and "breathing" white space to guide the eye. This isn't just minimalism; it is an exercise in restraint and precision, where every pixel of white space is as functional as the text itself.

---

## 2. Colors & Tonal Depth
We operate within a strictly monochromatic spectrum, using Material-inspired naming to drive a sophisticated, tiered environment.

### The Color Palette
*   **Background / Surface:** `#f9f9fb` (The Canvas)
*   **Primary:** `#000000` (The Ink)
*   **Surface Containers:** Range from `#ffffff` (Lowest/Card) to `#e2e2e4` (Highest/Interaction)
*   **Outline Variant:** `#c6c6c6` (The Ghost)

### The "No-Line" Rule
Standard 1px solid borders are strictly prohibited for sectioning. To separate the "Library" from the "Reader" or the "Chat Sidebar" from the "Message Thread," you must use **background shifts**. A container of `surface_container_low` sitting on a `surface` background provides all the definition a sophisticated eye requires.

### Surface Hierarchy & Nesting
Treat the UI as a physical stack of fine paper. 
*   **Base:** `surface`
*   **Primary Content Area:** `surface_container_low`
*   **Active Overlays/Cards:** `surface_container_lowest` (Pure White)
This creates a "nested" depth that feels architectural rather than digital.

### The "Glass & Gradient" Rule
To prevent the black-and-white palette from feeling sterile, use **Glassmorphism** for floating headers or navigation bars. Use `surface` with a 70-80% opacity and a high `backdrop-blur` (20px+). For main CTAs, apply a subtle linear gradient from `primary` (#000000) to `primary_container` (#3b3b3b) to add a "satin" finish that provides tactile depth.

---

## 3. Typography: The Editorial Spine
The typography is the interface. We use **Inter** for its neutral, high-legibility Swiss character.

*   **Display (lg/md/sm):** Used for chapter headings or empty-state "hero" text. These should be set with tight letter-spacing (-0.02em) to feel like a premium magazine masthead.
*   **Headline (lg/md):** Used for top-level navigation titles. These provide the "anchor" for the page.
*   **Title (md/sm):** Reserved for chat names and book titles. High contrast against body text.
*   **Body (lg/md):** The workhorse. Body-lg (1rem) is the default for reading mode to maximize comfort. Line height must be generous (1.6x - 1.8x).
*   **Label (md/sm):** Set in All-Caps with +0.05em tracking for secondary metadata (timestamps, file sizes) to differentiate from the narrative flow.

---

## 4. Elevation & Depth: Tonal Layering
We do not use drop shadows to indicate "elevation"; we use light.

*   **The Layering Principle:** Depth is achieved by "stacking." Place a `surface_container_lowest` (white) card on a `surface_container_low` background to create a soft, natural lift.
*   **Ambient Shadows:** If a floating element (like a context menu) requires a shadow, use an extra-diffused "Ambient" style: `box-shadow: 0 10px 40px rgba(0,0,0, 0.04)`. It should feel like a soft blur, not a dark edge.
*   **The "Ghost Border":** If a boundary is required for accessibility, use the `outline_variant` (#c6c6c6) at **15% opacity**. This "Ghost Border" provides a hint of structure without interrupting the editorial flow.

---

## 5. Components

### Buttons
*   **Primary:** Solid `primary` (#000000) with `on_primary` (#e2e2e2) text. Roundedness: `sm` (0.125rem) for a sharp, professional look.
*   **Secondary:** Ghost-style. No background, `outline_variant` ghost border.
*   **Tertiary:** Plain text with `label-md` styling. Used for low-priority actions like "Cancel."

### Input Fields
*   **Text Inputs:** No bottom line or box. Use a subtle `surface_container_high` background with `rounded-sm`. The focus state should transition the background to `surface_container_highest`.
*   **Chat Input:** A "floating" pure white (`surface_container_lowest`) bar with an ambient shadow, making the act of writing feel elevated from the conversation history.

### Lists & Reading Threads
*   **The Divider Rule:** Forbid the use of divider lines. Separate chat messages or library items using vertical white space (use the `32px` or `48px` spacing tokens). 
*   **Selection:** Active states are indicated by a subtle shift to `surface_variant` or a 2px "marker" of `primary` on the far left.

### Reading Mode (Bespoke Component)
*   **The Margin Ratio:** Implement a "Golden Ratio" margin. On desktop, the text container should never exceed 700px width, centered with asymmetrical side-actions (annotations on the right, navigation on the left).

---

## 6. Do's and Don'ts

### Do:
*   **Do** use extreme whitespace. If a section feels crowded, double the padding.
*   **Do** use "Optical Alignment." Sometimes a label needs to be moved 1px to look centered in a monochromatic environment.
*   **Do** prioritize typographic hierarchy over color. Use font weight and size to tell the user what is important.

### Don't:
*   **Don't** use pure black (#000000) for long-form body text; use `on_surface_variant` (#474747) to reduce eye strain. Save pure black for headlines.
*   **Don't** use standard "blue" for links. Use an underline or a bold weight of the `primary` color.
*   **Don't** use heavy "Brutalist" borders. We are aiming for "Apple-like Refinement," which implies softness and precision, not aggression.
*   **Don't** use icons without labels unless they are universally understood (e.g., Search, Settings). In an editorial system, text is often clearer than a glyph.``
