mod hashmap;

use hashmap::basic_hashmap::BasicHashMap;

use crate::hashmap::linear_split_hashmap::LinearSplitHashMap;

use std::time::Instant;
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

use rand::seq::SliceRandom;

struct TrackingAllocator;

static ALLOCATED: AtomicUsize = AtomicUsize::new(0);
static DEALLOCATED: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for TrackingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let ret = System.alloc(layout);
        if !ret.is_null() {
            ALLOCATED.fetch_add(layout.size(), Ordering::SeqCst);
        }
        ret
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        System.dealloc(ptr, layout);
        DEALLOCATED.fetch_add(layout.size(), Ordering::SeqCst);
    }
}

#[global_allocator]
static GLOBAL: TrackingAllocator = TrackingAllocator;

fn reset_memory_tracking() {
    ALLOCATED.store(0, Ordering::SeqCst);
    DEALLOCATED.store(0, Ordering::SeqCst);
}

fn get_current_memory_usage() -> usize {
    ALLOCATED.load(Ordering::SeqCst) - DEALLOCATED.load(Ordering::SeqCst)
}

#[derive(Debug, Clone)]
struct BenchmarkResult {
    operation: String,
    num_operations: usize,
    avg_time_ns: f64,
    median_time_ns: f64,
    p95_time_ns: f64,
    p99_time_ns: f64,
    max_time_ns: f64,
    peak_memory_bytes: usize,
    final_memory_bytes: usize,
}

fn benchmark_insertions<F>(
    num_ops: usize,
    mut setup: F,
) -> BenchmarkResult
where
    F: FnMut(usize, String),
{
    reset_memory_tracking();
    let mut timings = Vec::with_capacity(num_ops);
    let mut peak_memory = 0;
        
    for i in 0..num_ops {
        let start = Instant::now();
        setup(i, format!("value_{}", i));
        let elapsed = start.elapsed();
        
        timings.push(elapsed.as_nanos() as f64);
        
        let current_mem = get_current_memory_usage();
        if current_mem > peak_memory {
            peak_memory = current_mem;
        }
    }
    
    let final_memory = get_current_memory_usage();
    
    timings.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let avg_time = timings.iter().sum::<f64>() / timings.len() as f64;
    let median_time = timings[timings.len() / 2];
    let p95_time = timings[(timings.len() as f64 * 0.95) as usize];
    let p99_time = timings[(timings.len() as f64 * 0.99) as usize];
    let max_time = timings[timings.len() - 1];
    
    BenchmarkResult {
        operation: "Insert".to_string(),
        num_operations: num_ops,
        avg_time_ns: avg_time,
        median_time_ns: median_time,
        p95_time_ns: p95_time,
        p99_time_ns: p99_time,
        max_time_ns: max_time,
        peak_memory_bytes: peak_memory,
        final_memory_bytes: final_memory,
    }
}

fn benchmark_lookups<F>(
    num_ops: usize,
    keys: &[usize],
    mut lookup: F,
) -> BenchmarkResult
where
    F: FnMut(usize),
{
    let mut timings = Vec::with_capacity(num_ops);    
    
    for &key in keys.iter().cycle().take(num_ops) {
        let start = Instant::now();
        lookup(key);
        let elapsed = start.elapsed();
        timings.push(elapsed.as_nanos() as f64);
    }
    
    let final_memory = get_current_memory_usage();
    
    timings.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let avg_time = timings.iter().sum::<f64>() / timings.len() as f64;
    let median_time = timings[timings.len() / 2];
    let p95_time = timings[(timings.len() as f64 * 0.95) as usize];
    let p99_time = timings[(timings.len() as f64 * 0.99) as usize];
    let max_time = timings[timings.len() - 1];
    
    BenchmarkResult {
        operation: "Lookup".to_string(),
        num_operations: num_ops,
        avg_time_ns: avg_time,
        median_time_ns: median_time,
        p95_time_ns: p95_time,
        p99_time_ns: p99_time,
        max_time_ns: max_time,
        peak_memory_bytes: final_memory,
        final_memory_bytes: final_memory,
    }
}

fn benchmark_deletions<F>(
    keys: &[usize],
    mut delete: F,
) -> BenchmarkResult
where
    F: FnMut(usize),
{
    let num_ops = keys.len();
    let mut timings = Vec::with_capacity(num_ops);
    let initial_memory = get_current_memory_usage();
    let mut peak_memory = initial_memory;
    
    for &key in keys {
        let start = Instant::now();
        delete(key);
        let elapsed = start.elapsed();
        timings.push(elapsed.as_nanos() as f64);
        
        let current_mem = get_current_memory_usage();
        if current_mem > peak_memory {
            peak_memory = current_mem;
        }
    }
    
    let final_memory = get_current_memory_usage();
    
    timings.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let avg_time = timings.iter().sum::<f64>() / timings.len() as f64;
    let median_time = timings[timings.len() / 2];
    let p95_time = timings[(timings.len() as f64 * 0.95) as usize];
    let p99_time = timings[(timings.len() as f64 * 0.99) as usize];
    let max_time = timings[timings.len() - 1];
    
    BenchmarkResult {
        operation: "Delete".to_string(),
        num_operations: num_ops,
        avg_time_ns: avg_time,
        median_time_ns: median_time,
        p95_time_ns: p95_time,
        p99_time_ns: p99_time,
        max_time_ns: max_time,
        peak_memory_bytes: peak_memory,
        final_memory_bytes: final_memory,
    }
}

fn compare_results(traditional: &BenchmarkResult, linear: &BenchmarkResult) {
    assert!(traditional.num_operations == linear.num_operations);
    println!("\n=== COMPARISON: {} ===", traditional.operation);
    println!("\n{:20} {:>15} {:>15} {:>10}", 
             "Metric", "Traditional", "Linear Split", "Speedup");
    println!("{}", "-".repeat(65));
    
    let avg_speedup = traditional.avg_time_ns / linear.avg_time_ns;
    println!("{:20} {:>12.2} ns {:>12.2} ns {:>9.2}x", 
             "Average time",
             traditional.avg_time_ns,
             linear.avg_time_ns,
             avg_speedup);
    
    let med_speedup = traditional.median_time_ns / linear.median_time_ns;
    println!("{:20} {:>12.2} ns {:>12.2} ns {:>9.2}x", 
             "Median time",
             traditional.median_time_ns,
             linear.median_time_ns,
             med_speedup);
    
    let p95_speedup = traditional.p95_time_ns / linear.p95_time_ns;
    println!("{:20} {:>12.2} ns {:>12.2} ns {:>9.2}x", 
             "P95 time",
             traditional.p95_time_ns,
             linear.p95_time_ns,
             p95_speedup);
    
    let p99_speedup = traditional.p99_time_ns / linear.p99_time_ns;
    println!("{:20} {:>12.2} ns {:>12.2} ns {:>9.2}x", 
             "P99 time",
             traditional.p99_time_ns,
             linear.p99_time_ns,
             p99_speedup);
    
    let max_speedup = traditional.max_time_ns / linear.max_time_ns;
    println!("{:20} {:>12.2} ns {:>12.2} ns {:>9.2}x", 
             "Max time",
             traditional.max_time_ns,
             linear.max_time_ns,
             max_speedup);
    
    println!("\n{:20} {:>15} {:>15} {:>10}", 
             "", "Traditional", "Linear Split", "Ratio");
    println!("{}", "-".repeat(65));
    
    let mem_ratio = traditional.peak_memory_bytes as f64 / linear.peak_memory_bytes as f64;
    println!("{:20} {:>12.2} KB {:>12.2} KB {:>9.2}x", 
             "Peak memory",
             traditional.peak_memory_bytes as f64 / 1024.0,
             linear.peak_memory_bytes as f64 / 1024.0,
             mem_ratio);
    
    let final_mem_ratio = traditional.final_memory_bytes as f64 / linear.final_memory_bytes as f64;
    println!("{:20} {:>12.2} KB {:>12.2} KB {:>9.2}x", 
             "Final memory",
             traditional.final_memory_bytes as f64 / 1024.0,
             linear.final_memory_bytes as f64 / 1024.0,
             final_mem_ratio);
}

fn main() {
    println!("=== HashMap Benchmark Suite ===\n");
    
    let num_insertions: usize = 1000000;
    let num_lookups = 5000000;
    
    let mut rng = rand::rng();
    let mut keys: Vec<usize> = (0..num_insertions).map(|i| i * 7).collect();
    keys.shuffle(&mut rng);
    
    let mut keys_to_delete = keys.iter().filter(|_| rand::random::<f32>() > 0.1).cloned().collect::<Vec<_>>();
    keys_to_delete.shuffle(&mut rng);
    
    println!("Benchmarking Traditional HashMap...");
    
    let mut trad_map = BasicHashMap::<usize, String>::new(Some(16), None);
    let trad_insert = benchmark_insertions(
        num_insertions,
        |k, v| {
            trad_map.insert(k, v);
        },
    );
    
    let trad_lookup = benchmark_lookups(
        num_lookups,
        &keys,
        |k| {
            trad_map.get(&k);
        },
    );
    
    let trad_delete = benchmark_deletions(
        &keys_to_delete,
        |k| {
            trad_map.remove(&k);
        },
    );
    
    println!("Benchmarking Linear Split HashMap...");
    
    let mut linear_map = LinearSplitHashMap::<usize, String>::new(Some(16), None);
    let linear_insert = benchmark_insertions(
        num_insertions,
        |k, v| {
            linear_map.insert(k, v);
        },
    );
    
    let linear_lookup = benchmark_lookups(
        num_lookups,
        &keys,
        |k| {
            linear_map.get(&k);
        },
    );
    
    let linear_delete = benchmark_deletions(
        &keys_to_delete,
        |k| {
            linear_map.remove(&k);
        },
    );
    
    compare_results(&trad_insert, &linear_insert);
    compare_results(&trad_lookup, &linear_lookup);
    compare_results(&trad_delete, &linear_delete);
}