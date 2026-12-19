# Prompt 2: remove the "shiny" layout and the Ember theme

---

Two removals. Search first and list every reference before deleting anything.

**A. Shiny layout.** Find the "shiny" layout / shine effect (search for `shiny`, `shine`, `gloss`, `sheen`, `shimmer` in components, CSS, settings schema, layout registry). Remove the layout option, its CSS/animations and its settings entry. If a user's saved settings have the shiny layout selected, migrate them to the default layout on load. Nothing else should look different.

**B. Ember theme.** Remove the `ember` theme: its CSS/tokens, the registry entry, the settings picker item, any ember-only assets. Migration: saved theme `ember` becomes `graphite`. Keep `graphite` and `frost` exactly as they look now.

After: run the build, grep again for `shiny|ember` and show me zero results (except the migration code). Show me the diff summary.
