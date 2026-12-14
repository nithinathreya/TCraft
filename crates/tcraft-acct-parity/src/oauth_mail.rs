#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OAuthMailProvider {
    Gmail,
    Microsoft365,
}

#[derive(Debug, Clone)]
pub struct OAuthMailRequest {
    pub provider: OAuthMailProvider,
    pub to: String,
    pub subject: String,
    pub body: String,
    pub attachment_name: Option<String>,
}

pub fn validate_oauth_mail_request(req: &OAuthMailRequest) -> Result<(), String> {
    if !req.to.contains('@') || req.to.trim().len() < 5 {
        return Err("Recipient email address is invalid.".to_string());
    }
    if req.subject.trim().is_empty() {
        return Err("Email subject cannot be empty.".to_string());
    }
    Ok(())
}
