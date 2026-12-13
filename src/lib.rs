use js_sys::{encode_uri_component, Array, Date};
use wasm_bindgen::{closure::Closure, prelude::*, JsCast};
use web_sys::{
    Document, Element, Event, FormData, HtmlButtonElement, HtmlElement, HtmlFormElement,
    IntersectionObserver, IntersectionObserverEntry, IntersectionObserverInit, KeyboardEvent,
    PointerEvent, Window,
};

// Set this to a WhatsApp number in international format, using digits only.
const WHATSAPP_NUMBER: &str = "";

fn element(document: &Document, selector: &str) -> Result<Element, JsValue> {
    document
        .query_selector(selector)?
        .ok_or_else(|| JsValue::from_str(&format!("Missing element: {selector}")))
}

fn valid_number(number: &str) -> bool {
    (8..=15).contains(&number.len()) && number.bytes().all(|b| b.is_ascii_digit())
}

fn close_menu(button: &Element, nav: &Element) -> Result<(), JsValue> {
    button.set_attribute("aria-expanded", "false")?;
    button.set_attribute("aria-label", "Open menu")?;
    nav.class_list().remove_1("is-open")
}

fn setup_contact(document: &Document, window: &Window) -> Result<(), JsValue> {
    let form: HtmlFormElement = element(document, "#contact-form")?.dyn_into()?;
    let note = element(document, "#form-note")?;
    let button: HtmlButtonElement =
        element(document, "#contact-form button[type=submit]")?.dyn_into()?;
    if valid_number(WHATSAPP_NUMBER) {
        button.set_disabled(false);
        note.set_text_content(Some("Your message will open in WhatsApp for you to send."));
    }
    let form_for_submit = form.clone();
    let window = window.clone();
    let submit = Closure::<dyn FnMut(Event)>::new(move |event: Event| {
        event.prevent_default();
        if !valid_number(WHATSAPP_NUMBER) {
            note.set_text_content(Some(
                "Contact details are being set up. Please check back soon.",
            ));
            return;
        }
        if let Ok(data) = FormData::new_with_form(&form_for_submit) {
            let field = |name| data.get(name).as_string().unwrap_or_default();
            let message = format!(
                "Hello! I'd like to talk about a website.\n\nName: {}\nBusiness: {}\nProject: {}",
                field("name"),
                field("business"),
                field("project")
            );
            let url = format!(
                "https://wa.me/{WHATSAPP_NUMBER}?text={}",
                encode_uri_component(&message)
            );
            let _ =
                window.open_with_url_and_target_and_features(&url, "_blank", "noopener,noreferrer");
            note.set_text_content(Some("Your WhatsApp conversation is ready to send."));
        }
    });
    form.add_event_listener_with_callback("submit", submit.as_ref().unchecked_ref())?;
    submit.forget();
    Ok(())
}

fn setup_menu(document: &Document) -> Result<(), JsValue> {
    let button = element(document, ".menu-toggle")?;
    let nav = element(document, "#main-nav")?;
    let (toggle_button, toggle_nav) = (button.clone(), nav.clone());
    let toggle = Closure::<dyn FnMut(Event)>::new(move |_| {
        let opening = toggle_button.get_attribute("aria-expanded").as_deref() != Some("true");
        let _ =
            toggle_button.set_attribute("aria-expanded", if opening { "true" } else { "false" });
        let _ = toggle_button.set_attribute(
            "aria-label",
            if opening { "Close menu" } else { "Open menu" },
        );
        let _ = toggle_nav
            .class_list()
            .toggle_with_force("is-open", opening);
    });
    button.add_event_listener_with_callback("click", toggle.as_ref().unchecked_ref())?;
    toggle.forget();
    let (link_button, link_nav) = (button.clone(), nav.clone());
    let link = Closure::<dyn FnMut(Event)>::new(move |event: Event| {
        if event
            .target()
            .and_then(|target| target.dyn_into::<Element>().ok())
            .and_then(|target| target.closest("a").ok().flatten())
            .is_some()
        {
            let _ = close_menu(&link_button, &link_nav);
        }
    });
    nav.add_event_listener_with_callback("click", link.as_ref().unchecked_ref())?;
    link.forget();
    let escape = Closure::<dyn FnMut(KeyboardEvent)>::new(move |event: KeyboardEvent| {
        if event.key() == "Escape"
            && button.get_attribute("aria-expanded").as_deref() == Some("true")
        {
            let _ = close_menu(&button, &nav);
            if let Some(button) = button.dyn_ref::<HtmlElement>() {
                let _ = button.focus();
            }
        }
    });
    document.add_event_listener_with_callback("keydown", escape.as_ref().unchecked_ref())?;
    escape.forget();
    Ok(())
}

fn setup_reveal(document: &Document, window: &Window) -> Result<(), JsValue> {
    if !js_sys::Reflect::has(window.as_ref(), &JsValue::from_str("IntersectionObserver"))?
        || !window
            .match_media("(prefers-reduced-motion: no-preference)")?
            .map(|q| q.matches())
            .unwrap_or(false)
    {
        return Ok(());
    }
    let callback = Closure::<dyn FnMut(Array, IntersectionObserver)>::new(
        move |entries: Array, observer: IntersectionObserver| {
            for entry in entries.iter() {
                if let Ok(entry) = entry.dyn_into::<IntersectionObserverEntry>() {
                    if entry.is_intersecting() {
                        let target = entry.target();
                        let _ = target.class_list().add_1("is-visible");
                        observer.unobserve(&target);
                    }
                }
            }
        },
    );
    let options = IntersectionObserverInit::new();
    options.set_threshold(&JsValue::from_f64(0.08));
    let observer =
        IntersectionObserver::new_with_options(callback.as_ref().unchecked_ref(), &options)?;
    let elements = document.query_selector_all(".reveal")?;
    for index in 0..elements.length() {
        if let Some(node) = elements.item(index) {
            if let Ok(element) = node.dyn_into::<Element>() {
                observer.observe(&element);
            }
        }
    }
    if let Some(root) = document.document_element() {
        root.class_list().add_1("motion-ready")?;
    }
    callback.forget();
    Ok(())
}

fn setup_art(document: &Document, window: &Window) -> Result<(), JsValue> {
    let art: HtmlElement = element(document, ".hero-art")?.dyn_into()?;
    let motion = window.match_media("(prefers-reduced-motion: no-preference)")?;
    let pointer = window.match_media("(hover: hover) and (pointer: fine)")?;
    let moving_art = art.clone();
    let moving = Closure::<dyn FnMut(PointerEvent)>::new(move |event: PointerEvent| {
        if !motion.as_ref().map(|q| q.matches()).unwrap_or(false)
            || !pointer.as_ref().map(|q| q.matches()).unwrap_or(false)
        {
            return;
        }
        let bounds = moving_art.get_bounding_client_rect();
        if bounds.width() == 0.0 || bounds.height() == 0.0 {
            return;
        }
        let x = (f64::from(event.client_x()) - bounds.left()) / bounds.width() - 0.5;
        let y = (f64::from(event.client_y()) - bounds.top()) / bounds.height() - 0.5;
        let _ = moving_art
            .style()
            .set_property("--pointer-x", &format!("{}px", x * 12.0));
        let _ = moving_art
            .style()
            .set_property("--pointer-y", &format!("{}px", y * 12.0));
    });
    art.add_event_listener_with_callback("pointermove", moving.as_ref().unchecked_ref())?;
    moving.forget();
    let leaving_art = art.clone();
    let leaving = Closure::<dyn FnMut(Event)>::new(move |_| {
        let _ = leaving_art.style().remove_property("--pointer-x");
        let _ = leaving_art.style().remove_property("--pointer-y");
    });
    art.add_event_listener_with_callback("pointerleave", leaving.as_ref().unchecked_ref())?;
    leaving.forget();
    Ok(())
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    let window = web_sys::window().ok_or_else(|| JsValue::from_str("Window unavailable"))?;
    let document = window
        .document()
        .ok_or_else(|| JsValue::from_str("Document unavailable"))?;
    element(&document, "#year")?.set_text_content(Some(&Date::new_0().get_full_year().to_string()));
    setup_contact(&document, &window)?;
    setup_menu(&document)?;
    setup_reveal(&document, &window)?;
    setup_art(&document, &window)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::valid_number;
    #[test]
    fn whatsapp_number_requires_international_digits() {
        assert!(valid_number("12345678"));
        assert!(valid_number("123456789012345"));
        for invalid in [
            "",
            "1234567",
            "1234567890123456",
            "+12345678",
            "1234 5678",
            "１２３４５６７８",
        ] {
            assert!(!valid_number(invalid));
        }
    }
}
