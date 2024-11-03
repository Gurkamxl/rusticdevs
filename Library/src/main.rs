struct Book {
    title: String,
    author: String,
    year: u16,
}

fn main() {
    let mut library = vec![
        Book {
            title: String::from("Smash Kart"),
            author: String::from("UncleJohn"),
            year: 2011,
        },
        Book {
            title: String::from("Devil May Cry"),
            author: String::from("Omega"),
            year: 2001,
        },
        Book {
            title: String::from("Squad"),
            author: String::from("Phazerbeam"),
            year: 2023,
        },
    ];

    for book in &library {
        println!("{} by {} ({})", book.title, book.author, book.year);
    }
}
