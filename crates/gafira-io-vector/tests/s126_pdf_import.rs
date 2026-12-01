//! Spec 126: PDF pages read as editable elements, against PDFs written here.

use gafira_color::{Color, Rgba};
use gafira_io_vector::{PdfItem, VectorError, pdf_info, pdf_page, pdf_thumbnail};

/// A PDF with one page per `(width, height, content)`, in points; every page
/// has Helvetica as `/F1` and a 2 × 1 picture (red, green) whose soft mask
/// leaves the green pixel clear as `/Im1`.
fn pdf(pages: &[(u32, u32, &str)]) -> Vec<u8> {
    // 1 catalog, 2 pages, 3 font, 4 image, 5 its mask, then a page and its
    // content for each page.
    let kids: Vec<String> = (0..pages.len())
        .map(|i| format!("{} 0 R", 6 + i * 2))
        .collect();
    let mut objects: Vec<Vec<u8>> = vec![
        b"<< /Type /Catalog /Pages 2 0 R >>".to_vec(),
        format!(
            "<< /Type /Pages /Kids [{}] /Count {} >>",
            kids.join(" "),
            pages.len()
        )
        .into_bytes(),
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>"
            .to_vec(),
    ];
    let mut image = b"<< /Type /XObject /Subtype /Image /Width 2 /Height 1 /ColorSpace /DeviceRGB \
        /BitsPerComponent 8 /SMask 5 0 R /Length 6 >>\nstream\n"
        .to_vec();
    image.extend([255, 0, 0, 0, 255, 0]);
    image.extend(b"\nendstream");
    objects.push(image);
    let mut mask = b"<< /Type /XObject /Subtype /Image /Width 2 /Height 1 /ColorSpace /DeviceGray \
        /BitsPerComponent 8 /Length 2 >>\nstream\n"
        .to_vec();
    mask.extend([255, 0]);
    mask.extend(b"\nendstream");
    objects.push(mask);
    for (index, (w, h, content)) in pages.iter().enumerate() {
        objects.push(
            format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {w} {h}] \
                 /Resources << /Font << /F1 3 0 R >> /XObject << /Im1 4 0 R >> >> /Contents {} 0 R >>",
                7 + index * 2
            )
            .into_bytes(),
        );
        objects.push(
            format!(
                "<< /Length {} >>\nstream\n{content}\nendstream",
                content.len()
            )
            .into_bytes(),
        );
    }
    let mut out = b"%PDF-1.4\n".to_vec();
    let mut offsets = Vec::new();
    for (index, body) in objects.iter().enumerate() {
        offsets.push(out.len());
        out.extend(format!("{} 0 obj\n", index + 1).bytes());
        out.extend(body);
        out.extend(b"\nendobj\n");
    }
    let xref = out.len();
    out.extend(format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1).bytes());
    for offset in offsets {
        out.extend(format!("{offset:010} 00000 n \n").bytes());
    }
    out.extend(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n",
            objects.len() + 1
        )
        .bytes(),
    );
    out
}

const PAGE: &str = "1 0 0 rg 0 0 300 300 re f\n\
    0 0 1 rg 30 30 60 30 re f\n\
    0 g BT /F1 24 Tf 30 240 Td (Hola mundo) Tj ET\n\
    q 60 0 0 30 150 150 cm /Im1 Do Q";

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 0.05
}

// S126-01: the pages and their sizes in px at 96 per inch; a file that is
// not a PDF and a page past the last are unreadable.
#[test]
fn s126_01_pages_and_sizes() {
    let bytes = pdf(&[(300, 300, PAGE), (600, 300, "")]);
    let info = pdf_info(&bytes).expect("a pdf");
    assert_eq!(info.pages.len(), 2);
    assert!(near(info.pages[0].0, 400.0) && near(info.pages[0].1, 400.0));
    assert!(near(info.pages[1].0, 800.0) && near(info.pages[1].1, 400.0));
    assert_eq!(pdf_info(b"not a pdf"), Err(VectorError::Unreadable));
    assert_eq!(
        pdf_page(&bytes, 2, &[], &|_| "Inter".to_owned()).map(|_| ()),
        Err(VectorError::Unreadable)
    );
}

// S126-07, S126-06, S126-02: the red fill over the whole page is the
// background; the blue rectangle a shape in page px, y down; the text a box
// in px with its size.
#[test]
fn s126_07_full_page_fill_is_the_background() {
    let bytes = pdf(&[(300, 300, PAGE)]);
    let asked = std::cell::RefCell::new(Vec::new());
    let page = pdf_page(
        &bytes,
        0,
        &["Inter"],
        &|missing: &gafira_io_vector::MissingFont| {
            asked.borrow_mut().push(missing.widths.len());
            "Chosen".to_owned()
        },
    )
    .expect("the page");
    assert_eq!(
        page.background,
        Some(Color::Srgb(Rgba::new(1.0, 0.0, 0.0, 1.0)))
    );
    let shapes: Vec<_> = page
        .items
        .iter()
        .filter_map(|item| match item {
            PdfItem::Shape(shape, _) => Some(shape),
            _ => None,
        })
        .collect();
    assert_eq!(shapes.len(), 1, "the background is not a shape");
    let (x, y, w, h) = shapes[0].bounds;
    assert!(
        near(x, 40.0) && near(y, 320.0) && near(w, 80.0) && near(h, 40.0),
        "{:?}",
        shapes[0].bounds
    );
    let text = page
        .items
        .iter()
        .find_map(|item| match item {
            PdfItem::Text(text) => Some(text),
            _ => None,
        })
        .expect("a text box");
    let span = &text.node.content.paragraphs[0].spans[0];
    assert_eq!(span.text, "Hola mundo");
    // S126-05: a font Gafira has not is set in the family the chooser picks,
    // told the widths of the letters it drew («Hola mundo»: 8 of them).
    assert_eq!(span.style.font, "Chosen");
    assert_eq!(*asked.borrow(), [8]);
    assert!(near(span.style.size, 32.0));
    assert!(near(text.bounds.0, 40.0));
    assert!(!page.truncated);
}

// S126-08: a picture keeps its pixels and takes its soft mask as alpha, in
// its box in page px.
#[test]
fn s126_08_image_with_soft_mask_keeps_alpha() {
    let bytes = pdf(&[(300, 300, PAGE)]);
    let page = pdf_page(&bytes, 0, &[], &|_| "Inter".to_owned()).expect("the page");
    let image = page
        .items
        .iter()
        .find_map(|item| match item {
            PdfItem::Image(image) => Some(image),
            _ => None,
        })
        .expect("a picture");
    assert_eq!((image.width, image.height), (2, 1));
    assert_eq!(image.rgba, [255, 0, 0, 255, 0, 255, 0, 0]);
    let (x, y, w, h) = image.bounds;
    assert!(
        near(x, 200.0) && near(y, 160.0) && near(w, 80.0) && near(h, 40.0),
        "{:?}",
        image.bounds
    );
}

// S126-12: a page drawn small for Biblioteca, in its proportions.
#[test]
fn s126_12_a_page_thumbnail() {
    let bytes = pdf(&[(600, 300, "1 0 0 rg 0 0 600 300 re f")]);
    let (rgba, w, h) = pdf_thumbnail(&bytes, 0, 100.0).expect("a picture");
    assert_eq!((w, h), (100, 50));
    let at = |x: usize, y: usize| &rgba[(y * w as usize + x) * 4..][..4];
    assert_eq!(at(50, 25), [255, 0, 0, 255]);
}
