use crate::item::Item;

struct Backpack {
    items: Vec<Item>,
    max_weight: f64,
}

impl Backpack {
    fn new(max_weight: f64) -> Self {
        Self {
            items: Vec::new(),
            max_weight,
        }
    }

    fn total_weight(&self) -> f64 {
        self.items.iter().map(|item| item.weight()).sum()
    }

    fn add(&mut self, item: Item) -> Result<(), Item> {
        if self.total_weight() + item.weight() > self.max_weight {
            Err(item)
        } else {
            self.items.push(item);
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    //[ All tests test total_weight() itself ]//
    // new()
    #[test]
    fn new_backpack_is_empty() {
        let bag = Backpack::new(10.0);

        assert_eq!(bag.total_weight(), 0.0);
    }

    // add()
    #[test]
    fn add_adds_a_new_item() {
        let mut bag = Backpack::new(10.0);
        let item = Item::new("Sword", crate::item::Rarity::Common, 1.5, 5);

        bag.add(item).expect("Error");

        assert_eq!(bag.total_weight(), 1.5);
    }

    #[test]
    fn cant_equip_something_too_heavy() {
        let mut bag = Backpack::new(2.0);
        let potion = Item::new("Potion", crate::item::Rarity::Rare, 1.0, 5);

        bag.add(Item::new("Sword", crate::item::Rarity::Common, 1.5, 2))
            .expect("Error");

        assert_eq!(bag.add(potion).unwrap_err().name(), "Potion");
        assert_eq!(bag.total_weight(), 1.5);
    }

    #[test]
    fn you_can_add_up_to_a_bags_max() {
        let mut bag = Backpack::new(2.0);

        bag.add(Item::new("Potion", crate::item::Rarity::Rare, 1.0, 5))
            .expect("Error");
        bag.add(Item::new("Potion", crate::item::Rarity::Rare, 1.0, 5))
            .expect("Error");

        assert_eq!(bag.total_weight(), 2.0);
    }

    #[test]
    fn adding_over_the_weight_does_nothing() {
        let mut bag = Backpack::new(2.0);

        bag.add(Item::new("Potion", crate::item::Rarity::Rare, 5.0, 5))
            .expect_err("a 5.0 potion shouldn't fit in a 2.0 bag");

        assert_eq!(bag.total_weight(), 0.0);
    }
}
