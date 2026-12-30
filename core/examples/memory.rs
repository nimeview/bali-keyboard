//! Сколько памяти занимает загруженный словарь. cargo run --release -p aksara-core --example memory
use aksara_core::{lexicon::Lexicon, session::Session};
use std::{
    alloc::{GlobalAlloc, Layout, System},
    sync::atomic::{AtomicUsize, Ordering::Relaxed},
    time::Instant,
};

struct Counting;
static NOW: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let now = NOW.fetch_add(l.size(), Relaxed) + l.size();
        PEAK.fetch_max(now, Relaxed);
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        NOW.fetch_sub(l.size(), Relaxed);
        unsafe { System.dealloc(p, l) }
    }
}
#[global_allocator]
static A: Counting = Counting;

fn main() {
    let read = |p: &str| std::fs::read_to_string(format!("data/packs/{p}")).unwrap();
    let start = Instant::now();
    let session = {
        let (a, b, c) = (read("wiki/lexicon.tsv"), read("kamus/lexicon.tsv"), read("wiki/bigrams.tsv"));
        let mut lex = Lexicon::from_packs(&[&a, &b]);
        lex.load_bigrams(&c);
        println!("слов {}", lex.len());
        Session::new(lex)
    };
    let mb = |n: usize| n as f64 / 1e6;
    println!("занято {:.1} МБ, пик {:.1} МБ, загрузка {:?}", mb(NOW.load(Relaxed)), mb(PEAK.load(Relaxed)), start.elapsed());
    std::hint::black_box(&session);
}
