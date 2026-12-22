use criterion::{Criterion, criterion_group, criterion_main};
use ruhon_core::scan_backup;

fn scan_backup_benchmark(criterion: &mut Criterion) {
    let mut data = Vec::new();
    for index in 0..10_000 {
        data.push(0x0a);
        data.push(0x04);
        data.extend_from_slice(&(index as u32).to_le_bytes());
    }

    criterion.bench_function("scan_backup_10000_entries", |bencher| {
        bencher.iter(|| scan_backup(data.clone()))
    });
}

criterion_group!(benches, scan_backup_benchmark);
criterion_main!(benches);
