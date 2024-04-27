use std::time::Duration;

use lettre::message::header::ContentType;
use lettre::message::Mailbox;
use lettre::transport::smtp::authentication::Credentials;
use lettre::transport::smtp::PoolConfig;
use lettre::AsyncSmtpTransport;
use lettre::{AsyncTransport, Message, SmtpTransport, Tokio1Executor, Transport};
use pasetors::claims::{Claims, ClaimsValidationRules};
use pasetors::keys::SymmetricKey;
use pasetors::token::UntrustedToken;
use pasetors::{local, version4::V4, Local};

pub fn generate_token(email: &str) -> String {
    let settings = crate::settings::get_settings();
    // TODO: CHANGE EXPIRY AFTER DEMO
    let mut claims = Claims::new_expires_in(&Duration::from_secs(60)).unwrap();
    claims.add_additional("email", email).unwrap();

    let sk = SymmetricKey::<V4>::try_from(settings.cookie_secret).unwrap();
    local::encrypt(
        &sk,
        &claims,
        None,
        Some(settings.implicit_assertion.as_bytes()),
    )
    .map_err(|e| e.to_string())
    .unwrap()
}

pub fn verify_token(token: &str) -> Result<String, pasetors::errors::Error> {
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
                    .replace('"', "")),
                None => Err(pasetors::errors::Error::ClaimInvalidJson),
            }
        }
        Err(e) => Err(e),
    }
}

pub fn create_smtp_pool() -> AsyncSmtpTransport<Tokio1Executor> {
    let settings = crate::settings::get_settings(); 

    let creds = Credentials::new(
        settings.email_user.to_string(),
        settings.email_password.to_string(),
    );

    let pool_config = PoolConfig::new().max_size(10);

    AsyncSmtpTransport::<Tokio1Executor>::relay(&settings.email_host)
        .unwrap()
        .credentials(creds)
        .pool_config(pool_config)
        .build()
}

pub async fn send_password_reset_email(
    smtp_pool: &AsyncSmtpTransport<Tokio1Executor>,
    user_email: &str,
) -> Result<lettre::transport::smtp::response::Response, lettre::transport::smtp::Error> {
    let settings = crate::settings::get_settings();
    let sender_mailbox: Mailbox = format!("PagoPeople <{}>", settings.email_user)
        .parse()
        .unwrap();
    let receiver_mailbox: Mailbox = format!("<{}>", user_email).parse().unwrap();

    let secure_token = generate_token(user_email);

    let content = format!("<!DOCTYPE html>
    <html lang=\"en\">
    <head>
    <meta charset=\"UTF-8\">
    <meta name=\"viewport\" content=\"width=device-width, initial-scale=1.0\">
    <title>Password Reset</title>
    <style>
      *,html{{
        margin:0;
        padding:0;
        box-sizing:border-box;
        font-family: 'Segoe UI', Tahoma, Geneva, Verdana, sans-serif;
      }}
      .container {{
        max-width: 600px;
        margin: 20px auto;
        padding: 20px;
        background:#f7f7f7;
        border:0.5px solid #6481992e;;
      }}
      h1 {{
        text-align: center;
        color: #333333;
        margin-bottom: 20px;
      }}
      p {{
        color: #666666;
        line-height: 1.6;
        margin-bottom: 20px;
      }}
      .reset-button {{
        display: inline-block;
        padding: 10px 20px;
        margin-bottom: 15px;
        background-color: #4CAF50;
        color: #ffffff !important; 
        text-decoration: none ;
        border-radius: 5px;
        transition: background-color 0.3s;
      }}
      .reset-button:hover {{
        background-color: #45a049;
      }}
    </style>
    </head>
    <body>
      <div class=\"container\">
        <h1>Password Reset</h1>
        <p>Greetings, <br>
            Welcome to PagoPeople
            </p>
        <p>
            To start using your account, you have to change your password for the first time.
            Use the button below to change your password </p>
        <div align= \"center\">
        <a href=\"http://localhost:3000/user/reset?token={}\"  class=\"reset-button\">Reset Password</a>      
        </div>
        <p>If you did not request an account creation on PagoPeople, you can safely ignore this email.</p>
        <p>Thanks,<br>Pago People</p>
      </div>
    </body>
    </html>
    ", secure_token);

    let email = Message::builder()
        .from(sender_mailbox)
        .to(receiver_mailbox)
        .subject("User Account Activation")
        .header(ContentType::TEXT_HTML)
        .body(content.to_string())
        .expect("Failed to Build Email");

    // let creds = Credentials::new(
    //     settings.email_user.to_string(),
    //     settings.email_password.to_string(),
    // );

    // let mailer = AsyncSmtpTransport::<Tokio1Executor>::relay(settings.email_host)
    //     .unwrap()
    //     .credentials(creds)
    //     .build();

    smtp_pool.send(email).await
}
