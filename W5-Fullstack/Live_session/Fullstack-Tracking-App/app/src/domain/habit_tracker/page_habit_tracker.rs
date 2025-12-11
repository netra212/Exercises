use leptos::prelude::*;

use crate::components::ui::card::{Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle};
use crate::components::ui::charts::{BarChart, LineChart};
use crate::domain::journals::journals_services::get_monthly_journal_stats;

#[component]
pub fn PageHabitTracker() -> impl IntoView {
    let stats_resource = Resource::new(|| 2025, |year| get_monthly_journal_stats(year));

    view! {
        <div class="container py-8 mx-auto">
            <h1 class="mb-8 text-3xl font-bold">"Habit Tracker"</h1>

            <Suspense fallback=move || {
                view! { <p>"Loading chart data..."</p> }
            }>
                {move || Suspend::new(async move {
                    match stats_resource.await {
                        Ok(stats) => {
                            let labels: Vec<String> = stats.iter().map(|s| s.month.clone()).collect();
                            let mood_data: Vec<f64> = stats.iter().map(|s| s.avg_mood).collect();
                            let json_values = serde_json::to_string(&mood_data).unwrap_or_default();
                            let json_labels = serde_json::to_string(&labels).unwrap_or_default();
                            let series_names = vec!["Mood"];
                            let series_names_json = serde_json::to_string(&series_names).unwrap_or_default();
                            let json_values_bar = json_values.clone();
                            let json_labels_bar = json_labels.clone();
                            let series_names_json_bar = series_names_json.clone();

                            view! {
                                <div class="grid gap-6 md:grid-cols-2">
                                    <Card>
                                        <CardHeader>
                                            <CardTitle>"Mood Evolution"</CardTitle>
                                            <CardDescription>"Average mood score per month (0-10)"</CardDescription>
                                        </CardHeader>

                                        <CardContent class="px-2">
                                            <LineChart
                                                class="h-[250px]"
                                                json_values
                                                json_labels
                                                series_names=series_names_json
                                                show_yaxis=true
                                                show_grid=true
                                                show_markers=true
                                            />
                                        </CardContent>

                                        <CardFooter class="flex-col gap-2 items-start text-sm">
                                            <div class="flex gap-2 items-center font-medium leading-none">
                                                <span>"Tracking your mood over time"</span>
                                            </div>
                                            <div class="leading-none text-muted-foreground">
                                                "January - December 2025"
                                            </div>
                                        </CardFooter>
                                    </Card>

                                    <Card>
                                        <CardHeader>
                                            <CardTitle>"Monthly Mood"</CardTitle>
                                            <CardDescription>"Average mood per month as bars"</CardDescription>
                                        </CardHeader>

                                        <CardContent class="px-2">
                                            <BarChart
                                                class="h-[250px]"
                                                json_values=json_values_bar
                                                json_labels=json_labels_bar
                                                series_names=series_names_json_bar
                                                show_yaxis=true
                                                show_grid=true
                                            />
                                        </CardContent>

                                        <CardFooter class="flex-col gap-2 items-start text-sm">
                                            <div class="flex gap-2 items-center font-medium leading-none">
                                                <span>"Compare monthly averages"</span>
                                            </div>
                                            <div class="leading-none text-muted-foreground">
                                                "January - December 2025"
                                            </div>
                                        </CardFooter>
                                    </Card>
                                </div>
                            }
                                .into_any()
                        }
                        Err(err) => {
                            view! { <p class="text-red-500">"Error loading data: " {err.to_string()}</p> }.into_any()
                        }
                    }
                })}
            </Suspense>
        </div>
    }
}
