use crate::error::AppError;
use base64::{engine::general_purpose::STANDARD, Engine as _};
use image::{ImageFormat, ImageReader, Limits};
use regex::Regex;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::io::{self, Cursor, Write};
use std::sync::OnceLock;

const MAX_IMAGE_BYTES: usize = 4 * 1024 * 1024;
const MAX_TOTAL_BYTES: usize = 12 * 1024 * 1024;
const MAX_IMAGE_REFERENCES: usize = 32;

pub struct BookImage {
    pub filename: String,
    pub media_type: &'static str,
    pub bytes: Vec<u8>,
}

#[derive(Clone, Copy)]
pub enum ImageTarget {
    Epub,
    Pdf,
}

/// Rewrite self-contained raster images only. Files and remote URLs are never
/// fetched here: repository-scoped resolution needs explicit provenance.
pub fn prepare_book_images(
    html: &str,
    target: ImageTarget,
) -> Result<(String, Vec<BookImage>), AppError> {
    static TAG: OnceLock<Regex> = OnceLock::new();
    static SRC: OnceLock<Regex> = OnceLock::new();
    let tags = TAG.get_or_init(|| Regex::new(r"(?is)<img\b[^>]*>").unwrap());
    let source = SRC.get_or_init(|| Regex::new(r#"(?i)(?:^|\s)src="([^"]*)""#).unwrap());
    let mut output = String::with_capacity(html.len());
    let mut images = Vec::<BookImage>::new();
    let mut seen = HashMap::<[u8; 32], usize>::new();
    let mut seen_output = HashMap::<[u8; 32], usize>::new();
    let mut last = 0;
    let mut total_bytes = 0_usize;
    let mut total_output_bytes = 0_usize;
    for (count, tag) in tags.find_iter(html).enumerate() {
        if count >= MAX_IMAGE_REFERENCES {
            return Err(AppError::Validation(
                "Product Book has too many images".into(),
            ));
        }
        let capture = source
            .captures(tag.as_str())
            .ok_or_else(|| AppError::Validation("Product Book image source is invalid".into()))?;
        let matched = capture.get(1).unwrap();
        let (mut media_type, format, mut suffix, encoded) = parse_source(matched.as_str())?;
        if encoded.len() > MAX_IMAGE_BYTES.div_ceil(3) * 4 {
            return Err(AppError::Validation(
                "Product Book image exceeds 4 MiB".into(),
            ));
        }
        let bytes = STANDARD
            .decode(encoded)
            .map_err(|_| AppError::Validation("Product Book image has invalid base64".into()))?;
        if bytes.is_empty() || bytes.len() > MAX_IMAGE_BYTES {
            return Err(AppError::Validation(
                "Product Book image exceeds 4 MiB or is empty".into(),
            ));
        }
        if image::guess_format(&bytes).ok() != Some(format) {
            return Err(AppError::Validation(
                "Product Book image type does not match its contents".into(),
            ));
        }
        if format == ImageFormat::Png && is_animated_png(&bytes) {
            return Err(AppError::Validation(
                "Animated PNG images are not yet supported in Product Book exports".into(),
            ));
        }
        let digest: [u8; 32] = Sha256::digest(&bytes).into();
        let index = if let Some(index) = seen.get(&digest) {
            *index
        } else {
            total_bytes = total_bytes.saturating_add(bytes.len());
            if total_bytes > MAX_TOTAL_BYTES {
                return Err(AppError::Validation(
                    "Product Book images exceed 12 MiB total".into(),
                ));
            }
            let mut reader = ImageReader::with_format(Cursor::new(&bytes), format);
            let mut limits = Limits::default();
            limits.max_image_width = Some(2048);
            limits.max_image_height = Some(2048);
            limits.max_alloc = Some(32 * 1024 * 1024);
            if format == ImageFormat::Gif {
                validate_static_gif(&bytes, limits.clone())?;
            }
            let metadata = if format == ImageFormat::WebP {
                use image::ImageDecoder;
                let mut decoder = image::codecs::webp::WebPDecoder::new(Cursor::new(&bytes))
                    .map_err(|_| {
                        AppError::Validation("Product Book WebP image is corrupt".into())
                    })?;
                if decoder.has_animation() {
                    return Err(AppError::Validation(
                        "Animated WebP images are not yet supported in Product Book exports".into(),
                    ));
                }
                let orientation = decoder.orientation().map_err(|_| {
                    AppError::Validation("Product Book WebP metadata is corrupt".into())
                })?;
                let profile = decoder.icc_profile().map_err(|_| {
                    AppError::Validation("Product Book WebP color profile is corrupt".into())
                })?;
                Some((orientation, profile))
            } else {
                None
            };
            reader.limits(limits);
            let mut decoded = reader.decode().map_err(|_| {
                AppError::Validation(
                    "Product Book image is corrupt or exceeds the 2048-pixel limit".into(),
                )
            })?;
            let bytes = if matches!(format, ImageFormat::WebP | ImageFormat::Bmp) {
                use image::ImageEncoder;
                let profile = if let Some((orientation, profile)) = metadata {
                    decoded.apply_orientation(orientation);
                    profile
                } else {
                    None
                };
                let rgba = decoded.into_rgba8();
                let mut output = LimitedImageWriter(Vec::new());
                let mut encoder = image::codecs::png::PngEncoder::new(&mut output);
                if let Some(profile) = profile {
                    encoder.set_icc_profile(profile).map_err(|_| {
                        AppError::Validation(
                            "Product Book color profile cannot be preserved".into(),
                        )
                    })?;
                }
                encoder
                    .write_image(
                        rgba.as_raw(),
                        rgba.width(),
                        rgba.height(),
                        image::ExtendedColorType::Rgba8,
                    )
                    .map_err(|_| {
                        AppError::Validation(
                            "Converted Product Book image exceeds 4 MiB or could not be encoded"
                                .into(),
                        )
                    })?;
                media_type = "image/png";
                suffix = "png";
                output.0
            } else {
                bytes
            };
            let output_digest: [u8; 32] = Sha256::digest(&bytes).into();
            let index = if let Some(index) = seen_output.get(&output_digest) {
                *index
            } else {
                total_output_bytes = total_output_bytes.saturating_add(bytes.len());
                if total_output_bytes > MAX_TOTAL_BYTES {
                    return Err(AppError::Validation(
                        "Converted Product Book images exceed 12 MiB total".into(),
                    ));
                }
                let hash = output_digest
                    .iter()
                    .map(|b| format!("{b:02x}"))
                    .collect::<String>();
                let index = images.len();
                images.push(BookImage {
                    filename: format!("{hash}.{suffix}"),
                    media_type,
                    bytes,
                });
                seen_output.insert(output_digest, index);
                index
            };
            seen.insert(digest, index);
            index
        };
        let replacement = match target {
            ImageTarget::Epub => format!("images/{}", images[index].filename),
            ImageTarget::Pdf => format!(
                "data:{};base64,{}",
                images[index].media_type,
                STANDARD.encode(&images[index].bytes)
            ),
        };
        let start = tag.start() + matched.start();
        let end = tag.start() + matched.end();
        output.push_str(&html[last..start]);
        output.push_str(&replacement);
        last = end;
    }
    output.push_str(&html[last..]);
    Ok((output, images))
}

struct LimitedImageWriter(Vec<u8>);
impl Write for LimitedImageWriter {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if bytes.len() > MAX_IMAGE_BYTES.saturating_sub(self.0.len()) {
            return Err(io::Error::other("converted image exceeds limit"));
        }
        self.0.extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn validate_static_gif(bytes: &[u8], limits: Limits) -> Result<(), AppError> {
    use image::{AnimationDecoder, ImageDecoder};
    let invalid = || {
        AppError::Validation("Product Book GIF is corrupt or exceeds the 2048-pixel limit".into())
    };
    let mut decoder =
        image::codecs::gif::GifDecoder::new(Cursor::new(bytes)).map_err(|_| invalid())?;
    decoder.set_limits(limits).map_err(|_| invalid())?;
    let mut frames = decoder.into_frames();
    frames.next().ok_or_else(invalid)?.map_err(|_| invalid())?;
    match frames.next() {
        None => Ok(()),
        Some(Err(_)) => Err(invalid()),
        Some(Ok(_)) => Err(AppError::Validation(
            "Animated GIF images are not yet supported in Product Book exports".into(),
        )),
    }
}

fn is_animated_png(bytes: &[u8]) -> bool {
    let mut offset = 8_usize;
    while offset.saturating_add(12) <= bytes.len() {
        let size = u32::from_be_bytes(bytes[offset..offset + 4].try_into().unwrap()) as usize;
        if &bytes[offset + 4..offset + 8] == b"acTL" {
            return true;
        }
        let Some(next) = offset.checked_add(size).and_then(|n| n.checked_add(12)) else {
            break;
        };
        if next > bytes.len() {
            break;
        }
        offset = next;
    }
    false
}

fn parse_source(source: &str) -> Result<(&'static str, ImageFormat, &'static str, &str), AppError> {
    let (header, encoded) = source.split_once(',').ok_or_else(|| AppError::Validation("Only embedded PNG, JPEG, BMP, static GIF and static WebP images are currently supported in Product Book exports".into()))?;
    if header.eq_ignore_ascii_case("data:image/png;base64") {
        Ok(("image/png", ImageFormat::Png, "png", encoded))
    } else if header.eq_ignore_ascii_case("data:image/jpeg;base64") {
        Ok(("image/jpeg", ImageFormat::Jpeg, "jpg", encoded))
    } else if header.eq_ignore_ascii_case("data:image/gif;base64") {
        Ok(("image/gif", ImageFormat::Gif, "gif", encoded))
    } else if header.eq_ignore_ascii_case("data:image/webp;base64") {
        Ok(("image/webp", ImageFormat::WebP, "webp", encoded))
    } else if header.eq_ignore_ascii_case("data:image/bmp;base64") {
        Ok(("image/bmp", ImageFormat::Bmp, "bmp", encoded))
    } else {
        Err(AppError::Validation("Only embedded PNG, JPEG, BMP, static GIF and static WebP images are currently supported in Product Book exports".into()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;

    fn fixture(format: ImageFormat, width: u32) -> String {
        let mut output = Cursor::new(Vec::new());
        image::DynamicImage::new_rgb8(width, 2)
            .write_to(&mut output, format)
            .unwrap();
        let mime = match format {
            ImageFormat::Png => "image/png",
            ImageFormat::Gif => "image/gif",
            ImageFormat::WebP => "image/webp",
            ImageFormat::Bmp => "image/bmp",
            _ => "image/jpeg",
        };
        format!(
            "data:{mime};base64,{}",
            STANDARD.encode(output.into_inner())
        )
    }

    #[test]
    fn bmp_is_converted_to_png_for_epub_and_pdf() {
        let bmp = fixture(ImageFormat::Bmp, 2);
        let html = format!("<img src=\"{bmp}\" /><img src=\"{bmp}\" />");
        for target in [ImageTarget::Epub, ImageTarget::Pdf] {
            let (rewritten, images) = prepare_book_images(&html, target).unwrap();
            assert_eq!(images.len(), 1);
            assert_eq!(images[0].media_type, "image/png");
            assert_eq!(
                image::guess_format(&images[0].bytes).unwrap(),
                ImageFormat::Png
            );
            assert_eq!(
                image::load_from_memory(&images[0].bytes).unwrap().width(),
                2
            );
            assert!(!rewritten.contains("data:image/bmp"));
            assert_eq!(
                rewritten
                    .matches(if matches!(target, ImageTarget::Pdf) {
                        "data:image/png;base64,"
                    } else {
                        "images/"
                    })
                    .count(),
                2
            );
            let oversized = format!("<img src=\"{}\" />", fixture(ImageFormat::Bmp, 2049));
            assert!(prepare_book_images(&oversized, target).is_err());
            let wrong_type = html.replace("image/bmp", "image/png");
            assert!(prepare_book_images(&wrong_type, target).is_err());
        }
    }

    #[test]
    fn static_webp_converts_to_png_and_animated_webp_is_rejected() {
        let webp = fixture(ImageFormat::WebP, 2);
        let html = format!("<img src=\"{webp}\" /><img src=\"{webp}\" />");
        let (epub_html, images) = prepare_book_images(&html, ImageTarget::Epub).unwrap();
        assert_eq!(images.len(), 1);
        assert_eq!(images[0].media_type, "image/png");
        assert_eq!(
            image::guess_format(&images[0].bytes).unwrap(),
            ImageFormat::Png
        );
        assert_eq!(epub_html.matches(&images[0].filename).count(), 2);
        let png = format!(
            "data:image/png;base64,{}",
            STANDARD.encode(&images[0].bytes)
        );
        let mixed = format!("<img src=\"{webp}\" /><img src=\"{png}\" />");
        let (mixed_html, mixed_images) = prepare_book_images(&mixed, ImageTarget::Epub).unwrap();
        assert_eq!(mixed_images.len(), 1);
        assert_eq!(mixed_html.matches(&mixed_images[0].filename).count(), 2);
        assert_eq!(
            image::load_from_memory(&images[0].bytes)
                .unwrap()
                .to_rgba8(),
            image::load_from_memory(&STANDARD.decode(webp.split_once(',').unwrap().1).unwrap())
                .unwrap()
                .to_rgba8()
        );
        let (pdf_html, _) = prepare_book_images(&html, ImageTarget::Pdf).unwrap();
        assert!(pdf_html.contains("data:image/png;base64,"));
        assert!(!pdf_html.contains("data:image/webp"));

        // Build a minimal valid one-frame animated WebP around the encoded frame.
        let frame = STANDARD.decode(webp.split_once(',').unwrap().1).unwrap();
        let mut body =
            b"WEBPVP8X\x0a\0\0\0\x02\0\0\0\x01\0\0\x01\0\0ANIM\x06\0\0\0\0\0\0\0\0\0".to_vec();
        let mut payload = vec![0_u8; 16];
        payload[6] = 1;
        payload[9] = 1;
        payload.extend_from_slice(&frame[12..]);
        body.extend_from_slice(b"ANMF");
        body.extend_from_slice(&(payload.len() as u32).to_le_bytes());
        body.extend_from_slice(&payload);
        if !payload.len().is_multiple_of(2) {
            body.push(0);
        }
        let mut animated = b"RIFF".to_vec();
        animated.extend_from_slice(&(body.len() as u32).to_le_bytes());
        animated.extend_from_slice(&body);
        assert!(
            image::codecs::webp::WebPDecoder::new(Cursor::new(&animated))
                .unwrap()
                .has_animation()
        );
        let animated = format!(
            "<img src=\"data:image/webp;base64,{}\" />",
            STANDARD.encode(animated)
        );
        for target in [ImageTarget::Epub, ImageTarget::Pdf] {
            assert!(prepare_book_images(&animated, target)
                .err()
                .unwrap()
                .to_string()
                .contains("Animated WebP"));
            let oversized = format!("<img src=\"{}\" />", fixture(ImageFormat::WebP, 2049));
            assert!(prepare_book_images(&oversized, target).is_err());
        }
    }

    #[test]
    fn webp_exif_orientation_is_applied_before_png_conversion() {
        let mut encoded = Cursor::new(Vec::new());
        image::DynamicImage::new_rgb8(2, 1)
            .write_to(&mut encoded, ImageFormat::WebP)
            .unwrap();
        let frame = encoded.into_inner();
        let mut body = b"WEBPVP8X\x0a\0\0\0\x28\0\0\0\x01\0\0\0\0\0".to_vec();
        let profile = b"test-profile";
        body.extend_from_slice(b"ICCP");
        body.extend_from_slice(&(profile.len() as u32).to_le_bytes());
        body.extend_from_slice(profile);
        body.extend_from_slice(&frame[12..]);
        let exif = b"II\x2a\0\x08\0\0\0\x01\0\x12\x01\x03\0\x01\0\0\0\x06\0\0\0\0\0\0\0";
        body.extend_from_slice(b"EXIF");
        body.extend_from_slice(&(exif.len() as u32).to_le_bytes());
        body.extend_from_slice(exif);
        let mut webp = b"RIFF".to_vec();
        webp.extend_from_slice(&(body.len() as u32).to_le_bytes());
        webp.extend_from_slice(&body);
        let html = format!(
            "<img src=\"data:image/webp;base64,{}\" />",
            STANDARD.encode(webp)
        );
        let (_, images) = prepare_book_images(&html, ImageTarget::Epub).unwrap();
        assert_eq!(
            (
                image::load_from_memory(&images[0].bytes).unwrap().width(),
                image::load_from_memory(&images[0].bytes).unwrap().height()
            ),
            (1, 2)
        );
        use image::ImageDecoder;
        let mut decoder =
            image::codecs::png::PngDecoder::new(Cursor::new(&images[0].bytes)).unwrap();
        assert_eq!(decoder.icc_profile().unwrap().unwrap(), profile);
    }

    #[test]
    fn embedded_images_are_validated_deduplicated_and_packaged() {
        let png = fixture(ImageFormat::Png, 2);
        let jpeg = fixture(ImageFormat::Jpeg, 2);
        let gif = fixture(ImageFormat::Gif, 2);
        let html = format!("<html><head></head><body><img src=\"{png}\" /><img src=\"{png}\" /><img src=\"{jpeg}\" /><img src=\"{gif}\" /></body></html>");
        let (epub_html, images) = prepare_book_images(&html, ImageTarget::Epub).unwrap();
        assert_eq!(images.len(), 3);
        assert_eq!(epub_html.matches(&images[0].filename).count(), 2);
        assert!(!epub_html.contains("data:image"));
        let archive = crate::services::product_book_epub::render_epub_archive_with_images(
            "Book",
            &epub_html,
            &[],
            "Author",
            "en",
            &images,
        )
        .unwrap();
        let mut zip = zip::ZipArchive::new(Cursor::new(archive)).unwrap();
        let mut manifest = String::new();
        zip.by_name("OEBPS/content.opf")
            .unwrap()
            .read_to_string(&mut manifest)
            .unwrap();
        for image in &images {
            assert!(manifest.contains(&format!("images/{}", image.filename)));
            assert!(manifest.contains(image.media_type));
            let mut bytes = Vec::new();
            zip.by_name(&format!("OEBPS/images/{}", image.filename))
                .unwrap()
                .read_to_end(&mut bytes)
                .unwrap();
            assert_eq!(bytes, image.bytes);
        }
        let (pdf_html, _) = prepare_book_images(&html, ImageTarget::Pdf).unwrap();
        assert!(pdf_html.contains(&png));
        assert!(pdf_html.contains(&jpeg));
        assert!(pdf_html.contains(&gif));
        let small_gif = "<img src=\"data:image/gif;base64,R0lGODlhAQABAIAAAAAAAP///yH5BAEAAAAALAAAAAABAAEAAAIBRAA7\" />";
        assert!(prepare_book_images(small_gif, ImageTarget::Epub).is_ok());
        let browser_fixture = "<img src=\"data:image/gif;base64,R0lGODdhEQANAJEAAAAAAB4eHv///wAAACH5BAkAAAMALAAAAAARAA0AAAINjI+py+0Po5y02otfAQA7\" />";
        assert!(prepare_book_images(browser_fixture, ImageTarget::Epub).is_ok());
    }

    #[test]
    fn rejects_external_bad_oversized_and_mismatched_images() {
        let png = fixture(ImageFormat::Png, 2);
        for source in [
            "https://example.com/image.png".to_string(),
            "images/example.png".into(),
            "data:image/png;base64,%%%".into(),
            png.replace("image/png", "image/jpeg"),
            fixture(ImageFormat::Png, 2049),
        ] {
            let html = format!("<img src=\"{source}\" />");
            assert!(
                prepare_book_images(&html, ImageTarget::Epub).is_err(),
                "source should be rejected"
            );
        }
        assert!(prepare_book_images("<img />", ImageTarget::Epub).is_err());
        assert!(prepare_book_images(
            "<img data-src=\"data:image/png;base64,AAAA\" />",
            ImageTarget::Epub
        )
        .is_err());
        let repeated = format!("<img src=\"{png}\" />").repeat(MAX_IMAGE_REFERENCES + 1);
        assert!(prepare_book_images(&repeated, ImageTarget::Epub).is_err());
        let mut animated = STANDARD.decode(png.split_once(',').unwrap().1).unwrap();
        animated.splice(
            33..33,
            [
                0, 0, 0, 8, b'a', b'c', b'T', b'L', 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0,
            ],
        );
        assert!(is_animated_png(&animated));
        let animated_source = format!(
            "<img src=\"data:image/png;base64,{}\" />",
            STANDARD.encode(animated)
        );
        assert!(prepare_book_images(&animated_source, ImageTarget::Epub).is_err());
        let mut animated_gif = Cursor::new(Vec::new());
        {
            let mut encoder = image::codecs::gif::GifEncoder::new(&mut animated_gif);
            let first = image::Frame::new(image::RgbaImage::new(2, 2));
            let second = image::Frame::new(image::RgbaImage::new(2, 2));
            encoder.encode_frames([first, second]).unwrap();
        }
        let animated_source = format!(
            "<img src=\"data:image/gif;base64,{}\" />",
            STANDARD.encode(animated_gif.into_inner())
        );
        let short_animation = "<img src=\"data:image/gif;base64,R0lGODlhAQABAIAAAAAAAP///yH5BAEAAAAALAAAAAABAAEAAAIBRAAsAAAAAAEAAQAAAgFEADs=\" />";
        for target in [ImageTarget::Epub, ImageTarget::Pdf] {
            assert!(prepare_book_images(&animated_source, target)
                .err()
                .unwrap()
                .to_string()
                .contains("Animated GIF"));
            assert!(prepare_book_images(short_animation, target)
                .err()
                .unwrap()
                .to_string()
                .contains("Animated GIF"));
            let too_wide = format!("<img src=\"{}\" />", fixture(ImageFormat::Gif, 2049));
            assert!(prepare_book_images(&too_wide, target).is_err());
            let broken = "<img src=\"data:image/gif;base64,R0lGODlh\" />";
            assert!(prepare_book_images(broken, target).is_err());
        }
    }

    #[tokio::test]
    #[ignore = "requires a configured Chromium and Playwright installation"]
    async fn static_gif_renders_in_pdf_worker() {
        let gif = fixture(ImageFormat::Gif, 2);
        let html = format!("<html><head><style>body {{ background: white }}</style></head><body><p>Static GIF fixture</p><img src=\"{gif}\" alt=\"Black square\" width=\"200\" height=\"200\" /></body></html>");
        let (prepared, _) = prepare_book_images(&html, ImageTarget::Pdf).unwrap();
        let trim = serde_json::json!({"pageWidth":"6in","pageHeight":"9in","marginTop":"0.75in","marginRight":"0.72in","marginBottom":"0.85in","marginLeft":"0.82in","label":"Trade"});
        let pdf = crate::services::product_book_pdf::render_pdf(&prepared, "GIF fixture", &trim)
            .await
            .unwrap();
        assert!(pdf.starts_with(b"%PDF-"));
        if let Some(path) = std::env::var_os("ARUVI_GIF_TEST_PDF_OUTPUT") {
            std::fs::write(path, pdf).unwrap();
        }
    }
}
