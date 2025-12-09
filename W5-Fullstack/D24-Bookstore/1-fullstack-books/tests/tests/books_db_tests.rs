mod helper;

use std::sync::LazyLock;

use app::domain::books::books_db::BooksDb;
use app::domain::books::pk::BooksPk;
use app::utils::types::unid::Unid;
use helper::tracing::TRACING;
use sqlx::PgPool;

/* ========================================================== */
/*                     ✨ GET ALL ✨                          */
/* ========================================================== */

#[sqlx::test(migrations = "../migrations")]
async fn test_get_all_books_with_seed_data(pool: PgPool) -> sqlx::Result<()> {
    LazyLock::force(&TRACING);

    let books = BooksDb::get_all(&pool).await?;

    // Migration seeds 5 books
    assert_eq!(books.len(), 5);
    assert!(books.iter().any(|b| b.title == "The Great Gatsby"));
    assert!(books.iter().any(|b| b.title == "To Kill a Mockingbird"));
    assert!(books.iter().any(|b| b.title == "1984"));
    assert!(books.iter().any(|b| b.title == "The Hobbit"));
    assert!(books.iter().any(|b| b.title == "Pride and Prejudice"));

    Ok(())
}

#[sqlx::test(migrations = "../migrations")]
async fn test_get_all_books_have_correct_authors(pool: PgPool) -> sqlx::Result<()> {
    LazyLock::force(&TRACING);

    let books = BooksDb::get_all(&pool).await?;

    assert!(books.iter().any(|b| b.author == "F. Scott Fitzgerald"));
    assert!(books.iter().any(|b| b.author == "Harper Lee"));
    assert!(books.iter().any(|b| b.author == "George Orwell"));
    assert!(books.iter().any(|b| b.author == "J.R.R. Tolkien"));
    assert!(books.iter().any(|b| b.author == "Jane Austen"));

    Ok(())
}

/* ========================================================== */
/*                       ✨ ADD ✨                            */
/* ========================================================== */

#[sqlx::test(migrations = "../migrations")]
async fn test_add_book_success(pool: PgPool) -> sqlx::Result<()> {
    LazyLock::force(&TRACING);

    let title = "The Catcher in the Rye".to_string();
    let author = "J.D. Salinger".to_string();
    let year = 1951;
    let img_url = Some("https://example.com/catcher.jpg".to_string());

    let book = BooksDb::add(&pool, title.clone(), author.clone(), year, img_url.clone()).await?;

    assert_eq!(book.title, title);
    assert_eq!(book.author, author);
    assert_eq!(book.year, year);
    assert_eq!(book.img_url, img_url);
    assert!(!book.unid.is_nil());

    // Verify it was actually added
    let books = BooksDb::get_all(&pool).await?;
    assert_eq!(books.len(), 6); // 5 seed + 1 new

    Ok(())
}

#[sqlx::test(migrations = "../migrations")]
async fn test_add_book_without_img_url(pool: PgPool) -> sqlx::Result<()> {
    LazyLock::force(&TRACING);

    let title = "Brave New World".to_string();
    let author = "Aldous Huxley".to_string();
    let year = 1932;

    let book = BooksDb::add(&pool, title.clone(), author.clone(), year, None).await?;

    assert_eq!(book.title, title);
    assert_eq!(book.author, author);
    assert_eq!(book.year, year);
    assert!(book.img_url.is_none());

    Ok(())
}

#[sqlx::test(migrations = "../migrations")]
async fn test_add_multiple_books(pool: PgPool) -> sqlx::Result<()> {
    LazyLock::force(&TRACING);

    let book1 = BooksDb::add(&pool, "Book One".to_string(), "Author One".to_string(), 2000, None).await?;
    let book2 = BooksDb::add(&pool, "Book Two".to_string(), "Author Two".to_string(), 2001, None).await?;
    let book3 = BooksDb::add(&pool, "Book Three".to_string(), "Author Three".to_string(), 2002, None).await?;

    assert_ne!(book1.unid, book2.unid);
    assert_ne!(book2.unid, book3.unid);
    assert_ne!(book1.unid, book3.unid);

    let books = BooksDb::get_all(&pool).await?;
    assert_eq!(books.len(), 8); // 5 seed + 3 new

    Ok(())
}

/* ========================================================== */
/*                     ✨ DELETE ✨                           */
/* ========================================================== */

#[sqlx::test(migrations = "../migrations")]
async fn test_delete_book_success(pool: PgPool) -> sqlx::Result<()> {
    LazyLock::force(&TRACING);

    // First add a book
    let book = BooksDb::add(&pool, "Book to Delete".to_string(), "Some Author".to_string(), 2020, None).await?;
    let books_before = BooksDb::get_all(&pool).await?;
    assert_eq!(books_before.len(), 6);

    // Delete it
    let deleted_unid = BooksDb::delete(&pool, book.unid).await?;
    assert_eq!(deleted_unid, book.unid);

    // Verify it was deleted
    let books_after = BooksDb::get_all(&pool).await?;
    assert_eq!(books_after.len(), 5);
    assert!(!books_after.iter().any(|b| b.unid == book.unid));

    Ok(())
}

#[sqlx::test(migrations = "../migrations")]
async fn test_delete_book_not_found(pool: PgPool) -> sqlx::Result<()> {
    LazyLock::force(&TRACING);

    let fake_unid: Unid<BooksPk> = Unid::new();
    let result = BooksDb::delete(&pool, fake_unid).await;

    assert!(result.is_err());

    Ok(())
}

/* ========================================================== */
/*              ✨ INTEGRATION FLOW TESTS ✨                  */
/* ========================================================== */

#[sqlx::test(migrations = "../migrations")]
async fn test_full_crud_flow(pool: PgPool) -> sqlx::Result<()> {
    LazyLock::force(&TRACING);

    // 1. Get initial count
    let initial_books = BooksDb::get_all(&pool).await?;
    let initial_count = initial_books.len();

    // 2. Add a new book
    let new_book = BooksDb::add(
        &pool,
        "CRUD Test Book".to_string(),
        "Test Author".to_string(),
        2024,
        Some("https://example.com/test.jpg".to_string()),
    )
    .await?;
    assert_eq!(new_book.title, "CRUD Test Book");
    assert_eq!(new_book.author, "Test Author");
    assert_eq!(new_book.year, 2024);

    // 3. Verify it exists
    let books_after_add = BooksDb::get_all(&pool).await?;
    assert_eq!(books_after_add.len(), initial_count + 1);
    assert!(books_after_add.iter().any(|b| b.unid == new_book.unid));

    // 4. Delete the book
    let deleted_unid = BooksDb::delete(&pool, new_book.unid).await?;
    assert_eq!(deleted_unid, new_book.unid);

    // 5. Verify it's gone
    let books_after_delete = BooksDb::get_all(&pool).await?;
    assert_eq!(books_after_delete.len(), initial_count);
    assert!(!books_after_delete.iter().any(|b| b.unid == new_book.unid));

    Ok(())
}

#[sqlx::test(migrations = "../migrations")]
async fn test_book_timestamps(pool: PgPool) -> sqlx::Result<()> {
    LazyLock::force(&TRACING);

    let book = BooksDb::add(&pool, "Timestamp Test".to_string(), "Time Author".to_string(), 2024, None).await?;

    // created_at and updated_at should be set
    assert!(book.created_at <= book.updated_at);

    Ok(())
}
