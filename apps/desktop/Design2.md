# Design MD — Reading Desktop App
**Visual direction extracted from reference image**

## 1. Design Intent
Create a reading desktop app with a **minimal brutalist-modern interface** that feels editorial, tactile, and calm.  
The visual language should combine:

- oversized typography
- strong black/white contrast
- precise ruler-like dividers
- soft rounded cards
- sparse accent color
- lots of breathing room

The result should feel like a mix of **radio tuner UI**, **editorial dashboard**, and **premium utility software**, adapted for long-form reading.

---

## 2. Core Aesthetic
### Keywords
Minimal, editorial, geometric, tactile, soft-brutalist, monochrome, quiet, premium, spacious.

### Mood
- Clean but expressive
- Functional but artistic
- Serious reading tool, not playful
- Feels curated rather than crowded

### Visual DNA from the image
- Rounded rectangular containers
- Very large type as a primary hierarchy tool
- Horizontal ruler / scale motifs
- Monochrome UI with a single restrained accent
- Strong use of empty space
- Subtle grey supporting text
- Big central values or labels as focal points

---

## 3. Product Translation for a Reading Desktop App
The original image is a radio app, but its language translates well into a reading product:

- **Frequency tuner** → reading progress scrubber
- **Country selector** → library / category selector
- **Station detail screen** → active reading view
- **Premium card** → featured collection / subscription / highlights panel

This app should feel like a **reading instrument**, where navigation is precise and content is central.

---

## 4. Layout Principles
## 4.1 Overall Structure
Use a **3-panel desktop layout**:

1. **Left Sidebar**
   - library sections
   - collections
   - filters
   - reading stats snapshot

2. **Main Reading Area**
   - current article / book / essay
   - large focused reading canvas
   - progress scale
   - chapter / section navigation

3. **Right Context Panel**
   - notes
   - highlights
   - metadata
   - queue / next reads

---

## 5. Screen Architecture

## 5.1 Library / Home Screen
Inspired by the middle card in the image.

### Composition
- Large header at top left  
  Example: `Choose Reading`
- Search and utility icons at top right
- Large vertical list of collections or categories
- Tiny count indicators next to each category
- Bottom promotional / featured block

### Suggested sections
- Essays (12)
- Books (8)
- Articles (32)
- Saved (18)
- Highlights (256)
- Archive (97)

### Behavior
- Hover states should be subtle
- Active item should rely on weight/contrast, not colorful fills
- Counts should be small and light grey

---

## 5.2 Reading View
Inspired by the right card in the image.

### Composition
Top bar:
- back button
- current collection/chapter pill
- reading mode toggle pills

Main focus:
- oversized reading progress percentage or chapter number
- current title
- author beneath in lighter text

Middle:
- ruler-like horizontal progress bar with tick marks
- current reading position marked by a thin accent line

Bottom:
- previous section button
- central primary action
- next section button

### Example mapping
- `094.4` in the reference becomes:
  - `64%`
  - or `Chapter 04`
  - or `Page 194`

### Primary CTA
Center bottom button:
- `Continue Reading`
- `Resume`
- `Open Chapter`
- `Focus Mode`

---

## 5.3 Explore / Collection Screen
Inspired by the left card in the image.

### Composition
- sparse top map-like field becomes a **discovery canvas**
- categories placed with lots of negative space
- a horizontal measurement line separates discovery from featured content
- bottom dark block acts as a strong promotional/editorial area

### Desktop adaptation
Top zone:
- floating labels for genres, moods, or themes  
  Example:
  - Philosophy
  - Fiction
  - Cybersecurity
  - Design
  - Science
  - Poetry

Middle divider:
- ruler/timeline motif

Bottom feature panel:
- large title stack  
  Example:
  `Read`
  `Deeply`

- oversized featured cover or collection title

---

## 6. Typography System
Typography is the primary brand expression.

## 6.1 Type Style
Use a clean sans-serif with strong geometric clarity.

Suggested:
- Inter
- Suisse Int’l
- Neue Haas Grotesk
- Söhne
- SF Pro Display/Text

## 6.2 Hierarchy
### Display
Very large, bold, tight leading  
Used for:
- progress values
- category names
- section titles
- featured labels

### Heading
Bold but slightly smaller  
Used for:
- document titles
- panel headers
- collection names

### Body
Readable, neutral, medium line-height  
Used for:
- reading content
- notes
- metadata

### Meta
Small, light grey  
Used for:
- counts
- author
- reading time
- timestamps

---

## 7. Color System
The reference is mostly monochrome with one warm accent.

## 7.1 Base Palette
- **Background:** soft light grey
- **Surface:** off-white
- **Primary text:** near-black
- **Secondary text:** cool medium grey
- **Dividers:** pale grey
- **Dark feature block:** black or near-black

## 7.2 Accent
Use one restrained accent only.

Suggested reading app accent:
- muted red
- warm orange-red
- or deep coral

Accent usage:
- progress marker
- active highlight indicator
- selected note marker
- tiny status dot
- hover emphasis on important controls

Do not use accent for large fills everywhere.

---

## 8. Shape Language
### Containers
- Large rounded corners
- Soft card edges
- Clean borders or no borders

### Buttons
- Rounded rectangles
- Chunky but simple
- Black-filled for primary
- Light grey or outline for secondary

### Pills
Used for:
- filters
- modes
- chapter/category tags

---

## 9. Signature UI Motifs
These are the most important extracted patterns from the image.

## 9.1 Ruler / Scale Motif
Use ruler-like horizontal scales as a recurring design element.

Applications:
- reading progress
- chapter timeline
- annotation density
- daily reading streak visualization

This motif makes the interface feel precise and mechanical.

## 9.2 Oversized Single Data Point
Each screen should have one dominant focal element:
- chapter number
- percentage read
- active collection name
- daily minutes read

## 9.3 Sparse Label Clouds
Use widely spaced labels for exploration screens instead of dense menus.

## 9.4 Tiny Count Indicators
Numbers in parentheses or superscript style can show:
- number of books
- notes count
- highlights count
- unread items

## 9.5 Accent Dot
A tiny colored dot can become a subtle brand device:
- current book
- sync status
- active session
- new annotation

---

## 10. Interaction Design
## 10.1 Hover Behavior
- slight tone shift only
- no flashy animations
- keep interactions quiet and premium

## 10.2 Transition Style
- smooth and short
- slide/fade combinations
- avoid bounce
- content should feel anchored

## 10.3 Reading Focus Mode
Focus mode should:
- hide side panels
- enlarge reading column
- preserve progress ruler
- dim surrounding chrome

## 10.4 Selection & Annotation
Highlights should feel like measured marks, not colorful blobs.

Recommendation:
- thin underline or soft translucent band
- note anchors as small dots or ticks in the margin

---

## 11. Desktop-Specific Adaptation
Since this is for desktop, expand the mobile language carefully.

### Desktop rules
- Keep panels tall and card-based
- Avoid full-width clutter
- Center the reading column
- Use whitespace generously
- Maintain strong vertical rhythm

### Suggested dimensions
- Sidebar: 260–300px
- Reading column: 680–820px
- Right panel: 300–360px
- Max content width should preserve book-like reading comfort

---

## 12. Components

## 12.1 Sidebar
Contains:
- app title
- library navigation
- current reading stats
- saved collections

Style:
- light surface
- simple stacked text
- active section in bold

## 12.2 Reading Progress Scale
A horizontal ruler with ticks.

Contains:
- total length
- current position line
- optional chapter labels

## 12.3 Collection List
Large stacked labels with tiny counts.

## 12.4 Reading Card
Used for featured reads and recent documents.

Contains:
- title
- author
- progress
- time remaining

## 12.5 Primary Action Button
Chunky, rounded, dark-filled.

## 12.6 Mode Toggle
Pill switch for:
- Read
- Focus
- Notes
- Split View

## 12.7 Notes Panel
Minimal note cards with:
- quote snippet
- page/chapter reference
- timestamp

---

## 13. Content Style
Use short, confident labels.

Examples:
- Continue
- Resume
- Notes
- Queue
- Saved
- Focus
- Chapter 04
- 64% read
- 12 highlights
- 3 notes

Avoid verbose labels in navigation.

---

## 14. Accessibility Notes
Even with the minimal aesthetic, ensure:

- body text has strong contrast
- progress indicators are not color-only
- clickable areas are large enough
- focus states are visible
- reading mode supports font scaling and line-height adjustments

---

## 15. Recommended Visual Direction Summary
This reading desktop app should feel like:

> A precision reading instrument with editorial taste.

It should use:
- oversized typography
- monochrome cards
- ruler-like progress systems
- restrained accent color
- large calm spacing
- soft-rounded brutalist surfaces

The app should look premium, serious, and focused on deep reading rather than content overload.

---

## 16. One-Line Design Prompt
**Design a desktop reading app with a monochrome editorial brutalist aesthetic, rounded cards, oversized typography, ruler-like progress indicators, restrained red accents, and a calm premium layout centered around deep reading and annotation.**

