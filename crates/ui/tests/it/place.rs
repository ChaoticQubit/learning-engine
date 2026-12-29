use ui::Place;

#[test]
fn a_place_survives_its_address() {
    for place in [Place::Today, Place::Books] {
        assert_eq!(Place::parse(&place.address()), place);
    }
}

#[test]
fn an_address_that_names_no_place_is_today() {
    for address in ["", "#", "#/", "#/nowhere", "books"] {
        assert_eq!(Place::parse(address), Place::Today, "{address}");
    }
    assert_eq!(Place::parse("#/books"), Place::Books);
}
