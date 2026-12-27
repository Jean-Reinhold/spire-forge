//! The house is a deck of rooms. In every hour it deals doors, and the rooms that the cook
//! does not open go back into the deck.

use std::mem::discriminant;

use serde::{Deserialize, Serialize};

use crate::content::guests::{Floor, Group, GuestId, Rank};
use crate::content::spices::Spice;
use crate::content::tools::ToolId as T;

use super::{Run, SmallStove, Stage, Tale};

/// Hours before dinner.
const HOURS: u8 = 7;
/// Doors in every hour.
const DOORS: usize = 3;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Room {
    Guests(Vec<GuestId>),
    /// A hard fight for a tool.
    Big(Vec<GuestId>),
    Stove,
    Shop,
    Pantry,
    Story,
    /// The boss of the floor.
    Dinner(GuestId),
}

impl Room {
    pub fn name(&self) -> &'static str {
        match self {
            Self::Guests(_) => "Guests",
            Self::Big(_) => "Big Appetite",
            Self::Stove => "Small Stove",
            Self::Shop => "Crumb's Corner",
            Self::Pantry => "Pantry",
            Self::Story => "Covered Dish",
            Self::Dinner(_) => "Dinner",
        }
    }

    /// What the cook can expect behind the door.
    pub fn text(&self) -> &'static str {
        match self {
            Self::Guests(_) => "A fight. Coins, and a card or a meal.",
            Self::Big(_) => "A hard fight. The winner gets a tool.",
            Self::Stove => "Rest and heal, or season a card.",
            Self::Shop => "Cards, tools, sauces and spices for coins.",
            Self::Pantry => "Take one of three things.",
            Self::Story => "It can be anything. That is why it is covered.",
            Self::Dinner(_) => "The bell rings. There is only one door.",
        }
    }

    pub fn is_kind_of(&self, other: &Self) -> bool {
        discriminant(self) == discriminant(other)
    }
}

impl Floor {
    /// Hours before dinner on this floor.
    pub fn hours(self) -> u8 {
        if self == Self::Hearth { 1 } else { HOURS }
    }
}

impl Run {
    /// A new floor with a new deck of rooms.
    pub(super) fn enter_floor(&mut self, floor: Floor) {
        self.floor = floor;
        self.hour = 1;
        self.boss = self.rng.pick(floor.bosses());
        self.house = if floor == Floor::Hearth {
            vec![Room::Stove, Room::Shop, Room::Pantry]
        } else {
            let mut some = |groups: &[Group], count: usize| {
                let mut groups = groups.to_vec();
                self.rng.shuffle(&mut groups);
                groups.truncate(count);
                groups.into_iter().map(<[GuestId]>::to_vec).collect::<Vec<_>>()
            };
            let fights = [some(floor.light(), 4), some(floor.heavy(), 4)].concat();
            let big = some(floor.big(), 2);
            fights
                .into_iter()
                .map(Room::Guests)
                .chain(big.into_iter().map(Room::Big))
                .chain([Room::Stove, Room::Stove, Room::Stove])
                .chain([Room::Shop, Room::Shop, Room::Pantry])
                .chain([Room::Story, Room::Story, Room::Story])
                .collect()
        };
    }

    /// The doors of this hour. After the last hour there is only dinner.
    pub(super) fn deal(&mut self) {
        let doors = if self.hour > self.floor.hours() {
            vec![Room::Dinner(self.boss)]
        } else {
            self.draw_doors(DOORS + usize::from(self.has(T::MasterKey)))
        };
        self.stage = Stage::Doors(doors);
    }

    fn draw_doors(&mut self, count: usize) -> Vec<Room> {
        let mut rooms = self.house.clone();
        self.rng.shuffle(&mut rooms);
        let mut doors: Vec<Room> = Vec::new();
        if self.floor != Floor::Hearth {
            if self.hour == 1 {
                // A new floor starts with somebody light.
                let light = self.floor.light();
                rooms.retain(|room| match room {
                    Room::Guests(guests) => light.contains(&guests.as_slice()),
                    _ => false,
                });
            } else if self.hour == self.floor.hours()
                && let Some(stove) = rooms.iter().position(|room| *room == Room::Stove)
            {
                // Before dinner, the house always shows the small stove.
                doors.push(rooms.remove(stove));
            }
        }
        for room in rooms {
            // Not everything behind the doors should be the same.
            let same = doors.iter().filter(|door| door.is_kind_of(&room)).count();
            if doors.len() < count && (same < 2 || self.hour == 1) {
                doors.push(room);
            }
        }
        self.rng.shuffle(&mut doors);
        doors
    }

    /// Opens a door. The room is gone from the house after that.
    pub(super) fn enter(&mut self, room: Room) {
        if let Some(place) = self.house.iter().position(|own| *own == room) {
            self.house.remove(place);
        }
        match room {
            Room::Guests(guests) => self.start_fight(guests, Rank::Normal),
            Room::Big(guests) => self.start_fight(guests, Rank::Big),
            Room::Dinner(boss) => self.start_fight(vec![boss], Rank::Boss),
            Room::Stove => {
                let mut spices: Vec<Spice> = self.useful_spices();
                self.rng.shuffle(&mut spices);
                spices.truncate(3);
                self.stage = Stage::Stove(SmallStove { spices, used: false });
            }
            Room::Shop => self.stage = Stage::Shop(self.open_shop()),
            Room::Pantry => self.stage = Stage::Pantry(self.fill_pantry()),
            Room::Story => {
                if let Some(id) = self.tales.pop() {
                    self.stage = Stage::Story(Tale { id, end: None });
                } else {
                    // Every story was told. There are more than a run can hear.
                    self.next_hour();
                }
            }
        }
    }
}
