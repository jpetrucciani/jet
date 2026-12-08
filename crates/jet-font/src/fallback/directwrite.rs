//! Fallback from the installed fonts through DirectWrite. A short list of
//! Windows' own coverage fonts is tried first so common scripts land on the
//! fonts Windows Terminal would pick; anything else scans every family.

use std::collections::HashMap;
use std::ffi::c_void;
use std::sync::Arc;

use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FACTORY_TYPE_SHARED, DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_ITALIC,
    DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_WEIGHT_BOLD, DWRITE_FONT_WEIGHT_NORMAL,
    DWriteCreateFactory, IDWriteFactory, IDWriteFont, IDWriteFontCollection, IDWriteFontFile,
    IDWriteLocalFontFileLoader,
};
use windows::core::{HSTRING, Interface};

use crate::fallback::{Fallback, FontFile};

/// Tried first for emoji; Segoe UI Symbol would otherwise answer with a
/// monochrome version.
const EMOJI: &str = "Segoe UI Emoji";

/// Tried before the full scan, in order.
const PREFERRED: &[&str] = &[
    "Segoe UI Symbol",
    "Segoe UI Emoji",
    "Microsoft YaHei",
    "Yu Gothic",
    "Malgun Gothic",
    "Microsoft JhengHei",
    "Nirmala UI",
    "Segoe UI",
    "Segoe UI Historic",
    "Cambria Math",
];

pub struct SystemFonts {
    collection: IDWriteFontCollection,
    /// Pre-resolved index for `EMOJI`, if installed.
    emoji_family: Option<u32>,
    /// Pre-resolved indices for `PREFERRED`, in priority order.
    preferred: Vec<u32>,
    /// Cached `IDWriteFontFamily` COM objects by family index.
    families: Vec<Option<windows::Win32::Graphics::DirectWrite::IDWriteFontFamily>>,
    /// Bytes per file path, shared by faces of one collection file.
    files: HashMap<String, Arc<Vec<u8>>>,
}

impl SystemFonts {
    pub fn new() -> windows::core::Result<Self> {
        let factory: IDWriteFactory = unsafe { DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)? };
        let mut collection = None;
        unsafe { factory.GetSystemFontCollection(&mut collection, false)? };
        let collection = collection.ok_or_else(windows::core::Error::empty)?;
        let count = unsafe { collection.GetFontFamilyCount() } as usize;
        let mut system = Self {
            collection,
            emoji_family: None,
            preferred: Vec::with_capacity(PREFERRED.len()),
            families: vec![None; count],
            files: HashMap::new(),
        };
        system.emoji_family = system.family_index(EMOJI);
        for name in PREFERRED {
            if let Some(index) = system.family_index(name) {
                system.preferred.push(index);
            }
        }
        Ok(system)
    }

    fn matching(&mut self, family: u32, bold: bool, italic: bool) -> Option<IDWriteFont> {
        let idx = family as usize;
        let slot = self.families.get_mut(idx)?;
        if slot.is_none() {
            *slot = unsafe { self.collection.GetFontFamily(family) }.ok();
        }
        let family = slot.as_ref()?;
        let weight = if bold {
            DWRITE_FONT_WEIGHT_BOLD
        } else {
            DWRITE_FONT_WEIGHT_NORMAL
        };
        let style = if italic {
            DWRITE_FONT_STYLE_ITALIC
        } else {
            DWRITE_FONT_STYLE_NORMAL
        };
        unsafe { family.GetFirstMatchingFont(weight, DWRITE_FONT_STRETCH_NORMAL, style) }.ok()
    }

    fn family_index(&self, name: &str) -> Option<u32> {
        let (mut index, mut exists) = (0, false.into());
        unsafe {
            self.collection
                .FindFamilyName(&HSTRING::from(name), &mut index, &mut exists)
        }
        .ok()?;
        exists.as_bool().then_some(index)
    }

    pub fn family(&mut self, name: &str) -> Option<[FontFile; 4]> {
        let family = self.family_index(name)?;
        let mut face = |bold, italic| {
            let font = self.matching(family, bold, italic)?;
            self.load(&font)
        };
        Some([
            face(false, false)?,
            face(true, false)?,
            face(false, true)?,
            face(true, true)?,
        ])
    }

    /// The font's file on disk, read once per path.
    fn load(&mut self, font: &IDWriteFont) -> Option<FontFile> {
        let face = unsafe { font.CreateFontFace() }.ok()?;
        let mut count = 1;
        let mut files: [Option<IDWriteFontFile>; 1] = [None];
        unsafe { face.GetFiles(&mut count, Some(files.as_mut_ptr())) }.ok()?;
        let [Some(file)] = files else { return None };
        let path = local_path(&file)?;
        let index = unsafe { face.GetIndex() };
        let bytes = match self.files.get(&path) {
            Some(bytes) => Arc::clone(bytes),
            None => {
                let bytes = Arc::new(std::fs::read(&path).ok()?);
                self.files.insert(path.clone(), Arc::clone(&bytes));
                bytes
            }
        };
        Some(FontFile {
            bytes,
            index,
            id: format!("{path}#{index}"),
        })
    }
}

impl Fallback for SystemFonts {
    fn find(&mut self, c: char, bold: bool, italic: bool, emoji: bool) -> Option<FontFile> {
        let code = u32::from(c);
        let has =
            |font: &IDWriteFont| unsafe { font.HasCharacter(code) }.is_ok_and(|has| has.as_bool());
        if emoji
            && let Some(family) = self.emoji_family
            && let Some(font) = self.matching(family, bold, italic).filter(has)
            && let Some(file) = self.load(&font).filter(|file| file.has_char(c))
        {
            return Some(file);
        }
        let preferred_len = self.preferred.len();
        for i in 0..preferred_len {
            let family = self.preferred[i];
            if let Some(font) = self.matching(family, bold, italic).filter(has)
                && let Some(file) = self.load(&font).filter(|file| file.has_char(c))
            {
                return Some(file);
            }
        }
        let total = self.families.len() as u32;
        for family in 0..total {
            if self.preferred.contains(&family) {
                continue;
            }
            if let Some(font) = self.matching(family, bold, italic).filter(has)
                && let Some(file) = self.load(&font).filter(|file| file.has_char(c))
            {
                return Some(file);
            }
        }
        None
    }
}

/// Path of a font file that lives on local disk (all installed fonts do).
fn local_path(file: &IDWriteFontFile) -> Option<String> {
    let mut key: *mut c_void = std::ptr::null_mut();
    let mut key_size = 0;
    unsafe { file.GetReferenceKey(&mut key, &mut key_size) }.ok()?;
    let loader: IDWriteLocalFontFileLoader = unsafe { file.GetLoader() }.ok()?.cast().ok()?;
    let len = unsafe { loader.GetFilePathLengthFromKey(key, key_size) }.ok()?;
    let mut path = vec![0u16; len as usize + 1];
    unsafe { loader.GetFilePathFromKey(key, key_size, &mut path) }.ok()?;
    path.truncate(len as usize);
    Some(String::from_utf16_lossy(&path))
}
