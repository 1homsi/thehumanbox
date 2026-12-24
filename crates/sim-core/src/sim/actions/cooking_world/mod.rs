pub mod emulsify_aioli;
pub mod emulsify_butter;
pub mod emulsify_hollandaise;
pub mod emulsify_mayo;
pub mod emulsify_vinaigrette;
pub mod saute_aromatics;
pub mod saute_garlic;
pub mod saute_ginger;
pub mod saute_onion;
pub mod saute_spice;

use super::ctx::ActionCtx;

pub fn apply(action: usize, ctx: &mut ActionCtx) -> f32 {
    match action {
        2820 => ctx.cook("grill kebab", "kebab", "grilled kebab", 0.16),
        2821 => ctx.cook("roast lamb", "lamb", "roasted lamb", 0.20),
        2822 => ctx.cook("roast pig", "pig", "roasted pig", 0.20),
        2823 => ctx.cook("roast goat", "goat", "roasted goat", 0.20),
        2824 => ctx.cook("roast fishskewer", "fishskewer", "roasted fishskewer", 0.20),
        2825 => ctx.cook("bake flatbread", "flatbread", "baked flatbread", 0.12),
        2826 => ctx.cook("bake pita", "pita", "bakeed pita", 0.12),
        2827 => ctx.cook("bake naan", "naan", "bakeed naan", 0.12),
        2828 => ctx.cook("bake tortilla", "tortilla", "bakeed tortilla", 0.12),
        2829 => ctx.cook("bake chapati", "chapati", "baked chapati", 0.12),
        2830 => ctx.stew("steam dumpling", "dumpling", "steamed dumpling", 0.12),
        2831 => ctx.stew("steam bao", "bao", "steamed bao", 0.12),
        2832 => ctx.stew("steam momo", "momo", "steamed momo", 0.12),
        2833 => ctx.stew("steam idli", "idli", "steamed idli", 0.12),
        2834 => ctx.stew("boil dumpling", "dumpling", "boiled dumpling", 0.14),
        2835 => ctx.cook("braise shortrib", "shortrib", "braiseed shortrib", 0.18),
        2836 => ctx.cook("braise brisket", "brisket", "braiseed brisket", 0.18),
        2837 => ctx.cook("braise lambshank", "lambshank", "braiseed lambshank", 0.18),
        2838 => ctx.cook("braise oxtail", "oxtail", "braiseed oxtail", 0.18),
        2839 => ctx.cook("braise porkbelly", "porkbelly", "braiseed porkbelly", 0.18),
        2840 => ctx.stew("stew lentil", "lentil", "stewed lentil", 0.16),
        2841 => ctx.stew("stew chickpea", "chickpea", "stewed chickpea", 0.16),
        2842 => ctx.stew("stew bean", "bean", "stewed bean", 0.16),
        2843 => ctx.stew("stew splitpea", "splitpea", "stewed splitpea", 0.16),
        2844 => ctx.stew("stew meatveg", "meatveg", "stewed meatveg", 0.16),
        2845 => ctx.stew("simmer curry", "curry", "simmered curry", 0.16),
        2846 => ctx.stew("simmer tagine", "tagine", "simmered tagine", 0.16),
        2847 => ctx.stew("simmer stroganoff", "stroganoff", "simmered stroganoff", 0.16),
        2848 => ctx.stew("simmer paprikash", "paprikash", "simmered paprikash", 0.16),
        2849 => ctx.stew("simmer goulash", "goulash", "simmered goulash", 0.16),
        2850 => ctx.cook("fry falafel", "falafel", "fryed falafel", 0.13),
        2851 => ctx.cook("fry tempura", "tempura", "fryed tempura", 0.13),
        2852 => ctx.cook("fry springroll", "springroll", "fryed springroll", 0.13),
        2853 => ctx.cook("fry dumpling", "dumpling", "fryed dumpling", 0.13),
        2854 => ctx.cook("fry samosa", "samosa", "fryed samosa", 0.13),
        2855 => saute_aromatics::apply(ctx),
        2856 => saute_onion::apply(ctx),
        2857 => saute_garlic::apply(ctx),
        2858 => saute_ginger::apply(ctx),
        2859 => saute_spice::apply(ctx),
        2860 => ctx.stew("reduce sauce", "sauce", "reduceed sauce", 0.08),
        2861 => ctx.stew("reduce glaze", "glaze", "reduceed glaze", 0.08),
        2862 => ctx.stew("reduce stock", "stock", "reduceed stock", 0.08),
        2863 => ctx.stew("reduce jus", "jus", "reduceed jus", 0.08),
        2864 => ctx.stew("reduce consomme", "consomme", "reduceed consomme", 0.08),
        2865 => emulsify_aioli::apply(ctx),
        2866 => emulsify_mayo::apply(ctx),
        2867 => emulsify_hollandaise::apply(ctx),
        2868 => emulsify_vinaigrette::apply(ctx),
        2869 => emulsify_butter::apply(ctx),
        _ => 0.0,
    }
}
