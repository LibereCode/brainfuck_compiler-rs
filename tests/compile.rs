use brainfuck_compiler::{
    parser::{BrainfuckParse, ParseBrainfuckTokens},
    tokenizer,
};

#[test]
fn simple() {
    let bytes = include_bytes!("data/simple.bf");
    let tokens = tokenizer::get_tokens(bytes);
    let out = Vec::new();
    let input = Vec::from(b"Hello");
    let mut parse = BrainfuckParse::new(tokens, input, out);
    parse.walk_da_bytes().unwrap();

    //println!("{parse:?}");
    //assert_eq!(&parse.output, b"\nK\nK\nK\nK\nK\n");
    assert_eq!(
        str::from_utf8(&parse.output).unwrap(),
        "\nK\nK\nK\nK\nK\nHello"
    );
}
