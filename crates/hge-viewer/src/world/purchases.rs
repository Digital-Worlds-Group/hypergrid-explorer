// Original copyright notices of the code this file ports or follows, from the
// Firestorm sources (indra/):
//   [Firestorm] newview/llviewermessage.cpp
//     Copyright (C) 2010, Linden Research, Inc.
//     originally LGPL 2.1 only
// Firestorm's changes to these sources: Copyright (C) The Phoenix Firestorm
// Project, Inc. Translated to Rust and modified by the HyperGrid Explorer
// contributors from October 2026 on (dates in the Git history). LGPL 2.1 code
// is distributed here under GPL-3.0-or-later.
// See NOTICE.md.

//! What a purchase made with Buy (ObjectBuy) gave, once the simulator has
//! delivered it: a card "Purchase complete" with Show in inventory.
//!
//! HGE only. Firestorm shows nothing for an object bought this way:
//! LLOpenTaskOffer (newview/llviewermessage.cpp) opens the inventory on it
//! only with ShowInInventory, off by default, and ShowNewInventory previews
//! notecards, textures and landmarks, never objects. A purchase, a free one
//! above all, seemed to do nothing.
//!
//! OpenSim's BuySellModule::BuyObject delivers a copy as one new item named
//! after the object, in the folder the viewer named
//! (UpdateCreateInventoryItem); the contents as a new folder named after the
//! object (BulkUpdateInventory); an original by giving the object in-world a
//! new owner (ObjectProperties). It refuses with an alert that says why: the
//! warning of a purchase that never arrives then stays silent.

use super::World;
use super::dialog_names;
use super::notifications::{Data, Kind};
use hge_net::inventory::{InvFolder, InvItem};
use std::time::{Duration, Instant};
use uuid::Uuid;

/// How long a purchase waits for its delivery before the warning.
pub const WAIT: Duration = Duration::from_secs(30);

/// SaleType of ObjectBuy (LLSaleInfo::EForSale).
const ORIGINAL: u8 = 1;
const COPY: u8 = 2;
const CONTENTS: u8 = 3;

/// The asset type of an object item.
const AT_OBJECT: i32 = 6;

#[derive(Debug, Clone)]
struct Pending {
    /// The object's root, as ObjectProperties names it.
    object: Uuid,
    name: String,
    sale_type: u8,
    /// The folder sent with ObjectBuy.
    folder: Uuid,
    since: Instant,
    /// An alert came while it waited: the simulator said why.
    refused: bool,
}

/// The purchases sent and not delivered yet, oldest first.
#[derive(Debug, Default)]
pub struct Purchases {
    pending: Vec<Pending>,
}

impl Purchases {
    pub fn is_empty(&self) -> bool {
        self.pending.is_empty()
    }
}

impl World {
    /// Buy was confirmed: ObjectBuy for `object` (its root) left with
    /// `folder` as the destination.
    pub fn purchase_sent(&mut self, object: Uuid, name: &str, sale_type: u8, folder: Uuid, now: Instant) {
        self.purchases.pending.push(Pending {
            object,
            name: name.to_owned(),
            sale_type,
            folder,
            since: now,
            refused: false,
        });
    }

    /// A server update (BulkUpdateInventory, UpdateCreateInventoryItem),
    /// before it is applied: a new item or folder named after an object
    /// bought is its delivery.
    pub(super) fn purchase_delivered(&mut self, folders: &[InvFolder], items: &[InvItem]) {
        if self.purchases.pending.is_empty() {
            return;
        }
        let mut claimed: Vec<Uuid> = Vec::new();
        let mut done: Vec<(usize, Uuid)> = Vec::new();
        let inv = &self.inventory;
        for (i, p) in self.purchases.pending.iter().enumerate() {
            let got = match p.sale_type {
                COPY => items
                    .iter()
                    .find(|it| {
                        !it.id.is_nil()
                            && !inv.items.contains_key(&it.id)
                            && !claimed.contains(&it.id)
                            && it.parent == p.folder
                            && it.asset_type == AT_OBJECT
                            && it.name == p.name
                    })
                    .map(|it| it.id),
                // MoveTaskInventoryItems files it under the root, which may
                // not be the folder sent (a Hypergrid suitcase): the name is
                // what tells it
                CONTENTS => folders
                    .iter()
                    .filter(|f| !f.id.is_nil() && !inv.folders.contains_key(&f.id) && !claimed.contains(&f.id) && f.name == p.name)
                    .max_by_key(|f| f.parent == p.folder)
                    .map(|f| f.id),
                _ => None,
            };
            if let Some(id) = got {
                claimed.push(id);
                done.push((i, id));
            }
        }
        for (i, id) in done.into_iter().rev() {
            let p = self.purchases.pending.remove(i);
            self.purchase_card(&p, Some(id), folders);
        }
    }

    /// ObjectProperties of `object`: bought as an original, it is ours once
    /// its owner is the agent.
    pub fn purchase_owner(&mut self, object: Uuid, owner: Uuid) {
        if owner.is_nil() || owner != self.agent_id {
            return;
        }
        let Some(i) = self
            .purchases
            .pending
            .iter()
            .position(|p| p.sale_type == ORIGINAL && p.object == object)
        else {
            return;
        };
        let p = self.purchases.pending.remove(i);
        self.purchase_card(&p, None, &[]);
    }

    /// An alert from the simulator: a purchase waiting now was refused or
    /// failed, and the alert says why.
    pub(super) fn purchase_alerted(&mut self) {
        for p in &mut self.purchases.pending {
            p.refused = true;
        }
    }

    /// Each frame: a purchase nothing came of in [`WAIT`] warns, unless an
    /// alert said why.
    pub fn purchase_tick(&mut self, now: Instant) {
        if self.purchases.pending.is_empty() {
            return;
        }
        let (late, waiting): (Vec<Pending>, Vec<Pending>) = std::mem::take(&mut self.purchases.pending)
            .into_iter()
            .partition(|p| now.saturating_duration_since(p.since) >= WAIT);
        self.purchases.pending = waiting;
        for p in late.into_iter().filter(|p| !p.refused) {
            log::info!(
                "purchase of {:?} (sale type {}): nothing delivered in {:?}",
                p.name,
                p.sale_type,
                WAIT
            );
            let name = dialog_names::shown(&p.name).into_owned();
            self.notifications.push(
                Kind::Alert,
                hge_i18n::tr!("purchase-notice-missing-title"),
                hge_i18n::tr!("purchase-notice-missing", name = name),
                Data::None,
            );
        }
    }

    /// Demo mode: what OpenSim's BuySellModule::BuyObject sends for the
    /// last purchase, a new item or folder named after the object; an
    /// original is ours at once.
    pub fn demo_purchase_delivery(&mut self) -> Option<hge_net::NetEvent> {
        let p = self.purchases.pending.last()?.clone();
        let item = |parent: Uuid| InvItem {
            id: Uuid::new_v4(),
            parent,
            name: p.name.clone(),
            asset_type: AT_OBJECT,
            inv_type: 6,
            ..Default::default()
        };
        match p.sale_type {
            COPY => Some(hge_net::NetEvent::InventoryUpdated {
                folders: Vec::new(),
                items: vec![item(p.folder)],
                bulk: false,
            }),
            CONTENTS => {
                let folder = InvFolder {
                    id: Uuid::new_v4(),
                    parent: p.folder,
                    type_default: -1,
                    name: p.name.clone(),
                    ..Default::default()
                };
                let items = vec![item(folder.id)];
                Some(hge_net::NetEvent::InventoryUpdated {
                    folders: vec![folder],
                    items,
                    bulk: true,
                })
            }
            _ => {
                let agent = self.agent_id;
                self.purchase_owner(p.object, agent);
                None
            }
        }
    }

    /// The card of a delivered purchase: what arrived and where, with Show in
    /// inventory (the Marketplace delivery's card and button).
    fn purchase_card(&mut self, p: &Pending, delivered: Option<Uuid>, folders: &[InvFolder]) {
        let name = dialog_names::shown(&p.name).into_owned();
        let (body, data) = match (p.sale_type, delivered) {
            (COPY, Some(id)) => (
                hge_i18n::tr!("purchase-notice-item", name = name, folder = self.folder_path(p.folder, folders)),
                Data::Delivery { object: id },
            ),
            (CONTENTS, Some(id)) => (
                hge_i18n::tr!("purchase-notice-contents", name = name, folder = self.folder_path(id, folders)),
                Data::Delivery { object: id },
            ),
            _ => (hge_i18n::tr!("purchase-notice-original", name = name), Data::None),
        };
        log::info!("purchase of {:?} (sale type {}) delivered: {delivered:?}", p.name, p.sale_type);
        self.notifications
            .push(Kind::Inventory, hge_i18n::tr!("purchase-notice-title"), body, data);
    }

    /// "My Inventory › Objects": the folder's names from the root down,
    /// `folders` first for a folder the update is creating.
    fn folder_path(&self, id: Uuid, folders: &[InvFolder]) -> String {
        let inv = &self.inventory;
        let mut names = Vec::new();
        let mut at = id;
        // a broken parent chain cannot loop for ever
        for _ in 0..64 {
            let (name, parent) = match folders.iter().find(|f| f.id == at) {
                Some(f) => (f.name.clone(), f.parent),
                None => match inv.folders.get(&at) {
                    Some(f) => (f.info.name.clone(), f.info.parent),
                    None => break,
                },
            };
            names.push(name);
            if at == inv.root || parent.is_nil() {
                break;
            }
            at = parent;
        }
        names.reverse();
        names.join(" › ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::avatar::AvatarLibrary;
    use std::sync::Arc;

    const ME: Uuid = Uuid::from_u128(0x5017_0001);
    const VENDOR: Uuid = Uuid::from_u128(0x5017_0002);
    const ROOT: Uuid = Uuid::from_u128(0x5017_0010);
    const OBJECTS: Uuid = Uuid::from_u128(0x5017_0011);
    const ITEM: Uuid = Uuid::from_u128(0x5017_0020);

    fn world() -> World {
        let mut w = World::new(Arc::new(AvatarLibrary::load()));
        w.agent_id = ME;
        w.inventory.root = ROOT;
        w.inventory.created_folders(vec![
            InvFolder {
                id: ROOT,
                parent: Uuid::nil(),
                type_default: 8,
                name: "My Inventory".into(),
                ..Default::default()
            },
            InvFolder {
                id: OBJECTS,
                parent: ROOT,
                type_default: 6,
                name: "Objects".into(),
                ..Default::default()
            },
        ]);
        w
    }

    fn item(id: Uuid, parent: Uuid, name: &str) -> InvItem {
        InvItem {
            id,
            parent,
            name: name.into(),
            asset_type: AT_OBJECT,
            inv_type: 6,
            ..Default::default()
        }
    }

    fn cards(w: &World) -> Vec<(Kind, String, String)> {
        w.notifications
            .list
            .iter()
            .map(|n| (n.kind, n.title.clone(), n.body.clone()))
            .collect()
    }

    #[test]
    fn a_copy_bought_shows_its_card_once_it_arrives() {
        let mut w = world();
        let now = Instant::now();
        w.purchase_sent(VENDOR, "Starter Avatar", COPY, OBJECTS, now);
        // something else arriving in Objects is not the purchase
        w.purchase_delivered(&[], &[item(Uuid::from_u128(0x5017_0021), OBJECTS, "Other")]);
        assert!(w.notifications.list.is_empty());
        w.purchase_delivered(&[], &[item(ITEM, OBJECTS, "Starter Avatar")]);
        assert!(w.purchases.is_empty());
        let card = w.notifications.list.last().expect("card");
        assert!(matches!(card.data, Data::Delivery { object } if object == ITEM));
        assert_eq!(card.title, hge_i18n::tr!("purchase-notice-title"));
        assert_eq!(
            card.body,
            hge_i18n::tr!("purchase-notice-item", name = "Starter Avatar", folder = "My Inventory › Objects")
        );
        // nothing more to warn about
        w.purchase_tick(now + WAIT);
        assert_eq!(w.notifications.list.len(), 1);
    }

    #[test]
    fn an_item_the_inventory_already_had_is_not_a_delivery() {
        let mut w = world();
        w.inventory.add_items(vec![item(ITEM, OBJECTS, "Starter Avatar")]);
        w.purchase_sent(VENDOR, "Starter Avatar", COPY, OBJECTS, Instant::now());
        w.purchase_delivered(&[], &[item(ITEM, OBJECTS, "Starter Avatar")]);
        assert!(w.notifications.list.is_empty());
        assert!(!w.purchases.is_empty());
    }

    #[test]
    fn contents_bought_name_their_new_folder() {
        let mut w = world();
        w.purchase_sent(VENDOR, "Gift Box", CONTENTS, ROOT, Instant::now());
        let folder = InvFolder {
            id: Uuid::from_u128(0x5017_0030),
            parent: ROOT,
            type_default: -1,
            name: "Gift Box".into(),
            ..Default::default()
        };
        w.purchase_delivered(std::slice::from_ref(&folder), &[item(ITEM, folder.id, "Inside")]);
        let card = w.notifications.list.last().expect("card");
        assert!(matches!(card.data, Data::Delivery { object } if object == folder.id));
        assert_eq!(
            card.body,
            hge_i18n::tr!("purchase-notice-contents", name = "Gift Box", folder = "My Inventory › Gift Box")
        );
    }

    #[test]
    fn an_original_is_ours_once_its_owner_is_the_agent() {
        let mut w = world();
        w.purchase_sent(VENDOR, "Bench", ORIGINAL, OBJECTS, Instant::now());
        w.purchase_owner(VENDOR, Uuid::from_u128(0x5017_0099));
        assert!(w.notifications.list.is_empty());
        w.purchase_owner(VENDOR, ME);
        assert_eq!(
            cards(&w),
            vec![(
                Kind::Inventory,
                hge_i18n::tr!("purchase-notice-title").to_string(),
                hge_i18n::tr!("purchase-notice-original", name = "Bench").to_string()
            )]
        );
        assert!(matches!(w.notifications.list[0].data, Data::None));
    }

    #[test]
    fn a_purchase_that_never_arrives_warns_after_the_wait() {
        let mut w = world();
        let now = Instant::now();
        w.purchase_sent(VENDOR, "Starter Avatar", COPY, OBJECTS, now);
        w.purchase_tick(now + WAIT - Duration::from_secs(1));
        assert!(w.notifications.list.is_empty());
        w.purchase_tick(now + WAIT);
        assert_eq!(
            cards(&w),
            vec![(
                Kind::Alert,
                hge_i18n::tr!("purchase-notice-missing-title").to_string(),
                hge_i18n::tr!("purchase-notice-missing", name = "Starter Avatar").to_string()
            )]
        );
        assert!(w.purchases.is_empty());
    }

    #[test]
    fn a_refusal_alert_silences_the_warning_but_not_a_late_delivery() {
        let mut w = world();
        let now = Instant::now();
        w.purchase_sent(VENDOR, "Starter Avatar", COPY, OBJECTS, now);
        w.purchase_alerted();
        w.purchase_delivered(&[], &[item(ITEM, OBJECTS, "Starter Avatar")]);
        assert_eq!(w.notifications.list.len(), 1, "a delivery still shows its card");
        w.purchase_sent(VENDOR, "Starter Avatar", COPY, OBJECTS, now);
        w.purchase_alerted();
        w.purchase_tick(now + WAIT);
        assert_eq!(w.notifications.list.len(), 1, "the alert already said why");
    }

    #[test]
    fn two_copies_bought_take_one_item_each() {
        let mut w = world();
        let now = Instant::now();
        w.purchase_sent(VENDOR, "Starter Avatar", COPY, OBJECTS, now);
        w.purchase_sent(VENDOR, "Starter Avatar", COPY, OBJECTS, now);
        let second = Uuid::from_u128(0x5017_0022);
        w.purchase_delivered(
            &[],
            &[item(ITEM, OBJECTS, "Starter Avatar"), item(second, OBJECTS, "Starter Avatar")],
        );
        let shown: Vec<Uuid> = w
            .notifications
            .list
            .iter()
            .filter_map(|n| match n.data {
                Data::Delivery { object } => Some(object),
                _ => None,
            })
            .collect();
        assert_eq!(shown.len(), 2);
        assert!(shown.contains(&ITEM) && shown.contains(&second));
        assert!(w.purchases.is_empty());
    }
}
