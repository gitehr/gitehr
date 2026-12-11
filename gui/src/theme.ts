import { createTheme, type MantineColorsTuple } from "@mantine/core";

// GitEHR v2 burgundy. Shade 6, the one Mantine uses for filled controls in
// the light scheme, is the brand burgundy #6d1a36; the lighter shades serve
// light variants and tints. Danger stays Mantine red, a clearly different hue.
const burgundy: MantineColorsTuple = [
  "#fbf0f3",
  "#f3dce3",
  "#e6b5c4",
  "#d88ba4",
  "#c56384",
  "#a83f64",
  "#6d1a36",
  "#5c162e",
  "#4a1125",
  "#380c1c",
];

export const theme = createTheme({
  primaryColor: "burgundy",
  colors: { burgundy },
  fontFamily: "Inter, system-ui, -apple-system, BlinkMacSystemFont, Segoe UI, sans-serif",
  fontFamilyMonospace: "JetBrains Mono, ui-monospace, SFMono-Regular, Menlo, monospace",
  defaultRadius: "sm",
  headings: {
    fontFamily: "Inter, system-ui, -apple-system, BlinkMacSystemFont, Segoe UI, sans-serif",
    fontWeight: "600",
  },
});
