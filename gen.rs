use rand;
use std::io::Read;
use std::io::{BufWriter, Write};

mod bpe;
use bpe::*;

// TODO: error handling
pub fn main() {
    let mut args = std::env::args();

    let input = if let Some(input) = args.nth(1) {
        input
    } else {
        eprintln!("Usage: program <INPUT> [OUTPUT]");
        std::process::exit(1);
    };

    let mut limit = 100;

    let mut writer: Box<dyn Write> = if let Some(output) = args.next() {
        let width = 300;
        let height = 187;
        let depth = 255;
        limit = width * height * 3;

        let file = std::fs::File::create(output).unwrap();
        let mut writer = BufWriter::new(file);
        writer
            .write_all(format!("P6 {width} {height} {depth} ").as_bytes())
            .unwrap();
        Box::new(writer)
    } else {
        Box::new(BufWriter::new(std::io::stdout()))
    };
    let vocabulary = vocabulary::load(&input);

    let mut cursor = 0;
    loop {
        let index = (rand::random::<f32>() * (vocabulary.len() - 255) as f32) as usize + 255;
        let token = decode(&[vocabulary[index].0, vocabulary[index].1], &vocabulary);

        writer.write_all(&token).unwrap();
        cursor += token.len();
        if cursor >= limit {
            break;
        }

        if let Some(token) = find_next(index, &vocabulary) {
            writer.write_all(&token).unwrap();
            cursor += token.len();
            if cursor >= limit {
                break;
            }
        }
    }
    writer.flush().unwrap();
}

fn find_next(current: usize, vocabulary: &[(usize, usize)]) -> Option<Vec<u8>> {
    let mut next: Vec<usize> = Vec::new();
    for pair in vocabulary {
        if pair.0 == current {
            next.push(pair.1);
        }
    }
    if !next.is_empty() {
        let index = (rand::random::<f32>() * next.len() as f32) as usize;
        let token = decode(&[vocabulary[index].0, vocabulary[index].1], vocabulary);
        return Some(token);
    }
    None
}
