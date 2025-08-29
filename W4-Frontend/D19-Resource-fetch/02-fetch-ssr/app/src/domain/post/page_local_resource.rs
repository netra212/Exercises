use leptos::prelude::*;

use crate::domain::post::post_services::{get_posts, PostDto};

#[component]
pub fn PagePostsLocalResource() -> impl IntoView {
    let posts = LocalResource::new(get_posts);

    view! {
        <div class="p-4">
            <h1 class="mb-4 text-2xl font-bold">"Local Resource"</h1>

            <Suspense fallback=move || {
                view! {
                    <div>
                        <p>"Loading posts..."</p>
                    </div>
                }
            }>
                {move || {
                    posts
                        .get()
                        .map(|result| match result {
                            Ok(posts_data) => {
                                view! {
                                    <div class="grid grid-cols-1 gap-4 md:grid-cols-2 lg:grid-cols-3">
                                        {posts_data
                                            .into_iter()
                                            .map(|post| {
                                                view! { <PostCard post=post /> }
                                            })
                                            .collect::<Vec<_>>()}
                                    </div>
                                }
                                    .into_any()
                            }
                            Err(e) => {
                                view! {
                                    <div>
                                        <p class="text-red-500">"Error loading posts: " {e.to_string()}</p>
                                    </div>
                                }
                                    .into_any()
                            }
                        })
                        .or_else(|| Some(view! { "" }.into_any()))
                }}
            </Suspense>
        </div>
    }
}

#[component]
fn PostCard(post: PostDto) -> impl IntoView {
    view! {
        <div class="p-4 rounded-lg border shadow-sm transition-shadow hover:shadow-md">
            <h2 class="mb-2 text-xl font-semibold">{post.title}</h2>
            <p class="text-gray-700">{post.body}</p>
            <p class="mt-2 text-sm text-gray-500">{"User ID: "}{post.user_id}</p>
        </div>
    }
}
