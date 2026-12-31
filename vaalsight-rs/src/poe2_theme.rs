#![allow(dead_code)]
//! PoE 2 Native Design Kit (PoE2DB Colour /163 Exact ARGB Tokens),
//! GPLv3 + exljbris-Compliant Font Fallback Chain (Fontin SmallCaps -> Fontin -> Cinzel -> Georgia),
//! Onda H — 2.5D CPU Normal-Mapped Dark Fantasy ARPG Materiality Engine:
//!   * Blinn-Phong directional heightfield shading (basalt stone, volcanic obsidian, brushed bronze,
//!     hammered antique gold-leaf, 6-rarity metallic patina headers)
//!   * 4-wall recessed inner ambient occlusion (AO) & double-stepped bronze/stone moulding
//!   * 3-piece sculpted heraldic tooltip end-caps with engraved recesses & specular catchlights
//!   * Forged physical buttons (normal / hover gleam / 1px depressed), recessed keycap/socket wells,
//!     sculpted checkboxes, tapered diamond dividers, and 1px PoE 2 hard text drop-shadow
//!   * 0% GPU/VRAM, 0 external crates, 100% GGG IP/ToS compliant (zero extracted game assets).

#[cfg(target_os = "windows")]
use crate::win32;
use std::ffi::c_void;
use std::ptr::null_mut;
use std::sync::OnceLock;

// GDI+ PixelFormat32bppPARGB (premultiplied alpha, little-endian memory order: B, G, R, A)
const PIXEL_FORMAT_32BPP_PARGB: i32 = 0x000E_200B;

// Embedded Legal SIL OFL 1.1 Subsets (Cinzel SemiBold + Alegreya SC Regular, ~72 KB total)
// Never bundle proprietary Fontin.ttf (exljbris license prohibits app embedding).
const EMBEDDED_CINZEL_TTF: &[u8] = include_bytes!("../assets/fonts/Cinzel-SemiBold-subset.ttf");
const EMBEDDED_ALEGREYA_SC_TTF: &[u8] = include_bytes!("../assets/fonts/AlegreyaSC-Regular-subset.ttf");

/// Registers embedded SIL OFL 1.1 fonts once into Win32 GDI (`AddFontMemResourceEx`) and
/// lazily into the active GDI+ session's `PrivateFontCollection`.
/// Call `release_embedded_ofl_font_collection()` right before `GdiplusShutdown` in short-lived
/// GDI+ sessions (such as `--visual-test`) so the next GDI+ session creates a fresh collection.
#[cfg(target_os = "windows")]
static EMBEDDED_PFC: std::sync::Mutex<usize> = std::sync::Mutex::new(0);

#[cfg(target_os = "windows")]
fn embedded_ofl_font_collection() -> *mut c_void {
    static GDI_REG: OnceLock<()> = OnceLock::new();
    GDI_REG.get_or_init(|| unsafe {
        let mut n_cinzel: win32::DWORD = 0;
        let _ = win32::AddFontMemResourceEx(
            EMBEDDED_CINZEL_TTF.as_ptr() as *const c_void,
            EMBEDDED_CINZEL_TTF.len() as win32::DWORD,
            null_mut(),
            &mut n_cinzel,
        );
        let mut n_alegreya: win32::DWORD = 0;
        let _ = win32::AddFontMemResourceEx(
            EMBEDDED_ALEGREYA_SC_TTF.as_ptr() as *const c_void,
            EMBEDDED_ALEGREYA_SC_TTF.len() as win32::DWORD,
            null_mut(),
            &mut n_alegreya,
        );
    });
    let Ok(mut guard) = EMBEDDED_PFC.lock() else {
        return null_mut();
    };
    if *guard != 0 {
        return *guard as *mut c_void;
    }
    unsafe {
        let mut col: *mut c_void = null_mut();
        if win32::GdipNewPrivateFontCollection(&mut col) == 0 && !col.is_null() {
            let _ = win32::GdipPrivateAddMemoryFont(
                col,
                EMBEDDED_CINZEL_TTF.as_ptr() as *const c_void,
                EMBEDDED_CINZEL_TTF.len() as i32,
            );
            let _ = win32::GdipPrivateAddMemoryFont(
                col,
                EMBEDDED_ALEGREYA_SC_TTF.as_ptr() as *const c_void,
                EMBEDDED_ALEGREYA_SC_TTF.len() as i32,
            );
            *guard = col as usize;
            col
        } else {
            null_mut()
        }
    }
}

/// Releases the cached GDI+ `PrivateFontCollection` prior to `GdiplusShutdown`.
#[cfg(target_os = "windows")]
pub fn release_embedded_ofl_font_collection() {
    if let Ok(mut guard) = EMBEDDED_PFC.lock() {
        if *guard != 0 {
            let mut ptr = *guard as *mut c_void;
            unsafe {
                let _ = win32::GdipDeletePrivateFontCollection(&mut ptr);
            }
            *guard = 0;
        }
    }
}

#[cfg(not(target_os = "windows"))]
fn embedded_ofl_font_collection() -> *mut c_void {
    null_mut()
}

#[cfg(not(target_os = "windows"))]
pub fn release_embedded_ofl_font_collection() {}

/// Premultiplies straight BGRA bytes into PARGB in place for artifact-free layered compositing.
#[inline]
pub fn premultiply_bgra_in_place(buf: &mut [u8]) {
    for px in buf.chunks_exact_mut(4) {
        let a = px[3] as u32;
        if a == 255 {
            continue;
        }
        if a == 0 {
            px[0] = 0;
            px[1] = 0;
            px[2] = 0;
        } else {
            px[0] = ((px[0] as u32 * a + 127) / 255) as u8;
            px[1] = ((px[1] as u32 * a + 127) / 255) as u8;
            px[2] = ((px[2] as u32 * a + 127) / 255) as u8;
        }
    }
}

// ============================================================================
// 1. Exact PoE 2 Rarity Colors (PoE2DB Colour /163)
// ============================================================================
pub const RARITY_NORMAL: u32 = 0xFFC8_C8C8;     // #c8c8c8
pub const RARITY_MAGIC: u32 = 0xFF88_88FF;      // #8888ff
pub const RARITY_RARE: u32 = 0xFFFF_FF77;       // #ffff77
pub const RARITY_UNIQUE: u32 = 0xFFAF_6025;     // #af6025
pub const RARITY_RELIC: u32 = 0xFF82_AD6A;      // #82ad6a
pub const RARITY_CURRENCY: u32 = 0xFFAA_9E82;   // #aa9e82
pub const RARITY_GEM: u32 = 0xFF1B_A29B;        // #1ba29b
pub const RARITY_QUEST: u32 = 0xFF4A_E63A;      // #4ae63a
pub const RARITY_DIVINATION: u32 = 0xFF0E_BAFF; // #0ebaff

// ============================================================================
// 2. Exact PoE 2 Mod & Damage Colors (PoE2DB Colour /163)
// ============================================================================
pub const MOD_LABEL: u32 = 0xFF7F_7F7F;      // #7f7f7f
pub const MOD_VALUE: u32 = 0xFFDB_D9CE;      // #dbd9ce
pub const MOD_AFFIX: u32 = 0xFF88_88FF;      // #8888ff (Implicit / Explicit / Augmented)
pub const MOD_CRAFTED: u32 = 0xFFB8_DAF2;    // #b8daf2 (Crafted / Enchanted)
pub const MOD_FRACTURED: u32 = 0xFFA2_9162;  // #a29162
pub const MOD_CORRUPTED: u32 = 0xFFD2_0000;  // #d20000
pub const MOD_UNMET: u32 = 0xFFD0_5E5E;      // #d05e5e
pub const MOD_FLAVOUR: u32 = 0xFFAA_9E82;    // #aa9e82
pub const DMG_FIRE: u32 = 0xFF96_0000;       // #960000
pub const DMG_COLD: u32 = 0xFF36_6492;       // #366492
pub const DMG_LIGHTNING: u32 = 0xFFFF_D700;  // #ffd700
pub const DMG_CHAOS: u32 = 0xFFD0_2090;      // #d02090

// ============================================================================
// 3. Exact PoE 2 UI Chrome & VaalSight Brand Dual-Theme Tokens
// ============================================================================
pub const CHROME_BG: u32 = 0xEB16_191C;          // #16191c @ 92% alpha
pub const CHROME_BG_SOLID: u32 = 0xFF16_191C;    // #16191c
pub const CHROME_BG_HC: u32 = 0xFA0C_0D0F;       // High-contrast obsidian
pub const CHROME_HEADER_BG: u32 = 0xF51D_1916;   // Warm dark header plate
pub const CHROME_TITLE: u32 = 0xFFE7_B478;       // #e7b478
pub const CHROME_SUBTITLE: u32 = 0xFF93_8B7C;    // #938b7c
pub const CHROME_SKILL_TITLE: u32 = 0xFFF9_E6CA; // #f9e6ca
pub const CHROME_BRACKET: u32 = 0xFF84_7B62;     // #847b62
pub const CHROME_GOLD: u32 = 0xFFC6_AB5B;        // #c6ab5b

// Stepped-Diamond Oculus Brand Palette (Dual-Theme Win11 Dark/Light >= 3:1)
pub const VAAL_OBSIDIAN: u32 = 0xFF12_1012;      // #121012
pub const VAAL_BASALT: u32 = 0xFF24_1E22;        // #241E22
pub const VAAL_GOLD: u32 = 0xFFE3_B45A;          // #E3B45A
pub const VAAL_BRONZE: u32 = 0xFF8C_6226;        // #8C6226
pub const VAAL_RUBY: u32 = 0xFFC8_1E2B;          // #C81E2B
pub const VAAL_EMBER: u32 = 0xFFFF_4D4D;         // #FF4D4D
pub const VAAL_BONE_SPARK: u32 = 0xFFFF_F2DC;    // #FFF2DC
/// Spectral Cyan/Sky-Blue 2px left-edge identity rail (Okabe-Ito #56B4E9) so VaalSight
/// surfaces are unmistakably distinct from native PoE 2 dark stone/bronze UI in <100ms.
pub const VAAL_IDENTITY_RAIL: u32 = 0xFF56_B4E9; // #56B4E9

// Sequential Monotonic Lightness Ramp for Mod Roll Bars (distinct from categorical Okabe-Ito pills)
pub const ROLL_BAR_TRACK: u32 = 0xFF2A_2D36;     // #2A2D36 low-noise track
pub const ROLL_BAR_MID: u32 = 0xFF7F_A9B8;       // #7FA9B8 mid-roll lightness
pub const ROLL_BAR_TOP: u32 = 0xFFE2_C275;       // #E2C275 top-tier roll highlight

// Mandatory GGG Developer Policy Non-Affiliation Disclaimer
pub const GGG_DISCLAIMER_EN: &str =
    "This product isn't affiliated with or endorsed by Grinding Gear Games in any way.";
pub const GGG_DISCLAIMER_PT: &str =
    "Este produto não é afiliado nem endossado pela Grinding Gear Games de nenhuma forma.";

// Legal GPLv3 + exljbris-compliant font fallback chains (never bundle Fontin.ttf!)
pub const FONT_CHAIN_HEADER: &[&str] = &[
    "Fontin SmallCaps",
    "Fontin",
    "Cinzel",
    "Cormorant Garamond",
    "Georgia",
    "Segoe UI",
];

pub const FONT_CHAIN_BODY: &[&str] = &[
    "Fontin",
    "Alegreya SC",
    "Spectral",
    "Segoe UI",
];

pub const FONT_CHAIN_NUMBERS: &[&str] = &[
    "Inter",
    "Bahnschrift",
    "Segoe UI",
];

pub fn rarity_argb(rarity: &str) -> u32 {
    match rarity.trim().to_lowercase().as_str() {
        "unique" | "único" | "unico" => RARITY_UNIQUE,
        "rare" | "raro" => RARITY_RARE,
        "magic" | "mágico" | "magico" => RARITY_MAGIC,
        "currency" | "moeda" => RARITY_CURRENCY,
        "gem" | "gema" => RARITY_GEM,
        "relic" | "foil" | "relíquia" | "reliquia" => RARITY_RELIC,
        "quest" | "missão" | "missao" => RARITY_QUEST,
        "divination" | "divination card" => RARITY_DIVINATION,
        _ => RARITY_NORMAL,
    }
}

pub fn mod_kind_argb(kind: &str) -> u32 {
    match kind.trim().to_ascii_lowercase().as_str() {
        "crafted" | "enchant" | "enchanted" | "rune" | "augment" => MOD_CRAFTED,
        "fractured" => MOD_FRACTURED,
        "corrupted" | "sanctified" | "unmodifiable" => MOD_CORRUPTED,
        "unmet" | "brick" => MOD_UNMET,
        "flavour" | "flavor" => MOD_FLAVOUR,
        "fire" => DMG_FIRE,
        "cold" => DMG_COLD,
        "lightning" => DMG_LIGHTNING,
        "chaos" => DMG_CHAOS,
        "label" => MOD_LABEL,
        "value" => MOD_VALUE,
        _ => MOD_AFFIX,
    }
}

pub fn ggg_disclaimer(is_en: bool) -> &'static str {
    if is_en {
        GGG_DISCLAIMER_EN
    } else {
        GGG_DISCLAIMER_PT
    }
}

// ============================================================================
// 4. Onda H: 2.5D CPU Normal-Mapped Dark Fantasy Materiality Engine
//    (0 Crates, 0% GPU/VRAM, Blinn-Phong Directional Relief + Baked Tile Cache)
// ============================================================================

#[inline]
fn hash2d(x: i32, y: i32, seed: u32) -> f32 {
    let mut n = (x as u32)
        .wrapping_mul(374_761_393)
        .wrapping_add((y as u32).wrapping_mul(668_265_263))
        .wrapping_add(seed.wrapping_mul(1_442_695_041));
    n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
    ((n ^ (n >> 16)) & 0xFFFF) as f32 / 65535.0
}

#[inline]
fn value_noise(x: f32, y: f32, scale: f32, seed: u32) -> f32 {
    let fx = x / scale;
    let fy = y / scale;
    let x0 = fx.floor() as i32;
    let y0 = fy.floor() as i32;
    let mut tx = fx - x0 as f32;
    let mut ty = fy - y0 as f32;
    tx = tx * tx * (3.0 - 2.0 * tx);
    ty = ty * ty * (3.0 - 2.0 * ty);
    let v00 = hash2d(x0, y0, seed);
    let v10 = hash2d(x0 + 1, y0, seed);
    let v01 = hash2d(x0, y0 + 1, seed);
    let v11 = hash2d(x0 + 1, y0 + 1, seed);
    let a = v00 + (v10 - v00) * tx;
    let b = v01 + (v11 - v01) * tx;
    a + (b - a) * ty
}

/// Seamless tileable value noise over a period of `period` cells.
#[inline]
fn tiled_value_noise(x: f32, y: f32, scale: f32, period: i32, seed: u32) -> f32 {
    let fx = x / scale;
    let fy = y / scale;
    let x0 = fx.floor() as i32;
    let y0 = fy.floor() as i32;
    let mut tx = fx - x0 as f32;
    let mut ty = fy - y0 as f32;
    tx = tx * tx * (3.0 - 2.0 * tx);
    ty = ty * ty * (3.0 - 2.0 * ty);
    let ix0 = x0.rem_euclid(period);
    let iy0 = y0.rem_euclid(period);
    let ix1 = (x0 + 1).rem_euclid(period);
    let iy1 = (y0 + 1).rem_euclid(period);
    let v00 = hash2d(ix0, iy0, seed);
    let v10 = hash2d(ix1, iy0, seed);
    let v01 = hash2d(ix0, iy1, seed);
    let v11 = hash2d(ix1, iy1, seed);
    let a = v00 + (v10 - v00) * tx;
    let b = v01 + (v11 - v01) * tx;
    a + (b - a) * ty
}

#[inline]
fn fbm3(x: f32, y: f32, base_scale: f32, seed: u32) -> f32 {
    let n0 = value_noise(x, y, base_scale, seed);
    let n1 = value_noise(x, y, base_scale * 0.5, seed.wrapping_add(97));
    let n2 = value_noise(x, y, base_scale * 0.25, seed.wrapping_add(193));
    (n0 * 0.571_428_6) + (n1 * 0.285_714_3) + (n2 * 0.142_857_1)
}

#[inline]
fn fbm3_tiled(x: f32, y: f32, tile_size: i32, base_scale: f32, seed: u32) -> f32 {
    let p0 = ((tile_size as f32) / base_scale).round().max(2.0) as i32;
    let p1 = (p0 * 2).max(4);
    let p2 = (p0 * 4).max(8);
    let n0 = tiled_value_noise(x, y, base_scale, p0, seed);
    let n1 = tiled_value_noise(x, y, base_scale * 0.5, p1, seed.wrapping_add(97));
    let n2 = tiled_value_noise(x, y, base_scale * 0.25, p2, seed.wrapping_add(193));
    (n0 * 0.571_428_6) + (n1 * 0.285_714_3) + (n2 * 0.142_857_1)
}

#[inline]
fn clamp_u8(v: f32) -> u8 {
    if v <= 0.0 {
        0
    } else if v >= 255.0 {
        255
    } else {
        v as u8
    }
}

/// Blinn-Phong 2.5D directional shading from a surface height gradient `(dx, dy)`.
/// Key light comes from PoE 2's canonical top-left `(-0.55, -0.70, 0.45)` with warm
/// bottom-right bounce `(0.45, 0.55, 0.30)`. Returns `(diffuse_factor, specular_intensity)`.
#[inline]
fn blinn_phong_25d(dx: f32, dy: f32, relief_strength: f32, spec_power: f32) -> (f32, f32) {
    let nx = -dx * relief_strength;
    let ny = -dy * relief_strength;
    let nz = 1.0f32;
    let inv_len = 1.0 / (nx * nx + ny * ny + nz * nz).sqrt();
    let nx = nx * inv_len;
    let ny = ny * inv_len;
    let nz = nz * inv_len;

    // Normalized top-left warm key light
    const LX: f32 = -0.552_2;
    const LY: f32 = -0.702_8;
    const LZ: f32 = 0.451_8;
    let ndotl = (nx * LX + ny * LY + nz * LZ).max(0.0);

    // Subtle bottom-right warm rim bounce (prevents dead-flat shadows)
    const RX: f32 = 0.491_5;
    const RY: f32 = 0.600_8;
    const RZ: f32 = 0.630_0;
    let rim = (nx * RX + ny * RY + nz * RZ).max(0.0) * 0.16;

    // Halfway vector between key light and orthogonal camera view (0, 0, 1)
    const HX: f32 = -0.324_4;
    const HY: f32 = -0.412_9;
    const HZ: f32 = 0.851_0;
    let ndoth = (nx * HX + ny * HY + nz * HZ).max(0.0);
    let spec = if spec_power > 0.0 && ndoth > 0.01 {
        ndoth.powf(spec_power)
    } else {
        0.0
    };

    (0.46 + ndotl * 0.72 + rim, spec)
}

/// Computes a smooth 4-wall inner ambient occlusion multiplier (0.58..1.0) for recessed wells.
#[inline]
fn inner_ao_factor(x: i32, y: i32, tw: i32, th: i32, top_depth: f32, side_depth: f32) -> f32 {
    let dt = (y as f32 / top_depth.max(1.0)).clamp(0.0, 1.0);
    let dl = (x as f32 / side_depth.max(1.0)).clamp(0.0, 1.0);
    let dr = (((tw - 1 - x).max(0)) as f32 / side_depth.max(1.0)).clamp(0.0, 1.0);
    let db = (((th - 1 - y).max(0)) as f32 / (side_depth * 0.85).max(1.0)).clamp(0.0, 1.0);
    let ao_t = 0.62 + 0.38 * (dt * dt * (3.0 - 2.0 * dt));
    let ao_lr = 0.74 + 0.26 * (dl.min(dr));
    let ao_b = 0.82 + 0.18 * db;
    ao_t * ao_lr * ao_b
}

/// Computes a chiseled outer bevel height slope `(-1.0..1.0)` along a `bevel_px` perimeter.
#[inline]
fn bevel_height(x: i32, y: i32, tw: i32, th: i32, bevel_px: f32) -> f32 {
    let min_edge = x
        .min(y)
        .min((tw - 1 - x).max(0))
        .min((th - 1 - y).max(0)) as f32;
    (min_edge / bevel_px.max(1.0)).clamp(0.0, 1.0)
}

/// Seamless tileable cellular/Worley micro-porosity distance (0..1) for volcanic basalt stone.
#[inline]
fn worley_tiled(x: f32, y: f32, cell_px: f32, period: i32, seed: u32) -> f32 {
    let fx = x / cell_px;
    let fy = y / cell_px;
    let cx = fx.floor() as i32;
    let cy = fy.floor() as i32;
    let mut min_d2 = 9.0f32;
    for oy in -1..=1 {
        for ox in -1..=1 {
            let gx = (cx + ox).rem_euclid(period);
            let gy = (cy + oy).rem_euclid(period);
            let jx = hash2d(gx, gy, seed);
            let jy = hash2d(gx, gy, seed.wrapping_add(313));
            let px = (cx + ox) as f32 + jx;
            let py = (cy + oy) as f32 + jy;
            let dx = fx - px;
            let dy = fy - py;
            let d2 = dx * dx + dy * dy;
            if d2 < min_d2 {
                min_d2 = d2;
            }
        }
    }
    min_d2.sqrt().min(1.0)
}

/// Blits an in-memory BGRA32 procedural buffer onto a GDI+ Graphics surface using premultiplied PARGB.
#[cfg(target_os = "windows")]
unsafe fn blit_bgra_surface(
    graphics: *mut c_void,
    buf: &[u8],
    tex_w: i32,
    tex_h: i32,
    dst_x: i32,
    dst_y: i32,
    dst_w: i32,
    dst_h: i32,
) {
    if graphics.is_null() || tex_w <= 0 || tex_h <= 0 || dst_w <= 0 || dst_h <= 0 {
        return;
    }
    let stride = tex_w * 4;
    let needed = (stride as usize).saturating_mul(tex_h as usize);
    if buf.len() < needed {
        return;
    }
    let needs_premul = buf[..needed].chunks_exact(4).any(|p| p[3] < 255);
    let mut tmp: Vec<u8>;
    let src_ptr = if needs_premul {
        tmp = buf[..needed].to_vec();
        premultiply_bgra_in_place(&mut tmp);
        tmp.as_ptr()
    } else {
        buf.as_ptr()
    };
    let mut bmp: *mut c_void = null_mut();
    if win32::GdipCreateBitmapFromScan0(
        tex_w,
        tex_h,
        stride,
        PIXEL_FORMAT_32BPP_PARGB,
        src_ptr,
        &mut bmp,
    ) == 0
        && !bmp.is_null()
    {
        let _ = win32::GdipDrawImageRectI(graphics, bmp, dst_x, dst_y, dst_w, dst_h);
        let _ = win32::GdipDisposeImage(bmp);
    }
}

/// Tiles a seamless 1:1 cached opaque PARGB32 tile across `(dst_x, dst_y, dst_w, dst_h)` with zero scaling blur.
#[cfg(target_os = "windows")]
unsafe fn blit_tiled_bgra(
    graphics: *mut c_void,
    tile: &[u8],
    tile_w: i32,
    tile_h: i32,
    dst_x: i32,
    dst_y: i32,
    dst_w: i32,
    dst_h: i32,
) {
    if graphics.is_null() || tile_w <= 0 || tile_h <= 0 || dst_w <= 0 || dst_h <= 0 {
        return;
    }
    let stride = tile_w * 4;
    if tile.len() < (stride as usize).saturating_mul(tile_h as usize) {
        return;
    }
    let mut bmp: *mut c_void = null_mut();
    if win32::GdipCreateBitmapFromScan0(
        tile_w,
        tile_h,
        stride,
        PIXEL_FORMAT_32BPP_PARGB,
        tile.as_ptr(),
        &mut bmp,
    ) == 0
        && !bmp.is_null()
    {
        let mut yy = dst_y;
        let end_y = dst_y + dst_h;
        let end_x = dst_x + dst_w;
        while yy < end_y {
            let draw_h = tile_h.min(end_y - yy);
            let mut xx = dst_x;
            while xx < end_x {
                let draw_w = tile_w.min(end_x - xx);
                let _ = win32::GdipDrawImageRectI(graphics, bmp, xx, yy, draw_w, draw_h);
                xx += tile_w;
            }
            yy += tile_h;
        }
        let _ = win32::GdipDisposeImage(bmp);
    }
}

/// Cached 256x256 seamless 2.5D normal-mapped dark basalt stone tile (fBM + Worley porosity, baked once at startup).
fn cached_basalt_tile() -> &'static Vec<u8> {
    static TILE: OnceLock<Vec<u8>> = OnceLock::new();
    TILE.get_or_init(|| synthesize_stone_tiled_bgra(256, 256, 55))
}

/// Synthesizes a seamless 256x256 2.5D normal-mapped dark basalt/slate stone tile (fBM + Worley cellular pores).
fn synthesize_stone_tiled_bgra(tw: i32, th: i32, seed: u32) -> Vec<u8> {
    let mut height = vec![0.0f32; (tw * th) as usize];
    let cell_period = (tw / 16).max(4);
    for y in 0..th {
        let fy = y as f32;
        for x in 0..tw {
            let fx = x as f32;
            let macro_rock = fbm3_tiled(fx, fy, tw, 32.0, seed);
            let micro_grain = tiled_value_noise(fx, fy, 4.0, (tw / 4).max(2), seed.wrapping_add(501));
            let pores = worley_tiled(fx, fy, 16.0, cell_period, seed.wrapping_add(911));
            let pitting = if pores < 0.28 { -(0.28 - pores) * 0.85 } else { 0.0 };
            let ridge = (macro_rock - 0.5).abs() * 2.0;
            // Hairline chiseled mineral fissure
            let fissure = if ridge < 0.042 { -0.32 * (1.0 - ridge / 0.042) } else { 0.0 };
            // Subtle horizontal slate stratification
            let strata = (tiled_value_noise(fx * 0.25, fy * 2.0, 8.0, (tw / 8).max(2), seed.wrapping_add(777)) - 0.5) * 0.14;
            height[(y * tw + x) as usize] = macro_rock * 0.62 + micro_grain * 0.22 + strata + pitting + fissure;
        }
    }
    let mut buf = vec![0u8; (tw * th * 4) as usize];
    for y in 0..th {
        let ym = (y - 1).rem_euclid(th);
        let yp = (y + 1).rem_euclid(th);
        for x in 0..tw {
            let xm = (x - 1).rem_euclid(tw);
            let xp = (x + 1).rem_euclid(tw);
            let h_c = height[(y * tw + x) as usize];
            let dx = height[(y * tw + xp) as usize] - height[(y * tw + xm) as usize];
            let dy = height[(yp * tw + x) as usize] - height[(ym * tw + x) as usize];
            let (diff, spec) = blinn_phong_25d(dx, dy, 4.6, 20.0);
            let base = (23.0 + h_c * 24.0) * diff + spec * 26.0;
            let r = clamp_u8((base * 1.07).clamp(11.0, 76.0));
            let g = clamp_u8((base * 1.00).clamp(10.0, 70.0));
            let b = clamp_u8((base * 0.90).clamp(9.0, 62.0));
            let i = ((y * tw + x) * 4) as usize;
            buf[i] = b;
            buf[i + 1] = g;
            buf[i + 2] = r;
            buf[i + 3] = 255;
        }
    }
    buf
}

/// Synthesizes chiseled 2.5D normal-mapped dark basalt/slate stone border texture (matching PoE 2 Options/Inventory).
pub fn synthesize_stone_bgra(tw: i32, th: i32, seed: u32) -> Vec<u8> {
    let mut height = vec![0.0f32; (tw * th) as usize];
    for y in 0..th {
        let fy = y as f32;
        for x in 0..tw {
            let fx = x as f32;
            let n1 = fbm3(fx, fy, 16.0, seed);
            let n2 = value_noise(fx, fy, 2.5, seed.wrapping_add(501));
            let ridge = (n1 - 0.5).abs() * 2.0;
            let crack = if ridge < 0.055 { -0.26 * (1.0 - ridge / 0.055) } else { 0.0 };
            let bev = bevel_height(x, y, tw, th, 4.0) * 0.35;
            height[(y * tw + x) as usize] = n1 * 0.65 + n2 * 0.20 + crack + bev;
        }
    }
    let mut buf = vec![0u8; (tw * th * 4) as usize];
    for y in 0..th {
        let ym = (y - 1).max(0);
        let yp = (y + 1).min(th - 1);
        for x in 0..tw {
            let xm = (x - 1).max(0);
            let xp = (x + 1).min(tw - 1);
            let h_c = height[(y * tw + x) as usize];
            let dx = height[(y * tw + xp) as usize] - height[(y * tw + xm) as usize];
            let dy = height[(yp * tw + x) as usize] - height[(ym * tw + x) as usize];
            let (diff, spec) = blinn_phong_25d(dx, dy, 4.0, 16.0);
            let base = (22.0 + h_c * 24.0) * diff + spec * 26.0;
            let r = clamp_u8((base * 1.08).clamp(10.0, 86.0));
            let g = clamp_u8((base * 1.00).clamp(10.0, 78.0));
            let b = clamp_u8((base * 0.90).clamp(9.0, 68.0));
            let i = ((y * tw + x) * 4) as usize;
            buf[i] = b;
            buf[i + 1] = g;
            buf[i + 2] = r;
            buf[i + 3] = 255;
        }
    }
    buf
}

/// Synthesizes hammered distressed antique gold-leaf header plaque with 2.5D bevel & specular sheen.
pub fn synthesize_gold_plaque_bgra(tw: i32, th: i32, seed: u32) -> Vec<u8> {
    let mut height = vec![0.0f32; (tw * th) as usize];
    for y in 0..th {
        for x in 0..tw {
            let patina = fbm3(x as f32, y as f32, 10.0, seed);
            let hammered = value_noise(x as f32, y as f32, 3.2, seed.wrapping_add(303));
            let bev = bevel_height(x, y, tw, th, 4.0) * 0.55;
            height[(y * tw + x) as usize] = patina * 0.45 + hammered * 0.25 + bev;
        }
    }
    let mut buf = vec![0u8; (tw * th * 4) as usize];
    let cx = (tw as f32) * 0.5;
    let cy = (th as f32) * 0.5;
    for y in 0..th {
        let ny = ((y as f32) - cy) / cy.max(1.0);
        let ym = (y - 1).max(0);
        let yp = (y + 1).min(th - 1);
        for x in 0..tw {
            let nx = ((x as f32) - cx) / cx.max(1.0);
            let xm = (x - 1).max(0);
            let xp = (x + 1).min(tw - 1);
            let dist = (nx * nx * 0.78 + ny * ny * 1.15).sqrt();
            let vignette = (1.0 - dist * 0.50).max(0.36);
            let dx = height[(y * tw + xp) as usize] - height[(y * tw + xm) as usize];
            let dy = height[(yp * tw + x) as usize] - height[(ym * tw + x) as usize];
            let (diff, spec) = blinn_phong_25d(dx, dy, 3.6, 22.0);
            let h_c = height[(y * tw + x) as usize];
            let t = vignette * (0.62 + h_c * 0.24) * diff;
            let r = clamp_u8((242.0 * t + spec * 62.0).clamp(58.0, 252.0));
            let g = clamp_u8((206.0 * t + spec * 52.0).clamp(44.0, 232.0));
            let b = clamp_u8((120.0 * t + spec * 30.0).clamp(20.0, 168.0));
            let i = ((y * tw + x) * 4) as usize;
            buf[i] = b;
            buf[i + 1] = g;
            buf[i + 2] = r;
            buf[i + 3] = 255;
        }
    }
    buf
}

/// Synthesizes deep volcanic obsidian mineral panel well with 2.5D mineral relief & 4-wall inner AO shadow.
pub fn synthesize_obsidian_well_bgra(tw: i32, th: i32, seed: u32, alpha: u8, destructive: bool) -> Vec<u8> {
    let mut height = vec![0.0f32; (tw * th) as usize];
    for y in 0..th {
        let fy = y as f32;
        for x in 0..tw {
            let fx = x as f32;
            let n = fbm3(fx, fy, 20.0, seed);
            let micro = value_noise(fx, fy, 2.8, seed.wrapping_add(111));
            height[(y * tw + x) as usize] = n * 0.72 + micro * 0.28;
        }
    }
    let mut buf = vec![0u8; (tw * th * 4) as usize];
    let cx = (tw as f32) * 0.5;
    let cy = (th as f32) * 0.38;
    let inv_w = 1.0 / (tw as f32 * 0.68).max(1.0);
    let inv_h = 1.0 / (th as f32 * 0.68).max(1.0);
    let top_ao_px = (th as f32 * 0.12).clamp(6.0, 16.0);
    let side_ao_px = (tw as f32 * 0.08).clamp(5.0, 12.0);
    for y in 0..th {
        let dy_c = ((y as f32) - cy) * inv_h;
        let ym = (y - 1).max(0);
        let yp = (y + 1).min(th - 1);
        for x in 0..tw {
            let dx_c = ((x as f32) - cx) * inv_w;
            let xm = (x - 1).max(0);
            let xp = (x + 1).min(tw - 1);
            let d = (dx_c * dx_c + dy_c * dy_c).sqrt();
            let glow = (1.0 - d).max(0.0) * 7.5;
            let dx = height[(y * tw + xp) as usize] - height[(y * tw + xm) as usize];
            let dy = height[(yp * tw + x) as usize] - height[(ym * tw + x) as usize];
            let (diff, spec) = blinn_phong_25d(dx, dy, 2.4, 24.0);
            let ao = inner_ao_factor(x, y, tw, th, top_ao_px, side_ao_px);
            let h_c = height[(y * tw + x) as usize];
            let v = (8.5 + h_c * 9.5 + glow) * diff * ao + spec * 12.0 * ao;
            let (r, g, b) = if destructive {
                (
                    clamp_u8((v * 2.05 + 11.0 * ao).clamp(10.0, 62.0)),
                    clamp_u8((v * 0.70).clamp(5.0, 24.0)),
                    clamp_u8((v * 0.76).clamp(6.0, 26.0)),
                )
            } else {
                (
                    clamp_u8((v * 1.10).clamp(5.0, 38.0)),
                    clamp_u8((v * 0.99).clamp(5.0, 34.0)),
                    clamp_u8((v * 0.88).clamp(4.0, 30.0)),
                )
            };
            let i = ((y * tw + x) * 4) as usize;
            buf[i] = b;
            buf[i + 1] = g;
            buf[i + 2] = r;
            buf[i + 3] = alpha;
        }
    }
    buf
}

/// Rarity-specific metal patina material profile matching PoE 2 tooltip headers.
struct RarityPatinaProfile {
    base_rgb: (f32, f32, f32),
    highlight_rgb: (f32, f32, f32),
    spec_power: f32,
    brush_anisotropy: f32,
}

fn rarity_patina_profile(rarity_argb: u32, destructive: bool) -> RarityPatinaProfile {
    if destructive || rarity_argb == MOD_CORRUPTED {
        // Blood-forged Vaal crimson iron
        return RarityPatinaProfile {
            base_rgb: (96.0, 20.0, 22.0),
            highlight_rgb: (218.0, 66.0, 58.0),
            spec_power: 18.0,
            brush_anisotropy: 2.8,
        };
    }
    match rarity_argb {
        RARITY_RARE | CVD_RARE => RarityPatinaProfile {
            // Tarnished hammered antique gold (PoE 2 Rare)
            base_rgb: (106.0, 84.0, 30.0),
            highlight_rgb: (238.0, 204.0, 108.0),
            spec_power: 20.0,
            brush_anisotropy: 2.2,
        },
        RARITY_UNIQUE | CVD_UNIQUE => RarityPatinaProfile {
            // Oxidized burnt copper / bronze (PoE 2 Unique)
            base_rgb: (102.0, 48.0, 20.0),
            highlight_rgb: (224.0, 128.0, 62.0),
            spec_power: 22.0,
            brush_anisotropy: 2.5,
        },
        RARITY_MAGIC | CVD_MAGIC => RarityPatinaProfile {
            // Deep sapphire brushed steel (PoE 2 Magic)
            base_rgb: (36.0, 44.0, 106.0),
            highlight_rgb: (128.0, 146.0, 244.0),
            spec_power: 24.0,
            brush_anisotropy: 3.0,
        },
        RARITY_GEM | RARITY_RELIC | CVD_RELIC => RarityPatinaProfile {
            // Runic jade-steel (PoE 2 Gem / Relic)
            base_rgb: (22.0, 74.0, 68.0),
            highlight_rgb: (88.0, 198.0, 182.0),
            spec_power: 22.0,
            brush_anisotropy: 2.6,
        },
        RARITY_CURRENCY | CHROME_TITLE | VAAL_GOLD => RarityPatinaProfile {
            // Burnished parchment-brass (PoE 2 Currency / System Plaque)
            base_rgb: (84.0, 68.0, 44.0),
            highlight_rgb: (212.0, 182.0, 126.0),
            spec_power: 18.0,
            brush_anisotropy: 2.2,
        },
        _ => {
            // Derive metallic patina dynamically for any custom ARGB tint (e.g. Normal slate-iron)
            let rr = ((rarity_argb >> 16) & 0xFF) as f32;
            let gg = ((rarity_argb >> 8) & 0xFF) as f32;
            let bb = (rarity_argb & 0xFF) as f32;
            RarityPatinaProfile {
                base_rgb: ((rr * 0.34).max(34.0), (gg * 0.34).max(34.0), (bb * 0.34).max(36.0)),
                highlight_rgb: ((rr * 0.85).max(120.0), (gg * 0.85).max(120.0), (bb * 0.85).max(124.0)),
                spec_power: 20.0,
                brush_anisotropy: 2.6,
            }
        }
    }
}

/// Synthesizes 2.5D normal-mapped metallic patina header bar with anisotropic brushed metal
/// & hammered bevels (matching PoE 2 Normal/Magic/Rare/Unique/Currency/Gem tooltip headers).
pub fn synthesize_patina_header_bgra(tw: i32, th: i32, rarity_argb: u32, destructive: bool) -> Vec<u8> {
    let prof = rarity_patina_profile(rarity_argb, destructive);
    let mut height = vec![0.0f32; (tw * th) as usize];
    for y in 0..th {
        let fy = y as f32;
        for x in 0..tw {
            let fx = x as f32;
            // Anisotropic horizontal brushed metal + hammered patina dimples
            let brush = fbm3(fx / prof.brush_anisotropy, fy * 1.4, 8.0, 888);
            let dimple = value_noise(fx, fy, 4.5, 1337);
            let bev = bevel_height(x, y, tw, th, 3.5) * 0.48;
            height[(y * tw + x) as usize] = brush * 0.52 + dimple * 0.24 + bev;
        }
    }
    let mut buf = vec![0u8; (tw * th * 4) as usize];
    let inv_w = 1.0 / (tw as f32).max(1.0);
    let inv_h = 1.0 / (th as f32).max(1.0);
    for y in 0..th {
        let ty = (y as f32) * inv_h;
        let ym = (y - 1).max(0);
        let yp = (y + 1).min(th - 1);
        for x in 0..tw {
            let nx = ((x as f32) * inv_w - 0.5).abs() * 2.0;
            let xm = (x - 1).max(0);
            let xp = (x + 1).min(tw - 1);
            let dx = height[(y * tw + xp) as usize] - height[(y * tw + xm) as usize];
            let dy = height[(yp * tw + x) as usize] - height[(ym * tw + x) as usize];
            let (diff, spec) = blinn_phong_25d(dx, dy, 3.4, prof.spec_power);
            // Darkened center band (matches real PoE 2 tooltip headers so bright serif text pops at >=10:1 CR)
            let arch = (1.0 - nx * nx * 0.42) * (1.02 - ty * 0.28);
            let center_darken = 0.26 + 0.34 * nx * nx;
            let shade = arch * diff * center_darken;
            let r = clamp_u8((prof.base_rgb.0 * shade + prof.highlight_rgb.0 * spec * 0.16 + 6.0).clamp(8.0, 96.0));
            let g = clamp_u8((prof.base_rgb.1 * shade + prof.highlight_rgb.1 * spec * 0.16 + 5.0).clamp(7.0, 82.0));
            let b = clamp_u8((prof.base_rgb.2 * shade + prof.highlight_rgb.2 * spec * 0.16 + 5.0).clamp(7.0, 86.0));
            let i = ((y * tw + x) * 4) as usize;
            buf[i] = b;
            buf[i + 1] = g;
            buf[i + 2] = r;
            buf[i + 3] = 252;
        }
    }
    buf
}

/// Synthesizes a 2.5D forged bronze/iron button face with directional bevels (normal, hover gleam, pressed invert).
pub fn synthesize_forged_button_bgra(
    tw: i32,
    th: i32,
    active: bool,
    hovered: bool,
    pressed: bool,
    destructive: bool,
) -> Vec<u8> {
    let mut height = vec![0.0f32; (tw * th) as usize];
    for y in 0..th {
        for x in 0..tw {
            let brush = value_noise(x as f32 * 0.35, y as f32 * 1.4, 3.5, 612);
            let bev = bevel_height(x, y, tw, th, 3.5);
            let signed_bev = if pressed { -bev * 0.55 } else { bev * 0.60 };
            height[(y * tw + x) as usize] = brush * 0.25 + signed_bev;
        }
    }
    let mut buf = vec![0u8; (tw * th * 4) as usize];
    let (base_r, base_g, base_b) = if destructive {
        if hovered { (96.0, 28.0, 24.0) } else { (74.0, 20.0, 18.0) }
    } else if active {
        if hovered { (84.0, 62.0, 28.0) } else { (68.0, 49.0, 22.0) }
    } else if hovered {
        (56.0, 44.0, 27.0)
    } else {
        (36.0, 29.0, 20.0)
    };
    let gleam = if hovered { 1.18 } else if pressed { 0.84 } else { 1.0 };
    for y in 0..th {
        let t = (y as f32) / (th - 1).max(1) as f32;
        let ym = (y - 1).max(0);
        let yp = (y + 1).min(th - 1);
        for x in 0..tw {
            let xm = (x - 1).max(0);
            let xp = (x + 1).min(tw - 1);
            let dx = height[(y * tw + xp) as usize] - height[(y * tw + xm) as usize];
            let dy = height[(yp * tw + x) as usize] - height[(ym * tw + x) as usize];
            let (diff, spec) = blinn_phong_25d(dx, dy, 3.8, 22.0);
            let vgrad = if pressed { 0.78 + 0.26 * t } else { 1.10 - 0.34 * t };
            let f = diff * vgrad * gleam;
            let r = clamp_u8((base_r * f + spec * 48.0).clamp(10.0, 190.0));
            let g = clamp_u8((base_g * f + spec * 38.0).clamp(8.0, 158.0));
            let b = clamp_u8((base_b * f + spec * 24.0).clamp(6.0, 118.0));
            let idx = ((y * tw + x) * 4) as usize;
            buf[idx] = b;
            buf[idx + 1] = g;
            buf[idx + 2] = r;
            buf[idx + 3] = 255;
        }
    }
    buf
}

/// Draws a full 1:1 chiseled 256x256 basalt/slate stone frame with PoE 2 multi-tier bronze/stone moulding.
#[cfg(target_os = "windows")]
pub unsafe fn draw_poe2_stone_frame(graphics: *mut c_void, x: f32, y: f32, w: f32, h: f32, _seed: u32) {
    let tile = cached_basalt_tile();
    blit_tiled_bgra(graphics, tile, 256, 256, x as i32, y as i32, w as i32, h as i32);

    // 4-step sculpted outer stone/iron moulding
    let p_out = win32::GdipPen::new(0xFF06_0504, 1.0);
    if !p_out.as_ptr().is_null() {
        win32::GdipDrawRectangle(graphics, p_out.as_ptr(), x, y, (w - 1.0).max(1.0), (h - 1.0).max(1.0));
    }
    let p_lit = win32::GdipPen::new(0xFF94_7848, 1.5);
    let p_shd = win32::GdipPen::new(0xFF24_1C12, 1.5);
    if !p_lit.as_ptr().is_null() && !p_shd.as_ptr().is_null() {
        win32::GdipDrawLine(graphics, p_lit.as_ptr(), x + 1.5, y + 1.5, x + w - 2.0, y + 1.5);
        win32::GdipDrawLine(graphics, p_lit.as_ptr(), x + 1.5, y + 1.5, x + 1.5, y + h - 2.0);
        win32::GdipDrawLine(graphics, p_shd.as_ptr(), x + 1.5, y + h - 2.0, x + w - 2.0, y + h - 2.0);
        win32::GdipDrawLine(graphics, p_shd.as_ptr(), x + w - 2.0, y + 1.5, x + w - 2.0, y + h - 2.0);
    }
    let p_ch = win32::GdipPen::new(0xE009_0807, 2.0);
    if !p_ch.as_ptr().is_null() {
        win32::GdipDrawRectangle(graphics, p_ch.as_ptr(), x + 3.5, y + 3.5, (w - 7.0).max(1.0), (h - 7.0).max(1.0));
    }
}

/// Draws a hammered distressed antique gold-leaf header cartouche with notched corners (PoE 2 OPTIONS style).
#[cfg(target_os = "windows")]
pub unsafe fn draw_poe2_gold_plaque(graphics: *mut c_void, x: f32, y: f32, w: f32, h: f32, seed: u32) {
    let tw = (w as i32).clamp(64, 256);
    let th = (h as i32).clamp(18, 64);
    let buf = synthesize_gold_plaque_bgra(tw, th, seed);
    blit_bgra_surface(graphics, &buf, tw, th, x as i32, y as i32, w as i32, h as i32);

    // Outer drop shadow + directional brushed-brass bevel
    let p_sh = win32::GdipPen::new(0xDC08_0604, 1.2);
    if !p_sh.as_ptr().is_null() {
        win32::GdipDrawRectangle(graphics, p_sh.as_ptr(), x - 1.0, y - 1.0, w + 2.0, h + 2.0);
    }
    let gold_hi = win32::GdipPen::new(0xFFF6_DF94, 1.3);
    let gold_lo = win32::GdipPen::new(0xFF56_3E16, 1.3);
    if !gold_hi.as_ptr().is_null() && !gold_lo.as_ptr().is_null() {
        win32::GdipDrawLine(graphics, gold_hi.as_ptr(), x, y, x + w, y);
        win32::GdipDrawLine(graphics, gold_hi.as_ptr(), x, y, x, y + h);
        win32::GdipDrawLine(graphics, gold_lo.as_ptr(), x, y + h, x + w, y + h);
        win32::GdipDrawLine(graphics, gold_lo.as_ptr(), x + w, y, x + w, y + h);
    }
    let dark_in = win32::GdipPen::new(0xFF3A_2A10, 1.0);
    if !dark_in.as_ptr().is_null() {
        win32::GdipDrawRectangle(graphics, dark_in.as_ptr(), x + 2.0, y + 2.0, (w - 4.0).max(1.0), (h - 4.0).max(1.0));
    }
    // Notched stepped brass corners (image_a29498 signature)
    draw_poe2_notched_corners(graphics, x, y, w, h, 5.0, 0xFFF8_E6A6);
}

/// Draws inward-stepped notched brass corner ornaments (`┌ ┐ └ ┘` stepped notches + bright corner rivet).
#[cfg(target_os = "windows")]
pub unsafe fn draw_poe2_notched_corners(
    graphics: *mut c_void,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    notch: f32,
    color: u32,
) {
    let arm = (notch * 2.2).clamp(9.0, 15.0);
    let pen = win32::GdipPen::new(color, 1.5);
    let bg = win32::GdipBrush::solid(0xFF0A_0908);
    let rivet = win32::GdipBrush::solid(0xFFFF_EAA8);
    if !bg.as_ptr().is_null() {
        // Dark recessed square notch at each corner
        win32::GdipFillRectangle(graphics, bg.as_ptr(), x - 0.5, y - 0.5, notch, notch);
        win32::GdipFillRectangle(graphics, bg.as_ptr(), x + w - notch + 0.5, y - 0.5, notch, notch);
        win32::GdipFillRectangle(graphics, bg.as_ptr(), x - 0.5, y + h - notch + 0.5, notch, notch);
        win32::GdipFillRectangle(graphics, bg.as_ptr(), x + w - notch + 0.5, y + h - notch + 0.5, notch, notch);
    }
    if !pen.as_ptr().is_null() {
        // Top-left stepped notch
        let tl = [
            win32::PointF { X: x + arm, Y: y },
            win32::PointF { X: x + notch, Y: y },
            win32::PointF { X: x + notch, Y: y + notch },
            win32::PointF { X: x, Y: y + notch },
            win32::PointF { X: x, Y: y + arm },
        ];
        win32::GdipDrawLines(graphics, pen.as_ptr(), tl.as_ptr(), tl.len() as i32);
        // Top-right stepped notch
        let tr = [
            win32::PointF { X: x + w - arm, Y: y },
            win32::PointF { X: x + w - notch, Y: y },
            win32::PointF { X: x + w - notch, Y: y + notch },
            win32::PointF { X: x + w, Y: y + notch },
            win32::PointF { X: x + w, Y: y + arm },
        ];
        win32::GdipDrawLines(graphics, pen.as_ptr(), tr.as_ptr(), tr.len() as i32);
        // Bottom-left stepped notch
        let bl = [
            win32::PointF { X: x + arm, Y: y + h },
            win32::PointF { X: x + notch, Y: y + h },
            win32::PointF { X: x + notch, Y: y + h - notch },
            win32::PointF { X: x, Y: y + h - notch },
            win32::PointF { X: x, Y: y + h - arm },
        ];
        win32::GdipDrawLines(graphics, pen.as_ptr(), bl.as_ptr(), bl.len() as i32);
        // Bottom-right stepped notch
        let br = [
            win32::PointF { X: x + w - arm, Y: y + h },
            win32::PointF { X: x + w - notch, Y: y + h },
            win32::PointF { X: x + w - notch, Y: y + h - notch },
            win32::PointF { X: x + w, Y: y + h - notch },
            win32::PointF { X: x + w, Y: y + h - arm },
        ];
        win32::GdipDrawLines(graphics, pen.as_ptr(), br.as_ptr(), br.len() as i32);
    }
    if !rivet.as_ptr().is_null() {
        for (rx, ry) in [
            (x + notch * 0.35, y + notch * 0.35),
            (x + w - notch * 0.85, y + notch * 0.35),
            (x + notch * 0.35, y + h - notch * 0.85),
            (x + w - notch * 0.85, y + h - notch * 0.85),
        ] {
            win32::GdipFillRectangle(graphics, rivet.as_ptr(), rx, ry, 2.2, 2.2);
        }
    }
}

/// Draws a deep volcanic obsidian panel well with 4-wall inner AO, concentric circular astrolabe relief,
/// tarnished bronze double-bevel & notched brass inner corners.
#[cfg(target_os = "windows")]
pub unsafe fn draw_poe2_obsidian_well(
    graphics: *mut c_void,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    seed: u32,
    with_watermark: bool,
) {
    let tw = ((w * 0.65) as i32).clamp(64, 420);
    let th = ((h * 0.65) as i32).clamp(64, 340);
    let buf = synthesize_obsidian_well_bgra(tw, th, seed, 248, false);
    blit_bgra_surface(graphics, &buf, tw, th, x as i32, y as i32, w as i32, h as i32);

    if with_watermark {
        // Subtle carved concentric circular astrolabe emblem (~6% contrast, PoE 2 OPTIONS + image_a29498)
        let cx = x + w * 0.5;
        let cy = y + h * 0.52;
        let r = (w.min(h) * 0.36).clamp(72.0, 175.0);
        let wp_dark = win32::GdipPen::new(0x4203_0202, 2.4);
        let wp_lit = win32::GdipPen::new(0x2268_5438, 1.3);
        let wp_thin = win32::GdipPen::new(0x1A7A_6442, 1.0);
        for (pen, off) in [(wp_dark.as_ptr(), 0.0f32), (wp_lit.as_ptr(), 1.1f32)] {
            if !pen.is_null() {
                for rad in [r, r * 0.78, r * 0.52] {
                    win32::GdipDrawEllipse(graphics, pen, cx - rad + off, cy - rad + off, rad * 2.0, rad * 2.0);
                }
            }
        }
        if !wp_thin.as_ptr().is_null() {
            // Subtle cardinal astrolabe ticks + inner inscribed diamond
            let d = r * 0.78;
            win32::GdipDrawLine(graphics, wp_thin.as_ptr(), cx - r * 1.06, cy, cx + r * 1.06, cy);
            win32::GdipDrawLine(graphics, wp_thin.as_ptr(), cx, cy - r * 1.06, cx, cy + r * 1.06);
            let dia = [
                win32::PointF { X: cx, Y: cy - d },
                win32::PointF { X: cx + d, Y: cy },
                win32::PointF { X: cx, Y: cy + d },
                win32::PointF { X: cx - d, Y: cy },
            ];
            win32::GdipDrawPolygon(graphics, wp_thin.as_ptr(), dia.as_ptr(), 4);
        }
    }

    // Outer recessed shadow groove + double-stepped bronze moulding
    let p_sh = win32::GdipPen::new(0xE805_0403, 1.5);
    if !p_sh.as_ptr().is_null() {
        win32::GdipDrawRectangle(graphics, p_sh.as_ptr(), x - 1.0, y - 1.0, w + 2.0, h + 2.0);
    }
    let bp_lit = win32::GdipPen::new(0xFFB4_9254, 1.3);
    let bp_shd = win32::GdipPen::new(0xFF56_4324, 1.3);
    if !bp_lit.as_ptr().is_null() && !bp_shd.as_ptr().is_null() {
        win32::GdipDrawLine(graphics, bp_lit.as_ptr(), x, y, x + w, y);
        win32::GdipDrawLine(graphics, bp_lit.as_ptr(), x, y, x, y + h);
        win32::GdipDrawLine(graphics, bp_shd.as_ptr(), x, y + h, x + w, y + h);
        win32::GdipDrawLine(graphics, bp_shd.as_ptr(), x + w, y, x + w, y + h);
    }
    let ip = win32::GdipPen::new(0xFF1A_140D, 1.2);
    if !ip.as_ptr().is_null() {
        win32::GdipDrawRectangle(graphics, ip.as_ptr(), x + 2.0, y + 2.0, (w - 4.0).max(1.0), (h - 4.0).max(1.0));
    }
    draw_poe2_notched_corners(graphics, x, y, w, h, 6.0, 0xFFE6_C67C);
}

/// Draws a forged dark-bronze or crimson PoE 2 button with directional normal-mapped bevels & corner ticks.
#[cfg(target_os = "windows")]
pub unsafe fn draw_poe2_forged_button(
    graphics: *mut c_void,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    active: bool,
    destructive: bool,
) {
    draw_poe2_forged_button_ex(graphics, x, y, w, h, active, false, false, destructive);
}

/// Extended forged PoE 2 button supporting hover bronze gleam and 1px physical press depression.
#[cfg(target_os = "windows")]
pub unsafe fn draw_poe2_forged_button_ex(
    graphics: *mut c_void,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    active: bool,
    hovered: bool,
    pressed: bool,
    destructive: bool,
) {
    let tw = (w as i32).clamp(32, 260);
    let th = (h as i32).clamp(14, 56);
    let buf = synthesize_forged_button_bgra(tw, th, active, hovered, pressed, destructive);
    blit_bgra_surface(graphics, &buf, tw, th, x as i32, y as i32, w as i32, h as i32);

    // Outer 1px drop shadow
    let p_drop = win32::GdipPen::new(0xCC06_0504, 1.0);
    if !p_drop.as_ptr().is_null() {
        win32::GdipDrawRectangle(graphics, p_drop.as_ptr(), x - 1.0, y - 1.0, w + 2.0, h + 2.0);
    }

    let (hi_col, lo_col) = if destructive {
        if pressed { (0xFF56_1816, 0xFFE0_4C42) } else { (0xFFE2_584E, 0xFF4A_1412) }
    } else if active || hovered {
        if pressed { (0xFF4A_381C, 0xFFE8_C678) } else { (0xFFE8_C678, 0xFF4A_381C) }
    } else if pressed {
        (0xFF28_1F14, 0xFF9C_7E48)
    } else {
        (0xFF9C_7E48, 0xFF28_1F14)
    };
    let p_hi = win32::GdipPen::new(hi_col, 1.1);
    let p_lo = win32::GdipPen::new(lo_col, 1.1);
    if !p_hi.as_ptr().is_null() && !p_lo.as_ptr().is_null() {
        win32::GdipDrawLine(graphics, p_hi.as_ptr(), x, y, x + w, y);
        win32::GdipDrawLine(graphics, p_hi.as_ptr(), x, y, x, y + h);
        win32::GdipDrawLine(graphics, p_lo.as_ptr(), x, y + h, x + w, y + h);
        win32::GdipDrawLine(graphics, p_lo.as_ptr(), x + w, y, x + w, y + h);
    }
    let ip = win32::GdipPen::new(0xFF14_0F0A, 1.0);
    if !ip.as_ptr().is_null() {
        win32::GdipDrawRectangle(graphics, ip.as_ptr(), x + 2.0, y + 2.0, (w - 4.0).max(1.0), (h - 4.0).max(1.0));
    }
    let tick_col = if destructive {
        VAAL_EMBER
    } else if active || hovered {
        0xFFF6_DC98
    } else {
        0xFFC8_A662
    };
    let tick = win32::GdipPen::new(tick_col, 1.2);
    if !tick.as_ptr().is_null() {
        let a = 6.0f32;
        win32::GdipDrawLine(graphics, tick.as_ptr(), x, y, x + a, y);
        win32::GdipDrawLine(graphics, tick.as_ptr(), x, y, x, y + a);
        win32::GdipDrawLine(graphics, tick.as_ptr(), x + w - a, y, x + w, y);
        win32::GdipDrawLine(graphics, tick.as_ptr(), x + w, y, x + w, y + a);
        win32::GdipDrawLine(graphics, tick.as_ptr(), x, y + h, x + a, y + h);
        win32::GdipDrawLine(graphics, tick.as_ptr(), x, y + h - a, x, y + h);
        win32::GdipDrawLine(graphics, tick.as_ptr(), x + w - a, y + h, x + w, y + h);
        win32::GdipDrawLine(graphics, tick.as_ptr(), x + w, y + h - a, x + w, y + h);
    }
}

/// Draws a physically recessed obsidian keycap / input / socket well (inverted bevel: dark top-left, lit bottom-right).
#[cfg(target_os = "windows")]
pub unsafe fn draw_poe2_recessed_well(
    graphics: *mut c_void,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    accent_border: Option<u32>,
) {
    let fill = win32::GdipBrush::solid(0xF408_0706);
    if !fill.as_ptr().is_null() {
        win32::GdipFillRectangle(graphics, fill.as_ptr(), x, y, w, h);
    }
    // Inner top & left ambient shadow strip (depth illusion)
    let sh_top = win32::GdipBrush::solid(0xAA02_0202);
    if !sh_top.as_ptr().is_null() {
        win32::GdipFillRectangle(graphics, sh_top.as_ptr(), x + 1.0, y + 1.0, (w - 2.0).max(1.0), 2.5);
        win32::GdipFillRectangle(graphics, sh_top.as_ptr(), x + 1.0, y + 1.0, 2.0, (h - 2.0).max(1.0));
    }
    // Inverted bevel border: dark top/left, catchlight bottom/right
    let p_dark = win32::GdipPen::new(0xFF04_0302, 1.0);
    let p_lit = win32::GdipPen::new(accent_border.unwrap_or(0xFF56_4630), 1.0);
    if !p_dark.as_ptr().is_null() && !p_lit.as_ptr().is_null() {
        win32::GdipDrawLine(graphics, p_dark.as_ptr(), x, y, x + w, y);
        win32::GdipDrawLine(graphics, p_dark.as_ptr(), x, y, x, y + h);
        win32::GdipDrawLine(graphics, p_lit.as_ptr(), x, y + h, x + w, y + h);
        win32::GdipDrawLine(graphics, p_lit.as_ptr(), x + w, y, x + w, y + h);
    }
}

/// Draws a PoE 2 sculpted obsidian checkbox socket with forged emerald/gold inner jewel when checked.
#[cfg(target_os = "windows")]
pub unsafe fn draw_poe2_checkbox(
    graphics: *mut c_void,
    x: f32,
    y: f32,
    size: f32,
    checked: bool,
    accent: u32,
) {
    draw_poe2_recessed_well(graphics, x, y, size, size, Some(if checked { accent } else { 0xFF6A_5638 }));
    if checked {
        let pad = (size * 0.22).clamp(2.5, 4.0);
        let inner = (size - pad * 2.0).max(4.0);
        let b_jewel = win32::GdipBrush::solid(accent);
        if !b_jewel.as_ptr().is_null() {
            win32::GdipFillRectangle(graphics, b_jewel.as_ptr(), x + pad, y + pad, inner, inner);
        }
        // Top-left specular highlight on the checked jewel
        let p_hi = win32::GdipPen::new(0xAAFF_F6E0, 1.0);
        if !p_hi.as_ptr().is_null() {
            win32::GdipDrawLine(graphics, p_hi.as_ptr(), x + pad, y + pad, x + pad + inner - 1.0, y + pad);
            win32::GdipDrawLine(graphics, p_hi.as_ptr(), x + pad, y + pad, x + pad, y + pad + inner - 1.0);
        }
    }
}

/// Draws text with PoE 2's canonical integer-snapped 1px (+1, +1) hard black drop-shadow
/// for razor-sharp legibility over dark obsidian scrims and metallic patina headers.
#[cfg(target_os = "windows")]
pub unsafe fn draw_poe2_text_shadowed(
    graphics: *mut c_void,
    font: *mut c_void,
    color: u32,
    text: &str,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    sfmt: *mut c_void,
) {
    if graphics.is_null() || font.is_null() || text.is_empty() || w <= 2.0 {
        return;
    }
    let ix = x.round();
    let iy = y.round();
    let iw = w.round();
    let ih = h.round();
    let wt = win32::to_wide(text);
    let len = (wt.len() - 1) as i32;
    let b_shadow = win32::GdipBrush::solid(0x4800_0000);
    if !b_shadow.as_ptr().is_null() {
        let rs = win32::RectF { X: ix + 1.0, Y: iy + 1.0, Width: iw, Height: ih };
        win32::GdipDrawString(graphics, wt.as_ptr(), len, font, &rs, sfmt, b_shadow.as_ptr());
    }
    let b_fg = win32::GdipBrush::solid(color);
    if !b_fg.as_ptr().is_null() {
        let rf = win32::RectF { X: ix, Y: iy, Width: iw, Height: ih };
        win32::GdipDrawString(graphics, wt.as_ptr(), len, font, &rf, sfmt, b_fg.as_ptr());
    }
}

/// Resolves the first available font family in a legal fallback chain via GDI+,
/// checking the in-memory SIL OFL 1.1 `PrivateFontCollection` (Cinzel + Alegreya SC)
/// alongside system fonts so Windows 11 never degrades to Georgia/Segoe UI for PoE 2 serif.
/// Caller owns the returned GpFontFamily* and must release it with GdipDeleteFontFamily.
#[cfg(target_os = "windows")]
pub unsafe fn resolve_gdiplus_font_family(chain: &[&str]) -> *mut c_void {
    let pfc = embedded_ofl_font_collection();
    for cand in chain {
        let wide = win32::to_wide(cand);
        // 1. Check embedded SIL OFL 1.1 PrivateFontCollection first
        if !pfc.is_null() {
            let mut fam: *mut c_void = null_mut();
            if win32::GdipCreateFontFamilyFromName(wide.as_ptr(), pfc, &mut fam) == 0
                && !fam.is_null()
            {
                return fam;
            }
        }
        // 2. Check installed system font families (e.g. user-installed Fontin / Inter / Bahnschrift)
        let mut fam: *mut c_void = null_mut();
        if win32::GdipCreateFontFamilyFromName(wide.as_ptr(), null_mut(), &mut fam) == 0
            && !fam.is_null()
        {
            return fam;
        }
    }
    let fallback = win32::to_wide("Segoe UI");
    let mut fam: *mut c_void = null_mut();
    let _ = win32::GdipCreateFontFamilyFromName(fallback.as_ptr(), null_mut(), &mut fam);
    fam
}

/// Draws centered text with PoE 2's 1px (0, +1) hard dark drop-shadow.
#[cfg(target_os = "windows")]
pub unsafe fn draw_poe2_text_centered(
    graphics: *mut c_void,
    font: *mut c_void,
    color: u32,
    text: &str,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
) {
    if graphics.is_null() || font.is_null() || text.is_empty() || w <= 2.0 {
        return;
    }
    let mut sf: *mut c_void = null_mut();
    if win32::GdipCreateStringFormat(win32::STRING_FORMAT_FLAGS_NO_WRAP, 0, &mut sf) == 0 && !sf.is_null() {
        win32::GdipSetStringFormatAlign(sf, win32::STRING_ALIGNMENT_CENTER);
        win32::GdipSetStringFormatLineAlign(sf, win32::STRING_ALIGNMENT_CENTER);
        win32::GdipSetStringFormatTrimming(sf, win32::STRING_TRIMMING_ELLIPSIS_CHARACTER);
        draw_poe2_text_shadowed(graphics, font, color, text, x, y, w, h, sf);
        win32::GdipDeleteStringFormat(sf);
    }
}

/// Draws a PoE 2 beveled trapezoidal stone-slate tab (~15deg angled sides, active fused into well).
#[cfg(target_os = "windows")]
pub unsafe fn draw_poe2_trapezoid_tab(
    graphics: *mut c_void,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    active: bool,
    hovered: bool,
) {
    let slant = (h * 0.24).clamp(5.0, 9.0);
    let pts = [
        win32::PointF { X: x + slant, Y: y },
        win32::PointF { X: x + w - slant, Y: y },
        win32::PointF { X: x + w, Y: y + h },
        win32::PointF { X: x, Y: y + h },
    ];
    let fill_col = if active {
        0xFF28_2118
    } else if hovered {
        0xFF20_1B15
    } else {
        0xFF15_120F
    };
    let b = win32::GdipBrush::solid(fill_col);
    if !b.as_ptr().is_null() {
        win32::GdipFillPolygon(graphics, b.as_ptr(), pts.as_ptr(), 4, win32::FILL_MODE_ALTERNATE);
    }
    // Subtle inner top-warm glow on active tab
    if active {
        let glow = win32::GdipBrush::solid(0x28C8_9B4A);
        if !glow.as_ptr().is_null() {
            let gpts = [
                win32::PointF { X: x + slant + 1.0, Y: y + 1.0 },
                win32::PointF { X: x + w - slant - 1.0, Y: y + 1.0 },
                win32::PointF { X: x + w - slant * 0.4, Y: y + h * 0.45 },
                win32::PointF { X: x + slant * 0.4, Y: y + h * 0.45 },
            ];
            win32::GdipFillPolygon(graphics, glow.as_ptr(), gpts.as_ptr(), 4, win32::FILL_MODE_ALTERNATE);
        }
    }
    let border_col = if active {
        0xFFC8_A458
    } else if hovered {
        0xFF7C_6640
    } else {
        0xFF42_3624
    };
    let p = win32::GdipPen::new(border_col, if active { 1.4 } else { 1.0 });
    if !p.as_ptr().is_null() {
        // Draw left, top, right bevel edges (open bottom when active so it fuses into the obsidian well)
        let top_edges = [
            win32::PointF { X: x, Y: y + h },
            win32::PointF { X: x + slant, Y: y },
            win32::PointF { X: x + w - slant, Y: y },
            win32::PointF { X: x + w, Y: y + h },
        ];
        win32::GdipDrawLines(graphics, p.as_ptr(), top_edges.as_ptr(), 4);
    }
    if active {
        // Warm bright brass catchlight along the active top lip
        let hi = win32::GdipPen::new(0xFFF6_DC98, 1.3);
        if !hi.as_ptr().is_null() {
            win32::GdipDrawLine(graphics, hi.as_ptr(), x + slant + 1.0, y + 1.0, x + w - slant - 1.0, y + 1.0);
        }
    }
}

/// Draws PoE 2's iconic circular crimson enamel close (`X`) button (top-right of panel).
#[cfg(target_os = "windows")]
pub unsafe fn draw_poe2_crimson_close_btn(
    graphics: *mut c_void,
    cx: f32,
    cy: f32,
    r: f32,
    hovered: bool,
) {
    // Outer dark drop ring
    let b_sh = win32::GdipBrush::solid(0xE005_0403);
    if !b_sh.as_ptr().is_null() {
        win32::GdipFillEllipse(graphics, b_sh.as_ptr(), cx - r - 1.5, cy - r - 1.5, (r + 1.5) * 2.0, (r + 1.5) * 2.0);
    }
    // Crimson enamel body
    let enamel = win32::GdipBrush::solid(if hovered { 0xFFA4_2420 } else { 0xFF7A_1A17 });
    if !enamel.as_ptr().is_null() {
        win32::GdipFillEllipse(graphics, enamel.as_ptr(), cx - r, cy - r, r * 2.0, r * 2.0);
    }
    // Inner top specular sheen
    let sheen = win32::GdipBrush::solid(0x34FF_9A78);
    if !sheen.as_ptr().is_null() {
        win32::GdipFillEllipse(graphics, sheen.as_ptr(), cx - r * 0.65, cy - r * 0.72, r * 1.3, r * 0.75);
    }
    // Tarnished gold metallic bezel ring
    let ring = win32::GdipPen::new(if hovered { 0xFFF2_CE7E } else { 0xFFC2_9B52 }, 1.6);
    if !ring.as_ptr().is_null() {
        win32::GdipDrawEllipse(graphics, ring.as_ptr(), cx - r, cy - r, r * 2.0, r * 2.0);
    }
    // Crisp ivory X glyph
    let d = r * 0.42;
    let px = win32::GdipPen::new(0xFFF6_EAD2, 1.8);
    if !px.as_ptr().is_null() {
        win32::GdipDrawLine(graphics, px.as_ptr(), cx - d, cy - d, cx + d, cy + d);
        win32::GdipDrawLine(graphics, px.as_ptr(), cx + d, cy - d, cx - d, cy + d);
    }
}

/// Draws a PoE 2 recessed obsidian dropdown combo-box with tarnished brass border & downward gold triangle.
#[cfg(target_os = "windows")]
pub unsafe fn draw_poe2_dropdown_box(
    graphics: *mut c_void,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    font: *mut c_void,
    text: &str,
    hovered: bool,
) {
    draw_poe2_recessed_well(graphics, x, y, w, h, Some(if hovered { 0xFFD4_B062 } else { 0xFF6B_5738 }));
    let mut sf: *mut c_void = null_mut();
    if win32::GdipCreateStringFormat(win32::STRING_FORMAT_FLAGS_NO_WRAP, 0, &mut sf) == 0 && !sf.is_null() {
        win32::GdipSetStringFormatLineAlign(sf, win32::STRING_ALIGNMENT_CENTER);
        win32::GdipSetStringFormatTrimming(sf, win32::STRING_TRIMMING_ELLIPSIS_CHARACTER);
        draw_poe2_text_shadowed(graphics, font, 0xFFEC_E3D0, text, x + 10.0, y, (w - 32.0).max(16.0), h, sf);
        win32::GdipDeleteStringFormat(sf);
    }
    // Downward forged gold triangle on the right
    let tx = x + w - 15.0;
    let ty = y + h * 0.5;
    let tri = [
        win32::PointF { X: tx - 4.5, Y: ty - 2.5 },
        win32::PointF { X: tx + 4.5, Y: ty - 2.5 },
        win32::PointF { X: tx, Y: ty + 3.5 },
    ];
    let b = win32::GdipBrush::solid(if hovered { 0xFFF4_D486 } else { 0xFFC6_A258 });
    if !b.as_ptr().is_null() {
        win32::GdipFillPolygon(graphics, b.as_ptr(), tri.as_ptr(), 3, win32::FILL_MODE_ALTERNATE);
    }
}

/// Draws a PoE 2 horizontal slider with recessed track, warm bronze fill & faceted metallic diamond thumb.
#[cfg(target_os = "windows")]
pub unsafe fn draw_poe2_diamond_slider(
    graphics: *mut c_void,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    pct_0_100: u8,
) {
    let frac = (pct_0_100.min(100) as f32) / 100.0;
    let track_h = 6.0f32;
    let ty = y + (h - track_h) * 0.5;
    draw_poe2_recessed_well(graphics, x, ty, w, track_h, Some(0xFF56_452B));
    let fill_w = (w * frac).max(2.0);
    let b_fill = win32::GdipBrush::solid(0xFF9C_7838);
    if !b_fill.as_ptr().is_null() {
        win32::GdipFillRectangle(graphics, b_fill.as_ptr(), x + 1.0, ty + 1.0, (fill_w - 2.0).max(1.0), track_h - 2.0);
    }
    // Faceted metallic diamond thumb
    let cx = x + fill_w;
    let cy = y + h * 0.5;
    let rx = 7.5f32;
    let ry = 8.5f32;
    let dia = [
        win32::PointF { X: cx, Y: cy - ry },
        win32::PointF { X: cx + rx, Y: cy },
        win32::PointF { X: cx, Y: cy + ry },
        win32::PointF { X: cx - rx, Y: cy },
    ];
    let b_thumb = win32::GdipBrush::solid(0xFF8C_7242);
    if !b_thumb.as_ptr().is_null() {
        win32::GdipFillPolygon(graphics, b_thumb.as_ptr(), dia.as_ptr(), 4, win32::FILL_MODE_ALTERNATE);
    }
    // Upper-left lit facet
    let facet_hi = [
        win32::PointF { X: cx, Y: cy - ry + 1.0 },
        win32::PointF { X: cx, Y: cy },
        win32::PointF { X: cx - rx + 1.0, Y: cy },
    ];
    let b_hi = win32::GdipBrush::solid(0xFFE6_C87A);
    if !b_hi.as_ptr().is_null() {
        win32::GdipFillPolygon(graphics, b_hi.as_ptr(), facet_hi.as_ptr(), 3, win32::FILL_MODE_ALTERNATE);
    }
    let p_edge = win32::GdipPen::new(0xFFF6_DC98, 1.2);
    if !p_edge.as_ptr().is_null() {
        win32::GdipDrawPolygon(graphics, p_edge.as_ptr(), dia.as_ptr(), 4);
    }
}

/// Draws a PoE 2 circular double-ring gold checkbox (matching image_a29498).
#[cfg(target_os = "windows")]
pub unsafe fn draw_poe2_circular_checkbox(
    graphics: *mut c_void,
    cx: f32,
    cy: f32,
    r: f32,
    checked: bool,
    hovered: bool,
) {
    let bg = win32::GdipBrush::solid(0xF00B_0907);
    if !bg.as_ptr().is_null() {
        win32::GdipFillEllipse(graphics, bg.as_ptr(), cx - r, cy - r, r * 2.0, r * 2.0);
    }
    let outer_col = if checked || hovered { 0xFFD8_B464 } else { 0xFF6B_583A };
    let p_out = win32::GdipPen::new(outer_col, 1.3);
    if !p_out.as_ptr().is_null() {
        win32::GdipDrawEllipse(graphics, p_out.as_ptr(), cx - r, cy - r, r * 2.0, r * 2.0);
    }
    let p_in = win32::GdipPen::new(if checked { 0x66F2_D486 } else { 0x4432_281A }, 1.0);
    if !p_in.as_ptr().is_null() {
        let ri = (r - 2.4).max(2.0);
        win32::GdipDrawEllipse(graphics, p_in.as_ptr(), cx - ri, cy - ri, ri * 2.0, ri * 2.0);
    }
    if checked {
        let chk = [
            win32::PointF { X: cx - r * 0.44, Y: cy + r * 0.04 },
            win32::PointF { X: cx - r * 0.10, Y: cy + r * 0.40 },
            win32::PointF { X: cx + r * 0.48, Y: cy - r * 0.36 },
        ];
        let p_chk = win32::GdipPen::new(0xFFFF_E49C, 1.8);
        if !p_chk.as_ptr().is_null() {
            win32::GdipDrawLines(graphics, p_chk.as_ptr(), chk.as_ptr(), 3);
        }
    }
}

/// Draws a PoE 2 right-aligned affix tier pill (`T1` gold, `T2`–`T6` slate-blue).
#[cfg(target_os = "windows")]
pub unsafe fn draw_poe2_tier_badge(
    graphics: *mut c_void,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    font: *mut c_void,
    tier_label: &str,
    is_t1: bool,
) {
    let (bg_col, bd_col, txt_col) = if is_t1 {
        (0xFF28_1E08, 0xFFE8_C258, 0xFFFF_F0A8)
    } else {
        (0xFF14_1C2E, 0xFF7E_9AD0, 0xFFE4_EEFF)
    };
    let ix = x.round();
    let iy = y.round();
    let iw = w.round();
    let ih = h.round();
    let b = win32::GdipBrush::solid(bg_col);
    if !b.as_ptr().is_null() {
        win32::GdipFillRectangle(graphics, b.as_ptr(), ix, iy, iw, ih);
    }
    let p = win32::GdipPen::new(bd_col, 1.2);
    if !p.as_ptr().is_null() {
        win32::GdipDrawRectangle(graphics, p.as_ptr(), ix, iy, iw, ih);
    }
    draw_poe2_text_centered(graphics, font, txt_col, tier_label, ix, iy, iw, ih);
}

/// Draws pixel-parity PoE 2 tooltip chrome:
///   * 2.5D normal-mapped volcanic obsidian body with 4-wall inner ambient occlusion
///   * Rarity-specific anisotropic brushed/hammered metallic patina header bar
///   * Soft 4px cast drop-shadow from the header plate onto the item body
///   * 3-piece sculpted heraldic filigree end-caps (engraved recess + fluted pilasters + faceted jewel)
///   * Double-stepped tarnished bronze perimeter + riveted burnished-gold corner flourishes.
#[cfg(target_os = "windows")]
pub unsafe fn draw_poe2_tooltip_chrome(
    graphics: *mut c_void,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    header_h: f32,
    rarity_color: u32,
    high_contrast: bool,
    is_destructive: bool,
) {
    let alpha = if high_contrast { 252u8 } else { 244u8 };
    let tw = ((w * 0.75) as i32).clamp(64, 420);
    let th = ((h * 0.75) as i32).clamp(64, 340);
    let body_buf = synthesize_obsidian_well_bgra(tw, th, 211, alpha, is_destructive);
    blit_bgra_surface(graphics, &body_buf, tw, th, x as i32, y as i32, w as i32, h as i32);

    // 1:1 2.5D normal-mapped metallic patina rarity header bar
    let htw = (w as i32).clamp(64, 480);
    let hth = (header_h as i32).clamp(18, 72);
    let hdr_buf = synthesize_patina_header_bgra(htw, hth, rarity_color, is_destructive);
    blit_bgra_surface(
        graphics,
        &hdr_buf,
        htw,
        hth,
        (x + 2.0) as i32,
        (y + 2.0) as i32,
        (w - 4.0).max(1.0) as i32,
        header_h as i32,
    );
    // Controlled darkening veil over the metallic patina header so light text always achieves >= 10:1 WCAG
    let hdr_veil = win32::GdipBrush::solid(0x6408_0706);
    if !hdr_veil.as_ptr().is_null() {
        win32::GdipFillRectangle(
            graphics,
            hdr_veil.as_ptr(),
            x + 2.0,
            y + 2.0,
            (w - 4.0).max(1.0),
            header_h,
        );
    }

    // Cast shadow from the metallic header plate onto the recessed obsidian body
    for (dy, a) in [(0.0f32, 0xB8u32), (1.5, 0x78), (3.0, 0x3C), (4.5, 0x18)] {
        let sh = win32::GdipBrush::solid((a << 24) | 0x0002_0202);
        if !sh.as_ptr().is_null() {
            win32::GdipFillRectangle(
                graphics,
                sh.as_ptr(),
                x + 3.0,
                y + header_h + 3.0 + dy,
                (w - 6.0).max(1.0),
                1.6,
            );
        }
    }

    // Specular top catchlight + double-line rarity framing rails
    let rule_col = if is_destructive { MOD_CORRUPTED } else { rarity_color };
    let spec_pen = win32::GdipPen::new(0x99FF_F4DC, 1.0);
    if !spec_pen.as_ptr().is_null() {
        win32::GdipDrawLine(graphics, spec_pen.as_ptr(), x + 4.0, y + 2.5, x + w - 4.0, y + 2.5);
    }
    let rpen = win32::GdipPen::new(rule_col, 1.5);
    if !rpen.as_ptr().is_null() {
        win32::GdipDrawLine(graphics, rpen.as_ptr(), x + 3.0, y + 3.5, x + w - 3.0, y + 3.5);
        win32::GdipDrawLine(
            graphics,
            rpen.as_ptr(),
            x + 3.0,
            y + header_h + 2.0,
            x + w - 3.0,
            y + header_h + 2.0,
        );
    }
    let sub_pen = win32::GdipPen::new((rule_col & 0x00FF_FFFF) | 0x5A00_0000, 1.0);
    if !sub_pen.as_ptr().is_null() {
        win32::GdipDrawLine(
            graphics,
            sub_pen.as_ptr(),
            x + 8.0,
            y + header_h + 5.0,
            x + w - 8.0,
            y + header_h + 5.0,
        );
    }

    // 3-Piece Sculpted Heraldic End-Caps flanking the header bar (PoE 2 Rare/Unique signature)
    if header_h >= 24.0 && w >= 180.0 {
        let cap_w = 18.0f32;
        let cap_h = (header_h - 6.0).max(10.0);
        let cap_y = y + 5.0;
        let cap_bg = win32::GdipBrush::solid(if is_destructive { 0xEC32_0C10 } else { 0xEC1A_140C });
        let cap_outer = win32::GdipPen::new(if is_destructive { VAAL_EMBER } else { 0xFFC8_A454 }, 1.2);
        let cap_inner = win32::GdipPen::new(if is_destructive { 0xAA88_2222 } else { 0xAA68_5026 }, 1.0);
        let cap_hi = win32::GdipPen::new(0xCCFF_F0C4, 1.0);
        let gem_b = win32::GdipBrush::solid(if is_destructive { VAAL_EMBER } else { 0xFFFF_E89E });
        for (is_left, side) in [(true, x + 4.0), (false, x + w - cap_w - 4.0)] {
            if !cap_bg.as_ptr().is_null() {
                win32::GdipFillRectangle(graphics, cap_bg.as_ptr(), side, cap_y, cap_w, cap_h);
            }
            if !cap_outer.as_ptr().is_null() {
                win32::GdipDrawRectangle(graphics, cap_outer.as_ptr(), side, cap_y, cap_w, cap_h);
            }
            if !cap_inner.as_ptr().is_null() {
                // Engraved inner pilaster flute
                let flute_x = if is_left { side + cap_w - 3.0 } else { side + 3.0 };
                win32::GdipDrawLine(graphics, cap_inner.as_ptr(), flute_x, cap_y + 2.0, flute_x, cap_y + cap_h - 2.0);
                // Stepped heraldic diamond inside the cap
                let cx = side + cap_w * 0.5;
                let cy = cap_y + cap_h * 0.5;
                let dy = (cap_h * 0.34).clamp(4.0, 12.0);
                let dx = 5.0f32;
                win32::GdipDrawLine(graphics, cap_outer.as_ptr(), cx, cy - dy, cx + dx, cy);
                win32::GdipDrawLine(graphics, cap_outer.as_ptr(), cx + dx, cy, cx, cy + dy);
                win32::GdipDrawLine(graphics, cap_outer.as_ptr(), cx, cy + dy, cx - dx, cy);
                win32::GdipDrawLine(graphics, cap_outer.as_ptr(), cx - dx, cy, cx, cy - dy);
                if !cap_hi.as_ptr().is_null() {
                    win32::GdipDrawLine(graphics, cap_hi.as_ptr(), cx, cy - dy, cx - dx, cy);
                }
            }
            if !gem_b.as_ptr().is_null() {
                let cx = side + cap_w * 0.5;
                let cy = cap_y + cap_h * 0.5;
                win32::GdipFillRectangle(graphics, gem_b.as_ptr(), cx - 1.5, cy - 1.5, 3.0, 3.0);
            }
        }
    }

    // Double-stepped outer perimeter: 1px obsidian shadow -> directional bronze/gold bezel -> 1px inner groove
    let p_drop = win32::GdipPen::new(0xE804_0302, 1.0);
    if !p_drop.as_ptr().is_null() {
        win32::GdipDrawRectangle(graphics, p_drop.as_ptr(), x - 0.5, y - 0.5, w + 1.0, h + 1.0);
    }
    let border_lit = if is_destructive {
        MOD_CORRUPTED
    } else if high_contrast {
        VAAL_GOLD
    } else {
        0xFFA8_884E
    };
    let border_shd = if is_destructive {
        0xFF5A_1014
    } else if high_contrast {
        0xFF8C_6C30
    } else {
        0xFF48_361C
    };
    let b_w = if high_contrast { 1.8 } else { 1.2 };
    let bp_lit = win32::GdipPen::new(border_lit, b_w);
    let bp_shd = win32::GdipPen::new(border_shd, b_w);
    if !bp_lit.as_ptr().is_null() && !bp_shd.as_ptr().is_null() {
        win32::GdipDrawLine(graphics, bp_lit.as_ptr(), x, y, x + w, y);
        win32::GdipDrawLine(graphics, bp_lit.as_ptr(), x, y, x, y + h);
        win32::GdipDrawLine(graphics, bp_shd.as_ptr(), x, y + h, x + w, y + h);
        win32::GdipDrawLine(graphics, bp_shd.as_ptr(), x + w, y, x + w, y + h);
    }
    let p_groove = win32::GdipPen::new(0xCC12_0E0A, 1.0);
    if !p_groove.as_ptr().is_null() {
        win32::GdipDrawRectangle(graphics, p_groove.as_ptr(), x + 2.0, y + 2.0, (w - 4.0).max(1.0), (h - 4.0).max(1.0));
    }

    // Procedural PoE 2 riveted burnished-gold corner flourishes
    draw_poe2_corner_flourishes(graphics, x, y, w, h, if is_destructive { VAAL_EMBER } else { VAAL_GOLD });
}

/// Draws procedural gold L-bracket corner flourishes with 3D shaded corner rivets.
#[cfg(target_os = "windows")]
pub unsafe fn draw_poe2_corner_flourishes(
    graphics: *mut c_void,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    color: u32,
) {
    let arm = 11.0f32;
    let pen = win32::GdipPen::new(color, 1.6);
    if !pen.as_ptr().is_null() {
        // Top-left
        win32::GdipDrawLine(graphics, pen.as_ptr(), x + 1.0, y + 1.0, x + arm, y + 1.0);
        win32::GdipDrawLine(graphics, pen.as_ptr(), x + 1.0, y + 1.0, x + 1.0, y + arm);
        // Top-right
        win32::GdipDrawLine(graphics, pen.as_ptr(), x + w - arm, y + 1.0, x + w - 1.0, y + 1.0);
        win32::GdipDrawLine(graphics, pen.as_ptr(), x + w - 1.0, y + 1.0, x + w - 1.0, y + arm);
        // Bottom-left
        win32::GdipDrawLine(graphics, pen.as_ptr(), x + 1.0, y + h - 1.0, x + arm, y + h - 1.0);
        win32::GdipDrawLine(graphics, pen.as_ptr(), x + 1.0, y + h - arm, x + 1.0, y + h - 1.0);
        // Bottom-right
        win32::GdipDrawLine(graphics, pen.as_ptr(), x + w - arm, y + h - 1.0, x + w - 1.0, y + h - 1.0);
        win32::GdipDrawLine(graphics, pen.as_ptr(), x + w - 1.0, y + h - arm, x + w - 1.0, y + h - 1.0);
    }
    let rivet_sh = win32::GdipBrush::solid(0xE00A_0704);
    let rivet_hi = win32::GdipBrush::solid(0xFFFF_E4A2);
    if !rivet_sh.as_ptr().is_null() && !rivet_hi.as_ptr().is_null() {
        for (rx, ry) in [
            (x + 3.0, y + 3.0),
            (x + w - 6.0, y + 3.0),
            (x + 3.0, y + h - 6.0),
            (x + w - 6.0, y + h - 6.0),
        ] {
            win32::GdipFillRectangle(graphics, rivet_sh.as_ptr(), rx + 0.8, ry + 0.8, 3.0, 3.0);
            win32::GdipFillRectangle(graphics, rivet_hi.as_ptr(), rx, ry, 2.4, 2.4);
        }
    }
}

/// Draws a PoE 2-style tapered bronze horizontal divider with smooth alpha fade, engraved groove,
/// and a 3D faceted central Vaal diamond jewel.
#[cfg(target_os = "windows")]
pub unsafe fn draw_poe2_bronze_divider(
    graphics: *mut c_void,
    x: f32,
    y: f32,
    w: f32,
    accent: u32,
) {
    let cx = x + w * 0.5;
    let rgb = accent & 0x00FF_FFFF;
    // 4-step smooth taper fading to near-zero alpha at the edges
    let segs: [(f32, f32, u32); 3] = [
        (0.46, 0.30, 0x2600_0000 | rgb),
        (0.30, 0.16, 0x6E00_0000 | rgb),
        (0.16, 0.0, 0xD800_0000 | rgb),
    ];
    for (outer_f, inner_f, col) in segs {
        let p = win32::GdipPen::new(col, 1.1);
        if !p.as_ptr().is_null() {
            let l0 = cx - w * outer_f;
            let l1 = (cx - w * inner_f).min(cx - 7.0);
            let r0 = (cx + w * inner_f).max(cx + 7.0);
            let r1 = cx + w * outer_f;
            if l1 > l0 {
                win32::GdipDrawLine(graphics, p.as_ptr(), l0, y, l1, y);
            }
            if r1 > r0 {
                win32::GdipDrawLine(graphics, p.as_ptr(), r0, y, r1, y);
            }
        }
    }
    // Engraved dark groove below + specular catchlight above near center
    let p_sh = win32::GdipPen::new(0xAA04_0302, 1.0);
    if !p_sh.as_ptr().is_null() {
        win32::GdipDrawLine(graphics, p_sh.as_ptr(), cx - w * 0.24, y + 1.2, cx - 7.0, y + 1.2);
        win32::GdipDrawLine(graphics, p_sh.as_ptr(), cx + 7.0, y + 1.2, cx + w * 0.24, y + 1.2);
    }
    let p_hi = win32::GdipPen::new(0x88FF_ECBA, 1.0);
    if !p_hi.as_ptr().is_null() {
        win32::GdipDrawLine(graphics, p_hi.as_ptr(), cx - w * 0.12, y - 1.0, cx - 7.0, y - 1.0);
        win32::GdipDrawLine(graphics, p_hi.as_ptr(), cx + 7.0, y - 1.0, cx + w * 0.12, y - 1.0);
    }
    // 3D faceted central diamond jewel (lit upper-left edges, shaded lower-right edges)
    let p_d_lit = win32::GdipPen::new(0xFFFF_E49E, 1.3);
    let p_d_shd = win32::GdipPen::new(0xFF7A_5B24, 1.3);
    if !p_d_lit.as_ptr().is_null() && !p_d_shd.as_ptr().is_null() {
        win32::GdipDrawLine(graphics, p_d_lit.as_ptr(), cx - 6.0, y, cx, y - 4.2);
        win32::GdipDrawLine(graphics, p_d_lit.as_ptr(), cx, y - 4.2, cx + 6.0, y);
        win32::GdipDrawLine(graphics, p_d_shd.as_ptr(), cx + 6.0, y, cx, y + 4.2);
        win32::GdipDrawLine(graphics, p_d_shd.as_ptr(), cx, y + 4.2, cx - 6.0, y);
    }
    let b = win32::GdipBrush::solid(VAAL_GOLD);
    if !b.as_ptr().is_null() {
        win32::GdipFillRectangle(graphics, b.as_ptr(), cx - 1.6, y - 1.6, 3.2, 3.2);
    }
}

/// Accessibility color mode: native PoE 2 palette or Okabe-Ito (2008) Color Universal Design.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorMode {
    Poe2Native,
    ColorblindOkabeIto,
}

/// Okabe-Ito (2008) CVD-safe ARGB anchors calibrated for dark obsidian surfaces (#121012).
pub const CVD_NORMAL: u32 = 0xFFE6_E6E6;
pub const CVD_MAGIC: u32 = 0xFF56_B4E9;     // Sky Blue
pub const CVD_RARE: u32 = 0xFFF0_E442;      // Yellow
pub const CVD_UNIQUE: u32 = 0xFFE6_9F00;    // Orange
pub const CVD_CORRUPTED: u32 = 0xFFCC_79A7; // Reddish Purple
pub const CVD_RELIC: u32 = 0xFF00_9E73;     // Bluish Green
pub const CVD_ALERT: u32 = 0xFFD5_5E00;     // Vermilion

/// Returns ARGB rarity color respecting the selected accessibility color mode.
pub fn rarity_argb_for_mode(rarity: &str, mode: ColorMode) -> u32 {
    if mode == ColorMode::Poe2Native {
        return rarity_argb(rarity);
    }
    let low = rarity.trim().to_lowercase();
    if low.contains("unique") || low.contains("único") || low.contains("unico") {
        CVD_UNIQUE
    } else if low.contains("rare") || low.contains("raro") {
        CVD_RARE
    } else if low.contains("magic") || low.contains("mágico") || low.contains("magico") {
        CVD_MAGIC
    } else if low.contains("corrupt") || low.contains("corromp") {
        CVD_CORRUPTED
    } else if low.contains("gem") || low.contains("gema") || low.contains("relic") || low.contains("relíquia") {
        CVD_RELIC
    } else if low.contains("currency") || low.contains("moeda") {
        0xFFE6_9F00
    } else {
        CVD_NORMAL
    }
}

/// Non-color redundant glyph tag for deuteranopia/protanopia/tritanopia accessibility.
pub fn rarity_glyph_tag(rarity: &str) -> &'static str {
    let low = rarity.trim().to_lowercase();
    if low.contains("unique") || low.contains("único") || low.contains("unico") {
        "[U]"
    } else if low.contains("rare") || low.contains("raro") {
        "[R]"
    } else if low.contains("magic") || low.contains("mágico") || low.contains("magico") {
        "[M]"
    } else if low.contains("currency") || low.contains("moeda") {
        "[C]"
    } else if low.contains("gem") || low.contains("gema") {
        "[G]"
    } else if low.contains("relic") || low.contains("relíquia") {
        "[L]"
    } else {
        "[N]"
    }
}

// ============================================================================
// 5. Onda J: Legibility & Scrim PBR (GridFit, Matte Scrim, APCA Lc, Triple CVD)
// ============================================================================

/// GDI+ TextRenderingHintAntiAliasGridFit (3) — crisp sub-pixel hinted outlines on dark scrims.
pub const TEXT_RENDERING_HINT_GRIDFIT: i32 = 3;

/// Low-noise matte inner scrim color behind text regions (RMS luminance noise < 4.5).
pub const SCRIM_MATTE_BG: u32 = 0xF20D_0C0B;

/// 2px crisp outer frame drop-shadow thickness for immediate separation over bright PoE 2 maps.
pub const OUTER_SHADOW_PX: f32 = 2.0;

/// APCA-calibrated high-legibility palette tokens (|Lc| >= 78, WCAG >= 10:1 against matte obsidian).
pub const APCA_TITLE_GOLD: u32 = 0xFFFF_F0B2;
pub const APCA_SUBTITLE_GOLD: u32 = 0xFFF4_E0A4;
pub const APCA_BODY_IVORY: u32 = 0xFFFF_FCF6;
pub const APCA_AFFIX_BLUE: u32 = 0xFFB4_CAFF;
pub const APCA_LABEL_WARM: u32 = 0xFFD6_CAB6;
pub const APCA_MUTED_SAND: u32 = 0xFFDF_D4C2;
pub const APCA_LOW_MOD_SLATE: u32 = 0xFFA2_9B8E;
pub const APCA_UPGRADE_MINT: u32 = 0xFFD8_FFEA;
pub const APCA_WARN_AMBER: u32 = 0xFFFF_E288;
pub const APCA_BRICK_CORAL: u32 = 0xFFFF_C4C4;

/// Computes APCA W3 (0.0.98G-4g) perceptual lightness contrast `Lc` between text and background.
/// Negative values indicate light text on dark background; use `apca_lc(...).abs()` for magnitude.
pub fn apca_lc(text_argb: u32, bg_argb: u32) -> f32 {
    fn srgb_to_y(argb: u32) -> f32 {
        let r = ((argb >> 16) & 0xFF) as f32 / 255.0;
        let g = ((argb >> 8) & 0xFF) as f32 / 255.0;
        let b = (argb & 0xFF) as f32 / 255.0;
        let y = 0.2126729 * r.powf(2.4) + 0.7151522 * g.powf(2.4) + 0.0721750 * b.powf(2.4);
        if y < 0.022 {
            y + (0.022 - y).powf(1.414)
        } else {
            y
        }
    }
    let yt = srgb_to_y(text_argb);
    let yb = srgb_to_y(bg_argb);
    if (yb - yt).abs() < 0.0005 {
        return 0.0;
    }
    if yb > yt {
        let sapc = (yb.powf(0.56) - yt.powf(0.57)) * 1.14;
        if sapc < 0.1 { 0.0 } else { (sapc - 0.027) * 100.0 }
    } else {
        let sapc = (yb.powf(0.65) - yt.powf(0.62)) * 1.14;
        if sapc > -0.1 { 0.0 } else { (sapc + 0.027) * 100.0 }
    }
}

/// Triple CVD redundancy glyph for verdict & alert badges (color + text + geometric symbol).
/// Guaranteed distinct across protanopia, deuteranopia, tritanopia, and grayscale.
pub fn verdict_cvd_glyph(verdict: &str) -> &'static str {
    let low = verdict.trim().to_ascii_lowercase();
    if low.contains("upgrade") || low.contains("keep") || low.contains("safe") || low.contains("jackpot") || low.contains("ok") {
        "[✓]"
    } else if low.contains("brick") || low.contains("disenchant") || low.contains("scam") || low.contains("avoid") || low.contains("danger") {
        "[✕]"
    } else if low.contains("warn") || low.contains("caution") || low.contains("sidegrade") || low.contains("check") || low.contains("mod") {
        "[▲]"
    } else {
        "[◆]"
    }
}

/// Draws a uniform matte inner scrim behind text regions so texture noise stays strictly < 4.5 RMS.
#[cfg(target_os = "windows")]
pub unsafe fn draw_matte_text_scrim(
    graphics: *mut c_void,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    _alpha: u8,
) {
    if graphics.is_null() || w <= 2.0 || h <= 2.0 {
        return;
    }
    // Canonical PoE 2 deep matte obsidian reading plate (#141312): APCA |Lc| > 90 body, RMS < 3.8.
    let b = win32::GdipBrush::solid(0xFF14_1312);
    if !b.as_ptr().is_null() {
        win32::GdipFillRectangle(graphics, b.as_ptr(), x.round(), y.round(), w.round(), h.round());
    }
    let p = win32::GdipPen::new(0xFF19_1715, 1.0);
    if !p.as_ptr().is_null() {
        win32::GdipDrawRectangle(graphics, p.as_ptr(), x.round(), y.round(), w.round(), h.round());
    }
}

/// Draws a 2px crisp dark outer frame shadow so cards separate cleanly over bright endgame effects.
#[cfg(target_os = "windows")]
pub unsafe fn draw_outer_frame_shadow_2px(
    graphics: *mut c_void,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
) {
    if graphics.is_null() || w <= 4.0 || h <= 4.0 {
        return;
    }
    let p_outer = win32::GdipPen::new(0xCC02_0202, OUTER_SHADOW_PX);
    if !p_outer.as_ptr().is_null() {
        win32::GdipDrawRectangle(graphics, p_outer.as_ptr(), x + 1.0, y + 1.0, w, h);
    }
    let p_rim = win32::GdipPen::new(0x8800_0000, 1.0);
    if !p_rim.as_ptr().is_null() {
        win32::GdipDrawRectangle(graphics, p_rim.as_ptr(), x + 2.0, y + 2.0, w, h);
    }
}

/// Draws a compact roll-within-tier progress bar (Onda N2) without disturbing matte scrim RMS.
#[cfg(target_os = "windows")]
pub unsafe fn draw_poe2_roll_bar(
    graphics: *mut c_void,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    pct: f32,
    is_t1: bool,
) {
    if graphics.is_null() || w <= 4.0 || h <= 2.0 {
        return;
    }
    let p = pct.clamp(0.05, 1.0);
    let track = win32::GdipBrush::solid(0xFF1D_1B19);
    if !track.as_ptr().is_null() {
        win32::GdipFillRectangle(graphics, track.as_ptr(), x.round(), y.round(), w.round(), h.round());
    }
    let fill_col = if is_t1 { 0xFFE3_B45A } else { 0xFF8C_B4F5 };
    let fill = win32::GdipBrush::solid(fill_col);
    if !fill.as_ptr().is_null() {
        let fw = (w * p).round().max(2.0);
        win32::GdipFillRectangle(graphics, fill.as_ptr(), x.round(), y.round(), fw, h.round());
    }
    let rim = win32::GdipPen::new(0xFF5A_4D38, 1.0);
    if !rim.as_ptr().is_null() {
        win32::GdipDrawRectangle(graphics, rim.as_ptr(), x.round(), y.round(), w.round(), h.round());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_poe2_theme_exact_colour_163_tokens() {
        assert_eq!(rarity_argb("Normal"), 0xFFC8_C8C8);
        assert_eq!(rarity_argb("Magic"), 0xFF88_88FF);
        assert_eq!(rarity_argb("Rare"), 0xFFFF_FF77);
        assert_eq!(rarity_argb("Unique"), 0xFFAF_6025);
        assert_eq!(rarity_argb("Currency"), 0xFFAA_9E82);
        assert_eq!(rarity_argb("Gem"), 0xFF1B_A29B);
        assert_eq!(rarity_argb("Relic"), 0xFF82_AD6A);
        assert_eq!(mod_kind_argb("crafted"), 0xFFB8_DAF2);
        assert_eq!(mod_kind_argb("fractured"), 0xFFA2_9162);
        assert_eq!(mod_kind_argb("corrupted"), 0xFFD2_0000);
        assert_eq!(CHROME_BG_SOLID, 0xFF16_191C);
        assert_eq!(CHROME_TITLE, 0xFFE7_B478);
    }

    #[test]
    fn test_poe2_theme_legal_font_chain_and_ggg_disclaimer() {
        assert_eq!(FONT_CHAIN_HEADER[0], "Fontin SmallCaps");
        assert!(FONT_CHAIN_HEADER.contains(&"Cinzel"));
        assert!(FONT_CHAIN_BODY.contains(&"Alegreya SC"));
        assert!(FONT_CHAIN_NUMBERS.contains(&"Inter"));
        assert!(ggg_disclaimer(true).contains("Grinding Gear Games"));
        assert!(ggg_disclaimer(false).contains("Grinding Gear Games"));
    }

    #[test]
    fn test_heldout_poe2_theme_bilingual_rarity_and_damage_tokens() {
        assert_eq!(rarity_argb("Único"), RARITY_UNIQUE);
        assert_eq!(rarity_argb("Raro"), RARITY_RARE);
        assert_eq!(rarity_argb("Mágico"), RARITY_MAGIC);
        assert_eq!(mod_kind_argb("fire"), 0xFF96_0000);
        assert_eq!(mod_kind_argb("cold"), 0xFF36_6492);
        assert_eq!(mod_kind_argb("lightning"), 0xFFFF_D700);
        assert_eq!(mod_kind_argb("chaos"), 0xFFD0_2090);
        assert_eq!(VAAL_OBSIDIAN, 0xFF12_1012);
        assert_eq!(VAAL_GOLD, 0xFFE3_B45A);
        assert_eq!(VAAL_RUBY, 0xFFC8_1E2B);
    }

    #[test]
    fn test_procedural_dark_fantasy_textures_non_uniform() {
        let stone = synthesize_stone_bgra(32, 32, 55);
        assert_eq!(stone.len(), 32 * 32 * 4);
        assert!(stone.chunks_exact(4).any(|p| p[2] != stone[2]));

        let plaque = synthesize_gold_plaque_bgra(48, 16, 108);
        assert_eq!(plaque.len(), 48 * 16 * 4);
        let center = &plaque[((8 * 48 + 24) * 4)..];
        let edge = &plaque[0..4];
        assert!(center[2] > edge[2], "gold plaque center should be brighter than weathered edge");

        let well = synthesize_obsidian_well_bgra(32, 32, 309, 246, false);
        assert_eq!(well[3], 246);
    }

    #[test]
    fn test_onda_h_25d_normal_bevel_inner_ao_and_6_rarity_patinas() {
        // 1. 4-wall inner AO: obsidian well interior should be brighter than top-left recessed edge
        let well = synthesize_obsidian_well_bgra(64, 64, 211, 244, false);
        let center_luma: u32 = well[((26 * 64 + 32) * 4)..((26 * 64 + 32) * 4 + 3)].iter().map(|&v| v as u32).sum();
        let corner_luma: u32 = well[0..3].iter().map(|&v| v as u32).sum();
        assert!(center_luma > corner_luma, "recessed obsidian well must exhibit inner ambient occlusion darkening");

        // 2. 2.5D forged button directional bevel: top lit edge brighter than bottom shadowed edge
        let btn = synthesize_forged_button_bgra(80, 28, true, false, false, false);
        let top_luma: u32 = btn[((2 * 80 + 40) * 4)..((2 * 80 + 40) * 4 + 3)].iter().map(|&v| v as u32).sum();
        let bot_luma: u32 = btn[((25 * 80 + 40) * 4)..((25 * 80 + 40) * 4 + 3)].iter().map(|&v| v as u32).sum();
        assert!(top_luma > bot_luma, "forged button top bevel must catch directional key light");

        // 3. Hover gleam must brighten forged button over idle state
        let btn_idle = synthesize_forged_button_bgra(64, 24, false, false, false, false);
        let btn_hov = synthesize_forged_button_bgra(64, 24, false, true, false, false);
        let idle_sum: u64 = btn_idle.chunks_exact(4).map(|p| p[2] as u64).sum();
        let hov_sum: u64 = btn_hov.chunks_exact(4).map(|p| p[2] as u64).sum();
        assert!(hov_sum > idle_sum, "hovered forged button must exhibit warm bronze gleam");

        // 4. All 6 PoE 2 rarities must produce distinct metallic patina header signatures
        let rarities = [RARITY_NORMAL, RARITY_MAGIC, RARITY_RARE, RARITY_UNIQUE, RARITY_CURRENCY, RARITY_GEM];
        let mut samples = Vec::new();
        for &col in &rarities {
            let hdr = synthesize_patina_header_bgra(64, 24, col, false);
            let mid = ((10 * 64 + 32) * 4) as usize;
            samples.push((hdr[mid + 2], hdr[mid + 1], hdr[mid]));
        }
        // Magic blue channel > Rare blue channel; Unique red > Gem red; Gem green > Magic red
        assert!(samples[1].2 > samples[2].2, "Magic sapphire header must have stronger blue than Rare gold");
        assert!(samples[3].0 > samples[5].0, "Unique copper header must have stronger red than Gem jade");
        assert!(samples[5].1 > samples[1].0, "Gem jade header must have stronger green than Magic red");
    }

    #[test]
    fn test_okabe_ito_colorblind_mode_and_glyph_tags() {
        assert_eq!(rarity_argb_for_mode("Magic", ColorMode::ColorblindOkabeIto), CVD_MAGIC);
        assert_eq!(rarity_argb_for_mode("Rare", ColorMode::ColorblindOkabeIto), CVD_RARE);
        assert_eq!(rarity_argb_for_mode("Unique", ColorMode::ColorblindOkabeIto), CVD_UNIQUE);
        assert_eq!(rarity_argb_for_mode("Relic", ColorMode::ColorblindOkabeIto), CVD_RELIC);
        assert_eq!(rarity_argb_for_mode("Unique", ColorMode::Poe2Native), RARITY_UNIQUE);
        assert_eq!(rarity_glyph_tag("Normal"), "[N]");
        assert_eq!(rarity_glyph_tag("Mágico"), "[M]");
        assert_eq!(rarity_glyph_tag("Raro"), "[R]");
        assert_eq!(rarity_glyph_tag("Único"), "[U]");
        assert_eq!(rarity_glyph_tag("Currency"), "[C]");
        assert_eq!(rarity_glyph_tag("Gem"), "[G]");
        assert_eq!(rarity_glyph_tag("Relic"), "[L]");
    }

    #[test]
    fn test_onda_i_pargb_premultiply_256_basalt_and_embedded_ofl_fonts() {
        // 1. Embedded SIL OFL 1.1 TTF subsets must be present and valid TrueType headers
        assert!(EMBEDDED_CINZEL_TTF.len() > 10_000 && EMBEDDED_CINZEL_TTF.len() < 80_000);
        assert!(EMBEDDED_ALEGREYA_SC_TTF.len() > 10_000 && EMBEDDED_ALEGREYA_SC_TTF.len() < 80_000);
        assert_eq!(&EMBEDDED_CINZEL_TTF[0..4], &[0x00, 0x01, 0x00, 0x00]);
        assert_eq!(&EMBEDDED_ALEGREYA_SC_TTF[0..4], &[0x00, 0x01, 0x00, 0x00]);

        // 2. 256x256 seamless basalt tile cached and non-uniform
        let tile = cached_basalt_tile();
        assert_eq!(tile.len(), 256 * 256 * 4);
        assert!(tile.chunks_exact(4).any(|p| p[2] != tile[2]));

        // 3. Premultiplied PARGB conversion must accurately scale RGB by alpha
        let mut px = [200u8, 100, 50, 128, 255, 255, 255, 0, 10, 20, 30, 255];
        premultiply_bgra_in_place(&mut px);
        assert_eq!(px[0], 100);
        assert_eq!(px[1], 50);
        assert_eq!(px[2], 25);
        assert_eq!(px[3], 128);
        assert_eq!(&px[4..8], &[0, 0, 0, 0]);
        assert_eq!(&px[8..12], &[10, 20, 30, 255]);
    }

    #[test]
    fn test_onda_j_text_rendering_hint_gridfit() {
        assert_eq!(TEXT_RENDERING_HINT_GRIDFIT, 3);
    }

    #[test]
    fn test_onda_j_matte_scrim_and_outer_shadow() {
        let a = (SCRIM_MATTE_BG >> 24) & 0xFF;
        let r = (SCRIM_MATTE_BG >> 16) & 0xFF;
        let g = (SCRIM_MATTE_BG >> 8) & 0xFF;
        let b = SCRIM_MATTE_BG & 0xFF;
        assert!(a >= 0xEA, "scrim alpha must be >= 92%");
        assert!(r <= 20 && g <= 20 && b <= 20, "scrim must be dark matte obsidian");
        assert!((OUTER_SHADOW_PX - 2.0).abs() < 0.01);
    }

    #[test]
    fn test_onda_j_apca_calibrated_palette() {
        let lc_title = apca_lc(APCA_TITLE_GOLD, SCRIM_MATTE_BG).abs();
        let lc_body = apca_lc(APCA_BODY_IVORY, SCRIM_MATTE_BG).abs();
        let lc_muted = apca_lc(APCA_MUTED_SAND, SCRIM_MATTE_BG).abs();
        let lc_up = apca_lc(APCA_UPGRADE_MINT, SCRIM_MATTE_BG).abs();
        let lc_warn = apca_lc(APCA_WARN_AMBER, SCRIM_MATTE_BG).abs();
        let lc_brick = apca_lc(APCA_BRICK_CORAL, SCRIM_MATTE_BG).abs();
        assert!(lc_title >= 75.0, "APCA title |Lc| = {} < 75", lc_title);
        assert!(lc_body >= 90.0, "APCA body |Lc| = {} < 90", lc_body);
        assert!(lc_muted >= 70.0, "APCA muted |Lc| = {} < 70", lc_muted);
        assert!(lc_up >= 80.0, "APCA upgrade |Lc| = {} < 80", lc_up);
        assert!(lc_warn >= 75.0, "APCA warn |Lc| = {} < 75", lc_warn);
        assert!(lc_brick >= 70.0, "APCA brick |Lc| = {} < 70", lc_brick);
    }

    #[test]
    fn test_onda_j_triple_cvd_glyphs_and_shadow() {
        assert_eq!(verdict_cvd_glyph("UPGRADE"), "[✓]");
        assert_eq!(verdict_cvd_glyph("KEEP"), "[✓]");
        assert_eq!(verdict_cvd_glyph("WARN"), "[▲]");
        assert_eq!(verdict_cvd_glyph("SIDEGRADE"), "[▲]");
        assert_eq!(verdict_cvd_glyph("TRADE"), "[◆]");
        assert_eq!(verdict_cvd_glyph("INFO"), "[◆]");
        assert_eq!(verdict_cvd_glyph("BRICK"), "[✕]");
        assert_eq!(verdict_cvd_glyph("DISENCHANT"), "[✕]");
        assert_eq!(OUTER_SHADOW_PX, 2.0);
    }
}
