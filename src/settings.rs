#[derive(Debug)]
pub struct Settings<'a> {
    pub auth_cookie_name: &'a str,
    pub cookie_secret: &'a str,
    pub implicit_assertion: &'a str,

    pub email_host: &'a str,     // For gmail it's smtp.gmail.com
    pub email_user: &'a str,     // For gmail it's your email
    pub email_password: &'a str, // For gmail it's an "app password"
}

pub static SETTINGS: Settings = {
    Settings {
        auth_cookie_name: "auth",
        cookie_secret: "k4.local.HlMBf5cHedQSsyRtvxl2ACFTt7hGaOi7vLZxmZzv6TY",
        implicit_assertion: "abc",
        email_host: env!("EMAIL_HOST"),
        email_user: env!("EMAIL_USER"),
        email_password: env!("EMAIL_PASSWORD"),
    }
};

pub fn get_settings() -> &'static Settings<'static> {
    &SETTINGS
}
