use std::{
    fs::{self, File},
    io::{BufRead, BufReader},
    iter::repeat_n,
};

use converter::Input;
use glob::glob;
use rustc_hash::{FxHashMap, FxHashSet};

pub fn main() {
    let Input { to_file_name, from_glob } = Input::get();
    let mut map = FxHashMap::<String, (Vec<(u64, String)>, FxHashSet<String>)>::default();
    for reader in from_glob
        .into_iter()
        .flat_map(|glob_str| glob(&glob_str).expect("错误的 glob"))
        .map(|n| n.expect("错误的 path"))
        .map(|path| File::open(path).expect("打不开"))
        .map(|f| BufReader::new(f))
    {
        let mut flag: u8 = 0;
        for line in reader.lines() {
            let line = line.expect("读不了了");
            if flag != 2 && (line.find("---").is_some() || line.find("...").is_some()) {
                flag += 1;
                continue;
            }
            if line.starts_with("#") || line.is_empty() || flag != 2 {
                continue;
            }
            let [word, keys, count] = line
                .split("\t")
                .collect::<Vec<&str>>()
                .try_into()
                .expect("错误行");
            let key = keys
                .split(" ")
                .map(|n| n.split(";").next().unwrap())
                .collect::<Vec<&str>>()
                .join("");
            let words = map.entry(key).or_insert((Vec::new(), FxHashSet::default()));
            if words.1.get(word).is_some() {
                continue;
            }
            words.1.insert(String::from(word));
            words
                .0
                .push((count.parse().expect("无法变成u128"), String::from(word)));
        }
    }
    let mut key_list = Vec::with_capacity(map.len());
    for (_, (words, _)) in map.iter_mut() {
        words.sort_unstable_by(|a, b| b.cmp(a));
    }
    for (key, (words, _)) in map.iter() {
        let max = words.iter().map(|(count, _)| *count).max().unwrap_or(0);
        key_list.push((max, key));
    }
    key_list.sort_unstable_by(|a, b| b.cmp(a));
    let count_info = key_list
        .iter()
        .map(|(n, key)| format!("{key} {n}\n"))
        .collect::<String>();
    let dict_lines = key_list
        .into_iter()
        .map(|(_, key)| {
            let (words, _) = map.get(key).unwrap();
            repeat_n(key.as_str(), 1)
                .chain(words.iter().flat_map(|(_, word)| [" ", word.as_str()]))
                .collect::<String>()
        })
        .collect::<Vec<_>>();
    let to_file_dict = format!("{to_file_name}.txt");
    let to_file_count = format!("{to_file_name}.count.txt");
    fs::write(to_file_dict, dict_lines.join("\n")).expect("");
    fs::write(to_file_count, count_info).expect("");
}
