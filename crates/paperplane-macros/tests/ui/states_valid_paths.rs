use paperplane as renamed;

#[derive(Debug, PartialEq, Eq, paperplane_macros::States)]
enum DefaultPath { Ready }

#[derive(Debug, PartialEq, Eq, paperplane_macros::States)]
#[paperplane(crate = "::paperplane_fsm")]
enum DirectPath { Ready }

#[derive(Debug, PartialEq, Eq, paperplane_macros::States)]
#[paperplane(crate = "renamed")]
enum AliasPath { Ready }

fn main() {
    let _filter = paperplane_fsm::state(DirectPath::Ready);
    assert_eq!(<DefaultPath as paperplane::States>::state_name(&DefaultPath::Ready),"DefaultPath:Ready");
    assert_eq!(<DirectPath as paperplane_fsm::States>::group_name(),"DirectPath");
    assert_eq!(<AliasPath as renamed::States>::from_state_name("AliasPath:Ready"),Some(AliasPath::Ready));
}
