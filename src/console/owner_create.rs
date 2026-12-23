use laravel::console::{Console, command};
use laravel::db;
use laravel::hash::Password;
use laravel::model::create;
use laravel::validation::{Validate, ValidationError};

use crate::models::User;

#[derive(Validate)]
struct NewOwner {
    #[validate(required, max_length(255))]
    name: String,
    #[validate(required, email, max_length(255))]
    email: String,
    #[validate(required, password(min = 12))]
    password: Password,
}

/// Buat akun pemilik AFFIX.
#[command("owner:create")]
async fn owner_create(console: &mut Console) -> laravel::Result<u8> {
    if User::query().exists().await? {
        console.error("Akun pemilik sudah ada.");

        return Ok(1);
    }

    let name = console.ask("Nama").await?;
    let email = console.ask("Email").await?;
    let password = console.password("Kata sandi (minimal 12 karakter)").await?;
    let repeat = console.password("Ulangi kata sandi").await?;

    if password != repeat {
        console.error("Kata sandi tidak sama.");

        return Ok(1);
    }

    let owner = NewOwner {
        name,
        email: email.to_lowercase(),
        password: password.into(),
    };

    match owner.validate().await {
        Ok(()) => {}
        Err(ValidationError::Invalid(errors)) => {
            for message in errors.errors().values().flatten() {
                console.error(message);
            }

            return Ok(1);
        }
        Err(ValidationError::Failed(error)) => return Err(error),
    }

    let created = db::transaction(async |tx| {
        // Another run may have passed the first check while this one was at its prompts.
        db::query!(tx, "LOCK TABLE users IN SHARE ROW EXCLUSIVE MODE")
            .statement()
            .await?;

        if User::query().exists().await? {
            return Ok(false);
        }

        create!(User {
            name: &owner.name,
            email: &owner.email,
            password: &owner.password,
        })
        .await?;

        Ok(true)
    })
    .await?;

    if !created {
        console.error("Akun pemilik sudah ada.");

        return Ok(1);
    }

    console.success("Akun pemilik dibuat.");

    Ok(0)
}
