# easysearch

[![Crates.io](https://img.shields.io/crates/v/easysearch.svg)](https://crates.io/crates/easysearch)
[![Downloads](https://img.shields.io/crates/d/easysearch.svg)](https://crates.io/crates/easysearch)
[![docs.rs](https://docs.rs/easysearch/badge.svg)](https://docs.rs/easysearch)
[![License](https://img.shields.io/crates/l/easysearch.svg)](LICENSE)

Lightweight fuzzy search library designed for the **Hodoe** project. Finds relevant results even in the presence of typos by combining the Levenshtein distance with a normalized similarity score.

## Algorithm

[Levenshtein distance](https://en.wikipedia.org/wiki/Levenshtein_distance): the minimum number of insertions, deletions, or substitutions needed to transform one string into another. Converted into a similarity score between 0.0 and 1.0.

The comparison uses **partial** similarity: a short query is compared with the candidate's best matching window instead of the entire candidate. "andr" correctly finds "Andre Dubois", even though the two strings have very different lengths.

## Installation

```toml
[dependencies]
easysearch = "0.2"
```

No external dependencies: the library relies only on `std`.

## Quick Start

```rust
use easysearch::{search, SearchConfig};

let candidates = vec!["Jorge", "Andre", "Castro"];
let config = SearchConfig::default();

let results = search("Jroge", &candidates, &config);
// results[0].text == "Jorge", despite the typo
```

## Search for a Short Term in Longer Text

```rust
use easysearch::{search, SearchConfig};

let candidates = vec!["Andre Dubois", "Marie Curie"];
let config = SearchConfig::default();

let results = search("andr", &candidates, &config);
// results[0].text == "Andre Dubois"
```

## Search Structured Objects

`search_by` searches complete structures by indicating which field to compare, while returning the complete original object:

```rust
use easysearch::{search_by, SearchConfig};

struct User { name: String }

let users = vec![
    User { name: "Jorge".to_string() },
    User { name: "Andre".to_string() },
];

let results = search_by("Jroge", &users, |u| &u.name, &SearchConfig::default());
// results[0].item.name == "Jorge"
```

## Customize the Configuration

```rust
use easysearch::SearchConfig;

let config = SearchConfig::default()
    .with_min_similarity(0.6)
    .with_max_results(5)
    .with_case_insensitive(true)
    .with_prefix_bonus(0.2);
```

| Parameter | Purpose | Default |
|---|---|---|
| `min_similarity` | Minimum score (0.0-1.0) for retaining a result | `0.5` |
| `max_results` | Maximum number of results returned | `10` |
| `case_insensitive` | Ignores case in comparisons | `true` |
| `prefix_bonus` | Score bonus if the candidate starts with the query | `0.15` |

## Complete Example

```bash
cargo run --example search_demo
```

## Performance Note

The Levenshtein distance has O(n×m) complexity per comparison, and `partial_similarity` repeats this comparison for every possible position in the candidate when the query is shorter, making it more expensive than a direct comparison. For very large candidate lists (several tens of thousands), consider preliminary filtering (for example, database prefix search) before applying `easysearch` to a smaller subset.

## Version History

- **0.1.0**: Initial release with `search`, `search_by`, `levenshtein_distance`, `similarity`, and `partial_similarity` for searching short terms in longer text.

## 🛡️ License

Licensed under either of:

    MIT license (http://opensource.org/licenses/MIT)

    Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0)

at your option.

## 🦅 About

Developed by Jorge Andre Castro.