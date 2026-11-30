use serde_json::Value;

use super::types::ColumnSensitivity;

const EXCLUDED_KEYWORDS: &[&str] = &[
    "password",
    "passwd",
    "hash",
    "token",
    "secret",
    "otp",
    "api_key",
    "private_key",
    "p256dh",
    "keys_auth",
    "claim_code",
    "provider_token",
];

const PRESENCE_ONLY_KEYWORDS: &[&str] = &[
    "cni",
    "permis",
    "licence",
    "selfie",
    "portrait_live",
];

const MASKED_KEYWORDS: &[&str] = &[
    "ip",
    "phone",
    "tel",
    "mobile",
    "email",
    "iban",
    "payout",
    "card",
];

/// Valide un identifiant SQL (table ou colonne) contre une liste stricte `[a-zA-Z0-9_]`.
pub fn validate_identifier(name: &str) -> Result<&str, String> {
    let trimmed = name.trim();
    if trimmed.is_empty() || trimmed.len() > 128 {
        return Err(format!("Identifiant SQL invalide : '{name}'"));
    }
    let valid_start = trimmed
        .chars()
        .next()
        .is_some_and(|ch| ch.is_ascii_alphabetic() || ch == '_');
    let valid_rest = trimmed
        .chars()
        .all(|ch| ch.is_ascii_alphanumeric() || ch == '_');
    if !valid_start || !valid_rest {
        return Err(format!("Identifiant SQL refusé : '{name}'"));
    }
    Ok(trimmed)
}

/// Classe automatiquement la sensibilité d'une colonne selon les règles de sécurité ElmasCore.
pub fn classify_column_sensitivity(table: &str, column: &str) -> ColumnSensitivity {
    let col = column.to_ascii_lowercase();
    let tbl = table.to_ascii_lowercase();

    if tbl.contains("push") && col == "endpoint" {
        return ColumnSensitivity::Excluded;
    }
    if tbl.contains("webhook") && (col == "headers" || col == "body") {
        return ColumnSensitivity::Excluded;
    }
    if EXCLUDED_KEYWORDS.iter().any(|kw| col.contains(kw)) || col == "key" {
        return ColumnSensitivity::Excluded;
    }
    if PRESENCE_ONLY_KEYWORDS.iter().any(|kw| col.contains(kw)) {
        return ColumnSensitivity::PresenceOnly;
    }
    if has_masked_token(&col) {
        return ColumnSensitivity::Masked;
    }
    ColumnSensitivity::Public
}

fn has_masked_token(col: &str) -> bool {
    if MASKED_KEYWORDS.iter().any(|kw| *kw != "ip" && *kw != "tel" && col.contains(kw)) {
        return true;
    }
    col == "ip"
        || col.ends_with("_ip")
        || col.starts_with("ip_")
        || col == "tel"
        || col.ends_with("_tel")
        || col.contains("telephone")
}

/// Transforme une valeur brute selon sa sensibilité avant toute sérialisation vers le front.
pub fn sanitize_cell_value(sensitivity: ColumnSensitivity, column: &str, value: Value) -> Value {
    match sensitivity {
        ColumnSensitivity::Public => value,
        ColumnSensitivity::Excluded => Value::Null,
        ColumnSensitivity::PresenceOnly => {
            let present = match &value {
                Value::Null => false,
                Value::String(s) => !s.trim().is_empty(),
                Value::Bool(b) => *b,
                _ => true,
            };
            Value::String(if present { "présent" } else { "absent" }.to_string())
        }
        ColumnSensitivity::Masked => mask_value_for_column(column, value),
    }
}

fn mask_value_for_column(column: &str, value: Value) -> Value {
    let raw = match value {
        Value::Null => return Value::Null,
        Value::String(s) => s,
        other => other.to_string(),
    };
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Value::String(String::new());
    }
    let col = column.to_ascii_lowercase();
    if col.contains("email") {
        return Value::String(mask_email(trimmed));
    }
    if col == "ip" || col.ends_with("_ip") || col.starts_with("ip_") {
        return Value::String(mask_ip(trimmed));
    }
    Value::String(mask_digits_or_text(trimmed))
}

fn mask_email(raw: &str) -> String {
    let Some((local, domain)) = raw.split_once('@') else {
        return "***".to_string();
    };
    let head: String = local.chars().take(1).collect();
    format!("{head}***@{domain}")
}

fn mask_ip(raw: &str) -> String {
    let parts: Vec<&str> = raw.split('.').collect();
    if parts.len() == 4 {
        return format!("{}.{}.***.{}", parts[0], parts[1], parts[3]);
    }
    let prefix: String = raw.chars().take(4).collect();
    format!("{prefix}***")
}

fn mask_digits_or_text(raw: &str) -> String {
    let digits: String = raw.chars().filter(|c| c.is_ascii_digit()).collect();
    if digits.len() >= 8 {
        let head = &digits[..2];
        let tail = &digits[digits.len() - 4..];
        return format!("{head} ** ** {} {}", &tail[..2], &tail[2..]);
    }
    let chars: Vec<char> = raw.chars().collect();
    if chars.len() <= 4 {
        return "****".to_string();
    }
    let head: String = chars[..2].iter().collect();
    let tail: String = chars[chars.len() - 2..].iter().collect();
    format!("{head}***{tail}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sensitivity_rules_exclude_secrets_and_mask_pii() {
        assert_eq!(classify_column_sensitivity("users", "password_hash"), ColumnSensitivity::Excluded);
        assert_eq!(classify_column_sensitivity("orders", "delivery_otp"), ColumnSensitivity::Excluded);
        assert_eq!(classify_column_sensitivity("push_subscriptions", "endpoint"), ColumnSensitivity::Excluded);
        assert_eq!(classify_column_sensitivity("webhook_logs", "body"), ColumnSensitivity::Excluded);
        assert_eq!(classify_column_sensitivity("delivery_persons", "cni_url"), ColumnSensitivity::PresenceOnly);
        assert_eq!(classify_column_sensitivity("users", "phone"), ColumnSensitivity::Masked);
        assert_eq!(classify_column_sensitivity("users", "last_ip"), ColumnSensitivity::Masked);
        assert_eq!(classify_column_sensitivity("users", "district"), ColumnSensitivity::Public);
    }

    #[test]
    fn sanitize_masks_phone_ip_and_presence_values() {
        let masked_phone = sanitize_cell_value(
            ColumnSensitivity::Masked,
            "phone",
            Value::String("0748921234".into()),
        );
        assert_eq!(masked_phone, Value::String("07 ** ** 12 34".into()));

        let masked_ip = sanitize_cell_value(
            ColumnSensitivity::Masked,
            "last_ip",
            Value::String("154.68.120.42".into()),
        );
        assert_eq!(masked_ip, Value::String("154.68.***.42".into()));

        let present = sanitize_cell_value(
            ColumnSensitivity::PresenceOnly,
            "cni_url",
            Value::String("https://storage/cni.jpg".into()),
        );
        assert_eq!(present, Value::String("présent".into()));
    }

    #[test]
    fn validate_identifier_rejects_sql_injection_attempts() {
        assert!(validate_identifier("orders").is_ok());
        assert!(validate_identifier("orders; DROP TABLE users").is_err());
        assert!(validate_identifier("123bad").is_err());
    }
}
