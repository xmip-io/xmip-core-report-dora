use report::fixture::{Composed, LOCATIONS, held_to_its_words};
use report::{Action, Regulations, State};

use crate::Dora;

#[test]
fn it_names_each_requirement_once_cites_it_and_judges_nothing() {
    held_to_its_words(&Regulations::default().with(Box::new(Dora)).expect("held"));
}

#[test]
fn the_register_of_information_is_the_entitys_and_closed_outside() {
    let composed = Composed::of(LOCATIONS);
    let probed = composed.probed_with(&Dora);
    let register = probed
        .requirement("Register of information")
        .expect("asked");
    assert_eq!(
        register.citation,
        "Articles 3(21) and 28(3); Implementing Regulation (EU) 2024/2956"
    );
    assert_eq!(register.finding.state(), State::Gap);
    assert!(matches!(
        register.finding.actions(),
        [Action::Outside { says }] if says.contains("2024/2956")
    ));
    assert!(probed.rows().all(|row| row.citation.starts_with("Article")));
}
