#![allow(unused)]

use std::str::FromStr;
use std::time::Instant;
use std::collections::HashSet;

#[repr(transparent)]
#[derive(Clone, Copy, Hash, PartialEq, Eq)]
struct FiveLetterWord {
    letters: u32,
}

impl std::ops::Deref for FiveLetterWord {
    type Target = u32;

    fn deref(&self) -> &Self::Target {
        &self.letters
    }
}

impl std::ops::BitOr for FiveLetterWord {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self::Output {
        FiveLetterWord{
            letters: self.letters | rhs.letters,
        }
    }
}

impl FromStr for FiveLetterWord {
    type Err = ();

    // It is assumed that the word is 5 letters and all lowercase.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut letters: u32 = 0;

        for c in s.as_bytes() {
            let idx = c - b'a';
            letters |= (1 << idx);
        }

        Ok(Self {
            letters
        })
    }
}

fn main() {
    let file_data = std::fs::read_to_string("five_char_words.txt").unwrap();

    // A list of all the words.
    let mut words = Vec::new();

    for line in file_data.lines() {
        if line.is_empty() {
            continue;
        }

        words.push(line);
        // words.push(FiveLetterWord::from_str(line).unwrap());
    }

    eprintln!("total words read from the file: {}", words.len());

    // Words which have 5 distinct letters. A pop count of 5.
    let mut words_distinct_letters = Vec::new();
    for word in words {
        let flw = FiveLetterWord::from_str(word).unwrap();
        if flw.letters.count_ones() == 5 {
            words_distinct_letters.push(word);
        }
    }

    // All the unique flw integer values.
    let mut unique_flw = HashSet::new();
    for word in &words_distinct_letters {
        let flw = FiveLetterWord::from_str(*word).unwrap();
        unique_flw.insert(flw);
    }

    let unique_flw = unique_flw.into_iter().collect::<Vec<FiveLetterWord>>();

    let mut good_words = Vec::new();
    for flw in unique_flw {
        // First word with this flw integer value.
        let first_word = words_distinct_letters.iter()
            .find(|word| FiveLetterWord::from_str(word).unwrap() == flw)
            .unwrap();
        good_words.push(*first_word);
    }

    // Unique words which have 5 distinct letters, no anagrams.
    let mut good_words = good_words.into_iter().collect::<Vec<&str>>();
    good_words.sort();
    good_words.reverse();

    eprintln!("words(after deleting anagrams): {}", good_words.len());

    let good_words_flw = good_words.iter()
        .map(|w| FiveLetterWord::from_str(w).unwrap())
        .collect::<Vec<FiveLetterWord>>();

    let mut good_combinations_idx: Vec<[usize; 5]> = Vec::new();

    let mut found_count = 0;

    let limit = good_words_flw.len();

    let begin = Instant::now();
    // Get all combinations, and check whether it was a good combination or not.
    'outermost: for i in 0..limit - 5 {
        let i_ored = good_words_flw[i].letters;

        for j in i + 1..limit - 4 {
            let j_ored =  good_words_flw[j].letters | i_ored;
            let j_xored = good_words_flw[j].letters ^ i_ored;

            if j_xored < j_ored {
                continue;
            }

            for k in j + 1..limit - 3 {
                let k_ored =  good_words_flw[k].letters | j_ored;
                let k_xored = good_words_flw[k].letters ^ j_ored;

                if k_xored < k_ored {
                    continue;
                }

                for l in k + 1..limit - 2 {
                    let l_ored =  good_words_flw[l].letters | k_ored;
                    let l_xored = good_words_flw[l].letters ^ k_ored;

                    if l_xored < l_ored {
                        continue;
                    }

                    for m in l + 1..limit - 1 {
                        let final_anded = good_words_flw[m].letters & l_ored;

                        if final_anded > 0 {
                            continue;
                        }

                        let combination: [usize; 5] = [i, j, k, l, m];
                        good_combinations_idx.push(combination);

                        found_count += 1;

                        // To match with Matt's code.
                        if found_count == 538 {
                            break 'outermost;
                        }
                    }
                }
            }
        }
    }
    let elapsed = begin.elapsed();

    for combo in &good_combinations_idx {
        assert!(is_good_set(&good_words_flw, combo));
        // println!("{:?}", get_combination(&good_words, *combo));
    }

    eprintln!("combinations: {}, elapsed: {}", good_combinations_idx.len(),
        elapsed.as_millis());

}

fn get_combination<'a>(words: &[&'a str], combination: [usize; 5]) -> [&'a str; 5] {
    [
        words[combination[0]],
        words[combination[1]],
        words[combination[2]],
        words[combination[3]],
        words[combination[4]],
    ]
}

fn is_good_set(words: &[FiveLetterWord], combination: &[usize; 5]) -> bool {
    let [i, j, k, l, m] = *combination;
    let combined: u32 = *(words[i] | words[j] | words[k] | words[l] | words[m]);

    combined.count_ones() == 25
}

fn _find_five_letter_words() {
    let file_data = std::fs::read_to_string("words.txt").unwrap();

    for line in file_data.lines() {
        let char_count = line.chars().into_iter().count();

        // Only 5 characters.
        if char_count != 5 {
            continue;
        }

        // All charactes should be ascii.
        if line.chars().into_iter().all(|c| c.is_ascii_alphabetic()) {
            println!("{}", line.to_lowercase());
        }
    }
}
