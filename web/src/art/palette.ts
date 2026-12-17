// Code2Quest's own 16-colour palette. Sprites refer to colours by their hex digit (0-f).
export const PALETTE = [
  "#0d0b14", // 0 ink: outlines, deepest shadow
  "#2a2238", // 1 plum: dark background, wall shadow
  "#4b3d5c", // 2 dusk: walls, stone
  "#7a6b8a", // 3 lavender grey: stone highlight, floor detail
  "#c2b8c9", // 4 pale: metal, light stone
  "#f4efe6", // 5 bone: highlights, text
  "#3b1f2b", // 6 oxblood: dark wood, deep red shadow
  "#a33b3b", // 7 brick: red, hearts, danger
  "#e07a3f", // 8 ember: fire, orange
  "#f2c14e", // 9 gold: sparks, treasure, fire core
  "#2f4a3a", // a moss: dark green, grass shadow
  "#5f8a4a", // b leaf: grass, foliage
  "#a8c66c", // c lime: light foliage, potions
  "#1f3550", // d deep blue: water, night, UI panels
  "#3f7cac", // e steel blue: the hero's cloak, magic
  "#8fd0e0", // f ice: glints, magic highlight
] as const;

export type ColorIndex = number; // 0..15
