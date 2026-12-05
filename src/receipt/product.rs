pub struct StoreProduct {
    pub name: String,
    pub price: u32,
}

impl Clone for StoreProduct {
    fn clone(&self) -> Self {
        StoreProduct {
            name: self.name.clone(),
            price: self.price,
        }
    }
}

pub fn create_products() -> Vec<StoreProduct> {
    vec![
        StoreProduct {
            name: String::from("Zbox 720"),
            price: 600,
        },
        StoreProduct {
            name: String::from("GPU - AND Random RT6600"),
            price: 200,
        },
        StoreProduct {
            name: String::from("potato"),
            price: 1,
        },
    ]
}
