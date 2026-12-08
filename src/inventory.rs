use crate::item::Item;

pub struct Backpack {
    items: Vec<Item>,
    max_weight: f64,
}

impl Backpack {
    pub fn new(max_weight: f64) -> Self {
        Self {
            items: Vec::new(),
            max_weight,
        }
    }

    pub fn total_weight(&self) -> f64 {
        self.items.iter().map(|item| item.weight()).sum()
    }

    pub fn add(&mut self, item: Item) -> Result<(), Item> {
        if self.total_weight() + item.weight() > self.max_weight {
            Err(item)
        } else {
            self.items.push(item);
            Ok(())
        }
    }

    pub fn heaviest(&self) -> Option<&Item> {
        self.items
            .iter()
            .max_by(|a, b| a.weight().total_cmp(&b.weight()))
    }

    pub fn remove(&mut self, name: &str) -> Option<Item> {
        self.items
            .iter()
            .position(|item| item.name() == name)
            .map(|index| self.items.remove(index))
    }

    pub fn find(&self, name: &str) -> Option<&Item> {
        self.items.iter().find(|item| item.name() == name)
    }
}

pub fn heavier<'a>(first: &'a Item, second: &'a Item) -> &'a Item {
    if first.weight() > second.weight() {
        first
    } else {
        second
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::item::Rarity;
    use crate::loadout::{self, Loadout};

    fn starter_bag() -> Backpack {
        let mut bag = Backpack::new(10.0);

        bag.add(Item::new("Sword", Rarity::Common, 1.5, 5))
            .expect("sword should fit");
        bag.add(Item::new("Shield", Rarity::Common, 3.0, 8))
            .expect("shield should fit");
        bag.add(Item::new("Potion", Rarity::Rare, 0.5, 3))
            .expect("potion should fit");

        bag
    }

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
        let item = Item::new("Sword", Rarity::Common, 1.5, 5);

        bag.add(item).expect("sword should fit");

        assert_eq!(bag.total_weight(), 1.5);
    }

    #[test]
    fn cant_equip_something_too_heavy() {
        let mut bag = Backpack::new(2.0);
        let potion = Item::new("Potion", Rarity::Rare, 1.0, 5);

        bag.add(Item::new("Sword", Rarity::Common, 1.5, 2))
            .expect("Sword should fit");

        assert_eq!(bag.add(potion).unwrap_err().name(), "Potion");
        assert_eq!(bag.total_weight(), 1.5);
    }

    #[test]
    fn you_can_add_up_to_a_bags_max() {
        let mut bag = Backpack::new(2.0);

        bag.add(Item::new("Potion", Rarity::Rare, 1.0, 5))
            .expect("potion should fit");
        bag.add(Item::new("Potion", Rarity::Rare, 1.0, 5))
            .expect("potion should fit");

        assert_eq!(bag.total_weight(), 2.0);
    }

    #[test]
    fn adding_over_the_weight_does_nothing() {
        let mut bag = Backpack::new(2.0);

        bag.add(Item::new("Potion", Rarity::Rare, 5.0, 5))
            .expect_err("a 5.0 potion shouldn't fit in a 2.0 bag");

        assert_eq!(bag.total_weight(), 0.0);
    }

    // heavier()
    #[test]
    fn heavier_returns_the_heavier_item() {
        let sword = Item::new("Sword", Rarity::Common, 1.5, 4);
        let shield = Item::new("Shield", Rarity::Common, 3.0, 4);

        assert_eq!(heavier(&sword, &shield).name(), "Shield");
        assert_eq!(heavier(&shield, &sword).name(), "Shield");
    }

    #[test]
    fn heavier_returns_the_second_on_a_tie() {
        let axe = Item::new("Axe", Rarity::Common, 1.5, 4);
        let sword = Item::new("Sword", Rarity::Common, 1.5, 4);

        assert_eq!(heavier(&sword, &axe).name(), "Axe");
    }

    // heaviest()
    #[test]
    fn empty_bag_has_no_heaviest() {
        let bag = Backpack::new(10.0);

        assert!(bag.heaviest().is_none());
    }

    #[test]
    fn heaviest_returns_the_heaviest_and_doesnt_change_anything() {
        let bag = starter_bag();

        assert_eq!(bag.heaviest().unwrap().name(), "Shield");
        assert_eq!(bag.total_weight(), 5.0);
    }

    // remove()
    #[test]
    fn removing_an_item_takes_it_off_the_list() {
        let mut bag = starter_bag();

        assert_eq!(bag.remove("Shield").unwrap().name(), "Shield");
        assert_eq!(bag.total_weight(), 2.0);
    }

    #[test]
    fn removing_a_missing_item_nothing_does_nothing() {
        let mut bag = starter_bag();

        assert!(bag.remove("Bow").is_none());
        assert_eq!(bag.total_weight(), 5.0);
    }

    #[test]
    fn removing_something_removes_it_fully() {
        let mut bag = starter_bag();
        bag.remove("Shield");

        assert!(bag.remove("Shield").is_none());
    }

    // find()
    #[test]
    fn find_finds_something_that_exists() {
        let bag = starter_bag();

        assert_eq!(bag.find("Sword").unwrap().name(), "Sword");
    }

    #[test]
    fn find_finds_nothing_when_there_is_nothing() {
        let bag = starter_bag();

        assert!(bag.find("Bow").is_none());
    }

    // loadout from a bag
    #[test]
    fn loadout_can_borrow_from_a_bag() {
        let mut bag = starter_bag();
        let loadout = Loadout::new(bag.find("Sword").unwrap(), bag.find("Shield").unwrap());

        bag.add(Item::new("Potion", Rarity::Common, 2.0, 3));

        assert_eq!(loadout.total_weight(), 4.5);
    }
}
