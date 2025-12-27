use leptos::prelude::*;

#[component]
pub fn Dialog(
    #[prop(into)] open: Signal<bool>,
    #[prop(into)] on_close: Callback<()>,
    children: ChildrenFn,
) -> impl IntoView {
    view! {
        <Show when=move || open.get()>
            <div class="flex fixed inset-0 z-50 justify-center items-center" data-testid="dialog-overlay">
                // Backdrop
                <div
                    class="absolute inset-0 bg-black/50 backdrop-blur-sm"
                    on:click=move |_| on_close.run(())
                    data-testid="dialog-backdrop"
                ></div>

                // Dialog content
                <div
                    class="relative z-10 p-6 mx-4 w-full max-w-md rounded-lg border shadow-lg bg-card"
                    data-testid="dialog-content"
                >
                    {children()}
                </div>
            </div>
        </Show>
    }
}

#[component]
pub fn DialogHeader(children: Children) -> impl IntoView {
    view! {
        <div class="flex flex-col gap-2 mb-4" data-testid="dialog-header">
            {children()}
        </div>
    }
}

#[component]
pub fn DialogTitle(children: Children) -> impl IntoView {
    view! {
        <h2 class="text-lg font-semibold leading-none" data-testid="dialog-title">
            {children()}
        </h2>
    }
}

#[component]
pub fn DialogDescription(children: Children) -> impl IntoView {
    view! {
        <p class="text-sm text-muted-foreground" data-testid="dialog-description">
            {children()}
        </p>
    }
}

#[component]
pub fn DialogFooter(children: Children) -> impl IntoView {
    view! {
        <div class="flex gap-2 justify-end mt-6" data-testid="dialog-footer">
            {children()}
        </div>
    }
}
