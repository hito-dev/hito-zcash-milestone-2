#![cfg_attr(not(feature = "build"), no_std)]
extern crate alloc;

use alloc::{boxed::Box, rc::Rc};
use slint::platform::{
    Platform, WindowAdapter,
    software_renderer::{MinimalSoftwareWindow, RepaintBufferType, LineBufferProvider, Rgb565Pixel},
};
use hito_core::drivers::{Time, Display, Touch};

//use slint::platform::software_renderer::{LineBufferProvider, Rgba8Pixel}; // + remove Rgb565Pixel from TargetPixel

pub use slint;
pub use slint::include_modules;

#[cfg(feature = "build")]
mod asset_converter;
#[cfg(feature = "build")]
pub use asset_converter::build;

pub struct HitoSlintPlatform {
    window: Rc<MinimalSoftwareWindow>,
}

impl Platform for HitoSlintPlatform {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
        Ok(self.window.clone())
    }
    fn duration_since_start(&self) -> core::time::Duration {
        core::time::Duration::from_millis(Time::now_ms())
    }
}

static mut LINE_BUFFER: [Rgb565Pixel; Display::WIDTH as usize] 
    = [Rgb565Pixel(0); Display::WIDTH as usize];
//static mut LINE_BUFFER: [Rgba8Pixel; Display::WIDTH as usize] =
    //[Rgba8Pixel(0); Display::WIDTH as usize]; // initializer depends on type layout

struct DisplayWrapper;

impl LineBufferProvider for DisplayWrapper {
    type TargetPixel = Rgb565Pixel;
    fn process_line(&mut self, line: usize, range: core::ops::Range<usize>, render_fn: impl FnOnce(&mut [Self::TargetPixel])) {
        unsafe { render_fn(&mut LINE_BUFFER[range.clone()]); }
        let raw_pixels: &[u16] = unsafe {
            core::slice::from_raw_parts(LINE_BUFFER[range.clone()].as_ptr() as *const u16, range.len())
        };
        //debug!("Drawing line {} (range {}..{})", line, range.start, range.end);
        Display::draw_line_buffer(range.start as u16, line as u16, raw_pixels);
    }
}

use core::cell::OnceCell;

struct SingleThreaded<T>(T);
unsafe impl<T> Sync for SingleThreaded<T> {}

static WINDOW: SingleThreaded<OnceCell<Rc<MinimalSoftwareWindow>>> = 
    SingleThreaded(OnceCell::new());
//static WINDOW: OnceCell<Rc<MinimalSoftwareWindow>> = OnceCell::new();
//
//use slint::fontique_07::{self, fontique};
//use slint::fontique_07::fontique;

//use alloc::sync::Arc;

//fn install_fallback_font() {
//    let blob = fontique::Blob::new(alloc::sync::Arc::new(
//        include_bytes!("../../hito_ui/res/fonts/subset/Roboto-UI.ttf").to_vec(),
//    ));
//
//    let mut collection = fontique_07::shared_collection();
//    let fonts = collection.register_fonts(blob, None);
//
//    let ids = fonts.iter().map(|f| f.0);
//
//    collection.append_fallbacks(
//        fontique::FallbackKey::new("Zyyy", None),
//        ids.clone(),
//    );
//}

pub fn init<T: slint::ComponentHandle + 'static>(create: impl FnOnce() -> T) -> T {
    Display::init();
    Touch::init();

    let window = MinimalSoftwareWindow::new(RepaintBufferType::ReusedBuffer);
    window.set_size(slint::PhysicalSize::new(Display::WIDTH as u32, Display::HEIGHT as u32));
    WINDOW.0.set(window.clone()).ok();

    //install_fallback_font();

    slint::platform::set_platform(Box::new(HitoSlintPlatform { window: window.clone() })).unwrap();

    let ui = create();
    ui.show().unwrap();
    ui
}

#[inline(always)]
pub fn run(mut on_tick: impl FnMut() + 'static, on_redraw: impl Fn() + 'static) -> ! {
    let window = WINDOW.0.get().unwrap();
    let mut last_pos: Option<slint::LogicalPosition> = None;

    let mut display_on = false;

    loop {
        if let Some((x, y)) = Touch::xy() {
            let pos = slint::LogicalPosition::new(x as f32, y as f32);
            if last_pos.is_none() {
                window.dispatch_event(slint::platform::WindowEvent::PointerPressed {
                    position: pos,
                    button: slint::platform::PointerEventButton::Left,
                });
            } else {
                window.dispatch_event(slint::platform::WindowEvent::PointerMoved { position: pos });
            }
            last_pos = Some(pos);
        } else if let Some(pos) = last_pos.take() {
            window.dispatch_event(slint::platform::WindowEvent::PointerReleased {
                position: pos,
                button: slint::platform::PointerEventButton::Left,
            });
        }

        slint::platform::update_timers_and_animations();
        window.draw_if_needed(|renderer| { 
            renderer.render_by_line(DisplayWrapper {}); 
            // TODO - add hack to paint qr code if needed, and an animated one
        });

        if !display_on {
            // TODO get brightness saved value from brightness driver
            Display::set_brightness(100);
            display_on = true;
        }

        on_tick();

        Time::sleep_ms(5);
    }
}

//pub fn build(main_slint_file: &str) {
//    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
//
//    let slint_file = std::path::Path::new(&manifest_dir).join(main_slint_file);
//
//    let config = slint_build::CompilerConfiguration::new()
//        .embed_resources(slint_build::EmbedResourcesKind::EmbedForSoftwareRenderer);
//    slint_build::compile_with_config(slint_file, config).unwrap();
//    slint_build::print_rustc_flags().unwrap();
//}
