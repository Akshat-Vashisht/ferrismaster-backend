use lettre::message::header::ContentType;
use lettre::message::Mailbox;
use lettre::transport::smtp::authentication::Credentials;
use lettre::{Message, SmtpTransport, Transport};
use pasetors::claims::{Claims, ClaimsValidationRules};
use pasetors::keys::SymmetricKey;
use pasetors::token::UntrustedToken;
use pasetors::{local, version4::V4, Local};

pub fn generate_token(email: &str) -> String {
    let settings = crate::settings::get_settings();
    let mut claims = Claims::new().unwrap();
    claims.add_additional("email", email).unwrap();
    claims.expiration("2039-01-01T00:00:00+00:00").unwrap(); // TODO: Set this as a week from now

    let sk = SymmetricKey::<V4>::try_from(settings.cookie_secret).unwrap();

    local::encrypt(
        &sk,
        &claims,
        None,
        Some(settings.implicit_assertion.as_bytes()),
    )
    .unwrap() // TODO Handle errors
}

pub fn verify_token(token: &str) -> Result<String, ()> {
    let settings = crate::settings::get_settings();

    let validation_rules = ClaimsValidationRules::new();
    let untrusted_token = UntrustedToken::<Local, V4>::try_from(token).unwrap();

    let sk = SymmetricKey::<V4>::try_from(settings.cookie_secret).unwrap();
    
    let trusted_token = local::decrypt(
        &sk,
        &untrusted_token,
        &validation_rules,
        None,
        Some(settings.implicit_assertion.as_bytes()),
    );

    match trusted_token {
        Ok(token) => {
            let claims = token.payload_claims();
            match claims {
                Some(claims) => Ok(claims
                    .get_claim("email")
                    .unwrap()
                    .to_string()
                    .strip_prefix('"')
                    .unwrap()
                    .strip_suffix('"')
                    .unwrap()
                    .to_string()),
                None => Err(()),
            }
        }
        Err(_) => Err(()),
    }
}

pub async fn send_password_reset_email(
    user_email: &str,
) -> Result<lettre::transport::smtp::response::Response, lettre::transport::smtp::Error> {
    let settings = crate::settings::get_settings();
    let sender_mailbox: Mailbox = format!("Me <{}>", settings.email_user).parse().unwrap();
    let receiver_mailbox: Mailbox = format!("You <{}>", user_email).parse().unwrap();

    let secure_token = generate_token(user_email);

    let content = format!(
        "<h1>Reset your password</h1><a href=\"http://localhost:3000/user/reset?token={secure_token}\">Click here to reset your password</a>"
    );

    let email = Message::builder()
        .from(sender_mailbox)
        .to(receiver_mailbox)
        .subject("User Account Activation")
        .header(ContentType::TEXT_HTML)
        .body(content)
        .expect("Failed to Build Email");

    let creds = Credentials::new(
        settings.email_user.to_string(),
        settings.email_password.to_string(),
    );

    let mailer = SmtpTransport::relay(settings.email_host)
        .unwrap()
        .credentials(creds)
        .build();

    mailer.send(&email)
}
