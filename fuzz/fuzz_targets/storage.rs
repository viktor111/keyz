#![no_main]
use std::io::Cursor;
use keyz::server::backend::{aof::{decode_log, AofRecord}, format::{Entry, FileHeader, PartitionTableEntry, deserialize_partition_entries, seal_snapshot, validate_partition_table}};
use libfuzzer_sys::fuzz_target;
fuzz_target!(|data: &[u8]| {
    let _ = AofRecord::deserialize(&mut Cursor::new(data));
    let _ = decode_log(data, None);
    let _ = decode_log(data, Some(&[7; 32]));
    let _ = Entry::deserialize(&mut Cursor::new(data));
    if let Ok(header) = FileHeader::deserialize(data) {
        let _ = validate_partition_table(data, &header);
        // Most inputs fail the data checksum; reach the table rules behind it too.
        let mut sealed = data.to_vec();
        if seal_snapshot(&mut sealed).is_ok() {
            let _ = validate_partition_table(&sealed, &header);
        }
    }
    let _ = PartitionTableEntry::deserialize(data);
    let _ = deserialize_partition_entries(data);
});
