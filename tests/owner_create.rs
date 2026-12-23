use app::models::User;
use laravel::task;
use laravel::testing::TestCommandResult;
use laravel::testing::prelude::*;

const PASSWORD: &str = "kata-sandi-panjang";

async fn create_owner(app: &Application, email: &str, password: &str, repeat: &str) -> TestCommandResult {
    app.command("owner:create")
        .expects_question("Nama", "Pemilik")
        .expects_question("Email", email)
        .expects_password("Kata sandi (minimal 12 karakter)", password)
        .expects_password("Ulangi kata sandi", repeat)
        .await
}

#[laravel::test]
async fn it_creates_the_owner_with_a_hashed_password_and_lowercase_email(app: Application) -> laravel::Result<()> {
    create_owner(&app, "Pemilik@Example.com", PASSWORD, PASSWORD)
        .await
        .assert_successful()
        .assert_output_missing(PASSWORD)
        .assert_error_output_missing(PASSWORD);

    let owner = User::query().first_or_fail().await?;

    assert_eq!(owner.email, "pemilik@example.com");
    assert!(laravel::hash::check(PASSWORD, &owner.password).await);

    Ok(())
}

#[laravel::test]
async fn it_refuses_a_second_owner_before_asking_anything(app: Application) -> laravel::Result<()> {
    User::factory().create().await?;

    app.command("owner:create")
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("Akun pemilik sudah ada.");

    assert_eq!(User::query().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn it_checks_for_an_owner_again_after_the_prompts(app: Application) -> laravel::Result<()> {
    let (first, second) = task::join!(
        create_owner(&app, "pertama@example.com", PASSWORD, PASSWORD),
        create_owner(&app, "kedua@example.com", PASSWORD, PASSWORD),
    );

    let (created, refused) = if first.exit_code() == 0 {
        (first, second)
    } else {
        (second, first)
    };

    created.assert_successful();
    refused
        .assert_exit_code(1)
        .assert_error_output_contains("Akun pemilik sudah ada.");
    assert_eq!(User::query().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn it_rejects_a_short_password(app: Application) -> laravel::Result<()> {
    create_owner(&app, "pemilik@example.com", "sebelas-krk", "sebelas-krk")
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("Kata sandi minimal 12 karakter.");

    assert_eq!(User::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn it_rejects_an_invalid_email(app: Application) -> laravel::Result<()> {
    create_owner(&app, "bukan-email", PASSWORD, PASSWORD)
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("Format email tidak valid.");

    assert_eq!(User::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn it_rejects_passwords_that_differ(app: Application) -> laravel::Result<()> {
    create_owner(&app, "pemilik@example.com", PASSWORD, "kata-sandi-berbeda")
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("Kata sandi tidak sama.");

    assert_eq!(User::query().count().await?, 0);

    Ok(())
}
