pub mod close_store;
pub mod cross_sell;
pub mod direct_customer;
pub mod greet_at_door;
pub mod hand_back_receipt;
pub mod recommend_product;

use super::ctx::ActionCtx;

pub fn apply(action: usize, ctx: &mut ActionCtx) -> f32 {
    match action {
        5460 => ctx.restock("stock shelves"),
        5461 => ctx.restock("face shelves"),
        5462 => ctx.study_good(
            "stock",
            "no stock to rotate stock",
            0.003,
            "rotate stock",
            "rotate stock",
            0.03,
        ),
        5463 => ctx.study_good(
            "stock",
            "no stock to pull expired",
            0.003,
            "pull expired",
            "pull expired",
            0.03,
        ),
        5464 => ctx.study_good(
            "stock",
            "no stock to return overstock",
            0.003,
            "return overstock",
            "return overstock",
            0.03,
        ),
        5465 => ctx.restock("receive a shipment"),
        5466 => ctx.restock("open a carton"),
        5467 => ctx.restock("break down a carton"),
        5468 => ctx.restock("stage a pallet"),
        5469 => ctx.restock("wheel a pallet"),
        5470 => ctx.study_good(
            "stock",
            "no stock to price an item",
            0.003,
            "price an item",
            "price an item",
            0.03,
        ),
        5471 => ctx.study_good(
            "stock",
            "no stock to label an item",
            0.003,
            "label an item",
            "label an item",
            0.03,
        ),
        5472 => ctx.study_good(
            "stock",
            "no stock to barcode an item",
            0.003,
            "barcode an item",
            "barcode an item",
            0.03,
        ),
        5473 => ctx.study_good(
            "stock",
            "no stock to tag an item",
            0.003,
            "tag an item",
            "tag an item",
            0.03,
        ),
        5474 => ctx.study_good(
            "stock",
            "no stock to display an item",
            0.003,
            "display an item",
            "display an item",
            0.03,
        ),
        5475 => ctx.study_good(
            "stock",
            "no stock to build an endcap",
            0.003,
            "build an endcap",
            "build an endcap",
            0.03,
        ),
        5476 => ctx.study_good(
            "stock",
            "no stock to dress an endcap",
            0.003,
            "dress an endcap",
            "dress an endcap",
            0.03,
        ),
        5477 => ctx.study_good(
            "stock",
            "no stock to restock an endcap",
            0.003,
            "restock an endcap",
            "restock an endcap",
            0.03,
        ),
        5478 => ctx.study_good(
            "stock",
            "no stock to restock the checkout",
            0.003,
            "restock the checkout",
            "restock the checkout",
            0.03,
        ),
        5479 => ctx.study_good(
            "stock",
            "no stock to restock impulse buys",
            0.003,
            "restock impulse buys",
            "restock impulse buys",
            0.03,
        ),
        5480 => greet_at_door::apply(ctx),
        5481 => direct_customer::apply(ctx),
        5482 => ctx.teach(
            0.003,
            0.003,
            "answer question",
            "answered a customer's question",
            0.04,
        ),
        5483 => recommend_product::apply(ctx),
        5484 => cross_sell::apply(ctx),
        5485 => ctx.sell(
            "stock",
            "no stock to ring up a sale",
            2,
            0.07,
            ("ring up a sale", "chore", "ring up a sale"),
        ),
        5486 => ctx.sell(
            "stock",
            "no stock to scan an item",
            2,
            0.07,
            ("scan an item", "chore", "scan an item"),
        ),
        5487 => ctx.sell(
            "stock",
            "no stock to bag a purchase",
            2,
            0.07,
            ("bag a purchase", "chore", "bag a purchase"),
        ),
        5488 => ctx.study(0.002, "tape receipt", "taped a receipt", 0.02),
        5489 => hand_back_receipt::apply(ctx),
        5490 => ctx.study(0.005, "count drawer", "count drawer", 0.04),
        5491 => ctx.study(0.005, "reconcile drawer", "reconcile drawer", 0.04),
        5492 => ctx.study(0.005, "audit drawer", "audit drawer", 0.04),
        5493 => ctx.study(0.005, "report short", "report short", 0.04),
        5494 => ctx.study(0.005, "report over", "report over", 0.04),
        5495 => ctx.study(0.005, "close out drawer", "close out drawer", 0.04),
        5496 => ctx.study(0.005, "deposit cash", "deposit cash", 0.04),
        5497 => ctx.study(0.005, "count the safe", "count the safe", 0.04),
        5498 => ctx.study(0.005, "split the safe", "split the safe", 0.04),
        5499 => ctx.study(0.005, "stage change", "stage change", 0.04),
        5500 => ctx.duty(0.003, "open store", "opened the store", 0.04),
        5501 => close_store::apply(ctx),
        5502 => ctx.study(0.003, "walkthrough open", "did the opening walkthrough", 0.03),
        5503 => ctx.study(0.003, "walkthrough close", "did the closing walkthrough", 0.03),
        5504 => ctx.secure_store(0.003, "pull keys", "pulled the keys", 0.02),
        5505 => ctx.secure_store(0.005, "arm alarm", "armed the alarm", 0.03),
        5506 => ctx.secure_store(0.003, "disarm alarm", "disarmed the alarm", 0.03),
        5507 => ctx.unwind(0.015, "sweep the store", "sweep the store", 0.03),
        5508 => ctx.unwind(0.015, "mop the store", "mop the store", 0.03),
        5509 => ctx.unwind(0.015, "empty the trash", "empty the trash", 0.03),
        _ => 0.0,
    }
}

impl ActionCtx<'_> {
    fn restock(&mut self, thought: &str) -> f32 {
        self.add_good("stock", 1);
        self.done(thought, "chore", thought, 0.04)
    }

    fn secure_store(&mut self, piety: f32, thought: &str, detail: &str, reward: f32) -> f32 {
        self.add_piety(piety);
        self.done(thought, "chore", detail, reward)
    }
}
