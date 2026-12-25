use crate::data::SkillData;
use leptos::prelude::*;

#[component]
pub fn SkillModal(skill: SkillData) -> impl IntoView {
    let label = skill.name.clone();
    view! {
        <dialog id=skill.id aria-label=label class="modal modal-bottom sm:modal-middle">
            <div class="modal-box">
                <h3><i class=skill.icon aria-hidden="true" style:--icon-color=skill.color></i>{skill.name}</h3>
                <p>{skill.description}</p>
                {(!skill.projects.is_empty()).then(|| view! {
                    <h4>"Proyectos"</h4>
                    <ul>
                        {skill.projects.into_iter().map(|p| view! {
                            <li>
                                <strong>{p.name}</strong>
                                <p>{p.description}</p>
                            </li>
                        }).collect_view()}
                    </ul>
                })}
                <div class="modal-action">
                    <form method="dialog" class="w-full">
                        <button class="btn btn-primary w-full">"Cerrar"</button>
                    </form>
                </div>
            </div>
            <form method="dialog" class="modal-backdrop">
                <button aria-label="Cerrar al pulsar fuera" tabindex="-1"></button>
            </form>
        </dialog>
    }
}
