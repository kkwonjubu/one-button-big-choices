//! G13 acceptance check 6 (docs/spec/G13_menu_board.md, section 8), Frontline Swap side: the game
//! name of the menu and scoreboard pages is the title word of this game, and the seed the pages rank
//! is the default seed of this game.

use std::path::PathBuf;

fn repo(path: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..").join(path)
}

fn read(path: &str) -> String {
    std::fs::read_to_string(repo(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn word(path: &str, key: &str) -> String {
    read(path)
        .lines()
        .find_map(|l| l.strip_prefix(key).and_then(|r| r.strip_prefix('\t')))
        .unwrap_or_else(|| panic!("{path}: no word {key}"))
        .to_string()
}

#[test]
fn check6_game_name_and_the_frontline_swap_seed() {
    for lang in ["en", "ko"] {
        let page = word(&format!("page_words/menu_board_words_{lang}.tsv"), "name_fs");
        let game = word(&format!("games/frontline-swap/src/words_{lang}.tsv"), "title");
        assert_eq!(page, game, "{lang}: name_fs is the title word of this game");
    }
    for path in ["web/index.html", "web/board.html"] {
        let html = read(path);
        let open = html.find("\"seeds\": {\n").unwrap_or_else(|| panic!("{path}: the seeds"));
        let seeds = &html[open..open + html[open..].find('}').unwrap()];
        let lines: Vec<&str> = seeds.lines().skip(1).collect();
        assert_eq!(lines.len(), 2, "{path}: two seeds");
        assert_eq!(lines[1], format!("\"frontline-swap\": {}", frontline_swap::DEFAULT_SEED), "{path}: the seed of Frontline Swap");
    }
    println!("check6 Frontline Swap: name_fs = the title word in both languages; frontline-swap seed {} in both pages", frontline_swap::DEFAULT_SEED);
}
