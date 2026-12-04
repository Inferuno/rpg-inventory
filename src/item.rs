use std::fmt::{self, write};

#[derive(PartialEq, Debug)]
struct Gold(u32);

impl PartialEq<u32> for Gold {
    fn eq(&self, other: &u32) -> bool {
        self.0 == *other
    }
}

impl fmt::Display for Gold {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self.0)
    }
}
impl From<u32> for Gold {
    fn from(amount: u32) -> Self {
        Gold(amount)
    }
}

#[derive(PartialEq, Debug)]
pub enum Rarity {
    Common,
    Uncommon,
    Rare,
    Legendary,
}

#[derive(Debug)]
pub struct Item {
    name: String,
    rarity: Rarity,
    weight: f64,
    value: Gold,
}

impl Item {
    pub fn new(name: &str, rarity: Rarity, weight: f64, value: impl Into<Gold>) -> Self {
        Self {
            name: name.into(),
            rarity,
            weight,
            value: value.into(),
        }
    }

    pub fn weight(&self) -> f64 {
        self.weight
    }

    pub fn name(&self) -> &str {
        &self.name
    }
}

impl fmt::Display for Item {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} ({:?}, {} lbs, {} gold)",
            self.name, self.rarity, self.weight, self.value
        )
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    // Display for gold
    #[test]
    fn gold_is_displayed_as_a_plain_number() {
        assert_eq!(format!("{}", Gold(5)), "5");
    }

    // new()
    #[test]
    fn new_item_makes_a_valid_item() {
        let item = Item::new("Iron Sword", Rarity::Common, 1.5, 5);

        assert_eq!(item.name, "Iron Sword");
        assert_eq!(item.rarity, Rarity::Common);
        assert_eq!(item.weight, 1.5);
        assert_eq!(item.value, 5);
        assert_eq!(item.value, Gold(5));
        assert_eq!(format!("{}", item), "Iron Sword (Common, 1.5 lbs, 5 gold)");
    }

    // weight()
    #[test]
    fn weight_returns_the_correct_weight() {
        let item = Item::new("Iron Sword", Rarity::Common, 1.5, 5);

        assert_eq!(item.weight(), 1.5);
    }

    // name()
    #[test]
    fn name_returns_the_correct_name() {
        let item = Item::new("Iron Sword", Rarity::Common, 1.5, 5);

        assert_eq!(item.name(), "Iron Sword");
    }
}
