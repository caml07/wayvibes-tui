# Themes

WayVibes TUI includes these palettes:

- `sampler`, `sampler-light`
- `gruvbox`, `gruvbox-light`
- `tokyo-night`, `tokyo-night-light`
- `rose-pine`, `rose-pine-light`
- `kanagawa`, `kanagawa-light`
- `everforest`, `everforest-light`

Press `t` to open Theme Lab. Use `j`/`k` or the arrow keys to preview a palette, `Enter` to save it, and `Esc` to restore the prior palette.

## Add A Theme

Create this file, then restart `wayvibes-tui`:

```text
$XDG_CONFIG_HOME/wayvibes-tui/themes.json
```

When `XDG_CONFIG_HOME` is unset, its path is `~/.config/wayvibes-tui/themes.json`.

The file is a JSON object: each key is the theme name displayed in Theme Lab and each value is its complete palette. Colors use six-digit hexadecimal RGB values; the leading `#` is optional.

```json
{
  "midnight-teal": {
    "background": "#10191b",
    "surface": "#172326",
    "raised": "#213235",
    "well": "#0b1214",
    "text": "#d4e7e3",
    "accent": "#55d6be",
    "accent_dim": "#244a45",
    "success": "#9fca72",
    "danger": "#eb7a77",
    "border": "#355456",
    "muted": "#83a3a0",
    "dim": "#587572"
  }
}
```

Every field is required. An incomplete palette, an invalid color, or invalid JSON is ignored. Custom themes appear after the built-in palettes.

## Override A Built-In

Use the exact built-in name as the object key to replace its colors while retaining its position in Theme Lab. For example, this replaces `sampler`:

```json
{
  "sampler": {
    "background": "#10191b",
    "surface": "#172326",
    "raised": "#213235",
    "well": "#0b1214",
    "text": "#d4e7e3",
    "accent": "#55d6be",
    "accent_dim": "#244a45",
    "success": "#9fca72",
    "danger": "#eb7a77",
    "border": "#355456",
    "muted": "#83a3a0",
    "dim": "#587572"
  }
}
```

Remove the matching entry and restart the TUI to restore the built-in palette.
