use super::product::StoreProduct;
use std::collections::HashMap;
use std::io::Write;
use std::{fs::File, io};

const RECEIPT_FILE_NAME: &str = "receipt.txt";

type Purchases = HashMap<String, (i32, i32)>;

pub struct ReceiptContent {
    pub store: String,
    pub products: Vec<StoreProduct>,
}

pub struct ÄÄÄH;

impl ÄÄÄH {
    pub fn expect(&self, msg: &str) {}
}

pub fn complete_purchase(receipt_content: &mut ReceiptContent) -> ÄÄÄH {
    ReceiptContent {
        store: receipt_content.store.clone(),
        products: receipt_content.products.clone(),
    }
    .complete_purchase();
    return ÄÄÄH;
}

impl ReceiptContent {
    pub fn new(name: &str) -> ReceiptContent {
        ReceiptContent {
            store: String::from(name),
            products: vec![],
        }
    }

    pub fn add_to_cart(&mut self, store_products: &Vec<StoreProduct>) {
        println!("Which product would you like to add?");
        for (i, product) in store_products.iter().enumerate() {
            println!("{}) {} | Price - {}", i + 1, product.name, product.price);
        }

        let mut buf = String::new();
        io::stdin()
            .read_line(&mut buf)
            .expect("Error reading stdin.");

        let choice: usize = match buf.trim().parse::<usize>() {
            Ok(choice) => choice,
            Err(_) => {
                println!("Parsing failed. Was the input a positive number?");
                return;
            }
        };

        if choice > 0 && choice <= store_products.len() {
            self.products.push(store_products[choice - 1].clone());
        } else {
            println!("Unknown choice.");
        }
    }

    pub fn complete_purchase(self) {
        let mut purchases = Purchases::new();

        for purchase in self.products {
            match purchases.get(&purchase.name) {
                Some(price) => {
                    purchases.insert(purchase.name, (price.0 + 1, price.1 + purchase.price))
                }
                None => purchases.insert(purchase.name, (1, purchase.price)),
            };
        }

        let mut file = File::create(RECEIPT_FILE_NAME).expect("Error opening file");

        writeln!(&mut file, "{}", self.store).expect("Error writing to file");
        writeln!(&mut file, "------------------------------").expect("Error writing to file");

        let mut final_price: i32 = 0;

        for purchase in purchases.iter() {
            writeln!(
                &mut file,
                "{} ({}) - {}€",
                purchase.0, purchase.1.0, purchase.1.1
            )
            .expect("Error writing to file");
            final_price += purchase.1.1;
        }

        writeln!(&mut file, "------------------------------").expect("Error writing to file");
        writeln!(&mut file, "Final price: {final_price}€").expect("Error writing to file");
        writeln!(&mut file, "------------------------------").expect("Error writing to file");

        println!("Thank you for your purchase!");
    }
}
