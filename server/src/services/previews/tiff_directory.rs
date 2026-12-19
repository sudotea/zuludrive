use std::collections::HashSet;

const MAX_DIRECTORIES: usize = 32;
const MAX_ENTRIES_PER_DIRECTORY: usize = 512;
const MAX_VALUES_PER_ENTRY: usize = 64;
const ENTRY_SIZE: usize = 12;

const TAG_COMPRESSION: u16 = 0x0103;
const TAG_STRIP_OFFSETS: u16 = 0x0111;
const TAG_ORIENTATION: u16 = 0x0112;
const TAG_STRIP_BYTE_COUNTS: u16 = 0x0117;
const TAG_SUB_DIRECTORIES: u16 = 0x014A;
const TAG_JPEG_OFFSET: u16 = 0x0201;
const TAG_JPEG_LENGTH: u16 = 0x0202;
const TAG_PANASONIC_JPEG: u16 = 0x002E;

const TYPE_SHORT: u16 = 3;
const TYPE_LONG: u16 = 4;
const TYPE_UNDEFINED: u16 = 7;
const TYPE_DIRECTORY: u16 = 13;

const JPEG_COMPRESSIONS: &[u32] = &[6, 7];
const KNOWN_MAGIC_NUMBERS: &[u16] = &[42, 0x4F52, 0x5352, 0x55];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EmbeddedImage {
    pub offset: usize,
    pub length: usize,
}

#[derive(Debug, Default)]
pub struct TiffScan {
    pub images: Vec<EmbeddedImage>,
    pub orientation: Option<u16>,
}

#[derive(Clone, Copy)]
enum ByteOrder {
    Little,
    Big,
}

struct TiffReader<'a> {
    bytes: &'a [u8],
    order: ByteOrder,
}

#[derive(Default)]
struct DirectoryFields {
    compression: Option<u32>,
    strip_offset: Option<u32>,
    strip_length: Option<u32>,
    jpeg_offset: Option<u32>,
    jpeg_length: Option<u32>,
    orientation: Option<u16>,
}

impl<'a> TiffReader<'a> {
    fn open(bytes: &'a [u8]) -> Option<Self> {
        let order = match bytes.get(0..2)? {
            b"II" => ByteOrder::Little,
            b"MM" => ByteOrder::Big,
            _ => return None,
        };
        let reader = Self { bytes, order };
        KNOWN_MAGIC_NUMBERS.contains(&reader.u16_at(2)?).then_some(reader)
    }

    fn u16_at(&self, offset: usize) -> Option<u16> {
        let pair: [u8; 2] = self.bytes.get(offset..offset.checked_add(2)?)?.try_into().ok()?;
        Some(match self.order {
            ByteOrder::Little => u16::from_le_bytes(pair),
            ByteOrder::Big => u16::from_be_bytes(pair),
        })
    }

    fn u32_at(&self, offset: usize) -> Option<u32> {
        let quad: [u8; 4] = self.bytes.get(offset..offset.checked_add(4)?)?.try_into().ok()?;
        Some(match self.order {
            ByteOrder::Little => u32::from_le_bytes(quad),
            ByteOrder::Big => u32::from_be_bytes(quad),
        })
    }

    fn values(&self, entry: usize) -> Option<Vec<u32>> {
        let value_type = self.u16_at(entry + 2)?;
        let count = self.u32_at(entry + 4)? as usize;
        let value_size = match value_type {
            TYPE_SHORT => 2,
            TYPE_LONG | TYPE_DIRECTORY => 4,
            _ => return Some(Vec::new()),
        };
        let data_start = if count.checked_mul(value_size)? <= 4 {
            entry + 8
        } else {
            self.u32_at(entry + 8)? as usize
        };
        (0..count.min(MAX_VALUES_PER_ENTRY))
            .map(|index| {
                let position = data_start.checked_add(index * value_size)?;
                if value_size == 2 {
                    self.u16_at(position).map(u32::from)
                } else {
                    self.u32_at(position)
                }
            })
            .collect()
    }

    fn single_value(&self, entry: usize) -> Option<u32> {
        match self.values(entry)?.as_slice() {
            [value] => Some(*value),
            _ => None,
        }
    }

    fn read_directory(&self, offset: usize, scan: &mut TiffScan, pending: &mut Vec<usize>, is_first: bool) -> Option<()> {
        let entry_count = (self.u16_at(offset)? as usize).min(MAX_ENTRIES_PER_DIRECTORY);
        let mut fields = DirectoryFields::default();

        for index in 0..entry_count {
            let entry = offset + 2 + index * ENTRY_SIZE;
            let Some(tag) = self.u16_at(entry) else {
                break;
            };
            match tag {
                TAG_SUB_DIRECTORIES => {
                    let offsets = self.values(entry).unwrap_or_default();
                    pending.extend(offsets.into_iter().map(|value| value as usize));
                }
                TAG_PANASONIC_JPEG if self.u16_at(entry + 2) == Some(TYPE_UNDEFINED) => {
                    if let (Some(length), Some(start)) = (self.u32_at(entry + 4), self.u32_at(entry + 8)) {
                        self.add_image(scan, start, length);
                    }
                }
                TAG_COMPRESSION => fields.compression = self.single_value(entry),
                TAG_STRIP_OFFSETS => fields.strip_offset = self.single_value(entry),
                TAG_STRIP_BYTE_COUNTS => fields.strip_length = self.single_value(entry),
                TAG_JPEG_OFFSET => fields.jpeg_offset = self.single_value(entry),
                TAG_JPEG_LENGTH => fields.jpeg_length = self.single_value(entry),
                TAG_ORIENTATION => fields.orientation = self.single_value(entry).and_then(|value| u16::try_from(value).ok()),
                _ => {}
            }
        }

        if let (Some(start), Some(length)) = (fields.jpeg_offset, fields.jpeg_length) {
            self.add_image(scan, start, length);
        }
        let is_jpeg_strip = fields.compression.is_some_and(|value| JPEG_COMPRESSIONS.contains(&value));
        if let (true, Some(start), Some(length)) = (is_jpeg_strip, fields.strip_offset, fields.strip_length) {
            self.add_image(scan, start, length);
        }
        if is_first {
            scan.orientation = fields.orientation;
        }

        let next_directory = self.u32_at(offset + 2 + entry_count * ENTRY_SIZE)?;
        pending.push(next_directory as usize);
        Some(())
    }

    fn add_image(&self, scan: &mut TiffScan, start: u32, length: u32) {
        let image = EmbeddedImage {
            offset: start as usize,
            length: length as usize,
        };
        let end = image.offset.checked_add(image.length);
        let fits = end.is_some_and(|end| end <= self.bytes.len());
        if fits && image.length > 0 && !scan.images.contains(&image) {
            scan.images.push(image);
        }
    }
}

pub fn scan(bytes: &[u8]) -> Option<TiffScan> {
    let reader = TiffReader::open(bytes)?;
    let mut scan = TiffScan::default();
    let mut pending = vec![reader.u32_at(4)? as usize];
    let mut visited = HashSet::new();

    while let Some(offset) = pending.pop() {
        if offset == 0 || visited.len() >= MAX_DIRECTORIES || !visited.insert(offset) {
            continue;
        }
        let is_first = visited.len() == 1;
        let _ = reader.read_directory(offset, &mut scan, &mut pending, is_first);
    }
    Some(scan)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(tag: u16, value_type: u16, count: u32, value: u32) -> Vec<u8> {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&tag.to_le_bytes());
        bytes.extend_from_slice(&value_type.to_le_bytes());
        bytes.extend_from_slice(&count.to_le_bytes());
        bytes.extend_from_slice(&value.to_le_bytes());
        bytes
    }

    fn little_endian_file(entries: &[Vec<u8>], trailing: &[u8]) -> Vec<u8> {
        let mut bytes = b"II".to_vec();
        bytes.extend_from_slice(&42u16.to_le_bytes());
        bytes.extend_from_slice(&8u32.to_le_bytes());
        bytes.extend_from_slice(&(entries.len() as u16).to_le_bytes());
        for field in entries {
            bytes.extend_from_slice(field);
        }
        bytes.extend_from_slice(&0u32.to_le_bytes());
        bytes.extend_from_slice(trailing);
        bytes
    }

    #[test]
    fn finds_jpeg_and_orientation_in_the_first_directory() {
        let header_length = 8 + 2 + 3 * ENTRY_SIZE + 4;
        let file = little_endian_file(
            &[
                entry(TAG_ORIENTATION, TYPE_SHORT, 1, 6),
                entry(TAG_JPEG_OFFSET, TYPE_LONG, 1, header_length as u32),
                entry(TAG_JPEG_LENGTH, TYPE_LONG, 1, 4),
            ],
            &[0xFF, 0xD8, 0xFF, 0xD9],
        );

        let scan = scan(&file).unwrap();
        assert_eq!(scan.orientation, Some(6));
        assert_eq!(scan.images, vec![EmbeddedImage { offset: header_length, length: 4 }]);
    }

    #[test]
    fn ignores_images_outside_the_file() {
        let file = little_endian_file(
            &[
                entry(TAG_JPEG_OFFSET, TYPE_LONG, 1, 1_000_000),
                entry(TAG_JPEG_LENGTH, TYPE_LONG, 1, 10),
            ],
            &[],
        );
        assert!(scan(&file).unwrap().images.is_empty());
    }

    #[test]
    fn directory_loops_do_not_hang() {
        let mut file = little_endian_file(&[entry(TAG_ORIENTATION, TYPE_SHORT, 1, 1)], &[]);
        let next_pointer = file.len() - 4;
        file[next_pointer..].copy_from_slice(&8u32.to_le_bytes());
        assert!(scan(&file).is_some());
    }

    #[test]
    fn odd_input_does_not_panic() {
        for input in [&b""[..], b"II", b"MM\x00\x2A", b"II\x2A\x00\xFF\xFF\xFF\xFF", b"not a tiff file at all"] {
            let _ = scan(input);
        }
    }
}
