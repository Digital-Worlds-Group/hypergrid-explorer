// Original copyright notices of the code this file ports or follows, from the
// Second Life viewer and Firestorm sources (indra/):
//   llappearance/llavatarappearance.cpp,
//   llappearance/llavatarappearancedefines.cpp, llappearance/llpolymesh.cpp,
//   llappearance/llpolymesh.h, llappearance/llpolymorph.cpp,
//   newview/llvoavatar.cpp, llimagej2coj/llimagej2coj.cpp
//     Copyright (C) 2010, Linden Research, Inc.
//     originally LGPL 2.1 only
//   newview/character/avatar_lad.xml
//     Copyright (C) Linden Research, Inc. and The Phoenix Firestorm Project, Inc.
//     originally the sources' LICENSE (LGPL 2.1)
// Firestorm's changes to these sources: Copyright (C) The Phoenix Firestorm
// Project, Inc. Translated to Rust and modified by the HyperGrid Explorer
// contributors from October 2026 on (dates in the Git history). LGPL 2.1 code
// is distributed here under GPL-3.0-or-later.
// See NOTICE.md.

//! Morphs of the system avatar body: the visual parameters that move the
//! vertices of the base meshes (`*.llm`): sex, body fat, the sliders of the
//! face, the shape of the system hair, the eyelashes, the skirt.
//!
//! Port of LLPolyMorphTarget::apply and LLPolyMesh::initializeForMorph
//! (indra/llappearance/llpolymorph.cpp and llpolymesh.cpp, originally LGPL
//! 2.1). In `avatar_lad.xml` each `<mesh>` lists the parameters that drive a
//! morph of its file; a parameter's name is its morph's. Firestorm keeps one
//! copy of the meshes per avatar and adds weight differences to it as the
//! sliders move; here a body part is built once for a set of weights, off
//! the main thread, and avatars with the same weights share it.
//!
//! The seven morphs of `<morph_masks>` (loose clothes, flared sleeves and
//! legs, long cuffs, low crotch, facial hair) are weighed, vertex by vertex,
//! by their bake's morph mask (LLPolyMorphTarget::applyMask,
//! LLPolyVertexMask::generateMask). Until that mask is known they are not
//! applied (`mNumMorphMasksPending`). Firestorm takes it from its own bake
//! for itself and from the fifth channel of a bake for the others
//! (LLVOAvatar::onBakedTextureMasksLoaded); here only our own local bakes
//! give one (`local_bakes.rs`): HGE's decoder shows the first four
//! channels only, and a bake without a fifth one leaves Firestorm without a
//! mask as well (LLImageJ2COJ::decodeImpl gives no channel, "NO aux
//! source"), so the morphs of the others wait, as there.

use super::avatar::AvatarPart;
use super::jobs::FaceGeom;
use glam::Vec3;
use hge_assets::LlmMesh;
use hge_llsd::xml;
use hge_render::Vertex;
use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};
use uuid::Uuid;
/// NORMAL_SOFTEN_FACTOR (llpolymorph.cpp): a morph bends the normals less
/// than it moves the vertices.
const NORMAL_SOFTEN_FACTOR: f32 = 0.65;

/// One morph of a body part and the parameter that weighs it.
#[derive(Debug, Clone)]
pub struct MorphTarget {
    pub param: i32,
    pub(super) vertices: Vec<u32>,
    pub(super) d_positions: Vec<Vec3>,
    pub(super) d_normals: Vec<Vec3>,
    d_uvs: Vec<[f32; 2]>,
    /// The bake mask that weighs it, for a morph of `<morph_masks>`.
    pub(super) mask: Option<TargetMask>,
}

/// Which bake's morph mask weighs a morph, and whether inverted
/// (LLAvatarAppearance::LLMaskedMorph: `body_region`, `invert`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MaskSlot {
    pub bake_te: usize,
    pub invert: bool,
}

/// A masked morph's mask, and the texture coordinates it is read at for
/// each of its vertices: those of the vertex's shared one when the mesh
/// welds it (LLPolyVertexMask::generateMask, getSharedVert).
#[derive(Debug, Clone)]
pub struct TargetMask {
    pub slot: MaskSlot,
    uvs: Vec<[f32; 2]>,
}

/// A bake's morph mask: one byte a pixel, rows from top to bottom as the
/// bake's own (`wearable_editor::bake::Baked`).
#[derive(Debug)]
pub struct MorphMask {
    width: u32,
    height: u32,
    alpha: Vec<u8>,
}

impl MorphMask {
    /// None when the bytes are not as many as the sides say.
    pub fn new(width: u32, height: u32, alpha: Vec<u8>) -> Option<Self> {
        (width > 0 && height > 0 && alpha.len() == width as usize * height as usize).then_some(Self { width, height, alpha })
    }

    /// LLPolyVertexMask::generateMask: the nearest texel below `uv`, whose
    /// V goes up from the image's bottom row as in OpenGL (Firestorm's
    /// images are stored bottom row first, ours top row first), clamped to
    /// the image; 1 - that when inverted.
    pub fn weight(&self, uv: [f32; 2], invert: bool) -> f32 {
        // (a negative or NaN coordinate goes to 0, as the clamp does)
        let s = ((uv[0] * (self.width - 1) as f32) as u32).min(self.width - 1);
        let t = ((uv[1] * (self.height - 1) as f32) as u32).min(self.height - 1);
        let row = (self.height - 1 - t) as usize;
        let value = self.alpha.get(row * self.width as usize + s as usize).copied().unwrap_or(0);
        let value = f32::from(value) / 255.0;
        if invert { 1.0 - value } else { value }
    }
}

/// The morph parameters of avatar_lad.xml: (parameter, morph name) by mesh
/// file.
pub fn mesh_params(lad: &[u8]) -> HashMap<String, Vec<(i32, String)>> {
    let mut out: HashMap<String, Vec<(i32, String)>> = HashMap::new();
    let Ok(root) = xml::parse(lad) else {
        return out;
    };
    // (wherever the parser puts the document's root)
    let mut meshes = Vec::new();
    let mut stack = vec![&root];
    while let Some(el) = stack.pop() {
        for c in el.elements() {
            match c.name.as_str() {
                "mesh" => meshes.push(c),
                _ => stack.push(c),
            }
        }
    }
    for mesh in meshes {
        let Some(file) = mesh.attr("file_name") else {
            continue;
        };
        for p in mesh.elements().filter(|p| p.name == "param" && p.child("param_morph").is_some()) {
            let (Some(id), Some(name)) = (p.attr("id").and_then(|v| v.trim().parse::<i32>().ok()), p.attr("name")) else {
                continue;
            };
            out.entry(file.to_owned()).or_default().push((id, name.to_owned()));
        }
    }
    out
}

/// The morphs of avatar_lad.xml's `<morph_masks>`, by morph name: the bake
/// face of their `body_region` (LLAvatarAppearanceDictionary's baked
/// textures) and `invert` (LLAvatarAppearance::loadMorphMasks).
pub fn morph_masks(lad: &[u8]) -> HashMap<String, MaskSlot> {
    let mut out = HashMap::new();
    let Ok(root) = xml::parse(lad) else {
        return out;
    };
    let mut stack = vec![&root];
    while let Some(el) = stack.pop() {
        for c in el.elements() {
            if c.name != "morph_masks" {
                stack.push(c);
                continue;
            }
            for mask in c.elements().filter(|m| m.name == "mask") {
                let bake_te = match mask.attr("body_region") {
                    Some("head") => 8,
                    Some("upper_body") => 9,
                    Some("lower_body") => 10,
                    Some("eyes") => 11,
                    Some("skirt") => 19,
                    Some("hair") => 20,
                    _ => continue,
                };
                if let Some(name) = mask.attr("morph_name") {
                    let invert = mask.attr("invert").is_some_and(|v| v.eq_ignore_ascii_case("true"));
                    out.insert(name.to_owned(), MaskSlot { bake_te, invert });
                }
            }
        }
    }
    out
}

/// The morphs of `mesh` that a parameter drives. A parameter listed twice
/// for a mesh keeps its first morph (the id is the visual parameter).
/// `masks`: the morphs that a bake's mask weighs ([`morph_masks`]).
pub fn targets(mesh: &LlmMesh, params: &[(i32, String)], masks: &HashMap<String, MaskSlot>) -> Vec<MorphTarget> {
    let mut seen = HashSet::new();
    // LLPolyMeshSharedData::mSharedVerts (a later pair wins, as in its map)
    let shared: HashMap<i32, i32> = if params.iter().any(|(_, name)| masks.contains_key(name)) {
        mesh.vertex_remaps.iter().copied().collect()
    } else {
        HashMap::new()
    };
    params
        .iter()
        .filter_map(|(param, name)| {
            let m = mesh.morphs.iter().find(|m| &m.name == name)?;
            let mask = masks.get(name).map(|slot| TargetMask {
                slot: *slot,
                uvs: m
                    .vertex_indices
                    .iter()
                    .map(|&v| {
                        let at = shared
                            .get(&(v as i32))
                            .and_then(|to| usize::try_from(*to).ok())
                            .unwrap_or(v as usize);
                        mesh.uvs.get(at).copied().unwrap_or([0.0, 0.0])
                    })
                    .collect(),
            });
            seen.insert(*param).then(|| MorphTarget {
                param: *param,
                vertices: m.vertex_indices.clone(),
                d_positions: m.d_positions.iter().map(|p| Vec3::from_array(*p)).collect(),
                d_normals: m.d_normals.iter().map(|n| Vec3::from_array(*n)).collect(),
                d_uvs: m.d_uvs.clone(),
                mask,
            })
        })
        .collect()
}

/// Whether a morph is applied with the bake mask the avatar has for its
/// part (`mask`: the bake it comes from): a masked morph without its mask
/// waits (LLPolyMorphTarget::apply, `mNumMorphMasksPending`).
fn waits(m: &MorphTarget, part: &AvatarPart, has_mask: bool) -> bool {
    m.mask.as_ref().is_some_and(|t| !has_mask || t.slot.bake_te != part.bake_te)
}

/// The weights of a part's morphs for an avatar (`weights`: the effective
/// weight of every visual parameter; `mask`: the bake whose morph mask the
/// avatar has for this part), and what names their set: None when no
/// morph applies, the base mesh then. A morph that waits for its mask
/// weighs nothing.
pub fn part_weights(part: &AvatarPart, weights: &HashMap<i32, f32>, mask: Option<Uuid>) -> Option<(Vec<f32>, u64)> {
    let w: Vec<f32> = part
        .morphs
        .iter()
        .map(|m| {
            if waits(m, part, mask.is_some()) {
                return 0.0;
            }
            weights.get(&m.param).copied().filter(|w| w.is_finite()).unwrap_or(0.0)
        })
        .collect();
    if w.iter().all(|w| *w == 0.0) {
        return None;
    }
    let mut h = std::collections::hash_map::DefaultHasher::new();
    for x in &w {
        x.to_bits().hash(&mut h);
    }
    // the same weights under another mask are another geometry
    if part.morphs.iter().zip(&w).any(|(m, w)| m.mask.is_some() && *w != 0.0) {
        mask.hash(&mut h);
    }
    Some((w, h.finish()))
}

/// The part with each of its morphs applied at its weight (`weights`
/// parallel to `part.morphs`), and its bounds. The masked morphs wait.
pub fn morphed(part: &AvatarPart, weights: &[f32]) -> (FaceGeom, Vec3, Vec3) {
    morphed_with(part, weights, None)
}

/// [`morphed`], with the morph mask of the part's bake: each masked morph
/// moves a vertex by its weight times the mask there
/// (LLPolyMorphTarget::apply, `maskWeight`).
pub fn morphed_with(part: &AvatarPart, weights: &[f32], mask: Option<&MorphMask>) -> (FaceGeom, Vec3, Vec3) {
    // A delta changes position, unnormalized normal and UV together.
    // Keep each vertex's running totals adjacent and visit morphs in file order.
    let mut data: Vec<_> = part
        .vertices
        .iter()
        .zip(&part.normals)
        .map(|(v, &n)| (Vec3::from_array(v.pos), n, v.uv))
        .collect();
    for (m, &w) in part.morphs.iter().zip(weights) {
        if w == 0.0 || !w.is_finite() || waits(m, part, mask.is_some()) {
            continue;
        }
        let masked = m.mask.as_ref().zip(mask);
        let nw = w * NORMAL_SOFTEN_FACTOR;
        for (i, (((&v, &dp), &dn), &duv)) in m.vertices.iter().zip(&m.d_positions).zip(&m.d_normals).zip(&m.d_uvs).enumerate() {
            let Some((p, n, uv)) = data.get_mut(v as usize) else {
                continue;
            };
            let (w, nw) = match masked {
                Some((target, mask)) => {
                    let k = target.uvs.get(i).map_or(0.0, |at| mask.weight(*at, target.slot.invert));
                    (w * k, nw * k)
                }
                None => (w, nw),
            };
            *p += dp * w;
            *n += dn * nw;
            uv[0] += duv[0] * w;
            uv[1] += duv[1] * w;
        }
    }
    let (mut min, mut max) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
    let vertices = data
        .iter()
        .map(|(p, n, uv)| {
            min = min.min(*p);
            max = max.max(*p);
            Vertex::new(p.to_array(), n.normalize_or(Vec3::Z).to_array(), *uv)
        })
        .collect();
    let skin = (part.skin.len() == part.vertices.len()).then(|| part.skin.clone());
    (
        FaceGeom {
            vertices,
            indices: part.indices.clone(),
            skin,
        },
        min,
        max,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::avatar::AvatarLibrary;

    fn part<'a>(lib: &'a AvatarLibrary, name: &str) -> &'a AvatarPart {
        lib.parts.iter().find(|p| p.name == name).expect("body part")
    }

    #[test]
    fn every_body_mesh_has_its_morphs_and_the_masked_ones_their_bake() {
        let lib = AvatarLibrary::load();
        for (name, at_least) in [
            ("head", 90),
            ("upper", 30),
            ("lower", 20),
            ("hair", 45),
            ("eyelashes", 30),
            ("skirt", 10),
        ] {
            let n = part(&lib, name).morphs.len();
            assert!(n >= at_least, "{name}: {n} morphs");
        }
        // the eyes follow their joints only
        assert!(part(&lib, "eye_left").morphs.is_empty());
        let lad = AvatarLibrary::file("avatar_lad.xml").expect("avatar_lad.xml");
        let params = mesh_params(lad);
        let names = |file: &str| params[file].iter().map(|(_, n)| n.as_str()).collect::<Vec<_>>();
        assert!(names("avatar_upper_body.llm").contains(&"Male_Torso"));
        assert!(names("avatar_upper_body.llm").contains(&"Shirtsleeve_flair"));
        assert!(names("avatar_head.llm").contains(&"Displace_Hair_Facial"));
        // the seven masked morphs, each on the part its bake covers
        let masks = morph_masks(lad);
        assert_eq!(masks.len(), 7);
        let mut masked = Vec::new();
        for p in &lib.parts {
            for m in &p.morphs {
                if let Some(target) = &m.mask {
                    assert_eq!(target.slot.bake_te, p.bake_te, "{} {}", p.name, m.param);
                    assert!(!target.slot.invert);
                    assert_eq!(target.uvs.len(), m.vertices.len());
                    masked.push((p.name, m.param));
                }
            }
        }
        masked.sort_unstable();
        assert_eq!(
            masked,
            [
                ("head", 400),
                ("lower", 516),
                ("lower", 625),
                ("lower", 638),
                ("lower", 793),
                ("upper", 628),
                ("upper", 840),
            ]
        );
    }

    #[test]
    fn the_male_parameter_reshapes_the_torso_and_default_weights_too() {
        let lib = AvatarLibrary::load();
        let upper = part(&lib, "upper");
        let params = &lib.shape_params;
        let default = params.effective_weights(&[]);
        let male = params.effective_weights_for_sex(true);
        let (mw, mkey) = part_weights(upper, &male, None).expect("male weights");
        assert_ne!(part_weights(upper, &default, None).map(|(_, k)| k), Some(mkey));
        let dw: Vec<f32> = upper.morphs.iter().map(|m| default.get(&m.param).copied().unwrap_or(0.0)).collect();
        let (dgeom, ..) = morphed(upper, &dw);
        let (mgeom, mmin, mmax) = morphed(upper, &mw);
        assert_eq!(mgeom.vertices.len(), upper.vertices.len());
        assert_eq!(mgeom.indices, upper.indices);
        assert!(mmin.cmple(mmax).all());
        // the default shape is not the bare mesh either: morphs of the head
        // and of the hair have a default weight
        for name in ["head", "hair"] {
            assert!(part_weights(part(&lib, name), &default, None).is_some(), "{name}");
        }
        let moved = |a: &FaceGeom, b: &[Vertex]| {
            a.vertices
                .iter()
                .zip(b)
                .filter(|(x, y)| Vec3::from_array(x.pos).distance(Vec3::from_array(y.pos)) > 1e-3)
                .count()
        };
        assert!(moved(&mgeom, &dgeom.vertices) > 200, "the male torso differs from the female one");
        // no weight at all: the mesh as it is in its file
        assert!(part_weights(upper, &HashMap::new(), None).is_none());
        let (bare, ..) = morphed(upper, &vec![0.0; upper.morphs.len()]);
        assert_eq!(moved(&bare, &upper.vertices), 0);
        // the same weights name the same geometry
        assert_eq!(part_weights(upper, &male, None).map(|(_, k)| k), Some(mkey));
    }

    /// HGE_DEMO_CLASSIC: two shapes as a simulator sends them, each with
    /// its own geometries.
    #[test]
    fn the_demo_shapes_are_read_back_from_their_appearance_values() {
        let lib = AvatarLibrary::load();
        let mut seen = HashSet::new();
        for ev in crate::demo::classic_events(&lib.shape_params) {
            let hge_net::NetEvent::Appearance(a) = ev else {
                panic!("an appearance");
            };
            assert_eq!(a.visual_params.len(), lib.shape_params.transmitted_count());
            let weights = lib.shape_params.effective_weights(&a.visual_params);
            let male = lib.shape_params.shape(&a.visual_params, &lib.rig).male;
            assert_eq!(male, a.avatar_id == crate::demo::DEMO_AGENT);
            let keys: Vec<Option<u64>> = lib.parts.iter().map(|p| part_weights(p, &weights, None).map(|(_, k)| k)).collect();
            assert!(keys.iter().flatten().count() >= 4, "{keys:?}");
            assert!(seen.insert(keys), "each demo avatar has its own shape");
        }
        assert_eq!(seen.len(), 2);
    }

    #[test]
    fn weighted_corners_follow_the_file_order_exactly() {
        let lib = AvatarLibrary::load();
        let head = part(&lib, "head");
        let weights: Vec<_> = (0..head.morphs.len()).map(|i| (i % 7) as f32 * 0.13 - 0.3).collect();
        let (geom, ..) = morphed(head, &weights);
        for v in (0..head.vertices.len()).step_by(97) {
            let base = head.vertices[v];
            let (mut p, mut n, mut uv) = (Vec3::from_array(base.pos), head.normals[v], base.uv);
            // (the masked morph waits for its mask)
            for (m, &w) in head.morphs.iter().zip(&weights).filter(|(m, _)| m.mask.is_none()) {
                for (i, &id) in m.vertices.iter().enumerate() {
                    if id as usize == v {
                        p += m.d_positions[i] * w;
                        n += m.d_normals[i] * (w * NORMAL_SOFTEN_FACTOR);
                        uv[0] += m.d_uvs[i][0] * w;
                        uv[1] += m.d_uvs[i][1] * w;
                    }
                }
            }
            let expected = Vertex::new(p.to_array(), n.normalize_or(Vec3::Z).to_array(), uv);
            let got = geom.vertices[v];
            assert_eq!(got.pos.map(f32::to_bits), expected.pos.map(f32::to_bits));
            assert_eq!(got.normal, expected.normal);
            assert_eq!(got.uv.map(f32::to_bits), expected.uv.map(f32::to_bits));
        }
    }

    #[test]
    fn a_morph_moves_its_vertices_by_its_weight_and_softens_the_normals() {
        let lib = AvatarLibrary::load();
        let head = part(&lib, "head");
        let (i, m) = head
            .morphs
            .iter()
            .enumerate()
            .find(|(_, m)| m.mask.is_none() && m.d_positions.iter().any(|d| d.length() > 1e-3))
            .expect("a morph that moves vertices");
        let mut w = vec![0.0; head.morphs.len()];
        w[i] = 0.5;
        let (geom, ..) = morphed(head, &w);
        let (k, d) = m
            .d_positions
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.length().total_cmp(&b.1.length()))
            .expect("deltas");
        let v = m.vertices[k] as usize;
        let expected = Vec3::from_array(head.vertices[v].pos) + *d * 0.5;
        assert!(Vec3::from_array(geom.vertices[v].pos).distance(expected) < 1e-5);
        let n = (head.normals[v] + m.d_normals[k] * (0.5 * NORMAL_SOFTEN_FACTOR)).normalize_or(Vec3::Z);
        let got = geom.vertices[v].normal;
        let got = Vec3::new(got[0] as f32, got[1] as f32, got[2] as f32) / 127.0;
        assert!(got.distance(n) < 0.02, "{got:?} != {n:?}");
    }

    /// LLPolyVertexMask::generateMask: the texel at U and V times the side
    /// less one, truncated and clamped, V counted from the bottom row.
    #[test]
    fn a_mask_is_read_at_the_vertex_texel_from_the_bottom_row() {
        assert!(MorphMask::new(4, 2, vec![0; 7]).is_none());
        assert!(MorphMask::new(0, 0, Vec::new()).is_none());
        // top row 10 20 30 40, bottom row 50 60 70 80
        let mask = MorphMask::new(4, 2, vec![10, 20, 30, 40, 50, 60, 70, 80]).expect("mask");
        let at = |u: f32, v: f32| (mask.weight([u, v], false) * 255.0).round() as u8;
        assert_eq!(at(0.0, 0.0), 50);
        assert_eq!(at(1.0, 1.0), 40);
        assert_eq!(at(0.0, 1.0), 10);
        // 0.6 x 3 = 1.8, truncated to the second texel
        assert_eq!(at(0.6, 0.0), 60);
        assert_eq!(at(0.99, 0.99), 70);
        // outside the image: clamped
        assert_eq!(at(-0.5, -3.0), 50);
        assert_eq!(at(2.0, 5.0), 40);
        assert_eq!(at(f32::NAN, 0.0), 50);
        assert!((mask.weight([0.0, 0.0], true) - (1.0 - 50.0 / 255.0)).abs() < 1e-6);
    }

    /// A masked morph waits until its bake's mask is there, then moves each
    /// vertex by its weight times the mask; its geometry is named by the
    /// bake its mask comes from.
    #[test]
    fn a_masked_morph_waits_for_its_mask_then_follows_it() {
        let lib = AvatarLibrary::load();
        let upper = part(&lib, "upper");
        // Displace_Loose_Upperbody, alone
        let loose = upper.morphs.iter().position(|m| m.param == 628).expect("loose upper body");
        let shape = HashMap::from([(628, 1.0)]);
        assert!(part_weights(upper, &shape, None).is_none());
        let (a, b) = (Uuid::from_u128(1), Uuid::from_u128(2));
        let (w, key_a) = part_weights(upper, &shape, Some(a)).expect("with a mask");
        assert!((w[loose] - 1.0).abs() < f32::EPSILON);
        let (_, key_b) = part_weights(upper, &shape, Some(b)).expect("another mask");
        assert_ne!(key_a, key_b);
        // weights without a masked morph do not depend on the mask
        let male = HashMap::from([(upper.morphs.iter().find(|m| m.mask.is_none()).expect("a morph").param, 1.0)]);
        assert_eq!(
            part_weights(upper, &male, Some(a)).map(|(_, k)| k),
            part_weights(upper, &male, None).map(|(_, k)| k)
        );
        let side = 64u32;
        let full = MorphMask::new(side, side, vec![255; (side * side) as usize]).expect("full");
        let none = MorphMask::new(side, side, vec![0; (side * side) as usize]).expect("none");
        let pos = |g: &FaceGeom| g.vertices.iter().map(|v| v.pos).collect::<Vec<_>>();
        let bare = pos(&morphed(upper, &vec![0.0; upper.morphs.len()]).0);
        assert_eq!(pos(&morphed(upper, &w).0), bare, "no mask: the morph waits");
        assert_eq!(pos(&morphed_with(upper, &w, Some(&none)).0), bare);
        let moved = pos(&morphed_with(upper, &w, Some(&full)).0);
        let m = &upper.morphs[loose];
        let (k, d) = m
            .d_positions
            .iter()
            .enumerate()
            .max_by(|x, y| x.1.length().total_cmp(&y.1.length()))
            .expect("deltas");
        assert!(d.length() > 1e-4);
        let v = m.vertices[k] as usize;
        let expected = Vec3::from_array(upper.vertices[v].pos) + *d;
        assert!(Vec3::from_array(moved[v]).distance(expected) < 1e-4);
        // half a mask, half the move
        let half = MorphMask::new(side, side, vec![128; (side * side) as usize]).expect("half");
        let halfway = pos(&morphed_with(upper, &w, Some(&half)).0);
        let expected = Vec3::from_array(upper.vertices[v].pos) + *d * (128.0 / 255.0);
        assert!(Vec3::from_array(halfway[v]).distance(expected) < 1e-4);
    }
}
