---
name: talk-deck
description: Build a slide deck for a 10-minute talk about how Beastrider was built with spec-driven development, from the project's own brief, constitution, art bible, specs and git history.
argument-hint: "[pptx|html] [any extra instructions]"
disable-model-invocation: true
---

Create a slide deck for a 10-minute talk about my hobby game project, Beastrider, and how I built it with spec-driven development.

Output format and extra instructions from the command line: $ARGUMENTS
If no format is given, make a .pptx file. Save the deck in docs/talks/ (create the folder if needed), named beastrider-talk.pptx or beastrider-talk.html. If that file already exists, ask before overwriting it: I may have filled in its placeholders.

## The talk

- Speaker: me, the solo developer. Write every slide in my voice ("I"), plain and direct.
- Audience: developers curious about AI-assisted, spec-driven development. Assume they know what a game engine and git are, but not Godot, gdext or Spec Kit.
- Length: a 10-minute slot, so 11 to 13 slides at about 45 seconds each. That is 8 to 10 minutes of talk and leaves the rest for questions; don't stretch the notes to fill the whole 10 minutes.
- The one idea they should leave with: writing down what "done" means before any code, and gating every milestone on a playtest, is what kept a solo hobby project on track and in my control while AI agents did the building.

## Sources (read all of these before writing anything)

Find each file even if its path differs slightly from the one given here; if one cannot be found, say so before building.

- The project brief (docs/project-brief.md or docs/brief.md): the summary, the milestone table, the character design track, and my status notes, which hold the outcomes and my own verdicts.
- .specify/memory/constitution.md: the eight principles and the amendment log.
- The art bible (docs/art-bible.md): the character briefs and how the painted art was made.
- specs/: one folder per milestone, each with spec.md, plan.md and tasks.md. Count the milestones and the tasks per milestone from these files. Each folder's research.md holds results and more of my verdicts from the playtests and owner checks.
- git log: dates of each milestone's merge.
- godot/art/ and any screenshots or recordings in the repository: the painted characters and the stage.
- The facts below, which are mine and count as a source even though no file in the repository states them.

## Facts from me

- I can't draw or animate.
- Discovery produced three concepts: a small one, Ashen Stand; a medium one,  The Warlord’s March and one line; and the stretch, Beastrider.
- Claude acted as game architect: it drafted the specify and plan prompts. The coding agent built the game and ran the checks. I chose, approved, played and decided.

If a fact here is still a bracketed placeholder, keep it as a placeholder on the slide and list it in your reply.

## The story to tell, in this order

1. The starting point: one sentence asking for a Frank Frazetta-style game that runs on weak integrated graphics, from someone who can't draw or animate, with about 15 hours a week (the brief calls this an estimate).
2. Discovery before code: small, medium and stretch concepts; I chose the stretch (Beastrider) but built it up from the small one (Ashen Stand) as the first playable slice.
3. The stack, settled once: Godot 4.7.2 (gdext's API level is 4.6) with the Compatibility renderer, Rust through gdext for rules and state, typed GDScript for presentation, Ubuntu 24.04, 60 fps on the Intel UHD 630 integrated GPU. Show the Rust/GDScript split as a diagram.
4. The constitution: its eight principles, and that it was amended as the project learned.
5. The loop every milestone ran: specify, clarify, plan, tasks, implement, playtest, merge. Who did what: Claude as game architect drafted the specify and plan prompts, the coding agent built and ran checks, I chose, approved, played and decided.
6. Acceptance checks you play: real examples from one spec, beside the technical quality gate.
7. The milestones as a timeline grouped into first slice, full game and painted cast, showing where milestones were split and why (task counts from tasks.md).
8. Early decisions that paid off later: a decision, the milestone it was made in, and what it made easy later (for example, a player index from M1 making co-op in M7 an extension).
9. Playtests as the real gates, using my own quoted verdicts from the brief's status notes and the research notes.
10. The art track: characters painted by the coding agent in GIMP over MCP, approved at real scale, and the lessons learned.
11. Takeaways for someone starting out.
12. Questions.

## Rules

- Use only facts, numbers, dates and quotes found in the sources, including "Facts from me". Quote my verdicts exactly as written there. Never invent a statistic, a quote or a date; if something I'd want is missing, put a bracketed placeholder like [date] and list every placeholder in your reply.
- Each slide makes one point, stated in its title as a finding, not a topic.
- Prefer shapes over bullet lists: a diagram for the stack, a flow for the loop, a timeline for the milestones, a two-column table for decisions and payoffs, big quotes for the playtests.
- No emoji, no stock photos, no Golden Axe or Frazetta images.
- Add speaker notes to every slide: a talk track of about 45 seconds, in my voice, with one concrete example from the project per slide.

## Design: make it unforgettable, not generic

The deck must look like it belongs to this game, not like a template. Before writing any slide, decide a design concept in one sentence and state it in your reply. Build it from the game's own world:

- The world: a dark fantasy battle at dusk. Near-black grounds, a burning crimson-to-black sky gradient, silhouetted figures with a thin warm rim of light, ember and firelight as the only bright accents. Bone-white text. Use colour like the game does: almost everything dark, with ember orange reserved for the one thing each slide wants the eye on.
- The game's own art is the hero of the deck. Use the painted characters from godot/art/ and any game screenshots: the hero on the cover, the grunt, brute, Ash Warlord and beast where their milestones appear, a real screenshot of the stage on the timeline. Real art from the project beats any decoration. If none are available, use bold silhouettes and shapes instead, never stock images.
- Structure the talk like the game: section breaks are full-bleed "stage cards" in the style of a brawler's level intro. Name the three stages after the timeline's groups (first slice, full game, painted cast); the exact wording is yours, for example "STAGE 1 · THE FIRST SLICE". Each card sits on the burning-sky gradient.
- Make the timeline a side-scrolling level: milestones as encounters along a lane running left to right, split milestones as paired encounters, the go or no-go decision as a boss gate.
- Show the constitution as something weighty and permanent (a carved or engraved feel through type and framing), not eight identical cards.
- Give the playtest quotes the drama of a victory screen: one quote per slide is fine, huge type, the rest of the slide nearly empty.
- Typography with character: a condensed or display face with weight for headings, set large and tight, paired with a quiet, highly readable text face. Never the default system fonts. See "Format" for where the fonts must come from.
- Vary the composition from slide to slide: full-bleed images, asymmetric layouts, one giant number, a diagram filling the slide. Never repeat the same grid of three cards across slides, and no bullet-list slides beyond the takeaways.
- Motion with purpose: elements arriving like a fighter entering the screen (a short slide-in with a slight overshoot), the timeline revealing encounter by encounter, a brief ember flash on the slide's key point. Nothing that delays the speaker or loops forever. The overshoot and the flash are for HTML only; see "Format".
- Readability still wins: text large enough for the back of the room, strong contrast on every background, nothing important shown by colour alone.

## Format

### .pptx

- I present it in Google Slides, so it must survive the import. A .pptx can't carry its fonts, so use fonts that Google Slides offers (Google Fonts) and name them in your reply.
- Simple entrance animations only (fade, fly-in), starting on their own; no overshoot or flash.
- Speaker notes go in each slide's notes.

### .html

- One self-contained file: fonts (subset is fine) and images embedded, so it works offline in any browser.
- Arrow keys, Page Up and Page Down, a clicker and a mouse click move between slides; F toggles full screen; N shows and hides the speaker notes.
- Every animation plays once and finishes within about three seconds, with nothing waiting for a click. Skip the animations when the computer asks for reduced motion.

## Before you build

Share the slide titles as an outline first, with the design concept, and wait for my go-ahead.

## After you build

Render every slide to an image (for .pptx, convert to PDF with LibreOffice and then to images, keeping in mind LibreOffice substitutes fonts it lacks; for .html, take a screenshot of each slide in a headless browser, with the animations finished) and look at each one. Fix anything cut off, overlapping or too small to read.

Then look at the deck as a whole and ask: would someone in the audience remember this deck a week later, and could it have been made for any other project? If the answer to the second is yes for any slide, redesign that slide.

## Files

- Do not change any file outside docs/talks/. Build scripts, cut-out images, renders and other working files go in the session's scratchpad.
- Do not commit the deck: it embeds the project's images, which stay out of git. When it is done, offer to upload the .pptx to my Google Drive.
