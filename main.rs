use std::io::Read;

mod bpe;
use bpe::*;

fn main() {
    // let text = "The original version of the algorithm focused on compression.";
    // let text = "Бајт (енгл. byte, као другачије написан облик речи bite са значењем 'одгризак') је јединица мере података у рачунарству. Састоји се од одговарајућег броја битова, али као мера није апсолутно стандардизована - бајтови различитих рачунара могу имати различит број битова, нпр. између 4 и 32. Чињенични стандард је, међутим, 8 битова ('октет') и данас је тешко наћи рачунаре са различитом дефиницијом бајта. Реч бајт је скраћеница од енглеских речи by eight и значи „за осам”[1], али је такође скраћеница и од binary term. Разлог за постојање ове јединице информације је практичан. Да би се дефинисала основна величина података довољна за смештање једног слова односно знака интерпункције, али такође и за пренос комуникационим каналима као и ради дефинисања основне адресибилне јединице података. У складу са сложеношћу процесорске архитектуре дефинисана је и основна величина речи којом барата процесор.[2][3] Тако се временом од 8-битног процесора прешло на 16-битне, 32-битне и тренутно на 64-битне. Тако је и величина процесорске речи, ширина адресне линије, регистара и адресибилна јединица за приступ постала значајно већа, међутим још увек сви процесори чувају, компатибилности ради, могућност да баратају појединачним бајтовима. Зато и данас (условно) важи стара дефиниција бајта: Бајт је најмања адресибилна јединица количине података.";
    let mut args = std::env::args();

    let text = if let Some(input) = args.nth(1) {
        let x = std::fs::read_to_string(input).unwrap();
        x.into_bytes()
    } else {
        eprintln!("Missing input file");
        eprintln!("Usage: program <INPUT> <OUTPUT>");
        std::process::exit(1);
    };
    let output = if let Some(output) = args.next() {
        output
    } else {
        eprintln!("Missing output file");
        eprintln!("Usage: program <INPUT> <OUTPUT>");
        std::process::exit(1);
    };

    let mut vocabulary = vocabulary::init();

    let tokens = tokenize_bytes(&text, &mut vocabulary);
    let tokens2 = encode(&text, &vocabulary);

    assert_eq!(tokens.len(), tokens2.len());
    for i in 0..tokens.len() {
        assert_eq!(tokens[i], tokens2[i]);
    }

    vocabulary::save(&output, &vocabulary);
    println!("Saved {} pairs to {}", vocabulary.len(), output);
}

fn dump_vocabulary(vocabulary: &[(usize, usize)]) {
    for i in 0..vocabulary.len() {
        let pair = vocabulary[i];
        if pair.0 != i || pair.1 != 0 {
            println!("{}: [{}]", i, decode_string(&[pair.0, pair.1], vocabulary));
        }
    }
}

fn print_tokens(tokens: &[usize], vocabulary: &[(usize, usize)]) {
    for i in tokens {
        let pair = vocabulary[*i];
        if pair.0 == *i && pair.1 == 0 {
            print!("{}", pair.0 as u8 as char);
        } else {
            print!("[{}]", i);
        }
    }
    println!();
}

fn main2() {
    let mut fp = std::fs::File::open("image.ppm").unwrap();
    let mut buffer = Vec::new();
    fp.read_to_end(&mut buffer).unwrap();

    // https://paulbourke.net/dataformats/ppm/
    let mut idx = 0;
    if 'P' != buffer[idx] as char {
        panic!("invalid ppm");
    }
    idx += 1;

    if '6' != buffer[idx] as char {
        panic!("invalid ppm");
    }
    idx += 1;

    if !(buffer[idx] as char).is_whitespace() {
        panic!("invalid ppm");
    }
    idx += 1;

    let start = idx;
    let mut end = idx;
    while !(buffer[end] as char).is_whitespace() {
        end += 1;
    }
    let width = String::from_utf8((buffer[start..end]).to_vec())
        .expect("has to be a string")
        .parse::<usize>()
        .expect("has to be a number");
    idx = end;

    if !(buffer[idx] as char).is_whitespace() {
        panic!("invalid ppm");
    }
    idx += 1;

    let start = idx;
    let mut end = idx;
    while !(buffer[end] as char).is_whitespace() {
        end += 1;
    }
    let height = String::from_utf8((buffer[start..end]).to_vec())
        .expect("has to be a string")
        .parse::<usize>()
        .expect("has to be a number");
    idx = end;

    if !(buffer[idx] as char).is_whitespace() {
        panic!("invalid ppm");
    }
    idx += 1;

    let start = idx;
    let mut end = idx;
    while !(buffer[end] as char).is_whitespace() {
        end += 1;
    }
    let depth = String::from_utf8((buffer[start..end]).to_vec())
        .expect("has to be a string")
        .parse::<usize>()
        .expect("has to be a number");
    idx = end;

    if !(buffer[idx] as char).is_whitespace() {
        panic!("invalid ppm");
    }
    idx += 1;

    let data = &buffer[idx..];
    println!(
        "Loaded image: {}x{}, {}: {}b",
        width,
        height,
        depth,
        data.len()
    );

    let mut vocabulary = vocabulary::init();
    let tokens = tokenize_bytes(data, &mut vocabulary);
    println!("Vocabulary size: {}", vocabulary.len());
    vocabulary::save("data/ppm.tbl", &vocabulary);
}
