//! Brassblight sprites as plain data: each sprite is rows of palette characters, one character per
//! pixel (`.` = transparent). The palette and the style rules come from `assets/style.toml`, the
//! list of assets from `assets/manifest.toml`; both are read at build time with `include_str!`.
//!
//! One module per asset in `src/sprites/<id>.rs`, each with `pub const SPRITE: Sprite`. To add an
//! asset: add the module, list it in `sprites::ALL`, and add an `[[asset]]` entry to the manifest.
//! The tests check sizes, palette keys, the outline rule and that the manifest and the sprites agree.

use serde::Deserialize;
use std::sync::OnceLock;

pub mod sprites;

/// The style file, read at build time.
pub const STYLE_TOML: &str = include_str!("../../../assets/style.toml");
/// The asset manifest, read at build time.
pub const MANIFEST_TOML: &str = include_str!("../../../assets/manifest.toml");
/// The palette key of a transparent pixel.
pub const TRANSPARENT: char = '.';
/// The most colours the palette may have.
pub const MAX_COLORS: usize = 24;

/// What a sprite shows. The outline rule applies to tiles and units, not to markers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A hex terrain tile: fills the hex shape, with the hex border in the outline colour.
    Tile,
    /// A unit, drawn over a tile.
    Unit,
    /// A thin marker over a tile (cursor, highlight). Exempt from the outline rule.
    Marker,
}

/// A pixel sprite: `height` rows of `width` palette characters each.
#[derive(Clone, Copy, Debug)]
pub struct Sprite {
    pub width: usize,
    pub height: usize,
    pub kind: Kind,
    pub rows: &'static [&'static str],
}

impl Sprite {
    /// The palette key at `(x, y)`, from the top-left corner. `None` outside the sprite.
    pub fn key(&self, x: usize, y: usize) -> Option<char> {
        self.rows.get(y).and_then(|row| row.chars().nth(x))
    }

    /// True when the pixel at `(x, y)` is drawn (not transparent, inside the sprite).
    pub fn is_opaque(&self, x: usize, y: usize) -> bool {
        self.key(x, y).is_some_and(|c| c != TRANSPARENT)
    }

    /// RGBA bytes, row by row from the top, 4 bytes per pixel. A transparent pixel is
    /// `[0, 0, 0, 0]`. A key that is not in the palette becomes opaque magenta, so it stands out
    /// (the tests make sure that no sprite has one).
    pub fn to_rgba(&self, palette: &Palette) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.width * self.height * 4);
        for y in 0..self.height {
            for x in 0..self.width {
                let rgba = match self.key(x, y) {
                    None | Some(TRANSPARENT) => [0, 0, 0, 0],
                    Some(c) => palette.get(c).unwrap_or([255, 0, 255, 255]),
                };
                out.extend_from_slice(&rgba);
            }
        }
        out
    }
}

/// One palette colour.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PaletteColor {
    pub key: char,
    pub name: String,
    pub rgba: [u8; 4],
}

/// The named colours of `assets/style.toml`.
#[derive(Clone, Debug)]
pub struct Palette {
    pub colors: Vec<PaletteColor>,
}

impl Palette {
    /// The colour of palette key `key`. `None` for `.` and for unknown keys.
    pub fn get(&self, key: char) -> Option<[u8; 4]> {
        self.colors.iter().find(|c| c.key == key).map(|c| c.rgba)
    }

    pub fn contains(&self, key: char) -> bool {
        self.colors.iter().any(|c| c.key == key)
    }
}

/// The parsed `assets/style.toml`.
#[derive(Clone, Debug)]
pub struct Style {
    pub palette: Palette,
    pub sprite_width: usize,
    pub sprite_height: usize,
    /// The palette key of the 1-pixel dark outline.
    pub outline: char,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct StyleFile {
    sprite: SpriteSection,
    outline: OutlineSection,
    color: Vec<ColorEntry>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SpriteSection {
    width: usize,
    height: usize,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct OutlineSection {
    key: String,
    width: usize,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ColorEntry {
    key: String,
    name: String,
    hex: String,
}

/// Parses `#rrggbb` or `#rrggbbaa`.
pub fn parse_hex_color(s: &str) -> Result<[u8; 4], String> {
    let digits = s.strip_prefix('#').ok_or_else(|| format!("colour '{s}' must start with #"))?;
    if !(digits.len() == 6 || digits.len() == 8) || !digits.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(format!("colour '{s}' must be #rrggbb or #rrggbbaa"));
    }
    let byte = |i: usize| u8::from_str_radix(&digits[i..i + 2], 16).expect("checked hex digits");
    let alpha = if digits.len() == 8 { byte(6) } else { 255 };
    Ok([byte(0), byte(2), byte(4), alpha])
}

impl Style {
    /// Parses and checks a style file: at most `MAX_COLORS` colours, one-character keys that are
    /// unique and not `.`, unique names, valid colours, an outline key that is in the palette.
    pub fn parse(text: &str) -> Result<Style, String> {
        let file: StyleFile = toml::from_str(text).map_err(|e| format!("style.toml: {e}"))?;
        if file.color.is_empty() || file.color.len() > MAX_COLORS {
            return Err(format!("style.toml: the palette needs 1 to {MAX_COLORS} colours, not {}", file.color.len()));
        }
        let mut colors: Vec<PaletteColor> = Vec::new();
        for entry in file.color {
            let mut chars = entry.key.chars();
            let (Some(key), None) = (chars.next(), chars.next()) else {
                return Err(format!("style.toml: key '{}' must be exactly one character", entry.key));
            };
            if key == TRANSPARENT || !key.is_ascii_graphic() {
                return Err(format!("style.toml: key '{key}' must be a visible ASCII character other than '.'"));
            }
            if colors.iter().any(|c| c.key == key) {
                return Err(format!("style.toml: key '{key}' is used twice"));
            }
            if entry.name.trim().is_empty() || colors.iter().any(|c| c.name == entry.name) {
                return Err(format!("style.toml: colour name '{}' is empty or used twice", entry.name));
            }
            let rgba = parse_hex_color(&entry.hex).map_err(|e| format!("style.toml: {e}"))?;
            colors.push(PaletteColor { key, name: entry.name, rgba });
        }
        let palette = Palette { colors };
        let mut outline = file.outline.key.chars();
        let (Some(outline), None) = (outline.next(), outline.next()) else {
            return Err("style.toml: the outline key must be exactly one character".to_string());
        };
        if !palette.contains(outline) {
            return Err(format!("style.toml: the outline key '{outline}' is not in the palette"));
        }
        if file.outline.width != 1 {
            return Err("style.toml: the outline is 1 pixel wide".to_string());
        }
        if file.sprite.width == 0 || file.sprite.height == 0 {
            return Err("style.toml: the sprite size must not be 0".to_string());
        }
        Ok(Style { palette, sprite_width: file.sprite.width, sprite_height: file.sprite.height, outline })
    }
}

/// The style from `assets/style.toml`. Panics when the file is invalid (a test checks it).
pub fn style() -> &'static Style {
    static STYLE: OnceLock<Style> = OnceLock::new();
    STYLE.get_or_init(|| Style::parse(STYLE_TOML).unwrap_or_else(|e| panic!("{e}")))
}

/// The palette from `assets/style.toml`.
pub fn palette() -> &'static Palette {
    &style().palette
}

/// One `[[asset]]` entry of `assets/manifest.toml`.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct ManifestEntry {
    pub id: String,
    pub description: String,
    /// `<width>x<height>`, e.g. `16x16`.
    pub size: String,
    /// `needs-sprite`, `draft` or `approved`.
    pub status: String,
}

impl ManifestEntry {
    /// `(width, height)` from `size`.
    pub fn dimensions(&self) -> Result<(usize, usize), String> {
        let (w, h) = self.size.split_once('x').ok_or_else(|| format!("{}: bad size '{}'", self.id, self.size))?;
        let parse = |v: &str| v.parse::<usize>().map_err(|_| format!("{}: bad size '{}'", self.id, self.size));
        Ok((parse(w)?, parse(h)?))
    }
}

#[derive(Deserialize)]
struct ManifestFile {
    asset: Vec<ManifestEntry>,
}

/// The statuses an asset may have.
pub const STATUSES: [&str; 3] = ["needs-sprite", "draft", "approved"];

/// Parses `assets/manifest.toml`.
pub fn manifest() -> Result<Vec<ManifestEntry>, String> {
    let file: ManifestFile = toml::from_str(MANIFEST_TOML).map_err(|e| format!("manifest.toml: {e}"))?;
    Ok(file.asset)
}

/// The sprite with this manifest id, or `None`.
pub fn sprite(id: &str) -> Option<&'static Sprite> {
    sprites::ALL.iter().find(|(i, _)| *i == id).map(|(_, s)| *s)
}

/// The ids of all sprites, in `sprites::ALL` order.
pub fn ids() -> impl Iterator<Item = &'static str> {
    sprites::ALL.iter().map(|(id, _)| *id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn style_file_is_valid() {
        let style = Style::parse(STYLE_TOML).unwrap_or_else(|e| panic!("{e}"));
        assert!(style.palette.colors.len() <= MAX_COLORS);
        assert_eq!((style.sprite_width, style.sprite_height), (16, 16));
        assert_eq!(style.outline, 'k');
        // The outline is dark: every channel below a third of full brightness.
        let outline = style.palette.get(style.outline).unwrap();
        assert!(outline[..3].iter().all(|v| *v < 85), "{outline:?}");
        assert_eq!(palette().get('k'), Some(outline));
        assert_eq!(palette().get(TRANSPARENT), None);
    }

    #[test]
    fn style_parse_rejects_bad_files() {
        let good = "[sprite]\nwidth = 16\nheight = 16\n[outline]\nkey = \"k\"\nwidth = 1\n\
                    [[color]]\nkey = \"k\"\nname = \"outline\"\nhex = \"#101010\"\n";
        assert!(Style::parse(good).is_ok());
        let cases = [
            (good.replace("\"#101010\"", "\"#1010\""), "#rrggbb"),
            (good.replace("key = \"k\"\nname", "key = \".\"\nname"), "other than '.'"),
            (good.replace("key = \"k\"\nname", "key = \"kk\"\nname"), "exactly one character"),
            (good.replace("[outline]\nkey = \"k\"", "[outline]\nkey = \"z\""), "not in the palette"),
            (good.replace("width = 1", "width = 2"), "1 pixel"),
            (format!("{good}[[color]]\nkey = \"k\"\nname = \"other\"\nhex = \"#202020\"\n"), "used twice"),
            ("not toml [".to_string(), "style.toml"),
        ];
        for (text, needle) in cases {
            let err = Style::parse(&text).expect_err(needle);
            assert!(err.contains(needle), "{needle}: {err}");
        }
        let mut many = good.to_string();
        for i in 0..MAX_COLORS {
            many += &format!("[[color]]\nkey = \"{}\"\nname = \"c{i}\"\nhex = \"#202020\"\n", (b'A' + i as u8) as char);
        }
        assert!(Style::parse(&many).unwrap_err().contains("1 to 24 colours"));
    }

    #[test]
    fn hex_colors() {
        assert_eq!(parse_hex_color("#c49a35"), Ok([0xc4, 0x9a, 0x35, 255]));
        assert_eq!(parse_hex_color("#c49a3580"), Ok([0xc4, 0x9a, 0x35, 0x80]));
        assert!(parse_hex_color("c49a35").is_err());
        assert!(parse_hex_color("#c49a3g").is_err());
    }

    #[test]
    fn every_sprite_has_the_manifest_size() {
        let manifest = manifest().unwrap();
        for (id, sprite) in sprites::ALL {
            let entry = manifest.iter().find(|e| e.id == *id).unwrap_or_else(|| panic!("{id} is not in the manifest"));
            let (w, h) = entry.dimensions().unwrap();
            assert_eq!((sprite.width, sprite.height), (w, h), "{id}");
            assert_eq!((w, h), (style().sprite_width, style().sprite_height), "{id}: the style sets the sprite size");
            assert_eq!(sprite.rows.len(), h, "{id}: number of rows");
            for (y, row) in sprite.rows.iter().enumerate() {
                assert_eq!(row.chars().count(), w, "{id}: row {y} '{row}'");
            }
        }
    }

    #[test]
    fn every_sprite_uses_only_palette_keys() {
        for (id, sprite) in sprites::ALL {
            for (y, row) in sprite.rows.iter().enumerate() {
                for (x, c) in row.chars().enumerate() {
                    assert!(c == TRANSPARENT || palette().contains(c), "{id}: '{c}' at ({x}, {y}) is not in the palette");
                }
            }
            assert!((0..sprite.height).any(|y| (0..sprite.width).any(|x| sprite.is_opaque(x, y))), "{id} is empty");
        }
    }

    #[test]
    fn manifest_and_sprites_agree() {
        let manifest = manifest().unwrap();
        for entry in &manifest {
            assert!(STATUSES.contains(&entry.status.as_str()), "{}: status '{}'", entry.id, entry.status);
            assert!(!entry.description.trim().is_empty(), "{}", entry.id);
            // `needs-sprite` says that there is no sprite yet. With a sprite the asset is at least a draft.
            assert_eq!(sprite(&entry.id).is_none(), entry.status == "needs-sprite", "{}: '{}'", entry.id, entry.status);
        }
        for id in ids() {
            assert_eq!(manifest.iter().filter(|e| e.id == id).count(), 1, "sprite '{id}' needs exactly one manifest entry");
        }
        // Ids are unique in the registry.
        for id in ids() {
            assert_eq!(ids().filter(|i| *i == id).count(), 1, "{id}");
        }
    }

    #[test]
    fn renderer_ids_have_sprites() {
        let needed = [
            "plain", "scrub", "rock", "ridge", "rubble", "ada", "brask", "cog", "rampart", "ripper", "turned_pilot",
            "blightling", "brassback", "sporemaw", "gearhorn", "wreck", "cache", "trap", "blight_pod", "tracks", "cursor",
            "highlight", "spitter",
        ];
        for id in needed {
            assert!(sprite(id).is_some(), "{id}");
        }
        assert!(sprite("dragon").is_none());
    }

    #[test]
    fn no_asset_needs_a_sprite() {
        for entry in manifest().unwrap() {
            assert_ne!(entry.status, "needs-sprite", "{}", entry.id);
            assert!(!entry.description.contains("Until it has a sprite"), "{}", entry.id);
        }
    }

    /// The 1-pixel dark outline rule from style.toml, for tiles and units.
    #[test]
    fn tiles_and_units_have_a_dark_outline() {
        let outline = style().outline;
        for (id, sprite) in sprites::ALL {
            if sprite.kind == Kind::Marker {
                continue;
            }
            for y in 0..sprite.height {
                for x in 0..sprite.width {
                    if !sprite.is_opaque(x, y) {
                        continue;
                    }
                    let edge = x == 0 || y == 0 || x + 1 == sprite.width || y + 1 == sprite.height;
                    let next_to_clear = !sprite.is_opaque(x.wrapping_sub(1), y)
                        || !sprite.is_opaque(x + 1, y)
                        || !sprite.is_opaque(x, y.wrapping_sub(1))
                        || !sprite.is_opaque(x, y + 1);
                    if edge || next_to_clear {
                        assert_eq!(sprite.key(x, y), Some(outline), "{id}: border pixel ({x}, {y}) must be the outline");
                    }
                }
            }
        }
    }

    /// Terrain tiles fill exactly the hex shape, so they tile the map without gaps or overlaps.
    #[test]
    fn tiles_fill_the_hex_mask() {
        for (id, sprite) in sprites::ALL {
            if sprite.kind != Kind::Tile {
                continue;
            }
            for y in 0..sprite.height {
                for x in 0..sprite.width {
                    assert_eq!(sprite.is_opaque(x, y), sprites::in_hex_mask(x, y), "{id}: ({x}, {y})");
                }
            }
        }
    }

    #[test]
    fn rgba_bytes() {
        let sprite = sprite("plain").unwrap();
        let bytes = sprite.to_rgba(palette());
        assert_eq!(bytes.len(), 16 * 16 * 4);
        // (0, 0) is outside the hex: transparent.
        assert_eq!(bytes[..4], [0, 0, 0, 0]);
        // (7, 0) is the top of the hex: the outline colour.
        assert_eq!(bytes[7 * 4..8 * 4], palette().get('k').unwrap());
        // An unknown key becomes magenta.
        let odd = Sprite { width: 2, height: 1, kind: Kind::Marker, rows: &["?."] };
        assert_eq!(odd.to_rgba(palette()), [255, 0, 255, 255, 0, 0, 0, 0]);
    }
}
