use atom_parser::{Map, MapOnce, Offset, Parsed, make_atom};

make_atom! {
    struct ManufacturerIdData {
        #[condition]
        maybe_id: u8,
        #[conditional(Id)]
        id: {
            if maybe_id == 0 {
                U16 {
                    id: u16,
                }
            } else {
                U8 {
                    #[reuse_condition]
                    maybe_id: u8,
                }
            }
        }
    }
}

pub struct MapManufacturerId;

impl MapOnce for MapManufacturerId {
    type Input = ManufacturerIdData;
    type Output = u16;
    fn map<O: Offset>(arg: <ManufacturerIdData as Parsed>::Output<O>) -> u16 {
        use manufacturer_id_data::{Id, U8, U16};
        match arg.id {
            Id::U8(U8 { maybe_id, .. }) => u16::from(maybe_id),
            Id::U16(U16 { id, .. }) => id,
        }
    }
}

pub type ManufacturerId = Map<MapManufacturerId>;
