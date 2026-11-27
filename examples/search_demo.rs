// Copyright (C) 2026 Jorge Andre Castro
//
// Example: fuzzy search in a list of names, with intentional typos to
// illustrate the algorithm's tolerance.
//
// Run with: cargo run --example search_demo

use easysearch::{search, SearchConfig};

fn main() {
    let candidates = vec![
        "Jorge Andre Castro",
        "Andre Dubois",
        "Marie Curie",
        "Jorge Luis Borges",
        "Sophie Marceau",
    ];

    let config = SearchConfig::default();

    let queries = ["Jroge", "andr", "borgess", "xyz"];

    println!("=========================================================");
    println!("   EXAMPLE: Fuzzy Search with EasySearch                   ");
    println!("=========================================================\n");

    for query in queries {
        println!("Search: \"{query}\"");
        let results = search(query, &candidates, &config);

        if results.is_empty() {
            println!("  (no sufficiently relevant result)\n");
            continue;
        }

        for result in &results {
            println!("  {:.2} -> {}", result.score, result.text);
        }
        println!();
    }
}