// Deck Object -> Represents a collection of playing cards
// Functionality:
// new() -> Creating a new deck object that contains a list of playing card
// shuffle() -> Shuffles the order of cards in deck
// deal() -> Removes some playing cards from this deck and returns them in a new list

// List of suits: Ex: 'Hearts', 'Spades'
// List of values: 'One', 'Two', 'Three'

#[derive(Debug)]
struct Deck {
    cards: Vec<String>,
}

impl Deck {
    fn new() -> Self {
          let suits = ["Hearts", "Spades", "Diamonds"];
    let values = ["Ace", "Two", "Three"];

    let mut cards = vec![];

    for suit in suits {
        for value in values {
            let card = format!("{} of {}", value, suit);
            cards.push(card);
        }
    }

    let deck = Deck { cards };
    return deck;

    }
}

fn main() {

    let deck = Deck::new();
  
    println!("Heres your deck: {:#?}", deck)
}
