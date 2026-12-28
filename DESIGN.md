---
name: AFFIX
description: A quiet recording room where one vermilion frame is always the video in hand
colors:
  ground: "#dfe3e5"
  sheet: "#f3f5f6"
  ink: "#111417"
  muted: "#434b51"
  hair: "#b9c0c4"
  mark: "#d6350f"
  ground-dark: "#1b1e21"
  sheet-dark: "#23272b"
  ink-dark: "#eef1f3"
  muted-dark: "#aab3b9"
  hair-dark: "#434a50"
  mark-dark: "#ff7a52"
typography:
  display:
    fontFamily: "Mona Sans, ui-sans-serif, system-ui, sans-serif"
    fontSize: "clamp(3rem, 7.1vw, 7.4rem)"
    fontWeight: 640
    lineHeight: 0.94
    letterSpacing: "-0.045em"
  headline:
    fontSize: "clamp(2.3rem, 6vw, 6rem)"
    fontWeight: 620
    lineHeight: 0.96
    letterSpacing: "-0.045em"
  title:
    fontSize: "clamp(2.4rem, 4.3vw, 4.4rem)"
    fontWeight: 620
    lineHeight: 0.98
    letterSpacing: "-0.04em"
  nav:
    fontSize: "clamp(1.9rem, 3.7vw, 3.5rem)"
    fontWeight: 620
    lineHeight: 1.08
    letterSpacing: "-0.04em"
  wordmark:
    fontSize: "1.25rem"
    fontWeight: 780
    lineHeight: 1
  lead:
    fontSize: "1.2rem"
    lineHeight: 1.42
  body:
    fontSize: "1rem"
    lineHeight: 1.5
  small:
    fontSize: "0.94rem"
    lineHeight: 1.45
rounded:
  control: "6px"
components:
  button-primary:
    backgroundColor: "{colors.ink}"
    textColor: "{colors.sheet}"
    rounded: "{rounded.control}"
    height: "3.5rem"
  text-field:
    backgroundColor: "{colors.sheet}"
    textColor: "{colors.ink}"
    rounded: "{rounded.control}"
    height: "3.5rem"
---

# Design System: AFFIX

## Overview

**Creative North Star: "Ruang Rekam"**

A calm, lit room with one thing in it. The page is cool grey, the type is large and close-set, and blank 9:16 frames stand in for videos. One frame is vermilion: the video the owner is working on now. It travels through the eight statuses while the others wait in near-black.

There are two motion levels. Home and sign-in are cinematic. Every other screen is a work screen: smooth scroll, a short page entrance, and small feedback only.

**Key Characteristics:**
- One family, one accent, one corner radius.
- Large titles on open ground. No cards around them.
- The theme follows the system. There is no switch.
- Nothing specific appears before data exists: no product, count, or sample result.

## Colors

Tokens live in `resources/css/app.css` as `light-dark()` pairs. Use the token name; never write a `dark:` variant or a raw hex in a component.

**The one exception** is the 3D frames. Light and gloss change a color on screen, so `components/frames/scene.ts` keeps its own values, matched to the tokens by eye:

| Part | Light / dark | Role |
|---|---|---|
| Chosen frame | `#cf2f0a` in both | looks like `mark` once lit |
| Other frames | `#14171a` / `#39414a` | near-black, lighter in dark mode so they stand out from `ground` |
| Key light, rim light | `#ffffff`, `#dfe8ff` | neutral and slightly cool light |

They do not follow `app.css`. When `mark` changes, change the chosen frame and `public/favicon.svg` in the same task, then capture the still images again (see Frames).

### Primary
- **Vermilion** (`mark`): the chosen video, the current page bar, and the error border and icon.

### Neutral
- **Room grey** (`ground`): the page.
- **Sheet** (`sheet`): panels, fields, the solid bar, closing sections, and text on `ink`.
- **Ink** (`ink`): text, primary buttons, focus rings.
- **Muted** (`muted`): secondary text, unavailable screens, field borders.
- **Hair** (`hair`): decorative dividers and panel edges only. It is too faint for a control border.

### Contrast (light / dark)
| Pair | Ratio | Needs |
|---|---|---|
| `ink` on `ground` | 14.3 / 14.8 | 4.5 |
| `ink` on `sheet` | 16.9 / 13.3 | 4.5 |
| `muted` on `ground` | 6.9 / 7.9 | 4.5 |
| `muted` on `sheet` | 8.1 / 7.1 | 4.5 |
| `mark` on `ground` | 3.7 / 6.5 | 3 |
| `mark` on `sheet` | 4.4 / 5.8 | 3 |

**The Vermilion Rule.** Vermilion marks a thing, never words. It fails 4.5:1 in light mode, so error text is `ink` beside a `mark` icon.

## Typography

**Font:** Mona Sans, one self-hosted variable file (weight 200-900, width 75-125%), licensed under the OFL text beside it. The root size is 106.25% (17 px), so every `rem` follows the reader's browser setting.

### Hierarchy
- **Display** (`text-display`, 640, width 108%): one opening line on a cinematic screen.
- **Headline** (`text-headline`, 620, width 108%): a closing statement.
- **Title** (`text-title`, 620, width 108%): the page title and stage names.
- **Nav** (`text-nav`, 620, or 480 when unavailable): screen names in the menu.
- **Lead** (`text-lead`): the sentence after a title, at most 44 characters wide.
- **Body** (`text-base`) and **small** (`text-sm`): everything else.
- **Wordmark** (`text-wordmark`, 780, width 125%): AFFIX only.

`display` and `title` change size at 768 and 1024 px, and in `low:` windows. The frontmatter lists the laptop values.

## Layout

- Phone below 768 px, tablet to 1023 px, laptop from 1024 px. `viewports` in `resources/js/lib/motion.ts` mirrors these widths.
- Page margins are `px-5` on phones and `px-10` from 768 px.
- Laptop: text on the left, frames on the right. Below that: frames above, text under them.
- Windows shorter than 480 px, such as a laptop at 200% zoom or a phone on its side, are `low:`. Home and sign-in then use smaller titles and put the frames on the right at any width. Below 576 px wide there is no room for both, so the frames are hidden.
- On phones the bar sits at the bottom, 3.5rem (59.5 px) high, and the layout reserves space for it.
- Everything works at 360 px and at 200% zoom without sideways scroll.

## Elevation & Depth

No shadows in the interface. Depth comes from `sheet` over `ground` and from the lit frames. An open menu dims the page with `ground` at 80%.

## Shapes

One radius, `rounded-control` (6 px), for buttons, fields, and panels. Sections are square and full width. The 9:16 frame is the only recurring figure, and the favicon borrows its color.

## Components

### Button (`components/ui/button.tsx`)
`Button` acts, `ButtonLink` opens a page, and both share two looks. `primary` is a 3.5rem ink block, one per screen. `plain` is semibold text, underlined on hover, at least 44 px high. Primary rises 2 px on hover. Disabled drops to 60% opacity and ignores clicks but keeps the keyboard focus, and the label says what is happening, such as "Memeriksa…".

### Text field (`components/ui/text-field.tsx`)
Label above, `muted` border, then an optional `muted` hint and the error below. An error adds a 2 px `mark` border, an icon, and announced text. Autofilled fields keep the same colors. Typed values stay, except passwords.

### Text area (`components/ui/text-area.tsx`)
The text field for longer text. It grows with its text up to 24rem, where the browser supports it. A list is one text area with one item per line.

### Field error (`components/ui/field-error.tsx`)
The icon and announced text under every field, radio group, and upload. Several problems in one field stand on separate lines.

### File picker (`components/ui/file-picker.tsx`)
A 3.5rem label around a hidden file input, with a `muted` border, or as an ink block when the upload is the page's next step. During an upload it is disabled, keeps the focus, and shows the percentage, then "Menyimpan…" while the server stores the file. Errors below name the file.

### Select field (`components/ui/select-field.tsx`)
The text field around a native `<select>`, with its own arrow so the edge matches a text field. When the choice may stay empty, the first option names that, such as "Pilih produk" or "Semua produk".

### Radio group (`components/products/product-form.tsx`, `components/contents/status-actions.tsx`)
Native radios in a `fieldset`, each at least 44 px high with a semibold label and one `muted` explanation. A locked choice stays visible but disabled, and its reason replaces the explanation.

### Filter links (`components/ui/filter-links.tsx`)
Text links in one row, at least 44 px high. The current one is semibold with a 3 px `mark` underline.

### Confirm dialog (`components/ui/confirm-dialog.tsx`)
A native `<dialog>` for deleting something: a `plain` trigger, a question as the title, what is lost, then the action and "Batal", which has the focus first. The browser returns focus to the trigger. When the trigger disappears with the deleted item, the page moves focus itself.

### Form section (`components/ui/form-section.tsx`)
A `hair` line, the title and one explanation on the left, the fields on the right. Below 1024 px the title moves above the fields.

### Copy button (`components/ui/copy-button.tsx`)
A `plain` button named after what it copies, such as "Salin narasi", with the result announced below. When the browser refuses, the text appears in a read-only text area to copy by hand.

### Brief view (`components/briefs/brief-view.tsx`)
The seven parts of a brief as form sections, shared by the content page and the print view. The key message, the hooks, what to film, and what to say use `lead` in semibold, so they read at arm's length. Everything else is body text, under a `muted` label unless it follows its hook. Scenes are one ordered list with a native checkbox each: stacked on phones, three aligned columns from 1024 px and on paper. A tick lasts until the page reloads or the brief gets a new version.

### Brief panel (`components/briefs/brief-panel.tsx`)
Version and time in a `role="status"` region, then one row to change the brief and one to copy it. "Buat brief" is the page's primary button only while there is no brief; after that every action is `plain`. When a new version removes the pressed button, focus moves to the region. A refused AI answer lists its problems above the request, with a link to repair it.

### Telegram delivery (`components/briefs/telegram-delivery.tsx`)
One `plain` button under the copy buttons that stays in place and keeps the focus: "Kirim ke Telegram", "Mengirim…", "Kirim lagi ke Telegram", or "Kirim sisanya". A `role="status"` region below counts the messages, or names the one where the delivery stopped and why, with the `mark` icon. Without a token or a chat the button is disabled, and the reason beside it links to Pengaturan. While sending it reloads the page's data like the AI request status.

### Brief edit (`pages/Briefs/Edit.tsx`)
One form section per part. The number and start of each scene are computed. Problems stand beside their fields, and after a refusal the first wrong field gets the focus.

### Print (`pages/Briefs/Show.tsx`)
Paper always uses the light colors, without the shell or the page's buttons. A scene never breaks across two pages.

### AI request status (`components/ai/ai-request-status.tsx`)
The last AI request in a `role="status"` region: purpose and status in words, the reason and next step when it failed, and the time in WIB. A failure adds the `mark` icon. While pending it reloads the page's data every 2 seconds; after 20 seconds it names `laravel dev` as the likely cause. "Coba lagi", "Salin prompt", and "Simpan jawaban" are `plain`, so the page keeps its one primary button. When a button disappears with its status, focus moves to the region.

### Telegram connection (`components/settings/telegram-connection.tsx`)
Without a token, numbered setup steps like those for Gemini. With one, the state in a `role="status"` region, then `plain` buttons to send a test and to find a chat. Found chats are rows with a `hair` line, each with "Pakai chat ini". An empty result says what to do in Telegram. Choosing a chat closes the list and moves the focus to the state.

### List row (`pages/Products/Index.tsx`, `pages/Ideas/Index.tsx`, `pages/TrendReferences/Index.tsx`, `pages/Contents/Index.tsx`)
Lists sit on open ground: a `hair` line per row, the name as the link for the whole row, then labelled values. Products add a small photo. No cards and no table header.

### Pagination (`components/ui/pagination.tsx`)
"Sebelumnya", the page number, and "Berikutnya" under a `hair` line, only when there is more than one page. `Paginated` is the shape of one page of rows.

### External link (`components/ui/external-link.tsx`)
Semibold underlined text with the external icon. It opens a new tab and says so to screen readers.

### Content page (`pages/Contents/Show.tsx`)
One page for a content in every status: title, angle, and status in words, then form sections for the brief, the plan, the score, the actions, and the brief's versions. Once an idea is picked, the next action comes first, right under the status, then the video and the brief, and the steps back stand below the score. Before that, picking and returning an idea stand below the plan and the score, which the owner reads first. A page never has more than one primary button. The brief shows once an idea is picked, and is read-only from Review on. The score is four rows of points out of 25. The AI's reason always shows, and the product values behind the other rows only until the idea is picked. After an action the focus moves to the status, because the form disappears. An action the status no longer allows, such as one from an old tab, is refused in words under the status, which then gets the focus. Rejecting returns to Ide.

### Final video (`components/contents/final-video.tsx`)
The browser's own player in a 9:16 area 70% of the window high, then the file name, size, and time. A format the browser cannot play says so and names the export that works.

### Review checklist (`components/contents/review-panel.tsx`)
Native checkboxes, each at least 44 px high, saved together. Unsaved changes are counted in words beside the button. Until every check is saved, the schedule section lists what is missing instead of a form. Ticks belong to the video on screen: when another tab has replaced it, they are refused under the status, and the form starts again beside the new video.

### Reason form (`components/contents/reason-form.tsx`)
One text area and a `plain` button for every step that needs an explanation: reject, revise, cancel the schedule, archive. The typed reason takes the place of a confirm dialog.

### Status history (`components/contents/status-history.tsx`)
One row per change under a `hair` line: from and to in words, the time in WIB, and the note.

### Content board (`pages/Contents/Index.tsx`)
One form section per status that has contents, with its count and at most 10 list rows, then a link to the whole status. Empty statuses share one `muted` sentence at the end. Rows inside a section skip the first `hair` line, because the section already draws one.

### Calendar (`pages/Calendar/Index.tsx`)
Seven rows, Monday to Sunday, instead of seven columns, so long titles fit at 360 px. An empty day says "Kosong". Today is named in words and has a 3 px `mark` bar.

### Page header (`components/ui/page-header.tsx`)
A title and one lead sentence.

### Shell (`layouts/app-layout.tsx`)
Skip link, wordmark, "Menu", and "Akun", nothing more. After an action, `inertia::flash("notice", ..)` shows one line on `ink` at the bottom, on the right from 768 px, for six seconds and announces it. The bar is clear on laptops until a section marked `data-solid-bar` enters the screen, then stays solid until it leaves again or the page changes. Work screens mark their whole content, so the bar is always solid. "Akun" opens a native popover with the owner's name and "Keluar".

### Menu (`components/menu-toggle.tsx`)
One toggle for all sizes. Click, tap, Enter, or a resting mouse opens it (90 ms in, 280 ms out). The panel arrives within 240 ms, because the menu also serves work screens. Escape, an outside click, or moving focus away closes it. Every screen of the app is listed. One without a page is muted text, not a link, and says "Belum tersedia" on its own row. When a task ships a screen, add its `href` in `screens`.

### Frames (`components/frames/`)
`scene.ts` holds the geometry, lights, and nine poses: the opening, then one per status. `frame-scene.tsx` loads it only when its canvas becomes visible, draws only when something moved, and shows a still image without WebGL. After a graphics reset it builds a new canvas. A page passes its own choreography. Its framing is set for a 16:9 laptop and a tall tablet; `minAspect` and `minHeight` move the camera back on smaller windows, so frames never sit behind text. Opening text fades only when it reaches the bar or the frames, never before it can be read. If the opening pose or a frame color changes, capture `resources/images/frames-{light,dark}.webp` again.

### Motion
- Import GSAP only from `lib/motion.ts`. Create animations inside `useGSAP` or a choreography so they are reverted on unmount.
- Work screens: 120-240 ms with `ease-out`. Home and sign-in: up to 1.8 s with `expo.out` (decision D11).
- Animate transform and opacity only. Text and background colors may change with a short transition of up to 200 ms.
- Reduced motion removes smooth scroll and entrances, and poses change at once.

### Icons
Tabler, one import per icon: `@tabler/icons-react/icons/IconLogout`. The package root loads thousands of modules and slows the build.

## Do's and Don'ts

### Do:
- **Do** give each screen one vermilion thing.
- **Do** say plainly when a screen or number is not available yet.
- **Do** keep controls at least 44 px high with the 3 px `ink` focus ring.
- **Do** keep text usable before any 3D arrives.

### Don't:
- **Don't** add a second accent, family, radius, or icon set.
- **Don't** set text in `mark`.
- **Don't** show a T-shirt or any product before the owner's data contains one.
- **Don't** put frames, long entrances, or scroll scenes on work screens.
- **Don't** wrap content in cards, or add shadows, gradients, or glow.
