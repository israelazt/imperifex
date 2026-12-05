//! Which tabs are seen and how wide: each as wide as its name; squeezed when
//! they do not fit, down to a narrowest; and past that, only some of them, the
//! one seen among them, with the rest listed (P12).

use imperifex_domain::ports::TextMeasure;
use imperifex_domain::type_style::TextStyle;
use imperifex_domain::view::Model;

use super::padding;
use crate::metrics;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fit {
    /// The first of those seen, and how wide each of them is.
    pub first: usize,
    pub widths: Vec<u32>,
}

/// As wide as its name up to a limit; the one being named, no narrower than the
/// narrowest, to have where to write.
fn natural(model: &Model, measure: &dyn TextMeasure) -> Vec<u32> {
    let widest = metrics::px(metrics::TAB_WIDEST, model.scale);
    let narrowest = metrics::px(metrics::TAB_NARROWEST, model.scale);
    let letters = TextStyle::Tab.px(model.scale);
    let renaming = model.renaming.as_ref().map(|open| open.tab);
    let wide = |(at, name): (usize, &String)| {
        // As wide as when it is the one seen, so that none moves.
        let words = measure.width(name, TextStyle::TabActive.font(), letters);
        let wide = (padding(model.scale) * 2 + words).min(widest);
        if renaming == Some(at) {
            wide.max(narrowest)
        } else {
            wide
        }
    };
    model.tabs.iter().enumerate().map(wide).collect()
}

/// The tabs in `room`; `more` is how wide the button that lists the rest is,
/// taken from it when not all can be seen.
pub fn fit(model: &Model, room: u32, more: u32, measure: &dyn TextMeasure) -> Fit {
    let natural = natural(model, measure);
    let count = natural.len();
    let all = u32::try_from(count).unwrap_or(u32::MAX);
    let narrowest = metrics::px(metrics::TAB_NARROWEST, model.scale);
    let seen_all = natural.iter().sum::<u32>() <= room;
    if seen_all || count < 2 || narrowest.saturating_mul(all) <= room {
        let share = if seen_all {
            u32::MAX
        } else {
            room / all.max(1)
        };
        let widths = natural.into_iter().map(|width| width.min(share)).collect();
        return Fit { first: 0, widths };
    }
    let left = room.saturating_sub(more);
    let held = usize::try_from(left / narrowest.max(1)).unwrap_or(0);
    let held = held.clamp(1, count - 1);
    let first = (model.active_tab + 1)
        .saturating_sub(held)
        .min(count - held);
    let share = left / u32::try_from(held).unwrap_or(1);
    let widths = natural.into_iter().skip(first).take(held);
    Fit {
        first,
        widths: widths.map(|width| width.min(share)).collect(),
    }
}
