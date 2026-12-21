# Rainbow Piano Party Art Notes

- `stage-backdrop-v1.png` is the low-contrast full-bleed stage background for the approved berry-purple piano-party direction in `designs/game-overhaul-v2/effects/04.png`.
- The background contains no text, lanes, keys, controls, or characters. The four-lane track, falling note, feedback, score, mode controls, and four interactive keys remain live UI nodes.
- Keep the center stage dark enough for the note track and preserve the lower dark band behind the live keys.
- Image generated for this project at 16:9. At runtime it covers the viewport with uniform scaling and centered edge cropping; the track and keys remain code-rendered and interactive without distorting the stage.
- Landscape uses a dedicated full-width lane layout: score/combo/note count and the three actual modes sit in a slim header, while the live note and feedback overlay the four lanes. Four A/S/D/F touch keys remain in one bottom row; help, library, and restart use compact header keys.
- At common landscape sizes the track should receive the remaining height after the header and key row (about 70% at 844×390 and 84% at 1920×1080). Portrait keeps its separate tall-track composition.
