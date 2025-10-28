use std::collections::HashMap;
use std::fs;

fn analyze_text(text: &str) -> TextStats {
    let words: Vec<&str> = text.split_whitespace().collect();
    let word_count = words.len();
    let char_count = text.chars().count();
    let line_count = text.lines().count();

    let mut word_freq: HashMap<String, usize> = HashMap::new();
    for word in words {
        let word = word.to_lowercase();
        *word_freq.entry(word).or_insert(0) += 1;
    }

    TextStats {
        word_count,
        char_count,
        line_count,
        word_freq,
    }
}

struct TextStats {
    word_count: usize,
    char_count: usize,
    line_count: usize,
    word_freq: HashMap<String, usize>,
}

fn main() -> Result<(), std::io::Error> {
    
    let content = fs::read_to_string("sample.txt")?;
    let stats = analyze_text(&content);

    println!("Words: {}", stats.word_count);
    println!("Characters: {}", stats.char_count);
    println!("Lines: {}", stats.line_count);
    println!("\nTop 5 words:");

    let mut freq_vec: Vec<_> = stats.word_freq.iter().collect();
    freq_vec.sort_by(|a, b| b.1.cmp(a.1));

    for (word, count) in freq_vec.iter().take(5) {
        println!("{}: {}", word, count);
    }
    Ok(())
}
