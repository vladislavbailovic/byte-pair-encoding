use std::io::Read;
use rand;

mod bpe;
use bpe::*;

// TODO: error handling
pub fn main() {
    let vocabulary = vocabulary::load("data/metamorphosis.tbl");

    for i in 0..100 {
        let index = (rand::random::<f32>() * vocabulary.len() as f32) as usize;
        let pair = vocabulary[index];

        let s = decode_string(&[pair.0, pair.1], &vocabulary);
        print!("{s}");
    }
    println!();
}

