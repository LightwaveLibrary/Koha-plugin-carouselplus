//! Reads the database connection from koha-conf.xml, the file the KOHA_CONF
//! environment variable points to on every Koha server.

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Database {
    pub scheme: String,
    pub name: String,
    pub host: String,
    pub port: u16,
    pub user: String,
    pub pass: String,
}

#[derive(Debug)]
pub struct ConfError(pub String);

impl fmt::Display for ConfError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ConfError {}

pub fn parse(xml: &str) -> Result<Database, ConfError> {
    let doc = roxmltree::Document::parse(xml).map_err(|e| ConfError(format!("koha-conf.xml: {e}")))?;
    let config = doc
        .descendants()
        .find(|n| n.has_tag_name("config"))
        .ok_or_else(|| ConfError("koha-conf.xml has no <config> section".into()))?;

    let get = |tag: &str| -> Option<String> {
        config
            .children()
            .find(|n| n.has_tag_name(tag))
            .and_then(|n| n.text())
            .map(|t| t.trim().to_string())
    };
    let need = |tag: &str| get(tag).ok_or_else(|| ConfError(format!("koha-conf.xml has no <{tag}>")));

    let scheme = get("db_scheme").unwrap_or_else(|| "mysql".into());
    if scheme != "mysql" {
        return Err(ConfError(format!("database type '{scheme}' is not supported, only mysql/MariaDB")));
    }

    Ok(Database {
        scheme,
        name: need("database")?,
        host: get("hostname").unwrap_or_else(|| "localhost".into()),
        port: get("port").and_then(|p| p.parse().ok()).unwrap_or(3306),
        user: need("user")?,
        pass: get("pass").unwrap_or_default(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"<yazgfs>
<listen id="biblioserver">unix:/var/run/koha/alvordpl/bibliosocket</listen>
<config>
 <db_scheme>mysql</db_scheme>
 <database>koha_alvordpl</database>
 <hostname>localhost</hostname>
 <port>3306</port>
 <user>koha_alvordpl</user>
 <pass>s3cr&amp;t</pass>
</config>
</yazgfs>"#;

    #[test]
    fn reads_database_settings() {
        let db = parse(SAMPLE).unwrap();
        assert_eq!(db.name, "koha_alvordpl");
        assert_eq!(db.host, "localhost");
        assert_eq!(db.port, 3306);
        assert_eq!(db.user, "koha_alvordpl");
        assert_eq!(db.pass, "s3cr&t");
    }

    #[test]
    fn refuses_postgres() {
        let xml = SAMPLE.replace(">mysql<", ">Pg<");
        assert!(parse(&xml).is_err());
    }
}
