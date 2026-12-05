use super::*;

fn rems<T: Copy>(all: &[T], rem: fn(T) -> f32) -> Vec<f32> {
    all.iter().map(|&step| rem(step)).collect()
}

#[test]
fn every_size_is_one_of_the_guides_table() {
    assert_eq!(rems(Space::ALL, Space::rem), [0.5, 1.0, 2.0, 3.0, 4.0]);
    assert_eq!(rems(Height::ALL, Height::rem), [2.0, 3.0, 4.0]);
    assert_eq!(rems(TypeSize::ALL, TypeSize::rem), [1.0, 1.25, 1.5, 2.0]);
    assert_eq!(rems(IconSize::ALL, IconSize::rem), [1.0, 1.5, 2.0]);
}

#[test]
fn sizes_grow_with_the_windows_scale_in_whole_pixels() {
    let spaces = |scale| Space::ALL.iter().map(|s| s.px(scale)).collect::<Vec<_>>();
    assert_eq!(spaces(1.0), [8, 16, 32, 48, 64]);
    assert_eq!(spaces(1.25), [10, 20, 40, 60, 80]);
    assert_eq!(spaces(1.5), [12, 24, 48, 72, 96]);
    assert_eq!(spaces(-1.0), [0; 5]);
    assert_eq!(Height::Control.px(1.5), 72);
    assert_eq!(TypeSize::Ui.px(1.25), 25);
    assert_eq!(IconSize::Small.px(1.5), 24);
    assert_eq!(Width::rem(24).px(1.0), 384);
    assert_eq!(Width::rem(24).px(1.5), 576);
}

#[test]
fn a_line_is_two_pixels_and_never_disappears() {
    assert_eq!(Stroke::Focus.px(1.0), 2);
    assert_eq!(Stroke::Icon.px(1.5), 3);
    assert_eq!(Stroke::Split.px(0.1), 1);
    assert_eq!(focus_inset(1.0), 6);
    assert_eq!(focus_inset(1.5), 9);
}
