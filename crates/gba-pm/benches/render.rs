//! Benchmark: template render and cache

use criterion::{black_box, criterion_group, criterion_main, Criterion};
use gba_pm::PromptManager;

fn bench_render_simple(c: &mut Criterion) {
    let mut pm = PromptManager::new().unwrap();
    pm.add_template("t", "Hello {{ name }}!").unwrap();
    let ctx = serde_json::json!({ "name": "world" });
    c.bench_function("render_simple", |b| {
        b.iter(|| {
            let _ = pm.render(black_box("t"), black_box(&ctx)).unwrap();
        });
    });
}

fn bench_render_with_condition(c: &mut Criterion) {
    let mut pm = PromptManager::new().unwrap();
    pm.add_template(
        "t",
        "{% if flag %}Yes{% else %}No{% endif %} {{ x }}",
    )
    .unwrap();
    let ctx = serde_json::json!({ "flag": true, "x": "ok" });
    c.bench_function("render_with_condition", |b| {
        b.iter(|| {
            let _ = pm.render(black_box("t"), black_box(&ctx)).unwrap();
        });
    });
}

criterion_group!(benches, bench_render_simple, bench_render_with_condition);
criterion_main!(benches);
