use std::collections::HashMap;

pub fn init_vocabulary() -> Vec<(usize, usize)> {
    let mut vocabulary: Vec<(usize, usize)> = Default::default();
    for i in 0..255 {
        vocabulary.push((i, 0));
    }
    vocabulary
}

// TODO: error handling
pub fn save_vocabulary(path: &str, vocabulary: &[(usize, usize)]) -> Result<(), ()> {
    let bytes = vocabulary
        .iter()
        .map(|x| [x.0.to_le_bytes(), x.1.to_le_bytes()])
        .flatten()
        .flatten()
        .collect::<Vec<_>>();
    std::fs::write(path, bytes).unwrap();
    Ok(())
}

// TODO: error handling
pub fn load_vocabulary(path: &str) -> Vec<(usize, usize)> {
    use std::io::Read;
    let mut fp = std::fs::File::open(path).unwrap();
    let mut buffer = Vec::new();
    fp.read_to_end(&mut buffer).unwrap();
    buffer
        .chunks(std::mem::size_of::<usize>() * 2)
        .map(|x| {
            let n = std::mem::size_of::<usize>();
            let l = usize::from_le_bytes(x[0..n].try_into().unwrap());
            let r = usize::from_le_bytes(x[n..n * 2].try_into().unwrap());
            (l, r)
        })
        .collect::<Vec<(usize, usize)>>()
}

pub fn tokenize(text: &str, vocabulary: &mut Vec<(usize, usize)>) -> Vec<usize> {
    let mut tokens: Vec<usize> = text.bytes().map(|x| x as usize).collect();
    loop {
        if tokens.len() < 2 {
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
    }
    tokens
}

pub fn encode(text: &str, vocabulary: &[(usize, usize)]) -> Vec<usize> {
    let mut tokens: Vec<usize> = text.bytes().map(|x| x as usize).collect();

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

pub fn decode(tokens_in: &[usize], vocabulary: &[(usize, usize)]) -> Vec<u8> {
    let mut tokens: Vec<usize> = Default::default();
    for i in tokens_in {
        tokens.push(*i);
    }
    let mut tokens_out: Vec<usize> = Vec::with_capacity(tokens.len());

    let mut done: bool;
    loop {
        done = true;
        for i in &tokens {
            let pair = vocabulary[*i];
            if pair.0 == *i && pair.1 == 0 {
                tokens_out.push(pair.0);
            } else {
                tokens_out.push(pair.0);
                tokens_out.push(pair.1);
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
    String::from_utf8(tokens.iter().map(|x| *x as u8).collect()).unwrap_or_else(|_| {
        tokens
            .iter()
            .map(|x| format!("0x{:02x}", x))
            .collect::<Vec<_>>()
            .join(" ")
    })
}
