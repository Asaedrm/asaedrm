use crate::components::skill_modal::SkillModal;
use crate::data::get_skill_details;
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::HtmlDialogElement;

#[component]
pub fn SkillBadge(name: &'static str) -> impl IntoView {
    let skill = get_skill_details(name);
    let modal_id = skill.id.clone();

    view! {
        <>
            <button
                type="button"
                aria-haspopup="dialog"
                on:click=move |_| {
                    let doc = web_sys::window().unwrap().document().unwrap();
                    if let Some(el) = doc.get_element_by_id(&modal_id) {
                        let dialog = el.unchecked_into::<HtmlDialogElement>();
                        let _ = dialog.show_modal();
                    }
                }
            >
                <i class=skill.icon.clone() style:--icon-color=skill.color.clone() aria-hidden="true"></i>
                {name}
            </button>

            <SkillModal skill=skill />
        </>
    }
}
