use leptos::prelude::*;

use crate::components::ui::card::{Card, CardContent, CardDescription};
use crate::domain::books::books_services::{BookDto, DeleteBook};
use crate::domain::books::components::books_delete_button::BooksDeleteButton;

#[component]
pub fn BooksListCard(book: BookDto, delete_book: ServerAction<DeleteBook>) -> impl IntoView {
    view! {
        <Card class="flex flex-col h-full">
            <CardContent class="flex flex-col gap-4 p-4 h-full">
                {book
                    .img_url
                    .clone()
                    .map(|url| {
                        view! {
                            <img
                                src=url
                                alt=format!("{} cover", book.title.clone())
                                class="object-cover w-full h-64 rounded-md"
                            />
                        }
                    })} <div class="flex flex-col flex-grow gap-2">
                    <CardDescription class="text-lg font-semibold text-neutral-900">
                        {book.title.clone()}
                    </CardDescription>

                    <CardDescription class="text-neutral-600">{format!("by {}", book.author.clone())}</CardDescription>

                    <CardDescription class="text-sm text-neutral-500">
                        {format!("Published: {}", book.year)}
                    </CardDescription>
                </div> <BooksDeleteButton unid=book.unid.to_string() delete_book=delete_book />
            </CardContent>
        </Card>
    }
}
