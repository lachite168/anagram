use std::collections::HashMap;
use std::env;
use std::fs::File;
use std::io::{BufRead, BufReader, BufWriter, Write};

// 受け取った文字列のスコアを返す
fn score_check(s: &str) -> u32 {
    s.chars()
        .map(|c| match c {
            'a' | 'e' | 'h' | 'i' | 'n' | 'o' | 'r' | 's' | 't' => 1,
            'c' | 'd' | 'l' | 'm' | 'u' => 2,
            'b' | 'f' | 'g' | 'p' | 'v' | 'w' | 'y' => 3,
            'j' | 'k' | 'q' | 'x' | 'z' => 4,
            _ => 0, // 念のためアルファベット以外は0とする
        })
        .sum()
}

// 辞書と照らし合わせる処理（入力文字数が13より大きければこっち）
fn linear_check(
    count_char_list: &[HashMap<char, usize>],
    dictionary: &[(String, String, HashMap<char, usize>)],
    out_file: &str,
) {
    let file = File::create(out_file).expect("Unable to create output file");
    let mut f_out = BufWriter::new(file);

    for chars in count_char_list {
        let mut max_score = 0;
        let mut max_anagram = String::new();

        for (_sorted_word, orig_word, dict_chars) in dictionary {
            // Pythonの set(tuple[2]).issubset(set(chars)) と各文字数の比較ロジック
            let mut is_subset = true;
            for (c, &count) in dict_chars {
                if chars.get(c).copied().unwrap_or(0) < count {
                    is_subset = false;
                    break;
                }
            }

            if is_subset {
                let score = score_check(orig_word);
                if score > max_score {
                    max_score = score;
                    max_anagram = orig_word.clone();
                }
            }
        }

        if max_score == 0 {
            writeln!(f_out, "No anagram").unwrap();
        } else {
            writeln!(f_out, "{}", max_anagram).unwrap();
        }
    }
}

// ランダム文字列の入ったファイルを受け取ったらその中の各文字列の文字の個数を辞書にしてリスト化したものを返す
fn make_count_char_list(random_word_file: &str) -> Vec<HashMap<char, usize>> {
    let file = File::open(random_word_file).expect("Unable to open random word file");
    let reader = BufReader::new(file);
    let mut count_char_list = Vec::new();

    for line in reader.lines() {
        let s = line.expect("Failed to read line");
        let mut chars: Vec<char> = s.trim().chars().collect();
        chars.sort_unstable(); // 昇順にソート

        let mut count_char = HashMap::new();
        for c in chars {
            *count_char.entry(c).or_insert(0) += 1;
        }
        count_char_list.push(count_char);
    }
    count_char_list
}

// 与えられた辞書から新しい辞書（昇順の文字列, 元の文字列, 文字列に含まれる文字の個数の辞書）を作り返す
fn make_new_dictionary(dictionary_file: &str) -> Vec<(String, String, HashMap<char, usize>)> {
    let file = File::open(dictionary_file).expect("Unable to open dictionary file");
    let reader = BufReader::new(file);
    let mut new_dictionary = Vec::new();

    for line in reader.lines() {
        let word = line.expect("Failed to read line");
        let word = word.trim().to_string();

        let mut chars: Vec<char> = word.chars().collect();
        chars.sort_unstable();
        let sorted_word: String = chars.into_iter().collect();

        let mut count_char_dic = HashMap::new();
        for c in sorted_word.chars() {
            *count_char_dic.entry(c).or_insert(0) += 1;
        }

        new_dictionary.push((sorted_word, word, count_char_dic));
    }
    // 先頭の要素で昇順にソート
    new_dictionary.sort_by(|a, b| a.0.cmp(&b.0));
    new_dictionary
}

// 文字数辞書を持たない新しい辞書を作る (方法1用)
fn make_new_dictionary_without_char_dic(dictionary_file: &str) -> Vec<(String, String)> {
    let file = File::open(dictionary_file).expect("Unable to open dictionary file");
    let reader = BufReader::new(file);
    let mut new_dictionary = Vec::new();

    for line in reader.lines() {
        let word = line.expect("Failed to read line");
        let word = word.trim().to_string();

        let mut chars: Vec<char> = word.chars().collect();
        chars.sort_unstable();
        let sorted_word: String = chars.into_iter().collect();

        new_dictionary.push((sorted_word, word));
    }
    new_dictionary.sort_by(|a, b| a.0.cmp(&b.0));
    new_dictionary
}

// itertools.combinations の代替として、与えられた文字列の組み合わせ全通りを列挙 (方法1用)
fn char_combinations(s: &str) -> Vec<String> {
    let chars: Vec<char> = s.trim().chars().collect();
    let n = chars.len();
    let mut ret = Vec::new();

    // bit全探索を用いて全ての組み合わせ（部分集合）を生成
    for i in 0..(1 << n) {
        let mut combo = String::new();
        for j in 0..n {
            if (i & (1 << j)) != 0 {
                combo.push(chars[j]);
            }
        }
        ret.push(combo);
    }
    ret
}

// 二分探索で辞書を探索する、見つかったアナグラムを返す (方法1用)
fn bin_search(word: &str, lst: &mut Vec<(String, String)>) -> Vec<String> {
    let mut ans = Vec::new();

    loop {
        let mut left = 0isize;
        let mut right = lst.len() as isize - 1;
        let mut found_index = -1;

        // Python元の独特な探索ロジック（left == right + 2 で発見）をそのまま再現
        while right >= left {
            let mid = (right + left) / 2;
            let mid_word = &lst[mid as usize].0;

            if word <= mid_word.as_str() {
                right = mid - 1;
            }
            if word >= mid_word.as_str() {
                left = mid + 1;
            }

            if left == right + 2 {
                // 見つかった
                found_index = mid;
                break;
            }
        }

        if found_index != -1 {
            let idx = found_index as usize;
            ans.push(lst[idx].1.clone());
            lst.remove(idx); // 見つけた要素をリストから削除して再検索（元のdel lst[mid]に該当）
        } else {
            break;
        }
    }

    ans
}

// 方法2のやり方 (圧倒的に速い方)
fn better_solution2(random_word_file: &str, out_file: &str, dictionary: &str) {
    let new_dictionary = make_new_dictionary(dictionary);
    let count_char_list = make_count_char_list(random_word_file);
    linear_check(&count_char_list, &new_dictionary, out_file);
}

// 方法1のやり方 (参考)
#[allow(dead_code)]
fn better_solution1(random_word_file: &str, out_file: &str, dictionary: &str) {
    let file = File::open(random_word_file).expect("Unable to open random word file");
    let reader = BufReader::new(file);
    let out_file_path = File::create(out_file).expect("Unable to create output file");
    let mut f_out = BufWriter::new(out_file_path);

    let mut new_dictionary = make_new_dictionary_without_char_dic(dictionary);

    for line in reader.lines() {
        let s = line.expect("Failed to read line");
        let words_lst = char_combinations(&s);
        let mut ret_lst = Vec::new();

        for w in words_lst {
            let mut chars: Vec<char> = w.chars().collect();
            chars.sort_unstable();
            let sorted_w: String = chars.into_iter().collect();

            let ret = bin_search(&sorted_w, &mut new_dictionary);
            if !ret.is_empty() {
                ret_lst.extend(ret);
            }
        }

        let mut max_score = 0;
        let mut max_anagram = String::new();

        for anagram in &ret_lst {
            let score = score_check(anagram);
            if score > max_score {
                max_score = score;
                max_anagram = anagram.clone();
            }
        }

        if !ret_lst.is_empty() {
            writeln!(f_out, "{}", max_anagram).unwrap();
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 3 {
        eprintln!("Usage: {} <infile> <outfile>", args[0]);
        std::process::exit(1);
    }

    // args[1]: 調べたい単語が入ったファイル(infile)
    // args[2]: 出力先ファイル(outfile)

    // やり方2通り(2のほうが圧倒的に速い)
    // better_solution1(&args[1], &args[2], "words.txt");
    better_solution2(&args[1], &args[2], "words.txt");
}

// cargo r -r in.txt out.txt
