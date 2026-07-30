use super::{NavButtonKind, FlatButton, buttons_mut, FlatText, texts_mut, rects_mut, FlatRect};

use slint::SharedString;
use alloc::vec::Vec;
use alloc::string::String;

pub struct Spec {
    pub name: String,
    pub value: String,
    pub monospace: bool,
}

static mut SUMMARY: Vec<Spec> = Vec::new();
static mut DETAILS: Vec<Spec> = Vec::new();

//static mut TITLE: Option<String> = None;
static mut TITLE: Option<SharedString> = None;
static mut HEADLINE: Option<SharedString> = None;
static mut BADGE: Option<SharedString> = None;

static mut SCROLL_Y: f32 = 0.0;
static mut CONTENT_HEIGHT: f32 = 0.0;
static mut VIEWPORT_HEIGHT: f32 = 0.0;

static mut RENDER_SUMMARY: bool = false;

fn set_scroll_y(y: f32) { unsafe { 
    if y < 0.0 { 
        SCROLL_Y = 0.0;
    } else if y > content_height() - viewport_height() {
        SCROLL_Y = content_height() - viewport_height();
    } else {
        SCROLL_Y = y;
    }
}}

pub fn details() -> &'static [Spec] {
    unsafe { &DETAILS }
}

fn scroll_y() -> f32 {
    unsafe { SCROLL_Y }
}

fn content_height() -> f32 {
    unsafe { CONTENT_HEIGHT }
}

fn set_content_height(h: f32) {
    unsafe { CONTENT_HEIGHT = h; }
}

fn viewport_height() -> f32 {
    unsafe { VIEWPORT_HEIGHT }
}

fn set_viewport_height(h: f32) {
    unsafe { VIEWPORT_HEIGHT = h; }
}

fn get_title() -> SharedString {
    #[allow(static_mut_refs)]
    unsafe { TITLE.clone().unwrap_or_default() }
}
fn get_headline() -> SharedString {
    #[allow(static_mut_refs)]
    unsafe { HEADLINE.clone().unwrap_or_default() }
}
fn get_badge() -> SharedString {
    #[allow(static_mut_refs)]
    unsafe { BADGE.clone().unwrap_or_default() }
}

/// Show the settings menu
//pub fn set(details: Vec<Spec>, summary: Vec<Spec>) {

    //set_summary(summary);
    //set_details(details);
    //unsafe {
        //SUMMARY = summary;
        //DETAILS = details;
    //}

    //super::set_title("Settings");
    //super::set_nav_button(NavButtonKind::Back);
    //super::set_headline("");
    //super::show_message("");
    //super::set_network_state(false);

    //super::show_buttons();

//}

pub fn clear() {
    set_scroll_y(0.0);
}

pub fn set_summary(title: &str, headline: &str, badge: &str, summary: Vec<Spec>) {
    unsafe { 
        SUMMARY = summary;
        TITLE = Some(title.into());
        HEADLINE = Some(headline.into());
        BADGE = Some(badge.into());
    }
}

pub fn set_details(details: Vec<Spec>) {
    unsafe { DETAILS = details; }
}

fn render() {
    if unsafe { RENDER_SUMMARY } {
        render_summary();
    } else {
        render_details();
    }
}

fn render_details() {

    super::clear();

    //super::set_buttons(&["close", "approve"], &["Cancel", "Approve"], NavButtonKind::Close);

    super::set_title("Details".into());

    super::set_headline("".into());

    super::set_nav_button(NavButtonKind::Back);

    //let mut y = super::header_height();
    let mut y = 3.0;

    let mut max_width = 0.0;
    for spec in unsafe { DETAILS.iter() } {
        let width = super::text_width(spec.value.clone().into(), 18, spec.monospace);

        if width > max_width {
            max_width = width;
        }
    }

    let details_x = (super::SCREEN_WIDTH as f32 - max_width) / 2.0;

    for spec in unsafe { DETAILS.iter() } {
      //texts_mut().push(FlatText {
      //    x: summary_x,
      //    y: y,
      //    width: max_width,
      //    height: super::LABEL_SIZE as f32 * 1.5,
      //    size: super::LABEL_SIZE as f32,
      //    centered: false,
      //    text: SharedString::from(spec.name.clone()),
      //    opacity: 0.6,
      //    monospace: false,
      //});
      buttons_mut().push(FlatButton {
          x: details_x,
          y: y - scroll_y(),
          width: max_width,
          height: super::LABEL_SIZE as f32 * 1.5,
          size: super::LABEL_SIZE as f32,
          centered: false,
          text: SharedString::from(spec.name.clone()),
          id: SharedString::default(),
          padding: 0.0,
          chevron: false,
          selected: false,
          opacity: 0.6,
          monospace: false,
          keypad_button: false,
      });
      y += super::LABEL_SIZE as f32 * 1.25;

      let h = super::text_height(spec.value.clone().into(), 
                                 super::FONT_SIZE as i8, spec.monospace);

      buttons_mut().push(FlatButton {
          x: details_x,
          y: y - scroll_y(),
          width: max_width,
          height: h,
          //height: super::FONT_SIZE as f32,
          size: super::FONT_SIZE as f32,
          centered: false,
          text: SharedString::from(spec.value.clone()),
          id: SharedString::default(),
          padding: 0.0,
          chevron: false,
          selected: false,
          opacity: 1.0,
          //monospace: false,
          monospace: spec.monospace,
          keypad_button: false,
      });

      y += h + super::FONT_SIZE as f32 * 0.5;

    }

    y += super::FONT_SIZE as f32 * 2.0;


    set_content_height(y - super::header_height());

    render_scrollbar();



    super::bind_buttons();
    super::bind_rects();
}

pub fn show_summary() {
    unsafe { RENDER_SUMMARY = true; }
    render();
}

pub fn show_details() {
    unsafe { RENDER_SUMMARY = false; }
    render();
}

pub fn handle_event(id: &str) -> bool {

    debug!("Received event: {}", id);
    //let scroll_step = content_height() / (content_height() / (viewport_height() * 0.9)).round() as f32;
    let ratio = content_height() / (viewport_height() * 0.9);
    let rounded = (ratio + 0.5) as u32 as f32;
    let scroll_step = content_height() / rounded;

    if id == "page_up" {
        set_scroll_y(scroll_y() - scroll_step);
        render();
        return true;
    } else if id == "page_down" {
        set_scroll_y(scroll_y() + scroll_step);
        render();
        return true;
    } else if id == "details" {
        show_details();
        return true;
    } else if id == "back" {
        if unsafe { !RENDER_SUMMARY } {
            show_summary();
            return true;
        }
    }
    return false;
}

fn render_scrollbar() {


    let scroll_button_h = super::HEADLINE_SIZE as f32;

    //set_viewport_height(super::SCREEN_HEIGHT as f32 - super::header_height());
    set_viewport_height(205.0);

    if content_height() <= viewport_height() {
        super::window().set_scrollbar_visible(false);
        return;
    }

    super::window().set_scrollbar_visible(true);

    let thumb_height = (viewport_height() / content_height()) * viewport_height();

    let y = 0.0; // header_height()

    // scrollbar background
    rects_mut().push(FlatRect::rounded(
        super::SCREEN_WIDTH as f32 - 15.0 + 6.0, 
        y + scroll_button_h - 8.0,
        3.0, viewport_height() - scroll_button_h * 2.0 + 16.0,
        (228, 228, 228), 1.0,
    ));

    // thumb
    let thumb_y = scroll_y() / content_height() * (viewport_height() - 18.0);
    rects_mut().push(FlatRect::rounded(
        super::SCREEN_WIDTH as f32 - 15.0 + 4.0, 
        y + 8.0 + thumb_y,
        7.0, thumb_height,
        (198, 198, 198), 2.0,
    ));

    if scroll_y() > 0.0 {
        buttons_mut().push(FlatButton {
          x: super::SCREEN_WIDTH as f32 - 16.0,
          y: y,
          width: super::HEADLINE_SIZE as f32,
          height: super::HEADLINE_SIZE as f32,
          //height: super::FONT_SIZE as f32,
          size: super::HEADLINE_SIZE as f32,
          centered: false,
          text: SharedString::from("↑"),
          id: SharedString::from("page_up"),
          padding: 0.0,
          chevron: false,
          selected: false,
          opacity: 0.6,
          monospace: false,
          keypad_button: false,
        });
    }

    if scroll_y() < content_height() - viewport_height() {
        buttons_mut().push(FlatButton {
          x: super::SCREEN_WIDTH as f32 - 16.0,
          y: viewport_height() - super::HEADLINE_SIZE as f32,
          width: super::HEADLINE_SIZE as f32,
          height: super::HEADLINE_SIZE as f32,
          //height: super::FONT_SIZE as f32,
          size: super::HEADLINE_SIZE as f32,
          centered: false,
          text: SharedString::from("↓"),
          id: SharedString::from("page_down"),
          padding: 0.0,
          chevron: false,
          selected: false,
          opacity: 0.6,
          monospace: false,
          keypad_button: false,
        });
    }
}

pub fn render_summary() {

    super::clear();

    super::set_buttons(&["close", "approve"], &["Cancel", "Approve"], NavButtonKind::Close);

    super::set_title(get_title());
    //super::set_buttons(
    super::set_headline(get_headline());
    super::show_message("");
    super::set_network_state(false);

    // calculate max width of specs summary
    let badge_width   = super::label_width(get_badge());
    let details_width = super::label_width("Details ›".into());

    let mut max_width = badge_width + details_width;
    for spec in unsafe { SUMMARY.iter() } {
        let width = super::text_width(spec.value.clone().into(), 18, spec.monospace);

        if width > max_width {
            max_width = width;
        }
    }

    let summary_x = (super::SCREEN_WIDTH as f32 - max_width) / 2.0;

    let height = super::LABEL_SIZE as f32 * 2.0 
                 + unsafe { SUMMARY.len() as f32 } 
                   * (super::LABEL_SIZE as f32 + super::FONT_SIZE as f32) * 1.5;

    let mut y = super::HEADLINE_SIZE as f32 * 1.5 + 
        (205.0 - 
           (super::BUTTON_HEIGHT as f32 + super::header_height() + height)) / 2.0;
     
    buttons_mut().push(FlatButton {
       x: summary_x - super::LABEL_SIZE as f32 / 2.0,
       y: y,
       width: badge_width + super::LABEL_SIZE as f32,
       height: super::LABEL_SIZE as f32 * 1.5,
       size: super::LABEL_SIZE as f32,
       id: SharedString::default(),
       text: get_badge(),
       padding: 0.0,
       chevron: false,
       centered: true,
       selected: true,
       keypad_button: false,
       opacity: 1.0,
       monospace: false,
    });

    if details().len() > 0 {
        buttons_mut().push(FlatButton {
           x: summary_x + max_width - details_width + super::label_width(">".into()),
           y: y,
           width: details_width,
           height: super::LABEL_SIZE as f32 * 1.5,
           size: super::LABEL_SIZE as f32,
           id: SharedString::from("details"),
           text: SharedString::from("Details ›"),
           padding: 0.0,
           chevron: false,
           centered: false,
           selected: false,
           keypad_button: false,
           opacity: 1.0,
           monospace: false,
        });
    }

    y += super::LABEL_SIZE as f32 * 2.0;

    for spec in unsafe { SUMMARY.iter() } {
      //texts_mut().push(FlatText {
      //    x: summary_x,
      //    y: y,
      //    width: max_width,
      //    height: super::LABEL_SIZE as f32 * 1.5,
      //    size: super::LABEL_SIZE as f32,
      //    centered: false,
      //    text: SharedString::from(spec.name.clone()),
      //    opacity: 0.6,
      //    monospace: false,
      //});
      buttons_mut().push(FlatButton {
          x: summary_x,
          y: y,
          width: max_width,
          height: super::LABEL_SIZE as f32 * 1.5,
          size: super::LABEL_SIZE as f32,
          centered: false,
          text: SharedString::from(spec.name.clone()),
          id: SharedString::default(),
          padding: 0.0,
          chevron: false,
          selected: false,
          opacity: 0.6,
          monospace: false,
          keypad_button: false,
      });
      y += super::LABEL_SIZE as f32 * 1.5;

      let h = super::text_height(spec.value.clone().into(), 
                                 super::FONT_SIZE as i8, spec.monospace);

      buttons_mut().push(FlatButton {
          x: summary_x,
          y: y,
          width: max_width,
          height: h,
          //height: super::FONT_SIZE as f32,
          size: super::FONT_SIZE as f32,
          centered: false,
          text: SharedString::from(spec.value.clone()),
          id: SharedString::default(),
          padding: 0.0,
          chevron: false,
          selected: false,
          opacity: 1.0,
          //monospace: false,
          monospace: spec.monospace,
          keypad_button: false,
      });

      y += h + super::FONT_SIZE as f32 * 0.5;

    }

    super::bind_buttons();

}

