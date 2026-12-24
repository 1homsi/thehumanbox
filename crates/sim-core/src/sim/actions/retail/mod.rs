pub mod answer_question;
pub mod arm_alarm;
pub mod bag_purchase;
pub mod break_carton;
pub mod close_store;
pub mod cross_sell;
pub mod direct_customer;
pub mod disarm_alarm;
pub mod face_shelf;
pub mod greet_at_door;
pub mod hand_back_receipt;
pub mod open_carton;
pub mod open_store;
pub mod pull_keys;
pub mod receive_shipment;
pub mod recommend_product;
pub mod ring_sale;
pub mod scan_item;
pub mod stage_pallet;
pub mod stock_shelf;
pub mod wheel_pallet;

use super::ctx::ActionCtx;

pub fn apply(action: usize, ctx: &mut ActionCtx) -> f32 {
    match action {
        5460 => stock_shelf::apply(ctx),
        5461 => face_shelf::apply(ctx),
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
        5465 => receive_shipment::apply(ctx),
        5466 => open_carton::apply(ctx),
        5467 => break_carton::apply(ctx),
        5468 => stage_pallet::apply(ctx),
        5469 => wheel_pallet::apply(ctx),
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
        5482 => answer_question::apply(ctx),
        5483 => recommend_product::apply(ctx),
        5484 => cross_sell::apply(ctx),
        5485 => ring_sale::apply(ctx),
        5486 => scan_item::apply(ctx),
        5487 => bag_purchase::apply(ctx),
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
        5500 => open_store::apply(ctx),
        5501 => close_store::apply(ctx),
        5502 => ctx.study(0.003, "walkthrough open", "did the opening walkthrough", 0.03),
        5503 => ctx.study(0.003, "walkthrough close", "did the closing walkthrough", 0.03),
        5504 => pull_keys::apply(ctx),
        5505 => arm_alarm::apply(ctx),
        5506 => disarm_alarm::apply(ctx),
        5507 => ctx.unwind(0.015, "sweep the store", "sweep the store", 0.03),
        5508 => ctx.unwind(0.015, "mop the store", "mop the store", 0.03),
        5509 => ctx.unwind(0.015, "empty the trash", "empty the trash", 0.03),
        _ => 0.0,
    }
}
