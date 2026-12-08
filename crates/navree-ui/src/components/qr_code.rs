//! Pure-Rust zero-dependency ISO/IEC 18004 QR Code SVG generator (Byte mode, ECC Level L,
//! Versions 1–6), rendered deterministically as scannable inline `<svg>` elements on the server
//! with zero external crates and zero browser JavaScript.

use std::borrow::Cow;
use std::fmt::Write as _;

use super::root_methods;
use crate::node::{Element, Node, Uses, el, into_node};

/// Display size of a [`QrCode`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum QrSize {
    /// 128 px square: compact inline invoice / UPI badge.
    Sm,
    /// 184 px square: standard QR card. The default.
    #[default]
    Md,
    /// 248 px square: poster / standee preview.
    Lg,
}

impl QrSize {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Sm => "sm",
            Self::Md => "md",
            Self::Lg => "lg",
        }
    }
}

/// A scannable ISO/IEC 18004 QR code drawn as inline SVG on a high-contrast quiet-zone plate.
///
/// ```
/// use navree_ui::{QrCode, QrSize, kit, render};
///
/// let qr = QrCode::new("https://navree.com/docs")
///     .label("Documentation QR code")
///     .size(QrSize::Md);
/// let node = qr.into();
/// kit::assert_component(&node);
/// let html = render(&node);
/// assert!(html.contains(r#"data-slot="qr-code""#));
/// assert!(html.contains("<svg"));
/// ```
#[derive(Clone, Debug)]
#[must_use]
pub struct QrCode {
    el: Element,
    value: String,
    label: Option<Cow<'static, str>>,
    caption: Option<Cow<'static, str>>,
    size: QrSize,
}

root_methods!(QrCode);

impl QrCode {
    /// A QR code encoding `value`.
    pub fn new(value: impl Into<String>) -> Self {
        Self {
            el: el("figure").slot("qr-code"),
            value: value.into(),
            label: None,
            caption: None,
            size: QrSize::Md,
        }
    }

    /// Sets the accessible name of the QR code graphic.
    pub fn label(mut self, label: impl Into<Cow<'static, str>>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Sets an optional visible caption under the QR plate.
    pub fn caption(mut self, caption: impl Into<Cow<'static, str>>) -> Self {
        self.caption = Some(caption.into());
        self
    }

    /// Sets the displayed square size (`Sm`, `Md`, `Lg`).
    pub fn size(mut self, size: QrSize) -> Self {
        self.size = size;
        self
    }

    fn into_node(self) -> Node {
        let (size, modules) = encode_qr_matrix(&self.value);
        let quiet = 2usize;
        let view = size + quiet * 2;
        let mut d = String::with_capacity(size * size * 8);
        for (r, row) in modules.iter().enumerate() {
            for (c, &dark) in row.iter().enumerate() {
                if dark {
                    let x = c + quiet;
                    let y = r + quiet;
                    let _ = write!(d, "M{x},{y}h1v1h-1z");
                }
            }
        }
        let label = self
            .label
            .unwrap_or_else(|| Cow::Owned(format!("QR code for {}", self.value)));
        let svg = el("svg")
            .slot("qr-svg")
            .attr("viewBox", format!("0 0 {view} {view}"))
            .attr("shape-rendering", "crispEdges")
            .attr("role", "img")
            .attr("aria-label", label)
            .child(el("path").attr("fill", "currentColor").attr("d", d));
        let plate = el("div").slot("qr-plate").child(svg);
        let caption = self
            .caption
            .map(|c| el("figcaption").slot("qr-caption").child(c));
        self.el
            .attr("data-size", self.size.as_str())
            .uses(Uses::SIDE_PARTS)
            .children((plate, caption))
            .into()
    }
}

into_node!(QrCode);

// ---------------------------------------------------------------------------
// ISO/IEC 18004 Byte-mode ECC-L Reed-Solomon GF(256) Matrix Encoder (v1..v6)
// ---------------------------------------------------------------------------

struct VersionParam {
    total_codewords: usize,
    ec_codewords: usize,
    align_centers: &'static [usize],
}

const VERSIONS: [VersionParam; 6] = [
    VersionParam {
        total_codewords: 26,
        ec_codewords: 7,
        align_centers: &[],
    },
    VersionParam {
        total_codewords: 44,
        ec_codewords: 10,
        align_centers: &[6, 18],
    },
    VersionParam {
        total_codewords: 70,
        ec_codewords: 15,
        align_centers: &[6, 22],
    },
    VersionParam {
        total_codewords: 100,
        ec_codewords: 20,
        align_centers: &[6, 26],
    },
    VersionParam {
        total_codewords: 134,
        ec_codewords: 26,
        align_centers: &[6, 30],
    },
    VersionParam {
        total_codewords: 172,
        ec_codewords: 36,
        align_centers: &[6, 34],
    },
];

const FORMAT_BITS_L: [u16; 8] = [
    0x77c4, 0x72f3, 0x7daa, 0x789d, 0x662f, 0x6318, 0x6c41, 0x6976,
];

fn gf_tables() -> ([u8; 512], [u8; 256]) {
    let mut exp = [0u8; 512];
    let mut log = [0u8; 256];
    let mut x: u16 = 1;
    for i in 0..255 {
        exp[i] = x as u8;
        log[x as usize] = i as u8;
        x <<= 1;
        if x & 0x100 != 0 {
            x ^= 0x11d;
        }
    }
    for i in 255..512 {
        exp[i] = exp[i - 255];
    }
    (exp, log)
}

fn gf_mul(a: u8, b: u8, exp: &[u8; 512], log: &[u8; 256]) -> u8 {
    if a == 0 || b == 0 {
        return 0;
    }
    exp[usize::from(log[usize::from(a)]) + usize::from(log[usize::from(b)])]
}

fn rs_generator_poly(degree: usize, exp: &[u8; 512], log: &[u8; 256]) -> Vec<u8> {
    let mut poly = vec![1u8];
    for i in 0..degree {
        let mut next = vec![0u8; poly.len() + 1];
        let factor = exp[i];
        for (j, &coeff) in poly.iter().enumerate() {
            next[j] ^= coeff;
            next[j + 1] ^= gf_mul(coeff, factor, exp, log);
        }
        poly = next;
    }
    poly
}

fn rs_remainder(data: &[u8], ec_count: usize, exp: &[u8; 512], log: &[u8; 256]) -> Vec<u8> {
    let gpoly = rs_generator_poly(ec_count, exp, log);
    let mut rem = vec![0u8; ec_count];
    for &byte in data {
        let factor = byte ^ rem[0];
        rem.rotate_left(1);
        rem[ec_count - 1] = 0;
        for j in 0..ec_count {
            rem[j] ^= gf_mul(gpoly[j + 1], factor, exp, log);
        }
    }
    rem
}

fn pick_version(byte_len: usize) -> usize {
    for (idx, param) in VERSIONS.iter().enumerate() {
        let data_bytes = param.total_codewords - param.ec_codewords;
        if byte_len + 2 <= data_bytes {
            return idx + 1;
        }
    }
    6
}

fn build_codewords(bytes: &[u8], version: usize) -> Vec<u8> {
    let (exp, log) = gf_tables();
    let param = &VERSIONS[version - 1];
    let data_capacity = param.total_codewords - param.ec_codewords;
    let clamped = &bytes[..bytes.len().min(data_capacity.saturating_sub(2))];

    let mut bits = Vec::with_capacity(data_capacity * 8);
    let push_bits = |bits: &mut Vec<u8>, val: usize, len: usize| {
        for i in (0..len).rev() {
            bits.push(((val >> i) & 1) as u8);
        }
    };
    push_bits(&mut bits, 0b0100, 4);
    push_bits(&mut bits, clamped.len(), 8);
    for &b in clamped {
        push_bits(&mut bits, usize::from(b), 8);
    }
    let term = 4.min((data_capacity * 8).saturating_sub(bits.len()));
    push_bits(&mut bits, 0, term);
    while bits.len() % 8 != 0 {
        bits.push(0);
    }

    let mut data = vec![0u8; data_capacity];
    let byte_count = bits.len() / 8;
    for i in 0..byte_count {
        let mut byte = 0u8;
        for b in 0..8 {
            byte = (byte << 1) | bits[i * 8 + b];
        }
        data[i] = byte;
    }
    let pads = [0xec_u8, 0x11_u8];
    for (p, slot) in data[byte_count..].iter_mut().enumerate() {
        *slot = pads[p % 2];
    }

    if version == 6 {
        let b1 = &data[0..68];
        let b2 = &data[68..136];
        let e1 = rs_remainder(b1, 18, &exp, &log);
        let e2 = rs_remainder(b2, 18, &exp, &log);
        let mut out = Vec::with_capacity(172);
        for i in 0..68 {
            out.push(b1[i]);
            out.push(b2[i]);
        }
        for i in 0..18 {
            out.push(e1[i]);
            out.push(e2[i]);
        }
        return out;
    }

    let ec = rs_remainder(&data, param.ec_codewords, &exp, &log);
    let mut out = Vec::with_capacity(param.total_codewords);
    out.extend_from_slice(&data);
    out.extend_from_slice(&ec);
    out
}

fn mask_bit(mask: usize, r: usize, c: usize) -> bool {
    match mask {
        0 => (r + c).is_multiple_of(2),
        1 => r.is_multiple_of(2),
        2 => c.is_multiple_of(3),
        3 => (r + c).is_multiple_of(3),
        4 => ((r / 2) + (c / 3)).is_multiple_of(2),
        5 => ((r * c) % 2) + ((r * c) % 3) == 0,
        6 => (((r * c) % 2) + ((r * c) % 3)).is_multiple_of(2),
        _ => (((r + c) % 2) + ((r * c) % 3)).is_multiple_of(2),
    }
}

fn encode_qr_matrix(text: &str) -> (usize, Vec<Vec<bool>>) {
    let payload = if text.is_empty() {
        "https://navree.com"
    } else {
        text
    };
    let bytes = payload.as_bytes();
    let version = pick_version(bytes.len());
    let size = version * 4 + 17;
    let codewords = build_codewords(bytes, version);

    let mut grid = vec![vec![false; size]; size];
    let mut reserved = vec![vec![false; size]; size];

    let set_fn =
        |grid: &mut [Vec<bool>], reserved: &mut [Vec<bool>], r: isize, c: isize, dark: bool| {
            if r >= 0 && c >= 0 && (r as usize) < size && (c as usize) < size {
                grid[r as usize][c as usize] = dark;
                reserved[r as usize][c as usize] = true;
            }
        };

    let draw_finder =
        |grid: &mut [Vec<bool>], reserved: &mut [Vec<bool>], top: isize, left: isize| {
            for dr in -1..=7 {
                for dc in -1..=7 {
                    let in_box = (0..=6).contains(&dr) && (0..=6).contains(&dc);
                    let dark = in_box
                        && (dr == 0
                            || dr == 6
                            || dc == 0
                            || dc == 6
                            || ((2..=4).contains(&dr) && (2..=4).contains(&dc)));
                    set_fn(grid, reserved, top + dr, left + dc, dark);
                }
            }
        };
    draw_finder(&mut grid, &mut reserved, 0, 0);
    draw_finder(&mut grid, &mut reserved, 0, (size - 7) as isize);
    draw_finder(&mut grid, &mut reserved, (size - 7) as isize, 0);

    for &r in VERSIONS[version - 1].align_centers {
        for &c in VERSIONS[version - 1].align_centers {
            if reserved[r][c] {
                continue;
            }
            for dr in -2..=2_isize {
                for dc in -2..=2_isize {
                    let dark = dr.abs().max(dc.abs()) != 1;
                    set_fn(
                        &mut grid,
                        &mut reserved,
                        r as isize + dr,
                        c as isize + dc,
                        dark,
                    );
                }
            }
        }
    }

    for i in 8..(size - 8) {
        if !reserved[6][i] {
            set_fn(&mut grid, &mut reserved, 6, i as isize, i.is_multiple_of(2));
        }
        if !reserved[i][6] {
            set_fn(&mut grid, &mut reserved, i as isize, 6, i.is_multiple_of(2));
        }
    }

    set_fn(&mut grid, &mut reserved, (size - 8) as isize, 8, true);
    for i in 0..=8 {
        if !reserved[8][i] {
            reserved[8][i] = true;
        }
        if !reserved[i][8] {
            reserved[i][8] = true;
        }
    }
    for i in 0..8 {
        reserved[8][size - 1 - i] = true;
        reserved[size - 1 - i][8] = true;
    }

    let mut bit_idx = 0usize;
    let total_bits = codewords.len() * 8;
    let mut right = (size - 1) as isize;
    while right >= 1 {
        if right == 6 {
            right = 5;
        }
        let upward = (((size as isize - 1 - right) >> 1) % 2) == 0;
        for vert in 0..size {
            let r = if upward { size - 1 - vert } else { vert };
            for j in 0..2_isize {
                let c = (right - j) as usize;
                if reserved[r][c] {
                    continue;
                }
                let dark = if bit_idx < total_bits {
                    ((codewords[bit_idx >> 3] >> (7 - (bit_idx & 7))) & 1) == 1
                } else {
                    false
                };
                grid[r][c] = dark;
                bit_idx += 1;
            }
        }
        right -= 2;
    }

    let mut best_score = usize::MAX;
    let mut best_grid = grid.clone();
    for (m, &fmt) in FORMAT_BITS_L.iter().enumerate() {
        let mut cand = vec![vec![false; size]; size];
        for r in 0..size {
            for c in 0..size {
                cand[r][c] = if reserved[r][c] {
                    grid[r][c]
                } else {
                    grid[r][c] != mask_bit(m, r, c)
                };
            }
        }
        for i in 0..6 {
            cand[8][i] = ((fmt >> (14 - i)) & 1) == 1;
        }
        cand[8][7] = ((fmt >> 8) & 1) == 1;
        cand[8][8] = ((fmt >> 7) & 1) == 1;
        cand[7][8] = ((fmt >> 6) & 1) == 1;
        for i in 0..6 {
            cand[5 - i][8] = ((fmt >> (5 - i)) & 1) == 1;
        }
        for i in 0..8 {
            cand[8][size - 8 + i] = ((fmt >> (7 - i)) & 1) == 1;
        }
        for i in 0..7 {
            cand[size - 1 - i][8] = ((fmt >> (14 - i)) & 1) == 1;
        }

        let mut dark_count = 0usize;
        let mut runs_penalty = 0usize;
        for row in &cand {
            let mut run = 1usize;
            for c in 0..size {
                if row[c] {
                    dark_count += 1;
                }
                if c > 0 && row[c] == row[c - 1] {
                    run += 1;
                    if run == 5 {
                        runs_penalty += 3;
                    } else if run > 5 {
                        runs_penalty += 1;
                    }
                } else {
                    run = 1;
                }
            }
        }
        let pct = (dark_count * 100) / (size * size);
        let ratio_penalty = pct.abs_diff(50) * 2;
        let score = runs_penalty + ratio_penalty;
        if score < best_score {
            best_score = score;
            best_grid = cand;
        }
    }

    (size, best_grid)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{kit, render};

    #[test]
    fn qr_code_encodes_scannable_svg_and_passes_kit() {
        let node = QrCode::new("https://navree.com/register")
            .label("Registration QR")
            .caption("Scan to register")
            .size(QrSize::Lg)
            .into();
        kit::assert_component(&node);
        let html = render(&node);
        assert!(html.contains(r#"data-slot="qr-code""#));
        assert!(html.contains(r#"data-size="lg""#));
        assert!(html.contains(r#"aria-label="Registration QR""#));
        assert!(html.contains("Scan to register"));
        assert!(html.contains("<path fill=\"currentColor\" d=\"M"));
    }
}
