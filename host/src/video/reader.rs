//! A file read back, picture by picture and sound sample by sound sample, for the gates to hold
//! against what was put in. Windows decodes it, in memory and not on the card, so the card's
//! encoder is not also the one that judges.

use std::marker::PhantomData;
use std::path::Path;

use windows::core::{Interface, GUID, HSTRING, PCWSTR};
use windows::Win32::Media::MediaFoundation::*;
use windows::Win32::System::Com::StructuredStorage::PROPVARIANT;

use super::colour::Nv12;
use super::media::Media;

/// One decoded picture, as the file holds it, and when it is shown.
pub struct Picture {
    /// In ten-millionths of a second from the file's start.
    pub time: i64,
    pub held: Nv12,
}

/// Borrows the `Media` it was opened with, as everything made with one does (`path.rs`).
pub struct Reader<'m> {
    reader: IMFSourceReader,
    width: u32,
    height: u32,
    _media: PhantomData<&'m Media>,
}

const PICTURES: u32 = MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32;
const SOUND: u32 = MF_SOURCE_READER_FIRST_AUDIO_STREAM.0 as u32;

impl<'m> Reader<'m> {
    pub fn open(_media: &'m Media, file: &Path) -> Result<Self, String> {
        let open = || -> windows::core::Result<Self> {
            let name = HSTRING::from(file);
            unsafe {
                let reader = MFCreateSourceReaderFromURL(PCWSTR(name.as_ptr()), None)?;
                for (stream, major, plain) in [
                    (PICTURES, MFMediaType_Video, MFVideoFormat_NV12),
                    (SOUND, MFMediaType_Audio, MFAudioFormat_PCM),
                ] {
                    let kind = MFCreateMediaType()?;
                    kind.SetGUID(&MF_MT_MAJOR_TYPE, &major)?;
                    kind.SetGUID(&MF_MT_SUBTYPE, &plain)?;
                    if stream == SOUND {
                        kind.SetUINT32(&MF_MT_AUDIO_BITS_PER_SAMPLE, 16)?;
                    }
                    reader.SetCurrentMediaType(stream, None, &kind)?;
                }
                let size = reader
                    .GetNativeMediaType(PICTURES, 0)?
                    .GetUINT64(&MF_MT_FRAME_SIZE)?;
                Ok(Reader {
                    reader,
                    width: (size >> 32) as u32,
                    height: size as u32,
                    _media: PhantomData,
                })
            }
        };
        open().map_err(|err| format!("{} opened to be read: {err}", file.display()))
    }

    /// The next picture, or `None` after the last.
    pub fn picture(&self) -> Result<Option<Picture>, String> {
        let next = || -> windows::core::Result<Option<(i64, Vec<u8>)>> {
            let Some((time, sample)) = self.next(PICTURES)? else {
                return Ok(None);
            };
            unsafe {
                // Row after row with nothing between them, whatever the decoder keeps there.
                let buffer: IMF2DBuffer = sample.GetBufferByIndex(0)?.cast()?;
                let mut bytes = vec![0u8; buffer.GetContiguousLength()? as usize];
                buffer.ContiguousCopyTo(&mut bytes)?;
                Ok(Some((time, bytes)))
            }
        };
        let Some((time, bytes)) = next().map_err(|err| format!("a picture read back: {err}"))?
        else {
            return Ok(None);
        };
        // The decoder pads a picture to sixteens, and says so nowhere this can ask: the type
        // it reports is the picture's own size. So the layout is taken from how many bytes
        // came: the one way of padding that makes exactly that many. Taking the reported size
        // on trust read every colour eight rows too high, which looked like colours bleeding
        // into each other and was this reader's own fault (2026-12-27).
        let (width, height) = (self.width as usize, self.height as usize);
        let layout = padding(width, height, bytes.len());
        let Some((stride, rows)) = layout else {
            return Err(format!(
                "a picture of {width}x{height} came back as {} bytes, which no padding to sixteens makes",
                bytes.len()
            ));
        };
        let held = Nv12::new(self.width, self.height, stride, rows, bytes)
            .ok_or("a picture read back is laid out in a way this does not read")?;
        Ok(Some(Picture { time, held }))
    }

    /// Moves to a place a player can start from, at `time` or before it, in ten-millionths of a
    /// second: the pictures read next follow from there in order. Windows promises no more of
    /// a place than that, so whoever wants one picture reads on to it (`still.rs`).
    pub fn seek(&self, time: i64) -> Result<(), String> {
        let place = PROPVARIANT::from(time);
        unsafe { self.reader.SetCurrentPosition(&GUID::zeroed(), &place) }
            .map_err(|err| format!("a place in the file looked for: {err}"))
    }

    /// The whole of the sound, left side only, and when its first sample is.
    pub fn sound(&self) -> Result<(i64, Vec<i16>), String> {
        let all = || -> windows::core::Result<(i64, Vec<i16>)> {
            let mut left = Vec::new();
            let mut begins = None;
            while let Some((time, sample)) = self.next(SOUND)? {
                begins.get_or_insert(time);
                unsafe {
                    let buffer = sample.ConvertToContiguousBuffer()?;
                    let (mut bytes, mut length) = (std::ptr::null_mut(), 0);
                    buffer.Lock(&mut bytes, None, Some(&mut length))?;
                    left.extend(
                        std::slice::from_raw_parts(bytes, length as usize)
                            .as_chunks::<4>()
                            .0
                            .iter()
                            .map(|pair| i16::from_le_bytes([pair[0], pair[1]])),
                    );
                    buffer.Unlock()?;
                }
            }
            Ok((begins.unwrap_or(0), left))
        };
        all().map_err(|err| format!("the sound read back: {err}"))
    }

    /// How many samples a second the sound has, and how many sides: as Windows hands it back.
    pub fn sound_shape(&self) -> Result<(u32, u32), String> {
        unsafe {
            self.reader.GetCurrentMediaType(SOUND).and_then(|kind| {
                Ok((
                    kind.GetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND)?,
                    kind.GetUINT32(&MF_MT_AUDIO_NUM_CHANNELS)?,
                ))
            })
        }
        .map_err(|err| format!("the sound's kind asked: {err}"))
    }

    /// The next piece of the sound, every side of it, and when its first sample is, in
    /// ten-millionths of a second; `None` after the last.
    pub fn sound_piece(&self) -> Result<Option<(i64, Vec<i16>)>, String> {
        let piece = || -> windows::core::Result<Option<(i64, Vec<i16>)>> {
            let Some((time, sample)) = self.next(SOUND)? else {
                return Ok(None);
            };
            unsafe {
                let buffer = sample.ConvertToContiguousBuffer()?;
                let (mut bytes, mut length) = (std::ptr::null_mut(), 0);
                buffer.Lock(&mut bytes, None, Some(&mut length))?;
                let pcm = std::slice::from_raw_parts(bytes, length as usize)
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .map(|pair| i16::from_le_bytes(*pair))
                    .collect();
                buffer.Unlock()?;
                Ok(Some((time, pcm)))
            }
        };
        piece().map_err(|err| format!("a piece of sound read back: {err}"))
    }

    fn next(&self, stream: u32) -> windows::core::Result<Option<(i64, IMFSample)>> {
        loop {
            let (mut flags, mut time, mut sample) = (0, 0, None);
            unsafe {
                self.reader.ReadSample(
                    stream,
                    0,
                    None,
                    Some(&mut flags),
                    Some(&mut time),
                    Some(&mut sample),
                )?;
            }
            if let Some(sample) = sample {
                return Ok(Some((time, sample)));
            }
            if flags & MF_SOURCE_READERF_ENDOFSTREAM.0 as u32 != 0 {
                return Ok(None);
            }
        }
    }
}

/// How a decoder padded a picture, told from how many bytes it handed over: the bytes a row
/// takes and the rows of brightness, each the picture's own or the next sixteen.
fn padding(width: usize, height: usize, bytes: usize) -> Option<(usize, usize)> {
    let sixteens = |n: usize| n.div_ceil(16) * 16;
    [
        (width, height),
        (width, sixteens(height)),
        (sixteens(width), height),
        (sixteens(width), sixteens(height)),
    ]
    .into_iter()
    .find(|&(stride, rows)| stride * rows + stride * rows.div_ceil(2) == bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 1920 by 1080 comes back from Windows' decoder as 1088 rows, and the reader once took
    /// it for 1080: every colour was then read eight rows too high.
    #[test]
    fn the_padding_is_told_from_the_bytes_and_never_taken_on_trust() {
        assert_eq!(padding(1920, 1080, 1920 * 1088 * 3 / 2), Some((1920, 1088)));
        assert_eq!(padding(1920, 1080, 1920 * 1080 * 3 / 2), Some((1920, 1080)));
        assert_eq!(padding(146, 64, 160 * 64 * 3 / 2), Some((160, 64)));
        assert_eq!(padding(146, 70, 160 * 80 * 3 / 2), Some((160, 80)));
        assert_eq!(padding(1920, 1080, 1920 * 1084 * 3 / 2), None);
        assert_eq!(padding(1920, 1080, 0), None);
    }
}
