use super::*;

#[test]
fn wal_buffer_appends_and_clears() {
    let mut wal = WalBuffer::default();
    wal.append(WalRecord {
        kind: "fill".to_string(),
        payload_json: "{}".to_string(),
    });
    assert_eq!(wal.records().len(), 1);
    wal.clear();
    assert!(wal.records().is_empty());
}
