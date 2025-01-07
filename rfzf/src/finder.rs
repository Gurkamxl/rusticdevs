// src/finder.rs
use fuzzy_matcher::FuzzyMatcher;
use fuzzy_matcher::skim::SkimMatcherV2;

pub struct Finder {
    items: Vec<String>,
    query: String,
    matches: Vec<(i64, usize)>,
    selected: usize,
    matcher: SkimMatcherV2,
}

impl Finder {
    pub fn new(items: Vec<String>) -> Self {
        let mut finder = Self {
            items,
            query: String::new(),
            matches: Vec::new(),
            selected: 0,
            matcher: SkimMatcherV2::default(),
        };
        finder.update_matches();
        finder
    }

    pub fn append_query(&mut self, c: char) {
        self.query.push(c);
        self.update_matches();
    }

    pub fn pop_query(&mut self) {
        self.query.pop();
        self.update_matches();
    }

    pub fn query(&self) -> &str {
        &self.query
    }

    pub fn matches(&self) -> &[(i64, usize)] {
        &self.matches
    }

    pub fn selected(&self) -> usize {
        self.selected
    }

    pub fn get_item(&self, idx: usize) -> &str {
        &self.items[idx]
    }

    pub fn next_item(&mut self) {
        if !self.matches.is_empty() {
            self.selected = (self.selected + 1) % self.matches.len();
        }
    }

    pub fn previous_item(&mut self) {
        if !self.matches.is_empty() {
            self.selected = self.selected.checked_sub(1).unwrap_or(self.matches.len() - 1);
        }
    }

    pub fn selected_item(&self) -> Option<&str> {
        self.matches.get(self.selected).map(|(_, idx)| self.items[*idx].as_str())
    }

    fn update_matches(&mut self) {
        self.matches.clear();
        if self.query.is_empty() {
            self.matches = self.items
                .iter()
                .enumerate()
                .map(|(idx, _)| (0, idx))
                .collect();
        } else {
            for (idx, item) in self.items.iter().enumerate() {
                if let Some(score) = self.matcher.fuzzy_match(item, &self.query) {
                    self.matches.push((score, idx));
                }
            }
            self.matches.sort_unstable_by_key(|(score, _)| -score);
        }
        self.selected = 0;
    }
}
