#[derive(Clone, Copy)]
pub enum Pattern {
    Signature,
    Muted,
}

const SIGNATURE_SVG: &str = include_str!("../../assets/kitsune-symbolic.svg");
const MUTED_SVG: &str = include_str!("../../assets/kitsune-offline-symbolic.svg");

pub fn rgba(size: u32, color: (u8, u8, u8), pattern: Pattern) -> Vec<u8> {
    let svg = match pattern {
        Pattern::Signature => SIGNATURE_SVG,
        Pattern::Muted => MUTED_SVG,
    };
    let tree = resvg::usvg::Tree::from_str(svg, &resvg::usvg::Options::default()).expect("embedded SVG is valid");
    let view = tree.size();
    let scale = size as f32 / view.width().max(view.height());

    let mut pixmap = resvg::tiny_skia::Pixmap::new(size, size).expect("non-zero size");
    resvg::render(&tree, resvg::tiny_skia::Transform::from_scale(scale, scale), &mut pixmap.as_mut());

    pixmap
        .data()
        .as_chunks::<4>()
        .0
        .iter()
        .flat_map(|px| [color.0, color.1, color.2, px[3]])
        .collect()
}
