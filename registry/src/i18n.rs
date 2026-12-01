//! The languages of the pages: French and English. The language of a page comes from
//! its address (`/fr/…`, `/en/…`); `/` sends visitors to the one their browser prefers,
//! French otherwise, as on the website of Rythme.

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Lang {
    Fr,
    En,
}

impl Lang {
    pub const ALL: [Lang; 2] = [Lang::Fr, Lang::En];

    /// The code of the addresses: `fr`, `en`.
    pub fn code(self) -> &'static str {
        self.t("en", "fr")
    }

    pub fn parse(code: &str) -> Option<Lang> {
        match code {
            "fr" => Some(Lang::Fr),
            "en" => Some(Lang::En),
            _ => None,
        }
    }

    /// The name of the language, in the language itself.
    pub fn name(self) -> &'static str {
        self.t("English", "Français")
    }

    /// The Open Graph locale.
    pub fn locale(self) -> &'static str {
        self.t("en_US", "fr_FR")
    }

    /// The other language (the switch of the bar).
    pub fn other(self) -> Lang {
        match self {
            Lang::Fr => Lang::En,
            Lang::En => Lang::Fr,
        }
    }

    /// The English or the French text.
    pub fn t<T>(self, en: T, fr: T) -> T {
        match self {
            Lang::En => en,
            Lang::Fr => fr,
        }
    }
}

/// The language a browser prefers among ours (`Accept-Language`), French otherwise.
pub fn pick(header: &str) -> Lang {
    let mut ranked: Vec<(Lang, f32)> = header
        .split(',')
        .filter_map(|part| {
            let mut pieces = part.trim().split(";q=");
            let tag = pieces.next()?.trim().to_ascii_lowercase();
            let primary = tag.split('-').next()?;
            let lang = Lang::parse(primary)?;
            let q = pieces.next().and_then(|q| q.trim().parse().ok()).unwrap_or(1.0);
            Some((lang, q))
        })
        .filter(|(_, q)| *q > 0.0)
        .collect();
    ranked.sort_by(|a, b| b.1.total_cmp(&a.1));
    ranked.first().map_or(Lang::Fr, |r| r.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_the_language_of_the_browser() {
        assert_eq!(pick("en-US,en;q=0.9"), Lang::En);
        assert_eq!(pick("de-DE, en;q=0.5, fr;q=0.8"), Lang::Fr);
        assert_eq!(pick("de"), Lang::Fr);
        assert_eq!(pick(""), Lang::Fr);
        assert_eq!(pick("fr;q=0, en;q=0.1"), Lang::En);
    }
}
