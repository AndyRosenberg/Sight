`ui.theme` defines the tokens every surface uses: paper, ink, accent, muted, danger, and the type scale. Components consume tokens, never raw hex.

The palette is warm and low-contrast on purpose; the map and the prose are the content, and the chrome should recede. Dark mode is a second token set, not a second stylesheet. A new color is a change to the theme, not a change to a component.
