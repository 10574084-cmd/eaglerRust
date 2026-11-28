use std::cell::RefCell;
use std::rc::Rc;

use wasm_bindgen::{closure::Closure, JsCast, JsValue};
use web_sys::{
    console, Document, Event, HtmlElement, HtmlIFrameElement, HtmlInputElement, Url,
};

fn required<T: JsCast>(document: &Document, id: &str) -> Result<T, JsValue> {
    let element = document
        .get_element_by_id(id)
        .ok_or_else(|| JsValue::from_str(&format!("No existe el elemento #{id}")))?;

    element
        .dyn_into::<T>()
        .map_err(|_| JsValue::from_str(&format!("El elemento #{id} tiene un tipo inesperado")))
}

fn bind_open_button(
    document: &Document,
    id: &str,
    input: &HtmlInputElement,
) -> Result<(), JsValue> {
    let button: HtmlElement = required(document, id)?;
    let input = input.clone();

    let callback = Closure::<dyn FnMut(Event)>::new(move |_| {
        input.click();
    });

    button.add_event_listener_with_callback("click", callback.as_ref().unchecked_ref())?;
    callback.forget();
    Ok(())
}

fn is_html_file(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower.ends_with(".html") || lower.ends_with(".htm")
}

pub fn init() -> Result<(), JsValue> {
    let window = web_sys::window()
        .ok_or_else(|| JsValue::from_str("No hay ventana del navegador"))?;
    let document = window
        .document()
        .ok_or_else(|| JsValue::from_str("No hay documento HTML"))?;

    let input: HtmlInputElement = required(&document, "runtime-file")?;
    let frame: HtmlIFrameElement = required(&document, "game-frame")?;
    let welcome: HtmlElement = required(&document, "welcome-panel")?;
    let status: HtmlElement = required(&document, "status-text")?;
    let current_url = Rc::new(RefCell::new(None::<String>));

    bind_open_button(&document, "select-client", &input)?;
    bind_open_button(&document, "change-client", &input)?;

    let input_for_change = input.clone();
    let frame_for_change = frame.clone();
    let welcome_for_change = welcome.clone();
    let status_for_change = status.clone();
    let url_for_change = Rc::clone(&current_url);

    let on_change = Closure::<dyn FnMut(Event)>::new(move |_| {
        let result = (|| -> Result<(), JsValue> {
            let files = input_for_change
                .files()
                .ok_or_else(|| JsValue::from_str("El navegador no entregó la lista de archivos"))?;
            let file = files
                .get(0)
                .ok_or_else(|| JsValue::from_str("No se seleccionó ningún archivo"))?;
            let file_name = file.name();

            if !is_html_file(&file_name) {
                return Err(JsValue::from_str("Selecciona un archivo .html o .htm"));
            }

            // File hereda de Blob. El Blob URL mantiene el archivo en el navegador;
            // no se envía al servidor ni se incorpora al repositorio.
            let blob: &web_sys::Blob = file.unchecked_ref();
            let object_url = Url::create_object_url_with_blob(blob)?;

            if let Some(previous_url) = url_for_change.borrow_mut().replace(object_url.clone()) {
                let _ = Url::revoke_object_url(&previous_url);
            }

            frame_for_change.set_attribute(
                "allow",
                "autoplay; fullscreen; gamepad; clipboard-read; clipboard-write; pointer-lock",
            )?;
            frame_for_change.set_attribute("allowfullscreen", "")?;
            frame_for_change.set_src(&object_url);
            frame_for_change.style().set_property("display", "block")?;
            welcome_for_change.style().set_property("display", "none")?;

            let size_mb = file.size() / 1_048_576.0;
            status_for_change.set_text_content(Some(&format!(
                "Cliente seleccionado: {file_name} ({size_mb:.1} MiB). El archivo se ejecuta localmente."
            )));
            input_for_change.set_value("");
            Ok(())
        })();

        if let Err(error) = result {
            console::error_1(&error);
            status_for_change.set_text_content(Some(
                &error
                    .as_string()
                    .unwrap_or_else(|| "No se pudo abrir el archivo seleccionado.".to_string()),
            ));
        }
    });

    input.add_event_listener_with_callback("change", on_change.as_ref().unchecked_ref())?;
    on_change.forget();

    let frame_for_clear = frame.clone();
    let welcome_for_clear = welcome.clone();
    let status_for_clear = status.clone();
    let input_for_clear = input.clone();
    let url_for_clear = Rc::clone(&current_url);
    let clear_button: HtmlElement = required(&document, "unload-client")?;

    let on_clear = Closure::<dyn FnMut(Event)>::new(move |_| {
        let result = (|| -> Result<(), JsValue> {
            if let Some(previous_url) = url_for_clear.borrow_mut().take() {
                let _ = Url::revoke_object_url(&previous_url);
            }

            frame_for_clear.remove_attribute("src")?;
            frame_for_clear.style().set_property("display", "none")?;
            welcome_for_clear.style().set_property("display", "grid")?;
            input_for_clear.set_value("");
            status_for_clear.set_text_content(Some(
                "Cliente cerrado. Selecciona otro HTML para iniciar una sesión.",
            ));
            Ok(())
        })();

        if let Err(error) = result {
            console::error_1(&error);
        }
    });

    clear_button.add_event_listener_with_callback("click", on_clear.as_ref().unchecked_ref())?;
    on_clear.forget();

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::is_html_file;

    #[test]
    fn accepts_html_extensions_without_case_sensitivity() {
        assert!(is_html_file("26.3-wasm.html"));
        assert!(is_html_file("client.HTM"));
    }

    #[test]
    fn rejects_other_files() {
        assert!(!is_html_file("client.wasm"));
        assert!(!is_html_file("textures.zip"));
    }
}
