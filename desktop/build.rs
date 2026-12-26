use resvg::{tiny_skia, usvg};
use std::{env, fs, path::PathBuf};

fn raster(svg: &str, scale: f32) -> Vec<u8> {
    let tree = usvg::Tree::from_str(svg, &usvg::Options::default()).expect("valid SVG");
    let mut image = tiny_skia::Pixmap::new(
        (tree.size().width() * scale).round() as u32,
        (tree.size().height() * scale).round() as u32,
    )
    .unwrap();
    resvg::render(
        &tree,
        tiny_skia::Transform::from_scale(scale, scale),
        &mut image.as_mut(),
    );
    image.encode_png().unwrap()
}

fn main() {
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    // Read the literal only. Never execute the web application at build time.
    let source = "../site/src/lib/awards-data.ts";
    println!("cargo:rerun-if-changed={source}");
    let ts = fs::read_to_string(source).unwrap();
    let literal = ts
        .split_once("export const GOTY_AWARDS")
        .and_then(|(_, rest)| rest.split_once('='))
        .and_then(|(_, rest)| rest.split_once("];"))
        .expect("expected the GOTY_AWARDS array in awards-data.ts")
        .0;
    let years: serde_json::Value =
        json5::from_str(&format!("{literal}]")).expect("GOTY_AWARDS array");
    fs::write(out.join("awards.json"), serde_json::to_vec(&years).unwrap()).unwrap();

    println!("cargo:rerun-if-changed=assets");
    for file in fs::read_dir("assets").unwrap() {
        let path = file.unwrap().path();
        if path.extension().is_some_and(|x| x == "svg") {
            let name = path.file_stem().unwrap().to_string_lossy();
            let svg = fs::read_to_string(&path).unwrap();
            fs::write(out.join(format!("{name}.png")), raster(&svg, 1.)).unwrap();
        }
    }
    // ICO stores multiple PNGs, including a native-sized small taskbar mark.
    let sizes = [16u16, 24, 32, 48, 64, 128, 256];
    let mut header = vec![0, 0, 1, 0, sizes.len() as u8, 0];
    let mut pixels = vec![];
    for size in sizes {
        let png = raster(include_str!("assets/ims.svg"), size as f32 / 128.);
        header.extend([size as u8, size as u8, 0, 0, 1, 0, 32, 0]);
        header.extend((png.len() as u32).to_le_bytes());
        header.extend(((6 + 16 * sizes.len() + pixels.len()) as u32).to_le_bytes());
        pixels.extend(png);
    }
    header.extend(pixels);
    let icon = out.join("ims.ico");
    fs::write(&icon, header).unwrap();
    let rc = out.join("ims.rc");
    let version = env!("CARGO_PKG_VERSION");
    let numeric = format!(
        "{},{},{},0",
        env!("CARGO_PKG_VERSION_MAJOR"),
        env!("CARGO_PKG_VERSION_MINOR"),
        env!("CARGO_PKG_VERSION_PATCH")
    );
    let icon = icon.display().to_string().replace('\\', "/");
    let resources = format!(
        r#"
1 ICON "{icon}"
1 VERSIONINFO
FILEVERSION {numeric}
PRODUCTVERSION {numeric}
FILEOS 0x40004
FILETYPE 0x1
BEGIN
    BLOCK "StringFileInfo"
    BEGIN
        BLOCK "040904B0"
        BEGIN
            VALUE "FileDescription", "IMS Games"
            VALUE "FileVersion", "{version}"
            VALUE "InternalName", "ims-games"
            VALUE "OriginalFilename", "ims-games.exe"
            VALUE "ProductName", "IMS Games"
            VALUE "ProductVersion", "{version}"
        END
    END
    BLOCK "VarFileInfo"
    BEGIN
        VALUE "Translation", 0x0409, 1200
    END
END
"#
    );
    fs::write(&rc, resources).unwrap();
    embed_resource::compile(rc, embed_resource::NONE)
        .manifest_required()
        .expect("Windows icon");
}
