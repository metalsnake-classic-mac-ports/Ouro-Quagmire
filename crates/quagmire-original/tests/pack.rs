//! `data/ouro-quagmire-data.zip` is what ouro-quagmire-extract makes from
//! the original now: same files, same contents.

mod common;

#[test]
fn the_shipped_pack_is_up_to_date() {
    let Some(app) = common::work_file("orig/Quagmire.rsrc") else { return };
    let res = quagmire_original::resfork::Resources::parse(&quagmire_original::resfork::fork_of(&std::fs::read(app).unwrap())).unwrap();
    let fresh = quagmire_original::pack::build(&res).unwrap();
    let shipped_path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/ouro-quagmire-data.zip");
    let shipped = quagmire_data::pack::read_zip(&std::fs::read(shipped_path).unwrap()).unwrap();
    assert_eq!(fresh.keys().collect::<Vec<_>>(), shipped.keys().collect::<Vec<_>>());
    for (name, data) in &fresh {
        assert!(shipped[name] == *data, "{name} differs: run ouro-quagmire-extract into data/");
    }
}
