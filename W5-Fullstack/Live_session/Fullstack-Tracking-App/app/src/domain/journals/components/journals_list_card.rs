use leptos::prelude::*;

use crate::components::ui::card::{Card, CardContent, CardDescription};
use crate::domain::journals::journals_services::{DeleteJournal, JournalWithTagsDto};
use crate::domain::journals::components::journals_delete_button::JournalsDeleteButton;

#[component]
pub fn JournalsListCard(
    journal: JournalWithTagsDto,
    delete_journal: ServerAction<DeleteJournal>,
) -> impl IntoView {
    let mood_emoji = match journal.journal.mood {
        0..=2 => "😢",
        3..=4 => "😕",
        5..=6 => "😐",
        7..=8 => "😊",
        9..=10 => "😄",
        _ => "😐",
    };

    let mood_color = match journal.journal.mood {
        0..=2 => "bg-red-100 text-red-800",
        3..=4 => "bg-orange-100 text-orange-800",
        5..=6 => "bg-yellow-100 text-yellow-800",
        7..=8 => "bg-green-100 text-green-800",
        9..=10 => "bg-emerald-100 text-emerald-800",
        _ => "bg-gray-100 text-gray-800",
    };

    view! {
        <Card class="flex flex-col">
            <CardContent class="flex flex-col gap-4 p-4">
                <div class="flex justify-between items-start">
                    <div class="flex gap-2 items-center">
                        <span class="text-sm font-medium text-neutral-500">
                            {journal.journal.entry_date.to_string()}
                        </span>
                        <span class=format!(
                            "px-2 py-1 text-sm font-medium rounded-full {mood_color}",
                        )>{mood_emoji} " " {journal.journal.mood} "/10"</span>
                    </div>
                    <JournalsDeleteButton unid=journal.journal.unid.to_string() delete_journal=delete_journal />
                </div>

                {journal
                    .journal
                    .prompt
                    .clone()
                    .map(|prompt| {
                        view! {
                            <CardDescription class="italic text-neutral-500">
                                {format!("\"{}\"", prompt)}
                            </CardDescription>
                        }
                    })}

                <CardDescription class="text-neutral-700">{journal.journal.content.clone()}</CardDescription>

                {(!journal.tags.is_empty())
                    .then(|| {
                        view! {
                            <div class="flex flex-wrap gap-2">
                                {journal
                                    .tags
                                    .iter()
                                    .map(|tag| {
                                        view! {
                                            <span class="py-1 px-2 text-xs font-medium text-blue-800 bg-blue-100 rounded-full">
                                                {format!("#{}", tag)}
                                            </span>
                                        }
                                    })
                                    .collect::<Vec<_>>()}
                            </div>
                        }
                    })}

                {journal
                    .journal
                    .attachment_url
                    .clone()
                    .map(|url| {
                        view! {
                            <img src=url alt="Journal attachment" class="object-cover w-full max-h-64 rounded-md" />
                        }
                    })}
            </CardContent>
        </Card>
    }
}
