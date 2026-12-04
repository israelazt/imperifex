//! A frame drawn on a texture of the program's own and read back: the pictures
//! compared with the design, and the tests of the renderer. No window.

use std::rc::Rc;

use imperifex_domain::draw::DrawList;
use imperifex_domain::picture::TerminalPicture;
use windows::Win32::Graphics::Direct3D11::{
    ID3D11Device, ID3D11Texture2D, D3D11_BIND_RENDER_TARGET, D3D11_CPU_ACCESS_READ,
    D3D11_MAPPED_SUBRESOURCE, D3D11_MAP_READ, D3D11_TEXTURE2D_DESC, D3D11_USAGE,
    D3D11_USAGE_DEFAULT, D3D11_USAGE_STAGING,
};
use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_SAMPLE_DESC};

use super::painter::Painter;
use super::{created, failed};
use crate::text::DirectWriteText;

/// The pixels of `list`, with the grid of `terminal` in it, drawn at that size
/// with the letters of `text`: row by row from the top, four bytes each, red,
/// green, blue and alpha. It needs a graphics card.
pub fn snapshot(
    list: &DrawList,
    terminal: Option<&TerminalPicture<'_>>,
    size: (u32, u32),
    text: Rc<DirectWriteText>,
) -> Result<Vec<u8>, String> {
    pixels(&mut Painter::new(text)?, list, terminal, size)
}

/// As [`snapshot`], with a painter that may have drawn before.
pub(super) fn pixels(
    painter: &mut Painter,
    list: &DrawList,
    terminal: Option<&TerminalPicture<'_>>,
    size: (u32, u32),
) -> Result<Vec<u8>, String> {
    let bind = D3D11_BIND_RENDER_TARGET.0 as u32;
    let drawn = texture(painter.device(), size, D3D11_USAGE_DEFAULT, bind, 0)?;
    let cpu = D3D11_CPU_ACCESS_READ.0 as u32;
    let copy = texture(painter.device(), size, D3D11_USAGE_STAGING, 0, cpu)?;
    let target = painter.target(&drawn)?;
    painter.paint(list, terminal, &target, size)?;
    // SAFETY: both are of one device, with the same size and format.
    unsafe { painter.context().CopyResource(&copy, &drawn) };
    // The views of this target do not outlive it in the context.
    painter.let_go();
    read(painter, &copy, size)
}

fn texture(
    device: &ID3D11Device,
    (width, height): (u32, u32),
    usage: D3D11_USAGE,
    bind: u32,
    cpu: u32,
) -> Result<ID3D11Texture2D, String> {
    let description = D3D11_TEXTURE2D_DESC {
        Width: width,
        Height: height,
        MipLevels: 1,
        ArraySize: 1,
        Format: DXGI_FORMAT_B8G8R8A8_UNORM,
        SampleDesc: DXGI_SAMPLE_DESC {
            Count: 1,
            Quality: 0,
        },
        Usage: usage,
        BindFlags: bind,
        CPUAccessFlags: cpu,
        ..Default::default()
    };
    let mut texture = None;
    // SAFETY: the description and the output live through the call.
    unsafe { device.CreateTexture2D(&description, None, Some(&mut texture)) }
        .map_err(failed("CreateTexture2D"))?;
    created(texture)
}

/// The pixels of a staging texture of that size, as [`snapshot`] gives them.
/// The alpha is full: the window ignores it.
fn read(
    painter: &Painter,
    copy: &ID3D11Texture2D,
    (width, height): (u32, u32),
) -> Result<Vec<u8>, String> {
    let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
    // SAFETY: a staging texture mapped for reading; `mapped` lives through it.
    unsafe {
        painter
            .context()
            .Map(copy, 0, D3D11_MAP_READ, 0, Some(&mut mapped))
    }
    .map_err(failed("Map"))?;
    let wide = width as usize * 4;
    let mut found = Vec::with_capacity(wide * height as usize);
    for row in 0..height as usize {
        let first = mapped.pData.cast::<u8>();
        // SAFETY: the mapped texture has `height` rows `RowPitch` bytes apart.
        let start = unsafe { first.add(row * mapped.RowPitch as usize) };
        // SAFETY: each with at least four bytes per pixel of its width.
        let bytes = unsafe { std::slice::from_raw_parts(start, wide) };
        for pixel in bytes.as_chunks::<4>().0 {
            // The texture is blue, green, red.
            found.extend_from_slice(&[pixel[2], pixel[1], pixel[0], u8::MAX]);
        }
    }
    // SAFETY: mapped above.
    unsafe { painter.context().Unmap(copy, 0) };
    Ok(found)
}
