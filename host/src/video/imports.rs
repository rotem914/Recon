//! What a built program asks Windows for, read from the program file itself.
//!
//! A library listed as wanted at the start keeps the program from starting on a Windows that
//! does not have it; one listed as wanted late does not. Nothing in the source shows which of
//! the two a library ended up as: the linker decides it, so the file is what gets read.

use std::path::Path;

/// One library, and the functions the program takes from it.
#[derive(Debug, PartialEq)]
pub struct Library {
    pub name: String,
    pub functions: Vec<String>,
}

#[derive(Debug, Default)]
pub struct Imports {
    /// Windows finds these before the program's first line, or does not start it.
    pub at_start: Vec<Library>,
    /// The delay-loaded ones, found at the first call into each.
    pub late: Vec<Library>,
}

impl Imports {
    pub fn of(program: &Path) -> Result<Imports, String> {
        let bytes =
            std::fs::read(program).map_err(|err| format!("{}: {err}", program.display()))?;
        read(&bytes).ok_or_else(|| {
            format!(
                "{} is not a 64-bit Windows program this can read",
                program.display()
            )
        })
    }

    pub fn has(list: &[Library], name: &str) -> bool {
        list.iter().any(|lib| lib.name.eq_ignore_ascii_case(name))
    }
}

/// A 64-bit program file, with the way from an address in memory to a place in the file.
struct Program<'a> {
    bytes: &'a [u8],
    /// Each section's address in memory, its length in the file and its place in the file.
    sections: Vec<(u32, u32, u32)>,
}

fn u16_at(bytes: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(
        bytes.get(at..at.checked_add(2)?)?.try_into().ok()?,
    ))
}

fn u32_at(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(
        bytes.get(at..at.checked_add(4)?)?.try_into().ok()?,
    ))
}

impl Program<'_> {
    fn place(&self, address: u32) -> Option<usize> {
        self.sections.iter().find_map(|&(memory, length, file)| {
            let into = address.checked_sub(memory)?;
            (into < length).then_some(file as usize + into as usize)
        })
    }

    fn text(&self, address: u32) -> Option<String> {
        let rest = self.bytes.get(self.place(address)?..)?;
        let end = rest.iter().position(|&b| b == 0)?;
        Some(String::from_utf8_lossy(&rest[..end]).into_owned())
    }

    /// The names in one library's list: eight bytes each, ended by an empty one, the top bit
    /// saying the function is asked for by number.
    fn functions(&self, address: u32) -> Option<Vec<String>> {
        let mut at = self.place(address)?;
        let mut names = Vec::new();
        loop {
            let entry = u64::from_le_bytes(self.bytes.get(at..at + 8)?.try_into().ok()?);
            if entry == 0 {
                return Some(names);
            }
            names.push(if entry >> 63 == 1 {
                format!("number {}", entry & 0xffff)
            } else {
                // Two bytes of hint stand before the name.
                self.text(u32::try_from(entry).ok()? + 2)?
            });
            at += 8;
        }
    }

    /// One of the two lists of libraries: how long an entry is, and where in it the library's
    /// name and its functions' names are.
    fn libraries(
        &self,
        address: u32,
        entry: usize,
        name: usize,
        functions: usize,
    ) -> Option<Vec<Library>> {
        let mut found = Vec::new();
        if address == 0 {
            return Some(found);
        }
        let mut at = self.place(address)?;
        loop {
            let named = u32_at(self.bytes, at + name)?;
            if named == 0 {
                return Some(found);
            }
            found.push(Library {
                name: self.text(named)?,
                functions: self.functions(u32_at(self.bytes, at + functions)?)?,
            });
            at += entry;
        }
    }
}

fn read(bytes: &[u8]) -> Option<Imports> {
    let header = u32_at(bytes, 0x3c)? as usize;
    if bytes.get(header..header + 4)? != b"PE\0\0" {
        return None;
    }
    let sections = u16_at(bytes, header + 6)? as usize;
    let optional_length = u16_at(bytes, header + 20)? as usize;
    let optional = header + 24;
    // 0x20b is the 64-bit kind; the 32-bit one keeps everything below elsewhere.
    if u16_at(bytes, optional)? != 0x20b {
        return None;
    }
    let directory = |index: usize| u32_at(bytes, optional + 112 + 8 * index);
    let table = optional + optional_length;
    let program = Program {
        bytes,
        sections: (0..sections)
            .map(|n| {
                let at = table + 40 * n;
                Some((
                    u32_at(bytes, at + 12)?,
                    u32_at(bytes, at + 16)?,
                    u32_at(bytes, at + 20)?,
                ))
            })
            .collect::<Option<_>>()?,
    };
    Some(Imports {
        at_start: program.libraries(directory(1)?, 20, 12, 0)?,
        late: program.libraries(directory(13)?, 32, 4, 16)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::video::media::PARTS;

    /// The guard that stands after the gate: the day a call to Media Foundation is linked the
    /// ordinary way, this turns red. It reads the test program, which is linked as the real one
    /// is and calls only the first of the three; `--video-ground` reads the real one for all.
    #[test]
    fn this_program_starts_without_media_foundation_and_asks_for_it_late() {
        let imports = Imports::of(&std::env::current_exe().expect("this program's own path"))
            .expect("this program read");
        // The reader sees something, so its silence about the three below means something.
        assert!(Imports::has(&imports.at_start, "kernel32.dll"));
        for part in PARTS {
            assert!(
                !Imports::has(&imports.at_start, part),
                "{part} is wanted at the start"
            );
        }
        assert!(
            Imports::has(&imports.late, PARTS[0]),
            "{} is not among the late ones",
            PARTS[0]
        );
    }

    #[test]
    fn what_is_not_a_program_is_refused_and_never_a_panic() {
        assert!(read(&[]).is_none());
        assert!(read(&[0; 64]).is_none());
        assert!(read(&[0xff; 4096]).is_none());
    }
}
