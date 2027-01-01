mod bpe;
use bpe::*;

fn main2() {
    use std::io::Read;
    let mut fp = std::fs::File::open("test.ppm").unwrap();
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
    let width = String::from_utf8((&buffer[start..end]).to_vec())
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
    let height = String::from_utf8((&buffer[start..end]).to_vec())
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
    let depth = String::from_utf8((&buffer[start..end]).to_vec())
        .expect("has to be a string")
        .parse::<usize>()
        .expect("has to be a number");
    idx = end;

    if !(buffer[idx] as char).is_whitespace() {
        panic!("invalid ppm");
    }
    idx += 1;

    let data = &buffer[idx..];
    println!("Loaded image: {}x{}, {}: {}b", width, height, depth, data.len());

    let mut vocabulary = vocabulary::init();
    let tokens = tokenize_bytes(data, &mut vocabulary);
    println!("Vocabulary size: {}", vocabulary.len());
    vocabulary::save("data/ppm.tbl", &vocabulary);
}

fn main() {
    // let text = "The original version of the algorithm focused on compression. It replaces the highest-frequency pair of bytes with a new byte that was not contained in the initial dataset. A lookup table of the replacements is required to rebuild the initial dataset. The modified version builds 'tokens' (units of recognition) that match varying amounts of source text, from single characters (including single digits or single punctuation marks) to whole words (even long compound words).";
    // let text = "The original version of the algorithm focused on compression.";
    // let text = std::fs::read_to_string("main.rs").unwrap();
    let text = "Бајт (енгл. byte, као другачије написан облик речи bite са значењем 'одгризак') је јединица мере података у рачунарству. Састоји се од одговарајућег броја битова, али као мера није апсолутно стандардизована - бајтови различитих рачунара могу имати различит број битова, нпр. између 4 и 32. Чињенични стандард је, међутим, 8 битова ('октет') и данас је тешко наћи рачунаре са различитом дефиницијом бајта. Реч бајт је скраћеница од енглеских речи by eight и значи „за осам”[1], али је такође скраћеница и од binary term. Разлог за постојање ове јединице информације је практичан. Да би се дефинисала основна величина података довољна за смештање једног слова односно знака интерпункције, али такође и за пренос комуникационим каналима као и ради дефинисања основне адресибилне јединице података. У складу са сложеношћу процесорске архитектуре дефинисана је и основна величина речи којом барата процесор.[2][3] Тако се временом од 8-битног процесора прешло на 16-битне, 32-битне и тренутно на 64-битне. Тако је и величина процесорске речи, ширина адресне линије, регистара и адресибилна јединица за приступ постала значајно већа, међутим још увек сви процесори чувају, компатибилности ради, могућност да баратају појединачним бајтовима. Зато и данас (условно) важи стара дефиниција бајта: Бајт је најмања адресибилна јединица количине података.";
    // let text = &std::fs::read_to_string("data/test.txt").unwrap();

    let mut vocabulary = vocabulary::init();

    let tokens = tokenize(text, &mut vocabulary);
    println!("{}/{}", text.len(), tokens.len());

    // print_tokens(&tokens, &vocabulary);
    // let fixed = decode_string(&tokens, &vocabulary);
    // println!("---\n{}\n{}/{}", fixed, fixed.len(), text.len());

    // dump_vocabulary(&vocabulary);
    let tokens2 = encode(text, &vocabulary);
    print_tokens(&tokens2, &vocabulary);
    let fixed = decode_string(&tokens2, &vocabulary);
    println!("{}", fixed);
    println!("{}/{}", text.len(), tokens2.len());

    assert_eq!(tokens.len(), tokens2.len());
    for i in 0..tokens.len() {
        assert_eq!(tokens[i], tokens2[i]);
    }

    // dump_vocabulary(&vocabulary);

    vocabulary::save("data/test.tbl", &vocabulary);
    let v2 = vocabulary::load("data/test.tbl");
    dump_vocabulary(&v2);
}

fn dump_vocabulary_bytes(vocabulary: &[(usize, usize)]) {
    for i in 0..vocabulary.len() {
        let pair = vocabulary[i];
        if pair.0 != i || pair.1 != 0 {
            let bytes = decode(&[pair.0, pair.1], vocabulary);
            if bytes.len() > 2 {
                println!("{}: [{}] ({})", i, bytes.iter().map(|x| format!("0x{:02x}", x)).collect::<Vec<_>>().join(" "), bytes.len());
            }
        }
    }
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
