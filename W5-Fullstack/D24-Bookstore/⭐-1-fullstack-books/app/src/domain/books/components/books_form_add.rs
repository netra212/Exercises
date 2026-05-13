use leptos::ev::SubmitEvent;
use leptos::prelude::*;

use crate::components::hooks::use_form;
use crate::components::toast_custom::toast_wrapper::show_toast;
use crate::components::ui::button::Button;
use crate::components::ui::form::{
    Form, FormError, FormField, FormGroup, FormInput, FormLabel, FormProvider, FormSet,
};
use crate::domain::books::books_services::{AddBook, BookForm};

#[component]
pub fn BooksFormAdd(
    add_book: ServerMultiAction<AddBook>,
    #[prop(default = true)] reset_on_success: bool,
) -> impl IntoView {
    let form = use_form::<BookForm>();

    let on_submit = move |ev: SubmitEvent| {
        ev.prevent_default();

        let input = match form.validate_and_get() {
            Ok(input) => input,
            Err(error_message) => {
                show_toast().error(error_message);
                return;
            }
        };

        add_book.dispatch(AddBook {
            input: input.clone(),
        });

        show_toast().success(format!("Added book: {}", input.title));

        if reset_on_success {
            form.reset();
        }
    };

    view! {
        <span>"https://m.media-amazon.com/images/I/71FTb9X6wsL._AC_UF1000,1000_QL80_.jpg"</span>

        <FormProvider form=form>
            <Form class="flex flex-col gap-4 p-4 m-4 max-w-md rounded-md border" on:submit=on_submit>
                <h2 class="text-lg font-semibold">"Add New Book"</h2>

                <FormSet>
                    <FormGroup>
                        <FormField field="title">
                            <FormLabel>Title</FormLabel>
                            <FormInput attr:placeholder="Enter book title" />
                            <FormError />
                        </FormField>
                    </FormGroup>

                    <FormGroup>
                        <FormField field="author">
                            <FormLabel>Author</FormLabel>
                            <FormInput attr:placeholder="Enter author name" />
                            <FormError />
                        </FormField>
                    </FormGroup>

                    <FormGroup>
                        <FormField field="year">
                            <FormLabel>Year</FormLabel>
                            <FormInput attr:r#type="number" attr:placeholder="Enter publication year" />
                            <FormError />
                        </FormField>
                    </FormGroup>

                    <FormGroup>
                        <FormField field="img_url">
                            <FormLabel>Image URL</FormLabel>
                            <FormInput attr:r#type="url" attr:placeholder="Enter image URL (optional)" />
                            <FormError />
                        </FormField>
                    </FormGroup>

                    <Button attr:r#type="submit" attr:disabled=move || !form.can_submit()>
                        "Add Book"
                    </Button>
                </FormSet>
            </Form>
        </FormProvider>
    }
}
