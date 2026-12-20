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
    // The database settings are in the <config> directly under the root (<yazgfs>).
    // Zebra's <server> blocks also hold a <config> (a path to a .cfg file), so a
    // search of the whole tree would find the wrong one first.
    let config = doc
        .root_element()
        .children()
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

    // Shaped like a real koha-conf.xml: Zebra's <server> blocks come first and
    // hold their own <config>, <database> and <user> elements.
    const SAMPLE: &str = r#"<yazgfs>
<listen id="biblioserver">unix:/var/run/koha/alvordpl/bibliosocket</listen>
<server id="biblioserver" listenref="biblioserver">
    <config>/etc/koha/sites/alvordpl/zebra-biblios-dom.cfg</config>
    <retrievalinfo>
        <retrieval syntax="xml" name="marcxml"/>
    </retrievalinfo>
    <xi:include href="/etc/koha/zebradb/retrieval-info-bib-dom.xml" xmlns:xi="http://www.w3.org/2001/XInclude"/>
</server>
<serverinfo id="biblioserver">
    <ccl2rpn>/etc/koha/zebradb/ccl.properties</ccl2rpn>
    <user>kohauser</user>
    <password>zebrapass</password>
    <explain xmlns="http://explain.z3950.org/dtd/2.0/">
        <serverInfo><database>biblios</database></serverInfo>
    </explain>
</serverinfo>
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
