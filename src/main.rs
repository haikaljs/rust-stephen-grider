// Deck Object -> Represents a collection of playing cards
// Functionality:
// new() -> Creating a new deck object that contains a list of playing card
// shuffle() -> Shuffles the order of cards in deck
// deal() -> Removes some playing cards from this deck and returns them in a new list

#[derive(Debug)]
struct Deck {
    cards: Vec<String>,
}

fn main() {
    let deck = Deck { cards: vec![] };
    println!("Heres your deck: {:?}", deck)
}
