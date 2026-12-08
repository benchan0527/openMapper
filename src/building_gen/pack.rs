//! A pack of facade and roof textures for the made buildings, as blosm's asset packs are: real
//! pictures of facades, each covering a known number of window bays and storeys, tiled over the
//! walls so whole windows and whole storeys fall on each wall; ground floors with their doors
//! and shop windows; roofs covering a known number of metres.
//!
//! A pack is a folder of pictures (`.png`, `.jpg`, `.dds`, `.bmp`, `.tga`) named by what they
//! show, words joined by `_` or `-` in any order:
//!
//! * `facade_apartments_3x4.jpg`: an upper floors' facade of apartments, 3 bays wide and 4
//!   storeys high (`facade` or `upper` or `wall`; no size: one bay, one storey);
//! * `ground_commercial_2.jpg`: a ground floor of shops, 2 bays wide (`ground`; no size: 2);
//! * `roof_tiles_4m.jpg`: a roof of tiles, one picture covering 4 m (`roof`; no size: 4 m).
//!
//! The use is one of `house`, `apartments` (`flats`, `residential`), `commercial` (`shop`,
//! `retail`, `office`), `industrial` (`works`), `public` (`civic`), `garage`, `church`, or none
//! (any building); a roof's look one of `tiles`, `metal`, `gravel` (`flat`), or none.

use std::path::{Path, PathBuf};

use super::texture::{Facade, RoofLook};

/// What a picture of the pack is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Slot {
    Upper,
    Ground,
    Roof,
}

/// One picture of a pack.
#[derive(Clone, Debug, PartialEq)]
pub struct PackTex {
    pub file: PathBuf,
    pub slot: Slot,
    /// The facades it is for (None: any).
    pub facade: Option<Facade>,
    /// The roofs it is for (None: any).
    pub roof: Option<RoofLook>,
    /// Across: bays (facades, ground floors) or metres (roofs).
    pub across: f64,
    /// Up: storeys (facades); 1 otherwise.
    pub up: f64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pack {
    pub textures: Vec<PackTex>,
}

fn facade_of(w: &str) -> Option<Facade> {
    Some(match w {
        "house" | "houses" | "detached" => Facade::House,
        "apartments" | "flats" | "residential" | "apartment" => Facade::Apartments,
        "commercial" | "shop" | "shops" | "retail" | "office" | "offices" => Facade::Commercial,
        "industrial" | "works" | "factory" | "warehouse" => Facade::Industrial,
        "public" | "civic" | "school" => Facade::Public,
        "garage" | "garages" => Facade::Garage,
        "church" => Facade::Church,
        _ => return None,
    })
}

fn roof_of(w: &str) -> Option<RoofLook> {
    Some(match w {
        "tiles" | "tile" | "tiled" | "slate" => RoofLook::Tiles,
        "metal" | "sheet" | "tin" | "copper" => RoofLook::Metal,
        "gravel" | "flat" | "concrete" | "tar" => RoofLook::Gravel,
        _ => return None,
    })
}

/// A picture's file name read (None: not a picture of a pack).
pub fn parse(path: &Path) -> Option<PackTex> {
    let ext = path.extension()?.to_string_lossy().to_lowercase();
    if !matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "dds" | "bmp" | "tga") {
        return None;
    }
    let stem = path.file_stem()?.to_string_lossy().to_lowercase();
    let words: Vec<&str> = stem.split(['_', '-', ' ']).filter(|w| !w.is_empty()).collect();
    let slot = words.iter().find_map(|w| match *w {
        "facade" | "upper" | "wall" | "walls" => Some(Slot::Upper),
        "ground" | "groundfloor" | "shopfront" => Some(Slot::Ground),
        "roof" | "roofs" => Some(Slot::Roof),
        _ => None,
    })?;
    let facade = words.iter().find_map(|w| facade_of(w));
    let roof = words.iter().find_map(|w| roof_of(w));
    let mut across = match slot {
        Slot::Upper => 1.0,
        Slot::Ground => 2.0,
        Slot::Roof => 4.0,
    };
    let mut up = 1.0;
    for w in &words {
        if let Some((a, b)) = w.split_once('x') {
            if let (Ok(a), Ok(b)) = (a.parse::<f64>(), b.parse::<f64>()) {
                across = a.max(0.1);
                up = b.max(1.0).round();
            }
        } else if let Some(m) = w.strip_suffix('m').and_then(|m| m.parse::<f64>().ok()) {
            across = m.max(0.1);
        } else if let Ok(n) = w.parse::<f64>() {
            across = n.max(0.1);
        }
    }
    if slot != Slot::Upper {
        up = 1.0;
    }
    Some(PackTex { file: path.to_path_buf(), slot, facade, roof, across, up })
}

impl Pack {
    /// The pictures of a folder (and its folders, one level down), in name order.
    pub fn read(dir: &Path) -> Result<Pack, String> {
        let mut files: Vec<PathBuf> = Vec::new();
        let list = |d: &Path, out: &mut Vec<PathBuf>| -> Result<Vec<PathBuf>, String> {
            let mut dirs = Vec::new();
            for e in std::fs::read_dir(d).map_err(|e| format!("{}: {e}", d.display()))?.flatten() {
                let p = e.path();
                if p.is_dir() {
                    dirs.push(p);
                } else {
                    out.push(p);
                }
            }
            Ok(dirs)
        };
        for sub in list(dir, &mut files)? {
            let _ = list(&sub, &mut files);
        }
        files.sort();
        let textures: Vec<PackTex> = files.iter().filter_map(|p| parse(p)).collect();
        if textures.is_empty() {
            return Err(crate::i18n::tr("No facade, ground floor or roof picture in the folder (see the naming in the window's help)", "В папке нет картинок фасадов, первых этажей или крыш (см. правила имён в подсказке окна)").into());
        }
        Ok(Pack { textures })
    }

    /// A picture for this slot and kind of building (one made for it, else one for any), the
    /// pick (0..1) choosing among them; None where the pack has none.
    pub fn pick(&self, slot: Slot, facade: Facade, roof: RoofLook, pick: f64) -> Option<&PackTex> {
        let fits = |t: &&PackTex, exact: bool| {
            t.slot == slot
                && match slot {
                    Slot::Roof => if exact { t.roof == Some(roof) } else { t.roof.is_none() },
                    _ => if exact { t.facade == Some(facade) } else { t.facade.is_none() },
                }
        };
        let mut pool: Vec<&PackTex> = self.textures.iter().filter(|t| fits(t, true)).collect();
        if pool.is_empty() {
            pool = self.textures.iter().filter(|t| fits(t, false)).collect();
        }
        pool.get(((pick * pool.len() as f64) as usize).min(pool.len().saturating_sub(1))).copied()
    }

    /// How many pictures it has of each slot.
    pub fn counts(&self) -> [usize; 3] {
        let n = |s: Slot| self.textures.iter().filter(|t| t.slot == s).count();
        [n(Slot::Upper), n(Slot::Ground), n(Slot::Roof)]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_read_and_pictures_picked_by_kind() {
        let p = |s: &str| parse(Path::new(s)).unwrap();
        let a = p("facade_apartments_3x4.jpg");
        assert_eq!((a.slot, a.facade, a.across, a.up), (Slot::Upper, Some(Facade::Apartments), 3.0, 4.0));
        let g = p("Ground-Shop-2.png");
        assert_eq!((g.slot, g.facade, g.across, g.up), (Slot::Ground, Some(Facade::Commercial), 2.0, 1.0));
        let r = p("roof_tiles_3.5m.dds");
        assert_eq!((r.slot, r.roof, r.across), (Slot::Roof, Some(RoofLook::Tiles), 3.5));
        assert!(parse(Path::new("readme.txt")).is_none());
        assert!(parse(Path::new("tree.png")).is_none());
        let any = p("wall_2x1.jpg");
        assert_eq!(any.facade, None);
        let pack = Pack { textures: vec![a.clone(), any.clone(), r.clone()] };
        assert_eq!(pack.pick(Slot::Upper, Facade::Apartments, RoofLook::Tiles, 0.0).unwrap().file, a.file);
        assert_eq!(pack.pick(Slot::Upper, Facade::House, RoofLook::Tiles, 0.0).unwrap().file, any.file, "one for any building where none is for houses");
        assert!(pack.pick(Slot::Ground, Facade::House, RoofLook::Tiles, 0.0).is_none());
        assert!(pack.pick(Slot::Roof, Facade::House, RoofLook::Metal, 0.0).is_none());
    }
}
