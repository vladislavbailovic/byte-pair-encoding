use std::collections::HashMap;

pub mod vocabulary;

pub fn tokenize(text: &str, vocabulary: &mut Vec<(usize, usize)>) -> Vec<usize> {
    tokenize_bytes(&text.bytes().collect::<Vec<_>>(), vocabulary)
}

pub fn tokenize_bytes(bytes: &[u8], vocabulary: &mut Vec<(usize, usize)>) -> Vec<usize> {
    let mut tokens: Vec<usize> = bytes.iter().map(|x| *x as usize).collect();
    let mut attempt = 0;
    let mut now = std::time::Instant::now();
    let limit = 100000;
    let original = tokens.len();
    loop {
        if tokens.len() < 2 {
            break;
        }
        if attempt > limit {
            break;
        }

        let mut freqs: HashMap<(usize, usize), i32> = Default::default();
        for i in 0..tokens.len() - 1 {
            let pair = (tokens[i], tokens[i + 1]);
            let count = freqs.entry(pair).or_insert(0);
            *count += 1;
        }
        let mut histogram: Vec<_> = freqs.iter().collect();
        // Stable ordering is significant
        histogram.sort_by(|a, b| b.1.cmp(a.1).then_with(|| a.0.cmp(b.0)));
        if let Some((dst, count)) = histogram.first() {
            if **count <= 1 {
                break;
            }
            vocabulary.push((dst.0, dst.1));
            let mut tokens_out: Vec<usize> = Vec::with_capacity(tokens.len());
            let mut idx = 0;
            while idx < tokens.len() {
                if idx + 1 < tokens.len() && tokens[idx] == dst.0 && tokens[idx + 1] == dst.1 {
                    tokens_out.push(vocabulary.len() - 1);
                    idx += 2;
                } else {
                    tokens_out.push(tokens[idx]);
                    idx += 1;
                }
            }
            std::mem::swap(&mut tokens, &mut tokens_out);
            tokens_out.clear();
        } else {
            break;
        }
        attempt += 1;
        if attempt % 100 == 0 {
            let compression = (1.0 - (tokens.len() as f32 / original as f32)) * 100.0;
            let elapsed_time = now.elapsed();
            eprintln!(
                "Attempt {}, tokens: {} (compression: {}%) - {}s",
                attempt,
                tokens.len(),
                compression,
                elapsed_time.as_secs_f32()
            );
            now = std::time::Instant::now();
        }
    }
    tokens
}

pub fn encode(text: &[u8], vocabulary: &[(usize, usize)]) -> Vec<usize> {
    let mut tokens: Vec<usize> = text.iter().map(|x| *x as usize).collect();

    for (token_idx, token) in vocabulary.iter().enumerate() {
        let mut tokens_out: Vec<usize> = Vec::with_capacity(tokens.len());
        let mut idx = 0;
        while idx < tokens.len() {
            if idx + 1 < tokens.len() && token.0 == tokens[idx] && token.1 == tokens[idx + 1] {
                tokens_out.push(token_idx);
                idx += 2;
            } else {
                tokens_out.push(tokens[idx]);
                idx += 1;
            }
        }
        std::mem::swap(&mut tokens, &mut tokens_out);
        tokens_out.clear();
    }

    tokens
}

pub fn encode_string(text: &str, vocabulary: &[(usize, usize)]) -> Vec<usize> {
    encode(text.as_bytes(), vocabulary)
}

pub fn decode(tokens_in: &[usize], vocabulary: &[(usize, usize)]) -> Vec<u8> {
    let mut tokens: Vec<usize> = Default::default();
    for i in tokens_in {
        tokens.push(*i);
    }
    // println!("> {:?}", tokens);
    let mut tokens_out: Vec<usize> = Vec::with_capacity(tokens.len());

    let mut done: bool;
    loop {
        // println!("\t> {:?}", tokens);
        done = true;
        for i in &tokens {
            if *i == 0 {
                continue;
            }
            let pair = vocabulary[*i];
            // println!("\t\t{}: {:?}", i, pair);
            if pair.0 == *i && pair.1 == 0 {
                // println!("\t\t\tpushed {} ({})", pair.0, pair.0 as u8 as char);
                tokens_out.push(pair.0);
            } else {
                tokens_out.push(pair.0);
                // println!("\t\t\tpushed {}", pair.0);
                tokens_out.push(pair.1);
                // println!("\t\t\tpushed {}", pair.1);
                done = false;
            }
        }
        std::mem::swap(&mut tokens, &mut tokens_out);
        tokens_out.clear();
        if done {
            break;
        }
    }
    tokens.iter().map(|x| *x as u8).collect()
}

pub fn decode_string(tokens_in: &[usize], vocabulary: &[(usize, usize)]) -> String {
    let tokens = decode(tokens_in, vocabulary);
    String::from_utf8(tokens.iter().map(|x| *x).collect()).unwrap_or_else(|_| {
        tokens
            .iter()
            .map(|x| format!("0x{:02x}", x))
            .collect::<Vec<_>>()
            .join(" ")
    })
}
