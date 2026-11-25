//! Which test Guests a builder builds: all of them, or those that its arguments name.
use anyhow::{Result, ensure};

/// The Guests of `guests`, each a package's name and its directory's, that `names` choose, in
/// the order of `guests`: all of them when there is no name. Every name must be a Guest's
/// package or directory, and that is checked before anything is built: a name of no Guest
/// would build nothing, and leave an earlier build's files as the result.
/// # Errors
/// A name is no Guest's.
pub fn chosen<'a>(
    guests: &[(&'a str, &'a str)],
    names: &[String],
) -> Result<Vec<(&'a str, &'a str)>> {
    let names_it =
        |name: &String, (package, directory): &(&str, &str)| name == package || name == directory;
    let unknown: Vec<&str> = names
        .iter()
        .filter(|name| !guests.iter().any(|guest| names_it(name, guest)))
        .map(String::as_str)
        .collect();
    let directories: Vec<&str> = guests.iter().map(|(_, directory)| *directory).collect();
    ensure!(
        unknown.is_empty(),
        "no test Guest is named {}: the Guests are {}",
        unknown.join(", "),
        directories.join(", ")
    );
    Ok(guests
        .iter()
        .filter(|guest| names.is_empty() || names.iter().any(|name| names_it(name, guest)))
        .copied()
        .collect())
}

#[cfg(test)]
mod tests {
    use super::chosen;

    const GUESTS: [(&str, &str); 3] = [
        ("test-leaf", "leaf"),
        ("test-compose", "compose"),
        ("test-probe", "probe"),
    ];

    fn names(names: &[&str]) -> Vec<String> {
        names.iter().map(|name| (*name).to_owned()).collect()
    }

    #[test]
    fn no_name_chooses_every_guest_and_names_choose_theirs_in_the_guests_order() {
        assert_eq!(chosen(&GUESTS, &[]).unwrap(), GUESTS);
        // A package's name or its directory's, in any order and more than once.
        assert_eq!(
            chosen(&GUESTS, &names(&["probe", "test-leaf", "probe"])).unwrap(),
            [GUESTS[0], GUESTS[2]]
        );
    }

    #[test]
    fn a_name_of_no_guest_is_refused_whatever_the_others_are() {
        for given in [&["leef"][..], &["leaf", "leef"]] {
            let error = chosen(&GUESTS, &names(given)).unwrap_err().to_string();
            assert!(error.starts_with("no test Guest is named leef:"), "{error}");
        }
    }
}
