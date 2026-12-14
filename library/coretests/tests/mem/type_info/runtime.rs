use std::any::TypeId;

mod variant_setter;
mod variant_getter;

fn as_unit_ptr<T: 'static>(test_case: &T) -> *const () {
    (test_case as *const T).cast()
}
