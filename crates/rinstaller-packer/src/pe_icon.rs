use std::path::Path;

const RT_ICON: u32 = 3;
const RT_GROUP_ICON: u32 = 14;

struct IcoImage {
    width: u8,
    height: u8,
    color_count: u8,
    reserved: u8,
    planes: u16,
    bit_count: u16,
    data: Vec<u8>,
}

fn parse_ico(ico_bytes: &[u8]) -> Result<Vec<IcoImage>, String> {
    if ico_bytes.len() < 6 {
        return Err("invalid .ico file (too short)".into());
    }
    let reserved = u16::from_le_bytes([ico_bytes[0], ico_bytes[1]]);
    let ico_type = u16::from_le_bytes([ico_bytes[2], ico_bytes[3]]);
    let count = u16::from_le_bytes([ico_bytes[4], ico_bytes[5]]) as usize;
    if reserved != 0 || ico_type != 1 || count == 0 {
        return Err("invalid .ico header".into());
    }
    if ico_bytes.len() < 6 + count * 16 {
        return Err("truncated .ico directory".into());
    }

    let mut images = Vec::with_capacity(count);
    for i in 0..count {
        let off = 6 + i * 16;
        let bytes_in_res = u32::from_le_bytes([
            ico_bytes[off + 8],
            ico_bytes[off + 9],
            ico_bytes[off + 10],
            ico_bytes[off + 11],
        ]) as usize;
        let img_offset = u32::from_le_bytes([
            ico_bytes[off + 12],
            ico_bytes[off + 13],
            ico_bytes[off + 14],
            ico_bytes[off + 15],
        ]) as usize;
        if img_offset + bytes_in_res > ico_bytes.len() {
            return Err("truncated .ico image entry".into());
        }
        images.push(IcoImage {
            width: ico_bytes[off],
            height: ico_bytes[off + 1],
            color_count: ico_bytes[off + 2],
            reserved: ico_bytes[off + 3],
            planes: u16::from_le_bytes([ico_bytes[off + 4], ico_bytes[off + 5]]),
            bit_count: u16::from_le_bytes([ico_bytes[off + 6], ico_bytes[off + 7]]),
            data: ico_bytes[img_offset..img_offset + bytes_in_res].to_vec(),
        });
    }
    Ok(images)
}

fn align_up(val: usize, align: usize) -> usize {
    if align == 0 {
        return val;
    }
    (val + align - 1) & !(align - 1)
}

fn build_rsrc_section(rsrc_rva: u32, images: &[IcoImage]) -> Vec<u8> {
    // Resource tree layout (sorted by ID: RT_ICON=3 first, RT_GROUP_ICON=14 second):
    // Root dir (2 types): 16 + 2*8 = 32 bytes
    // Type 3 dir (N icons): 16 + N*8
    // Type 14 dir (1 group): 16 + 1*8 = 24 bytes
    // Name dirs (N + 1): (N + 1) * (16 + 8) = (N + 1) * 24 bytes
    // Data entries (N + 1): (N + 1) * 16 bytes
    // Raw data: GRPICONDIR + N * icon payloads (4-byte aligned)
    let n = images.len();
    let root_off = 0usize;
    let type3_off = root_off + 16 + 2 * 8;
    let type14_off = type3_off + 16 + n * 8;
    let name_dirs_off = type14_off + 16 + 8;
    let data_entries_off = name_dirs_off + (n + 1) * 24;
    let mut raw_off = align_up(data_entries_off + (n + 1) * 16, 4);

    // Build GRPICONDIR
    let mut grp = Vec::with_capacity(6 + n * 14);
    grp.extend_from_slice(&0u16.to_le_bytes()); // reserved
    grp.extend_from_slice(&1u16.to_le_bytes()); // type = 1 (icon)
    grp.extend_from_slice(&(n as u16).to_le_bytes());
    for (idx, img) in images.iter().enumerate() {
        grp.push(img.width);
        grp.push(img.height);
        grp.push(img.color_count);
        grp.push(img.reserved);
        grp.extend_from_slice(&img.planes.to_le_bytes());
        grp.extend_from_slice(&img.bit_count.to_le_bytes());
        grp.extend_from_slice(&(img.data.len() as u32).to_le_bytes());
        grp.extend_from_slice(&((idx + 1) as u16).to_le_bytes()); // icon ID 1..=N
    }

    let mut data_locs = Vec::with_capacity(n + 1);
    for img in images {
        data_locs.push((raw_off, img.data.len()));
        raw_off = align_up(raw_off + img.data.len(), 4);
    }
    let grp_off = raw_off;
    data_locs.push((grp_off, grp.len()));
    let total_len = align_up(grp_off + grp.len(), 4);

    let mut sec = vec![0u8; total_len];

    let write_dir_hdr = |buf: &mut [u8], off: usize, id_entries: u16| {
        buf[off + 14..off + 16].copy_from_slice(&id_entries.to_le_bytes());
    };
    let write_dir_entry = |buf: &mut [u8], off: usize, id: u32, target: u32, is_dir: bool| {
        buf[off..off + 4].copy_from_slice(&id.to_le_bytes());
        let val = if is_dir { target | 0x8000_0000 } else { target };
        buf[off + 4..off + 8].copy_from_slice(&val.to_le_bytes());
    };

    // Root dir
    write_dir_hdr(&mut sec, root_off, 2);
    write_dir_entry(&mut sec, root_off + 16, RT_ICON, type3_off as u32, true);
    write_dir_entry(
        &mut sec,
        root_off + 24,
        RT_GROUP_ICON,
        type14_off as u32,
        true,
    );

    // Type 3 (RT_ICON) dir
    write_dir_hdr(&mut sec, type3_off, n as u16);
    for idx in 0..n {
        let name_dir = name_dirs_off + idx * 24;
        write_dir_entry(
            &mut sec,
            type3_off + 16 + idx * 8,
            (idx + 1) as u32,
            name_dir as u32,
            true,
        );
    }

    // Type 14 (RT_GROUP_ICON) dir
    write_dir_hdr(&mut sec, type14_off, 1);
    let grp_name_dir = name_dirs_off + n * 24;
    write_dir_entry(&mut sec, type14_off + 16, 1, grp_name_dir as u32, true);

    // Language dirs (1033 = en-US) -> Data entries
    for (idx, &(d_off, d_len)) in data_locs.iter().enumerate() {
        let nd_off = name_dirs_off + idx * 24;
        let de_off = data_entries_off + idx * 16;
        write_dir_hdr(&mut sec, nd_off, 1);
        write_dir_entry(&mut sec, nd_off + 16, 1033, de_off as u32, false);

        sec[de_off..de_off + 4].copy_from_slice(&(rsrc_rva + d_off as u32).to_le_bytes());
        sec[de_off + 4..de_off + 8].copy_from_slice(&(d_len as u32).to_le_bytes());
    }

    // Copy raw payloads
    for (idx, img) in images.iter().enumerate() {
        let (d_off, _) = data_locs[idx];
        sec[d_off..d_off + img.data.len()].copy_from_slice(&img.data);
    }
    sec[grp_off..grp_off + grp.len()].copy_from_slice(&grp);

    sec
}

/// Injects or replaces the trailing `.rsrc` icon resource in a Windows PE32/PE32+ executable.
pub fn inject_ico_into_pe(pe_path: &Path, ico_bytes: &[u8]) -> Result<(), String> {
    let images = parse_ico(ico_bytes)?;
    let mut pe = std::fs::read(pe_path).map_err(|e| format!("read PE failed: {e}"))?;

    if pe.len() < 0x40 || &pe[0..2] != b"MZ" {
        return Err("not a valid Windows PE executable".into());
    }
    let e_lfanew = u32::from_le_bytes([pe[0x3c], pe[0x3d], pe[0x3e], pe[0x3f]]) as usize;
    if pe.len() < e_lfanew + 24 || &pe[e_lfanew..e_lfanew + 4] != b"PE\0\0" {
        return Err("missing PE signature".into());
    }

    let coff_off = e_lfanew + 4;
    let num_sections = u16::from_le_bytes([pe[coff_off + 2], pe[coff_off + 3]]) as usize;
    let opt_size = u16::from_le_bytes([pe[coff_off + 16], pe[coff_off + 17]]) as usize;
    let opt_off = coff_off + 20;
    let sec_table_off = opt_off + opt_size;
    if pe.len() < sec_table_off + num_sections * 40 {
        return Err("truncated PE section table".into());
    }

    let magic = u16::from_le_bytes([pe[opt_off], pe[opt_off + 1]]);
    let (section_align, file_align, data_dir_off) = match magic {
        0x10b => (
            u32::from_le_bytes([
                pe[opt_off + 32],
                pe[opt_off + 33],
                pe[opt_off + 34],
                pe[opt_off + 35],
            ]) as usize,
            u32::from_le_bytes([
                pe[opt_off + 36],
                pe[opt_off + 37],
                pe[opt_off + 38],
                pe[opt_off + 39],
            ]) as usize,
            opt_off + 96,
        ),
        0x20b => (
            u32::from_le_bytes([
                pe[opt_off + 32],
                pe[opt_off + 33],
                pe[opt_off + 34],
                pe[opt_off + 35],
            ]) as usize,
            u32::from_le_bytes([
                pe[opt_off + 36],
                pe[opt_off + 37],
                pe[opt_off + 38],
                pe[opt_off + 39],
            ]) as usize,
            opt_off + 112,
        ),
        _ => return Err("unsupported PE optional header magic".into()),
    };

    // Check if the last section is already `.rsrc` (so we can replace it cleanly)
    let last_sec_off = sec_table_off + (num_sections - 1) * 40;
    let last_is_rsrc = &pe[last_sec_off..last_sec_off + 5] == b".rsrc";

    let (target_sec_off, rsrc_rva, rsrc_file_off, new_num_sections) = if last_is_rsrc {
        let va = u32::from_le_bytes([
            pe[last_sec_off + 12],
            pe[last_sec_off + 13],
            pe[last_sec_off + 14],
            pe[last_sec_off + 15],
        ]);
        let raw_ptr = u32::from_le_bytes([
            pe[last_sec_off + 20],
            pe[last_sec_off + 21],
            pe[last_sec_off + 22],
            pe[last_sec_off + 23],
        ]) as usize;
        pe.truncate(raw_ptr);
        (last_sec_off, va, raw_ptr, num_sections)
    } else {
        // Ensure there's room for one more 40-byte section header before first section raw data
        let new_sec_off = sec_table_off + num_sections * 40;
        let first_raw = (0..num_sections)
            .filter_map(|i| {
                let s = sec_table_off + i * 40;
                let ptr =
                    u32::from_le_bytes([pe[s + 20], pe[s + 21], pe[s + 22], pe[s + 23]]) as usize;
                (ptr > 0).then_some(ptr)
            })
            .min()
            .unwrap_or(pe.len());
        if new_sec_off + 40 > first_raw {
            return Err("no header space to append .rsrc section".into());
        }
        let max_va_end = (0..num_sections)
            .map(|i| {
                let s = sec_table_off + i * 40;
                let va =
                    u32::from_le_bytes([pe[s + 12], pe[s + 13], pe[s + 14], pe[s + 15]]) as usize;
                let vs =
                    u32::from_le_bytes([pe[s + 8], pe[s + 9], pe[s + 10], pe[s + 11]]) as usize;
                align_up(va + vs, section_align)
            })
            .max()
            .unwrap_or(section_align) as u32;
        let raw_ptr = align_up(pe.len(), file_align);
        pe.resize(raw_ptr, 0);
        (new_sec_off, max_va_end, raw_ptr, num_sections + 1)
    };

    let rsrc_data = build_rsrc_section(rsrc_rva, &images);
    let virtual_size = rsrc_data.len() as u32;
    let raw_size = align_up(rsrc_data.len(), file_align) as u32;
    let mut padded = rsrc_data;
    padded.resize(raw_size as usize, 0);
    pe.extend_from_slice(&padded);

    // Write section header
    pe[target_sec_off..target_sec_off + 40].fill(0);
    pe[target_sec_off..target_sec_off + 5].copy_from_slice(b".rsrc");
    pe[target_sec_off + 8..target_sec_off + 12].copy_from_slice(&virtual_size.to_le_bytes());
    pe[target_sec_off + 12..target_sec_off + 16].copy_from_slice(&rsrc_rva.to_le_bytes());
    pe[target_sec_off + 16..target_sec_off + 20].copy_from_slice(&raw_size.to_le_bytes());
    pe[target_sec_off + 20..target_sec_off + 24]
        .copy_from_slice(&(rsrc_file_off as u32).to_le_bytes());
    // IMAGE_SCN_CNT_INITIALIZED_DATA | IMAGE_SCN_MEM_READ (0x40000040)
    pe[target_sec_off + 36..target_sec_off + 40].copy_from_slice(&0x4000_0040u32.to_le_bytes());

    // Update COFF NumberOfSections, SizeOfImage, and Resource DataDirectory[2]
    pe[coff_off + 2..coff_off + 4].copy_from_slice(&(new_num_sections as u16).to_le_bytes());
    let new_size_of_image =
        align_up(rsrc_rva as usize + virtual_size as usize, section_align) as u32;
    pe[opt_off + 56..opt_off + 60].copy_from_slice(&new_size_of_image.to_le_bytes());

    let rsrc_dir_off = data_dir_off + 2 * 8;
    pe[rsrc_dir_off..rsrc_dir_off + 4].copy_from_slice(&rsrc_rva.to_le_bytes());
    pe[rsrc_dir_off + 4..rsrc_dir_off + 8].copy_from_slice(&virtual_size.to_le_bytes());

    std::fs::write(pe_path, pe).map_err(|e| format!("write PE failed: {e}"))?;
    Ok(())
}
