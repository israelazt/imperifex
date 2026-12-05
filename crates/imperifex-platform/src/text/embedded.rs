//! The fonts the program carries, loaded from memory as a collection only this
//! program sees: they are never installed. See `tools/subset_fonts.py`.

use windows::core::{IUnknown, Interface};
use windows::Win32::Graphics::DirectWrite::{
    IDWriteFactory2, IDWriteFactory5, IDWriteFontCollection, IDWriteInMemoryFontFileLoader,
};

use super::failed;

/// The name of the family of the interface's words. Windows groups the files of
/// Saira Condensed under it, as its condensed width.
pub const WORDS: &str = "Saira";
/// That of its icons.
pub const ICONS: &str = "lucide";

const FILES: [&[u8]; 7] = [
    include_bytes!("../../../../assets/fonts/SairaCondensed-Medium.ttf"),
    include_bytes!("../../../../assets/fonts/SairaCondensed-SemiBold.ttf"),
    include_bytes!("../../../../assets/fonts/SairaCondensed-Bold.ttf"),
    include_bytes!("../../../../assets/fonts/SairaCondensed-ExtraBold.ttf"),
    include_bytes!("../../../../assets/fonts/IosevkaCharonMono-Regular.ttf"),
    include_bytes!("../../../../assets/fonts/IosevkaCharonMono-Bold.ttf"),
    include_bytes!("../../../../assets/fonts/lucide.ttf"),
];

/// The collection, and the loader its files are read with, which is taken back
/// from the factory when this goes.
pub struct Embedded {
    pub collection: IDWriteFontCollection,
    factory: IDWriteFactory5,
    loader: IDWriteInMemoryFontFileLoader,
}

impl Embedded {
    pub fn load(factory: &IDWriteFactory2) -> Result<Self, String> {
        let factory: IDWriteFactory5 = factory.cast().map_err(failed("IDWriteFactory5"))?;
        // SAFETY: a plain call on a live factory.
        let loader = unsafe { factory.CreateInMemoryFontFileLoader() }
            .map_err(failed("CreateInMemoryFontFileLoader"))?;
        // SAFETY: the loader is alive and is taken back before it goes.
        unsafe { factory.RegisterFontFileLoader(&loader) }
            .map_err(failed("RegisterFontFileLoader"))?;
        match collection(&factory, &loader) {
            Ok(collection) => Ok(Self {
                collection,
                factory,
                loader,
            }),
            Err(error) => {
                unregister(&factory, &loader);
                Err(error)
            }
        }
    }
}

impl Drop for Embedded {
    fn drop(&mut self) {
        unregister(&self.factory, &self.loader);
    }
}

fn unregister(factory: &IDWriteFactory5, loader: &IDWriteInMemoryFontFileLoader) {
    // SAFETY: the loader registered with this factory.
    if let Err(error) = unsafe { factory.UnregisterFontFileLoader(loader) } {
        imperifex_domain::log_warn!("UnregisterFontFileLoader: {error}");
    }
}

fn collection(
    factory: &IDWriteFactory5,
    loader: &IDWriteInMemoryFontFileLoader,
) -> Result<IDWriteFontCollection, String> {
    // SAFETY: a plain call on a live factory.
    let builder =
        unsafe { factory.CreateFontSetBuilder() }.map_err(failed("CreateFontSetBuilder"))?;
    for bytes in FILES {
        let length = u32::try_from(bytes.len()).map_err(|_| "a font is too large".to_string())?;
        // SAFETY: the bytes are static, so they outlive the file that points at
        // them, and `length` is theirs.
        let file = unsafe {
            loader.CreateInMemoryFontFileReference(
                factory,
                bytes.as_ptr().cast(),
                length,
                None::<&IUnknown>,
            )
        }
        .map_err(failed("CreateInMemoryFontFileReference"))?;
        // SAFETY: the file is alive through the call.
        unsafe { builder.AddFontFile(&file) }.map_err(failed("AddFontFile"))?;
    }
    // SAFETY: a plain call on a live builder.
    let set = unsafe { builder.CreateFontSet() }.map_err(failed("CreateFontSet"))?;
    // SAFETY: the set is alive through the call.
    let collection = unsafe { factory.CreateFontCollectionFromFontSet(&set) }
        .map_err(failed("CreateFontCollectionFromFontSet"))?;
    collection.cast().map_err(failed("IDWriteFontCollection"))
}
