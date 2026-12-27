//! Shrinks a picture on the card, for an area larger than a file holds (the plan's D3).
//!
//! The card's own converter could do it on the way, and does it the plainest way there is: two
//! neighbours weighed at each place, whatever lies between the places left out, and the colours
//! of small letters taken from single pixels (measured on 2026-12-27). Text of twelve pixels
//! came out uneven, one letter darker than the next, and tinted. Here every pixel of the file
//! weighs all that lie under it, five or six each way at Rotem's screen, by Catmull and Rom's
//! curve made as much wider as the picture gets smaller.

use std::marker::PhantomData;

use windows::core::Interface;
use windows::Win32::Graphics::Direct3D::D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::{
    DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_FORMAT_R16G16B16A16_FLOAT,
};

use super::media::Media;
use super::path::{Card, Step};

/// Compiled from `shrink.hlsl`, which says how.
const CORNER: &[u8] = include_bytes!("shrink_corner.cso");
const WEIGH: &[u8] = include_bytes!("shrink_weigh.cso");

/// What the shader is told of one way: its own four numbers, in its own order.
#[repr(C)]
struct How {
    way: [i32; 2],
    ratio: f32,
    last: i32,
}

/// One way of the two, across or down.
struct Way {
    how: ID3D11Buffer,
    onto: ID3D11RenderTargetView,
    view: D3D11_VIEWPORT,
}

pub struct Shrinker<'m> {
    device: ID3D11Device,
    context: ID3D11DeviceContext,
    corner: ID3D11VertexShader,
    weigh: ID3D11PixelShader,
    across: Way,
    down: Way,
    /// The picture between the two, narrow already and still as tall. In halves and not in
    /// bytes: the curve goes a little past black and white, and what is past them still counts.
    between: ID3D11ShaderResourceView,
    shrunk: ID3D11Texture2D,
    _media: PhantomData<&'m Media>,
}

impl<'m> Shrinker<'m> {
    /// From the part of an area a file keeps to the size the file has it in.
    pub fn new(card: &Card<'m>, area: (u32, u32), file: (u32, u32)) -> Result<Self, String> {
        let device = card.device().clone();
        unsafe {
            let (mut corner, mut weigh) = (None, None);
            device
                .CreateVertexShader(CORNER, None, Some(&mut corner))
                .and_then(|()| device.CreatePixelShader(WEIGH, None, Some(&mut weigh)))
                .step("the shrinking made ready")?;
            let way = |onto: &ID3D11Texture2D, how: How, size: (u32, u32)| {
                let (mut buffer, mut target) = (None, None);
                device
                    .CreateBuffer(
                        &D3D11_BUFFER_DESC {
                            ByteWidth: std::mem::size_of::<How>() as u32,
                            Usage: D3D11_USAGE_IMMUTABLE,
                            BindFlags: D3D11_BIND_CONSTANT_BUFFER.0 as u32,
                            ..Default::default()
                        },
                        Some(&D3D11_SUBRESOURCE_DATA {
                            pSysMem: (&raw const how).cast(),
                            ..Default::default()
                        }),
                        Some(&mut buffer),
                    )
                    .and_then(|()| device.CreateRenderTargetView(onto, None, Some(&mut target)))
                    .step("the shrinking made ready")?;
                Ok::<Way, String>(Way {
                    how: buffer.ok_or("the card gave no room for numbers")?,
                    onto: target.ok_or("the card gave no way into a texture")?,
                    view: D3D11_VIEWPORT {
                        Width: size.0 as f32,
                        Height: size.1 as f32,
                        MaxDepth: 1.0,
                        ..Default::default()
                    },
                })
            };
            let ratio = |area: u32, file: u32| (f64::from(area) / f64::from(file)) as f32;
            let narrow = card.texture(file.0, area.1, DXGI_FORMAT_R16G16B16A16_FLOAT)?;
            let shrunk = card.texture(file.0, file.1, DXGI_FORMAT_B8G8R8A8_UNORM)?;
            let across = way(
                &narrow,
                How {
                    way: [1, 0],
                    ratio: ratio(area.0, file.0),
                    last: area.0 as i32 - 1,
                },
                (file.0, area.1),
            )?;
            let down = way(
                &shrunk,
                How {
                    way: [0, 1],
                    ratio: ratio(area.1, file.1),
                    last: area.1 as i32 - 1,
                },
                file,
            )?;
            let mut between = None;
            device
                .CreateShaderResourceView(&narrow, None, Some(&mut between))
                .step("the shrinking made ready")?;
            Ok(Shrinker {
                context: card.context().clone(),
                device,
                corner: corner.ok_or("the card took no shader")?,
                weigh: weigh.ok_or("the card took no shader")?,
                across,
                down,
                between: between.ok_or("the card gave no way out of a texture")?,
                shrunk,
                _media: PhantomData,
            })
        }
    }

    /// The picture at the file's size, in a texture that the next one replaces.
    pub fn shrink(&self, picture: &ID3D11Texture2D) -> Result<&ID3D11Texture2D, String> {
        unsafe {
            let mut whole = None;
            self.device
                .CreateShaderResourceView(picture, None, Some(&mut whole))
                .step("the picture handed to the shrinking")?;
            // The capture and the encoder use this context from threads of their own, and what
            // is set here has to stand until it is drawn.
            let alone: ID3D11Multithread = self
                .context
                .cast()
                .step("the card kept from the other threads")?;
            alone.Enter();
            let context = &self.context;
            context.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
            context.IASetInputLayout(None);
            context.VSSetShader(&self.corner, None);
            context.PSSetShader(&self.weigh, None);
            context.RSSetState(None);
            context.OMSetBlendState(None, None, u32::MAX);
            for (from, way) in [
                (whole, &self.across),
                (Some(self.between.clone()), &self.down),
            ] {
                // Let go of before it is read: a texture is never both at once.
                context.PSSetShaderResources(0, Some(&[None]));
                context.OMSetRenderTargets(Some(&[Some(way.onto.clone())]), None);
                context.RSSetViewports(Some(&[way.view]));
                context.PSSetConstantBuffers(0, Some(&[Some(way.how.clone())]));
                context.PSSetShaderResources(0, Some(&[from]));
                context.Draw(3, 0);
            }
            context.PSSetShaderResources(0, Some(&[None]));
            context.OMSetRenderTargets(None, None);
            alone.Leave();
        }
        Ok(&self.shrunk)
    }
}

/// The shader's formula worked out by the processor, for a check to hold the card against:
/// one pixel of the shrunk picture, from what `picture` says of a place, 0 to 255.
pub fn weighed(
    (x, y): (u32, u32),
    area: (u32, u32),
    file: (u32, u32),
    picture: impl Fn(u32, u32) -> f64,
) -> f64 {
    let shares = |at: u32, area: u32, file: u32| -> Vec<(u32, f64)> {
        let ratio = f64::from(area) / f64::from(file);
        let middle = (f64::from(at) + 0.5) * ratio - 0.5;
        let curve = |x: f64| {
            let x = x.abs();
            if x < 1.0 {
                (1.5 * x - 2.5) * x * x + 1.0
            } else if x < 2.0 {
                ((2.5 - 0.5 * x) * x - 4.0) * x + 2.0
            } else {
                0.0
            }
        };
        let (first, last) = (
            (middle - 2.0 * ratio).ceil() as i64,
            (middle + 2.0 * ratio).floor() as i64,
        );
        let shares: Vec<(u32, f64)> = (first..=last)
            .map(|n| {
                let place = n.clamp(0, i64::from(area) - 1) as u32;
                (place, curve((n as f64 - middle) / ratio))
            })
            .collect();
        let all: f64 = shares.iter().map(|(_, share)| share).sum();
        shares
            .into_iter()
            .map(|(place, share)| (place, share / all))
            .collect()
    };
    let across = shares(x, area.0, file.0);
    shares(y, area.1, file.1)
        .iter()
        .map(|&(row, down)| {
            down * across
                .iter()
                .map(|&(column, share)| share * picture(column, row))
                .sum::<f64>()
        })
        .sum::<f64>()
        .clamp(0.0, 255.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const AREA: (u32, u32) = (5120, 1440);
    const FILE: (u32, u32) = (4096, 1152);

    #[test]
    fn a_flat_picture_stays_flat_to_its_very_edges() {
        for at in [(0, 0), (4095, 1151), (0, 1151), (2000, 577)] {
            assert!((weighed(at, AREA, FILE, |_, _| 77.0) - 77.0).abs() < 1e-9);
        }
    }

    #[test]
    fn an_edge_falls_where_it_lies_and_a_thin_line_keeps_its_weight_wherever_it_is() {
        // White from column 1000 on, which is the file's 800.
        let edge = |x| {
            weighed((x, 5), AREA, FILE, |x, _| {
                f64::from(u8::from(x >= 1000)) * 255.0
            })
        };
        assert!(edge(797) < 12.0 && edge(802) > 243.0);
        assert!((edge(799) + edge(800) - 255.0).abs() < 1.0, "{}", edge(799));
        // A line one pixel wide weighs four fifths of one, whichever column it is in: the card's
        // own way loses more or less of it by where it falls.
        for line in 1000..1010 {
            let all: f64 = (780..830)
                .map(|x| {
                    let across = |x, _| f64::from(u8::from(x == line)) * 100.0;
                    // Past nothing is cut to nothing, so the line stands on a grey.
                    weighed((x, 5), AREA, FILE, |x, y| 100.0 + across(x, y)) - 100.0
                })
                .sum();
            assert!((all - 80.0).abs() < 3.0, "a line in column {line}: {all}");
        }
    }
}
