use resvg::{tiny_skia, usvg};
use regex::Regex;
use std::path::{Path, PathBuf};

struct SvgRef {
    svg_path: String,
    explicit_w: Option<u32>,
    explicit_h: Option<u32>,
}

fn extract_svg_refs(content: &str) -> Vec<SvgRef> {
    let block_re = Regex::new(r"(?s)Image\s*\{([^}]+)\}").unwrap();
    let url_re   = Regex::new(r#"@image-url\("([^"]+\.svg)"\)"#).unwrap();
    let w_re     = Regex::new(r"width\s*:\s*(\d+)px").unwrap();
    let h_re     = Regex::new(r"height\s*:\s*(\d+)px").unwrap();

    let mut refs = Vec::new();
    for block in block_re.captures_iter(content) {
        let body = &block[1];
        if let Some(url) = url_re.captures(body) {
            let explicit_w = w_re.captures(body).map(|c| c[1].parse::<u32>().unwrap());
            let explicit_h = h_re.captures(body).map(|c| c[1].parse::<u32>().unwrap());

            if explicit_w.is_none() && explicit_h.is_none() {
                println!("cargo:warning=Skipping {} — no width or height found in Image block", &url[1]);
                continue;
            }

            refs.push(SvgRef {
                svg_path: url[1].to_string(),
                explicit_w,
                explicit_h,
            });
        }
    }
    refs
}

fn convert_svg(svg_path: &Path, r: &SvgRef, out_path: &Path) {
    let svg_data = std::fs::read(svg_path)
        .expect(&format!("error: Failed to read SVG: {}", svg_path.display()));

    let opt = usvg::Options::default();
    let tree = usvg::Tree::from_data(&svg_data, &opt)
        .expect(&format!("error: Failed to parse SVG: {}", svg_path.display()));

    let natural_w = tree.size().width();
    let natural_h = tree.size().height();
    let aspect = natural_w / natural_h;

    let (width, height) = match (r.explicit_w, r.explicit_h) {
        (Some(w), Some(h)) => (w, h),
        (Some(w), None)    => (w, (w as f32 / aspect).round() as u32),
        (None,    Some(h)) => ((h as f32 * aspect).round() as u32, h),
        (None,    None)    => unreachable!(),
    };

    let mut pixmap = tiny_skia::Pixmap::new(width, height)
        .expect(&format!("error: Failed to create pixmap {}x{} for {}", width, height, svg_path.display()));

    let transform = tiny_skia::Transform::from_scale(
        width  as f32 / natural_w,
        height as f32 / natural_h,
    );

    resvg::render(&tree, transform, &mut pixmap.as_mut());

    pixmap.save_png(out_path)
        .expect(&format!("error: Failed to save PNG: {}", out_path.display()));
}

fn needs_conversion(svg_path: &Path, png_out: &Path) -> bool {
    if !png_out.exists() {
        return true;
    }
    let svg_modified = std::fs::metadata(svg_path).and_then(|m| m.modified());
    let png_modified = std::fs::metadata(png_out).and_then(|m| m.modified());
    match (svg_modified, png_modified) {
        (Ok(svg_t), Ok(png_t)) => svg_t > png_t,
        _ => true,
    }
}

fn strip_comments(content: &str) -> String {
    // Remove block comments first, then single-line comments
    let block_re = Regex::new(r"(?s)/\*.*?\*/").unwrap();
    let line_re  = Regex::new(r"//[^\n]*").unwrap();
    let s = block_re.replace_all(content, "");
    line_re.replace_all(&s, "").to_string()
}

fn rewrite_to_absolute(content: &str, slint_parent: &Path) -> String {
    // Operate on comment-stripped content so commented-out paths are never resolved
    let stripped = strip_comments(content);

    // Rewrite relative import paths to absolute
    let import_re = Regex::new(r#"import\s+"([^"]+)""#).unwrap();
    let patched = import_re.replace_all(&stripped, |caps: &regex::Captures| {
        let original = &caps[1];
        if original.starts_with('.') {
            let abs = slint_parent.join(original)
                .canonicalize()
                .expect(&format!("error: Failed to resolve import: {}", original));
            format!("import \"{}\"", abs.to_str().unwrap().replace('\\', "/"))
        } else {
            caps[0].to_string()
        }
    });

    // Rewrite relative @image-url paths for non-svg files (svgs handled separately)
    let image_url_re = Regex::new(r#"@image-url\("([^"]+)"\)"#).unwrap();
    let patched = image_url_re.replace_all(&patched, |caps: &regex::Captures| {
        let original = &caps[1];
        if original.ends_with(".svg") || !original.starts_with('.') {
            return caps[0].to_string();
        }
        let abs = slint_parent.join(original)
            .canonicalize()
            .expect(&format!("error: Failed to resolve image-url: {}", original));
        format!("@image-url(\"{}\")", abs.to_str().unwrap().replace('\\', "/"))
    });

    patched.to_string()
}

fn process_slint_file(
    slint_path: &Path,
    generated_dir: &Path,
    patched_dir: &Path,
) -> PathBuf {
    let slint_abs = slint_path.canonicalize()
        .expect(&format!("error: Failed to canonicalize slint path: {}", slint_path.display()));
    let slint_parent = slint_abs.parent().unwrap();

    let content = std::fs::read_to_string(slint_path).unwrap();

    // Extract SVG refs from comment-stripped content
    let stripped = strip_comments(&content);
    let svg_refs = extract_svg_refs(&stripped);

    // Rewrite all relative paths to absolute (imports, non-svg images)
    let mut patched = rewrite_to_absolute(&content, slint_parent);

    // Handle SVG -> PNG conversion and rewrite those urls
    for r in &svg_refs {
        let svg_path = slint_parent.join(&r.svg_path);
        let stem = Path::new(&r.svg_path).file_stem().unwrap().to_str().unwrap();

        let png_name = match (r.explicit_w, r.explicit_h) {
            (Some(w), Some(h)) => format!("{}_{}x{}.png", stem, w, h),
            (Some(w), None)    => format!("{}_w{}.png", stem, w),
            (None,    Some(h)) => format!("{}_h{}.png", stem, h),
            (None,    None)    => unreachable!(),
        };

        let png_out = generated_dir.join(&png_name);

        if needs_conversion(&svg_path, &png_out) {
            println!("cargo:warning=Converting {} -> {} ({:?}x{:?})",
                r.svg_path, png_name, r.explicit_w, r.explicit_h);
            convert_svg(&svg_path, r, &png_out);
        }

        let abs_png = png_out.canonicalize()
            .expect(&format!("error: Failed to canonicalize: {}", png_out.display()));
        let abs_png_str = abs_png.to_str().unwrap().replace('\\', "/");

        let svg_abs = svg_path.canonicalize()
            .expect(&format!("error: Failed to canonicalize svg: {}", svg_path.display()));
        let svg_abs_str = svg_abs.to_str().unwrap().replace('\\', "/");

        patched = patched
            .replace(
                &format!("@image-url(\"{}\")", r.svg_path),
                &format!("@image-url(\"{}\")", abs_png_str),
            )
            .replace(
                &format!("@image-url(\"{}\")", svg_abs_str),
                &format!("@image-url(\"{}\")", abs_png_str),
            );
    }

    //let rel = slint_path.strip_prefix("ui").unwrap();
    //println!("cargo:warning=Writing patched slint file for {} to {}", slint_path.display(), patched_dir.display());
    //println!("cargo:warning=Slint parent dir: {}", slint_parent.display());

    let canonical_slint = slint_path.canonicalize().unwrap();
    let canonical_parent = slint_parent.canonicalize().unwrap();

    let rel = canonical_slint.strip_prefix(&canonical_parent).unwrap();
    //let rel = slint_path.strip_prefix(slint_parent).unwrap();
    let out_slint = patched_dir.join(rel);
    std::fs::create_dir_all(out_slint.parent().unwrap()).unwrap();
    std::fs::write(&out_slint, patched).unwrap();

    out_slint
}


/*
/// Returns the name of the last exported component in a `.slint` file.
/// Useful in `build.rs` to auto-detect the main window.
pub fn last_exported_component(slint_path: impl AsRef<Path>) -> Option<String> {
    let src = std::fs::read_to_string(slint_path).ok()?;
    
    src.lines()
        .filter_map(|line| {
            let trimmed = line.trim();
            if trimmed.starts_with("export component ") {
                trimmed.split_whitespace().nth(2).map(str::to_string)
            } else {
                None
            }
        })
        .last()
}
*/

///! Build helper for Slint UI files, with optional SVG->PNG conversion on release builds.
pub fn build(main_slint_file: &str, convert_svg_on_release: bool) {

    let filename = main_slint_file;
    let manifest_dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let main_slint: PathBuf;

    if convert_svg_on_release && std::env::var("PROFILE").unwrap() == "release" {

        // Derive the UI directory from the provided file path (e.g. "ui/main.slint" → "ui")
        let file_path = Path::new(filename);
        let ui_dir = file_path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .map(|p| manifest_dir.join(p))
            .unwrap_or_else(|| manifest_dir.clone());

        println!("cargo:warning=Release build: SVGs will be converted to PNGs");
        let out_dir = PathBuf::from(std::env::var("OUT_DIR").unwrap());
        let generated_dir = out_dir.join("generated_img");
        let patched_dir   = out_dir.join("patched_ui");
        std::fs::create_dir_all(&generated_dir).unwrap();
        std::fs::create_dir_all(&patched_dir).unwrap();

        let ui_dir_str = ui_dir.to_str().unwrap();
        println!("cargo:rerun-if-changed={}", ui_dir_str);
        println!("cargo:rerun-if-changed=res/img");

        let glob_pattern = format!("{}/**/*.slint", ui_dir_str);
        let slint_files: Vec<PathBuf> = glob::glob(&glob_pattern)
            .unwrap()
            .filter_map(Result::ok)
            .collect();

        let patched_files: Vec<PathBuf> = slint_files
            .iter()
            .map(|f| process_slint_file(f, &generated_dir, &patched_dir))
            .collect();

        main_slint = patched_files
            .iter()
            .find(|f| filename.ends_with(f.file_name().unwrap().to_str().unwrap()))
            .expect(&format!("error: Could not find {}", filename))
            .to_path_buf();
    } else {
        main_slint = manifest_dir.join(filename);
    }

    let config = slint_build::CompilerConfiguration::new()
        .embed_resources(slint_build::EmbedResourcesKind::EmbedForSoftwareRenderer)
        .with_sdf_fonts(true);
    slint_build::compile_with_config(&main_slint, config).unwrap();
    slint_build::print_rustc_flags().unwrap();

}
