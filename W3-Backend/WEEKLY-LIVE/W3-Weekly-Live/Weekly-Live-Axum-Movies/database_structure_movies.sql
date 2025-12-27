-- Migrations will appear here as you chat with AI

create table movies (
  id bigint primary key generated always as identity,
  title text not null,
  release_year int,
  genre text,
  director text
);

create table actors (
  id bigint primary key generated always as identity,
  name text not null,
  birth_year int
);

create table movie_actors (
  movie_id bigint references movies (id),
  actor_id bigint references actors (id),
  primary key (movie_id, actor_id)
);

create table genres (
  id bigint primary key generated always as identity,
  name text not null unique
);

alter table movies
add column genre_id bigint references genres (id);

create table users (
  id bigint primary key generated always as identity,
  username text not null unique,
  email text not null unique
);

create table reviews (
  id bigint primary key generated always as identity,
  movie_id bigint references movies (id),
  user_id bigint references users (id),
  rating int check (
    rating >= 1
    and rating <= 10
  ),
  review_text text,
  review_date timestamp with time zone default now()
);