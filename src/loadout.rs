use crate::item::Item;

pub struct Loadout<'a> {
    weapon: &'a Item,
    armor: &'a Item,
}

impl<'a> Loadout<'a> {
    pub fn new(weapon: &'a Item, armor: &'a Item) -> Self {
        Self { weapon, armor }
    }

    pub fn total_weight(&self) -> f64 {
        self.weapon.weight() + self.armor.weight()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::item::Rarity;

    // new()
    #[test]
    fn new_puts_each_item_in_the_right_slot() {
        let sword = Item::new("Sword", Rarity::Common, 1.5, 5);
        let armor = Item::new("Chainmail", Rarity::Rare, 3.0, 20);
        let loadout = Loadout::new(&sword, &armor);

        assert_eq!(loadout.weapon.name(), "Sword");
        assert_eq!(loadout.armor.name(), "Chainmail");
    }

    // total_weight()
    #[test]
    fn total_weight_adds_both_items() {
        let sword = Item::new("Sword", Rarity::Common, 1.5, 5);
        let armor = Item::new("Chainmail", Rarity::Rare, 3.0, 20);
        let loadout = Loadout::new(&sword, &armor);

        assert_eq!(loadout.total_weight(), 4.5);
    }
}
