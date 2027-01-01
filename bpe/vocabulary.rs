use std::io::Read;

pub fn init() -> Vec<(usize, usize)> {
    let mut vocabulary: Vec<(usize, usize)> = Default::default();
    for i in 0..=255 {
        vocabulary.push((i, 0));
    }
    vocabulary
}

// TODO: error handling
pub fn save(path: &str, vocabulary: &[(usize, usize)]) -> Result<(), ()> {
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
pub fn load(path: &str) -> Vec<(usize, usize)> {
    let mut fp = std::fs::File::open(path).unwrap();
    let mut buffer = Vec::new();
    fp.read_to_end(&mut buffer)
        .expect("loading the raw file data");
    buffer
        .chunks(std::mem::size_of::<usize>() * 2)
        .map(|x| {
            let n = std::mem::size_of::<usize>();
            let l = usize::from_le_bytes(x[0..n].try_into().expect("pasing left"));
            let r = usize::from_le_bytes(x[n..n * 2].try_into().expect("parsing right"));
            (l, r)
        })
        .collect::<Vec<(usize, usize)>>()
}
