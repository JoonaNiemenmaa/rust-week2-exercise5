pub struct StoreProduct {
    pub name: String,
    pub price: i32,
}

impl Clone for StoreProduct {
    fn clone(&self) -> Self {
        StoreProduct {
            name: self.name.clone(),
            price: self.price,
        }
    }
}

impl PartialEq for StoreProduct {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name && self.price == other.price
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
            name: String::from("Potato"),
            price: 1,
        },
    ]
}
