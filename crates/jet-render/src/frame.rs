//! Turn a snapshot into GPU instance lists. Pure CPU work, no wgpu.
//!
//! Rows are built once and reused while their [`Line`] is unchanged:
//! snapshots share unchanged lines by `Arc`, so pointer equality says a row
//! needs no work. Typing rebuilds a row or two, not the screen.

use std::sync::Arc;

use bytemuck::{Pod, Zeroable};
use jet_core::{CellFlags, Colors, CursorShape, Line, Rgb, Snapshot, Underline, Width};
use jet_font::{AsciiGlyph, CellMetrics, Decoration, Face, FontId, Fonts, ShapedGlyph};

/// A filled rectangle, in pixels from the target's top-left.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
pub struct Quad {
    pub pos: [f32; 2],
    pub size: [f32; 2],
    pub color: [f32; 4],
}

impl Quad {
    pub(crate) fn pack(self) -> QuadInstance {
        QuadInstance {
            pos: self.pos,
            size: self.size,
            color: pack_rgba(self.color),
        }
    }
}

/// Compact GPU quad instance: 20 bytes instead of 32.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
pub(crate) struct QuadInstance {
    pub pos: [f32; 2],
    pub size: [f32; 2],
    pub color: [u8; 4],
}

/// Compact GPU monochrome glyph instance: 16 bytes instead of 48.
/// Pixel position is integer-rounded and glyph size equals atlas pixel size.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Pod, Zeroable)]
pub(crate) struct TextGlyphInstance {
    pub pos: [i16; 2],
    pub size: [u16; 2],
    pub atlas_pos: [u16; 2],
    pub color: [u8; 4],
}

/// GPU color-glyph / picture instance with arbitrary UV coordinates: 36 bytes.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
pub(crate) struct GlyphInstance {
    pub pos: [f32; 2],
    pub size: [f32; 2],
    pub uv_pos: [f32; 2],
    pub uv_size: [f32; 2],
    pub color: [u8; 4],
}

/// Instances in draw order: `under` rects, glyphs, color glyphs, `over`
/// rects.
#[derive(Default)]
struct Instances {
    under: Vec<QuadInstance>,
    glyphs: Vec<TextGlyphInstance>,
    color_glyphs: Vec<GlyphInstance>,
    over: Vec<QuadInstance>,
}

impl Instances {
    fn clear(&mut self) {
        self.under.clear();
        self.glyphs.clear();
        self.color_glyphs.clear();
        self.over.clear();
    }

    fn extend(&mut self, other: &Self) {
        self.under.extend_from_slice(&other.under);
        self.glyphs.extend_from_slice(&other.glyphs);
        self.color_glyphs.extend_from_slice(&other.color_glyphs);
        self.over.extend_from_slice(&other.over);
    }
}

/// One row's instances and what they were built from.
#[derive(Default)]
struct Row {
    line: Option<Arc<Line>>,
    /// Column of a block cursor drawn into this row's colors.
    block_cursor: Option<usize>,
    instances: Instances,
}

/// Everything rows depend on besides their line; a change rebuilds all rows.
#[derive(Clone, Copy, PartialEq)]
struct RowKey {
    metrics: CellMetrics,
    colors: Colors,
    selection: Selection,
    origin: [u32; 2],
}

/// How selected cells are drawn: unset colors tint the cell's background
/// and keep its text color.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Selection {
    pub background: Option<Rgb>,
    pub foreground: Option<Rgb>,
}

/// Instances for one frame. Public only so `jet-replay --bench` can time
/// building one without a GPU.
#[derive(Default)]
pub struct Frame {
    pub(crate) clear: [f32; 4],
    out: Instances,
    rows: Vec<Row>,
    key: Option<RowKey>,
    run_text: String,
    run_cols: Vec<(u32, u16)>,
    shaped: Vec<ShapedGlyph>,
    /// Per-cell colors of the row being built.
    colors: Vec<CellColors>,
    pub selection: Selection,
}

/// Final colors of one cell after inverse, selection and a block cursor.
#[derive(Clone, Copy)]
struct CellColors {
    fg: [u8; 4],
    /// `None` leaves the default background showing.
    bg: Option<[u8; 4]>,
}

/// The cell's text if it is exactly one character.
fn single_char(text: &str) -> Option<char> {
    let mut chars = text.chars();
    chars.next().filter(|_| chars.next().is_none())
}

/// Selection tint, blended over each selected cell's background so text
/// keeps its own color.
const SELECTION: [f32; 3] = [0.30, 0.45, 0.95];
const SELECTION_ALPHA: f32 = 0.38;

fn mix_u8(base: [u8; 4], tint: [f32; 3], t: f32) -> [u8; 4] {
    let blend = |c: u8, target: f32| {
        let base = f32::from(c) / 255.0;
        ((base + (target - base) * t).clamp(0.0, 1.0) * 255.0).round() as u8
    };
    [
        blend(base[0], tint[0]),
        blend(base[1], tint[1]),
        blend(base[2], tint[2]),
        base[3],
    ]
}

fn rgba(c: Rgb, alpha: f32) -> [f32; 4] {
    [
        f32::from(c.r) / 255.0,
        f32::from(c.g) / 255.0,
        f32::from(c.b) / 255.0,
        alpha,
    ]
}

pub(crate) fn pack_rgba(c: [f32; 4]) -> [u8; 4] {
    c.map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8)
}

fn pack_rgb(c: Rgb, alpha: u8) -> [u8; 4] {
    [c.r, c.g, c.b, alpha]
}

fn pack_i16(v: f32) -> i16 {
    v.round().clamp(f32::from(i16::MIN), f32::from(i16::MAX)) as i16
}

fn pack_u16(v: u32) -> u16 {
    u16::try_from(v).unwrap_or(u16::MAX)
}

/// Horizontal run of contiguous same-color quads on a fixed Y band.
struct QuadRun {
    start: f32,
    width: f32,
    color: [u8; 4],
}

impl QuadRun {
    fn push(
        run: &mut Option<Self>,
        left: f32,
        width: f32,
        y: f32,
        height: f32,
        color: [u8; 4],
        out: &mut Vec<QuadInstance>,
    ) {
        if let Some(active) = run
            && active.color == color
            && (active.start + active.width - left).abs() < 0.01
        {
            active.width += width;
            return;
        }
        Self::flush(run, y, height, out);
        *run = Some(Self {
            start: left,
            width,
            color,
        });
    }

    fn flush(run: &mut Option<Self>, y: f32, height: f32, out: &mut Vec<QuadInstance>) {
        if let Some(active) = run.take() {
            out.push(QuadInstance {
                pos: [active.start, y],
                size: [active.width, height],
                color: active.color,
            });
        }
    }
}

/// What the helpers building one row share.
struct RowCtx<'a> {
    snap: &'a Snapshot,
    line: &'a Line,
    top: f32,
    left: f32,
    m: CellMetrics,
    block_cursor: Option<usize>,
    selection: Selection,
}

impl Frame {
    /// Rects plus glyphs in the frame.
    pub fn instances(&self) -> usize {
        let out = &self.out;
        out.under.len() + out.glyphs.len() + out.color_glyphs.len() + out.over.len()
    }

    pub(crate) fn under(&self) -> &[QuadInstance] {
        &self.out.under
    }

    pub(crate) fn glyphs(&self) -> &[TextGlyphInstance] {
        &self.out.glyphs
    }

    pub(crate) fn color_glyphs(&self) -> &[GlyphInstance] {
        &self.out.color_glyphs
    }

    pub(crate) fn over(&self) -> &[QuadInstance] {
        &self.out.over
    }

    /// Instances for `snap` with its first cell's top-left at `origin`.
    pub fn build(&mut self, snap: &Snapshot, fonts: &mut Fonts, origin: [u32; 2]) {
        let m = fonts.metrics();
        self.clear = rgba(snap.colors.background, 1.0);
        let key = RowKey {
            metrics: m,
            colors: snap.colors,
            selection: self.selection,
            origin,
        };
        if self.key != Some(key) {
            self.key = Some(key);
            self.rows.clear();
        }
        self.rows.resize_with(snap.lines.len(), Row::default);

        let block = snap
            .cursor
            .filter(|c| c.shape == CursorShape::Block)
            .map(|c| (usize::from(c.y), usize::from(c.x)));
        self.out.clear();
        for (y, line) in snap.lines.iter().enumerate() {
            let block_cursor = block.filter(|&(row, _)| row == y).map(|(_, x)| x);
            let Some(row) = self.rows.get_mut(y) else {
                continue;
            };
            let fresh = row.line.as_ref().is_some_and(|l| Arc::ptr_eq(l, line))
                && row.block_cursor == block_cursor;
            if !fresh {
                let mut instances = std::mem::take(&mut row.instances);
                instances.clear();
                let ctx = RowCtx {
                    snap,
                    line,
                    top: (origin[1] + y as u32 * m.height) as f32,
                    left: origin[0] as f32,
                    m,
                    block_cursor,
                    selection: self.selection,
                };
                self.build_row(&ctx, fonts, &mut instances);
                if let Some(row) = self.rows.get_mut(y) {
                    *row = Row {
                        line: Some(Arc::clone(line)),
                        block_cursor,
                        instances,
                    };
                }
            }
            if let Some(row) = self.rows.get(y) {
                self.out.extend(&row.instances);
            }
        }
        self.cursor(snap, origin, m);
    }

    fn build_row(&mut self, ctx: &RowCtx<'_>, fonts: &mut Fonts, out: &mut Instances) {
        let (snap, line, m) = (ctx.snap, ctx.line, ctx.m);
        let cw = m.width as f32;
        let ch = m.height as f32;
        let default_fg = pack_rgb(snap.colors.foreground, 255);
        let mut colors = std::mem::take(&mut self.colors);
        colors.clear();
        colors.reserve(line.cells.len());
        let mut has_decor = false;
        let mut last_text = 0usize;
        for (x, cell) in line.cells.iter().enumerate() {
            if cell.has_text() {
                last_text = x + 1;
            }
            if cell.flags == CellFlags::default()
                && cell.bg.is_none()
                && ctx.block_cursor != Some(x)
            {
                if cell.underline != Underline::None {
                    has_decor = true;
                }
                colors.push(CellColors {
                    fg: cell.fg.map_or(default_fg, |c| pack_rgb(c, 255)),
                    bg: None,
                });
                continue;
            }
            let fg = cell.fg.unwrap_or(snap.colors.foreground);
            let inverse = cell.flags.contains(CellFlags::INVERSE);
            let (mut fg, mut bg) = if inverse {
                (cell.bg.unwrap_or(snap.colors.background), Some(fg))
            } else {
                (fg, cell.bg)
            };
            if ctx.block_cursor == Some(x) {
                let cursor = snap.colors.cursor.unwrap_or(snap.colors.foreground);
                fg = bg.unwrap_or(snap.colors.background);
                bg = Some(cursor);
            }
            let alpha = if cell.flags.contains(CellFlags::FAINT) {
                128
            } else {
                255
            };
            let mut bg = bg.map(|c| pack_rgb(c, 255));
            if cell.flags.contains(CellFlags::SELECTED) {
                let under = bg.unwrap_or_else(|| pack_rgb(snap.colors.background, 255));
                bg = Some(match ctx.selection.background {
                    Some(c) => pack_rgb(c, 255),
                    None => mix_u8(under, SELECTION, SELECTION_ALPHA),
                });
                fg = ctx.selection.foreground.unwrap_or(fg);
            }
            if bg.is_some()
                || cell.underline != Underline::None
                || cell.flags.contains(CellFlags::STRIKETHROUGH)
            {
                has_decor = true;
            }
            colors.push(CellColors {
                fg: pack_rgb(fg, alpha),
                bg,
            });
        }

        if has_decor {
            let thick = m.underline_thickness as f32;
            let underline_y = ctx.top + m.underline_y as f32;
            let double_y = ctx.top + (m.underline_y + 2 * m.underline_thickness) as f32;
            let strike_y = ctx.top + m.strikeout_y as f32;
            let mut bg_run: Option<QuadRun> = None;
            let mut underline_run: Option<QuadRun> = None;
            let mut double_run: Option<QuadRun> = None;
            let mut strike_run: Option<QuadRun> = None;

            for (x, (cell, color)) in line.cells.iter().zip(&colors).enumerate() {
                // A wide cell's spacer is covered by the cell itself.
                if cell.width == Width::Spacer {
                    continue;
                }
                let left = ctx.left + x as f32 * cw;
                let span = if cell.width == Width::Wide { 2.0 } else { 1.0 };
                let width = cw * span;
                if let Some(bg) = color.bg {
                    QuadRun::push(&mut bg_run, left, width, ctx.top, ch, bg, &mut out.under);
                } else {
                    QuadRun::flush(&mut bg_run, ctx.top, ch, &mut out.under);
                }
                let underline = cell
                    .underline_color
                    .map_or(color.fg, |c| pack_rgb(c, color.fg[3]));
                let decoration = match cell.underline {
                    Underline::None => {
                        QuadRun::flush(&mut underline_run, underline_y, thick, &mut out.over);
                        QuadRun::flush(&mut double_run, double_y, thick, &mut out.over);
                        None
                    }
                    Underline::Single => {
                        QuadRun::push(
                            &mut underline_run,
                            left,
                            width,
                            underline_y,
                            thick,
                            underline,
                            &mut out.over,
                        );
                        QuadRun::flush(&mut double_run, double_y, thick, &mut out.over);
                        None
                    }
                    Underline::Double => {
                        QuadRun::push(
                            &mut underline_run,
                            left,
                            width,
                            underline_y,
                            thick,
                            underline,
                            &mut out.over,
                        );
                        QuadRun::push(
                            &mut double_run,
                            left,
                            width,
                            double_y,
                            thick,
                            underline,
                            &mut out.over,
                        );
                        None
                    }
                    Underline::Curly => {
                        QuadRun::flush(&mut underline_run, underline_y, thick, &mut out.over);
                        QuadRun::flush(&mut double_run, double_y, thick, &mut out.over);
                        Some(Decoration::Curly)
                    }
                    Underline::Dotted => {
                        QuadRun::flush(&mut underline_run, underline_y, thick, &mut out.over);
                        QuadRun::flush(&mut double_run, double_y, thick, &mut out.over);
                        Some(Decoration::Dotted)
                    }
                    Underline::Dashed => {
                        QuadRun::flush(&mut underline_run, underline_y, thick, &mut out.over);
                        QuadRun::flush(&mut double_run, double_y, thick, &mut out.over);
                        Some(Decoration::Dashed)
                    }
                };
                // Cell-sized sprites that tile; one per cell a wide one covers.
                if let Some(slot) = decoration.and_then(|d| fonts.decoration(d)) {
                    for i in 0..span as u32 {
                        out.glyphs.push(TextGlyphInstance {
                            pos: [pack_i16(left + (i * m.width) as f32), pack_i16(ctx.top)],
                            size: [pack_u16(slot.width), pack_u16(slot.height)],
                            atlas_pos: [pack_u16(slot.atlas_x), pack_u16(slot.atlas_y)],
                            color: underline,
                        });
                    }
                }
                if cell.flags.contains(CellFlags::STRIKETHROUGH) {
                    QuadRun::push(
                        &mut strike_run,
                        left,
                        width,
                        strike_y,
                        thick,
                        color.fg,
                        &mut out.over,
                    );
                } else {
                    QuadRun::flush(&mut strike_run, strike_y, thick, &mut out.over);
                }
            }
            QuadRun::flush(&mut bg_run, ctx.top, ch, &mut out.under);
            QuadRun::flush(&mut underline_run, underline_y, thick, &mut out.over);
            QuadRun::flush(&mut double_run, double_y, thick, &mut out.over);
            QuadRun::flush(&mut strike_run, strike_y, thick, &mut out.over);
        }

        if last_text == 0 {
            self.colors = colors;
            return;
        }

        // Shape runs of same-font cells and pin each cluster to its column.
        // Never-written cells draw nothing, so they end a run instead of
        // being shaped as spaces.
        let mut run_font = None;
        self.run_text.clear();
        self.run_cols.clear();
        for (x, cell) in line.cells.iter().take(last_text).enumerate() {
            if cell.width == Width::Spacer {
                continue;
            }
            if !cell.has_text() {
                if run_font.is_some() {
                    self.flush_run(run_font, ctx, &colors, fonts, out);
                    run_font = None;
                }
                continue;
            }
            let text = line.cell_text(x);
            // All box/block/braille/Powerline sprites are multi-byte UTF-8.
            if text.len() > 1
                && let Some(slot) = single_char(text)
                    .filter(|&c| jet_font::is_sprite(c))
                    .and_then(|c| fonts.sprite(c))
            {
                self.flush_run(run_font, ctx, &colors, fonts, out);
                run_font = None;
                if let Some(color) = colors.get(x)
                    && !cell.flags.contains(CellFlags::INVISIBLE)
                {
                    out.glyphs.push(TextGlyphInstance {
                        pos: [
                            pack_i16(ctx.left + (x as u32 * m.width) as f32),
                            pack_i16(ctx.top),
                        ],
                        size: [pack_u16(slot.width), pack_u16(slot.height)],
                        atlas_pos: [pack_u16(slot.atlas_x), pack_u16(slot.atlas_y)],
                        color: color.fg,
                    });
                }
                continue;
            }
            let face = Face::new(
                cell.flags.contains(CellFlags::BOLD),
                cell.flags.contains(CellFlags::ITALIC),
            );
            // The first character picks the font; combining marks follow it.
            let font = fonts.font_for(face, text);
            if font.is_none() || run_font.is_some_and(|f| Some(f) != font) {
                self.flush_run(run_font, ctx, &colors, fonts, out);
                run_font = None;
            }
            if font.is_none() {
                continue;
            }
            run_font = font;
            let start = u32::try_from(self.run_text.len()).unwrap_or(u32::MAX);
            self.run_cols
                .push((start, u16::try_from(x).unwrap_or(u16::MAX)));
            self.run_text.push_str(text);
        }
        self.flush_run(run_font, ctx, &colors, fonts, out);
        self.colors = colors;
    }

    fn flush_run(
        &mut self,
        font: Option<FontId>,
        ctx: &RowCtx<'_>,
        colors: &[CellColors],
        fonts: &mut Fonts,
        out: &mut Instances,
    ) {
        let Some(font) = font else { return };
        let m = ctx.m;
        let color_atlas = fonts.color_atlas().size() as f32;
        // 1:1 pure-ASCII run in a primary monospace face: bypass `shaped` and
        // glyph HashMap lookups for plain words, and index `run_cols` directly
        // without searching.
        if font.is_primary() && self.run_text.len() == self.run_cols.len() {
            let run_text = std::mem::take(&mut self.run_text);
            let bytes = run_text.as_bytes();
            let base_y = ctx.top + m.baseline as f32;
            let glyphs_before = out.glyphs.len();
            let color_before = out.color_glyphs.len();
            let mut i = 0;
            let mut fast_ok = true;
            while i < bytes.len() {
                if bytes[i] == b' ' {
                    i += 1;
                    continue;
                }
                let start = i;
                let mut has_trigger = false;
                while i < bytes.len() && bytes[i] != b' ' {
                    if jet_font::is_ligature_ascii(bytes[i]) {
                        has_trigger = true;
                    }
                    i += 1;
                }
                if !has_trigger {
                    for (offset, &b) in bytes[start..i].iter().enumerate() {
                        let col = usize::from(self.run_cols[start + offset].1);
                        let Some(cell) = ctx.line.cells.get(col) else {
                            continue;
                        };
                        let (Some(color), false) =
                            (colors.get(col), cell.flags.contains(CellFlags::INVISIBLE))
                        else {
                            continue;
                        };
                        let slot = match fonts.ascii_glyph(font, b) {
                            AsciiGlyph::Drawn(slot) => slot,
                            AsciiGlyph::Blank => continue,
                            AsciiGlyph::Fallback => {
                                fast_ok = false;
                                break;
                            }
                        };
                        let x = ctx.left + (col as u32 * m.width) as f32 + slot.left as f32;
                        let y = base_y - slot.top as f32;
                        if slot.color {
                            out.color_glyphs.push(GlyphInstance {
                                pos: [x.round(), y.round()],
                                size: [slot.width as f32, slot.height as f32],
                                uv_pos: [
                                    slot.atlas_x as f32 / color_atlas,
                                    slot.atlas_y as f32 / color_atlas,
                                ],
                                uv_size: [
                                    slot.width as f32 / color_atlas,
                                    slot.height as f32 / color_atlas,
                                ],
                                color: [255, 255, 255, color.fg[3]],
                            });
                        } else {
                            out.glyphs.push(TextGlyphInstance {
                                pos: [pack_i16(x), pack_i16(y)],
                                size: [pack_u16(slot.width), pack_u16(slot.height)],
                                atlas_pos: [pack_u16(slot.atlas_x), pack_u16(slot.atlas_y)],
                                color: color.fg,
                            });
                        }
                    }
                    if !fast_ok {
                        break;
                    }
                } else if let Some(word) = run_text.get(start..i) {
                    fonts.shape(font, word, &mut self.shaped);
                    for g in &self.shaped {
                        let Some(&(_, col)) = self.run_cols.get(start + g.cluster as usize) else {
                            continue;
                        };
                        let col = usize::from(col);
                        let Some(cell) = ctx.line.cells.get(col) else {
                            continue;
                        };
                        let (Some(color), false) =
                            (colors.get(col), cell.flags.contains(CellFlags::INVISIBLE))
                        else {
                            continue;
                        };
                        let Some(slot) = fonts.glyph(font, g.glyph_id, 1) else {
                            continue;
                        };
                        let x = ctx.left + (col as u32 * m.width) as f32 + g.x + slot.left as f32;
                        let y = base_y - g.y - slot.top as f32;
                        if slot.color {
                            out.color_glyphs.push(GlyphInstance {
                                pos: [x.round(), y.round()],
                                size: [slot.width as f32, slot.height as f32],
                                uv_pos: [
                                    slot.atlas_x as f32 / color_atlas,
                                    slot.atlas_y as f32 / color_atlas,
                                ],
                                uv_size: [
                                    slot.width as f32 / color_atlas,
                                    slot.height as f32 / color_atlas,
                                ],
                                color: [255, 255, 255, color.fg[3]],
                            });
                        } else {
                            out.glyphs.push(TextGlyphInstance {
                                pos: [pack_i16(x), pack_i16(y)],
                                size: [pack_u16(slot.width), pack_u16(slot.height)],
                                atlas_pos: [pack_u16(slot.atlas_x), pack_u16(slot.atlas_y)],
                                color: color.fg,
                            });
                        }
                    }
                }
            }
            self.run_text = run_text;
            if fast_ok {
                self.run_text.clear();
                self.run_cols.clear();
                return;
            }
            out.glyphs.truncate(glyphs_before);
            out.color_glyphs.truncate(color_before);
        }
        fonts.shape(font, &self.run_text, &mut self.shaped);
        let mut run_idx = 0usize;
        for g in &self.shaped {
            // Clusters advance monotonically left-to-right; walk `run_cols`
            // linearly instead of binary-searching per glyph.
            while run_idx + 1 < self.run_cols.len() && self.run_cols[run_idx + 1].0 <= g.cluster {
                run_idx += 1;
            }
            let Some(&(_, col)) = self.run_cols.get(run_idx) else {
                continue;
            };
            let col = usize::from(col);
            let Some(cell) = ctx.line.cells.get(col) else {
                continue;
            };
            let (Some(color), false) = (colors.get(col), cell.flags.contains(CellFlags::INVISIBLE))
            else {
                continue;
            };
            let cells = if cell.width == Width::Wide { 2 } else { 1 };
            let Some(slot) = fonts.glyph(font, g.glyph_id, cells) else {
                continue;
            };
            let x = ctx.left + (col as u32 * m.width) as f32 + g.x + slot.left as f32;
            let y = ctx.top + m.baseline as f32 - g.y - slot.top as f32;
            // Color glyphs keep their own colors; only faint's alpha applies.
            if slot.color {
                out.color_glyphs.push(GlyphInstance {
                    pos: [x.round(), y.round()],
                    size: [slot.width as f32, slot.height as f32],
                    uv_pos: [
                        slot.atlas_x as f32 / color_atlas,
                        slot.atlas_y as f32 / color_atlas,
                    ],
                    uv_size: [
                        slot.width as f32 / color_atlas,
                        slot.height as f32 / color_atlas,
                    ],
                    color: [255, 255, 255, color.fg[3]],
                });
            } else {
                out.glyphs.push(TextGlyphInstance {
                    pos: [pack_i16(x), pack_i16(y)],
                    size: [pack_u16(slot.width), pack_u16(slot.height)],
                    atlas_pos: [pack_u16(slot.atlas_x), pack_u16(slot.atlas_y)],
                    color: color.fg,
                });
            }
        }
        self.run_text.clear();
        self.run_cols.clear();
    }

    fn cursor(&mut self, snap: &Snapshot, origin: [u32; 2], m: CellMetrics) {
        let Some(cursor) = snap.cursor else { return };
        let left = origin[0] as f32 + f32::from(cursor.x) * m.width as f32;
        let top = origin[1] as f32 + f32::from(cursor.y) * m.height as f32;
        let wide = snap
            .lines
            .get(usize::from(cursor.y))
            .and_then(|l| l.cells.get(usize::from(cursor.x)))
            .is_some_and(|c| c.width == Width::Wide);
        let (w, h) = (
            m.width as f32 * if wide { 2.0 } else { 1.0 },
            m.height as f32,
        );
        let t = m.underline_thickness.max(1) as f32;
        let color = pack_rgb(snap.colors.cursor.unwrap_or(snap.colors.foreground), 255);
        let mut rect = |x: f32, y: f32, w: f32, h: f32| {
            self.out.over.push(QuadInstance {
                pos: [x, y],
                size: [w, h],
                color,
            });
        };
        match cursor.shape {
            // Drawn under the glyph as the cell background.
            CursorShape::Block => {}
            CursorShape::Bar => rect(left, top, t, h),
            CursorShape::Underline => rect(left, top + h - t, w, t),
            CursorShape::BlockHollow => {
                rect(left, top, w, t);
                rect(left, top + h - t, w, t);
                rect(left, top, t, h);
                rect(left + w - t, top, t, h);
            }
        }
    }
}
