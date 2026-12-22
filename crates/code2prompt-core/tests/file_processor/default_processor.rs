use code2prompt_core::file_processor::*;
use std::path::PathBuf;

#[test]
fn valid_utf8() {
    let processor = DefaultTextProcessor;
    let content = b"Hello, world!";
    let result = processor
        .process(content, &PathBuf::from("test.txt"))
        .unwrap();
    assert_eq!(result, "Hello, world!");
}

#[test]
fn invalid_utf8() {
    let processor = DefaultTextProcessor;
    let content = b"Hello\xFF\xFEworld";
    let result = processor
        .process(content, &PathBuf::from("test.txt"))
        .unwrap();
    assert!(result.contains("Hello"));
    assert!(result.contains("world"));
}

#[test]
fn gb2312_encoding_detection() {
    let processor = DefaultTextProcessor;

    // 1. Create the byte sequence for "GB2312 test: "
    let mut content = b"GB2312 test: ".to_vec();

    // 2. Append "你好" encoded in GB2312 MANY TIMES.
    // Heuristic detectors need enough data (usually 100+ bytes) to be accurate.
    // '你' = 0xC4 0xE3
    // '好' = 0xBA 0xC3
    let chinese_word = [0xC4, 0xE3, 0xBA, 0xC3];

    // Repeat it 25 times to ensure the detector picks it up
    for _ in 0..25 {
        content.extend_from_slice(&chinese_word);
    }

    // 3. Process
    let result = processor
        .process(&content, &PathBuf::from("chinese.txt"))
        .unwrap();

    // 4. Assert that it was decoded back to UTF-8 correctly
    // If the processor works, it should turn those hex bytes back into "你好"
    assert!(result.contains("你好"));
}
