The view domain turns the index into a projection. A view type declares its layer, its source, and whether it needs layout. The registry resolves a view id to a type and falls back to the layer default when a type is unknown.

The first types are `flow`, `prose`, and `source`; their renderers live in `map.canvas`, `story.render`, and `editor.view`. A new type is data plus a renderer, not a new model.
