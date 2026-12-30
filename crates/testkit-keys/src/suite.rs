/// Makes one test of each case, on a fresh store from `$fresh`. With `ignored`
/// in front the tests run only when asked for.
#[macro_export]
macro_rules! key_store_tests {
    (ignored: $fresh:expr) => {
        $crate::key_store_tests!(@all [ignore = "touches the keychain of this computer"] $fresh);
    };
    ($fresh:expr) => {
        $crate::key_store_tests!(@all [cfg(all())] $fresh);
    };
    (@all $how:tt $fresh:expr) => {
        $crate::key_store_tests!(@each $how $fresh;
            nothing_is_read_before_a_key_is_kept
            a_key_that_was_kept_is_read
            keeping_again_replaces_the_key
            providers_do_not_mix
            a_removed_key_is_gone
            removing_where_no_key_is_kept_is_no_error
            names_that_are_no_provider_are_refused
        );
    };
    (@each $how:tt $fresh:expr; $($case:ident)+) => {
        $( $crate::key_store_tests!(@one $how $fresh; $case); )+
    };
    (@one [$how:meta] $fresh:expr; $case:ident) => {
        #[test]
        #[$how]
        fn $case() {
            $crate::$case(&$fresh);
        }
    };
}
