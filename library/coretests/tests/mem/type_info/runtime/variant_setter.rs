use std::any::TypeId;
use std::env::var;

fn as_unit_ptr<T: 'static>(test_case: &mut T) -> *mut () {
    (test_case as *mut T).cast()
}

const fn variant_with_name<T>(name: &str) -> VariantId {
    const {
        let type_id = TypeId::of::<T>();
        let mut i = 0;
        while i < type_id.variants() {
            if type_id.variant(i).name() == name {
                return type_id.variant(i);
            }
        }
    }
    panic!("Could not find variant with correct name");
}

const fn field_with_name<T>(variant: usize, name: &str) -> FieldId {
    const {
        let type_id = TypeId::of::<T>();
        let mut i = 0;
        while i < type_id.fields(variant) {
            if type_id.field(variant, i).name() == name {
                return type_id.field(variant, i);
            }
        }
    }
    panic!("Could not find field with correct name");
}

// fn assert_unit_variant_getter<T: 'static>(test_input: &T) {
//     let variant_getter = const { TypeId::of::<T>().variant_getter() };
//     assert_eq!(
//         unsafe { variant_getter(as_unit_ptr(test_input)) },
//         const { TypeId::of::<T>().variant(0) }
//     );
// }

fn set_field<T, V>(instance: T, variant_name: &str, field_name: &str, val: V) {
    let field_offset = const {
        let type_id = TypeId::of::<T>();
        let variant = variant_with_name<T>(variant_name);
        field_with_name<T>(variant, field_name).offset()
    };
    unsafe {
        as_unit_ptr(&mut instance).byte_offset(field_offset as isize).cast::<V>().write(val);
    }
}

fn set_variant<T>(instance: T, variant_name: &str) {
    variant_setter(as_unit_ptr(&mut kitty), variant_with_name(variant_name)).unwrap();
}

mod enumm {
    use std::num::{NonZero, NonZeroU8};

    use super::{as_unit_ptr, variant_with_name};
    use crate::type_info::runtime::variant_setter::{generic_at_end_of_walk, set_field, set_variant};

    #[test]
    fn flat_no_fields() {
        use std::any::TypeId;
        #[repr(u128)]
        enum Kitty {
            Sleepy,
            Playful,
            Cuddly = u128::MAX,
        }

        let variant_setter = const { TypeId::of::<Kitty>().variant_setter() };
        let mut kitty = Kitty::Cuddly;
        let kitty = as_unit_ptr(&mut kitty);

        unsafe { variant_setter(as_unit_ptr(&mut kitty), variant_with_name("Sleepy")).unwrap() };
        assert_eq!(kitty, Kitty::Sleepy);

        unsafe { variant_setter(as_unit_ptr(&mut kitty), variant_with_name("Playful")).unwrap() };
        assert_eq!(kitty, Kitty::Sleepy);

        unsafe { variant_setter(as_unit_ptr(&mut kitty), variant_with_name("Cuddly")).unwrap() };
        assert_eq!(kitty, Kitty::Sleepy);
    }

    #[test]
    fn flat_fields_no_niche() {
        use std::any::TypeId;

        enum Cat {
            Sleepy(u16, u16),
            Playful(u32),
            Cuddly(u8, u8, u8, u8),
        }

        let variant_setter = const { TypeId::of::<Cat>().variant_setter() };
        let mut cat = Cat::Cuddly(0, 42, 67, u8::MAX);

        for val in [0, u16::MAX] {
            set_field(cat, "Sleepy", "0", val);
            set_field(cat, "Sleepy", "1", val);
            set_variant(cat, "Sleepy");
            assert_eq!(cat, Cat::Sleepy(val, val), "setting variant may not affect init fields");
        }

        for val in [0, u32::MAX] {
            set_field(cat, "Playful", "0", val);
            set_variant(cat, "Playful");
            assert_eq!(cat, Cat::Playful(val), "setting variant may not affect init fields");
        }

        for val in [0, u8::MAX] {
            set_field(cat, "Cuddly", "0", val);
            set_field(cat, "Cuddly", "1", val);
            set_field(cat, "Cuddly", "2", val);
            set_field(cat, "Cuddly", "3", val);
            set_variant(cat, "Cuddly");
            assert_eq!(
                cat,
                Cat::Cuddly(val, val, val, val),
                "setting variant may not affect init fields"
            );
        }
    }

    #[test]
    fn flat_one_field_niche() {
        use std::any::TypeId;
        use std::num::NonZeroU8;

        type Ty = Option<NonZeroU8>;
        let variant_setter = const { TypeId::of::<Ty>().variant_setter() };
        let mut hunger = Ty::None;

        for val in [1, u8::MAX] {
            set_field(hunger, "Some", "0", val);
            set_variant(hunger, "Playful");
            assert_eq!(hunger, Some(NonZeroU8::new(val).unwrap()), "setting variant may not affect init fields");
        }
    }

    #[test]
    fn nested_niche() {
        // This has niches 0,1 and 254, 255. Use niche.rs to get insight in how this works
        enum WrappingNiches {
            V2 = 2,   V3 = 3,   V4 = 4,   V5 = 5,   V6 = 6,   V7 = 7,   V8 = 8,
            V9 = 9,   V10 = 10, V11 = 11, V12 = 12, V13 = 13, V14 = 14, V15 = 15,
            V16 = 16, V17 = 17, V18 = 18, V19 = 19, V20 = 20, V21 = 21, V22 = 22,
            V23 = 23, V24 = 24, V25 = 25, V26 = 26, V27 = 27, V28 = 28, V29 = 29,
            V30 = 30, V31 = 31, V32 = 32, V33 = 33, V34 = 34, V35 = 35, V36 = 36,
            V37 = 37, V38 = 38, V39 = 39, V40 = 40, V41 = 41, V42 = 42, V43 = 43,
            V44 = 44, V45 = 45, V46 = 46, V47 = 47, V48 = 48, V49 = 49, V50 = 50,
            V51 = 51, V52 = 52, V53 = 53, V54 = 54, V55 = 55, V56 = 56, V57 = 57,
            V58 = 58, V59 = 59, V60 = 60, V61 = 61, V62 = 62, V63 = 63, V64 = 64,
            V65 = 65, V66 = 66, V67 = 67, V68 = 68, V69 = 69, V70 = 70, V71 = 71,
            V72 = 72, V73 = 73, V74 = 74, V75 = 75, V76 = 76, V77 = 77, V78 = 78,
            V79 = 79, V80 = 80, V81 = 81, V82 = 82, V83 = 83, V84 = 84, V85 = 85,
            V86 = 86, V87 = 87, V88 = 88, V89 = 89, V90 = 90, V91 = 91, V92 = 92,
            V93 = 93, V94 = 94, V95 = 95, V96 = 96, V97 = 97, V98 = 98, V99 = 99,
            V100 = 100, V101 = 101, V102 = 102, V103 = 103, V104 = 104, V105 = 105,
            V106 = 106, V107 = 107, V108 = 108, V109 = 109, V110 = 110, V111 = 111,
            V112 = 112, V113 = 113, V114 = 114, V115 = 115, V116 = 116, V117 = 117,
            V118 = 118, V119 = 119, V120 = 120, V121 = 121, V122 = 122, V123 = 123,
            V124 = 124, V125 = 125, V126 = 126, V127 = 127, V128 = 128, V129 = 129,
            V130 = 130, V131 = 131, V132 = 132, V133 = 133, V134 = 134, V135 = 135,
            V136 = 136, V137 = 137, V138 = 138, V139 = 139, V140 = 140, V141 = 141,
            V142 = 142, V143 = 143, V144 = 144, V145 = 145, V146 = 146, V147 = 147,
            V148 = 148, V149 = 149, V150 = 150, V151 = 151, V152 = 152, V153 = 153,
            V154 = 154, V155 = 155, V156 = 156, V157 = 157, V158 = 158, V159 = 159,
            V160 = 160, V161 = 161, V162 = 162, V163 = 163, V164 = 164, V165 = 165,
            V166 = 166, V167 = 167, V168 = 168, V169 = 169, V170 = 170, V171 = 171,
            V172 = 172, V173 = 173, V174 = 174, V175 = 175, V176 = 176, V177 = 177,
            V178 = 178, V179 = 179, V180 = 180, V181 = 181, V182 = 182, V183 = 183,
            V184 = 184, V185 = 185, V186 = 186, V187 = 187, V188 = 188, V189 = 189,
            V190 = 190, V191 = 191, V192 = 192, V193 = 193, V194 = 194, V195 = 195,
            V196 = 196, V197 = 197, V198 = 198, V199 = 199, V200 = 200, V201 = 201,
            V202 = 202, V203 = 203, V204 = 204, V205 = 205, V206 = 206, V207 = 207,
            V208 = 208, V209 = 209, V210 = 210, V211 = 211, V212 = 212, V213 = 213,
            V214 = 214, V215 = 215, V216 = 216, V217 = 217, V218 = 218, V219 = 219,
            V220 = 220, V221 = 221, V222 = 222, V223 = 223, V224 = 224, V225 = 225,
            V226 = 226, V227 = 227, V228 = 228, V229 = 229, V230 = 230, V231 = 231,
            V232 = 232, V233 = 233, V234 = 234, V235 = 235, V236 = 236, V237 = 237,
            V238 = 238, V239 = 239, V240 = 240, V241 = 241, V242 = 242, V243 = 243,
            V244 = 244, V245 = 245, V246 = 246, V247 = 247, V248 = 248, V249 = 249,
            V250 = 250, V251 = 251, V252 = 252, V253 = 253
        }

        // This type is only one byte thanks to the niche in WrappingNiches
        type Ty = Option<Option<Option<Option<WrappingNiches>>>>;

        let instance = Ty::Some(Some(Some(Some(WrappingNiches::v253))));

        assert_eq!(const {[
            TypeId::of::<Ty>().offset(),
            generic_at_end_of_walk<Ty>(&[0]).offset(),
            generic_at_end_of_walk<Ty>(&[0,0]).offset(),
            generic_at_end_of_walk<Ty>(&[0,0,0]).offset(),
            generic_at_end_of_walk<Ty>(&[0,0,0,0]).offset()
        ]}.iter().sum(), 0, "if this does not hold then the assumptions of this tests are gone");

        let setters_at_depth = const {[
            TypeId::of::<Ty>().variant_setter(),
            generic_at_end_of_walk<Ty>(&[0]).variant_setter(),
            generic_at_end_of_walk<Ty>(&[0,0]).variant_setter(),
            generic_at_end_of_walk<Ty>(&[0,0,0]).variant_setter(),
            generic_at_end_of_walk<Ty>(&[0,0,0,0]).variant_setter()
        ]};

        setters_at_depth[0](as_unit_ptr(&mut instance), variant_with_name("v251"));
        assert_eq!(instance, Some(Some(Some(Some(WrappingNiches::v253)))));
        setters_at_depth[1](as_unit_ptr(&mut instance), variant_with_name("None"));
        assert_eq!(instance, Some(Some(Some(None))));
        setters_at_depth[2](as_unit_ptr(&mut instance), variant_with_name("None"));
        assert_eq!(instance, Some(Some(None)));
        setters_at_depth[3](as_unit_ptr(&mut instance), variant_with_name("None"));
        assert_eq!(instance, Some(None));
        setters_at_depth[4](as_unit_ptr(&mut instance), variant_with_name("None"));
        assert_eq!(instance, None);
    }
}

#[rustc_comptime]
fn generic_at_end_of_walk<T>(walk: &[usize]) -> TypeId {
    let mut type_id = TypeId::of::<T>();
    let mut i = 0;
    while i < walk.len() {
        let step_into = walk[i];
        let Generic::Type(GenericType { ty }) = type_id.generics()[step_into] else {
            panic!("can only walk through generic types")
        };
        type_id = ty;
        i += 1;
    }

    type_id
}

// TODO called on wrong enum type (call Doggo setter on Kitty)

// TODO all these:
//
// mod called_on_other_types {
//     #[test]
//     fn variant_getter_for_unit() {
//         assert_unit_variant_getter(&());
//     }
//
//     #[test]
//     fn array() {
//         assert_unit_variant_getter::<[u8; 3]>(&[0, 1, 2]);
//     }
//
//     #[test]
//     fn slice() {
//         assert_unit_variant_getter::<&[u8]>(&[0, 1, 2].as_slice());
//     }
//
//     #[test]
//     fn strukt() {
//         assert_unit_variant_getter(&String::new());
//     }
//
//     #[test]
//     fn union() {
//         union TestUnion {
//             first: i16,
//         }
//         let test_union = TestUnion { first: 0 };
//         assert_unit_variant_getter(&test_union);
//     }
//
//     #[test]
//     fn primitives() {
//         assert_unit_variant_getter(&true);
//         assert_unit_variant_getter(&0u8);
//         assert_unit_variant_getter(&'a');
//     }
//
//     #[test]
//     fn reference_types() {
//         assert_unit_variant_getter(&&true);
//     }
//
//     #[test]
//     fn pointers_types() {
//         let test_value = true;
//         let test_pointer = &test_value as *const bool;
//         assert_unit_variant_getter(&test_pointer);
//     }
//
//     #[test]
//     fn trait_obj() {
//         const TEST_VALUE: &str = "hi";
//         let test_object = &TEST_VALUE as &dyn std::fmt::Debug;
//         assert_unit_variant_getter(&test_object);
//     }
//
//     #[test]
//     fn never_type() {
//         let _variant_getter = const { TypeId::of::<!>().variant_getter() };
//     }
// }
