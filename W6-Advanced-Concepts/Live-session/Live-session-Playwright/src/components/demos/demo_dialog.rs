use leptos::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::dialog::{Dialog, DialogDescription, DialogFooter, DialogHeader, DialogTitle};

#[component]
pub fn DemoDialog() -> impl IntoView {
    let open_signal = RwSignal::new(false);

    let open_dialog = move |_| {
        open_signal.set(true);
    };

    let close_dialog = move |_| {
        open_signal.set(false);
    };

    view! {
        <div class="flex flex-col gap-4">
            <Button on:click=open_dialog attr:data-testid="open-dialog-button">
                "Open Dialog"
            </Button>

            <Dialog
                open=open_signal.read_only()
                on_close=Callback::new(move |_| {
                    open_signal.set(false);
                })
            >
                <DialogHeader>
                    <DialogTitle>"Dialog Title"</DialogTitle>
                    <DialogDescription>
                        "This is a dialog description. It explains what the dialog is for and provides context."
                    </DialogDescription>
                </DialogHeader>

                <div class="py-4" data-testid="dialog-body">
                    <p class="text-sm">"This is the main content of the dialog. You can put any content here."</p>
                </div>

                <DialogFooter>
                    <Button variant=ButtonVariant::Outline on:click=close_dialog attr:data-testid="cancel-button">
                        "Cancel"
                    </Button>
                    <Button on:click=close_dialog attr:data-testid="confirm-button">
                        "Confirm"
                    </Button>
                </DialogFooter>
            </Dialog>
        </div>
    }
}
